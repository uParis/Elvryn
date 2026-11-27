//! Le format `.dessin` : le JSON de `serial()` et `load()` de la version web.
//!
//! L'écriture reproduit `JSON.stringify` à l'octet près ; la lecture valide comme `load()` :
//! type inconnu ignoré, couleur `#rrggbb` ou blanc, épaisseur entre 1 et 64, zoom entre 0,08 et 16.

use std::fmt;

use serde_json::Value;

use super::{DEFAULT_INK, Kind, ObjRef, parse_hex};
use crate::camera::{Camera, ZOOM_MAX, ZOOM_MIN};
use crate::num::{js_number, js_round, string_to_number, to_fixed};

/// Épaisseur maximale acceptée à la lecture.
pub const MAX_SIZE: f64 = 64.0;

/// Un trait lu dans un fichier, avant d'entrer dans le dessin.
#[derive(Debug, PartialEq)]
pub struct Item {
    pub kind: Kind,
    pub color: String,
    pub size: f64,
    pub smooth: bool,
    pub p: Vec<f64>,
}

#[derive(Debug, PartialEq)]
pub struct Sketch {
    pub items: Vec<Item>,
    /// Absente du fichier : la vue ne bouge pas.
    pub cam: Option<Camera>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct NotASketch;

impl fmt::Display for NotASketch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // le message affiché vient de l'application, dans sa langue
        f.write_str("not a sketch")
    }
}

/// Écrit le dessin comme `JSON.stringify(serial())`.
pub fn write(objs: &[ObjRef], cam: &Camera, bg: &str) -> String {
    let points: usize = objs.iter().map(|o| o.borrow().p.len()).sum();
    let mut out = String::with_capacity(96 + objs.len() * 48 + points * 8);
    out.push_str("{\"v\":1,\"bg\":");
    out.push_str(&json_string(bg));
    out.push_str(",\"cam\":{\"x\":");
    out.push_str(&js_number(js_round(cam.x)));
    out.push_str(",\"y\":");
    out.push_str(&js_number(js_round(cam.y)));
    out.push_str(",\"z\":");
    out.push_str(&js_number(to_fixed(cam.z, 3)));
    out.push_str("},\"o\":[");
    for (i, o) in objs.iter().enumerate() {
        let o = o.borrow();
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"t\":\"");
        out.push_str(o.kind.code());
        out.push_str("\",\"c\":");
        out.push_str(&json_string(o.color()));
        out.push_str(",\"s\":");
        out.push_str(&js_number(o.size));
        if o.smooth {
            out.push_str(",\"sm\":1");
        }
        out.push_str(",\"p\":[");
        for (j, v) in o.p.iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            out.push_str(&js_number(*v));
        }
        out.push_str("]}");
    }
    out.push_str("]}");
    out
}

fn json_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

/// Lit un fichier comme `load(JSON.parse(texte))`.
pub fn read(text: &str) -> Result<Sketch, NotASketch> {
    let data: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| NotASketch)?;
    if data.is_null() {
        return Err(NotASketch);
    }
    let list: &[Value] = match data.get("o") {
        None => &[],
        Some(v) if !truthy(v) => &[],
        Some(Value::Array(a)) => a,
        // `forEach` n'existe pas sur autre chose qu'un tableau : la version web refuse le fichier
        Some(_) => return Err(NotASketch),
    };
    let mut items = Vec::new();
    for o in list {
        if o.is_null() {
            return Err(NotASketch);
        }
        let Some(kind) = o.get("t").and_then(Value::as_str).and_then(Kind::from_code) else {
            continue;
        };
        let Some(Value::Array(p)) = o.get("p") else {
            continue;
        };
        let color = o
            .get("c")
            .and_then(Value::as_str)
            .filter(|c| parse_hex(c).is_some())
            .unwrap_or(DEFAULT_INK);
        items.push(Item {
            kind,
            color: color.to_owned(),
            size: or(to_number(o.get("s")), 4.0).clamp(1.0, MAX_SIZE),
            smooth: o.get("sm").is_some_and(truthy),
            p: p.iter()
                .map(|v| to_number(Some(v)))
                .filter(|v| v.is_finite())
                .collect(),
        });
    }
    let cam = data.get("cam").filter(|c| truthy(c)).map(|c| Camera {
        x: or(to_number(c.get("x")), 0.0),
        y: or(to_number(c.get("y")), 0.0),
        z: or(to_number(c.get("z")), 1.0).clamp(ZOOM_MIN, ZOOM_MAX),
    });
    Ok(Sketch { items, cam })
}

