//! How the bridge head is dressed for the charter and for each way it can end: who stands where, the table, the
//! toll barrier, the colours flown, and where the picture is taken from.
use crate::asset::{Material, Model, Primitive, Surface, Vertex};
use crate::render::Camera;
use bb_sim::world::succession::{CharterStatus, Ending, Phase};
use bb_sim::{PersonId, Spot, World};
use glam::Vec3;
use std::f32::consts::PI;

/// The middle of the table at which the charter is sealed, in front of the booth.
pub const TABLE: Vec3 = Vec3::new(0.2, 0.0, 2.6);
/// Where Hugh sits down to it, facing the bridge.
pub const HOUSE: (Vec3, f32) = (Vec3::new(0.2, 0.0, 3.9), 0.0);

/// The places at the table, all facing Hugh across it: Holt, whoever brought the news, the witnesses behind them.
fn table_place(n: usize) -> (Vec3, f32) {
    let (x, z) = match n {
        0 => (-0.6, 1.65),
        1 => (0.85, 1.65),
        _ => {
            let i = n - 2;
            let x = [-1.45, 1.75, 0.1, -0.95, 1.3, -1.9, 2.2, 0.45, -0.3][i % 9];
            (x, if i < 2 { 1.7 } else { 0.8 })
        }
    };
    (Vec3::new(x, 0.0, z), PI)
}

/// Someone speaking across the table: from further off than a talk, so that the table is in the picture.
pub fn across(at: Vec3, yaw: f32, aspect: f32) -> Camera {
    let front = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let side = Vec3::new(front.z, 0.0, -front.x);
    let face = at + Vec3::Y * 1.45;
    let eye = face + front * 4.1 + side * 0.5 + Vec3::Y * 1.15;
    crate::staging::aside(eye, face, crate::staging::FOV, aspect, 0.38)
}

/// Where an ending is seen from and what it looks at, and where Hugh stands in it.
pub struct View {
    pub eye: Vec3,
    pub subject: Vec3,
    pub house: (Vec3, f32),
}

fn toward(from: Vec3, to: Vec3) -> f32 {
    let d = to - from;
    (-d.x).atan2(-d.z)
}

pub fn view(ending: Ending) -> View {
    let v = |eye: [f32; 3], subject: [f32; 3], house: [f32; 3], looks: [f32; 3]| {
        let house = Vec3::from(house);
        View {
            eye: eye.into(),
            subject: subject.into(),
            house: (house, toward(house, looks.into())),
        }
    };
    match ending {
        Ending::LedgerKept => v(
            [4.6, 2.3, 8.4],
            [-0.6, 1.2, 1.2],
            [0.9, 0.0, 3.4],
            [-2.0, 0.0, -1.0],
        ),
        Ending::BridgeBought => v(
            [3.4, 2.1, 8.0],
            [-2.0, 1.4, 2.0],
            [-1.4, 0.0, 3.6],
            [-4.0, 0.0, 2.4],
        ),
        Ending::HoltCharter => v(
            [6.2, 3.0, 8.6],
            [-1.4, 1.2, 0.6],
            [1.9, 0.0, 4.4],
            [-3.0, 0.0, 2.6],
        ),
        Ending::LongOpposition => v(
            [7.4, 3.9, 11.4],
            [-0.8, 1.0, -0.6],
            [3.0, 0.0, 6.0],
            [0.0, 0.0, 0.0],
        ),
        Ending::SharedBridge => v(
            [2.9, 2.2, 7.4],
            [-0.2, 1.1, 2.1],
            [0.4, 0.0, 3.8],
            [0.0, 0.0, 0.0],
        ),
        Ending::FreeBridge => v(
            [2.2, 2.7, 7.0],
            [0.0, 1.3, -7.0],
            [1.0, 0.0, 3.0],
            [0.0, 0.0, -12.0],
        ),
    }
}

