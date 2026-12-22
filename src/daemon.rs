//! El estado de Moka y sus órdenes. Mientras está activa mantiene un inhibidor del sistema (`power.rs`), que
//! desaparece con este proceso: si falla, vuelve la configuración normal.
use crate::bus::{self, Mode, RawStatus, Status};
use crate::power::{self, Inhibitor};
use crate::tray::{self, Handle};
use std::error::Error;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, SystemTime};
use std::{env, fs, io, thread};
use zbus::fdo;

const MAX_MINUTES: u32 = 24 * 60;
pub const TIMES: [(&str, u32); 3] = [("30 minutos", 30), ("1 hora", 60), ("2 horas", 120)];

pub struct State {
    pub status: Status,
    inhibitor: Option<Inhibitor>,
    window: Option<Child>,
}

pub fn after(minutes: u32) -> Mode {
    Mode::Until(SystemTime::now() + Duration::from_secs(u64::from(minutes) * 60))
}

fn expired(mode: Mode, now: SystemTime) -> bool {
    matches!(mode, Mode::Until(end) if now >= end)
}

impl State {
    fn new() -> io::Result<Self> {
        let status = Status { mode: Mode::Off, keep_screen: load_keep_screen()?, error: String::new() };
        Ok(State { status, inhibitor: None, window: None })
    }

    /// Pide el inhibidor nuevo antes de soltar el anterior: así no queda un hueco, y si falla nada cambia.
    fn apply(&mut self, mode: Mode, keep_screen: bool) {
        self.status.error.clear();
        let inhibitor = match mode {
            Mode::Off => None,
            _ => match power::hold(keep_screen) {
                Ok(inhibitor) => Some(inhibitor),
                Err(e) => return self.fail("El sistema no aceptó el cambio", e),
            },
        };
        let old = std::mem::replace(&mut self.inhibitor, inhibitor);
        if let Some(Err(e)) = old.map(Inhibitor::release) {
            self.fail("El sistema no soltó el modo anterior; reinicia Moka", e);
        }
        self.status.mode = mode;
        self.status.keep_screen = keep_screen;
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.apply(mode, self.status.keep_screen);
    }

    pub fn set_keep_screen(&mut self, on: bool) {
        self.apply(self.status.mode, on);
        if self.status.keep_screen == on
            && let Err(e) = save_keep_screen(on)
        {
            self.fail("No pude guardar el ajuste", e);
        }
    }

    fn fail(&mut self, what: &str, e: impl std::fmt::Display) {
        eprintln!("{what}: {e}");
        self.status.error = format!("{what}: {e}");
    }

    /// La ventana no guarda nada, así que reabrirla es la forma de traerla al frente.
    pub fn open_window(&mut self) {
        if let Some(mut old) = self.window.take() {
            let _ = old.kill();
            let _ = old.wait();
        }
        match env::current_exe().and_then(|exe| Command::new(exe).spawn()) {
            Ok(child) => self.window = Some(child),
            Err(e) => self.fail("No pude abrir la ventana", e),
        }
    }
}

#[derive(Clone)]
pub struct Service(pub Handle<State>);

impl Service {
    /// Aplica un cambio y devuelve su error, si lo hubo, a quien llamó.
    fn change(&self, change: impl FnOnce(&mut State)) -> fdo::Result<()> {
        let error = self.0.update(|tray| {
            change(tray);
            tray.status.error.clone()
        });
        match error {
            Some(error) if error.is_empty() => Ok(()),
            error => Err(fdo::Error::Failed(error.unwrap_or("Moka se está cerrando".into()))),
        }
    }
}

#[zbus::interface(name = "lab.moka.Moka")]
impl Service {
    fn turn_off(&self) -> fdo::Result<()> {
        self.change(|tray| tray.set_mode(Mode::Off))
    }

    fn always(&self) -> fdo::Result<()> {
        self.change(|tray| tray.set_mode(Mode::Always))
    }

