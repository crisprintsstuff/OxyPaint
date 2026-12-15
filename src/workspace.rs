//! Session-only desktop layout and tool selection.
use super::*;
use egui::{Align, Align2, FontId, Frame, Key, Layout, Sense, Stroke as Line, pos2, vec2};
use glam::Vec3;

pub(super) const ACCENT: Color32 = Color32::from_rgb(255, 174, 84);
pub(super) const PANEL: Color32 = Color32::from_rgb(44, 46, 50);
const DARK: Color32 = Color32::from_rgb(27, 28, 31);
const MUTED: Color32 = Color32::from_rgb(172, 175, 182);
const ACTIVE: Color32 = Color32::from_rgb(75, 60, 44);

pub(super) fn theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = vec2(7., 6.);
    style.spacing.button_padding = vec2(8., 4.);
    style.spacing.interact_size.y = 23.;
    style.spacing.slider_width = 114.;
    let v = &mut style.visuals;
    v.panel_fill = Color32::from_rgb(36, 37, 41);
    v.window_fill = PANEL;
    v.extreme_bg_color = DARK;
    v.selection.bg_fill = ACTIVE;
    v.selection.stroke = Line::new(1_f32, ACCENT);
    v.widgets.noninteractive.bg_stroke = Line::new(1_f32, Color32::from_gray(20));
    v.widgets.noninteractive.fg_stroke.color = Color32::from_gray(208);
    v.widgets.inactive.bg_fill = Color32::from_gray(84);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(54, 56, 61);
    v.widgets.inactive.fg_stroke.color = Color32::from_gray(223);
    v.widgets.hovered.weak_bg_fill = Color32::from_gray(75);
    v.widgets.active.fg_stroke.color = ACCENT;
    ctx.set_style(style)
}
#[derive(Default, PartialEq, Clone, Copy)]
pub(super) enum View {
    #[default]
    Model,
    Uv,
    Split,
}
#[derive(Default)]
pub(super) struct Workspace {
    pub view: View,
    pub model: String,
    graph: bool,
    brushes: bool,
    thumbnails: Vec<egui::TextureHandle>,
}
const TOOLS: [(Mode, &str, Key); 4] = [
    (Mode::Paint, "Paint", Key::B),
    (Mode::Erase, "Erase", Key::E),
    (Mode::Hide, "Hide", Key::H),
    (Mode::Reveal, "Reveal", Key::R),
];
const VIEWS: [(View, &str, Key); 3] = [
    (View::Model, "3D", Key::Num1),
    (View::Uv, "UV", Key::Num2),
    (View::Split, "Split", Key::Num3),
];
const MATERIALS: [(&str, Surface); 11] = [
    ("Copper", [255, 139, 65, 97, 64]),
    ("Porcelain", [230, 223, 209, 74, 0]),
    ("Graphite", [75, 81, 92, 142, 180]),
    ("Brass", [235, 184, 86, 64, 225]),
    ("Jade", [53, 180, 141, 110, 39]),
    ("Ruby", [197, 44, 46, 53, 10]),
    ("Cobalt", [56, 108, 205, 74, 64]),
    ("Steel", [176, 190, 200, 90, 234]),
    ("Clay", [186, 108, 88, 228, 0]),
    ("Violet", [134, 98, 190, 97, 50]),
    ("Rubber", [42, 43, 47, 221, 0]),
];
const BRUSHES: [(&str, f32, f32); 6] = [
    ("Fine", 3., 1.),
    ("Round", 12., 0.8),
    ("Hard", 20., 1.),
    ("Soft", 24., 0.),
    ("Feather", 38., 0.35),
    ("Broad", 52., 0.92),
];

pub(super) fn logo(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(24., 24.), Sense::hover());
    let ring = (0..6)
        .map(|i| {
            rect.center() + egui::Vec2::angled(std::f32::consts::TAU * (i as f32 + 0.5) / 6.) * 10.
        })
        .collect();
    ui.painter()
        .add(egui::Shape::closed_line(ring, Line::new(2.5_f32, ACCENT)));
    ui.painter().circle_filled(rect.center(), 4., ACCENT);
}

