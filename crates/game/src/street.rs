//! Walking through the world: the player's body, the shoulder camera and what they may not pass through.
use crate::render::Camera;
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

const RADIUS: f32 = 0.32;
const WALK: f32 = 1.55;
const RUN: f32 = 4.2;

/// An upright box: anything inside its footprint and height blocks the way and the camera.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub min: Vec3,
    pub max: Vec3,
}
/// A level or sloping piece of ground, `min.y` at its -Z edge and `max.y` at its +Z edge.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    pub min: Vec3,
    pub max: Vec3,
}

#[derive(Default)]
pub struct Place {
    pub blocks: Vec<Block>,
    pub grounds: Vec<Ground>,
}
impl Place {
    /// The highest ground a foot at `at` can stand on, allowing one step up.
    pub fn height(&self, at: Vec3) -> Option<f32> {
        self.grounds
            .iter()
            .filter(|g| at.x >= g.min.x && at.x <= g.max.x && at.z >= g.min.z && at.z <= g.max.z)
            .map(|g| g.min.y + (g.max.y - g.min.y) * (at.z - g.min.z) / (g.max.z - g.min.z).max(1e-4))
            .filter(|y| *y <= at.y + 0.45)
            .max_by(f32::total_cmp)
    }

    fn walk(&self, from: Vec3, step: Vec3) -> Vec3 {
        let mut p = from + step;
        for _ in 0..3 {
            for b in &self.blocks {
                if p.y + 1.7 < b.min.y || p.y + 0.4 > b.max.y {
                    continue;
                }
                let near = Vec3::new(p.x.clamp(b.min.x, b.max.x), p.y, p.z.clamp(b.min.z, b.max.z));
                let away = p - near;
                let d = away.length();
                if d >= RADIUS {
                    continue;
                }
                if d > 1e-4 {
                    p = near + away / d * RADIUS;
                } else {
                    // Inside: leave through the nearest side.
                    let sides = [
                        (p.x - b.min.x, Vec3::NEG_X),
                        (b.max.x - p.x, Vec3::X),
                        (p.z - b.min.z, Vec3::NEG_Z),
                        (b.max.z - p.z, Vec3::Z),
                    ];
                    let (depth, out) = sides.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
                    p += out * (depth + RADIUS);
                }
            }
        }
        match self.height(p) {
            // A drop deeper than a step is an edge, not a path.
            Some(y) if from.y - y < 0.6 => Vec3::new(p.x, y, p.z),
            _ => from,
        }
    }

    /// How far a ray travels before it meets a block, at most `reach`.
    pub fn clear(&self, from: Vec3, dir: Vec3, reach: f32) -> f32 {
        self.blocks.iter().fold(reach, |best, b| {
            let (a, z) = ((b.min - from) / dir, (b.max - from) / dir);
            let (enter, leave) = (a.min(z).max_element(), a.max(z).min_element());
            if enter <= leave && enter > 0.0 && enter < best {
                enter
            } else {
                best
            }
        })
    }
}

pub struct Walker {
    pub at: Vec3,
    /// Facing, 0 toward -Z, growing to the left.
    pub yaw: f32,
    pub speed: f32,
    /// Strides taken, of two steps each, which drive the clips so that feet do not slide.
    pub steps: f32,
    pub look_yaw: f32,
    pub look_pitch: f32,
    boom: f32,
}

/// How far the camera stands behind the shoulder, in metres: near enough for faces and hands to read on a phone.
const BOOM: f32 = 1.7;
pub const OPENING_FOV: f32 = 45.0;

impl Walker {
    pub fn opening() -> Self {
        Walker {
            at: Vec3::ZERO,
            yaw: 0.0,
            speed: 0.0,
            steps: 0.0,
            look_yaw: 0.0,
            look_pitch: -0.02,
            boom: BOOM,
        }
    }

    /// Just arrived, looking the way they face.
    pub fn arriving(at: Vec3, yaw: f32) -> Self {
        Walker {
            at,
            yaw,
            look_yaw: yaw.rem_euclid(TAU),
            ..Walker::opening()
        }
    }

    pub fn look(&mut self, by: Vec2) {
        self.look_yaw = (self.look_yaw - by.x).rem_euclid(TAU);
        self.look_pitch = (self.look_pitch - by.y).clamp(-1.0, 0.75);
    }

