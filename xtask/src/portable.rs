//! `cargo xtask bundle --windows` / `--linux`: CraftCrew for 64-bit Windows and Linux, as a folder
//! with both programs (`target/<os>/CraftCrew/`) and, with `--dist`, a package in `dist/`.
//!
//! - **Windows:** `craftcrew-app.exe` (with its icon, see `apps/craftcrew-app/build.rs`; it carries
//!   the CLI and starts its daemon itself), `craftcrew.exe` (the CLI for a Command Prompt) and a
//!   README → `dist/CraftCrew-windows-x64.zip`, and with makensis the installer
//!   `dist/CraftCrew-windows-x64-setup.exe` (`packaging/windows/installer.nsi`). From a Mac or Linux machine
//!   it is cross-built with MinGW-w64 (`brew install mingw-w64`, `apt install mingw-w64`; `rustup
//!   target add x86_64-pc-windows-gnu`); on Windows with the usual toolchain.
//!   With `CRAFTCREW_WINDOWS_CERT` (a code signing certificate, `.pfx`) the programs, the
//!   installer and its uninstaller are signed (Authenticode, `osslsigncode`), so Windows names the
//!   publisher instead of "Unknown publisher" (see [`Signer`]).
//! - **Linux:** `craftcrew-app`, `craftcrew`, a menu entry with the icon, `install.sh` (into
//!   `~/.local`) and a README → `dist/CraftCrew-linux-x64.tar.gz`. From a Mac (or Linux on ARM) it
//!   is cross-built with zig (`brew install zig`, `cargo install cargo-zigbuild`; `rustup target
//!   add x86_64-unknown-linux-gnu`) against glibc 2.31, so it runs on Ubuntu 20.04 and newer; on
//!   Linux x86_64 with plain `cargo build`. The programs need only glibc: OpenSSL is built in and
//!   the window loads X11/Wayland and OpenGL/Vulkan when it starts.

use std::path::{Path, PathBuf};

use crate::bundle::{BINARIES, sums};

/// The Windows target a Mac or Linux machine cross-builds for.
const WINDOWS_TARGET: &str = "x86_64-pc-windows-gnu";

/// The MinGW-w64 C compiler and linker for [`WINDOWS_TARGET`].
const MINGW_GCC: &str = "x86_64-w64-mingw32-gcc";

/// The Linux target, and the glibc the cross-build links against (Ubuntu 20.04 has 2.31).
const LINUX_TARGET: &str = "x86_64-unknown-linux-gnu";
const LINUX_GLIBC: &str = "2.31";

/// What the zip holds next to the programs.
const WINDOWS_README: &str = "CraftCrew for Windows (64-bit)

1. Open craftcrew-app.exe (from the Start menu after CraftCrew-windows-x64-setup.exe, or from
   this folder). It starts its daemon by itself and stops it when you close the window. Until the
   app is signed and known to Windows, SmartScreen may say it protected your PC: More info > Run
   anyway.
2. craftcrew.exe is the command line (craftcrew --help). The installer puts its folder on PATH,
   so `craftcrew` works in a new Command Prompt; with the zip, add this folder to PATH yourself.
3. Install Claude Code and/or Codex and sign in to each once (claude auth login, codex login),
   then open CraftCrew again. Settings > Agents shows what it found.

The ArtCraft apps are installed from the Updates or Apps screen with their official
installers, as from getartcraft.com: Program Files, the Start menu and Settings > Apps.
";

const LINUX_README: &str = "CraftCrew for Linux (64-bit, x86_64; Ubuntu 20.04 or newer)

1. Unpack it wherever you like: tar -xzf CraftCrew-linux-x64.tar.gz
2. Run ./CraftCrew/install.sh: it copies craftcrew-app and craftcrew to ~/.local/bin and adds
   CraftCrew to the app menu. Or run ./CraftCrew/craftcrew-app from the folder; keep both
   programs side by side, the window starts the daemon through craftcrew.
3. craftcrew is the command line (craftcrew --help).

