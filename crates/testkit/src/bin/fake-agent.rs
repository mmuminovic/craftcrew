//! `fake-agent`: a stand-in `claude` / `codex` CLI for tests (see `craftcrew_testkit::fake_agent`).

fn main() -> std::process::ExitCode {
    craftcrew_testkit::fake_agent::main()
}
