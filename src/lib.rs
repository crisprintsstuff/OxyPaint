#![forbid(unsafe_code)]
//! OxyPaint's headless material and paint engine.
pub mod brush;
pub mod editor;
mod model;
pub mod recovery;
pub mod view;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path};

pub const N: usize = 512;
pub type Surface = [u8; 5];
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub enum Kind {
    Noise,
    Tiles,
    Waves,
    Multiply,
    Mix,
    Invert,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub kind: Kind,
    pub scale: u32,
    pub a: usize,
    pub b: usize,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub low: Surface,
    pub high: Surface,
}
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    #[serde(default, skip_serializing_if = "unlocked")]
    pub locked: [bool; 3],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mask: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spans: Vec<brush::Span>,
    pub ink: Surface,
    pub radius: f32,
    pub erase: bool,
    pub points: Vec<[f32; 2]>,
}
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub strokes: Vec<Stroke>,
    pub hidden: bool,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    version: u8,
    pub graph: Graph,
    pub layers: Vec<Layer>,
}
impl Default for Project {
    fn default() -> Self {
        use Kind::*;
        Self {
            version: 2,
            layers: vec![Layer::default()],
            graph: Graph {
                low: [15, 42, 53, 180, 30],
                high: [73, 206, 179, 64, 180],
                nodes: vec![
                    Node {
                        kind: Noise,
                        scale: 12,
                        a: 0,
                        b: 0,
                    },
                    Node {
                        kind: Tiles,
                        scale: 6,
                        a: 0,
                        b: 0,
                    },
                    Node {
                        kind: Multiply,
                        scale: 1,
                        a: 0,
                        b: 1,
                    },
                ],
            },
        }
    }
}

