//! L'application : la fenêtre, le clavier, la souris et la barre d'état.

use eframe::egui::{self, CursorIcon, Event, Key, MouseWheelUnit, PointerButton, Pos2, Sense, Ui};

use crate::editor::{Btn, Editor};
use crate::prefs::Prefs;
use crate::tools::Tool;
use crate::view;

/// Un cran de molette, en pixels comme le navigateur le compte.
const WHEEL_LINE: f64 = 100.0;

pub struct PaintApp {
    ed: Editor,
    prefs: Prefs,
    hover: Option<Pos2>,
}

impl PaintApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Ctrl + 0 et compagnie ne doivent pas zoomer l'interface
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let prefs = Prefs::load();
        let mut ed = Editor::new();
        ed.smooth = prefs.smooth;
        Self {
            ed,
            prefs,
            hover: None,
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            let Event::Key {
                key,
                physical_key,
                pressed: true,
                repeat,
                modifiers,
            } = ev
            else {
                continue;
            };
            if modifiers.command {
                match key {
                    Key::Z if modifiers.shift => self.ed.redo(),
                    Key::Z => self.ed.undo(),
                    Key::Y => self.ed.redo(),
                    Key::A => self.ed.select_all(),
                    _ => {}
                }
                continue;
            }
            if modifiers.alt || repeat {
                continue;
            }
            if let Some(tool) = Tool::ALL
                .into_iter()
                .find(|t| Key::from_name(&t.key().to_string()) == Some(key))
            {
                self.ed.set_tool(tool);
                continue;
            }
            match key {
                Key::G => {
                    self.prefs.grid = !self.prefs.grid;
                    self.prefs.save();
                }
                Key::F => {
                    let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
                }
                Key::Escape => self.ed.doc.sel.clear(),
                Key::Delete | Key::Backspace => {
                    self.ed.delete_selection();
                }
                // « 0 » se tape sans Maj sur un clavier azerty : on regarde aussi la touche physique
                _ if key == Key::Num0 || physical_key == Some(Key::Num0) => self.ed.recenter(),
                _ => {}
            }
        }
    }

    fn status(&self, ui: &mut Ui) {
        let n = self.ed.doc.objs.len();
        let pts = self.ed.doc.point_count();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 18.0;
            ui.label(format!("{} %", (self.ed.cam.z * 100.0).round()));
            ui.label(format!(
                "{n} élément{} · {} points",
                if n > 1 { "s" } else { "" },
                thousands(pts)
            ));
            ui.label("Nouveau croquis");
        });
    }

    fn canvas(&mut self, ui: &mut Ui) {
        let rect = ui.max_rect();
        ui.allocate_rect(rect, Sense::click_and_drag());
        let ctx = ui.ctx().clone();
        let layer = ui.layer_id();
        let ppp = ctx.pixels_per_point();
        self.ed.view = (rect.width() as f64, rect.height() as f64);

        let (events, shift) = ctx.input(|i| (i.events.clone(), i.modifiers.shift));
        let space = !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_down(Key::Space));
        let over = |p: Pos2| rect.contains(p) && ctx.layer_id_at(p).is_none_or(|l| l == layer);
        let local = |p: Pos2| ((p.x - rect.min.x) as f64, (p.y - rect.min.y) as f64);

        for ev in &events {
            match *ev {
                Event::PointerMoved(p) => {
                    self.hover = over(p).then_some(p);
                    let (x, y) = local(p);
                    self.ed.drag(x, y, shift);
                }
                Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers,
                } => {
                    let Some(btn) = btn(button) else { continue };
                    if !pressed {
                        self.ed.up(btn);
                    } else if over(pos) {
                        let (x, y) = local(pos);
                        self.ed.down(x, y, btn, modifiers.shift, space);
                    }
                }
                Event::PointerGone => self.hover = None,
                Event::WindowFocused(false) => self.ed.finish(),
                Event::MouseWheel {
                    unit,
                    delta,
                    modifiers,
                    ..
                } => {
                    let Some(h) = self.hover else { continue };
                    let dy = -delta.y as f64
                        * match unit {
                            MouseWheelUnit::Point => 1.0,
                            MouseWheelUnit::Line => WHEEL_LINE,
                            MouseWheelUnit::Page => rect.height() as f64,
                        };
                    let (x, y) = local(h);
                    self.ed.wheel(x, y, dy, modifiers.shift);
                }
                _ => {}
            }
        }

        if self.hover.is_some() {
            ctx.set_cursor_icon(if self.ed.panning() {
                CursorIcon::Grabbing
            } else if self.ed.moving() {
                CursorIcon::Move
            } else if space || self.ed.tool == Tool::Hand {
                CursorIcon::Grab
            } else {
                match self.ed.tool {
                    Tool::Brush | Tool::Eraser => CursorIcon::None,
                    Tool::Select => CursorIcon::Default,
                    _ => CursorIcon::Crosshair,
                }
            });
        }

        let hover = self.hover.filter(|_| !space);
        view::paint(
            &ui.painter_at(rect),
            rect,
            &self.ed,
            &self.prefs,
            hover,
            ppp,
        );
    }
}

fn btn(b: PointerButton) -> Option<Btn> {
    match b {
        PointerButton::Primary => Some(Btn::Left),
        PointerButton::Middle => Some(Btn::Middle),
        PointerButton::Secondary => Some(Btn::Right),
        _ => None,
    }
}

/// 12345 → « 12 345 », avec une espace insécable.
fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('\u{a0}');
        }
        out.push(c);
    }
    out
}

impl eframe::App for PaintApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.keys(ui.ctx());
        egui::Panel::bottom("etat")
            .exact_size(26.0)
            .show(ui, |ui| self.status(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| self.canvas(ui));
    }
}
