use glam::{Quat, Vec2};
use oxypaint::{brush::*, editor::Editor, view::*, *};

// Two adjacent quads in space use opposite ends of the texture.
const SPLIT: &str = "v -1 -1 0
v 0 -1 0
v 1 -1 0
v -1 1 0
v 0 1 0
v 1 1 0
vt 0 0
vt 0.25 0
vt 0.25 1
vt 0 1
vt 0.75 0
vt 1 0
vt 1 1
vt 0.75 1
f 1/1 2/2 5/3 4/4
f 2/5 3/6 6/7 5/8
";
#[test]
fn projected_drag_crosses_seam_without_painting_the_gap() {
    let mesh = Mesh::obj(SPLIT.as_bytes()).unwrap();
    let hits = project(Some(&mesh), Quat::IDENTITY, 1.);
    let map = Projection::new(Some(&mesh), Quat::IDENTITY, 1., &hits);
    let mut g = Gesture::new(Brush {
        radius: 12.,
        ..Default::default()
    });
    g.extend(Vec2::new(0.43, 0.5), Some(&map));
    g.extend(Vec2::new(0.57, 0.5), Some(&map));
    let mut e = Editor::new(Project::default(), false);
    e.paint(g.stroke());
    let p = e.project().compose(&vec![[0; 5]; N * N]);
    for y in 245..267 {
        for x in 110..128 {
            assert_ne!(p[y * N + x], [0; 5]);
            assert_ne!(p[y * N + N - 1 - x], [0; 5])
        }
        assert!(p[y * N + 128..y * N + 384].iter().all(|v| *v == [0; 5]));
    }
    assert!(e.undo() && !e.can_undo());
}

fn dab(brush: Brush) -> Stroke {
    let mut g = Gesture::new(brush);
    g.extend(Vec2::splat(0.5), None);
    g.stroke()
}
#[test]
fn mask_is_independent_of_paint_and_moves_with_layer() {
    let mut e = Editor::new(Project::default(), false);
    let base = vec![[25; 5]; N * N];
    let center = N * N / 2 + N / 2;
    let brush = Brush {
        ink: [255; 5],
        locked: [true, false, true],
        ..Default::default()
    };
    e.paint(dab(brush));
    let before = e.project().compose(&base)[center];
    assert_eq!(before, [25, 25, 25, 255, 25]);
    e.paint(dab(Brush {
        mode: Mode::Hide,
        ..brush
    }));
    e.paint(dab(brush));
    assert_eq!(e.project().compose(&base)[center], base[center]);
    e.add_layer();
    e.move_layer(-1);
    e.select(1);
    e.paint(dab(Brush {
        mode: Mode::Reveal,
        ..brush
    }));
    assert_eq!(e.project().compose(&base)[center], before);
    e.select(0);
    e.undo();
    assert_eq!(e.project().compose(&base)[center], base[center]);
}

#[test]
fn hidden_geometry_does_not_receive_projected_paint() {
    let mesh = Mesh::obj(
        b"v -1 -1 1
v 1 -1 1
v 0 1 1
v -1 -1 -1
v 1 -1 -1
v 0 1 -1
vt 0 0
vt 0.5 0
vt 0.25 1
vt 0.5 0
vt 1 0
vt 0.75 1
f 1/1 2/2 3/3
f 4/4 5/5 6/6
",
    )
    .unwrap();
    let hits = project(Some(&mesh), Quat::IDENTITY, 1.);
    let map = Projection::new(Some(&mesh), Quat::IDENTITY, 1., &hits);
    let mut g = Gesture::new(Brush::default());
    g.extend(Vec2::splat(0.5), Some(&map));
    let mut doc = Project::default();
    doc.layers[0].strokes.push(g.stroke());
    let pixels = doc.compose(&vec![[0; 5]; N * N]);
    assert_ne!(pixels[N * N / 2 + N / 4], [0; 5]);
    assert!(
        pixels
            .as_chunks::<N>()
            .0
            .iter()
            .all(|row| row[N / 2..].iter().all(|p| *p == [0; 5]))
    );
}

