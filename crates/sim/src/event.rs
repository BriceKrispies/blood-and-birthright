//! What happened. Events are append-only: add variants at the end and never change what an old one means.
use crate::geo::Spot;
use crate::world::Stance;
use crate::world::council::{Answer, Theme};
use crate::world::dialogue::Topic;
use crate::world::electors::{Candidate, Office, Reason};
use crate::world::promises::{Pledge, PromiseId, Term};
use crate::world::succession::{CharterOption, DecisionId, Ending, Inheritance, Milestone};
use crate::world::toll::{Claim, Fact, Link, Response, Subject};
use crate::{ItemId, Money, PersonId, Time};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EventId(pub u32);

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
    Travelled {
        to: Spot,
    },
    Waited {
        until: Time,
    },
    Talked {
        with: PersonId,
        topic: Topic,
    },
    Persuaded {
        who: PersonId,
        topic: Topic,
    },
    Obtained {
        item: ItemId,
        from: PersonId,
        by: PersonId,
        fee: Money,
    },
    Inspected {
        item: ItemId,
        by: PersonId,
        fact: Fact,
    },
    Compared {
        a: ItemId,
        b: ItemId,
        by: PersonId,
        link: Option<Link>,
    },
    Presented {
        item: ItemId,
        by: PersonId,
        to: PersonId,
    },
    Concealed {
        item: ItemId,
        by: PersonId,
    },
    /// Private: the person has begun to suspect someone. Nothing is said in public.
    Suspected {
        subject: Subject,
    },
    Accused {
        by: PersonId,
        subject: Subject,
    },
    ClaimChanged {
        subject: Subject,
        claim: Claim,
    },
    Responded {
        by: PersonId,
        response: Response,
    },
    /// Something shown to the chamber.
    Addressed {
        by: PersonId,
        with: Option<ItemId>,
    },
    Promised {
        id: PromiseId,
        maker: PersonId,
        to: PersonId,
        term: Term,
        due: Time,
    },
    PromiseDue {
        id: PromiseId,
    },
    PromiseKept {
        id: PromiseId,
    },
    PromiseBroken {
        id: PromiseId,
    },
    PromiseRevisited {
        id: PromiseId,
        by: PersonId,
    },
    Endowed {
        by: PersonId,
        what: Pledge,
        gold: Money,
        measures: i32,
    },
    TollsEnacted {
        by: PersonId,
        honest: bool,
    },
    ShipmentDelayed {
        after: EventId,
    },
    MillerComplained {
        cause: EventId,
    },
    Famine {
        measures: i32,
    },
    Appointed {
        by: PersonId,
        to: PersonId,
        office: Office,
    },
    ProxyGiven {
        by: PersonId,
        to: PersonId,
    },
    VoteCast {
        by: PersonId,
        candidate: Candidate,
        proxy_of: Option<PersonId>,
        reasons: Vec<Reason>,
    },
    Absent {
        who: PersonId,
    },
    CouncilResult {
        elected: Option<Candidate>,
        edric: usize,
        rolf: usize,
        attempt: u8,
    },
    /// An elector declares, in public, where they now stand.
    MindChanged {
        who: PersonId,
        to: Stance,
        because: String,
    },
    Milestone {
        which: Milestone,
    },
    Census {
        year: i32,
        deaths: u16,
    },
    Married {
        a: PersonId,
        b: PersonId,
        dowry: Money,
    },
    DecisionOpened {
        id: DecisionId,
    },
    DecisionMade {
        id: DecisionId,
        option: u8,
    },
    DecisionLapsed {
        id: DecisionId,
    },
    Death {
        of: PersonId,
    },
    OfficeLapsed {
        was: PersonId,
    },
    Inherited {
        from: PersonId,
        to: PersonId,
        what: Inheritance,
    },
    CharterSettled {
        by: PersonId,
        option: CharterOption,
    },
    Ended {
        ending: Ending,
    },
    /// An elector sends word that Rolf has offered them an office, and what would answer it.
    Approached {
        who: PersonId,
        office: Office,
        /// The house already holds them.
        held: bool,
        /// A promise, and the office from Edric, could still be given when this was said.
        oath: bool,
        chair: bool,
    },
    /// An elector told the speaker where they lean, truly or not.
    LeaningLearned {
        who: PersonId,
        leaning: Stance,
    },
    /// Word of something private that someone let slip.
    Rumour {
        from: PersonId,
        of: EventId,
    },
    MessengerSent {
        to: PersonId,
        topic: Topic,
    },
    /// A rider arrives with word, or with a person's answer.
    MessengerArrived {
        from: PersonId,
        about: Vec<EventId>,
    },
    SessionOpened {
        attempt: u8,
    },
    Spoke {
        by: PersonId,
        theme: Theme,
    },
    Challenged {
        by: PersonId,
    },
    Answered {
        by: PersonId,
        answer: Answer,
    },
    /// Someone who did nothing wrong paid for an accusation.
    InnocentHarmed {
        who: PersonId,
    },
    /// A witness told the heir what they remember of the bridge.
    Testimony {
        by: PersonId,
    },
    /// Holt & Sons answered terms put to them.
    TermsAnswered {
        option: CharterOption,
        accepted: bool,
        price: Money,
    },
    /// How a holding's households took something.
    TownMood {
        holding: crate::PlaceId,
        delta: i32,
        why: String,
    },
    ItemLost {
        item: ItemId,
    },
}

impl EventKind {
    /// Public events reach the principals by word of mouth. Private ones stay with the people who were there.
    pub fn is_public(&self) -> bool {
        use EventKind::*;
        if let Responded { response, .. } = self {
            return *response != Response::AskSilence;
        }
        matches!(
            self,
            Funeral { .. }
                | Appointed { .. }
                | ProxyGiven { .. }
                | MindChanged { .. }
                | Accused { .. }
                | ClaimChanged { .. }
                | InnocentHarmed { .. }
                | PromiseKept { .. }
                | PromiseBroken { .. }
                | PromiseRevisited { .. }
                | Endowed { .. }
                | TollsEnacted { .. }
                | ShipmentDelayed { .. }
                | MillerComplained { .. }
                | Famine { .. }
                | Married { .. }
                | Death { .. }
                | OfficeLapsed { .. }
                | Milestone { .. }
                | Census { .. }
                | DecisionOpened { .. }
                | CharterSettled { .. }
                | TownMood { .. }
                | Ended { .. }
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub id: EventId,
    pub at: Time,
    pub place: crate::PlaceId,
    pub kind: EventKind,
    pub actors: Vec<PersonId>,
    /// Earlier events that brought this one about.
    pub causes: Vec<EventId>,
    /// Everyone who knows of it: witnesses at first, then those who were told.
    pub known_by: BTreeSet<PersonId>,
}
