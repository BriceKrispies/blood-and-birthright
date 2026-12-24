//! Parts of a place that move: doors that open to whoever comes near, turning sails, and the rope ferry, which sets off
//! once the player stands on it.
use crate::render::Instance;
use crate::street::Place;
use glam::{Mat4, Vec2, Vec3};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct Moving {
    pub file: String,
    position: [f32; 3],
    rotation_y_deg: f32,
    #[serde(default)]
    closed_rotation_y_deg: Option<f32>,
    /// The axis that sails turn about.
    #[serde(default)]
    axis: Option<[f32; 3]>,
    /// The far mooring of a ferry.
    #[serde(default)]
    end: Option<[f32; 3]>,
    /// A hen: it scratches about near its place.
    #[serde(default)]
    pecks: bool,
    #[serde(default)]
    pub when: Option<crate::scene::Season>,
    /// How far a door has opened, 0 to 1; metres a ferry has gone; the angle of a sail; the age of a hen,
    /// in seconds.
    #[serde(skip)]
    gone: f32,
    /// Seconds the player has stood on the ferry.
    #[serde(skip)]
    aboard: f32,
}

/// A door begins to open when someone is this near, in metres.
const NEAR: f32 = 4.5;
/// Time to step back off before the ferry leaves, in seconds.
const CAST_OFF: f32 = 1.6;
/// Metres a second, pulled by hand.
const PULL: f32 = 1.3;
/// The far bank is Crownmarket's river stairs: past this many metres the crossing is made.
const MIDSTREAM: f32 = 9.0;
/// Half the size of the deck, a little beyond its rails.
const DECK: Vec3 = Vec3::new(2.45, 1.6, 1.75);

/// What a step of time did to the player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ride {
    /// How far the deck under their feet moved.
    pub carried: Vec3,
    pub crossed: bool,
}

/// How long a hen feeds on one spot before it walks to the next, and how long that walk takes, in seconds.
const FEEDING: f32 = 6.5;
const STROLL: f32 = 1.4;
/// How far it strays, in metres.
const RANGE: f32 = 0.55;

