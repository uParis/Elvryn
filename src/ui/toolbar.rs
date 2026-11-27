//! Barre d'outils : fichier, historique, outils, couleurs, épaisseur, vue.
//!
//! Elle ne change rien elle-même : elle rend la liste de ce qui a été demandé.

use eframe::egui::{self, Color32, Rect, Response, Sense, Stroke, Ui, vec2};

use super::icons::{self, Icon};
use super::palette::{self, COLORS};
use super::theme::{RADIUS, accent};
use super::widgets::{custom_color, mix, slider, snap, swatch};
use crate::i18n::tr;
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

const BUTTON: f32 = 28.0;
const ICON: f32 = 16.0;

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
    let t = tr();
    let mut out = Vec::new();
    let ctrl = |k: &str| format!("Ctrl + {k}");
    ui.spacing_mut().item_spacing = vec2(2.0, 4.0);
    ui.horizontal_wrapped(|ui| {
        let file = [
            (Icon::New, t.tip(t.new, &ctrl("N")), true, Action::New),
            (Icon::Open, t.tip(t.open, &ctrl("O")), true, Action::Open),
            (Icon::Save, t.tip(t.save, &ctrl("S")), true, Action::Save),
            (
                Icon::Png,
                t.tip(t.export, &ctrl(&format!("{} + E", t.key_shift))),
                st.can_export,
                Action::Png,
            ),
        ];
        for (icon, tip, enabled, action) in file {
            btn(ui, &mut out, icon, &tip, false, enabled, action);
        }
        separator(ui);
        btn(
            ui,
            &mut out,
            Icon::Undo,
            &t.tip(t.undo, &ctrl("Z")),
            false,
            st.can_undo,
            Action::Undo,
        );
        btn(
            ui,
            &mut out,
            Icon::Redo,
            &t.tip(t.redo, &ctrl("Y")),
            false,
            st.can_redo,
            Action::Redo,
        );
        separator(ui);
        for tool in Tool::ALL {
            let tip = t.tip(tool.name(), &tool.key().to_string());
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
        for (i, hex) in COLORS.iter().enumerate() {
            let on = st.color.eq_ignore_ascii_case(hex);
            preset |= on;
            if swatch(ui, palette::rgb(hex), on, t.colors[i], BUTTON).clicked() {
                out.push(Action::Color((*hex).into()));
            }
        }
        if let Some(c) = custom_color(ui, st.color, !preset, t.pick_color, BUTTON) {
            out.push(Action::Color(c));
        }
        ui.add_space(10.0);

        // épaisseur
        let mut size = st.size;
        if slider(ui, &mut size, 1.0..=48.0, BUTTON)
            .on_hover_text(t.size)
            .changed()
        {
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
            &t.tip(t.grid, "G"),
            st.grid,
            true,
            Action::Grid,
        );
        btn(
            ui,
            &mut out,
            Icon::Center,
            &t.tip(t.center, "0"),
            false,
            true,
            Action::Center,
        );
        btn(
            ui,
            &mut out,
            Icon::Full,
            &t.tip(t.fullscreen, "F"),
            false,
            true,
            Action::Full,
        );
        btn(
            ui,
            &mut out,
            Icon::Gear,
            t.settings,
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
