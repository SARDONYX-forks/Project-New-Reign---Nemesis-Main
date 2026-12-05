// Hide the console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod engine;
mod mods;

fn main() -> eframe::Result {
    let config = config::Config::load();

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Nemesis Unlimited Behavior Engine")
        .with_inner_size([config.width, config.height])
        .with_min_inner_size([640.0, 480.0]);

    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../resources/icon.png")) {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Nemesis Unlimited Behavior Engine",
        options,
        Box::new(|cc| Ok(Box::new(app::NemesisApp::new(cc, config)))),
    )
}
