# Roadmap

The alpha combines graph evaluation, material strokes, OBJ picking, project persistence and three-map PNG export. The following milestones are proposed.

1. **Editing reliability** — add dirty state, crash recovery, layer selection and reordering, and project-wide undo. Validate that any edit can be undone after switching layers.
2. **Model painting** — add glTF, seam-aware projection, brush falloff, masks and channel locks. Test a stroke across two disjoint UV islands.
3. **Material design** — add a connected node canvas, subgraphs, independent outputs, normal and height maps, and reusable graphs as masked fill layers. A shared graph edit should update every instance.
4. **Rendering and baking** — move expensive work off the UI thread, introduce tiled high-resolution evaluation and physically based lighting, then bake normals, curvature and ambient occlusion. Compare previews against headless reference textures.
5. **Delivery** — add export packing presets, Windows signing, Flatpak and a universal Mac bundle. Smoke-test installed builds and project compatibility before release.
