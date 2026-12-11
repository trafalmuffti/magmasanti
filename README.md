# MAGMASANTI

**A brutalist desktop environment, written in Rust.**

No shadows. No gradients. No rounded corners. No translucency.
Everything is a rectangle, outlined in hard 2px black, set in grey and black,
interrupted by exactly one yellow: `#FFD400`.

![Desktop](screenshots/01-desktop.png)
![All apps](screenshots/05-all-apps.png)

## Design

| Element | Value |
|---|---|
| Black | `#0A0A0A` |
| Dark grey | `#1E1E1E` / `#2B2B2B` |
| Mid grey | `#7A7A7A` |
| Light grey | `#C8C8C8` |
| Desktop background | `#6E6E6E` / `#8A8A8A` |
| Yellow accent | `#FFD400` — active indicator, title accent block, selection, cursor, focus |

Rules: flat rectangles only · 2px black borders · flat buttons · yellow is earned, never decorative wallpaper.

## Fonts

| Role | Font | Fallback |
|---|---|---|
| Headers | Oswald Bold | DejaVu Sans Bold |
| Body / UI | Archivo Narrow Bold | DejaVu Sans Bold |
| Editable / terminal | Courier Prime Bold (Courier New equivalent) | DejaVu Sans Mono |

Fonts are OFL-licensed Google Fonts in `assets/fonts/` — see `assets/fonts/FONTS.md`.
Re-download with `./scripts/fetch-fonts.sh`. Text is rasterised with the
[`rusttype`](https://crates.io/crates/rusttype) crate, with a glyph cache.

## Architecture

```
src/
  main.rs      entry point, winit event loop, --screenshot mode
  theme.rs     palette + metrics constants (the whole palette lives here)
  canvas.rs    Vec<u32> framebuffer: filled rects, 2px outlines, clipping
  text.rs      font loading (rusttype), measure + draw, glyph cache
  shell.rs     desktop, top bar, taskbar, START menu, window manager
               (focus / z-order, title-bar drag, minimise, close)
  widgets.rs   reusable widgets — the progress bar lives here
  icons.rs     window-button icons: SVG sources (assets/icons/) rasterized
               with resvg at startup, blitted as bitmaps
  filetype.rs  content-based file classification (file(1) style: magic
               signatures, byte-order marks, UTF-8 / legacy-text heuristics)
assets/icons/  minimize.svg, maximize.svg, restore.svg, close.svg
  apps/
    editor.rs    text editor
    terminal.rs  terminal emulator
    files.rs     file explorer
```

Dependencies (kept deliberately small): `rusttype`, `resvg` (window-button
SVG icons), `winit`, `softbuffer`, `image` (PNG only). No egui, no iced —
all drawing is custom software rendering.

## Window buttons

All three window buttons are SVG, rasterized with `resvg`
(`assets/icons/`, rendered by `src/icons.rs`):

- **Minimize** — a flat bar.
- **Maximize** — an X with elongated points at each tip, fullscreen style.
  Clicking fills the desktop between the top bar and the taskbar; the
  button then shows the restore icon (overlapping squares) and clicking
  again restores the previous size. Maximize is a **toolkit option**: the
  shell offers it to every application, and an application that does not
  use it says so in its own module with `USES_MAXIMIZE: bool = false`.
  **None of the current applications use it** — the Editor, Terminal, and
  File Explorer all declare `USES_MAXIMIZE = false`, so their windows
  show only minimize and close. A new application gets the button unless
  it declares otherwise (and the shell will not compile a new app kind
  until it makes the declaration).
- **Close** — a circle with a dot in the middle.

## Run

```sh
cargo run --release
```

## Screenshots (headless)

```sh
cargo run --release -- --screenshot screenshots
```

Writes `01-desktop.png`, `02-terminal.png`, `03-editor.png`,
`04-files.png`, `05-all-apps.png`, `06-progress.png` at 1280×800 without
opening a window.

## Widgets

**Progress bar** (`src/widgets.rs`) — a black rectangle; the empty portion
is filled light grey and the progress itself is yellow, growing from the
left. Flat, rectangular, no shadow, like everything else. The File
Explorer's STORAGE band uses it to show real filesystem usage (`df`) for
the directory being browsed, with a percentage and free-space label.

## Controls

- Double-click a desktop icon (EDITOR / TERMINAL / FILES) to launch it
- Drag a window by its black title bar; the SVG buttons minimise (bar),
  maximise / restore (fullscreen X / overlapping squares), and close
  (circle with a dot)
- Click a taskbar button to raise / focus a window; START opens the launch menu
- Editor: type, arrows, Backspace, Enter — NEW / OPEN / SAVE act on the path
  shown in the toolbar (default `./note.txt`)
- Terminal: type a command, Enter runs it
- Files: click selects (yellow), double-click enters a folder or opens a
  text file in the Editor, `^ UP` goes to the parent directory

## Apps

1. **Text Editor** — multiline buffer, yellow block cursor, line/column status,
   working NEW / OPEN / SAVE.
2. **Terminal Emulator** — black ground, `magmasanti:~$` prompt.
   Built-ins: `help`, `echo`, `pwd`, `ls`, `cd`, `cat`, `clear`, `date`,
   `uname`, `whoami`, `about`. Anything else runs via `sh -c` (output capped).
3. **File Explorer** — folders first (yellow square marker), files with a grey
   square, name + type/size columns, path bar, item-count status bar, and a
   STORAGE progress bar (black rectangle, light grey empty, yellow used).
   Files are classified **by content, never by extension** (`filetype.rs`):
   magic signatures (PNG, JPEG, GIF, PDF, ZIP, GZIP, ELF, SQLite, MP3, WAV),
   byte-order marks, then UTF-8 / legacy-encoding heuristics over the first
   8 KiB. The type column shows the result (TEXT, PNG IMAGE, ELF BINARY,
   UTF-16 TEXT, …). Only TEXT opens in the Editor; anything else is refused
   with the reason in the status bar. The Editor's own OPEN applies the same
   classification and refuses files over 4 MB.

## License

See the repository LICENSE file. Fonts are under the SIL Open Font License 1.1.
