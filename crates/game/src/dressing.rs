//! How the bridge head is dressed for the charter and for each way it can end: who stands where, the table, the
//! toll barrier, the colours flown, and where the picture is taken from.
use crate::asset::Model;
use crate::render::Camera;
use bb_sim::world::succession::{CharterStatus, Ending, Phase};
use bb_sim::{PersonId, Spot, World};
use glam::Vec3;
use std::f32::consts::PI;

/// The middle of the table at which the charter is sealed, in front of the booth.
pub const TABLE: Vec3 = Vec3::new(0.2, 0.0, 2.6);
/// Where Hugh stands to it: at the near corner, turned to those across, so that the charter lies in view.
pub const HOUSE: (Vec3, f32) = (Vec3::new(-1.25, 0.0, 3.55), -0.75);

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

/// The table with the charter on it, while the house weighs which seal to set.
pub fn over_the_table(aspect: f32) -> Camera {
    let eye = TABLE + Vec3::new(1.2, 2.65, 4.3);
    crate::staging::aside(
        eye,
        TABLE + Vec3::new(-0.2, 1.0, 0.0),
        crate::staging::FOV,
        aspect,
        0.1,
    )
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

/// What stands there now. The table of the sitting is set out only while it is sat at, so that it is not in
/// the way of whoever walks up.
pub fn shown(w: &World, at_table: bool) -> &'static [Piece] {
    use Piece::*;
    match w.ending {
        Some(Ending::LedgerKept) => &[Barrier, Crown, Table],
        Some(Ending::BridgeBought) => &[Barrier, Vale],
        Some(Ending::HoltCharter) => &[Barrier, Holt],
        Some(Ending::LongOpposition) => &[Barrier, Holt, Rolf],
        Some(Ending::SharedBridge) => &[Table, Vale, Guild],
        Some(Ending::FreeBridge) => &[Bunting],
        None if at_table && sitting(w) => &[Table],
        None => &[],
    }
}

/// A piece as it was modelled: by `tools/blender/environment/dressing.py`, which knows where each one stands.
pub fn model(piece: Piece) -> Model {
    let file: &[u8] = match piece {
        Piece::Table => include_bytes!("dressing/table.glb"),
        Piece::Barrier => include_bytes!("dressing/barrier.glb"),
        Piece::Crown => include_bytes!("dressing/crown.glb"),
        Piece::Vale => include_bytes!("dressing/vale.glb"),
        Piece::Holt => include_bytes!("dressing/holt.glb"),
        Piece::Rolf => include_bytes!("dressing/rolf.glb"),
        Piece::Guild => include_bytes!("dressing/guild.glb"),
        Piece::Bunting => include_bytes!("dressing/bunting.glb"),
    };
    Model::parse(file).expect("a piece built into the program")
}

/// The camera that takes an ending's picture, keeping what it shows clear of the page beside it.
pub fn camera(ending: Ending, aspect: f32) -> Camera {
    let v = view(ending);
    crate::staging::aside(v.eye, v.subject, crate::staging::FOV, aspect, 0.0)
}
