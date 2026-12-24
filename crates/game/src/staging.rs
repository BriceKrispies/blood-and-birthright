//! Where the camera stands when words matter: across the table from whoever has the floor, or at the player's side
//! in a conversation. The words are on the right of the picture, so the speaker is kept on the left.
use crate::{
    cast::Mark,
    render::Camera,
    street::{Place, SIGHT},
};
use bb_sim::{EventKind, PersonId, World, ids::person::HERALD, world::council};
use glam::Vec3;

pub(crate) const FOV: f32 = 38.0;
/// How far from the middle of the picture the speaker sits, as a share of half its width.
const ASIDE: f32 = 0.46;

/// Who has the floor in the council chamber, and whether they are giving their vote. Nobody does while the table waits
/// for the house, or once the council has risen: the whole table is seen then.
pub fn floor(world: &World) -> Option<(PersonId, bool)> {
    let v = council::view(world)?;
    if v.stage == council::Stage::Voting {
        let cast = world.history.iter().rev().find_map(|e| match e.kind {
            EventKind::VoteCast { by, .. } => Some(Some(by)),
            EventKind::SessionOpened { .. } => Some(None),
            _ => None,
        });
        return Some(cast.flatten().map_or((v.speaker, false), |by| (by, true)));
    }
    let asked = v.speaker == HERALD && v.stage != council::Stage::Arrivals;
    (!asked).then_some((v.speaker, false))
}

/// A look at one person from in front of them, or at the whole table when nobody speaks.
pub fn shot(marks: &[Mark], player: Mark, speaker: Option<PersonId>, table: Vec3, aspect: f32) -> Camera {
    let who = speaker.and_then(|s| {
        std::iter::once(&player)
            .chain(marks)
            .find(|m| m.who == s)
            .copied()
    });
    let (eye, face) = match who {
        Some(m) => {
            let front = Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos());
            let side = Vec3::new(front.z, 0.0, -front.x);
            let tall = if m.seated { 1.18 } else { 1.52 };
            let face = m.at + Vec3::Y * tall;
            (face + front * 2.1 + side * 0.75 + Vec3::Y * 0.14, face)
        }
        None => (table + Vec3::new(0.9, 2.3, 7.2), table + Vec3::Y * 0.9),
    };
    aside(eye, face, FOV, aspect, 0.2)
}

/// Someone who has come to speak with the player: before them, a little to the right.
pub fn beside(who: PersonId, player: Vec3, yaw: f32) -> Mark {
    let ahead = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    Mark {
        who,
        at: player + ahead * 1.35 + right * 0.6,
        yaw: yaw + std::f32::consts::PI,
        seated: false,
        speaking: true,
        voting: false,
    }
}

/// Where the lens may sit, from the speaker's face: ahead of them and to one side, as (ahead, aside) in metres. About
/// two metres off and between a third and a half of a turn from the face, so that the face is three-quarters to the
/// lens, and the head, which turns toward the player, is not seen in profile. The nearer places come last, for a
/// shorter look is only taken when the far ones are blocked.
const WAYS: [(f32, f32); 8] = [
    (1.9, 1.1),
    (1.9, -1.1),
    (1.4, 1.4),
    (1.4, -1.4),
    (2.0, 0.9),
    (2.0, -0.9),
    (1.1, 1.0),
    (1.1, -1.0),
];
/// How far beside the line from face to lens nothing may be drawn, in metres.
const MARGIN: f32 = 0.15;

/// A look past the player at the person they talk with. A way to the lens is taken only when the line to it, and a
/// margin round the line, runs free of anything drawn, and the picture has nothing drawn near in its middle. Without
/// such a way there is no talk look, and the walker's own camera serves.
pub fn talk(m: Mark, aspect: f32, place: &Place) -> Option<Camera> {
    let front = Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos());
    let side = Vec3::new(front.z, 0.0, -front.x);
    let face = m.at + Vec3::Y * if m.seated { 1.18 } else { 1.52 };
    // The line from face to lens, and lines a margin round it, must all run clear to the lens.
    let margins = [
        Vec3::ZERO,
        side * MARGIN,
        -side * MARGIN,
        Vec3::Y * MARGIN,
        -Vec3::Y * MARGIN,
    ];
    WAYS.iter().find_map(|&(ahead, beside)| {
        let out = front * ahead + side * beside + Vec3::Y * 0.06;
        let far = out.length();
        let dir = out / far;
        let free = margins
            .iter()
            .all(|o| place.clear(face + *o, dir, far + 0.2) - 0.2 >= far - 0.05);
        let look = aside(face + dir * far, face, FOV, aspect, 0.4);
        (free && place.sight(look.eye, look.target - look.eye, look.fov_y, aspect) >= SIGHT).then_some(look)
    })
}

