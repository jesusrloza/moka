//! La cafetera junto al reloj de Windows o en la barra de menús de macOS. Los dos exigen que la bandeja viva en el hilo
//! principal; el resto cambia el estado con `Handle` y avisa para que se redibuje.
use crate::bus::{self, Mode, RawStatus};
use crate::daemon::{State, TIMES, after};
use crate::lang::tr;
use crate::theme;
use eframe::egui::Color32;
use std::error::Error;
use std::sync::{Arc, Mutex};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::window::WindowId;

enum Event {
    Changed,
    Menu(MenuId),
    Open,
}

pub struct Handle<T> {
    state: Arc<Mutex<T>>,
    events: EventLoopProxy<Event>,
}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        Handle { state: self.state.clone(), events: self.events.clone() }
    }
}

impl<T> Handle<T> {
    /// Cambia el estado y redibuja la bandeja; `None` si se ha cerrado. Igual que el `Handle` de Linux.
    pub fn update<R>(&self, change: impl FnOnce(&mut T) -> R) -> Option<R> {
        let result = change(&mut *self.state.lock().ok()?);
        self.events.send_event(Event::Changed).ok()?;
        Some(result)
    }
}

struct App<F> {
    handle: Handle<State>,
    /// Lo que se arranca una vez puesta la bandeja.
    start: Option<F>,
    tray: Option<TrayIcon>,
    /// Lo último dibujado: rehacer el menú sin cambios lo cerraría si está abierto.
    drawn: Option<RawStatus>,
    error: Option<Box<dyn Error>>,
}

pub fn run(state: State, start: impl FnOnce(Handle<State>) -> Result<(), Box<dyn Error>>) -> Result<(), Box<dyn Error>> {
    let mut builder = EventLoop::with_user_event();
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        builder.with_activation_policy(ActivationPolicy::Accessory); // sin icono en el Dock
    }
    let events = builder.build()?;
    let handle = Handle { state: Arc::new(Mutex::new(state)), events: events.create_proxy() };
    let proxy = events.create_proxy();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| drop(proxy.send_event(Event::Menu(event.id))))));
    let proxy = events.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |event| {
        // En macOS lo normal es que el clic abra el menú.
        if cfg!(windows)
            && matches!(event, TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. })
        {
            let _ = proxy.send_event(Event::Open);
        }
    }));
    let mut app = App { handle, start: Some(start), tray: None, drawn: None, error: None };
    events.run_app(&mut app)?;
    app.error.map_or(Ok(()), Err)
}

impl<F: FnOnce(Handle<State>) -> Result<(), Box<dyn Error>>> App<F> {
    fn draw(&mut self) -> Result<(), Box<dyn Error>> {
        let Ok(state) = self.handle.state.lock() else { return Err(tr("moka is closing", "moka se está cerrando").into()) };
        let (status, mode) = (bus::pack(&state.status), state.status.mode);
        drop(state);
        if self.drawn.as_ref() == Some(&status) {
            return Ok(());
        }
        let (_, _, keep_screen, error, _) = &status;
        let menu = Menu::new();
        menu.append(&MenuItem::new(bus::describe(mode), false, None))?;
        if !error.is_empty() {
            menu.append(&MenuItem::new(error, false, None))?;
        }
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&CheckMenuItem::with_id("off", tr("Off", "Apagado"), true, mode == Mode::Off, None))?;
        menu.append(&CheckMenuItem::with_id("always", tr("Always on", "Siempre activo"), true, mode == Mode::Always, None))?;
        for (english, spanish, minutes) in TIMES {
            menu.append(&MenuItem::with_id(minutes.to_string(), tr(english, spanish), true, None))?;
        }
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&CheckMenuItem::with_id(
            "screen",
            tr("Keep the screen on", "Mantener pantalla encendida"),
            true,
            *keep_screen,
            None,
        ))?;
        menu.append(&MenuItem::with_id("open", tr("Open moka…", "Abrir moka…"), true, None))?;
        menu.append(&MenuItem::with_id("quit", tr("Quit", "Salir"), true, None))?;

        let tray = match &self.tray {
            Some(tray) => tray,
            None => self.tray.insert(TrayIconBuilder::new().with_menu_on_left_click(cfg!(target_os = "macos")).build()?),
        };
        #[cfg(target_os = "macos")]
        tray.set_icon_templated(Some(icon(mode)?))?;
        #[cfg(windows)]
        tray.set_icon(Some(icon(mode)?))?;
        tray.set_tooltip(Some(format!("moka. {}", bus::describe(mode))))?;
        tray.set_menu(Some(Box::new(menu)));
        self.drawn = Some(status);
        Ok(())
    }

    fn choose(&self, events: &ActiveEventLoop, id: &str) {
        let act = |change: &dyn Fn(&mut State)| {
            let _ = self.handle.update(change);
        };
        match id {
            "off" => act(&|state| state.set_mode(Mode::Off)),
            "always" => act(&|state| state.set_mode(Mode::Always)),
            "screen" => act(&|state| state.set_keep_screen(!state.status.keep_screen)),
            "open" => act(&State::open_window),
            "quit" => events.exit(),
            minutes => act(&|state| state.set_mode(minutes.parse().map_or(state.status.mode, after))),
        }
        // El sistema ya cambió la marca del menú por su cuenta: `draw` la pone según el estado real.
    }
}

impl<F: FnOnce(Handle<State>) -> Result<(), Box<dyn Error>>> ApplicationHandler<Event> for App<F> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        let Some(start) = self.start.take() else { return };
        if let Err(e) = self.draw().and_then(|()| start(self.handle.clone())) {
            self.error = Some(e);
            events.exit();
        }
    }

    fn user_event(&mut self, events: &ActiveEventLoop, event: Event) {
        match event {
            Event::Changed => {}
            Event::Menu(id) => {
                self.drawn = None;
                self.choose(events, id.as_ref());
            }
            Event::Open => self.choose(events, "open"),
        }
        if let Err(e) = self.draw() {
            eprintln!("moka: {}: {e}", tr("could not update the icon", "no pude actualizar el icono"));
        }
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
}

/// La silueta del modo. macOS la recolorea; en Windows va en un café que se ve sobre barra clara u oscura.
fn icon(mode: Mode) -> Result<Icon, tray_icon::BadIcon> {
    let picture = theme::picture(match mode {
        Mode::Off => include_bytes!("../assets/moka-off-symbolic.svg"),
        Mode::Until(_) => include_bytes!("../assets/moka-timed-symbolic.svg"),
        Mode::Always => include_bytes!("../assets/moka-always-symbolic.svg"),
    });
    let [r, g, b, _] = Color32::from_rgb(192, 133, 82).to_array();
    let rgba = picture.pixels().iter().flat_map(|pixel| [r, g, b, pixel.a()]).collect();
    let [width, height] = picture.resolution().map(|side| side as u32);
    Icon::from_rgba(rgba, width, height)
}
