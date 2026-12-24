//! The people in the street: which model each person wears, how they move, and the letter passing between hands.
use crate::{
    anim::{Pose, express},
    asset::Model,
    render::{Instance, Renderer},
    street::Walker,
};
use bb_sim::{
    PersonId, World,
    ids::person::{
        AGNES, BERAN, CLERK, EDRIC, ELINOR, FERRYMAN, HERALD, HUGH_VALE, MASON, MAUD, MILLER, OREN, PIERS,
        ROLF, SIR_HUGH, YSABEL,
    },
    world::{Pronoun, Trade},
};
use glam::{Mat4, Quat, Vec3};
use std::{
    collections::{HashMap, HashSet},
    f32::consts::PI,
};

/// Someone to draw, with feet at `at`. `yaw` is 0 toward -Z, as the walker's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub who: PersonId,
    pub at: Vec3,
    pub yaw: f32,
    pub seated: bool,
    pub speaking: bool,
    /// Speaking to give a vote, with a raised hand.
    pub voting: bool,
}

const LETTER: &str = "characters/letter.glb";
/// Every file the cast needs.
pub const FILES: [&str; 15] = [
    "characters/edric.glb",
    "characters/ysabel.glb",
    LETTER,
    "characters/herald.glb",
    "characters/herald_lod1.glb",
    "characters/guard.glb",
    "characters/guard_lod1.glb",
    "characters/townsman_labourer.glb",
    "characters/townsman_labourer_lod1.glb",
    "characters/townsman_merchant.glb",
    "characters/townsman_merchant_lod1.glb",
    "characters/townswoman_matron.glb",
    "characters/townswoman_matron_lod1.glb",
    "characters/townswoman_young.glb",
    "characters/townswoman_young_lod1.glb",
];
/// The people of the story who come later than the opening. Each is fetched when first wanted.
const LATER: [(PersonId, &str); 14] = [
    (MAUD, "characters/maud.glb"),
    (ELINOR, "characters/elinor.glb"),
    (BERAN, "characters/beran.glb"),
    (ROLF, "characters/rolf.glb"),
    (AGNES, "characters/agnes.glb"),
    (OREN, "characters/oren.glb"),
    (SIR_HUGH, "characters/sir_hugh.glb"),
    (HUGH_VALE, "characters/hugh.glb"),
    (HUGH_VALE, "characters/hugh_child.glb"),
    (FERRYMAN, "characters/ferryman.glb"),
    (MASON, "characters/mason.glb"),
    (CLERK, "characters/clerk.glb"),
    (MILLER, "characters/miller.glb"),
    (PIERS, "characters/piers.glb"),
];
const EDRIC_OLD: &str = "characters/edric_old.glb";
/// Someone where they stand, with the years gone by since their body was made: 0 not at all, 1 to white hair.
fn aged(place: Mat4, world: &World, who: PersonId) -> Instance {
    let year = world.now.date().year;
    let mut person = Instance::at(place);
    if let Some(p) = world.people.get(&who) {
        let age = year - p.born;
        let grey = if who == EDRIC && age >= GREY { GREY } else { 36 };
        person.tint.w = ((year - 1462).min(age - grey) as f32 / 22.0).clamp(0.0, 1.0);
    }
    person
}

/// The age from which Edric shows his years, and that at which Hugh is grown.
const GREY: i32 = 45;
const GROWN: i32 = 16;

/// Whether a file is one of the cast's.
pub fn owns(file: &str) -> bool {
    FILES.contains(&file) || file == EDRIC_OLD || LATER.iter().any(|(_, f)| *f == file)
}

/// From this distance a person is drawn with fewer triangles, in metres.
const FAR: f32 = 7.0;
/// The most people drawn at once, nearest first.
const MOST: usize = 26;
/// Batches of people no longer in sight kept for their return.
const SPARE: usize = 40;

/// Guards have no name and no part in the simulation. Their numbers lie beyond everyone's.
pub const WATCH: u16 = 60_000;

