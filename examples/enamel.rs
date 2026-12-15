//! Generate a project and a preview without a display or imported assets.
use glam::Quat;
use oxypaint::{Kind, N, Project, Stroke, view};
use std::{fs::File, path::Path};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut doc = Project::default();
    doc.graph.nodes[0].scale = 29;
    doc.graph.nodes[1].kind = Kind::Waves;
    doc.graph.nodes[1].scale = 7;
    doc.graph.nodes[2].kind = Kind::Mix;
    doc.graph.low = [6, 18, 44, 155, 60];
    doc.graph.high = [29, 175, 162, 65, 115];
    // Paint two narrow copper borders and a wider enamel band in UV space.
    for (offset, radius) in [(-0.046, 1.6), (0., 6.), (0.046, 1.6)] {
        let points = (0..=N)
            .map(|i| {
                let u = i as f32 / N as f32;
                [
                    u,
                    0.5 + offset + 0.063 * (u * std::f32::consts::TAU * 3.).sin(),
                ]
            })
            .collect();
        doc.layers[0].strokes.push(Stroke {
            ink: [255, 166, 76, 64, 150],
            radius,
            erase: false,
            points,
            ..Default::default()
        });
    }
    doc.save(Path::new("enamel.oxy"))?;
    let pixels = doc.compose(&doc.graph.render());
    let image: Vec<u8> = view::project(None, Quat::from_rotation_z(-0.32), 1.)
        .into_iter()
        .flat_map(|hit| hit.map_or([21, 25, 31], |h| view::shade(h, &pixels)))
        .collect();
    let mut png = png::Encoder::new(File::create_new("enamel.png")?, N as u32, N as u32);
    png.set_color(png::ColorType::Rgb);
    let mut writer = png.write_header()?;
    writer.write_image_data(&image)?;
    writer.finish()?;
    Ok(())
}
