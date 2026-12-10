//! Non-video visuals: welcome screen, audio artwork, drop overlay, toast, title.

use super::icons::{self, Icon};
use super::theme::{self, ACCENT, TEXT, TEXT_DIM};
use eframe::egui::{
    self, vec2, Align2, Area, Color32, FontId, Id, LayerId, Order, Painter, Pos2, Rect, Sense, Stroke,
};

fn backdrop(p: &Painter, rect: Rect) {
    theme::vgradient(p, rect, Color32::from_rgb(19, 21, 31), Color32::from_rgb(10, 11, 15));
    // soft accent glow: a few translucent concentric discs
    let c = rect.center() - vec2(0.0, rect.height() * 0.08);
    for i in 0..7 {
        let r = 260.0 - i as f32 * 34.0;
        p.circle_filled(c, r, ACCENT.gamma_multiply(0.018));
    }
}

/// Returns true when "Open files" was clicked.
pub fn welcome(ui: &mut egui::Ui, rect: Rect) -> bool {
    let p = ui.painter_at(rect);
    backdrop(&p, rect);
    let c = rect.center() - vec2(0.0, 30.0);
    p.circle_filled(c, 46.0, Color32::from_white_alpha(14));
    p.circle_stroke(c, 46.0, Stroke::new(1.0, Color32::from_white_alpha(30)));
    icons::paint(&p, Icon::Play, c + vec2(2.0, 0.0), 40.0, TEXT);
    p.text(c + vec2(0.0, 84.0), Align2::CENTER_CENTER, "Drop a video or audio file", FontId::proportional(22.0), TEXT);
    p.text(
        c + vec2(0.0, 112.0),
        Align2::CENTER_CENTER,
        "MP4 · MKV · AVI · MP3 · WAV · FLAC and more",
        FontId::proportional(13.5),
        TEXT_DIM,
    );
    let btn = Rect::from_center_size(c + vec2(0.0, 160.0), vec2(150.0, 40.0));
    let resp = ui.interact(btn, Id::new("welcome_open"), Sense::click());
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    p.rect_filled(btn, 20.0, ACCENT.lerp_to_gamma(Color32::from_rgb(150, 164, 255), h));
    p.text(btn.center(), Align2::CENTER_CENTER, "Open files", FontId::proportional(14.5), Color32::from_rgb(14, 15, 22));
    p.text(
        c + vec2(0.0, 206.0),
        Align2::CENTER_CENTER,
        "Space play · ←/→ seek · ↑/↓ volume · F fullscreen · M mute · P playlist",
        FontId::proportional(12.0),
        TEXT_DIM.gamma_multiply(0.8),
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Artwork-style page for audio-only playback.
pub fn audio_page(ui: &mut egui::Ui, rect: Rect, title: &str) {
    let p = ui.painter_at(rect);
    backdrop(&p, rect);
    let c: Pos2 = rect.center() - vec2(0.0, 40.0);
    p.circle_filled(c, 74.0, Color32::from_white_alpha(12));
    p.circle_stroke(c, 74.0, Stroke::new(1.0, Color32::from_white_alpha(28)));
    p.circle_stroke(c, 94.0, Stroke::new(1.0, Color32::from_white_alpha(12)));
    icons::paint(&p, Icon::Music, c, 56.0, ACCENT);
    p.text(c + vec2(0.0, 128.0), Align2::CENTER_CENTER, title, FontId::proportional(22.0), TEXT);
}

pub fn drop_overlay(ctx: &egui::Context) {
    let rect = ctx.content_rect();
    let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("drop_overlay")));
    p.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(8, 9, 14, 200));
    let r = rect.shrink(28.0);
    // dashed rounded frame
    let stroke = Stroke::new(2.0, ACCENT);
    let (x0, x1, y0, y1) = (r.left(), r.right(), r.top(), r.bottom());
    for (a, b) in [
        (egui::pos2(x0, y0), egui::pos2(x1, y0)),
        (egui::pos2(x1, y0), egui::pos2(x1, y1)),
        (egui::pos2(x1, y1), egui::pos2(x0, y1)),
        (egui::pos2(x0, y1), egui::pos2(x0, y0)),
    ] {
        p.extend(egui::Shape::dashed_line(&[a, b], stroke, 12.0, 8.0));
    }
    let c = rect.center();
    icons::paint(&p, Icon::Open, c - vec2(0.0, 28.0), 54.0, ACCENT);
    p.text(c + vec2(0.0, 24.0), Align2::CENTER_CENTER, "Drop to play", FontId::proportional(26.0), TEXT);
    p.text(c + vec2(0.0, 56.0), Align2::CENTER_CENTER, "Hold Shift to add to the playlist", FontId::proportional(13.5), TEXT_DIM);
}

pub fn toast(ctx: &egui::Context, text: &str, alpha: f32) {
    Area::new(Id::new("toast"))
        .order(Order::Tooltip)
        .anchor(Align2::CENTER_TOP, vec2(0.0, 36.0))
        .interactable(false)
        .show(ctx, |ui| {
            ui.set_opacity(alpha);
            theme::glass_frame()
                .corner_radius(14)
                .inner_margin(egui::Margin::symmetric(18, 9))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(text).size(15.0).color(TEXT));
                });
        });
}

/// Title shown top-left together with the controls.
pub fn top_title(ctx: &egui::Context, title: &str, opacity: f32) {
    if opacity <= 0.01 || title.is_empty() {
        return;
    }
    let rect = ctx.content_rect();
    let p = ctx.layer_painter(LayerId::new(Order::Middle, Id::new("top_scrim")));
    let band = Rect::from_min_size(rect.min, vec2(rect.width(), 90.0));
    theme::vgradient(&p, band, Color32::from_black_alpha((150.0 * opacity) as u8), Color32::TRANSPARENT);
    p.text(
        rect.min + vec2(24.0, 26.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(16.0),
        TEXT.gamma_multiply(opacity),
    );
}