/// The `n`th person to be seen in an ending.
fn ending_place(ending: Ending, n: usize) -> (Vec3, f32) {
    let spots: &[[f32; 2]] = match ending {
        // A count at the open booth, a guard at the bar.
        Ending::LedgerKept => &[
            [-0.4, 2.0],
            [-1.7, 3.0],
            [-2.4, 1.6],
            [-2.2, 4.0],
            [2.2, 0.8],
            [-2.6, 2.6],
            [0.6, -1.2],
        ],
        // The house and its friends at its own booth.
        Ending::BridgeBought => &[
            [-2.3, 2.4],
            [-1.6, 1.4],
            [-2.7, 1.0],
            [-2.6, 3.7],
            [-1.0, 0.4],
            [0.6, -0.8],
            [1.4, -2.4],
        ],
        // Carts waiting to pay.
        Ending::HoltCharter => &[
            [-2.5, 2.6],
            [0.8, 2.6],
            [-0.6, -1.4],
            [0.5, -2.8],
            [-0.4, -4.3],
            [0.7, -5.7],
            [-0.5, -7.1],
        ],
        Ending::LongOpposition => &[
            [-2.5, 2.6],
            [-1.6, 1.2],
            [1.8, 4.8],
            [-0.4, -1.6],
            [0.6, -3.2],
            [-0.5, -5.0],
        ],
        // Both books on one table.
        Ending::SharedBridge => &[
            [-1.45, 2.6],
            [1.85, 2.6],
            [-0.35, 1.65],
            [0.95, 1.65],
            [-2.4, 0.8],
            [2.4, 0.6],
            [-1.2, -0.8],
        ],
        // Everyone crossing and nobody stopped.
        Ending::FreeBridge => &[
            [-1.5, 1.0],
            [-2.4, 2.4],
            [1.9, -0.4],
            [-0.9, -2.6],
            [0.8, -4.2],
            [-1.4, -6.4],
            [1.3, -8.6],
            [-0.3, -10.8],
            [-1.6, -13.4],
            [1.1, -15.8],
            [-0.6, -19.0],
        ],
    };
    let [x, z] = spots[n % spots.len()];
    let at = Vec3::new(x, 0.0, z);
    let crossing = ending == Ending::FreeBridge && n > 1;
    let yaw = match ending {
        // Those crossing walk, some each way.
        _ if crossing => {
            if n.is_multiple_of(2) {
                0.3
            } else {
                PI - 0.3
            }
        }
        Ending::SharedBridge if n < 4 => toward(at, TABLE),
        _ => toward(at, view(ending).eye) + if n.is_multiple_of(2) { 0.45 } else { -0.35 },
    };
    (at, yaw)
}

/// Whether the table is set: Hugh is at the booth with the claim heard.
fn sitting(w: &World) -> bool {
    w.phase() == Phase::Heir
        && w.charter.status == CharterStatus::Disputed
        && w.player_spot == Spot::Tollhouse
        && w.claim_heard()
}

/// Where the nth of those gathered stands, and which way they face.
type Places = Box<dyn Fn(usize) -> (Vec3, f32)>;

/// Who stands at the bridge head by arrangement and where, once the table is set or the charter sealed.
pub fn gathered(w: &World) -> Option<Vec<(PersonId, Vec3, f32)>> {
    let (who, place): (Vec<PersonId>, Places) = match w.ending {
        Some(end) => (w.gathering(), Box::new(move |n| ending_place(end, n))),
        None if sitting(w) => (w.table(), Box::new(table_place)),
        None => return None,
    };
    Some(
        who.into_iter()
            .enumerate()
            .map(|(n, who)| {
                let (at, yaw) = place(n);
                (who, at, yaw)
            })
            .collect(),
    )
}

/// One of the things set out at the bridge head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Table,
    Barrier,
    Crown,
    Vale,
    Holt,
    Rolf,
    Guild,
    Bunting,
}

pub const PIECES: [Piece; 8] = [
    Piece::Table,
    Piece::Barrier,
    Piece::Crown,
    Piece::Vale,
    Piece::Holt,
    Piece::Rolf,
    Piece::Guild,
    Piece::Bunting,
];

