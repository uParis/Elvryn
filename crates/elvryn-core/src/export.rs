//! Export du dessin entier, 24 unités de marge autour, sur la couleur du fond :
//!
//! - PNG, comme `exportPNG()` de la version web : échelle 2, côté le plus long limité à 4000 px ;
//! - SVG et PDF : les traits restent des tracés, nets à toutes les tailles et modifiables dans un
//!   logiciel de dessin vectoriel. Une unité du monde vaut un pixel en SVG, un point en PDF.
//!
//! Les trois sorties partagent la même forme de chaque trait ([`Shape`]) : bouts et jointures
//! ronds, comme le canevas du navigateur, et les traits lissés passent par le milieu des points.

use std::fmt::Write as _;

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

use crate::doc::{Kind, Obj, ObjRef, Rgb, parse_hex, union};

pub const PAD: f64 = 24.0;
pub const SCALE: f64 = 2.0;
pub const MAX_SIDE: f64 = 4000.0;
/// Le plus grand côté de page que les lecteurs PDF acceptent (200 pouces).
const PDF_MAX: f64 = 14_400.0;

/// Les formats d'export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Svg,
    Pdf,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::Png, Format::Svg, Format::Pdf];

    pub fn ext(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Svg => "svg",
            Format::Pdf => "pdf",
        }
    }

    /// Le format d'après l'extension d'un nom de fichier, sans tenir compte de la casse.
    pub fn from_ext(ext: &str) -> Option<Format> {
        Format::ALL
            .into_iter()
            .find(|f| f.ext().eq_ignore_ascii_case(ext))
    }
}

/// Le fichier exporté, ou rien si le dessin est vide.
pub fn export(objs: &[ObjRef], bg: &str, format: Format) -> Option<Result<Vec<u8>, String>> {
    match format {
        Format::Png => render(objs, bg).map(|p| p.encode_png().map_err(|e| e.to_string())),
        Format::Svg => svg(objs, bg).map(|s| Ok(s.into_bytes())),
        Format::Pdf => pdf(objs, bg).map(Ok),
    }
}

/// Le cadre de l'export : le coin haut gauche dans le monde, la largeur et la hauteur.
fn frame(objs: &[ObjRef]) -> Option<(f64, f64, f64, f64)> {
    let [x0, y0, x1, y1] = union(objs.iter().map(|o| o.borrow().bbox()))?;
    Some((x0 - PAD, y0 - PAD, x1 - x0 + PAD * 2.0, y1 - y0 + PAD * 2.0))
}

// ------------------------------------------------------------------ forme d'un trait

/// Un ordre de tracé, en coordonnées du monde.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cmd {
    Move(f64, f64),
    Line(f64, f64),
    /// Courbe quadratique : point de contrôle, puis point d'arrivée.
    Quad(f64, f64, f64, f64),
    Close,
}

/// Ce qu'un trait devient à l'export.
#[derive(Clone, Debug, PartialEq)]
enum Shape {
    /// Un trait de pinceau d'un seul point : un disque plein.
    Dot { x: f64, y: f64, r: f64 },
    /// Un tracé épaissi.
    Path(Vec<Cmd>),
    /// Une ellipse épaissie, inscrite dans ce rectangle.
    Oval { l: f64, t: f64, r: f64, b: f64 },
}

fn shape(o: &Obj) -> Option<Shape> {
    let n = o.p.len() / 2;
    let at = |i: usize| (o.p[2 * i], o.p[2 * i + 1]);
    let corners = || {
        let ((ax, ay), (bx, by)) = (at(0), at(1));
        (ax.min(bx), ay.min(by), ax.max(bx), ay.max(by))
    };
    Some(match o.kind {
        Kind::Brush if n == 1 => {
            let (x, y) = at(0);
            Shape::Dot {
                x,
                y,
                r: o.size / 2.0,
            }
        }
        Kind::Brush if n > 1 => {
            let (x, y) = at(0);
            let mut cmds = vec![Cmd::Move(x, y)];
            if o.smooth && n > 2 {
                for i in 1..n - 1 {
                    let ((cx, cy), (nx, ny)) = (at(i), at(i + 1));
                    cmds.push(Cmd::Quad(cx, cy, (cx + nx) / 2.0, (cy + ny) / 2.0));
                }
                let (x, y) = at(n - 1);
                cmds.push(Cmd::Line(x, y));
            } else {
                cmds.extend((1..n).map(|i| {
                    let (x, y) = at(i);
                    Cmd::Line(x, y)
                }));
            }
            Shape::Path(cmds)
        }
        Kind::Line if n >= 2 => {
            let ((ax, ay), (bx, by)) = (at(0), at(1));
            Shape::Path(vec![Cmd::Move(ax, ay), Cmd::Line(bx, by)])
        }
        Kind::Rect if n >= 2 => {
            let (l, t, r, b) = corners();
            Shape::Path(vec![
                Cmd::Move(l, t),
                Cmd::Line(r, t),
                Cmd::Line(r, b),
                Cmd::Line(l, b),
                Cmd::Close,
            ])
        }
        Kind::Ellipse if n >= 2 => {
            let (l, t, r, b) = corners();
            if r > l && b > t {
                Shape::Oval { l, t, r, b }
            } else {
                // une ellipse aplatie n'est plus qu'un trait
                Shape::Path(vec![Cmd::Move(l, t), Cmd::Line(r, b)])
            }
        }
        _ => return None,
    })
}

