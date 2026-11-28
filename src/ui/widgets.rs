//! Petits éléments partagés : bouton à icône, pastille de couleur, séparateur, interrupteur,
//! choix segmenté, touche du clavier, apparition animée, et une zone que l'on fait glisser à la
//! souris.

use std::time::Duration;

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Animation, AnimationElement, AnimationExt, AnyElement, App, Bounds, BoxShadow, Canvas,
    DispatchPhase, Div, ElementId, Entity, FontWeight, Hitbox, HitboxBehavior, Hsla,
    InteractiveElement, Interpolate, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Rgba, SharedString, SpringAnimation, SpringConfig,
    Stateful, Styled, Window, canvas, div, ease_out_quint, linear_color_stop, linear_gradient,
    point, px, svg,
};

use super::icons::Icon;
use super::theme::{Colors, RADIUS, alpha, hex};
use crate::app::{Drag, Elvryn};

/// Côté d'un bouton de la barre d'outils ; les pastilles et le curseur suivent.
pub const BUTTON: f32 = 32.0;

/// L'anneau d'une pastille choisie, collé à la couleur. Toutes les mesures sont des pixels
/// entiers : un demi-pixel décentrerait l'anneau.
const RING: f32 = 2.0;

/// Un ressort vif, à peine rebondissant, comme les commandes d'Apple.
pub const SPRING: SpringConfig = SpringConfig::new(520.0, 34.0, 1.0);

/// Une infobulle aux couleurs du thème.
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> gpui_kit::AnyView {
    let text: SharedString = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

/// Une fenêtre flottante apparaît en fondu, en glissant de quelques pixels depuis `from`.
pub fn appear<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    from: f32,
) -> AnimationElement<E> {
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()),
        move |el, t| el.opacity(t).mt(px(from * (1.0 - t))),
    )
}

/// Une ombre légère sous un élément en relief : l'option choisie, le bouton d'un interrupteur.
fn lift(strength: f32) -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: alpha(hex(0x000000), 0.12 * strength),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(3.0),
            spread_radius: px(0.0),
            inset: false,
        },
        BoxShadow {
            color: alpha(hex(0x000000), 0.06 * strength),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(1.0),
            spread_radius: px(0.0),
            inset: false,
        },
    ]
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
        .rounded(px(if side >= BUTTON { 6.0 } else { 4.0 }))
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

/// Côté d'une pastille et rayon de ses coins : plus grande dans la barre d'outils.
fn swatch_side(height: f32) -> (f32, f32) {
    if height >= BUTTON {
        (20.0, 5.0)
    } else {
        (18.0, 5.0)
    }
}

