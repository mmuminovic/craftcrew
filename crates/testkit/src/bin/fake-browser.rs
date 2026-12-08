//! `fake-browser`: a stand-in headless Chromium for tests (see `craftcrew_testkit::fake_browser`).

fn main() -> std::process::ExitCode {
    craftcrew_testkit::fake_browser::main()
}
