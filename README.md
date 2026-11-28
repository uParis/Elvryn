# Elvryn

**An infinite canvas for sketching and taking notes on Windows. Fast, light, simple.**

![Elvryn](docs/screenshot.png)

Elvryn is a drawing and note-taking app built around three things: speed, tiny save files and
simplicity. Unlike Krita, GIMP or Photoshop, it does not paint pixels. Every brush stroke is kept as
a short list of points and drawn live, a bit like an SVG. Zoom in as far as you want and your lines
stay sharp; a page full of notes weighs only a few kilobytes.

Think of it as a digital notebook or a brainstorming board: notes, sketches, diagrams, mind maps,
ideas thrown on a page that never runs out. It is not meant to replace painting software that works
with bitmap images.

**Coming from Lorien?** You will feel at home. Elvryn follows the same idea, an endless canvas made
of strokes rather than pixels, and keeps building on it.

## Download

1. Get `Elvryn.exe` from the [latest release](../../releases/latest).
2. Double-click it. That's it: one file, nothing to install.

Windows may show a SmartScreen warning the first time, because the app is not signed yet. Click
**More info**, then **Run anyway**.

## What you can do

- **Draw on a canvas with no edges**: pan anywhere, zoom from 8% to 1600%, lines stay crisp at every zoom.
- **Brush, line, rectangle, ellipse**: hold Shift for a perfect square or circle. Strokes can be smoothed as you draw.
- **Erase whole strokes** with one touch of the eraser, no rubbing.
- **Select, move and delete** strokes: click, Shift + click, or drag a box around them.
- **Your own color palettes**: create, rename and switch palettes, pick any color, right-click a color to remove it.
- **Export to PNG, SVG or PDF**: the whole drawing, with a margin, on its background color. SVG and PDF stay sharp at any size.
- **Undo and redo** everything.
- **Light or dark theme**, or follow Windows. English by default, French in one click.
- **Grid**, full screen, recenter on your drawing in one key.
- **Small files**: drawings are saved as `.dessin` files of a few kilobytes. Open them with Elvryn from the Windows **Open with** menu.
- Quiet interface sounds, which you can turn off in the settings.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| Ctrl + N | New sketch |
| Ctrl + O | Open |
| Ctrl + S | Save |
| Ctrl + Shift + S | Save as |
| Ctrl + Shift + E | Export as PNG, SVG or PDF |
| B | Brush |
| R, C, L | Rectangle, ellipse, line |
| Shift (while drawing) | Perfect square or circle |
| E | Eraser: removes the whole stroke it touches |
| S | Select: click, Shift + click to add, drag a box, drag to move |
| Delete | Delete the selection |
| Ctrl + A | Select all |
| Esc | Deselect |
| H, hold Space, middle or right click | Move around |
| Mouse wheel | Zoom around the cursor |
| Shift + mouse wheel | Scroll sideways |
| Ctrl + Z | Undo |
| Ctrl + Y, Ctrl + Shift + Z | Redo |
| G | Grid |
| 0 | Recenter on the drawing |
| F | Full screen |

## Settings

Click the gear at the right of the toolbar to choose the language (English or French), the theme,
stroke smoothing, sounds, the background color and your palettes. Settings are kept in
`%APPDATA%\Elvryn\settings.json`.

## Build from source

You need [Rust](https://rustup.rs/). Then:

```sh
cargo build --release   # target/release/Elvryn.exe
cargo test --workspace
```
