//! Pedir al sistema que no suspenda. Cada plataforma ofrece `hold` y un `Inhibitor` que se suelta con `release`; en
//! todas, el sistema lo retira solo si este proceso muere.
pub use imp::{Inhibitor, hold};

/// GNOME: un inhibidor de la sesión, por D-Bus.
#[cfg(target_os = "linux")]
mod imp {
    use zbus::blocking::Connection;

    const SUSPEND: u32 = 4;
    const IDLE: u32 = 8;

    #[zbus::proxy(
        interface = "org.gnome.SessionManager",
        default_service = "org.gnome.SessionManager",
        default_path = "/org/gnome/SessionManager",
        gen_async = false
    )]
    trait SessionManager {
        fn inhibit(&self, app_id: &str, window: u32, reason: &str, flags: u32) -> zbus::Result<u32>;
        fn uninhibit(&self, cookie: u32) -> zbus::Result<()>;
    }

    pub struct Inhibitor {
        session: SessionManagerProxy<'static>,
        cookie: u32,
    }

    pub fn hold(keep_screen: bool) -> zbus::Result<Inhibitor> {
        // Conexión propia: la del servicio espera a la bandeja, y la bandeja espera aquí. En una sola se bloquearían.
        let session = SessionManagerProxy::new(&Connection::session()?)?;
        let flags = if keep_screen { SUSPEND | IDLE } else { SUSPEND };
        let reason = crate::lang::tr("moka keeps the computer awake", "moka mantiene despierto el equipo");
        let cookie = session.inhibit("moka", 0, reason, flags)?;
        Ok(Inhibitor { session, cookie })
    }

    impl Inhibitor {
        pub fn release(self) -> zbus::Result<()> {
            self.session.uninhibit(self.cookie)
        }
    }
}

/// Windows lo asocia a un hilo: uno por inhibidor, que espera hasta que se suelta.
#[cfg(windows)]
mod imp {
    use std::io;
    use std::sync::mpsc::{Sender, channel};
    use std::thread::{self, JoinHandle};
    use windows_sys::Win32::System::Power::{ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState};

    pub struct Inhibitor {
        release: Sender<()>,
        thread: JoinHandle<()>,
    }

    pub fn hold(keep_screen: bool) -> io::Result<Inhibitor> {
        let flags = ES_CONTINUOUS | ES_SYSTEM_REQUIRED | if keep_screen { ES_DISPLAY_REQUIRED } else { 0 };
        let (release, released) = channel();
        let (answer, answered) = channel();
        let thread = thread::spawn(move || {
            // SAFETY: solo recibe opciones y afecta a este hilo.
            let _ = answer.send(unsafe { SetThreadExecutionState(flags) } != 0);
            let _ = released.recv();
            unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
        });
        match answered.recv() {
            Ok(true) => Ok(Inhibitor { release, thread }),
            _ => Err(io::Error::other(crate::lang::tr("Windows refused", "Windows lo rechazó"))),
        }
    }

    impl Inhibitor {
        pub fn release(self) -> io::Result<()> {
            drop(self.release);
            self.thread
                .join()
                .map_err(|_| io::Error::other(crate::lang::tr("the thread holding it failed", "falló el hilo que lo mantenía")))
        }
    }
}

/// macOS trae `caffeinate`; con `-w` termina también si moka muere.
#[cfg(target_os = "macos")]
mod imp {
    use std::io;
    use std::process::{Child, Command, id};

    pub struct Inhibitor(Child);

    pub fn hold(keep_screen: bool) -> io::Result<Inhibitor> {
        let mut caffeinate = Command::new("/usr/bin/caffeinate");
        caffeinate.args([if keep_screen { "-di" } else { "-i" }, "-w", &id().to_string()]).spawn().map(Inhibitor)
    }

    impl Inhibitor {
        pub fn release(mut self) -> io::Result<()> {
            self.0.kill()?;
            self.0.wait().map(drop)
        }
    }
}

#[cfg(all(test, not(target_os = "linux")))]
mod tests {
    #[test]
    fn the_system_accepts_and_releases_it() {
        for keep_screen in [false, true] {
            super::hold(keep_screen).unwrap().release().unwrap();
        }
    }
}
