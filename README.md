# Elvryn

Un carnet de croquis à canevas infini pour Windows, écrit en Rust avec [GPUI](https://www.gpui.rs/)
(le moteur d'interface de Zed) : rendu DirectX 11 par la carte graphique, texte net par DirectWrite.
Chaque trait est une suite de points, retracée à la taille de l'écran : le dessin reste net à tous les
zooms et un croquis enregistré pèse quelques kilo-octets.

C'est la version de bureau du Paint de mon portfolio : mêmes outils, mêmes raccourcis, même format de fichier `.dessin`.

## Installer

Télécharger `Elvryn.exe` dans les [releases](../../releases) et le lancer : c'est un seul fichier, sans installation
ni rien à placer à côté. L'interface est en français ou en anglais, en thème clair ou sombre.

## Compiler

```sh
cargo run             # version de développement
cargo build --release # target/release/Elvryn.exe, un seul fichier
cargo test --workspace
cargo build -p elvryn-core --target wasm32-unknown-unknown   # le moteur seul, en WebAssembly
```

Le moteur de dessin (`crates/elvryn-core` : modèle, format `.dessin`, historique, outils, caméra, géométrie des
traits, index spatial, export PNG) ne dépend d'aucune interface graphique ni du système ; l'application GPUI
l'habille (`src/`). L'interface s'appuie sur [gpui-component](https://github.com/longbridge/gpui-component)
pour les champs de saisie et les infobulles.

`ELVRYN_PERF=1` affiche dans la console le temps de tracé des traits à chaque image.

Le runtime C est lié dans l'exécutable (`.cargo/config.toml`). L'icône de l'exécutable est dessinée à la
compilation (`build.rs`) à partir du même tracé que celle de la fenêtre ; il faut le compilateur de
ressources du SDK Windows (`rc.exe`), sans quoi l'exécutable garde l'icône par défaut.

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

## Couleurs et palettes

La barre montre la palette choisie, puis la dernière couleur libre, puis le sélecteur de couleur.
Le sélecteur propose d'ajouter la couleur à la palette ; un clic droit sur une couleur la retire.
Dans les réglages (l'engrenage), on crée, renomme, supprime et choisit ses palettes. La palette
« Classique » reprend les dix couleurs de la version web.

## La fenêtre

La barre de titre est dessinée par l'application, à la manière de macOS : fermer (rouge), réduire (jaune),
agrandir ou restaurer (vert), avec leurs symboles au survol. On déplace la fenêtre par la barre, on
l'agrandit d'un double-clic, on la redimensionne par ses bords et ses angles. Ces gestes passent par
Windows lui-même : l'aimantation (Snap) contre les bords de l'écran, Win + flèches, et le menu des
dispositions de Windows 11 au survol de la pastille verte. Le liseré clair que Windows 11 trace autour des
fenêtres est retiré (`src/platform.rs`) ; restent l'ombre et les coins arrondis.

## Rendu

Le canevas a deux couches. La feuille (fond, grille, traits enregistrés) est une vue que GPUI réutilise telle
quelle tant que le dessin, la vue et le fond ne changent pas : bouger la souris ne retrace aucun trait. Le
calque (trait en cours, sélection, curseur) est redessiné à chaque mouvement. Chaque trait devient un chemin
épaissi avec des bouts et des jointures ronds, comme dans le navigateur, rempli par la carte graphique avec
un anticrénelage analytique ; seuls les traits visibles sont tracés, trouvés par l'index spatial du moteur,
et les points serrés à moins d'un pixel et quart sont sautés vus de loin.

Sur un dessin de 60 000 points entièrement visible, déplacer ou zoomer la vue retrace les traits en 10 à
12 ms par image (version optimisée).

## Réglages

Langue (français ou anglais), thème (celui de Windows, clair ou sombre), lissage du trait, couleur du fond,
palettes. Ils sont gardés dans `%APPDATA%\Elvryn\reglages.json`.

## Le format `.dessin`

Le JSON de la version web, écrit à l'octet près comme elle l'écrit :

```json
{"v":1,"bg":"#202124","cam":{"x":0,"y":0,"z":1},"o":[{"t":"b","c":"#f4f4f5","s":4,"sm":1,"p":[10.5,20,11.2,21.4]}]}
```

`t` vaut `b` (pinceau), `l` (ligne), `r` (rectangle) ou `e` (ellipse) ; `p` donne les coordonnées du monde à plat ;
`sm` vaut `1` quand le trait est lissé. Les fichiers de `crates/elvryn-core/tests/fixtures` sont produits par le code de
la version web (`node crates/elvryn-core/tests/fixtures/generer.mjs`) et les tests vérifient qu'ils se relisent et se réécrivent à l'identique.
