//! Barre de titre dessinée par l'application, à la manière de macOS : trois pastilles en haut à
//! gauche, le titre au centre. Elle remplace celle de Windows (la fenêtre n'a plus de
//! décorations), et garde ses gestes : glisser pour déplacer, double-clic pour agrandir,
//! bords et angles pour redimensionner. Ces gestes passent par Windows lui-même, ce qui
//! conserve l'aimantation des fenêtres (Snap).

use eframe::egui::{
    Align2, Color32, Context, CursorIcon, FontId, Id, PointerButton, Pos2, Rect, Sense, Shape,
    Stroke, Ui, ViewportCommand, pos2, vec2, viewport::ResizeDirection,
};

/// Hauteur de la barre, en points.
pub const HEIGHT: f32 = 34.0;
/// Diamètre d'une pastille et écart entre deux, comme sur macOS.
const DOT: f32 = 12.0;
const GAP: f32 = 8.0;
const LEFT: f32 = 13.0;
/// Épaisseur de la bande qui redimensionne, et des angles.
const EDGE: f32 = 5.0;
const CORNER: f32 = 12.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Light {
    Close,
    Minimize,
    Zoom,
}

impl Light {
    const ALL: [Light; 3] = [Light::Close, Light::Minimize, Light::Zoom];

    /// Couleur de la pastille, de son liseré, et de son symbole.
    fn colors(self) -> (Color32, Color32, Color32) {
        match self {
            Light::Close => (rgb(0xff5f57), rgb(0xe0443e), rgb(0x4d0000)),
            Light::Minimize => (rgb(0xfebc2e), rgb(0xdea123), rgb(0x995700)),
            Light::Zoom => (rgb(0x28c840), rgb(0x1aab29), rgb(0x006500)),
        }
    }
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn darker(c: Color32) -> Color32 {
    let d = |v: u8| (v as f32 * 0.82).round() as u8;
    Color32::from_rgb(d(c.r()), d(c.g()), d(c.b()))
}

pub fn maximized(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

fn fullscreen(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
}

/// La barre n'a pas lieu d'être en plein écran.
pub fn visible(ctx: &Context) -> bool {
    !fullscreen(ctx)
}

/// Dessine la barre dans `ui`, qui occupe toute sa hauteur.
pub fn show(ui: &mut Ui, title: &str) {
    let ctx = ui.ctx().clone();
    let rect = ui.max_rect();
    let max = maximized(&ctx);

    // le fond : glisser déplace la fenêtre, double-cliquer l'agrandit ou la restaure
    let bar = ui.interact(rect, Id::unique("barre-titre"), Sense::click_and_drag());
    let on_edge = ctx
        .input(|i| i.pointer.press_origin())
        .is_some_and(|p| resize_direction(&ctx, p).is_some());
    if bar.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
    } else if bar.drag_started_by(PointerButton::Primary) && !on_edge {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }

    // le titre, centré, raccourci s'il touche les pastilles
    let v = ui.visuals();
    let room = rect.width() - 2.0 * (LEFT + 3.0 * DOT + 2.0 * GAP + 16.0);
    let font = FontId::proportional(12.5);
    let mut text = title.to_owned();
    while !text.is_empty() && text_width(ui, &text, &font) > room {
        text.pop();
        while text.ends_with(' ') {
            text.pop();
        }
        if text.is_empty() {
            break;
        }
        text.push('…');
        if text_width(ui, &text, &font) <= room {
            break;
        }
        text.pop();
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font,
        v.weak_text_color(),
    );

    // les pastilles : en couleur dès que la souris approche du groupe, même fenêtre inactive
    let y = rect.center().y;
    let first = rect.left() + LEFT + DOT / 2.0;
    let group = Rect::from_min_max(
        pos2(rect.left() + LEFT - 4.0, y - DOT / 2.0 - 4.0),
        pos2(
            first + 2.0 * (DOT + GAP) + DOT / 2.0 + 4.0,
            y + DOT / 2.0 + 4.0,
        ),
    );
    let near = ui.rect_contains_pointer(group);
    let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
    let idle = if v.dark_mode {
        Color32::from_rgb(0x4a, 0x4b, 0x50)
    } else {
        Color32::from_rgb(0xcf, 0xd0, 0xd4)
    };
    for (i, light) in Light::ALL.into_iter().enumerate() {
        let c = pos2(first + i as f32 * (DOT + GAP), y);
        let hit = Rect::from_center_size(c, vec2(DOT + GAP, DOT + 8.0));
        let resp = ui.interact(hit, Id::unique(("pastille", i)), Sense::CLICK);
        let (fill, rim, glyph) = light.colors();
        let (fill, rim) = if focused || near {
            if resp.is_pointer_button_down_on() {
                (darker(fill), darker(rim))
            } else {
                (fill, rim)
            }
        } else {
            (idle, darker(idle))
        };
        let p = ui.painter();
        p.circle_filled(c, DOT / 2.0, fill);
        p.circle_stroke(c, DOT / 2.0 - 0.25, Stroke::new(0.5, rim));
        // le symbole ne paraît que sur la pastille survolée
        if resp.hovered() || resp.is_pointer_button_down_on() {
            draw_glyph(ui, light, c, glyph, max);
        }
        if resp.clicked() {
            ctx.send_viewport_cmd(match light {
                Light::Close => ViewportCommand::Close,
                Light::Minimize => ViewportCommand::Minimized(true),
                Light::Zoom => ViewportCommand::Maximized(!max),
            });
        }
    }
}

fn text_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x
}