/// How far the player may walk from where they talked before the one they talked with is no longer kept out of the way.
pub const TALK_REACH: f32 = 6.0;

/// Leaves out the one who has just talked with the player, while they stand in the way ahead of the player: they have
/// said what they had to say and do not stay between the walker and where they go.
pub fn clear_the_way(marks: &mut Vec<Mark>, who: PersonId, player: Vec3, ahead: Vec3) {
    marks.retain(|m| {
        if m.who != who {
            return true;
        }
        let to = m.at.with_y(0.0) - player.with_y(0.0);
        let along = to.dot(ahead);
        let aside = (to - ahead * along).length();
        !(0.0 < along && along < WAY_AHEAD && aside < WAY_WIDTH)
    });
}
/// How far ahead, and how far to either side, the way the player walks is kept clear of the one they talked with.
const WAY_AHEAD: f32 = 3.0;
const WAY_WIDTH: f32 = 1.0;

/// Leaves out whoever stands nearer to the camera than the one who speaks, for they would fill the picture.
pub fn make_room(marks: &mut Vec<Mark>, camera: &Camera) {
    let away = |m: &Mark| (m.at - camera.eye).with_y(0.0).length();
    let near = marks.iter().filter(|m| m.speaking).map(away).fold(0.0, f32::max);
    marks.retain(|m| m.speaking || away(m) > near + 0.3);
}

/// Whether someone at `at` covers the one the camera looks at.
pub fn covers(camera: &Camera, speaker: Vec3, at: Vec3) -> bool {
    let eye = camera.eye.with_y(0.0);
    let line = speaker.with_y(0.0) - eye;
    let to = at.with_y(0.0) - eye;
    let along = to.dot(line.normalize_or(Vec3::NEG_Z));
    let aside = (to - line.normalize_or(Vec3::NEG_Z) * along).length();
    // Close to the lens a shoulder is as wide as the picture.
    along > -0.3 && along < line.length() && aside < 0.8
}

/// Leaves out whoever stands between the walking camera and the player, or close beside the lens.
pub fn clear_the_lens(marks: &mut Vec<Mark>, eye: Vec3, player: Vec3) {
    let eye = eye.with_y(0.0);
    let ahead = player.with_y(0.0) - eye;
    let far = ahead.length();
    let ahead = ahead.normalize_or(Vec3::NEG_Z);
    marks.retain(|m| {
        let to = m.at.with_y(0.0) - eye;
        let along = to.dot(ahead);
        let aside = (to - ahead * along).length();
        along < 0.0 || to.length() > 1.3 && (along > far - 0.3 || aside > 0.7)
    });
}

