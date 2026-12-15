# RFC 0001 — Model painting

## Goal

A drag over neighboring faces paints both sides of a UV seam. No paint should appear in the empty span between their UV islands or on occluded faces. Size and hardness follow the brush circle in the active view. The flat view remains a direct texture editor.

## Design

Use the existing orthographic visibility buffer. Interpolate pointer motion in screen space and gather visible texels under the brush. Map texel centers back to screen pixels to cover minified triangles. Each gesture keeps the strongest coverage per texel, so repeated pointer events have no extra effect. Overlapping UVs still share texels. A projected brush affects every visible surface inside its footprint.

Add static glTF 2.0 triangle scenes, including GLB, embedded buffers and local buffers within the model directory. Apply scene transforms and use TEXCOORD_0 in top-left texture coordinates. Keep the existing single texture set. Ignore imported materials, images and animations. Reject unsupported geometry and remote or escaping buffer paths.

Paint and erase respect three independent locks for RGB, roughness and metallic. Each layer has a white mask by default. Hide and reveal strokes edit mask opacity independently of paint. Composite the mask after replaying layer paint. Mask edits follow the layer through moves, undo, redo and recovery. Brush settings are session controls.

## Compatibility and acceptance

Write v2 projects with per-stroke channel locks, mask intent and compact rows of texel coverage. Coverage bakes in falloff and projection so projects replay without the model. Read v1 with its original dab and eraser behavior. Keep input and recovery size limits. Test separated UV islands, depth, glTF transforms, malformed input, channel isolation, masks and migration. Run the headless and desktop checks and measure projection and stroke cost.

## Desktop workspace

Give the viewport the center of the window. Place tools in a narrow rail, channel and view controls above the viewport, layers and graph in a tabbed inspector, and reusable brush materials in a shelf below the model. Provide single 3D, single UV and split views. A shelf selection changes the active brush only. View, tool and framing shortcuts must leave typed filenames and in-progress gestures alone. Draw the icons in Rust and render original swatches with the preview shader.
