//! Réglages gardés d'un lancement à l'autre, dans `%APPDATA%\Elvryn\settings.json` :
//! langue, thème, lissage, sons, grille, fond, palettes de couleurs, et le pinceau (épaisseur,
//! couleur) tel qu'on l'a laissé.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::doc::{DEFAULT_INK, parse_hex};
use crate::i18n::Lang;

pub const DEFAULT_BG: &str = "#202124";
/// Le fichier des réglages, quelle que soit la langue choisie.
const FILE: &str = "settings.json";
/// Son nom avant la version 0.3.2 : relu une fois, puis remplacé par le nouveau.
const OLD_FILE: &str = "reglages.json";
/// Assez de couleurs pour une palette, encore lisibles dans la barre.
pub const MAX_COLORS: usize = 24;
/// L'épaisseur du trait au premier lancement, et ses bornes (celles du curseur).
pub const DEFAULT_SIZE: f64 = 4.0;
pub const MIN_SIZE: f64 = 1.0;
pub const MAX_SIZE: f64 = 48.0;

/// Thème de l'interface : celui de Windows, ou toujours clair, ou toujours sombre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// Une palette de couleurs. Un nom vide est la palette classique de la version web,
/// nommée dans la langue choisie.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Palette {
    pub name: String,
    pub colors: Vec<String>,
}

impl Palette {
    pub fn classic() -> Self {
        Self {
            name: String::new(),
            colors: crate::ui::palette::COLORS
                .iter()
                .map(|c| (*c).into())
                .collect(),
        }
    }

    pub fn has(&self, color: &str) -> bool {
        self.colors.iter().any(|c| c.eq_ignore_ascii_case(color))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub lang: Lang,
    pub theme: ThemeChoice,
    pub smooth: bool,
    /// Les petits sons de l'interface.
    pub sounds: bool,
    pub grid: bool,
    pub bg: String,
    pub palettes: Vec<Palette>,
    /// La palette affichée dans la barre.
    pub palette: usize,
    /// La dernière couleur libre : elle reste à portée de clic.
    pub custom: Option<String>,
    /// L'épaisseur et la couleur du trait, retrouvées au lancement suivant.
    pub size: f64,
    pub color: String,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            lang: Lang::En,
            theme: ThemeChoice::System,
            smooth: true,
            sounds: true,
            grid: true,
            bg: DEFAULT_BG.into(),
            palettes: vec![Palette::classic()],
            palette: 0,
            custom: None,
            size: DEFAULT_SIZE,
            color: DEFAULT_INK.into(),
        }
    }
}

