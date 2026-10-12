//! `~/.orkestar/config.toml`: the one configuration every part of Orkestar reads.
//!
//! The file is created with commented defaults on first use. `set` and `save` edit it through
//! `toml_edit`, so the user's comments and layout survive; every edit is re-parsed before it
//! is written, and an edit that would not load leaves the old file in place.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use orkestar_proto::{AgentKind, CraftApp, PermissionMode, RunMode};
use serde::{Deserialize, Serialize};
use toml_edit::{Array, DocumentMut, Item, Table, TableLike, Value};

use crate::paths::{Paths, PathsError};

/// The configuration, with defaults for everything the file leaves out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Folders searched for installed ArtCraft apps (`~` is the user's home).
    pub app_dirs: Vec<PathBuf>,
    /// Where new official releases are installed.
    pub install_dir: PathBuf,
    pub default_agent: AgentKind,
    pub default_mode: RunMode,
    /// Global default permission mode; `[apps.<app>]` may override it per app.
    pub default_permission: PermissionMode,
    /// The desktop app asks before running in `dangerous` mode; the CLI never asks.
    pub confirm_dangerous: bool,
    /// Most turns an agent may take in one task.
    pub max_turns: u32,
    /// Seconds to wait for the user to approve a risky action before refusing it.
    pub approval_timeout_s: u64,
    /// Agents get only the Orkestar MCP hub, none of the user's own MCP servers
    /// (`claude --strict-mcp-config`).
    pub isolate_mcp: bool,
    pub concurrency: Concurrency,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub apps: BTreeMap<CraftApp, AppConfig>,
    pub updates: Updates,
    pub ui: Ui,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            app_dirs: vec!["/Applications".into(), "~/Applications".into()],
            install_dir: "/Applications".into(),
            default_agent: AgentKind::Claude,
            default_mode: RunMode::PerApp,
            default_permission: PermissionMode::Standard,
            confirm_dangerous: true,
            max_turns: 40,
            approval_timeout_s: 300,
            isolate_mcp: true,
            concurrency: Concurrency::default(),
            apps: BTreeMap::new(),
            updates: Updates::default(),
            ui: Ui::default(),
        }
    }
}

/// How many tasks may run at once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Concurrency {
    pub global: u32,
    /// Per app with a window: tasks in one app share its window and document.
    pub per_app: u32,
    pub claude: u32,
    pub codex: u32,
}

impl Default for Concurrency {
    fn default() -> Self {
        Self { global: 3, per_app: 1, claude: 2, codex: 2 }
    }
}

/// `[apps.<app>]`: settings for one ArtCraft app.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// The `.app` bundle, when it is not in one of `app_dirs`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    /// Control channel port, instead of the app's default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_port: Option<u16>,
    /// Control channel token (PhotoCraft).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_file: Option<PathBuf>,
    /// Folders the app may read files from when driven by Orkestar.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub automation_read_roots: Vec<PathBuf>,
    /// Folders the app may write files to when driven by Orkestar.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub automation_write_roots: Vec<PathBuf>,
    /// Permission mode for this app, instead of the global `default_permission`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<PermissionMode>,
    /// The official `<app>-cli`, instead of the one Orkestar installed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_path: Option<PathBuf>,
    /// Turn the control channel on even when the app is opened from the Dock or Finder
    /// (`launchctl setenv`, applied again by the daemon at start).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub always_on: bool,
}

/// Official releases and updates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    pub check_every_hours: u32,
    /// Latest release of an app; `{app}` is replaced by its name. Tests use a local `file://`.
    pub release_url: String,
    /// The release of one version (`ork install-cli` takes the installed one); `{app}` and
    /// `{version}` are replaced.
    pub release_tag_url: String,
    /// Previous `.app` versions kept in `~/.orkestar/stare-verzije` for rolling back.
    pub keep_old_versions: u32,
}

impl Default for Updates {
    fn default() -> Self {
        Self {
            check_every_hours: 6,
            release_url: "https://api.github.com/repos/storytold/{app}/releases/latest".into(),
            release_tag_url: "https://api.github.com/repos/storytold/{app}/releases/tags/v{version}".into(),
            keep_old_versions: 2,
        }
    }
}

/// The Orkestar desktop app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ui {
    /// Port of the desktop app's own control channel (`ui.screenshot`, …).
    pub control_port: u16,
    /// macOS notifications from the desktop app: a task done, failed, waiting for an approval,
    /// a subscription limit, a new official release. Off until turned on.
    pub notifications: bool,
}

impl Default for Ui {
    fn default() -> Self {
        Self { control_port: 7990, notifications: false }
    }
}

/// The file written on first use: `Config::default()`, explained.
pub const DEFAULT_TOML: &str = r#"# Orkestar — podešavanja.
# Menjaj ih ovde ili komandom `ork config set <ključ> <vrednost>`; komentari ostaju.

