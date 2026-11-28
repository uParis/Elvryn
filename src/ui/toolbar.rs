//! Barre d'outils : fichier, historique, outils, couleurs, épaisseur, vue.

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnimationExt, AnyElement, Bounds, BoxShadow, ClickEvent, Context, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, ParentElement, Pixels, SpringAnimation,
    StatefulInteractiveElement, Styled, Window, anchored, deferred, div, point, px, quad, size,
    transparent_black,
};

use super::icons::Icon;
use super::palette;
use super::theme::{Colors, RADIUS, alpha, hex};
use super::widgets::{
    BUTTON, SPRING, appear, icon_button, pad, picker_swatch, separator, swatch, tip,
};
use crate::app::{Drag, Elvryn, Pending, Popup, Target};
use crate::i18n::tr;
use crate::prefs::{MAX_SIZE, MIN_SIZE};
use crate::sound::{self, Sound};
use crate::tools::Tool;

/// Le son discret d'un bouton.
fn tick() {
    sound::play(Sound::Tick);
}

/// Le nom d'un outil dans la langue choisie.
pub fn tool_name(tool: Tool) -> &'static str {
    let t = tr();
    match tool {
        Tool::Brush => t.brush,
        Tool::Rect => t.rect,
        Tool::Ellipse => t.ellipse,
        Tool::Line => t.line,
        Tool::Eraser => t.eraser,
        Tool::Select => t.select,
        Tool::Hand => t.hand,
    }
}

pub fn icon_for(tool: Tool) -> Icon {
    match tool {
        Tool::Brush => Icon::Brush,
        Tool::Rect => Icon::Rect,
        Tool::Ellipse => Icon::Ellipse,
        Tool::Line => Icon::Line,
        Tool::Eraser => Icon::Eraser,
        Tool::Select => Icon::Select,
        Tool::Hand => Icon::Hand,
    }
}

/// Largeur du curseur d'épaisseur, côté de son carré, épaisseur du rail.
const SLIDER: f32 = 124.0;
const THUMB: f32 = 16.0;
const TRACK: f32 = 4.0;
/// Écart entre deux boutons de la barre.
const GAP: f32 = 2.0;

/// Une ombre douce sous les fenêtres flottantes.
pub fn popup_shadow(c: &Colors) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: c.shadow,
        offset: point(px(0.0), px(4.0)),
        blur_radius: px(18.0),
        spread_radius: px(0.0),
        inset: false,
    }]
}

impl Elvryn {
    pub fn toolbar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let t = tr();
        let ctrl = |k: &str| format!("Ctrl + {k}");
        let ed = &self.ed;

