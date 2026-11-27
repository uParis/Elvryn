//! L'application : la fenêtre, le clavier, la souris, les fichiers.

use std::path::PathBuf;

use eframe::egui::{
    self, CursorIcon, Event, Key, MouseWheelUnit, PointerButton, Pos2, Sense, Ui, ViewportCommand,
};

use crate::doc::format::{self, Sketch};
use crate::editor::{Btn, Editor};
use crate::export;
use crate::files::{self, File};
use crate::prefs::Prefs;
use crate::tools::Tool;
use crate::ui::toolbar::{self, Action};
use crate::ui::{self, dialog, palette, status};
use crate::view;
use crate::view::camera::Camera;

/// Un cran de molette, en pixels comme le navigateur le compte.
const WHEEL_LINE: f64 = 100.0;

/// Ce qui attend une réponse à « Enregistrer les modifications ? ».
#[derive(Clone)]
enum Pending {
    New,
    Open(Option<PathBuf>),
    Quit,
}

pub struct App {
    ed: Editor,
    prefs: Prefs,
    hover: Option<Pos2>,
    file: File,
    pending: Option<Pending>,
    error: Option<String>,
    quitting: bool,
    title: String,
    cache: view::cache::StrokeCache,
    /// Le panneau des réglages est ouvert.
    settings: bool,
    /// Le nom de palette en cours de saisie.
    rename: Option<(String, bool)>,
    /// Un sélecteur était ouvert au début de l'image : le clic qui le referme ne dessine pas.
    popup_open: bool,
    /// Le canevas à l'écran, pour placer le panneau des réglages dans son coin.
    canvas_rect: egui::Rect,
    /// Poids du fichier, recalculé quand le dessin ou le fond change.
    weight: (u64, String, usize),
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Ctrl + 0 et compagnie ne doivent pas zoomer l'interface
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let prefs = Prefs::load();
        crate::i18n::set(prefs.lang);
        crate::ui::theme::install(&cc.egui_ctx, prefs.theme);
        crate::ui::window_frame::install(cc);
        let mut ed = Editor::new();
        ed.smooth = prefs.smooth;
        let mut app = Self {
            ed,
            prefs,
            hover: None,
            file: File::default(),
            pending: None,
            error: None,
            quitting: false,
            title: String::new(),
            cache: Default::default(),
            settings: false,
            rename: None,
            popup_open: false,
            canvas_rect: egui::Rect::NOTHING,
            weight: (u64::MAX, String::new(), 0),
        };
        app.fit_ink();
        // « Ouvrir avec » et le double-clic passent le fichier en argument
        if let Some(path) = std::env::args_os().nth(1) {
            app.open_path(PathBuf::from(path));
        }
        app
    }

    /// Un trait blanc sur du papier ne se voit pas : la couleur suit le fond.
    fn fit_ink(&mut self) {
        if let Some(ink) = palette::ink_for(&self.ed.color, &self.prefs.bg) {
            // sans toucher à la sélection
            self.ed.color = ink.into();
        }
    }

    fn toggle_fullscreen(ctx: &egui::Context) {
        let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!full));
    }

    fn toggle_grid(&mut self) {
        self.prefs.grid = !self.prefs.grid;
        self.prefs.save();
    }

    fn apply(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::New => self.request(ctx, Pending::New),
            Action::Open => self.request(ctx, Pending::Open(None)),
            Action::Save => {
                self.save();
            }
            Action::Png => self.export_png(),
            Action::Undo => self.ed.undo(),
            Action::Redo => self.ed.redo(),
            Action::Tool(t) => self.ed.set_tool(t),
            Action::Color(c) => self.ed.set_color(&c),
            Action::Pick(c) => {
                self.ed.set_color(&c);
                self.prefs.remember(&c);
                self.prefs.save();
            }
            Action::AddColor => {
                let c = self.ed.color.clone();
                if self.prefs.add_color(&c) {
                    // elle est dans la palette : inutile de la garder à part
                    if self
                        .prefs
                        .custom
                        .as_deref()
                        .is_some_and(|x| x.eq_ignore_ascii_case(&c))
                    {
                        self.prefs.custom = None;
                    }
                    self.prefs.save();
                }
            }
            Action::RemoveColor(c) => {
                self.prefs.remove_color(&c);
                self.prefs.save();
            }
            Action::Size(s) => self.ed.set_size(s),
            Action::Grid => self.toggle_grid(),
            Action::Center => self.ed.recenter(),
            Action::Full => Self::toggle_fullscreen(ctx),
            Action::Settings => self.settings = !self.settings,
        }
    }

    /// Le panneau des réglages, dans le coin haut droit du canevas.
    fn settings_panel(&mut self, ctx: &egui::Context) {
        if !self.settings {
            return;
        }
        let corner = self.canvas_rect.right_top() + egui::vec2(-8.0, 8.0);
        let changes = egui::Area::new(egui::Id::unique("reglages"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::RIGHT_TOP)
            .fixed_pos(corner)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .show(ui, |ui| {
                        ui::settings::show(ui, &self.prefs, &mut self.rename)
                    })
                    .inner
            })
            .inner;
        if changes.is_empty() {
            return;
        }
        for c in changes {
            match c {
                ui::settings::Change::SelectPalette(i) => {
                    self.prefs.palette = i;
                    self.rename = None;
                }
                ui::settings::Change::NewPalette => {
                    let t = crate::i18n::tr();
                    let n = (self.prefs.palettes.len() + 1).to_string();
                    let name = t.fill(t.palette_numbered, &[&n]);
                    self.prefs.new_palette(name.clone());
                    // on propose tout de suite de la nommer
                    self.rename = Some((name, false));
                }
                ui::settings::Change::RenamePalette(name) => self.prefs.rename_palette(&name),
                ui::settings::Change::DeletePalette => {
                    self.prefs.delete_palette();
                    self.rename = None;
                }
                ui::settings::Change::Lang(lang) => {
                    self.prefs.lang = lang;
                    crate::i18n::set(lang);
                }
                ui::settings::Change::Theme(theme) => {
                    self.prefs.theme = theme;
                    ui::theme::apply(ctx, theme);
                }
                ui::settings::Change::Smooth(v) => {
                    self.prefs.smooth = v;
                    self.ed.smooth = v;
                }
                ui::settings::Change::Bg(bg) => {
                    self.prefs.bg = bg;
                    self.fit_ink();
                }
            }
        }
        self.prefs.save();
    }

    fn toolbar(&mut self, ui: &mut Ui) -> Vec<Action> {
        let state = toolbar::State {
            tool: self.ed.tool,
            color: &self.ed.color,
            palette: &self.prefs.active().colors,
            custom: self
                .prefs
                .custom
                .as_deref()
                .filter(|c| !self.prefs.active().has(c)),
            size: self.ed.size,
            can_undo: self.ed.hist.can_undo(),
            can_redo: self.ed.hist.can_redo(),
            can_export: !self.ed.doc.objs.is_empty(),
            grid: self.prefs.grid,
            settings: self.settings,
        };
        toolbar::show(ui, &state)
    }

    /// « *croquis.dessin — Elvryn », l'astérisque marquant des modifications non enregistrées.
    fn title_text(&self) -> String {
        format!(
            "{}{} — Elvryn",
            if self.modified() { "*" } else { "" },
            self.file.name()
        )
    }

    fn modified(&self) -> bool {
        self.file.modified(self.ed.rev)
    }

    /// Lance une action qui remplace le dessin, après avoir demandé s'il faut l'enregistrer.
    fn request(&mut self, ctx: &egui::Context, action: Pending) {
        self.ed.finish();
        if self.modified() {
            self.pending = Some(action);
        } else {
            self.perform(ctx, action);
        }
    }

    fn perform(&mut self, ctx: &egui::Context, action: Pending) {
        match action {
            Pending::New => {
                self.ed.load(Sketch {
                    items: Vec::new(),
                    cam: Some(Camera::default()),
                });
                self.file = File::blank(self.ed.rev);
            }
            Pending::Open(path) => {
                if let Some(path) = path.or_else(files::pick_open) {
                    self.open_path(path);
                }
            }
            Pending::Quit => {
                self.quitting = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn open_path(&mut self, path: PathBuf) {
        match files::read(&path) {
            Ok(sketch) => {
                self.ed.load(sketch);
                self.file = File::opened(path, self.ed.rev);
            }
            Err(e) => self.error = Some(e),
        }
    }

    /// Ctrl + S : enregistre là où le croquis a été ouvert, sinon demande où.
    fn save(&mut self) -> bool {
        match self.file.path.clone() {
            Some(path) => self.write_to(path),
            None => self.save_as(),
        }
    }

    fn save_as(&mut self) -> bool {
        self.ed.finish();
        let name = match &self.file.path {
            Some(p) => files::display(p),
            None => format!("{}.{}", crate::i18n::tr().sketch_file, files::EXT),
        };
        match files::pick_save(self.file.path.as_deref(), &name) {
            Some(path) => self.write_to(path),
            None => false,
        }
    }

    fn write_to(&mut self, path: PathBuf) -> bool {
        let text = format::write(&self.ed.doc.objs, &self.ed.cam, &self.prefs.bg);
        match files::write(&path, &text) {
            Ok(()) => {
                self.file.saved_at(path, self.ed.rev);
                true
            }
            Err(e) => {
                let t = crate::i18n::tr();
                self.error = Some(t.fill(t.cannot_save, &[&files::display(&path), &e.to_string()]));
                false
            }
        }
    }

    /// Exporte le dessin en PNG ; un dessin vide n'a rien à exporter.
    fn export_png(&mut self) {
        self.ed.finish();
        let Some(pixmap) = export::render(&self.ed.doc.objs, &self.prefs.bg) else {
            return;
        };
        let Some(path) = files::pick_png() else {
            return;
        };
        let written = pixmap
            .encode_png()
            .map_err(|e| e.to_string())
            .and_then(|png| files::write(&path, png).map_err(|e| e.to_string()));
        if let Err(e) = written {
            let t = crate::i18n::tr();
            self.error = Some(t.fill(t.cannot_export, &[&files::display(&path), &e]));
        }
    }

    fn bytes(&mut self) -> usize {
        if self.weight.0 != self.ed.rev || self.weight.1 != self.prefs.bg {
            let n = format::write(&self.ed.doc.objs, &self.ed.cam, &self.prefs.bg).len();
            self.weight = (self.ed.rev, self.prefs.bg.clone(), n);
        }
        self.weight.2
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() || self.pending.is_some() || self.error.is_some() {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            let Event::Key {
                key,
                physical_key,
                pressed: true,
                repeat,
                modifiers,
            } = ev
            else {
                continue;
            };
            if modifiers.command {
                match key {
                    Key::Z if modifiers.shift => self.ed.redo(),
                    Key::Z => self.ed.undo(),
                    Key::Y => self.ed.redo(),
                    Key::A => self.ed.select_all(),
                    Key::S if modifiers.shift => {
                        self.save_as();
                    }
                    Key::S => {
                        self.save();
                    }
                    Key::E if modifiers.shift => self.export_png(),
                    Key::O => self.request(ctx, Pending::Open(None)),
                    Key::N => self.request(ctx, Pending::New),
                    _ => {}
                }
                continue;
            }
            if modifiers.alt || repeat {
                continue;
            }
            if let Some(tool) = Tool::ALL
                .into_iter()
                .find(|t| Key::from_name(&t.key().to_string()) == Some(key))
            {
                self.ed.set_tool(tool);
                continue;
            }
            match key {
                Key::G => self.toggle_grid(),
                Key::F => Self::toggle_fullscreen(ctx),
                Key::Escape if self.settings => self.settings = false,
                Key::Escape => self.ed.doc.sel.clear(),
                Key::Delete | Key::Backspace => {
                    self.ed.delete_selection();
                }
                // « 0 » se tape sans Maj sur un clavier azerty : on regarde aussi la touche physique
                _ if key == Key::Num0 || physical_key == Some(Key::Num0) => self.ed.recenter(),
                _ => {}
            }
        }
    }

    /// Fenêtres de dialogue, fermeture de la fenêtre et titre.
    fn window(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting && self.modified() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.request(ctx, Pending::Quit);
        }
        if let Some(action) = self.pending.clone() {
            match dialog::unsaved(ctx, &self.file.name()) {
                Some(dialog::Choice::Save) => {
                    self.pending = None;
                    if self.save() {
                        self.perform(ctx, action);
                    }
                }
                Some(dialog::Choice::Discard) => {
                    self.pending = None;
                    self.perform(ctx, action);
                }
                Some(dialog::Choice::Cancel) => self.pending = None,
                None => {}
            }
        }
        if let Some(text) = &self.error
            && dialog::error(ctx, text)
        {
            self.error = None;
        }
        let title = self.title_text();
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    fn canvas(&mut self, ui: &mut Ui) {
        let rect = ui.max_rect();
        self.canvas_rect = rect;
        ui.allocate_rect(rect, Sense::click_and_drag());
        let ctx = ui.ctx().clone();
        let layer = ui.layer_id();
        let ppp = ctx.pixels_per_point();
        self.ed.view = (rect.width() as f64, rect.height() as f64);

        let (events, shift) = ctx.input(|i| (i.events.clone(), i.modifiers.shift));
        let space = !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_down(Key::Space));
        let over = |p: Pos2| {
            rect.contains(p)
                && ctx.layer_id_at(p).is_none_or(|l| l == layer)
                && ui::titlebar::resize_direction(&ctx, p).is_none()
        };
        let local = |p: Pos2| ((p.x - rect.min.x) as f64, (p.y - rect.min.y) as f64);

        for ev in &events {
            match *ev {
                Event::PointerMoved(p) => {
                    self.hover = over(p).then_some(p);
                    let (x, y) = local(p);
                    self.ed.drag(x, y, shift);
                }
                Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers,
                } => {
                    let Some(btn) = btn(button) else { continue };
                    if !pressed {
                        self.ed.up(btn);
                    } else if over(pos) {
                        // un clic qui referme les réglages ou un sélecteur ne dessine pas
                        if self.settings || self.popup_open {
                            self.settings = false;
                            continue;
                        }
                        let (x, y) = local(pos);
                        self.ed.down(x, y, btn, modifiers.shift, space);
                    }
                }
                Event::PointerGone => self.hover = None,
                Event::WindowFocused(false) => self.ed.finish(),
                Event::MouseWheel {
                    unit,
                    delta,
                    modifiers,
                    ..
                } => {
                    let Some(h) = self.hover else { continue };
                    let dy = -delta.y as f64
                        * match unit {
                            MouseWheelUnit::Point => 1.0,
                            MouseWheelUnit::Line => WHEEL_LINE,
                            MouseWheelUnit::Page => rect.height() as f64,
                        };
                    let (x, y) = local(h);
                    self.ed.wheel(x, y, dy, modifiers.shift);
                }
                _ => {}
            }
        }

        if self.hover.is_some() {
            ctx.set_cursor_icon(if self.ed.panning() {
                CursorIcon::Grabbing
            } else if self.ed.moving() {
                CursorIcon::Move
            } else if space || self.ed.tool == Tool::Hand {
                CursorIcon::Grab
            } else {
                match self.ed.tool {
                    Tool::Brush | Tool::Eraser => CursorIcon::None,
                    Tool::Select => CursorIcon::Default,
                    _ => CursorIcon::Crosshair,
                }
            });
        }

        let hover = self.hover.filter(|_| !space);
        view::paint(
            &ui.painter_at(rect),
            rect,
            &self.ed,
            &self.prefs,
            hover,
            ppp,
            &mut self.cache,
        );
    }
}

