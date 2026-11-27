//! Outils, leurs raccourcis, et le test de touche commun à la gomme et à la sélection.

use crate::doc::{Kind, Obj};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Brush,
    Rect,
    Ellipse,
    Line,
    Eraser,
    Select,
    Hand,
}

impl Tool {
    pub const ALL: [Tool; 7] = [
        Tool::Brush,
        Tool::Rect,
        Tool::Ellipse,
        Tool::Line,
        Tool::Eraser,
        Tool::Select,
        Tool::Hand,
    ];

    pub fn name(self) -> &'static str {
        let t = crate::i18n::tr();
        match self {
            Tool::Brush => t.brush,
            Tool::Rect => t.rect,
            Tool::Ellipse => t.ellipse,
            Tool::Line => t.line,
            Tool::Eraser => t.eraser,
            Tool::Select => t.select,
            Tool::Hand => t.hand,
        }
    }

    /// La lettre qui choisit l'outil.
    pub fn key(self) -> char {
        match self {
            Tool::Brush => 'B',
            Tool::Rect => 'R',
            Tool::Ellipse => 'C',
            Tool::Line => 'L',
            Tool::Eraser => 'E',
            Tool::Select => 'S',
            Tool::Hand => 'H',
        }
    }
}

/// Distance du point (px, py) au segment (x1, y1) – (x2, y2).
pub fn dist_seg(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let (dx, dy) = (x2 - x1, y2 - y1);
    let l = dx * dx + dy * dy;
    let t = if l != 0.0 {
        ((px - x1) * dx + (py - y1) * dy) / l
    } else {
        0.0
    };
    let t = t.clamp(0.0, 1.0);
    (px - x1 - t * dx).hypot(py - y1 - t * dy)
}

/// Le trait passe-t-il à moins de `r` du point (x, y) ? L'épaisseur du trait compte.
/// Un rectangle ou une ellipse ne se touchent que sur leur contour.
pub fn hit(o: &Obj, x: f64, y: f64, r: f64) -> bool {
    let b = o.bbox();
    if x < b[0] - r || x > b[2] + r || y < b[1] - r || y > b[3] + r {
        return false;
    }
    let p = &o.p;
    let s = o.size / 2.0 + r;
    match o.kind {
        Kind::Brush | Kind::Line => {
            if p.len() <= 2 {
                return p.len() == 2 && (x - p[0]).hypot(y - p[1]) < s;
            }
            p.windows(4)
                .step_by(2)
                .any(|q| dist_seg(x, y, q[0], q[1], q[2], q[3]) < s)
        }
        Kind::Rect if p.len() >= 4 => {
            let (a, b, c, d) = (
                p[0].min(p[2]),
                p[1].min(p[3]),
                p[0].max(p[2]),
                p[1].max(p[3]),
            );
            [[a, b, c, b], [c, b, c, d], [c, d, a, d], [a, d, a, b]]
                .iter()
                .any(|q| dist_seg(x, y, q[0], q[1], q[2], q[3]) < s)
        }
        Kind::Ellipse if p.len() >= 4 => {
            let (cx, cy) = ((p[0] + p[2]) / 2.0, (p[1] + p[3]) / 2.0);
            let or_one = |v: f64| if v == 0.0 || v.is_nan() { 1.0 } else { v };
            let rx = or_one((p[2] - p[0]).abs() / 2.0);
            let ry = or_one((p[3] - p[1]).abs() / 2.0);
            let k = ((x - cx) / rx).hypot((y - cy) / ry);
            (k - 1.0).abs() * rx.min(ry) < s
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{DEFAULT_INK, Doc, ObjRef};

    fn obj(kind: Kind, size: f64, p: &[f64]) -> ObjRef {
        Doc::new().mk(kind, DEFAULT_INK, size, false, p.to_vec())
    }

    #[test]
    fn distance_to_a_segment() {
        assert_eq!(dist_seg(5.0, 3.0, 0.0, 0.0, 10.0, 0.0), 3.0);
        assert_eq!(dist_seg(13.0, 4.0, 0.0, 0.0, 10.0, 0.0), 5.0); // au-delà du bout
        assert_eq!(dist_seg(3.0, 4.0, 0.0, 0.0, 0.0, 0.0), 5.0); // segment réduit à un point
    }

    #[test]
    fn a_stroke_is_hit_within_its_thickness() {
        let o = obj(Kind::Brush, 4.0, &[0.0, 0.0, 100.0, 0.0, 100.0, 100.0]);
        let o = o.borrow();
        assert!(hit(&o, 50.0, 4.9, 3.0)); // 2 d'épaisseur + 3 de rayon
        assert!(!hit(&o, 50.0, 5.1, 3.0));
        assert!(hit(&o, 104.0, 60.0, 3.0)); // second segment
        assert!(!hit(&o, 50.0, 50.0, 3.0));
    }

    #[test]
    fn a_dot_is_hit_around_its_point() {
        let o = obj(Kind::Brush, 10.0, &[20.0, 20.0]);
        assert!(hit(&o.borrow(), 26.0, 20.0, 3.0));
        assert!(!hit(&o.borrow(), 29.0, 20.0, 3.0));
    }

    #[test]
    fn a_rectangle_is_hit_on_its_outline_only() {
        let o = obj(Kind::Rect, 2.0, &[100.0, 100.0, 0.0, 0.0]);
        let o = o.borrow();
        assert!(hit(&o, 50.0, 1.0, 3.0));
        assert!(hit(&o, 99.0, 50.0, 3.0));
        assert!(!hit(&o, 50.0, 50.0, 3.0));
    }

    #[test]
    fn an_ellipse_is_hit_on_its_outline_only() {
        let o = obj(Kind::Ellipse, 2.0, &[0.0, 0.0, 200.0, 100.0]);
        let o = o.borrow();
        assert!(hit(&o, 100.0, 1.0, 3.0));
        assert!(hit(&o, 199.0, 50.0, 3.0));
        assert!(!hit(&o, 100.0, 50.0, 3.0));
        assert!(!hit(&o, 100.0, 20.0, 3.0));
    }
}
