//! L'application : l'état, le clavier, les fichiers, et la fenêtre qui assemble le tout.

use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, KeyUpEvent, ParentElement, Pixels, Point, Render, Styled, Subscription, Window,
    WindowAppearance, div, px,
};

use crate::camera::Camera;
use crate::canvas::Sheet;
use crate::doc::format::{self, Sketch};
use crate::editor::Editor;
use crate::export;
use crate::files::{self, File};
use crate::i18n::tr;
use crate::prefs::Prefs;
use crate::sound::{self, Sound};
use crate::tools::Tool;
use crate::ui::palette;
use crate::ui::theme::{self, Colors, FONT};

/// Ce qui attend une réponse à « Enregistrer les modifications ? ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    New,
    Open,
    Quit,
    /// Dans le navigateur : le croquis que la page d'accueil demande d'ouvrir.
    #[cfg(target_family = "wasm")]
    Load,
}

/// Ce que l'on règle avec le sélecteur de couleur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Ink,
    Background,
}

/// Les fenêtres flottantes ; une seule à la fois.
#[derive(Clone, Debug, PartialEq)]
pub enum Popup {
    Picker(Target),
    /// Le menu d'une pastille de la palette (clic droit), à cette position.
    Swatch {
        hex: String,
        at: Point<Pixels>,
    },
    /// La liste des palettes, dans les réglages.
    Palettes,
}

/// Ce que la souris fait glisser hors du canevas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drag {
    Size,
    Square(Target),
    Hue(Target),
}

/// Le sélecteur de couleur : la teinte survit quand la couleur passe au gris.
pub struct Picker {
    pub hsv: [f32; 3],
    /// La couleur qu'il affiche ; si elle change ailleurs, il repart d'elle.
    pub shown: String,
    pub input: Entity<InputState>,
}

pub struct Elvryn {
    pub ed: Editor,
    pub prefs: Prefs,
    pub file: File,
    pub focus: FocusHandle,
    pub sheet: Entity<Sheet>,
    sheet_key: Option<SheetKey>,
    /// Le canevas à l'écran, et la souris quand elle le survole.
    pub canvas: Bounds<Pixels>,
    pub hover: Option<Point<Pixels>>,
    /// Espace est enfoncée : la souris déplace la vue.
    pub space: bool,
    pub settings: bool,
    /// Le panneau des réglages vient d'être fermé : il s'efface encore.
    pub settings_closing: bool,
    pub popup: Option<Popup>,
    /// Une fenêtre flottante vient d'être refermée par ce clic : il ne fait rien d'autre.
    pub dismissed: Option<Point<Pixels>>,
    pub drag: Option<Drag>,
    pub picker: Picker,
    /// Le nom de palette en cours de saisie.
    pub rename: Option<(Entity<InputState>, Subscription)>,
    pub pending: Option<Pending>,
    pub error: Option<String>,
    quitting: bool,
    pub title: String,
    /// Poids du fichier, recalculé quand le dessin ou le fond change.
    weight: (u64, String, usize),
    system_dark: bool,
    /// Dans le navigateur : le croquis envoyé par la page d'accueil, en attente de la réponse
    /// à « Enregistrer les modifications ? ».
    #[cfg(target_family = "wasm")]
    incoming: Option<(String, String)>,
    _subs: Vec<Subscription>,
}

/// Ce qui oblige la couche des traits à se redessiner.
#[derive(Clone, PartialEq)]
struct SheetKey {
    scene: (u64, u64),
    cam: (u64, u64, u64),
    bg: String,
    grid: bool,
}

