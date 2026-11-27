//! Rendu des traits : chaque trait devient des formes egui à la taille de l'écran.
//!
//! Le canevas du navigateur trace avec des bouts et des jointures ronds. Les chemins
//! d'egui ont des bouts plats et des jointures en onglet : on coupe donc le chemin à
//! chaque angle vif et on pose un disque aux bouts et aux coupures.

use std::f32::consts::TAU;

use eframe::egui::{Color32, Pos2, Shape, Stroke, pos2};

use crate::camera::Camera;
use crate::doc::{Kind, Obj};

/// Tolérance d'aplatissement des courbes, en pixels d'écran.
const TOLERANCE: f32 = 0.1;
/// Au-delà de cet angle (cos 20°), une jointure en onglet se verrait : on coupe.
const COS_SPLIT: f32 = 0.94;

/// Monde vers écran absolu.
#[derive(Clone, Copy)]
pub struct Xf {
    pub origin: Pos2,
    pub cam: Camera,
}

impl Xf {
    pub fn pt(&self, x: f64, y: f64) -> Pos2 {
        let (sx, sy) = self.cam.w2s(x, y);
        pos2(self.origin.x + sx as f32, self.origin.y + sy as f32)
    }
}

pub fn draw_obj(out: &mut Vec<Shape>, o: &Obj, xf: &Xf) {
    let color = crate::ui::palette::color32(o.rgb());
    let width = (o.size * xf.cam.z) as f32;
    let n = o.p.len() / 2;
    let at = |i: usize| xf.pt(o.p[2 * i], o.p[2 * i + 1]);
    match o.kind {
        Kind::Brush => {
            if n == 0 {
                return;
            }
            if n == 1 {
                out.push(Shape::circle_filled(at(0), width / 2.0, color));
                return;
            }
            let mut pts = Vec::with_capacity(n);
            if o.smooth && n > 2 {
                // courbes quadratiques qui passent par les milieux des segments
                let mut cur = at(0);
                pts.push(cur);
                for i in 1..n - 1 {
                    let (c, next) = (at(i), at(i + 1));
                    let end = pos2((c.x + next.x) / 2.0, (c.y + next.y) / 2.0);
                    flatten_quad(&mut pts, cur, c, end);
                    cur = end;
                }
                pts.push(at(n - 1));
            } else {
                pts.extend((0..n).map(at));
            }
            stroke_polyline(out, &pts, width, color);
        }
        Kind::Line if n >= 2 => stroke_polyline(out, &[at(0), at(1)], width, color),
        Kind::Rect if n >= 2 => {
            let (a, b) = (at(0), at(1));
            let (x0, y0, x1, y1) = (a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y));
            let pts = [pos2(x0, y0), pos2(x1, y0), pos2(x1, y1), pos2(x0, y1)];
            stroke_closed(out, &pts, width, color);
        }
        Kind::Ellipse if n >= 2 => {
            let (a, b) = (at(0), at(1));
            let c = pos2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            let (rx, ry) = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
            let steps = ellipse_steps(rx.max(ry));
            let pts: Vec<Pos2> = (0..steps)
                .map(|i| {
                    let t = i as f32 / steps as f32 * TAU;
                    pos2(c.x + rx * t.cos(), c.y + ry * t.sin())
                })
                .collect();
            stroke_closed(out, &pts, width, color);
        }
        _ => {}
    }
}

/// Assez de segments pour qu'une corde ne s'écarte pas du cercle de plus de la tolérance.
fn ellipse_steps(r: f32) -> usize {
    if r <= TOLERANCE {
        return 8;
    }
    let step = (8.0 * TOLERANCE / r).sqrt();
    ((TAU / step).ceil() as usize).clamp(8, 1024)
}

/// Ajoute la courbe de `a` (déjà dans `out`) à `b` par le point de contrôle `c`.
fn flatten_quad(out: &mut Vec<Pos2>, a: Pos2, c: Pos2, b: Pos2) {
    // l'écart d'une corde est au plus |a − 2c + b| / (4 n²)
    let dd = (a.to_vec2() - 2.0 * c.to_vec2() + b.to_vec2()).length();
    let n = ((dd / (4.0 * TOLERANCE)).sqrt().ceil() as usize).clamp(1, 32);
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let u = 1.0 - t;
        out.push(pos2(
            u * u * a.x + 2.0 * u * t * c.x + t * t * b.x,
            u * u * a.y + 2.0 * u * t * c.y + t * t * b.y,
        ));
    }
}

/// Vu de loin, des points serrés à moins de ce pas, en pixels, n'apportent rien.
pub const MIN_GAP: f32 = 1.25;
/// Pour les petites formes nettes, comme les icônes.
pub const FINE_GAP: f32 = 0.2;

