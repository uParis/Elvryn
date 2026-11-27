//! L'icône de l'application, dessinée en vectoriel : un pinceau clair sur un carré ardoise.
//!
//! Ce fichier sert à l'application (icône de la fenêtre) et au script de compilation (icône
//! de l'exécutable). Il ne dépend que de kurbo et tiny-skia, pour être partagé tel quel.

use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// Le pinceau de la barre d'outils, dans sa grille de 24 × 24.
const BRUSH: [&str; 2] = [
    "M18.4 2.6a2 2 0 0 1 2.9 2.9L11 15.8 8.2 13z",
    "M8 14c-2 0-3.5 1.5-3.5 3.5 0 1.5-.8 2.5-2 3 3 .8 6.5.2 7.8-1.8.8-1.3.5-2.9-.7-3.8",
];

/// L'icône carrée de `size` pixels.
pub fn pixmap(size: u32) -> Option<Pixmap> {
    let mut pm = Pixmap::new(size, size)?;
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
    paint.set_color_rgba8(0x20, 0x21, 0x24, 255);
    pm.fill_path(
        &pb.finish()?,
        &paint,
        FillRule::Winding,
        Transform::identity(),
        None,
    );

    // le pinceau ; en petit, la marge et le trait s'ajustent pour rester lisibles
    let m = if size <= 24 { z * 0.1 } else { z * 0.18 };
    let s = (z - 2.0 * m) / 24.0;
    let mut pb = PathBuilder::new();
    for d in BRUSH {
        let path = kurbo::BezPath::from_svg(d).ok()?;
        for el in path.elements() {
            let p = |q: kurbo::Point| (m + q.x as f32 * s, m + q.y as f32 * s);
            match *el {
                kurbo::PathEl::MoveTo(a) => {
                    let (x, y) = p(a);
                    pb.move_to(x, y);
                }
                kurbo::PathEl::LineTo(a) => {
                    let (x, y) = p(a);
                    pb.line_to(x, y);
                }
                kurbo::PathEl::QuadTo(a, b) => {
                    let ((ax, ay), (bx, by)) = (p(a), p(b));
                    pb.quad_to(ax, ay, bx, by);
                }
                kurbo::PathEl::CurveTo(a, b, c) => {
                    let ((ax, ay), (bx, by), (cx, cy)) = (p(a), p(b), p(c));
                    pb.cubic_to(ax, ay, bx, by, cx, cy);
                }
                kurbo::PathEl::ClosePath => pb.close(),
            }
        }
    }
    paint.set_color_rgba8(0xf4, 0xf4, 0xf5, 255);
    let stroke = Stroke {
        width: (2.0 * s).max(1.3),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pm.stroke_path(&pb.finish()?, &paint, &stroke, Transform::identity(), None);
    Some(pm)
}

/// Les pixels RGBA, en couleurs droites comme les attend la fenêtre.
pub fn rgba(size: u32) -> Vec<u8> {
    let Some(pm) = pixmap(size) else {
        return vec![0; (size * size * 4) as usize];
    };
    pm.pixels()
        .iter()
        .flat_map(|c| {
            let c = c.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}