/// × pour fermer, − pour réduire, deux flèches pour agrandir (ou rentrantes pour restaurer).
fn draw_glyph(ui: &Ui, light: Light, c: Pos2, color: Color32, maximized: bool) {
    let p = ui.painter();
    let s = Stroke::new(1.3, color);
    match light {
        Light::Close => {
            let d = 2.6;
            p.line_segment([c + vec2(-d, -d), c + vec2(d, d)], s);
            p.line_segment([c + vec2(-d, d), c + vec2(d, -d)], s);
        }
        Light::Minimize => {
            p.line_segment([c + vec2(-3.4, 0.0), c + vec2(3.4, 0.0)], s);
        }
        Light::Zoom => {
            // deux triangles dont l'angle droit pointe vers les coins pour agrandir, vers le
            // centre pour restaurer : `a` place l'angle droit, `l` donne la longueur des côtés
            let (a, l) = if maximized { (0.9, 3.0) } else { (-3.0, 3.4) };
            let tri = |sx: f32| {
                let o = c + vec2(sx * a, sx * a);
                vec![o, o + vec2(sx * l, 0.0), o + vec2(0.0, sx * l)]
            };
            for sx in [1.0, -1.0] {
                p.add(Shape::convex_polygon(tri(sx), color, Stroke::NONE));
            }
        }
    }
}

/// Le bord ou l'angle de la fenêtre sous le pointeur, quand on peut la redimensionner.
pub fn resize_direction(ctx: &Context, pos: Pos2) -> Option<ResizeDirection> {
    if maximized(ctx) || fullscreen(ctx) {
        return None;
    }
    let r = ctx.content_rect();
    let (l, rt, t, b) = (
        pos.x - r.left(),
        r.right() - pos.x,
        pos.y - r.top(),
        r.bottom() - pos.y,
    );
    let (west, east, north, south) = (l < EDGE, rt < EDGE, t < EDGE, b < EDGE);
    if !(west || east || north || south) {
        return None;
    }
    let (wc, ec, nc, sc) = (l < CORNER, rt < CORNER, t < CORNER, b < CORNER);
    Some(if (north && wc) || (west && nc) {
        ResizeDirection::NorthWest
    } else if (north && ec) || (east && nc) {
        ResizeDirection::NorthEast
    } else if (south && wc) || (west && sc) {
        ResizeDirection::SouthWest
    } else if (south && ec) || (east && sc) {
        ResizeDirection::SouthEast
    } else if north {
        ResizeDirection::North
    } else if south {
        ResizeDirection::South
    } else if west {
        ResizeDirection::West
    } else {
        ResizeDirection::East
    })
}

/// Bords et angles : le bon curseur au survol, et Windows prend la main à l'appui.
/// À appeler après le reste de l'interface, pour que ce curseur l'emporte.
pub fn resize_edges(ctx: &Context) {
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let Some(dir) = resize_direction(ctx, pos) else {
        return;
    };
    ctx.set_cursor_icon(match dir {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
    });
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}
