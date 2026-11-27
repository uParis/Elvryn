#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod canvas;
mod files;
mod i18n;
mod platform;
mod prefs;
mod ui;

// le moteur, sous les mêmes chemins qu'avant
use elvryn_core::{camera, doc, editor, export, geometry, index, tools};

use gpui_kit::{
    App, AppContext, Bounds, CursorHideMode, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

fn main() {
    gpui_kit::application()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            // une touche de raccourci ne doit pas faire disparaître le curseur
            cx.set_cursor_hide_mode(CursorHideMode::Never);
            // la dernière fenêtre fermée, l'application s'arrête
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1080.0), px(720.0)),
                    cx,
                ))),
                window_min_size: Some(size(px(480.0), px(320.0))),
                // la barre de titre est dessinée par l'application
                titlebar: Some(TitlebarOptions {
                    title: Some("Elvryn".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                app_owns_titlebar_drag: true,
                ..Default::default()
            };
            let opened = gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| app::Elvryn::new(window, cx))
            });
            if opened.is_err() {
                cx.quit();
            }
            cx.activate(true);
        });
}
