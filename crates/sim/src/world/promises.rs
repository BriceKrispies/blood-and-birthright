//! Promises. A promise is made, then falls due, then is kept or broken. A broken promise leaves a debt that the
//! other party remembers, and it reaches the electors who hear of it.
use super::World;
use super::schedule::Happening;
use crate::action::{Action, Refusal};
use crate::ids::person;
use crate::{EventId, EventKind, Money, PersonId, Time};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PromiseId(pub u16);

/// What a promise is about. Used to find the promise an action fulfils.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pledge {
    /// Beran's toll: the bridge is reopened to tolls.
    Tolls,
    /// Agnes's audit: the books are opened to her.
    Audit,
    /// Maud's reserve: grain and gold set aside at Goldacre.
    GrainReserve,
    /// Oren's chapel: the repair is paid at Oakwood.
    Chapel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Term {
    RestoreTolls,
    OpenAudit,
    GrainReserve { measures: i32, gold: Money },
    ChapelRepair { gold: Money },
}

impl Term {
    pub fn pledge(&self) -> Pledge {
        match self {
            Term::RestoreTolls => Pledge::Tolls,
            Term::OpenAudit => Pledge::Audit,
            Term::GrainReserve { .. } => Pledge::GrainReserve,
            Term::ChapelRepair { .. } => Pledge::Chapel,
        }
    }

    /// The person the promise is made to.
    pub fn to_person(&self) -> PersonId {
        match self {
            Term::RestoreTolls => person::BERAN,
            Term::OpenAudit => person::AGNES,
            Term::GrainReserve { .. } => person::MAUD,
            Term::ChapelRepair { .. } => person::OREN,
        }
    }

    pub fn due(&self) -> Time {
        match self {
            Term::RestoreTolls => Time::at(1463, 1, 1, 0, 0),
            Term::OpenAudit => Time::at(1462, 10, 17, 12, 0),
            Term::GrainReserve { .. } => Time::at(1462, 12, 1, 0, 0),
            Term::ChapelRepair { .. } => Time::at(1463, 3, 25, 0, 0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    /// Made, and not yet due.
    Made,
    /// Due and not yet kept. It becomes broken a week later unless it is kept.
    Due,
    Kept,
    Broken,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Promise {
    pub maker: PersonId,
    pub to: PersonId,
    pub term: Term,
    pub made: Time,
    pub status: Status,
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    let Action::Promise { to, term } = action else {
        return Ok(());
    };
    if actor != w.player {
        return Err(Refusal::Requires(
            "Only the head of the house makes promises for it.",
        ));
    }
    if term.to_person() != *to {
        return Err(Refusal::Requires("That promise is not made to this person."));
    }
    if w.promises
        .values()
        .any(|p| p.term.pledge() == term.pledge() && p.to == *to && open(p))
    {
        return Err(Refusal::Requires("This promise is already made."));
    }
    if w.locate(*to) != w.player_spot {
        return Err(Refusal::NotTogether);
    }
    Ok(())
}

fn open(p: &Promise) -> bool {
    matches!(p.status, Status::Made | Status::Due)
}

/// The open promise that asks for this pledge, with its terms.
pub fn open_term(w: &World, pledge: Pledge) -> Option<Term> {
    w.promises
        .values()
        .find(|p| p.term.pledge() == pledge && open(p))
        .map(|p| p.term)
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    let Action::Promise { to, term } = action else {
        unreachable!("promises performs only promises")
    };
    let id = PromiseId(w.next_promise);
    w.next_promise += 1;
    w.promises.insert(
        id,
        Promise {
            maker: actor,
            to,
            term,
            made: w.now,
            status: Status::Made,
        },
    );
    let due = term.due();
    w.schedule_at(due, Happening::PromiseDue { id, stage: 0 });
    w.record(
        EventKind::Promised {
            id,
            maker: actor,
            to,
            term,
            due,
        },
        &[actor, to],
        &[],
        &[actor, to],
    )
}

/// The promise falls due, and a week later it is broken if it still has not been kept.
pub(crate) fn due(w: &mut World, id: PromiseId, stage: u8) {
    let Some(promise) = w.promises.get(&id).cloned() else {
        return;
    };
    let parties = [promise.maker, promise.to];
    if stage == 0 && promise.status == Status::Made {
        w.promises.get_mut(&id).expect("just read").status = Status::Due;
        w.record(EventKind::PromiseDue { id }, &parties, &[], &parties);
        let week = w.now.plus_days(7);
        w.schedule_at(week, Happening::PromiseDue { id, stage: 1 });
    } else if stage == 1 && promise.status == Status::Due {
        w.promises.get_mut(&id).expect("just read").status = Status::Broken;
        w.record(EventKind::PromiseBroken { id }, &parties, &[], &parties);
    }
}

/// Marks the open promise for this pledge as kept. Nothing happens if none is open.
pub(crate) fn fulfil(w: &mut World, pledge: Pledge, cause: Option<EventId>) {
    let found = w
        .promises
        .iter()
        .find(|(_, p)| p.term.pledge() == pledge && open(p))
        .map(|(id, p)| (*id, p.maker, p.to));
    let Some((id, maker, to)) = found else { return };
    w.promises.get_mut(&id).expect("just found").status = Status::Kept;
    let causes: Vec<EventId> = cause.into_iter().collect();
    w.record(EventKind::PromiseKept { id }, &[maker, to], &causes, &[maker, to]);
}

/// Maud hears that grain was held at the toll: she asks the house to answer for her reserve.
pub(crate) fn revisit_grain(w: &mut World, event: EventId) {
    let is_complaint = matches!(
        w.history[event.0 as usize].kind,
        EventKind::MillerComplained { .. }
    );
    if !is_complaint {
        return;
    }
    let open_grain = w
        .promises
        .iter()
        .find(|(_, p)| p.term.pledge() == Pledge::GrainReserve && open(p))
        .map(|(id, _)| *id);
    let Some(id) = open_grain else { return };
    let already = w.history.iter().any(|e| {
        matches!(e.kind, EventKind::PromiseRevisited { id: i, .. } if i == id) && e.causes.contains(&event)
    });
    if already {
        return;
    }
    w.record(
        EventKind::PromiseRevisited { id, by: person::MAUD },
        &[person::MAUD],
        &[event],
        &[person::MAUD, person::EDRIC],
    );
}