fn tool_button(ui: &mut Ui, mode: Mode, name: &str, key: Key, selected: bool) -> bool {
    let (r, response) = ui.allocate_exact_size(vec2(38., 42.), Sense::click());
    let p = ui.painter();
    let tint = if selected {
        ACCENT
    } else {
        Color32::from_gray(207)
    };
    if response.hovered() || selected {
        p.rect_filled(r, 3., if selected { ACTIVE } else { PANEL });
    }
    let center = r.center() - vec2(0., 6.);
    let line = Line::new(1.6_f32, tint);
    let path = |points: &[(f32, f32)]| {
        p.add(egui::Shape::line(
            points.iter().map(|(x, y)| center + vec2(*x, *y)).collect(),
            line,
        ));
    };
    match mode {
        Mode::Paint => {
            path(&[
                (-5., 2.),
                (6., -9.),
                (9., -8.),
                (8., -5.),
                (-2., 5.),
                (-5., 2.),
            ]);
            p.circle_filled(center + vec2(-6., 6.), 3.3, tint);
            path(&[(-10., 9.), (-6., 7.)]);
        }
        Mode::Erase => {
            path(&[
                (-9., 3.),
                (2., -8.),
                (9., -1.),
                (-1., 9.),
                (-3., 9.),
                (-9., 3.),
                (-5., -1.),
                (3., 7.),
            ]);
            path(&[(-3., 9.), (10., 9.)]);
        }
        Mode::Hide | Mode::Reveal => {
            p.circle_stroke(center, 8.5, line);
            path(&[(-4., 0.), (4., 0.)]);
            if mode == Mode::Reveal {
                path(&[(0., -4.), (0., 4.)]);
            }
        }
    }
    p.text(
        r.center() + vec2(0., 12.),
        Align2::CENTER_CENTER,
        name,
        FontId::proportional(10.5),
        tint,
    );
    response
        .on_hover_text(format!("{name}  [{}]", key.name()))
        .clicked()
}

fn thumbnail(ctx: &egui::Context, ink: Surface) -> egui::TextureHandle {
    let mut image = egui::ColorImage::new([96, 96], Color32::TRANSPARENT);
    for (i, pixel) in image.pixels.iter_mut().enumerate() {
        let p = (Vec2::new((i % 96) as f32, (i / 96) as f32) - 47.5) / 46.;
        let z = 1. - p.length_squared();
        if z >= 0. {
            let [r, g, b] = shade_material(Vec3::new(p.x, -p.y, z.sqrt()), ink);
            *pixel = Color32::from_rgb(r, g, b);
        }
    }
    ctx.load_texture("material", image, egui::TextureOptions::LINEAR)
}

