//! Caméra : passage des coordonnées du monde à celles de l'écran.

pub const ZOOM_MIN: f64 = 0.08;
pub const ZOOM_MAX: f64 = 16.0;

/// Coin haut gauche de la vue (x, y) dans le monde, et zoom z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    }
}

impl Camera {
    /// Monde vers écran (relatif au coin du canevas).
    pub fn w2s(&self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.x) * self.z, (y - self.y) * self.z)
    }

    /// Écran (relatif au coin du canevas) vers monde.
    pub fn s2w(&self, sx: f64, sy: f64) -> (f64, f64) {
        (sx / self.z + self.x, sy / self.z + self.y)
    }

    /// Zoom à la molette : le point sous le curseur reste sous le curseur.
    /// `delta` suit la convention du navigateur (positif quand on tire la molette vers soi).
    pub fn zoom_at(&mut self, sx: f64, sy: f64, delta: f64) {
        let (wx, wy) = self.s2w(sx, sy);
        self.z = (self.z * 1.0015f64.powf(-delta)).clamp(ZOOM_MIN, ZOOM_MAX);
        self.x = wx - sx / self.z;
        self.y = wy - sy / self.z;
    }

    /// La vue qui cadre la boîte donnée dans un canevas de w × h, ou l'origine.
    pub fn framing(bounds: Option<[f64; 4]>, w: f64, h: f64) -> Self {
        let Some([x0, y0, x1, y1]) = bounds else {
            return Self::default();
        };
        let span = |d: f64| if d == 0.0 { 1.0 } else { d };
        let z = 2f64
            .min((w - 80.0) / span(x1 - x0))
            .min((h - 80.0) / span(y1 - y0));
        let z = z.clamp(ZOOM_MIN, ZOOM_MAX);
        Self {
            x: (x0 + x1) / 2.0 - w / 2.0 / z,
            y: (y0 + y1) / 2.0 - h / 2.0 / z,
            z,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_keeps_the_point_under_the_cursor() {
        let mut cam = Camera {
            x: 30.0,
            y: -12.0,
            z: 1.3,
        };
        let before = cam.s2w(200.0, 150.0);
        cam.zoom_at(200.0, 150.0, -100.0);
        let after = cam.s2w(200.0, 150.0);
        assert!((before.0 - after.0).abs() < 1e-9 && (before.1 - after.1).abs() < 1e-9);
        assert!(cam.z > 1.3);
    }

    #[test]
    fn zoom_is_clamped() {
        let mut cam = Camera::default();
        cam.zoom_at(0.0, 0.0, -100_000.0);
        assert_eq!(cam.z, ZOOM_MAX);
        cam.zoom_at(0.0, 0.0, 100_000.0);
        assert_eq!(cam.z, ZOOM_MIN);
    }

    #[test]
    fn framing_centers_the_drawing() {
        let cam = Camera::framing(Some([0.0, 0.0, 100.0, 50.0]), 800.0, 600.0);
        assert_eq!(cam.z, 2.0);
        let (cx, cy) = cam.w2s(50.0, 25.0);
        assert!((cx - 400.0).abs() < 1e-9 && (cy - 300.0).abs() < 1e-9);
    }
}
