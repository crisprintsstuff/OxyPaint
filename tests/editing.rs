use oxypaint::{N, Project, Stroke, editor::Editor, recovery::Recovery};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

struct Temp(PathBuf);
impl Temp {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "oxypaint-{name}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dab(value: u8) -> Stroke {
    Stroke {
        ink: [value; 5],
        radius: 5.,
        erase: false,
        points: vec![[0.5, 0.5]],
        ..Default::default()
    }
}
fn fresh() -> Editor {
    Editor::new(Project::default(), false)
}

#[test]
fn every_edit_round_trips_across_selection_changes() {
    let mut e = fresh();
    let mut states = vec![e.project().clone()];
    e.paint(dab(1));
    states.push(e.project().clone());
    e.add_layer();
    states.push(e.project().clone());
    e.paint(dab(2));
    states.push(e.project().clone());
    e.move_layer(-1);
    states.push(e.project().clone());
    assert_eq!(e.label(e.active()), 2);
    e.toggle(1);
    states.push(e.project().clone());
    let mut g = e.project().graph.clone();
    g.low = [9; 5];
    e.set_graph(g);
    states.push(e.project().clone());
    e.paint(Stroke {
        erase: true,
        ..dab(3)
    });
    states.push(e.project().clone());
    for expected in states.iter().rev().skip(1) {
        e.select(1 - e.active());
        assert!(e.undo());
        assert!(e.project() == expected);
    }
    assert!(!e.dirty() && !e.undo());
    for expected in states.iter().skip(1) {
        e.select(1 - e.active());
        assert!(e.redo());
        assert!(e.project() == expected);
    }
    assert!(e.dirty() && !e.redo());
}
#[test]
fn lower_layer_preview_matches_commit_without_covering_upper_paint() {
    let mut e = fresh();
    e.add_layer();
    e.paint(dab(23));
    e.select(0);
    let base = vec![[0; 5]; N * N];
    let preview = e.project().preview(&base, Some((0, &dab(77))));
    let center = N * N / 2 + N / 2;
    assert_eq!(preview[center], [23; 5]);
    e.paint(dab(77));
    assert!(preview == e.project().compose(&base));
    e.move_layer(1);
    assert_eq!(e.project().compose(&base)[center], [77; 5]);
    e.select(0);
    e.undo();
    assert_eq!(e.label(e.active()), 1);
}
#[test]
fn save_point_survives_redo_but_not_branching() {
    let dir = Temp::new("save");
    let file = dir.0.join("one.oxy");
    let mut e = fresh();
    e.paint(dab(1));
    e.save(&file).unwrap();
    assert!(!e.dirty());
    e.undo();
    assert!(e.dirty());
    e.redo();
    assert!(!e.dirty());
    e.undo();
    e.paint(dab(2));
    assert!(e.dirty() && !e.can_redo());
    assert!(e.save(&file).is_err());
    assert!(e.dirty());
    assert_eq!(
        Project::open(&file).unwrap().layers[0].strokes[0].ink,
        [1; 5]
    );
}
#[test]
fn hidden_layers_and_boundary_moves_create_no_history() {
    let mut e = fresh();
    e.move_layer(-1);
    e.move_layer(1);
    e.select(7);
    assert!(!e.can_undo());
    e.toggle(0);
    e.paint(dab(1));
    e.undo();
    assert!(!e.dirty() && e.can_redo());
    for _ in 0..20 {
        e.add_layer()
    }
    assert_eq!(e.project().layers.len(), 16);
    e.undo();
    assert_eq!(e.project().layers.len(), 15);
}
#[test]
fn recovery_ignores_live_windows_and_preserves_last_good_write() {
    let dir = Temp::new("recovery");
    let a = Recovery::start(&dir.0).unwrap();
    let b = Recovery::start(&dir.0).unwrap();
    let mut e = fresh();
    a.write(e.project()).unwrap();
    b.write(e.project()).unwrap();
    e.paint(dab(4));
    a.write(e.project()).unwrap();
    assert!(Recovery::interrupted(&dir.0).unwrap().is_empty());
    fs::create_dir(
        a.path()
            .with_extension(format!("{}.tmp", std::process::id())),
    )
    .unwrap();
    assert!(a.write(&Project::default()).is_err());
    drop(a);
    let stale = Recovery::interrupted(&dir.0).unwrap();
    assert_eq!(stale.len(), 1);
    let restored = Editor::new(Project::open(stale[0].path()).unwrap(), true);
    assert!(restored.dirty() && restored.project() == e.project());
    stale[0].clear().unwrap();
    drop(stale);
    assert!(b.path().is_file());
    b.clear().unwrap();
    drop(b);
    assert!(Recovery::interrupted(&dir.0).unwrap().is_empty());
}
