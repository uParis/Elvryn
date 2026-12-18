//! Thèmes clair et sombre : les couleurs de l'interface, coins de 4 px partout.

use gpui_kit::{Hsla, Pixels, Rgba, px};

use crate::prefs::ThemeChoice;

/// Rayon des coins, partout.
pub const RADIUS: Pixels = px(4.0);
/// La police de Windows, rendue par DirectWrite.
#[cfg(not(target_family = "wasm"))]
pub const FONT: &str = "Segoe UI";
/// Dans le navigateur, Segoe UI n'existe pas : Selawik, sa jumelle libre de Microsoft, mêmes
/// largeurs, embarquée dans l'application.
#[cfg(target_family = "wasm")]
pub const FONT: &str = "Selawik";

/// `0xrrggbb` en couleur opaque.
pub fn hex(v: u32) -> Hsla {
    Rgba {
        r: ((v >> 16) & 0xff) as f32 / 255.0,
        g: ((v >> 8) & 0xff) as f32 / 255.0,
        b: (v & 0xff) as f32 / 255.0,
        a: 1.0,
    }
    .into()
}

/// La même couleur, avec une opacité de `a` (0 à 1).
pub fn alpha(c: Hsla, a: f32) -> Hsla {
    Hsla { a, ..c }
}

/// Mélange opaque de deux couleurs : `t` = 0 donne `a`, 1 donne `b`. Une icône grisée
/// reste opaque : une couleur transparente ferait ressortir chaque recouvrement du tracé.
pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b) = (Rgba::from(a), Rgba::from(b));
    let m = |x: f32, y: f32| x + (y - x) * t;
    Rgba {
        r: m(a.r, b.r),
        g: m(a.g, b.g),
        b: m(a.b, b.b),
        a: 1.0,
    }
    .into()
}

#[derive(Clone, Copy)]
pub struct Colors {
    pub dark: bool,
    /// La barre de titre : un gris un peu plus soutenu que la barre d'outils, pour que les
    /// deux ne forment pas un seul gros cadre.
    pub title: Hsla,
    pub panel: Hsla,
    pub text: Hsla,
    pub weak: Hsla,
    /// Séparateurs et contours discrets.
    pub line: Hsla,
    /// Fond d'un bouton survolé.
    pub hover: Hsla,
    /// Fond d'un champ, d'une touche, d'un interrupteur éteint.
    pub field: Hsla,
    /// Fenêtres et panneaux flottants.
    pub popup: Hsla,
    pub popup_line: Hsla,
    /// Sélection, outil actif, interrupteurs.
    pub accent: Hsla,
    /// Le rail du curseur d'épaisseur.
    pub rail: Hsla,
    /// Le contour d'une pastille de couleur, assez marqué pour qu'une pastille claire se voie.
    pub swatch_edge: Hsla,
    /// Les pastilles de la barre de titre quand la fenêtre est inactive.
    pub idle_light: Hsla,
    pub shadow: Hsla,
    /// Un interrupteur allumé, éteint : le vert et le gris d'Apple.
    pub switch_on: Hsla,
    pub switch_off: Hsla,
    /// Le choix exclusif : un rail gris, l'option choisie en relief par-dessus.
    pub segment: Hsla,
    pub segment_on: Hsla,
}

impl Colors {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                dark,
                title: hex(0x0f1012),
                panel: hex(0x17181a),
                text: hex(0xe3e4e7),
                weak: hex(0x9c9fa6),
                line: hex(0x2c2e32),
                hover: hex(0x35373c),
                field: hex(0x2b2d31),
                popup: hex(0x242528),
                popup_line: hex(0x34363a),
                accent: hex(0x4ea1ff),
                rail: hex(0x3a3c41),
                swatch_edge: alpha(hex(0xffffff), 40.0 / 255.0),
                idle_light: hex(0x4a4b50),
                shadow: alpha(hex(0x000000), 90.0 / 255.0),
                switch_on: hex(0x30d158),
                switch_off: hex(0x3a3b40),
                segment: hex(0x1b1c1f),
                segment_on: hex(0x4a4c52),
            }
        } else {
            Self {
                dark,
                title: hex(0xe6e7ea),
                panel: hex(0xf4f4f5),
                text: hex(0x1d1e21),
                weak: hex(0x5f6269),
                line: hex(0xe2e3e6),
                hover: hex(0xdddfe3),
                field: hex(0xe8e9ec),
                popup: hex(0xffffff),
                popup_line: hex(0xdcdde0),
                accent: hex(0x1f6fd6),
                rail: hex(0xd4d6da),
                swatch_edge: alpha(hex(0x000000), 45.0 / 255.0),
                idle_light: hex(0xcfd0d4),
                shadow: alpha(hex(0x000000), 40.0 / 255.0),
                switch_on: hex(0x34c759),
                switch_off: hex(0xe2e3e7),
                segment: hex(0xebecef),
                segment_on: hex(0xffffff),
            }
        }
    }

    /// Le fond d'un bouton actif : l'accent, très atténué.
    pub fn on(&self) -> Hsla {
        alpha(self.accent, 0.2)
    }

    /// Une icône désactivée : un gris opaque entre le fond et le texte.
    pub fn disabled(&self) -> Hsla {
        mix(self.panel, self.text, 0.32)
    }
}

/// Le thème à afficher : le choix des réglages, ou celui de Windows.
pub fn is_dark(choice: ThemeChoice, system_dark: bool) -> bool {
    match choice {
        ThemeChoice::Dark => true,
        ThemeChoice::Light => false,
        ThemeChoice::System => system_dark,
    }
}
