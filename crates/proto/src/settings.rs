//! How `config.toml` stands: readable or not, and which of its settings CraftCrew does not know
//! (`doctor`, the push [`crate::ipc::Push::Settings`], the answer of `config.set`).

use serde::{Deserialize, Serialize};

/// A setting in `config.toml` that CraftCrew does not know: a typing mistake, or one of another
/// version. It changes nothing; the setting that was meant keeps its default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnknownSetting {
    /// As written in the file, with its tables (`sessions.ask_frist`).
    pub key: String,
    /// The known setting that is closest, when one is close enough to be what was meant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nearest: Option<String>,
}

impl std::fmt::Display for UnknownSetting {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unknown setting \"{}\"", self.key)?;
        match &self.nearest {
            Some(nearest) => write!(f, " (did you mean \"{nearest}\"?)"),
            None => Ok(()),
        }
    }
}

/// The state of `config.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsHealth {
    /// Why the file cannot be used (it does not parse, or a known setting has an invalid value).
    /// While it is so, no task starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Settings in the file that CraftCrew does not know.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown: Vec<UnknownSetting>,
    /// Tasks that wait for the file to be fixed (with `error`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub waiting_tasks: u32,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl SettingsHealth {
    /// Nothing to say: the file is used as it is written.
    pub fn is_ok(&self) -> bool {
        self.error.is_none() && self.unknown.is_empty()
    }

    /// What is wrong, one line each, for a person.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(error) = &self.error {
            let waiting = match self.waiting_tasks {
                0 => "no task starts until it is fixed".to_owned(),
                1 => "1 task waits until it is fixed".to_owned(),
                n => format!("{n} tasks wait until it is fixed"),
            };
            lines.push(format!("the settings cannot be used: {error}; {waiting}"));
        }
        lines.extend(self.unknown.iter().map(|u| format!("{u}: it changes nothing")));
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_wrong_is_said_in_lines() {
        assert!(SettingsHealth::default().is_ok());
        assert!(SettingsHealth::default().lines().is_empty());
        assert_eq!(serde_json::to_string(&SettingsHealth::default()).unwrap(), "{}");
        let health = SettingsHealth {
            error: Some("/h/config.toml is not valid: expected `=`".into()),
            unknown: vec![
                UnknownSetting { key: "default_permision".into(), nearest: Some("default_permission".into()) },
                UnknownSetting { key: "zzz".into(), nearest: None },
            ],
            waiting_tasks: 2,
        };
        assert!(!health.is_ok());
        assert_eq!(
            health.lines(),
            [
                "the settings cannot be used: /h/config.toml is not valid: expected `=`; 2 tasks wait until it is fixed",
                "unknown setting \"default_permision\" (did you mean \"default_permission\"?): it changes nothing",
                "unknown setting \"zzz\": it changes nothing",
            ]
        );
        let back: SettingsHealth = serde_json::from_str(&serde_json::to_string(&health).unwrap()).unwrap();
        assert_eq!(back, health);
    }
}
