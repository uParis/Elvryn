//! Couleurs et fonds proposés, ceux de la version web.

use eframe::egui::Color32;

use crate::doc::parse_hex;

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

pub fn rgb(hex: &str) -> Color32 {
    parse_hex(hex).map_or(Color32::WHITE, color32)
}

/// Une couleur du moteur pour egui.
pub fn color32(c: crate::doc::Rgb) -> Color32 {
    Color32::from_rgb(c.r, c.g, c.b)
}

/// `#rrggbb` en minuscules, comme le sélecteur de couleur du navigateur.
pub fn hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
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
    fn colors_round_trip_through_hex() {
        for h in COLORS.iter().chain(BACKGROUNDS.iter()) {
            assert_eq!(hex(rgb(h)), *h);
        }
    }
}
