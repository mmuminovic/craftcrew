//! The methods every daemon answers. Later tasks add theirs to the same [`Registry`].

use orkestar_core::config;
use orkestar_core::db::now_ms;
use orkestar_proto::ipc::{DaemonStatus, HELLO, Hello, HelloReply, PROTOCOL_VERSION};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::{Daemon, Registry, VERSION};

/// Typed params; `null` counts as `{}`.
fn params<T: DeserializeOwned>(method: &str, params: Value) -> Result<T, String> {
    let params = if params.is_null() { json!({}) } else { params };
    serde_json::from_value(params).map_err(|e| format!("neispravni parametri za {method}: {e}"))
}

#[derive(Deserialize)]
struct Key {
    key: String,
}

#[derive(Deserialize)]
struct KeyValue {
    key: String,
    value: String,
}

/// `hello`, `status`, `config.path`, `config.get`, `config.set`, `shutdown`.
pub fn builtin() -> Registry {
    let mut r = Registry::new();
    r.add(HELLO, |_, ctx, p| {
        let hello: Hello = params(HELLO, p)?;
        if hello.protocol != PROTOCOL_VERSION {
            return Err(format!(
                "klijent „{}“ govori protokol {}, a daemon {PROTOCOL_VERSION}; zaustavi daemon sa `ork daemon --stop`",
                hello.client, hello.protocol
            ));
        }
        log::debug!("veza {}: {}", ctx.connection, hello.client);
        to_value(HelloReply { protocol: PROTOCOL_VERSION, version: VERSION.to_owned(), pid: std::process::id() })
    });
    r.add("status", |d, _, _| status(d));
    r.add("config.path", |d, _, _| {
        let path = config::init(&d.paths).map_err(|e| e.to_string())?;
        Ok(json!({"path": path}))
    });
    r.add("config.get", |d, _, p| {
        let Key { key } = params("config.get", p)?;
        let value = config::get(&d.paths, &key).map_err(|e| e.to_string())?;
        Ok(json!({"value": value}))
    });
    r.add("config.set", |d, _, p| {
        let KeyValue { key, value } = params("config.set", p)?;
        let _guard = d.config_lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        config::set(&d.paths, &key, &value).map_err(|e| e.to_string())?;
        let shown = config::get(&d.paths, &key).map_err(|e| e.to_string())?;
        log::info!("config.set {key} = {}", shown.as_deref().unwrap_or(""));
        Ok(json!({"value": shown}))
    });
    r.add("shutdown", |_, ctx, _| {
        log::info!("zaustavljanje na zahtev (veza {})", ctx.connection);
        ctx.stop_after_reply();
        Ok(json!({"stopping": true}))
    });
    r
}

fn status(d: &Daemon) -> Result<Value, String> {
    to_value(DaemonStatus {
        pid: std::process::id(),
        version: VERSION.to_owned(),
        protocol: PROTOCOL_VERSION,
        started_at: d.started_at,
        uptime_ms: now_ms() - d.started_at,
        socket: d.paths.socket().display().to_string(),
        home: d.paths.home().display().to_string(),
        workspace: d.paths.workspace().display().to_string(),
        connections: d.server.connections(),
        subscribers: d.server.subscribers(),
        methods: d.methods().to_vec(),
    })
}

fn to_value<T: serde::Serialize>(value: T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}