/// The models a person can wear, best first: their own, then a townsperson's of like age and trade.
pub fn costume(world: &World, who: PersonId) -> [&'static str; 2] {
    if who.0 >= WATCH {
        return ["guard", "guard"];
    }
    let Some(p) = world.people.get(&who) else {
        return ["townsman_labourer"; 2];
    };
    let age = world.now.date().year - p.born;
    let town = match p.pronoun {
        _ if p.trade == Trade::Guard => "guard",
        Pronoun::She if age < 35 => "townswoman_young",
        Pronoun::She => "townswoman_matron",
        // The better sort wear long gowns; so do some of the town.
        _ if who.0 < 100 || who.0 % 3 == 0 => "townsman_merchant",
        _ => "townsman_labourer",
    };
    let own = match who {
        EDRIC if age >= GREY => "edric_old",
        EDRIC => "edric",
        HUGH_VALE if age < GROWN => "hugh_child",
        HUGH_VALE => "hugh",
        MAUD => "maud",
        ELINOR => "elinor",
        BERAN => "beran",
        ROLF => "rolf",
        AGNES => "agnes",
        OREN => "oren",
        SIR_HUGH => "sir_hugh",
        FERRYMAN => "ferryman",
        MASON => "mason",
        CLERK => "clerk",
        MILLER => "miller",
        PIERS => "piers",
        YSABEL => "ysabel",
        HERALD => "herald",
        _ => town,
    };
    [own, town]
}

/// Seconds into the taking clip when Edric's fingers close on the letter, and when hers let go.
const CLOSED: f32 = 1.7;
const RELEASED: f32 = 2.0;
/// Then he looks at it a while before putting it away.
const PUT_AWAY: f32 = 6.0;

/// The middle of the letter's far edge, from where she pinches it.
const FAR_EDGE: Vec3 = Vec3::new(-0.142, -0.03, 0.0);

#[derive(Default)]
pub struct Cast {
    models: HashMap<String, (Model, usize)>,
    /// Files asked for, and those still to be asked for.
    asked: HashSet<String>,
    pub wanted: Vec<String>,
    /// The batch of each person in each model they have worn, near and far.
    members: HashMap<(PersonId, String), usize>,
    letter: Option<usize>,
    /// When the letter was taken.
    taken: Option<f32>,
    was_offered: bool,
    /// How the letter lay in his fingers when hers let go.
    caught: Option<Mat4>,
    /// Who gave a vote last, and when.
    voted: Option<(PersonId, f32)>,
    /// Where his fingers meet the letter.
    met: Vec3,
    /// Where the letter was drawn last.
    pub last: Mat4,
    /// The player stands where the camera looks through, and is left out of the picture.
    pub unseen: bool,
}

fn standing(at: Vec3, yaw: f32) -> Mat4 {
    Mat4::from_translation(at) * Mat4::from_rotation_y(yaw + PI)
}
fn node(m: &Model, name: &str) -> Option<usize> {
    m.nodes.iter().position(|n| n.name == name)
}
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn between(a: Mat4, b: Mat4, t: f32) -> Mat4 {
    let ((_, ar, at), (_, br, bt)) = (
        a.to_scale_rotation_translation(),
        b.to_scale_rotation_translation(),
    );
    Mat4::from_rotation_translation(ar.slerp(br, t), at.lerp(bt, t))
}
/// Out of sight without changing the number of instances.
fn nowhere() -> Mat4 {
    Mat4::from_translation(Vec3::Y * -500.0)
}

impl Cast {
    pub fn add(&mut self, r: &mut Renderer, file: &str, model: Model) {
        let id = r.add_model(&model);
        if file == LETTER {
            self.letter = Some(r.add_batch(id, vec![Instance::at(nowhere())], false));
        }
        self.models.insert(file.to_string(), (model, id));
    }

