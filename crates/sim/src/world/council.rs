//! The sitting of the council at noon on 17 October. Electors in Crownmarket vote in person; the absent vote by
//! the proxy they named before the sitting, and anyone else is recorded as absent. Each vote is named and carries
//! the reasons it was cast for. Four of seven elect. Without a majority the sitting adjourns for a week, up to
//! three times. Edric may address the chamber just before the sitting, and present a piece of evidence to it.
use super::electors::{self, Candidate, ELECTORS};
use super::schedule::Happening;
use super::toll;
use super::{Stance, World};
use crate::action::{Action, Refusal};
use crate::ids::{person, place};
use crate::{EventKind, PersonId};

pub const VOTES_NEEDED: usize = 4;
/// The sitting may adjourn this many times before the seat is left vacant.
const MAX_ATTEMPTS: u8 = 2;

/// How many electors currently stand for this candidate.
pub fn tally(w: &World, candidate: Candidate) -> usize {
    w.council
        .values()
        .filter(|s| {
            matches!(
                (candidate, s),
                (Candidate::Edric, Stance::Supports) | (Candidate::Rolf, Stance::Opposes)
            )
        })
        .count()
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    let Action::Address { with } = action else {
        return Ok(());
    };
    if actor != w.player {
        return Err(Refusal::Requires("Only the house speaks in the chamber."));
    }
    if w.council_done {
        return Err(Refusal::Requires("The sitting is over."));
    }
    let window_start = w.vote_at.plus_minutes(-60);
    if w.now < window_start || w.now > w.vote_at {
        return Err(Refusal::Requires("You may speak in the hour before the sitting."));
    }
    if w.player_spot != crate::geo::Spot::CouncilChamber {
        return Err(Refusal::Requires("Speak from the council chamber."));
    }
    if let Some(object) = with {
        if w.holder.get(object) != Some(&actor) {
            return Err(Refusal::NotHeld);
        }
        if toll::fact_of(*object).is_none() || w.toll.concealed.contains(object) {
            return Err(Refusal::Requires("You cannot show that to the chamber."));
        }
    }
    Ok(())
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> crate::EventId {
    let Action::Address { with } = action else {
        unreachable!("council performs only the address")
    };
    let id = w.record_in(
        place::CROWNMARKET,
        EventKind::Addressed { by: actor, with },
        &[actor],
        &[],
        &[actor],
    );
    if let Some(object) = with {
        toll::present_to_audit(w, actor, object, id);
    }
    id
}

/// Runs the sitting. Called by the schedule at the time of the vote.
pub(crate) fn sit(w: &mut World) {
    if w.council_done {
        return;
    }
    let attempt = w.attempt;
    let mut edric = 0usize;
    let mut rolf = 0usize;
    for who in ELECTORS {
        let verdict = electors::judge(w, who);
        let candidate = verdict.candidate;
        let stance = match candidate {
            Candidate::Edric => Stance::Supports,
            Candidate::Rolf => Stance::Opposes,
        };
        w.council.insert(who, stance);
        let in_town = w.locate(who).place() == place::CROWNMARKET;
        let proxy = w
            .proxies
            .get(&who)
            .copied()
            .filter(|p| w.locate(*p).place() == place::CROWNMARKET);
        let (voter, proxy_of) = if in_town {
            (Some(who), None)
        } else if let Some(p) = proxy {
            (Some(p), Some(who))
        } else {
            (None, None)
        };
        match voter {
            Some(by) => {
                match candidate {
                    Candidate::Edric => edric += 1,
                    Candidate::Rolf => rolf += 1,
                }
                let mut actors = vec![by];
                if let Some(of) = proxy_of {
                    actors.push(of);
                }
                w.record_in(
                    place::CROWNMARKET,
                    EventKind::VoteCast {
                        by,
                        candidate,
                        proxy_of,
                        reasons: verdict.reasons,
                    },
                    &actors,
                    &[],
                    &[by],
                );
            }
            None => {
                w.record_in(place::CROWNMARKET, EventKind::Absent { who }, &[who], &[], &[who]);
            }
        }
    }
    let elected = if edric >= VOTES_NEEDED {
        Some(Candidate::Edric)
    } else if rolf >= VOTES_NEEDED {
        Some(Candidate::Rolf)
    } else {
        None
    };
    w.record_in(
        place::CROWNMARKET,
        EventKind::CouncilResult {
            elected,
            edric,
            rolf,
            attempt,
        },
        &[],
        &[],
        &[person::EDRIC],
    );
    match elected {
        Some(Candidate::Edric) => finish(w, person::EDRIC),
        Some(Candidate::Rolf) => finish(w, person::ROLF),
        None if attempt < MAX_ATTEMPTS => {
            w.attempt += 1;
            let next = w.now.plus_days(7);
            w.vote_at = next;
            w.schedule_at(next, Happening::Sitting);
        }
        None => {
            w.council_done = true;
        }
    }
}

fn finish(w: &mut World, warden: PersonId) {
    w.warden = Some(warden);
    w.council_done = true;
}
