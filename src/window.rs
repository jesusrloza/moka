//! Ventana: los mismos controles que el menú de la barra, más los minutos a medida.
use crate::bus::{self, Mode, MokaProxy, Status};
use crate::theme::{self, Palette};
use eframe::egui::{
    self, Align, Align2, Button, CentralPanel, DragValue, FontId, Frame, Image, ImageSource, Key, Layout, Margin, Rect, RichText,
    Role, Sense, ViewportCommand, WidgetInfo, include_image, pos2, vec2,
};
use std::error::Error;
use std::time::{Duration, Instant, SystemTime};

struct Window {
    moka: MokaProxy<'static>,
    palette: Palette,
    status: Status,
    read: Instant,
    minutes: u32,
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let moka = bus::connect()?;
    let status = bus::unpack(moka.status()?);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("moka")
            .with_icon(theme::app_icon())
            .with_inner_size([420.0, 530.0])
            .with_resizable(false),
        // En X11 GNOME pone su propia barra de título; en Wayland la dibujaría egui, con botones ajenos al sistema.
        #[cfg(target_os = "linux")]
        event_loop_builder: Some(Box::new(|builder| {
            winit::platform::x11::EventLoopBuilderExtX11::with_x11(builder);
        })),
        ..Default::default()
    };
    let create = |cc: &eframe::CreationContext| -> Result<Box<dyn eframe::App>, _> {
        let palette = theme::palette(&cc.egui_ctx);
        theme::install(&cc.egui_ctx, &palette);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Ok(Box::new(Window { moka, palette, status, read: Instant::now(), minutes: 45 }))
    };
    Ok(eframe::run_native("Moka", options, Box::new(create))?)
}

fn remaining(end: SystemTime) -> String {
    let minutes = end.duration_since(SystemTime::now()).unwrap_or_default().as_secs().div_ceil(60);
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("quedan {m} min"),
        (h, 0) => format!("quedan {h} h"),
        (h, m) => format!("quedan {h} h {m} min"),
    }
}

impl Window {
    fn send(&mut self, result: zbus::Result<()>) {
        if let Err(e) = result {
            self.status.error = e.to_string();
            return;
        }
        self.refresh();
    }

    fn refresh(&mut self) {
        match self.moka.status() {
            Ok(raw) => self.status = bus::unpack(raw),
            Err(_) => {
                self.status.mode = Mode::Off;
                self.status.error = "Moka se cerró. Vuelve a abrirla para usarla.".into();
            }
        }
    }

