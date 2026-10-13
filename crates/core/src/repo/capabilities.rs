//! `capabilities`: what one version of an app can do (`engine.commands`, and the official
//! MCP's `tools/list` when its `<app>-cli` is installed).

use craftcrew_proto::CraftApp;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::Value;

use super::{json, json_opt, parse, to_json};
use crate::db::DbError;

#[derive(Debug, Clone, PartialEq)]
pub struct Capabilities {
    pub app: CraftApp,
    pub version: String,
    pub commands: Value,
    pub tools: Option<Value>,
    pub fetched_at: i64,
}

const COLUMNS: &str = "app, version, commands_json, tools_json, fetched_at";

fn from_row(row: &Row<'_>) -> rusqlite::Result<Capabilities> {
    Ok(Capabilities {
        app: parse(row, "app")?,
        version: row.get("version")?,
        commands: json(row, "commands_json")?,
        tools: json_opt(row, "tools_json")?,
        fetched_at: row.get("fetched_at")?,
    })
}

/// Store the capabilities of `(app, version)`, replacing earlier ones.
pub fn put_capabilities(conn: &Connection, caps: &Capabilities) -> Result<(), DbError> {
    let tools = caps.tools.as_ref().map(to_json).transpose()?;
    conn.prepare_cached("INSERT OR REPLACE INTO capabilities (app, version, commands_json, tools_json, fetched_at) VALUES (?1, ?2, ?3, ?4, ?5)")?
        .execute(params![caps.app.as_str(), caps.version, to_json(&caps.commands)?, tools, caps.fetched_at])?;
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

/// `false` if nothing was stored for `(app, version)`.
pub fn delete_capabilities(conn: &Connection, app: CraftApp, version: &str) -> Result<bool, DbError> {
    Ok(conn.prepare_cached("DELETE FROM capabilities WHERE app = ?1 AND version = ?2")?.execute(params![app.as_str(), version])? > 0)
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
            };
            let new = Capabilities {
                version: "0.7.0".into(),
                commands: json!([{"id": "layer.new"}, {"id": "filter.blur", "params": {"radius": "f32"}}]),
                tools: Some(json!([{"name": "photocraft_execute"}])),
                fetched_at: 20,
                ..old.clone()
            };
            put_capabilities(c, &old)?;
            put_capabilities(c, &new)?;
            assert_eq!(get_capabilities(c, CraftApp::PhotoCraft, "0.7.0")?, Some(new.clone()));
            assert_eq!(get_capabilities(c, CraftApp::VectorCraft, "0.7.0")?, None);
            assert_eq!(list_capabilities(c, CraftApp::PhotoCraft)?, [new.clone(), old.clone()]);

            let refreshed = Capabilities { commands: json!([]), fetched_at: 30, ..old.clone() };
            put_capabilities(c, &refreshed)?;
            assert_eq!(list_capabilities(c, CraftApp::PhotoCraft)?, [refreshed, new]);

            // Tools go next to stored commands only.
            assert!(put_tools(c, CraftApp::PhotoCraft, "0.6.0", &json!([{"name": "command_list"}]))?);
            assert_eq!(get_capabilities(c, CraftApp::PhotoCraft, "0.6.0")?.unwrap().tools, Some(json!([{"name": "command_list"}])));
            assert!(!put_tools(c, CraftApp::PhotoCraft, "9.9.9", &json!([]))?);

            assert!(delete_capabilities(c, CraftApp::PhotoCraft, "0.6.0")?);
            assert!(!delete_capabilities(c, CraftApp::PhotoCraft, "0.6.0")?);
            assert_eq!(list_capabilities(c, CraftApp::PhotoCraft)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }
}
