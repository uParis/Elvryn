//! Barre d'état : zoom, éléments et points, poids estimé, nom du fichier.

use eframe::egui::Ui;

use crate::editor::Editor;

pub fn show(ui: &mut Ui, ed: &Editor, bytes: usize, name: &str) {
    let n = ed.doc.objs.len();
    let pts = ed.doc.point_count();
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 18.0;
        ui.style_mut().override_text_style = Some(eframe::egui::TextStyle::Small);
        ui.visuals_mut().override_text_color = Some(ui.visuals().weak_text_color());
        ui.label(format!("{} %", (ed.cam.z * 100.0).round()));
        ui.label(format!(
            "{n} élément{} · {} points",
            if n > 1 { "s" } else { "" },
            thousands(pts)
        ));
        ui.label(format!("≈ {}", file_size(bytes)));
        ui.label(name);
    });
}

/// 12345 → « 12 345 », avec une espace insécable.
pub fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('\u{a0}');
        }
        out.push(c);
    }
    out
}

/// Taille de fichier à la française : 512 o, 2,1 Ko, 1,4 Mo.
pub fn file_size(bytes: usize) -> String {
    const K: f64 = 1024.0;
    let b = bytes as f64;
    if b < K {
        format!("{bytes} o")
    } else if b < K * K {
        format!("{:.1} Ko", b / K).replace('.', ",")
    } else {
        format!("{:.1} Mo", b / K / K).replace('.', ",")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_the_french_way() {
        assert_eq!(thousands(7), "7");
        assert_eq!(thousands(1234567), "1\u{a0}234\u{a0}567");
        assert_eq!(file_size(512), "512 o");
        assert_eq!(file_size(2150), "2,1 Ko");
        assert_eq!(file_size(3 * 1024 * 1024), "3,0 Mo");
    }
}
