//! Static glTF scene import. Only geometry buffers are loaded, never image URIs.
use crate::{
    LIMIT, read_limited,
    view::{Face, Mesh},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use glam::{Mat4, Vec2, Vec3};
use gltf::{
    Accessor,
    accessor::{DataType, Dimensions},
    buffer::Source,
    mesh::{Mode, Semantic},
};
use std::{
    collections::HashSet,
    path::{Component, Path},
};

fn buffer(uri: &str, dir: Option<&Path>) -> Result<Vec<u8>, String> {
    if let Some(data) = uri.strip_prefix("data:") {
        let (header, body) = data.split_once(',').ok_or("Missing data URI payload")?;
        if !header.ends_with(";base64") {
            return Err("Expected a base64 glTF buffer".into());
        }
        return STANDARD.decode(body).map_err(|e| e.to_string());
    }
    let dir = dir
        .ok_or("External buffer requires a local model directory")?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let uri = percent_encoding::percent_decode_str(uri)
        .decode_utf8()
        .map_err(|e| e.to_string())?;
    let rel = Path::new(uri.as_ref());
    if uri.contains([':', '\\'])
        || rel
            .components()
            .any(|p| !matches!(p, Component::Normal(_) | Component::CurDir))
    {
        return Err("Only local glTF buffers inside the model directory are supported".into());
    }
    let path = dir
        .join(rel)
        .canonicalize()
        .map_err(|e| format!("Cannot open glTF buffer: {e}"))?;
    if !path.starts_with(dir) || !path.is_file() {
        return Err("Invalid local glTF buffer".into());
    }
    read_limited(&path)
}

fn check(a: Accessor<'_>, dim: Dimensions, types: &[DataType]) -> Result<(), String> {
    if a.sparse().is_some()
        || a.dimensions() != dim
        || !types.contains(&a.data_type())
        || !(1..=600_000).contains(&a.count())
    {
        return Err("Unsupported or oversized glTF accessor".into());
    }
    let view = a.view().ok_or("Missing glTF buffer view")?;
    let stride = view.stride().unwrap_or(a.size());
    if !(a.size()..=252).contains(&stride)
        || a.offset()
            .checked_add((a.count() - 1) * stride + a.size())
            .is_none_or(|end| end > view.length())
    {
        return Err("Invalid glTF accessor range".into());
    }
    Ok(())
}

impl Mesh {
    /// Import a GLB or glTF document. Pass the containing directory for .bin files.
    pub fn gltf(bytes: &[u8], dir: Option<&Path>) -> Result<Self, String> {
        if bytes.len() > LIMIT {
            return Err("Model exceeds 16 MiB".into());
        }
        // The binary reader subtracts the header size from the declared length.
        if bytes.starts_with(b"glTF")
            && bytes.get(8..12) != Some(&(bytes.len() as u32).to_le_bytes()[..])
        {
            return Err("Invalid GLB length".into());
        }
        let parsed =
            gltf::Gltf::from_slice_without_validation(bytes).map_err(|e| format!("glTF: {e}"))?;
        let root = parsed.document.into_json();
        // gltf-json 1.4 indexes POSITION while validating its min/max.
        // Check attribute references before running its full validator.
        for prim in root.meshes.iter().flat_map(|m| &m.primitives) {
            if prim
                .attributes
                .values()
                .any(|a| a.value() >= root.accessors.len())
            {
                return Err("Invalid glTF attribute reference".into());
            }
        }
        let model = gltf::Document::from_json(root).map_err(|e| format!("glTF: {e}"))?;
        let mut blob = parsed.blob;
        if model.as_json().asset.version != "2.0" || model.extensions_required().next().is_some() {
            return Err("Expected core glTF 2.0 without required extensions".into());
        }
        let mut buffers = vec![];
        let mut budget = LIMIT;
        for b in model.buffers() {
            if b.length() == 0 || b.length() > budget {
                return Err("Invalid or oversized glTF buffer".into());
            }
            let data = match b.source() {
                Source::Bin => blob.take().ok_or("Missing GLB binary chunk")?,
                Source::Uri(uri) => buffer(uri, dir)?,
            };
            if data.len() < b.length() {
                return Err("Truncated glTF buffer".into());
            }
            budget = budget
                .checked_sub(data.len())
                .ok_or("glTF buffers exceed 16 MiB")?;
            buffers.push(data);
        }
        for view in model.views() {
            if view
                .offset()
                .checked_add(view.length())
                .is_none_or(|end| end > view.buffer().length())
            {
                return Err("Invalid glTF buffer view".into());
            }
        }
        let scene = model
            .default_scene()
            .or_else(|| model.scenes().next())
            .ok_or("Missing glTF scene")?;
        let mut todo: Vec<_> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
        let mut seen = HashSet::new();
        let mut faces = vec![];
        let mut vertex_budget = 1_200_000;
        while let Some((node, parent)) = todo.pop() {
            if !seen.insert(node.index()) {
                return Err("Repeated glTF scene node".into());
            }
            let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
            if !world.is_finite() {
                return Err("Invalid glTF transform".into());
            }
            todo.extend(node.children().map(|child| (child, world)));
            let Some(mesh) = node.mesh() else { continue };
            if node.skin().is_some() {
                return Err("Bake skinned meshes to static geometry first".into());
            }
            for prim in mesh.primitives() {
                if prim.mode() != Mode::Triangles {
                    return Err("Export glTF as triangles".into());
                }
                let pos = prim
                    .get(&Semantic::Positions)
                    .ok_or("Missing glTF positions")?;
                let uv = prim
                    .get(&Semantic::TexCoords(0))
                    .ok_or("Model needs TEXCOORD_0")?;
                if uv.normalized() != (uv.data_type() != DataType::F32) {
                    return Err("Expected float or normalized integer UVs".into());
                }
                let count = pos.count();
                if uv.count() != count || count > vertex_budget {
                    return Err("Invalid or excessive glTF vertex count".into());
                }
                vertex_budget -= count;
                check(pos, Dimensions::Vec3, &[DataType::F32])?;
                check(
                    uv,
                    Dimensions::Vec2,
                    &[DataType::F32, DataType::U8, DataType::U16],
                )?;
                let reader = prim.reader(|b| buffers.get(b.index()).map(Vec::as_slice));
                let indices: Vec<u32> = if let Some(a) = prim.indices() {
                    check(
                        a,
                        Dimensions::Scalar,
                        &[DataType::U8, DataType::U16, DataType::U32],
                    )?;
                    reader
                        .read_indices()
                        .ok_or("Invalid glTF indices")?
                        .into_u32()
                        .collect()
                } else {
                    (0..count as u32).collect()
                };
                if !indices.len().is_multiple_of(3) || faces.len() + indices.len() / 3 > 200_000 {
                    return Err("Expected complete triangles, up to 200,000".into());
                }
                let vertices: Vec<_> = reader
                    .read_positions()
                    .ok_or("Invalid positions")?
                    .zip(
                        reader
                            .read_tex_coords(0)
                            .ok_or("Invalid texture coordinates")?
                            .into_f32(),
                    )
                    .map(|(p, uv)| (world.transform_point3(Vec3::from(p)), Vec2::from(uv)))
                    .collect();
                for tri in indices.as_chunks::<3>().0 {
                    if tri.iter().any(|&i| i as usize >= vertices.len()) {
                        return Err("Index outside glTF vertex data".into());
                    }
                    let face: Face = tri.map(|i| vertices[i as usize]);
                    faces.push(face);
                }
            }
        }
        Self::from_faces(faces)
    }
}
