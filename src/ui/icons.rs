//! Icônes vectorielles : les tracés de la version web (grille 24 × 24, trait de 1,7, bouts et
//! jointures ronds), redessinés à chaque image à la taille exacte de l'écran. Aucune image :
//! elles restent nettes à toutes les tailles et à toutes les densités de pixels.

use std::sync::OnceLock;

use eframe::egui::{Color32, IconData, Pos2, Rect, Shape, vec2};
use kurbo::{BezPath, PathEl, Shape as _};

use crate::view::render::{FINE_GAP, stroke_closed_gap, stroke_polyline_gap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    New,
    Open,
    Save,
    Png,
    Undo,
    Redo,
    Brush,
    Rect,
    Ellipse,
    Line,
    Eraser,
    Select,
    Hand,
    Grid,
    Full,
    Gear,
    Center,
    Plus,
    Pencil,
    Trash,
}

impl Icon {
    pub const ALL: [Icon; 20] = [
        Icon::New,
        Icon::Open,
        Icon::Save,
        Icon::Png,
        Icon::Undo,
        Icon::Redo,
        Icon::Brush,
        Icon::Rect,
        Icon::Ellipse,
        Icon::Line,
        Icon::Eraser,
        Icon::Select,
        Icon::Hand,
        Icon::Grid,
        Icon::Full,
        Icon::Gear,
        Icon::Center,
        Icon::Plus,
        Icon::Pencil,
        Icon::Trash,
    ];
}

/// Un élément SVG : tracé, rectangle arrondi (x, y, largeur, hauteur, rayon) ou cercle.
enum El {
    P(&'static str),
    R(f64, f64, f64, f64, f64),
    C(f64, f64, f64),
}

fn elements(icon: Icon) -> &'static [El] {
    use El::*;
    match icon {
        Icon::New => &[
            P("M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"),
            P("M14 3v5h5M12 11v6M9 14h6"),
        ],
        Icon::Open => &[
            P("M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v1.5"),
            P(
                "M3.5 7.5v10a2 2 0 0 0 2 2h12.3a1.5 1.5 0 0 0 1.45-1.1L21 12.5a1.2 1.2 0 0 0-1.15-1.5H8.2a1.5 1.5 0 0 0-1.45 1.1L4.5 19",
            ),
        ],
        Icon::Save => &[
            P("M4 6a2 2 0 0 1 2-2h10.2L20 7.8V18a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"),
            P("M8 4v4h7V4M7.5 20v-6h9v6"),
        ],
        Icon::Png => &[
            R(3.0, 4.0, 18.0, 16.0, 2.0),
            C(9.0, 10.0, 1.8),
            P("m21 16-5-5-9 9"),
        ],
        Icon::Undo => &[P("M9 14 4 9l5-5"), P("M4 9h10.5a5.5 5.5 0 0 1 0 11H11")],
        Icon::Redo => &[P("m15 14 5-5-5-5"), P("M20 9H9.5a5.5 5.5 0 0 0 0 11H13")],
        Icon::Brush => &[
            P("M18.4 2.6a2 2 0 0 1 2.9 2.9L11 15.8 8.2 13z"),
            P("M8 14c-2 0-3.5 1.5-3.5 3.5 0 1.5-.8 2.5-2 3 3 .8 6.5.2 7.8-1.8.8-1.3.5-2.9-.7-3.8"),
        ],
        Icon::Rect => &[R(4.0, 5.0, 16.0, 14.0, 1.0)],
        Icon::Ellipse => &[C(12.0, 12.0, 8.0)],
        Icon::Line => &[P("M5 19 19 5")],
        Icon::Eraser => &[P(
            "m7 21-4.3-4.3a1.5 1.5 0 0 1 0-2.1L13.6 3.7a1.5 1.5 0 0 1 2.1 0l4.6 4.6a1.5 1.5 0 0 1 0 2.1L10 21zM22 21H7M5 12l7 7",
        )],
        Icon::Select => &[
            P("M4 4h3M10 4h4M17 4h3v3M20 10v4M20 17v3h-3M14 20h-4M7 20H4v-3M4 14v-4"),
            P("m11 11 7 2.5-3 1.5-1.5 3z"),
        ],
        Icon::Hand => &[
            P("M18 11V6a2 2 0 0 0-4 0v5M14 10V4a2 2 0 0 0-4 0v6M10 10.5V6a2 2 0 0 0-4 0v8"),
            P(
                "M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6a2 2 0 0 1 2.83-2.82L7 15",
            ),
        ],
        Icon::Grid => &[
            P("M3 9h18M3 15h18M9 3v18M15 3v18"),
            R(3.0, 3.0, 18.0, 18.0, 2.0),
        ],
        Icon::Full => &[P(
            "M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M3 16v3a2 2 0 0 0 2 2h3M16 21h3a2 2 0 0 0 2-2v-3",
        )],
        Icon::Gear => &[
            C(12.0, 12.0, 3.0),
            P(
                "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z",
            ),
        ],
        Icon::Center => &[C(12.0, 12.0, 3.0), P("M12 2v4M12 18v4M2 12h4M18 12h4")],
        Icon::Plus => &[P("M12 5v14M5 12h14")],
        Icon::Pencil => &[
            P("M16.5 3.5a2.1 2.1 0 0 1 3 3L7.5 18.5 3 20l1.5-4.5z"),
            P("m14.5 5.5 3 3"),
        ],
        Icon::Trash => &[
            P("M4 7h16M10 11v6M14 11v6"),
            P("m6 7 1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3"),
        ],
    }
}