        // un bouton qui lance une action
        type Act = fn(&mut Elvryn, &mut Window, &mut Context<Elvryn>);
        let button = |cx: &mut Context<Self>,
                      id: &'static str,
                      icon: Icon,
                      tip_text: String,
                      on: bool,
                      enabled: bool,
                      act: Act| {
            icon_button(id, icon, on, enabled, BUTTON, &c)
                .tooltip(tip(tip_text))
                .when(enabled, |d| {
                    d.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        act(this, window, cx);
                        cx.notify();
                    }))
                })
        };

        let file: [(&'static str, Icon, String, bool, Act); 4] = [
            (
                "nouveau",
                Icon::New,
                t.tip(t.new, &ctrl("N")),
                true,
                |a, w, cx| {
                    tick();
                    a.request(Pending::New, w, cx)
                },
            ),
            (
                "ouvrir",
                Icon::Open,
                t.tip(t.open, &ctrl("O")),
                true,
                |a, w, cx| {
                    tick();
                    a.request(Pending::Open, w, cx)
                },
            ),
            (
                "enregistrer",
                Icon::Save,
                t.tip(t.save, &ctrl("S")),
                true,
                |a, w, cx| {
                    tick();
                    a.save(None, w, cx)
                },
            ),
            (
                "exporter",
                Icon::Png,
                t.tip(t.export, &ctrl(&format!("{} + E", t.key_shift))),
                !ed.doc.objs.is_empty(),
                |a, w, cx| {
                    tick();
                    a.export(w, cx)
                },
            ),
        ];
        let mut row: Vec<AnyElement> = Vec::new();
        for (id, icon, tip_text, enabled, act) in file {
            row.push(button(cx, id, icon, tip_text, false, enabled, act).into_any_element());
        }
        row.push(separator(&c).into_any_element());
        row.push(
            button(
                cx,
                "annuler",
                Icon::Undo,
                t.tip(t.undo, &ctrl("Z")),
                false,
                ed.hist.can_undo(),
                |a, _, _| {
                    tick();
                    a.ed.undo();
                },
            )
            .into_any_element(),
        );
        row.push(
            button(
                cx,
                "retablir",
                Icon::Redo,
                t.tip(t.redo, &ctrl("Y")),
                false,
                ed.hist.can_redo(),
                |a, _, _| {
                    tick();
                    a.ed.redo();
                },
            )
            .into_any_element(),
        );
        row.push(separator(&c).into_any_element());
        row.push(self.tools(&c, cx));
        row.push(separator(&c).into_any_element());
        row.push(div().w(px(4.0)).into_any_element());
        row.extend(self.swatches(&c, cx));
        row.push(self.ink_picker(&c, window, cx));
        row.push(div().w(px(12.0)).into_any_element());
        row.push(self.size_slider(&c, cx));

        // à droite : la vue et les réglages
        let right: [(&'static str, Icon, String, bool, Act); 4] = [
            (
                "grille",
                Icon::Grid,
                t.tip(t.grid, "G"),
                self.prefs.grid,
                |a, _, _| {
                    a.toggle_grid();
                    sound::play(if a.prefs.grid { Sound::On } else { Sound::Off });
                },
            ),
            (
                "recentrer",
                Icon::Center,
                t.tip(t.center, "0"),
                false,
                |a, _, _| {
                    tick();
                    a.ed.recenter();
                },
            ),
            (
                "plein-ecran",
                Icon::Full,
                t.tip(t.fullscreen, "F"),
                false,
                |_, w, _| {
                    tick();
                    w.toggle_fullscreen();
                },
            ),
            (
                "reglages",
                Icon::Gear,
                t.settings.to_string(),
                self.settings,
                |a, w, cx| {
                    if a.settings {
                        a.close_settings(w, cx);
                    } else {
                        sound::play(Sound::Open);
                        a.settings = true;
                    }
                },
            ),
        ];
        row.push(div().flex_1().min_w(px(12.0)).into_any_element());
        for (id, icon, tip_text, on, act) in right {
            row.push(button(cx, id, icon, tip_text, on, true, act).into_any_element());
        }

        div()
            .id("barre-d-outils")
            .flex_none()
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(GAP))
            .px(px(10.0))
            .py(px(5.0))
            .bg(c.panel)
            .border_b_1()
            .border_color(c.line)
            .children(row)
    }

    /// Les outils, et sous l'outil choisi un repère qui glisse d'un outil à l'autre.
    fn tools(&mut self, c: &Colors, cx: &mut Context<Self>) -> AnyElement {
        let t = tr();
        let current = self.ed.tool;
        let at = Tool::ALL.iter().position(|x| *x == current).unwrap_or(0) as f32;
        let marker = div()
            .absolute()
            .top_0()
            .size(px(BUTTON))
            .rounded(px(6.0))
            .bg(c.on())
            .with_spring(
                "repere-outil",
                SpringAnimation::new(SPRING).to(px(at * (BUTTON + GAP))),
                |d, x| d.left(x),
            );
        let buttons = Tool::ALL.into_iter().map(|tool| {
            let tip_text = t.tip(tool_name(tool), &tool.key().to_string());
            // le fond de l'outil choisi est le repère qui glisse, pas le sien
            icon_button(
                ("outil", tool as usize),
                icon_for(tool),
                current == tool,
                true,
                BUTTON,
                c,
            )
            .bg(transparent_black())
            .tooltip(tip(tip_text))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if this.ed.tool != tool {
                    tick();
                }
                this.ed.set_tool(tool);
                cx.notify();
            }))
        });
        div()
            .relative()
            .flex_none()
            .flex()
            .gap(px(GAP))
            .child(marker)
            .children(buttons)
            .into_any_element()
    }

    /// La palette, puis la dernière couleur libre.
    fn swatches(&mut self, c: &Colors, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let t = tr();
        let mut out = Vec::new();
        for (i, hex_code) in self.prefs.active().colors.iter().enumerate() {
            let on = self.ed.color.eq_ignore_ascii_case(hex_code);
            // pas d'infobulle par-dessus le menu ouvert de cette pastille
            let menu_open =
                matches!(&self.popup, Some(Popup::Swatch { hex, .. }) if hex == hex_code);
            let tip_text = format!("{}\n{}", palette::name(hex_code), t.remove_hint);
            let (pick, menu) = (hex_code.clone(), hex_code.clone());
            out.push(
                swatch(("couleur", i), palette::rgb(hex_code), on, BUTTON, c)
                    .when(!menu_open, |d| d.tooltip(tip(tip_text)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        sound::play(Sound::Pop);
                        this.set_color(&pick);
                        cx.notify();
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            this.popup = Some(Popup::Swatch {
                                hex: menu.clone(),
                                at: ev.position,
                            });
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    )
                    .into_any_element(),
            );
        }
        if let Some(custom) = self
            .prefs
            .custom
            .clone()
            .filter(|x| !self.prefs.active().has(x))
        {
            let on = self.ed.color.eq_ignore_ascii_case(&custom);
            out.push(
                swatch("couleur-libre", palette::rgb(&custom), on, BUTTON, c)
                    .tooltip(tip(custom.clone()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        sound::play(Sound::Pop);
                        this.set_color(&custom);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        if let Some(Popup::Swatch { hex: h, at }) = self.popup.clone() {
            out.push(self.swatch_menu(h, at, c, cx));
        }
        out
    }

    /// Le menu d'une pastille : la retirer de la palette.
    fn swatch_menu(
        &mut self,
        hex_code: String,
        at: gpui_kit::Point<Pixels>,
        c: &Colors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let hover = c.hover;
        deferred(
            anchored()
                .position(at)
                .snap_to_window_with_margin(px(8.0))
                .child(appear(
                    div()
                        .id("menu-pastille")
                        .occlude()
                        .p(px(4.0))
                        .bg(c.popup)
                        .border_1()
                        .border_color(c.popup_line)
                        .rounded(px(7.0))
                        .shadow(popup_shadow(c))
                        .on_mouse_down_out(cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            this.popup = None;
                            this.dismissed = Some(ev.position);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .id("retirer")
                                .px(px(8.0))
                                .h(px(24.0))
                                .flex()
                                .items_center()
                                .rounded(RADIUS)
                                .hover(move |s| s.bg(hover))
                                .child(tr().remove_from_palette)
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    sound::play(Sound::Close);
                                    this.prefs.remove_color(&hex_code);
                                    this.prefs.save();
                                    this.popup = None;
                                    cx.notify();
                                })),
                        ),
                    "apparition-menu-pastille",
                    -4.0,
                )),
        )
        .with_priority(1)
        .into_any_element()
    }

    /// Le bouton du sélecteur de couleur libre, et le sélecteur quand il est ouvert.
    fn ink_picker(
        &mut self,
        c: &Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = tr();
        let open = self.popup == Some(Popup::Picker(Target::Ink));
        div()
            .relative()
            .flex_none()
            .child(
                picker_swatch("selecteur", palette::rgb(&self.ed.color), false, BUTTON, c)
                    .when(!open, |d| d.tooltip(tip(t.pick_color)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                            let just_closed = this.dismissed.take() == Some(ev.position);
                            if !just_closed {
                                this.toggle_picker(Target::Ink, window, cx);
                            }
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    ),
            )
            .when(open, |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(BUTTON + 6.0))
                        .left_0()
                        .child(self.picker_popup(Target::Ink, window, cx)),
                )
            })
            .into_any_element()
    }

    /// Le curseur d'épaisseur : un rail rempli d'accent jusqu'à un carré blanc, blanc dans les
    /// deux thèmes, et la valeur à côté.
    fn size_slider(&mut self, c: &Colors, cx: &mut Context<Self>) -> AnyElement {
        let value = self.ed.size;
        let (rail, accent) = (c.rail, c.accent);
        let dragging = self.drag == Some(Drag::Size);
        let app = cx.entity();
        div()
            .flex()
            .items_center()
            .flex_none()
            .child(
                div()
                    .id("epaisseur")
                    .w(px(SLIDER))
                    .h(px(BUTTON))
                    .tooltip(tip(tr().size))
                    .child(
                        pad(app, Drag::Size, move |b, hovered, window| {
                            paint_slider(b, value, hovered || dragging, rail, accent, window)
                        })
                        .size_full(),
                    ),
            )
            .child(
                div()
                    .w(px(30.0))
                    .flex()
                    .justify_center()
                    .text_size(px(13.5))
                    .child(format!("{}", value as i64)),
            )
            .into_any_element()
    }

    /// La souris presse ou fait glisser une zone : épaisseur, carré ou bande du sélecteur.
    pub fn pad(
        &mut self,
        kind: Drag,
        (u, v, width): (f32, f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match kind {
            Drag::Size => {
                // le carré reste entier dans le rail : le bout du rail est à un demi-carré du bord
                let x = u * width;
                let t = ((x - THUMB / 2.0) / (width - THUMB)).clamp(0.0, 1.0) as f64;
                let size = (MIN_SIZE + t * (MAX_SIZE - MIN_SIZE)).round();
                if size != self.ed.size {
                    self.ed.set_size(size);
                }
            }
            Drag::Square(target) => {
                self.picker.hsv[1] = u;
                self.picker.hsv[2] = 1.0 - v;
                self.picked_hsv(target, window, cx);
            }
            Drag::Hue(target) => {
                self.picker.hsv[0] = u;
                self.picked_hsv(target, window, cx);
            }
        }
        cx.notify();
    }

    pub fn pad_end(&mut self, cx: &mut Context<Self>) {
        if self.drag == Some(Drag::Size) {
            // l'épaisseur sera encore là au prochain lancement
            self.prefs.size = self.ed.size;
        }
        if self.drag.is_some() {
            self.prefs.save();
        }
        self.drag = None;
        cx.notify();
    }
}

