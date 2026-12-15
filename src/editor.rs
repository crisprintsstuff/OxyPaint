//! Reversible project edits. Layer indices are valid because changes replay in order.
use crate::{Graph, Layer, Project, Stroke};
use std::path::Path;

enum Change {
    Graph(Graph),
    Stroke(usize, Option<Stroke>),
    Visibility(usize),
    Add(usize),
    Move(usize, usize),
}

pub struct Editor {
    project: Project,
    active: usize,
    labels: Vec<usize>,
    history: Vec<Change>,
    cursor: usize,
    saved: Option<usize>,
}

impl Editor {
    pub fn new(project: Project, recovered: bool) -> Self {
        let count = project.layers.len();
        Self {
            project,
            active: count - 1,
            labels: (1..=count).collect(),
            history: vec![],
            cursor: 0,
            saved: (!recovered).then_some(0),
        }
    }
    pub fn project(&self) -> &Project {
        &self.project
    }
    pub fn active(&self) -> usize {
        self.active
    }
    pub fn label(&self, index: usize) -> usize {
        self.labels[index]
    }
    pub fn select(&mut self, index: usize) {
        if index < self.labels.len() {
            self.active = index;
        }
    }
    pub fn dirty(&self) -> bool {
        self.saved != Some(self.cursor)
    }
    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        self.project.save(path)?;
        self.saved = Some(self.cursor);
        Ok(())
    }
    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }
    pub fn can_redo(&self) -> bool {
        self.cursor < self.history.len()
    }
    pub fn undo(&mut self) -> bool {
        if !self.can_undo() {
            return false;
        }
        self.cursor -= 1;
        self.apply(false);
        true
    }
    pub fn redo(&mut self) -> bool {
        if !self.can_redo() {
            return false;
        }
        self.apply(true);
        self.cursor += 1;
        true
    }
    fn push(&mut self, change: Change) {
        if self.saved.is_some_and(|s| s > self.cursor) {
            self.saved = None
        }
        self.history.truncate(self.cursor);
        self.history.push(change);
        self.redo();
    }
    fn apply(&mut self, forward: bool) {
        let layers = &mut self.project.layers;
        match &mut self.history[self.cursor] {
            Change::Graph(other) => std::mem::swap(&mut self.project.graph, other),
            Change::Stroke(i, slot) => {
                self.active = *i;
                let strokes = &mut layers[*i].strokes;
                if let Some(s) = slot.take() {
                    strokes.push(s)
                } else {
                    *slot = strokes.pop()
                }
            }
            Change::Visibility(i) => {
                layers[*i].hidden = !layers[*i].hidden;
            }
            Change::Add(previous) => {
                if forward {
                    layers.push(Layer::default());
                    self.labels.push(layers.len());
                    self.active = layers.len() - 1;
                } else {
                    layers.pop();
                    self.labels.pop();
                    self.active = *previous;
                }
            }
            Change::Move(from, to) => {
                layers.swap(*from, *to);
                self.labels.swap(*from, *to);
                self.active = if forward { *to } else { *from };
            }
        }
    }
    pub fn add_layer(&mut self) {
        if self.labels.len() < 16 {
            self.push(Change::Add(self.active))
        }
    }
    pub fn toggle(&mut self, i: usize) {
        if i < self.labels.len() {
            self.push(Change::Visibility(i))
        }
    }
    pub fn move_layer(&mut self, delta: isize) {
        let to = self.active.saturating_add_signed(delta);
        if self.active.abs_diff(to) == 1 && to < self.labels.len() {
            self.push(Change::Move(self.active, to))
        }
    }
    pub fn paint(&mut self, stroke: Stroke) {
        if (!stroke.points.is_empty() || !stroke.spans.is_empty())
            && (stroke.mask || !stroke.locked.iter().all(|v| *v))
            && !self.project.layers[self.active].hidden
        {
            self.push(Change::Stroke(self.active, Some(stroke)))
        }
    }
    pub fn set_graph(&mut self, graph: Graph) {
        if graph != self.project.graph {
            self.push(Change::Graph(graph))
        }
    }
}