fn blend(a: Surface, b: Surface, t: f32) -> Surface {
    std::array::from_fn(|i| (a[i] as f32 * (1. - t) + b[i] as f32 * t).round() as u8)
}
fn noise(p: Vec2, period: u32) -> f32 {
    let sample = |i: u32, j: u32| {
        let mut h = ((p.x as u32 + i) % period).wrapping_mul(374761393)
            ^ ((p.y as u32 + j) % period).wrapping_mul(668265263);
        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
        h as f32 / u32::MAX as f32
    };
    let f = p.fract();
    let s = f * f * (3. - 2. * f);
    let row = |j| sample(0, j) * (1. - s.x) + sample(1, j) * s.x;
    row(0) * (1. - s.y) + row(1) * s.y
}
impl Graph {
    pub fn render(&self) -> Vec<Surface> {
        let mut fields = [0.; 16];
        (0..N * N)
            .map(|i| {
                let uv = Vec2::new((i % N) as f32 + 0.5, (i / N) as f32 + 0.5) / N as f32;
                for (k, n) in self.nodes.iter().enumerate() {
                    let p = uv * n.scale as f32;
                    fields[k] = match n.kind {
                        Kind::Noise => noise(p, n.scale),
                        Kind::Tiles => {
                            let d = (p.fract() - 0.5).abs().max_element();
                            ((0.48 - d) * 25.).clamp(0., 1.)
                        }
                        Kind::Waves => {
                            0.5 + 0.5
                                * ((p.x + 0.25 * (p.y * std::f32::consts::TAU).sin())
                                    * std::f32::consts::TAU)
                                    .cos()
                        }
                        Kind::Multiply => fields[n.a] * fields[n.b],
                        Kind::Mix => (fields[n.a] + fields[n.b]) * 0.5,
                        Kind::Invert => 1. - fields[n.a],
                    };
                }
                blend(self.low, self.high, fields[self.nodes.len() - 1])
            })
            .collect()
    }
}
impl Project {
    pub fn open(path: &Path) -> Result<Self, String> {
        let data = read_limited(path)?;
        let mut doc: Self = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
        if !matches!(doc.version, 1 | 2)
            || !(1..=16).contains(&doc.graph.nodes.len())
            || !(1..=16).contains(&doc.layers.len())
        {
            return Err("Unsupported project version or size".into());
        }
        for (i, n) in doc.graph.nodes.iter().enumerate() {
            if !(1..=64).contains(&n.scale)
                || n.a >= i.max(1)
                || n.b >= i.max(1)
                || i == 0 && !matches!(n.kind, Kind::Noise | Kind::Tiles | Kind::Waves)
            {
                return Err("Invalid graph connection or scale".into());
            }
        }
        for s in doc.layers.iter().flat_map(|l| &l.strokes) {
            if (doc.version == 1 && (!s.spans.is_empty() || s.mask || s.locked.contains(&true)))
                || (!s.points.is_empty()
                    && (!s.spans.is_empty() || s.mask || s.locked.contains(&true)))
            {
                return Err("Invalid legacy stroke".into());
            }
            let mut end = 0;
            for span in &s.spans {
                if span.start < end
                    || span.alpha.is_empty()
                    || span
                        .start
                        .checked_add(span.alpha.len())
                        .is_none_or(|n| n > N * N)
                {
                    return Err("Invalid stroke coverage".into());
                }
                end = span.start + span.alpha.len();
            }
            if !(1.0..=64.).contains(&s.radius)
                || s.points.iter().flatten().any(|x| !(0.0..=1.).contains(x))
            {
                return Err("Invalid brush coordinates or size".into());
            }
        }
        doc.version = 2;
        Ok(doc)
    }
    fn encode(&self) -> Result<Vec<u8>, String> {
        let data = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if data.len() > LIMIT {
            return Err("Project exceeds 16 MiB".into());
        }
        Ok(data)
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let data = self.encode()?;
        fs::File::create_new(path)
            .and_then(|mut f| {
                f.write_all(&data)?;
                f.sync_all()
            })
            .map_err(|e| e.to_string())
    }
    pub fn compose(&self, base: &[Surface]) -> Vec<Surface> {
        self.preview(base, None)
    }
    /// Composite a pending gesture at its actual position in the stack.
    pub fn preview(&self, base: &[Surface], pending: Option<(usize, &Stroke)>) -> Vec<Surface> {
        let mut pixels = base.to_vec();
        for (i, l) in self.layers.iter().enumerate().filter(|(_, l)| !l.hidden) {
            let below = pixels.clone();
            let extra = pending.filter(|(layer, _)| *layer == i).map(|(_, s)| s);
            for s in l.strokes.iter().chain(extra).filter(|s| !s.mask) {
                for &point in &s.points {
                    s.dab(point, &mut pixels, &below)
                }
                s.visit(|i, t| {
                    let next = blend(pixels[i], if s.erase { below[i] } else { s.ink }, t);
                    for (channel, lock) in [0, 0, 0, 1, 2].into_iter().enumerate() {
                        if !s.locked[lock] {
                            pixels[i][channel] = next[channel]
                        }
                    }
                });
            }
            if let Some(mask) = l.mask(extra) {
                for ((pixel, base), alpha) in pixels.iter_mut().zip(below).zip(mask) {
                    if alpha != 255 {
                        *pixel = blend(base, *pixel, alpha as f32 / 255.)
                    }
                }
            }
        }
        pixels
    }
}
const LIMIT: usize = 16 * 1024 * 1024;
pub fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(LIMIT as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() > LIMIT {
        return Err("Input exceeds 16 MiB".into());
    }
    Ok(bytes)
}
impl Layer {
    /// A white mask is implicit until the first mask stroke.
    pub fn mask(&self, extra: Option<&Stroke>) -> Option<Vec<u8>> {
        let mut mask = None;
        for stroke in self.strokes.iter().chain(extra).filter(|s| s.mask) {
            let values = mask.get_or_insert_with(|| vec![255u8; N * N]);
            let target = if stroke.erase { 255. } else { 0. };
            stroke
                .visit(|i, t| values[i] = (values[i] as f32 * (1. - t) + target * t).round() as u8);
        }
        mask
    }
}
fn unlocked(locks: &[bool; 3]) -> bool {
    !locks.contains(&true)
}
impl Stroke {
    fn visit(&self, mut f: impl FnMut(usize, f32)) {
        for span in &self.spans {
            for (i, a) in span.alpha.iter().enumerate() {
                f(span.start + i, *a as f32 / 255.)
            }
        }
    }

    pub fn dab(&self, point: [f32; 2], pixels: &mut [Surface], below: &[Surface]) {
        let c = Vec2::from(point) * N as f32;
        let r = self.radius;
        for y in (c.y - r) as usize..((c.y + r).ceil() as usize).min(N) {
            for x in (c.x - r) as usize..((c.x + r).ceil() as usize).min(N) {
                let d = c.distance(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
                if d < r {
                    let i = y * N + x;
                    pixels[i] = blend(
                        pixels[i],
                        if self.erase { below[i] } else { self.ink },
                        if self.erase { 1. } else { (r - d).min(1.) },
                    );
                }
            }
        }
    }
}
pub fn export(folder: &Path, pixels: &[Surface]) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir(folder)?;
    for (name, start, len) in [("basecolor", 0, 3), ("roughness", 3, 1), ("metallic", 4, 1)] {
        let file = fs::File::create_new(folder.join(format!("{name}.png")))?;
        let mut enc = png::Encoder::new(file, N as u32, N as u32);
        enc.set_color(if len == 3 {
            png::ColorType::Rgb
        } else {
            png::ColorType::Grayscale
        });
        let mut writer = enc.write_header()?;
        writer.write_image_data(
            &pixels
                .iter()
                .flat_map(|p| p[start..start + len].iter().copied())
                .collect::<Vec<_>>(),
        )?;
        writer.finish()?;
    }
    Ok(())
}
