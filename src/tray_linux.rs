//! La cafetera en la barra superior de Linux (StatusNotifierItem).
use crate::bus::{self, Mode};
use crate::daemon::{State, TIMES, after};
use crate::lang::tr;
pub use ksni::blocking::Handle;
use ksni::blocking::TrayMethods;
use ksni::menu::{CheckmarkItem, MenuItem, RadioGroup, RadioItem, StandardItem};
use std::error::Error;
use std::path::PathBuf;
use std::{env, fs, io, process};

pub fn show(state: State) -> Result<Handle<State>, Box<dyn Error>> {
    install_icons()?;
    // Al iniciar sesión moka puede arrancar antes que la barra: espera a que aparezca en vez de fallar.
    Ok(state.assume_sni_available(true).spawn()?)
}

impl ksni::Tray for State {
    fn id(&self) -> String {
        "moka".into()
    }

    fn title(&self) -> String {
        format!("moka. {}", bus::describe(self.status.mode))
    }

    fn icon_theme_path(&self) -> String {
        icons_folder().unwrap_or_default().to_string_lossy().into()
    }

    fn icon_name(&self) -> String {
        match self.status.mode {
            Mode::Off => "moka-off-symbolic",
            Mode::Until(_) => "moka-timed-symbolic",
            Mode::Always => "moka-always-symbolic",
        }
        .into()
    }

    fn activate(&mut self, _: i32, _: i32) {
        self.open_window();
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let info = |label: String| StandardItem { label, enabled: false, ..Default::default() }.into();
        let mut items = vec![info(bus::describe(self.status.mode))];
        if !self.status.error.is_empty() {
            items.push(info(self.status.error.clone()));
        }
        let option = |label: &str| RadioItem { label: label.into(), ..Default::default() };
        items.extend([
            MenuItem::Separator,
            RadioGroup {
                selected: match self.status.mode {
                    Mode::Off => 0,
                    Mode::Always => 1,
                    // La hora de fin ya sale arriba; ninguna duración queda marcada porque el tiempo corre.
                    Mode::Until(_) => usize::MAX,
                },
                select: Box::new(|tray: &mut Self, chosen| {
                    tray.set_mode(match chosen {
                        0 => Mode::Off,
                        1 => Mode::Always,
                        n => after(TIMES[n - 2].2),
                    })
                }),
                options: [tr("Off", "Apagado"), tr("Always on", "Siempre activo")]
                    .into_iter()
                    .chain(TIMES.map(|(english, spanish, _)| tr(english, spanish)))
                    .map(option)
                    .collect(),
            }
            .into(),
            MenuItem::Separator,
            CheckmarkItem {
                label: tr("Keep the screen on", "Mantener pantalla encendida").into(),
                checked: self.status.keep_screen,
                activate: Box::new(|tray: &mut Self| tray.set_keep_screen(!tray.status.keep_screen)),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: tr("Open moka…", "Abrir moka…").into(),
                activate: Box::new(Self::open_window),
                ..Default::default()
            }
            .into(),
            StandardItem { label: tr("Quit", "Salir").into(), activate: Box::new(|_| process::exit(0)), ..Default::default() }
                .into(),
        ]);
        items
    }
}

fn icons_folder() -> io::Result<PathBuf> {
    Ok(PathBuf::from(
        env::var_os("XDG_RUNTIME_DIR").ok_or(io::Error::other(tr("XDG_RUNTIME_DIR is missing", "falta XDG_RUNTIME_DIR")))?,
    )
    .join("moka"))
}

/// GNOME lee los iconos de una carpeta; van dentro del ejecutable y se escriben en la temporal de la sesión.
fn install_icons() -> io::Result<()> {
    let dir = icons_folder()?;
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("moka-off-symbolic.svg"), include_bytes!("../assets/moka-off-symbolic.svg"))?;
    fs::write(dir.join("moka-timed-symbolic.svg"), include_bytes!("../assets/moka-timed-symbolic.svg"))?;
    fs::write(dir.join("moka-always-symbolic.svg"), include_bytes!("../assets/moka-always-symbolic.svg"))?;
    Ok(())
}