    fn header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(Image::new(include_image!("../assets/moka.svg")).fit_to_exact_size(vec2(60.0, 60.0)));
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(4.0);
                ui.label(RichText::new("Moka").size(26.0).strong());
                let mut text = bus::describe(self.status.mode);
                if let Mode::Until(end) = self.status.mode {
                    text = format!("{text} · {}", remaining(end));
                }
                ui.label(RichText::new(text).size(14.5).color(self.palette.muted));
            });
        });
        ui.add_space(10.0);
        let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 2.0), Sense::hover());
        theme::gradient_line(ui.painter(), line, &self.palette);
        ui.add_space(6.0);
    }

    fn mode_card(&self, ui: &mut egui::Ui, icon: ImageSource<'static>, name: &str, about: &str, selected: bool) -> bool {
        let p = &self.palette;
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 68.0), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, format!("{name}. {about}")));
        theme::card(ui.painter(), rect, selected, response.hovered(), response.has_focus(), p);
        let picture = Rect::from_center_size(pos2(rect.left() + 38.0, rect.center().y), vec2(36.0, 36.0));
        Image::new(icon).tint(if selected { p.accent } else { p.muted }).paint_at(ui, picture);
        let left = rect.left() + 72.0;
        let text = |y, align, text: &str, size, color| {
            ui.painter().text(pos2(left, rect.center().y + y), align, text, FontId::proportional(size), color);
        };
        text(-1.0, Align2::LEFT_BOTTOM, name, 17.0, p.text);
        text(2.0, Align2::LEFT_TOP, about, 13.5, p.muted);
        response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }

    fn times(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (label, minutes) in [("30 min", 30), ("1 h", 60), ("2 h", 120)] {
                if ui.button(label).clicked() {
                    self.send(self.moka.timed(minutes));
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = RichText::new("Iniciar").color(self.palette.background).strong();
                if ui.add(Button::new(label).fill(self.palette.accent)).clicked() {
                    self.send(self.moka.timed(self.minutes));
                }
                let minutes = DragValue::new(&mut self.minutes).range(1..=24 * 60).suffix(" min");
                ui.add(minutes).on_hover_text("Arrastra, o haz clic para escribir los minutos");
            });
        });
    }

    fn screen_switch(&mut self, ui: &mut egui::Ui) {
        let on = self.status.keep_screen;
        let (name, about) = ("Mantener pantalla encendida", "Si no, se apaga y bloquea como siempre");
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, on, format!("{name}. {about}")));
        let p = &self.palette;
        theme::card(ui.painter(), rect, false, response.hovered(), response.has_focus(), p);
        let painter = ui.painter();
        let left = rect.left() + 18.0;
        painter.text(pos2(left, rect.center().y), Align2::LEFT_BOTTOM, name, FontId::proportional(15.5), p.text);
        painter.text(pos2(left, rect.center().y + 2.0), Align2::LEFT_TOP, about, FontId::proportional(13.0), p.muted);
        let track = Rect::from_center_size(pos2(rect.right() - 40.0, rect.center().y), vec2(44.0, 24.0));
        painter.rect_filled(track, 12, if on { p.accent } else { p.muted });
        let knob = if on { track.right() - 12.0 } else { track.left() + 12.0 };
        painter.circle_filled(pos2(knob, track.center().y), 8.5, p.background);
        if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.send(self.moka.keep_screen(!on));
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        // Windows y macOS dicen si van en claro u oscuro con la ventana ya abierta, y avisan si cambia.
        if cfg!(not(target_os = "linux")) {
            let palette = theme::palette(ui.ctx());
            if palette.dark != self.palette.dark {
                theme::install(ui.ctx(), &palette);
                self.palette = palette;
            }
        }
        // El menú de la barra también cambia el estado: se vuelve a leer mientras la ventana esté abierta.
        if self.read.elapsed() >= Duration::from_secs(1) {
            self.refresh();
            self.read = Instant::now();
        }
        ui.ctx().request_repaint_after(Duration::from_secs(1));
        if ui.input(|i| i.key_pressed(Key::Escape)) && ui.memory(|m| m.focused().is_none()) {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
        theme::backdrop(ui.painter(), ui.max_rect(), &self.palette);
        CentralPanel::default().frame(Frame::new().inner_margin(Margin::same(20))).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 10.0;
            self.header(ui);
            let mode = self.status.mode;
            let icon = include_image!("../assets/moka-off-symbolic.svg");
            if self.mode_card(ui, icon, "Apagado", "Suspende y atenúa según tu sistema", mode == Mode::Off) {
                self.send(self.moka.turn_off());
            }
            let icon = include_image!("../assets/moka-always-symbolic.svg");
            if self.mode_card(ui, icon, "Siempre activo", "No suspende hasta que lo apagues", mode == Mode::Always) {
                self.send(self.moka.always());
            }
            let icon = include_image!("../assets/moka-timed-symbolic.svg");
            let about = match mode {
                Mode::Until(_) => format!("En marcha; toca para reiniciar con {} min", self.minutes),
                _ => format!("Empieza con {} min; luego se apaga solo", self.minutes),
            };
            if self.mode_card(ui, icon, "Por tiempo", &about, matches!(mode, Mode::Until(_))) {
                self.send(self.moka.timed(self.minutes));
            }
            self.times(ui);
            ui.add_space(4.0);
            self.screen_switch(ui);
            let (note, color) = match self.status.error.as_str() {
                "" => ("Cerrar la tapa sigue suspendiendo el equipo.", self.palette.muted),
                error => (error, self.palette.error),
            };
            ui.label(RichText::new(note).size(13.0).color(color));
        });
    }
}
