//! Birds: rooks that wheel over the roofs by day, and pigeons on the market stones that fly up from under the
//! player's feet and settle somewhere else.
use crate::asset::{Material, Model, Primitive, Surface, Vertex};
use crate::render::{Instance, Renderer};
use glam::{Mat4, Quat, Vec3, Vec4};
use std::f32::consts::{PI, TAU};

/// Where the pigeons of Crownmarket like to feed.
const FEEDING: [[f32; 3]; 14] = [
    [0.3, -1.2, -8.1],
    [0.7, -1.2, -8.4],
    [0.1, -1.2, -8.8],
    [1.0, -1.2, -7.7],
    [-0.2, -1.2, -5.6],
    [4.4, -1.2, -11.2],
    [4.9, -1.2, -11.6],
    [4.2, -1.2, -11.9],
    [-7.2, -1.2, -11.5],
    [-6.8, -1.2, -11.0],
    [7.4, -1.2, -18.9],
    [-12.9, -1.2, -8.0],
    [-13.3, -1.2, -8.6],
    [-13.0, -1.2, -9.0],
];
const ROOKS: usize = 21;
/// In an instance's wind: the colours are the bird's own.
const OWN: f32 = -1.0;
/// How near a walker may come before a pigeon leaves, in metres.
const SHY: f32 = 2.6;
const ROOK: Vec3 = Vec3::new(0.016, 0.017, 0.023);
/// The length of a pigeon, in metres.
const PIGEON: f32 = 0.30;
/// How high a standing pigeon's middle is above the stones.
const STANDS: f32 = 0.092;

/// How one bird is held at a moment.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub at: Vec3,
    pub turn: Quat,
    /// The angle of the wing at the shoulder above level, and of the hand beyond the wrist.
    pub arm: f32,
    pub hand: f32,
    /// 0 with the wings spread, 1 with them folded on the back.
    pub folded: f32,
}

/// A repeatable number from 0 to 1.
fn chance(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2_ae35);
    ((x ^ (x >> 16)) & 0xffff) as f32 / 65535.0
}

/// The way of rook `n` over the roofs. The flock goes round together, and each bird strays round its own place in it.
fn way(n: usize, home: Vec3, t: f32) -> Vec3 {
    let own = |k: u32| chance(n as u32 * 7 + k);
    // Three loose parties a third of a round apart, so that the sky is never empty.
    let lag = own(0) * 0.7 + (n % 3) as f32 * TAU / 3.0;
    let a = t * 0.28 + lag;
    let round = Vec3::new(a.sin() * 36.0, (a * 2.0).sin() * 2.2, a.cos() * 28.0);
    let b = t * (0.22 + 0.12 * own(1)) + own(2) * TAU;
    let stray = Vec3::new(
        b.sin() * 4.5,
        (b * 0.7).sin() * 1.6 + own(3) * 6.0,
        (b * 0.9).cos() * 4.5,
    );
    home + round + stray
}

