//! `orkestar-proto` (L0): the types every Orkestar crate and process agrees on.
//!
//! Agent kinds, permission modes, task states, agent events, ArtCraft app identifiers and the
//! messages exchanged between `ork`, the desktop app and `ork daemon` over the local socket.
//! Plain data only (serde), no I/O, so the thin UI can depend on it.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A value that is not one of an enum's names.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("nepoznata vrednost „{value}“ za {what}; dozvoljene vrednosti: {}", .allowed.join(", "))]
pub struct ParseError {
    /// What was being parsed, in Serbian (`"agent"`, `"režim dozvola"`, …).
    pub what: &'static str,
    pub value: String,
    pub allowed: &'static [&'static str],
}

/// Defines a fieldless enum whose variants have one fixed name each, used everywhere: serde
/// (config, IPC), `Display` / `FromStr` (CLI) and `NAMES` (help and error messages).
macro_rules! named_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident ($what:literal) {
            $( $(#[$vmeta:meta])* $variant:ident = $str:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $vis enum $name {
            $( $(#[$vmeta])* $variant, )+
        }

        impl $name {
            /// Every variant, in declaration order.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];
            /// The names of `ALL`, as they appear in config files, the CLI and IPC.
            pub const NAMES: &'static [&'static str] = &[$($str),+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $str,)+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = ParseError;

            fn from_str(s: &str) -> Result<Self, ParseError> {
                match s {
                    $($str => Ok(Self::$variant),)+
                    _ => Err(ParseError { what: $what, value: s.to_owned(), allowed: Self::NAMES }),
                }
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let s = String::deserialize(deserializer)?;
                s.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

named_enum! {
    /// Which coding agent runs a task (a local CLI on the user's subscription, never an API).
    pub enum AgentKind ("agent") {
        /// Claude Code: `claude`, signed in with claude.ai (Pro/Max).
        Claude = "claude",
        /// Codex: `codex`, signed in with ChatGPT (Plus/Pro).
        Codex = "codex",
    }
}

named_enum! {
    /// How much an agent may do, both in its own sandbox and in the apps (Orkestar MCP hub).
    #[derive(Default)]
    pub enum PermissionMode ("režim dozvola") {
        /// Read only: inspect, screenshots, command lists.
        Read = "read",
        /// All commands; risky ones ask the user.
        #[default]
        Standard = "standard",
        /// All commands; risky ones are refused without asking.
        Auto = "auto",
        /// "Dangerously skip permissions": everything allowed, nothing asked.
        Dangerous = "dangerous",
    }
}

named_enum! {
    /// An official ArtCraft app.
    pub enum CraftApp ("aplikacija") {
        VectorCraft = "vectorcraft",
        PhotoCraft = "photocraft",
        LightCraft = "lightcraft",
        DesignCraft = "designcraft",
        EffectCraft = "effectcraft",
        FilmCraft = "filmcraft",
    }
}

named_enum! {
    /// How a prompt is spread over the chosen apps.
    #[derive(Default)]
    pub enum RunMode ("način rada") {
        /// One agent per app, all working at once.
        #[default]
        PerApp = "per_app",
        /// One agent gets the tools of every chosen app.
        Single = "single",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trips<T>(all: &[T], names: &[&str])
    where
        T: Copy + PartialEq + fmt::Debug + fmt::Display + FromStr<Err = ParseError> + Serialize + for<'de> Deserialize<'de>,
    {
        assert_eq!(all.len(), names.len());
        for (v, name) in all.iter().zip(names) {
            assert_eq!(v.to_string(), *name);
            assert_eq!(name.parse::<T>().unwrap(), *v);
            let json = serde_json::to_string(v).unwrap();
            assert_eq!(json, format!("\"{name}\""));
            assert_eq!(serde_json::from_str::<T>(&json).unwrap(), *v);
        }
    }

    #[test]
    fn names_round_trip() {
        round_trips(AgentKind::ALL, &["claude", "codex"]);
        round_trips(PermissionMode::ALL, &["read", "standard", "auto", "dangerous"]);
        round_trips(CraftApp::ALL, &["vectorcraft", "photocraft", "lightcraft", "designcraft", "effectcraft", "filmcraft"]);
        round_trips(RunMode::ALL, &["per_app", "single"]);
    }

    #[test]
    fn unknown_name_lists_allowed_values_in_serbian() {
        let e = "sometimes".parse::<PermissionMode>().unwrap_err();
        assert_eq!(e.to_string(), "nepoznata vrednost „sometimes“ za režim dozvola; dozvoljene vrednosti: read, standard, auto, dangerous");
        let e = serde_json::from_str::<CraftApp>("\"VectorCraft\"").unwrap_err();
        assert!(e.to_string().contains("dozvoljene vrednosti: vectorcraft, photocraft"), "{e}");
    }

    #[test]
    fn defaults() {
        assert_eq!(PermissionMode::default(), PermissionMode::Standard);
        assert_eq!(RunMode::default(), RunMode::PerApp);
    }
}
