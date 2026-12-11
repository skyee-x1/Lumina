use super::icons::{self, Icon};
use super::theme::{ACCENT, TEXT, TEXT_DIM};
use eframe::egui::{
    self, vec2, Align2, Color32, CursorIcon, FontId, Rect, Response, Sense, Ui, Vec2,
};

/// Round icon button with animated hover / press feedback.
pub fn icon_button(ui: &mut Ui, icon: Icon, box_size: f32, icon_size: f32, active: bool, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(box_size), Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let down = resp.is_pointer_button_down_on();
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let alpha = (hover * 30.0) as u8 + if down { 16 } else { 0 };
        p.circle_filled(rect.center(), box_size * 0.5 * (0.9 + 0.1 * hover), Color32::from_white_alpha(alpha));
        let col = if active { ACCENT } else { TEXT_DIM.lerp_to_gamma(TEXT, hover) };
        let scale = 1.0 + 0.07 * hover - if down { 0.1 } else { 0.0 };
        icons::paint(p, icon, rect.center(), icon_size * scale, col);
    }
    resp.on_hover_text(tip).on_hover_cursor(CursorIcon::PointingHand)
}

/// Small rounded text button (speed selector).
pub fn pill_button(ui: &mut Ui, text: &str, tip: &str) -> Response {
    let size = vec2(54.0, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect_filled(rect, 14.0, Color32::from_white_alpha(10 + (hover * 24.0) as u8));
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(13.0),
            TEXT_DIM.lerp_to_gamma(TEXT, hover),
        );
    }
    resp.on_hover_text(tip).on_hover_cursor(CursorIcon::PointingHand)
}

pub struct SliderOut {
    /// Fraction under the pointer while hovering (0..1) and its x position.
    pub hover: Option<(f32, f32)>,
    /// New value while clicking / dragging.
    pub value: Option<f32>,
    /// Pointer released (end of drag, or a plain click).
    pub released: bool,
    pub rect: Rect,
}

/// Custom slider: thin track that grows on hover, knob that fades in.
pub fn track_slider(ui: &mut Ui, width: f32, value: f32, color: Color32, color2: Color32) -> SliderOut {
    let height = 22.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());
    let active = resp.hovered() || resp.dragged();
    let t = ui.ctx().animate_bool_with_time(resp.id.with("grow"), active, 0.14);
    let knob_r = 6.5;
    let (x0, x1) = (rect.left() + knob_r, rect.right() - knob_r);
    let frac_at = |x: f32| ((x - x0) / (x1 - x0)).clamp(0.0, 1.0);

    let hover = resp.hover_pos().map(|p| (frac_at(p.x), p.x.clamp(x0, x1)));
    let mut value_out = None;
    if resp.dragged() || resp.clicked() || resp.drag_started() {
        if let Some(p) = resp.interact_pointer_pos() {
            value_out = Some(frac_at(p.x));
        }
    }
    let released = resp.drag_stopped() || resp.clicked();

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let thick = 4.0 + 2.5 * t;
        let cy = rect.center().y;
        let track = Rect::from_min_max(egui::pos2(x0, cy - thick / 2.0), egui::pos2(x1, cy + thick / 2.0));
        p.rect_filled(track, thick / 2.0, Color32::from_white_alpha(38));
        let fx = x0 + (x1 - x0) * value.clamp(0.0, 1.0);
        // gradient fill (colour follows the position along the full track) with round caps
        let fill = Rect::from_min_max(track.min, egui::pos2(fx, track.max.y));
        let end_col = color.lerp_to_gamma(color2, value.clamp(0.0, 1.0));
        p.circle_filled(egui::pos2(x0, cy), thick / 2.0, color);
        if fill.width() > 0.5 {
            super::theme::hgradient(p, fill, color, end_col);
        }
        p.circle_filled(egui::pos2(fx, cy), thick / 2.0, end_col);
        if let Some((_, hx)) = hover {
            // faint "ghost" fill up to the hover position
            if hx > fx {
                let ghost = Rect::from_min_max(egui::pos2(fx, track.min.y), egui::pos2(hx, track.max.y));
                p.rect_filled(ghost, 0.0, Color32::from_white_alpha(22));
            }
        }
        let r = knob_r * t;
        if r > 0.5 {
            p.circle_filled(egui::pos2(fx, cy + 1.0), r + 2.0, Color32::from_black_alpha((70.0 * t) as u8));
            p.circle_filled(egui::pos2(fx, cy), r, Color32::WHITE);
        }
    }
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let _ = resp;
    SliderOut { hover, value: value_out, released, rect }
}
