//! Grille : des cases, comme du papier quadrillé, une ligne forte toutes les quatre.

use eframe::egui::{Color32, Mesh, Painter, Rect, Shape, pos2, vec2};

use crate::camera::Camera;

/// Côté d'une case, en unités du monde.
pub const CELL: f64 = 32.0;
/// Sous cette taille à l'écran, la case double.
const MIN_CELL_PX: f64 = 16.0;

pub fn paint(painter: &Painter, rect: Rect, cam: &Camera, light_bg: bool, ppp: f32) {
    let mut gw = CELL;
    while gw * cam.z < MIN_CELL_PX {
        gw *= 2.0;
    }
    let (ink, a_minor, a_major) = if light_bg {
        ((17, 18, 20), 0.07, 0.14)
    } else {
        ((255, 255, 255), 0.06, 0.12)
    };
    let tint =
        |a: f32| Color32::from_rgba_unmultiplied(ink.0, ink.1, ink.2, (a * 255.0).round() as u8);
    let (minor, major) = (tint(a_minor), tint(a_major));

    // un pixel physique de large, posé sur la grille de pixels : un maillage brut,
    // sans l'adoucissement des bords qui étalerait la ligne sur deux pixels
    let px = 1.0 / ppp;
    let snap = |v: f32| (v * ppp).round() / ppp;
    let (w, h) = (rect.width() as f64, rect.height() as f64);
    let mut mesh = Mesh::default();

    let mut k = (cam.x / gw).floor() as i64;
    while k as f64 * gw <= cam.x + w / cam.z {
        let x = snap(rect.min.x + ((k as f64 * gw - cam.x) * cam.z) as f32);
        let c = if k % 4 == 0 { major } else { minor };
        mesh.add_colored_rect(
            Rect::from_min_size(pos2(x, rect.min.y), vec2(px, rect.height())),
            c,
        );
        k += 1;
    }
    let mut k = (cam.y / gw).floor() as i64;
    while k as f64 * gw <= cam.y + h / cam.z {
        let y = snap(rect.min.y + ((k as f64 * gw - cam.y) * cam.z) as f32);
        let c = if k % 4 == 0 { major } else { minor };
        mesh.add_colored_rect(
            Rect::from_min_size(pos2(rect.min.x, y), vec2(rect.width(), px)),
            c,
        );
        k += 1;
    }
    painter.add(Shape::mesh(mesh));
}
