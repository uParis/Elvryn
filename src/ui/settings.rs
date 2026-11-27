//! Le panneau des réglages : langue, thème, lissage, fond, raccourcis.

use eframe::egui::{self, Align, Color32, Layout, RichText, Sense, Stroke, Ui, vec2};

use super::icons::Icon;
use super::palette::{self, BACKGROUNDS};
use super::theme::{RADIUS, accent};
use super::widgets::{custom_color, icon_button, swatch};
use crate::i18n::{Lang, tr};
use crate::prefs::{Palette, Prefs, ThemeChoice};

pub enum Change {
    SelectPalette(usize),
    NewPalette,
    RenamePalette(String),
    DeletePalette,
    Lang(Lang),
    Theme(ThemeChoice),
    Smooth(bool),
    Bg(String),
}

/// Le nom affiché d'une palette ; la classique est nommée dans la langue choisie.
pub fn palette_name(p: &Palette) -> String {
    if p.name.is_empty() {
        tr().default_palette.into()
    } else {
        p.name.clone()
    }
}

/// `rename` garde le nom en cours de saisie, et s'il a déjà pris le clavier.
pub fn show(ui: &mut Ui, prefs: &Prefs, rename: &mut Option<(String, bool)>) -> Vec<Change> {
    let t = tr();
    let mut out = Vec::new();
    ui.set_width(310.0);
    ui.label(RichText::new(t.settings).heading());
    ui.add_space(4.0);

    row(ui, t.palette, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let many = prefs.palettes.len() > 1;
        if icon_button(ui, Icon::Trash, t.delete_palette, false, many, 24.0).clicked() {
            out.push(Change::DeletePalette);
        }
        let renaming = rename.is_some();
        if icon_button(ui, Icon::Pencil, t.rename_palette, renaming, true, 24.0).clicked() {
            *rename = (!renaming).then(|| (palette_name(prefs.active()), false));
        }
        if icon_button(ui, Icon::Plus, t.new_palette, false, true, 24.0).clicked() {
            out.push(Change::NewPalette);
        }
        ui.add_space(4.0);
        egui::ComboBox::from_id_salt("palette")
            .width(130.0)
            .selected_text(palette_name(prefs.active()))
            .show_ui(ui, |ui| {
                for (i, p) in prefs.palettes.iter().enumerate() {
                    let on = i == prefs.palette;
                    if ui.selectable_label(on, palette_name(p)).clicked() && !on {
                        out.push(Change::SelectPalette(i));
                    }
                }
            });
    });
    if let Some((text, focused)) = rename {
        let edit = ui.add(
            egui::TextEdit::singleline(text)
                .desired_width(f32::INFINITY)
                .char_limit(40),
        );
        if !*focused {
            edit.request_focus();
            *focused = true;
        }
        if edit.lost_focus() {
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                out.push(Change::RenamePalette(text.clone()));
            }
            *rename = None;
        }
    }
    if prefs.active().colors.is_empty() {
        ui.label(RichText::new(t.empty_palette).small().weak());
    }
    row(ui, t.language, |ui| {
        for lang in Lang::ALL.iter().rev() {
            if choice(ui, prefs.lang == *lang, lang.native()) {
                out.push(Change::Lang(*lang));
            }
        }
    });
    row(ui, t.theme, |ui| {
        let themes = [
            (ThemeChoice::Dark, t.theme_dark),
            (ThemeChoice::Light, t.theme_light),
            (ThemeChoice::System, t.theme_system),
        ];
        for (theme, label) in themes {
            if choice(ui, prefs.theme == theme, label) {
                out.push(Change::Theme(theme));
            }
        }
    });
    row(ui, t.smooth, |ui| {
        if let Some(v) = switch(ui, prefs.smooth, t.smooth) {
            out.push(Change::Smooth(v));
        }
    });
    row(ui, t.background, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        // de droite à gauche : la couleur libre en dernier à droite
        let preset = BACKGROUNDS.iter().any(|h| prefs.bg.eq_ignore_ascii_case(h));
        let picked = custom_color(
            ui,
            "fond-libre",
            &prefs.bg,
            !preset,
            t.other_background,
            24.0,
            None,
        );
        if let Some(c) = picked.color {
            out.push(Change::Bg(c));
        }
        for (i, hex) in BACKGROUNDS.iter().enumerate().rev() {
            let on = prefs.bg.eq_ignore_ascii_case(hex);
            if swatch(ui, palette::rgb(hex), on, t.backgrounds[i], 24.0).clicked() {
                out.push(Change::Bg((*hex).into()));
            }
        }
    });

    ui.add_space(4.0);
    ui.separator();
    ui.label(RichText::new(t.shortcuts).small().weak());
    ui.add_space(2.0);
    let ctrl = |k: &str| format!("Ctrl + {k}");
    let keys: [(String, &str); 18] = [
        ("B".into(), t.brush),
        ("R".into(), t.rect),
        ("C".into(), t.ellipse),
        ("L".into(), t.line),
        ("E".into(), t.eraser),
        ("S".into(), t.select),
        (t.key_space.into(), t.hand),
        (t.key_wheel.into(), t.zoom),
        (t.key_shift.into(), t.perfect_shape),
        (t.key_delete.into(), t.delete),
        (ctrl("A"), t.select_all),
        (t.key_escape.into(), t.deselect),
        (ctrl("Z"), t.undo),
        (ctrl("Y"), t.redo),
        ("G".into(), t.grid),
        ("0".into(), t.center),
        ("F".into(), t.fullscreen),
        (ctrl("S"), t.save),
    ];
    egui::Grid::new("raccourcis")
        .num_columns(4)
        .spacing(vec2(8.0, 6.0))
        .show(ui, |ui| {
            for pair in keys.chunks(2) {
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
pub fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), add);
    });
}

/// Une option d'un choix exclusif ; vrai quand on la choisit.
fn choice(ui: &mut Ui, on: bool, label: &str) -> bool {
    ui.selectable_label(on, label).clicked() && !on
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