/// What stands there now.
pub fn shown(w: &World) -> &'static [Piece] {
    use Piece::*;
    match w.ending {
        Some(Ending::LedgerKept) => &[Barrier, Crown, Table],
        Some(Ending::BridgeBought) => &[Barrier, Vale],
        Some(Ending::HoltCharter) => &[Barrier, Holt],
        Some(Ending::LongOpposition) => &[Barrier, Holt, Rolf],
        Some(Ending::SharedBridge) => &[Table, Vale, Guild],
        Some(Ending::FreeBridge) => &[Bunting],
        None if sitting(w) => &[Table],
        None => &[],
    }
}

/// Boxes gathered by colour.
#[derive(Default)]
struct Boxes(Vec<([f32; 3], Vec<Vertex>, Vec<u32>)>);

impl Boxes {
    fn add(&mut self, color: [f32; 3], centre: Vec3, size: Vec3) {
        let i = self.0.iter().position(|p| p.0 == color).unwrap_or_else(|| {
            self.0.push((color, Vec::new(), Vec::new()));
            self.0.len() - 1
        });
        let (_, vertices, indices) = &mut self.0[i];
        let h = size * 0.5;
        for normal in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
            let u = if normal.y == 0.0 {
                Vec3::Y.cross(normal)
            } else {
                Vec3::X
            };
            let v = normal.cross(u);
            let base = vertices.len() as u32;
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                vertices.push(Vertex {
                    position: (centre + (normal + u * a + v * b) * h).into(),
                    normal: normal.into(),
                    tangent: [u.x, u.y, u.z, 1.0],
                    uv: [0.0, 0.0],
                    color: [255, 255, 255, 0],
                    joints: [0; 4],
                    weights: [0; 4],
                });
            }
            indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
        }
    }

    fn model(self) -> Model {
        let mut min = Vec3::splat(f32::MAX);
        let mut max = Vec3::splat(f32::MIN);
        let mut materials = Vec::new();
        let mut primitives = Vec::new();
        for (color, vertices, indices) in self.0 {
            for v in &vertices {
                min = min.min(v.position.into());
                max = max.max(v.position.into());
            }
            primitives.push(Primitive {
                vertices,
                indices,
                material: materials.len(),
                skinned: false,
                morphs: Vec::new(),
                morph_names: Vec::new(),
            });
            materials.push(Material {
                name: "dressing".into(),
                base: [color[0], color[1], color[2], 1.0],
                emissive: [0.0; 3],
                metallic: 0.0,
                roughness: 0.85,
                cutoff: 0.0,
                double_sided: false,
                surface: Surface::Solid,
                albedo: None,
                normal: None,
                metal_rough: None,
            });
        }
        Model {
            images: Vec::new(),
            materials,
            primitives,
            nodes: Vec::new(),
            joints: Vec::new(),
            clips: Vec::new(),
            min,
            max,
        }
    }
}

const OAK: [f32; 3] = [0.09, 0.045, 0.018];
const PAPER: [f32; 3] = [0.6, 0.48, 0.28];
const INK: [f32; 3] = [0.02, 0.015, 0.012];
const RED: [f32; 3] = [0.35, 0.015, 0.008];
const WHITE: [f32; 3] = [0.65, 0.58, 0.44];
const GOLD: [f32; 3] = [0.55, 0.3, 0.03];

/// A pair of standards at the head of the bridge: the cloth, and the colour of its border and badge.
fn standards(cloth: [f32; 3], trim: [f32; 3], side: f32) -> Boxes {
    let mut b = Boxes::default();
    for x in [-2.55 - side, 2.55 + side] {
        let z = -0.9 - side;
        b.add(OAK, Vec3::new(x, 1.7, z), Vec3::new(0.1, 3.4, 0.1));
        b.add(OAK, Vec3::new(x, 3.35, z + 0.06), Vec3::new(0.8, 0.07, 0.07));
        b.add(cloth, Vec3::new(x, 2.55, z + 0.09), Vec3::new(0.7, 1.5, 0.03));
        b.add(trim, Vec3::new(x, 2.55, z + 0.11), Vec3::new(0.3, 0.3, 0.02));
        b.add(trim, Vec3::new(x, 1.84, z + 0.11), Vec3::new(0.7, 0.08, 0.02));
        b.add(trim, Vec3::new(x, 3.47, z), Vec3::new(0.16, 0.16, 0.16));
    }
    b
}

