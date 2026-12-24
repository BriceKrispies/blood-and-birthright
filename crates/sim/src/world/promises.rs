//! Promises. A promise is made, falls due, and is then kept or broken. A broken promise costs influence, sours
//! the person it was made to, and is remembered by whoever hears of it.
use super::World;
use super::schedule::Happening;
use super::toll::Subject;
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
    /// Sir Hugh's guild: its carts pay no toll.
    GuildLiberties,
    /// Beran's quiet settlement: his nephew's account is never charged.
    Silence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Term {
    RestoreTolls,
    OpenAudit,
    GrainReserve { measures: i32, gold: Money },
    ChapelRepair { gold: Money },
    GuildLiberties,
    KeepSilence,
}

impl Term {
    pub fn pledge(&self) -> Pledge {
        match self {
            Term::RestoreTolls => Pledge::Tolls,
            Term::OpenAudit => Pledge::Audit,
            Term::GrainReserve { .. } => Pledge::GrainReserve,
            Term::ChapelRepair { .. } => Pledge::Chapel,
            Term::GuildLiberties => Pledge::GuildLiberties,
            Term::KeepSilence => Pledge::Silence,
        }
    }

    /// The person the promise is made to.
    pub fn to_person(&self) -> PersonId {
        match self {
            Term::RestoreTolls | Term::KeepSilence => person::BERAN,
            Term::OpenAudit => person::AGNES,
            Term::GrainReserve { .. } => person::MAUD,
            Term::ChapelRepair { .. } => person::OREN,
            Term::GuildLiberties => person::SIR_HUGH,
        }
    }

