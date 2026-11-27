//! Le panneau des réglages, volontairement court : lissage, grille, fond, raccourcis.

use eframe::egui::{self, Align, Color32, Layout, RichText, Sense, Stroke, Ui, vec2};

use super::palette::{self, BACKGROUNDS};
use super::theme::{RADIUS, accent};
use super::widgets::{custom_color, swatch};
use crate::prefs::Prefs;

pub enum Change {
    Smooth(bool),
    Grid(bool),
    Bg(String),
}

const SHORTCUTS: [(&str, &str); 18] = [
    ("B", "Pinceau"),
    ("R", "Rectangle"),
    ("C", "Cercle"),
    ("L", "Ligne"),
    ("E", "Gomme"),
    ("S", "Sélection"),
    ("Espace", "Déplacer la vue"),
    ("Molette", "Zoom"),
    ("Maj", "Carré, cercle parfait"),
    ("Suppr", "Supprimer"),
    ("Ctrl + A", "Tout sélectionner"),
    ("Échap", "Désélectionner"),
    ("Ctrl + Z", "Annuler"),
    ("Ctrl + Y", "Rétablir"),
    ("G", "Grille"),
    ("0", "Recentrer"),
    ("F", "Plein écran"),
    ("Ctrl + S", "Enregistrer"),
];

pub fn show(ui: &mut Ui, prefs: &Prefs) -> Vec<Change> {
    let mut out = Vec::new();
    ui.set_width(300.0);
    ui.label(RichText::new("Réglages").heading());
    ui.add_space(4.0);

    row(ui, "Lisser le trait", |ui| {
        if let Some(v) = switch(ui, prefs.smooth, "Lisser le trait") {
            out.push(Change::Smooth(v));
        }
    });
    row(ui, "Grille", |ui| {
        if let Some(v) = switch(ui, prefs.grid, "Grille") {
            out.push(Change::Grid(v));
        }
    });
    row(ui, "Fond", |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        // de droite à gauche : la couleur libre en dernier à droite
        let mut preset = false;
        for (hex, _) in BACKGROUNDS {
            preset |= prefs.bg.eq_ignore_ascii_case(hex);
        }
        if let Some(c) = custom_color(ui, &prefs.bg, !preset, "Autre fond", 24.0) {
            out.push(Change::Bg(c));
        }
        for (hex, name) in BACKGROUNDS.iter().rev() {
            let on = prefs.bg.eq_ignore_ascii_case(hex);
            if swatch(ui, palette::rgb(hex), on, name, 24.0).clicked() {
                out.push(Change::Bg((*hex).into()));
            }
        }
    });

    ui.add_space(4.0);
    ui.separator();
    ui.add_space(2.0);
    egui::Grid::new("raccourcis")
        .num_columns(4)
        .spacing(vec2(8.0, 6.0))
        .show(ui, |ui| {
            for pair in SHORTCUTS.chunks(2) {
                for (k, what) in pair {
                    kbd(ui, k);
                    ui.label(RichText::new(*what).small());
                }
                ui.end_row();
            }
        });
    out
}

/// Un intitulé à gauche, son réglage à droite.
fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), add);
    });
}

/// Un interrupteur ; rend la nouvelle valeur quand on le bascule.
fn switch(ui: &mut Ui, on: bool, name: &str) -> Option<bool> {
    let size = vec2(34.0, 18.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::CLICK);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, ui.is_enabled(), on, name));
    let t = ui.ctx().animate_bool_responsive(resp.id, on);
    let v = ui.visuals();
    let track = if on {
        accent(v.dark_mode)
    } else {
        v.widgets.inactive.bg_fill
    };
    let p = ui.painter();
    p.rect_filled(rect, RADIUS, track);
    let knob = egui::Rect::from_center_size(
        egui::pos2(
            egui::lerp((rect.left() + 9.0)..=(rect.right() - 9.0), t),
            rect.center().y,
        ),
        vec2(12.0, 12.0),
    );
    p.rect_filled(knob, RADIUS - 1, Color32::WHITE);
    if resp.hovered() {
        p.rect_stroke(
            rect,
            RADIUS,
            Stroke::new(1.0, v.weak_text_color()),
            egui::StrokeKind::Outside,
        );
    }
    resp.clicked().then_some(!on)
}

/// Une touche du clavier, dessinée comme une petite capsule.
fn kbd(ui: &mut Ui, key: &str) {
    let v = ui.visuals();
    let text = RichText::new(key).small().color(v.text_color());
    let frame = egui::Frame::new()
        .fill(v.widgets.inactive.bg_fill)
        .stroke(v.widgets.noninteractive.bg_stroke)
        .corner_radius(RADIUS)
        .inner_margin(egui::Margin::symmetric(5, 1));
    frame.show(ui, |ui| ui.label(text));
}
