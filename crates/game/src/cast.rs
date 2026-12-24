//! The people in the street: which model each person wears, how they move, and the letter passing between hands.
use crate::{
    anim::{Pose, express},
    asset::Model,
    render::{Instance, Renderer},
    street::Walker,
};
use bb_sim::{
    PersonId, World,
    ids::person::{EDRIC, YSABEL},
};
use glam::{Mat4, Quat, Vec3};
use std::{collections::HashMap, f32::consts::PI};

/// Someone to draw, with feet at `at`. `yaw` is 0 toward -Z, as the walker's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub who: PersonId,
    pub at: Vec3,
    pub yaw: f32,
}

const LETTER: &str = "characters/letter.glb";
/// Every file the cast needs.
pub const FILES: [&str; 3] = ["characters/edric.glb", "characters/ysabel.glb", LETTER];

/// The model a person wears. People without one are not drawn yet.
fn costume(who: PersonId) -> Option<&'static str> {
    match who {
        EDRIC => Some(FILES[0]),
        YSABEL => Some(FILES[1]),
        _ => None,
    }
}

/// Seconds into the taking clip when Edric's fingers close on the letter, and when hers let go.
const CLOSED: f32 = 1.7;
const RELEASED: f32 = 2.0;
/// Then he looks at it a while before putting it away.
const PUT_AWAY: f32 = 6.0;

/// The middle of the letter's far edge, from where she pinches it.
const FAR_EDGE: Vec3 = Vec3::new(-0.142, -0.03, 0.0);

struct Member {
    batch: usize,
    file: &'static str,
}

#[derive(Default)]
pub struct Cast {
    models: HashMap<String, (Model, usize)>,
    members: HashMap<PersonId, Member>,
    letter: Option<usize>,
    /// When the letter was taken.
    taken: Option<f32>,
    was_offered: bool,
    /// How the letter lay in his fingers when hers let go.
    caught: Option<Mat4>,
    /// Where his fingers meet the letter.
    met: Vec3,
    /// Where the letter was drawn last.
    pub last: Mat4,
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

        let mut sheet = nowhere();
        let (mut caught, last) = (self.caught, self.last);
        let mut offered_at = None;
        let mut seen = vec![];
        for m in marks {
            let Some((batch, model)) = self.member(r, m.who) else {
                continue;
            };
            seen.push(m.who);
            let place = standing(m.at, m.yaw);
            // Neighbours never breathe in step.
            let own = seconds + m.who.0 as f32 * 1.37;
            let mut pose = Pose::rest(model);
            if let Some(c) = model.clip("idle") {
                pose.blend(c, own, true, 1.0);
            }
            let mut worry = 0.0;
            if m.who == YSABEL {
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
            r.place(batch, &[Instance::at(place)]);
            r.pose(batch, &pose.palette(model));
            face(r, batch, model, own, worry);
        }

        // He takes the edge opposite her fingers.
        if let Some(at) = offered_at {
            self.met = Mat4::transform_point3(&at, FAR_EDGE);
        }
        let met = self.met;
        if let Some((batch, model)) = self.member(r, world.player) {
            seen.push(world.player);
            let place = standing(walker.at, walker.yaw);
            let mut pose = Pose::rest(model);
            if let Some(c) = model.clip("idle") {
                pose.blend(c, seconds, true, 1.0);
            }
            if let Some(c) = model.clip("walk") {
                pose.blend(
                    c,
                    walker.distance / 1.34 * c.duration,
                    true,
                    (walker.speed / 1.2).min(1.0),
                );
            }
            if let Some(c) = model.clip("run") {
                let run = ((walker.speed - 1.8) / 1.8).clamp(0.0, 1.0);
                pose.blend(c, walker.distance / 2.4 * c.duration, true, run);
            }
            if let (Some(c), true) = (model.clip("edric_take"), since < PUT_AWAY) {
                let on = ramp(0.0, 0.25, since) * (1.0 - ramp(PUT_AWAY - 0.8, PUT_AWAY, since));
                pose.blend(c, since, false, on);
                let target = place.inverse().transform_point3(met);
                let near =
                    ramp(0.5, CLOSED - 0.1, since) * (1.0 - ramp(RELEASED + 0.1, RELEASED + 1.1, since));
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
            r.place(batch, &[Instance::at(place)]);
            r.pose(batch, &pose.palette(model));
            face(r, batch, model, seconds, 0.0);
        }
        for (who, m) in &self.members {
            if !seen.contains(who) {
                r.place(m.batch, &[Instance::at(nowhere())]);
            }
        }
        self.caught = caught;
        self.last = sheet;
        if let Some(b) = self.letter {
            r.place(b, &[Instance::at(sheet)]);
        }
    }

    fn member(&mut self, r: &mut Renderer, who: PersonId) -> Option<(usize, &Model)> {
        let file = costume(who)?;
        let (model, id) = self.models.get(file)?;
        let m = self.members.entry(who).or_insert_with(|| Member {
            batch: r.add_batch(*id, vec![Instance::at(nowhere())], true),
            file,
        });
        debug_assert_eq!(m.file, file);
        Some((m.batch, model))
    }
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
