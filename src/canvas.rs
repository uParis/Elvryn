//! Le canevas, en deux couches.
//!
//! - La feuille : le fond, la grille et les traits enregistrés. C'est une vue que GPUI garde
//!   telle quelle d'une image à l'autre tant que le dessin, la vue ou le fond ne changent pas :
//!   bouger la souris ne recalcule aucun trait.
//! - Le calque : le trait en cours, la sélection et le curseur, redessinés à chaque mouvement.
//!   Il reçoit aussi la souris.
//!
//! Chaque trait devient un chemin GPUI épaissi avec des bouts et des jointures ronds, comme le
//! canevas du navigateur, puis rempli par la carte graphique avec un anticrénelage analytique.
//! Seuls les traits visibles sont tracés, trouvés par l'index spatial du moteur.

use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::{
    BorderStyle, Bounds, Context, CursorStyle, DispatchPhase, Hsla, IntoElement, LineCap, LineJoin,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathBuilder, PathStyle, Pixels,
    Point, Render, ScrollDelta, ScrollEvent, StrokeOptions, Styled, Window, canvas, fill, point,
    px, quad, size, transparent_black,
};

use crate::app::Elvryn;
use crate::camera::Camera;
use crate::doc::{Obj, ObjRef, lum};
use crate::editor::Btn;
use crate::geometry::{self, MIN_GAP, Outline, Pt, Seg, View};
use crate::index::SpatialIndex;
use crate::prefs::DEFAULT_BG;
use crate::tools::Tool;
use crate::ui::palette;
use crate::ui::theme::{alpha, hex};

/// Un cran de molette vaut 100 pixels dans le navigateur ; Windows en compte 3 lignes.
const WHEEL_LINE: f64 = 100.0 / 3.0;
/// Côté d'une case de la grille, en unités du monde ; sous 16 px à l'écran, la case double.
const GRID: f64 = 32.0;
const GRID_MIN_PX: f64 = 16.0;

// ---------------------------------------------------------------------- la feuille

#[derive(Default)]
pub struct Sheet {
    objs: Rc<Vec<ObjRef>>,
    /// Position de chaque trait dans l'ordre d'empilement.
    order: Rc<HashMap<u64, usize>>,
    index: Rc<SpatialIndex>,
    cam: Camera,
    bg: String,
    grid: bool,
}

impl Sheet {
    /// `objs` n'est donné que si le dessin a changé : l'index n'est refait qu'alors.
    pub fn set(&mut self, objs: Option<Vec<ObjRef>>, cam: Camera, bg: &str, grid: bool) {
        if let Some(objs) = objs {
            self.index = Rc::new(SpatialIndex::new(&objs));
            self.order = Rc::new(
                objs.iter()
                    .enumerate()
                    .map(|(i, o)| (o.borrow().id, i))
                    .collect(),
            );
            self.objs = Rc::new(objs);
        }
        self.cam = cam;
        self.bg = bg.to_owned();
        self.grid = grid;
    }
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (objs, order, index) = (self.objs.clone(), self.order.clone(), self.index.clone());
        let (cam, grid) = (self.cam, self.grid);
        let bg = self.bg.clone();
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                // le navigateur n'a pas d'horloge pour `Instant`
                #[cfg(not(target_family = "wasm"))]
                let started = std::time::Instant::now();
                let bg_color =
                    palette::rgb(crate::doc::parse_hex(&bg).map_or(DEFAULT_BG, |_| bg.as_str()));
                window.paint_quad(fill(bounds, bg_color));
                if grid {
                    paint_grid(bounds, &cam, lum(&bg) > 0.5, window);
                }
                let view = view_of(bounds, cam);
                let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                let mut visible: Vec<usize> = index
                    .query(view.visible(w, h))
                    .iter()
                    .filter_map(|id| order.get(id).copied())
                    .collect();
                visible.sort_unstable();
                #[cfg_attr(target_family = "wasm", allow(unused_variables))]
                let count = visible.len();
                for i in visible {
                    paint_obj(&objs[i].borrow(), &view, window);
                }
                #[cfg(not(target_family = "wasm"))]
                if perf() {
                    eprintln!(
                        "feuille : {count} traits en {:.2} ms",
                        started.elapsed().as_secs_f64() * 1000.0
                    );
                }
            },
        )
        .size_full()
    }
}