# Folderi u kojima Orkestar traži instalirane ArtCraft aplikacije (~ je tvoj početni folder).
app_dirs = ["/Applications", "~/Applications"]
# Gde se instaliraju nova zvanična izdanja.
install_dir = "/Applications"

# Agent kad zadatak ne kaže drugačije: claude | codex
default_agent = "claude"
# Način rada: per_app (agent po aplikaciji) | single (jedan agent za sve aplikacije)
default_mode = "per_app"
# Režim dozvola: read | standard | auto | dangerous („Dangerously skip permissions“)
default_permission = "standard"
# Desktop aplikacija traži potvrdu pre rada u režimu dangerous (CLI ne pita).
confirm_dangerous = true
# Najviše koraka (turn-ova) agenta u jednom zadatku.
max_turns = 40
# Koliko sekundi se čeka da odobriš rizičnu radnju pre nego što se odbije.
approval_timeout_s = 300
# Agenti dobijaju samo Orkestar MCP hub, bez tvojih drugih MCP servera.
isolate_mcp = true

# Koliko zadataka sme da radi u isto vreme.
[concurrency]
# ukupno
global = 3
# po aplikaciji sa prozorom (zadaci dele isti prozor i dokument)
per_app = 1
# Claude Code agenata
claude = 2
# Codex agenata
codex = 2

# Podešavanja po aplikaciji: [apps.vectorcraft], [apps.photocraft], [apps.lightcraft],
# [apps.designcraft], [apps.effectcraft], [apps.filmcraft]. Sve je opciono, na primer:
#
# [apps.photocraft]
# path = "/Volumes/Alati/PhotoCraft.app"   # paket van foldera iz app_dirs
# control_port = 7878                      # port kontrolnog kanala
# token_file = "/putanja/do/tokena"        # token kontrolnog kanala
# automation_read_roots = ["~/Orkestar"]   # odakle aplikacija sme da čita fajlove
# automation_write_roots = ["~/Orkestar"]  # gde aplikacija sme da upisuje fajlove
# default_permission = "read"              # režim dozvola samo za ovu aplikaciju
# cli_path = "/putanja/do/photocraft-cli"  # zvanični <app>-cli
# always_on = true                         # kanal i kad se otvori iz Dock-a (ork apps always-on)

# Zvanična izdanja i ažuriranja.
[updates]
# Na koliko sati se proverava da li ima novih izdanja.
check_every_hours = 6
# Odakle se čita poslednje izdanje; {app} je ime aplikacije.
release_url = "https://api.github.com/repos/storytold/{app}/releases/latest"
# Izdanje jedne verzije (ork install-cli uzima instaliranu); {version} je verzija.
release_tag_url = "https://api.github.com/repos/storytold/{app}/releases/tags/v{version}"
# Koliko prethodnih verzija aplikacije se čuva za vraćanje (~/.orkestar/stare-verzije).
keep_old_versions = 2

# Desktop aplikacija Orkestar.
[ui]
# Port kontrolnog kanala same aplikacije.
control_port = 7990
# macOS obaveštenja (zadatak završen, pao, čeka odobrenje, limit pretplate, novo izdanje).
notifications = false
"#;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error(transparent)]
    Paths(#[from] PathsError),
    #[error("ne mogu da pročitam {path}: {source}")]
    Read { path: PathBuf, source: std::io::Error },
    #[error("ne mogu da upišem {path}: {source}")]
    Write { path: PathBuf, source: std::io::Error },
    #[error("{path} nije ispravan: {message}")]
    Syntax { path: PathBuf, message: String },
    #[error("{path}: {source}")]
    InFile { path: PathBuf, source: Box<ConfigError> },
    #[error("nepoznato podešavanje „{key}“; postoje: {}", known_keys())]
    UnknownKey { key: String },
    #[error("nepoznata aplikacija „{app}“ u „{key}“; dozvoljene vrednosti: {}", CraftApp::NAMES.join(", "))]
    UnknownApp { key: String, app: String },
    #[error("neispravna vrednost „{value}“ za „{key}“; {expected}")]
    InvalidValue { key: String, value: String, expected: String },
    #[error("„{key}“ nije tabela, pa ne može da sadrži „{child}“")]
    NotATable { key: String, child: String },
    #[error("ne mogu da zapišem podešavanja: {0}")]
    Serialize(String),
}

/// What a setting holds.
#[derive(Debug, Clone, Copy)]
enum Kind {
    Text,
    TextList,
    Bool,
    Int { min: i64, max: i64 },
    Choice(&'static [&'static str]),
}

const COUNT: Kind = Kind::Int { min: 1, max: 4_294_967_295 };
const PORT: Kind = Kind::Int { min: 1, max: 65_535 };

