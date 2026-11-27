//! Les traits déjà triangulés, gardés d'une image à l'autre.
//!
//! Déplacer la vue ne change que la position des traits, pas leur forme : chaque trait est
//! triangulé une fois par niveau de zoom, puis simplement décalé. Tracer un nouveau trait ne
//! refait pas le travail pour tous les autres.

use std::collections::HashMap;

use eframe::egui::{Mesh, Pos2, Vec2, pos2};
use eframe::epaint::{TessellationOptions, Tessellator, Vertex};

use super::render::{Xf, draw_obj};
use crate::camera::Camera;
use crate::doc::Obj;

struct Entry {
    ver: u64,
    /// Coin de la boîte du trait : le maillage est rangé relativement à lui, pour garder
    /// toute la précision des flottants même très loin de l'origine.
    anchor: (f64, f64),
    mesh: Mesh,
    seen: u64,
}

#[derive(Default)]
pub struct StrokeCache {
    ppp: f32,
    z: f64,
    frame: u64,
    map: HashMap<u64, Entry>,
}

impl StrokeCache {
    /// Commence une image ; un autre zoom ou une autre densité de pixels refait tout.
    pub fn begin(&mut self, ppp: f32, z: f64) {
        if ppp != self.ppp || z != self.z {
            self.map.clear();
            self.ppp = ppp;
            self.z = z;
        }
        self.frame += 1;
    }

    /// Ajoute à `out` le maillage du trait, placé à l'écran.
    pub fn draw(
        &mut self,
        out: &mut Mesh,
        o: &Obj,
        cam: &Camera,
        origin: Pos2,
        opts: TessellationOptions,
    ) {
        let (ppp, z, frame) = (self.ppp, self.z, self.frame);
        let entry = self.map.entry(o.id).or_insert_with(|| Entry {
            ver: u64::MAX,
            anchor: (0.0, 0.0),
            mesh: Mesh::default(),
            seen: frame,
        });
        if entry.ver != o.ver() {
            let b = o.bbox();
            entry.anchor = (b[0], b[1]);
            entry.mesh = triangulate(o, entry.anchor, z, ppp, opts);
            entry.ver = o.ver();
        }
        entry.seen = frame;
        let off = Vec2::new(
            origin.x + ((entry.anchor.0 - cam.x) * z) as f32,
            origin.y + ((entry.anchor.1 - cam.y) * z) as f32,
        );
        let base = out.vertices.len() as u32;
        out.vertices
            .extend(entry.mesh.vertices.iter().map(|v| Vertex {
                pos: v.pos + off,
                ..*v
            }));
        out.indices
            .extend(entry.mesh.indices.iter().map(|i| i + base));
    }

    /// Oublie les traits qui n'ont pas servi pendant cette image.
    pub fn end(&mut self) {
        let frame = self.frame;
        self.map.retain(|_, e| e.seen == frame);
    }
}

fn triangulate(o: &Obj, anchor: (f64, f64), z: f64, ppp: f32, opts: TessellationOptions) -> Mesh {
    let xf = Xf {
        origin: pos2(0.0, 0.0),
        cam: Camera {
            x: anchor.0,
            y: anchor.1,
            z,
        },
    };
    let mut shapes = Vec::new();
    draw_obj(&mut shapes, o, &xf);
    // sans disques pré-rendus : le maillage ne dépend pas de l'atlas des polices
    let mut tess = Tessellator::new(ppp, opts, [1, 1], Vec::new());
    let mut mesh = Mesh::default();
    for s in shapes {
        tess.tessellate_shape(s, &mut mesh);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{DEFAULT_INK, Doc, Kind};

    fn bounds(m: &Mesh) -> (f32, f32) {
        let xs = m.vertices.iter().map(|v| v.pos.x);
        let min = xs.clone().fold(f32::INFINITY, f32::min);
        let max = xs.fold(f32::NEG_INFINITY, f32::max);
        (min, max)
    }

    fn frame(cache: &mut StrokeCache, o: &Obj, cam: &Camera) -> Mesh {
        cache.begin(1.0, cam.z);
        let mut out = Mesh::default();
        cache.draw(
            &mut out,
            o,
            cam,
            pos2(0.0, 0.0),
            TessellationOptions::default(),
        );
        cache.end();
        out
    }

    #[test]
    fn panning_moves_the_cached_stroke() {
        let o = Doc::new().mk(
            Kind::Line,
            DEFAULT_INK,
            4.0,
            false,
            vec![0.0, 0.0, 100.0, 0.0],
        );
        let mut cache = StrokeCache::default();
        let mut cam = Camera::default();
        let (a0, a1) = bounds(&frame(&mut cache, &o.borrow(), &cam));
        cam.x = -30.0;
        let (b0, b1) = bounds(&frame(&mut cache, &o.borrow(), &cam));
        assert!((b0 - a0 - 30.0).abs() < 1e-3 && (b1 - a1 - 30.0).abs() < 1e-3);
    }

    #[test]
    fn a_changed_stroke_is_drawn_again() {
        let o = Doc::new().mk(
            Kind::Line,
            DEFAULT_INK,
            4.0,
            false,
            vec![0.0, 0.0, 100.0, 0.0],
        );
        let mut cache = StrokeCache::default();
        let cam = Camera::default();
        let (_, a1) = bounds(&frame(&mut cache, &o.borrow(), &cam));
        o.borrow_mut().p[2] = 200.0;
        o.borrow().touch();
        let (_, b1) = bounds(&frame(&mut cache, &o.borrow(), &cam));
        assert!((b1 - a1 - 100.0).abs() < 1.0, "{a1} {b1}");
    }

    #[test]
    fn zooming_draws_again_at_the_new_scale() {
        let o = Doc::new().mk(
            Kind::Line,
            DEFAULT_INK,
            4.0,
            false,
            vec![0.0, 0.0, 100.0, 0.0],
        );
        let mut cache = StrokeCache::default();
        let mut cam = Camera::default();
        let (a0, a1) = bounds(&frame(&mut cache, &o.borrow(), &cam));
        cam.z = 2.0;
        let (b0, b1) = bounds(&frame(&mut cache, &o.borrow(), &cam));
        // la frange d'anticrénelage garde un pixel au total, quel que soit le zoom
        assert!(((b1 - b0 - 1.0) - 2.0 * (a1 - a0 - 1.0)).abs() < 0.01);
    }
}
