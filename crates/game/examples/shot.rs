//! Renders GLB files offscreen: `shot out.png WIDTHxHEIGHT eyeX,eyeY,eyeZ targetX,Y,Z fov [clip@time[+clip@time]] file.glb[@x,y,z,yaw]...`
//! Two clips are shown half-way between them.
mod offscreen;
use bb_game::{anim::Pose, asset::Model, render::*};
use glam::{Mat4, Vec3};

fn vector(s: &str) -> Vec<f32> {
    s.split(',').map(|v| v.parse().expect("a number")).collect()
}

fn main() {
    env_logger::init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (w, h) = args[1].split_once('x').expect("WIDTHxHEIGHT");
    let size: (u32, u32) = (w.parse().unwrap(), h.parse().unwrap());
    let (eye, target) = (
        Vec3::from_slice(&vector(&args[2])),
        Vec3::from_slice(&vector(&args[3])),
    );
    let fov: f32 = args[4].parse().unwrap();

    let mut r = offscreen::renderer(size);

    let mut clips: Vec<(String, f32)> = Vec::new();
    for a in &args[5..] {
        if !a.contains(".glb") {
            clips = a
                .split('+')
                .map(|c| c.split_once('@').expect("clip@time"))
                .map(|(name, t)| (name.into(), t.parse().unwrap()))
                .collect();
            continue;
        }
        let (path, at) = a.split_once('@').unwrap_or((a, "0,0,0,0"));
        let v = vector(at);
        let m = Model::parse(&std::fs::read(path).unwrap()).unwrap();
        let tris: usize = m.primitives.iter().map(|p| p.indices.len() / 3).sum();
        println!(
            "{path}: {tris} triangles, {} bones, {:?} to {:?}",
            m.joints.len(),
            m.min,
            m.max
        );
        println!(
            "  clips {:?}",
            m.clips.iter().map(|c| (&c.name, c.duration)).collect::<Vec<_>>()
        );
        let id = r.add_model(&m);
        let place = Mat4::from_translation(Vec3::from_slice(&v)) * Mat4::from_rotation_y(v[3].to_radians());
        let b = r.add_batch(id, vec![Instance::at(place)], !m.joints.is_empty());
        let mut pose = Pose::rest(&m);
        for (i, (name, t)) in clips.iter().enumerate() {
            if let Some(c) = m.clip(name) {
                pose.blend(c, *t, true, if i == 0 { 1.0 } else { 0.5 });
            }
        }
        r.pose(b, &pose.palette(&m));
    }
    let camera = Camera {
        eye,
        target,
        fov_y: fov.to_radians(),
    };
    offscreen::save(&mut r, size, &camera, 1.0, &args[0]);
}
