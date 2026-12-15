#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use eframe::egui::{self, Color32, RichText, Ui};
use glam::{Quat, Vec2};
use oxypaint::{
    brush::{Brush, Gesture, Mode, Projection},
    editor::Editor,
    recovery::Recovery,
};
use oxypaint::{view::*, *};
use std::path::{Path, PathBuf};
mod session;
mod workspace;
use workspace::*;
enum Pending {
    Open(PathBuf),
    Close,
}

fn main() -> eframe::Result {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--version")
    {
        println!("OxyPaint {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    eframe::run_native(
        "OxyPaint",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1280., 820.])
                .with_min_inner_size([980., 680.]),
            ..Default::default()
        },
        Box::new(|cc| {
            theme(&cc.egui_ctx);
            let mut studio = Studio::new();
            studio.start_recovery();
            Ok(Box::new(studio))
        }),
    )
}
struct Studio {
    editor: Editor,
    graph: Graph,
    recovery: Option<Recovery>,
    interrupted: Vec<Recovery>,
    warning: Option<String>,
    pending: Option<Pending>,
    save_error: Option<String>,
    closing: bool,
    mesh: Option<Mesh>,
    hits: Vec<Option<Hit>>,
    rotation: Quat,
    zoom: f32,
    base: Vec<Surface>,
    pixels: Vec<Surface>,
    textures: [Option<egui::TextureHandle>; 2],
    brush: Brush,
    gesture: Option<Gesture>,
    projection: Option<Projection>,
    stroke: Option<Stroke>,

