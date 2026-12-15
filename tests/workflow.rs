use glam::{Quat, Vec2};
use oxypaint::{view::*, *};
use std::fs;

fn dab(ink: Surface, erase: bool) -> Stroke {
    Stroke {
        ink,
        radius: 4.,
        erase,
        points: vec![[0.5, 0.5]],
        ..Default::default()
    }
}
#[test]
fn painting_survives_graph_changes_and_eraser_reveals_lower_layer() {
    let mut p = Project::default();
    let orange = [254, 120, 70, 12, 182];
    p.layers[0].strokes.push(dab(orange, false));
    let old = p.graph.render();
    p.graph.nodes[2].kind = Kind::Invert;
    let new = p.graph.render();
    assert_ne!(old, new);
    let center = index(Vec2::splat(0.5));
    p.layers.push(Layer {
        hidden: false,
        strokes: vec![dab([0; 5], false)],
    });
    assert_eq!(p.compose(&new)[center], [0; 5]);
    p.layers[1].strokes.push(dab([0; 5], true));
    assert_eq!(p.compose(&new)[center], orange);
    p.layers[0].hidden = true;
    assert!(p.compose(&new) == new);
}

#[test]
fn obj_picks_front_surface_and_rejects_missing_uv() {
    let geo = "v -1 -1 0\nv 1 -1 0\nv 0 1 0\nv -1 -1 1\nv 1 -1 1\nv 0 1 1\n";
    assert!(Mesh::obj(format!("{geo}f 1 2 3").as_bytes()).is_err());
    let mesh =
        Mesh::obj(format!("{geo}vt 0 0\nvt 0.4 0.75\nf 4/2 5/2 6/2\nf 1/1 2/1 3/1").as_bytes())
            .unwrap();
    let h = project(Some(&mesh), Quat::IDENTITY, 1.);
    assert!(h[0].is_none());
    assert!(
        h[index(Vec2::splat(0.5))]
            .unwrap()
            .uv
            .distance(Vec2::new(0.4, 0.25))
            < 0.001
    );
}
#[test]
fn orbit_changes_sphere_picking() {
    let center = index(Vec2::splat(0.5));
    let a = project(None, Quat::IDENTITY, 1.)[center].unwrap();
    let b = project(None, Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), 1.)[center].unwrap();
    assert!((a.uv.x - b.uv.x - 0.25).abs() < 0.001);
}
#[test]
fn roundtrip_export_and_refuse_overwrite() {
    let folder = std::env::temp_dir().join(format!(
        "oxy-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&folder).unwrap();
    let file = folder.join("test.oxy");
    let mut p = Project::default();
    p.layers[0].strokes.push(dab([1, 2, 3, 4, 5], false));
    p.save(&file).unwrap();
    assert!(p.save(&file).is_err());
    assert!(Project::open(&file).unwrap() == p);
    let maps = folder.join("maps");
    let pixels = p.compose(&p.graph.render());
    export(&maps, &pixels).unwrap();
    assert!(export(&maps, &pixels).is_err());
    for (name, sample) in [
        ("basecolor", &[1, 2, 3][..]),
        ("roughness", &[4][..]),
        ("metallic", &[5][..]),
    ] {
        let mut reader =
            png::Decoder::new(fs::File::open(maps.join(format!("{name}.png"))).unwrap())
                .read_info()
                .unwrap();
        let mut out = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut out).unwrap();
        assert_eq!((info.width, info.height), (512, 512));
        let i = index(Vec2::splat(0.5)) * sample.len();
        assert_eq!(&out[i..i + sample.len()], sample);
    }
    p.graph.nodes[1].a = 1;
    let bad = folder.join("cycle.oxy");
    p.save(&bad).unwrap();
    assert!(Project::open(&bad).is_err());
    fs::remove_dir_all(folder).unwrap();
}