impl Studio {
    pub(super) fn choose_view(&mut self, v: View) {
        self.workspace.view = v;
        self.textures = [None, None];
    }
    pub(super) fn choose_mode(&mut self, mode: Mode) {
        self.brush.mode = mode;
        if mode.is_mask() && self.workspace.view != View::Model {
            self.channel = 4
        } else if self.channel == 4 {
            self.channel = 0
        }
        self.textures = [None, None];
    }
    fn frame_model(&mut self) {
        self.rotation = Quat::IDENTITY;
        self.zoom = 1.;
        self.camera()
    }
    pub(super) fn shortcuts(&mut self, ctx: &egui::Context) {
        let pressed = |key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
        for (mode, _, key) in TOOLS {
            if pressed(key) {
                self.choose_mode(mode)
            }
        }
        for (v, _, key) in VIEWS {
            if pressed(key) {
                self.choose_view(v)
            }
        }
        if pressed(Key::F) {
            self.frame_model()
        }
    }
    fn shelf(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            label(ui, "SHELF");
            ui.separator();
            ui.selectable_value(&mut self.workspace.brushes, false, "Materials");
            ui.selectable_value(&mut self.workspace.brushes, true, "Brushes");
        });
        egui::ScrollArea::horizontal()
            .id_salt("shelf")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if self.workspace.thumbnails.is_empty() {
                        self.workspace.thumbnails = MATERIALS
                            .iter()
                            .map(|(_, ink)| thumbnail(ui.ctx(), *ink))
                            .collect()
                    }
                    let brushes = self.workspace.brushes;
                    for i in 0..if brushes {
                        BRUSHES.len()
                    } else {
                        MATERIALS.len()
                    } {
                        let (r, response) = ui.allocate_exact_size(vec2(72., 82.), Sense::click());
                        let p = ui.painter();
                        let (name, selected) = if brushes {
                            let (name, size, hardness) = BRUSHES[i];
                            (
                                name,
                                self.brush.radius == size && self.brush.hardness == hardness,
                            )
                        } else {
                            (MATERIALS[i].0, self.brush.ink == MATERIALS[i].1)
                        };
                        p.rect_filled(r, 3., if response.hovered() { PANEL } else { DARK });
                        let center = r.center() - vec2(0., 9.);
                        if brushes {
                            let (_, size, hardness) = BRUSHES[i];
                            let radius = 6. + size.sqrt() * 2.9;
                            for k in (0..24).rev() {
                                let t = k as f32 / 24.;
                                let value = ((1. - t) / (1. - hardness).max(0.01)).min(1.);
                                p.circle_filled(
                                    center,
                                    radius * t,
                                    Color32::from_gray(
                                        (28. + 200. * value * value * (3. - 2. * value)) as u8,
                                    ),
                                );
                            }
                        } else {
                            p.image(
                                self.workspace.thumbnails[i].id(),
                                egui::Rect::from_center_size(center, vec2(57., 57.)),
                                egui::Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
                                Color32::WHITE,
                            );
                        }
                        if selected {
                            p.rect_stroke(r, 3., (1.5, ACCENT), egui::StrokeKind::Inside);
                        }
                        p.text(
                            r.center() + vec2(0., 29.),
                            Align2::CENTER_CENTER,
                            name,
                            FontId::proportional(12.),
                            if selected {
                                ACCENT
                            } else {
                                Color32::LIGHT_GRAY
                            },
                        );
                        if response.clicked() {
                            if brushes {
                                (_, self.brush.radius, self.brush.hardness) = BRUSHES[i];
                            } else {
                                self.brush.ink = MATERIALS[i].1;
                                self.choose_mode(Mode::Paint);
                            }
                        }
                    }
                })
            });
    }
    fn layer_controls(&mut self, ui: &mut Ui) {
        let count = self.editor.project().layers.len();
        let active = self.editor.active();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(count < 16, egui::Button::new("+ Paint layer"))
                .clicked()
            {
                self.editor.add_layer();
                self.changed()
            }
            for (name, d, enabled) in [("Up", 1, active + 1 < count), ("Down", -1, active > 0)] {
                if ui.add_enabled(enabled, egui::Button::new(name)).clicked() {
                    self.editor.move_layer(d);
                    self.changed()
                }
            }
        });
        for i in (0..self.editor.project().layers.len()).rev() {
            let layer = &self.editor.project().layers[i];
            let visible = !layer.hidden;
            let count = layer.strokes.len();
            let masked = layer.strokes.iter().any(|s| s.mask);
            let ink = layer
                .strokes
                .iter()
                .rev()
                .find(|s| !s.mask && !s.erase)
                .map(|s| s.ink);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::hover());
            let p = ui.painter();
            let (eye, row) = r.split_left_right_at_x(r.left() + 32.);
            let select = ui.interact(row, ui.make_persistent_id(("layer", i)), Sense::click());
            let toggle = ui
                .interact(eye, ui.make_persistent_id(("visible", i)), Sense::click())
                .on_hover_text("Toggle visibility");
            let tint = if visible { Color32::WHITE } else { MUTED };
            let selected = i == self.editor.active();
            p.rect_filled(
                r,
                2.,
                if selected {
                    ACTIVE
                } else if select.hovered() {
                    PANEL
                } else {
                    DARK
                },
            );
            if selected {
                p.vline(r.left() + 1., r.y_range(), (2., ACCENT));
            }
            let c = eye.center();
            let color = if toggle.hovered() { ACCENT } else { tint };
            p.add(egui::Shape::ellipse_stroke(
                c,
                vec2(8., 5.),
                Line::new(1.3_f32, color),
            ));
            if visible {
                p.circle_filled(c, 2.5, color);
            } else {
                p.line_segment([c - vec2(8., -7.), c + vec2(8., -7.)], (1.5, color));
            }
            let top = row.left_top() + vec2(0., 6.);
            for y in 0..6 {
                for x in 0..6 {
                    p.rect_filled(
                        egui::Rect::from_min_size(
                            top + vec2(x as f32, y as f32) * 6.,
                            vec2(6., 6.),
                        ),
                        0.,
                        Color32::from_gray(if (x + y) % 2 == 0 { 71 } else { 93 }),
                    );
                }
            }
            if let Some([r, g, b, _, _]) = ink {
                p.circle_filled(top + vec2(18., 18.), 13., Color32::from_rgb(r, g, b));
            }
            let title = top + vec2(46., 8.);
            p.text(
                title,
                Align2::LEFT_CENTER,
                format!("Paint layer {}", self.editor.label(i)),
                FontId::proportional(14.),
                tint,
            );
            let suffix = if masked { "   ·   Mask" } else { "" };
            p.text(
                title + vec2(0., 19.),
                Align2::LEFT_CENTER,
                format!(
                    "{count} stroke{}{suffix}",
                    if count == 1 { "" } else { "s" }
                ),
                FontId::proportional(12.),
                MUTED,
            );
            if toggle.clicked() {
                self.editor.toggle(i);
                self.changed()
            }
            if select.clicked() {
                self.editor.select(i);
                self.textures = [None, None];
            }
        }
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::click());
        let p = ui.painter();
        p.rect_filled(rect, 2., if response.hovered() { PANEL } else { DARK });
        let top = rect.min + vec2(32., 6.);
        for y in 0..18 {
            for x in 0..18 {
                let [r, g, b, _, _] = self.base[y * N / 18 * N + x * N / 18];
                p.rect_filled(
                    egui::Rect::from_min_size(top + vec2(x as f32, y as f32) * 2., vec2(2., 2.)),
                    0.,
                    Color32::from_rgb(r, g, b),
                );
            }
        }
        p.text(
            top + vec2(46., 8.),
            Align2::LEFT_CENTER,
            "Base material",
            FontId::proportional(14.),
            Color32::WHITE,
        );
        p.text(
            top + vec2(46., 27.),
            Align2::LEFT_CENTER,
            "Edit graph",
            FontId::proportional(12.),
            MUTED,
        );
        if response.clicked() {
            self.workspace.graph = true
        }
    }

    fn properties(&mut self, ui: &mut Ui) {
        let mode = self.brush.mode;
        ui.horizontal(|ui| {
            label(ui, "PROPERTIES");
            ui.separator();
            if let Some((_, name, _)) = TOOLS.iter().find(|t| t.0 == mode) {
                ui.strong(*name);
            }
        });
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 62.), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, 2., DARK);
        let [red, green, blue, _, _] = self.brush.ink;
        let ink = if mode == Mode::Paint {
            Color32::from_rgb(red, green, blue)
        } else {
            Color32::LIGHT_GRAY
        };
        let radius = 2. + self.brush.radius.sqrt() * 2.;
        for k in (1..=16).rev() {
            let t = (k as f32 - 0.5) / 16.;
            let a = ((1. - t) / (1. - self.brush.hardness).max(0.01)).min(1.);
            let color = DARK.lerp_to_gamma(ink, a * a * (3. - 2. * a));
            let points = (0..64)
                .map(|i| {
                    let t = i as f32 / 63.;
                    pos2(
                        r.left() + 26. + (r.width() - 52.) * t,
                        r.center().y + 9. * (t * std::f32::consts::TAU).sin(),
                    )
                })
                .collect();
            p.add(egui::Shape::line(points, Line::new(2. * radius * t, color)));
        }
        ui.add(
            egui::Slider::new(&mut self.brush.radius, 1.0..=64.)
                .text("Radius")
                .suffix(" px"),
        );
        ui.add(egui::Slider::new(&mut self.brush.hardness, 0.0..=1.).text("Hardness"));
        ui.separator();
        if mode.is_mask() {
            ui.strong("Layer mask");
            ui.label("Hide conceals paint. Reveal restores it.");
            ui.weak("Switch to Mask to inspect this layer.");
        } else {
            surface(ui, &mut self.brush.ink, "Base color");
            ui.horizontal(|ui| {
                ui.label("Lock");
                for (lock, name) in self
                    .brush
                    .locked
                    .iter_mut()
                    .zip(["Color", "Rough", "Metal"])
                {
                    ui.checkbox(lock, name)
                        .on_hover_text("Protect this channel from paint and erase");
                }
            });
        }
    }
    fn inspector(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.workspace.graph, false, "Layers");
            ui.selectable_value(&mut self.workspace.graph, true, "Material graph");
        });
        ui.separator();
        let height = (ui.available_height() - 314.).max(90.);
        ui.allocate_ui(vec2(ui.available_width(), height), |ui| {
            ui.set_min_height(height);
            egui::ScrollArea::vertical()
                .id_salt(self.workspace.graph)
                .max_height(height)
                .show(ui, |ui| {
                    if self.workspace.graph {
                        let before = self.graph.clone();
                        graph(ui, &mut self.graph);
                        if before != self.graph {
                            self.base = self.graph.render();
                            self.refresh()
                        }
                    } else {
                        self.layer_controls(ui)
                    }
                });
        });
        ui.separator();
        self.properties(ui);
    }
    fn viewport(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for (v, name, key) in VIEWS {
                if ui
                    .selectable_label(v == self.workspace.view, name)
                    .on_hover_text(key.name())
                    .clicked()
                {
                    self.choose_view(v);
                }
            }
            ui.separator();
            for (i, name) in ["Material", "Color", "Roughness", "Metallic", "Mask"]
                .iter()
                .enumerate()
            {
                if ui.selectable_value(&mut self.channel, i, *name).changed() {
                    self.textures = [None, None];
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .button("Frame")
                    .on_hover_text("Reset camera  [F]")
                    .clicked()
                {
                    self.frame_model()
                }
            });
        });
        let rect = ui.available_rect_before_wrap();
        let split = self.workspace.view == View::Split;
        let size = (if split {
            rect.width() * 0.5 - 10.
        } else {
            rect.width()
        })
        .min(rect.height())
        .max(1.);
        for flat in [false, true] {
            if !split && flat != (self.workspace.view == View::Uv) {
                continue;
            }
            let dx = if split {
                rect.width() * if flat { 0.25 } else { -0.25 }
            } else {
                0.
            };
            let area =
                egui::Rect::from_center_size(rect.center() + vec2(dx, 0.), egui::Vec2::splat(size));
            ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                self.draw_canvas(ui, flat, size);
            });
        }
        let p = ui.painter();
        if split {
            p.vline(rect.center().x, rect.y_range(), (1., DARK));
        }
        if self.workspace.view != View::Uv {
            let center = rect.left_bottom() + vec2(36., -36.);
            for (axis, name, color) in [
                (Vec3::X, "X", Color32::from_rgb(237, 106, 108)),
                (Vec3::Y, "Y", Color32::from_rgb(133, 202, 116)),
                (Vec3::Z, "Z", Color32::from_rgb(103, 168, 245)),
            ] {
                let a = self.rotation * axis;
                let tip = center + vec2(a.x, -a.y) * 24.;
                p.line_segment([center, tip], (1.5, color));
                p.circle_filled(tip, 7., color);
                p.text(
                    tip,
                    Align2::CENTER_CENTER,
                    name,
                    FontId::proportional(10.),
                    DARK,
                );
            }
        }
    }
    pub(super) fn workspace_ui(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("bar")
            .frame(Frame::new().fill(DARK).inner_margin(9))
            .show(ctx, |ui| self.toolbar(ui));
        egui::TopBottomPanel::bottom("status")
            .frame(Frame::new().fill(DARK).inner_margin(5))
            .show(ctx, |ui| {
                if let Some(msg) = &self.warning {
                    ui.colored_label(Color32::LIGHT_RED, msg);
                }
                ui.horizontal(|ui| {
                    ui.colored_label(MUTED, "512 × 512");
                    ui.separator();
                    ui.add_sized(
                        [ui.available_width() - 385., 20.],
                        egui::Label::new(RichText::new(&self.status).color(MUTED)).truncate(),
                    )
                    .on_hover_text(&self.status);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.colored_label(
                            MUTED,
                            "Right drag   Orbit      /      Scroll   Zoom      /      F   Frame",
                        );
                    });
                });
            });
        egui::SidePanel::left("tools")
            .resizable(false)
            .exact_width(50.)
            .frame(Frame::new().fill(DARK).inner_margin(6))
            .show(ctx, |ui| {
                for (mode, name, key) in TOOLS {
                    if mode == Mode::Hide {
                        ui.separator();
                    }
                    if tool_button(ui, mode, name, key, self.brush.mode == mode) {
                        self.choose_mode(mode)
                    }
                }
            });
        egui::SidePanel::right("inspector")
            .resizable(false)
            .exact_width(298.)
            .show(ctx, |ui| self.inspector(ui));
        egui::TopBottomPanel::bottom("shelf")
            .exact_height(134.)
            .show(ctx, |ui| self.shelf(ui));
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(Color32::from_rgb(52, 54, 59))
                    .inner_margin(8),
            )
            .show(ctx, |ui| self.viewport(ui));
    }
}
