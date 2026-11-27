//! Barre d'état : zoom, éléments et points, poids estimé, nom du fichier.

use eframe::egui::Ui;

use crate::editor::Editor;
use crate::i18n::{Texts, tr};

pub fn show(ui: &mut Ui, ed: &Editor, bytes: usize, name: &str) {
    let t = tr();
    let n = ed.doc.objs.len();
    let pts = ed.doc.point_count();
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 18.0;
        ui.style_mut().override_text_style = Some(eframe::egui::TextStyle::Small);
        ui.visuals_mut().override_text_color = Some(ui.visuals().weak_text_color());
        ui.label(format!("{} %", (ed.cam.z * 100.0).round()));
        ui.label(format!(
            "{n} {} · {} {}",
            if n > 1 { t.items } else { t.item },
            thousands(pts, t),
            t.points
        ));
        ui.label(format!("≈ {}", file_size(bytes, t)));
        ui.label(name);
    });
}

/// 12345 → « 12 345 » en français, « 12,345 » en anglais.
pub fn thousands(n: usize, t: &Texts) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(t.thousands);
        }
        out.push(c);
    }
    out
}

/// Taille de fichier : 512 o, 2,1 Ko, 1,4 Mo (ou B, KB, MB en anglais).
pub fn file_size(bytes: usize, t: &Texts) -> String {
    const K: f64 = 1024.0;
    let b = bytes as f64;
    let [o, ko, mo] = t.units;
    if b < K {
        format!("{bytes} {o}")
    } else if b < K * K {
        format!("{:.1} {ko}", b / K).replace('.', &t.decimal.to_string())
    } else {
        format!("{:.1} {mo}", b / K / K).replace('.', &t.decimal.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{EN, FR};

    #[test]
    fn numbers_read_the_french_way() {
        assert_eq!(thousands(7, &FR), "7");
        assert_eq!(thousands(1234567, &FR), "1\u{a0}234\u{a0}567");
        assert_eq!(file_size(512, &FR), "512 o");
        assert_eq!(file_size(2150, &FR), "2,1 Ko");
        assert_eq!(file_size(3 * 1024 * 1024, &FR), "3,0 Mo");
        assert_eq!(thousands(1234567, &EN), "1,234,567");
        assert_eq!(file_size(2150, &EN), "2.1 KB");
    }
}
