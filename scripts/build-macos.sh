#!/bin/sh
# Build CraftCrew for macOS: CraftCrew.app (the desktop app with its icon and the `craftcrew` CLI
# inside), zipped and as a disk image, ready to share or to upload to a GitHub release.
#
#   scripts/build-macos.sh              # one app for Apple silicon and Intel → dist/
#   scripts/build-macos.sh --native     # only this Mac's architecture (faster, no extra target)
#
# Output in dist/:
#   CraftCrew-macos-universal.zip   (or -arm64 / -x86_64 with --native)
#   CraftCrew-macos-universal.dmg   (drag CraftCrew onto Applications)
#   SHA256SUMS.txt
# Upload them to a GitHub release (the README links to releases/latest/download/…).
# The app is not signed with an Apple certificate: opened from a browser download the first
# time, it needs right-click → Open.

set -eu

say() { printf '\033[1m==>\033[0m %s\n' "$*"; }
die() {
	printf '\033[31merror:\033[0m %s\n' "$*" >&2
	exit 1
}

UNIVERSAL=1
for arg in "$@"; do
	case "$arg" in
	--native) UNIVERSAL=0 ;;
	-h | --help) sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
	*) die "unknown option: $arg (see --help)" ;;
	esac
done

[ "$(uname -s)" = "Darwin" ] || die "the macOS app is built on a Mac (lipo, ditto and hdiutil are macOS tools)."
command -v cargo >/dev/null 2>&1 || die "Rust is missing: install it from https://rustup.rs"
for t in lipo ditto hdiutil shasum; do
	command -v "$t" >/dev/null 2>&1 || die "$t is missing (Xcode command line tools: xcode-select --install)"
done

cd "$(dirname "$0")/.."

if [ "$UNIVERSAL" -eq 1 ]; then
	command -v rustup >/dev/null 2>&1 || die "a universal build needs rustup (both targets); use --native without it"
	for target in aarch64-apple-darwin x86_64-apple-darwin; do
		if ! rustup target list --installed | grep -qx "$target"; then
			say "adding the Rust target $target"
			rustup target add "$target"
		fi
	done
	say "building CraftCrew for Apple silicon and Intel"
	cargo xtask bundle --universal --dist
else
	say "building CraftCrew for this Mac"
	cargo xtask bundle --dist
fi

say "done:"
ls -lh dist/
