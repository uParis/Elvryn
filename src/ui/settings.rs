//! Le panneau des réglages : palettes, langue, thème, lissage, fond, raccourcis.

use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, ClickEvent, Context, FontWeight, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, anchored, deferred,
    div, px, svg,
};

use super::icons::Icon;
use super::palette::{self, BACKGROUNDS};
use super::theme::{Colors, RADIUS};
use super::toolbar::popup_shadow;
use super::widgets::{choice, icon_button, kbd, picker_swatch, swatch, switch, tip};
use crate::app::{Elvryn, Popup, Target};
use crate::i18n::{Lang, tr};
use crate::prefs::{Palette, ThemeChoice};

/// Le nom affiché d'une palette ; la classique est nommée dans la langue choisie.
pub fn palette_name(p: &Palette) -> String {
    if p.name.is_empty() {
        tr().default_palette.into()
    } else {
        p.name.clone()
    }
}

/// Un intitulé à gauche, son réglage à droite.
fn row(label: &str, right: impl IntoElement) -> impl IntoElement {
    div()
        .min_h(px(28.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(div().flex_none().child(label.to_string()))
        .child(div().flex().items_center().gap(px(2.0)).child(right))
}

impl Elvryn {
    pub fn settings_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let c = self.colors();
        let t = tr();
        let many = self.prefs.palettes.len() > 1;
        let renaming = self.rename.is_some();

        // la palette : la liste, et de quoi en créer, renommer, supprimer
        let palettes = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .child(self.palette_select(&c, cx))
            .child(div().w(px(4.0)))
            .child(
                icon_button("nouvelle-palette", Icon::Plus, false, true, 24.0, &c)
                    .tooltip(tip(t.new_palette))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        let t = tr();
                        let n = (this.prefs.palettes.len() + 1).to_string();
                        this.prefs.new_palette(t.fill(t.palette_numbered, &[&n]));
                        this.prefs.save();
                        // on propose tout de suite de la nommer
                        this.start_rename(window, cx);
                    })),
            )
            .child(
                icon_button("renommer-palette", Icon::Pencil, renaming, true, 24.0, &c)
                    .tooltip(tip(t.rename_palette))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        if this.rename.is_some() {
                            this.end_rename(false, window, cx);
                        } else {
                            this.start_rename(window, cx);
                        }
                    })),
            )
            .child(
                icon_button("supprimer-palette", Icon::Trash, false, many, 24.0, &c)
                    .tooltip(tip(t.delete_palette))
                    .when(many, |d| {
                        d.on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.prefs.delete_palette();
                            this.prefs.save();
                            this.end_rename(false, window, cx);
                            cx.notify();
                        }))
                    }),
            );

        let lang = div()
            .flex()
            .gap(px(2.0))
            .children(Lang::ALL.into_iter().map(|lang| {
                choice(
                    ("langue", lang as usize),
                    lang.native(),
                    self.prefs.lang == lang,
                    &c,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.prefs.lang = lang;
                    crate::i18n::set(lang);
                    this.prefs.save();
                    cx.notify();
                }))
            }));

        let themes = [
            (ThemeChoice::System, t.theme_system),
            (ThemeChoice::Light, t.theme_light),
            (ThemeChoice::Dark, t.theme_dark),
        ];
        let theme = div()
            .flex()
            .gap(px(2.0))
            .children(themes.into_iter().map(|(th, label)| {
                choice(("theme", th as usize), label, self.prefs.theme == th, &c).on_click(
                    cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.prefs.theme = th;
                        this.prefs.save();
                        this.apply_theme(window, cx);
                    }),
                )
            }));

        let smooth = switch("lissage", self.prefs.smooth, &c).on_click(cx.listener(
            |this, _: &ClickEvent, _, cx| {
                this.prefs.smooth = !this.prefs.smooth;
                this.ed.smooth = this.prefs.smooth;
                this.prefs.save();
                cx.notify();
            },
        ));

        let preset = BACKGROUNDS
            .iter()
            .any(|h| self.prefs.bg.eq_ignore_ascii_case(h));
        let mut bgs: Vec<AnyElement> = BACKGROUNDS
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let on = self.prefs.bg.eq_ignore_ascii_case(h);
                swatch(("fond", i), palette::rgb(h), on, 24.0, &c)
                    .tooltip(tip(t.backgrounds[i]))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.prefs.bg = (*h).into();
                        this.fit_ink();
                        this.prefs.save();
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        let open = self.popup == Some(Popup::Picker(Target::Background));
        bgs.push(
            div()
                .relative()
                .child(
                    picker_swatch(
                        "fond-libre",
                        palette::rgb(&self.prefs.bg),
                        !preset,
                        24.0,
                        &c,
                    )
                    .when(!open, |d| d.tooltip(tip(t.other_background)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                            if this.dismissed.take() != Some(ev.position) {
                                this.toggle_picker(Target::Background, window, cx);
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
                            .top(px(28.0))
                            .right_0()
                            .child(self.picker_popup(Target::Background, window, cx)),
                    )
                })
                .into_any_element(),
        );

        let ctrl = |k: &str| format!("Ctrl + {k}");
        let keys: [(String, &str); 18] = [
            ("B".into(), t.brush),
            ("R".into(), t.rect),
            ("C".into(), t.ellipse),
            ("L".into(), t.line),
            ("E".into(), t.eraser),
            ("S".into(), t.select),
            (t.key_space.into(), t.hand),
            (t.key_wheel.into(), t.zoom),
            (t.key_shift.into(), t.perfect_shape),
            (t.key_delete.into(), t.delete),
            (ctrl("A"), t.select_all),
            (t.key_escape.into(), t.deselect),
            (ctrl("Z"), t.undo),
            (ctrl("Y"), t.redo),
            ("G".into(), t.grid),
            ("0".into(), t.center),
            ("F".into(), t.fullscreen),
            (ctrl("S"), t.save),
        ];
        let shortcuts = div()
            .grid()
            .grid_cols(2)
            .gap_x(px(12.0))
            .gap_y(px(6.0))
            .children(keys.into_iter().map(|(k, what)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(kbd(k, &c))
                    .child(div().text_size(px(11.5)).child(what))
            }));

        div()
            .id("reglages")
            .occlude()
            .absolute()
            .top(px(8.0))
            .right(px(8.0))
            .w(px(338.0))
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .bg(c.popup)
            .border_1()
            .border_color(c.popup_line)
            .rounded(RADIUS)
            .shadow(popup_shadow(&c))
            .child(
                div()
                    .text_size(px(15.0))
                    .font_weight(FontWeight::BOLD)
                    .pb(px(4.0))
                    .child(t.settings),
            )
            .child(row(t.palette, palettes))
            .when_some(self.rename.as_ref().map(|(i, _)| i.clone()), |d, input| {
                d.child(Input::new(&input).small())
            })
            .when(self.prefs.active().colors.is_empty(), |d| {
                d.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(c.weak)
                        .child(t.empty_palette),
                )
            })
            .child(row(t.language, lang))
            .child(row(t.theme, theme))
            .child(row(t.smooth, smooth))
            .child(row(t.background, div().flex().gap(px(2.0)).children(bgs)))
            .child(div().my(px(4.0)).h(px(1.0)).bg(c.line))
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(c.weak)
                    .child(t.shortcuts),
            )
            .child(shortcuts)
    }

    /// La liste déroulante des palettes.
    fn palette_select(&mut self, c: &Colors, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.popup == Some(Popup::Palettes);
        let hover = c.hover;
        let field = c.field;
        let list = open.then(|| {
            let items = self.prefs.palettes.iter().enumerate().map(|(i, p)| {
                let on = i == self.prefs.palette;
                let accent = c.on();
                div()
                    .id(("palette", i))
                    .h(px(24.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .rounded(RADIUS)
                    .whitespace_nowrap()
                    .when(on, |d| d.bg(accent))
                    .when(!on, |d| d.hover(move |s| s.bg(hover)))
                    .child(palette_name(p))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.prefs.palette = i;
                        this.prefs.save();
                        this.popup = None;
                        this.end_rename(false, window, cx);
                        cx.notify();
                    }))
            });
            deferred(
                anchored().snap_to_window_with_margin(px(8.0)).child(
                    div()
                        .id("liste-des-palettes")
                        .occlude()
                        .mt(px(2.0))
                        .min_w(px(130.0))
                        .p(px(4.0))
                        .bg(c.popup)
                        .border_1()
                        .border_color(c.popup_line)
                        .rounded(RADIUS)
                        .shadow(popup_shadow(c))
                        .on_mouse_down_out(cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            this.popup = None;
                            this.dismissed = Some(ev.position);
                            cx.notify();
                        }))
                        .children(items),
                ),
            )
            .with_priority(2)
        });
        div()
            .relative()
            .child(
                div()
                    .id("choix-de-palette")
                    .w(px(130.0))
                    .h(px(24.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(4.0))
                    .rounded(RADIUS)
                    .bg(field)
                    .hover(move |s| s.bg(hover))
                    .child(
                        div()
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child(palette_name(self.prefs.active())),
                    )
                    .child(
                        svg()
                            .path(Icon::ChevronDown.path())
                            .size(px(14.0))
                            .flex_none()
                            .text_color(c.weak),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            if this.dismissed.take() != Some(ev.position) {
                                this.popup = match this.popup {
                                    Some(Popup::Palettes) => None,
                                    _ => Some(Popup::Palettes),
                                };
                            }
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    ),
            )
            .when_some(list, |d, list| {
                d.child(div().absolute().top(px(24.0)).left_0().child(list))
            })
    }
}
