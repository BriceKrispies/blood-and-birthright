use crate::{ItemId, PersonId};
use serde::{Deserialize, Serialize};

/// What a person, player or not, can try to do. The same rules validate everyone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Action {
    TakeOfferedItem { item: ItemId, from: PersonId },
    DeclineOffer { item: ItemId, from: PersonId },
    ReadItem { item: ItemId },
}

/// Why an action is not possible. The interface shows this text on a disabled control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    NotTogether,
    NotOffered,
    NotHeld,
    Dead,
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Refusal::NotTogether => "You are not in the same place.",
            Refusal::NotOffered => "It is not being offered to you.",
            Refusal::NotHeld => "You do not have it.",
            Refusal::Dead => "The dead cannot act.",
        })
    }
}
