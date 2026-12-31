# 0003: Follow the system accent color

## Context

The accent button, selection highlights and focus rings used a fixed Windows
blue palette. The app should follow the desktop accent when the OS exposes one
while keeping the existing blue as deterministic fallback.

## Decision

- Use the MIT-licensed `dynamic-color` crate for cross-platform accent lookup
  (XDG Desktop Portal/GNOME on Linux, `NSColor.controlAccentColor` on macOS,
  `UISettings` on Windows). It is read once at startup; restarting picks up a
  new system accent.
- Keep a KDE `kdeglobals` `[Colors:Selection] BackgroundNormal` fallback for
  systems without a portal answer.
- Extend `Theme` with `Theme::with_accent(mode, Option<[u8; 3]>)`. When no
  system accent is available, the original blue light/dark palette is kept
  byte-for-byte. A system accent derives its hover shade by lightening 12% and
  picks black or white button text from relative luminance.
- Focus rings, selection states, menu highlights and accent keys already read
  `theme.accent`, so they follow the same resolved color.
- Screenshot mode ignores the system accent to keep captures deterministic.

## Rejected alternatives

- `native-theme` or full Material palettes: far more surface area than needed
  for one accent color.
- Hard-coding per-desktop subprocess parsing: `dynamic-color` already covers
  the target platforms and keeps the Linux fallback small.
