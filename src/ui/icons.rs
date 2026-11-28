//! Icônes vectorielles : les tracés de la version web (grille 24 × 24, trait de 1,7, bouts et
//! jointures ronds). Chaque icône devient un document SVG en mémoire, que GPUI rend à la taille
//! exacte de l'écran : nettes à toutes les tailles, et aucun fichier à côté de l'exécutable.

use std::fmt::Write as _;

macro_rules! icons {
    ($($icon:ident => $name:literal,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Icon {
            $($icon,)*
        }

        impl Icon {
            pub const ALL: &[Icon] = &[$(Icon::$icon,)*];

            pub fn name(self) -> &'static str {
                match self {
                    $(Icon::$icon => $name,)*
                }
            }

            /// Le chemin sous lequel la source d'images sert l'icône.
            pub fn path(self) -> &'static str {
                match self {
                    $(Icon::$icon => concat!("icons/", $name, ".svg"),)*
                }
            }
        }
    };
}

icons! {
    New => "new",
    Open => "open",
    Save => "save",
    Png => "png",
    Undo => "undo",
    Redo => "redo",
    Brush => "brush",
    Rect => "rect",
    Ellipse => "ellipse",
    Line => "line",
    Eraser => "eraser",
    Select => "select",
    Hand => "hand",
    Grid => "grid",
    Full => "full",
    Gear => "gear",
    Center => "center",
    Plus => "plus",
    Pencil => "pencil",
    Trash => "trash",
    ChevronDown => "chevron-down",
    Check => "check",
    // les symboles des pastilles de la barre de titre
    Close => "close",
    Minimize => "minimize",
    Zoom => "zoom",
    Restore => "restore",
}

impl Icon {
    pub fn from_path(path: &str) -> Option<Icon> {
        let name = path.strip_prefix("icons/")?.strip_suffix(".svg")?;
        Icon::ALL.iter().copied().find(|i| i.name() == name)
    }
}

