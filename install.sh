#!/bin/sh
# CraftCrew installer for macOS.
#
#   curl -fsSL https://raw.githubusercontent.com/mmuminovic/craftcrew/main/install.sh | sh
#
# It builds CraftCrew from source (Rust is installed with rustup if it is missing, after asking),
# puts CraftCrew.app in /Applications (or ~/Applications) and the `craftcrew` command in
# ~/.local/bin. Running it again updates CraftCrew. Nothing is sent anywhere; your data in
# ~/.craftcrew and ~/CraftCrew is never touched.
#
# Options (after `| sh -s --`):
#   --ref <branch|tag>   what to build (default: main)
#   --app-dir <dir>      where CraftCrew.app goes (default: /Applications, else ~/Applications)
#   --bin-dir <dir>      where the `craftcrew` command goes (default: ~/.local/bin)
#   --mcp                also add CraftCrew to Claude Code (`claude mcp add craftcrew`)
#   --yes                do not ask (installs Rust when missing)
#   --uninstall          remove CraftCrew.app and the command (your data stays)
#
# Environment: CRAFTCREW_REPO (git URL to build from), CRAFTCREW_SRC (where the source is kept).

set -eu

REPO="${CRAFTCREW_REPO:-https://github.com/mmuminovic/craftcrew.git}"
REF="main"
APP_DIR=""
BIN_DIR="${HOME}/.local/bin"
MCP=0
YES=0
UNINSTALL=0

say() { printf '\033[1m==>\033[0m %s\n' "$*"; }
warn() { printf '\033[33mwarning:\033[0m %s\n' "$*" >&2; }
die() {
	printf '\033[31merror:\033[0m %s\n' "$*" >&2
	exit 1
}

while [ $# -gt 0 ]; do
	case "$1" in
	--ref) REF="${2:?--ref needs a value}"; shift 2 ;;
	--app-dir) APP_DIR="${2:?--app-dir needs a folder}"; shift 2 ;;
	--bin-dir) BIN_DIR="${2:?--bin-dir needs a folder}"; shift 2 ;;
	--mcp) MCP=1; shift ;;
	--yes | -y) YES=1; shift ;;
	--uninstall) UNINSTALL=1; shift ;;
	-h | --help)
		cat <<'USAGE'
Usage: install.sh [--ref <branch|tag>] [--app-dir <dir>] [--bin-dir <dir>] [--mcp] [--yes] [--uninstall]

  --ref <branch|tag>   what to build (default: main)
  --app-dir <dir>      where CraftCrew.app goes (default: /Applications, else ~/Applications)
  --bin-dir <dir>      where the `craftcrew` command goes (default: ~/.local/bin)
  --mcp                also add CraftCrew to Claude Code (`claude mcp add craftcrew`)
  --yes                do not ask (installs Rust when missing)
  --uninstall          remove CraftCrew.app and the command (your data stays)
USAGE
		exit 0
		;;
	*) die "unknown option: $1 (see --help)" ;;
	esac
done

# This script builds the Mac app. Linux and Windows have built packages with their own installer.
case "$(uname -s)" in
Darwin) ;;
Linux) die "this installer builds the Mac app. On Linux, download CraftCrew-linux-x64.tar.gz from https://github.com/mmuminovic/craftcrew/releases/latest, unpack it and run ./CraftCrew/install.sh (the same to update)." ;;
*) die "this installer builds the Mac app. On Windows, download CraftCrew-windows-x64-setup.exe from https://github.com/mmuminovic/craftcrew/releases/latest." ;;
esac

if [ -z "$APP_DIR" ]; then
	if [ -w /Applications ]; then APP_DIR="/Applications"; else APP_DIR="${HOME}/Applications"; fi
fi
APP="${APP_DIR}/CraftCrew.app"
BIN="${BIN_DIR}/craftcrew"

# Ask on the terminal even when the script comes through a pipe.
confirm() {
	[ "$YES" -eq 1 ] && return 0
	[ -r /dev/tty ] || return 1
	printf '%s [y/N] ' "$1" >/dev/tty
	read -r answer </dev/tty || return 1
	case "$answer" in y | Y | yes | YES) return 0 ;; *) return 1 ;; esac
}

stop_daemon() {
	if [ -x "$BIN" ]; then "$BIN" daemon --stop >/dev/null 2>&1 || true; fi
}

