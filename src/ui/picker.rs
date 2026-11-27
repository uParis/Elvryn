//! Sélecteur de couleur libre : un carré de nuances, une bande de teintes, le code `#rrggbb`.

use eframe::egui::{
    self, Color32, CornerRadius, Id, Mesh, Rect, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui,
    ecolor::Hsva, pos2, vec2,
};

use super::palette;
use super::theme::RADIUS;

const WIDTH: f32 = 184.0;
const SQUARE: f32 = 128.0;
const STRIP: f32 = 14.0;

/// Ce qui se garde entre deux images : la teinte survit quand la couleur passe au gris.
#[derive(Clone)]
struct State {
    hsv: [f32; 3],
    shown: Color32,
    text: String,
}

pub fn show(ui: &mut Ui, id: Id, current: Color32) -> Option<Color32> {
    let mut st = ui
        .data(|d| d.get_temp::<State>(id))
        .filter(|s| s.shown == current)
        .unwrap_or_else(|| {
            let h = Hsva::from_srgb([current.r(), current.g(), current.b()]);
            State {
                hsv: [h.h, h.s, h.v],
                shown: current,
                text: palette::hex(current),
            }
        });
    let mut changed = false;
    ui.spacing_mut().item_spacing.y = 8.0;

    // le carré : saturation de gauche à droite, luminosité de haut en bas
    let (sq, resp) = ui.allocate_exact_size(vec2(WIDTH, SQUARE), Sense::click_and_drag());
    if let Some(p) = resp.interact_pointer_pos() {
        st.hsv[1] = ((p.x - sq.min.x) / sq.width()).clamp(0.0, 1.0);
        st.hsv[2] = 1.0 - ((p.y - sq.min.y) / sq.height()).clamp(0.0, 1.0);
        changed = true;
    }
    let hue = color_of([st.hsv[0], 1.0, 1.0]);
    // une grille fine : chaque sommet porte sa couleur exacte, sans pli en diagonale
    let (cols, rows) = (24, 16);
    let mut mesh = Mesh::default();
    for j in 0..=rows {
        for i in 0..=cols {
            let (u, v) = (i as f32 / cols as f32, j as f32 / rows as f32);
            let p = pos2(sq.min.x + u * sq.width(), sq.min.y + v * sq.height());
            mesh.colored_vertex(p, color_of([st.hsv[0], u, 1.0 - v]));
            if i > 0 && j > 0 {
                let k = (j * (cols + 1) + i) as u32;
                let up = k - (cols + 1) as u32;
                mesh.add_triangle(up - 1, up, k);
                mesh.add_triangle(up - 1, k, k - 1);
            }
        }
    }
    let painter = ui.painter();
    painter.add(Shape::mesh(mesh));
    frame(ui, sq);
    let at = pos2(
        sq.min.x + st.hsv[1] * sq.width(),
        sq.min.y + (1.0 - st.hsv[2]) * sq.height(),
    );
    ui.painter()
        .circle_stroke(at, 6.0, Stroke::new(2.0, Color32::WHITE));
    ui.painter()
        .circle_stroke(at, 7.5, Stroke::new(1.0, Color32::from_black_alpha(140)));

    // la bande des teintes
    let (strip, resp) = ui.allocate_exact_size(vec2(WIDTH, STRIP), Sense::click_and_drag());
    if let Some(p) = resp.interact_pointer_pos() {
        st.hsv[0] = ((p.x - strip.min.x) / strip.width()).clamp(0.0, 1.0);
        changed = true;
    }
    ui.painter().add(hues(strip));
    frame(ui, strip);
    let x = strip.min.x + st.hsv[0] * strip.width();
    let mark = Rect::from_center_size(pos2(x, strip.center().y), vec2(5.0, STRIP + 4.0));
    ui.painter().rect(
        mark,
        2.0,
        hue,
        Stroke::new(1.5, Color32::WHITE),
        StrokeKind::Middle,
    );

    // l'aperçu et le code
    let color = color_of(st.hsv);
    ui.horizontal(|ui| {
        let (sw, _) = ui.allocate_exact_size(vec2(28.0, 22.0), Sense::hover());
        ui.painter().rect_filled(sw, RADIUS, color);
        frame(ui, sw);
        if changed {
            st.text = palette::hex(color);
        }
        let edit = ui.add(
            TextEdit::singleline(&mut st.text)
                .desired_width(84.0)
                .font(egui::TextStyle::Monospace)
                .char_limit(7),
        );
        if edit.changed()
            && let Some(c) = crate::doc::parse_hex(st.text.trim())
        {
            let h = Hsva::from_srgb([c.r(), c.g(), c.b()]);
            st.hsv = [h.h, h.s, h.v];
            changed = true;
        }
        edit.on_hover_text(crate::i18n::tr().color_code);
    });

    let out = changed.then(|| color_of(st.hsv));
    st.shown = out.unwrap_or(current);
    ui.data_mut(|d| d.insert_temp(id, st));
    out
}

fn color_of([h, s, v]: [f32; 3]) -> Color32 {
    let [r, g, b] = Hsva::new(h, s, v, 1.0).to_srgb();
    Color32::from_rgb(r, g, b)
}

fn frame(ui: &Ui, rect: Rect) {
    let c = ui.visuals().widgets.noninteractive.bg_stroke.color;
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(RADIUS),
        Stroke::new(1.0, c),
        StrokeKind::Outside,
    );
}

/// Toutes les teintes, de gauche à droite.
fn hues(rect: Rect) -> Mesh {
    let n = 12;
    let mut mesh = Mesh::default();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let c = color_of([t, 1.0, 1.0]);
        let x = rect.min.x + rect.width() * t;
        mesh.colored_vertex(pos2(x, rect.min.y), c);
        mesh.colored_vertex(pos2(x, rect.max.y), c);
        if i > 0 {
            let b = (2 * i) as u32;
            mesh.add_triangle(b - 2, b - 1, b);
            mesh.add_triangle(b - 1, b, b + 1);
        }
    }
    mesh
}