// ------------------------------------------------------------------ PNG

/// L'image du dessin, ou rien s'il est vide.
pub fn render(objs: &[ObjRef], bg: &str) -> Option<Pixmap> {
    let (ox, oy, w, h) = frame(objs)?;
    let k = SCALE.min(MAX_SIDE / w.max(h));
    let size = |v: f64| ((v * k).round() as u32).max(1);
    let mut pixmap = Pixmap::new(size(w), size(h))?;
    let bg = parse_hex(bg).unwrap_or_default();
    pixmap.fill(Color::from_rgba8(bg.r, bg.g, bg.b, 255));
    let tf = Transform::from_row(
        k as f32,
        0.0,
        0.0,
        k as f32,
        (-ox * k) as f32,
        (-oy * k) as f32,
    );
    for o in objs {
        draw(&mut pixmap, &o.borrow(), tf);
    }
    Some(pixmap)
}

fn draw(pixmap: &mut Pixmap, o: &Obj, tf: Transform) {
    let Some(shape) = shape(o) else { return };
    let c = o.rgb();
    let mut paint = Paint::default();
    paint.set_color_rgba8(c.r, c.g, c.b, 255);
    paint.anti_alias = true;
    let f = |v: f64| v as f32;
    let mut pb = PathBuilder::new();
    match shape {
        Shape::Dot { x, y, r } => {
            if let Some(dot) = PathBuilder::from_circle(f(x), f(y), f(r)) {
                pixmap.fill_path(&dot, &paint, FillRule::Winding, tf, None);
            }
            return;
        }
        Shape::Path(cmds) => {
            for cmd in cmds {
                match cmd {
                    Cmd::Move(x, y) => pb.move_to(f(x), f(y)),
                    Cmd::Line(x, y) => pb.line_to(f(x), f(y)),
                    Cmd::Quad(cx, cy, x, y) => pb.quad_to(f(cx), f(cy), f(x), f(y)),
                    Cmd::Close => pb.close(),
                }
            }
        }
        Shape::Oval { l, t, r, b } => {
            if let Some(oval) = Rect::from_ltrb(f(l), f(t), f(r), f(b)) {
                pb.push_oval(oval);
            }
        }
    }
    let stroke = Stroke {
        width: o.size as f32,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    if let Some(path) = pb.finish() {
        pixmap.stroke_path(&path, &paint, &stroke, tf, None);
    }
}

// ------------------------------------------------------------------ SVG

/// Un nombre court : deux décimales au plus, sans zéros inutiles.
fn num(v: f64) -> String {
    fixed(v, 2)
}

/// Un nombre à `d` décimales au plus, sans zéros inutiles.
fn fixed(v: f64, d: usize) -> String {
    let s = format!("{v:.d$}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// Le dessin en SVG, ou rien s'il est vide.
pub fn svg(objs: &[ObjRef], bg: &str) -> Option<String> {
    let (ox, oy, w, h) = frame(objs)?;
    let bg = parse_hex(bg).unwrap_or_default().to_hex();
    let mut out = String::new();
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"{ox} {oy} {w} {h}\">\n\
         <rect x=\"{ox}\" y=\"{oy}\" width=\"{w}\" height=\"{h}\" fill=\"{bg}\"/>\n\
         <g fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n",
        ox = num(ox),
        oy = num(oy),
        w = num(w),
        h = num(h),
    );
    for o in objs {
        let o = o.borrow();
        let Some(shape) = shape(&o) else { continue };
        let (color, width) = (o.rgb().to_hex(), num(o.size));
        let _ = match shape {
            Shape::Dot { x, y, r } => writeln!(
                out,
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{color}\"/>",
                num(x),
                num(y),
                num(r)
            ),
            Shape::Path(cmds) => {
                let mut d = String::new();
                for cmd in cmds {
                    let _ = match cmd {
                        Cmd::Move(x, y) => write!(d, "M{} {}", num(x), num(y)),
                        Cmd::Line(x, y) => write!(d, "L{} {}", num(x), num(y)),
                        Cmd::Quad(cx, cy, x, y) => {
                            write!(d, "Q{} {} {} {}", num(cx), num(cy), num(x), num(y))
                        }
                        Cmd::Close => write!(d, "Z"),
                    };
                }
                writeln!(
                    out,
                    "<path d=\"{d}\" stroke=\"{color}\" stroke-width=\"{width}\"/>"
                )
            }
            Shape::Oval { l, t, r, b } => writeln!(
                out,
                "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" stroke=\"{color}\" stroke-width=\"{width}\"/>",
                num((l + r) / 2.0),
                num((t + b) / 2.0),
                num((r - l) / 2.0),
                num((b - t) / 2.0)
            ),
        };
    }
    out.push_str("</g>\n</svg>\n");
    Some(out)
}

// ------------------------------------------------------------------ PDF

/// Un quart d'ellipse en courbe de Bézier cubique : la constante habituelle.
const KAPPA: f64 = 0.552_284_749_8;

/// Une ellipse en quatre courbes cubiques, fermée.
fn ellipse_ops(out: &mut String, cx: f64, cy: f64, rx: f64, ry: f64) {
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    let p = |v: f64| num(v);
    let _ = writeln!(out, "{} {} m", p(cx + rx), p(cy));
    for (x1, y1, x2, y2, x3, y3) in [
        (cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry),
        (cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy),
        (cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry),
        (cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy),
    ] {
        let _ = writeln!(
            out,
            "{} {} {} {} {} {} c",
            p(x1),
            p(y1),
            p(x2),
            p(y2),
            p(x3),
            p(y3)
        );
    }
    out.push_str("h\n");
}

fn rgb_ops(c: Rgb) -> String {
    let f = |v: u8| num(v as f64 / 255.0);
    format!("{} {} {}", f(c.r), f(c.g), f(c.b))
}

/// Le dessin en PDF d'une page, à la taille du dessin, ou rien s'il est vide.
pub fn pdf(objs: &[ObjRef], bg: &str) -> Option<Vec<u8>> {
    let (ox, oy, w, h) = frame(objs)?;
    // un très grand dessin est réduit pour tenir dans la plus grande page possible
    let k = (PDF_MAX / w.max(h)).min(1.0);
    let (pw, ph) = (w * k, h * k);
    let bg = parse_hex(bg).unwrap_or_default();

    // le contenu de la page : le fond, puis les traits dans le repère du monde (y vers le bas)
    let mut s = String::new();
    let _ = writeln!(s, "{} rg 0 0 {} {} re f", rgb_ops(bg), num(pw), num(ph));
    let _ = writeln!(
        s,
        "{} 0 0 {} {} {} cm",
        // l'échelle d'un très grand dessin garde ses décimales : arrondie, il déborderait
        fixed(k, 6),
        fixed(-k, 6),
        num(-ox * k),
        num(ph + oy * k)
    );
    s.push_str("1 J 1 j\n");
    for o in objs {
        let o = o.borrow();
        let Some(shape) = shape(&o) else { continue };
        let color = rgb_ops(o.rgb());
        match shape {
            Shape::Dot { x, y, r } => {
                let _ = writeln!(s, "{color} rg");
                ellipse_ops(&mut s, x, y, r, r);
                s.push_str("f\n");
            }
            Shape::Path(cmds) => {
                let _ = writeln!(s, "{color} RG {} w", num(o.size));
                // une quadratique devient une cubique : PDF n'a que celles-là
                let mut cur = (0.0, 0.0);
                for cmd in cmds {
                    match cmd {
                        Cmd::Move(x, y) => {
                            let _ = writeln!(s, "{} {} m", num(x), num(y));
                            cur = (x, y);
                        }
                        Cmd::Line(x, y) => {
                            let _ = writeln!(s, "{} {} l", num(x), num(y));
                            cur = (x, y);
                        }
                        Cmd::Quad(cx, cy, x, y) => {
                            let c1 = (
                                cur.0 + 2.0 / 3.0 * (cx - cur.0),
                                cur.1 + 2.0 / 3.0 * (cy - cur.1),
                            );
                            let c2 = (x + 2.0 / 3.0 * (cx - x), y + 2.0 / 3.0 * (cy - y));
                            let _ = writeln!(
                                s,
                                "{} {} {} {} {} {} c",
                                num(c1.0),
                                num(c1.1),
                                num(c2.0),
                                num(c2.1),
                                num(x),
                                num(y)
                            );
                            cur = (x, y);
                        }
                        Cmd::Close => s.push_str("h\n"),
                    }
                }
                s.push_str("S\n");
            }
            Shape::Oval { l, t, r, b } => {
                let _ = writeln!(s, "{color} RG {} w", num(o.size));
                ellipse_ops(
                    &mut s,
                    (l + r) / 2.0,
                    (t + b) / 2.0,
                    (r - l) / 2.0,
                    (b - t) / 2.0,
                );
                s.push_str("S\n");
            }
        }
    }

    // le fichier : quatre objets et la table de leurs positions
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << >> /Contents 4 0 R >>",
            num(pw),
            num(ph)
        ),
        format!("<< /Length {} >>\nstream\n{s}endstream", s.len()),
    ];
    let mut offsets = Vec::new();
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{body}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for off in offsets {
        let _ = writeln!(table, "{off:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    );
    out.extend_from_slice(table.as_bytes());
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::Doc;

    fn line(doc: &mut Doc, color: &str, p: [f64; 4]) -> ObjRef {
        doc.mk(Kind::Line, color, 4.0, false, p.to_vec())
    }

    fn rgb(pm: &Pixmap, x: u32, y: u32) -> (u8, u8, u8) {
        let c = pm.pixel(x, y).unwrap();
        (c.red(), c.green(), c.blue())
    }

    #[test]
    fn an_empty_drawing_has_no_image() {
        assert!(render(&[], "#202124").is_none());
        for f in Format::ALL {
            assert!(export(&[], "#202124", f).is_none());
        }
    }

    #[test]
    fn formats_are_found_by_extension() {
        assert_eq!(Format::from_ext("SVG"), Some(Format::Svg));
        assert_eq!(Format::from_ext("pdf"), Some(Format::Pdf));
        assert_eq!(Format::from_ext("dessin"), None);
    }

    #[test]
    fn the_image_frames_the_drawing_with_a_margin_at_twice_the_scale() {
        let mut doc = Doc::new();
        let o = line(&mut doc, "#e5484d", [0.0, 0.0, 100.0, 0.0]);
        let pm = render(&[o], "#f6f1e4").unwrap();
        // boîte [-2, -2, 102, 2] plus 24 de marge de chaque côté, le tout × 2
        assert_eq!((pm.width(), pm.height()), (304, 104));
        assert_eq!(rgb(&pm, 152, 52), (0xe5, 0x48, 0x4d));
        assert_eq!(rgb(&pm, 3, 3), (0xf6, 0xf1, 0xe4));
    }

    #[test]
    fn the_longest_side_stays_under_4000_pixels() {
        let mut doc = Doc::new();
        let o = line(&mut doc, "#e5484d", [0.0, 0.0, 10_000.0, 500.0]);
        let pm = render(&[o], "#202124").unwrap();
        assert_eq!(pm.width(), 4000);
        assert!(pm.height() < 4000);
    }

    #[test]
    fn strokes_keep_their_order() {
        let mut doc = Doc::new();
        let a = line(&mut doc, "#e5484d", [0.0, 0.0, 100.0, 0.0]);
        let b = line(&mut doc, "#3b82f6", [50.0, -50.0, 50.0, 50.0]);
        let pm = render(&[a, b], "#202124").unwrap();
        // le croisement prend la couleur du trait du dessus
        let (x, y) = (
            ((24.0 + 2.0 + 50.0) * 2.0) as u32,
            ((24.0 + 52.0) * 2.0) as u32,
        );
        assert_eq!(rgb(&pm, x, y), (0x3b, 0x82, 0xf6));
    }

    #[test]
    fn numbers_are_written_short() {
        assert_eq!(num(12.0), "12");
        assert_eq!(num(-0.001), "0");
        assert_eq!(num(1.256), "1.26");
        assert_eq!(num(0.5), "0.5");
    }

    #[test]
    fn the_svg_keeps_strokes_as_paths_on_the_background() {
        let mut doc = Doc::new();
        let l = line(&mut doc, "#E5484D", [0.0, 0.0, 100.0, 0.0]);
        let b = doc.mk(
            Kind::Brush,
            "#3b82f6",
            6.0,
            true,
            vec![0.0, 0.0, 10.0, 10.0, 20.0, 0.0, 30.0, 10.0],
        );
        let e = doc.mk(
            Kind::Ellipse,
            "#22c55e",
            2.0,
            false,
            vec![0.0, 0.0, 40.0, 20.0],
        );
        let dot = doc.mk(Kind::Brush, "#000000", 8.0, false, vec![5.0, 5.0]);
        let svg = svg(&[l, b, e, dot], "#f6f1e4").unwrap();
        assert!(svg.contains("viewBox=\"-27 -27 153 72\""), "{svg}");
        assert!(
            svg.contains(
                "<rect x=\"-27\" y=\"-27\" width=\"153\" height=\"72\" fill=\"#f6f1e4\"/>"
            )
        );
        assert!(svg.contains("<path d=\"M0 0L100 0\" stroke=\"#e5484d\" stroke-width=\"4\"/>"));
        // le trait lissé passe par le milieu des points
        assert!(svg.contains("M0 0Q10 10 15 5Q20 0 25 5L30 10"), "{svg}");
        assert!(svg.contains("<ellipse cx=\"20\" cy=\"10\" rx=\"20\" ry=\"10\""));
        assert!(svg.contains("<circle cx=\"5\" cy=\"5\" r=\"4\" fill=\"#000000\"/>"));
        assert!(svg.trim_end().ends_with("</svg>"));
    }

    #[test]
    fn the_pdf_is_a_well_formed_single_page() {
        let mut doc = Doc::new();
        let l = line(&mut doc, "#e5484d", [0.0, 0.0, 100.0, 0.0]);
        let b = doc.mk(
            Kind::Brush,
            "#3b82f6",
            6.0,
            true,
            vec![0.0, 0.0, 10.0, 10.0, 20.0, 0.0],
        );
        let pdf = pdf(&[l, b], "#202124").unwrap();
        let text = String::from_utf8_lossy(&pdf).into_owned();
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.trim_end().ends_with("%%EOF"));
        assert!(text.contains("/MediaBox [0 0 153 64]"), "{text}");
        // le monde est retourné : y vers le bas, comme à l'écran
        assert!(text.contains("1 0 0 -1 27 37 cm"), "{text}");
        assert!(
            text.contains("0.9 0.28 0.3 RG 4 w\n0 0 m\n100 0 l\nS"),
            "{text}"
        );
        assert!(
            text.contains(" c\n"),
            "la courbe lissée devient une cubique"
        );
        // chaque objet est bien à la position que la table annonce, en octets
        let find = |needle: &[u8]| pdf.windows(needle.len()).rposition(|w| w == needle);
        let xref = find(
            b"
xref
",
        )
        .unwrap()
            + 1;
        let tail = String::from_utf8(pdf[xref..].to_vec()).unwrap();
        let start: usize = tail.lines().rev().nth(1).unwrap().parse().unwrap();
        assert_eq!(start, xref);
        for (i, line) in tail.lines().skip(3).take(4).enumerate() {
            let off: usize = line[..10].parse().unwrap();
            let obj = format!("{} 0 obj", i + 1);
            assert!(pdf[off..].starts_with(obj.as_bytes()), "objet {}", i + 1);
            assert_eq!(line.len() + 1, 20, "une entrée de la table fait 20 octets");
        }
    }

    #[test]
    fn a_huge_drawing_fits_the_largest_pdf_page() {
        let mut doc = Doc::new();
        let o = line(&mut doc, "#e5484d", [0.0, 0.0, 50_000.0, 10.0]);
        let text = String::from_utf8_lossy(&pdf(&[o], "#202124").unwrap()).into_owned();
        assert!(text.contains("/MediaBox [0 0 14400 "), "{text}");
        // 14400 / (50 000 + 2 × 24 + 4) : l'échelle n'est pas arrondie au centième
        assert!(text.contains("0.287701 0 0 -0.287701 "), "{text}");
    }

    #[test]
    fn strokes_without_points_do_not_break_exports() {
        let mut doc = Doc::new();
        let empty = doc.mk(Kind::Brush, "#e5484d", 4.0, false, Vec::new());
        assert!(export(std::slice::from_ref(&empty), "#202124", Format::Svg).is_none());
        let l = line(&mut doc, "#e5484d", [0.0, 0.0, 100.0, 0.0]);
        let svg = svg(&[empty, l], "#202124").unwrap();
        assert!(svg.contains("viewBox=\"-26 -26 152 52\""), "{svg}");
        assert!(!svg.contains("inf") && !svg.contains("NaN"));
    }
}
