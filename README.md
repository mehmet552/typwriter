<img width="1920" height="1080" alt="Screenshot From 2026-10-04 23-44-09" src="https://github.com/user-attachments/assets/30648351-9eee-48cf-a66f-b14a27454aaf" />

<img width="1920" height="1080" alt="Screenshot From 2026-10-04 23-44-30" src="https://github.com/user-attachments/assets/e69dd60d-d00b-4418-948e-e8b2469c1c07" />

# Typwriter

A distraction-free, bilingual (English / Turkish) typewriter-themed writing application for Linux built with Rust, GTK4, and Libadwaita.

[![License: GPL-3.0](https://img.shields.io/badge/License-GPL%20v3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Platform: Linux](https://img.shields.io/badge/Platform-Linux-lightgrey.svg)]()

## Features

- **Authentic Mechanical Typewriter Experience**
  - Realistic typewriter audio with 6 keystroke variations, spacebar, backspace, carriage return, and end-of-line bell sounds.
  - Real-time animated typewriter chassis at the bottom of the window featuring moving typebars, a lifting ink ribbon, ink impact flash, and a sliding carriage with rotating platen knobs.
  - **Mechanical Margin Lock & Multi-Page Writing:** Reaching the end of a line rings the bell and locks typing until you press **Enter** to return the carriage; pasted text wraps cleanly to fit the line width while supporting unlimited pages.
- **Standard Paper Formats & 11 pt Typography**
  - **A4** (real `210 × 297 mm` / `794 × 1123 px` at 96 DPI, `76 chars/line × 60 lines/page`, `11 pt` default).
  - **A5** (`148 × 210 mm` / `559 × 794 px`, `54 chars/line × 42 lines/page`).
  - **Novel / Book** (standard `5.5" × 8.5"` trade paperback, `528 × 816 px`, `44 chars/line × 36 lines/page`).
  - Adjustable monospace font size (`10 pt`, `11 pt`, `12 pt`, `14 pt`, `16 pt`).
- **Ambient Atmospheres**
  - Seamless looping background audio paired with subtle lighting and paper color themes, selectable from the **top-right header bar**:
    - **Silent** — Clean dark typewriter desk.
    - **Fireplace** — Warm amber glow and crackling fire.
    - **Rain** — Cool slate palette and steady rainfall.
    - **Night** — Deep midnight tones and evening ambiance.
    - **Jazz** — Vintage lounge warmth and vinyl jazz.
- **Bilingual UI (`EN` / `TR`) & Persistent Preferences**
  - Auto-detects system language on first launch and includes a **1-click `TR` / `EN` language switch button** in the header bar (as well as in Settings).
  - All preferences (language, paper format, font size, animation, typing sounds, ambient volume, and atmosphere) are automatically saved to `~/.config/typwriter/settings.conf`.
- **Document Support & Data Safety**
  - Create, open, edit, search (`Ctrl+F`), and save `.docx`, `.txt`, and `.md` files (with file-type filters and direct launch via `typwriter <file>` or your file manager). Other extensions are rejected.
  - DOCX import and export currently handle plain text; formatting, images, and tables are not preserved.
  - Unsaved changes guard on New (`Ctrl+N`), Open (`Ctrl+O`), and window close, plus automatic 30-second recovery drafts stored separately per application window under `~/.local/share/typwriter/`.
  - Live status bar showing current page, line, column, word count, and character count.
- **Distraction-Free Focus Mode**
  - Launches directly into **Focus Mode**, hiding the top header bar, language/atmosphere controls, and bottom status bar so only your typewriter and paper remain.
  - Click the subtle **Pause Focus** button in the top-right corner (or press **F9**) at any time to reveal the full interface, then click **Resume Focus** when ready to write again.
  - Fullscreen mode (**F11**) for complete immersion.

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+N` | New document |
| `Ctrl+O` | Open document |
| `Ctrl+S` | Save document |
| `Ctrl+Shift+S` | Save document as |
| `Ctrl+F` | Find in text |
| `F9` | Pause / Resume focus mode |
| `F11` | Toggle fullscreen focus mode |

## Packages & Installation

You can download pre-built packages from [GitHub Releases](https://github.com/mehmet552/typwriter/releases). Package names include the release version and target architecture; use the matching file published for your release.

### Fedora / RHEL / openSUSE (`.rpm`)
```bash
sudo dnf install ./dist/typwriter-<version>-1.<distribution>.<architecture>.rpm
```

### Ubuntu / Debian / Linux Mint / Pop!_OS (`.deb`)
```bash
sudo apt install ./dist/typwriter_<version>-1_<architecture>.deb
```

### Arch Linux / Manjaro / Universal Portable (`.tar.gz`)
```bash
tar -xzf ./dist/typwriter-<version>-linux-<architecture>.tar.gz
cd typwriter-portable-<version>
./install.sh
```

## Build From Source

### Dependencies
- Rust & Cargo (`1.70+`)
- GTK4 (`gtk4-devel` / `libgtk-4-dev`)
- Libadwaita (`libadwaita-devel` / `libadwaita-1-dev`)
- ALSA (`alsa-lib-devel` / `libasound2-dev`)

### Build & Run
```bash
cargo build --release
cargo run --release
```

To build all distribution packages (`.rpm`, `.deb`, and `.tar.gz`) into `dist/`:
```bash
./package.sh
```

## License

This project is licensed under the **GNU General Public License v3.0 or later** (`GPL-3.0-or-later`). See [LICENSE](LICENSE) for details.

## Contributing

Bug reports and pull requests are welcome!