/// Rook `n` at a moment, leaning into its turn, beating its wings as it climbs and gliding as it sinks.
fn rook(n: usize, home: Vec3, t: f32) -> Pose {
    const STEP: f32 = 0.25;
    let (before, at, after) = (way(n, home, t - STEP), way(n, home, t), way(n, home, t + STEP));
    let going = (after - before) / (2.0 * STEP);
    let pull = (after + before - at * 2.0) / (STEP * STEP);
    let ahead = going.normalize_or(Vec3::NEG_Z);
    let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    let bank = (pull.dot(right) / 9.8).atan().clamp(-0.9, 0.9);
    let turn = Quat::from_rotation_y((-ahead.x).atan2(-ahead.z))
        * Quat::from_rotation_x(ahead.y.clamp(-0.5, 0.5).asin())
        * Quat::from_rotation_z(-bank);
    let own = chance(n as u32 + 900);
    let will = (t * (0.5 + 0.3 * own) + own * TAU).sin() + going.y * 0.5;
    let beat = smooth(-0.35, 0.25, will);
    let phase = t * TAU * (2.6 + 0.5 * own) + own * TAU;
    Pose {
        at,
        turn,
        arm: mix(0.16, phase.sin() * 0.62 + 0.10, beat),
        // The hand trails the arm, as a wing pushes on the air.
        hand: mix(0.05, (phase - 1.0).sin() * 0.55 - 0.12, beat),
        folded: 0.0,
    }
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

enum Doing {
    /// On the stones: time left before the next small walk, and where that leads.
    Feeding { left: f32, goal: Vec3 },
    /// On the wing along a curve, `done` of the way from 0 to 1 in `lasts` seconds.
    Flying { path: [Vec3; 4], done: f32, lasts: f32 },
}

pub struct Pigeon {
    pub at: Vec3,
    yaw: f32,
    doing: Doing,
    clock: f32,
    own: f32,
    seed: u32,
}

impl Pigeon {
    fn new(n: usize) -> Self {
        let own = chance(n as u32 + 300);
        let at = Vec3::from(FEEDING[n]);
        Pigeon {
            at,
            yaw: own * TAU,
            doing: Doing::Feeding {
                left: own * 4.0,
                goal: at,
            },
            clock: own * 9.0,
            own,
            seed: n as u32 * 101 + 17,
        }
    }

    pub fn on_the_wing(&self) -> bool {
        matches!(self.doing, Doing::Flying { .. })
    }

    fn next(&mut self) -> f32 {
        self.seed = self.seed.wrapping_add(1);
        chance(self.seed)
    }

    /// Up and away from `scare`, to the feeding place that is far from any walker.
    fn leave(&mut self, scare: Vec3, walkers: &[Vec3]) {
        let first = (self.next() * FEEDING.len() as f32) as usize;
        let free = |p: Vec3| walkers.iter().all(|w| w.distance(p) > 5.0) && p.distance(self.at) > 3.0;
        let to = (0..FEEDING.len())
            .map(|k| Vec3::from(FEEDING[(first + k) % FEEDING.len()]))
            .find(|p| free(*p))
            .unwrap_or(self.at);
        let jitter = Vec3::new(self.next() - 0.5, 0.0, self.next() - 0.5) * 0.8;
        let to = to + jitter;
        let mut away = self.at - scare;
        away.y = 0.0;
        let away = away.normalize_or(Vec3::NEG_Z);
        let high = 5.5 + self.next() * 2.5;
        let path = [
            self.at,
            self.at + away * 3.0 + Vec3::Y * high,
            to + (self.at - to).normalize_or(Vec3::X) * 2.5 + Vec3::Y * high,
            to,
        ];
        let lasts = (path[0].distance(path[3]) + high * 1.6) / 6.0;
        self.doing = Doing::Flying {
            path,
            done: 0.0,
            lasts,
        };
    }

    pub fn update(&mut self, dt: f32, walkers: &[Vec3]) {
        self.clock += dt;
        let near = walkers
            .iter()
            .copied()
            .find(|w| w.distance(self.at) < SHY + self.own * 0.9);
        match &mut self.doing {
            Doing::Flying { path, done, lasts } => {
                *done = (*done + dt / *lasts).min(1.0);
                let (p, d) = (*path, *done);
                let u = 1.0 - d;
                let was = self.at;
                self.at =
                    p[0] * u * u * u + p[1] * 3.0 * u * u * d + p[2] * 3.0 * u * d * d + p[3] * d * d * d;
                let along = self.at - was;
                if along.x.hypot(along.z) > 1e-4 {
                    self.yaw = (-along.x).atan2(-along.z);
                }
                if d >= 1.0 {
                    self.doing = Doing::Feeding {
                        left: 1.0 + self.own,
                        goal: self.at,
                    };
                }
            }
            Doing::Feeding { left, goal } => {
                *left -= dt;
                let (over, to) = (*left < 0.0, *goal - self.at);
                if to.length() > 0.02 {
                    let want = (-to.x).atan2(-to.z);
                    let off = (want - self.yaw + PI).rem_euclid(TAU) - PI;
                    self.yaw += off * (dt * 9.0).min(1.0);
                    self.at += to.normalize() * (0.28 * dt).min(to.length());
                }
                if let Some(scare) = near {
                    self.leave(scare, walkers);
                } else if over {
                    let (a, r, left) = (
                        self.next() * TAU,
                        0.15 + self.next() * 0.45,
                        2.0 + self.next() * 5.0,
                    );
                    // Never far from where the bread falls.
                    let home = FEEDING
                        .iter()
                        .map(|p| Vec3::from(*p))
                        .min_by(|a, b| a.distance(self.at).total_cmp(&b.distance(self.at)))
                        .unwrap_or(self.at);
                    let goal = home + Vec3::new(a.cos(), 0.0, a.sin()) * r;
                    self.doing = Doing::Feeding { left, goal };
                }
            }
        }
    }

    fn pose(&self) -> Pose {
        let level = Quat::from_rotation_y(self.yaw);
        match self.doing {
            Doing::Flying { done, .. } => {
                let phase = self.clock * TAU * 6.5;
                let rise = mix(0.55, -0.15, smooth(0.0, 0.55, done)) + 0.6 * smooth(0.85, 1.0, done);
                Pose {
                    at: self.at + Vec3::Y * STANDS,
                    turn: level * Quat::from_rotation_x(rise),
                    arm: phase.sin() * 0.95 + 0.15,
                    hand: (phase - 0.9).sin() * 0.6,
                    folded: 0.0,
                }
            }
            Doing::Feeding { .. } => {
                // Three quick pecks, then a look round.
                let c = (self.clock * (0.32 + 0.12 * self.own)).fract();
                let peck = if c < 0.45 {
                    (c / 0.45 * 3.0 * PI).sin().abs()
                } else {
                    0.0
                };
                Pose {
                    at: self.at + Vec3::Y * STANDS,
                    turn: level * Quat::from_rotation_x(0.42 - peck * 1.05),
                    arm: 0.0,
                    hand: 0.0,
                    folded: 1.0,
                }
            }
        }
    }
}

/// The three placements of a body, and of the inner and outer halves of both its wings.
fn placed(p: Pose, size: f32, tint: Vec3) -> (Instance, [Instance; 2], [Instance; 2]) {
    let of = |transform| Instance {
        transform,
        tint: tint.extend(OWN),
    };
    let body = Mat4::from_scale_rotation_translation(Vec3::splat(size), p.turn, p.at);
    let wing = |left: bool| {
        // The left wing is the right one turned over along the back.
        let side = Mat4::from_rotation_z(if left { PI } else { 0.0 });
        let up = if left { -1.0 } else { 1.0 };
        let shoulder = Mat4::from_translation(Vec3::new(0.10, 0.05 * up * (1.0 + p.folded), -0.06))
            // Folded, it lies along the flank like a tile on a roof.
            * Mat4::from_rotation_z(-0.75 * p.folded * up)
            * Mat4::from_rotation_y(-1.42 * p.folded)
            * Mat4::from_rotation_z(p.arm * up);
        let arm = body
            * side
            * shoulder
            * Mat4::from_scale(Vec3::new(mix(1.0, 0.75, p.folded), 1.0, mix(1.0, 0.5, p.folded)));
        let hand = arm
            * Mat4::from_translation(Vec3::X * ARM)
            * Mat4::from_rotation_z(p.hand * up)
            * Mat4::from_scale(Vec3::new(mix(1.0, 0.45, p.folded), 1.0, mix(1.0, 0.55, p.folded)));
        (of(arm), of(hand))
    };
    let (right, left) = (wing(false), wing(true));
    (of(body), [right.0, left.0], [right.1, left.1])
}

/// The length of a wing from shoulder to wrist, for a bird one unit long.
const ARM: f32 = 0.42;

#[derive(Default)]
struct Mesh(Vec<Vertex>, Vec<u32>);
impl Mesh {
    fn face(&mut self, corners: &[Vec3], shade: f32) {
        let normal = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .normalize_or(Vec3::Y);
        self.round(corners.iter().map(|p| (*p, normal)), Vec3::splat(shade));
    }
    /// A face whose corners each have their own normal, so that it blends into its neighbours.
    fn round(&mut self, corners: impl Iterator<Item = (Vec3, Vec3)>, color: Vec3) {
        let base = self.0.len() as u32;
        let [r, g, b] = (color * 255.0).to_array().map(|c| c as u8);
        for (p, normal) in corners {
            self.0.push(Vertex {
                position: p.into(),
                normal: normal.into(),
                tangent: normal.any_orthonormal_vector().extend(1.0).into(),
                uv: [0.0; 2],
                color: [r, g, b, 255],
                joints: [0; 4],
                weights: [0; 4],
            });
        }
        for i in 1..self.0.len() as u32 - base - 1 {
            self.1.extend([base, base + i, base + i + 1]);
        }
    }
    fn model(self) -> Model {
        let ends =
            |f: fn(Vec3, Vec3) -> Vec3, from| self.0.iter().map(|v| Vec3::from(v.position)).fold(from, f);
        let (min, max) = (ends(Vec3::min, Vec3::MAX), ends(Vec3::max, Vec3::MIN));
        Model {
            primitives: vec![Primitive {
                vertices: self.0,
                indices: self.1,
                material: 0,
                skinned: false,
                morphs: vec![],
                morph_names: vec![],
            }],
            materials: vec![Material {
                name: "feathers".into(),
                base: [1.0; 4],
                emissive: [0.0; 3],
                metallic: 0.0,
                roughness: 0.95,
                cutoff: 0.0,
                double_sided: true,
                surface: Surface::Solid,
                albedo: None,
                normal: None,
                metal_rough: None,
            }],
            min,
            max,
            ..Default::default()
        }
    }
}

/// A body one unit long from beak to tail, flying toward -Z.
fn body() -> Model {
    let mut m = Mesh::default();
    const SIDES: usize = 12;
    // Along the bird: how far back, how high, how wide.
    let rings: [(f32, f32, f32); 9] = [
        (-0.50, 0.050, 0.010),
        (-0.42, 0.060, 0.022),
        (-0.37, 0.068, 0.060),
        (-0.30, 0.066, 0.070),
        (-0.22, 0.040, 0.080),
        (-0.08, 0.005, 0.130),
        (0.08, 0.005, 0.115),
        (0.22, 0.020, 0.060),
        (0.30, 0.030, 0.025),
    ];
    let at = |(z, y, r): (f32, f32, f32), i: usize| {
        let a = i as f32 / SIDES as f32 * TAU;
        Vec3::new(a.cos() * r, y + a.sin() * r * 0.95, z)
    };
    let out = |i: usize| {
        let a = i as f32 / SIDES as f32 * TAU;
        Vec3::new(a.cos(), a.sin(), 0.0)
    };
    for (n, w) in rings.windows(2).enumerate() {
        for i in 0..SIDES {
            // A dark head, a sheen of green and purple on the neck, and a paler belly than back.
            let belly = 1.0 - (((i as f32 + 0.5) / SIDES as f32) * TAU).sin() * 0.14;
            let color = match n {
                0 => Vec3::new(0.42, 0.38, 0.36),
                1 | 2 => Vec3::new(0.40, 0.44, 0.50),
                3 => Vec3::new(0.30, 0.50, 0.44),
                4 => Vec3::new(0.52, 0.40, 0.56),
                _ => Vec3::splat(0.82),
            };
            let corners = [(w[0], i), (w[1], i), (w[1], i + 1), (w[0], i + 1)];
            m.round(
                corners.into_iter().map(|(r, i)| (at(r, i), out(i))),
                color * belly,
            );
        }
    }
    // The eyes: a bright ring and a dark ball in it.
    for x in [-1.0, 1.0] {
        for (r, off, color) in [
            (0.016, 0.060, Vec3::new(1.0, 0.55, 0.25)),
            (0.010, 0.063, Vec3::splat(0.05)),
        ] {
            let c = Vec3::new(off * x, 0.085, -0.36);
            let ring = (0..6).map(|k| {
                let a = k as f32 / 6.0 * TAU;
                (c + Vec3::new(0.0, a.sin(), a.cos()) * r, Vec3::X * x)
            });
            m.round(ring, color);
        }
    }
    let tail = [
        Vec3::new(-0.03, 0.03, 0.22),
        Vec3::new(0.03, 0.03, 0.22),
        Vec3::new(0.085, 0.03, 0.50),
        Vec3::new(0.0, 0.035, 0.53),
        Vec3::new(-0.085, 0.03, 0.50),
    ];
    m.face(&tail, 0.6);
    m.model()
}

/// Two red legs with their feet flat on the stones, for a bird one unit long whose middle is at the height it stands.
fn legs() -> Model {
    let mut m = Mesh::default();
    let foot = -STANDS / PIGEON;
    for x in [-0.045, 0.045] {
        let v = |dx: f32, y: f32, z: f32| Vec3::new(x + dx, y, z);
        for (a, b) in [(0.012, 0.0), (0.0, 0.012)] {
            m.face(
                &[v(-a, -0.05, -b), v(a, -0.05, b), v(a, foot, b), v(-a, foot, -b)],
                1.0,
            );
        }
        m.face(
            &[
                v(-0.035, foot + 0.01, -0.07),
                v(0.035, foot + 0.01, -0.07),
                v(0.0, foot + 0.01, 0.05),
            ],
            1.0,
        );
    }
    m.model()
}

/// The right wing from shoulder to wrist, and from there to the fingered tip.
fn wing(outer: bool) -> Model {
    let mut m = Mesh::default();
    let v = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    if outer {
        m.face(
            &[v(0.0, -0.07), v(0.0, 0.22), v(0.14, 0.23), v(0.18, -0.06)],
            0.75,
        );
        for (x0, x1, front, tip) in [
            (0.18, 0.56, -0.05, 0.02),
            (0.16, 0.54, 0.02, 0.11),
            (0.14, 0.46, 0.09, 0.20),
            (0.10, 0.34, 0.15, 0.27),
        ] {
            m.face(
                &[
                    v(x0 - 0.05, front),
                    v(x0 - 0.05, front + 0.08),
                    v(x1, tip + 0.025),
                    v(x1, tip),
                ],
                0.50,
            );
        }
    } else {
        let edge = [
            (-0.05, 0.05),
            (-0.04, 0.14),
            (0.02, 0.21),
            (ARM, 0.22),
            (ARM, -0.07),
            (ARM * 0.5, -0.09),
            (0.04, -0.06),
            (-0.03, -0.01),
        ];
        m.face(&edge.map(|(x, z)| v(x, z)), 0.88);
        // Two dark bars across the coverts, on both sides of the wing.
        for (z, up) in [(0.08, 0.010), (0.15, 0.010), (0.08, -0.010), (0.15, -0.010)] {
            let bar = [
                v(-0.02, z),
                v(-0.02, z + 0.03),
                v(ARM - 0.03, z + 0.03),
                v(ARM - 0.03, z),
            ];
            m.face(&bar.map(|p| p + Vec3::Y * up), 0.22);
        }
    }
    m.model()
}

pub struct Birds {
    /// Over which point the rooks go round, if the place has a sky.
    home: Option<Vec3>,
    pigeons: Vec<Pigeon>,
    /// Bodies, arms, hands and legs.
    batches: Vec<usize>,
    time: f32,
}

impl Birds {
    /// Lets the birds into a place under the open sky. The batches are the caller's to free when the place is left.
    pub fn new(r: &mut Renderer, scene: &str) -> Self {
        let market = scene.contains("crownmarket");
        let home = if market {
            Vec3::new(-2.0, 16.0, -42.0)
        } else {
            Vec3::new(0.0, 27.0, -22.0)
        };
        let mut birds = Birds {
            home: Some(home),
            pigeons: if market {
                (0..FEEDING.len()).map(Pigeon::new).collect()
            } else {
                vec![]
            },
            batches: vec![],
            time: 40.0,
        };
        let parts = birds.parts();
        for (model, instances) in [body(), wing(false), wing(true), legs()].iter().zip(parts) {
            if instances.is_empty() {
                continue;
            }
            let id = r.add_model(model);
            birds.batches.push(r.add_batch(id, instances, false));
        }
        birds
    }

    pub fn batches(&self) -> &[usize] {
        &self.batches
    }

    /// `walkers` are the feet of everyone who might tread on a pigeon.
    pub fn update(&mut self, r: &mut Renderer, dt: f32, walkers: &[Vec3], daylight: bool) {
        self.time += dt;
        self.pigeons.iter_mut().for_each(|p| p.update(dt, walkers));
        for (batch, instances) in self.batches.iter().zip(self.parts()) {
            r.place(*batch, &instances);
            // They roost at night.
            r.batches[*batch].visible = daylight;
        }
    }

    fn parts(&self) -> [Vec<Instance>; 4] {
        let mut parts = [vec![], vec![], vec![], vec![]];
        let rooks = self.home.iter().flat_map(|home| {
            (0..ROOKS).map(|n| {
                (
                    rook(n, *home, self.time),
                    0.52 + 0.08 * chance(n as u32 + 50),
                    ROOK,
                )
            })
        });
        let pigeons = self.pigeons.iter().map(|p| {
            let grey = Vec3::new(0.17, 0.19, 0.23) * (0.75 + 0.6 * p.own);
            let coat = if p.own > 0.82 {
                Vec3::new(0.24, 0.17, 0.13)
            } else {
                grey
            };
            (p.pose(), PIGEON, coat)
        });
        for (pose, size, tint) in rooks.chain(pigeons) {
            let (body, arms, hands) = placed(pose, size, tint);
            parts[0].push(body);
            parts[1].extend(arms);
            parts[2].extend(hands);
        }
        for p in &self.pigeons {
            // In the air they are tucked away.
            let size = if p.on_the_wing() { 0.0 } else { PIGEON };
            let at = p.at + Vec3::Y * STANDS;
            parts[3].push(Instance {
                transform: Mat4::from_scale_rotation_translation(
                    Vec3::splat(size),
                    Quat::from_rotation_y(p.yaw),
                    at,
                ),
                tint: Vec4::new(0.36, 0.06, 0.05, OWN),
            });
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooks_fly_forward_at_a_rooks_pace_and_beat_their_wings() {
        for n in 0..ROOKS {
            let mut beats = 0;
            for i in 0..600 {
                let t = i as f32 / 30.0;
                let (a, b) = (rook(n, Vec3::ZERO, t), rook(n, Vec3::ZERO, t + 1.0 / 30.0));
                let speed = a.at.distance(b.at) * 30.0;
                assert!((4.5..14.0).contains(&speed), "rook {n} at {t}: {speed} m/s");
                let ahead = a.turn * Vec3::NEG_Z;
                assert!(
                    ahead.dot((b.at - a.at).normalize()) > 0.85,
                    "rook {n} flies sideways at {t}"
                );
                beats += (a.arm < 0.0 && b.arm >= 0.0) as u32;
            }
            assert!(beats > 5, "rook {n} hardly beats its wings: {beats}");
        }
    }

    #[test]
    fn a_pigeon_flies_from_the_player_and_settles_elsewhere() {
        let mut p = Pigeon::new(0);
        let start = p.at;
        let nobody = [Vec3::new(50.0, -1.2, 0.0)];
        (0..90).for_each(|_| p.update(1.0 / 30.0, &nobody));
        assert!(
            !p.on_the_wing() && p.at.distance(start) < 1.5,
            "it feeds in peace"
        );
        let player = [p.at + Vec3::X];
        let mut top = p.at.y;
        for _ in 0..300 {
            p.update(1.0 / 30.0, &player);
            top = top.max(p.at.y);
        }
        assert!(top > 1.5, "it rose only to {top}");
        assert!(
            !p.on_the_wing() && p.at.distance(player[0]) > SHY,
            "it settled at {}",
            p.at
        );
        assert!((p.at.y - start.y).abs() < 0.01);
    }
}
