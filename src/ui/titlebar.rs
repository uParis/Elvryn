//! Barre de titre dessinée par l'application, à la manière de macOS : trois pastilles en haut à
//! gauche, le titre au centre : le nom du croquis, puis celui du logiciel en plus discret.
//!
//! Chaque zone est déclarée à Windows (déplacement, fermeture, réduction, agrandissement) : les
//! gestes restent ceux du système, l'aimantation des fenêtres comprise, avec le menu des
//! dispositions de Windows 11 au survol de la pastille verte. Le double-clic sur la barre agrandit
//! la fenêtre ; les bords et les angles la redimensionnent.

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, Window,
    WindowControlArea, div, px, svg,
};

use super::icons::Icon;
use super::theme::{Colors, hex, mix};
use crate::app::Elvryn;

/// Hauteur de la barre.
pub const HEIGHT: f32 = 38.0;
/// Diamètre d'une pastille et écart entre deux, comme sur macOS.
const DOT: f32 = 13.0;
const GAP: f32 = 8.5;
const LEFT: f32 = 15.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Light {
    Close,
    Minimize,
    Zoom,
}

impl Light {
    const ALL: [Light; 3] = [Light::Close, Light::Minimize, Light::Zoom];

    /// Couleur de la pastille, de son liseré, et de son symbole.
    fn colors(self) -> (u32, u32, u32) {
        match self {
            Light::Close => (0xff5f57, 0xe0443e, 0x4d0000),
            Light::Minimize => (0xfebc2e, 0xdea123, 0x995700),
            Light::Zoom => (0x28c840, 0x1aab29, 0x006500),
        }
    }

    fn area(self) -> WindowControlArea {
        match self {
            Light::Close => WindowControlArea::Close,
            Light::Minimize => WindowControlArea::Min,
            Light::Zoom => WindowControlArea::Max,
        }
    }
}

impl Elvryn {
    pub fn titlebar(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let active = window.is_window_active();
        let maximized = window.is_maximized();
        // pas de tiret entre les deux noms : le nom du croquis, puis le logiciel en retrait
        let name = format!(
            "{}{}",
            if self.modified() { "*" } else { "" },
            self.file.name()
        );
        let name_color = if active {
            mix(c.weak, c.text, 0.6)
        } else {
            c.weak
        };
        div()
            .id("barre-de-titre")
            .flex_none()
            .h(px(HEIGHT))
            .w_full()
            .relative()
            .bg(c.title)
            .flex()
            // le titre, centré sur toute la largeur
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .px(px(LEFT + 3.0 * DOT + 2.0 * GAP + 16.0))
                    .text_size(px(13.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(
                                div()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(name_color)
                                    .child(name),
                            )
                            .child(div().flex_none().text_color(c.weak).child("Elvryn")),
                    ),
            )
            // Windows prend la première zone trouvée sous la souris : les zones ne se chevauchent
            // pas. Une bande à gauche pour déplacer, les pastilles, puis le reste de la barre.
            .child(
                div()
                    .id("deplacer-gauche")
                    .flex_none()
                    .w(px(LEFT - GAP / 2.0))
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            // les pastilles : en couleur dès que la souris approche du groupe, même fenêtre
            // inactive ; le symbole ne paraît que sur la pastille survolée
            .child(
                div()
                    .id("pastilles")
                    .flex_none()
                    .h_full()
                    .flex()
                    .group("pastilles")
                    .children(
                        Light::ALL
                            .into_iter()
                            .map(|light| traffic_light(light, active, maximized, &c)),
                    ),
            )
            .child(
                div()
                    .id("deplacer")
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    }
}

fn traffic_light(light: Light, active: bool, maximized: bool, c: &Colors) -> impl IntoElement {
    let (fill, rim, glyph) = light.colors();
    let (fill, rim, glyph) = (hex(fill), hex(rim), hex(glyph));
    let idle = c.idle_light;
    let idle_rim = mix(idle, hex(0x000000), 0.18);
    let icon = match light {
        Light::Close => Icon::Close,
        Light::Minimize => Icon::Minimize,
        Light::Zoom if maximized => Icon::Restore,
        Light::Zoom => Icon::Zoom,
    };
    let group = match light {
        Light::Close => "pastille-fermer",
        Light::Minimize => "pastille-reduire",
        Light::Zoom => "pastille-agrandir",
    };
    // la zone sensible déborde un peu de la pastille, comme sur macOS
    div()
        .id(group)
        .flex_none()
        .w(px(DOT + GAP))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .window_control_area(light.area())
        .group(group)
        .child(
            div()
                .size(px(DOT))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .when(active, |d| d.bg(fill).border_color(rim))
                .when(!active, |d| {
                    d.bg(idle)
                        .border_color(idle_rim)
                        .group_hover("pastilles", move |s| s.bg(fill).border_color(rim))
                })
                .child(
                    svg()
                        .path(icon.path())
                        .size(px(DOT - 2.0))
                        .text_color(glyph)
                        .invisible()
                        .group_hover(group, |s| s.visible()),
                ),
        )
}