The ArtCraft apps are installed from the Apps screen or with `craftcrew install <app>` (into
~/.craftcrew/apps). Claude Code, Codex and Gemini (Google's Antigravity CLI, agy) are installed
and signed in to on their own. Quitting an app cleanly when it has no control channel uses
wmctrl (sudo apt install wmctrl).
";

/// The menu entry; `install.sh` points `Exec` at the installed program.
const LINUX_DESKTOP: &str = "[Desktop Entry]
Type=Application
Name=CraftCrew
Comment=One window for the ArtCraft apps, Claude Code, Codex and Gemini
Exec=craftcrew-app
Icon=craftcrew
Terminal=false
Categories=Graphics;Development;
";

const LINUX_INSTALL: &str = r#"#!/bin/sh
# Put CraftCrew into ~/.local: both programs in ~/.local/bin, the menu entry and its icon.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
bin="$HOME/.local/bin"
apps="$HOME/.local/share/applications"
icons="$HOME/.local/share/icons/hicolor/256x256/apps"
mkdir -p "$bin" "$apps" "$icons"
cp -f "$here/craftcrew" "$here/craftcrew-app" "$bin/"
cp -f "$here/craftcrew.png" "$icons/craftcrew.png"
sed "s|^Exec=.*|Exec=$bin/craftcrew-app|" "$here/craftcrew.desktop" >"$apps/craftcrew.desktop"
echo "CraftCrew is in $bin: open it from the app menu, or run craftcrew-app."
case ":$PATH:" in
*":$bin:"*) ;;
*) echo "Add $bin to PATH to type craftcrew anywhere." ;;
esac
"#;

/// `target/windows/CraftCrew/` (and with `dist`, `dist/CraftCrew-windows-x64.zip`).
pub fn windows(root: &Path, dist: bool) -> Result<(), String> {
    let bins = if cfg!(windows) {
        let mut build = crate::cargo()?;
        build.args(["build", "--release", "-p", "craftcrew", "-p", "craftcrew-app"]);
        crate::run(build, "cargo build --release")?;
        root.join("target/release")
    } else {
        target_installed(WINDOWS_TARGET)?;
        if std::process::Command::new(MINGW_GCC).arg("--version").output().is_err() {
            return Err(format!(
                "{MINGW_GCC} was not found: install MinGW-w64 (`brew install mingw-w64` on a Mac, `sudo apt install mingw-w64` on Ubuntu)"
            ));
        }
        let mut build = crate::cargo()?;
        build.args(["build", "--release", "-p", "craftcrew", "-p", "craftcrew-app", "--target", WINDOWS_TARGET]);
        crate::run(build, &format!("cargo build --release --target {WINDOWS_TARGET}"))?;
        root.join("target").join(WINDOWS_TARGET).join("release")
    };
    let folder = fresh(&root.join("target/windows/CraftCrew"))?;
    let signer = Signer::from_env(&root.join("target/windows"))?;
    for bin in BINARIES {
        let exe = folder.join(format!("{bin}.exe"));
        copy(&bins.join(format!("{bin}.exe")), &exe)?;
        if let Some(signer) = &signer {
            signer.sign(&exe)?;
        }
    }
    if signer.is_none() {
        println!("Not signed (no CRAFTCREW_WINDOWS_CERT): Windows will say \"Unknown publisher\".");
    }
    // Windows line ends, for Notepad.
    write(&folder.join("README.txt"), &WINDOWS_README.replace('\n', "\r\n"))?;
    println!("{}", folder.display());
    if !dist {
        println!("Copy the folder to a Windows machine and open craftcrew-app.exe.");
        return Ok(());
    }
    let zip = package(root, "CraftCrew-windows-x64.zip")?;
    let (parent, zip_s) = (root.join("target/windows"), zip.display().to_string());
    let mut cmd = if cfg!(windows) {
        // Windows 10 and 11 come with bsdtar, which writes zips.
        let mut c = std::process::Command::new("tar");
        c.args(["-a", "-c", "-f", &zip_s, "CraftCrew"]);
        c
    } else {
        let mut c = std::process::Command::new("zip");
        c.args(["-q", "-r", "-X", &zip_s, "CraftCrew"]);
        c
    };
    cmd.current_dir(&parent);
    crate::run(cmd, &format!("zip {zip_s}"))?;
    installer(root, &folder, signer.as_ref())?;
    finish(root, &zip)
}

/// Authenticode signing with `osslsigncode` (`brew install osslsigncode`, `apt install
/// osslsigncode`), SHA-256 with an RFC 3161 timestamp, from a Mac or Linux machine:
/// - `CRAFTCREW_WINDOWS_CERT`: the code signing certificate with its key, a `.pfx` / `.p12`;
/// - `CRAFTCREW_WINDOWS_CERT_PASSWORD`: its password (given to `osslsigncode` in a file, not on
///   its command line);
/// - `CRAFTCREW_WINDOWS_TIMESTAMP`: the timestamp server (`http://timestamp.digicert.com`; empty
///   for none, which makes the signature end with the certificate).
///
/// One script, `target/windows/sign.sh <file>`, signs in place: the programs, the installer, and
/// (through makensis' `!uninstfinalize`) the uninstaller inside it.
pub struct Signer {
    script: PathBuf,
    /// The password's file; both are removed when the bundle is done.
    pass: PathBuf,
}

