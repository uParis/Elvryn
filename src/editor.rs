//! L'éditeur : le dessin, son historique, la caméra, l'outil et le geste en cours.
//!
//! Les positions reçues sont en points d'écran, relatives au coin du canevas.

use crate::doc::{DEFAULT_INK, Doc, Kind, ObjRef};
use crate::history::{History, Op};
use crate::num::to_fixed;
use crate::tools::{Tool, hit};
use crate::view::camera::Camera;

/// Le pinceau n'ajoute un point qu'après ce déplacement à l'écran.
const BRUSH_STEP_PX: f64 = 1.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Btn {
    Left,
    Middle,
    Right,
}

pub enum Gesture {
    /// Déplacement de la vue depuis le point d'écran (sx, sy).
    Pan { sx: f64, sy: f64, from: Camera },
    /// Trait en cours de tracé, pas encore dans le dessin.
    Draw(ObjRef),
    /// Gomme : dernier point du monde touché et traits déjà effacés pendant le geste.
    Erase {
        lx: f64,
        ly: f64,
        erased: Vec<ObjRef>,
    },
}

pub struct Editor {
    pub doc: Doc,
    pub hist: History,
    pub cam: Camera,
    pub tool: Tool,
    pub color: String,
    pub size: f64,
    pub smooth: bool,
    gesture: Option<(Btn, Gesture)>,
    /// Taille du canevas à l'écran.
    pub view: (f64, f64),
    /// Augmente à chaque changement du dessin.
    pub rev: u64,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            doc: Doc::new(),
            hist: History::default(),
            cam: Camera::default(),
            tool: Tool::Brush,
            color: DEFAULT_INK.into(),
            size: 4.0,
            smooth: true,
            gesture: None,
            view: (800.0, 600.0),
            rev: 0,
        }
    }

    /// Le trait en cours de tracé.
    pub fn drawing(&self) -> Option<&ObjRef> {
        match &self.gesture {
            Some((_, Gesture::Draw(o))) => Some(o),
            _ => None,
        }
    }

    pub fn panning(&self) -> bool {
        matches!(self.gesture, Some((_, Gesture::Pan { .. })))
    }

    pub fn busy(&self) -> bool {
        self.gesture.is_some()
    }

    pub fn down(&mut self, sx: f64, sy: f64, btn: Btn, _shift: bool, space: bool) {
        if self.gesture.is_some() {
            return;
        }
        if matches!(btn, Btn::Middle | Btn::Right) || space || self.tool == Tool::Hand {
            self.gesture = Some((
                btn,
                Gesture::Pan {
                    sx,
                    sy,
                    from: self.cam,
                },
            ));
            return;
        }
        if btn != Btn::Left {
            return;
        }
        let (wx, wy) = self.cam.s2w(sx, sy);
        let shape = match self.tool {
            Tool::Rect => Some(Kind::Rect),
            Tool::Ellipse => Some(Kind::Ellipse),
            Tool::Line => Some(Kind::Line),
            _ => None,
        };
        if self.tool == Tool::Brush {
            let o = self.doc.mk(
                Kind::Brush,
                &self.color,
                self.size,
                self.smooth,
                vec![wx, wy],
            );
            self.gesture = Some((btn, Gesture::Draw(o)));
        } else if let Some(kind) = shape {
            // une forme : deux coins, le second suit la souris
            let o = self
                .doc
                .mk(kind, &self.color, self.size, false, vec![wx, wy, wx, wy]);
            self.gesture = Some((btn, Gesture::Draw(o)));
        } else if self.tool == Tool::Eraser {
            let mut erased = Vec::new();
            erase_at(&mut self.doc, self.size, wx, wy, &mut erased);
            self.gesture = Some((
                btn,
                Gesture::Erase {
                    lx: wx,
                    ly: wy,
                    erased,
                },
            ));
        }
    }

    pub fn drag(&mut self, sx: f64, sy: f64, shift: bool) {
        let Some((_, g)) = &mut self.gesture else {
            return;
        };
        match g {
            Gesture::Pan {
                sx: ax,
                sy: ay,
                from,
            } => {
                self.cam.x = from.x - (sx - *ax) / self.cam.z;
                self.cam.y = from.y - (sy - *ay) / self.cam.z;
            }
            Gesture::Erase { lx, ly, erased } => {
                // un geste rapide saute d'un bout à l'autre : on gomme tout le chemin parcouru,
                // sinon la gomme passerait à travers un trait sans le voir
                let (wx, wy) = self.cam.s2w(sx, sy);
                let step = 2f64.max(self.size * 0.5);
                let n = ((wx - *lx).hypot(wy - *ly) / step).ceil().max(1.0) as usize;
                for i in 1..=n {
                    let t = i as f64 / n as f64;
                    let (x, y) = (*lx + (wx - *lx) * t, *ly + (wy - *ly) * t);
                    erase_at(&mut self.doc, self.size, x, y, erased);
                }
                (*lx, *ly) = (wx, wy);
            }
            Gesture::Draw(o) => {
                let (wx, wy) = self.cam.s2w(sx, sy);
                let mut o = o.borrow_mut();
                if o.kind == Kind::Brush {
                    let n = o.p.len();
                    if (wx - o.p[n - 2]).hypot(wy - o.p[n - 1]) * self.cam.z > BRUSH_STEP_PX {
                        o.p.push(to_fixed(wx, 1));
                        o.p.push(to_fixed(wy, 1));
                        o.touch();
                    }
                } else {
                    let (mut x2, mut y2) = (wx, wy);
                    if shift && o.kind != Kind::Line {
                        // Maj : carré ou cercle parfait, dans le quart où va la souris
                        let d = (wx - o.p[0]).abs().max((wy - o.p[1]).abs());
                        x2 = o.p[0] + sign(wx - o.p[0]) * d;
                        y2 = o.p[1] + sign(wy - o.p[1]) * d;
                    }
                    o.p[2] = x2;
                    o.p[3] = y2;
                    o.touch();
                }
            }
        }
    }

    /// Bouton relâché : seul celui qui a commencé le geste le termine.
    pub fn up(&mut self, btn: Btn) {
        if matches!(&self.gesture, Some((b, _)) if *b == btn) {
            self.finish();
        }
    }

    /// Termine le geste en cours.
    pub fn finish(&mut self) {
        let Some((_, g)) = self.gesture.take() else {
            return;
        };
        match g {
            Gesture::Pan { .. } => {}
            Gesture::Draw(o) => {
                {
                    let mut b = o.borrow_mut();
                    for v in &mut b.p {
                        *v = to_fixed(*v, 1);
                    }
                    b.touch();
                }
                self.run(Op::Add(vec![o]));
            }
            Gesture::Erase { erased, .. } if !erased.is_empty() => {
                // les traits reviennent le temps d'enregistrer leur suppression
                self.doc.objs.extend(erased.iter().cloned());
                self.doc.sort_by_z();
                self.run(Op::Del(erased));
            }
            Gesture::Erase { .. } => {}
        }
    }

    /// Molette : zoom autour du curseur, ou défilement horizontal avec Maj.
    pub fn wheel(&mut self, sx: f64, sy: f64, delta: f64, shift: bool) {
        if shift {
            self.cam.x += delta / self.cam.z;
        } else {
            self.cam.zoom_at(sx, sy, delta);
        }
    }

    pub fn run(&mut self, op: Op) {
        self.hist.run(&mut self.doc, op);
        self.rev += 1;
    }

    pub fn undo(&mut self) {
        if self.hist.undo(&mut self.doc) {
            self.rev += 1;
        }
    }

    pub fn redo(&mut self) {
        if self.hist.redo(&mut self.doc) {
            self.rev += 1;
        }
    }

    /// Recentre la vue sur le dessin.
    pub fn recenter(&mut self) {
        self.cam = Camera::framing(self.doc.bounds(), self.view.0, self.view.1);
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.tool = tool;
        if tool != Tool::Select {
            self.doc.sel.clear();
        }
    }
}