    /// Poses and places everyone. `marks` holds the others; the player comes from the walker.
    pub fn draw(&mut self, r: &mut Renderer, world: &World, walker: &Walker, marks: &[Mark], seconds: f32) {
        let offered = world
            .offers
            .iter()
            .any(|(i, to)| *to == world.player && world.holder.get(i) == Some(&YSABEL));
        let holds = world.player == EDRIC && world.holder.values().any(|h| *h == EDRIC);
        if self.was_offered && !offered && holds {
            self.taken = Some(seconds);
            self.caught = None;
        }
        if offered {
            self.taken = None;
        }
        self.was_offered = offered;
        let since = self.taken.map_or(f32::MAX, |t| seconds - t);

        let voting = marks.iter().find(|m| m.voting).map(|m| m.who);
        if self.voted.map(|(who, _)| who) != voting {
            self.voted = voting.map(|who| (who, seconds));
        }
        let raised = self.voted.map_or(0.0, |(_, at)| seconds - at);

        let mut sheet = nowhere();
        let (mut caught, last) = (self.caught, self.last);
        let mut offered_at = None;
        let unseen = self.unseen;
        let mut seen = vec![];
        let mut near: Vec<(f32, &Mark)> = marks.iter().map(|m| (m.at.distance(walker.at), m)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (away, m) in near.into_iter().take(MOST) {
            let Some((batch, model, key)) = self.member(r, world, m.who, away > FAR) else {
                continue;
            };
            seen.push(key);
            // No two of the town are quite the same height.
            let child = world.people.get(&m.who).is_some_and(|p| p.trade == Trade::Child);
            let size = if child {
                0.74
            } else if m.who.0 < 100 {
                1.0
            } else {
                0.96 + 0.011 * (m.who.0 % 8 * 7 % 8) as f32
            };
            let place = standing(m.at, m.yaw) * Mat4::from_scale(Vec3::splat(size));
            // Neighbours never breathe in step.
            let own = seconds + m.who.0 as f32 * 1.37;
            let mut pose = Pose::rest(model);
            let busy = match m.who {
                _ if m.seated && m.speaking => "sit_talk",
                _ if m.seated => "sit_idle",
                _ if m.speaking => "talk",
                HERALD if m.at.y > PLATFORM.y - 0.1 && m.at.distance(PLATFORM) < 0.5 => "herald_proclaim",
                _ if m.who.0 % 2 == 0 => "look_about",
                _ => "idle",
            };
            if let Some(c) = model.clip(busy).or_else(|| model.clip("idle")) {
                pose.blend(c, own, true, 1.0);
            }
            if let (Some(c), true) = (model.clip("sit_raise_hand"), m.seated && m.voting) {
                let on = ramp(0.0, 0.3, raised) * (1.0 - ramp(c.duration - 0.3, c.duration, raised));
                pose.blend(c, raised, false, on);
            }
            let mut worry = 0.0;
            // Only on her feet: at the council's table she holds nothing out.
            if m.who == YSABEL && !m.seated {
                let giving = if offered {
                    1.0
                } else {
                    1.0 - ramp(RELEASED, RELEASED + 0.9, since)
                };
                if let (Some(c), true) = (model.clip("ysabel_offer"), giving > 0.0) {
                    // The arm stays out: only the held middle of the clip plays, back and forth.
                    let (a, b) = (0.34 * c.duration, 0.80 * c.duration);
                    let t = a + (b - a) * (0.5 - 0.5 * (seconds * 0.7).cos());
                    pose.blend(c, t, false, giving);
                }
                worry = 0.6;
                if (offered || since < RELEASED)
                    && let Some(s) = node(model, "socket_hand_r")
                {
                    let held = place * pose.globals(model)[s];
                    offered_at = Some(held);
                    sheet = held;
                }
            }
            r.place(batch, &[aged(place, world, m.who)]);
            r.pose(batch, &pose.palette(model));
            face(r, batch, model, own, worry);
        }

        // He takes the edge opposite her fingers.
        if let Some(at) = offered_at {
            self.met = Mat4::transform_point3(&at, FAR_EDGE);
        }
        let met = self.met;
        if let Some((batch, model, key)) = self.member(r, world, world.player, false) {
            seen.push(key);
            let place = standing(walker.at, walker.yaw);
            let mut pose = Pose::rest(model);
            if let Some(c) = model.clip("idle") {
                pose.blend(c, seconds, true, 1.0);
            }
            stride(&mut pose, model, walker);
            if let (Some(c), true) = (model.clip("edric_take"), since < PUT_AWAY) {
                // Walking off, he lets the reach go and carries the letter in a swinging hand.
                let still = 1.0 - ramp(0.1, 0.9, walker.speed);
                let on = ramp(0.0, 0.25, since) * (1.0 - ramp(PUT_AWAY - 0.8, PUT_AWAY, since)) * still;
                pose.blend(c, since, false, on);
                let target = place.inverse().transform_point3(met);
                // No arm goes back for her once she is behind him or out of reach.
                let away = target.with_y(0.0).length();
                let near = still
                    * ramp(0.0, 0.25, target.z)
                    * (1.0 - ramp(1.1, 1.5, away))
                    * ramp(0.5, CLOSED - 0.1, since)
                    * (1.0 - ramp(RELEASED + 0.1, RELEASED + 1.1, since));
                // Shoulders and eyes go with the hand.
                let aside = target.x.atan2(target.z.max(0.25)).clamp(-0.9, 0.9);
                for (bone, share) in [("spine2", 0.22), ("chest", 0.22), ("neck", 0.15), ("head", 0.25)] {
                    if let Some(n) = node(model, bone) {
                        pose.turn(model, n, Quat::from_rotation_y(aside * share * near));
                    }
                }
                reach(&mut pose, model, target, near);
                if since >= RELEASED
                    && let Some(s) = node(model, "socket_hand_r")
                {
                    let fingers = place * pose.globals(model)[s];
                    let caught = *caught.get_or_insert(fingers.inverse() * last);
                    // Drawing it in, he turns it flat in his grip, still by the edge he took.
                    let settled = Mat4::from_rotation_z(PI) * Mat4::from_translation(-FAR_EDGE);
                    sheet = fingers * between(caught, settled, ramp(RELEASED + 0.4, RELEASED + 1.6, since));
                }
            }
            let shown = if unseen { nowhere() } else { place };
            r.place(batch, &[aged(shown, world, world.player)]);
            r.pose(batch, &pose.palette(model));
            face(r, batch, model, seconds, 0.0);
        }
        let mut spare = self.members.len().saturating_sub(seen.len() + SPARE);
        self.members.retain(|key, batch| {
            if seen.contains(key) {
                return true;
            }
            if spare > 0 {
                spare -= 1;
                r.release(*batch);
                return false;
            }
            r.place(*batch, &[Instance::at(nowhere())]);
            true
        });
        self.caught = caught;
        self.last = sheet;
        if let Some(b) = self.letter {
            r.place(b, &[Instance::at(sheet)]);
        }
    }

    fn member(
        &mut self,
        r: &mut Renderer,
        world: &World,
        who: PersonId,
        far: bool,
    ) -> Option<(usize, &Model, (PersonId, String))> {
        let costume = costume(world, who);
        let own = format!("characters/{}.glb", costume[0]);
        if owns(&own) && !FILES.contains(&own.as_str()) && self.asked.insert(own.clone()) {
            self.wanted.push(own);
        }
        let options = costume.into_iter().flat_map(|name| {
            let (whole, lighter) = (
                format!("characters/{name}.glb"),
                format!("characters/{name}_lod1.glb"),
            );
            if far { [lighter, whole] } else { [whole, lighter] }
        });
        let file = options.into_iter().find(|f| self.models.contains_key(f))?;
        let (model, id) = &self.models[&file];
        let key = (who, file);
        let batch = *self
            .members
            .entry(key.clone())
            .or_insert_with(|| r.add_batch(*id, vec![Instance::at(nowhere())], true));
        Some((batch, model, key))
    }
}

/// Where the herald stands to be heard, on his platform in the square.
pub const PLATFORM: Vec3 = Vec3::new(5.5, 0.6, -13.0);

/// The town guard on duty in a scene.
pub fn watch(scene: &str) -> Vec<Mark> {
    let posts: &[(f32, f32, f32, f32)] = match scene {
        "environment/crownmarket.json" => &[(3.1, -1.2, -11.2, PI + 0.2), (8.1, -1.2, -11.4, PI - 0.3)],
        _ => &[],
    };
    let mark = |(n, p): (usize, &(f32, f32, f32, f32))| Mark {
        who: PersonId(WATCH + n as u16),
        at: Vec3::new(p.0, p.1, p.2),
        yaw: p.3,
        seated: false,
        speaking: false,
        voting: false,
    };
    posts.iter().enumerate().map(mark).collect()
}

/// Blinks and the set of the brow keep a still face alive.
fn face(r: &mut Renderer, batch: usize, model: &Model, seconds: f32, worry: f32) {
    let blink = (1.0 - ((seconds % 4.3) - 0.09).abs() / 0.09).max(0.0);
    for (i, p) in model
        .primitives
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.morphs.is_empty())
    {
        r.express(batch, i, &express(p, &[("blink", blink), ("brow_worry", worry)]));
    }
}

