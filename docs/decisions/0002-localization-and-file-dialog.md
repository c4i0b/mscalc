# 0002: Fluent localization and native file dialog

## Context

The calculator needs more than two UI languages without duplicating
`match language` tables across the codebase, plus a save dialog for graph
images through the desktop's native file picker.

## Decision

- Use `fluent-bundle` and `unic-langid` with one `.ftl` catalog per locale
  under `src/i18n/locales/`. English is the fallback. Locale metadata
  (number separators, date order, month/weekday names) lives in the same
  catalogs where possible.
- Ship English, Español, 简体中文, Français, Deutsch, 日本語, Русский,
  Português, Italiano, 한국어, Bahasa Indonesia and Türkçe. Language lists are
  ordered by relevance with Spanish second and Portuguese lower.
- Bundle Noto Sans JP/KR/SC as CJK fallbacks behind Inter.
- Use `rfd` with only `xdg-portal` for the graphing "Save PNG…" dialog so
  the desktop portal shows the native KDE/GNOME file picker; it loads
  `libdbus` at runtime and falls back to `zenity`. The original exposes
  Share (PNG via OS share sheet) and Copy; on Linux share maps to saving
  the same graph bitmap through the native dialog.

## Rejected alternatives

- Keeping hand-written per-language structs and match tables: grows
  quadratically with each new language and hits the 500-line file ceiling.
- `egui-file-dialog`: in-app dialog did not match the system file picker.
- `serde`/`toml` settings migration and expression-parser crates: no
  concrete gain for the current code.