fn btn(b: PointerButton) -> Option<Btn> {
    match b {
        PointerButton::Primary => Some(Btn::Left),
        PointerButton::Middle => Some(Btn::Middle),
        PointerButton::Secondary => Some(Btn::Right),
        _ => None,
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.popup_open = egui::Popup::is_any_open(&ctx);
        self.keys(&ctx);
        let (bytes, name) = (self.bytes(), self.file.name());
        if ui::titlebar::visible(&ctx) {
            let title = self.title_text();
            egui::Panel::top("titre")
                .exact_size(ui::titlebar::HEIGHT)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(ui::theme::title_fill(ui.visuals().dark_mode)))
                .show(ui, |ui| ui::titlebar::show(ui, &title));
        }
        let bar = egui::Frame::new()
            .fill(ui.visuals().panel_fill)
            .inner_margin(egui::Margin::symmetric(8, 4));
        let actions = egui::Panel::top("outils")
            .frame(bar)
            .show(ui, |ui| self.toolbar(ui))
            .inner;
        for a in actions {
            self.apply(&ctx, a);
        }
        egui::Panel::bottom("etat")
            .exact_size(26.0)
            .show(ui, |ui| status::show(ui, &self.ed, bytes, &name));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| self.canvas(ui));
        self.settings_panel(&ctx);
        self.window(&ctx);
        // en dernier : le curseur des bords l'emporte sur celui des outils
        ui::titlebar::resize_edges(&ctx);
    }
}
