//! Files only the user may read: 0600 in 0700 folders on Unix. On Windows the folders under
//! `%USERPROFILE%` are the user's own already; no ACL is set.

use std::fs::{DirBuilder, File, OpenOptions};
use std::path::Path;

/// Create `dir` and its parents (0700 on Unix).
pub(crate) fn create_dir(dir: &Path) -> std::io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(dir)
}

/// Open `path` for writing from the start, created 0600 on Unix.
pub(crate) fn open_for_writing(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    options.open(path)
}

/// Make an open file 0600 again (the mode at creation does not touch a file that existed).
pub(crate) fn restrict(file: &File) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(windows)]
    let _ = file;
    Ok(())
}
