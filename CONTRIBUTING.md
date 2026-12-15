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

CI runs on all PRs, pushes to main and manual dispatch. The macOS check runs on Intel and cross-builds for Apple Silicon. The headless render smoke test generates the enamel sample and uploads its preview. Require **fmt + clippy** and **test (ubuntu-latest)**, **test (windows-latest)** **test (macos-latest)** and **headless render smoke test** in the main ruleset. Maintainers review and merge after checks pass.

The **Windows installer smoke test** runs manually or on PRs touching packaging/windows/, the installer workflow or the release workflow. It verifies the portable and installed executables and uninstall without publishing artifacts.

Propose major changes to user workflows or file formats in a short RFC under docs/rfcs/. Keep interaction tests and shortcut documentation in sync. Report performance measurements for changes to rendering and painting hot paths. Keep the core safe, offline and independent of the desktop. DCO sign-off is sufficient without a separate CLA.

## Releases

1. Prepare a release PR with the semantic version in Cargo.toml and Cargo.lock, matching Flatpak metadata, dated changelog, README, and docs/releases/v<version>.md listing files and test instructions.
2. Rehearse **Release packages** manually on the branch. Verify all six entries in SHA256SUMS.txt. Launch each portable build, check Windows installation and removal, test the installed Flatpak and open the universal DMG on Intel and Apple Silicon. Give the maintainer the PR, run URL and intended tag.
3. The maintainer merges and publishes a GitHub Release using the matching v<version> tag at the merged commit on main. Use the tagged notes for the description and mark suffix versions as prereleases.
4. Publication triggers version, ancestry and prerelease checks, fresh packages and checksum upload. Branch and tag pushes alone cannot attach packages. Manual rehearsals only store workflow artifacts. Full packaging never runs on a PR. Verify public downloads after publication. Escalate missing or conflicting assets to the maintainer.
