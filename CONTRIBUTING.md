# Contributing to OxyPaint

Use rustup for the pinned toolchain. On Linux use X11 or Wayland and a working OpenGL driver. Read [the clean-room rules](docs/CLEAN_ROOM.md) before implementation.

## Pull requests

Branch from main. Keep each PR focused, explain the motivation, and sign off your own commits with `git commit -s` under the [Developer Certificate of Origin](https://developercertificate.org/). Submit to main for maintainer review. Keep the README, roadmap and changelog current. Include a regression test with each fix.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked --no-default-features
cargo build --locked
cargo run --locked
```

For visible changes, capture a screenshot and report the platforms and interactions tried. Test painting in both views, graph edits, layer visibility, undo, save, reopen and export. Compare exported pixels with the UV view.

CI runs on PRs targeting main, pushes to main and manual dispatch. Require **fmt + clippy** and **test (ubuntu-latest)**, **test (windows-latest)** and **test (macos-latest)** in the main ruleset. Maintainers review and merge after checks pass.

## Releases

1. Prepare a release PR with the semantic version in Cargo.toml and Cargo.lock, dated changelog, README, and docs/releases/v<version>.md listing files and test instructions.
2. Rehearse **Release packages** manually on the branch or use the PR run triggered by changes to the release workflow, Cargo.toml, rust-toolchain.toml, docs/releases/ or packaging/. Verify all six entries in SHA256SUMS.txt. Launch each portable build, check Windows installation and removal, test the installed Flatpak and open the universal DMG on Intel and Apple Silicon. Give the maintainer the PR, run URL and intended tag.
3. The maintainer merges and publishes a GitHub Release using the matching v<version> tag at the merged commit on main. Use the tagged notes for the description and mark suffix versions as prereleases.
4. Publication triggers version, ancestry and prerelease checks, fresh packages and checksum upload. Branch and tag pushes alone cannot attach packages. PR and manual runs only store workflow artifacts. Verify public downloads after publication. Escalate missing or conflicting assets to the maintainer.
