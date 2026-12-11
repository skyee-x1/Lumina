use eframe::egui::{
    self, epaint::Shadow, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Stroke,
    TextStyle, Visuals,
};

pub const BG: [f32; 4] = [0.043, 0.047, 0.063, 1.0];
pub const ACCENT: Color32 = Color32::from_rgb(150, 126, 255);
pub const CRIMSON: Color32 = Color32::from_rgb(220, 20, 60);
pub const CRIMSON_LIGHT: Color32 = Color32::from_rgb(255, 64, 98);
pub const CRIMSON_DARK: Color32 = Color32::from_rgb(168, 10, 46);
pub const ACCENT2: Color32 = Color32::from_rgb(236, 100, 214);
pub const TEXT: Color32 = Color32::from_rgb(236, 238, 245);
pub const TEXT_DIM: Color32 = Color32::from_rgb(150, 156, 175);

pub fn glass_fill() -> Color32 {
    Color32::from_rgba_unmultiplied(20, 22, 30, 206)
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    let mut v = Visuals::dark();
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = glass_fill();
    v.extreme_bg_color = Color32::from_rgb(14, 15, 20);
    v.selection.bg_fill = ACCENT.gamma_multiply(0.45);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_white_alpha(18));
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
    ] {
        w.corner_radius = CornerRadius::same(10);
    }
    v.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    ctx.set_visuals(v);

    ctx.style_mut_of(egui::Theme::Dark, |s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.interaction.tooltip_delay = 0.4;
        s.text_styles = [
            (TextStyle::Heading, FontId::new(20.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
        ]
        .into();
    });
}

/// Translucent "glass" card with a hairline border and soft shadow.
pub fn glass_frame() -> Frame {
    Frame::NONE
        .fill(glass_fill())
        .stroke(Stroke::new(1.0, Color32::from_white_alpha(26)))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(16, 12))
        .shadow(Shadow {
            offset: [0, 10],
            blur: 30,
            spread: 0,
            color: Color32::from_black_alpha(130),
        })
}

/// Vertical gradient quad (used for the legibility scrims).
pub fn vgradient(painter: &egui::Painter, rect: egui::Rect, top: Color32, bottom: Color32) {
    use egui::epaint::{Mesh, Vertex, WHITE_UV};
    let mut m = Mesh::default();
    let v = |pos, color| Vertex { pos, uv: WHITE_UV, color };
    m.vertices.push(v(rect.left_top(), top));
    m.vertices.push(v(rect.right_top(), top));
    m.vertices.push(v(rect.right_bottom(), bottom));
    m.vertices.push(v(rect.left_bottom(), bottom));
    m.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(egui::Shape::mesh(m));
}

/// Horizontal gradient quad.
pub fn hgradient(painter: &egui::Painter, rect: egui::Rect, left: Color32, right: Color32) {
    use egui::epaint::{Mesh, Vertex, WHITE_UV};
    let mut m = Mesh::default();
    let v = |pos, color| Vertex { pos, uv: WHITE_UV, color };
    m.vertices.push(v(rect.left_top(), left));
    m.vertices.push(v(rect.right_top(), right));
    m.vertices.push(v(rect.right_bottom(), right));
    m.vertices.push(v(rect.left_bottom(), left));
    m.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(egui::Shape::mesh(m));
}

/// Filled disc with a diagonal two-colour gradient (top-left -> bottom-right).
pub fn gradient_disc(painter: &egui::Painter, center: egui::Pos2, radius: f32, c1: Color32, c2: Color32) {
    use egui::epaint::{Mesh, Vertex, WHITE_UV};
    const N: u32 = 48;
    let mut m = Mesh::default();
    m.vertices.push(Vertex { pos: center, uv: WHITE_UV, color: c1.lerp_to_gamma(c2, 0.5) });
    for i in 0..N {
        let a = i as f32 / N as f32 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        let t = (0.5 + 0.35 * (c + s)).clamp(0.0, 1.0);
        m.vertices.push(Vertex {
            pos: center + egui::vec2(c, s) * radius,
            uv: WHITE_UV,
            color: c1.lerp_to_gamma(c2, t),
        });
    }
    for i in 0..N {
        m.indices.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % N]);
    }
    painter.add(egui::Shape::mesh(m));
}
