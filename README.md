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

1. Start with the sphere or drop in a UV-mapped OBJ, glTF or GLB. Try [split.gltf](examples/split.gltf) to see a UV seam. Right-drag to orbit, scroll to zoom and press **F** to frame the model.
2. In the right inspector, open **Material graph** and change Tiles to Waves. Try Mix in the last node. A and B reference earlier nodes by number. The final node blends the Low and High materials.
3. Pick a material and a brush from the shelf. Adjust radius and hardness in **Properties**. Check a channel under **Lock** to protect it from paint and erase.
4. Press **3** for Split and drag across the center of the model on the left. On the right, the two painted ends of the UV texture should be separated by an untouched gap. Paint directly in the UV view to edit the texture itself.
5. Use **Layers** to add a paint layer, select a row, toggle its eye or move it up or down. Use **Hide** and **Reveal** to edit the selected layer's mask. **Mask** shows black where the layer is hidden and white where it is visible.
6. Enter a fresh path such as `copper.oxy` in the top bar and choose **Save as**. Use **Export PNGs** for `copper.maps/basecolor.png`, `roughness.png` and `metallic.png`. Treat base color as sRGB and the two scalar maps as linear data. Existing files and export directories are protected. Change the name for each revision.

## Workspace shortcuts

| Keys | Action |
| --- | --- |
| 1, 2, 3 | 3D, UV, Split |
| B, E | Paint, Erase |
| H, R | Hide, Reveal on the selected layer mask |
| F | Reset model orientation and zoom |

In 3D, **Material** shows lighting and the other channels show raw data. In Split, the model stays lit and the channel selector controls the UV view. Picking a material returns to Paint. Brush presets adjust radius and hardness. Shelf selections leave your layer contents intact until you paint.

## Undo, save and recover

**Undo** and **Redo** cover strokes, erasing, graph edits, adding layers, visibility and moves across the whole project. Use Ctrl+Z and Ctrl+Shift+Z (Command on Mac). A drag counts as one edit. Layer selection, brush settings and the camera stay out of history. Layer numbers follow moves during the session and are assigned in stack order on reopen.

**Unsaved** disappears when you save or undo back to the saved state. Closing or replacing a modified project prompts you to save under a fresh name, discard changes or cancel. Exporting PNGs does not save the project.

After each completed edit, OxyPaint writes a local recovery copy. After an interruption, choose **Recover**, **Later** or **Discard copy**. Save recovered work to a new file. A gesture still in progress can be lost. Recovery reports write errors in the status bar. Large projects may pause during writes. See [editing behavior](docs/EDITING.md) for storage details.

Drop a saved project onto the window or enter its path and click Open. Version 2 JSON projects contain the graph, layers and stroke coverage, including masks and channel locks. Version 1 files open with their original brush behavior. Save to a new name for version 2. Older builds cannot read the new format. Reopen the model separately. Relative paths use the working directory.

To generate a sample without a desktop, run `cargo run --locked --no-default-features --example enamel` in a clean checkout. Open `enamel.oxy` and try changing node 02. The generated `enamel.png` shows the same sphere rotated slightly.

## Scope

- One 512 × 512 texture set, up to 16 graph nodes and 16 paint layers. The graph is an ordered list with editable connections.
- Up to 200,000 triangles with UVs in one 0–1 tile. Each model or project file and the combined glTF buffer data have a 16 MiB limit. Use trusted files. Dense meshes and long paint sessions can stall the UI or reach the save limit.
- Static core glTF 2.0 triangles use the default or first scene, node transforms and TEXCOORD_0. Supply GLB, embedded base64 or relative buffer files inside the model directory. Bake skins, triangulate and remove sparse data and required extensions first. Materials, images, animation and morph deformation are ignored.
- The CPU preview uses approximate lighting and flat triangle normals. The projected brush paints visible surfaces inside the circle. Shared UVs share paint. Very small triangles or heavily overlapping UVs can undersample. Mesh baking, height and normal channels are planned.
- Application code is Rust. The native window uses eframe and platform graphics libraries. The core runs without the desktop feature.

See [the roadmap](docs/ROADMAP.md), [clean-room record](docs/CLEAN_ROOM.md) and [contributing guide](CONTRIBUTING.md).