/// Une ligne brisée dans la grille 24 × 24, et si elle se referme.
struct Outline {
    pts: Vec<[f32; 2]>,
    closed: bool,
}

/// Tolérance d'aplatissement des courbes, en unités de la grille : 1/50 de pixel à 24 px.
const TOLERANCE: f64 = 0.02;

fn outlines(icon: Icon) -> &'static [Outline] {
    static ALL: OnceLock<Vec<Vec<Outline>>> = OnceLock::new();
    let all = ALL.get_or_init(|| Icon::ALL.iter().map(|&i| build(i)).collect());
    let index = Icon::ALL.iter().position(|&i| i == icon).unwrap_or(0);
    &all[index]
}

fn build(icon: Icon) -> Vec<Outline> {
    let mut out = Vec::new();
    for el in elements(icon) {
        let path = match *el {
            El::P(d) => BezPath::from_svg(d).unwrap_or_default(),
            El::R(x, y, w, h, r) => {
                kurbo::RoundedRect::new(x, y, x + w, y + h, r).to_path(TOLERANCE)
            }
            El::C(cx, cy, r) => kurbo::Circle::new((cx, cy), r).to_path(TOLERANCE),
        };
        let mut cur: Option<Outline> = None;
        kurbo::flatten(path, TOLERANCE, |e| match e {
            PathEl::MoveTo(p) => {
                out.extend(cur.take());
                cur = Some(Outline {
                    pts: vec![[p.x as f32, p.y as f32]],
                    closed: false,
                });
            }
            PathEl::LineTo(p) => {
                if let Some(c) = cur.as_mut() {
                    c.pts.push([p.x as f32, p.y as f32]);
                }
            }
            PathEl::ClosePath => {
                if let Some(mut c) = cur.take() {
                    c.closed = true;
                    let first = c.pts[0];
                    out.push(c);
                    // un tracé qui continue après « z » repart du début du sous-tracé
                    cur = Some(Outline {
                        pts: vec![first],
                        closed: false,
                    });
                }
            }
            _ => {}
        });
        out.extend(cur.take().filter(|c| c.pts.len() > 1));
    }
    out
}