pub fn model(piece: Piece) -> Model {
    let mut b = Boxes::default();
    match piece {
        Piece::Table => {
            let t = TABLE;
            b.add(OAK, t + Vec3::Y * 0.8, Vec3::new(2.2, 0.08, 0.85));
            for (x, z) in [(-0.98, -0.32), (0.98, -0.32), (-0.98, 0.32), (0.98, 0.32)] {
                b.add(OAK, t + Vec3::new(x, 0.38, z), Vec3::new(0.09, 0.76, 0.09));
            }
            b.add(
                PAPER,
                t + Vec3::new(-0.15, 0.847, 0.08),
                Vec3::new(0.5, 0.012, 0.36),
            );
            for i in 0..4 {
                let z = -0.01 + 0.055 * i as f32;
                b.add(INK, t + Vec3::new(-0.15, 0.855, z), Vec3::new(0.36, 0.004, 0.012));
            }
            b.add(RED, t + Vec3::new(0.02, 0.86, 0.22), Vec3::new(0.07, 0.02, 0.07));
            b.add(INK, t + Vec3::new(0.32, 0.88, 0.05), Vec3::new(0.07, 0.09, 0.07));
            b.add(
                RED,
                t + Vec3::new(-0.72, 0.87, -0.05),
                Vec3::new(0.26, 0.07, 0.34),
            );
        }
        Piece::Barrier => {
            // A trestle across half the road; the carts must stop at it.
            for x in [-1.9, 0.9] {
                b.add(OAK, Vec3::new(x, 0.5, -0.2), Vec3::new(0.12, 1.0, 0.12));
                b.add(OAK, Vec3::new(x, 0.05, -0.2), Vec3::new(0.16, 0.1, 0.6));
            }
            for i in 0..8 {
                let color = if i % 2 == 0 { RED } else { WHITE };
                let x = -1.9 + 0.35 * i as f32 + 0.175;
                b.add(color, Vec3::new(x, 0.95, -0.2), Vec3::new(0.35, 0.13, 0.09));
            }
        }
        Piece::Crown => b = standards(RED, GOLD, 0.0),
        Piece::Vale => b = standards([0.006, 0.02, 0.09], WHITE, 0.0),
        Piece::Holt => b = standards([0.22, 0.11, 0.008], INK, 0.0),
        Piece::Rolf => b = standards([0.09, 0.004, 0.004], INK, 0.75),
        Piece::Guild => b = standards([0.012, 0.09, 0.035], GOLD, 0.75),
        Piece::Bunting => {
            for z in [-0.6, -7.0, -14.0] {
                for x in [-2.7, 2.7] {
                    b.add(OAK, Vec3::new(x, 1.6, z), Vec3::new(0.09, 3.2, 0.09));
                }
                b.add(OAK, Vec3::new(0.0, 3.15, z), Vec3::new(5.4, 0.025, 0.025));
                for i in 0..12 {
                    let x = -2.45 + 0.445 * i as f32;
                    let color = [RED, WHITE, GOLD, [0.006, 0.02, 0.09]][i % 4];
                    b.add(color, Vec3::new(x, 2.98, z), Vec3::new(0.2, 0.3, 0.02));
                }
            }
        }
    }
    b.model()
}

/// The camera that takes an ending's picture, keeping what it shows clear of the page beside it.
pub fn camera(ending: Ending, aspect: f32) -> Camera {
    let v = view(ending);
    crate::staging::aside(v.eye, v.subject, crate::staging::FOV, aspect, 0.0)
}
