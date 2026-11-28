//! Fenêtres de dialogue : modifications non enregistrées, erreurs. Entrée valide, Échap annule.

use std::time::Duration;

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, ClickEvent, Context, FontWeight, InteractiveElement,
    IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    ease_out_quint, px,
};

use super::theme::{Colors, alpha, hex};
use super::toolbar::popup_shadow;
use crate::app::Elvryn;
use crate::i18n::tr;
use crate::sound::{self, Sound};

fn button(
    id: &'static str,
    label: &str,
    primary: bool,
    c: &Colors,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let hover = c.hover;
    let accent = c.accent;
    div()
        .id(id)
        .h(px(30.0))
        .px(px(14.0))
        .flex()
        .items_center()
        .rounded(px(6.0))
        .when(primary, |d| {
            d.bg(accent)
                .text_color(hex(0xffffff))
                .hover(move |s| s.opacity(0.9))
        })
        .when(!primary, |d| d.bg(c.field).hover(move |s| s.bg(hover)))
        .child(SharedString::from(label.to_string()))
}

impl Elvryn {
    /// La fenêtre de dialogue ouverte, sur un voile qui bloque le reste.
    pub fn dialog(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let t = tr();
        let card = if self.pending.is_some() {
            let name = self.file.name();
            div()
                .w(px(380.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(FontWeight::BOLD)
                        .child(t.save_changes),
                )
                .child(div().mt(px(6.0)).child(t.fill(t.unsaved_body, &[&name])))
                .child(
                    div()
                        .mt(px(18.0))
                        .flex()
                        .justify_end()
                        .gap(px(6.0))
                        .child(button("annuler", t.cancel, false, &c).on_click(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                sound::play(Sound::Tick);
                                this.pending = None;
                                cx.notify();
                            },
                        )))
                        .child(
                            button("ne-pas-enregistrer", t.dont_save, false, &c).on_click(
                                cx.listener(|this, _: &ClickEvent, window, cx| {
                                    sound::play(Sound::Tick);
                                    if let Some(action) = this.pending.take() {
                                        this.perform(action, window, cx);
                                    }
                                }),
                            ),
                        )
                        .child(button("enregistrer", t.save_button, true, &c).on_click(
                            cx.listener(|this, _: &ClickEvent, window, cx| {
                                if let Some(action) = this.pending.take() {
                                    this.save(Some(action), window, cx);
                                }
                            }),
                        )),
                )
        } else {
            let text = self.error.clone()?;
            div()
                .w(px(340.0))
                .child(text)
                .child(div().mt(px(18.0)).flex().justify_end().child(
                    button("ok", t.ok, true, &c).on_click(cx.listener(
                        |this, _: &ClickEvent, _, cx| {
                            sound::play(Sound::Tick);
                            this.error = None;
                            cx.notify();
                        },
                    )),
                ))
        };
        Some(
            div()
                .id("voile")
                .occlude()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(alpha(hex(0x000000), if c.dark { 0.45 } else { 0.25 }))
                // un clic à côté annule
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.pending = None;
                    this.error = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .id("dialogue")
                        .p(px(16.0))
                        .bg(c.popup)
                        .border_1()
                        .border_color(c.popup_line)
                        .rounded(px(10.0))
                        .shadow(popup_shadow(&c))
                        // un clic dans la fenêtre ne l'annule pas
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(card)
                        // la fenêtre monte un peu en apparaissant
                        .with_animation(
                            "dialogue-apparition",
                            Animation::new(Duration::from_millis(260))
                                .with_easing(ease_out_quint()),
                            |d, t| d.mt(px(16.0 * (1.0 - t))),
                        ),
                )
                // le voile et la fenêtre paraissent en fondu
                .with_animation(
                    "voile-apparition",
                    Animation::new(Duration::from_millis(160)).with_easing(ease_out_quint()),
                    |d, t| d.opacity(t),
                )
                .into_any_element(),
        )
    }
}
