# docs/ index

Every maintained doc carries a trust label and a prose-size budget in lines.
`tools/check_repo.py` enforces both the coverage and the budgets.

| Doc | Trust | Budget | What it is / when to consult it |
|---|---|---|---|
| [environment.md](environment.md) | live | 16 | How commands run in the ephemeral tooling container. Consult before touching `Containerfile`, `compose.yml` or `justfile`. |
| [development.md](development.md) | live | 18 | Day-to-day coding discipline. Consult before writing code or tests. |
| [architecture.md](architecture.md) | live | 29 | Module boundaries and test layers. Consult before adding or moving code. |
| [testing.md](testing.md) | live | 17 | Test layers and offline rules. Consult before adding or moving tests. |
| [releases.md](releases.md) | live | 68 | Installation channels, release flow and crate packaging. Consult before cutting or publishing a release, or changing packaging scripts. |
| [decisions/0001-stack-rust-egui.md](decisions/0001-stack-rust-egui.md) | live | 26 | Stack decision and rejected alternatives. Consult before proposing a UI toolkit change. |
| [decisions/0002-localization-and-file-dialog.md](decisions/0002-localization-and-file-dialog.md) | live | 31 | Fluent localization and graph save dialog decisions. Consult before adding languages or export UI. |
| [decisions/0003-system-accent-color.md](decisions/0003-system-accent-color.md) | live | 30 | System accent color and focus-ring theming decision. Consult before changing theme tokens. |