/// Looks at a face so that it stands left of the middle of the picture and `above` it, as a share of half its height.
pub(crate) fn aside(eye: Vec3, face: Vec3, fov: f32, aspect: f32, above: f32) -> Camera {
    let ahead = face - eye;
    let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    let fov_y = fov.to_radians();
    let half = (fov_y * 0.5).tan();
    let away = ahead.length();
    // Aiming to the right of the face, and a little under it.
    let target = face + right * away * half * aspect * ASIDE - Vec3::Y * away * half * above;
    Camera { eye, target, fov_y }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asset::Model;
    use crate::scene::{Scene, Season};
    use crate::street::{Block, Place, SIGHT, Walker};
    use bb_sim::Spot;
    use glam::Vec2;
    use glam::Vec4Swizzles;
    use glam::camera::rh::{proj::directx as proj, view};

    #[test]
    fn nobody_stands_between_the_camera_and_the_speaker() {
        let mark = |n: u16, x: f32, z: f32, speaking: bool| Mark {
            who: PersonId(n),
            at: Vec3::new(x, 0.0, z),
            yaw: 0.0,
            seated: false,
            speaking,
            voting: false,
        };
        let mut marks = vec![
            mark(7, 0.0, 0.0, true),
            mark(8, -0.6, -1.0, false),
            mark(9, 0.0, 4.0, false),
        ];
        let camera = talk(marks[0], 1.8, &Place::default()).unwrap();
        make_room(&mut marks, &camera);
        assert_eq!(marks.iter().map(|m| m.who.0).collect::<Vec<_>>(), [7, 9]);
    }

    #[test]
    fn a_wall_beside_the_speaker_moves_the_camera_to_the_other_side() {
        let m = Mark {
            who: PersonId(7),
            at: Vec3::ZERO,
            yaw: 0.0,
            seated: false,
            speaking: true,
            voting: false,
        };
        let open = talk(m, 1.8, &Place::default()).unwrap();
        // No room at all on the side the camera likes best: a wall from the speaker's side out to that side.
        let kept = open.eye.x.signum();
        let wall = Block {
            min: Vec3::new(if kept > 0.0 { 0.6 } else { -6.0 }, 0.0, -6.0),
            max: Vec3::new(if kept > 0.0 { 6.0 } else { -0.6 }, 3.0, 6.0),
        };
        let beside = Place {
            blocks: vec![wall],
            ..Place::default()
        };
        let blocked = talk(m, 1.8, &beside).unwrap();
        assert!(
            blocked.eye.x * kept < 0.0 && blocked.eye.z < -1.0,
            "{}",
            blocked.eye
        );
        // Walled round about the speaker, no look reaches the lens clear.
        let ring = |min: Vec3, max: Vec3| Block { min, max };
        let round = Place {
            blocks: vec![
                ring(Vec3::new(1.0, 0.0, -2.0), Vec3::new(1.1, 3.0, 2.0)),
                ring(Vec3::new(-1.1, 0.0, -2.0), Vec3::new(-1.0, 3.0, 2.0)),
                ring(Vec3::new(-2.0, 0.0, 1.0), Vec3::new(2.0, 3.0, 1.1)),
                ring(Vec3::new(-2.0, 0.0, -1.1), Vec3::new(2.0, 3.0, -1.0)),
            ],
            ..Place::default()
        };
        assert!(talk(m, 1.8, &round).is_none());
        // Where the player stands to talk they cover nothing from the usual side, and do from the other.
        let player = Vec3::new(0.6, 0.0, -1.35);
        let hidden = [&open, &blocked].map(|c| covers(c, m.at, player));
        assert_eq!(hidden.iter().filter(|h| **h).count(), 1, "{hidden:?}");
    }

    #[test]
    fn nobody_fills_the_picture_while_the_player_walks() {
        let mark = |n: u16, x: f32, z: f32| Mark {
            who: PersonId(n),
            at: Vec3::new(x, 0.0, z),
            yaw: 0.0,
            seated: false,
            speaking: false,
            voting: false,
        };
        // The player stands at the origin and looks along -Z, the camera behind and above them.
        let mut marks = vec![
            mark(1, 0.3, 1.2),
            mark(2, 1.0, 2.0),
            mark(3, 0.4, -1.6),
            mark(4, -1.4, 0.4),
        ];
        clear_the_lens(&mut marks, Vec3::new(0.4, 1.8, 2.4), Vec3::ZERO);
        assert_eq!(marks.iter().map(|m| m.who.0).collect::<Vec<_>>(), [3, 4]);
    }

    #[test]
    fn the_speaker_is_seen_from_the_front_and_clear_of_the_words() {
        let sat = |yaw: f32| Mark {
            who: PersonId(7),
            at: Vec3::new(1.8, 0.0, -3.8),
            yaw,
            seated: true,
            speaking: true,
            voting: false,
        };
        for (yaw, aspect) in [(0.0, 16.0 / 9.0), (2.2, 844.0 / 390.0), (-1.1, 4.0 / 3.0)] {
            let m = sat(yaw);
            let away = Mark {
                who: PersonId(1),
                at: Vec3::splat(50.0),
                ..m
            };
            let c = shot(&[m], away, Some(m.who), Vec3::ZERO, aspect);
            let front = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
            assert!((c.eye - m.at).dot(front) > 1.5, "from the front");
            let see =
                proj::perspective(c.fov_y, aspect, 0.1, 50.0) * view::look_at_mat4(c.eye, c.target, Vec3::Y);
            let p = see * (m.at + Vec3::Y * 1.18).extend(1.0);
            let p = p.xyz() / p.w;
            assert!((-0.6..-0.3).contains(&p.x) && (0.0..0.5).contains(&p.y), "{p}");
        }
    }

    const FILES: [&str; 6] = [
        "environment/crownmarket.json",
        "environment/council.json",
        "environment/keep.json",
        "environment/heron_bridge.json",
        "environment/goldacre.json",
        "environment/oakwood.json",
    ];
    /// The aspects of the pictures: a widescreen monitor and a phone held sideways.
    const ASPECTS: [f32; 2] = [16.0 / 9.0, 844.0 / 390.0];

    /// A scene file as the game holds it once its models have arrived, with the upward-facing ground apart.
    fn loaded(file: &str) -> (Scene, Vec<[Vec3; 3]>) {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/");
        let mut scene =
            Scene::parse(&std::fs::read(format!("{root}{file}")).unwrap(), Season::Autumn).unwrap();
        let mut ground = Vec::new();
        for (model, instances) in &scene.models {
            let model = Model::parse(&std::fs::read(format!("{root}{model}")).unwrap()).unwrap();
            scene.place.drawn.add(&model, instances);
            for prim in model.primitives.iter().filter(|p| !p.skinned) {
                for inst in instances {
                    for t in prim.indices.chunks_exact(3) {
                        let p = [t[0], t[1], t[2]].map(|i| {
                            inst.transform
                                .transform_point3(Vec3::from(prim.vertices[i as usize].position))
                        });
                        let n = (p[1] - p[0]).cross(p[2] - p[0]);
                        if n.length_squared() > 1e-12 && n.normalize().y > 0.9 {
                            ground.push(p);
                        }
                    }
                }
            }
        }
        (scene, ground)
    }

    /// How near the nearest drawn thing is across the middle of the picture.
    fn nearest_seen(place: &Place, c: &Camera, aspect: f32) -> f32 {
        place.sight(c.eye, c.target - c.eye, c.fov_y, aspect)
    }

    /// Every spot of every place, which the test must not leave out.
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

    /// From the start of a journey, and for each person who can stand at a spot, the look is not blocked by anything
    /// drawn nearer than a metre across the middle of the picture, on a widescreen and on a phone.
    #[test]
    fn every_journey_and_talk_has_a_free_view() {
        let mut seen = Vec::new();
        let mut blocked = Vec::new();
        for file in FILES {
            let (scene, _) = loaded(file);
            for (&spot, posts) in &scene.layout.spots {
                seen.push(spot);
                for aspect in ASPECTS {
                    let mut from = vec![None];
                    from.extend(scene.layout.exits.iter().map(|e| Some(e.to)));
                    for f in from {
                        let Some(post) = scene.layout.arrival(f, spot) else {
                            continue;
                        };
                        let mut w = Walker::arrived(post.at, post.yaw);
                        w.settle(&scene.place);
                        w.update(&scene.place, Vec2::ZERO, false, 1.0 / 60.0);
                        let near = nearest_seen(&scene.place, &w.camera(), aspect);
                        if near < SIGHT {
                            blocked.push(format!(
                                "arriving at {spot:?} from {f:?}, aspect {aspect:.2}: {near:.2} m"
                            ));
                        }
                    }
                    for p in &posts.stand {
                        let m = Mark {
                            who: PersonId(1),
                            at: p.at,
                            yaw: p.yaw,
                            seated: false,
                            speaking: true,
                            voting: false,
                        };
                        if let Some(c) = talk(m, aspect, &scene.place) {
                            let near = nearest_seen(&scene.place, &c, aspect);
                            if near < SIGHT {
                                blocked.push(format!(
                                    "talking at {spot:?} from {:?}, aspect {aspect:.2}: {near:.2} m",
                                    p.at
                                ));
                            }
                        }
                    }
                }
            }
        }
        assert!(
            blocked.is_empty(),
            "views blocked nearer than a metre:\n{}",
            blocked.join("\n")
        );
        seen.sort();
        let mut all = SPOTS.to_vec();
        all.sort();
        assert_eq!(seen, all, "a spot is not covered");
    }

    /// The speaker is turned three-quarters to the lens, and seen from the chest up at 40 to 50 per cent of the height.
    #[test]
    fn the_speaker_is_three_quarters_to_the_lens_and_framed_from_the_chest_up() {
        let mut checked = 0;
        for file in FILES {
            let (scene, _) = loaded(file);
            for posts in scene.layout.spots.values() {
                for aspect in ASPECTS {
                    for p in &posts.stand {
                        let m = Mark {
                            who: PersonId(1),
                            at: p.at,
                            yaw: p.yaw,
                            seated: false,
                            speaking: true,
                            voting: false,
                        };
                        let Some(c) = talk(m, aspect, &scene.place) else {
                            continue;
                        };
                        checked += 1;
                        let front = Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos());
                        let face = m.at + Vec3::Y * 1.52;
                        let turn = (c.eye - face)
                            .with_y(0.0)
                            .normalize()
                            .dot(front)
                            .acos()
                            .to_degrees();
                        assert!(
                            (25.0..=60.0).contains(&turn),
                            "turned {turn:.0} degrees at {:?}",
                            p.at
                        );
                        let view = proj::perspective(c.fov_y, aspect, 0.1, 50.0)
                            * view::look_at_mat4(c.eye, c.target, Vec3::Y);
                        let ndc = |at: Vec3| {
                            let q = view * at.extend(1.0);
                            q.xyz() / q.w
                        };
                        let (crown, chest) = (ndc(face + Vec3::Y * 0.25), ndc(face - Vec3::Y * 0.35));
                        let share = (crown.y - chest.y) / 2.0;
                        assert!(
                            (0.38..=0.52).contains(&share),
                            "{share:.2} of the picture from chest up at {:?}",
                            p.at
                        );
                        let at_face = ndc(face);
                        assert!(
                            (-0.6..-0.3).contains(&at_face.x) && (0.0..0.5).contains(&at_face.y),
                            "face at {at_face} at {:?}",
                            p.at
                        );
                    }
                }
            }
        }
        assert!(checked > 50, "only {checked} talk looks checked");
    }

    /// Each place's ground is what people stand on: the ground under every post is at the post's height.
    #[test]
    fn people_stand_on_the_drawn_ground() {
        for file in FILES {
            let (scene, ground) = loaded(file);
            for (&spot, posts) in &scene.layout.spots {
                for p in posts.stand.iter().chain([&posts.arrive]) {
                    let (x, z) = (p.at.x, p.at.z);
                    let under = ground
                        .iter()
                        .filter_map(|t| {
                            let d = |a: Vec3, b: Vec3| (a.x - b.x) * (z - b.z) - (a.z - b.z) * (x - b.x);
                            let (d1, d2, d3) = (d(t[0], t[1]), d(t[1], t[2]), d(t[2], t[0]));
                            let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
                            let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
                            if neg && pos {
                                return None;
                            }
                            let n = (t[1] - t[0]).cross(t[2] - t[0]);
                            let y = t[0].y - (n.x * (x - t[0].x) + n.z * (z - t[0].z)) / n.y;
                            (y <= p.at.y + 0.5).then_some(y)
                        })
                        .fold(None, |best: Option<f32>, y| Some(best.map_or(y, |b| b.max(y))));
                    let y = under.unwrap_or(f32::NAN);
                    assert!(
                        (y - p.at.y).abs() < 0.05,
                        "{spot:?} post at {:?} stands at {y} on the drawn ground",
                        p.at
                    );
                }
            }
        }
    }

    /// A wall of what is drawn across the line to the lens: the look goes round it, and the line is free.
    #[test]
    fn the_line_to_the_lens_is_free_of_what_is_drawn() {
        let mut place = Place::default();
        let (z, x0, x1) = (-0.7, -3.0, 0.2);
        for t in [
            [(x0, 0.0), (x1, 0.0), (x1, 3.0)],
            [(x0, 0.0), (x1, 3.0), (x0, 3.0)],
        ] {
            place.drawn.insert(t.map(|(x, y)| Vec3::new(x, y, z)));
        }
        let m = Mark {
            who: PersonId(7),
            at: Vec3::ZERO,
            yaw: 0.0,
            seated: false,
            speaking: true,
            voting: false,
        };
        let c = talk(m, 1.8, &place).expect("a look round the wall");
        let face = Vec3::Y * 1.52;
        let far = (c.eye - face).length();
        assert!(
            place.drawn.hit(face, (c.eye - face) / far, far + 0.2) >= far,
            "{}",
            c.eye
        );
        assert!(
            c.eye.z > -0.5 || c.eye.x > 0.0,
            "the first look was through the wall: {}",
            c.eye
        );
    }

    /// Someone who has just talked with the player is kept out of the way ahead, and is not kept out of the way behind.
    #[test]
    fn the_one_talked_with_is_out_of_the_way_only_ahead() {
        let mark = |who: u16, x: f32, z: f32| Mark {
            who: PersonId(who),
            at: Vec3::new(x, 0.0, z),
            yaw: 0.0,
            seated: false,
            speaking: false,
            voting: false,
        };
        let mut marks = vec![mark(7, 0.2, -1.5), mark(7, 0.2, 1.0), mark(8, 0.0, -1.0)];
        clear_the_way(&mut marks, PersonId(7), Vec3::ZERO, Vec3::NEG_Z);
        assert_eq!(
            marks.iter().map(|m| (m.who.0, m.at.z)).collect::<Vec<_>>(),
            [(7, 1.0), (8, -1.0)]
        );
    }
}