/// Allège le tracé : un point trop près du précédent gardé est sauté, sauf s'il marque
/// un angle vif. L'écart avec le tracé complet reste de l'ordre du dixième de pixel.
fn thin(pts: &[Pos2], gap: f32) -> Vec<Pos2> {
    let mut v: Vec<Pos2> = Vec::with_capacity(pts.len());
    for (i, &p) in pts.iter().enumerate() {
        let Some(&q) = v.last() else {
            v.push(p);
            continue;
        };
        let d = (p - q).length_sq();
        let keep = match pts.get(i + 1) {
            // le dernier point reste, sauf doublon exact
            None => d > 1e-6,
            Some(&next) => d >= gap * gap || (d > 1e-6 && next != p && turns(q, p, next, COS_KEEP)),
        };
        if keep {
            v.push(p);
        }
    }
    v
}

/// Un angle de plus de 60° se voit même sur un pixel : on garde son sommet.
const COS_KEEP: f32 = 0.5;

/// Vrai si le tracé tourne en `b` plus que l'angle dont `cos` est le cosinus.
fn turns(a: Pos2, b: Pos2, c: Pos2, cos: f32) -> bool {
    (b - a).normalized().dot((c - b).normalized()) < cos
}

/// Vrai si la jointure en `b` tourne assez pour qu'un onglet se voie.
fn sharp(a: Pos2, b: Pos2, c: Pos2) -> bool {
    turns(a, b, c, COS_SPLIT)
}

/// Trace une ligne brisée avec bouts et jointures ronds.
pub fn stroke_polyline(out: &mut Vec<Shape>, pts: &[Pos2], width: f32, color: Color32) {
    stroke_polyline_gap(out, pts, width, color, MIN_GAP);
}

/// Comme [`stroke_polyline`], en ne sautant que les points plus proches que `gap`.
pub fn stroke_polyline_gap(
    out: &mut Vec<Shape>,
    pts: &[Pos2],
    width: f32,
    color: Color32,
    gap: f32,
) {
    let v = thin(pts, gap);
    stroke_open(out, &v, width, color);
}

fn stroke_open(out: &mut Vec<Shape>, v: &[Pos2], width: f32, color: Color32) {
    let r = width / 2.0;
    let Some(&first) = v.first() else { return };
    if v.len() == 1 {
        out.push(Shape::circle_filled(first, r, color));
        return;
    }
    let stroke = Stroke::new(width, color);
    let mut start = 0;
    for i in 1..v.len() - 1 {
        if sharp(v[i - 1], v[i], v[i + 1]) {
            out.push(Shape::line(v[start..=i].to_vec(), stroke));
            out.push(Shape::circle_filled(v[i], r, color));
            start = i;
        }
    }
    out.push(Shape::line(v[start..].to_vec(), stroke));
    out.push(Shape::circle_filled(first, r, color));
    out.push(Shape::circle_filled(v[v.len() - 1], r, color));
}

/// Trace un contour fermé. Sans angle vif, c'est un seul chemin fermé, sans couture ;
/// sinon on le parcourt depuis un angle vif, où le disque de jointure cache le raccord.
pub fn stroke_closed(out: &mut Vec<Shape>, pts: &[Pos2], width: f32, color: Color32) {
    stroke_closed_gap(out, pts, width, color, MIN_GAP);
}

/// Comme [`stroke_closed`], en ne sautant que les points plus proches que `gap`.
pub fn stroke_closed_gap(out: &mut Vec<Shape>, pts: &[Pos2], width: f32, color: Color32, gap: f32) {
    let mut v = thin(pts, gap);
    while v.len() > 1 && (v[v.len() - 1] - v[0]).length_sq() < 0.1 {
        v.pop();
    }
    let n = v.len();
    if n < 3 {
        let mut open = v.clone();
        open.extend(v.first().copied());
        stroke_open(out, &open, width, color);
        return;
    }
    let corner = (0..n).find(|&i| sharp(v[(i + n - 1) % n], v[i], v[(i + 1) % n]));
    match corner {
        None => out.push(Shape::closed_line(v, Stroke::new(width, color))),
        Some(k) => {
            let open: Vec<Pos2> = (0..=n).map(|i| v[(k + i) % n]).collect();
            stroke_open(out, &open, width, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinning_drops_crowded_points_but_keeps_ends_and_corners() {
        // des points tous les 0,5 px sur une droite, puis un angle droit
        let mut pts: Vec<Pos2> = (0..=20).map(|i| pos2(i as f32 * 0.5, 0.0)).collect();
        pts.extend((1..=4).map(|i| pos2(10.0, i as f32 * 0.5)));
        let v = thin(&pts, MIN_GAP);
        assert_eq!(v.first(), Some(&pos2(0.0, 0.0)));
        assert_eq!(v.last(), Some(&pos2(10.0, 2.0)));
        assert!(v.contains(&pos2(10.0, 0.0)), "l'angle reste");
        assert!(v.len() < pts.len() / 2);
        assert!(v.windows(2).all(|w| (w[1] - w[0]).length() >= 0.5));
    }

    #[test]
    fn spaced_points_are_all_kept() {
        let pts: Vec<Pos2> = (0..10)
            .map(|i| pos2(i as f32 * 2.0, (i % 2) as f32))
            .collect();
        assert_eq!(thin(&pts, MIN_GAP), pts);
    }
}
