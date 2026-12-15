//! Orthographic visibility buffer shared by picking and shading.
use crate::{N, Surface};
use glam::{Quat, Vec2, Vec3};
use std::io::Cursor;

#[derive(Clone, Copy)]
pub struct Hit {
    pub uv: Vec2,
    normal: Vec3,
    depth: f32,
    pub(crate) face: usize,
}
pub(crate) type Face = [(Vec3, Vec2); 3];
pub struct Mesh(pub(crate) Vec<Face>);

impl Mesh {
    pub fn obj(bytes: &[u8]) -> Result<Self, String> {
        let (models, _) = tobj::load_obj_buf(
            &mut Cursor::new(bytes),
            &tobj::LoadOptions {
                triangulate: true,
                single_index: true,
                ignore_points: true,
                ignore_lines: true,
            },
            |_| Ok(Default::default()),
        )
        .map_err(|e| e.to_string())?;
        let mut faces = Vec::new();

        for model in models {
            let m = model.mesh;
            if m.positions.len() / 3 != m.texcoords.len() / 2 {
                return Err("OBJ requires UVs on every face".into());
            }
            for tri in m.indices.as_chunks::<3>().0 {
                let face = std::array::from_fn(|k| {
                    let i = tri[k] as usize;
                    let p = Vec3::from_slice(&m.positions[3 * i..]);
                    let uv = Vec2::from_slice(&m.texcoords[2 * i..]);
                    (p, Vec2::new(uv.x, 1. - uv.y))
                });
                faces.push(face);
                if faces.len() > 200_000 {
                    return Err("Limit is 200,000 triangles".into());
                }
            }
        }
        Self::from_faces(faces)
    }
    pub(crate) fn from_faces(mut faces: Vec<Face>) -> Result<Self, String> {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for &(p, uv) in faces.iter().flatten() {
            if !p.is_finite() || !uv.cmpge(Vec2::ZERO).all() || !uv.cmple(Vec2::ONE).all() {
                return Err("Expected finite vertices and UVs in 0–1".into());
            }
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let center = (lo + hi) * 0.5;
        let radius = faces
            .iter()
            .flatten()
            .map(|(p, _)| p.distance(center))
            .fold(0., f32::max);
        if radius <= 0. || !radius.is_finite() {
            return Err("No usable geometry".into());
        }
        for (p, _) in faces.iter_mut().flatten() {
            *p = (*p - center) / radius;
        }
        Ok(Self(faces))
    }
}
pub fn project(mesh: Option<&Mesh>, rotation: Quat, zoom: f32) -> Vec<Option<Hit>> {
    let mut hits: Vec<Option<Hit>> = vec![None; N * N];
    let half = N as f32 / 2.;
    let scale = half * 0.87 * zoom;
    let screen = |x: usize, y: usize| Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
    if let Some(mesh) = mesh {
        for (face_id, face) in mesh.0.iter().enumerate() {
            let pts = face.map(|(p, _)| rotation * p);
            let [a, b, c] = pts.map(|p| p.truncate() * Vec2::new(scale, -scale) + half);
            let area = (b - a).perp_dot(c - a);
            if area.abs() < 1e-6 {
                continue;
            }
            let normal = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
            let min = a.min(b).min(c);
            let max = a.max(b).max(c);
            for y in min.y as usize..(max.y.ceil() as usize).min(N) {
                for x in min.x as usize..(max.x.ceil() as usize).min(N) {
                    let d = screen(x, y) - a;
                    let v = d.perp_dot(c - a) / area;
                    let w = (b - a).perp_dot(d) / area;
                    let u = 1. - v - w;
                    if u.min(v).min(w) < 0. {
                        continue;
                    }
                    let depth = pts[0].z * u + pts[1].z * v + pts[2].z * w;
                    let slot = &mut hits[y * N + x];
                    if slot.is_none_or(|h| depth > h.depth) {
                        *slot = Some(Hit {
                            face: face_id,
                            depth,
                            uv: (face[0].1 * u + face[1].1 * v + face[2].1 * w)
                                .clamp(Vec2::ZERO, Vec2::ONE),
                            normal: normal * normal.z.signum(),
                        });
                    }
                }
            }
        }
    } else {
        for (i, h) in hits.iter_mut().enumerate() {
            let p = (screen(i % N, i / N) - half) / scale;
            if p.length_squared() > 1. {
                continue;
            }
            let normal = Vec3::new(p.x, -p.y, (1. - p.length_squared()).sqrt());
            let q = rotation.inverse() * normal;
            *h = Some(Hit {
                face: 0,
                depth: normal.z,
                normal,
                uv: Vec2::new(
                    0.5 + q.x.atan2(q.z) / std::f32::consts::TAU,
                    q.y.clamp(-1., 1.).acos() / std::f32::consts::PI,
                ),
            });
        }
    }
    hits
}
pub fn index(uv: Vec2) -> usize {
    let p = (uv * N as f32)
        .clamp(Vec2::ZERO, Vec2::splat((N - 1) as f32))
        .as_uvec2();
    p.y as usize * N + p.x as usize
}
pub fn shade(h: Hit, pixels: &[Surface]) -> [u8; 3] {
    shade_material(h.normal, pixels[index(h.uv)])
}
pub fn shade_material(n: Vec3, [r, g, b, rough, metal]: Surface) -> [u8; 3] {
    let col = Vec3::new(r as f32, g as f32, b as f32) / 255.;
    let m = metal as f32 / 255.;
    let k = rough as f32 / 255.;

    let light = Vec3::new(-0.55, 0.65, 0.52).normalize();
    let diffuse = 0.23 + 0.77 * n.dot(light).max(0.);
    let spec = n
        .dot((light + Vec3::Z).normalize())
        .max(0.)
        .powf(4. + 160. * (1. - k).powi(3));
    let rim = (1. - n.z).powi(3) * 0.36;
    let c = col * (diffuse * (1. - 0.45 * m) + 0.16 * m)
        + Vec3::ONE.lerp(col, m) * spec * (1. - 0.65 * k)
        + rim;
    (c * 255.).to_array().map(|v| v as u8)
}
