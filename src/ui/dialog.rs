//! Fenêtres de dialogue : modifications non enregistrées, erreurs.

use eframe::egui::{self, Align, Color32, Layout, RichText};

pub enum Choice {
    Save,
    Discard,
    Cancel,
}

/// « Enregistrer les modifications ? » ; `None` tant que rien n'est choisi.
pub fn unsaved(ctx: &egui::Context, name: &str) -> Option<Choice> {
    let mut choice = None;
    let resp = egui::Modal::new(egui::Id::unique("modifications")).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.label(RichText::new("Enregistrer les modifications ?").heading());
        ui.add_space(6.0);
        ui.label(format!(
            "« {name} » a des modifications qui ne sont pas enregistrées."
        ));
        ui.add_space(14.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("Annuler").clicked() {
                choice = Some(Choice::Cancel);
            }
            if ui.button("Ne pas enregistrer").clicked() {
                choice = Some(Choice::Discard);
            }
            let accent = super::theme::accent(ui.visuals().dark_mode);
            let save = ui.add(
                egui::Button::new(RichText::new("Enregistrer").color(Color32::WHITE)).fill(accent),
            );
            if save.clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                choice = Some(Choice::Save);
            }
        });
    });
    if resp.should_close() && choice.is_none() {
        choice = Some(Choice::Cancel);
    }
    choice
}

/// Un message d'erreur ; vrai quand il est refermé.
pub fn error(ctx: &egui::Context, text: &str) -> bool {
    let mut done = false;
    let resp = egui::Modal::new(egui::Id::unique("erreur")).show(ctx, |ui| {
        ui.set_width(340.0);
        ui.label(text);
        ui.add_space(14.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("OK").clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                done = true;
            }
        });
    });
    done || resp.should_close()
}
