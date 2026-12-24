//! Walking through the world: the player's body, the shoulder camera and what they may not pass through.
use crate::asset::{Model, Surface};
use crate::render::{Camera, Instance};
use glam::{Vec2, Vec3};
use std::collections::HashMap;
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

/// The triangles of what is drawn, in a grid of square cells on the ground. A look is checked against these, so that a
/// shutter or a cupboard that fills the lens counts as much as a wall does. Built once, as each model of a place loads.
#[derive(Default)]
pub struct Drawn {
    tris: Vec<[Vec3; 3]>,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

/// The side of a grid cell, in metres.
const CELL: f32 = 2.0;

impl Drawn {
    /// Adds the solid and cut-out surfaces of a model, wherever each of its instances stands. Water is left out, as
    /// is the skin of a person, and floors and ground that lie flat, which a look at a face meets only from above.
    pub fn add(&mut self, model: &Model, instances: &[Instance]) {
        for prim in model.primitives.iter().filter(|p| !p.skinned) {
            let surface = model.materials.get(prim.material).map(|m| m.surface);
            if surface == Some(Surface::Water) {
                continue;
            }
            for inst in instances {
                let at: Vec<Vec3> = prim
                    .vertices
                    .iter()
                    .map(|v| inst.transform.transform_point3(Vec3::from(v.position)))
                    .collect();
                for t in prim.indices.chunks_exact(3) {
                    let p = [at[t[0] as usize], at[t[1] as usize], at[t[2] as usize]];
                    let n = (p[1] - p[0]).cross(p[2] - p[0]);
                    if n.length_squared() < 1e-12 || n.normalize().y.abs() > 0.95 {
                        continue;
                    }
                    self.insert(p);
                }
            }
        }
    }

    /// Adds one triangle, of a surface that is drawn.
    pub fn insert(&mut self, p: [Vec3; 3]) {
        let lo = p[0].min(p[1]).min(p[2]);
        let hi = p[0].max(p[1]).max(p[2]);
        let index = self.tris.len() as u32;
        self.tris.push(p);
        for x in cell(lo.x)..=cell(hi.x) {
            for z in cell(lo.z)..=cell(hi.z) {
                self.cells.entry((x, z)).or_default().push(index);
            }
        }
    }

