# OxyPaint

A local Rust desktop editor for designing a material and painting over it on a 3D model. This is an early working prototype. Change the procedural pattern after painting and the brush marks stay in place.

Windows packages come in two forms. Choose the Setup executable for a per-user installation with a Start menu shortcut and uninstall support, or extract the portable ZIP to a writable directory. Use `oxypaint --version` to check the build.

Linux packages include a portable tarball and an x86_64 Flatpak. Install the bundle with `flatpak install --user ./OxyPaint-<version>-linux-x86_64.flatpak` after substituting the version. Run `flatpak run io.github.crisprintsstuff.OxyPaint`. Use absolute paths in Documents for saving and exporting. Downloads is read-only inside the sandbox.

On macOS, open the universal DMG and drag OxyPaint into Applications. It supports Intel and Apple Silicon. The separate tarball is for Apple Silicon. The app is ad-hoc signed and lacks notarization, so Gatekeeper may block launch.

## Try it

Install [rustup](https://rustup.rs/) and run from the checkout with a graphical desktop and OpenGL driver.

```sh
cargo run --locked --release
```

1. Start with the sphere or drop in a UV-mapped OBJ. Right-drag the model to orbit and scroll to zoom.
2. In **Material graph**, change Tiles to Waves. Try Mix in the last node. A and B reference earlier nodes by number. The final node controls the blend between the Low and High materials.
3. Choose a brush color, roughness, metallic value and radius in texture pixels. Drag on the model or UV preview. Select **UV** to enlarge the flat view. Color, Rough and Metal select the channel shown in that view.
4. Add a paint layer and try Erase. Each checkbox controls visibility. The top layer receives strokes, undo and redo. Graph edits and adding layers are outside stroke history.
5. Enter a fresh path such as `copper.oxy` in the top bar and choose **Save as**. Use **Export PNGs** for `copper.maps/basecolor.png`, `roughness.png` and `metallic.png`. Treat base color as sRGB and the two scalar maps as linear data. Existing files and export directories are protected. Change the name for each revision.

**Save before opening another project or closing the app.** There is no recovery prompt. Drop a saved project onto the window or enter its path and click Open. The v1 JSON project contains the graph and strokes. Reopen the OBJ separately. Relative paths use the working directory.

To generate a sample without a desktop, run `cargo run --locked --no-default-features --example enamel` in a clean checkout. Open `enamel.oxy` and try changing node 02. The generated `enamel.png` shows the same sphere rotated slightly.

## Scope

- One 512 × 512 texture set, up to 16 graph nodes and 16 paint layers. The graph is an ordered list with editable connections.
- OBJ input up to 200,000 triangles with UVs inside one 0–1 tile. Inputs are limited to 16 MiB. External materials are ignored. Use trusted files. Long strokes and dense meshes can stall the UI.
- The CPU preview uses approximate lighting and flat triangle normals. UV-space dabs can stretch near poles and cross island boundaries. The app has no mesh baking, masks, height or normal channels yet.
- Application code is Rust. The native window uses eframe and platform graphics libraries. The core runs without the desktop feature.

See [the roadmap](docs/ROADMAP.md), [clean-room record](docs/CLEAN_ROOM.md) and [contributing guide](CONTRIBUTING.md).