impl Drop for Signer {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.pass);
        let _ = std::fs::remove_file(&self.script);
    }
}

impl Signer {
    fn from_env(work: &Path) -> Result<Option<Self>, String> {
        let Some(cert) = std::env::var_os("CRAFTCREW_WINDOWS_CERT").filter(|v| !v.is_empty()).map(PathBuf::from) else { return Ok(None) };
        if cfg!(windows) {
            return Err("CRAFTCREW_WINDOWS_CERT: sign on a Mac or Linux machine (osslsigncode), or with signtool on Windows".into());
        }
        if !cert.is_file() {
            return Err(format!("CRAFTCREW_WINDOWS_CERT: {} is not there", cert.display()));
        }
        if std::process::Command::new("osslsigncode").arg("--version").output().is_err() {
            return Err("osslsigncode was not found: `brew install osslsigncode` (Ubuntu: `sudo apt install osslsigncode`)".into());
        }
        std::fs::create_dir_all(work).map_err(|e| format!("{}: {e}", work.display()))?;
        let pass = work.join("sign.pass");
        write(&pass, &std::env::var("CRAFTCREW_WINDOWS_CERT_PASSWORD").unwrap_or_default())?;
        private(&pass)?;
        let timestamp = std::env::var("CRAFTCREW_WINDOWS_TIMESTAMP").unwrap_or_else(|_| "http://timestamp.digicert.com".into());
        let stamp = if timestamp.is_empty() { String::new() } else { format!(" -ts {}", quote(&timestamp)) };
        let script = work.join("sign.sh");
        write(
            &script,
            &format!(
                "#!/bin/sh
# Signs $1 in place (written by `cargo xtask bundle --windows`).
set -eu
osslsigncode sign -pkcs12 {cert} -readpass {pass} -h sha256 -n CraftCrew -i https://github.com/mmuminovic/craftcrew{stamp} -in \"$1\" -out \"$1.signed\" >/dev/null
mv -f \"$1.signed\" \"$1\"
",
                cert = quote(&cert.display().to_string()),
                pass = quote(&pass.display().to_string()),
            ),
        )?;
        executable(&script)?;
        Ok(Some(Self { script, pass }))
    }

    fn sign(&self, file: &Path) -> Result<(), String> {
        let mut cmd = std::process::Command::new(&self.script);
        cmd.arg(file);
        crate::run(cmd, &format!("osslsigncode sign {}", file.display()))
    }
}

/// `text` in single quotes for `sh`.
fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

#[cfg(unix)]
fn private(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(not(unix))]
fn private(_path: &Path) -> Result<(), String> {
    Ok(())
}

/// `target/linux/CraftCrew/` (and with `dist`, `dist/CraftCrew-linux-x64.tar.gz`).
pub fn linux(root: &Path, dist: bool) -> Result<(), String> {
    if cfg!(windows) {
        return Err("the Linux package is built on macOS or Linux (it needs file modes Windows does not keep)".into());
    }
    let bins = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        let mut build = crate::cargo()?;
        build.args(["build", "--release", "-p", "craftcrew", "-p", "craftcrew-app"]);
        crate::run(build, "cargo build --release")?;
        root.join("target/release")
    } else {
        target_installed(LINUX_TARGET)?;
        if std::process::Command::new("zig").arg("version").output().is_err() {
            return Err("zig was not found: install it (`brew install zig` on a Mac), it links the Linux programs".into());
        }
        let has_zigbuild = crate::cargo()?.args(["zigbuild", "--help"]).output().is_ok_and(|o| o.status.success());
        if !has_zigbuild {
            return Err("cargo-zigbuild was not found: `cargo install cargo-zigbuild`".into());
        }
        let target = format!("{LINUX_TARGET}.{LINUX_GLIBC}");
        let mut build = crate::cargo()?;
        build.args(["zigbuild", "--release", "-p", "craftcrew", "-p", "craftcrew-app", "--target", &target]);
        crate::run(build, &format!("cargo zigbuild --release --target {target}"))?;
        root.join("target").join(LINUX_TARGET).join("release")
    };
    let folder = fresh(&root.join("target/linux/CraftCrew"))?;
    for bin in BINARIES {
        copy(&bins.join(bin), &folder.join(bin))?;
    }
    copy(&root.join("assets/icon-256.png"), &folder.join("craftcrew.png"))?;
    write(&folder.join("craftcrew.desktop"), LINUX_DESKTOP)?;
    write(&folder.join("README.txt"), LINUX_README)?;
    let install = folder.join("install.sh");
    write(&install, LINUX_INSTALL)?;
    executable(&install)?;
    println!("{}", folder.display());
    if !dist {
        println!("Copy the folder to a Linux machine and run install.sh, or craftcrew-app.");
        return Ok(());
    }
    let tarball = package(root, "CraftCrew-linux-x64.tar.gz")?;
    let tarball_s = tarball.display().to_string();
    let mut cmd = std::process::Command::new("tar");
    cmd.args(["-czf", &tarball_s, "CraftCrew"]).current_dir(root.join("target/linux"));
    // macOS tar would add AppleDouble `._` files for extended attributes.
    cmd.env("COPYFILE_DISABLE", "1");
    crate::run(cmd, &format!("tar -czf {tarball_s}"))?;
    finish(root, &tarball)
}

