set shell := ["bash", "-cu"]

runner := `[ "${MSCALC_DIRECT:-}" = 1 ] || printf 'podman compose run --rm tooling'`

@default:
    just --list

# Build (or rebuild) the tooling image; also points git at the versioned hooks
image:
    podman compose build tooling
    git config core.hooksPath .githooks

# Debug build (`just build --release` for a release binary)
build *args:
    {{runner}} cargo build {{args}}

# Release flow (plan, prepare, publish): just ship plan --bump patch
ship *args:
    {{runner}} python3 tools/release.py {{args}}

# Full local gate: lint, tests and visual reference checks
check: lint test visual

# Interactive shell in the tooling container (or `just shell -c '<cmd>'`)
shell *args:
    {{runner}} bash {{args}}

# Format Rust sources
fmt:
    {{runner}} cargo fmt

# Format check, clippy and repository invariants
lint:
    {{runner}} tools/lint.sh

# Run the offline test suite, repository invariants and GUI smoke
test:
    {{runner}} tools/test.sh

# Render one headless screenshot of the app under Xvfb
smoke:
    {{runner}} tools/gui-smoke.sh

# Capture light and dark screenshots under Xvfb and compare pixel differences
visual:
    {{runner}} tools/visual-check.sh

# Refresh feature screenshots under docs/assets/screenshots for the README
screenshots:
    {{runner}} tools/readme-screenshots.sh

# Refresh deterministic light/dark captures under docs/reference/captures
visual-reference:
    {{runner}} tools/visual-check.sh --write-reference
