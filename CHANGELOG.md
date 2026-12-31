# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-31

### Added

- Linux desktop calculator with Standard, Scientific, Programmer, Date
  Calculation, Unit Converter and Graphing modes, localized in 12 languages.
- System-inherited number format with explicit `1,234.56` and `1.234,56`
  overrides, persisted settings, light/dark themes and system accent color.
- Deterministic headless screenshots through `--screenshot <file.png>`.

### Changed

- Installation, uninstallation and tarball packaging are standalone scripts
  under `packaging/`; `just` is development-only.
- Bundled Noto Sans CJK fonts are subset to UI glyphs so the crates.io package
  stays within the crate size limit.

### Internal

- Release flow (`just ship`) with changelog-driven GitHub releases.
- CI gate and release workflows for Linux release tarballs and crates.io.
- README feature screenshots refreshed with `just screenshots`.
