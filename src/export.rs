//! Export PNG, comme `exportPNG()` de la version web : tout le dessin, 24 unités de marge,
//! échelle 2, côté le plus long limité à 4000 px, sur la couleur du fond.

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

use crate::doc::{Kind, Obj, ObjRef, parse_hex, union};

pub const PAD: f64 = 24.0;
pub const SCALE: f64 = 2.0;
pub const MAX_SIDE: f64 = 4000.0;

/// L'image du dessin, ou rien s'il est vide.
pub fn render(objs: &[ObjRef], bg: &str) -> Option<Pixmap> {
    let [x0, y0, x1, y1] = union(objs.iter().map(|o| o.borrow().bbox()))?;
    let (w, h) = (x1 - x0 + PAD * 2.0, y1 - y0 + PAD * 2.0);
    let k = SCALE.min(MAX_SIDE / w.max(h));
    let size = |v: f64| ((v * k).round() as u32).max(1);
    let mut pixmap = Pixmap::new(size(w), size(h))?;
    let bg = parse_hex(bg).unwrap_or_default();
    pixmap.fill(Color::from_rgba8(bg.r(), bg.g(), bg.b(), 255));
    let tf = Transform::from_row(
        k as f32,
        0.0,
        0.0,
        k as f32,
        ((PAD - x0) * k) as f32,
        ((PAD - y0) * k) as f32,
    );
    for o in objs {
        draw(&mut pixmap, &o.borrow(), tf);
    }
    Some(pixmap)
}

/// Trace un trait comme le canevas du navigateur : bouts et jointures ronds.
fn draw(pixmap: &mut Pixmap, o: &Obj, tf: Transform) {
    let c = o.rgb();
    let mut paint = Paint::default();
    paint.set_color_rgba8(c.r(), c.g(), c.b(), 255);
    paint.anti_alias = true;
    let stroke = Stroke {
        width: o.size as f32,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let n = o.p.len() / 2;
    let at = |i: usize| (o.p[2 * i] as f32, o.p[2 * i + 1] as f32);
    let mut pb = PathBuilder::new();
    match o.kind {
        Kind::Brush if n == 1 => {
            let (x, y) = at(0);
            if let Some(dot) = PathBuilder::from_circle(x, y, o.size as f32 / 2.0) {
                pixmap.fill_path(&dot, &paint, FillRule::Winding, tf, None);
            }
            return;
        }
        Kind::Brush if n > 1 => {
            let (x, y) = at(0);
            pb.move_to(x, y);
            if o.smooth && n > 2 {
                for i in 1..n - 1 {
                    let ((cx, cy), (nx, ny)) = (at(i), at(i + 1));
                    pb.quad_to(cx, cy, (cx + nx) / 2.0, (cy + ny) / 2.0);
                }
                let (x, y) = at(n - 1);
                pb.line_to(x, y);
            } else {
                for i in 1..n {
                    let (x, y) = at(i);
                    pb.line_to(x, y);
                }
            }
        }
        Kind::Line if n >= 2 => {
            let ((ax, ay), (bx, by)) = (at(0), at(1));
            pb.move_to(ax, ay);
            pb.line_to(bx, by);
        }
        Kind::Rect if n >= 2 => {
            let ((ax, ay), (bx, by)) = (at(0), at(1));
            let (l, t, r, b) = (ax.min(bx), ay.min(by), ax.max(bx), ay.max(by));
            pb.move_to(l, t);
            pb.line_to(r, t);
            pb.line_to(r, b);
            pb.line_to(l, b);
            pb.close();
        }
        Kind::Ellipse if n >= 2 => {
            let ((ax, ay), (bx, by)) = (at(0), at(1));
            let (l, t, r, b) = (ax.min(bx), ay.min(by), ax.max(bx), ay.max(by));
            match Rect::from_ltrb(l, t, r, b).filter(|_| r > l && b > t) {
                Some(oval) => pb.push_oval(oval),
                // une ellipse aplatie n'est plus qu'un trait
                None => {
                    pb.move_to(l, t);
                    pb.line_to(r, b);
                }
            }
        }
        _ => return,
    }
    if let Some(path) = pb.finish() {
        pixmap.stroke_path(&path, &paint, &stroke, tf, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::Doc;

    fn line(doc: &mut Doc, color: &str, p: [f64; 4]) -> ObjRef {
        doc.mk(Kind::Line, color, 4.0, false, p.to_vec())
    }

    fn rgb(pm: &Pixmap, x: u32, y: u32) -> (u8, u8, u8) {
        let c = pm.pixel(x, y).unwrap();
        (c.red(), c.green(), c.blue())
    }

    #[test]
    fn an_empty_drawing_has_no_image() {
        assert!(render(&[], "#202124").is_none());
    }

    #[test]
    fn the_image_frames_the_drawing_with_a_margin_at_twice_the_scale() {
        let mut doc = Doc::new();
        let o = line(&mut doc, "#e5484d", [0.0, 0.0, 100.0, 0.0]);
        let pm = render(&[o], "#f6f1e4").unwrap();
        // boîte [-2, -2, 102, 2] plus 24 de marge de chaque côté, le tout × 2
        assert_eq!((pm.width(), pm.height()), (304, 104));
        assert_eq!(rgb(&pm, 152, 52), (0xe5, 0x48, 0x4d));
        assert_eq!(rgb(&pm, 3, 3), (0xf6, 0xf1, 0xe4));
    }

    #[test]
    fn the_longest_side_stays_under_4000_pixels() {
        let mut doc = Doc::new();
        let o = line(&mut doc, "#e5484d", [0.0, 0.0, 10_000.0, 500.0]);
        let pm = render(&[o], "#202124").unwrap();
        assert_eq!(pm.width(), 4000);
        assert!(pm.height() < 4000);
    }

    #[test]
    fn strokes_keep_their_order() {
        let mut doc = Doc::new();
        let a = line(&mut doc, "#e5484d", [0.0, 0.0, 100.0, 0.0]);
        let b = line(&mut doc, "#3b82f6", [50.0, -50.0, 50.0, 50.0]);
        let pm = render(&[a, b], "#202124").unwrap();
        // le croisement prend la couleur du trait du dessus
        let (x, y) = (
            ((24.0 + 2.0 + 50.0) * 2.0) as u32,
            ((24.0 + 52.0) * 2.0) as u32,
        );
        assert_eq!(rgb(&pm, x, y), (0x3b, 0x82, 0xf6));
    }
}