    path: String,
    status: String,
    workspace: Workspace,
    channel: usize,
}
impl Studio {
    fn new() -> Self {
        let doc = Project::default();
        let base = doc.graph.render();
        Self {
            graph: doc.graph.clone(),
            editor: Editor::new(doc, false),
            recovery: None,
            interrupted: vec![],
            warning: None,
            pending: None,
            save_error: None,
            closing: false,
            mesh: None,
            hits: project(None, Quat::IDENTITY, 1.),
            rotation: Quat::IDENTITY,
            zoom: 1.,
            pixels: base.clone(),
            base,
            textures: [None, None],
            brush: Brush::default(),
            gesture: None,
            projection: None,
            stroke: None,

            path: "sample.oxy".into(),
            status: "Ready   /   Drop a UV-mapped OBJ, glTF, GLB or an .oxy project".into(),
            workspace: Workspace::default(),
            channel: 0,
        }
    }
    fn refresh(&mut self) {
        self.pixels = self.editor.project().preview(
            &self.base,
            self.stroke.as_ref().map(|s| (self.editor.active(), s)),
        );
        self.textures = [None, None];
    }
    fn camera(&mut self) {
        self.projection = None;
        self.hits = project(self.mesh.as_ref(), self.rotation, self.zoom);
        self.textures[0] = None;
    }
    fn open(&mut self, path: &Path) -> Result<(), String> {
        match path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase()
            .as_str()
        {
            format @ ("obj" | "glb" | "gltf") => {
                let bytes = read_limited(path)?;
                let dir = path
                    .parent()
                    .filter(|dir| !dir.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
                self.mesh = Some(if format == "obj" {
                    Mesh::obj(&bytes)?
                } else {
                    Mesh::gltf(&bytes, Some(dir))?
                });
                self.workspace.model = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                self.rotation = Quat::IDENTITY;
                self.zoom = 1.;
                self.camera()
            }
            "oxy" => {
                let doc = Project::open(path)?;
                self.editor = Editor::new(doc, false);
                self.changed();
                self.path = path.display().to_string();
            }
            _ => {
                return Err("Choose .obj, .gltf or .glb for geometry or .oxy for materials".into());
            }
        }
        Ok(())
    }
    fn draw_canvas(&mut self, ui: &mut Ui, flat: bool, size: f32) {
        let tex = self.textures[flat as usize].get_or_insert_with(|| {
            let channel = if !flat && self.workspace.view == View::Split {
                0
            } else {
                self.channel
            };
            let mask = (channel == 4)
                .then(|| {
                    self.editor.project().layers[self.editor.active()].mask(self.stroke.as_ref())
                })
                .flatten();
            let pixels = (0..N * N)
                .map(|i| {
                    let texel = if flat {
                        i
                    } else if let Some(hit) = self.hits[i] {
                        if channel == 0 {
                            let [r, g, b] = shade(hit, &self.pixels);
                            return Color32::from_rgb(r, g, b);
                        }
                        index(hit.uv)
                    } else {
                        return Color32::TRANSPARENT;
                    };
                    let [r, g, b, rough, metal] = self.pixels[texel];
                    match channel {
                        2 => Color32::from_gray(rough),
                        3 => Color32::from_gray(metal),
                        4 => Color32::from_gray(mask.as_ref().map_or(255, |m| m[texel])),
                        _ => Color32::from_rgb(r, g, b),
                    }
                })
                .collect();
            ui.ctx().load_texture(
                if flat { "uv" } else { "model" },
                egui::ColorImage {
                    size: [N, N],
                    pixels,
                },
                egui::TextureOptions::LINEAR,
            )
        });
        let response = ui.add(
            egui::Image::new((tex.id(), egui::Vec2::splat(size)))
                .sense(egui::Sense::click_and_drag()),
        );
        if !flat {
            let scroll = if response.hovered() {
                ui.input(|i| i.smooth_scroll_delta.y)
            } else {
                0.
            };
            let delta = response.drag_delta();
            if self.gesture.is_none()
                && (response.dragged_by(egui::PointerButton::Secondary) || scroll != 0.)
            {
                self.rotation = (Quat::from_rotation_y(delta.x * 0.01)
                    * Quat::from_rotation_x(delta.y * 0.01)
                    * self.rotation)
                    .normalize();
                self.zoom = (self.zoom * (scroll * 0.003).exp()).clamp(0.4, 3.);
                self.camera();
                ui.ctx().request_repaint();
                return;
            }
        }
        if let Some(pos) = response.hover_pos() {
            let p = (pos - response.rect.min) / size;
            let uv = Vec2::new(p.x, p.y);
            if flat || self.hits[index(uv)].is_some() {
                ui.painter().circle_stroke(
                    pos,
                    self.brush.radius * size / N as f32,
                    (1., Color32::WHITE),
                );
                if (response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down()))
                    || (response.clicked() && self.stroke.is_none())
                {
                    self.paint(uv, flat);
                    ui.ctx().request_repaint();
                }
            } else if let Some(gesture) = &mut self.gesture {
                gesture.interrupt()
            }
        }
        if response.is_pointer_button_down_on()
            && !response.hovered()
            && let Some(g) = &mut self.gesture
        {
            g.interrupt()
        }
    }
    fn paint(&mut self, c: Vec2, flat: bool) {
        if self.editor.project().layers[self.editor.active()].hidden {
            self.status = "Show the selected layer to paint".into();
            return;
        }
        if !self.brush.mode.is_mask() && self.brush.locked.iter().all(|v| *v) {
            self.status = "Unlock a material channel to paint or erase".into();
            return;
        }
        let map = if flat {
            None
        } else {
            Some(&*self.projection.get_or_insert_with(|| {
                Projection::new(self.mesh.as_ref(), self.rotation, self.zoom, &self.hits)
            }))
        };
        let gesture = self.gesture.get_or_insert_with(|| Gesture::new(self.brush));
        if gesture.extend(c, map) {
            self.stroke = Some(gesture.stroke());
            self.refresh()
        }
    }
    fn toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            logo(ui);
            ui.label(
                RichText::new("OxyPaint")
                    .color(Color32::WHITE)
                    .strong()
                    .size(18.),
            );
            ui.separator();
            ui.add(
                egui::TextEdit::singleline(&mut self.path)
                    .desired_width((ui.available_width() - 525.).clamp(205., 390.)),
            );
            let path = self.path.clone();
            let file = Path::new(&path);
            if ui.button("Open").clicked() {
                self.request_open(file);
            }
            if ui
                .button("Save as")
                .on_hover_text("Write a new .oxy project")
                .clicked()
            {
                self.save_project();
            }
            if ui.button("Export PNGs").clicked() {
                let dest = file.with_extension("maps");
                self.status = match export(&dest, &self.pixels) {
                    Ok(()) => format!("Exported to {}", dest.display()),
                    Err(e) => e.to_string(),
                };
            }
            ui.separator();
            if ui
                .add_enabled(self.editor.can_undo(), egui::Button::new("Undo"))
                .clicked()
            {
                self.undo(false)
            }
            if ui
                .add_enabled(self.editor.can_redo(), egui::Button::new("Redo"))
                .clicked()
            {
                self.undo(true)
            }
            if self.dirty() {
                ui.colored_label(Color32::from_rgb(255, 178, 97), "Unsaved");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let model = if self.workspace.model.is_empty() {
                    "Preview sphere"
                } else {
                    &self.workspace.model
                };
                ui.add(egui::Label::new(model).truncate())
                    .on_hover_text(model);
            });
        });
    }
}
fn surface(ui: &mut Ui, s: &mut Surface, title: &str) {
    ui.horizontal(|ui| {
        let mut rgb = [s[0], s[1], s[2]];
        ui.color_edit_button_srgb(&mut rgb);
        s[..3].copy_from_slice(&rgb);
        ui.label(title);
    });
    ui.add(egui::Slider::new(&mut s[3], 0..=255).text("Rough"));
    ui.add(egui::Slider::new(&mut s[4], 0..=255).text("Metal"));
}
fn label(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).strong().color(ACCENT).size(13.));
}
fn graph(ui: &mut Ui, g: &mut Graph) {
    use Kind::*;

    for (i, n) in g.nodes.iter_mut().enumerate() {
        egui::Frame::group(ui.style()).fill(PANEL).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("{:02}", i + 1));
                egui::ComboBox::from_id_salt(i)
                    .selected_text(format!("{:?}", n.kind))
                    .width(138.)
                    .show_ui(ui, |ui| {
                        for &kind in &[Noise, Tiles, Waves, Multiply, Mix, Invert]
                            [..if i == 0 { 3 } else { 6 }]
                        {
                            ui.selectable_value(&mut n.kind, kind, format!("{kind:?}"));
                        }
                    });
            });
            match n.kind {
                Noise | Tiles | Waves => {
                    ui.add(egui::Slider::new(&mut n.scale, 1..=64).text("Scale"));
                }
                _ => {
                    ui.horizontal(|ui| {
                        for (name, input) in [("A", &mut n.a), ("B", &mut n.b)] {
                            if name == "B" && n.kind == Invert {
                                break;
                            }
                            ui.label(name);
                            egui::ComboBox::from_id_salt((i, name))
                                .width(44.)
                                .selected_text(format!("{:02}", *input + 1))
                                .show_ui(ui, |ui| {
                                    for j in 0..i {
                                        ui.selectable_value(input, j, format!("{:02}", j + 1));
                                    }
                                });
                        }
                    });
                }
            }
        });
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(g.nodes.len() < 16, egui::Button::new("+ Node"))
            .clicked()
        {
            g.nodes.push(Node {
                kind: Invert,
                scale: 5,
                a: g.nodes.len() - 1,
                b: 0,
            })
        }
        if ui
            .add_enabled(g.nodes.len() > 1, egui::Button::new("Remove last"))
            .clicked()
        {
            g.nodes.pop();
        }
    });
    ui.separator();
    label(ui, &format!("OUTPUT   /   NODE {:02}", g.nodes.len()));
    surface(ui, &mut g.low, "Low");
    surface(ui, &mut g.high, "High");
}
impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.handle_requests(ctx);
        self.workspace_ui(ctx);
        if !ctx.input(|i| i.pointer.primary_down()) {
            self.finish_gesture();
        }
        self.dialogs(ctx);
    }
}
