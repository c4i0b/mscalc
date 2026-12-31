# 🪟 mscalc

[![crates.io](https://img.shields.io/crates/v/mscalc.svg)](https://crates.io/crates/mscalc)
[![crates.io downloads](https://img.shields.io/crates/d/mscalc.svg)](https://crates.io/crates/mscalc)
[![license](https://img.shields.io/crates/l/mscalc.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)
[![platform](https://img.shields.io/badge/platform-linux-lightgrey.svg)](#-installation)
[![COPR](https://copr.fedorainfracloud.org/coprs/caiobruno/fedora-packages/package/mscalc/status_image/last_build.png)](https://copr.fedorainfracloud.org/coprs/caiobruno/fedora-packages/package/mscalc/)
[![openSUSE](https://img.shields.io/badge/openSUSE-Tumbleweed%20%7C%20Slowroll-73ba25.svg)](https://build.opensuse.org/package/show/home:caiobruno/mscalc)

> **Windows Calculator for Linux, rebuilt in Rust with egui.**

mscalc is a clean-room desktop calculator that recreates the Windows Calculator
experience on Linux: the full mode lineup, Windows 11 styling, keyboard-driven
workflow and system-aware theming, all in native Rust.

mscalc is an independent project and is **not affiliated with or endorsed by
Microsoft**.

## 💡 Why mscalc?

- 🪟 **Familiar Windows Calculator workflow on Linux**: for those already used to the Windows Calculator's behavior and features, mscalc brings an equivalent native experience on Linux for everyday productivity without changing habits.
- 🎯 **Behavior fidelity**: a clean-room port/recreation that preserves as much of the original behavior, keypad layouts, shortcuts and edge cases as possible.
- ⚡ **Fast and lightweight**: native Rust + egui starts quickly and stays light on CPU and memory.
- 🌗 **Native system integration**: light/dark preference and accent color are picked up from the desktop by default.
- 🌍 **12 languages**, locale-aware number formats and dates.
- ⌨️ **Keyboard-first**: Windows-style shortcuts for modes, memory, history, copy/paste and settings.
- 📴 **Fully local and offline**: no accounts, no telemetry, no network calls.
- 🧱 **Clean Rust core**: calculator logic is pure Rust and tested without a display; egui only renders state and forwards input.

## 📸 Screenshots

The app follows the desktop's light/dark preference and accent color by default.
Standard is shown in light mode; the remaining modes are shown in dark mode.

| Standard (light) | Scientific (dark) | Programmer (dark) |
|:---:|:---:|:---:|
| <img src="docs/assets/screenshots/standard-light.png" width="230" alt="Standard mode in light theme"> | <img src="docs/assets/screenshots/scientific-dark.png" width="230" alt="Scientific mode"> | <img src="docs/assets/screenshots/programmer-dark.png" width="230" alt="Programmer mode"> |

| Date Calculation (dark) | Unit Converter (dark) | Graphing (dark) |
|:---:|:---:|:---:|
| <img src="docs/assets/screenshots/date-dark.png" width="230" alt="Date Calculation mode with calendar picker"> | <img src="docs/assets/screenshots/unit-dark.png" width="230" alt="Unit Converter mode"> | <img src="docs/assets/screenshots/graphing-dark.png" width="230" alt="Graphing mode with two curves"> |

The mode menu exposes every calculator mode and converter category, and the
settings panel covers formatting, theme and language:

| Mode menu | Mode menu (scrolled) | Settings |
|:---:|:---:|:---:|
| <img src="docs/assets/screenshots/menu-dark.png" width="230" alt="Mode menu with calculator modes and converter categories"> | <img src="docs/assets/screenshots/menu-dark-bottom.png" width="230" alt="Scrolled mode menu with remaining converter categories and settings"> | <img src="docs/assets/screenshots/settings-dark.png" width="230" alt="Settings panel with number format, theme and language"> |

System accent colors on the Standard mode (dark system theme):

| Purple accent | Green accent | Orange accent |
|:---:|:---:|:---:|
| <img src="docs/assets/screenshots/standard-dark-purple.png" width="230" alt="Standard mode with purple system accent"> | <img src="docs/assets/screenshots/standard-dark-green.png" width="230" alt="Standard mode with green system accent"> | <img src="docs/assets/screenshots/standard-dark-orange.png" width="230" alt="Standard mode with orange system accent"> |

## ✨ Features

### 🔢 Standard

- Windows-style immediate execution, editing, percent and unary operations.
- Multi-slot memory list (`MC`/`MR`/`M+`/`M-`/`MS` + `M` flyout).
- Operation history panel with copy and delete actions.

### 🔬 Scientific

- Official 5×7 keypad with Shift/2nd alternate functions.
- Hyperbolic and inverse functions, DMS, factorial and constants `π`/`e`.
- Angle units (degrees, radians, gradians), memory and history.

### 👾 Programmer

- DEC/HEX/OCT/BIN rows and BYTE/WORD/DWORD/QWORD widths.
- Bitwise operations, arithmetic/logical/rotate shifts and bit-flip panel.
- Memory, parentheses and Windows-style programmer shortcuts.

### 📅 Date Calculation

- Calendar picker, date difference and add/subtract modes.
- Localized date formats and instant result card.

### 📏 Unit Converter

- Bidirectional editable From/To fields and 3×5 keypad.
- Converter categories for Volume, Length, Weight and mass, Temperature,
  Energy, Area, Speed, Time, Power, Data, Pressure and Angle, available
  directly from the mode menu like the original (Currency omitted while
  offline).

### 📈 Graphing

- Responsive graph/keypad layout with multiple expressions.
- Zoom, pan and reset viewport controls; auto-range, trace, table and function
  analysis.
- On-screen equation keypad with Trig, Func and Inequality menus.

### ⚙️ Settings, themes and localization

- Number format setting: system locale, `1,234.56` or `1.234,56`, with system
  detection through `LC_ALL` / `LC_NUMERIC` / `LANG`.
- Light and dark themes following the system preference and accent color by
  default (`--theme light|dark|system`), with the original blue palette as
  fallback.
- Settings persisted atomically under the user config directory; last mode and
  converter category are restored on launch.
- Fluent localization (`.ftl`) for English, Español, 简体中文, Français, Deutsch,
  日本語, Русский, Português, Italiano, 한국어, Bahasa Indonesia and Türkçe.
- Keyboard and clipboard support: memory shortcuts, official mode shortcuts
  (`Alt+1..5`, `Ctrl+E`), history (`Ctrl+H`, `Ctrl+Shift+D`), settings
  (`F1` / `Ctrl+,`) and copy/paste.
- Bundled Inter font and subset Noto Sans CJK fallbacks (SIL Open Font License
  1.1, `assets/fonts/OFL-Inter.txt` and `assets/fonts/OFL-NotoSansCJK.txt`).
- Deterministic headless screenshots through `--screenshot <file.png>`.

## 📦 Installation

### 🦀 From crates.io (recommended)

Requires Rust 1.88 or newer and the Linux GUI build dependencies (X11, Wayland,
OpenGL and `pkg-config`):

```sh
cargo install mscalc
```

This installs the `mscalc` binary into Cargo's bin directory. To also install
the desktop entry and scalable icon, use the Fedora package or the prebuilt
release installer below.

### 🐧 Fedora (COPR)

Prebuilt RPM packages are available for Fedora stable releases, Rawhide and
EPEL 10 from the
[mscalc COPR package](https://copr.fedorainfracloud.org/coprs/caiobruno/fedora-packages/package/mscalc/):

```sh
sudo dnf copr enable caiobruno/fedora-packages
sudo dnf install mscalc
```

The RPM pulls the required X11, Wayland and OpenGL runtime libraries and
installs the `mscalc` binary, desktop entry and scalable icon.

### 🦎 openSUSE (OBS)

Prebuilt RPM packages are available for openSUSE Tumbleweed and Slowroll from
the `home:caiobruno` OBS repository:

**openSUSE Tumbleweed:**

```sh
sudo zypper addrepo -f https://download.opensuse.org/repositories/home:/caiobruno/opensuse_tumbleweed/home:caiobruno.repo
sudo zypper refresh
sudo zypper install mscalc
```

**openSUSE Slowroll:**

```sh
sudo zypper addrepo -f https://download.opensuse.org/repositories/home:/caiobruno/opensuse_slowroll/home:caiobruno.repo
sudo zypper refresh
sudo zypper install mscalc
```

### 📥 Prebuilt Linux binary

Get the latest release, including desktop entry and icon, with one command:

```sh
curl -fsSL https://github.com/c4i0b/mscalc/releases/latest/download/install.sh | bash
```

This installs `mscalc` to `$HOME/.local/bin`, the desktop entry to
`$HOME/.local/share/applications` and the icon to
`$HOME/.local/share/icons/hicolor/scalable/apps`. Set `PREFIX` for a system
install and `DESTDIR` for a staged install:

```sh
curl -fsSL https://github.com/c4i0b/mscalc/releases/latest/download/install.sh | sudo PREFIX=/usr bash
```

Uninstall with the same prefix:

```sh
curl -fsSL https://github.com/c4i0b/mscalc/releases/latest/download/install.sh | bash -s -- --uninstall
```

To install a specific release, append `-s -- --version 0.1.0`.

## 🚀 Usage

```sh
mscalc                     # launch the calculator
mscalc --mode sci          # start in std, sci, prog, date, unit or graph
mscalc --theme dark        # light, dark or system
mscalc --version           # print the version
mscalc --screenshot out.png
```

## 🛠️ Development

Development is reference-driven: we study the official Windows Calculator and
verify builds and visual parity with craft-anything. The visual references and
comparison gates live under `docs/reference/`; `tools/lint.sh` requires
`craft-anything` and `craft-anything-cli` in the tooling container.

The host needs only `just` and `podman`. Rust, clippy, rustfmt, Xvfb,
craft-anything and the GUI libraries live in the ephemeral tooling container
built from `Containerfile` with `compose.yml`.

```sh
just image      # build the tooling container (once)
just build      # debug build (`just build --release` for a release binary)
just check      # full local gate: lint + tests + visual checks
just test       # repository invariants, unit/golden tests, GUI smoke
just visual     # deterministic light/dark captures and pixel comparisons
just screenshots
```

`just check` runs `lint`, `test` and `visual`. CI runs those three gates as
separate checks inside the same tooling image. `tools/` holds the gates,
release tooling, screenshot capture and the Xvfb visual check; `docs/` holds
environment, architecture, testing and release policy.

## 🚢 Releasing

Releases use the gated `just ship` flow (same model as topmatic). Main accepts
changes through PRs only once branch protection is enabled, so release commits
go through a release branch:

```sh
git checkout -b release/v0.1.1
just ship prepare --bump 0.1.1
git push -u origin release/v0.1.1
```

Open a PR titled `release: v0.1.1`, wait for the `lint`, `test` and `visual`
checks, and squash merge it. Then publish from `main`:

```sh
git checkout main && git pull
MSCALC_DIRECT=1 just ship publish --bump 0.1.1 --yes
just shell -c 'cargo publish --locked'
```

Publishing creates the GitHub Release, uploads the prebuilt tarball and
`install.sh`, and publishes the crate to crates.io using the host token mounted
into the tooling container. `MSCALC_DIRECT=1` keeps the GitHub release stage on
the host where keyring-based `gh` auth lives; `prepare` and `cargo publish` run
in the tooling container. See [docs/releases.md](docs/releases.md) for details.

## 🧭 How it works

- `src/` holds the Rust application. The calculator core is pure Rust with no
  egui dependency; the egui layer renders state and forwards input only.
- `tools/` holds repository gates, release tooling and the Xvfb visual check.
  `docs/` holds environment, architecture and development policy.
- Decisions and their rejected alternatives live in `docs/decisions/`.
- Visual evidence and reference captures live in `docs/reference/`.

See [docs/README.md](docs/README.md) for the environment, architecture,
development policy, testing and decision records.

## 🙏 Credits

- **[Microsoft Windows Calculator](https://github.com/microsoft/calculator)**
  (MIT). The official open-source Windows Calculator is the experience,
  behavior, layout and visual reference this project recreates. It is used
  throughout development as our reference implementation and evidence source.
  mscalc is an independent clean-room project, not affiliated with or endorsed
  by Microsoft; no Microsoft code, logos or app assets are bundled.
- **[craft-anything](https://github.com/storytold/craft-anything)**
  (Apache-2.0). Used continuously while building mscalc to study the Windows
  Calculator reference, capture and compare screenshots, check builds and verify
  visual parity. It is pinned in the tooling image and required by the lint
  gate.
- **Fonts**: Inter and Noto Sans CJK under the SIL Open Font License 1.1; see
  [`assets/fonts/OFL-Inter.txt`](assets/fonts/OFL-Inter.txt) and
  [`assets/fonts/OFL-NotoSansCJK.txt`](assets/fonts/OFL-NotoSansCJK.txt).

Built with ❤️ in Rust, [egui](https://github.com/emilk/egui) and
[eframe](https://github.com/emilk/egui/tree/main/crates/eframe).