/// `ELVRYN_PERF=1` : le temps de tracé de la feuille s'affiche dans la console.
fn perf() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ELVRYN_PERF").is_some())
}

fn view_of(bounds: Bounds<Pixels>, cam: Camera) -> View {
    View {
        origin: Pt::new(f32::from(bounds.origin.x), f32::from(bounds.origin.y)),
        cam,
    }
}

fn gp(p: Pt) -> Point<Pixels> {
    point(px(p.x), px(p.y))
}

/// Un trait : un disque, ou un chemin épaissi aux bouts et aux jointures ronds.
pub fn paint_obj(o: &Obj, view: &View, window: &mut Window) {
    let Some(outline) = geometry::outline(o, view, MIN_GAP) else {
        return;
    };
    let color = palette::color(o.rgb());
    match outline {
        Outline::Dot { at, radius } => {
            let d = radius * 2.0;
            let b = Bounds::new(
                point(px(at.x - radius), px(at.y - radius)),
                size(px(d), px(d)),
            );
            window.paint_quad(quad(
                b,
                px(radius),
                color,
                px(0.0),
                transparent_black(),
                BorderStyle::default(),
            ));
        }
        Outline::Stroke {
            segs,
            closed,
            width,
        } => {
            let mut b =
                PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
                    line_width: width,
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    miter_limit: 4.0,
                }));
            for s in segs {
                match s {
                    Seg::Move(p) => b.move_to(gp(p)),
                    Seg::Line(p) => b.line_to(gp(p)),
                    Seg::Quad { ctrl, to } => b.curve_to(gp(to), gp(ctrl)),
                }
            }
            if closed {
                b.close();
            }
            if let Ok(path) = b.build() {
                window.paint_path(path, color);
            }
        }
    }
}

/// La grille : des cases comme du papier quadrillé, une ligne forte toutes les quatre, chaque
/// ligne large d'un pixel de l'écran et posée sur la grille des pixels.
fn paint_grid(bounds: Bounds<Pixels>, cam: &Camera, light_bg: bool, window: &mut Window) {
    if !(cam.x.is_finite() && cam.y.is_finite() && cam.z.is_finite() && cam.z > 0.0) {
        return;
    }
    let mut gw = GRID;
    while gw * cam.z < GRID_MIN_PX {
        gw *= 2.0;
    }
    let (ink, a_minor, a_major) = if light_bg {
        (hex(0x111214), 0.07, 0.14)
    } else {
        (hex(0xffffff), 0.06, 0.12)
    };
    let (minor, major) = (alpha(ink, a_minor), alpha(ink, a_major));
    let ppp = window.scale_factor();
    let one = 1.0 / ppp;
    let snap = |v: f32| (v * ppp).round() / ppp;
    let (x0, y0) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (w, h) = (f64::from(bounds.size.width), f64::from(bounds.size.height));
    // autant de lignes que l'écran en montre, comptées en flottants : une caméra très loin de
    // l'origine ferait déborder un compteur entier
    let lines = |from: f64, span: f64| {
        let k0 = (from / gw).floor();
        let n = (span / cam.z / gw).ceil() as usize + 1;
        (0..=n).map(move |i| k0 + i as f64)
    };
    let tone = |k: f64| {
        if k.rem_euclid(4.0) == 0.0 {
            major
        } else {
            minor
        }
    };
    for k in lines(cam.x, w) {
        let x = snap(x0 + ((k * gw - cam.x) * cam.z) as f32);
        let r = Bounds::new(point(px(x), px(y0)), size(px(one), bounds.size.height));
        window.paint_quad(fill(r, tone(k)));
    }
    for k in lines(cam.y, h) {
        let y = snap(y0 + ((k * gw - cam.y) * cam.z) as f32);
        let r = Bounds::new(point(px(x0), px(y)), size(bounds.size.width, px(one)));
        window.paint_quad(fill(r, tone(k)));
    }
}

// ---------------------------------------------------------------------- le calque

/// Ce que le calque dessine, relevé au moment du rendu.
struct Layer {
    drawing: Option<ObjRef>,
    selection: Option<[f64; 4]>,
    band: Option<[f64; 4]>,
    /// Le cercle du pinceau ou de la gomme : centre et rayon.
    ring: Option<(Point<Pixels>, f32)>,
    light: bool,
    cam: Camera,
    cursor: CursorStyle,
    hide_cursor: bool,
}

