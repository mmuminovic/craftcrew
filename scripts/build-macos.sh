#!/bin/sh
# Build CraftCrew for macOS: CraftCrew.app (the desktop app with its icon and the `craftcrew` CLI
# inside), zipped and as a disk image, ready to share or to upload to a GitHub release.
#
#   scripts/build-macos.sh              # one app for Apple silicon and Intel → dist/
#   scripts/build-macos.sh --native     # only this Mac's architecture (faster, no extra target)
#   scripts/build-macos.sh --no-notarize
#                                       # signed, but not sent to Apple (macOS will block it)
#
# Signing: the "Developer ID Application" certificate in your keychain is found by itself
# (or give it with --sign "<identity>" / CRAFTCREW_SIGN_IDENTITY); --no-sign skips it.
# Notarizing: with a Developer ID, the app and the disk image are notarized by Apple by default,
# with the keychain profile `craftcrew-notary` (or --notarize [<profile>] /
# CRAFTCREW_NOTARY_PROFILE), made once with
#   xcrun notarytool store-credentials craftcrew-notary --apple-id <you@…> --team-id <TEAMID>
# A signed app that is not notarized is still blocked by macOS ("Apple could not verify…").
#
# Output in dist/:
#   CraftCrew-macos-universal.zip   (or -arm64 / -x86_64 with --native)
#   CraftCrew-macos-universal.dmg   (drag CraftCrew onto Applications)
#   SHA256SUMS.txt
# Upload them to a GitHub release (the README links to releases/latest/download/…).
# Without a Developer ID and notarization, macOS blocks a browser-downloaded app the first time
# (System Settings → Privacy & Security → Open Anyway, or
# `xattr -dr com.apple.quarantine /Applications/CraftCrew.app`).

set -eu

say() { printf '\033[1m==>\033[0m %s\n' "$*"; }
die() {
	printf '\033[31merror:\033[0m %s\n' "$*" >&2
	exit 1
}

UNIVERSAL=1
SIGN="${CRAFTCREW_SIGN_IDENTITY:-auto}"
NOTARIZE="${CRAFTCREW_NOTARY_PROFILE:-auto}"
while [ $# -gt 0 ]; do
	case "$1" in
	--native) UNIVERSAL=0; shift ;;
	--sign) SIGN="${2:?--sign needs an identity}"; shift 2 ;;
	--no-sign) SIGN=""; shift ;;
	--notarize)
		# The profile is optional: `craftcrew-notary` without one.
		if [ $# -ge 2 ] && [ "${2#-}" = "$2" ]; then
			NOTARIZE="$2"
			shift 2
		else
			NOTARIZE=craftcrew-notary
			shift
		fi
		;;
	--no-notarize) NOTARIZE=""; shift ;;
	-h | --help) awk 'NR > 1 && !/^#/ { exit } NR > 1 { sub(/^# ?/, ""); print }' "$0"; exit 0 ;;
	*) die "unknown option: $1 (see --help)" ;;
	esac
done

[ "$(uname -s)" = "Darwin" ] || die "the macOS app is built on a Mac (lipo, ditto and hdiutil are macOS tools)."
command -v cargo >/dev/null 2>&1 || die "Rust is missing: install it from https://rustup.rs"
for t in lipo ditto hdiutil shasum; do
	command -v "$t" >/dev/null 2>&1 || die "$t is missing (Xcode command line tools: xcode-select --install)"
done

cd "$(dirname "$0")/.."

# The Developer ID certificate in the keychain, when there is one.
if [ "$SIGN" = "auto" ]; then
	# By its SHA-1 hash: the same certificate in two keychains makes its name ambiguous.
	FOUND=$(security find-identity -v -p codesigning 2>/dev/null | grep '"Developer ID Application:' | head -n 1)
	SIGN=$(printf '%s' "$FOUND" | awk '{print $2}')
	if [ -n "$SIGN" ]; then
		say "signing with: $(printf '%s' "$FOUND" | sed 's/.*"\(.*\)".*/\1/')"
	else
		say "no Developer ID certificate found: the app is not signed"
	fi
fi
# Notarized whenever it is signed: Gatekeeper rejects a Developer ID app Apple has not seen.
if [ "$NOTARIZE" = "auto" ]; then
	NOTARIZE=""
	if [ -n "$SIGN" ]; then
		if xcrun notarytool history --keychain-profile craftcrew-notary >/dev/null 2>&1; then
			NOTARIZE=craftcrew-notary
			say "notarizing with the keychain profile craftcrew-notary"
		else
			die "signed but not notarized, macOS would block the app: make the profile once with
  xcrun notarytool store-credentials craftcrew-notary --apple-id <you@…> --team-id <TEAMID>
or build with --no-notarize (see --help)"
		fi
	fi
fi
[ -z "$NOTARIZE" ] || [ -n "$SIGN" ] || die "--notarize needs a Developer ID certificate (see --help)"

if [ "$UNIVERSAL" -eq 1 ]; then
	command -v rustup >/dev/null 2>&1 || die "a universal build needs rustup (both targets); use --native without it"
	for target in aarch64-apple-darwin x86_64-apple-darwin; do
		if ! rustup target list --installed | grep -qx "$target"; then
			say "adding the Rust target $target"
			rustup target add "$target"
		fi
	done
	say "building CraftCrew for Apple silicon and Intel"
	set -- --universal
else
	say "building CraftCrew for this Mac"
	set --
fi
set -- "$@" --dist
[ -n "$SIGN" ] && set -- "$@" --sign "$SIGN"
[ -n "$NOTARIZE" ] && set -- "$@" --notarize "$NOTARIZE"
cargo xtask bundle "$@"

say "done:"
ls -lh dist/
