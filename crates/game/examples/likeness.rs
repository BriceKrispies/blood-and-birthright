//! Makes the sheet of faces for the interface from the characters themselves: `SEASON=bare likeness ASSETS OUT.png`.
mod offscreen;
use bb_game::{
    anim::Pose,
    asset::Model,
    render::*,
    scene::{Scene, Season},
    ui::portrait::{CELL, FACES, ROW},
};
use glam::{Mat4, Vec3};
use image::{
    RgbaImage,
    codecs::png::{CompressionType, FilterType, PngEncoder},
    imageops,
};

/// Drawn larger and brought down, so that edges are smooth.
const DRAWN: u32 = CELL * 4;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let read = |f: &str| std::fs::read(format!("{}/{f}", args[0]));
    let size = (DRAWN, DRAWN);
    let mut r = offscreen::renderer(size);
    // The arcade wall stands behind every sitter.
    let scene = Scene::parse(&read("environment/crownmarket.json").unwrap(), Season::Autumn).unwrap();
    for (file, instances) in scene.models {
        let id = r.add_model(&Model::parse(&read(&file).unwrap()).unwrap());
        r.add_batch(id, instances, false);
    }
    let rows = (FACES.len() as u32).div_ceil(ROW);
    let mut sheet = RgbaImage::new(ROW * CELL, rows * CELL);
    let feet = Vec3::new(-3.3, 0.0, 0.4);
    let turn = Mat4::from_rotation_y(0.22);
    for (n, name) in FACES.iter().enumerate() {
        let Ok(data) = read(&format!("characters/{name}.glb")) else {
            println!("{name}: no model yet");
            continue;
        };
        let model = Model::parse(&data).unwrap();
        let mut pose = Pose::rest(&model);
        if let Some(c) = model.clip("idle") {
            pose.blend(c, 0.6, true, 1.0);
        }
        let head = model.nodes.iter().position(|n| n.name == "head").expect("a head");
        let place = Mat4::from_translation(feet) * turn;
        let at = (place * pose.globals(&model)[head]).w_axis.truncate();
        let id = r.add_model(&model);
        let batch = r.add_batch(id, vec![Instance::at(place)], true);
        r.pose(batch, &pose.palette(&model));
        let camera = Camera {
            eye: at + Vec3::new(0.0, 0.11, 1.25),
            target: at + Vec3::new(0.0, 0.06, 0.0),
            fov_y: 17.5f32.to_radians(),
        };
        let file = format!("{}.face.png", args[1]);
        offscreen::save(&mut r, size, &camera, 0.0, &file);
        let face = image::open(&file).unwrap().to_rgba8();
        std::fs::remove_file(file).unwrap();
        let face = imageops::resize(&face, CELL, CELL, imageops::FilterType::Lanczos3);
        let n = n as u32;
        imageops::replace(
            &mut sheet,
            &face,
            (n % ROW * CELL) as i64,
            (n / ROW * CELL) as i64,
        );
        r.batches[batch].visible = false;
    }
    // The sheet is part of the opening download: no alpha, and no steps finer than the eye can tell.
    let mut plain = image::DynamicImage::from(sheet).to_rgb8();
    for v in plain.iter_mut() {
        *v &= 0xfc;
    }
    let out = std::fs::File::create(&args[1]).unwrap();
    let packed = PngEncoder::new_with_quality(out, CompressionType::Best, FilterType::Adaptive);
    plain.write_with_encoder(packed).unwrap();
}
