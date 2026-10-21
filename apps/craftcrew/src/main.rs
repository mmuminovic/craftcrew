//! `craftcrew`: CraftCrew from the terminal (the commands are in the library, `craftcrew_cli`).

fn main() -> std::process::ExitCode {
    craftcrew_cli::main_from(std::env::args_os())
}
