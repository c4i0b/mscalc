# Testing

The suite is offline by default. Every test runs in the tooling container without network, display or GPU dependencies unless it is explicitly an integration test. `just test` runs repository invariants, unit and golden tests, and the Xvfb GUI smoke.

## Layers

1. **Unit tests (most tests).** Pure logic: number formatting, arithmetic, input state, mode transitions, keyboard mapping. No egui types and no window.
2. **Golden behavior tests.** Recorded calculator inputs and expected display output. The oracle is observed Windows Calculator behavior, never a value computed by the same implementation under test.
3. **Integration and smoke tests (few tests).** egui widget wiring and the `--screenshot <file.png>` contract run under Xvfb with Mesa software OpenGL. One end-to-end check per feature family.

## Rules

- Each behavior is pinned at the cheapest layer that can see it, then not repeated at a higher layer.
- A behavior that can only be tested through a window is a design smell. Move the logic behind a pure seam first.
- A missing tool at test time is a `Containerfile` bug or an explicit live test, never a silent skip.
- Golden fixtures are regenerated deliberately and carry the source of the recorded behavior.
- Use `xvfb-run` for egui windows and keep the screenshot path deterministic.
