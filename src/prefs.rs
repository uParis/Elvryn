//! Réglages gardés d'un lancement à l'autre, dans le dossier de l'utilisateur.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::doc::parse_hex;

pub const DEFAULT_BG: &str = "#202124";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub smooth: bool,
    pub grid: bool,
    pub bg: String,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            smooth: true,
            grid: true,
            bg: DEFAULT_BG.into(),
        }
    }
}

impl Prefs {
    fn path() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(base).join("paint-rs").join("reglages.json"))
    }

    pub fn load() -> Self {
        let mut p: Prefs = Self::path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        if parse_hex(&p.bg).is_none() {
            p.bg = DEFAULT_BG.into();
        }
        p
    }

    /// Enregistre sans rien dire : un réglage perdu ne doit jamais gêner le dessin.
    pub fn save(&self) {
        let Some(path) = Self::path() else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, text);
        }
    }
}
