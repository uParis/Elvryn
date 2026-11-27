#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
// le moteur, sous les mêmes chemins qu'avant
use elvryn_core::{camera, doc, editor, export, tools};
mod files;
mod i18n;
mod prefs;
mod ui;
mod view;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Elvryn")
            .with_inner_size([1080.0, 720.0])
            .with_min_inner_size([480.0, 320.0])
            // la barre de titre est dessinée par l'application
            .with_decorations(false)
            .with_icon(ui::icons::app_icon(64)),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Elvryn",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
