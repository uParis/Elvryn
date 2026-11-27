//! Vue : caméra, grille et rendu du canevas.

pub mod camera;
pub mod grid;
pub mod render;

use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke};

use crate::doc::{lum, parse_hex};
use crate::editor::Editor;
use crate::prefs::{DEFAULT_BG, Prefs};
use crate::tools::Tool;
use render::Xf;

/// Dessine tout le canevas : fond, grille, traits, puis le curseur.
pub fn paint(
    painter: &Painter,
    rect: Rect,
    ed: &Editor,
    prefs: &Prefs,
    hover: Option<Pos2>,
    ppp: f32,
) {
    let bg = parse_hex(&prefs.bg)
        .or_else(|| parse_hex(DEFAULT_BG))
        .unwrap_or(Color32::BLACK);
    let light = lum(&prefs.bg) > 0.5;
    painter.rect_filled(rect, 0.0, bg);
    let cam = ed.cam;
    if prefs.grid {
        grid::paint(painter, rect, &cam, light, ppp);
    }

    let xf = Xf {
        origin: rect.min,
        cam,
    };
    let (w, h) = (rect.width() as f64 / cam.z, rect.height() as f64 / cam.z);
    let view = [cam.x, cam.y, cam.x + w, cam.y + h];
    let mut shapes = Vec::new();
    for o in &ed.doc.objs {
        let o = o.borrow();
        let b = o.bbox();
        if b[2] < view[0] || b[0] > view[2] || b[3] < view[1] || b[1] > view[3] {
            continue;
        }
        render::draw_obj(&mut shapes, &o, &xf);
    }
    if let Some(o) = ed.drawing() {
        render::draw_obj(&mut shapes, &o.borrow(), &xf);
    }
    painter.extend(shapes);

    // le curseur du pinceau et de la gomme montre leur taille réelle
    if let Some(at) = hover
        && matches!(ed.tool, Tool::Brush | Tool::Eraser)
        && !ed.panning()
    {
        let z = cam.z as f32;
        let size = ed.size as f32;
        let r = if ed.tool == Tool::Eraser {
            (size * 1.5 * z).max(6.0) / 2.0 + 4.0
        } else {
            (size * z / 2.0).max(2.0)
        };
        let ink = if light {
            Color32::from_rgba_unmultiplied(17, 18, 20, 140)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 179)
        };
        painter.circle_stroke(at, r, Stroke::new(1.0, ink));
    }
}