/// Bends the right arm so the pinched fingers come to `target`, in the model's space. The hand keeps its turn.
fn reach(pose: &mut Pose, model: &Model, target: Vec3, weight: f32) {
    let names = ["upperarm_r", "forearm_r", "hand_r", "socket_hand_r"];
    let [Some(upper), Some(fore), Some(hand), Some(socket)] = names.map(|n| node(model, n)) else {
        return;
    };
    let g = pose.globals(model);
    let at = |g: &[Mat4], n: usize| g[n].w_axis.truncate();
    let turn = |g: &[Mat4], n: usize| -> Quat { g[n].to_scale_rotation_translation().1 };
    let kept: Quat = turn(&g, hand);
    let (s, e, w) = (at(&g, upper), at(&g, fore), at(&g, hand));
    let goal = w + (target - at(&g, socket)) * weight;
    let (a, b) = (e.distance(s), w.distance(e));
    let want = goal.distance(s).clamp((a - b).abs() + 0.02, (a + b) * 0.995);
    // Opening of the elbow now and as needed, about the axis it already bends on.
    let angle = |c: f32| ((a * a + b * b - c * c) / (2.0 * a * b)).clamp(-1.0, 1.0).acos();
    let axis = (s - e).cross(w - e).normalize_or(Vec3::X);
    pose.turn(
        model,
        fore,
        Quat::from_axis_angle(axis, angle(want) - angle(w.distance(s))),
    );
    let w = at(&pose.globals(model), hand);
    pose.turn(
        model,
        upper,
        Quat::from_rotation_arc((w - s).normalize(), (goal - s).normalize()),
    );
    let now = turn(&pose.globals(model), hand);
    pose.turn(model, hand, kept * now.inverse());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asset::Node;

    fn arm() -> Model {
        let bone = |name: &str, parent, t: [f32; 3]| Node {
            name: name.into(),
            parent,
            translation: t.into(),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        };
        Model {
            nodes: vec![
                bone("chest", None, [0.0, 1.4, 0.0]),
                bone("upperarm_r", Some(0), [-0.2, 0.0, 0.0]),
                bone("forearm_r", Some(1), [0.0, -0.29, -0.03]),
                bone("hand_r", Some(2), [0.0, -0.25, 0.05]),
                bone("socket_hand_r", Some(3), [0.0, -0.09, 0.03]),
            ],
            ..Model::default()
        }
    }

    #[test]
    fn the_fingers_come_to_the_letter_and_the_arm_keeps_its_length() {
        let m = arm();
        let target = Vec3::new(-0.35, 1.12, 0.38);
        let mut pose = Pose::rest(&m);
        let turned = pose.globals(&m)[3].to_scale_rotation_translation().1;
        reach(&mut pose, &m, target, 1.0);
        let g = pose.globals(&m);
        let at = |n: usize| g[n].w_axis.truncate();
        assert!(at(4).distance(target) < 0.002, "{} is not {target}", at(4));
        assert!((at(1).distance(at(2)) - 0.2915).abs() < 0.001);
        assert!(g[3].to_scale_rotation_translation().1.angle_between(turned) < 0.01);
    }

    #[test]
    fn a_letter_out_of_reach_stretches_the_arm_toward_it_without_breaking() {
        let m = arm();
        let mut pose = Pose::rest(&m);
        reach(&mut pose, &m, Vec3::new(-0.2, 1.4, 3.0), 1.0);
        let g = pose.globals(&m);
        let at = |n: usize| g[n].w_axis.truncate();
        assert!(at(3).is_finite() && at(3).distance(at(1)) < 0.56);
        assert!(at(3).z > 0.4, "the arm points at it");
    }
}

