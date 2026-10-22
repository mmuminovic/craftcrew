#!/bin/sh
# Build CraftCrew for Windows and Linux (64-bit) in one go, from a Mac or a Linux machine, ready
# to share or to upload to a GitHub release next to the Mac app (scripts/build-macos.sh).
#
#   scripts/build-windows-linux.sh              # both → dist/
#   scripts/build-windows-linux.sh --windows    # only Windows
#   scripts/build-windows-linux.sh --linux      # only Linux
#
# What it needs (the Rust targets are added by themselves):
#   Windows: MinGW-w64        brew install mingw-w64   (Ubuntu: sudo apt install mingw-w64)
#   Linux:   zig and cargo-zigbuild, except on Linux x86_64 itself
#                             brew install zig && cargo install cargo-zigbuild
#
# Output in dist/:
#   CraftCrew-windows-x64.zip      craftcrew-app.exe, craftcrew.exe, README.txt
#   CraftCrew-linux-x64.tar.gz     craftcrew-app, craftcrew, install.sh, menu entry, README.txt
#                                  (glibc 2.31: Ubuntu 20.04 and newer)
#   SHA256SUMS.txt                 for every package in dist/, the Mac ones too
# Signing for Windows (Authenticode, osslsigncode: brew install osslsigncode), with a code
# signing certificate: CRAFTCREW_WINDOWS_CERT=<.pfx> CRAFTCREW_WINDOWS_CERT_PASSWORD=<password>
# signs both programs, the installer and its uninstaller. Unsigned, Windows says "Unknown
# publisher" and SmartScreen asks (More info > Run anyway).

set -eu

say() { printf '\033[1m==>\033[0m %s\n' "$*"; }
die() {
	printf '\033[31merror:\033[0m %s\n' "$*" >&2
	exit 1
}

WINDOWS=1
LINUX=1
while [ $# -gt 0 ]; do
	case "$1" in
	--windows) LINUX=0; shift ;;
	--linux) WINDOWS=0; shift ;;
	-h | --help) awk 'NR > 1 && !/^#/ { exit } NR > 1 { sub(/^# ?/, ""); print }' "$0"; exit 0 ;;
	*) die "unknown option: $1 (see --help)" ;;
	esac
done
[ "$WINDOWS" -eq 1 ] || [ "$LINUX" -eq 1 ] || die "--windows and --linux together are the default; give at most one"

command -v cargo >/dev/null 2>&1 || die "Rust is missing: install it from https://rustup.rs"
command -v rustup >/dev/null 2>&1 || die "rustup is missing (the Windows and Linux targets come through it): https://rustup.rs"

cd "$(dirname "$0")/.."

add_target() {
	if ! rustup target list --installed | grep -qx "$1"; then
		say "adding the Rust target $1"
		rustup target add "$1"
	fi
}

set --
if [ "$WINDOWS" -eq 1 ]; then
	command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1 ||
		die "MinGW-w64 is missing: brew install mingw-w64 (Ubuntu: sudo apt install mingw-w64)"
	add_target x86_64-pc-windows-gnu
	set -- "$@" --windows
fi
if [ "$LINUX" -eq 1 ]; then
	if [ "$(uname -s)-$(uname -m)" != "Linux-x86_64" ]; then
		command -v zig >/dev/null 2>&1 || die "zig is missing: brew install zig"
		cargo zigbuild --help >/dev/null 2>&1 || die "cargo-zigbuild is missing: cargo install cargo-zigbuild"
		add_target x86_64-unknown-linux-gnu
	fi
	set -- "$@" --linux
fi

say "building CraftCrew for$([ "$WINDOWS" -eq 1 ] && printf ' Windows')$([ "$WINDOWS" -eq 1 ] && [ "$LINUX" -eq 1 ] && printf ' and')$([ "$LINUX" -eq 1 ] && printf ' Linux')"
cargo xtask bundle "$@" --dist

say "done:"
ls -lh dist/
