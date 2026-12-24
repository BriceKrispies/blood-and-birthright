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
use glam::{Mat4, Quat, Vec2, Vec3};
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
/// Townsfolk beyond the first few, near and far. Each is fetched when somebody who looks so comes into sight.
const TOWN: [&str; 10] = [
    "characters/child_boy.glb",
    "characters/child_boy_lod1.glb",
    "characters/child_girl.glb",
    "characters/child_girl_lod1.glb",
    "characters/townsman_carter.glb",
    "characters/townsman_carter_lod1.glb",
    "characters/townsman_youth.glb",
    "characters/townsman_youth_lod1.glb",
    "characters/townswoman_goodwife.glb",
    "characters/townswoman_goodwife_lod1.glb",
];
const EDRIC_OLD: &str = "characters/edric_old.glb";
/// Someone where they stand, with the years gone by since their body was made: 0 not at all, 1 to white hair.
fn aged(place: Mat4, world: &World, who: PersonId, dye: Option<&Vec3>) -> Instance {
    let year = world.now.date().year;
    let mut person = Instance::at(place);
    let look = Look::of(world, who);
    person.tint = dye.copied().unwrap_or(look.dye).extend(0.0);
    if let Some(p) = world.people.get(&who) {
        let age = year - p.born;
        let grey = if who == EDRIC && age >= GREY { GREY } else { 36 };
        person.tint.w = ((year - 1462).min(age - grey) as f32 / 22.0).clamp(0.0, 0.99);
    }
    // The whole part chooses a colouring of hair and skin.
    person.tint.w += look.colouring;
    person
}

/// Children younger than this are kept indoors.
const ABROAD: i32 = 5;

/// Whether somebody is old enough to stand about by themselves. Infants live in the family's rows and in talk only.
pub fn abroad(world: &World, who: PersonId) -> bool {
    who == world.player
        || world
            .people
            .get(&who)
            .is_none_or(|p| p.trade != Trade::Child || world.now.date().year - p.born >= ABROAD)
}

/// Dyes of the town, by hue and strength: madder, woad, walnut, weld, moss, grey, plum and rust.
const DYES: [Vec3; 8] = [
    Vec3::new(2.70, 0.55, 0.40),
    Vec3::new(0.42, 1.00, 2.40),
    Vec3::new(1.45, 0.92, 0.52),
    Vec3::new(2.30, 1.45, 0.32),
    Vec3::new(0.80, 1.22, 0.45),
    Vec3::new(1.12, 1.06, 1.02),
    Vec3::new(1.45, 0.72, 1.35),
    Vec3::new(2.60, 1.00, 0.36),
];

/// What tells one townsperson from another who wears the same body: size, build, the shape of the head, cloth, hair.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Look {
    /// Across and upward.
    size: Vec2,
    head: Vec3,
    dye: Vec3,
    /// 0 as painted, 1 dark, 2 red, 3 fair.
    colouring: f32,
}

impl Look {
    const PLAIN: Look = Look {
        size: Vec2::ONE,
        head: Vec3::ONE,
        dye: Vec3::ONE,
        colouring: 0.0,
    };

    fn of(world: &World, who: PersonId) -> Look {
        if who.0 < 100 {
            return Look::PLAIN;
        }
        let person = world.people.get(&who);
        let trade = person.map_or(Trade::Guard, |p| p.trade);
        let n = who.0 as usize;
        // Even steps, so that neighbours in the list are as unlike as they can be.
        let step = |by: f32| (n as f32 * by).fract() * 2.0 - 1.0;
        let (tall, wide) = (step(0.618_034), step(0.754_878));
        let child = person.filter(|p| p.trade == Trade::Child);
        let size = if let Some(p) = child {
            // The bodies are 1.30 m, as at eight.
            let age = (world.now.date().year - p.born).clamp(ABROAD, 14) as f32;
            let tall = (1.05 + (age - ABROAD as f32) * 0.062) / 1.30 * (1.0 + 0.02 * tall);
            Vec2::new(tall * (1.0 - 0.012 * (age - 8.0)), tall)
        } else {
            Vec2::new(1.0 + 0.055 * wide, 1.0 + 0.04 * tall)
        };
        Look {
            size,
            head: Vec3::new(1.0 - 0.045 * step(0.569_840), 1.0 + 0.040 * step(0.324_718), 1.0),
            // The guard is in the city's cloth.
            dye: if trade == Trade::Guard {
                Vec3::ONE
            } else {
                DYES[(n * 3 + n / 8 * 5) % 8]
            },
            colouring: ((n as f32 * 0.445_042).fract() * 4.0).floor(),
        }
    }
}

