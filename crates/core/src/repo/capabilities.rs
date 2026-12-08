//! `capabilities`: what one version of an app can do (`engine.commands`, and the official
//! MCP's `tools/list` when its `<app>-cli` is installed), and where the list came from.

use craftcrew_proto::CraftApp;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::Value;

use super::{json, json_opt, parse, to_json};
use crate::db::DbError;

/// Where a stored command list came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandsSource {
    /// `engine.commands` of the app running with its channel: the whole list.
    App,
    /// Read headless from the release's `<app>-cli` right after installing: without the commands
    /// only the window has, so the app's own list replaces it at the first connection.
    Cli,
}

impl CommandsSource {
    pub fn as_str(self) -> &'static str {
        match self {
            CommandsSource::App => "app",
            CommandsSource::Cli => "cli",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Capabilities {
    pub app: CraftApp,
    pub version: String,
    pub commands: Value,
    pub tools: Option<Value>,
    pub fetched_at: i64,
    pub source: CommandsSource,
}

const COLUMNS: &str = "app, version, commands_json, tools_json, fetched_at, source";

fn from_row(row: &Row<'_>) -> rusqlite::Result<Capabilities> {
    Ok(Capabilities {
        app: parse(row, "app")?,
        version: row.get("version")?,
        commands: json(row, "commands_json")?,
        tools: json_opt(row, "tools_json")?,
        fetched_at: row.get("fetched_at")?,
        // Anything but `cli` is the app's own list (the column's default).
        source: if row.get::<_, String>("source")? == "cli" { CommandsSource::Cli } else { CommandsSource::App },
    })
}

/// Store the capabilities of `(app, version)`, replacing earlier ones.
pub fn put_capabilities(conn: &Connection, caps: &Capabilities) -> Result<(), DbError> {
    let tools = caps.tools.as_ref().map(to_json).transpose()?;
    conn.prepare_cached(
        "INSERT OR REPLACE INTO capabilities (app, version, commands_json, tools_json, fetched_at, source) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?
    .execute(params![caps.app.as_str(), caps.version, to_json(&caps.commands)?, tools, caps.fetched_at, caps.source.as_str()])?;
    Ok(())
}

/// Store the official MCP tools of `(app, version)` next to its commands; `false` when the
/// commands of that version are not stored yet (then nothing is written).
pub fn put_tools(conn: &Connection, app: CraftApp, version: &str, tools: &Value) -> Result<bool, DbError> {
    let changed = conn.prepare_cached("UPDATE capabilities SET tools_json = ?3 WHERE app = ?1 AND version = ?2")?.execute(params![
        app.as_str(),
        version,
        to_json(tools)?
    ])?;
    Ok(changed > 0)
}

pub fn get_capabilities(conn: &Connection, app: CraftApp, version: &str) -> Result<Option<Capabilities>, DbError> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {COLUMNS} FROM capabilities WHERE app = ?1 AND version = ?2"))?;
    Ok(stmt.query_row(params![app.as_str(), version], from_row).optional()?)
}

/// Every stored version of `app`, most recently fetched first.
pub fn list_capabilities(conn: &Connection, app: CraftApp) -> Result<Vec<Capabilities>, DbError> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {COLUMNS} FROM capabilities WHERE app = ?1 ORDER BY fetched_at DESC, version DESC"))?;
    Ok(stmt.query_map([app.as_str()], from_row)?.collect::<Result<_, _>>()?)
}

/// Keep what `(app, version)` brought (`CommandsSummary`) with its list; `false` when its list is
/// not stored. Storing the list again (`put_capabilities`) clears it.
pub fn put_summary(conn: &Connection, app: CraftApp, version: &str, summary: &Value) -> Result<bool, DbError> {
    let changed = conn.prepare_cached("UPDATE capabilities SET diff_json = ?3 WHERE app = ?1 AND version = ?2")?.execute(params![
        app.as_str(),
        version,
        to_json(summary)?
    ])?;
    Ok(changed > 0)
}

/// What each stored version of `app` brought, by version (those with a summary only).
pub fn list_summaries(conn: &Connection, app: CraftApp) -> Result<Vec<(String, Value)>, DbError> {
    let mut stmt = conn.prepare_cached("SELECT version, diff_json FROM capabilities WHERE app = ?1 AND diff_json IS NOT NULL ORDER BY fetched_at")?;
    let rows = stmt.query_map([app.as_str()], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
    let mut out = Vec::new();
    for row in rows {
        let (version, text) = row?;
        out.push((version, serde_json::from_str(&text)?));
    }
    Ok(out)
}

/// `false` if nothing was stored for `(app, version)`.
pub fn delete_capabilities(conn: &Connection, app: CraftApp, version: &str) -> Result<bool, DbError> {
    Ok(conn.prepare_cached("DELETE FROM capabilities WHERE app = ?1 AND version = ?2")?.execute(params![app.as_str(), version])? > 0)
}

/// The stored versions a cleanup removes: fetched before `?1`, beyond the newest `?2` of their
/// app, and not the version that is installed.
const OLD: &str = "SELECT app, version FROM (
        SELECT c.app, c.version, c.fetched_at,
               ROW_NUMBER() OVER (PARTITION BY c.app ORDER BY c.fetched_at DESC, c.version DESC) AS n,
               (SELECT a.version FROM apps a WHERE a.name = c.app) AS installed
        FROM capabilities c)
    WHERE fetched_at < ?1 AND n > ?2 AND (installed IS NULL OR installed <> version)";

/// How many stored versions are older than `before` and beyond the newest `keep` of their app
/// (the installed version always stays).
pub fn count_old_capabilities(conn: &Connection, before: i64, keep: u32) -> Result<u64, DbError> {
    let count: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM ({OLD})"), params![before, keep], |r| r.get(0))?;
    Ok(u64::try_from(count).unwrap_or_default())
}

/// Remove them; returns how many went.
pub fn delete_old_capabilities(conn: &Connection, before: i64, keep: u32) -> Result<usize, DbError> {
    Ok(conn.execute(&format!("DELETE FROM capabilities WHERE (app, version) IN ({OLD})"), params![before, keep])?)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::repo::testing::temp_db;

    #[test]
    fn crud() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let old = Capabilities {
                app: CraftApp::PhotoCraft,
                version: "0.6.0".into(),
                commands: json!([{"id": "layer.new", "params": {}}]),
                tools: None,
                fetched_at: 10,
                source: CommandsSource::App,
            };
            let new = Capabilities {
                version: "0.7.0".into(),
                commands: json!([{"id": "layer.new"}, {"id": "filter.blur", "params": {"radius": "f32"}}]),
                tools: Some(json!([{"name": "photocraft_execute"}])),
                fetched_at: 20,
                source: CommandsSource::Cli,
                ..old.clone()
            };
            put_capabilities(c, &old)?;
            put_capabilities(c, &new)?;
            assert_eq!(get_capabilities(c, CraftApp::PhotoCraft, "0.7.0")?, Some(new.clone()));
            assert_eq!(get_capabilities(c, CraftApp::PhotoCraft, "0.6.0")?.map(|c| c.source), Some(CommandsSource::App));
            assert_eq!(get_capabilities(c, CraftApp::VectorCraft, "0.7.0")?, None);
            assert_eq!(list_capabilities(c, CraftApp::PhotoCraft)?, [new.clone(), old.clone()]);

            let refreshed = Capabilities { commands: json!([]), fetched_at: 30, ..old.clone() };
            put_capabilities(c, &refreshed)?;
            assert_eq!(list_capabilities(c, CraftApp::PhotoCraft)?, [refreshed, new.clone()]);

            // Tools go next to stored commands only.
            assert!(put_tools(c, CraftApp::PhotoCraft, "0.6.0", &json!([{"name": "command_list"}]))?);
            assert_eq!(get_capabilities(c, CraftApp::PhotoCraft, "0.6.0")?.unwrap().tools, Some(json!([{"name": "command_list"}])));
            assert!(!put_tools(c, CraftApp::PhotoCraft, "9.9.9", &json!([]))?);

            // A row written without `source` (as before migration 15) is the app's list.
            c.execute("INSERT INTO capabilities (app, version, commands_json, fetched_at) VALUES ('figcraft', '0.1.0', '[]', 1)", [])?;
            assert_eq!(get_capabilities(c, CraftApp::FigCraft, "0.1.0")?.unwrap().source, CommandsSource::App);

            // A summary goes with a stored list, and storing the list again clears it.
            assert!(put_summary(c, CraftApp::PhotoCraft, "0.7.0", &json!({"added": ["filter.blur"]}))?);
            assert!(!put_summary(c, CraftApp::PhotoCraft, "9.9.9", &json!({}))?);
            assert_eq!(list_summaries(c, CraftApp::PhotoCraft)?, [("0.7.0".to_owned(), json!({"added": ["filter.blur"]}))]);
            put_capabilities(c, &new)?;
            assert!(list_summaries(c, CraftApp::PhotoCraft)?.is_empty());

            assert!(delete_capabilities(c, CraftApp::PhotoCraft, "0.6.0")?);
            assert!(!delete_capabilities(c, CraftApp::PhotoCraft, "0.6.0")?);
            assert_eq!(list_capabilities(c, CraftApp::PhotoCraft)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }
}
