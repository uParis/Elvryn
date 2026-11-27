//! La forme d'un trait à l'écran, indépendante de tout moteur de rendu.
//!
//! Un trait devient soit un disque (un point seul), soit un contour fait de droites et de courbes
//! quadratiques, à épaissir avec des bouts et des jointures ronds comme le canevas du navigateur.
//! Le moteur de rendu n'a plus qu'à traduire ces segments dans ses propres primitives.

use std::f32::consts::TAU;

use crate::camera::Camera;
use crate::doc::{Kind, Obj};

/// Un point à l'écran, en pixels logiques.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}

impl Pt {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    fn dist2(self, o: Pt) -> f32 {
        (self.x - o.x).powi(2) + (self.y - o.y).powi(2)
    }

    fn mid(self, o: Pt) -> Pt {
        Pt::new((self.x + o.x) / 2.0, (self.y + o.y) / 2.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Move(Pt),
    Line(Pt),
    /// Courbe quadratique vers `to` par le point de contrôle `ctrl`.
    Quad {
        ctrl: Pt,
        to: Pt,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outline {
    /// Un point seul : un disque plein.
    Dot { at: Pt, radius: f32 },
    /// Un tracé à épaissir de `width`, bouts et jointures ronds.
    Stroke {
        segs: Vec<Seg>,
        closed: bool,
        width: f32,
    },
}

/// Le passage du monde à l'écran : la caméra, et le coin du canevas à l'écran.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub origin: Pt,
    pub cam: Camera,
}

impl View {
    pub fn pt(&self, x: f64, y: f64) -> Pt {
        let (sx, sy) = self.cam.w2s(x, y);
        Pt::new(self.origin.x + sx as f32, self.origin.y + sy as f32)
    }

    /// La partie du monde visible dans un canevas de `w` × `h` : [x0, y0, x1, y1].
    pub fn visible(&self, w: f32, h: f32) -> [f64; 4] {
        let z = self.cam.z;
        [
            self.cam.x,
            self.cam.y,
            self.cam.x + w as f64 / z,
            self.cam.y + h as f64 / z,
        ]
    }
}

/// Vu de loin, des points serrés à moins de ce pas, en pixels, n'apportent rien.
pub const MIN_GAP: f32 = 1.25;
/// Un angle de plus de 60° se voit même sur un pixel : on garde son sommet.
const COS_KEEP: f32 = 0.5;
/// Tolérance d'aplatissement des ellipses, en pixels.
const TOLERANCE: f32 = 0.1;

/// Le contour d'un trait à l'écran, ou rien s'il n'a pas de point.
pub fn outline(o: &Obj, view: &View, gap: f32) -> Option<Outline> {
    let width = (o.size * view.cam.z) as f32;
    let n = o.p.len() / 2;
    let at = |i: usize| view.pt(o.p[2 * i], o.p[2 * i + 1]);
    let polyline = |pts: &[Pt], closed: bool| {
        let mut segs = Vec::with_capacity(pts.len());
        for (i, &p) in pts.iter().enumerate() {
            segs.push(if i == 0 { Seg::Move(p) } else { Seg::Line(p) });
        }
        Outline::Stroke {
            segs,
            closed,
            width,
        }
    };
    if n == 0 {
        return None;
    }
    Some(match o.kind {
        Kind::Brush => {
            let pts = thin(&(0..n).map(at).collect::<Vec<_>>(), gap);
            if pts.len() == 1 {
                return Some(Outline::Dot {
                    at: pts[0],
                    radius: width / 2.0,
                });
            }
            if o.smooth && pts.len() > 2 {
                // courbes quadratiques qui passent par les milieux des segments
                let mut segs = Vec::with_capacity(pts.len() + 1);
                segs.push(Seg::Move(pts[0]));
                for i in 1..pts.len() - 1 {
                    segs.push(Seg::Quad {
                        ctrl: pts[i],
                        to: pts[i].mid(pts[i + 1]),
                    });
                }
                segs.push(Seg::Line(pts[pts.len() - 1]));
                Outline::Stroke {
                    segs,
                    closed: false,
                    width,
                }
            } else {
                polyline(&pts, false)
            }
        }
        Kind::Line if n >= 2 => polyline(&[at(0), at(1)], false),
        Kind::Rect if n >= 2 => {
            let (a, b) = (at(0), at(1));
            let (x0, y0, x1, y1) = (a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y));
            polyline(
                &[
                    Pt::new(x0, y0),
                    Pt::new(x1, y0),
                    Pt::new(x1, y1),
                    Pt::new(x0, y1),
                ],
                true,
            )
        }
        Kind::Ellipse if n >= 2 => {
            let (a, b) = (at(0), at(1));
            let c = a.mid(b);
            let (rx, ry) = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
            let steps = ellipse_steps(rx.max(ry));
            let pts: Vec<Pt> = (0..steps)
                .map(|i| {
                    let t = i as f32 / steps as f32 * TAU;
                    Pt::new(c.x + rx * t.cos(), c.y + ry * t.sin())
                })
                .collect();
            polyline(&pts, true)
        }
        // une ligne, un rectangle ou une ellipse d'un seul point : un disque, comme un trait
        _ => Outline::Dot {
            at: at(0),
            radius: width / 2.0,
        },
    })
}

/// Assez de segments pour qu'une corde ne s'écarte pas du cercle de plus de la tolérance.
fn ellipse_steps(r: f32) -> usize {
    if r <= TOLERANCE {
        return 8;
    }
    let step = (8.0 * TOLERANCE / r).sqrt();
    ((TAU / step).ceil() as usize).clamp(8, 1024)
}

/// Allège le tracé : un point trop près du précédent gardé est sauté, sauf s'il marque un angle
/// vif. L'écart avec le tracé complet reste de l'ordre du dixième de pixel.
pub fn thin(pts: &[Pt], gap: f32) -> Vec<Pt> {
    let mut v: Vec<Pt> = Vec::with_capacity(pts.len());
    for (i, &p) in pts.iter().enumerate() {
        let Some(&q) = v.last() else {
            v.push(p);
            continue;
        };
        let d = p.dist2(q);
        let keep = match pts.get(i + 1) {
            // le dernier point reste, sauf doublon exact
            None => d > 1e-6,
            Some(&next) => d >= gap * gap || (d > 1e-6 && next != p && turns(q, p, next)),
        };
        if keep {
            v.push(p);
        }
    }
    v
}

/// Vrai si le tracé tourne en `b` de plus de 60°.
fn turns(a: Pt, b: Pt, c: Pt) -> bool {
    let (ux, uy) = (b.x - a.x, b.y - a.y);
    let (vx, vy) = (c.x - b.x, c.y - b.y);
    let (lu, lv) = ((ux * ux + uy * uy).sqrt(), (vx * vx + vy * vy).sqrt());
    if lu == 0.0 || lv == 0.0 {
        return false;
    }
    (ux * vx + uy * vy) / (lu * lv) < COS_KEEP
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{DEFAULT_INK, Doc};

    fn view(z: f64) -> View {
        View {
            origin: Pt::new(10.0, 20.0),
            cam: Camera { x: 0.0, y: 0.0, z },
        }
    }

    #[test]
    fn a_single_point_is_a_dot() {
        let o = Doc::new().mk(Kind::Brush, DEFAULT_INK, 6.0, true, vec![5.0, 5.0]);
        assert_eq!(
            outline(&o.borrow(), &view(2.0), MIN_GAP),
            Some(Outline::Dot {
                at: Pt::new(20.0, 30.0),
                radius: 6.0
            })
        );
    }

    #[test]
    fn a_smooth_stroke_curves_through_the_midpoints() {
        let o = Doc::new().mk(
            Kind::Brush,
            DEFAULT_INK,
            4.0,
            true,
            vec![0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 20.0, 10.0],
        );
        let Some(Outline::Stroke {
            segs,
            closed,
            width,
        }) = outline(&o.borrow(), &view(1.0), 0.1)
        else {
            panic!("un tracé attendu");
        };
        assert!(!closed);
        assert_eq!(width, 4.0);
        assert_eq!(segs[0], Seg::Move(Pt::new(10.0, 20.0)));
        assert_eq!(
            segs[1],
            Seg::Quad {
                ctrl: Pt::new(20.0, 20.0),
                to: Pt::new(20.0, 25.0)
            }
        );
        assert_eq!(segs.last(), Some(&Seg::Line(Pt::new(30.0, 30.0))));
    }

    #[test]
    fn a_rectangle_is_a_closed_outline_of_four_corners() {
        let o = Doc::new().mk(
            Kind::Rect,
            DEFAULT_INK,
            2.0,
            false,
            vec![10.0, 10.0, 0.0, 0.0],
        );
        let Some(Outline::Stroke { segs, closed, .. }) = outline(&o.borrow(), &view(1.0), MIN_GAP)
        else {
            panic!("un tracé attendu");
        };
        assert!(closed);
        assert_eq!(segs.len(), 4);
        assert_eq!(segs[0], Seg::Move(Pt::new(10.0, 20.0)));
    }

    #[test]
    fn thinning_keeps_ends_and_corners() {
        let mut pts: Vec<Pt> = (0..=20).map(|i| Pt::new(i as f32 * 0.5, 0.0)).collect();
        pts.extend((1..=4).map(|i| Pt::new(10.0, i as f32 * 0.5)));
        let v = thin(&pts, MIN_GAP);
        assert_eq!(v.first(), Some(&Pt::new(0.0, 0.0)));
        assert_eq!(v.last(), Some(&Pt::new(10.0, 2.0)));
        assert!(v.contains(&Pt::new(10.0, 0.0)));
        assert!(v.len() < pts.len() / 2);
    }
}