impl Elvryn {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prefs = Prefs::load();
        crate::i18n::set(prefs.lang);
        sound::set_enabled(prefs.sounds);
        crate::platform::install(window);
        let mut ed = Editor::new();
        ed.smooth = prefs.smooth;
        // le pinceau tel qu'on l'a laissé
        ed.size = prefs.size;
        ed.color = prefs.color.clone();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("#rrggbb"));
        let subs = vec![
            cx.subscribe_in(&input, window, Self::hex_typed),
            cx.observe_window_appearance(window, |this, window, cx| {
                this.system_dark = is_dark(window.appearance());
                this.apply_theme(window, cx);
            }),
            cx.observe_window_activation(window, |this, window, cx| {
                if !window.is_window_active() {
                    this.ed.finish();
                    this.space = false;
                }
                cx.notify();
            }),
        ];
        let this = cx.entity();
        window.on_window_should_close(cx, move |window, cx| {
            this.update(cx, |this, cx| this.should_close(window, cx))
        });
        let mut app = Self {
            ed,
            prefs,
            file: File::default(),
            focus,
            sheet: cx.new(|_| Sheet::default()),
            sheet_key: None,
            canvas: Bounds::default(),
            hover: None,
            space: false,
            settings: false,
            settings_closing: false,
            popup: None,
            dismissed: None,
            drag: None,
            picker: Picker {
                hsv: [0.0, 0.0, 1.0],
                shown: String::new(),
                input,
            },
            rename: None,
            pending: None,
            error: None,
            quitting: false,
            title: String::new(),
            weight: (u64::MAX, String::new(), 0),
            system_dark: is_dark(window.appearance()),
            #[cfg(target_family = "wasm")]
            incoming: None,
            _subs: subs,
        };
        app.apply_theme(window, cx);
        app.fit_ink();
        #[cfg(target_family = "wasm")]
        app.listen_host(window, cx);
        // « Ouvrir avec » et le double-clic passent le fichier en argument
        if let Some(path) = std::env::args_os().nth(1) {
            app.open_path(PathBuf::from(path));
        }
        app
    }

    pub fn colors(&self) -> Colors {
        Colors::new(theme::is_dark(self.prefs.theme, self.system_dark))
    }

    /// Les champs de saisie et les infobulles suivent le thème de l'application.
    pub fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let c = self.colors();
        let mode = if c.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, Some(window), cx);
        let t = Theme::global_mut(cx);
        t.font_family = FONT.into();
        t.font_size = px(13.0);
        t.radius = theme::RADIUS;
        t.background = c.popup;
        t.foreground = c.text;
        t.ring = c.accent;
        t.primary = c.accent;
        t.border = c.popup_line;
        t.input = c.popup_line;
        t.popover = c.popup;
        t.popover_foreground = c.text;
        cx.notify();
    }

    /// Un trait blanc sur du papier ne se voit pas : la couleur suit le fond.
    pub fn fit_ink(&mut self) {
        if let Some(ink) = palette::ink_for(&self.ed.color, &self.prefs.bg) {
            // sans toucher à la sélection
            self.ed.color = ink.into();
            self.prefs.color = ink.into();
        }
    }

    pub fn toggle_grid(&mut self) {
        self.prefs.grid = !self.prefs.grid;
        self.prefs.save();
    }

    /// « *croquis.dessin · Elvryn » pour la barre des tâches, l'astérisque marquant des
    /// modifications non enregistrées. La barre de titre, elle, sépare les deux noms par la couleur.
    pub fn title_text(&self) -> String {
        format!(
            "{}{} · Elvryn",
            if self.modified() { "*" } else { "" },
            self.file.name()
        )
    }

    pub fn modified(&self) -> bool {
        self.file.modified(self.ed.rev)
    }

    /// La couche des traits ne se redessine que si le dessin, la vue ou le fond changent.
    fn sync_sheet(&mut self, cx: &mut Context<Self>) {
        let cam = self.ed.cam;
        let key = SheetKey {
            scene: self.ed.scene(),
            cam: (cam.x.to_bits(), cam.y.to_bits(), cam.z.to_bits()),
            bg: self.prefs.bg.clone(),
            grid: self.prefs.grid,
        };
        if self.sheet_key.as_ref() == Some(&key) {
            return;
        }
        let objs_changed = self.sheet_key.as_ref().is_none_or(|k| k.scene != key.scene);
        self.sheet_key = Some(key);
        let objs = objs_changed.then(|| self.ed.doc.objs.clone());
        let (bg, grid) = (self.prefs.bg.clone(), self.prefs.grid);
        self.sheet.update(cx, |sheet, cx| {
            sheet.set(objs, cam, &bg, grid);
            cx.notify();
        });
    }

    pub fn bytes(&mut self) -> usize {
        if self.weight.0 != self.ed.rev || self.weight.1 != self.prefs.bg {
            let n = format::write(&self.ed.doc.objs, &self.ed.cam, &self.prefs.bg).len();
            self.weight = (self.ed.rev, self.prefs.bg.clone(), n);
        }
        self.weight.2
    }

    // ------------------------------------------------------------------ fichiers

    /// Lance une action qui remplace le dessin, après avoir demandé s'il faut l'enregistrer.
    pub fn request(&mut self, action: Pending, window: &mut Window, cx: &mut Context<Self>) {
        self.ed.finish();
        self.popup = None;
        if self.modified() {
            sound::play(Sound::Alert);
            self.pending = Some(action);
        } else {
            self.perform(action, window, cx);
        }
        cx.notify();
    }

    pub fn perform(&mut self, action: Pending, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            Pending::New => {
                self.ed.load(Sketch {
                    items: Vec::new(),
                    cam: Some(Camera::default()),
                });
                self.file = File::blank(self.ed.rev);
            }
            #[cfg(not(target_family = "wasm"))]
            Pending::Open => {
                let dialog = files::open_dialog().set_parent(&*window);
                cx.spawn_in(window, async move |this, cx| {
                    let Some(file) = dialog.pick_file().await else {
                        return;
                    };
                    let path = file.path().to_path_buf();
                    this.update(cx, |this, cx| {
                        this.open_path(path);
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            // dans le navigateur, le fichier choisi arrive en octets, sans chemin
            #[cfg(target_family = "wasm")]
            Pending::Open => {
                let dialog = files::open_dialog();
                cx.spawn_in(window, async move |this, cx| {
                    let Some(file) = dialog.pick_file().await else {
                        return;
                    };
                    let name = file.file_name();
                    let bytes = file.read().await;
                    this.update(cx, |this, cx| {
                        match files::read_bytes(&name, bytes) {
                            Ok(sketch) => {
                                this.ed.load(sketch);
                                this.file = File::opened(PathBuf::from(name), this.ed.rev);
                            }
                            Err(e) => {
                                sound::play(Sound::Alert);
                                this.error = Some(e);
                            }
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            // la page qui accueille Elvryn ferme sa fenêtre elle-même
            #[cfg(target_family = "wasm")]
            Pending::Quit if crate::web::embedded() => {
                crate::web::post("quit", &[]);
            }
            Pending::Quit => {
                self.quitting = true;
                window.remove_window();
            }
            #[cfg(target_family = "wasm")]
            Pending::Load => {
                if let Some((name, text)) = self.incoming.take() {
                    match format::read(&text) {
                        Ok(sketch) => {
                            self.ed.load(sketch);
                            self.file = File::opened(PathBuf::from(name), self.ed.rev);
                        }
                        Err(_) => {
                            sound::play(Sound::Alert);
                            self.error = Some(tr().not_a_sketch.to_owned());
                        }
                    }
                }
            }
        }
        cx.notify();
    }

    /// Dans le navigateur : relève les demandes de la page qui accueille Elvryn.
    #[cfg(target_family = "wasm")]
    fn listen_host(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::web::listen();
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                let mut got = false;
                while let Some(msg) = crate::web::next() {
                    got = true;
                    let alive = this.update_in(cx, |this, window, cx| match msg {
                        crate::web::Msg::Open { name, text } => {
                            this.incoming = Some((name, text));
                            this.request(Pending::Load, window, cx);
                        }
                        crate::web::Msg::Close => this.request(Pending::Quit, window, cx),
                    });
                    if alive.is_err() {
                        return;
                    }
                }
                // le canevas suit à l'image suivante : sans geste de la souris, le navigateur
                // n'en demanderait pas d'autre
                if got {
                    cx.background_executor()
                        .timer(Duration::from_millis(32))
                        .await;
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        return;
                    }
                }
            }
        })
        .detach();
    }

    /// La fenêtre va se fermer : on demande d'abord s'il faut enregistrer.
    fn should_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.quitting || !self.modified() {
            return true;
        }
        self.request(Pending::Quit, window, cx);
        false
    }

    pub fn open_path(&mut self, path: PathBuf) {
        match files::read(&path) {
            Ok(sketch) => {
                self.ed.load(sketch);
                self.file = File::opened(path, self.ed.rev);
            }
            Err(e) => {
                sound::play(Sound::Alert);
                self.error = Some(e);
            }
        }
    }

    /// Ctrl + S : enregistre là où le croquis a été ouvert, sinon demande où ; `then` suit
    /// un enregistrement réussi.
    pub fn save(&mut self, then: Option<Pending>, window: &mut Window, cx: &mut Context<Self>) {
        match self.file.path.clone() {
            Some(path) => {
                if self.write_to(path)
                    && let Some(action) = then
                {
                    self.perform(action, window, cx);
                }
                cx.notify();
            }
            None => self.save_as(then, window, cx),
        }
    }

    /// Dans le navigateur, « enregistrer » télécharge le croquis sous son nom.
    #[cfg(target_family = "wasm")]
    pub fn save_as(&mut self, then: Option<Pending>, window: &mut Window, cx: &mut Context<Self>) {
        self.ed.finish();
        let name = match &self.file.path {
            Some(p) => files::display(p),
            None => format!("{}.{}", tr().sketch_file, files::EXT),
        };
        // « Enregistrer sous » : un nouveau fichier chez la page d'accueil
        files::set_fresh(true);
        if self.write_to(files::with_ext(PathBuf::from(name), files::EXT))
            && let Some(action) = then
        {
            self.perform(action, window, cx);
        }
        cx.notify();
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn save_as(&mut self, then: Option<Pending>, window: &mut Window, cx: &mut Context<Self>) {
        self.ed.finish();
        let name = match &self.file.path {
            Some(p) => files::display(p),
            None => format!("{}.{}", tr().sketch_file, files::EXT),
        };
        let dialog = files::save_dialog(self.file.path.as_deref(), &name).set_parent(&*window);
        cx.spawn_in(window, async move |this, cx| {
            let Some(file) = dialog.save_file().await else {
                return;
            };
            let path = files::with_ext(file.path().to_path_buf(), files::EXT);
            this.update_in(cx, |this, window, cx| {
                if this.write_to(path)
                    && let Some(action) = then
                {
                    this.perform(action, window, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn write_to(&mut self, path: PathBuf) -> bool {
        let text = format::write(&self.ed.doc.objs, &self.ed.cam, &self.prefs.bg);
        match files::write(&path, &text) {
            Ok(()) => {
                sound::play(Sound::Saved);
                self.file.saved_at(path, self.ed.rev);
                true
            }
            Err(e) => {
                sound::play(Sound::Alert);
                let t = tr();
                self.error = Some(t.fill(t.cannot_save, &[&files::display(&path), &e.to_string()]));
                false
            }
        }
    }

    /// Exporte le dessin en PNG, SVG ou PDF, selon le type choisi dans la boîte « Exporter » ;
    /// un dessin vide n'a rien à exporter.
    /// Dans le navigateur, l'export télécharge une image PNG.
    #[cfg(target_family = "wasm")]
    pub fn export(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.ed.finish();
        let Some(Ok(bytes)) =
            export::export(&self.ed.doc.objs, &self.prefs.bg, export::Format::Png)
        else {
            return;
        };
        let name = format!("{}.{}", tr().png_file, export::Format::Png.ext());
        if files::write(std::path::Path::new(&name), bytes).is_ok() {
            sound::play(Sound::Saved);
        }
        cx.notify();
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ed.finish();
        if self.ed.doc.objs.is_empty() {
            return;
        }
        let (objs, bg) = (self.ed.doc.objs.clone(), self.prefs.bg.clone());
        let dialog = files::export_dialog().set_parent(&*window);
        cx.spawn_in(window, async move |this, cx| {
            let Some(file) = dialog.save_file().await else {
                return;
            };
            // Windows ajoute l'extension du type choisi ; sans extension connue, c'est du PNG
            let path = file.path().to_path_buf();
            let format = path
                .extension()
                .and_then(|e| export::Format::from_ext(&e.to_string_lossy()));
            let path = match format {
                Some(_) => path,
                None => files::with_ext(path, export::Format::Png.ext()),
            };
            // des traits sans aucun point n'ont rien à montrer : pas de fichier
            let Some(bytes) = export::export(&objs, &bg, format.unwrap_or(export::Format::Png))
            else {
                return;
            };
            let written =
                bytes.and_then(|bytes| files::write(&path, bytes).map_err(|e| e.to_string()));
            if written.is_ok() {
                sound::play(Sound::Saved);
            }
            if let Err(e) = written {
                this.update(cx, |this, cx| {
                    sound::play(Sound::Alert);
                    let t = tr();
                    this.error = Some(t.fill(t.cannot_export, &[&files::display(&path), &e]));
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    // ------------------------------------------------------------------ clavier

    fn key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        let key = k.key.to_lowercase();
        let m = k.modifiers;
        if let Some(action) = self.pending {
            match key.as_str() {
                "enter" => {
                    self.pending = None;
                    self.save(Some(action), window, cx);
                }
                "escape" => self.pending = None,
                _ => return,
            }
            cx.notify();
            return;
        }
        if self.error.is_some() {
            if matches!(key.as_str(), "enter" | "escape") {
                self.error = None;
                cx.notify();
            }
            return;
        }
        // un champ de saisie a le clavier : les raccourcis attendent
        if !self.focus.is_focused(window) {
            return;
        }
        if key == "space" {
            if !self.space {
                self.space = true;
                cx.notify();
            }
            return;
        }
        if m.control {
            match key.as_str() {
                "z" if m.shift => self.ed.redo(),
                "z" => self.ed.undo(),
                "y" => self.ed.redo(),
                "a" => self.ed.select_all(),
                "s" if m.shift => self.save_as(None, window, cx),
                "s" => self.save(None, window, cx),
                "e" if m.shift => self.export(window, cx),
                "o" => self.request(Pending::Open, window, cx),
                "n" => self.request(Pending::New, window, cx),
                _ => return,
            }
            cx.notify();
            return;
        }
        if m.alt || ev.is_held {
            return;
        }
        if let Some(tool) = Tool::ALL
            .into_iter()
            .find(|t| key == t.key().to_ascii_lowercase().to_string())
        {
            self.ed.set_tool(tool);
            cx.notify();
            return;
        }
        match key.as_str() {
            "g" => self.toggle_grid(),
            "f" => window.toggle_fullscreen(),
            "escape" if self.popup.is_some() => self.popup = None,
            "escape" if self.settings => self.close_settings(window, cx),
            "escape" => self.ed.doc.sel.clear(),
            "delete" | "backspace" => {
                self.ed.delete_selection();
            }
            // « 0 » se tape sans Maj sur un clavier azerty : on prend aussi la touche « à »
            "0" | "à" => self.ed.recenter(),
            _ => return,
        }
        cx.notify();
    }

    fn key_up(&mut self, ev: &KeyUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if ev.keystroke.key == "space" && self.space {
            self.space = false;
            cx.notify();
        }
    }

    // ------------------------------------------------------------------ couleurs

    /// Une couleur choisie dans la palette ; elle sera encore là au prochain lancement.
    pub fn set_color(&mut self, hex: &str) {
        self.ed.set_color(hex);
        self.prefs.color = self.ed.color.clone();
        self.prefs.save();
    }

    /// Une couleur libre : elle s'applique et devient la pastille « dernière couleur ».
    pub fn pick(&mut self, target: Target, hex: String) {
        match target {
            Target::Ink => {
                // enregistré à la fin du geste, ou quand le code est tapé
                self.ed.set_color(&hex);
                self.prefs.color = hex.clone();
                self.prefs.remember(&hex);
            }
            Target::Background => {
                self.prefs.bg = hex;
                self.fit_ink();
            }
        }
    }

    pub fn add_color(&mut self) {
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

    /// La couleur que le sélecteur règle.
    pub fn target_color(&self, target: Target) -> String {
        match target {
            Target::Ink => self.ed.color.clone(),
            Target::Background => self.prefs.bg.clone(),
        }
    }

    /// Ouvre ou referme le sélecteur ; il part de la couleur actuelle.
    pub fn toggle_picker(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        if self.popup == Some(Popup::Picker(target)) {
            self.popup = None;
            return;
        }
        sound::play(Sound::Open);
        self.popup = Some(Popup::Picker(target));
        self.sync_picker(target, window, cx);
    }

    /// Le sélecteur repart de la couleur réglée si elle a changé ailleurs.
    pub fn sync_picker(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.target_color(target);
        if self.picker.shown.eq_ignore_ascii_case(&current) {
            return;
        }
        if let Some(hsv) = palette::hex_to_hsv(&current) {
            // une couleur grise garde la teinte d'avant
            let keep_hue = hsv[1] == 0.0 || hsv[2] == 0.0;
            self.picker.hsv = if keep_hue {
                [self.picker.hsv[0], hsv[1], hsv[2]]
            } else {
                hsv
            };
        }
        self.picker.shown = current.clone();
        self.picker
            .input
            .update(cx, |input, cx| input.set_value(current, window, cx));
    }

    /// Le carré ou la bande du sélecteur a bougé.
    pub fn picked_hsv(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let hex = palette::hsv_to_hex(self.picker.hsv);
        self.picker.shown = hex.clone();
        self.picker
            .input
            .update(cx, |input, cx| input.set_value(hex.clone(), window, cx));
        self.pick(target, hex);
    }

    fn hex_typed(
        &mut self,
        input: &Entity<InputState>,
        ev: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(Popup::Picker(target)) = self.popup.clone() else {
            return;
        };
        match ev {
            InputEvent::Change => {
                let text = input.read(cx).value().trim().to_lowercase();
                let text = if text.starts_with('#') {
                    text
                } else {
                    format!("#{text}")
                };
                if text.len() == 7
                    && let Some(hsv) = palette::hex_to_hsv(&text)
                {
                    // un gris garde la teinte d'avant, comme dans le carré
                    let keep_hue = hsv[1] == 0.0 || hsv[2] == 0.0;
                    self.picker.hsv = if keep_hue {
                        [self.picker.hsv[0], hsv[1], hsv[2]]
                    } else {
                        hsv
                    };
                    self.picker.shown = text.clone();
                    self.pick(target, text);
                    self.prefs.save();
                    cx.notify();
                }
            }
            InputEvent::PressEnter { .. } => {
                self.popup = None;
                cx.notify();
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------ réglages

    pub fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings {
            sound::play(Sound::Close);
            // le panneau reste le temps de s'effacer
            self.settings_closing = true;
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(160))
                    .await;
                this.update(cx, |this, cx| {
                    this.settings_closing = false;
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        self.settings = false;
        self.end_rename(false, window, cx);
        if self.popup == Some(Popup::Palettes)
            || self.popup == Some(Popup::Picker(Target::Background))
        {
            self.popup = None;
        }
    }

    pub fn start_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = crate::ui::settings::palette_name(self.prefs.active());
        let input = cx.new(|cx| {
            let mut s = InputState::new(window, cx);
            s.set_value(name, window, cx);
            s
        });
        let sub = cx.subscribe_in(
            &input,
            window,
            |this, input, ev: &InputEvent, window, cx| match ev {
                InputEvent::PressEnter { .. } => {
                    let name = input.read(cx).value().trim().to_string();
                    if !name.is_empty() {
                        this.prefs.rename_palette(&name);
                        this.prefs.save();
                    }
                    this.end_rename(true, window, cx);
                }
                InputEvent::Blur => this.end_rename(false, window, cx),
                _ => {}
            },
        );
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        self.rename = Some((input, sub));
        cx.notify();
    }

    /// Fin de la saisie du nom ; le clavier revient au canevas.
    pub fn end_rename(&mut self, _done: bool, _window: &mut Window, cx: &mut Context<Self>) {
        if self.rename.take().is_some() {
            cx.notify();
        }
    }
}

fn is_dark(a: WindowAppearance) -> bool {
    matches!(a, WindowAppearance::Dark | WindowAppearance::VibrantDark)
}

impl Render for Elvryn {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.title_text();
        if title != self.title {
            window.set_window_title(&title);
            self.title = title;
        }
        self.sync_sheet(cx);
        if let Some(Popup::Picker(target)) = self.popup {
            self.sync_picker(target, window, cx);
        }
        // Le sélecteur refermé, son champ disparaît mais gardait le clavier : les raccourcis ne
        // répondaient plus. Sans champ de saisie à l'écran, le clavier revient au canevas.
        let picker_open = matches!(self.popup, Some(Popup::Picker(_)));
        if !picker_open && self.rename.is_none() && !self.focus.is_focused(window) {
            window.focus(&self.focus, cx);
        }
        // le sélecteur refermé pendant un glissé : le geste se termine et la couleur est gardée
        if !picker_open && matches!(self.drag, Some(Drag::Square(_) | Drag::Hue(_))) {
            self.drag = None;
            self.prefs.save();
        }
        let c = self.colors();
        let full = window.is_fullscreen();
        div()
            .id("elvryn")
            .key_context("Elvryn")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_key_up(cx.listener(Self::key_up))
            .size_full()
            .flex()
            .flex_col()
            .bg(c.panel)
            .text_color(c.text)
            .font_family(FONT)
            .text_size(px(13.0))
            // dans le navigateur, la fenêtre qui accueille Elvryn a déjà sa barre de titre
            .when(!full && !cfg!(target_family = "wasm"), |d| {
                d.child(self.titlebar(window, cx))
            })
            .child(self.toolbar(window, cx))
            .child(
                div()
                    .flex_1()
                    .relative()
                    .overflow_hidden()
                    .child(
                        self.sheet
                            .clone()
                            .cached(gpui_kit::StyleRefinement::default().size_full()),
                    )
                    .child(self.overlay(cx))
                    .when(self.settings || self.settings_closing, |d| {
                        d.child(self.settings_panel(window, cx))
                    }),
            )
            .child(self.status_bar(cx))
            .children(self.dialog(cx))
    }
}
