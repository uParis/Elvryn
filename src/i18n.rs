//! Les textes de l'interface, en anglais (par défaut, au premier lancement) et en français.
//!
//! Chaque langue est une structure complète : une traduction oubliée ne compile pas.

use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Fr,
    #[default]
    En,
}

impl Lang {
    /// Dans l'ordre du choix des réglages : l'anglais d'abord.
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Fr];

    /// Le nom de la langue, écrit dans cette langue.
    pub fn native(self) -> &'static str {
        match self {
            Lang::Fr => "Français",
            Lang::En => "English",
        }
    }
}

static LANG: AtomicU8 = AtomicU8::new(Lang::En as u8);

pub fn set(lang: Lang) {
    LANG.store(lang as u8, Ordering::Relaxed);
}

/// Les textes de la langue choisie.
pub fn tr() -> &'static Texts {
    match LANG.load(Ordering::Relaxed) {
        1 => &EN,
        _ => &FR,
    }
}

pub struct Texts {
    // noms par défaut
    pub untitled: &'static str,
    pub sketch_file: &'static str,
    pub png_file: &'static str,
    // touches
    pub key_shift: &'static str,
    pub key_space: &'static str,
    pub key_wheel: &'static str,
    pub key_delete: &'static str,
    pub key_escape: &'static str,
    // barre d'outils
    pub new: &'static str,
    pub open: &'static str,
    pub save: &'static str,
    pub export: &'static str,
    pub undo: &'static str,
    pub redo: &'static str,
    pub grid: &'static str,
    pub center: &'static str,
    pub fullscreen: &'static str,
    pub settings: &'static str,
    pub size: &'static str,
    pub pick_color: &'static str,
    // outils
    pub brush: &'static str,
    pub rect: &'static str,
    pub ellipse: &'static str,
    pub line: &'static str,
    pub eraser: &'static str,
    pub select: &'static str,
    pub hand: &'static str,
    // couleurs et fonds, dans l'ordre de la palette
    pub colors: [&'static str; 10],
    pub backgrounds: [&'static str; 4],
    // réglages
    pub language: &'static str,
    pub theme: &'static str,
    pub theme_system: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub smooth: &'static str,
    pub sounds: &'static str,
    pub background: &'static str,
    pub other_background: &'static str,
    pub shortcuts: &'static str,
    pub zoom: &'static str,
    pub perfect_shape: &'static str,
    pub delete: &'static str,
    pub select_all: &'static str,
    pub deselect: &'static str,
    // palettes
    pub palette: &'static str,
    pub default_palette: &'static str,
    pub palette_numbered: &'static str,
    pub new_palette: &'static str,
    pub rename_palette: &'static str,
    pub delete_palette: &'static str,
    pub add_to_palette: &'static str,
    pub remove_from_palette: &'static str,
    pub remove_hint: &'static str,
    pub empty_palette: &'static str,
    pub color_code: &'static str,
    // fenêtres de dialogue
    pub save_changes: &'static str,
    pub unsaved_body: &'static str,
    pub save_button: &'static str,
    pub dont_save: &'static str,
    pub cancel: &'static str,
    pub ok: &'static str,
    pub not_a_sketch: &'static str,
    pub cannot_open: &'static str,
    pub cannot_save: &'static str,
    pub cannot_export: &'static str,
    // boîtes de dialogue de Windows
    pub open_title: &'static str,
    pub save_title: &'static str,
    pub export_title: &'static str,
    pub sketch_filter: &'static str,
    pub png_filter: &'static str,
    pub svg_filter: &'static str,
    pub pdf_filter: &'static str,
    // barre d'état
    pub item: &'static str,
    pub items: &'static str,
    /// Zéro prend le pluriel : « 0 items » en anglais, « 0 élément » en français.
    pub zero_plural: bool,
    pub points: &'static str,
    pub units: [&'static str; 3],
    pub decimal: char,
    pub thousands: char,
}

impl Texts {
    /// « Nom (touche) » pour une infobulle.
    pub fn tip(&self, name: &str, key: &str) -> String {
        format!("{name} ({key})")
    }

    /// « 1 élément », « 2 éléments ».
    pub fn count(&self, n: usize) -> String {
        let plural = n > 1 || (n == 0 && self.zero_plural);
        format!("{n} {}", if plural { self.items } else { self.item })
    }

    /// Remplace les `{}` du modèle, dans l'ordre.
    pub fn fill(&self, template: &str, args: &[&str]) -> String {
        let mut out = String::new();
        let mut parts = template.split("{}");
        if let Some(first) = parts.next() {
            out.push_str(first);
        }
        for (i, part) in parts.enumerate() {
            out.push_str(args.get(i).copied().unwrap_or(""));
            out.push_str(part);
        }
        out
    }
}

pub static FR: Texts = Texts {
    untitled: "Nouveau croquis",
    sketch_file: "Croquis",
    png_file: "Dessin",
    key_shift: "Maj",
    key_space: "Espace",
    key_wheel: "Molette",
    key_delete: "Suppr",
    key_escape: "Échap",
    new: "Nouveau",
    open: "Ouvrir",
    save: "Enregistrer",
    export: "Exporter en PNG, SVG ou PDF",
    undo: "Annuler",
    redo: "Rétablir",
    grid: "Grille",
    center: "Recentrer",
    fullscreen: "Plein écran",
    settings: "Réglages",
    size: "Épaisseur",
    pick_color: "Choisir une couleur",
    brush: "Pinceau",
    rect: "Rectangle",
    ellipse: "Cercle",
    line: "Ligne",
    eraser: "Gomme",
    select: "Sélection",
    hand: "Déplacer la vue",
    colors: [
        "Blanc", "Noir", "Rouge", "Orange", "Jaune", "Vert", "Bleu", "Violet", "Marron", "Gris",
    ],
    backgrounds: ["Ardoise", "Blanc", "Papier", "Plan bleu"],
    language: "Langue",
    theme: "Thème",
    theme_system: "Système",
    theme_light: "Clair",
    theme_dark: "Sombre",
    smooth: "Lisser le trait",
    sounds: "Sons",
    background: "Fond",
    other_background: "Autre fond",
    shortcuts: "Raccourcis",
    zoom: "Zoom",
    perfect_shape: "Carré, cercle parfait",
    delete: "Supprimer",
    select_all: "Tout sélectionner",
    deselect: "Désélectionner",
    palette: "Palette",
    default_palette: "Classique",
    palette_numbered: "Palette {}",
    new_palette: "Nouvelle palette",
    rename_palette: "Renommer",
    delete_palette: "Supprimer la palette",
    add_to_palette: "Ajouter à la palette",
    remove_from_palette: "Retirer de la palette",
    remove_hint: "Clic droit : retirer de la palette",
    empty_palette: "Palette vide : choisissez une couleur puis ajoutez-la.",
    color_code: "Code de la couleur",
    save_changes: "Enregistrer les modifications ?",
    unsaved_body: "« {} » a des modifications qui ne sont pas enregistrées.",
    save_button: "Enregistrer",
    dont_save: "Ne pas enregistrer",
    cancel: "Annuler",
    ok: "OK",
    not_a_sketch: "Ce fichier n’est pas un croquis.",
    cannot_open: "Impossible d’ouvrir « {} » : {}",
    cannot_save: "Impossible d’enregistrer « {} » : {}",
    cannot_export: "Impossible d’exporter « {} » : {}",
    open_title: "Ouvrir un croquis",
    save_title: "Enregistrer le croquis",
    export_title: "Exporter le dessin",
    sketch_filter: "Croquis",
    png_filter: "Image PNG",
    svg_filter: "Image vectorielle SVG",
    pdf_filter: "Document PDF",
    item: "élément",
    items: "éléments",
    zero_plural: false,
    points: "points",
    units: ["o", "Ko", "Mo"],
    decimal: ',',
    thousands: '\u{a0}',
};

pub static EN: Texts = Texts {
    untitled: "New sketch",
    sketch_file: "Sketch",
    png_file: "Drawing",
    key_shift: "Shift",
    key_space: "Space",
    key_wheel: "Wheel",
    key_delete: "Delete",
    key_escape: "Esc",
    new: "New",
    open: "Open",
    save: "Save",
    export: "Export as PNG, SVG or PDF",
    undo: "Undo",
    redo: "Redo",
    grid: "Grid",
    center: "Center view",
    fullscreen: "Full screen",
    settings: "Settings",
    size: "Size",
    pick_color: "Pick a color",
    brush: "Brush",
    rect: "Rectangle",
    ellipse: "Circle",
    line: "Line",
    eraser: "Eraser",
    select: "Select",
    hand: "Move the view",
    colors: [
        "White", "Black", "Red", "Orange", "Yellow", "Green", "Blue", "Purple", "Brown", "Gray",
    ],
    backgrounds: ["Slate", "White", "Paper", "Blueprint"],
    language: "Language",
    theme: "Theme",
    theme_system: "System",
    theme_light: "Light",
    theme_dark: "Dark",
    smooth: "Smooth strokes",
    sounds: "Sounds",
    background: "Background",
    other_background: "Other background",
    shortcuts: "Shortcuts",
    zoom: "Zoom",
    perfect_shape: "Perfect square, circle",
    delete: "Delete",
    select_all: "Select all",
    deselect: "Deselect",
    palette: "Palette",
    default_palette: "Classic",
    palette_numbered: "Palette {}",
    new_palette: "New palette",
    rename_palette: "Rename",
    delete_palette: "Delete palette",
    add_to_palette: "Add to palette",
    remove_from_palette: "Remove from palette",
    remove_hint: "Right click: remove from the palette",
    empty_palette: "Empty palette: pick a color, then add it.",
    color_code: "Color code",
    save_changes: "Save changes?",
    unsaved_body: "“{}” has changes that are not saved.",
    save_button: "Save",
    dont_save: "Don’t save",
    cancel: "Cancel",
    ok: "OK",
    not_a_sketch: "This file is not a sketch.",
    cannot_open: "Could not open “{}”: {}",
    cannot_save: "Could not save “{}”: {}",
    cannot_export: "Could not export “{}”: {}",
    open_title: "Open a sketch",
    save_title: "Save the sketch",
    export_title: "Export the drawing",
    sketch_filter: "Sketch",
    png_filter: "PNG image",
    svg_filter: "SVG vector image",
    pdf_filter: "PDF document",
    item: "item",
    items: "items",
    zero_plural: true,
    points: "points",
    units: ["B", "KB", "MB"],
    decimal: '.',
    thousands: ',',
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_follow_each_language() {
        assert_eq!(FR.count(0), "0 élément");
        assert_eq!(FR.count(2), "2 éléments");
        assert_eq!(EN.count(0), "0 items");
        assert_eq!(EN.count(1), "1 item");
    }

    #[test]
    fn templates_are_filled_in_order() {
        assert_eq!(
            FR.fill(FR.cannot_open, &["a.dessin", "accès refusé"]),
            "Impossible d’ouvrir « a.dessin » : accès refusé"
        );
        assert_eq!(
            EN.fill(EN.unsaved_body, &["a"]),
            "“a” has changes that are not saved."
        );
    }
}
