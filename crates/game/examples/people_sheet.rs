//! Photographs people as the talk camera sees them, for judging faces: `[SEASON=indoors] people_sheet ASSETS OUTDIR NAME...`
//! For each person: `NAME_front`, `NAME_three`, `NAME_side` (heads), `NAME_talk`, `NAME_body`, `NAME_hand_l`, `NAME_hand_r`, and
//! `NAME_game`, the game's own look at a speaker.
//! `VIEWS=front,three` keeps only those. `CLIP=talk@1.0` changes the pose. `YEARS=0.6` ages them. `PLAIN=1` leaves the scenery out.
mod offscreen;
use bb_game::{
    anim::Pose,
    asset::Model,
    cast::Mark,
    render::*,
    scene::{Scene, Season},
    staging,
};
use bb_sim::ids::person::BERAN;
use glam::{Mat4, Vec3};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let var = |n: &str| std::env::var(n).ok();
    let read = |f: &str| std::fs::read(format!("{}/{f}", args[0])).unwrap();
    let indoors = var("SEASON").as_deref() == Some("indoors");
    let (place, feet) = if indoors {
        ("environment/council.json", Vec3::new(0.0, 0.0, 1.35))
    } else {
        ("environment/crownmarket.json", Vec3::new(-3.3, 0.0, 0.4))
    };
    let (clip, at) = var("CLIP").map_or(("idle".to_string(), 0.6), |c| {
        let (n, t) = c.split_once('@').expect("CLIP=name@seconds");
        (n.to_string(), t.parse().unwrap())
    });
    let views: Option<Vec<String>> = var("VIEWS").map(|v| v.split(',').map(String::from).collect());
    let mut r = offscreen::renderer((720, 720));
    if var("PLAIN").is_none() {
        let scene = Scene::parse(&read(place), Season::Autumn).unwrap();
        for (file, instances) in scene.models {
            let id = r.add_model(&Model::parse(&read(&file)).unwrap());
            r.add_batch(id, instances, false);
        }
    }
    let years = var("YEARS").map_or(0.0, |y| y.parse().unwrap());
    for name in &args[2..] {
        let model = Model::parse(&read(&format!("characters/{name}.glb"))).unwrap();
        let node = |n: &str| model.nodes.iter().position(|x| x.name == n).expect("a bone");
        let mut pose = Pose::rest(&model);
        if let Some(c) = model.clip(&clip) {
            pose.blend(c, at, true, 1.0);
        }
        let globals = pose.globals(&model);
        let joint = |n: &str| globals[node(n)].w_axis.truncate();
        let palette = pose.palette(&model);
        let id = r.add_model(&model);
        let batch = r.add_batch(id, vec![Instance::at(Mat4::IDENTITY)], true);
        r.pose(batch, &palette);
        let head = joint("head") + Vec3::Y * 0.045;
        // name, what it looks at, how far the person turns, distance, field of view, size
        let shots = [
            ("front", head, 0.12, 1.5, 13.0, (720, 720)),
            ("three", head, 0.75, 1.5, 13.0, (720, 720)),
            ("other", head, -0.75, 1.5, 13.0, (720, 720)),
            ("side", head, 1.5, 1.5, 13.0, (720, 720)),
            ("talk", head - Vec3::Y * 0.22, 0.45, 2.0, 24.0, (560, 720)),
            ("body", head - Vec3::Y * 0.75, 0.45, 2.9, 36.0, (400, 720)),
            ("hand_l", joint("middle1_l"), -0.6, 1.2, 13.0, (480, 480)),
            ("hand_r", joint("middle1_r"), 0.6, 1.2, 13.0, (480, 480)),
        ];
        for (view, target, turn, distance, fov, size) in shots {
            let fov: f32 = fov;
            if views.as_ref().is_some_and(|v| !v.iter().any(|x| x == view)) {
                continue;
            }
            let stand = Mat4::from_translation(feet) * Mat4::from_rotation_y(turn);
            r.place(
                batch,
                &[Instance {
                    tint: glam::Vec4::new(1.0, 1.0, 1.0, years),
                    ..Instance::at(stand)
                }],
            );
            let target = stand.transform_point3(target);
            let camera = Camera {
                eye: target + Vec3::new(0.0, 0.04, distance),
                target,
                fov_y: fov.to_radians(),
            };
            r.resize(size);
            offscreen::save(
                &mut r,
                size,
                &camera,
                0.0,
                &format!("{}/{name}_{view}.png", args[1]),
            );
        }
        // The look the game itself takes at someone who speaks.
        if views.as_ref().is_none_or(|v| v.iter().any(|x| x == "game")) {
            if let Some(c) = model.clip("talk") {
                pose.blend(c, 1.0, true, 1.0);
            }
            r.pose(batch, &pose.palette(&model));
            r.place(batch, &[Instance::at(Mat4::from_translation(feet))]);
            let mark = Mark {
                who: BERAN,
                at: feet,
                yaw: std::f32::consts::PI,
                seated: false,
                speaking: true,
                voting: false,
            };
            let size = (1280, 720);
            let camera =
                staging::talk(mark, 16.0 / 9.0, &bb_game::street::Place::default()).expect("open ground");
            r.resize(size);
            offscreen::save(
                &mut r,
                size,
                &camera,
                0.0,
                &format!("{}/{name}_game.png", args[1]),
            );
        }
        r.batches[batch].visible = false;
    }
}
