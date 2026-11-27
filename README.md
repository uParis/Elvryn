# Paint

Un carnet de croquis à canevas infini pour Windows, écrit en Rust avec eframe / egui.
Chaque trait est une suite de points, redessinée à chaque image : le dessin reste net à tous les zooms
et un croquis enregistré pèse quelques kilo-octets.

C'est la version de bureau du Paint du portfolio : mêmes outils, mêmes raccourcis, même format de fichier `.dessin`.

## Compiler

```sh
cargo run             # version de développement
cargo build --release # target/release/paint.exe, un seul fichier
cargo test
```

## Raccourcis

| Touche | Action |
| --- | --- |
| B | Pinceau |
| R, C, L | Rectangle, cercle, ligne |
| Maj | Carré, cercle parfait |
| E | Gomme : efface le trait entier qu'elle touche |
| S | Sélection : clic, Maj + clic pour ajouter, rectangle de sélection, glisser pour déplacer |
| Suppr | Supprimer la sélection |
| Ctrl + A | Tout sélectionner |
| Échap | Désélectionner |
| H, Espace maintenu, clic molette ou clic droit | Déplacer la vue |
| Molette | Zoom autour du curseur, de 8 % à 1600 % |
| Maj + molette | Défilement horizontal |
| Ctrl + Z | Annuler |
| Ctrl + Y, Ctrl + Maj + Z | Rétablir |
| G | Grille |
| 0 | Recentrer la vue sur le dessin |
| F | Plein écran |

Les réglages sont gardés dans `%APPDATA%\paint-rs\reglages.json`.
