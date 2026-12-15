//! Resolve a screen or UV gesture into view-independent per-texel coverage.
use crate::{
    N, Stroke, Surface,
    view::{Hit, Mesh, index},
};
use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Mode {
    #[default]
    Paint,
    Erase,
    Hide,
    Reveal,
}
impl Mode {
    pub fn is_mask(self) -> bool {
        matches!(self, Self::Hide | Self::Reveal)
    }
}
#[derive(Clone, Copy)]
pub struct Brush {
    pub radius: f32,
    pub hardness: f32,
    pub ink: Surface,
    /// Color, roughness and metallic, respectively.
    pub locked: [bool; 3],
    pub mode: Mode,
}
impl Default for Brush {
    fn default() -> Self {
        Self {
            radius: 12.,
            hardness: 0.8,
            ink: [255, 139, 65, 97, 64],
            locked: [false; 3],
            mode: Mode::Paint,
        }
    }
}
impl Brush {
    fn alpha(self, d: f32) -> u8 {
        let width = (self.radius * (1. - self.hardness)).max(0.5);
        let t = ((self.radius - d) / width).clamp(0., 1.);
        (255. * t * t * (3. - 2. * t)).round() as u8
    }
}

// A span starts at a linear texture index. Bytes are encoded only at the file boundary.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Span {
    pub(crate) start: usize,
    #[serde(with = "bytes")]
    pub(crate) alpha: Vec<u8>,
}
mod bytes {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    pub fn serialize<S: Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&STANDARD.encode(v))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        STANDARD
            .decode(String::deserialize(d)?)
            .map_err(D::Error::custom)
    }
}

/// Screen pixels can cover many texels when zoomed out. Keep the nearest
/// visible sample plus texel centers projected back onto the same visible face.
pub struct Projection {
    heads: Vec<u32>,
    links: Vec<(u32, u32)>,
}
impl Projection {
    pub fn new(mesh: Option<&Mesh>, rotation: Quat, zoom: f32, hits: &[Option<Hit>]) -> Self {
        let mut map = Self {
            heads: vec![u32::MAX; N * N],
            links: Vec::with_capacity(N * N),
        };
        for (screen, h) in hits.iter().enumerate() {
            if let Some(hit) = h {
                map.add(screen, index(hit.uv))
            }
        }
        let half = N as f32 / 2.;
        let scale = half * 0.87 * zoom;
        let mut add = |face: usize, texel: usize, p: Vec3| {
            let xy = p.truncate() * Vec2::new(scale, -scale) + half;
            if xy.min_element() < 0. || xy.max_element() >= N as f32 {
                return;
            }
            let screen = xy.y as usize * N + xy.x as usize;
            if let Some(hit) = hits[screen]
                && hit.face == face
            {
                if index(hit.uv) != texel {
                    map.add(screen, texel)
                }
                return;
            }
            // A texel on a shared edge can round to a sample on the other
            // triangle. Check the remaining surrounding pixel centers, still
            // requiring visibility of this exact face.
            if mesh.is_some() {
                let lo = (xy - 0.5).floor().as_ivec2();
                for y in lo.y..=lo.y + 1 {
                    for x in lo.x..=lo.x + 1 {
                        if x < 0 || y < 0 || x >= N as i32 || y >= N as i32 {
                            continue;
                        }
                        let i = y as usize * N + x as usize;
                        if hits[i].is_some_and(|h| h.face == face) {
                            map.add(i, texel);
                            return;
                        }
                    }
                }
            }
        };
        if let Some(mesh) = mesh {
            // Bound extra work on assets with heavily overlapping UVs.
            let mut budget = 32 * N * N;
            for (id, face) in mesh.0.iter().enumerate() {
                let [a, b, c] = face.map(|(_, uv)| uv * N as f32);
                let area = (b - a).perp_dot(c - a);
                if area.abs() < 1e-6 {
                    continue;
                }
                let min = a.min(b).min(c).as_uvec2();
                let max = a.max(b).max(c).ceil().as_uvec2();
                let cost = ((max.x - min.x) * (max.y - min.y)) as usize;
                if cost > budget {
                    break;
                }
                budget -= cost;
                let [p, q, r] = face.map(|(p, _)| rotation * p);
                for y in min.y..max.y {
                    for x in min.x..max.x {
                        let delta = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - a;
                        let v = delta.perp_dot(c - a) / area;
                        let w = (b - a).perp_dot(delta) / area;
                        let u = 1. - v - w;
                        if u.min(v).min(w) >= 0. {
                            add(id, y as usize * N + x as usize, u * p + v * q + w * r)
                        }
                    }
                }
            }
        } else {
            for y in 0..N {
                let (s, c) = ((y as f32 + 0.5) / N as f32 * std::f32::consts::PI).sin_cos();
                for x in 0..N {
                    let (u, v) =
                        (((x as f32 + 0.5) / N as f32 - 0.5) * std::f32::consts::TAU).sin_cos();
                    let p = rotation * Vec3::new(s * u, c, s * v);
                    if p.z > 0. {
                        add(0, y * N + x, p)
                    }
                }
            }
        }
        map
    }
    fn add(&mut self, pixel: usize, texel: usize) {
        self.links.push((texel as u32, self.heads[pixel]));
        self.heads[pixel] = (self.links.len() - 1) as u32;
    }
    fn visit(&self, pixel: usize, mut f: impl FnMut(usize)) {
        let mut link = self.heads[pixel];
        while let Some(&(i, next)) = self.links.get(link as usize) {
            f(i as usize);
            link = next;
        }
    }
}

