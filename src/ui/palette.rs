//! Couleurs et fonds proposés, ceux de la version web.

use eframe::egui::Color32;

use crate::doc::parse_hex;

pub const COLORS: [(&str, &str); 10] = [
    ("#f4f4f5", "Blanc"),
    ("#111214", "Noir"),
    ("#e5484d", "Rouge"),
    ("#f5a623", "Orange"),
    ("#f5c518", "Jaune"),
    ("#12b76a", "Vert"),
    ("#3b82f6", "Bleu"),
    ("#a855f7", "Violet"),
    ("#8a5a32", "Marron, la phase"),
    ("#7c818b", "Gris"),
];

pub const BACKGROUNDS: [(&str, &str); 4] = [
    ("#202124", "Ardoise"),
    ("#ffffff", "Blanc"),
    ("#f6f1e4", "Papier"),
    ("#13263b", "Plan bleu"),
];

/// Encre claire et encre sombre, quand la couleur se perd dans le fond.
pub const LIGHT_INK: &str = "#f4f4f5";
pub const DARK_INK: &str = "#111214";

pub fn rgb(hex: &str) -> Color32 {
    parse_hex(hex).unwrap_or(Color32::WHITE)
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
        for (h, _) in COLORS.iter().chain(BACKGROUNDS.iter()) {
            assert_eq!(hex(rgb(h)), *h);
        }
    }
}
