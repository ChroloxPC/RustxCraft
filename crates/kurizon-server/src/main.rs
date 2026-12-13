//! Thin executable for the shared server CLI and supervisor library.
fn main() -> std::process::ExitCode {
    kurizon_platform::run_main(kurizon_server::main)
}
