//! Aspecto de la ventana: manchas de color, tarjetas, borde con degradado y letra Atkinson Hyperlegible, con acento
//! de café. Los fondos y la línea vienen de clipo.
use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Mesh, Pos2, Rect, Stroke, StrokeKind, pos2, vec2,
};
use std::sync::Arc;

pub struct Palette {
    pub dark: bool,
    pub background: Color32,
    pub surface: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_2: Color32,
    pub accent_soft: Color32,
    pub error: Color32,
}

const LIGHT: Palette = Palette {
    dark: false,
    background: Color32::from_rgb(250, 246, 241),
    surface: Color32::from_rgb(255, 255, 255),
    border: Color32::from_rgb(230, 218, 205),
    text: Color32::from_rgb(43, 29, 22),
    muted: Color32::from_rgb(112, 91, 77),
    accent: Color32::from_rgb(111, 78, 55),
    accent_2: Color32::from_rgb(192, 133, 82),
    accent_soft: Color32::from_rgb(245, 233, 220),
    error: Color32::from_rgb(180, 35, 24),
};

const DARK: Palette = Palette {
    dark: true,
    background: Color32::from_rgb(23, 17, 14),
    surface: Color32::from_rgb(35, 27, 22),
    border: Color32::from_rgb(66, 50, 40),
    text: Color32::from_rgb(245, 235, 224),
    muted: Color32::from_rgb(190, 168, 150),
    accent: Color32::from_rgb(212, 165, 116),
    accent_2: Color32::from_rgb(160, 106, 66),
    accent_soft: Color32::from_rgb(58, 42, 31),
    error: Color32::from_rgb(248, 150, 130),
};

/// En Linux egui no sabe si el escritorio está en claro u oscuro; se lo preguntamos a GNOME al abrir.
#[cfg(target_os = "linux")]
pub fn palette(_: &egui::Context) -> Palette {
    let output = std::process::Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "color-scheme"]).output();
    if output.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("prefer-dark")) { DARK } else { LIGHT }
}

#[cfg(not(target_os = "linux"))]
pub fn palette(ctx: &egui::Context) -> Palette {
    if ctx.system_theme() == Some(egui::Theme::Dark) { DARK } else { LIGHT }
}

/// Un SVG de 128 × 128 píxeles.
pub fn picture(svg: &[u8]) -> egui::ColorImage {
    let size = egui::SizeHint::Size { width: 128, height: 128, maintain_aspect_ratio: true };
    egui_extras::image::load_svg_bytes_with_size(svg, size, &Default::default()).expect("el SVG va en el ejecutable")
}

pub fn app_icon() -> egui::IconData {
    let picture = picture(include_bytes!("../assets/moka.svg"));
    let [width, height] = picture.resolution().map(|side| side as u32);
    let rgba = picture.pixels().iter().flat_map(|pixel| pixel.to_srgba_unmultiplied()).collect();
    egui::IconData { rgba, width, height }
}

pub fn install(ctx: &egui::Context, p: &Palette) {
    let mut fonts = FontDefinitions::default();
    let atkinson = FontData::from_static(include_bytes!("../assets/AtkinsonHyperlegibleNext.ttf"));
    fonts.font_data.insert("atkinson".into(), Arc::new(atkinson));
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "atkinson".into());
    ctx.set_fonts(fonts);

    ctx.set_theme(if p.dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|style| {
        style.spacing.button_padding = vec2(12.0, 6.0);
        style.spacing.interact_size.y = 32.0;
        let visuals = &mut style.visuals;
        visuals.override_text_color = Some(p.text);
        visuals.extreme_bg_color = p.background;
        visuals.selection.bg_fill = p.accent_soft;
        visuals.selection.stroke = Stroke::new(2.0, p.accent);
        let widgets = &mut visuals.widgets;
        for (widget, fill, border) in [
            (&mut widgets.inactive, p.surface, p.border),
            (&mut widgets.hovered, p.accent_soft, p.accent),
            (&mut widgets.active, p.accent_soft, p.accent),
        ] {
            widget.weak_bg_fill = fill;
            widget.bg_fill = fill;
            widget.bg_stroke = Stroke::new(1.0, border);
            widget.corner_radius = CornerRadius::same(9);
            widget.expansion = 0.0;
        }
    });
}

/// Fondo con manchas suaves de los dos acentos.
pub fn backdrop(painter: &egui::Painter, rect: Rect, p: &Palette) {
    const SIDE: u32 = 24;
    let mut mesh = Mesh::default();
    for row in 0..=SIDE {
        for column in 0..=SIDE {
            let point = rect.min + rect.size() * vec2(column as f32, row as f32) / SIDE as f32;
            mesh.colored_vertex(point, blob_color(rect, point, p));
            if row > 0 && column > 0 {
                let here = row * (SIDE + 1) + column;
                let above = here - SIDE - 1;
                mesh.add_triangle(above - 1, above, here - 1);
                mesh.add_triangle(above, here, here - 1);
            }
        }
    }
    painter.add(mesh);
}

fn blob_color(rect: Rect, point: Pos2, p: &Palette) -> Color32 {
    let at = (point - rect.min) / rect.size();
    let blobs = [(0.05, 0.0, 0.6, 0.26, p.accent), (1.0, 0.0, 0.55, 0.24, p.accent_2), (0.85, 1.05, 0.5, 0.14, p.accent)];
    blobs.into_iter().fold(p.background, |color, (x, y, radius, strength, blob)| {
        let distance = (at - vec2(x, y)).length() / radius;
        color.lerp_to_gamma(blob, strength * (1.0 - distance).max(0.0).powi(2))
    })
}

/// Línea fina con degradado entre los dos acentos.
pub fn gradient_line(painter: &egui::Painter, rect: Rect, p: &Palette) {
    let mut mesh = Mesh::default();
    for (x, color) in [(rect.left(), p.accent), (rect.center().x, p.accent_2), (rect.right(), Color32::TRANSPARENT)] {
        mesh.colored_vertex(pos2(x, rect.top()), color);
        mesh.colored_vertex(pos2(x, rect.bottom()), color);
    }
    for i in [0, 2] {
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 3, i + 2);
    }
    painter.add(mesh);
}

/// Marco de una tarjeta. La elegida lleva fondo suave y borde de acento; el foco del teclado, un borde más grueso.
pub fn card(painter: &egui::Painter, rect: Rect, selected: bool, hovered: bool, focused: bool, p: &Palette) {
    let fill = if selected { p.accent_soft } else { p.surface };
    let width = if focused {
        3.0
    } else if selected {
        2.0
    } else {
        1.0
    };
    let color = if selected || hovered || focused { p.accent } else { p.border };
    painter.rect(rect, 12, fill, Stroke::new(width, color), StrokeKind::Inside);
}
