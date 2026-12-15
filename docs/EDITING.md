# Editing behavior

One project owns one timeline. A stroke, eraser drag, graph gesture, visibility toggle, new layer or move is one edit. Undo and redo must still target the edited layer after selecting a different one. Selection, camera, preview channel and brush settings are session controls. Layer numbers identify layers within the session and follow them through moves. The editor reads version 1 and writes version 2. Legacy point strokes retain their original dab behavior. New strokes store coverage so replay needs no mesh or camera.

A new or opened project starts clean. Only a successful project save sets a new clean point. Undo or redo to that point clears the unsaved indicator. Branching from an earlier state invalidates redo. Replacing a dirty project and closing require confirmation, including dropped files. Cancel or failed operations preserve the current project.

After a completed edit, store a separate recovery copy locally. Replace that copy atomically. Never use the source file as a recovery target. Another running editor must keep its own copy. On restart, let the user restore an interrupted project as unsaved, defer, or discard. A successful save, undo to clean, or confirmed discard retires the current copy. History and separately loaded geometry are outside recovery.

## Local storage

Each session uses a private recovery file under `OxyPaint/recovery` inside the platform data directory. On Windows this is Local AppData, on macOS it is ~/Library/Application Support, and on Linux it is XDG_STATE_HOME, XDG_DATA_HOME or ~/.local/state in that order. Flatpak uses its sandbox paths. Each recovery snapshot is a regular v2 project subject to the 16 MiB project limit. OS locks prevent another running editor from claiming an active snapshot. Later leaves the copy for a future launch. Failed writes leave the previous completed snapshot available.

## Editing checks

Paint on a lower layer, move it up, select the other layer and undo. Confirm the order changes back and redo restores it. Change the graph, close the window and cancel. In a disposable project, interrupt the editor after a completed stroke and relaunch. Recover the copy and save it under a new name. Check that the next launch is clean.

## Model painting checks

1. Open `examples/split.gltf`, press **3** and choose Brass. Drag across the model center. Verify a continuous stripe on the model and two marks on the UV map with the center untouched. Undo should remove both marks together.
2. Redo and lock Rough. Switch to a different material. Paint and erase in the UV view. Compare the Roughness channel before and after. Locked values should match.
3. With a Soft brush, press **H** and drag across the paint. Check the grayscale falloff in the UV mask. Press **R** to restore part of the stripe. Check the result in **Material**.
4. Add a layer and move it down. Select the painted layer, toggle its eye, then save under a fresh name. Reopen and export. Check the PNGs against Color, Roughness and Metallic. Reopening the project without the model should reproduce the same maps.

Brush radius uses the 512-pixel grid in the active view. Each stroke uses its strongest coverage at each texel. Increasing hardness narrows the transition at the edge. Channel locks affect subsequent paint and erase strokes. A mask applies to the whole layer, including later paint. The layer swatch identifies the last paint color. It is independent of mask and eraser coverage.
