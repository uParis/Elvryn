//! Sélecteur de couleur libre : un carré de nuances, une bande de teintes, le code `#rrggbb`.

use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    BorderStyle, Bounds, ClickEvent, Context, InteractiveElement, IntoElement, MouseDownEvent,
    ParentElement, Pixels, StatefulInteractiveElement, Styled, Window, anchored, deferred, div,
    linear_color_stop, linear_gradient, point, px, quad, size, svg, transparent_black,
};

use super::icons::Icon;
use super::palette;
use super::theme::{RADIUS, alpha, hex};
use super::toolbar::popup_shadow;
use super::widgets::{appear, hue_strip, pad, tip};
use crate::app::{Drag, Elvryn, Target};
use crate::i18n::tr;
use crate::sound::{self, Sound};

const WIDTH: f32 = 184.0;
const SQUARE: f32 = 128.0;
const STRIP: f32 = 14.0;

impl Elvryn {
    pub fn picker_popup(
        &mut self,
        target: Target,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let c = self.colors();
        let t = tr();
        let [h, s, v] = self.picker.hsv;
        let hue = palette::rgb(&palette::hsv_to_hex([h, 1.0, 1.0]));
        let current = palette::rgb(&palette::hsv_to_hex([h, s, v]));
        let app = cx.entity();
        let frame = c.line;
        let hover = c.hover;

        let square = div()
            .relative()
            .w(px(WIDTH))
            .h(px(SQUARE))
            .rounded(RADIUS)
            .border_1()
            .border_color(frame)
            .overflow_hidden()
            // saturation de gauche à droite, luminosité de haut en bas
            .bg(linear_gradient(
                90.0,
                linear_color_stop(hex(0xffffff), 0.0),
                linear_color_stop(hue, 1.0),
            ))
            .child(div().absolute().inset_0().bg(linear_gradient(
                180.0,
                linear_color_stop(alpha(hex(0x000000), 0.0), 0.0),
                linear_color_stop(hex(0x000000), 1.0),
            )))
            .child(
                pad(app.clone(), Drag::Square(target), move |b, _, window| {
                    let at = point(
                        b.origin.x + b.size.width * s,
                        b.origin.y + b.size.height * (1.0 - v),
                    );
                    ring(window, at, 6.0, 2.0, hex(0xffffff));
                    ring(window, at, 7.5, 1.0, alpha(hex(0x000000), 140.0 / 255.0));
                })
                .absolute()
                .inset_0(),
            );

        let strip = div()
            .relative()
            .w(px(WIDTH))
            .h(px(STRIP))
            .child(
                hue_strip(f32::from(RADIUS))
                    .absolute()
                    .inset_0()
                    .rounded(RADIUS)
                    .border_1()
                    .border_color(frame),
            )
            .child(
                pad(app, Drag::Hue(target), move |b, _, window| {
                    let x = b.origin.x + b.size.width * h;
                    let mark = Bounds::new(
                        point(x - px(2.5), b.origin.y - px(2.0)),
                        size(px(5.0), b.size.height + px(4.0)),
                    );
                    window.paint_quad(quad(
                        mark,
                        px(2.0),
                        hue,
                        px(1.5),
                        hex(0xffffff),
                        BorderStyle::default(),
                    ));
                })
                .absolute()
                .inset_0(),
            );

        let code = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .w(px(28.0))
                    .h(px(22.0))
                    .rounded(RADIUS)
                    .bg(current)
                    .border_1()
                    .border_color(frame),
            )
            .child(
                div()
                    .id("code-couleur")
                    .w(px(96.0))
                    .tooltip(tip(t.color_code))
                    .child(Input::new(&self.picker.input).small()),
            );

        let add = (target == Target::Ink).then(|| {
            div()
                .id("ajouter-a-la-palette")
                .h(px(24.0))
                .w_full()
                .px(px(8.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .rounded(RADIUS)
                .bg(c.field)
                .hover(move |s| s.bg(hover))
                .child(
                    svg()
                        .path(Icon::Plus.path())
                        .size(px(14.0))
                        .text_color(c.text),
                )
                .child(t.add_to_palette)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    sound::play(Sound::Pop);
                    this.add_color();
                    cx.notify();
                }))
        });

        deferred(
            anchored().snap_to_window_with_margin(px(8.0)).child(appear(
                div()
                    .id("selecteur-de-couleur")
                    .occlude()
                    .p(px(10.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .bg(c.popup)
                    .border_1()
                    .border_color(c.popup_line)
                    .rounded(px(8.0))
                    .shadow(popup_shadow(&c))
                    .on_mouse_down_out(cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                        if this.drag.is_none() {
                            this.popup = None;
                            this.dismissed = Some(ev.position);
                            cx.notify();
                        }
                    }))
                    .child(square)
                    .child(strip)
                    .child(code)
                    .when_some(add, |d, add| d.child(add)),
                "apparition-selecteur",
                -4.0,
            )),
        )
        .with_priority(2)
    }
}

/// Un anneau : le repère du carré des nuances.
fn ring(
    window: &mut Window,
    at: gpui_kit::Point<Pixels>,
    r: f32,
    width: f32,
    color: gpui_kit::Hsla,
) {
    let b = Bounds::new(
        point(at.x - px(r), at.y - px(r)),
        size(px(2.0 * r), px(2.0 * r)),
    );
    window.paint_quad(quad(
        b,
        px(r),
        transparent_black(),
        px(width),
        color,
        BorderStyle::default(),
    ));
}
