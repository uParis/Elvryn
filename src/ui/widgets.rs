//! Petits éléments partagés : bouton à icône, pastille de couleur, séparateur, interrupteur,
//! choix exclusif, touche du clavier, et une zone que l'on fait glisser à la souris.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, App, Bounds, Canvas, DispatchPhase, Div, ElementId, Entity, Hitbox, HitboxBehavior,
    Hsla, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, SharedString, Stateful, Styled, Window, canvas, div,
    linear_color_stop, linear_gradient, px, svg,
};

use super::icons::Icon;
use super::theme::{Colors, RADIUS, hex};
use crate::app::{Drag, Elvryn};

/// Côté d'un bouton de la barre d'outils, et d'une pastille.
pub const BUTTON: f32 = 28.0;
pub const SWATCH: f32 = 16.0;

/// Une infobulle aux couleurs du thème.
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> gpui_kit::AnyView {
    let text: SharedString = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

/// Un bouton carré à icône. Il ne prend pas le clavier : Espace reste à la vue.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon: Icon,
    on: bool,
    enabled: bool,
    side: f32,
    c: &Colors,
) -> Stateful<Div> {
    let fg = if !enabled {
        c.disabled()
    } else if on {
        c.accent
    } else {
        c.text
    };
    let hover = c.hover;
    div()
        .id(id)
        .flex_none()
        .size(px(side))
        .rounded(RADIUS)
        .flex()
        .items_center()
        .justify_center()
        .when(on, |d| d.bg(c.on()))
        .when(enabled && !on, |d| d.hover(move |s| s.bg(hover)))
        .child(
            svg()
                .path(icon.path())
                .size(px((side * 0.57).round()))
                .text_color(fg),
        )
}

/// Le cadre d'une pastille : un contour discret, et un anneau quand elle est choisie.
fn swatch_frame(
    id: ElementId,
    inner: AnyElement,
    on: bool,
    height: f32,
    c: &Colors,
) -> Stateful<Div> {
    let (accent, weak) = (c.accent, c.weak);
    div()
        .id(id)
        .flex_none()
        .w(px(SWATCH + 4.0))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .group("pastille")
        .child(
            div()
                .size(px(SWATCH + 6.0))
                .flex_none()
                .rounded(px(6.0))
                .flex()
                .items_center()
                .justify_center()
                .border_2()
                .border_color(if on {
                    accent
                } else {
                    gpui_kit::transparent_black()
                })
                .when(!on, |d| {
                    d.group_hover("pastille", move |s| s.border_1().border_color(weak))
                })
                .child(inner),
        )
}

/// Une pastille de couleur ; entourée quand elle est choisie.
pub fn swatch(
    id: impl Into<ElementId>,
    color: Hsla,
    on: bool,
    height: f32,
    c: &Colors,
) -> Stateful<Div> {
    let inner = div()
        .size(px(SWATCH))
        .flex_none()
        .rounded(RADIUS)
        .bg(color)
        .border_1()
        .border_color(c.swatch_edge)
        .into_any_element();
    swatch_frame(id.into(), inner, on, height, c)
}

/// Le bouton du sélecteur : un dégradé de toutes les teintes, ou la couleur choisie quand `on`.
pub fn picker_swatch(
    id: impl Into<ElementId>,
    color: Hsla,
    on: bool,
    height: f32,
    c: &Colors,
) -> Stateful<Div> {
    let inner = div()
        .size(px(SWATCH))
        .flex_none()
        .rounded(RADIUS)
        .border_1()
        .border_color(c.swatch_edge)
        .when(on, |d| d.bg(color))
        .when(!on, |d| {
            d.p(px(2.0)).child(hue_strip().size_full().rounded(px(2.0)))
        })
        .into_any_element();
    swatch_frame(id.into(), inner, on, height, c)
}

/// Toutes les teintes, de gauche à droite : six dégradés bout à bout.
pub fn hue_strip() -> Div {
    let stops = [
        0xff0000, 0xffff00, 0x00ff00, 0x00ffff, 0x0000ff, 0xff00ff, 0xff0000,
    ];
    div()
        .flex()
        .overflow_hidden()
        .children(stops.windows(2).map(|w| {
            div().flex_1().h_full().bg(linear_gradient(
                90.0,
                linear_color_stop(hex(w[0]), 0.0),
                linear_color_stop(hex(w[1]), 1.0),
            ))
        }))
}

