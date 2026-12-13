//! Thin executable for the shared server CLI and supervisor library.
fn main() -> std::process::ExitCode {
    rustxcraft_platform::run_main(rustxcraft_server::main)
}
