# Architecture

The application has a pure Rust calculation core with no egui dependency and a thin egui view layer. All behavior that matters is testable without a display.

## Modules

- `src/calc/calculator.rs`: public Standard-mode facade (`Action`, `CalcError`, `Calculator`) for input dispatch, display, expression, memory and history.
- `src/calc/calculator/`: responsibility modules: `entry.rs` editing, `binary.rs` pending operations/equals/percent, `unary.rs` unary/errors, `memory.rs` MC/MR/M+/M-/MS, `history.rs` completed operations, `clipboard.rs` copy and validated paste.
- `src/calc/format.rs` and `src/calc/keymap.rs`: pure number formatting and input mapping; no egui types cross this boundary.
- `src/calc/scientific/`: Scientific state machine with precedence, Shift/2nd, hyperbolic/inverse functions, DMS, memory/history and formatting.
- `src/calc/programmer.rs` + `src/calc/programmer/`: fixed-width integer state, base/width conversion, bitwise/rotate/shift modes, bit-flip, memory and parser.
- `src/calc/date/`: Gregorian date arithmetic, calendar picker model, difference and add/subtract state machine.
- `src/calc/unit/`: unit categories, rational/affine conversion and bidirectional input state.
- `src/calc/graphing/`: expression parser/evaluator with `x`, functions and sampling for plots.
- `src/settings.rs` and `src/system_locale.rs`: persisted number-format/theme/angle-unit/language settings and system locale detection.
- `src/ui/theme.rs`, `src/ui/system_theme.rs` and `src/ui/fonts.rs`: light/dark tokens, Linux system-theme detection and bundled OFL fonts.
- `src/ui/view.rs` and `src/ui/view/`: six mode UIs, settings layout, localized labels, shortcuts, accessibility, display, memory/history flyouts, keypads and clipboard wiring.
- `src/app.rs` and `src/main.rs`: eframe shell, CLI parsing, `--mode`, `--theme` and `--screenshot <file.png>` contract.

## Boundaries

The calculator core never imports egui or ui modules. The view never owns calculation state and never computes results. Formatting lives behind its own pure module so number display tests stay cheap.

The source line ceiling is 500 lines per Rust file, enforced by `tools/check_repo.py`. Split by responsibility when a file approaches it; do not relax the ceiling.

## Testing layers

- Unit tests in pure modules cover formatting, keymap, all six cores, settings and theme tokens; golden integration tests pin user-visible input sequences and display output.
- GUI smoke tests use `--screenshot <file.png>` under Xvfb for default, light and dark themes; `just visual` compares palettes and genuine references with craft-anything.
