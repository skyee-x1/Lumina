use crate::player::VideoSurface;
use eframe::{egui, egui_glow};
use std::sync::Arc;

/// Paint the video full-window through an egui GL paint callback.
/// Everything egui draws afterwards (controls, overlays) is composited on top.
pub fn paint(painter: &egui::Painter, rect: egui::Rect, surface: Arc<VideoSurface>) {
    let cb = egui_glow::CallbackFn::new(move |info, _painter| {
        let [w, h] = info.screen_size_px;
        // eframe/glow renders straight to the default framebuffer (fbo 0).
        surface.render(0, w as i32, h as i32);
    });
    painter.add(egui::PaintCallback {
        rect,
        callback: Arc::new(cb),
    });
}