/// Le cadre d'une pastille : un anneau collé tout autour quand elle est choisie, le même en
/// plus discret au survol. Pastille, anneau et case ont des côtés pairs : tout reste centré.
fn swatch_frame(
    id: ElementId,
    inner: AnyElement,
    on: bool,
    fill: Hsla,
    height: f32,
    c: &Colors,
) -> Stateful<Div> {
    let (side, radius) = swatch_side(height);
    let (accent, hint) = (c.accent, alpha(c.weak, 0.55));
    div()
        .id(id)
        .flex_none()
        .w(px(side + 2.0 * RING + 2.0))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .group("pastille")
        .child(
            div()
                .size(px(side + 2.0 * RING))
                .flex_none()
                .rounded(px(radius + RING))
                // sous la pastille, sa propre couleur : aucun jour sombre dans les coins
                .when(on, |d| d.bg(fill))
                .border_2()
                .border_color(if on {
                    accent
                } else {
                    gpui_kit::transparent_black()
                })
                .when(!on, |d| {
                    d.group_hover("pastille", move |s| s.border_color(hint))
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
    let (side, radius) = swatch_side(height);
    let inner = div()
        .size(px(side))
        .flex_none()
        .rounded(px(radius))
        .bg(color)
        // choisie, l'anneau la borde : pas de liseré entre les deux
        .when(!on, |d| d.border_1().border_color(c.swatch_edge))
        .into_any_element();
    swatch_frame(id.into(), inner, on, color, height, c)
}

/// Le bouton du sélecteur : un dégradé de toutes les teintes, ou la couleur choisie quand `on`.
pub fn picker_swatch(
    id: impl Into<ElementId>,
    color: Hsla,
    on: bool,
    height: f32,
    c: &Colors,
) -> Stateful<Div> {
    let (side, radius) = swatch_side(height);
    let inner = div()
        .size(px(side))
        .flex_none()
        .rounded(px(radius))
        .when(!on, |d| d.border_1().border_color(c.swatch_edge))
        .when(on, |d| d.bg(color))
        .when(!on, |d| d.child(hue_strip(radius - 1.0).size_full()))
        .into_any_element();
    swatch_frame(id.into(), inner, on, color, height, c)
}

/// Toutes les teintes, de gauche à droite : six dégradés bout à bout, le premier et le dernier
/// arrondis de `radius` (GPUI ne rogne pas les enfants aux coins arrondis du parent).
pub fn hue_strip(radius: f32) -> Div {
    let stops = [
        0xff0000, 0xffff00, 0x00ff00, 0x00ffff, 0x0000ff, 0xff00ff, 0xff0000,
    ];
    let last = stops.len() - 2;
    div()
        .flex()
        .children(stops.windows(2).enumerate().map(|(i, w)| {
            div()
                .flex_1()
                .h_full()
                .when(i == 0, |d| d.rounded_l(px(radius)))
                .when(i == last, |d| d.rounded_r(px(radius)))
                .bg(linear_gradient(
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
        .w(px(13.0))
        .h(px(BUTTON))
        .flex()
        .items_center()
        .justify_center()
        .child(div().w(px(1.0)).h(px((BUTTON * 0.66).round())).bg(c.line))
}

/// Un interrupteur à la manière d'Apple : une gélule verte quand il est allumé, grise sinon, et
/// un bouton rond qui glisse d'un bout à l'autre sur un ressort.
pub fn switch(id: impl Into<ElementId>, on: bool, c: &Colors) -> Stateful<Div> {
    const W: f32 = 40.0;
    const H: f32 = 24.0;
    const INSET: f32 = 2.0;
    const KNOB: f32 = H - 2.0 * INSET;
    let (off, on_color) = (Rgba::from(c.switch_off), Rgba::from(c.switch_on));
    let track = div().size_full().rounded_full().relative().with_spring(
        "glisse",
        SpringAnimation::new(SPRING).to(on),
        move |d, phase| {
            let t = phase.0;
            let bg: Hsla = Rgba::interpolate(off, on_color, t.clamp(0.0, 1.0)).into();
            d.bg(bg).child(
                div()
                    .absolute()
                    .top(px(INSET))
                    .left(px(INSET + t * (W - KNOB - 2.0 * INSET)))
                    .size(px(KNOB))
                    .rounded_full()
                    .bg(hex(0xffffff))
                    .shadow(lift(2.0)),
            )
        },
    );
    div().id(id).flex_none().w(px(W)).h(px(H)).child(track)
}

/// Hauteur d'une option du choix segmenté, et marge du rail autour.
const SEGMENT_H: f32 = 24.0;
const SEGMENT_PAD: f32 = 2.0;

/// Une option d'un choix segmenté, de largeur fixe : le repère glisse d'une option à l'autre.
pub fn segment(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on: bool,
    width: f32,
    c: &Colors,
) -> Stateful<Div> {
    let text = c.text;
    div()
        .id(id)
        .flex_none()
        .w(px(width))
        .h(px(SEGMENT_H))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.5))
        .when(on, |d| d.text_color(text).font_weight(FontWeight::MEDIUM))
        .when(!on, |d| {
            d.text_color(c.weak).hover(move |s| s.text_color(text))
        })
        .child(label.into())
}

/// Un choix exclusif à la manière d'Apple : un rail gris, et l'option choisie en relief, qui
/// glisse sur un ressort quand on en change.
pub fn segmented(
    id: impl Into<ElementId>,
    segments: Vec<Stateful<Div>>,
    selected: usize,
    width: f32,
    c: &Colors,
) -> Stateful<Div> {
    let marker = div()
        .absolute()
        .top(px(SEGMENT_PAD))
        .w(px(width))
        .h(px(SEGMENT_H))
        .rounded(px(6.0))
        .bg(c.segment_on)
        .shadow(lift(if c.dark { 2.5 } else { 1.0 }))
        .with_spring(
            "repere",
            SpringAnimation::new(SPRING).to(px(SEGMENT_PAD + selected as f32 * width)),
            |d, x| d.left(x),
        );
    div()
        .id(id)
        .flex_none()
        .relative()
        .flex()
        .p(px(SEGMENT_PAD))
        .rounded(px(8.0))
        .bg(c.segment)
        .child(marker)
        .children(segments)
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
