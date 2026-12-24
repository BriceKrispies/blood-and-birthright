//! Authored text and layout that the simulation does not carry yet.
//!
//! Everything about people's states, places' incomes, letters received and events comes from
//! `bb_sim::World`. The items here are presentation only: names of places, map positions, the
//! family layout, offices, the house motto and the text of Ysabel's letter. When the simulation
//! grows these fields they should move there, and this file should shrink.
use bb_sim::ids::{person::*, place};
use bb_sim::{PersonId, PlaceId};
use glam::Vec2;

pub const MOTTO: &str = "Still Waters, Steady Wings";

pub fn place_name(p: PlaceId) -> &'static str {
    match p {
        x if x == place::CROWNMARKET => "Crownmarket",
        x if x == place::VALE_KEEP => "Vale Keep",
        x if x == place::HERON_BRIDGE => "Heron Bridge",
        x if x == place::GOLDACRE => "Goldacre",
        x if x == place::OAKWOOD => "Oakwood",
        _ => "Unknown holding",
    }
}

/// Where a holding sits on the illustrated map, as fractions of the map's width and height.
pub fn place_at(p: PlaceId) -> Vec2 {
    match p {
        x if x == place::VALE_KEEP => Vec2::new(0.19, 0.30),
        x if x == place::GOLDACRE => Vec2::new(0.77, 0.31),
        x if x == place::HERON_BRIDGE => Vec2::new(0.47, 0.54),
        x if x == place::OAKWOOD => Vec2::new(0.18, 0.76),
        _ => Vec2::new(0.77, 0.77),
    }
}

pub const HOLDINGS: [PlaceId; 5] = [
    place::CROWNMARKET,
    place::VALE_KEEP,
    place::HERON_BRIDGE,
    place::GOLDACRE,
    place::OAKWOOD,
];

/// The role a person holds, seen by whoever now heads the house.
pub fn role(p: PersonId, player: PersonId) -> &'static str {
    if player == HUGH_VALE {
        match p {
            x if x == HUGH_VALE => return "Head of House Vale",
            x if x == EDRIC => return "Your late father",
            x if x == ELINOR => return "Your mother",
            x if x == YSABEL => return "Your aunt",
            x if x == MAUD => return "Your grandmother",
            x if x == ALDREN => return "Your grandfather",
            _ => {}
        }
    }
    match p {
        x if x == EDRIC => "Head of House Vale",
        x if x == YSABEL => "Sister",
        x if x == MAUD => "Mother",
        x if x == ALDREN => "Late father",
        x if x == ELINOR => "Wife",
        x if x == HUGH_VALE => "Heir",
        x if x == BERAN => "Treasurer",
        x if x == OREN => "Bishop",
        x if x == SIR_HUGH => "Knight of the Council",
        x if x == ROLF => "Lord of the Marches",
        x if x == AGNES => "Lady of the Court",
        _ => "Councillor",
    }
}

/// Family connections for the Dynasty tree, in layout units (one unit is one card width).
pub struct Node {
    pub who: PersonId,
    pub at: Vec2,
}

/// Generations are 1.6 units apart; a child of a couple sits under the couple's midpoint when it is alone.
pub const TREE: [Node; 6] = [
    Node {
        who: ALDREN,
        at: Vec2::new(0.0, 0.0),
    },
    Node {
        who: MAUD,
        at: Vec2::new(2.0, 0.0),
    },
    Node {
        who: YSABEL,
        at: Vec2::new(-0.9, 1.6),
    },
    Node {
        who: EDRIC,
        at: Vec2::new(1.0, 1.6),
    },
    Node {
        who: ELINOR,
        at: Vec2::new(2.9, 1.6),
    },
    Node {
        who: HUGH_VALE,
        at: Vec2::new(1.95, 3.2),
    },
];

/// Marriages: a rule between the two spouses.
pub const SPOUSES: [(PersonId, PersonId); 2] = [(ALDREN, MAUD), (EDRIC, ELINOR)];
/// Parent to child, for the connectors. Children of a couple share a bus.
pub const CHILDREN: [(PersonId, PersonId); 2] = [(ALDREN, YSABEL), (ALDREN, EDRIC)];

/// Ysabel's letter, as it reads once it is opened. Presentation text for the Journal.
pub const LETTER_TEXT: [&str; 4] = [
    "Brother,",
    "I found Father's toll ledger. For every ten silver pieces collected at Heron Bridge, only six reached our treasury. Beran signed every page.",
    "The ferryman has the other book. Speak to him before the vote.",
    "Ysabel",
];

pub const HEARTH_LINES: [&str; 2] = [
    "Brother, before you promise Beran anything, read what I found.",
    "I have something you must see before the vote.",
];
