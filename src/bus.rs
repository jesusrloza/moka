//! Lo que hablan la ventana y el daemon por D-Bus: en Linux, por el bus de la sesión; en Windows y macOS, que no lo
//! tienen, por un socket propio (`peer.rs`).
use crate::lang::tr;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};
use std::{env, thread};

#[cfg(target_os = "linux")]
pub const NAME: &str = "lab.moka.Moka";
pub const PATH: &str = "/lab/moka/Moka";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Off,
    Always,
    Until(SystemTime),
}

pub struct Status {
    pub mode: Mode,
    pub keep_screen: bool,
    pub error: String,
    /// Interfaz en español; si no, en inglés.
    pub spanish: bool,
}

/// Modo, segundos desde 1970 en que acaba (0 si no aplica), pantalla encendida, último error y si va en español.
pub type RawStatus = (String, u64, bool, String, bool);

#[zbus::proxy(interface = "lab.moka.Moka", default_service = "lab.moka.Moka", default_path = "/lab/moka/Moka", gen_async = false)]
pub trait Moka {
    fn turn_off(&self) -> zbus::Result<()>;
    fn always(&self) -> zbus::Result<()>;
    fn timed(&self, minutes: u32) -> zbus::Result<()>;
    fn keep_screen(&self, on: bool) -> zbus::Result<()>;
    fn spanish(&self, on: bool) -> zbus::Result<()>;
    fn status(&self) -> zbus::Result<RawStatus>;
}

pub fn pack(status: &Status) -> RawStatus {
    let (mode, until) = match status.mode {
        Mode::Off => ("off", 0),
        Mode::Always => ("always", 0),
        Mode::Until(end) => ("timed", end.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs()),
    };
    (mode.into(), until, status.keep_screen, status.error.clone(), status.spanish)
}

pub fn unpack((mode, until, keep_screen, error, spanish): RawStatus) -> Status {
    let mode = match mode.as_str() {
        "always" => Mode::Always,
        "timed" => Mode::Until(SystemTime::UNIX_EPOCH + Duration::from_secs(until)),
        _ => Mode::Off,
    };
    Status { mode, keep_screen, error, spanish }
}

#[cfg(target_os = "linux")]
fn open() -> Result<MokaProxy<'static>, Box<dyn std::error::Error>> {
    Ok(MokaProxy::new(&zbus::blocking::Connection::session()?)?)
}

#[cfg(not(target_os = "linux"))]
fn open() -> Result<MokaProxy<'static>, Box<dyn std::error::Error>> {
    crate::peer::connect(&crate::daemon::folder()?.join(crate::peer::SOCKET))
}

/// Conecta con el daemon y, si no está en marcha, lo arranca.
pub fn connect() -> Result<MokaProxy<'static>, Box<dyn std::error::Error>> {
    let ready = || open().ok().filter(|moka| moka.status().is_ok());
    if let Some(moka) = ready() {
        return Ok(moka);
    }
    let mut daemon = Command::new(env::current_exe()?);
    daemon.arg("daemon").stdin(Stdio::null());
    // En su propio grupo de procesos, para que Ctrl+C en la terminal cierre la ventana pero no el daemon.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut daemon, 0);
    daemon.spawn()?;
    for _ in 0..30 {
        thread::sleep(Duration::from_millis(100));
        if let Some(moka) = ready() {
            return Ok(moka);
        }
    }
    Err(tr(
        "moka daemon does not answer; run it in a terminal to see the error",
        "moka daemon no responde; pruébalo en una terminal para ver el error",
    )
    .into())
}

pub fn describe(mode: Mode) -> String {
    match mode {
        Mode::Off => tr("Off: your system decides", "Apagado: manda tu sistema").into(),
        Mode::Always => tr("Awake until you turn it off", "Despierto hasta que lo apagues").into(),
        Mode::Until(end) => format!(
            "{} {}",
            tr("Awake until", "Despierto hasta las"),
            chrono::DateTime::<chrono::Local>::from(end).format("%H:%M")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_survives_the_bus() {
        for mode in [Mode::Off, Mode::Always, Mode::Until(SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000))] {
            let back = unpack(pack(&Status { mode, keep_screen: true, error: "x".into(), spanish: true }));
            assert_eq!((back.mode, back.keep_screen, back.error.as_str(), back.spanish), (mode, true, "x", true));
        }
    }
}