    pub fn due(&self) -> Time {
        match self {
            Term::RestoreTolls => Time::at(1463, 1, 1, 0, 0),
            Term::OpenAudit => Time::at(1462, 10, 17, 12, 0),
            Term::GrainReserve { .. } => Time::at(1462, 12, 1, 0, 0),
            Term::ChapelRepair { .. } => Time::at(1463, 3, 25, 0, 0),
            Term::GuildLiberties => Time::at(1463, 2, 1, 0, 0),
            Term::KeepSilence => Time::at(1463, 3, 1, 0, 0),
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

/// Who Beran lets the toll bargain be known to. Each judges the claim worse for it.
const TOLL_TALKERS: [PersonId; 4] = [person::SIR_HUGH, person::YSABEL, person::MAUD, person::AGNES];

/// The elector who hears a promise made across the chamber table and resents it, what it weighs with him, and
/// what he holds it to be.
pub(crate) fn pledge_offends(challenger: PersonId) -> Option<(PersonId, i32, &'static str)> {
    (challenger == person::AGNES).then_some((person::BERAN, -8, "An audit was offered to his face."))
}

/// "Sir Hugh, Lady Ysabel and Lady Maud".
fn names(w: &World, who: &[PersonId]) -> String {
    let all: Vec<&str> = who
        .iter()
        .map(|p| {
            let n = w.people[p].name.as_str();
            n.strip_suffix(" Vale").unwrap_or(n)
        })
        .collect();
    match all.as_slice() {
        [] => String::new(),
        [one] => (*one).to_string(),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}

/// What a promise takes, who will think the worse of it and what breaking it costs, to be said before it is
/// given. Every figure and name is read from the rules that apply them afterwards.
pub fn price(w: &World, term: Term) -> String {
    let to = term.to_person();
    let them = w.people[&to].pronoun;
    let due = term.due().date();
    let treasury = w.treasury.whole_gold();
    let takes = match term {
        Term::RestoreTolls => format!(
            "Takes the tolls reopened at the tollhouse by {due}; a Warden Rolf would hold the bridge, and you could not."
        ),
        Term::OpenAudit => format!("Takes a paper laid before {} by {due}.", them.object()),
        Term::GrainReserve { measures, gold } => {
            let leave = if w.flags.contains(&super::dialogue::Flag::FamilyAgreed) {
                ""
            } else {
                " and Elinor's leave"
            };
            format!(
                "Takes {} gold of {treasury}{leave}, for {measures} measures locked at Goldacre by {due}. The barns hold {}; winter eats {}.",
                gold.whole_gold(),
                w.grain.stock,
                super::economy::WINTER_NEED
            )
        }
        Term::ChapelRepair { gold } => format!(
            "Takes {} gold of {treasury}, paid at Oakwood chapel by {due}.",
            gold.whole_gold()
        ),
        Term::GuildLiberties => {
            format!("Takes guild carts crossing free, a quarter of the tolls, and no skimmed toll on {due}.")
        }
        Term::KeepSilence => {
            format!("Takes no charge against Beran, in public or by proof, ever; held on {due}.")
        }
    };
    let minds = if term.pledge() == Pledge::Tolls {
        let who: Vec<PersonId> = TOLL_TALKERS
            .into_iter()
            .filter(|p| w.people[p].alive && super::electors::toll_bargain_weight(*p).is_some())
            .collect();
        format!(
            " {} will hear of it and think the worse of your claim.",
            names(w, &who)
        )
    } else {
        String::new()
    };
    format!(
        "{takes}{minds} Broken, it costs {BROKEN_COST} influence and {} good opinion.",
        them.possessive()
    )
}

/// What a promise offered across the chamber table takes and who will mind, for the answer that offers it.
pub(crate) fn table_price(w: &World, challenger: PersonId, term: Term) -> String {
    let mut out = if open_term(w, term.pledge()).is_some() {
        "You have given it already.".to_string()
    } else {
        price(w, term)
    };
    if let Some((who, _, _)) = pledge_offends(challenger)
        && w.people[&who].alive
    {
        out.push_str(&format!(" {} hears it too and will mind.", names(w, &[who])));
    }
    out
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
    if actor != person::EDRIC {
        return Err(Refusal::Requires("That bargain died with your father."));
    }
    if w.promises.values().any(|p| p.term.pledge() == term.pledge()) {
        return Err(Refusal::Requires("This promise has already been given."));
    }
    if !w.people[to].alive {
        return Err(Refusal::Dead);
    }
    if w.locate(*to) != w.player_spot {
        return Err(Refusal::NotTogether);
    }
    if w.now >= term.due() {
        return Err(Refusal::Requires("The day for that has passed."));
    }
    if term.pledge() == Pledge::Tolls && w.warden == Some(person::ROLF) {
        return Err(Refusal::Requires("The tolls are Rolf's to give now."));
    }
    if *term == Term::KeepSilence {
        if w.toll.response != Some(super::toll::Response::AskSilence) {
            return Err(Refusal::Requires("He has not asked for silence."));
        }
        if w.toll.claim(Subject::Beran) >= super::toll::Claim::Accused {
            return Err(Refusal::Requires("It is too late for silence."));
        }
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

/// Records a new promise. A toll bargain does not stay private: Beran lets it be known.
pub(crate) fn make(w: &mut World, actor: PersonId, term: Term) -> EventId {
    let to = term.to_person();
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
    let due = term.due().max(w.now.plus_days(1));
    w.schedule_at(due, Happening::PromiseDue { id, stage: 0 });
    let event = w.record(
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
    );
    if term == Term::RestoreTolls {
        let at = w.now.plus_minutes(6 * 60);
        for listener in TOLL_TALKERS {
            w.schedule_at(
                at,
                Happening::Rumour {
                    from: person::BERAN,
                    of: event,
                    to: listener,
                },
            );
        }
    }
    event
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    let Action::Promise { term, .. } = action else {
        unreachable!("promises performs only promises")
    };
    make(w, actor, term)
}

/// The standing a broken promise costs the house.
pub(crate) const BROKEN_COST: i32 = 10;

/// Settles a promise one way or the other. A quiet bargain stays between the two of them.
fn settle(w: &mut World, id: PromiseId, kept: bool, cause: Option<EventId>) {
    let Some(p) = w.promises.get_mut(&id) else {
        return;
    };
    p.status = if kept { Status::Kept } else { Status::Broken };
    let (maker, to, silent) = (p.maker, p.to, p.term == Term::KeepSilence);
    if !kept {
        w.influence -= BROKEN_COST;
        if let Some(person) = w.people.get_mut(&to) {
            person.opinion = (person.opinion - 25).max(-100);
        }
    }
    let kind = if kept {
        EventKind::PromiseKept { id }
    } else {
        EventKind::PromiseBroken { id }
    };
    let causes: Vec<EventId> = cause.into_iter().collect();
    let parties = [maker, to];
    if silent {
        let place = w.locate(to).place();
        w.record_quietly(place, kind, &parties, &causes, &parties);
    } else {
        w.record(kind, &parties, &causes, &parties);
    }
}

/// The promise falls due, and a week later it is broken if it still has not been kept. Two kinds keep
/// themselves: silence that was held, and guild carts that were never charged a skimmed toll.
pub(crate) fn due(w: &mut World, id: PromiseId, stage: u8) {
    let Some(promise) = w.promises.get(&id).cloned() else {
        return;
    };
    let held = match promise.term {
        Term::KeepSilence => true,
        Term::GuildLiberties => !w.tolls_active || !w.skimmed,
        _ => false,
    };
    let parties = [promise.maker, promise.to];
    if stage == 0 && promise.status == Status::Made {
        if held {
            settle(w, id, true, None);
            return;
        }
        w.promises.get_mut(&id).expect("just read").status = Status::Due;
        w.record(EventKind::PromiseDue { id }, &parties, &[], &parties);
        let week = w.now.plus_days(7);
        w.schedule_at(week, Happening::PromiseDue { id, stage: 1 });
    } else if stage == 1 && promise.status == Status::Due {
        settle(w, id, false, None);
    }
}

/// Marks the open promise for this pledge as kept. Nothing happens if none is open.
pub(crate) fn fulfil(w: &mut World, pledge: Pledge, cause: Option<EventId>) {
    let found = w
        .promises
        .iter()
        .find(|(_, p)| p.term.pledge() == pledge && open(p))
        .map(|(id, _)| *id);
    if let Some(id) = found {
        settle(w, id, true, cause);
    }
}

/// Charging Beran in public, or proving it, breaks a bargain of silence.
pub(crate) fn break_silence(w: &mut World, subject: Subject) {
    if subject != Subject::Beran {
        return;
    }
    let found = w
        .promises
        .iter()
        .find(|(_, p)| p.term == Term::KeepSilence && p.status != Status::Broken)
        .map(|(id, _)| *id);
    if let Some(id) = found {
        settle(w, id, false, None);
    }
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
    let Some(id) = w
        .promises
        .iter()
        .find(|(_, p)| p.term.pledge() == Pledge::GrainReserve && open(p))
        .map(|(id, _)| *id)
    else {
        return;
    };
    let already = w
        .history
        .iter()
        .any(|e| matches!(e.kind, EventKind::PromiseRevisited { id: i, .. } if i == id));
    if already {
        return;
    }
    w.record(
        EventKind::PromiseRevisited { id, by: person::MAUD },
        &[person::MAUD],
        &[event],
        &[person::MAUD, w.player],
    );
}
