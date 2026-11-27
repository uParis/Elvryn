//! Historique : chaque geste est une opération qu'on sait défaire.
//!
//! Les opérations gardent les traits eux-mêmes (partagés, pas copiés) : un trait
//! recoloré puis supprimé revient avec sa nouvelle couleur, comme dans la version web.

use crate::doc::{Doc, ObjRef};

/// Nombre d'opérations gardées.
pub const LIMIT: usize = 200;

pub enum Op {
    Add(Vec<ObjRef>),
    Del(Vec<ObjRef>),
    Move { objs: Vec<ObjRef>, dx: f64, dy: f64 },
}

/// Joue une opération, ou la défait quand `back` est vrai.
pub fn apply(doc: &mut Doc, op: &Op, back: bool) {
    match op {
        Op::Add(list) if back => doc.remove(list),
        Op::Add(list) => doc.objs.extend(list.iter().cloned()),
        Op::Del(list) if back => {
            doc.objs.extend(list.iter().cloned());
            doc.sort_by_z();
        }
        Op::Del(list) => doc.remove(list),
        Op::Move { objs, dx, dy } => {
            let (dx, dy) = if back { (-dx, -dy) } else { (*dx, *dy) };
            for o in objs {
                o.borrow_mut().translate(dx, dy);
            }
        }
    }
    doc.prune_sel();
}

#[derive(Default)]
pub struct History {
    undo: Vec<Op>,
    redo: Vec<Op>,
}

impl History {
    /// Joue l'opération et l'enregistre.
    pub fn run(&mut self, doc: &mut Doc, op: Op) {
        apply(doc, &op, false);
        self.record(op);
    }

    /// Enregistre une opération déjà jouée (un déplacement fait à la souris).
    pub fn record(&mut self, op: Op) {
        self.undo.push(op);
        if self.undo.len() > LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self, doc: &mut Doc) -> bool {
        let Some(op) = self.undo.pop() else {
            return false;
        };
        apply(doc, &op, true);
        self.redo.push(op);
        true
    }

    pub fn redo(&mut self, doc: &mut Doc) -> bool {
        let Some(op) = self.redo.pop() else {
            return false;
        };
        apply(doc, &op, false);
        self.undo.push(op);
        true
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{DEFAULT_INK, Kind};

    fn stroke(doc: &mut Doc, x: f64) -> ObjRef {
        doc.mk(
            Kind::Brush,
            DEFAULT_INK,
            4.0,
            false,
            vec![x, 0.0, x + 10.0, 0.0],
        )
    }

    fn ids(doc: &Doc) -> Vec<u64> {
        doc.objs.iter().map(|o| o.borrow().id).collect()
    }

    #[test]
    fn undo_and_redo_an_addition() {
        let (mut doc, mut h) = (Doc::new(), History::default());
        let a = stroke(&mut doc, 0.0);
        h.run(&mut doc, Op::Add(vec![a]));
        assert_eq!(doc.objs.len(), 1);
        assert!(h.undo(&mut doc));
        assert!(doc.objs.is_empty());
        assert!(h.redo(&mut doc));
        assert_eq!(doc.objs.len(), 1);
        assert!(!h.redo(&mut doc));
    }

    #[test]
    fn undoing_a_deletion_restores_the_stacking_order() {
        let (mut doc, mut h) = (Doc::new(), History::default());
        for x in [0.0, 20.0, 40.0] {
            let o = stroke(&mut doc, x);
            h.run(&mut doc, Op::Add(vec![o]));
        }
        let before = ids(&doc);
        let middle = doc.objs[1].clone();
        h.run(&mut doc, Op::Del(vec![middle]));
        assert_eq!(doc.objs.len(), 2);
        h.undo(&mut doc);
        assert_eq!(ids(&doc), before);
    }

    #[test]
    fn undo_and_redo_a_move() {
        let (mut doc, mut h) = (Doc::new(), History::default());
        let a = stroke(&mut doc, 0.0);
        h.run(&mut doc, Op::Add(vec![a.clone()]));
        h.run(
            &mut doc,
            Op::Move {
                objs: vec![a.clone()],
                dx: 5.0,
                dy: -2.0,
            },
        );
        assert_eq!(a.borrow().p, vec![5.0, -2.0, 15.0, -2.0]);
        h.undo(&mut doc);
        assert_eq!(a.borrow().p, vec![0.0, 0.0, 10.0, 0.0]);
        h.redo(&mut doc);
        assert_eq!(a.borrow().p, vec![5.0, -2.0, 15.0, -2.0]);
    }

    #[test]
    fn a_new_operation_clears_redo() {
        let (mut doc, mut h) = (Doc::new(), History::default());
        let a = stroke(&mut doc, 0.0);
        h.run(&mut doc, Op::Add(vec![a]));
        h.undo(&mut doc);
        let b = stroke(&mut doc, 20.0);
        h.run(&mut doc, Op::Add(vec![b]));
        assert!(!h.can_redo());
        assert_eq!(doc.objs.len(), 1);
    }

    #[test]
    fn history_keeps_two_hundred_operations() {
        let (mut doc, mut h) = (Doc::new(), History::default());
        for i in 0..LIMIT + 5 {
            let o = stroke(&mut doc, i as f64);
            h.run(&mut doc, Op::Add(vec![o]));
        }
        let mut n = 0;
        while h.undo(&mut doc) {
            n += 1;
        }
        assert_eq!(n, LIMIT);
        assert_eq!(doc.objs.len(), 5);
    }

    #[test]
    fn undo_drops_removed_strokes_from_the_selection() {
        let (mut doc, mut h) = (Doc::new(), History::default());
        let a = stroke(&mut doc, 0.0);
        let id = a.borrow().id;
        h.run(&mut doc, Op::Add(vec![a]));
        doc.sel.insert(id);
        h.undo(&mut doc);
        assert!(doc.sel.is_empty());
    }
}
