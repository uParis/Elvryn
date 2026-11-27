//! Barre d'état : zoom, éléments et points, poids estimé, nom du fichier.

use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};

use crate::app::Elvryn;
use crate::i18n::{Texts, tr};

impl Elvryn {
    pub fn status_bar(&mut self, _: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let t = tr();
        let bytes = self.bytes();
        let n = self.ed.doc.objs.len();
        let pts = self.ed.doc.point_count();
        div()
            .flex_none()
            .h(px(26.0))
            .px(px(8.0))
            .flex()
            .items_center()
            .gap(px(18.0))
            .bg(c.panel)
            .border_t_1()
            .border_color(c.line)
            .text_size(px(11.5))
            .text_color(c.weak)
            .whitespace_nowrap()
            .child(format!("{} %", (self.ed.cam.z * 100.0).round()))
            .child(format!(
                "{} · {} {}",
                t.count(n),
                thousands(pts, t),
                t.points
            ))
            .child(format!("≈ {}", file_size(bytes, t)))
            .child(self.file.name())
    }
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