impl Elvryn {
    fn layer(&self) -> Layer {
        let ed = &self.ed;
        let light = lum(&self.prefs.bg) > 0.5;
        let brushy = matches!(ed.tool, Tool::Brush | Tool::Eraser);
        let ring = self
            .hover
            .filter(|_| brushy && !self.space && !ed.panning())
            .map(|at| {
                let z = ed.cam.z as f32;
                let size = ed.size as f32;
                let r = if ed.tool == Tool::Eraser {
                    (size * 1.5 * z).max(6.0) / 2.0 + 4.0
                } else {
                    (size * z / 2.0).max(2.0)
                };
                (at, r)
            });
        let cursor = if ed.panning() || ed.moving() {
            CursorStyle::ClosedHand
        } else if self.space || ed.tool == Tool::Hand {
            CursorStyle::OpenHand
        } else {
            match ed.tool {
                Tool::Select | Tool::Brush | Tool::Eraser => CursorStyle::Arrow,
                _ => CursorStyle::Crosshair,
            }
        };
        Layer {
            drawing: ed.drawing().cloned(),
            selection: ed.selection_bounds(),
            band: ed.band(),
            ring,
            light,
            cam: ed.cam,
            cursor,
            hide_cursor: brushy && !self.space && !ed.panning() && self.hover.is_some(),
        }
    }

    /// Le calque : trait en cours, sélection, curseur ; et la souris du canevas.
    pub fn overlay(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let layer = self.layer();
        let this = cx.entity();
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, gpui_kit::HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| {
                // la taille du canevas sert à recentrer la vue
                this.update(cx, |app, _| {
                    app.canvas = bounds;
                    app.ed.view = (f64::from(bounds.size.width), f64::from(bounds.size.height));
                });
                paint_layer(&layer, bounds, window);
                window.set_cursor_style(layer.cursor, &hitbox);
                crate::platform::hide_cursor(layer.hide_cursor && hitbox.is_hovered(window));

                let (app, hb) = (this.clone(), hitbox.clone());
                window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble && hb.is_hovered(window) {
                        app.update(cx, |app, cx| app.canvas_down(ev, bounds, window, cx));
                    }
                });
                let (app, hb) = (this.clone(), hitbox.clone());
                window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble {
                        let over = hb.is_hovered(window);
                        app.update(cx, |app, cx| app.canvas_move(ev, bounds, over, cx));
                    }
                });
                let app = this.clone();
                window.on_mouse_event(move |ev: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble
                        && let Some(btn) = btn(ev.button)
                    {
                        app.update(cx, |app, cx| {
                            app.ed.up(btn);
                            cx.notify();
                        });
                    }
                });
                let (app, hb) = (this.clone(), hitbox);
                window.on_mouse_event(move |ev: &ScrollEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble && hb.is_hovered(window) {
                        app.update(cx, |app, cx| app.canvas_wheel(ev, bounds, cx));
                    }
                });
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }

    fn canvas_down(
        &mut self,
        ev: &MouseDownEvent,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus, cx);
        // le clic qui referme une fenêtre flottante, ou les réglages, ne dessine pas
        if self.dismissed.take() == Some(ev.position) {
            return;
        }
        if self.popup.take().is_some() {
            cx.notify();
            return;
        }
        if self.settings {
            self.close_settings(window, cx);
            cx.notify();
            return;
        }
        let Some(btn) = btn(ev.button) else { return };
        let (x, y) = local(bounds, ev.position);
        self.ed.down(x, y, btn, ev.modifiers.shift, self.space);
        cx.notify();
    }

    fn canvas_move(
        &mut self,
        ev: &MouseMoveEvent,
        bounds: Bounds<Pixels>,
        over: bool,
        cx: &mut Context<Self>,
    ) {
        let hover = over.then_some(ev.position);
        let busy = self.ed.busy();
        let changed = hover != self.hover;
        self.hover = hover;
        if busy && ev.pressed_button.is_none() {
            // le bouton a été relâché sans que la fenêtre le voie : le geste s'arrête là
            self.ed.finish();
        } else if busy {
            let (x, y) = local(bounds, ev.position);
            self.ed.drag(x, y, ev.modifiers.shift);
        }
        // le curseur du pinceau suit la souris ; sinon, rien à redessiner
        let ring = matches!(self.ed.tool, Tool::Brush | Tool::Eraser);
        if busy || (changed && (ring || hover.is_none() || self.hover.is_some())) {
            cx.notify();
        }
    }

    fn canvas_wheel(&mut self, ev: &ScrollEvent, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        let (dx, dy) = match ev.delta {
            ScrollDelta::Pixels(p) => (-f64::from(p.x), -f64::from(p.y)),
            ScrollDelta::Lines(p) => (-p.x as f64 * WHEEL_LINE, -p.y as f64 * WHEEL_LINE),
        };
        let (x, y) = local(bounds, ev.position);
        if ev.modifiers.shift {
            self.ed.wheel(x, y, if dx != 0.0 { dx } else { dy }, true);
        } else if dy != 0.0 {
            self.ed.wheel(x, y, dy, false);
        }
        cx.notify();
    }
}

