//! La source d'images de GPUI : les icônes, fabriquées en mémoire. Rien n'est lu sur le disque.

use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

use crate::ui::icons::{Icon, svg};

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(Icon::from_path(path).map(|icon| Cow::Owned(svg(icon).into_bytes())))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Icon::ALL
            .iter()
            .map(|i| i.path())
            .filter(|p| p.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}