/// The player's steps over the idle pose. Walk and run share one count of steps, so that where they mix, the same
/// foot and the same arm are forward in both.
fn stride(pose: &mut Pose, model: &Model, walker: &Walker) {
    if let Some(c) = model.clip("walk") {
        pose.blend(c, walker.steps * c.duration, true, (walker.speed / 1.2).min(1.0));
    }
    if let Some(c) = model.clip("run") {
        pose.blend(c, walker.steps * c.duration, true, walker.running());
    }
}

#[cfg(test)]
mod steps {
    use super::*;
    use crate::street::{Ground, Place, Walker};
    use glam::Vec2;

    /// At every pace a thumb stick can hold, the hands swing once a stride and never faster than an arm can.
    #[test]
    fn hands_swing_evenly_at_every_pace() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/characters/edric.glb");
        let model = Model::parse(&std::fs::read(file).unwrap()).unwrap();
        let hands = ["hand_l", "hand_r"].map(|n| node(&model, n).unwrap());
        let far = Vec3::new(500.0, 0.0, 500.0);
        let place = Place {
            grounds: vec![Ground { min: -far, max: far }],
            ..Place::default()
        };
        for (push, run) in [
            (0.3, false),
            (1.0, false),
            (0.5, true),
            (0.6, true),
            (0.75, true),
            (1.0, true),
        ] {
            let mut w = Walker::arriving(Vec3::ZERO, 0.0);
            let (mut last, mut swung) = ([Vec3::ZERO; 2], [0.0_f32; 2]);
            let (mut turns, mut way, mut peak, mut began) = (0, 1.0_f32, 0.0, 0.0);
            for i in 0..600 {
                w.update(&place, Vec2::new(0.0, push), run, 1.0 / 60.0);
                let mut pose = Pose::rest(&model);
                pose.blend(model.clip("idle").unwrap(), i as f32 / 60.0, true, 1.0);
                stride(&mut pose, &model, &w);
                let g = pose.globals(&model);
                let at = hands.map(|h| g[h].w_axis.truncate());
                if i == 120 {
                    (began, peak) = (w.steps, at[0].z);
                }
                if i > 120 {
                    for k in 0..2 {
                        swung[k] = swung[k].max((at[k] - last[k]).length() * 60.0);
                    }
                    // A turn counts once the hand has come a centimetre back.
                    let z = at[0].z;
                    if (z - peak) * way > 0.0 {
                        peak = z;
                    } else if (z - peak).abs() > 0.01 {
                        (turns, way, peak) = (turns + 1, -way, z);
                    }
                }
                last = at;
            }
            let strides = w.steps - began;
            println!(
                "push {push} run {run}: speed {:.2}, hands {swung:.2?} m/s, {turns} turns in {strides:.1} strides",
                w.speed
            );
            assert!(swung.iter().all(|v| *v < 4.5), "a hand flies at {swung:?} m/s");
            assert!(
                (turns as f32 - 2.0 * strides).abs() < 3.0,
                "{turns} turns of the hand in {strides} strides"
            );
        }
    }
}