/// Every setting `get` and `set` know; `*` stands for an app name.
const KEYS: &[(&str, Kind)] = &[
    ("app_dirs", Kind::TextList),
    ("install_dir", Kind::Text),
    ("default_agent", Kind::Choice(AgentKind::NAMES)),
    ("default_mode", Kind::Choice(RunMode::NAMES)),
    ("default_permission", Kind::Choice(PermissionMode::NAMES)),
    ("confirm_dangerous", Kind::Bool),
    ("max_turns", COUNT),
    ("approval_timeout_s", COUNT),
    ("isolate_mcp", Kind::Bool),
    ("concurrency.global", COUNT),
    ("concurrency.per_app", COUNT),
    ("concurrency.claude", COUNT),
    ("concurrency.codex", COUNT),
    ("apps.*.path", Kind::Text),
    ("apps.*.control_port", PORT),
    ("apps.*.token_file", Kind::Text),
    ("apps.*.automation_read_roots", Kind::TextList),
    ("apps.*.automation_write_roots", Kind::TextList),
    ("apps.*.default_permission", Kind::Choice(PermissionMode::NAMES)),
    ("apps.*.cli_path", Kind::Text),
    ("apps.*.always_on", Kind::Bool),
    ("updates.check_every_hours", COUNT),
    ("updates.release_url", Kind::Text),
    ("updates.release_tag_url", Kind::Text),
    ("updates.keep_old_versions", Kind::Int { min: 0, max: 4_294_967_295 }),
    ("ui.control_port", PORT),
    ("ui.notifications", Kind::Bool),
];

fn known_keys() -> String {
    KEYS.iter().map(|(k, _)| k.replace('*', "<aplikacija>")).collect::<Vec<_>>().join(", ")
}

impl Kind {
    /// What is allowed, in Serbian, for error messages.
    fn expected(self) -> String {
        match self {
            Kind::Text => "očekuje se tekst".into(),
            Kind::TextList => r#"očekuje se lista, npr. ["/Applications", "~/Applications"] ili /Applications,~/Applications"#.into(),
            Kind::Bool => "dozvoljene vrednosti: true, false".into(),
            Kind::Int { min, max } => format!("očekuje se ceo broj od {min} do {max}"),
            Kind::Choice(names) => format!("dozvoljene vrednosti: {}", names.join(", ")),
        }
    }

    fn accepts(self, v: &Value) -> bool {
        match (self, v) {
            (Kind::Text, Value::String(_)) | (Kind::Bool, Value::Boolean(_)) => true,
            (Kind::TextList, Value::Array(a)) => a.iter().all(|v| v.is_str()),
            (Kind::Int { min, max }, Value::Integer(i)) => (min..=max).contains(i.value()),
            (Kind::Choice(names), Value::String(s)) => names.contains(&s.value().as_str()),
            _ => false,
        }
    }

    /// A value typed on the command line. Text may be given bare or as a TOML string, a list
    /// as a TOML array or comma separated.
    fn parse_input(self, raw: &str) -> Option<Value> {
        let trimmed = raw.trim();
        let value = match self {
            Kind::Text | Kind::Choice(_) => Value::from(unquote(raw)),
            Kind::Bool => Value::from(trimmed.parse::<bool>().ok()?),
            Kind::Int { .. } => Value::from(trimmed.parse::<i64>().ok()?),
            Kind::TextList if trimmed.starts_with('[') => trimmed.parse::<Value>().ok()?,
            Kind::TextList => Value::Array(trimmed.split(',').map(str::trim).filter(|s| !s.is_empty()).collect::<Array>()),
        };
        self.accepts(&value).then_some(value)
    }
}

/// `"text"` / `'text'` → `text`; anything else unchanged.
fn unquote(raw: &str) -> String {
    let t = raw.trim();
    if (t.starts_with('"') || t.starts_with('\''))
        && let Ok(Value::String(s)) = t.parse::<Value>()
    {
        return s.into_value();
    }
    raw.to_owned()
}

/// A value as the user would type it back: text bare, everything else as TOML.
fn show(v: &Value) -> String {
    match v {
        Value::String(s) => s.value().clone(),
        other => other.clone().decorated("", "").to_string(),
    }
}

/// `key` with the app name checked and replaced by `*`, e.g. `apps.photocraft.control_port`
/// → `apps.*.control_port`.
fn pattern(key: &str) -> Result<String, ConfigError> {
    let mut parts: Vec<&str> = key.split('.').collect();
    if let ["apps", app, ..] = parts.as_slice() {
        app.parse::<CraftApp>().map_err(|_| ConfigError::UnknownApp { key: key.to_owned(), app: (*app).to_owned() })?;
        if let Some(slot) = parts.get_mut(1) {
            *slot = "*";
        }
    }
    Ok(parts.join("."))
}

/// The kind of the setting `key`.
fn kind_of(key: &str) -> Result<Kind, ConfigError> {
    let pattern = pattern(key)?;
    KEYS.iter().find(|(k, _)| *k == pattern).map(|(_, kind)| *kind).ok_or_else(|| ConfigError::UnknownKey { key: key.to_owned() })
}