fn local(bounds: Bounds<Pixels>, p: Point<Pixels>) -> (f64, f64) {
    (
        f64::from(p.x - bounds.origin.x),
        f64::from(p.y - bounds.origin.y),
    )
}

fn btn(b: MouseButton) -> Option<Btn> {
    match b {
        MouseButton::Left => Some(Btn::Left),
        MouseButton::Middle => Some(Btn::Middle),
        MouseButton::Right => Some(Btn::Right),
        _ => None,
    }
}

fn paint_layer(layer: &Layer, bounds: Bounds<Pixels>, window: &mut Window) {
    let view = view_of(bounds, layer.cam);
    if let Some(o) = &layer.drawing {
        paint_obj(&o.borrow(), &view, window);
    }
    // la sélection : un cadre pointillé un peu plus large que les traits
    let accent = hex(0x4ea1ff);
    let ppp = window.scale_factor();
    // un trait d'un pixel tombe net quand il passe au milieu d'un pixel
    let crisp = |v: f32| ((v * ppp).floor() + 0.5) / ppp;
    if let Some(b) = layer.selection {
        let (a, c) = (view.pt(b[0], b[1]), view.pt(b[2], b[3]));
        let (x0, y0) = (crisp(a.x - 4.0), crisp(a.y - 4.0));
        let (x1, y1) = (crisp(c.x + 4.0), crisp(c.y + 4.0));
        let mut p = PathBuilder::stroke(px(1.0)).dash_array(&[px(5.0), px(4.0)]);
        p.move_to(point(px(x0), px(y0)));
        p.line_to(point(px(x1), px(y0)));
        p.line_to(point(px(x1), px(y1)));
        p.line_to(point(px(x0), px(y1)));
        p.close();
        if let Ok(path) = p.build() {
            window.paint_path(path, accent);
        }
    }
    if let Some([x0, y0, x1, y1]) = layer.band {
        let at = |x: f64, y: f64| {
            point(
                px(crisp(view.origin.x + x as f32) - 0.5 / ppp),
                px(crisp(view.origin.y + y as f32) - 0.5 / ppp),
            )
        };
        let (a, b) = (at(x0, y0), at(x1, y1));
        let r = Bounds::from_corners(a, point(b.x + px(1.0 / ppp), b.y + px(1.0 / ppp)));
        window.paint_quad(quad(
            r,
            px(0.0),
            alpha(accent, 31.0 / 255.0),
            px(1.0),
            accent,
            BorderStyle::default(),
        ));
    }
    // le curseur du pinceau et de la gomme montre leur taille réelle
    if let Some((at, r)) = layer.ring {
        let ink: Hsla = if layer.light {
            alpha(hex(0x111214), 140.0 / 255.0)
        } else {
            alpha(hex(0xffffff), 179.0 / 255.0)
        };
        let b = Bounds::new(
            point(at.x - px(r + 0.5), at.y - px(r + 0.5)),
            size(px(2.0 * r + 1.0), px(2.0 * r + 1.0)),
        );
        window.paint_quad(quad(
            b,
            px(r + 0.5),
            transparent_black(),
            px(1.0),
            ink,
            BorderStyle::default(),
        ));
    }
}
