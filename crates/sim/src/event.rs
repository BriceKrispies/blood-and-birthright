use crate::{ItemId, PersonId, PlaceId, Time};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EventId(pub u32);

/// Something that happened. Append variants at the end and never change what an old one means.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EventKind {
    Funeral {
        of: PersonId,
    },
    /// A price was named for a vote. It is a request, not an agreement.
    DemandMade {
        by: PersonId,
    },
    VoteCalled {
        at: Time,
    },
    LetterOffered {
        item: ItemId,
        to: PersonId,
    },
    LetterDeclined {
        item: ItemId,
        by: PersonId,
    },
    ItemGiven {
        item: ItemId,
        from: PersonId,
        to: PersonId,
    },
    LetterRead {
        item: ItemId,
        by: PersonId,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub id: EventId,
    pub at: Time,
    pub place: PlaceId,
    pub kind: EventKind,
    pub actors: Vec<PersonId>,
    /// Earlier events that brought this one about.
    pub causes: Vec<EventId>,
    /// Everyone who knows of it: witnesses at first, then those who were told.
    pub known_by: BTreeSet<PersonId>,
}
