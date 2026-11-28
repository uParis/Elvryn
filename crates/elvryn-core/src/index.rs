//! Index spatial : une grille de cases du monde, chacune listant les traits qui la touchent.
//!
//! Il répond vite à « quels traits sont dans ce rectangle ? », pour ne dessiner que ce qui est
//! à l'écran et ne tester la gomme ou la sélection que sur les traits proches.

use std::collections::{HashMap, HashSet};

use crate::doc::ObjRef;

/// Côté d'une case, en unités du monde.
const CELL: f64 = 256.0;
/// Au-delà, un trait est rangé à part plutôt que dans des milliers de cases.
const MAX_CELLS: i64 = 4096;

#[derive(Default)]
pub struct SpatialIndex {
    cells: HashMap<(i64, i64), Vec<u64>>,
    /// Traits trop grands pour la grille : toujours candidats.
    huge: Vec<u64>,
    /// Le nombre de traits indexés.
    len: usize,
}

fn cell(v: f64) -> i64 {
    (v / CELL).floor() as i64
}

/// Le nombre de cases d'un rectangle de cases. En flottant : des coordonnées extrêmes donnent
/// des cases aux bornes de i64, dont la différence déborderait.
fn area(x0: i64, y0: i64, x1: i64, y1: i64) -> f64 {
    (x1 as f64 - x0 as f64 + 1.0) * (y1 as f64 - y0 as f64 + 1.0)
}

impl SpatialIndex {
    pub fn new(objs: &[ObjRef]) -> Self {
        let mut index = Self::default();
        for o in objs {
            let o = o.borrow();
            index.insert(o.id, o.bbox());
        }
        index
    }

    fn insert(&mut self, id: u64, b: [f64; 4]) {
        self.len += 1;
        if !b.iter().all(|v| v.is_finite()) {
            self.huge.push(id);
            return;
        }
        let (x0, y0, x1, y1) = (cell(b[0]), cell(b[1]), cell(b[2]), cell(b[3]));
        if area(x0, y0, x1, y1) > MAX_CELLS as f64 {
            self.huge.push(id);
            return;
        }
        for cx in x0..=x1 {
            for cy in y0..=y1 {
                self.cells.entry((cx, cy)).or_default().push(id);
            }
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Les traits dont la boîte peut toucher le rectangle [x0, y0, x1, y1] du monde.
    pub fn query(&self, r: [f64; 4]) -> HashSet<u64> {
        let mut out: HashSet<u64> = self.huge.iter().copied().collect();
        let (x0, y0, x1, y1) = (cell(r[0]), cell(r[1]), cell(r[2]), cell(r[3]));
        // une vue très dézoomée couvre plus de cases qu'il n'y a de traits : on prend tout
        if area(x0, y0, x1, y1) > self.cells.len() as f64 {
            out.extend(self.cells.values().flatten().copied());
            return out;
        }
        for cx in x0..=x1 {
            for cy in y0..=y1 {
                if let Some(ids) = self.cells.get(&(cx, cy)) {
                    out.extend(ids.iter().copied());
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{DEFAULT_INK, Doc, Kind};

    #[test]
    fn extreme_coordinates_are_kept_aside_without_overflow() {
        let mut doc = Doc::new();
        let far = doc.mk(
            Kind::Line,
            DEFAULT_INK,
            4.0,
            false,
            vec![-1e30, 0.0, 1e30, 0.0],
        );
        let wide = doc.mk(
            Kind::Line,
            DEFAULT_INK,
            4.0,
            false,
            vec![-1e12, -1e12, 1e12, 1e12],
        );
        let id = far.borrow().id;
        let index = SpatialIndex::new(&[far, wide]);
        assert_eq!(index.len(), 2);
        assert!(index.query([0.0, 0.0, 10.0, 10.0]).contains(&id));
        // une vue démesurée ne déborde pas non plus
        index.query([-1e300, -1e300, 1e300, 1e300]);
    }

    #[test]
    fn only_nearby_strokes_are_returned() {
        let mut doc = Doc::new();
        let near = doc.mk(
            Kind::Line,
            DEFAULT_INK,
            2.0,
            false,
            vec![0.0, 0.0, 100.0, 0.0],
        );
        let far = doc.mk(
            Kind::Line,
            DEFAULT_INK,
            2.0,
            false,
            vec![9000.0, 9000.0, 9100.0, 9000.0],
        );
        let long = doc.mk(
            Kind::Line,
            DEFAULT_INK,
            2.0,
            false,
            vec![-5000.0, 50.0, 5000.0, 50.0],
        );
        let ids: Vec<u64> = [&near, &far, &long].iter().map(|o| o.borrow().id).collect();
        let index = SpatialIndex::new(&[near, far, long]);
        assert_eq!(index.len(), 3);
        let hits = index.query([-10.0, -10.0, 200.0, 200.0]);
        assert!(hits.contains(&ids[0]));
        assert!(!hits.contains(&ids[1]));
        assert!(hits.contains(&ids[2]), "un trait qui traverse la vue y est");
    }

    #[test]
    fn a_huge_view_returns_everything() {
        let mut doc = Doc::new();
        let objs: Vec<ObjRef> = (0..10)
            .map(|i| {
                let x = i as f64 * 1000.0;
                doc.mk(
                    Kind::Line,
                    DEFAULT_INK,
                    2.0,
                    false,
                    vec![x, 0.0, x + 1.0, 0.0],
                )
            })
            .collect();
        let index = SpatialIndex::new(&objs);
        assert_eq!(index.query([-1e9, -1e9, 1e9, 1e9]).len(), 10);
    }
}
