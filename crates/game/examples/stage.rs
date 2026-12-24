//! Pictures of the opening at exact moments, drawn by the game's own cast and set.
//! `stage ASSETS OUT WIDTHxHEIGHT SECONDS[,SECONDS...] [eyeX,Y,Z targetX,Y,Z fov]`: seconds count from taking the letter, and
//! negative ones come before it. Without a camera the player's own is used.
mod offscreen;
use bb_game::{
    asset::Model,
    cast::{self, *},
    render::*,
    scene::{Scene, Season},
    street::Walker,
    ui::screens::people,
};
use bb_sim::{Action, World, ids::person::EDRIC};
use glam::Vec3;

fn vector(s: &str) -> Vec<f32> {
    s.split(',').map(|v| v.parse().expect("a number")).collect()
}

fn main() {
    env_logger::init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let read = |f: &str| std::fs::read(format!("{}/{f}", args[0])).unwrap_or_else(|e| panic!("{f}: {e}"));
    let (w, h) = args[2].split_once('x').expect("WIDTHxHEIGHT");
    let size = (w.parse().unwrap(), h.parse().unwrap());
    let mut r = offscreen::renderer(size);
    // `SCENE=keep` shows another place.
    let place = std::env::var("SCENE").unwrap_or("crownmarket".into());
    let season = match std::env::var("SEASON").as_deref() {
        Ok("winter") => Season::Winter,
        Ok("later") => Season::Later,
        _ => Season::Autumn,
    };
    let scene_file = format!("environment/{place}.json");
    let scene = Scene::parse(&read(&scene_file), season).unwrap();
    let layout = scene.layout;
    for (file, instances) in scene.models {
        let id = r.add_model(&Model::parse(&read(&file)).unwrap());
        r.add_batch(id, instances, false);
    }
    let mut cast = Cast::default();
    for f in FILES {
        cast.add(&mut r, f, Model::parse(&read(f)).unwrap());
    }
    let mut world = World::new(1);
    if !layout.spots.contains_key(&world.player_spot) {
        world.player_spot = *layout.spots.keys().next().expect("a spot");
    }
    let walker = Walker::opening();
    let camera = args.get(4).map_or_else(
        || walker.camera(),
        |eye| Camera {
            eye: Vec3::from_slice(&vector(eye)),
            target: Vec3::from_slice(&vector(&args[5])),
            fov_y: args[6].parse::<f32>().unwrap().to_radians(),
        },
    );
    const TAKEN: f32 = 100.0;
    let marks = |w: &World| -> Vec<Mark> {
        people::standing(w, &layout)
            .into_iter()
            .map(|s| Mark {
                who: s.who,
                at: s.at,
                yaw: s.yaw,
            })
            .chain(cast::watch(&scene_file))
            .collect()
    };
    let mut given = false;
    for (n, t) in vector(&args[3]).into_iter().enumerate() {
        if t >= 0.0 && !given {
            cast.draw(&mut r, &world, &walker, &marks(&world), TAKEN);
            let (item, _) = world.offers.iter().next().expect("the letter is offered");
            let from = world.holder[item];
            let take = Action::TakeOfferedItem { item: *item, from };
            world.apply(EDRIC, take).expect("the letter can be taken");
            cast.draw(&mut r, &world, &walker, &marks(&world), TAKEN);
            given = true;
        }
        cast.draw(&mut r, &world, &walker, &marks(&world), TAKEN + t);
        println!("{t}: letter at {}", cast.last.w_axis.truncate());
        offscreen::save(&mut r, size, &camera, TAKEN + t, &format!("{}-{n}.png", args[1]));
    }
}
