---
schema_version: 1
iteration: 1
intent: initial
summary: fetch_file no longer reaches this computer or private networks (canonical hosts, daemon-side resolution pinned with --resolve, -g, redirects checked hop by hop) and SOURCES.md is one line per file, never written through a link
created_at: 2026-12-08T00:27:00Z
criteria_met: [1, 2, 3, 4]
follow_ups: ["A proxy set in the environment (http_proxy/https_proxy) still makes the connection for curl; the daemon's check of the resolved addresses holds, the pin does not. Decide whether fetch_file should run with --noproxy.", "The apps' hub test (apps/craftcrew/tests/hub.rs) covers only the loopback refusal through MCP; an end-to-end test through hub.call with a fake curl could be added when the test kit gets one."]
---

# fetch_file: no way into the local network

Commit `571bc61` on `crew/platform`.

## What was done

- **Hosts** (`craftcrew_core::fetch::target`, used by `check_url`): a host must be a DNS name whose last label
  starts with a letter, or an address written the one usual way (`93.184.216.34`, `[2606:4700::1111]`).
  `2130706433`, `127.1`, `0x7f.0.0.1`, `0x7f000001`, `0177.0.0.1`, `{a,b}` and `[1-6]` hosts are refused with
  "is not a host name: give the address as the site writes it …". Addresses with spaces or control characters,
  ports that are not 1-65535, and user names are refused. `is_public` now also refuses `::a.b.c.d`,
  NAT64 (`64:ff9b::/96`) carrying a private address, `192.0.0.0/24` and `198.18.0.0/15`.
- **Resolution in the daemon** (`craftcrew_daemon::fetch`): the daemon resolves the name, refuses it unless every
  address is public ("`host` leads to 10.0.0.7, which is this computer or a private network"), and gives curl exactly
  those addresses with `--resolve host:port:addr[,addr]`, so the name cannot lead elsewhere between check and download.
- **curl**: `-g` (no lists or ranges; `n[1-6].png` is one request), no `-L`. `-w` reports the status, the redirect
  address and the content type; a 3xx comes back to the daemon, the new address goes through the same check and
  resolution, at most 5 times (`MAX_REDIRECTS`), then "redirected more than 5 times".
- **SOURCES.md**: `source` and `license` are cleaned in the hub (`clean_field`: control characters and line breaks
  become spaces, at most 300 characters) and again in `sources_line`, which always returns one line. A symlinked
  `references/`, and a `SOURCES.md` that is a symlink, not a file, or a hard link to another file, are refused
  before anything is downloaded; the file is opened with `O_NOFOLLOW` (rustix). A leftover `.part` (a link among
  them) is removed before curl writes.
- `docs/ARCHITECTURE.md` § References from the web describes the new behaviour.

## Files

- `crates/core/src/fetch.rs` — `Target`, `target`, `is_public` (public now), `clean_field`, `MAX_REDIRECTS`, `FIELD_CHARS`, `sources_line`; tests.
- `crates/daemon/src/fetch.rs` — `Net` (curl + resolver), `system_resolve`, `addresses`, `request`, redirect loop, `real_folder`, `plain_file`, `open_sources`; tests.
- `crates/core/src/hub.rs` — only the `fetch_file` branch of `parse` (one line: `clean_field`).
- `docs/ARCHITECTURE.md` — one paragraph.

## How it was verified

`export CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, in the worktree:

- `cargo fmt --all -- --check` — clean.
- `cargo clippy -p craftcrew-core -p craftcrew-daemon --all-targets -- -D warnings` — clean.
- `cargo test -p craftcrew-core -p craftcrew-daemon` — core 146 + 5 passed, daemon 34 + 8 passed.
- `cargo test -p craftcrew --test hub` — 4 passed (the MCP bridge still refuses `http://127.0.0.1:7979/x.png`).
- `cargo xtask layers` — OK, 14 crates; `cargo xtask no-api` — OK.

Tests by criterion:

1. Every address of the audit's Security table: `core fetch::tests::hosts_curl_reads_as_this_computer_are_refused`
   (the rule) and `daemon fetch::tests::addresses_of_this_computer_never_reach_curl` (the download refuses each and the
   fake curl is never started; also a name that resolves to a private address, and one with a public and a private address).
2. `daemon fetch::tests::the_real_curl_refuses_a_redirect_to_a_private_address` runs `/usr/bin/curl` (8.7.1) against a
   server on 127.0.0.1 that stands in for public hosts through a test-only `--connect-to`. Redirects to
   `http://127.0.0.1:<port>/secret.png`, to `http://2130706433:<port>/…`, to a name that resolves to 10.0.0.7 and to
   `file:///etc/hosts` are refused, and the server's log shows `/secret.png` was never requested. A redirect loop stops
   after the first request and 5 redirects (6 requests in the log). A redirect to another public host is followed and
   the file saved. `n[1-6]{a,b}.png` is one request.
3. `daemon fetch::tests::a_license_with_a_line_break_is_one_line`, `a_linked_sources_file_or_folder_is_refused`
   (the victim file outside is unchanged for a symlinked `SOURCES.md`, a hard-linked one, a symlinked `references/`
   and a symlinked `.part`), `core fetch::tests::a_sources_line_is_one_line_whatever_the_arguments`; all tests that
   existed before pass.

## Not done

- Nothing from the brief is left out.
- Not run: the same paths on Windows (the non-unix branch checks for a link before opening instead of `O_NOFOLLOW`;
  `cargo xtask check-windows` was not run for this unit).
- curl reports a numeric redirect host already normalised (`2130706433` → `127.0.0.1`), so that redirect is refused as
  "this computer or a private network" rather than "is not a host name"; both refuse.