/// `key` is a setting or a table of settings (`concurrency`, `apps`, `apps.photocraft`).
fn check_known(key: &str) -> Result<(), ConfigError> {
    let pattern = pattern(key)?;
    let prefix = format!("{pattern}.");
    let known = KEYS.iter().any(|(k, _)| *k == pattern || k.starts_with(&prefix));
    if known { Ok(()) } else { Err(ConfigError::UnknownKey { key: key.to_owned() }) }
}

/// Make sure `~/.orkestar` (0700) with `config.toml`, and `~/Orkestar` with its folders, exist.
/// Returns the config file's path. An existing file is left as it is.
pub fn init(paths: &Paths) -> Result<PathBuf, ConfigError> {
    paths.ensure_home()?;
    paths.ensure_workspace()?;
    let path = paths.config_file();
    match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(mut file) => file.write_all(DEFAULT_TOML.as_bytes()).map_err(|source| ConfigError::Write { path: path.clone(), source })?,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        Err(source) => return Err(ConfigError::Write { path, source }),
    }
    Ok(path)
}

/// Load the configuration, creating the file (and folders) on first use.
pub fn load_config(paths: &Paths) -> Result<Config, ConfigError> {
    let path = init(paths)?;
    let text = read(&path)?;
    parse(&text, &path)
}

/// Write `config` to the file, keeping comments and layout; settings that are no longer set
/// are removed, unknown ones are kept.
pub fn save(paths: &Paths, config: &Config) -> Result<(), ConfigError> {
    let path = init(paths)?;
    let mut doc = parse_document(&read(&path)?, &path)?;
    let fresh = toml::to_string(config).map_err(|e| ConfigError::Serialize(e.to_string()))?;
    let fresh = parse_document(&fresh, &path)?;
    merge(doc.as_table_mut(), fresh.as_table(), "");
    let text = doc.to_string();
    parse(&text, &path)?;
    write_atomic(&path, &text)
}

/// The effective value of `key` (from the file, or the default), formatted for the user: text
/// as is, other values and tables as TOML. `None` for a known setting that is not set.
pub fn get(paths: &Paths, key: &str) -> Result<Option<String>, ConfigError> {
    check_known(key)?;
    let config = load_config(paths)?;
    let effective = toml::Value::try_from(&config).map_err(|e| ConfigError::Serialize(e.to_string()))?;
    let mut cur = &effective;
    for part in key.split('.') {
        match cur.get(part) {
            Some(v) => cur = v,
            None => return Ok(None),
        }
    }
    Ok(Some(match cur {
        toml::Value::String(s) => s.clone(),
        toml::Value::Table(t) => toml::to_string(t).map_err(|e| ConfigError::Serialize(e.to_string()))?.trim_end().to_owned(),
        other => other.to_string(),
    }))
}

/// Set `key` to `value` (as typed on the command line), keeping the file's comments. The new
/// file is re-parsed before it is written; if it would not load, the old file stays.
pub fn set(paths: &Paths, key: &str, value: &str) -> Result<Config, ConfigError> {
    let kind = kind_of(key)?;
    let value = kind.parse_input(value).ok_or_else(|| ConfigError::InvalidValue {
        key: key.to_owned(),
        value: value.to_owned(),
        expected: kind.expected(),
    })?;
    let path = init(paths)?;
    let mut doc = parse_document(&read(&path)?, &path)?;
    put(&mut doc, key, value)?;
    let text = doc.to_string();
    let config = parse(&text, &path)?;
    write_atomic(&path, &text)?;
    Ok(config)
}

/// Remove `key` from `config.toml`, so its default applies again (e.g. an app's own
/// `default_permission`: the global one then). A key that is not set is fine.
pub fn unset(paths: &Paths, key: &str) -> Result<Config, ConfigError> {
    kind_of(key)?;
    let path = init(paths)?;
    let mut doc = parse_document(&read(&path)?, &path)?;
    let parts: Vec<&str> = key.split('.').collect();
    if let Some((last, parents)) = parts.split_last() {
        let mut table: Option<&mut dyn TableLike> = Some(doc.as_table_mut());
        for part in parents {
            table = table.and_then(|t| t.get_mut(part)).and_then(Item::as_table_like_mut);
        }
        if let Some(table) = table {
            table.remove(last);
        }
    }
    let text = doc.to_string();
    let config = parse(&text, &path)?;
    write_atomic(&path, &text)?;
    Ok(config)
}

fn read(path: &Path) -> Result<String, ConfigError> {
    fs::read_to_string(path).map_err(|source| ConfigError::Read { path: path.to_owned(), source })
}

fn parse_document(text: &str, path: &Path) -> Result<DocumentMut, ConfigError> {
    text.parse().map_err(|e: toml_edit::TomlError| ConfigError::Syntax { path: path.to_owned(), message: e.to_string() })
}

