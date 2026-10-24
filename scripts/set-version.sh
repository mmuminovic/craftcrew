#!/bin/sh
# Set the CraftCrew version everywhere it lives: `[workspace.package] version` in Cargo.toml
# (every crate inherits it; the macOS Info.plist and the Windows installer read it through
# CARGO_PKG_VERSION) and the workspace crates in Cargo.lock.
#
#   scripts/set-version.sh 0.5.2
#   scripts/set-version.sh 0.5.2 --commit   # also commit it as "Version 0.5.2"

set -eu

say() { printf '\033[1m==>\033[0m %s\n' "$*"; }
die() {
	printf '\033[31merror:\033[0m %s\n' "$*" >&2
	exit 1
}

VERSION=""
COMMIT=0
while [ $# -gt 0 ]; do
	case "$1" in
	--commit) COMMIT=1; shift ;;
	-h | --help) awk 'NR > 1 && !/^#/ { exit } NR > 1 { sub(/^# ?/, ""); print }' "$0"; exit 0 ;;
	-*) die "unknown option: $1 (see --help)" ;;
	*)
		[ -z "$VERSION" ] || die "give one version (see --help)"
		VERSION="$1"
		shift
		;;
	esac
done
[ -n "$VERSION" ] || die "give the version, e.g. scripts/set-version.sh 0.5.2"
printf '%s' "$VERSION" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$' ||
	die "not a version: $VERSION (expected MAJOR.MINOR.PATCH, e.g. 0.5.2)"
command -v cargo >/dev/null 2>&1 || die "Rust is missing: install it from https://rustup.rs"

cd "$(dirname "$0")/.."

# The `version = "…"` line inside [workspace.package], and nothing else.
OLD=$(awk '/^\[/ { in_pkg = ($0 == "[workspace.package]") } in_pkg && /^version *=/ { gsub(/.*= *"|".*/, ""); print; exit }' Cargo.toml)
[ -n "$OLD" ] || die "no version in [workspace.package] of Cargo.toml"
if [ "$OLD" = "$VERSION" ]; then
	say "already at $VERSION"
else
	TMP=$(mktemp)
	awk -v v="$VERSION" '
		/^\[/ { in_pkg = ($0 == "[workspace.package]") }
		in_pkg && !done && /^version *=/ { print "version = \"" v "\""; done = 1; next }
		{ print }
	' Cargo.toml >"$TMP"
	/bin/mv -f "$TMP" Cargo.toml
	say "Cargo.toml: $OLD → $VERSION"
fi

# Only the workspace crates in Cargo.lock; the dependencies stay as they are.
cargo update --workspace --offline --quiet 2>/dev/null || cargo update --workspace --quiet
say "Cargo.lock updated"

if [ "$COMMIT" -eq 1 ]; then
	git add Cargo.toml Cargo.lock
	if git diff --cached --quiet; then
		say "nothing to commit"
	else
		git commit --quiet -m "Version $VERSION"
		say "committed: Version $VERSION"
	fi
fi
