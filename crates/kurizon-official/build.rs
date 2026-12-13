//! Gives the Windows executable Kurizon's icon and its stack, as kurizon-client's
//! (`packaging/windows/exe.rs`).
#[path = "../../packaging/windows/exe.rs"]
mod windows_exe;

fn main() {
    windows_exe::resources("kurizon-official");
}