/// Un élément SVG : tracé, rectangle arrondi (x, y, largeur, hauteur, rayon), cercle, ou
/// triangle plein (les symboles d'agrandissement).
enum El {
    P(&'static str),
    R(f32, f32, f32, f32, f32),
    C(f32, f32, f32),
    Fill(&'static str),
}

fn elements(icon: Icon) -> &'static [El] {
    use El::*;
    match icon {
        Icon::New => &[
            P("M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"),
            P("M14 3v5h5M12 11v6M9 14h6"),
        ],
        Icon::Open => &[
            P("M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v1.5"),
            P(
                "M3.5 7.5v10a2 2 0 0 0 2 2h12.3a1.5 1.5 0 0 0 1.45-1.1L21 12.5a1.2 1.2 0 0 0-1.15-1.5H8.2a1.5 1.5 0 0 0-1.45 1.1L4.5 19",
            ),
        ],
        Icon::Save => &[
            P("M4 6a2 2 0 0 1 2-2h10.2L20 7.8V18a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"),
            P("M8 4v4h7V4M7.5 20v-6h9v6"),
        ],
        Icon::Png => &[
            R(3.0, 4.0, 18.0, 16.0, 2.0),
            C(9.0, 10.0, 1.8),
            P("m21 16-5-5-9 9"),
        ],
        Icon::Undo => &[P("M9 14 4 9l5-5"), P("M4 9h10.5a5.5 5.5 0 0 1 0 11H11")],
        Icon::Redo => &[P("m15 14 5-5-5-5"), P("M20 9H9.5a5.5 5.5 0 0 0 0 11H13")],
        Icon::Brush => &[
            P("M18.4 2.6a2 2 0 0 1 2.9 2.9L11 15.8 8.2 13z"),
            P("M8 14c-2 0-3.5 1.5-3.5 3.5 0 1.5-.8 2.5-2 3 3 .8 6.5.2 7.8-1.8.8-1.3.5-2.9-.7-3.8"),
        ],
        Icon::Rect => &[R(4.0, 5.0, 16.0, 14.0, 1.0)],
        Icon::Ellipse => &[C(12.0, 12.0, 8.0)],
        Icon::Line => &[P("M5 19 19 5")],
        Icon::Eraser => &[P(
            "m7 21-4.3-4.3a1.5 1.5 0 0 1 0-2.1L13.6 3.7a1.5 1.5 0 0 1 2.1 0l4.6 4.6a1.5 1.5 0 0 1 0 2.1L10 21zM22 21H7M5 12l7 7",
        )],
        Icon::Select => &[
            P("M4 4h3M10 4h4M17 4h3v3M20 10v4M20 17v3h-3M14 20h-4M7 20H4v-3M4 14v-4"),
            P("m11 11 7 2.5-3 1.5-1.5 3z"),
        ],
        Icon::Hand => &[
            P("M18 11V6a2 2 0 0 0-4 0v5M14 10V4a2 2 0 0 0-4 0v6M10 10.5V6a2 2 0 0 0-4 0v8"),
            P(
                "M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6a2 2 0 0 1 2.83-2.82L7 15",
            ),
        ],
        Icon::Grid => &[
            P("M3 9h18M3 15h18M9 3v18M15 3v18"),
            R(3.0, 3.0, 18.0, 18.0, 2.0),
        ],
        Icon::Full => &[P(
            "M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M3 16v3a2 2 0 0 0 2 2h3M16 21h3a2 2 0 0 0 2-2v-3",
        )],
        Icon::Gear => &[
            C(12.0, 12.0, 3.0),
            P(
                "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z",
            ),
        ],
        Icon::Center => &[C(12.0, 12.0, 3.0), P("M12 2v4M12 18v4M2 12h4M18 12h4")],
        Icon::Plus => &[P("M12 5v14M5 12h14")],
        Icon::Pencil => &[
            P("M16.5 3.5a2.1 2.1 0 0 1 3 3L7.5 18.5 3 20l1.5-4.5z"),
            P("m14.5 5.5 3 3"),
        ],
        Icon::Trash => &[
            P("M4 7h16M10 11v6M14 11v6"),
            P("m6 7 1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3"),
        ],
        Icon::ChevronDown => &[P("m6 9 6 6 6-6")],
        Icon::Check => &[P("M5 12.5 9.5 17 19 7")],
        // symboles des pastilles : dessinés plus gras, pour une pastille de 12 px
        Icon::Close => &[P("M7 7l10 10M17 7 7 17")],
        Icon::Minimize => &[P("M6 12h12")],
        Icon::Zoom => &[Fill("M6 6h8L6 14z"), Fill("M18 18h-8l8-8z")],
        Icon::Restore => &[Fill("M13 13H6l7-7z"), Fill("M11 11h7l-7 7z")],
    }
}

/// Les symboles des pastilles ont un trait plus épais que les icônes de la barre.
fn stroke_width(icon: Icon) -> f32 {
    match icon {
        Icon::Close | Icon::Minimize => 3.2,
        _ => 1.7,
    }
}

/// Le document SVG d'une icône. GPUI ne garde que sa forme et la teinte à l'affichage.
pub fn svg(icon: Icon) -> String {
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round">"#,
        stroke_width(icon)
    );
    for el in elements(icon) {
        let _ = match *el {
            El::P(d) => write!(out, r#"<path d="{d}"/>"#),
            El::R(x, y, w, h, r) => write!(
                out,
                r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"/>"#
            ),
            El::C(cx, cy, r) => write!(out, r#"<circle cx="{cx}" cy="{cy}" r="{r}"/>"#),
            El::Fill(d) => write!(out, r#"<path d="{d}" fill="black" stroke="none"/>"#),
        };
    }
    out.push_str("</svg>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_a_document_and_a_path() {
        for &icon in Icon::ALL {
            let s = svg(icon);
            assert!(s.starts_with("<svg") && s.ends_with("</svg>"));
            assert!(s.contains("<path") || s.contains("<rect") || s.contains("<circle"));
            assert_eq!(Icon::from_path(icon.path()), Some(icon));
        }
    }

    #[test]
    fn unknown_paths_are_not_icons() {
        assert_eq!(Icon::from_path("icons/nope.svg"), None);
        assert_eq!(Icon::from_path("brush.svg"), None);
    }
}
