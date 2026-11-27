//! Couleurs et fonds proposés, ceux de la version web.

use gpui_kit::{Hsla, Rgba};

use crate::doc::{Rgb, parse_hex};

/// Les dix couleurs de la version web ; leurs noms sont dans `i18n`.
pub const COLORS: [&str; 10] = [
    "#f4f4f5", "#111214", "#e5484d", "#f5a623", "#f5c518", "#12b76a", "#3b82f6", "#a855f7",
    "#8a5a32", "#7c818b",
];

/// Ardoise, Blanc, Papier, Plan bleu.
pub const BACKGROUNDS: [&str; 4] = ["#202124", "#ffffff", "#f6f1e4", "#13263b"];

/// Le nom d'une couleur de la liste, sinon son code.
pub fn name(hex: &str) -> String {
    COLORS
        .iter()
        .position(|c| c.eq_ignore_ascii_case(hex))
        .map_or_else(
            || hex.to_owned(),
            |i| crate::i18n::tr().colors[i].to_owned(),
        )
}

/// Encre claire et encre sombre, quand la couleur se perd dans le fond.
pub const LIGHT_INK: &str = "#f4f4f5";
pub const DARK_INK: &str = "#111214";

/// Une couleur du moteur pour GPUI.
pub fn color(c: Rgb) -> Hsla {
    Rgba {
        r: c.r as f32 / 255.0,
        g: c.g as f32 / 255.0,
        b: c.b as f32 / 255.0,
        a: 1.0,
    }
    .into()
}

/// `#rrggbb` pour GPUI ; blanc si le code est illisible.
pub fn rgb(hex: &str) -> Hsla {
    color(parse_hex(hex).unwrap_or(Rgb::WHITE))
}

/// Une encre trop proche du fond ne se voit pas : elle passe au noir ou au blanc.
/// `None` quand elle reste lisible.
pub fn ink_for(color: &str, bg: &str) -> Option<&'static str> {
    use crate::doc::lum;
    if (lum(color) - lum(bg)).abs() >= 0.3 {
        return None;
    }
    Some(if lum(bg) > 0.5 { DARK_INK } else { LIGHT_INK })
}

/// Teinte, saturation, valeur (0 à 1) vers `#rrggbb`, comme le sélecteur du navigateur.
pub fn hsv_to_hex([h, s, v]: [f32; 3]) -> String {
    let (r, g, b) = hsv_to_rgb([h, s, v]);
    let q = |x: f32| (x * 255.0).round().clamp(0.0, 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", q(r), q(g), q(b))
}

pub fn hsv_to_rgb([h, s, v]: [f32; 3]) -> (f32, f32, f32) {
    let h = (h.rem_euclid(1.0)) * 6.0;
    let i = h.floor();
    let f = h - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i as i32 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

/// `#rrggbb` vers teinte, saturation, valeur.
pub fn hex_to_hsv(hex: &str) -> Option<[f32; 3]> {
    let c = parse_hex(hex)?;
    let (r, g, b) = (c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    Some([h, s, max])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ink_follows_the_background() {
        assert_eq!(ink_for("#f4f4f5", "#202124"), None);
        assert_eq!(ink_for("#f4f4f5", "#ffffff"), Some(DARK_INK));
        assert_eq!(ink_for("#f5c518", "#f6f1e4"), Some(DARK_INK));
        assert_eq!(ink_for("#111214", "#13263b"), Some(LIGHT_INK));
        assert_eq!(ink_for("#e5484d", "#202124"), None);
    }

    #[test]
    fn colors_round_trip_through_hsv() {
        for h in COLORS.iter().chain(BACKGROUNDS.iter()) {
            let hsv = hex_to_hsv(h).unwrap();
            assert_eq!(hsv_to_hex(hsv), *h);
        }
    }
}