if [ "$UNINSTALL" -eq 1 ]; then
	stop_daemon
	[ -d "$APP" ] && rm -rf "$APP" && say "removed $APP"
	[ -L "$BIN" ] || [ -f "$BIN" ] && rm -f "$BIN" && say "removed $BIN"
	# Only the Claude Code entry this installer added (`--mcp`: it runs this very command).
	if command -v claude >/dev/null 2>&1 && claude mcp get craftcrew 2>/dev/null | grep -qF "$BIN"; then
		claude mcp remove craftcrew >/dev/null 2>&1 && say "removed the craftcrew MCP server from Claude Code"
	elif command -v claude >/dev/null 2>&1 && claude mcp get craftcrew >/dev/null 2>&1; then
		say "Claude Code still has an MCP server \"craftcrew\" you added yourself; remove it with: claude mcp remove craftcrew"
	fi
	say "CraftCrew is uninstalled. Your data is still in ~/.craftcrew and ~/CraftCrew."
	exit 0
fi

# 1. Tools: git (Xcode command line tools) and Rust.
command -v git >/dev/null 2>&1 || die "git is missing: install the Xcode command line tools with \`xcode-select --install\`, then run this again."
if ! command -v cargo >/dev/null 2>&1 && [ -x "${HOME}/.cargo/bin/cargo" ]; then
	PATH="${HOME}/.cargo/bin:${PATH}"
fi
if ! command -v cargo >/dev/null 2>&1; then
	confirm "Rust is not installed. Install it with rustup (https://rustup.rs)?" || die "CraftCrew is built with Rust; install it from https://rustup.rs and run this again."
	curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
	PATH="${HOME}/.cargo/bin:${PATH}"
fi
# Rust 1.95 or newer (rust-version in Cargo.toml).
RUST_MINOR=$(rustc --version 2>/dev/null | sed -n 's/^rustc 1\.\([0-9]*\).*/\1/p')
if [ -z "$RUST_MINOR" ] || [ "$RUST_MINOR" -lt 95 ]; then
	command -v rustup >/dev/null 2>&1 || die "CraftCrew needs Rust 1.95 or newer; update Rust and run this again."
	say "updating Rust (CraftCrew needs 1.95 or newer)"
	rustup update stable --no-self-update || die "rustup update failed"
fi

# 2. The source: this checkout when the script runs from one, else a clone kept for updates.
HERE=$(cd "$(dirname "$0")" 2>/dev/null && pwd || true)
if [ -n "$HERE" ] && [ -f "$HERE/Cargo.toml" ] && grep -q 'craftcrew-core' "$HERE/Cargo.toml" 2>/dev/null; then
	SRC="$HERE"
	say "building from this checkout: $SRC"
else
	SRC="${CRAFTCREW_SRC:-${HOME}/Library/Caches/craftcrew/src}"
	if [ -d "$SRC/.git" ]; then
		say "updating the source in $SRC ($REF)"
		git -C "$SRC" fetch --quiet --depth 1 origin "$REF"
		git -C "$SRC" checkout --quiet --force FETCH_HEAD
	else
		say "downloading CraftCrew ($REPO, $REF)"
		mkdir -p "$(dirname "$SRC")"
		git clone --quiet --depth 1 --branch "$REF" "$REPO" "$SRC"
	fi
fi

# 3. Build CraftCrew.app (the desktop app with its icon and the CLI inside).
say "building CraftCrew (the first build takes a few minutes)"
(cd "$SRC" && cargo xtask bundle) || die "the build failed (see above)"
BUILT="$SRC/target/release/CraftCrew.app"
[ -d "$BUILT" ] || die "the build did not make $BUILT"

# 4. Install: the app, and the command pointing into it.
stop_daemon
mkdir -p "$APP_DIR" "$BIN_DIR"
rm -rf "$APP"
cp -R "$BUILT" "$APP"
ln -sf "$APP/Contents/MacOS/craftcrew" "$BIN"
say "installed $APP"
say "installed $BIN"

# 5. Claude Code (optional).
if [ "$MCP" -eq 1 ]; then
	if command -v claude >/dev/null 2>&1; then
		claude mcp remove craftcrew >/dev/null 2>&1 || true
		claude mcp add craftcrew -- "$BIN" mcp && say "added CraftCrew to Claude Code (MCP server \"craftcrew\")"
	else
		warn "claude is not installed; add CraftCrew later with: claude mcp add craftcrew -- $BIN mcp"
	fi
fi

case ":${PATH}:" in
*":${BIN_DIR}:"*) ;;
*) warn "${BIN_DIR} is not on your PATH; add this line to ~/.zprofile:  export PATH=\"${BIN_DIR}:\$PATH\"" ;;
esac

cat <<EOF

CraftCrew is installed.

  Open the app:        open "$APP"
  Check everything:    craftcrew doctor
  Use it from Claude:  claude mcp add craftcrew -- craftcrew mcp
  Guide:               https://github.com/mmuminovic/craftcrew/blob/main/docs/GUIDE.md

Agents run on your Claude (claude.ai), ChatGPT or Google AI subscription: sign in with
\`claude auth login\`, \`codex login\`, or by running \`agy\` once (Gemini, Google's Antigravity CLI).
EOF
