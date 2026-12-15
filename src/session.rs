//! Desktop document lifecycle. Keep pending gestures separate until pointer release.
use super::*;

impl Studio {
    pub(super) fn start_recovery(&mut self) {
        let result = recovery::directory().and_then(|dir| {
            self.recovery = Some(Recovery::start(&dir)?);
            self.interrupted = Recovery::interrupted(&dir)?;
            Ok(())
        });
        if let Err(e) = result {
            self.warning = Some(format!("Recovery unavailable · {e}"))
        }
    }
    pub(super) fn dirty(&self) -> bool {
        self.editor.dirty() || self.stroke.is_some() || self.graph != self.editor.project().graph
    }
    fn checkpoint(&mut self) {
        if let Some(slot) = &self.recovery {
            let result = if self.editor.dirty() {
                slot.write(self.editor.project())
            } else {
                slot.clear().map_err(|e| e.to_string())
            };
            self.warning = result.err().map(|e| format!("Recovery failed · {e}"));
        }
    }
    pub(super) fn changed(&mut self) {
        if self.graph != self.editor.project().graph {
            self.graph = self.editor.project().graph.clone();
            self.base = self.graph.render();
        }
        self.refresh();
        self.checkpoint();
    }
    pub(super) fn finish_gesture(&mut self) {
        self.gesture = None;
        let mut edited = false;
        if let Some(stroke) = self.stroke.take() {
            self.editor.paint(stroke);
            edited = true;
        }
        if self.graph != self.editor.project().graph {
            self.editor.set_graph(self.graph.clone());
            edited = true;
        }
        if edited {
            self.checkpoint()
        }
    }
    pub(super) fn undo(&mut self, redo: bool) {
        self.finish_gesture();
        let changed = if redo {
            self.editor.redo()
        } else {
            self.editor.undo()
        };
        if changed {
            self.changed()
        }
    }
    pub(super) fn save_project(&mut self) -> bool {
        self.finish_gesture();
        let dest = Path::new(&self.path).with_extension("oxy");
        match self.editor.save(&dest) {
            Ok(()) => {
                self.path = dest.display().to_string();
                self.status = format!("Saved {}", self.path);
                self.checkpoint();
                true
            }
            Err(e) => {
                self.status = format!("Save failed · {e} · Choose a fresh filename");
                self.save_error = Some(self.status.clone());
                false
            }
        }
    }
    pub(super) fn request_open(&mut self, path: &Path) {
        self.finish_gesture();
        if self.editor.dirty()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("oxy"))
        {
            self.save_error = None;
            self.pending = Some(Pending::Open(path.to_owned()));
        } else {
            self.load_path(path)
        }
    }
    fn load_path(&mut self, path: &Path) {
        self.status = match self.open(path) {
            Ok(()) => format!("Opened {}", path.display()),
            Err(e) => format!("Open failed · {e}"),
        }
    }
    pub(super) fn handle_requests(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing && self.dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.finish_gesture();
            self.save_error = None;
            self.pending = Some(Pending::Close);
        }
        if self.pending.is_some() || !self.interrupted.is_empty() {
            return;
        }
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
        {
            self.request_open(&path);
            return;
        }
        if !ctx.wants_keyboard_input() && !ctx.input(|i| i.pointer.primary_down()) {
            self.shortcuts(ctx);
            if ctx.input_mut(|i| {
                i.consume_key(
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                    egui::Key::Z,
                )
            }) {
                self.undo(true)
            } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z)) {
                self.undo(false)
            }
        }
    }
    fn proceed(&mut self, ctx: &egui::Context) {
        match self.pending.take() {
            Some(Pending::Open(path)) => self.load_path(&path),
            Some(Pending::Close) => {
                if let Some(slot) = &self.recovery
                    && let Err(e) = slot.clear()
                {
                    self.warning = Some(format!("Could not discard recovery · {e}"));
                    return;
                }
                self.closing = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close)
            }
            None => {}
        }
    }
    fn restore(&mut self) {
        let Some(slot) = self.interrupted.last() else {
            return;
        };
        match Project::open(slot.path()) {
            Ok(doc) => {
                self.editor = Editor::new(doc, true);
                self.recovery = self.interrupted.pop();
                self.interrupted.clear();
                self.path = "recovered.oxy".into();
                self.status = "Recovered project · Save under a fresh name".into();
                self.changed();
            }
            Err(e) => self.status = format!("Recovery failed · {e}"),
        }
    }
    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        if !self.interrupted.is_empty() {
            egui::Modal::new("recovery".into()).show(ctx, |ui| {
                ui.heading("Recover interrupted work?");
                ui.label("Restore the project or leave it for the next launch.");
                if let Some(slot) = self.interrupted.last() {
                    ui.small(slot.path().display().to_string());
                }
                ui.label(&self.status);
                ui.horizontal(|ui| {
                    if ui.button("Recover").clicked() {
                        self.restore()
                    }
                    if ui.button("Later").clicked() {
                        self.interrupted.pop();
                    }
                    if ui.button("Discard copy").clicked()
                        && let Some(slot) = self.interrupted.last()
                    {
                        match slot.clear() {
                            Ok(()) => {
                                self.interrupted.pop();
                            }
                            Err(e) => self.status = e.to_string(),
                        }
                    }
                });
            });
        } else if let Some(action) = &self.pending {
            let description = match action {
                Pending::Close => "Save your changes before closing?".into(),
                Pending::Open(path) => {
                    format!("Save your changes before opening {}?", path.display())
                }
            };
            egui::Modal::new("unsaved".into()).show(ctx, |ui| {
                ui.heading("Unsaved changes");
                ui.label(description);
                ui.label("Save to a new project file");
                ui.text_edit_singleline(&mut self.path);
                if let Some(error) = &self.save_error {
                    ui.colored_label(Color32::LIGHT_RED, error);
                }
                ui.horizontal(|ui| {
                    if ui.button("Save as").clicked() && self.save_project() {
                        self.proceed(ctx)
                    }
                    if ui.button("Discard changes").clicked() {
                        self.proceed(ctx)
                    }
                    if ui.button("Cancel").clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Escape))
                    {
                        self.pending = None
                    }
                });
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_controls_leave_history_alone_and_mask_applies_to_preview() {
        let mut studio = Studio::new();
        studio.choose_view(View::Split);
        studio.choose_mode(Mode::Hide);
        assert_eq!(studio.channel, 4);
        studio.choose_mode(Mode::Paint);
        assert_eq!(studio.channel, 0);
        studio.brush.locked = [true; 3];
        studio.paint(Vec2::splat(0.5), true);
        studio.finish_gesture();
        assert!(!studio.dirty());
        studio.brush.locked = [false; 3];
        studio.paint(Vec2::splat(0.5), true);
        studio.finish_gesture();
        studio.choose_mode(Mode::Hide);
        studio.paint(Vec2::splat(0.5), true);
        let center = index(Vec2::splat(0.5));
        assert_eq!(studio.pixels[center], studio.base[center]);
        // The soft edge retains partial paint. Preview must match replay there too.
        let preview = studio.pixels.clone();
        studio.finish_gesture();
        assert!(preview == studio.editor.project().compose(&studio.base));
        studio.undo(false);
        assert_eq!(studio.pixels[center], studio.brush.ink);
        studio.undo(false);
        assert!(!studio.dirty());
    }
    #[test]
    fn failed_open_preserves_history_and_recovery_until_saved() {
        let dir = std::env::temp_dir().join(format!(
            "oxypaint-session-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut studio = Studio::new();
        studio.recovery = Some(Recovery::start(&dir).unwrap());
        let snapshot = studio.recovery.as_ref().unwrap().path().to_owned();
        studio.paint(Vec2::splat(0.5), false);
        studio.paint(Vec2::splat(0.51), false);
        studio.finish_gesture();
        assert!(studio.dirty() && snapshot.is_file());
        let invalid = dir.join("invalid.oxy");
        std::fs::write(&invalid, b"bad").unwrap();
        studio.request_open(&invalid);
        assert!(matches!(studio.pending, Some(Pending::Open(_))));
        studio.proceed(&egui::Context::default());
        assert!(studio.dirty() && snapshot.is_file());
        studio.undo(false);
        assert!(!studio.dirty() && !snapshot.exists());
        studio.undo(true);
        assert!(studio.dirty() && snapshot.exists());
        studio.path = invalid.display().to_string();
        assert!(!studio.save_project());
        assert!(studio.dirty() && snapshot.exists());
        studio.path = dir.join("saved.oxy").display().to_string();
        assert!(studio.save_project());
        assert!(!studio.dirty() && !snapshot.exists());
        drop(studio);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
