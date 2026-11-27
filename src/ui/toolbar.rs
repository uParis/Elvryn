//! Barre d'outils : fichier, historique, outils, couleurs, épaisseur, vue.
//!
//! Elle ne change rien elle-même : elle rend la liste de ce qui a été demandé.

use eframe::egui::{
    self, Color32, Mesh, Popup, PopupCloseBehavior, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    pos2, vec2,
};

use super::icons::{self, Icon};
use super::palette::{self, COLORS};
use super::theme::{RADIUS, accent};
use crate::tools::Tool;

pub enum Action {
    New,
    Open,
    Save,
    Png,
    Undo,
    Redo,
    Tool(Tool),
    Color(String),
    Size(f64),
    Grid,
    Center,
    Full,
    Settings,
}

/// Ce que la barre affiche.
pub struct State<'a> {
    pub tool: Tool,
    pub color: &'a str,
    pub size: f64,
    pub can_undo: bool,
    pub can_redo: bool,
    pub can_export: bool,
    pub grid: bool,
    pub settings: bool,
}

const BUTTON: f32 = 30.0;
const ICON: f32 = 18.0;
const SWATCH: f32 = 18.0;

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

pub fn show(ui: &mut Ui, st: &State) -> Vec<Action> {
    let mut out = Vec::new();
    ui.spacing_mut().item_spacing = vec2(2.0, 4.0);
    ui.horizontal_wrapped(|ui| {
        btn(
            ui,
            &mut out,
            Icon::New,
            "Nouveau (Ctrl + N)",
            false,
            true,
            Action::New,
        );
        btn(
            ui,
            &mut out,
            Icon::Open,
            "Ouvrir (Ctrl + O)",
            false,
            true,
            Action::Open,
        );
        btn(
            ui,
            &mut out,
            Icon::Save,
            "Enregistrer (Ctrl + S)",
            false,
            true,
            Action::Save,
        );
        btn(
            ui,
            &mut out,
            Icon::Png,
            "Exporter en image (Ctrl + Maj + E)",
            false,
            st.can_export,
            Action::Png,
        );
        separator(ui);
        btn(
            ui,
            &mut out,
            Icon::Undo,
            "Annuler (Ctrl + Z)",
            false,
            st.can_undo,
            Action::Undo,
        );
        btn(
            ui,
            &mut out,
            Icon::Redo,
            "Rétablir (Ctrl + Y)",
            false,
            st.can_redo,
            Action::Redo,
        );
        separator(ui);
        for tool in Tool::ALL {
            let tip = format!("{} ({})", tool.name(), tool.key());
            btn(
                ui,
                &mut out,
                icon_for(tool),
                &tip,
                st.tool == tool,
                true,
                Action::Tool(tool),
            );
        }
        separator(ui);

        // couleurs
        ui.add_space(4.0);
        let mut preset = false;
        for (hex, name) in COLORS {
            let on = st.color.eq_ignore_ascii_case(hex);
            preset |= on;
            if swatch(ui, palette::rgb(hex), on, name).clicked() {
                out.push(Action::Color(hex.into()));
            }
        }
        if let Some(c) = custom_color(ui, st.color, !preset) {
            out.push(Action::Color(c));
        }
        ui.add_space(10.0);

        // épaisseur
        let mut size = st.size;
        let slider = ui
            .add_sized(
                [90.0, BUTTON],
                egui::Slider::new(&mut size, 1.0..=48.0)
                    .step_by(1.0)
                    .trailing_fill(true)
                    .show_value(false),
            )
            .on_hover_text("Épaisseur");
        if slider.changed() {
            out.push(Action::Size(size));
        }
        ui.add_sized([26.0, BUTTON], egui::Label::new(format!("{}", size as i64)));

        // à droite : la vue et les réglages
        let right = 4.0 * BUTTON + 3.0 * ui.spacing().item_spacing.x;
        let room = ui.available_size_before_wrap().x;
        if room > right + 12.0 {
            ui.add_space(room - right);
        } else {
            separator(ui);
        }
        btn(
            ui,
            &mut out,
            Icon::Grid,
            "Grille (G)",
            st.grid,
            true,
            Action::Grid,
        );
        btn(
            ui,
            &mut out,
            Icon::Center,
            "Recentrer (0)",
            false,
            true,
            Action::Center,
        );
        btn(
            ui,
            &mut out,
            Icon::Full,
            "Plein écran (F)",
            false,
            true,
            Action::Full,
        );
        btn(
            ui,
            &mut out,
            Icon::Gear,
            "Réglages",
            st.settings,
            true,
            Action::Settings,
        );
    });
    out
}

fn btn(
    ui: &mut Ui,
    out: &mut Vec<Action>,
    icon: Icon,
    tip: &str,
    on: bool,
    enabled: bool,
    action: Action,
) {
    if icon_button(ui, icon, tip, on, enabled).clicked() {
        out.push(action);
    }
}

fn snap(ui: &Ui, r: Rect) -> Rect {
    let ppp = ui.ctx().pixels_per_point();
    let s = |v: f32| (v * ppp).round() / ppp;
    Rect::from_min_max(pos2(s(r.min.x), s(r.min.y)), pos2(s(r.max.x), s(r.max.y)))
}

/// Un bouton carré à icône ; il ne prend pas le focus du clavier, pour qu'Espace reste
/// à la vue.
fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, on: bool, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::CLICK
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(BUTTON, BUTTON), sense);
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
        let fg = if !enabled {
            v.weak_text_color().gamma_multiply(0.6)
        } else if on {
            accent
        } else {
            v.text_color()
        };
        let painter = ui.painter();
        painter.rect_filled(rect, RADIUS, bg);
        let icon_rect = snap(ui, Rect::from_center_size(rect.center(), vec2(ICON, ICON)));
        let mut shapes = Vec::new();
        icons::paint(&mut shapes, icon, icon_rect, fg);
        painter.extend(shapes);
    }
    resp
}

fn separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(11.0, BUTTON), Sense::hover());
    let x = snap(ui, rect).center().x;
    let color = ui.visuals().widgets.noninteractive.bg_stroke.color;
    ui.painter().vline(
        x,
        rect.center().y - 10.0..=rect.center().y + 10.0,
        Stroke::new(1.0, color),
    );
}

fn swatch_frame(ui: &Ui, rect: Rect, on: bool, hovered: bool) {
    let v = ui.visuals();
    let p = ui.painter();
    p.rect_stroke(
        rect,
        RADIUS,
        Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color),
        StrokeKind::Inside,
    );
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

fn swatch(ui: &mut Ui, color: Color32, on: bool, name: &str) -> Response {
    let (cell, resp) = ui.allocate_exact_size(vec2(SWATCH + 4.0, BUTTON), Sense::CLICK);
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
fn custom_color(ui: &mut Ui, current: &str, on: bool) -> Option<String> {
    let (cell, resp) = ui.allocate_exact_size(vec2(SWATCH + 4.0, BUTTON), Sense::CLICK);
    let resp = resp.on_hover_text("Autre couleur");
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