    fn timed(&self, minutes: u32) -> fdo::Result<()> {
        if !(1..=MAX_MINUTES).contains(&minutes) {
            return Err(fdo::Error::InvalidArgs(format!("los minutos van de 1 a {MAX_MINUTES}")));
        }
        self.change(|tray| tray.set_mode(after(minutes)))
    }

    fn keep_screen(&self, on: bool) -> fdo::Result<()> {
        self.change(|tray| tray.set_keep_screen(on))
    }

    fn status(&self) -> fdo::Result<RawStatus> {
        self.0.update(|tray| bus::pack(&tray.status)).ok_or(fdo::Error::Failed("Moka se está cerrando".into()))
    }
}

#[cfg(target_os = "linux")]
pub fn run() -> Result<(), Box<dyn Error>> {
    let service = zbus::blocking::Connection::session()?;
    match service.request_name_with_flags(bus::NAME, fdo::RequestNameFlags::DoNotQueue.into()) {
        Err(zbus::Error::NameTaken) => {
            println!("Moka ya está en marcha.");
            return Ok(());
        }
        result => result?,
    };
    let tray = tray::show(State::new()?)?;
    service.object_server().at(bus::PATH, Service(tray.clone()))?;
    watch_timer(&tray);
    Err("la barra superior cerró la conexión".into())
}

#[cfg(not(target_os = "linux"))]
pub fn run() -> Result<(), Box<dyn Error>> {
    let dir = folder()?;
    fs::create_dir_all(&dir)?;
    let lock = fs::OpenOptions::new().write(true).create(true).truncate(false).open(dir.join("lock"))?;
    match lock.try_lock() {
        Err(fs::TryLockError::WouldBlock) => {
            println!("Moka ya está en marcha.");
            return Ok(());
        }
        result => result?,
    }
    tray::run(State::new()?, move |tray| {
        crate::peer::listen(&dir.join(crate::peer::SOCKET), Service(tray.clone()))?;
        thread::spawn(move || watch_timer(&tray));
        Ok(())
    })
}

/// Apaga Moka cuando se acaba el tiempo. Solo vuelve si la bandeja se ha cerrado.
fn watch_timer(tray: &Handle<State>) {
    let tick = |state: &mut State| {
        if expired(state.status.mode, SystemTime::now()) {
            state.set_mode(Mode::Off);
        }
    };
    while tray.update(tick).is_some() {
        thread::sleep(Duration::from_secs(1));
    }
}

/// Carpeta de Moka: `~/.config/moka`, `%LOCALAPPDATA%\moka` o `~/Library/Application Support/moka`.
pub fn folder() -> io::Result<PathBuf> {
    let home = |inside: &str| env::home_dir().map(|home| home.join(inside));
    let base = if cfg!(target_os = "macos") {
        home("Library/Application Support")
    } else {
        let (var, fallback) = if cfg!(windows) { ("LOCALAPPDATA", "AppData/Local") } else { ("XDG_CONFIG_HOME", ".config") };
        env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| home(fallback))
    };
    Ok(base.ok_or(io::Error::other("no encuentro tu carpeta personal"))?.join("moka"))
}

fn config() -> io::Result<PathBuf> {
    Ok(folder()?.join("config"))
}

fn load_keep_screen() -> io::Result<bool> {
    match fs::read_to_string(config()?) {
        Ok(text) => Ok(text.trim() != "keep_screen=false"),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(e),
    }
}

fn save_keep_screen(on: bool) -> io::Result<()> {
    let path = config()?;
    fs::create_dir_all(path.parent().expect("la ruta incluye la carpeta moka"))?;
    fs::write(path, format!("keep_screen={on}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_finished_timer_expires() {
        let now = SystemTime::now();
        assert!(expired(Mode::Until(now), now));
        assert!(!expired(after(1), now));
        assert!(!expired(Mode::Always, now));
    }
}
