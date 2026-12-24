//! What a person, player or not, can try to do. The same rules validate everyone.
use crate::geo::Spot;
use crate::world::council::CouncilMove;
use crate::world::dialogue::Topic;
use crate::world::electors::Office;
use crate::world::promises::{Pledge, Term};
use crate::world::succession::{CharterOption, DecisionId, Milestone};
use crate::world::toll::{Response, Subject};
use crate::{ItemId, PersonId, Time};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Action {
    TakeOfferedItem {
        item: ItemId,
        from: PersonId,
    },
    DeclineOffer {
        item: ItemId,
        from: PersonId,
    },
    ReadItem {
        item: ItemId,
    },
    /// Walk or ride to a spot. Costs the travel time.
    Travel {
        to: Spot,
    },
    /// Wait in place until a given time. Scheduled happenings on the way still happen.
    WaitUntil {
        at: Time,
    },
    /// A conversation, a quarter of an hour. Its topic is recorded for both people.
    Talk {
        with: PersonId,
        topic: Topic,
    },
    Persuade {
        who: PersonId,
        topic: Topic,
    },
    /// Take an object from whoever holds it, on the terms that holder accepts.
    Obtain {
        item: ItemId,
    },
    Inspect {
        item: ItemId,
    },
    /// Set two inspected objects side by side. They establish a link only if they really connect.
    Compare {
        a: ItemId,
        b: ItemId,
    },
    /// Show something to a person at the same place. Presenting to the auditor counts as an audit.
    Present {
        item: ItemId,
        to: PersonId,
    },
    Conceal {
        item: ItemId,
    },
    Accuse {
        subject: Subject,
    },
    /// Beran's own answer. He chooses it himself; the player cannot.
    Respond {
        response: Response,
    },
    /// One step of the council sitting. See [`crate::world::council::view`] for what can be done now.
    Council {
        step: CouncilMove,
    },
    /// Send a rider to ask someone to come, or to bring something.
    SendMessenger {
        to: PersonId,
        topic: Topic,
    },
    Promise {
        to: PersonId,
        term: Term,
    },
    Endow {
        what: Pledge,
    },
    EnactTolls {
        honest: bool,
    },
    /// An elector names another councillor to vote for them if they are absent.
    GiveProxy {
        to: PersonId,
    },
    Appoint {
        to: PersonId,
        office: Office,
    },
    AdvanceTo {
        to: Milestone,
    },
    Decide {
        id: DecisionId,
        option: u8,
    },
    ArrangeMarriage {
        a: PersonId,
        b: PersonId,
    },
    /// Put terms to the company before settling. Its master answers for himself.
    Negotiate {
        option: CharterOption,
    },
    SettleCharter {
        option: CharterOption,
    },
}

/// Why an action is not possible. The interface shows this text on a disabled control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    NotTogether,
    NotOffered,
    NotHeld,
    Dead,
    Requires(&'static str),
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::NotTogether => f.write_str("You are not in the same place."),
            Refusal::NotOffered => f.write_str("It is not being offered to you."),
            Refusal::NotHeld => f.write_str("You do not have it."),
            Refusal::Dead => f.write_str("The dead cannot act."),
            Refusal::Requires(text) => f.write_str(text),
        }
    }
}