/// Where a hen is at a time, which way it looks (radians from +Z toward +X) and how far it has bent down (radians).
fn hen(home: Vec3, age: f32) -> (Vec3, f32, f32) {
    let own = (home.x * 12.99 + home.z * 78.23).sin().abs() * 40.0;
    let age = age + own * 3.0;
    let turn = (age / FEEDING).floor();
    let into = age - turn * FEEDING;
    let spot = |n: f32| Vec2::from_angle(n * 2.4 + own) * RANGE * (0.3 + 0.7 * (n * 1.7 + own).sin().abs());
    let (from, to) = (spot(turn - 1.0), spot(turn));
    let looks = |a: Vec2, b: Vec2| (b.x - a.x).atan2(b.y - a.y);
    let gone = (into / STROLL).min(1.0);
    let was = looks(spot(turn - 2.0), from);
    let round = (looks(from, to) - was + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    let yaw = was + round * (gone * 4.0).min(1.0);
    let fed = into - STROLL;
    // Two bouts of three quick pecks, and a look round after each.
    let bout = (fed % 2.5).max(0.0);
    let bent = if fed > 0.0 && bout < 1.6 {
        let down = (bout / 0.25).min((1.6 - bout) / 0.3).clamp(0.0, 1.0);
        down * (0.85 + 0.25 * (bout * 11.0).sin())
    } else {
        0.06 * (into * 18.0).sin() * f32::from(gone < 1.0)
    };
    let at = from.lerp(to, gone);
    (home + Vec3::new(at.x, 0.0, at.y), yaw, bent)
}

impl Moving {
    /// Where the ferry's deck is, if this is one.
    fn deck(&self) -> Option<Vec3> {
        let end = Vec3::from(self.end?);
        let from = Vec3::from(self.position);
        Some(from + (end - from).normalize_or_zero() * self.gone)
    }

    pub fn update(&mut self, place: &mut Place, player: Vec3, dt: f32) -> Ride {
        let mut ride = Ride::default();
        if let Some(deck) = self.deck() {
            let on = (player - deck).abs().cmple(DECK).all();
            self.aboard = if on { self.aboard + dt } else { 0.0 };
            if self.aboard < CAST_OFF {
                return ride;
            }
            let length = Vec3::from(self.position).distance(self.end.unwrap().into());
            let was = self.gone;
            // It gathers way slowly.
            let pull = PULL * ((self.aboard - CAST_OFF) / 2.0).min(1.0);
            self.gone = (self.gone + pull * dt).min(length);
            ride.crossed = was < MIDSTREAM && self.gone >= MIDSTREAM;
            ride.carried = self.deck().unwrap() - deck;
            // The planks and the rails go along.
            let inside = |min: Vec3, max: Vec3| (((min + max) / 2.0 - deck).abs()).cmple(DECK).all();
            for g in place.grounds.iter_mut().filter(|g| inside(g.min, g.max)) {
                (g.min, g.max) = (g.min + ride.carried, g.max + ride.carried);
            }
            for b in place.blocks.iter_mut().filter(|b| inside(b.min, b.max)) {
                (b.min, b.max) = (b.min + ride.carried, b.max + ride.carried);
            }
        } else if self.closed_rotation_y_deg.is_some() {
            let near = Vec3::from(self.position).distance(player) < NEAR || self.file.contains("gate");
            self.gone = (self.gone + if near { dt } else { -dt }).clamp(0.0, 1.0);
        } else if self.pecks {
            self.gone += dt;
        } else {
            self.gone = (self.gone + 0.35 * dt) % std::f32::consts::TAU;
        }
        ride
    }

    pub fn instance(&self) -> Instance {
        if self.pecks {
            let (at, yaw, bent) = hen(self.position.into(), self.gone);
            // It bends at the hips, above its feet.
            let hips = Vec3::new(0.0, 0.09, 0.0);
            let bend =
                Mat4::from_translation(hips) * Mat4::from_rotation_x(bent) * Mat4::from_translation(-hips);
            return Instance::at(Mat4::from_translation(at) * Mat4::from_rotation_y(yaw) * bend);
        }
        let rest = self.rotation_y_deg.to_radians();
        let at = self.deck().unwrap_or(self.position.into());
        let turn = match (self.closed_rotation_y_deg, self.axis) {
            (Some(closed), _) => {
                let ease = self.gone * self.gone * (3.0 - 2.0 * self.gone);
                let closed = closed.to_radians();
                Mat4::from_rotation_y(closed + (rest - closed) * ease)
            }
            (None, Some(axis)) if self.end.is_none() => {
                Mat4::from_axis_angle(Vec3::from(axis), self.gone) * Mat4::from_rotation_y(rest)
            }
            _ => Mat4::from_rotation_y(rest),
        };
        Instance::at(Mat4::from_translation(at) * turn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Scene, Season};
    use crate::street::Walker;
    use glam::Vec2;

    #[test]
    fn the_player_can_walk_down_to_the_ferry_and_is_carried_across() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/environment/heron_bridge.json"
        );
        let mut s = Scene::parse(&std::fs::read(file).unwrap(), Season::Autumn).unwrap();
        let ferry = s.moving.iter_mut().find(|m| m.end.is_some()).expect("a ferry");
        let mut w = Walker::arriving(Vec3::new(9.0, 0.0, 1.0), 0.0);
        let dt = 1.0 / 30.0;
        // From the quay down the steps, over the landing and onto the deck.
        for to in [(8.8, -0.8), (12.7, -0.8), (15.0, -2.4), (21.3, -3.1)] {
            let to = Vec2::new(to.0, to.1);
            for _ in 0..600 {
                let d = to - Vec2::new(w.at.x, w.at.z);
                if d.length() < 0.15 {
                    break;
                }
                w.look_yaw = (-d.x).atan2(-d.y);
                w.update(&s.place, Vec2::Y, false, dt);
            }
            let left = to.distance(Vec2::new(w.at.x, w.at.z));
            assert!(left < 0.3, "stuck at {} on the way to {to}", w.at);
        }
        let mut crossed = 0;
        for _ in 0..600 {
            let ride = ferry.update(&mut s.place, w.at, dt);
            w.at += ride.carried;
            w.update(&s.place, Vec2::ZERO, false, dt);
            crossed += ride.crossed as i32;
        }
        assert_eq!(crossed, 1);
        assert!(w.at.z < -15.0 && (w.at.y + 3.6).abs() < 0.1, "{}", w.at);
    }

    #[test]
    fn a_hen_stays_near_its_place_and_never_jumps() {
        let home = Vec3::new(-10.4, 0.0, 5.2);
        let mut last = hen(home, 0.0);
        let mut pecked = 0;
        for i in 1..6000 {
            let now = hen(home, i as f32 / 60.0);
            assert!(now.0.distance(home) <= RANGE + 1e-3);
            assert!(
                now.0.distance(last.0) < 0.03,
                "a step of {} m",
                now.0.distance(last.0)
            );
            assert!((now.1 - last.1).sin().abs() < 0.2, "it spins round at {i}");
            pecked += u32::from(now.2 > 0.8 && last.2 <= 0.8);
            last = now;
        }
        assert!(pecked > 20);
    }
}