impl Prefs {
    #[cfg(not(target_family = "wasm"))]
    fn dir() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(base).join("Elvryn"))
    }

    /// Dans le navigateur, les réglages vivent dans le stockage de la page.
    #[cfg(target_family = "wasm")]
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    #[cfg(target_family = "wasm")]
    pub fn load() -> Self {
        let text = Self::storage().and_then(|s| s.get_item("elvryn.settings").ok()?);
        let mut p = text.as_deref().map_or_else(Prefs::default, Self::parse);
        p.clean();
        p
    }

    #[cfg(target_family = "wasm")]
    pub fn save(&self) {
        if let (Some(s), Ok(text)) = (Self::storage(), serde_json::to_string(self)) {
            let _ = s.set_item("elvryn.settings", &text);
        }
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn load() -> Self {
        let Some(dir) = Self::dir() else {
            return Prefs::default();
        };
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).ok();
        let (text, old) = match read(FILE) {
            Some(text) => (Some(text), false),
            None => (read(OLD_FILE), true),
        };
        let mut p = text.as_deref().map_or_else(Prefs::default, Self::parse);
        p.clean();
        // les réglages d'une version précédente passent tout de suite sous le nouveau nom
        if old && text.is_some() {
            p.save();
        }
        p
    }

    /// Lit les réglages champ par champ : une valeur illisible (un thème inconnu, une palette
    /// mal écrite) reprend sa valeur par défaut sans emporter les autres.
    fn parse(text: &str) -> Self {
        use serde_json::Value;
        let Ok(Value::Object(file)) = serde_json::from_str::<Value>(text) else {
            return Prefs::default();
        };
        let Ok(Value::Object(mut merged)) = serde_json::to_value(Prefs::default()) else {
            return Prefs::default();
        };
        for (key, value) in file {
            let before = merged.insert(key.clone(), value);
            if serde_json::from_value::<Prefs>(Value::Object(merged.clone())).is_err() {
                match before {
                    Some(v) => merged.insert(key, v),
                    None => merged.remove(&key),
                };
            }
        }
        serde_json::from_value(Value::Object(merged)).unwrap_or_default()
    }

    /// Enregistre sans rien dire : un réglage perdu ne doit jamais gêner le dessin.
    #[cfg(not(target_family = "wasm"))]
    pub fn save(&self) {
        let Some(dir) = Self::dir() else { return };
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(text) = serde_json::to_string_pretty(self)
            // écrit à côté puis remplace : une coupure ne laisse pas un fichier tronqué
            && crate::files::write(&dir.join(FILE), text).is_ok()
        {
            // l'ancien fichier, déjà relu, ne sert plus
            let _ = std::fs::remove_file(dir.join(OLD_FILE));
        }
    }

    /// Répare un fichier de réglages abîmé ou écrit à la main.
    fn clean(&mut self) {
        if parse_hex(&self.bg).is_none() {
            self.bg = DEFAULT_BG.into();
        }
        for p in &mut self.palettes {
            p.colors.retain(|c| parse_hex(c).is_some());
            p.colors.truncate(MAX_COLORS);
        }
        if self.palettes.is_empty() {
            self.palettes.push(Palette::classic());
        }
        self.palette = self.palette.min(self.palettes.len() - 1);
        self.custom = self.custom.take().filter(|c| parse_hex(c).is_some());
        self.size = if self.size.is_finite() {
            self.size.round().clamp(MIN_SIZE, MAX_SIZE)
        } else {
            DEFAULT_SIZE
        };
        if parse_hex(&self.color).is_none() {
            self.color = DEFAULT_INK.into();
        }
    }

    pub fn active(&self) -> &Palette {
        &self.palettes[self.palette.min(self.palettes.len() - 1)]
    }

    fn active_mut(&mut self) -> &mut Palette {
        let i = self.palette.min(self.palettes.len() - 1);
        &mut self.palettes[i]
    }

    /// Ajoute une couleur à la palette affichée ; faux si elle y est déjà ou si elle est pleine.
    pub fn add_color(&mut self, color: &str) -> bool {
        let p = self.active_mut();
        if parse_hex(color).is_none() || p.has(color) || p.colors.len() >= MAX_COLORS {
            return false;
        }
        p.colors.push(color.to_ascii_lowercase());
        true
    }

    pub fn remove_color(&mut self, color: &str) {
        self.active_mut()
            .colors
            .retain(|c| !c.eq_ignore_ascii_case(color));
    }

    /// Une palette vide, aussitôt affichée.
    pub fn new_palette(&mut self, name: String) {
        self.palettes.push(Palette {
            name,
            colors: Vec::new(),
        });
        self.palette = self.palettes.len() - 1;
    }

    pub fn rename_palette(&mut self, name: &str) {
        let name = name.trim();
        if !name.is_empty() {
            self.active_mut().name = name.chars().take(40).collect();
        }
    }

    /// Supprime la palette affichée ; la dernière restante ne part pas.
    pub fn delete_palette(&mut self) {
        if self.palettes.len() > 1 {
            self.palettes
                .remove(self.palette.min(self.palettes.len() - 1));
            self.palette = self.palette.saturating_sub(1);
        }
    }

    /// Retient la dernière couleur libre, sauf si la palette l'a déjà.
    pub fn remember(&mut self, color: &str) {
        if !self.active().has(color) {
            self.custom = Some(color.to_ascii_lowercase());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_install_speaks_english_and_older_files_keep_their_language() {
        assert_eq!(Prefs::default().lang, Lang::En);
        assert_eq!(Prefs::parse("{}").lang, Lang::En);
        assert_eq!(Prefs::parse(r#"{"lang":"fr"}"#).lang, Lang::Fr);
    }

    #[test]
    fn a_new_install_has_the_classic_palette() {
        let p = Prefs::default();
        assert_eq!(p.active().colors.len(), 10);
        assert!(p.active().has("#E5484D"));
    }

    #[test]
    fn colors_are_added_once_and_removed() {
        let mut p = Prefs::default();
        assert!(p.add_color("#123ABC"));
        assert!(!p.add_color("#123abc"));
        assert!(!p.add_color("rouge"));
        assert_eq!(p.active().colors.last().unwrap(), "#123abc");
        p.remove_color("#123ABC");
        assert!(!p.active().has("#123abc"));
    }

    #[test]
    fn a_palette_does_not_overflow() {
        let mut p = Prefs::default();
        p.new_palette("Pleine".into());
        for i in 0..MAX_COLORS + 3 {
            p.add_color(&format!("#0000{i:02x}"));
        }
        assert_eq!(p.active().colors.len(), MAX_COLORS);
    }

    #[test]
    fn palettes_are_created_renamed_and_deleted() {
        let mut p = Prefs::default();
        p.new_palette("Croquis bleus".into());
        assert_eq!(p.palette, 1);
        assert!(p.active().colors.is_empty());
        p.rename_palette("  Ciel  ");
        assert_eq!(p.active().name, "Ciel");
        p.rename_palette("   ");
        assert_eq!(p.active().name, "Ciel");
        p.delete_palette();
        assert_eq!((p.palettes.len(), p.palette), (1, 0));
        p.delete_palette();
        assert_eq!(p.palettes.len(), 1, "la dernière palette reste");
    }

    #[test]
    fn the_last_free_color_is_remembered() {
        let mut p = Prefs::default();
        p.remember("#ABCDEF");
        assert_eq!(p.custom.as_deref(), Some("#abcdef"));
        p.remember("#e5484d"); // déjà dans la palette : la couleur libre reste
        assert_eq!(p.custom.as_deref(), Some("#abcdef"));
    }

    #[test]
    fn the_brush_is_remembered_within_bounds() {
        let mut p: Prefs = serde_json::from_str(r##"{"size":21,"color":"#e5484d"}"##).unwrap();
        p.clean();
        assert_eq!((p.size, p.color.as_str()), (21.0, "#e5484d"));
        let mut p: Prefs = serde_json::from_str(r##"{"size":500,"color":"rouge"}"##).unwrap();
        p.clean();
        assert_eq!((p.size, p.color.as_str()), (MAX_SIZE, DEFAULT_INK));
        let mut p: Prefs = serde_json::from_str(r#"{"size":-3}"#).unwrap();
        p.clean();
        assert_eq!(p.size, MIN_SIZE);
    }

    #[test]
    fn one_unreadable_setting_keeps_the_others() {
        let p = Prefs::parse(
            r##"{"theme":"auto","lang":"de","size":null,"smooth":false,"palettes":[{"name":"Ciel","colors":["#123456"]}],"palette":-1}"##,
        );
        assert_eq!(p.theme, ThemeChoice::System);
        assert_eq!(p.lang, Lang::En);
        assert!(!p.smooth);
        assert_eq!(p.palettes[0].name, "Ciel");
        assert_eq!(p.palette, 0);
        assert_eq!(Prefs::parse("pas du json"), Prefs::default());
    }

    #[test]
    fn damaged_settings_are_repaired() {
        let mut p: Prefs = serde_json::from_str(
            r##"{"bg":"bleu","palettes":[],"palette":7,"custom":"x","smooth":false}"##,
        )
        .unwrap();
        p.clean();
        assert_eq!(p.bg, DEFAULT_BG);
        assert_eq!(
            p.size, DEFAULT_SIZE,
            "un ancien fichier garde l'épaisseur par défaut"
        );
        assert_eq!(p.color, DEFAULT_INK);
        assert_eq!(p.palettes.len(), 1);
        assert_eq!(p.palette, 0);
        assert_eq!(p.custom, None);
        assert!(!p.smooth);
        assert!(p.sounds, "un ancien fichier garde les sons");
    }
}
