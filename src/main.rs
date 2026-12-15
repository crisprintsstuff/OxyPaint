#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use eframe::egui::{self, Color32, RichText, Ui};
use glam::{Quat, Vec2};
use oxypaint::{view::*, *};
use std::path::Path;

const MINT: Color32 = Color32::from_rgb(100, 228, 193);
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
                .with_inner_size([1180., 780.])
                .with_min_inner_size([940., 660.]),
            ..Default::default()
        },
        Box::new(|cc| {
            let mut style = (*cc.egui_ctx.style()).clone();
            style.spacing.item_spacing = egui::vec2(8., 7.);
            style.spacing.interact_size.y = 24.;
            style.visuals.panel_fill = Color32::from_rgb(26, 30, 37);
            style.visuals.selection.bg_fill = Color32::from_rgb(23, 98, 93);
            style.visuals.override_text_color = Some(Color32::from_rgb(220, 226, 232));
            cc.egui_ctx.set_style(style);
            Ok(Box::new(Studio::new()))
        }),
    )
}
struct Studio {
    doc: Project,
    mesh: Option<Mesh>,
    hits: Vec<Option<Hit>>,
    rotation: Quat,
    zoom: f32,
    base: Vec<Surface>,
    pixels: Vec<Surface>,
    textures: [Option<egui::TextureHandle>; 2],
    ink: Surface,
    radius: f32,
    erase: bool,
    painting: bool,
    last: Option<Vec2>,
    redo: Vec<Stroke>,
    path: String,
    status: String,
    flat: bool,
    channel: usize,
}
impl Studio {
    fn new() -> Self {
        let doc = Project::default();
        let base = doc.graph.render();
        Self {
            doc,
            mesh: None,
            hits: project(None, Quat::IDENTITY, 1.),
            rotation: Quat::IDENTITY,
            zoom: 1.,
            pixels: base.clone(),
            base,
            textures: [None, None],
            ink: [255, 139, 65, 97, 64],
            radius: 12.,
            erase: false,
            painting: false,
            last: None,
            redo: vec![],
            path: "sample.oxy".into(),
            status: "Ready   /   Drop a UV-mapped OBJ or an .oxy project".into(),
            flat: false,
            channel: 0,
        }
    }
    fn refresh(&mut self) {
        self.pixels = self.doc.compose(&self.base);
        self.textures = [None, None];
    }
    fn camera(&mut self) {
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
            "obj" => {
                self.mesh = Some(Mesh::obj(&read_limited(path)?)?);
                self.rotation = Quat::IDENTITY;
                self.zoom = 1.;
                self.camera()
            }
            "oxy" => {
                self.doc = Project::open(path)?;
                self.base = self.doc.graph.render();
                self.redo.clear();
                self.refresh();
                self.path = path.display().to_string()
            }
            _ => return Err("Choose .obj for geometry or .oxy for materials".into()),
        }
        Ok(())
    }
    fn draw_canvas(&mut self, ui: &mut Ui, flat: bool, size: f32) {
        let tex = self.textures[flat as usize].get_or_insert_with(|| {
            let rgb: Vec<_> = self
                .pixels
                .iter()
                .enumerate()
                .flat_map(|(i, p)| {
                    if flat {
                        match self.channel {
                            0 => [p[0], p[1], p[2]],
                            1 => [p[3]; 3],
                            _ => [p[4]; 3],
                        }
                    } else if let Some(hit) = self.hits[i] {
                        shade(hit, &self.pixels)
                    } else {
                        let v = if (i % N).is_multiple_of(32) || (i / N).is_multiple_of(32) {
                            28
                        } else {
                            21
                        };
                        [v, v + 4, v + 10]
                    }
                })
                .collect();
            ui.ctx().load_texture(
                if flat { "uv" } else { "model" },
                egui::ColorImage::from_rgb([N, N], &rgb),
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
            if response.dragged_by(egui::PointerButton::Secondary) || scroll != 0. {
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
            let coord = if flat {
                Some(uv)
            } else {
                self.hits[index(uv)].map(|h| h.uv)
            };
            if let Some(c) = coord {
                ui.painter().circle_stroke(
                    pos,
                    self.radius * size / N as f32,
                    (1., Color32::WHITE),
                );
                if (response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down()))
                    || (response.clicked() && !self.painting)
                {
                    self.paint(c);
                    ui.ctx().request_repaint();
                }
            } else {
                self.last = None
            }
        }
    }
    fn paint(&mut self, c: Vec2) {
        let top = self.doc.layers.last_mut().expect("one paint layer");
        if top.hidden {
            self.status = "Show the top layer to paint".into();
            return;
        }
        if !self.painting {
            self.redo.clear();
            self.painting = true;
            top.strokes.push(Stroke {
                ink: self.ink,
                radius: self.radius,
                erase: self.erase,
                points: vec![],
            });
        }
        let stroke = top.strokes.last_mut().expect("active stroke");
        let prev = self.last.replace(c).unwrap_or(c);
        if prev == c && stroke.points.last() == Some(&c.to_array()) {
            return;
        }
        let dist = prev.distance(c) * N as f32;
        let steps = if dist > 64. {
            1
        } else {
            (dist / (self.radius * 0.45)).ceil().max(1.) as usize
        };
        for j in 1..=steps {
            let point = prev.lerp(c, j as f32 / steps as f32).to_array();
            stroke.points.push(point);
            if !stroke.erase {
                stroke.dab(point, &mut self.pixels, &self.base)
            }
        }
        if stroke.erase {
            self.refresh()
        } else {
            self.textures = [None, None]
        }
    }
    fn toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("OxyPaint").strong().size(21.).color(MINT));
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(215.));
            let path = self.path.clone();
            let file = Path::new(&path);
            if ui.button("Open").clicked() {
                self.status = self.open(file).err().unwrap_or(format!("Opened {path}"))
            }
            if ui
                .button("Save as")
                .on_hover_text("Write a new .oxy project")
                .clicked()
            {
                let dest = file.with_extension("oxy");
                self.status = self
                    .doc
                    .save(&dest)
                    .err()
                    .unwrap_or(format!("Saved {}", dest.display()))
            }
            if ui.button("Export PNGs").clicked() {
                let dest = file.with_extension("maps");
                self.status = match export(&dest, &self.pixels) {
                    Ok(()) => format!("Exported to {}", dest.display()),
                    Err(e) => e.to_string(),
                };
            }
            ui.separator();
            let top = self.doc.layers.last_mut().expect("one layer");
            let mut change = false;
            if ui
                .add_enabled(!top.strokes.is_empty(), egui::Button::new("Undo"))
                .clicked()
                && let Some(s) = top.strokes.pop()
            {
                self.redo.push(s);
                change = true
            }
            if ui
                .add_enabled(!self.redo.is_empty(), egui::Button::new("Redo"))
                .clicked()
                && let Some(s) = self.redo.pop()
            {
                top.strokes.push(s);
                change = true
            }
            if change {
                self.refresh()
            }
        });
    }
}
fn surface(ui: &mut Ui, s: &mut Surface, title: &str) {
    ui.horizontal(|ui| {
        let mut rgb = [s[0], s[1], s[2]];
        ui.color_edit_button_srgb(&mut rgb);
        s[..3].copy_from_slice(&rgb);
        ui.strong(title);
    });
    ui.add(egui::Slider::new(&mut s[3], 0..=255).text("Rough"));
    ui.add(egui::Slider::new(&mut s[4], 0..=255).text("Metal"));
}
fn label(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).strong().color(MINT).size(13.));
}
fn graph(ui: &mut Ui, g: &mut Graph) {
    use Kind::*;
    label(ui, "MATERIAL GRAPH");
    for (i, n) in g.nodes.iter_mut().enumerate() {
        egui::Frame::group(ui.style())
            .fill(Color32::from_rgb(35, 41, 50))
            .show(ui, |ui| {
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
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
        {
            self.status = self
                .open(&path)
                .err()
                .unwrap_or(format!("Opened {}", path.display()))
        }
        egui::TopBottomPanel::top("bar").show(ctx, |ui| self.toolbar(ui));
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.label(&self.status);
        });
        egui::SidePanel::left("graph")
            .exact_width(244.)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let before = self.doc.graph.clone();
                    graph(ui, &mut self.doc.graph);
                    if before != self.doc.graph {
                        self.base = self.doc.graph.render();
                        self.refresh()
                    }
                });
            });
        egui::SidePanel::right("paint")
            .exact_width(246.)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    label(ui, "BRUSH");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.erase, false, "Paint");
                        ui.selectable_value(&mut self.erase, true, "Erase");
                    });
                    ui.add(egui::Slider::new(&mut self.radius, 1.0..=64.).text("Radius"));
                    surface(ui, &mut self.ink, "Material");
                    ui.separator();
                    label(ui, if self.flat { "MODEL" } else { "UV PREVIEW" });
                    self.draw_canvas(ui, !self.flat, ui.available_width().min(222.));
                    ui.separator();
                    ui.horizontal(|ui| {
                        label(ui, "LAYERS");
                        if ui
                            .add_enabled(
                                self.doc.layers.len() < 16,
                                egui::Button::new("+ Paint layer"),
                            )
                            .clicked()
                        {
                            self.doc.layers.push(Layer::default());
                            self.redo.clear()
                        }
                    });
                    let mut changed = false;
                    let len = self.doc.layers.len();
                    for (i, l) in self.doc.layers.iter_mut().enumerate().rev() {
                        let mut visible = !l.hidden;
                        changed |= ui
                            .checkbox(
                                &mut visible,
                                format!(
                                    "Paint {}   ·   {} strokes  {}",
                                    i + 1,
                                    l.strokes.len(),
                                    if i + 1 == len { "  Active" } else { "" }
                                ),
                            )
                            .changed();
                        l.hidden = !visible;
                    }
                    if changed {
                        self.refresh()
                    }
                    ui.label("Material graph");
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.flat, false, "3D");
                ui.selectable_value(&mut self.flat, true, "UV");
                ui.separator();
                for (i, name) in ["Color", "Rough", "Metal"].iter().enumerate() {
                    if ui.selectable_value(&mut self.channel, i, *name).changed() {
                        self.textures[1] = None;
                    }
                }
                if ui.button("Reset view").clicked() {
                    self.rotation = Quat::IDENTITY;
                    self.zoom = 1.;
                    self.camera()
                }
            });
            ui.vertical_centered(|ui| {
                let size = ui.available_width().min(ui.available_height() - 42.);
                ui.add_space(((ui.available_height() - size - 38.) / 2.).max(0.));
                self.draw_canvas(ui, self.flat, size);
                ui.weak("Drag to paint    /    Right drag to orbit    /    Scroll to zoom");
            });
        });
        if !ctx.input(|i| i.pointer.primary_down()) {
            self.painting = false;
            self.last = None;
        }
    }
}