/// La gomme efface les traits entiers qu'elle touche.
fn erase_at(doc: &mut Doc, size: f64, x: f64, y: f64, erased: &mut Vec<ObjRef>) {
    let r = 3f64.max(size * 0.75);
    let gone: Vec<ObjRef> = doc
        .objs
        .iter()
        .filter(|o| hit(&o.borrow(), x, y, r))
        .cloned()
        .collect();
    if !gone.is_empty() {
        doc.remove(&gone);
        erased.extend(gone);
    }
}

/// `Math.sign` : zéro reste zéro (`f64::signum` donnerait 1).
fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drag_shape(tool: Tool, to: (f64, f64), shift: bool) -> Vec<f64> {
        let mut ed = Editor::new();
        ed.set_tool(tool);
        ed.down(10.0, 10.0, Btn::Left, false, false);
        ed.drag(to.0, to.1, shift);
        ed.up(Btn::Left);
        assert_eq!(ed.doc.objs.len(), 1);
        ed.doc.objs[0].borrow().p.clone()
    }

    #[test]
    fn shapes_keep_their_two_corners() {
        assert_eq!(
            drag_shape(Tool::Rect, (110.04, 60.0), false),
            vec![10.0, 10.0, 110.0, 60.0]
        );
        assert_eq!(
            drag_shape(Tool::Line, (-20.0, 35.0), false),
            vec![10.0, 10.0, -20.0, 35.0]
        );
    }

    #[test]
    fn shift_makes_a_square_toward_the_mouse() {
        assert_eq!(
            drag_shape(Tool::Rect, (110.0, 60.0), true),
            vec![10.0, 10.0, 110.0, 110.0]
        );
        assert_eq!(
            drag_shape(Tool::Ellipse, (-30.0, 30.0), true),
            vec![10.0, 10.0, -30.0, 50.0]
        );
        // dans l'axe, Math.sign(0) laisse la forme plate, comme dans le navigateur
        assert_eq!(
            drag_shape(Tool::Rect, (10.0, 60.0), true),
            vec![10.0, 10.0, 10.0, 60.0]
        );
    }

    #[test]
    fn shift_does_not_constrain_a_line() {
        assert_eq!(
            drag_shape(Tool::Line, (110.0, 60.0), true),
            vec![10.0, 10.0, 110.0, 60.0]
        );
    }

    #[test]
    fn shapes_are_not_smoothed() {
        let mut ed = Editor::new();
        ed.set_tool(Tool::Ellipse);
        ed.down(0.0, 0.0, Btn::Left, false, false);
        ed.up(Btn::Left);
        let o = ed.doc.objs[0].borrow();
        assert!(!o.smooth);
        assert_eq!(o.kind, Kind::Ellipse);
    }

    /// Un trait vertical en x = 50, de y = 0 à y = 100.
    fn with_vertical_stroke(ed: &mut Editor, x: f64) {
        let o = ed
            .doc
            .mk(Kind::Brush, DEFAULT_INK, 4.0, false, vec![x, 0.0, x, 100.0]);
        ed.run(Op::Add(vec![o]));
    }

    #[test]
    fn a_fast_eraser_stroke_does_not_jump_over_a_line() {
        let mut ed = Editor::new();
        with_vertical_stroke(&mut ed, 50.0);
        ed.set_tool(Tool::Eraser);
        // un seul mouvement de 100 px : ni le départ ni l'arrivée ne touchent le trait
        ed.down(0.0, 50.0, Btn::Left, false, false);
        assert_eq!(ed.doc.objs.len(), 1);
        ed.drag(100.0, 50.0, false);
        assert!(ed.doc.objs.is_empty());
        ed.up(Btn::Left);
        assert!(ed.doc.objs.is_empty());
    }

    #[test]
    fn undoing_the_eraser_brings_strokes_back_in_order() {
        let mut ed = Editor::new();
        for x in [20.0, 50.0, 80.0] {
            with_vertical_stroke(&mut ed, x);
        }
        let before: Vec<u64> = ed.doc.objs.iter().map(|o| o.borrow().id).collect();
        ed.set_tool(Tool::Eraser);
        ed.down(0.0, 50.0, Btn::Left, false, false);
        ed.drag(60.0, 50.0, false);
        ed.up(Btn::Left);
        assert_eq!(ed.doc.objs.len(), 1);
        ed.undo();
        let after: Vec<u64> = ed.doc.objs.iter().map(|o| o.borrow().id).collect();
        assert_eq!(after, before);
        ed.redo();
        assert_eq!(ed.doc.objs.len(), 1);
    }

    #[test]
    fn erasing_nothing_leaves_no_history() {
        let mut ed = Editor::new();
        with_vertical_stroke(&mut ed, 50.0);
        ed.set_tool(Tool::Eraser);
        ed.down(200.0, 200.0, Btn::Left, false, false);
        ed.drag(300.0, 300.0, false);
        ed.up(Btn::Left);
        ed.undo(); // défait l'ajout du trait, pas un coup de gomme vide
        assert!(ed.doc.objs.is_empty());
    }

    #[test]
    fn brush_adds_a_point_only_past_the_step() {
        let mut ed = Editor::new();
        ed.down(0.0, 0.0, Btn::Left, false, false);
        ed.drag(1.0, 0.0, false); // 1 px : trop près
        ed.drag(2.0, 0.0, false);
        ed.drag(3.0, 0.0, false); // 1 px du dernier point : ignoré
        ed.drag(4.04, 0.0, false);
        ed.up(Btn::Left);
        assert_eq!(ed.doc.objs.len(), 1);
        assert_eq!(
            ed.doc.objs[0].borrow().p,
            vec![0.0, 0.0, 2.0, 0.0, 4.0, 0.0]
        );
        assert!(ed.hist.can_undo());
    }

    #[test]
    fn brush_step_is_measured_on_screen() {
        let mut ed = Editor::new();
        ed.cam.z = 4.0;
        ed.down(0.0, 0.0, Btn::Left, false, false);
        ed.drag(2.0, 0.0, false); // 0,5 unité du monde, mais 2 px à l'écran
        ed.up(Btn::Left);
        assert_eq!(ed.doc.objs[0].borrow().p, vec![0.0, 0.0, 0.5, 0.0]);
    }

    #[test]
    fn brush_points_are_rounded_to_a_tenth() {
        let mut ed = Editor::new();
        ed.cam = Camera {
            x: 0.123,
            y: -0.456,
            z: 1.0,
        };
        ed.down(10.0, 10.0, Btn::Left, false, false);
        ed.drag(13.333, 17.777, false);
        ed.up(Btn::Left);
        assert_eq!(ed.doc.objs[0].borrow().p, vec![10.1, 9.5, 13.5, 17.3]);
    }

    #[test]
    fn right_button_pans_the_view() {
        let mut ed = Editor::new();
        ed.cam.z = 2.0;
        ed.down(100.0, 100.0, Btn::Right, false, false);
        ed.drag(140.0, 80.0, false);
        ed.up(Btn::Right);
        assert_eq!((ed.cam.x, ed.cam.y), (-20.0, 10.0));
        assert!(ed.doc.objs.is_empty());
    }

    #[test]
    fn another_button_does_not_end_the_stroke() {
        let mut ed = Editor::new();
        ed.down(0.0, 0.0, Btn::Left, false, false);
        ed.up(Btn::Right);
        assert!(ed.busy());
        ed.up(Btn::Left);
        assert!(!ed.busy());
    }
}
