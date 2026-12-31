# AGENTS.md: mscalc

Rust and egui desktop calculator that recreates the Windows Calculator experience on Linux. It is not affiliated with Microsoft. Commands run in the ephemeral tooling container. The host provides only `just` and `podman`.

## Rules

- Run `just lint` and `just test` before every commit. The pre-commit hook runs the same gate.
- Open a pull request for changes to `main`; direct pushes are blocked.
- Test-first, always. Put each behavior at its cheapest test layer. Core calculator logic stays pure Rust and never imports egui.
- Keep the implementation independent. Do not copy Microsoft assets, logos or code.
- Toolchain commands go through `just`. A missing tool is a `Containerfile` bug, not an install-at-runtime step.
- Development must use craft-anything (`craft-anything-cli` or its MCP tools) to study the Windows Calculator reference and check builds. The container must keep `craft-anything` and `craft-anything-cli` installed on `PATH`. Do not remove or downgrade it.
- English only in code, docs, commits and messages. Comments only for non-obvious workarounds.
- Do not add a task tracker to this repository.

## Reference

- [docs/README.md](docs/README.md) indexes environment, architecture, development, testing and decisions. Prefer extending a doc over growing this file.
- [docs/environment.md](docs/environment.md) explains the container toolchain.
- [docs/architecture.md](docs/architecture.md) holds module boundaries and seams.
- [docs/development.md](docs/development.md) holds the day-to-day coding discipline.
- [docs/testing.md](docs/testing.md) defines test layers and offline rules.
- [docs/decisions/](docs/decisions/) records stack choices and rejected alternatives.
