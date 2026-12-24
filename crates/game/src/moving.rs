//! Parts of a place that move: doors that open to whoever comes near, turning sails, and the rope ferry, which sets off
//! once the player stands on it.
use crate::render::Instance;
use crate::street::Place;
use glam::{Mat4, Vec3};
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
    #[serde(default)]
    pub when: Option<crate::scene::Season>,
    /// How far a door has opened, 0 to 1; metres a ferry has gone; the angle of a sail.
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
        } else {
            self.gone = (self.gone + 0.35 * dt) % std::f32::consts::TAU;
        }
        ride
    }

    pub fn instance(&self) -> Instance {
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
}
