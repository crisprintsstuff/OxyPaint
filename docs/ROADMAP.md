# Roadmap

The alpha combines graph evaluation, material strokes, OBJ picking, project persistence and three-map PNG export. Milestone 1 is implemented. Milestones 2–5 are proposed.

1. **Editing reliability (implemented)** — [unsaved changes and recovery, layer selection and reordering, project-wide undo and redo](EDITING.md). Regression tests replay every edit type after switching layers.
2. **Model painting** — add glTF, seam-aware projection, brush falloff, masks and channel locks. Test a stroke across two disjoint UV islands.
3. **Material design** — add a connected node canvas, subgraphs, independent outputs, normal and height maps, and reusable graphs as masked fill layers. A shared graph edit should update every instance.
4. **Rendering and baking** — move expensive work off the UI thread, introduce tiled high-resolution evaluation and physically based lighting, then bake normals, curvature and ambient occlusion. Compare previews against headless reference textures.
5. **Delivery** — add export packing presets, Windows signing and macOS notarization. Smoke-test installed builds and project compatibility before release.
