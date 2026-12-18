//! Le fichier du croquis : son chemin, ce qui a été enregistré, et les boîtes de dialogue de Windows,
//! ouvertes à part pour que la fenêtre reste dessinée pendant qu'elles sont affichées.

use std::path::{Path, PathBuf};

use rfd::AsyncFileDialog;

use crate::doc::format::{self, Sketch};
use crate::i18n::tr;

pub const EXT: &str = "dessin";

#[derive(Default)]
pub struct File {
    pub path: Option<PathBuf>,
    /// Révision du dessin au dernier enregistrement ou à l'ouverture.
    saved: u64,
}

impl File {
    /// Un croquis neuf, pas encore enregistré.
    pub fn blank(rev: u64) -> Self {
        Self {
            path: None,
            saved: rev,
        }
    }

    pub fn opened(path: PathBuf, rev: u64) -> Self {
        Self {
            path: Some(path),
            saved: rev,
        }
    }

    pub fn name(&self) -> String {
        self.path.as_deref().and_then(Path::file_name).map_or_else(
            || tr().untitled.into(),
            |n| n.to_string_lossy().into_owned(),
        )
    }

    pub fn modified(&self, rev: u64) -> bool {
        rev != self.saved
    }

    pub fn saved_at(&mut self, path: PathBuf, rev: u64) {
        self.path = Some(path);
        self.saved = rev;
    }
}

/// Lit un croquis sur le disque.
pub fn read(path: &Path) -> Result<Sketch, String> {
    let t = tr();
    let bytes = std::fs::read(path)
        .map_err(|e| t.fill(t.cannot_open, &[&display(path), &e.to_string()]))?;
    let text = String::from_utf8(bytes).map_err(|_| t.not_a_sketch.to_owned())?;
    format::read(&text).map_err(|_| t.not_a_sketch.to_owned())
}

/// Écrit d'abord à côté, puis remplace : un enregistrement interrompu ne laisse jamais
/// un croquis à moitié écrit.
#[cfg(not(target_family = "wasm"))]
pub fn write(path: &Path, bytes: impl AsRef<[u8]>) -> std::io::Result<()> {
    let tmp = with_ext(path.to_path_buf(), "tmp");
    std::fs::write(&tmp, bytes)
        .and_then(|()| std::fs::rename(&tmp, path))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
}

#[cfg(target_family = "wasm")]
static FRESH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Dans le navigateur : le prochain croquis enregistré n'a encore jamais été écrit.
#[cfg(target_family = "wasm")]
pub fn set_fresh(on: bool) {
    FRESH.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Dans le navigateur, « enregistrer » confie le fichier à la page qui accueille Elvryn (le
/// bureau du portfolio le pose sur le bureau), ou à défaut le télécharge sous son nom.
#[cfg(target_family = "wasm")]
pub fn write(path: &Path, bytes: impl AsRef<[u8]>) -> std::io::Result<()> {
    use wasm_bindgen::JsCast;
    let fail = |what: &str| std::io::Error::other(what.to_owned());
    let name = display(path);
    let fresh = FRESH.swap(false, std::sync::atomic::Ordering::Relaxed);
    let mime = match path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("pdf") => "application/pdf",
        _ => "application/json",
    };
    let window = web_sys::window().ok_or_else(|| fail("window"))?;
    let document = window.document().ok_or_else(|| fail("document"))?;
    let data = js_sys::Uint8Array::from(bytes.as_ref());
    if crate::web::post(
        "file",
        &[
            ("name", name.as_str().into()),
            ("mime", mime.into()),
            ("data", data.clone().into()),
            ("fresh", fresh.into()),
        ],
    ) {
        return Ok(());
    }
    let parts = js_sys::Array::of1(&data);
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts)
        .map_err(|_| fail("blob"))?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(|_| fail("url"))?;
    let a: web_sys::HtmlAnchorElement = document
        .create_element("a")
        .map_err(|_| fail("a"))?
        .dyn_into()
        .map_err(|_| fail("a"))?;
    a.set_href(&url);
    a.set_download(&name);
    a.click();
    Ok(())
}

/// Un croquis lu dans le navigateur : son nom et son contenu.
#[cfg(target_family = "wasm")]
pub fn read_bytes(name: &str, bytes: Vec<u8>) -> Result<Sketch, String> {
    let t = tr();
    let _ = name;
    let text = String::from_utf8(bytes).map_err(|_| t.not_a_sketch.to_owned())?;
    format::read(&text).map_err(|_| t.not_a_sketch.to_owned())
}

/// « Ouvrir » : les croquis, et le JSON de la version web.
pub fn open_dialog() -> AsyncFileDialog {
    AsyncFileDialog::new()
        .set_title(tr().open_title)
        .add_filter(tr().sketch_filter, &[EXT])
        .add_filter("JSON", &["json"])
}

/// « Enregistrer sous », dans le dossier du croquis s'il en a un.
pub fn save_dialog(current: Option<&Path>, name: &str) -> AsyncFileDialog {
    let mut dialog = AsyncFileDialog::new()
        .set_title(tr().save_title)
        .add_filter(tr().sketch_filter, &[EXT])
        .set_file_name(name);
    if let Some(dir) = current.and_then(Path::parent) {
        dialog = dialog.set_directory(dir);
    }
    dialog
}

/// « Exporter » : PNG, SVG ou PDF. Le nom n'a pas d'extension : Windows met celle du type choisi.
pub fn export_dialog() -> AsyncFileDialog {
    let t = tr();
    AsyncFileDialog::new()
        .set_title(t.export_title)
        .add_filter(t.png_filter, &["png"])
        .add_filter(t.svg_filter, &["svg"])
        .add_filter(t.pdf_filter, &["pdf"])
        .set_file_name(t.png_file)
}

/// Ajoute l'extension quand elle manque.
pub fn with_ext(path: PathBuf, ext: &str) -> PathBuf {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
    {
        return path;
    }
    let mut s = path.into_os_string();
    s.push(".");
    s.push(ext);
    s.into()
}

pub fn display(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extension_is_added_only_when_missing() {
        assert_eq!(
            with_ext("a/Croquis".into(), EXT),
            PathBuf::from("a/Croquis.dessin")
        );
        assert_eq!(
            with_ext("a/Croquis.DESSIN".into(), EXT),
            PathBuf::from("a/Croquis.DESSIN")
        );
        assert_eq!(
            with_ext("a/plan.v2".into(), EXT),
            PathBuf::from("a/plan.v2.dessin")
        );
    }

    #[test]
    fn a_saved_sketch_reads_back() {
        let dir = std::env::temp_dir().join(format!("elvryn-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("essai.dessin");
        let text = r##"{"v":1,"bg":"#202124","cam":{"x":0,"y":0,"z":1},"o":[{"t":"l","c":"#e5484d","s":4,"p":[0,0,10,10]}]}"##;
        write(&path, text).unwrap();
        write(&path, text).unwrap(); // remplacer un fichier existant
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        assert!(!dir.join("essai.dessin.tmp").exists());
        assert_eq!(read(&path).unwrap().items.len(), 1);
        std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        assert_eq!(read(&path).unwrap_err(), tr().not_a_sketch);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_file_knows_when_the_drawing_changed() {
        let mut f = File::default();
        assert_eq!(f.name(), tr().untitled);
        assert!(!f.modified(0));
        assert!(f.modified(3));
        f.saved_at("x/Plan.dessin".into(), 3);
        assert!(!f.modified(3));
        assert_eq!(f.name(), "Plan.dessin");
    }
}