/// `dist/CraftCrew-windows-x64-setup.exe` from `folder`, with makensis (signed with `signer`, its
/// uninstaller too); without makensis, how to get it.
fn installer(root: &Path, folder: &Path, signer: Option<&Signer>) -> Result<(), String> {
    if std::process::Command::new("makensis").arg("-VERSION").output().is_err() {
        println!("No installer: makensis was not found (`brew install makensis`, `sudo apt install nsis`).");
        return Ok(());
    }
    let setup = package(root, "CraftCrew-windows-x64-setup.exe")?;
    let mut cmd = std::process::Command::new("makensis");
    cmd.arg("-V2")
        .arg(format!("-DVERSION={}", env!("CARGO_PKG_VERSION")))
        .arg(format!("-DSRC={}", folder.display()))
        .arg(format!("-DICON={}", root.join("assets/CraftCrew.ico").display()))
        .arg(format!("-DOUT={}", setup.display()));
    if let Some(signer) = signer {
        cmd.arg(format!("-DSIGN={}", signer.script.display()));
    }
    cmd.arg(root.join("packaging/windows/installer.nsi"));
    crate::run(cmd, &format!("makensis {}", setup.display()))?;
    if let Some(signer) = signer {
        signer.sign(&setup)?;
    }
    println!("{}", setup.display());
    Ok(())
}

/// The Rust target is installed.
fn target_installed(target: &str) -> Result<(), String> {
    let installed = std::process::Command::new("rustup").args(["target", "list", "--installed"]).output().map_err(|e| format!("rustup: {e}"))?;
    if String::from_utf8_lossy(&installed.stdout).lines().any(|l| l.trim() == target) {
        Ok(())
    } else {
        Err(format!("the Rust target {target} is missing: `rustup target add {target}`"))
    }
}

/// `folder`, empty.
fn fresh(folder: &Path) -> Result<PathBuf, String> {
    if folder.exists() {
        std::fs::remove_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    Ok(folder.to_path_buf())
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::copy(from, to).map(drop).map_err(|e| format!("{} → {}: {e}", from.display(), to.display()))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(unix)]
fn executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(not(unix))]
fn executable(_path: &Path) -> Result<(), String> {
    Ok(())
}

/// `dist/<name>`, with an older one removed.
fn package(root: &Path, name: &str) -> Result<PathBuf, String> {
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).map_err(|e| format!("{}: {e}", dist.display()))?;
    let path = dist.join(name);
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(path)
}

/// The sums of everything in `dist/`, and where the package is.
fn finish(root: &Path, package: &Path) -> Result<(), String> {
    let dist = root.join("dist");
    sums(&dist)?;
    println!("{}\n{}", package.display(), dist.join("SHA256SUMS.txt").display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_linux_menu_entry_and_installer() {
        assert!(LINUX_DESKTOP.contains("\nExec=craftcrew-app\n") && LINUX_DESKTOP.contains("\nIcon=craftcrew\n"));
        // install.sh rewrites the Exec line it finds.
        assert!(LINUX_INSTALL.contains(r#"sed "s|^Exec=.*|Exec=$bin/craftcrew-app|""#));
        assert!(LINUX_INSTALL.starts_with("#!/bin/sh\n"));
        for bin in BINARIES {
            assert!(LINUX_INSTALL.contains(&format!("\"$here/{bin}\"")), "{bin}");
        }
    }
}
