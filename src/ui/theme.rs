//! Thèmes clair et sombre, coins de 4 px partout, et la police de Windows.
//!
//! Le thème suit celui de Windows. La police Segoe UI est lue dans le dossier des polices du
//! système : rien n'est ajouté à l'exécutable, et egui garde sa police si elle manque.

use std::path::PathBuf;

use crate::prefs::ThemeChoice;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow,
    Stroke, TextStyle, Theme, ThemePreference, Visuals, epaint::FontColorTransferFunction, vec2,
};

/// Rayon des coins, partout.
pub const RADIUS: u8 = 4;
/// Famille des titres, en gras quand Segoe UI est là.
pub const BOLD: &str = "gras";

/// La barre de titre : un gris un peu plus soutenu que la barre d'outils, pour que les deux
/// ne forment pas un seul gros cadre.
pub fn title_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(0x0f, 0x10, 0x12)
    } else {
        Color32::from_rgb(0xe6, 0xe7, 0xea)
    }
}

/// Couleur d'accent : sélection, outil actif, interrupteurs.
pub fn accent(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(0x4e, 0xa1, 0xff)
    } else {
        Color32::from_rgb(0x1f, 0x6f, 0xd6)
    }
}

/// Applique le thème choisi dans les réglages.
pub fn apply(ctx: &egui::Context, choice: ThemeChoice) {
    ctx.set_theme(match choice {
        ThemeChoice::System => ThemePreference::System,
        ThemeChoice::Light => ThemePreference::Light,
        ThemeChoice::Dark => ThemePreference::Dark,
    });
}

pub fn install(ctx: &egui::Context, choice: ThemeChoice) {
    ctx.set_fonts(fonts());
    apply(ctx, choice);
    for theme in [Theme::Dark, Theme::Light] {
        ctx.set_visuals_of(theme, visuals(theme == Theme::Dark));
        ctx.style_mut_of(theme, |s| {
            s.text_styles = [
                (TextStyle::Small, FontId::proportional(11.5)),
                (TextStyle::Body, FontId::proportional(13.0)),
                (TextStyle::Button, FontId::proportional(13.0)),
                (
                    TextStyle::Heading,
                    FontId::new(15.0, FontFamily::Name(BOLD.into())),
                ),
                (TextStyle::Monospace, FontId::monospace(12.5)),
            ]
            .into();
            s.spacing.button_padding = vec2(8.0, 3.0);
            s.spacing.item_spacing = vec2(6.0, 6.0);
            s.spacing.window_margin = Margin::same(14);
            s.spacing.menu_margin = Margin::same(10);
            s.spacing.interact_size.y = 24.0;
        });
    }
}

fn visuals(dark: bool) -> Visuals {
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    // un texte net et assez plein : chaque lettre calée sur les pixels plutôt qu'à un quart
    // de pixel près (plus flou, et inégal d'une lettre à l'autre), et en clair des traits un
    // peu plus couvrants que la conversion linéaire, qui donne un texte noir trop fin
    v.text_options.subpixel_binning = false;
    if !dark {
        v.text_options.color_transfer_function = FontColorTransferFunction::Gamma(0.7);
    }
    // des couleurs de texte opaques et contrastées, le texte secondaire compris
    let (text, weak) = if dark {
        (
            Color32::from_rgb(0xe3, 0xe4, 0xe7),
            Color32::from_rgb(0x9c, 0x9f, 0xa6),
        )
    } else {
        (
            Color32::from_rgb(0x1d, 0x1e, 0x21),
            Color32::from_rgb(0x5f, 0x62, 0x69),
        )
    };
    // les libellés et les boutons, sans toucher au texte sélectionné, qui garde sa couleur
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.fg_stroke.color = text;
    }
    v.weak_text_color = Some(weak);
    let r = CornerRadius::same(RADIUS);
    v.window_corner_radius = r;
    v.menu_corner_radius = r;
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
        w.expansion = 0.0;
    }
    let accent = accent(dark);
    v.selection.bg_fill = accent;
    v.selection.stroke = Stroke::new(1.0, if dark { Color32::BLACK } else { Color32::WHITE });
    v.hyperlink_color = accent;
    if dark {
        v.panel_fill = Color32::from_rgb(0x17, 0x18, 0x1a);
        v.window_fill = Color32::from_rgb(0x24, 0x25, 0x28);
        v.extreme_bg_color = Color32::from_rgb(0x10, 0x11, 0x12);
        v.window_stroke = Stroke::new(1.0, Color32::from_rgb(0x34, 0x36, 0x3a));
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x2c, 0x2e, 0x32));
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x2b, 0x2d, 0x31);
        v.widgets.inactive.bg_fill = Color32::from_rgb(0x2b, 0x2d, 0x31);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x35, 0x37, 0x3c);
        v.widgets.hovered.bg_fill = Color32::from_rgb(0x35, 0x37, 0x3c);
    } else {
        v.panel_fill = Color32::from_rgb(0xf4, 0xf4, 0xf5);
        v.window_fill = Color32::WHITE;
        v.extreme_bg_color = Color32::WHITE;
        v.window_stroke = Stroke::new(1.0, Color32::from_rgb(0xdc, 0xdd, 0xe0));
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0xe2, 0xe3, 0xe6));
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xe8, 0xe9, 0xec);
        v.widgets.inactive.bg_fill = Color32::from_rgb(0xe8, 0xe9, 0xec);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xdd, 0xdf, 0xe3);
        v.widgets.hovered.bg_fill = Color32::from_rgb(0xdd, 0xdf, 0xe3);
    }
    let shadow = Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 90 } else { 40 }),
    };
    v.window_shadow = shadow;
    v.popup_shadow = shadow;
    v
}

/// Les polices d'egui, avec Segoe UI devant quand Windows l'a.
fn fonts() -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    let dir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("Fonts");
    let load = |file: &str| std::fs::read(dir.join(file)).ok();
    let regular = load("segoeui.ttf");
    let bold = load("segoeuib.ttf");
    let fallback = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Some(data) = regular {
        defs.font_data
            .insert("segoe".into(), Arc::new(FontData::from_owned(data)));
        if let Some(list) = defs.families.get_mut(&FontFamily::Proportional) {
            list.insert(0, "segoe".into());
        }
    }
    let mut bold_family = fallback;
    match bold {
        Some(data) => {
            defs.font_data
                .insert("segoe-gras".into(), Arc::new(FontData::from_owned(data)));
            bold_family.insert(0, "segoe-gras".into());
        }
        None => {
            if let Some(list) = defs.families.get(&FontFamily::Proportional) {
                bold_family = list.clone();
            }
        }
    }
    defs.families
        .insert(FontFamily::Name(BOLD.into()), bold_family);
    defs
}
