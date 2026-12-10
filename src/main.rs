#![allow(deprecated)]
// Hide the console window in release builds on Windows.
#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

mod app;
mod player;
mod playlist;
mod ui;
mod util;
mod video;

use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result {
    // Files passed on the command line / "Open with Lumina".
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();

    // 64x64 RGBA window icon (taskbar / title bar).
    let icon = egui::IconData {
        rgba: include_bytes!("../assets/icon-64.rgba").to_vec(),
        width: 64,
        height: 64,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Lumina")
            .with_icon(std::sync::Arc::new(icon))
            .with_inner_size([1100.0, 660.0])
            .with_min_inner_size([640.0, 400.0])
            .with_drag_and_drop(true),
        multisampling: 0,
        depth_buffer: 0,
        ..Default::default()
    };

    eframe::run_native(
        "Lumina",
        options,
        Box::new(move |cc| {
            ui::theme::apply(&cc.egui_ctx);
            Ok(Box::new(app::App::new(cc, args)?))
        }),
    )
}