    pub fn update(&mut self, place: &Place, want: Vec2, run: bool, dt: f32) {
        let target = want.length() * if run { RUN } else { WALK };
        let rate = if target > self.speed { 7.0 } else { 10.0 };
        self.speed += (target - self.speed).clamp(-rate * dt, rate * dt);
        if want.length_squared() > 0.0 {
            let heading = self.look_yaw + (-want.x).atan2(want.y);
            let turn = (heading - self.yaw + PI).rem_euclid(TAU) - PI;
            self.yaw += turn * (1.0 - (-9.0 * dt).exp());
        }
        if self.speed > 0.01 {
            let next = place.walk(self.at, self.facing() * self.speed * dt);
            let gone = Vec2::new(next.x - self.at.x, next.z - self.at.z).length();
            // The clips cover 1.34 m a stride walking and 2.4 m running.
            self.steps += gone / (1.34 + (2.4 - 1.34) * self.running());
            self.at = next;
        }
        let (pivot, dir) = self.shoulder();
        let free = (place.clear(pivot, dir, BOOM + 0.2) - 0.2).max(0.35);
        // Come in at once so that nothing is seen through, go back out gently.
        self.boom = if free < self.boom {
            free
        } else {
            self.boom + (free - self.boom) * (1.0 - (-4.0 * dt).exp())
        };
    }

    /// How much of a run this is: 0 at a walk, 1 at full pace.
    pub fn running(&self) -> f32 {
        ((self.speed - 1.8) / 1.8).clamp(0.0, 1.0)
    }

    pub fn facing(&self) -> Vec3 {
        Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos())
    }
    /// Where the player looks, along the ground. Walking sideways turns the body but not this.
    pub fn ahead(&self) -> Vec3 {
        Vec3::new(-self.look_yaw.sin(), 0.0, -self.look_yaw.cos())
    }
    fn gaze(&self) -> Vec3 {
        let (s, c) = self.look_pitch.sin_cos();
        Vec3::new(-self.look_yaw.sin() * c, s, -self.look_yaw.cos() * c)
    }
    /// Right of and behind the shoulder, so the body stands on the left of the picture.
    fn shoulder(&self) -> (Vec3, Vec3) {
        let right = Vec3::new(self.look_yaw.cos(), 0.0, -self.look_yaw.sin());
        (self.at + Vec3::Y * 1.50 + right * 0.78, -self.gaze())
    }
    pub fn camera(&self) -> Camera {
        let (pivot, back) = self.shoulder();
        let eye = pivot + back * self.boom;
        Camera {
            eye,
            target: eye + self.gaze(),
            fov_y: OPENING_FOV.to_radians(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arcade() -> Place {
        let ground = |a: [f32; 3], b: [f32; 3]| Ground {
            min: a.into(),
            max: b.into(),
        };
        Place {
            blocks: vec![Block {
                min: Vec3::new(-8.0, 0.0, -1.7),
                max: Vec3::new(8.0, 1.0, -1.5),
            }],
            grounds: vec![
                ground([-8.0, 0.0, -1.7], [8.0, 0.0, 4.0]),
                ground([8.0, -1.2, -30.0], [12.0, -1.2, 4.0]),
            ],
        }
    }
    fn go(w: &mut Walker, p: &Place, want: Vec2, run: bool) {
        for _ in 0..600 {
            w.update(p, want, run, 1.0 / 60.0);
        }
    }

    #[test]
    fn the_player_stops_at_the_balustrade_and_never_drops_off_an_edge() {
        let (p, mut w) = (arcade(), Walker::opening());
        go(&mut w, &p, Vec2::Y, true);
        assert!((w.at.z - (-1.5 + RADIUS)).abs() < 0.02, "{}", w.at);
        go(&mut w, &p, Vec2::X, true);
        assert!(w.at.x <= 8.0 && w.at.y == 0.0, "{}", w.at);
    }

    #[test]
    fn the_camera_does_not_go_behind_a_wall() {
        let (mut p, mut w) = (arcade(), Walker::opening());
        p.blocks.push(Block {
            min: Vec3::new(-8.0, 0.0, 1.0),
            max: Vec3::new(8.0, 4.0, 1.3),
        });
        go(&mut w, &p, Vec2::ZERO, false);
        assert!(w.camera().eye.z < 1.0);
    }
}
