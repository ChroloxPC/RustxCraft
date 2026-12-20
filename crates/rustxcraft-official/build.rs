//! Gives the Windows executable RustxCraft's icon and its stack, as rustxcraft-client's
//! (`packaging/windows/exe.rs`).
#[path = "../../archive/packaging/windows/exe.rs"]
mod windows_exe;

fn main() {
    windows_exe::resources("rustxcraft-official");
}
