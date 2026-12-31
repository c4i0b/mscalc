# Releases and installation

End-user installation never requires `just` or the repository checkout.
Development tasks use `just`; distribution has four supported channels:

- **crates.io (primary)**: `cargo install mscalc` builds and installs the
  binary from source. The crate excludes docs and reference material and
  bundles CJK font subsets sized to the UI glyphs so the published crate stays
  under the crates.io size limit.
- **Fedora (COPR)**: RPM packages are built from tagged source in
  [c4i0b/fedora-packages](https://github.com/c4i0b/fedora-packages) for Fedora
  stable releases, Rawhide and EPEL 10:
  `sudo dnf copr enable caiobruno/fedora-packages && sudo dnf install mscalc`.
- **openSUSE (OBS)**: RPM packages are built from tagged source in
  [c4i0b/opensuse-packages](https://github.com/c4i0b/opensuse-packages) for
  openSUSE Tumbleweed and Slowroll in the `home:caiobruno` OBS project.
- **GitHub Releases (prebuilt Linux binary)**: the release workflow uploads a
  tarball (`mscalc-<version>-linux-<arch>.tar.gz`) and `install.sh`.
  `curl -fsSL https://github.com/c4i0b/mscalc/releases/latest/download/install.sh | bash`
  installs the latest release into `$HOME/.local` (`PREFIX`/`DESTDIR` override
  the prefix; `--version TAG` pins a release; `--uninstall` removes the binary,
  desktop entry and icon).

## Release flow

`just ship` wraps `tools/release.py` in the tooling container and keeps the
same three stages as topmatic:

- `just ship plan --bump patch|minor|major|X.Y.Z` prints read-only state
  (current/proposed version, tag, changelog section, tree status).
- `just ship prepare --bump X.Y.Z` bumps `Cargo.toml`, refreshes
  `Cargo.lock` with `cargo update --workspace`, dates the `## [Unreleased]`
  changelog section and commits `release: vX.Y.Z`. With PR-only `main`, run it
  on a `release/vX.Y.Z` branch, open a PR titled `release: vX.Y.Z`, let the
  `lint`, `test` and `visual` checks pass, and squash merge it.
- `just ship publish --bump X.Y.Z --yes` is the irreversible boundary. It
  refuses without a clean tree, an absent tag, a changelog section, a release
  commit at HEAD and green exact-SHA CI, then creates and pushes the tag and
  creates the GitHub Release. If host gh authentication is keyring-based
  (unreachable from the container), run this stage host-side with
  `MSCALC_DIRECT=1`; `prepare` stays in the tooling container.

The release event runs `.github/workflows/release.yml`: it verifies the tag
matches `Cargo.toml`, builds the tarball with `packaging/package.sh`, and
uploads the tarball and `install.sh` to the GitHub Release.

## Crates.io publish

The tooling container mounts the host `~/.cargo/credentials.toml` read-only at
`/usr/local/cargo/credentials.toml`, so `cargo publish` uses the host crates.io
token without copying or exposing it in the repository or CI. The token must
grant publish access to `mscalc`. After the release commit is pushed, CI is
green and `just ship publish` has created the GitHub Release, publish the crate
from the tooling container:

```sh
just shell -c 'cargo publish --locked'
```

Verify the GitHub release assets and the crates.io page after publishing.

`packaging/install.sh` also works locally from an unpacked tarball or a
checkout after `cargo build --release`; `packaging/package.sh` builds the
tarball. Both stay standalone scripts, never `just` recipes.
