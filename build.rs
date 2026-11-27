//! Donne son icône et sa description à l'exécutable Windows.
//!
//! L'icône est dessinée ici même, à la compilation, à partir du même tracé vectoriel que
//! l'icône de la fenêtre : aucun fichier image dans le dépôt.

use std::path::PathBuf;

// le script ne se sert que du dessin, pas des pixels pour la fenêtre
#[allow(dead_code)]
#[path = "src/ui/app_icon.rs"]
mod app_icon;

/// Les tailles qu'utilise Windows, de la barre des tâches à l'Explorateur.
const SIZES: [u32; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];

fn main() {
    println!("cargo:rerun-if-changed=src/ui/app_icon.rs");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let ico = out.join("elvryn.ico");
    std::fs::write(&ico, ico_file()).expect("écriture de l'icône");

    let mut res = winresource::WindowsResource::new();
    res.set_icon(&ico.to_string_lossy());
    res.set("ProductName", "Elvryn");
    res.set("FileDescription", "Elvryn");
    res.set("OriginalFilename", "Elvryn.exe");
    // sans le compilateur de ressources de Windows, l'exécutable garde l'icône par défaut
    if let Err(e) = res.compile() {
        println!("cargo:warning=icône de l'exécutable non intégrée : {e}");
    }
}

/// Un fichier .ico : un en-tête, une entrée par taille, puis chaque image en PNG.
fn ico_file() -> Vec<u8> {
    let images: Vec<Vec<u8>> = SIZES
        .iter()
        .map(|&s| {
            app_icon::pixmap(s)
                .and_then(|pm| pm.encode_png().ok())
                .expect("dessin de l'icône")
        })
        .collect();
    let mut out = Vec::new();
    out.extend(0u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend((SIZES.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * SIZES.len() as u32;
    for (size, png) in SIZES.iter().zip(&images) {
        // 256 s'écrit 0 dans un octet
        let side = if *size >= 256 { 0 } else { *size as u8 };
        out.extend([side, side, 0, 0]);
        out.extend(1u16.to_le_bytes());
        out.extend(32u16.to_le_bytes());
        out.extend((png.len() as u32).to_le_bytes());
        out.extend(offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for png in images {
        out.extend(png);
    }
    out
}
