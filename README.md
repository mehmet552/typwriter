<img width="1920" height="1080" alt="Screenshot From 2026-10-04 23-44-09" src="https://github.com/user-attachments/assets/30648351-9eee-48cf-a66f-b14a27454aaf" />

<img width="1920" height="1080" alt="Screenshot From 2026-10-04 23-44-30" src="https://github.com/user-attachments/assets/e69dd60d-d00b-4418-948e-e8b2469c1c07" />

# Typwriter

A distraction-free, typewriter-themed writing application for Linux built with Rust, GTK4, and Libadwaita.

[![License: GPL-3.0](https://img.shields.io/badge/License-GPL%20v3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Platform: Linux](https://img.shields.io/badge/Platform-Linux-lightgrey.svg)]()

## Features

- **Authentic Mechanical Typewriter Experience**
  - Realistic typewriter audio with 6 keystroke variations, spacebar, backspace, carriage return, and end-of-line bell sounds.
  - Real-time animated typewriter chassis at the bottom of the window featuring moving typebars, a lifting ink ribbon, ink impact flash, and a sliding carriage with rotating platen knobs.
  - **Mechanical Margin Lock:** Reaching the end of a line rings the bell and locks typing until you press **Enter** to return the carriage; pasted text is automatically wrapped to fit line and page limits.
- **Paper Formats & Typography**
  - Switch between **A4** (`76 chars/line × 60 lines`), **A5** (`54 chars/line × 42 lines`), and **Novel / Book** (`44 chars/line × 60 lines`).
  - Adjustable monospace font size (`10 pt`, `11 pt`, `12 pt`, `14 pt`, `16 pt`).
- **Ambient Atmospheres**
  - Seamless looping background audio paired with subtle lighting and paper color themes, selectable from the **top-right header bar**:
    - **Silent** — Clean dark typewriter desk.
    - **Fireplace** — Warm amber glow and crackling fire.
    - **Rain** — Cool slate palette and steady rainfall.
    - **Night** — Deep midnight tones and evening ambiance.
    - **Jazz** — Vintage lounge warmth and vinyl jazz.
- **Document Support & Safety**
  - Open, edit, and save `.docx`, `.txt`, and `.md` files (with file-type filters and direct launch via `typwriter <file>` or your file manager).
  - Unsaved changes indicator and close confirmation dialog so work is never lost accidentally.
  - Live status bar showing word count, character count, current line, and column.
- **Focus Mode & Preferences**
  - Fullscreen mode (**F11**) for distraction-free writing.
  - Settings dialog for toggling the typewriter animation, typing sounds, ambient volume slider, paper format, font size, and **English / Turkish** UI language.

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+O` | Open document |
| `Ctrl+S` | Save document |
| `Ctrl+Shift+S` | Save document as |
| `F11` | Toggle fullscreen |

## Packages & Installation

You can download pre-built packages from [GitHub Releases](https://github.com/mehmet552/typwriter/releases) or install from the local `dist/` directory:

### Fedora / RHEL / openSUSE (`.rpm`)
```bash
sudo dnf install ./dist/typwriter-1.0.0-1.fc44.x86_64.rpm
```

### Ubuntu / Debian / Linux Mint / Pop!_OS (`.deb`)
```bash
sudo apt install ./dist/typwriter_1.0.0-1_amd64.deb
```

### Arch Linux / Manjaro / Universal Portable (`.tar.gz`)
```bash
tar -xzf ./dist/typwriter-1.0.0-linux-x86_64.tar.gz
cd typwriter-portable-1.0.0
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