fn paint_slider(
    b: Bounds<Pixels>,
    value: f64,
    big: bool,
    rail: gpui_kit::Hsla,
    accent: gpui_kit::Hsla,
    window: &mut Window,
) {
    let ppp = window.scale_factor();
    let snap = |v: f32| (v * ppp).round() / ppp;
    let (x0, w) = (f32::from(b.origin.x), f32::from(b.size.width));
    let y = f32::from(b.origin.y) + f32::from(b.size.height) / 2.0;
    let left = x0 + THUMB / 2.0;
    let width = w - THUMB;
    let t = ((value - MIN_SIZE) / (MAX_SIZE - MIN_SIZE)).clamp(0.0, 1.0) as f32;
    let x = left + t * width;
    let track = |x1: f32| {
        Bounds::from_corners(
            point(px(snap(left)), px(snap(y - TRACK / 2.0))),
            point(px(snap(x1)), px(snap(y + TRACK / 2.0))),
        )
    };
    window.paint_quad(quad(
        track(left + width),
        px(TRACK / 2.0),
        rail,
        px(0.0),
        transparent_black(),
        Default::default(),
    ));
    window.paint_quad(quad(
        track(x),
        px(TRACK / 2.0),
        accent,
        px(0.0),
        transparent_black(),
        Default::default(),
    ));
    let s = THUMB + if big { 2.0 } else { 0.0 };
    let knob = Bounds::new(
        point(px(snap(x - s / 2.0)), px(snap(y - s / 2.0))),
        size(px(s), px(s)),
    );
    let shadow = Bounds::new(point(knob.origin.x, knob.origin.y + px(1.0)), knob.size);
    window.paint_quad(quad(
        shadow,
        px(4.0),
        alpha(hex(0x000000), 60.0 / 255.0),
        px(0.0),
        transparent_black(),
        Default::default(),
    ));
    window.paint_quad(quad(
        knob,
        px(4.0),
        hex(0xffffff),
        px(1.0),
        alpha(hex(0x000000), 50.0 / 255.0),
        Default::default(),
    ));
}