/// Parse and check a whole file: settings first (Serbian messages naming the key), then the
/// structure.
fn parse(text: &str, path: &Path) -> Result<Config, ConfigError> {
    let doc = parse_document(text, path)?;
    validate(doc.as_table(), "").map_err(|e| ConfigError::InFile { path: path.to_owned(), source: Box::new(e) })?;
    toml::from_str(text).map_err(|e| ConfigError::Syntax { path: path.to_owned(), message: e.to_string() })
}

/// Check every known setting in `table`; unknown settings are left alone.
fn validate(table: &dyn TableLike, prefix: &str) -> Result<(), ConfigError> {
    for (k, item) in table.iter() {
        let key = join(prefix, k);
        if let Some(sub) = item.as_table_like() {
            if prefix == "apps" {
                pattern(&key)?;
            }
            validate(sub, &key)?;
        } else if let Some(v) = item.as_value() {
            match kind_of(&key) {
                Ok(kind) if !kind.accepts(v) => {
                    return Err(ConfigError::InvalidValue { key, value: show(v), expected: kind.expected() });
                }
                Ok(_) | Err(ConfigError::UnknownKey { .. }) => {}
                Err(e) => return Err(e),
            }
        }
    }
    Ok(())
}

/// Replace the file atomically (following a symlink), keeping its permissions.
fn write_atomic(path: &Path, text: &str) -> Result<(), ConfigError> {
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let mut tmp = target.clone().into_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let err = |source| ConfigError::Write { path: target.clone(), source };
    fs::write(&tmp, text).map_err(err)?;
    if let Ok(meta) = fs::metadata(&target) {
        fs::set_permissions(&tmp, meta.permissions()).map_err(err)?;
    }
    fs::rename(&tmp, &target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        err(e)
    })
}

fn join(prefix: &str, key: &str) -> String {
    if prefix.is_empty() { key.to_owned() } else { format!("{prefix}.{key}") }
}

/// Put `value` at the dotted `key`, creating tables on the way and keeping an existing
/// value's comments.
fn put(doc: &mut DocumentMut, key: &str, value: Value) -> Result<(), ConfigError> {
    let parts: Vec<&str> = key.split('.').collect();
    let Some((last, parents)) = parts.split_last() else {
        return Err(ConfigError::UnknownKey { key: key.to_owned() });
    };
    let mut table: &mut dyn TableLike = doc.as_table_mut();
    let mut walked = String::new();
    for part in parents {
        walked = join(&walked, part);
        let item = table.entry(part).or_insert_with(|| {
            let mut t = Table::new();
            t.set_implicit(true);
            Item::Table(t)
        });
        table = item.as_table_like_mut().ok_or_else(|| ConfigError::NotATable { key: walked.clone(), child: key.to_owned() })?;
    }
    match table.get_mut(last) {
        Some(Item::Value(old)) => replace_value(old, value),
        Some(item) => *item = Item::Value(value),
        None => {
            table.insert(last, Item::Value(value));
        }
    }
    Ok(())
}

/// Replace `old` with `new`, keeping the comments around `old`.
fn replace_value(old: &mut Value, new: Value) {
    let decor = old.decor().clone();
    *old = new;
    *old.decor_mut() = decor;
}

/// Bring `old` in line with `new`: changed values are replaced (keeping their comments),
/// missing ones added, known settings absent from `new` removed (with tables they leave
/// empty). Unknown settings stay.
fn merge(old: &mut dyn TableLike, new: &dyn TableLike, prefix: &str) {
    for (k, new_item) in new.iter() {
        let key = join(prefix, k);
        match old.get_mut(k) {
            Some(old_item) => match (old_item.as_table_like_mut(), new_item.as_table_like()) {
                (Some(old_table), Some(new_table)) => merge(old_table, new_table, &key),
                _ => match (old_item, new_item.as_value()) {
                    (Item::Value(old_value), Some(new_value)) => {
                        if !same(old_value, new_value) {
                            replace_value(old_value, new_value.clone());
                        }
                    }
                    (old_item, _) => *old_item = new_item.clone(),
                },
            },
            // A new table is built up rather than copied, so it goes at the end of the file
            // instead of where it sat in `new`.
            None => match new_item.as_table() {
                Some(new_table) => {
                    let mut table = Table::new();
                    table.set_implicit(new_table.is_implicit());
                    merge(&mut table, new_table, &key);
                    old.insert(k, Item::Table(table));
                }
                None => {
                    old.insert(k, new_item.clone());
                }
            },
        }
    }
    let gone: Vec<String> = old.iter().map(|(k, _)| k.to_owned()).filter(|k| !new.contains_key(k)).collect();
    let empty = Table::new();
    for k in gone {
        let key = join(prefix, &k);
        let remove = match old.get_mut(&k).map(Item::as_table_like_mut) {
            Some(Some(table)) => {
                merge(table, &empty, &key);
                table.is_empty() && check_known(&key).is_ok()
            }
            Some(None) => kind_of(&key).is_ok(),
            None => false,
        };
        if remove {
            old.remove(&k);
        }
    }
}