/// `v || repli` pour un nombre : 0 et NaN prennent le repli.
fn or(v: f64, fallback: f64) -> f64 {
    if v == 0.0 || v.is_nan() { fallback } else { v }
}

/// `+v` en JavaScript ; une valeur absente vaut NaN.
fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => string_to_number(s),
        // un tableau devient la chaîne de ses éléments : [] → "" → 0, [8] → "8" → 8
        Some(Value::Array(a)) => match a.as_slice() {
            [] => 0.0,
            [Value::Bool(_)] => f64::NAN,
            [one] => to_number(Some(one)),
            _ => f64::NAN,
        },
        Some(Value::Object(_)) => f64::NAN,
    }
}

/// `!!v` en JavaScript.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;

    const SKETCH: &str = include_str!("../../tests/fixtures/croquis.dessin");
    const MESSY: &str = include_str!("../../tests/fixtures/desordre.json");
    const MESSY_EXPECTED: &str = include_str!("../../tests/fixtures/desordre.attendu.dessin");

    fn reload(text: &str, bg: &str) -> String {
        let mut ed = Editor::new();
        ed.load(read(text).expect("fichier lisible"));
        write(&ed.doc.objs, &ed.cam, bg)
    }

    #[test]
    fn a_web_sketch_round_trips_byte_for_byte() {
        assert_eq!(reload(SKETCH, "#202124"), SKETCH);
    }

    #[test]
    fn a_damaged_file_is_cleaned_like_the_web_version() {
        assert_eq!(reload(MESSY, "#f6f1e4"), MESSY_EXPECTED);
    }

    #[test]
    fn a_sketch_drawn_here_is_written_like_the_web_version() {
        let mut ed = Editor::new();
        let o = ed.doc.mk(
            Kind::Brush,
            "#e5484d",
            4.0,
            true,
            vec![10.5, 20.0, 11.2, 21.4],
        );
        ed.doc.objs.push(o);
        let o = ed.doc.mk(
            Kind::Rect,
            "#e5484d",
            4.0,
            false,
            vec![0.0, 0.0, 120.0, 80.0],
        );
        ed.doc.objs.push(o);
        ed.cam = Camera {
            x: -0.4,
            y: 2.5,
            z: 1.0,
        };
        assert_eq!(
            write(&ed.doc.objs, &ed.cam, "#202124"),
            r##"{"v":1,"bg":"#202124","cam":{"x":0,"y":3,"z":1},"o":[{"t":"b","c":"#e5484d","s":4,"sm":1,"p":[10.5,20,11.2,21.4]},{"t":"r","c":"#e5484d","s":4,"p":[0,0,120,80]}]}"##
        );
    }

    #[test]
    fn what_is_not_a_sketch_is_refused() {
        assert_eq!(read("pas du json"), Err(NotASketch));
        assert_eq!(read("null"), Err(NotASketch));
        assert_eq!(read(r#"{"o":{"t":"b"}}"#), Err(NotASketch));
        assert_eq!(read(r#"{"o":[null]}"#), Err(NotASketch));
    }

    #[test]
    fn an_empty_or_odd_file_opens_empty() {
        let s = read(r#"{"v":1}"#).unwrap();
        assert!(s.items.is_empty() && s.cam.is_none());
        assert!(read("[1,2]").unwrap().items.is_empty());
        assert!(read("\u{feff}{\"o\":[]}").is_ok());
    }

    #[test]
    fn camera_values_are_validated() {
        let s = read(r#"{"cam":{"x":"a","z":0.001}}"#).unwrap();
        assert_eq!(
            s.cam,
            Some(Camera {
                x: 0.0,
                y: 0.0,
                z: ZOOM_MIN
            })
        );
        let s = read(r#"{"cam":5}"#).unwrap();
        assert_eq!(s.cam, Some(Camera::default()));
    }
}
