//! The permission options every command that starts a task takes (`#[command(flatten)]`).
//!
//! `--permissions <režim>`, `--read-only` (= `read`) and `--dangerously-skip-permissions` (alias
//! `--yolo`, = `dangerous`) exclude each other. The CLI never asks before a dangerous run: the
//! user typed the flag (`confirm_dangerous` is for the desktop app only).

use clap::Args;
use orkestar_proto::PermissionMode;

#[derive(Debug, Clone, Default, PartialEq, Eq, Args)]
pub struct PermissionArgs {
    /// Režim dozvola za ovaj zadatak: read, standard, auto ili dangerous
    #[arg(long = "permissions", value_name = "REŽIM", value_parser = parse_mode, conflicts_with_all = ["read_only", "dangerously_skip_permissions"])]
    pub permissions: Option<PermissionMode>,

    /// Samo čitanje (isto što i --permissions read)
    #[arg(long = "read-only", conflicts_with = "dangerously_skip_permissions")]
    pub read_only: bool,

    /// Dangerously skip permissions: agent radi bez sandbox-a i bez ikakvog pitanja (isto što i --permissions dangerous)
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
    s.trim().to_ascii_lowercase().parse().map_err(|e: orkestar_proto::ParseError| e.to_string())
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
        Cli::try_parse_from(std::iter::once("ork").chain(args.iter().copied())).map(|c| c.permissions.explicit()).map_err(|e| e.to_string())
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
        let err = parse(&["--permissions", "sve"]).unwrap_err();
        assert!(err.contains("dozvoljene vrednosti: read, standard, auto, dangerous"), "{err}");
    }
}