/// Same TOML value, however it is written.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::String(a), Value::String(b)) => a.value() == b.value(),
        (Value::Integer(a), Value::Integer(b)) => a.value() == b.value(),
        (Value::Float(a), Value::Float(b)) => a.value() == b.value(),
        (Value::Boolean(a), Value::Boolean(b)) => a.value() == b.value(),
        (Value::Datetime(a), Value::Datetime(b)) => a.value() == b.value(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| same(a, b)),
        (Value::InlineTable(a), Value::InlineTable(b)) => a.len() == b.len() && a.iter().all(|(k, a)| b.get(k).is_some_and(|b| same(a, b))),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> (tempfile::TempDir, Paths) {
        let tmp = tempfile::tempdir().unwrap();
        let paths = Paths::new(tmp.path().join("home"), tmp.path().join("Orkestar"));
        (tmp, paths)
    }

    fn file(paths: &Paths) -> String {
        fs::read_to_string(paths.config_file()).unwrap()
    }

    #[test]
    fn default_file_is_the_default_config() {
        assert_eq!(toml::from_str::<Config>(DEFAULT_TOML).unwrap(), Config::default());
        assert_eq!(toml::from_str::<Config>("").unwrap(), Config::default());
    }

    #[test]
    fn first_load_creates_file_and_workspace() {
        let (_tmp, paths) = temp();
        assert_eq!(load_config(&paths).unwrap(), Config::default());
        assert_eq!(file(&paths), DEFAULT_TOML);
        assert!(file(&paths).contains("# Režim dozvola: read | standard | auto | dangerous"));
        for dir in ["zadaci", "razmena", "snimci"] {
            assert!(paths.workspace().join(dir).is_dir(), "{dir}");
        }
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(paths.home()).unwrap().permissions().mode() & 0o777, 0o700);
    }

    #[test]
    fn existing_file_is_left_alone() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        fs::write(paths.config_file(), "max_turns = 7\n").unwrap();
        let config = load_config(&paths).unwrap();
        assert_eq!(config.max_turns, 7);
        assert_eq!(config.concurrency, Concurrency::default());
        assert_eq!(file(&paths), "max_turns = 7\n");
    }

    #[test]
    fn set_keeps_comments() {
        let (_tmp, paths) = temp();
        let config = set(&paths, "default_permission", "dangerous").unwrap();
        assert_eq!(config.default_permission, PermissionMode::Dangerous);
        assert_eq!(get(&paths, "default_permission").unwrap().as_deref(), Some("dangerous"));
        let expected = DEFAULT_TOML.replace(r#"default_permission = "standard""#, r#"default_permission = "dangerous""#);
        assert_eq!(file(&paths), expected, "only the value changes");
    }

    #[test]
    fn set_keeps_trailing_comment_and_formats_values() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        fs::write(paths.config_file(), "[concurrency]\nglobal = 3   # ukupno\n").unwrap();
        set(&paths, "concurrency.global", "5").unwrap();
        set(&paths, "app_dirs", "/Applications, ~/Apps").unwrap();
        set(&paths, "confirm_dangerous", "false").unwrap();
        set(&paths, "updates.release_url", "file:///tmp/{app}.json").unwrap();
        let text = file(&paths);
        assert!(text.contains("global = 5   # ukupno"), "{text}");
        let config = load_config(&paths).unwrap();
        assert_eq!(config.concurrency.global, 5);
        assert_eq!(config.app_dirs, [PathBuf::from("/Applications"), PathBuf::from("~/Apps")]);
        assert!(!config.confirm_dangerous);
        assert_eq!(config.updates.release_url, "file:///tmp/{app}.json");
        assert_eq!(get(&paths, "app_dirs").unwrap().as_deref(), Some(r#"["/Applications", "~/Apps"]"#));
        assert_eq!(get(&paths, "concurrency.global").unwrap().as_deref(), Some("5"));
    }

    #[test]
    fn unset_brings_the_default_back() {
        let (_tmp, paths) = temp();
        set(&paths, "apps.photocraft.default_permission", "read").unwrap();
        set(&paths, "apps.photocraft.control_port", "7900").unwrap();
        assert_eq!(load_config(&paths).unwrap().apps[&CraftApp::PhotoCraft].default_permission, Some(PermissionMode::Read));
        let config = unset(&paths, "apps.photocraft.default_permission").unwrap();
        assert_eq!(config.apps[&CraftApp::PhotoCraft].default_permission, None);
        assert_eq!(config.apps[&CraftApp::PhotoCraft].control_port, Some(7900), "the rest stays");
        unset(&paths, "apps.lightcraft.control_port").unwrap();
        unset(&paths, "max_turns").unwrap();
        assert!(unset(&paths, "nema.ga").is_err());
    }

    #[test]
    fn set_accepts_toml_syntax() {
        let (_tmp, paths) = temp();
        set(&paths, "app_dirs", r#"["/A", "/B"]"#).unwrap();
        set(&paths, "install_dir", r#""/Moje Aplikacije""#).unwrap();
        set(&paths, "default_agent", "'codex'").unwrap();
        let config = load_config(&paths).unwrap();
        assert_eq!(config.app_dirs, [PathBuf::from("/A"), PathBuf::from("/B")]);
        assert_eq!(config.install_dir, PathBuf::from("/Moje Aplikacije"));
        assert_eq!(config.default_agent, AgentKind::Codex);
    }

    #[test]
    fn per_app_settings() {
        let (_tmp, paths) = temp();
        set(&paths, "apps.photocraft.control_port", "7979").unwrap();
        set(&paths, "apps.photocraft.default_permission", "dangerous").unwrap();
        set(&paths, "apps.photocraft.automation_write_roots", "/tmp/a,/tmp/b").unwrap();
        let config = load_config(&paths).unwrap();
        let app = config.apps.get(&CraftApp::PhotoCraft).unwrap();
        assert_eq!(app.control_port, Some(7979));
        assert_eq!(app.default_permission, Some(PermissionMode::Dangerous));
        assert_eq!(app.automation_write_roots, [PathBuf::from("/tmp/a"), PathBuf::from("/tmp/b")]);
        assert!(file(&paths).contains("[apps.photocraft]\ncontrol_port = 7979\n"), "{}", file(&paths));
        assert_eq!(get(&paths, "apps.photocraft.control_port").unwrap().as_deref(), Some("7979"));
        assert_eq!(get(&paths, "apps.vectorcraft.control_port").unwrap(), None);
        assert_eq!(get(&paths, "apps.vectorcraft").unwrap(), None);
        assert!(get(&paths, "apps").unwrap().unwrap().contains("[photocraft]"));
    }

    #[test]
    fn invalid_values_are_refused_in_serbian_and_file_stays() {
        let (_tmp, paths) = temp();
        set(&paths, "max_turns", "12").unwrap();
        let before = file(&paths);
        let cases = [
            ("default_permission", "ponekad", "dozvoljene vrednosti: read, standard, auto, dangerous"),
            ("default_agent", "gpt", "dozvoljene vrednosti: claude, codex"),
            ("default_mode", "oba", "dozvoljene vrednosti: per_app, single"),
            ("apps.lightcraft.default_permission", "sve", "dozvoljene vrednosti: read, standard, auto, dangerous"),
            ("confirm_dangerous", "da", "dozvoljene vrednosti: true, false"),
            ("max_turns", "0", "očekuje se ceo broj od 1 do 4294967295"),
            ("concurrency.global", "tri", "očekuje se ceo broj od 1"),
            ("ui.control_port", "70000", "očekuje se ceo broj od 1 do 65535"),
            ("app_dirs", "[1, 2]", "očekuje se lista"),
        ];
        for (key, value, allowed) in cases {
            let e = set(&paths, key, value).unwrap_err();
            let msg = e.to_string();
            assert!(matches!(e, ConfigError::InvalidValue { .. }), "{key}: {e:?}");
            assert!(msg.starts_with(&format!("neispravna vrednost „{value}“ za „{key}“; ")), "{msg}");
            assert!(msg.contains(allowed), "{msg}");
        }
        assert_eq!(file(&paths), before);
    }

    #[test]
    fn unknown_keys_and_apps_are_refused() {
        let (_tmp, paths) = temp();
        let e = set(&paths, "default_permision", "dangerous").unwrap_err();
        assert!(matches!(e, ConfigError::UnknownKey { .. }));
        assert!(e.to_string().contains("nepoznato podešavanje „default_permision“; postoje: app_dirs"), "{e}");
        assert!(e.to_string().contains("apps.<aplikacija>.control_port"), "{e}");
        let e = set(&paths, "apps.illustrator.control_port", "1").unwrap_err();
        assert!(e.to_string().contains("nepoznata aplikacija „illustrator“"), "{e}");
        assert!(e.to_string().contains("vectorcraft, photocraft, lightcraft, designcraft, effectcraft, filmcraft"), "{e}");
        assert!(set(&paths, "apps.vectorcraft.putanja", "/x").is_err());
        assert!(set(&paths, "concurrency", "3").is_err());
        assert!(set(&paths, "", "3").is_err());
        assert!(get(&paths, "nema").is_err());
        assert!(get(&paths, "concurrency").unwrap().unwrap().contains("global = 3"));
    }

    #[test]
    fn set_refuses_to_write_a_file_that_would_not_load() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        // `ui` is a value here, so `ui.control_port` cannot go in it.
        fs::write(paths.config_file(), "ui = 1\n").unwrap();
        let e = set(&paths, "ui.control_port", "8000").unwrap_err();
        assert!(matches!(e, ConfigError::NotATable { .. }), "{e:?}");
        assert_eq!(file(&paths), "ui = 1\n");
    }

    #[test]
    fn set_rechecks_the_whole_file_before_writing() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        // `concurrency` must be a table: the edit itself is fine, the result would not load.
        fs::write(paths.config_file(), "concurrency = 5\n").unwrap();
        let e = set(&paths, "max_turns", "10").unwrap_err();
        assert!(matches!(e, ConfigError::Syntax { .. }), "{e:?}");
        assert_eq!(file(&paths), "concurrency = 5\n");
    }

    #[test]
    fn hand_edited_mistakes_are_reported_with_the_key() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        fs::write(paths.config_file(), "[apps.photocraft]\ndefault_permission = \"svašta\"\n").unwrap();
        let e = load_config(&paths).unwrap_err().to_string();
        assert!(e.contains("config.toml: neispravna vrednost „svašta“ za „apps.photocraft.default_permission“"), "{e}");
        assert!(e.contains("read, standard, auto, dangerous"), "{e}");

        fs::write(paths.config_file(), "[apps.gimp]\ncontrol_port = 1\n").unwrap();
        assert!(load_config(&paths).unwrap_err().to_string().contains("nepoznata aplikacija „gimp“"));

        fs::write(paths.config_file(), "max_turns = \n").unwrap();
        assert!(matches!(load_config(&paths), Err(ConfigError::Syntax { .. })));

        // Fixing the value with `set` works even though the file does not load.
        fs::write(paths.config_file(), "# moj komentar\ndefault_permission = \"svašta\"\n").unwrap();
        set(&paths, "default_permission", "auto").unwrap();
        assert_eq!(file(&paths), "# moj komentar\ndefault_permission = \"auto\"\n");
    }

    #[test]
    fn unknown_settings_in_the_file_are_kept() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        fs::write(paths.config_file(), "buduce_podesavanje = 1\n").unwrap();
        assert_eq!(load_config(&paths).unwrap(), Config::default());
        set(&paths, "max_turns", "9").unwrap();
        assert!(file(&paths).contains("buduce_podesavanje = 1"));
    }

    #[test]
    fn save_merges_into_the_commented_file() {
        let (_tmp, paths) = temp();
        let mut config = load_config(&paths).unwrap();
        config.default_permission = PermissionMode::Dangerous;
        config.concurrency.codex = 4;
        config.apps.insert(CraftApp::VectorCraft, AppConfig { control_port: Some(7981), ..AppConfig::default() });
        save(&paths, &config).unwrap();
        let text = file(&paths);
        assert!(text.contains("(„Dangerously skip permissions“)\ndefault_permission = \"dangerous\"\n"), "{text}");
        assert!(text.contains("# Codex agenata\ncodex = 4\n"), "{text}");
        assert!(text.contains("[apps.vectorcraft]\ncontrol_port = 7981\n"), "{text}");
        assert_eq!(load_config(&paths).unwrap(), config);

        // Unsetting a per-app value removes it; saving the same config changes nothing.
        config.apps.clear();
        save(&paths, &config).unwrap();
        assert!(!file(&paths).contains("control_port = 7981"));
        let before = file(&paths);
        save(&paths, &config).unwrap();
        assert_eq!(file(&paths), before);
        assert_eq!(load_config(&paths).unwrap(), config);
    }

    #[test]
    fn save_keeps_how_unchanged_values_are_written() {
        let (_tmp, paths) = temp();
        paths.ensure_home().unwrap();
        let text = "app_dirs = [\n  '/Applications', # sistem\n  '~/Applications',\n]\nmax_turns = 40\n";
        fs::write(paths.config_file(), text).unwrap();
        let config = load_config(&paths).unwrap();
        save(&paths, &config).unwrap();
        assert!(file(&paths).starts_with(text), "{}", file(&paths));
    }

    /// `KEYS` lists exactly the settings of `Config`.
    #[test]
    fn keys_match_the_config_struct() {
        let mut config = Config::default();
        config.apps.insert(
            CraftApp::FilmCraft,
            AppConfig {
                control_port: Some(1),
                token_file: Some("/t".into()),
                automation_read_roots: vec!["/r".into()],
                automation_write_roots: vec!["/w".into()],
                default_permission: Some(PermissionMode::Read),
                cli_path: Some("/c".into()),
                path: Some("/p.app".into()),
                always_on: true,
            },
        );
        let doc: DocumentMut = toml::to_string(&config).unwrap().parse().unwrap();
        fn leaves(table: &dyn TableLike, prefix: &str, out: &mut Vec<String>) {
            for (k, item) in table.iter() {
                let key = join(prefix, k);
                match item.as_table_like() {
                    Some(t) => leaves(t, &key, out),
                    None => out.push(pattern(&key).unwrap()),
                }
            }
        }
        let mut found = Vec::new();
        leaves(doc.as_table(), "", &mut found);
        found.sort();
        let mut keys: Vec<String> = KEYS.iter().map(|(k, _)| (*k).to_owned()).collect();
        keys.sort();
        assert_eq!(found, keys);
        validate(doc.as_table(), "").unwrap();
    }
}
