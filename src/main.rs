#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod canvas;
mod files;
mod i18n;
mod platform;
mod prefs;
mod sound;
mod ui;
#[cfg(target_family = "wasm")]
mod web;

// le moteur, sous les mêmes chemins qu'avant
use elvryn_core::{camera, doc, editor, export, geometry, index, tools};

use gpui_kit::{
    App, AppContext, Bounds, CursorHideMode, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

fn main() {
    // dans le navigateur : un seul fil d'exécution, la page n'a pas besoin d'en-têtes spéciaux
    #[cfg(target_family = "wasm")]
    let application = {
        gpui_kit::platform::web_init();
        gpui_kit::platform::single_threaded_web()
    };
    #[cfg(not(target_family = "wasm"))]
    let application = gpui_kit::application();
    application.with_assets(assets::Assets).run(|cx: &mut App| {
        gpui_kit::init(cx);
        #[cfg(target_family = "wasm")]
        cx.text_system()
            .add_fonts(vec![
                std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Selawik-Regular.ttf")),
                std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Selawik-Bold.ttf")),
            ])
            .expect("police Selawik");
        // une touche de raccourci ne doit pas faire disparaître le curseur
        cx.set_cursor_hide_mode(CursorHideMode::Never);
        // la dernière fenêtre fermée, l'application s'arrête
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        // assez large pour toute la barre d'outils sur une ligne, sans déborder de l'écran
        let screen = cx.primary_display().map(|d| d.visible_bounds().size);
        let fit = |want: f32, have: Option<gpui_kit::Pixels>| {
            have.map_or(want, |h| want.min(f32::from(h) - 80.0).max(480.0))
        };
        let width = fit(1240.0, screen.map(|s| s.width));
        let height = fit(800.0, screen.map(|s| s.height));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(width), px(height)),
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