#[test]
fn hardness_controls_the_edge_and_erase_respects_locks() {
    let mut e = Editor::new(Project::default(), false);
    let brush = Brush {
        hardness: 0.,
        ink: [255; 5],
        ..Default::default()
    };
    let base = vec![[0; 5]; N * N];
    let edge = N * N / 2 + N / 2 + 9;
    e.paint(dab(Brush {
        locked: [true; 3],
        ..brush
    }));
    assert!(!e.can_undo());
    e.paint(dab(brush));
    let soft = e.project().compose(&base);
    assert!(soft[edge][0] > 0 && soft[edge][0] < soft[edge - 5][0]);
    let hard = Brush {
        hardness: 1.,
        ..brush
    };
    e.paint(dab(hard));
    assert_eq!(e.project().compose(&base)[edge], [255; 5]);
    e.paint(dab(Brush {
        mode: Mode::Erase,
        locked: [false, true, false],
        ..hard
    }));
    assert_eq!(e.project().compose(&base)[edge], [0, 0, 0, 255, 0]);
}

#[test]
fn legacy_dabs_survive_migration_and_new_strokes_replay_without_a_mesh() {
    use serde_json::json;
    let dir = std::env::temp_dir().join(format!("oxypaint-migration-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let src = dir.join("legacy.oxy");
    let dst = dir.join("updated.oxy");
    let mut legacy = serde_json::to_value(Project::default()).unwrap();
    legacy["version"] = json!(1);
    legacy["layers"][0]["strokes"] =
        json!([{"radius":4,"ink":[15,30,45,60,75],"points":[[0.5,0.5]],"erase":false}]);
    std::fs::write(&src, legacy.to_string()).unwrap();
    let mut doc = Project::open(&src).unwrap();
    let base = vec![[0; 5]; N * N];
    assert_eq!(doc.compose(&base)[N * N / 2 + N / 2], [15, 30, 45, 60, 75]);
    let mesh = Mesh::gltf(include_bytes!("../examples/split.gltf"), None).unwrap();
    let hits = project(Some(&mesh), Quat::IDENTITY, 1.);
    let map = Projection::new(Some(&mesh), Quat::IDENTITY, 1., &hits);
    let mut g = Gesture::new(Brush {
        locked: [false, true, true],
        ..Default::default()
    });
    g.extend(Vec2::splat(0.5), Some(&map));
    doc.layers[0].strokes.push(g.stroke());
    doc.layers[0].strokes.push(dab(Brush {
        mode: Mode::Hide,
        ..Default::default()
    }));
    doc.save(&dst).unwrap();
    let reloaded = Project::open(&dst).unwrap();
    assert!(reloaded == doc);
    let pixels = reloaded.compose(&base);
    assert!(pixels == doc.compose(&base));
    assert_eq!(pixels[N * N / 2 + N / 2], [0; 5]);
    assert_eq!(pixels[N * N / 2 + N / 4 - 1], [255, 139, 65, 0, 0]);
    assert_eq!(std::fs::read_to_string(src).unwrap(), legacy.to_string());
    let mut invalid = serde_json::to_value(&reloaded).unwrap();
    assert_eq!(invalid["version"], 2);
    invalid["layers"][0]["strokes"][1]["spans"][0]["start"] = json!(usize::MAX);
    std::fs::write(&dst, invalid.to_string()).unwrap();
    assert!(Project::open(&dst).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn minified_triangle_edges_leave_no_pinholes_in_the_mask() {
    let mesh = Mesh::gltf(include_bytes!("../examples/split.gltf"), None).unwrap();
    let hits = project(Some(&mesh), Quat::IDENTITY, 1.);
    let projection = Projection::new(Some(&mesh), Quat::IDENTITY, 1., &hits);
    let mut gesture = Gesture::new(Brush {
        mode: Mode::Hide,
        radius: 24.,
        hardness: 0.,
        ..Default::default()
    });
    gesture.extend(Vec2::new(0.346, 0.4), Some(&projection));
    gesture.extend(Vec2::new(0.346, 0.6), Some(&projection));
    let layer = Layer::default();
    let mask = layer.mask(Some(&gesture.stroke())).unwrap();
    for y in 190..322 {
        for x in 60..68 {
            assert!(mask[y * N + x] < 65, "Gap at {x},{y}");
        }
    }
}
