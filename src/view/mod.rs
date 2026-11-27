//! Vue : caméra, grille et rendu du canevas.

pub mod cache;
pub mod grid;
pub mod render;

use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2};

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
    cache: &mut cache::StrokeCache,
) {
    let bg = parse_hex(&prefs.bg)
        .or_else(|| parse_hex(DEFAULT_BG))
        .map_or(Color32::BLACK, crate::ui::palette::color32);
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
    let opts = painter.ctx().tessellation_options(|o| *o);
    cache.begin(ppp, cam.z);
    let mut mesh = Mesh::default();
    for o in &ed.doc.objs {
        let o = o.borrow();
        let b = o.bbox();
        if b[2] < view[0] || b[0] > view[2] || b[3] < view[1] || b[1] > view[3] {
            continue;
        }
        cache.draw(&mut mesh, &o, &cam, rect.min, opts);
    }
    cache.end();
    painter.add(Shape::mesh(mesh));
    // le trait en cours change à chaque image : inutile de le garder
    if let Some(o) = ed.drawing() {
        let mut shapes = Vec::new();
        render::draw_obj(&mut shapes, &o.borrow(), &xf);
        painter.extend(shapes);
    }

    // la sélection : un cadre pointillé un peu plus large que les traits
    let accent = Color32::from_rgb(0x4e, 0xa1, 0xff);
    let line = Stroke::new(1.0, accent);
    // un trait d'un point tombe net quand il passe au milieu d'un pixel
    let crisp = |v: f32| ((v * ppp).floor() + 0.5) / ppp;
    if let Some(b) = ed.selection_bounds() {
        let (a, c) = (xf.pt(b[0], b[1]), xf.pt(b[2], b[3]));
        let r = Rect::from_min_max(
            pos2(crisp(a.x - 4.0), crisp(a.y - 4.0)),
            pos2(crisp(c.x + 4.0), crisp(c.y + 4.0)),
        );
        let path = [
            r.left_top(),
            r.right_top(),
            r.right_bottom(),
            r.left_bottom(),
            r.left_top(),
        ];
        painter.extend(Shape::dashed_line(&path, line, 5.0, 4.0));
    }
    if let Some([x0, y0, x1, y1]) = ed.band() {
        let at = |x: f64, y: f64| pos2(crisp(rect.min.x + x as f32), crisp(rect.min.y + y as f32));
        let r = Rect::from_min_max(at(x0, y0), at(x1, y1));
        painter.rect(
            r,
            0.0,
            Color32::from_rgba_unmultiplied(78, 161, 255, 31),
            line,
            StrokeKind::Middle,
        );
    }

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
