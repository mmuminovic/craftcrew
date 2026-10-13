//! The permission options every command that starts a task takes (`#[command(flatten)]`).
//!
//! `--permissions <mode>`, `--read-only` (= `read`) and `--dangerously-skip-permissions` (alias
//! `--yolo`, = `dangerous`) exclude each other. The CLI never asks before a dangerous run: the
//! user typed the flag (`confirm_dangerous` is for the desktop app only).

use clap::Args;
use craftcrew_proto::PermissionMode;

#[derive(Debug, Clone, Default, PartialEq, Eq, Args)]
pub struct PermissionArgs {
    /// Permission mode for this task: read, standard, auto or dangerous
    #[arg(long = "permissions", value_name = "MODE", value_parser = parse_mode, conflicts_with_all = ["read_only", "dangerously_skip_permissions"])]
    pub permissions: Option<PermissionMode>,

    /// Read only (same as --permissions read)
    #[arg(long = "read-only", conflicts_with = "dangerously_skip_permissions")]
    pub read_only: bool,

    /// Dangerously skip permissions: the agent works without a sandbox and without asking anything (same as --permissions dangerous)
    #[arg(long = "dangerously-skip-permissions", visible_alias = "yolo")]
    pub dangerously_skip_permissions: bool,
}

impl PermissionArgs {
    /// The mode chosen for the task, if any.
    pub fn explicit(&self) -> Option<PermissionMode> {
        if self.dangerously_skip_permissions {
            Some(PermissionMode::Dangerous)
        } else if self.read_only {
            Some(PermissionMode::Read)
        } else {
            self.permissions
        }
    }
}

fn parse_mode(s: &str) -> Result<PermissionMode, String> {
    s.trim().to_ascii_lowercase().parse().map_err(|e: craftcrew_proto::ParseError| e.to_string())
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[derive(Debug, Parser)]
    struct Cli {
        #[command(flatten)]
        permissions: PermissionArgs,
    }

    fn parse(args: &[&str]) -> Result<Option<PermissionMode>, String> {
        Cli::try_parse_from(std::iter::once("craftcrew").chain(args.iter().copied())).map(|c| c.permissions.explicit()).map_err(|e| e.to_string())
    }

    #[test]
    fn every_way_to_choose() {
        assert_eq!(parse(&[]), Ok(None));
        assert_eq!(parse(&["--permissions", "auto"]), Ok(Some(PermissionMode::Auto)));
        assert_eq!(parse(&["--permissions", "Dangerous"]), Ok(Some(PermissionMode::Dangerous)));
        assert_eq!(parse(&["--read-only"]), Ok(Some(PermissionMode::Read)));
        assert_eq!(parse(&["--dangerously-skip-permissions"]), Ok(Some(PermissionMode::Dangerous)));
        assert_eq!(parse(&["--yolo"]), Ok(Some(PermissionMode::Dangerous)));
        assert_eq!(parse(&["--yolo"]), parse(&["--permissions", "dangerous"]));
    }

    #[test]
    fn contradictions_are_errors() {
        for args in [
            &["--yolo", "--read-only"][..],
            &["--dangerously-skip-permissions", "--permissions", "standard"],
            &["--permissions", "dangerous", "--yolo"],
            &["--read-only", "--permissions", "read"],
        ] {
            let err = parse(args).unwrap_err();
            assert!(err.contains("cannot be used with"), "{args:?}: {err}");
        }
        let err = parse(&["--permissions", "all"]).unwrap_err();
        assert!(err.contains("allowed values: read, standard, auto, dangerous"), "{err}");
    }
}
