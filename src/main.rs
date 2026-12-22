// En Windows, sin consola: si no, al abrir Moka saldría también una ventana de terminal.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod bus;
mod daemon;
#[cfg(any(test, not(target_os = "linux")))]
mod peer;
mod power;
mod theme;
#[cfg_attr(target_os = "linux", path = "tray_linux.rs")]
#[cfg_attr(not(target_os = "linux"), path = "tray_desktop.rs")]
mod tray;
mod window;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(windows)]
    if !args.is_empty() {
        use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
        // SAFETY: sin punteros. Falla si no se abrió desde una terminal, y entonces no hay a quién escribir.
        unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => window::run(),
        ["daemon"] => daemon::run(),
        _ => Err("uso: moka          abre la ventana\n     moka daemon   pone la cafetera en la barra superior".into()),
    }
}