    /// The distance at which a ray from `from` along `dir` first meets a drawn surface, or `reach` if it meets none
    /// nearer than that.
    pub fn hit(&self, from: Vec3, dir: Vec3, reach: f32) -> f32 {
        if self.cells.is_empty() || reach <= 0.0 {
            return reach;
        }
        let to = from + dir * reach;
        let (x0, x1) = (cell(from.x.min(to.x)), cell(from.x.max(to.x)));
        let (z0, z1) = (cell(from.z.min(to.z)), cell(from.z.max(to.z)));
        let mut best = reach;
        for x in x0..=x1 {
            for z in z0..=z1 {
                for &i in self.cells.get(&(x, z)).into_iter().flatten() {
                    if let Some(t) = meets(&self.tris[i as usize], from, dir)
                        && t < best
                    {
                        best = t;
                    }
                }
            }
        }
        best
    }
}

fn cell(v: f32) -> i32 {
    (v / CELL).floor() as i32
}

/// Möller and Trumbore: how far along the ray the triangle is hit, if it is hit in front of the ray.
fn meets(p: &[Vec3; 3], from: Vec3, dir: Vec3) -> Option<f32> {
    let (e1, e2) = (p[1] - p[0], p[2] - p[0]);
    let h = dir.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-7 {
        return None;
    }
    let f = 1.0 / det;
    let s = from - p[0];
    let u = f * s.dot(h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = f * dir.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = f * e2.dot(q);
    (t > 1e-3).then_some(t)
}

#[derive(Default)]
pub struct Place {
    pub blocks: Vec<Block>,
    pub grounds: Vec<Ground>,
    pub drawn: Drawn,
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

    /// How far a ray travels before it meets a block or anything drawn, at most `reach`.
    pub fn clear(&self, from: Vec3, dir: Vec3, reach: f32) -> f32 {
        let blocked = self.blocks.iter().fold(reach, |best, b| {
            let (a, z) = ((b.min - from) / dir, (b.max - from) / dir);
            let (enter, leave) = (a.min(z).max_element(), a.max(z).min_element());
            if enter <= leave && enter > 0.0 && enter < best {
                enter
            } else {
                best
            }
        });
        self.drawn.hit(from, dir, blocked)
    }
}

/// How near a drawn thing may be in the middle of the picture before the look is held to be blocked, in metres.
pub const SIGHT: f32 = 1.0;

/// The picture's middle, sampled: the rays across it, as shares of half its width and height.
const MIDDLE: [(f32, f32); 15] = [
    (-0.4, -0.3),
    (-0.2, -0.3),
    (0.0, -0.3),
    (0.2, -0.3),
    (0.4, -0.3),
    (-0.4, 0.0),
    (-0.2, 0.0),
    (0.0, 0.0),
    (0.2, 0.0),
    (0.4, 0.0),
    (-0.4, 0.3),
    (-0.2, 0.3),
    (0.0, 0.3),
    (0.2, 0.3),
    (0.4, 0.3),
];

impl Place {
    /// How near the nearest drawn thing is across the middle of a picture taken from `eye` toward `forward`.
    pub fn sight(&self, eye: Vec3, forward: Vec3, fov_y: f32, aspect: f32) -> f32 {
        let fwd = forward.normalize();
        let right = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(fwd);
        let t = (fov_y / 2.0).tan();
        MIDDLE.iter().fold(f32::MAX, |nearest, (nx, ny)| {
            let dir = (fwd + right * nx * t * aspect + up * ny * t).normalize();
            nearest.min(self.drawn.hit(eye, dir, 30.0))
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
    /// Just come to this ground, and not yet turned to the view it has: see [`Walker::settle`].
    fresh: bool,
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
            fresh: false,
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

    /// Arrived at a place by a way on foot: once its ground is known, [`Walker::settle`] turns them to a free view.
    pub fn arrived(at: Vec3, yaw: f32) -> Self {
        Walker {
            fresh: true,
            ..Walker::arriving(at, yaw)
        }
    }

    /// Turns a walker who has just arrived from the way they face to the nearest look with nothing drawn near it, as
    /// far as a turn of a few steps can find one. If every look is blocked they keep the way they faced.
    pub fn settle(&mut self, place: &Place) {
        if !self.fresh {
            return;
        }
        self.fresh = false;
        let turn = [0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6, PI];
        let found = turn.into_iter().find(|t| {
            let look = self.look_yaw + t;
            let eye = self.eye_for(place, look);
            place.sight(eye, self.gaze_for(look), OPENING_FOV.to_radians(), 2.0) >= SIGHT
        });
        if let Some(t) = found.filter(|t| *t != 0.0) {
            self.look_yaw = (self.look_yaw + t).rem_euclid(TAU);
            self.yaw += t;
        }
    }

    fn gaze_for(&self, look_yaw: f32) -> Vec3 {
        let (s, c) = self.look_pitch.sin_cos();
        Vec3::new(-look_yaw.sin() * c, s, -look_yaw.cos() * c)
    }

    /// Where the eye would stand for a look toward `look_yaw`, the boom drawn in as far as `update` would draw it.
    fn eye_for(&self, place: &Place, look_yaw: f32) -> Vec3 {
        let right = Vec3::new(look_yaw.cos(), 0.0, -look_yaw.sin());
        let pivot = self.at + Vec3::Y * 1.50 + right * 0.78;
        let (s, c) = self.look_pitch.sin_cos();
        let back = Vec3::new(look_yaw.sin() * c, -s, look_yaw.cos() * c);
        let free = (place.clear(pivot, back, BOOM + 0.2) - 0.2).max(0.35);
        pivot + back * free.min(BOOM)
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
            ..Place::default()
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
    fn an_arrival_turns_from_a_wall_to_a_free_look() {
        let mut p = arcade();
        // A cupboard's side a little to the right of the player, along the way they face: it fills the picture.
        let at = |y: f32, z: f32| Vec3::new(0.9, y, z);
        p.drawn.insert([at(0.0, -3.0), at(0.0, 3.0), at(2.5, 3.0)]);
        p.drawn.insert([at(0.0, -3.0), at(2.5, 3.0), at(2.5, -3.0)]);
        let mut w = Walker::arrived(Vec3::new(0.0, 0.0, 0.0), 0.0);
        let sight = |w: &Walker| {
            p.sight(
                w.eye_for(&p, w.look_yaw),
                w.gaze_for(w.look_yaw),
                OPENING_FOV.to_radians(),
                2.0,
            )
        };
        assert!(sight(&w) < SIGHT);
        w.settle(&p);
        assert!(w.yaw != 0.0, "still facing the cupboard");
        w.update(&p, Vec2::ZERO, false, 1.0 / 60.0);
        assert!(sight(&w) >= SIGHT);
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
