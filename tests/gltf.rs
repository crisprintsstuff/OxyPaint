use base64::{Engine, engine::general_purpose::STANDARD};
use glam::Quat;
use oxypaint::{N, view::*};
use serde_json::json;
fn triangle() -> (serde_json::Value, Vec<u8>) {
    let data: Vec<_> = [
        -1f32, -1., 0., 1., -1., 0., 0., 1., 0., 0., 1., 1., 1., 0.5, 0.,
    ]
    .into_iter()
    .flat_map(f32::to_le_bytes)
    .chain([0, 1, 2])
    .collect();
    let doc = json!({
        "asset":{"version":"2.0"},"buffers":[{"byteLength":63}],
        "bufferViews":[{"buffer":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":24},{"buffer":0,"byteOffset":60,"byteLength":3}],
        "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[-1,-1,0],"max":[1,1,0]},{"bufferView":1,"componentType":5126,"count":3,"type":"VEC2"},{"bufferView":2,"componentType":5121,"count":3,"type":"SCALAR"}],
        "meshes":[{"primitives":[{"attributes":{"POSITION":0,"TEXCOORD_0":1},"indices":2}]}],
        "nodes":[{"children":[1],"scale":[-1,1,1]},{"mesh":0}],
        "scenes":[{"nodes":[0]}],"scene":0
    });
    (doc, data)
}
fn check(mesh: Mesh) {
    let hits = project(Some(&mesh), Quat::IDENTITY, 1.);
    let hit = hits[210 * N + 296].unwrap();
    assert!(hit.uv.x < 0.45 && hit.uv.y < 0.4);
}
#[test]
fn embedded_and_binary_share_scene_transform_and_top_left_uv() {
    let (mut doc, mut bin) = triangle();
    let mut json = doc.to_string().into_bytes();
    while !json.len().is_multiple_of(4) {
        json.push(b' ')
    }
    bin.push(0);
    let mut glb = Vec::from(*b"glTF");
    glb.extend(2u32.to_le_bytes());
    glb.extend(((28 + bin.len() + json.len()) as u32).to_le_bytes());
    for (kind, bytes) in [(b"JSON", json.as_slice()), (b"BIN\0", bin.as_slice())] {
        glb.extend((bytes.len() as u32).to_le_bytes());
        glb.extend(kind);
        glb.extend(bytes)
    }
    check(Mesh::gltf(&glb, None).unwrap());
    doc["buffers"][0]["uri"] = json!(format!(
        "data:application/octet-stream;base64,{}",
        STANDARD.encode(&bin)
    ));
    check(Mesh::gltf(doc.to_string().as_bytes(), None).unwrap());
    doc["nodes"][0]["children"] = json!([0]);
    assert!(Mesh::gltf(doc.to_string().as_bytes(), None).is_err());
}

#[test]
fn only_local_buffers_with_valid_indices_are_accepted() {
    let dir = std::env::temp_dir().join(format!("oxy-gltf-{}", std::process::id()));
    let child = dir.join("scene");
    std::fs::create_dir_all(&child).unwrap();
    let (mut doc, mut bin) = triangle();
    let file = child.join("mesh data.bin");
    std::fs::write(&file, &bin).unwrap();
    std::fs::write(dir.join("outside.bin"), &bin).unwrap();
    for uri in [
        "https://example.org/data.bin",
        "%2e%2e/outside.bin",
        "../outside.bin",
    ] {
        doc["buffers"][0]["uri"] = json!(uri);
        assert!(Mesh::gltf(doc.to_string().as_bytes(), Some(&child)).is_err());
    }
    doc["buffers"][0]["uri"] = json!("mesh%20data.bin");
    let load = || Mesh::gltf(doc.to_string().as_bytes(), Some(&child));
    check(load().unwrap());
    bin[62] = 3;
    std::fs::write(&file, &bin).unwrap();
    assert!(load().is_err());
    std::fs::write(&file, &bin[..60]).unwrap();
    assert!(load().is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn malformed_header_and_missing_accessor_return_errors() {
    assert!(Mesh::gltf(b"glTF\x02\0\0\0\0\0\0\0", None).is_err());
    let (mut doc, _) = triangle();
    doc["meshes"][0]["primitives"][0]["attributes"]["POSITION"] = json!(100);
    assert!(Mesh::gltf(doc.to_string().as_bytes(), None).is_err());
}
