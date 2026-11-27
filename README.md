# Elvryn

Un carnet de croquis à canevas infini pour Windows, écrit en Rust avec eframe / egui.
Chaque trait est une suite de points, redessinée à chaque image : le dessin reste net à tous les zooms
et un croquis enregistré pèse quelques kilo-octets.

C'est la version de bureau du Paint de mon portfolio : mêmes outils, mêmes raccourcis, même format de fichier `.dessin`.

## Compiler

```sh
cargo run             # version de développement
cargo build --release # target/release/Elvryn.exe, un seul fichier
cargo test
```

## Raccourcis

| Touche | Action |
| --- | --- |
| Ctrl + N | Nouveau croquis |
| Ctrl + O | Ouvrir |
| Ctrl + S | Enregistrer |
| Ctrl + Maj + S | Enregistrer sous |
| Ctrl + Maj + E | Exporter en PNG : tout le dessin, marge de 24, échelle 2, 4000 px au plus |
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

Un fichier `.dessin` peut aussi être passé en argument (`Elvryn.exe croquis.dessin`), ce que fait « Ouvrir avec » de Windows.

## Le format `.dessin`

Le JSON de la version web, écrit à l'octet près comme elle l'écrit :

```json
{"v":1,"bg":"#202124","cam":{"x":0,"y":0,"z":1},"o":[{"t":"b","c":"#f4f4f5","s":4,"sm":1,"p":[10.5,20,11.2,21.4]}]}
```

`t` vaut `b` (pinceau), `l` (ligne), `r` (rectangle) ou `e` (ellipse) ; `p` donne les coordonnées du monde à plat ;
`sm` vaut `1` quand le trait est lissé. Les fichiers de `tests/fixtures` sont produits par le code de la version web
(`node tests/fixtures/generer.mjs`) et les tests vérifient qu'ils se relisent et se réécrivent à l'identique.

La barre d'outils reprend celle de la version web ; ses icônes sont dessinées en vectoriel,
nettes à toutes les tailles. Le thème clair ou sombre suit celui de Windows. Le panneau des
réglages (l'engrenage) règle le lissage du trait, la grille et la couleur du fond.

Les réglages sont gardés dans `%APPDATA%\Elvryn\reglages.json`.
