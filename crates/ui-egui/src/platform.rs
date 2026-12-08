//! What the window's words depend on the platform for: how a shortcut is written (`⌘N` on a Mac,
//! `Ctrl+N` elsewhere) and what the file manager and the place apps are opened from are called
//! (Finder and the Dock, Explorer and the Start menu). Every such word comes from here, so no
//! screen spells a Mac's key or program on Windows or Linux (a test below reads the sources).

/// The platforms the words differ on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Mac,
    Windows,
    /// Linux and the rest.
    Other,
}

impl Os {
    /// The one this build runs on.
    pub const CURRENT: Os = if cfg!(target_os = "macos") {
        Os::Mac
    } else if cfg!(windows) {
        Os::Windows
    } else {
        Os::Other
    };

    /// The key held with a shortcut's own key (egui's `Modifiers::COMMAND`).
    pub const fn command(self) -> &'static str {
        match self {
            Os::Mac => "⌘",
            Os::Windows | Os::Other => "Ctrl",
        }
    }

    /// A shortcut as a key cap shows it: `⌘N`, `Ctrl+N`.
    pub fn keys(self, key: &str) -> String {
        match self {
            Os::Mac => format!("{}{key}", self.command()),
            Os::Windows | Os::Other => format!("{}+{key}", self.command()),
        }
    }

    /// A shortcut whose key has a name, as a sentence says it: `⌘ Enter`, `Ctrl+Enter`.
    pub fn keys_named(self, key: &str) -> String {
        match self {
            Os::Mac => format!("{} {key}", self.command()),
            Os::Windows | Os::Other => format!("{}+{key}", self.command()),
        }
    }

    /// The program that shows files and folders.
    pub const fn file_manager(self) -> &'static str {
        match self {
            Os::Mac => "Finder",
            Os::Windows => "Explorer",
            Os::Other => "the file manager",
        }
    }

    /// The computer the window runs on, as a sentence names it.
    pub const fn this_computer(self) -> &'static str {
        match self {
            Os::Mac => "this Mac",
            Os::Windows => "this PC",
            Os::Other => "this computer",
        }
    }

    /// Where a person opens an app from, beside the file manager.
    pub const fn launcher(self) -> &'static str {
        match self {
            Os::Mac => "the Dock",
            Os::Windows => "the Start menu",
            Os::Other => "the desktop's menu",
        }
    }
}

/// The Enter key on a key cap.
pub const ENTER_CAP: &str = "↵";

/// `⌘N` / `Ctrl+N` on this platform.
pub fn keys(key: &str) -> String {
    Os::CURRENT.keys(key)
}

/// `⌘ Enter` / `Ctrl+Enter` on this platform.
pub fn keys_named(key: &str) -> String {
    Os::CURRENT.keys_named(key)
}

/// The composer's "send" as a sentence says it ([`keys_named`] of Enter, as a constant).
pub const SEND_KEYS: &str = match Os::CURRENT {
    Os::Mac => "⌘ Enter",
    Os::Windows | Os::Other => "Ctrl+Enter",
};

/// The caps of a shortcut with Enter: `["⌘", "↵"]`.
pub const fn enter_caps() -> [&'static str; 2] {
    [Os::CURRENT.command(), ENTER_CAP]
}

/// "Finder", "Explorer" or "the file manager".
pub const fn file_manager() -> &'static str {
    Os::CURRENT.file_manager()
}

/// "this Mac", "this PC" or "this computer".
pub const fn this_computer() -> &'static str {
    Os::CURRENT.this_computer()
}

/// `Show in Finder`: `verb` with the file manager's name ("Show", "Open", "Reveal").
pub fn in_file_manager(verb: &str) -> String {
    format!("{verb} in {}", file_manager())
}

/// `the Dock or Finder` (`joined` is "or" or "and"): where an app is opened from by hand.
pub fn launchers(joined: &str) -> String {
    format!("{} {joined} {}", Os::CURRENT.launcher(), file_manager())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_platform_has_its_own_words() {
        assert_eq!((Os::Mac.keys("N"), Os::Windows.keys("N"), Os::Other.keys("N")), ("⌘N".to_owned(), "Ctrl+N".to_owned(), "Ctrl+N".to_owned()));
        assert_eq!((Os::Mac.keys_named("Enter"), Os::Windows.keys_named("Enter")), ("⌘ Enter".to_owned(), "Ctrl+Enter".to_owned()));
        assert_eq!((Os::Mac.file_manager(), Os::Windows.file_manager(), Os::Other.file_manager()), ("Finder", "Explorer", "the file manager"));
        assert_eq!((Os::Mac.launcher(), Os::Windows.launcher(), Os::Other.launcher()), ("the Dock", "the Start menu", "the desktop's menu"));
        assert_eq!((Os::Mac.this_computer(), Os::Windows.this_computer(), Os::Other.this_computer()), ("this Mac", "this PC", "this computer"));
        assert_eq!(this_computer(), Os::CURRENT.this_computer());
        // On this machine.
        assert_eq!(keys("K"), Os::CURRENT.keys("K"));
        assert_eq!(in_file_manager("Show"), format!("Show in {}", Os::CURRENT.file_manager()));
        assert_eq!(launchers("or"), format!("{} or {}", Os::CURRENT.launcher(), Os::CURRENT.file_manager()));
        assert_eq!(enter_caps(), [Os::CURRENT.command(), "↵"]);
        assert_eq!(SEND_KEYS, keys_named("Enter"));
    }

    /// No screen writes a Mac's key, its file manager or "this Mac" itself: outside this file the
    /// sources have none of them in their code (comments may speak of them).
    #[test]
    fn no_other_file_spells_a_macs_key_or_finder() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/craftcrew-app/src");
        let mut found = Vec::new();
        let mut files = 0;
        for dir in [src, app] {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_none_or(|e| e != "rs") || path.file_name().is_some_and(|n| n == "platform.rs") {
                    continue;
                }
                files += 1;
                for (n, line) in std::fs::read_to_string(&path).unwrap().lines().enumerate() {
                    // The code of the line: what is before a comment.
                    let code = line.split("//").next().unwrap_or_default();
                    if code.contains('⌘') || code.contains("Finder") || code.contains("this Mac") {
                        found.push(format!("{}:{}: {}", path.display(), n + 1, line.trim()));
                    }
                }
            }
        }
        assert!(files > 20, "the sources were read: {files}");
        assert!(found.is_empty(), "these belong in platform.rs:\n{}", found.join("\n"));
    }
}
