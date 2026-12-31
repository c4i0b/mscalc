# Environment

The host provides only `just` and `podman`. Rust, clippy, rustfmt, Xvfb and the GUI libraries live in the image built from `Containerfile`. If a recipe needs a tool that is not in the image, fix `Containerfile`, do not install it at runtime.

- `just image` builds `mscalc/tooling:dev` and sets `.githooks` as the git hooks path. `just shell` opens an interactive shell; use `just shell -c '<cmd>'` for one-off commands and avoid `bash -lc`, which resets `PATH` and hides Cargo and craft-anything.
- Every recipe runs via `podman compose run --rm tooling`. The repository is mounted at `/app` and `target/` persists on the host.
- `HOME` is `/tmp` and dies with each run. Cargo downloads persist in the named volume `cargo-cache` mounted at `/usr/local/cargo`. Host `~/.cargo/credentials.toml` is mounted read-only at `/usr/local/cargo/credentials.toml` and host `~/.config/gh` at `/tmp/.config/gh`; keyring-only gh auth stays host-side via `MSCALC_DIRECT=1`.
- `MSCALC_DIRECT=1` bypasses the container runner for a host or CI that brings the same toolchain. `Containerfile` owns the package list.
- GUI checks run headless under Xvfb with Mesa software OpenGL. The image bakes the X11, Wayland and OpenGL development and runtime libraries.
- The image bakes craft-anything from its pinned upstream release. The container must always provide `craft-anything` and `craft-anything-cli` on `PATH`. `tools/lint.sh` verifies both binaries on every gate run.
- For visual evidence, capture the built app under Xvfb: `xvfb-run -a craft-anything-cli --allow-run --project /app/target/craft-project native-window-capture --program /app/target/debug/mscalc --output /app/target/craft-capture.png --wait-secs 2`.

## Hook

`.githooks/pre-commit` runs `tools/pre-commit.sh` directly when the toolchain is present, otherwise through the tooling container. The hook runs `tools/lint.sh`, `tools/test.sh` and `tools/visual-check.sh`; `just check` runs the same local gate. `just image` sets `core.hooksPath`.
