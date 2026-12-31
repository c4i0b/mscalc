# 0001: Rust and egui stack

## Status

Accepted

## Context

mscalc is a clean-room Linux recreation of the Windows Calculator experience. The previous C++ and Qt/GTK prototype was discarded. The new repository needs a Rust desktop stack that works with craft-anything's study, build and check loop and with headless tests in the ephemeral tooling container.

## Decision

Use Rust with egui and eframe for the desktop UI, with the glow backend on X11 and Wayland. Keep calculator logic and UI state in pure Rust modules independent of egui.

## Consequences

- craft-anything treats `Rust + egui (eframe)` as its default app stack and documents egui directly in its `--screenshot <file.png>` check contract.
- The egui dependency stays in the view layer. Core behavior runs in cheap unit and golden tests without a display.
- GUI smoke tests run under Xvfb with Mesa software OpenGL.
- `--screenshot <file.png>` must be implemented in the first GUI slice so craft-anything can verify builds and take pictures.

## Rejected alternatives

- GPUI: not a craft-anything stack entry, needs custom screenshot and headless test plumbing, and its API is still moving quickly.
- iced: not a craft-anything stack entry and more boilerplate for custom Windows 11 chrome.
- Qt or GTK: not Rust, and the previous Qt and GTK attempts were discarded.