/// Gives whoever would be another's twin in this company a different dye, and lets them keep it.
fn unlike(world: &World, company: impl Iterator<Item = PersonId>, worn: &mut HashMap<PersonId, Vec3>) {
    let mut seen: Vec<(&str, Vec3, f32)> = vec![];
    for who in company {
        let look = Look::of(world, who);
        if look.dye == Vec3::ONE {
            continue;
        }
        let (body, mut dye) = (
            costume(world, who)[0],
            worn.get(&who).copied().unwrap_or(look.dye),
        );
        let first = DYES.iter().position(|d| *d == dye).unwrap_or(0);
        for k in 0..DYES.len() {
            dye = DYES[(first + k) % DYES.len()];
            if !seen.contains(&(body, dye, look.colouring)) {
                break;
            }
        }
        seen.push((body, dye, look.colouring));
        worn.insert(who, dye);
    }
}

/// The age from which Edric shows his years, and that at which Hugh is grown.
const GREY: i32 = 45;
const GROWN: i32 = 16;

/// Whether a file is one of the cast's.
pub fn owns(file: &str) -> bool {
    FILES.contains(&file)
        || TOWN.contains(&file)
        || file == EDRIC_OLD
        || LATER.iter().any(|(_, f)| *f == file)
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
    // Nobody else's body will do for a child, not even until theirs has come.
    if p.trade == Trade::Child && who != HUGH_VALE {
        return [if p.pronoun == Pronoun::She {
            "child_girl"
        } else {
            "child_boy"
        }; 2];
    }
    let some = who.0 % 5;
    let town = match (p.pronoun, p.trade) {
        (_, Trade::Guard) => "guard",
        (Pronoun::She, _) if age < 35 && some < 3 => "townswoman_young",
        (Pronoun::She, _) if age < 45 || some < 2 => "townswoman_goodwife",
        (Pronoun::She, _) => "townswoman_matron",
        // The better sort wear long gowns; so do some of the town.
        (_, Trade::Merchant | Trade::Clerk | Trade::Priest) => "townsman_merchant",
        _ if who.0 < 100 => "townsman_merchant",
        (_, Trade::Carter | Trade::Ferryman) => "townsman_carter",
        _ if age < 26 || age < 36 && some < 2 => "townsman_youth",
        _ if some == 2 => "townsman_merchant",
        _ if some > 2 => "townsman_carter",
        _ => "townsman_labourer",
    };
    // What is there from the start, for as long as the right body is on its way.
    let plain = match town {
        "townsman_carter" | "townsman_youth" => "townsman_labourer",
        "townswoman_goodwife" => "townswoman_matron",
        other => other,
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
    // Nor will a man's for the young heir.
    [own, if own == "hugh_child" { own } else { plain }]
}

/// Seconds into the taking clip when Edric's fingers close on the letter, and when hers let go.
const CLOSED: f32 = 1.7;
const RELEASED: f32 = 2.0;
/// Then he looks at it a while before putting it away.
const PUT_AWAY: f32 = 6.0;

/// How much further into her fingers the letter goes than the model's own edge, so that they close on paper.
const WELL_IN: Vec3 = Vec3::new(0.011, 0.0, 0.0);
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
    /// Where everyone looks, from one picture to the next.
    gazes: HashMap<PersonId, Gaze>,
    /// The cloth each of the town was last seen in.
    dyes: HashMap<PersonId, Vec3>,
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
        let mut gazes = std::mem::take(&mut self.gazes);
        let company = company(world, walker, marks);
        let mut seen = vec![];
        let mut near: Vec<(f32, &Mark)> = marks
            .iter()
            .filter(|m| abroad(world, m.who))
            .map(|m| (m.at.distance(walker.at), m))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(MOST);
        let mut known: Vec<PersonId> = near.iter().map(|(_, m)| m.who).collect();
        known.sort();
        let mut dyes = std::mem::take(&mut self.dyes);
        unlike(world, known.into_iter(), &mut dyes);
        for (away, m) in near {
            let Some((batch, model, key)) = self.member(r, world, m.who, away > FAR) else {
                continue;
            };
            seen.push(key);
            let look = Look::of(world, m.who);
            let place =
                standing(m.at, m.yaw) * Mat4::from_scale(Vec3::new(look.size.x, look.size.y, look.size.x));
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
            if let (true, Some(head)) = (look.head != Vec3::ONE, node(model, "head")) {
                pose.0[head].2 *= look.head;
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
                    let held = place * pose.globals(model)[s] * Mat4::from_translation(WELL_IN);
                    offered_at = Some(held);
                    sheet = held;
                }
            }
            let mut lids = 0.0;
            if away < NOTICES || m.speaking {
                let ahead = place.transform_point3(Vec3::new(0.0, 1.45, 6.0));
                let to = attention(m.who, m.speaking, &company, ahead, own);
                let to = place.inverse().transform_point3(to);
                lids = gazes
                    .entry(m.who)
                    .or_default()
                    .follow(&mut pose, model, to, seconds);
            }
            r.place(batch, &[aged(place, world, m.who, dyes.get(&m.who))]);
            r.pose(batch, &pose.palette(model));
            let mood = Mood {
                worry,
                warmth: world.people.get(&m.who).map_or(0.0, |p| p.opinion as f32 / 60.0),
                speaking: m.speaking,
                still: away > CLOSE && !m.speaking,
            };
            let mind = gazes.entry(m.who).or_default();
            face(r, batch, model, own, lids, mood, &mut mind.face);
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
            let ahead = walker.at + Vec3::Y * 1.45 + walker.ahead() * 6.0;
            let to = if sheet.w_axis.y > -100.0 && since < PUT_AWAY {
                sheet.w_axis.truncate()
            } else {
                attention(world.player, false, &company, ahead, seconds)
            };
            let to = place.inverse().transform_point3(to);
            let lids = gazes
                .entry(world.player)
                .or_default()
                .follow(&mut pose, model, to, seconds);
            let shown = if unseen { nowhere() } else { place };
            r.place(batch, &[aged(shown, world, world.player, None)]);
            r.pose(batch, &pose.palette(model));
            let mind = gazes.entry(world.player).or_default();
            face(r, batch, model, seconds, lids, Mood::default(), &mut mind.face);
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
        self.gazes = gazes;
        self.dyes = dyes;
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
        let own = [if far { "_lod1.glb" } else { ".glb" }, ".glb"]
            .map(|end| format!("characters/{}{end}", costume[0]))
            .into_iter()
            .find(|f| owns(f));
        if let Some(own) = own.filter(|f| !FILES.contains(&f.as_str()))
            && self.asked.insert(own.clone())
        {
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

/// Within this distance of the player, people look at somebody.
const NOTICES: f32 = 16.0;
/// Within this distance, small changes of a face can be seen.
const CLOSE: f32 = 7.0;

/// Someone who can be looked at: their eyes, and whether they have the floor.
struct Other {
    who: PersonId,
    eyes: Vec3,
    speaking: bool,
}

/// The player first, then everyone else in sight.
fn company(world: &World, walker: &Walker, marks: &[Mark]) -> Vec<Other> {
    let other = |m: &Mark| {
        let child = world.people.get(&m.who).is_some_and(|p| p.trade == Trade::Child);
        let tall = if child { 1.17 } else { 1.62 } * Look::of(world, m.who).size.y;
        Other {
            who: m.who,
            eyes: m.at + Vec3::Y * if m.seated { 1.22 } else { tall },
            speaking: m.speaking,
        }
    };
    let player = Other {
        who: world.player,
        eyes: walker.at + Vec3::Y * 1.62,
        speaking: false,
    };
    std::iter::once(player).chain(marks.iter().map(other)).collect()
}

/// An even spread between 0 and 1, the same every time for the same number.
fn chance(n: f32) -> f32 {
    ((n * 12.9898).sin() * 43_758.547).rem_euclid(1.0)
}

/// The spot someone looks at now: one eye, the other or the mouth of whoever holds their attention.
fn attention(who: PersonId, speaking: bool, company: &[Other], ahead: Vec3, own: f32) -> Vec3 {
    let Some(me) = company.iter().find(|o| o.who == who).map(|o| o.eyes) else {
        return ahead;
    };
    let front = (ahead - me).with_y(0.0).normalize_or(Vec3::Z);
    let seed = who.0 as f32 * 0.731;
    let turn = (own / 2.9).floor();
    let fancy = chance(turn + seed);
    let visible = |o: &&Other| {
        let to = (o.eyes - me).with_y(0.0);
        o.who != who && to.length() < 10.0 && to.normalize_or(-front).dot(front) > 0.1
    };
    let player = company.first().filter(visible);
    let floor = company.iter().filter(visible).find(|o| o.speaking);
    let nearest = company
        .iter()
        .skip(1)
        .filter(visible)
        .min_by(|a, b| a.eyes.distance(me).total_cmp(&b.eyes.distance(me)));
    let held = if speaking {
        // A speaker keeps to the player, and now and then takes in someone else.
        if fancy < 0.8 {
            player.or(nearest)
        } else {
            nearest.or(player)
        }
    } else if floor.is_some() {
        if fancy < 0.75 { floor } else { player.or(floor) }
    } else {
        let near = |o: &&Other| o.eyes.distance(me) < 4.5;
        let (player, nearest) = (player.filter(near), nearest.filter(near));
        match fancy {
            f if f < 0.5 => player.or(nearest),
            f if f < 0.75 => nearest.or(player),
            _ => None,
        }
    };
    let Some(other) = held else {
        let side = front.cross(Vec3::Y);
        return ahead + side * (fancy * 40.0).sin() * 2.2 - Vec3::Y * chance(turn - seed) * 0.8;
    };
    let side = (other.eyes - me).cross(Vec3::Y).normalize_or(Vec3::X);
    // Uneven beats: a long look, two short ones.
    let dart = chance((own * 1.15 + 0.45 * (own * 0.83 + seed).sin()).floor() + seed);
    other.eyes
        + match dart {
            d if d < 0.38 => side * 0.032,
            d if d < 0.72 => side * -0.032,
            d if d < 0.90 || !speaking => Vec3::Y * -0.07,
            // Finding a word, a speaker looks away for a moment.
            d => side * (d - 0.95) * 9.0 - Vec3::Y * 0.28,
        }
}

/// Eyes leap to what they look at, and the head follows part of the way.
#[derive(Clone, Copy, Default)]
struct Gaze {
    /// Turn to the side and up, in radians, added to the head.
    head: Vec2,
    /// The spot looked at, in the model's space.
    spot: Option<Vec3>,
    at: f32,
    /// The set of the face last shown, and in which batch.
    face: Option<(usize, [f32; 7])>,
}

/// The farthest an eye turns to the side, up and down.
const EYE_ASIDE: f32 = 0.50;
const EYE_UP: f32 = 0.26;

fn angles(d: Vec3) -> Vec2 {
    Vec2::new(d.x.atan2(d.z), d.y.atan2(d.with_y(0.0).length()))
}
fn turned(a: Vec2) -> Quat {
    Quat::from_rotation_y(a.x) * Quat::from_rotation_x(-a.y)
}

impl Gaze {
    /// Turns head and eyes to `target` in the model's space, both eyes to the same spot. Returns how far the lids go
    /// down with the eyes.
    fn follow(&mut self, pose: &mut Pose, model: &Model, target: Vec3, seconds: f32) -> f32 {
        let [Some(neck), Some(head), Some(l), Some(r)] =
            ["neck", "head", "eye_l", "eye_r"].map(|n| node(model, n))
        else {
            return 0.0;
        };
        // Out of sight for a while, they have long since turned.
        let gap = seconds - self.at;
        let fresh = self.spot.is_none() || !(0.0..0.5).contains(&gap);
        let after = |rate: f32| if fresh { 1.0 } else { 1.0 - (-rate * gap).exp() };
        self.at = seconds;
        let spot = self.spot.unwrap_or(target).lerp(target, after(34.0));
        self.spot = Some(spot);
        let still = Pose::rest(model).globals(model);
        let facing = |g: &[Mat4]| -> Quat {
            let q = |m: Mat4| m.to_scale_rotation_translation().1;
            q(g[head]) * q(still[head]).inverse()
        };
        let g = pose.globals(model);
        let to = angles(spot - (g[l].w_axis + g[r].w_axis).truncate() * 0.5);
        // What lies behind the shoulder is let go.
        let keen = 1.0 - ramp(1.5, 1.9, to.x.abs());
        let want = (to - angles(facing(&g) * Vec3::Z)) * 0.62 * keen;
        let want = want.clamp(Vec2::new(-0.60, -0.22), Vec2::new(0.60, 0.20));
        self.head += (want - self.head) * after(5.0);
        pose.turn(model, neck, turned(self.head * 0.4));
        pose.turn(model, head, turned(self.head * 0.6));
        let g = pose.globals(model);
        let face = facing(&g);
        let mut down = 0.0;
        for eye in [l, r] {
            pose.0[eye].1 = model.nodes[eye].rotation;
            let to = face.inverse() * (spot - g[eye].w_axis.truncate());
            let to = angles(to) * keen;
            let to = to.clamp(Vec2::new(-EYE_ASIDE, -EYE_UP), Vec2::new(EYE_ASIDE, EYE_UP));
            pose.turn(model, eye, face * turned(to) * face.inverse());
            down -= to.y * 0.5;
        }
        if down > 0.0 { down * 1.5 } else { down * 0.6 }
    }
}

/// What a face shows besides its own shape.
#[derive(Clone, Copy, Default)]
struct Mood {
    worry: f32,
    /// How they feel about the player, from -1 to 1 and beyond.
    warmth: f32,
    speaking: bool,
    /// Too far off for small changes to be seen.
    still: bool,
}

/// How far the lids are shut: a blink every few seconds, sometimes two, and now and then a long look without one.
fn blink(own: f32) -> f32 {
    const BEAT: f32 = 3.3;
    let (n, t) = ((own / BEAT).floor(), own.rem_euclid(BEAT));
    // Shut in a twelfth of a second, open in twice that.
    let shut = |from: f32| {
        let t = t - from;
        if t < 0.0 {
            0.0
        } else {
            (t / 0.08).min(1.0 - (t - 0.08) / 0.17).max(0.0)
        }
    };
    let first = 0.1 + chance(n) * 2.4;
    match chance(n + 0.5) {
        c if c < 0.15 => 0.0,
        c if c > 0.78 => shut(first).max(shut(first + 0.34) * 0.85),
        _ => shut(first),
    }
}

/// Lids, brows and mouth. Nobody holds a face still, least of all while speaking.
fn face(
    r: &mut Renderer,
    batch: usize,
    model: &Model,
    own: f32,
    lids: f32,
    mood: Mood,
    last: &mut Option<(usize, [f32; 7])>,
) {
    let drift = if mood.still {
        0.0
    } else {
        (own * 0.61).sin() * (own * 0.23 + 1.0).sin()
    };
    let speech = if mood.speaking { 1.0 } else { 0.0 };
    // The brows go up on the words that matter.
    let stress = ((own * 2.3).sin() * (own * 0.9 + 0.6).sin() - 0.25).max(0.0) * speech;
    let smile = mood.warmth.clamp(0.0, 1.0) * (1.0 - mood.worry) * (0.30 + 0.08 * drift);
    let stern = (-mood.warmth).clamp(0.0, 1.0);
    let shapes = [
        // A smile lifts the lower lids too.
        ("blink", (blink(own) + lids + smile * 0.22).clamp(-0.12, 1.0)),
        ("brow_worry", mood.worry * (0.80 + 0.20 * drift) + stress * 0.35),
        ("brow_down", stern * 0.55 - stress * 0.9 - 0.12 * drift.max(0.0)),
        ("smile", smile),
        ("frown", stern * 0.30 + mood.worry * 0.08),
        (
            "mouth_oh",
            ((own * 7.9).sin() * (own * 3.1 + 1.0).sin()).max(0.0) * 0.38 * speech,
        ),
        ("lips_part", (own * 11.3).sin().max(0.0) * 0.28 * speech),
    ];
    // Moving a face costs a phone more than leaving it.
    let now = shapes.map(|(_, w): (&str, f32)| w);
    let step = if mood.still { 0.12 } else { 0.012 };
    if let Some((b, was)) = last
        && *b == batch
        && now.iter().zip(was).all(|(a, b)| (a - *b).abs() < step)
    {
        return;
    }
    *last = Some((batch, now));
    let moved = model.primitives.iter().enumerate();
    for (i, p) in moved.filter(|(_, p)| !p.morphs.is_empty()) {
        r.express(batch, i, &express(p, &shapes));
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

    /// A neck, a head and two eyes, as every person has them.
    fn head() -> Model {
        let mut m = arm();
        for (name, parent, t) in [
            ("neck", 0, [0.0, 0.1, 0.0]),
            ("head", 0, [0.0, 0.1, 0.0]),
            ("eye_l", 0, [0.03, 0.08, 0.08]),
            ("eye_r", 0, [-0.03, 0.08, 0.08]),
        ] {
            let n = m.nodes.len();
            m.nodes.push(Node {
                name: name.into(),
                parent: Some(match name {
                    "neck" => parent,
                    "head" => n - 1,
                    "eye_l" => n - 1,
                    _ => n - 2,
                }),
                translation: t.into(),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            });
        }
        m
    }

    #[test]
    fn no_child_wears_a_grown_body_and_infants_stay_indoors() {
        let mut w = World::new(7);
        let year = w.now.date().year;
        let ids: Vec<PersonId> = w
            .people
            .keys()
            .copied()
            .filter(|p| w.people[p].trade == Trade::Child)
            .collect();
        assert!(ids.len() > 5);
        for id in ids {
            assert!(costume(&w, id).iter().all(|c| c.contains("child")), "{id:?}");
            for age in 0..14 {
                w.people.get_mut(&id).unwrap().born = year - age;
                assert_eq!(abroad(&w, id), age >= ABROAD);
            }
        }
    }

    #[test]
    fn no_two_in_one_place_are_twins() {
        let mut worn = HashMap::new();
        for seed in [3, 7, 11, 1462] {
            let mut w = World::new(seed);
            for _ in 0..8 {
                w.now = w.now.plus_minutes(180);
                let spots: HashSet<_> = w.people.keys().map(|p| w.locate(*p)).collect();
                for spot in spots {
                    let crowd = crate::ui::screens::people::at_spot(&w, spot);
                    unlike(&w, crowd.iter().copied(), &mut worn);
                    let mut seen = vec![];
                    for who in crowd.into_iter().filter(|p| worn.contains_key(p)) {
                        let one = (costume(&w, who)[0], worn[&who], Look::of(&w, who).colouring);
                        assert!(
                            one.0 == "guard" || !seen.contains(&one),
                            "{who:?} has a twin at {spot:?}"
                        );
                        seen.push(one);
                    }
                }
            }
        }
    }

    #[test]
    fn both_eyes_meet_on_what_is_looked_at() {
        let m = head();
        for spot in [[0.4, 1.7, 1.2], [-0.5, 1.5, 2.0], [0.0, 1.68, 0.7]] {
            let (spot, mut pose) = (Vec3::from(spot), Pose::rest(&m));
            Gaze::default().follow(&mut pose, &m, spot, 1.0);
            let g = pose.globals(&m);
            for eye in ["eye_l", "eye_r"] {
                let eye = g[node(&m, eye).unwrap()];
                let (at, along) = (eye.w_axis.truncate(), eye.transform_vector3(Vec3::Z));
                let off = (spot - at).angle_between(along);
                assert!(off < 0.02, "an eye misses {spot} by {off}");
            }
        }
    }

    #[test]
    fn nobody_looks_through_the_back_of_the_head() {
        let (m, mut pose) = (head(), Pose::rest(&head()));
        Gaze::default().follow(&mut pose, &m, Vec3::new(0.3, 1.6, -2.0), 1.0);
        let ahead = pose.globals(&m)[node(&m, "head").unwrap()].transform_vector3(Vec3::Z);
        assert!(ahead.z > 0.99);
    }

    #[test]
    fn blinks_are_short_and_uneven() {
        let shut: Vec<bool> = (0..6000).map(|i| blink(i as f32 / 60.0) > 0.5).collect();
        let starts: Vec<usize> = (1..6000).filter(|&i| shut[i] && !shut[i - 1]).collect();
        let share = shut.iter().filter(|s| **s).count() as f32 / 6000.0;
        assert!((0.01..0.08).contains(&share), "eyes are shut {share} of the time");
        let gaps: Vec<usize> = starts.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps.iter().max().unwrap() > &(gaps.iter().min().unwrap() * 4));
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
