//! Petits éléments partagés par la barre d'outils et les réglages : pastilles de couleur,
//! couleur libre, alignement sur les pixels.

use eframe::egui::{
    Color32, Mesh, Popup, PopupCloseBehavior, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2,
    vec2,
};

use std::ops::RangeInclusive;

use eframe::egui;

use super::icons::{self, Icon};
use super::palette;
use super::theme::{RADIUS, accent};

/// Côté d'une pastille de couleur.
pub const SWATCH: f32 = 16.0;

/// Mélange opaque de deux couleurs : `t` = 0 donne `a`, 1 donne `b`.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Un curseur fin : un rail de 4 px rempli d'accent jusqu'à un petit carré blanc,
/// blanc dans les deux thèmes, comme dans la version web.
pub fn slider(ui: &mut Ui, value: &mut f64, range: RangeInclusive<f64>, height: f32) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(88.0, height), Sense::CLICK | Sense::DRAG);
    let (lo, hi) = (*range.start(), *range.end());
    let thumb = 12.0;
    let left = rect.left() + thumb / 2.0;
    let width = rect.width() - thumb;
    if let Some(p) = resp.interact_pointer_pos() {
        let t = ((p.x - left) / width).clamp(0.0, 1.0) as f64;
        let v = (lo + t * (hi - lo)).round();
        if v != *value {
            *value = v;
            resp.mark_changed();
        }
    }
    let t = ((*value - lo) / (hi - lo)).clamp(0.0, 1.0) as f32;
    let x = left + t * width;
    let y = rect.center().y;
    let v = ui.visuals();
    let rail = if v.dark_mode {
        Color32::from_rgb(0x3a, 0x3c, 0x41)
    } else {
        Color32::from_rgb(0xd4, 0xd6, 0xda)
    };
    let p = ui.painter();
    let track = Rect::from_min_max(pos2(left, y - 2.0), pos2(left + width, y + 2.0));
    p.rect_filled(snap(ui, track), 2.0, rail);
    p.rect_filled(
        snap(ui, Rect::from_min_max(track.min, pos2(x, track.max.y))),
        2.0,
        accent(v.dark_mode),
    );
    let grow = if resp.hovered() || resp.dragged() {
        1.0
    } else {
        0.0
    };
    let knob = snap(
        ui,
        Rect::from_center_size(pos2(x, y), vec2(thumb + grow, thumb + grow)),
    );
    p.rect_filled(
        knob.translate(vec2(0.0, 1.0)),
        3.0,
        Color32::from_black_alpha(60),
    );
    p.rect_filled(knob, 3.0, Color32::WHITE);
    p.rect_stroke(
        knob,
        3.0,
        Stroke::new(1.0, Color32::from_black_alpha(50)),
        StrokeKind::Inside,
    );
    resp
}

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

/// Ce que le sélecteur de couleur a rendu.
#[derive(Default)]
pub struct Picked {
    pub color: Option<String>,
    /// « Ajouter à la palette » a été cliqué.
    pub add: bool,
}

/// Le bouton du sélecteur : un dégradé de teintes, ou la couleur choisie quand `on` ;
/// un clic ouvre le sélecteur. Avec `add`, le sélecteur propose d'ajouter la couleur
/// à la palette.
pub fn custom_color(
    ui: &mut Ui,
    id: &str,
    current: &str,
    on: bool,
    tip: &str,
    height: f32,
    add: Option<&str>,
) -> Picked {
    // un identifiant fixe : une pastille ajoutée avant ne referme pas le sélecteur ouvert
    let (cell, _) = ui.allocate_exact_size(vec2(SWATCH + 4.0, height), Sense::hover());
    let resp = ui.interact(cell, egui::Id::unique(id), Sense::CLICK);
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
    let mut picked = Picked::default();
    Popup::from_toggle_button_response(&resp)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            if let Some(c) =
                super::picker::show(ui, resp.id.with("nuancier"), palette::rgb(current))
            {
                picked.color = Some(palette::hex(c));
            }
            if let Some(label) = add {
                ui.add_space(2.0);
                let mut shapes = Vec::new();
                let b = ui.add_sized(
                    [ui.available_width(), 24.0],
                    egui::Button::new(format!("     {label}")),
                );
                let at =
                    Rect::from_min_size(b.rect.left_center() + vec2(8.0, -7.0), vec2(14.0, 14.0));
                icons::paint(
                    &mut shapes,
                    Icon::Plus,
                    snap(ui, at),
                    ui.visuals().text_color(),
                );
                ui.painter().extend(shapes);
                picked.add = b.clicked();
            }
        });
    picked
}

/// Un bouton carré à icône ; il ne prend pas le focus du clavier, pour qu'Espace reste
/// à la vue.
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    tip: &str,
    on: bool,
    enabled: bool,
    size: f32,
) -> Response {
    let sense = if enabled {
        Sense::CLICK
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), sense);
    let resp = resp.on_hover_text(tip);
    if ui.is_rect_visible(rect) {
        let v = ui.visuals();
        let accent = accent(v.dark_mode);
        let bg = if on {
            accent.gamma_multiply(0.2)
        } else if enabled && resp.hovered() {
            v.widgets.hovered.weak_bg_fill
        } else {
            Color32::TRANSPARENT
        };
        // une couleur grise opaque : une couleur transparente ferait ressortir chaque
        // recouvrement du tracé de l'icône
        let fg = if !enabled {
            mix(v.panel_fill, v.text_color(), 0.32)
        } else if on {
            accent
        } else {
            v.text_color()
        };
        let painter = ui.painter();
        painter.rect_filled(rect, RADIUS, bg);
        let icon_rect = snap(
            ui,
            Rect::from_center_size(rect.center(), vec2(size * 0.57, size * 0.57)),
        );
        let mut shapes = Vec::new();
        icons::paint(&mut shapes, icon, icon_rect, fg);
        painter.extend(shapes);
    }
    resp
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
