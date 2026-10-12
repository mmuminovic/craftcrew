//! `fake-agent`: a stand-in `claude` / `codex` CLI for tests (see `orkestar_testkit::fake_agent`).

fn main() -> std::process::ExitCode {
    orkestar_testkit::fake_agent::main()
}
