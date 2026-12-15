# Independent implementation and provenance

Use public descriptions to identify capabilities. Write a behavioral specification and original tests before extending the editor. Use published standards and general graphics methods. Keep other products' source, shaders, examples, artwork, presets and interface layouts out of the implementation. Record any new external reference, purpose, and redistribution terms for assets.

The starting requirements came from the project owner and the public README feature summaries of [TextureCraft](https://github.com/storytold/texturecraft) and [MaterialCraft](https://github.com/storytold/materialcraft). They motivated layered model painting, a procedural graph, shared previews and map export. No implementation files or assets from either project were consulted. This is a documentation-only reference process with one implementer.

The preview sphere, sample material, and OBJ test geometry were generated specifically for this project. Cargo.lock identifies independent library dependencies. OxyBrush and OxyLayer supplied process references for PR and release triggers.

The Flatpak launcher icon is original SVG artwork created for OxyPaint. OxyLayer supplied a reference for the installed Flatpak version check and dual-architecture Mac build.

Model painting follows [RFC 0001](rfcs/0001-model-painting.md). The [Khronos glTF 2.0 specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html) defines scene transforms, buffer layout and texture coordinates. The Rust gltf crate parses the format. OxyPaint handles local buffer access, projection and compositing. The triangle tests, two-quad split.gltf sample, brush profiles, swatches and tool graphics were created for OxyPaint. The owner's preference for a dark painting workspace informed the layout. No third-party artwork, layouts or preset files are included.