/// Dessine l'icône dans le carré `rect`.
pub fn paint(out: &mut Vec<Shape>, icon: Icon, rect: Rect, color: Color32) {
    let s = rect.width() / 24.0;
    let width = 1.7 * s;
    for o in outlines(icon) {
        let pts: Vec<Pos2> = o
            .pts
            .iter()
            .map(|p| rect.min + vec2(p[0] * s, p[1] * s))
            .collect();
        if o.closed {
            stroke_closed_gap(out, &pts, width, color, FINE_GAP);
        } else {
            stroke_polyline_gap(out, &pts, width, color, FINE_GAP);
        }
    }
}

/// L'icône de la fenêtre et de la barre des tâches, calculée au lancement : un pinceau clair
/// sur un carré ardoise.
pub fn app_icon(size: u32) -> IconData {
    use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};
    let Some(mut pm) = Pixmap::new(size, size) else {
        return IconData::default();
    };
    let z = size as f32;
    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    // le fond : un carré aux coins arrondis
    let r = z * 0.2;
    let mut pb = PathBuilder::new();
    pb.move_to(r, 0.0);
    pb.line_to(z - r, 0.0);
    pb.quad_to(z, 0.0, z, r);
    pb.line_to(z, z - r);
    pb.quad_to(z, z, z - r, z);
    pb.line_to(r, z);
    pb.quad_to(0.0, z, 0.0, z - r);
    pb.line_to(0.0, r);
    pb.quad_to(0.0, 0.0, r, 0.0);
    pb.close();
    if let Some(bg) = pb.finish() {
        paint.set_color_rgba8(0x20, 0x21, 0x24, 255);
        pm.fill_path(&bg, &paint, FillRule::Winding, Transform::identity(), None);
    }
    // le pinceau, dans un carré intérieur avec une marge de 18 %
    let m = z * 0.18;
    let s = (z - 2.0 * m) / 24.0;
    let mut pb = PathBuilder::new();
    for o in outlines(Icon::Brush) {
        let at = |p: &[f32; 2]| (m + p[0] * s, m + p[1] * s);
        let (x, y) = at(&o.pts[0]);
        pb.move_to(x, y);
        for p in &o.pts[1..] {
            let (x, y) = at(p);
            pb.line_to(x, y);
        }
        if o.closed {
            pb.close();
        }
    }
    if let Some(path) = pb.finish() {
        paint.set_color_rgba8(0xf4, 0xf4, 0xf5, 255);
        let stroke = Stroke {
            width: 2.0 * s,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
    // tiny-skia garde des couleurs prémultipliées ; la fenêtre attend des couleurs droites
    let rgba = pm
        .pixels()
        .iter()
        .flat_map(|c| {
            let c = c.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    IconData {
        rgba,
        width: size,
        height: size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_parses_and_stays_in_its_grid() {
        for icon in Icon::ALL {
            let o = outlines(icon);
            assert!(!o.is_empty(), "{icon:?} est vide");
            for p in o.iter().flat_map(|o| &o.pts) {
                assert!(
                    (0.5..=23.5).contains(&p[0]) && (0.5..=23.5).contains(&p[1]),
                    "{icon:?} sort de la grille : {p:?}"
                );
            }
        }
    }

    #[test]
    fn curves_are_smooth_enough_at_any_size() {
        // le cercle de l'ellipse : assez de segments pour rester rond même agrandi
        let o = &outlines(Icon::Ellipse)[0];
        assert!(o.closed);
        assert!(o.pts.len() >= 24);
    }

    #[test]
    fn the_window_icon_is_drawn() {
        let icon = app_icon(64);
        assert_eq!(icon.rgba.len(), 64 * 64 * 4);
        let px = |x: usize, y: usize| &icon.rgba[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4];
        assert_eq!(px(0, 0)[3], 0, "coin transparent");
        assert_eq!(px(32, 4), [0x20, 0x21, 0x24, 255], "fond ardoise");
    }
}
