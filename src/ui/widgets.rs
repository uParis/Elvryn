//! Petits éléments partagés par la barre d'outils et les réglages : pastilles de couleur,
//! couleur libre, alignement sur les pixels.

use eframe::egui::{
    Color32, Mesh, Popup, PopupCloseBehavior, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2,
    vec2,
};

use super::palette;
use super::theme::{RADIUS, accent};

/// Côté d'une pastille de couleur.
pub const SWATCH: f32 = 18.0;

/// Cale un rectangle sur la grille des pixels physiques.
pub fn snap(ui: &Ui, r: Rect) -> Rect {
    let ppp = ui.ctx().pixels_per_point();
    let s = |v: f32| (v * ppp).round() / ppp;
    Rect::from_min_max(pos2(s(r.min.x), s(r.min.y)), pos2(s(r.max.x), s(r.max.y)))
}

fn swatch_frame(ui: &Ui, rect: Rect, on: bool, hovered: bool) {
    let v = ui.visuals();
    let p = ui.painter();
    // un contour assez marqué pour qu'une pastille claire se voie sur un fond clair
    let edge = if v.dark_mode {
        Color32::from_white_alpha(40)
    } else {
        Color32::from_black_alpha(45)
    };
    p.rect_stroke(rect, RADIUS, Stroke::new(1.0, edge), StrokeKind::Inside);
    if on {
        p.rect_stroke(
            rect.expand(3.0),
            RADIUS + 2,
            Stroke::new(2.0, accent(v.dark_mode)),
            StrokeKind::Inside,
        );
    } else if hovered {
        p.rect_stroke(
            rect.expand(3.0),
            RADIUS + 2,
            Stroke::new(1.0, v.weak_text_color()),
            StrokeKind::Inside,
        );
    }
}

/// Une pastille de couleur ; entourée quand elle est choisie.
pub fn swatch(ui: &mut Ui, color: Color32, on: bool, name: &str, height: f32) -> Response {
    let (cell, resp) = ui.allocate_exact_size(vec2(SWATCH + 4.0, height), Sense::CLICK);
    let resp = resp.on_hover_text(name);
    let rect = snap(
        ui,
        Rect::from_center_size(cell.center(), vec2(SWATCH, SWATCH)),
    );
    ui.painter().rect_filled(rect, RADIUS, color);
    swatch_frame(ui, rect, on, resp.hovered());
    resp
}

/// La couleur libre : un dégradé de teintes, ou la couleur choisie quand ce n'en est pas
/// une de la liste ; un clic ouvre le sélecteur.
pub fn custom_color(
    ui: &mut Ui,
    current: &str,
    on: bool,
    tip: &str,
    height: f32,
) -> Option<String> {
    let (cell, resp) = ui.allocate_exact_size(vec2(SWATCH + 4.0, height), Sense::CLICK);
    let resp = resp.on_hover_text(tip);
    let rect = snap(
        ui,
        Rect::from_center_size(cell.center(), vec2(SWATCH, SWATCH)),
    );
    if on {
        ui.painter()
            .rect_filled(rect, RADIUS, palette::rgb(current));
    } else {
        ui.painter().add(hue_strip(rect.shrink(2.0)));
    }
    swatch_frame(ui, rect, on, resp.hovered());
    let mut picked = None;
    Popup::from_toggle_button_response(&resp)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            if let Some(c) =
                super::picker::show(ui, resp.id.with("nuancier"), palette::rgb(current))
            {
                picked = Some(palette::hex(c));
            }
        });
    picked
}

/// Un dégradé horizontal de toutes les teintes.
fn hue_strip(rect: Rect) -> Mesh {
    let hues = [
        Color32::from_rgb(255, 0, 0),
        Color32::from_rgb(255, 255, 0),
        Color32::from_rgb(0, 255, 0),
        Color32::from_rgb(0, 255, 255),
        Color32::from_rgb(0, 0, 255),
        Color32::from_rgb(255, 0, 255),
        Color32::from_rgb(255, 0, 0),
    ];
    let mut mesh = Mesh::default();
    let n = hues.len() - 1;
    for (i, &c) in hues.iter().enumerate() {
        let x = rect.min.x + rect.width() * i as f32 / n as f32;
        mesh.colored_vertex(pos2(x, rect.min.y), c);
        mesh.colored_vertex(pos2(x, rect.max.y), c);
        if i > 0 {
            let b = (2 * i) as u32;
            mesh.add_triangle(b - 2, b - 1, b);
            mesh.add_triangle(b - 1, b, b + 1);
        }
    }
    mesh
}