/// Un trait vertical entre deux groupes de boutons.
pub fn separator(c: &Colors) -> Div {
    div()
        .flex_none()
        .w(px(11.0))
        .h(px(BUTTON))
        .flex()
        .items_center()
        .justify_center()
        .child(div().w(px(1.0)).h(px(20.0)).bg(c.line))
}

/// Un interrupteur.
pub fn switch(id: impl Into<ElementId>, on: bool, c: &Colors) -> Stateful<Div> {
    let weak = c.weak;
    div()
        .id(id)
        .flex_none()
        .w(px(34.0))
        .h(px(18.0))
        .rounded(RADIUS)
        .bg(if on { c.accent } else { c.field })
        .hover(move |s| s.border_1().border_color(weak))
        .relative()
        .child(
            div()
                .absolute()
                .top(px(3.0))
                .when(on, |d| d.right(px(3.0)))
                .when(!on, |d| d.left(px(3.0)))
                .size(px(12.0))
                .rounded(px(3.0))
                .bg(hex(0xffffff)),
        )
}

/// Une option d'un choix exclusif.
pub fn choice(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on: bool,
    c: &Colors,
) -> Stateful<Div> {
    let hover = c.hover;
    let on_text = if c.dark { hex(0x000000) } else { hex(0xffffff) };
    div()
        .id(id)
        .flex_none()
        .px(px(8.0))
        .h(px(24.0))
        .flex()
        .items_center()
        .rounded(RADIUS)
        .when(on, |d| d.bg(c.accent).text_color(on_text))
        .when(!on, |d| d.hover(move |s| s.bg(hover)))
        .child(label.into())
}

/// Une touche du clavier, dessinée comme une petite capsule.
pub fn kbd(key: impl Into<SharedString>, c: &Colors) -> Div {
    div()
        .flex_none()
        .px(px(5.0))
        .rounded(RADIUS)
        .bg(c.field)
        .border_1()
        .border_color(c.line)
        .text_size(px(11.5))
        .child(key.into())
}

/// Une zone que l'on presse et fait glisser : curseur d'épaisseur, carré et bande du sélecteur.
/// `paint` la dessine ; la position de la souris, de 0 à 1 dans chaque sens, va à l'application.
pub fn pad(
    app: Entity<Elvryn>,
    kind: Drag,
    paint: impl FnOnce(Bounds<Pixels>, bool, &mut Window) + 'static,
) -> Canvas<Hitbox> {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox: Hitbox, window, cx| {
            let hovered = hitbox.is_hovered(window);
            paint(bounds, hovered, window);
            let at = move |p: gpui_kit::Point<Pixels>| {
                let u = f32::from(p.x - bounds.origin.x) / f32::from(bounds.size.width);
                let v = f32::from(p.y - bounds.origin.y) / f32::from(bounds.size.height);
                (
                    u.clamp(0.0, 1.0),
                    v.clamp(0.0, 1.0),
                    f32::from(bounds.size.width),
                )
            };
            let (a, hb) = (app.clone(), hitbox.clone());
            window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble
                    && ev.button == MouseButton::Left
                    && hb.is_hovered(window)
                {
                    a.update(cx, |app, cx| {
                        app.drag = Some(kind);
                        app.pad(kind, at(ev.position), window, cx);
                    });
                    cx.stop_propagation();
                }
            });
            let a = app.clone();
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let over = hitbox.is_hovered(window);
                a.update(cx, |app, cx| {
                    if app.drag == Some(kind) {
                        if ev.pressed_button == Some(MouseButton::Left) {
                            app.pad(kind, at(ev.position), window, cx);
                        } else {
                            app.pad_end(cx);
                        }
                    } else if over != hovered {
                        cx.notify();
                    }
                });
            });
            let a = app;
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    a.update(cx, |app, cx| {
                        if app.drag == Some(kind) {
                            app.pad_end(cx);
                        }
                    });
                }
            });
            let _ = cx;
        },
    )
}
