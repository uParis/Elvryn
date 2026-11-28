//! Le dessin : une liste ordonnée de traits, chacun une suite de points du monde.
//! Rien n'est une image ; tout est redessiné à chaque image, net à tous les zooms.

pub mod format;

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

/// Couleur par défaut d'un trait, et de repli quand un fichier en porte une illisible.
pub const DEFAULT_INK: &str = "#f4f4f5";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Brush,
    Line,
    Rect,
    Ellipse,
}

impl Kind {
    /// Lettre du type dans le format `.dessin`.
    pub fn code(self) -> &'static str {
        match self {
            Kind::Brush => "b",
            Kind::Line => "l",
            Kind::Rect => "r",
            Kind::Ellipse => "e",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "b" => Some(Kind::Brush),
            "l" => Some(Kind::Line),
            "r" => Some(Kind::Rect),
            "e" => Some(Kind::Ellipse),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Obj {
    pub id: u64,
    /// Rang d'empilement : on retrie dessus quand un trait effacé revient.
    pub z: i64,
    pub kind: Kind,
    color: String,
    rgb: Rgb,
    pub size: f64,
    pub smooth: bool,
    /// Coordonnées du monde à plat : x, y, x, y…
    pub p: Vec<f64>,
    bb: Cell<Option<[f64; 4]>>,
    /// Augmente à chaque changement de forme ou de couleur : le rendu sait quoi refaire.
    ver: Cell<u64>,
}

pub type ObjRef = Rc<RefCell<Obj>>;

impl Obj {
    /// La couleur telle qu'elle sera écrite dans le fichier.
    pub fn color(&self) -> &str {
        &self.color
    }

    pub fn rgb(&self) -> Rgb {
        self.rgb
    }

    pub fn set_color(&mut self, color: &str) {
        if let Some(rgb) = parse_hex(color) {
            self.color = color.to_owned();
            self.rgb = rgb;
            self.ver.set(self.ver.get() + 1);
        }
    }

    pub fn set_size(&mut self, size: f64) {
        self.size = size;
        self.touch();
    }

    /// À appeler après avoir changé les points ou l'épaisseur.
    pub fn touch(&self) {
        self.bb.set(None);
        self.ver.set(self.ver.get() + 1);
    }

    pub fn ver(&self) -> u64 {
        self.ver.get()
    }

    /// Boîte englobante [x0, y0, x1, y1], épaisseur du trait comprise.
    pub fn bbox(&self) -> [f64; 4] {
        if let Some(b) = self.bb.get() {
            return b;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        );
        for q in self.p.as_chunks::<2>().0 {
            x0 = x0.min(q[0]);
            x1 = x1.max(q[0]);
            y0 = y0.min(q[1]);
            y1 = y1.max(q[1]);
        }
        let m = self.size / 2.0;
        let b = [x0 - m, y0 - m, x1 + m, y1 + m];
        self.bb.set(Some(b));
        b
    }

    pub fn translate(&mut self, dx: f64, dy: f64) {
        for q in self.p.as_chunks_mut::<2>().0 {
            q[0] += dx;
            q[1] += dy;
        }
        self.touch();
    }

    pub fn points(&self) -> usize {
        self.p.len() / 2
    }
}

#[derive(Default)]
pub struct Doc {
    pub objs: Vec<ObjRef>,
    /// Identifiants des traits sélectionnés.
    pub sel: HashSet<u64>,
    next_id: u64,
}

impl Doc {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            ..Default::default()
        }
    }

    /// Crée un trait au-dessus de tous les autres, sans l'ajouter au dessin.
    pub fn mk(&mut self, kind: Kind, color: &str, size: f64, smooth: bool, p: Vec<f64>) -> ObjRef {
        let id = self.next_id;
        self.next_id += 1;
        let rgb = parse_hex(color).unwrap_or(Rgb::WHITE);
        Rc::new(RefCell::new(Obj {
            id,
            z: self.z_idx(),
            kind,
            color: color.to_owned(),
            rgb,
            size,
            smooth,
            p,
            bb: Cell::new(None),
            ver: Cell::new(0),
        }))
    }

