//! Rooms inside the five holdings, and the time it takes to move between them. Minutes are whole.
use crate::PlaceId;
use crate::ids::place;
use serde::{Deserialize, Serialize};

/// A room or outdoor spot where people stand and where things happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Spot {
    Arcade,
    Market,
    Guildhall,
    CouncilChamber,
    Cathedral,
    RiverStairs,
    Lanes,
    Mill,
    Keep,
    Archive,
    Tollhouse,
    FerryLanding,
    Crossing,
    Cottages,
    GrainStores,
    Farms,
    Village,
    TimberYard,
    Chapel,
}

impl Spot {
    pub fn place(self) -> PlaceId {
        use Spot::*;
        match self {
            Arcade | Market | Guildhall | CouncilChamber | Cathedral | RiverStairs | Lanes | Mill => {
                place::CROWNMARKET
            }
            Keep | Archive => place::VALE_KEEP,
            Tollhouse | FerryLanding | Crossing | Cottages => place::HERON_BRIDGE,
            GrainStores | Farms => place::GOLDACRE,
            Village | TimberYard | Chapel => place::OAKWOOD,
        }
    }

    pub fn name(self) -> &'static str {
        use Spot::*;
        match self {
            Arcade => "the arcade",
            Market => "the market square",
            Guildhall => "the guildhall",
            CouncilChamber => "the council chamber",
            Cathedral => "the cathedral",
            RiverStairs => "the river stairs",
            Lanes => "the lanes",
            Mill => "the Crownmarket mill",
            Keep => "Vale Keep",
            Archive => "the keep archive",
            Tollhouse => "the tollhouse",
            FerryLanding => "the ferry landing",
            Crossing => "the bridge crossing",
            Cottages => "the bridge cottages",
            GrainStores => "the grain stores",
            Farms => "the tenant farms",
            Village => "Oakwood village",
            TimberYard => "the timber yard",
            Chapel => "Oakwood chapel",
        }
    }
}

/// Riding time between holdings in minutes, indexed by place number minus one.
const RIDE: [[i64; 5]; 5] = [
    [0, 20, 45, 90, 120],
    [20, 0, 60, 60, 75],
    [45, 60, 0, 90, 110],
    [90, 60, 90, 0, 40],
    [120, 75, 110, 40, 0],
];

fn index(p: PlaceId) -> usize {
    p.0 as usize - 1
}

/// Minutes to walk or ride from one spot to another.
pub fn travel_minutes(from: Spot, to: Spot) -> i64 {
    if from == to {
        0
    } else if from.place() == to.place() {
        5
    } else {
        RIDE[index(from.place())][index(to.place())]
    }
}

/// Minutes for word to reach someone at another holding. Someone at the same holding hears within half an hour.
pub fn news_minutes(from: PlaceId, to: PlaceId) -> i64 {
    if from == to {
        30
    } else {
        RIDE[index(from)][index(to)]
    }
}

/// The house where people of a holding sleep.
pub fn home_spot(p: PlaceId) -> Spot {
    match p {
        place::CROWNMARKET => Spot::Lanes,
        place::VALE_KEEP => Spot::Keep,
        place::HERON_BRIDGE => Spot::Cottages,
        place::GOLDACRE => Spot::Farms,
        _ => Spot::Village,
    }
}
