//! Pictures of the opening at exact moments, drawn by the game's own cast and set.
//! `stage ASSETS OUT WIDTHxHEIGHT SECONDS[,SECONDS...] [eyeX,Y,Z targetX,Y,Z fov]`: seconds count from taking the letter, and
//! negative ones come before it. Without a camera the player's own is used.
//! `SCENE=council SIT=8` shows the council in the hour of the vote with person 8 speaking (0: nobody).
//! `TALK=8` stands the player before person 8, who speaks, and looks through the talk camera.
//! `PUT=x,y,z,yaw` stands the one who speaks there (yaw in degrees, as the layout's posts), for a place at a time
//! when they are not in it. `ARRIVE=Archive` stands the player where they arrive at that spot, turned to a free look.
mod offscreen;
use bb_game::{
    asset::Model,
    cast::{self, *},
    dressing,
    render::*,
    scene::{Scene, Season},
    staging,
    street::Walker,
    ui::screens::people,
};
use bb_sim::{Action, PersonId, Spot, World, ids::person::EDRIC};
use glam::{Mat4, Vec2, Vec3};
use std::f32::consts::PI;

const SPOTS: [Spot; 19] = [
    Spot::Arcade,
    Spot::Market,
    Spot::Guildhall,
    Spot::CouncilChamber,
    Spot::Cathedral,
    Spot::RiverStairs,
    Spot::Lanes,
    Spot::Mill,
    Spot::Keep,
    Spot::Archive,
    Spot::Tollhouse,
    Spot::FerryLanding,
    Spot::Crossing,
    Spot::Cottages,
    Spot::GrainStores,
    Spot::Farms,
    Spot::Village,
    Spot::TimberYard,
    Spot::Chapel,
];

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
        Ok("spring") => Season::Spring,
        Ok("later") => Season::Later,
        _ => Season::Autumn,
    };
    let scene_file = format!("environment/{place}.json");
    let scene = Scene::parse(&read(&scene_file), season).unwrap();
    let (layout, mut place, mut moving) = (scene.layout, scene.place, scene.moving);
    let open = scene.sky == bb_game::scene::Sky::Open;
    let mut moved = vec![];
    for (file, instances) in scene.models {
        let model = Model::parse(&read(&file)).unwrap();
        place.drawn.add(&model, &instances);
        let id = r.add_model(&model);
        let batch = r.add_batch(id, instances, false);
        if let Some(i) = moving.iter().position(|m| m.file == file) {
            moved.push((i, batch));
        }
    }
    // `SET_OUT=Table,Vale` with SCENE=heron_bridge: pieces of the last scene.
    let set_out = std::env::var("SET_OUT").unwrap_or_default();
    for piece in dressing::PIECES {
        if set_out.split(',').any(|n| n == format!("{piece:?}")) {
            let id = r.add_model(&dressing::model(piece));
            r.add_batch(id, vec![Instance::at(Mat4::IDENTITY)], false);
        }
    }
    let mut birds = open.then(|| bb_game::birds::Birds::new(&mut r, &scene_file));
    let mut flown = vector(&args[3])[0].min(0.0);
    let mut cast = Cast::default();
    for f in FILES {
        cast.add(&mut r, f, Model::parse(&read(f)).unwrap());
    }
    let mut world = World::new(1);
    if !layout.spots.contains_key(&world.player_spot) {
        world.player_spot = *layout.spots.keys().next().expect("a spot");
    }
    // `HOUR=18` lets the day go on to that hour.
    if let Ok(h) = std::env::var("HOUR") {
        let on = (h.parse::<i64>().unwrap() * 60 - world.now.0.rem_euclid(24 * 60)).rem_euclid(24 * 60);
        world.now = world.now.plus_minutes(on);
    }
    let mut walker = Walker::opening();
    let named = |var: &str| -> Option<Spot> {
        let name = std::env::var(var).ok()?;
        let spot = SPOTS.into_iter().find(|s| format!("{s:?}") == name);
        Some(spot.expect("a spot's name"))
    };
    // `FROM=Farms` arrives by the way from there.
    if let Some(spot) = named("ARRIVE") {
        let post = layout.arrival(named("FROM"), spot).expect("an arrival");
        world.player_spot = spot;
        let turned = people::greeting(&world, &layout, post.at);
        walker = Walker::arrived(post.at, turned.unwrap_or(post.yaw));
        walker.settle(&place);
        walker.update(&place, Vec2::ZERO, false, 1.0 / 60.0);
    }
    let speaker = std::env::var("SIT")
        .ok()
        .map(|s| PersonId(s.parse().expect("a person's number")));
    if speaker.is_some() {
        world.now = world.vote_at.plus_minutes(-30);
        walker = Walker::arriving(layout.seats[7].at, layout.seats[7].yaw);
    }
    let talker = std::env::var("TALK")
        .ok()
        .map(|s| PersonId(s.parse().expect("a person's number")));
    let camera = args.get(4).map_or_else(
        || walker.camera(),
        |eye| Camera {
            eye: Vec3::from_slice(&vector(eye)),
            target: Vec3::from_slice(&vector(&args[5])),
            fov_y: args[6].parse::<f32>().unwrap().to_radians(),
        },
    );
    const TAKEN: f32 = 100.0;
    let put = std::env::var("PUT").ok().map(|s| {
        let v = vector(&s);
        (Vec3::new(v[0], v[1], v[2]), v[3].to_radians() + PI)
    });
    let marks = |w: &World| -> Vec<Mark> {
        people::standing(w, &layout)
            .into_iter()
            .filter(|s| put.is_none() || Some(s.who) != talker)
            .map(|s| Mark {
                who: s.who,
                at: s.at,
                yaw: s.yaw,
                seated: s.seated,
                speaking: speaker.or(talker) == Some(s.who),
                voting: false,
            })
            .chain(put.zip(talker).map(|((at, yaw), who)| Mark {
                who,
                at,
                yaw,
                seated: false,
                speaking: true,
                voting: false,
            }))
            .chain(cast::watch(&scene_file))
            .collect()
    };
    let camera = match speaker {
        Some(who) if args.len() < 5 => {
            let house = Mark {
                who: world.player,
                at: walker.at,
                yaw: walker.yaw,
                seated: false,
                speaking: false,
                voting: false,
            };
            let table = layout.seats[..7].iter().map(|p| p.at).sum::<Vec3>() / 7.0;
            let who = Some(who).filter(|w| w.0 > 0);
            staging::shot(&marks(&world), house, who, table, size.0 as f32 / size.1 as f32)
        }
        _ => camera,
    };
    let other = marks(&world).into_iter().find(|m| Some(m.who) == talker);
    let camera = other.map_or(camera, |m| {
        walker = Walker::arriving(
            m.at + Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos()) * 1.7,
            m.yaw + PI,
        );
        staging::talk(m, size.0 as f32 / size.1 as f32, &place).unwrap_or_else(|| {
            eprintln!("no free look at {}: the walker's camera is used", m.who.0);
            walker.camera()
        })
    });
    for m in marks(&world) {
        if let Some(p) = world.people.get(&m.who) {
            let age = world.now.date().year - p.born;
            println!(
                "{} {} {:?} {age} wears {}",
                m.who.0,
                p.name,
                p.trade,
                costume(&world, m.who)[0]
            );
        }
    }
    cast.unseen = other.is_some();
    cast.draw(&mut r, &world, &walker, &marks(&world), 0.0);
    for f in std::mem::take(&mut cast.wanted) {
        cast.add(&mut r, &f, Model::parse(&read(&f)).unwrap());
    }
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
        // In small steps, as things move in the game.
        while flown < t {
            if let Some(b) = &mut birds {
                b.update(&mut r, 1.0 / 30.0, &[walker.at], true);
            }
            for m in &mut moving {
                m.update(&mut place, walker.at, 1.0 / 30.0);
            }
            flown += 1.0 / 30.0;
        }
        for (i, batch) in &moved {
            r.place(*batch, &[moving[*i].instance()]);
        }
        offscreen::save(&mut r, size, &camera, TAKEN + t, &format!("{}-{n}.png", args[1]));
        println!("{} triangles in {} draw calls", r.drawn_triangles, r.draw_calls);
    }
}