    fn z_idx(&self) -> i64 {
        self.objs.last().map_or(1, |o| o.borrow().z + 1)
    }

    /// Retire du dessin les traits donnés.
    pub fn remove(&mut self, list: &[ObjRef]) {
        let ids: HashSet<u64> = list.iter().map(|o| o.borrow().id).collect();
        self.objs.retain(|o| !ids.contains(&o.borrow().id));
    }

    pub fn sort_by_z(&mut self) {
        self.objs.sort_by_key(|o| o.borrow().z);
    }

    /// Oublie les traits sélectionnés qui ne sont plus dans le dessin.
    pub fn prune_sel(&mut self) {
        if self.sel.is_empty() {
            return;
        }
        let alive: HashSet<u64> = self.objs.iter().map(|o| o.borrow().id).collect();
        self.sel.retain(|id| alive.contains(id));
    }

    /// Boîte englobante de tout le dessin.
    pub fn bounds(&self) -> Option<[f64; 4]> {
        union(self.objs.iter().map(|o| o.borrow().bbox()))
    }

    pub fn point_count(&self) -> usize {
        self.objs.iter().map(|o| o.borrow().points()).sum()
    }
}

/// La boîte qui contient toutes les autres. Un trait sans point a une boîte vide, retournée et
/// infinie : elle est ignorée, sinon le cadrage, la vue recentrée et l'export deviendraient NaN.
pub fn union(boxes: impl Iterator<Item = [f64; 4]>) -> Option<[f64; 4]> {
    boxes
        .filter(|b| b.iter().all(|v| v.is_finite()) && b[0] <= b[2] && b[1] <= b[3])
        .reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })
}

/// Une couleur opaque.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const WHITE: Rgb = Rgb::new(255, 255, 255);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// `#rrggbb` en minuscules.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// `#rrggbb`, majuscules ou minuscules, comme la version web l'accepte.
pub fn parse_hex(s: &str) -> Option<Rgb> {
    let b = s.as_bytes();
    if b.len() != 7 || b[0] != b'#' || !b[1..].iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let n = u32::from_str_radix(&s[1..], 16).ok()?;
    Some(Rgb::new((n >> 16) as u8, (n >> 8) as u8, n as u8))
}

/// Luminance perçue entre 0 et 1.
pub fn lum(s: &str) -> f64 {
    let c = parse_hex(s).unwrap_or(Rgb::WHITE);
    (0.299 * c.r as f64 + 0.587 * c.g as f64 + 0.114 * c.b as f64) / 255.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_colors_are_validated() {
        assert_eq!(parse_hex("#E5484D"), Some(Rgb::new(0xe5, 0x48, 0x4d)));
        assert_eq!(parse_hex("#fff"), None);
        assert_eq!(parse_hex("e5484d0"), None);
        assert_eq!(parse_hex("#e5484g"), None);
    }

    #[test]
    fn bbox_includes_half_the_stroke() {
        let mut doc = Doc::new();
        let o = doc.mk(
            Kind::Brush,
            DEFAULT_INK,
            4.0,
            false,
            vec![0.0, 0.0, 10.0, -5.0],
        );
        assert_eq!(o.borrow().bbox(), [-2.0, -7.0, 12.0, 2.0]);
        o.borrow_mut().translate(1.0, 1.0);
        assert_eq!(o.borrow().bbox(), [-1.0, -6.0, 13.0, 3.0]);
    }

    #[test]
    fn new_strokes_stack_on_top() {
        let mut doc = Doc::new();
        let a = doc.mk(Kind::Line, DEFAULT_INK, 2.0, false, vec![0.0; 4]);
        doc.objs.push(a);
        let b = doc.mk(Kind::Line, DEFAULT_INK, 2.0, false, vec![0.0; 4]);
        assert_eq!(b.borrow().z, 2);
        assert_ne!(b.borrow().id, doc.objs[0].borrow().id);
    }
}