pub struct Gesture {
    brush: Brush,
    coverage: Vec<u8>,
    last: Option<Vec2>,
}
impl Gesture {
    pub fn new(brush: Brush) -> Self {
        Self {
            brush,
            coverage: vec![0; N * N],
            last: None,
        }
    }
    pub fn interrupt(&mut self) {
        self.last = None
    }
    /// Paint a capsule between pointer samples. Never interpolate in UV space
    /// for a model drag, even when neighboring islands have similar UVs.
    pub fn extend(&mut self, point: Vec2, projection: Option<&Projection>) -> bool {
        let end = point * N as f32;
        let start = self.last.replace(end).unwrap_or(end);
        let r = self.brush.radius;
        let min = start.min(end) - r;
        let max = start.max(end) + r;
        let axis = end - start;
        let denom = axis.length_squared().max(f32::EPSILON);
        let mut changed = false;
        for y in min.y as usize..(max.y.ceil() as usize).min(N) {
            for x in min.x as usize..(max.x.ceil() as usize).min(N) {
                let sample = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let nearest = start + axis * ((sample - start).dot(axis) / denom).clamp(0., 1.);
                let a = self.brush.alpha(nearest.distance(sample));
                if a == 0 {
                    continue;
                }
                let mut set = |i: usize| {
                    if a > self.coverage[i] {
                        self.coverage[i] = a;
                        changed = true;
                    }
                };
                if let Some(map) = projection {
                    map.visit(y * N + x, set)
                } else {
                    set(y * N + x)
                }
            }
        }
        changed
    }
    pub fn stroke(&self) -> Stroke {
        let mut spans = vec![];
        let mut i = 0;
        while i < self.coverage.len() {
            if self.coverage[i] == 0 {
                i += 1;
                continue;
            }
            let start = i;
            while i < self.coverage.len() && self.coverage[i] != 0 {
                i += 1
            }
            spans.push(Span {
                start,
                alpha: self.coverage[start..i].to_vec(),
            });
        }
        Stroke {
            ink: self.brush.ink,
            radius: self.brush.radius,
            erase: matches!(self.brush.mode, Mode::Erase | Mode::Reveal),
            mask: self.brush.mode.is_mask(),
            locked: self.brush.locked,
            spans,
            points: vec![],
        }
    }
}
