//! Helpers shared by the campaign tests. Everything goes through `apply`, as the interface does.
#![allow(dead_code)]
use bb_sim::ids::person::*;
use bb_sim::world::council::{Answer, CouncilMove, Theme};
use bb_sim::world::electors::Candidate;
use bb_sim::world::succession::{Milestone, Phase};
use bb_sim::{Action, EventKind, PersonId, Spot, Time, World};

pub fn go(w: &mut World, action: Action) {
    let who = w.player;
    let label = format!("{action:?}");
    if let Err(refusal) = w.apply(who, action) {
        panic!("{label} was refused at {:?}: {refusal}", w.now.date());
    }
}

pub fn to(w: &mut World, spot: Spot) {
    if w.player_spot != spot {
        go(w, Action::Travel { to: spot });
    }
}

/// Waits until then, and goes on waiting whatever word comes in between.
pub fn wait(w: &mut World, at: Time) {
    go(w, Action::WaitUntil { at });
    while w.now < at {
        go(w, Action::WaitUntil { at });
    }
}

pub fn at(w: &mut World, day: u32, hour: u32) {
    wait(w, Time::at(1462, 10, day, hour, 0));
}

pub fn step(w: &mut World, step: CouncilMove) {
    go(w, Action::Council { step });
}

/// Goes to the chamber on the day and plays the whole sitting.
pub fn sit(w: &mut World, theme: Theme, answer: Answer) {
    to(w, Spot::CouncilChamber);
    if w.now < w.vote_at.plus_minutes(-45) {
        wait(w, w.vote_at.plus_minutes(-45));
    }
    step(w, CouncilMove::Enter);
    step(w, CouncilMove::Open);
    step(w, CouncilMove::Speak(theme));
    step(w, CouncilMove::Answer(answer));
    step(w, CouncilMove::Rest);
    while w.session.is_some() {
        step(w, CouncilMove::Call);
    }
}

/// Elected, votes for Edric and votes for Rolf at the latest sitting.
pub fn result(w: &World) -> (Option<Candidate>, usize, usize) {
    w.history
        .iter()
        .rev()
        .find_map(|e| match e.kind {
            EventKind::CouncilResult {
                elected, edric, rolf, ..
            } => Some((elected, edric, rolf)),
            _ => None,
        })
        .expect("the council sat")
}

pub fn votes(w: &World) -> Vec<(PersonId, Candidate, String)> {
    w.history
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::VoteCast {
                by,
                candidate,
                proxy_of,
                reasons,
            } => Some((
                proxy_of.unwrap_or(*by),
                *candidate,
                reasons
                    .iter()
                    .map(|r| r.text.clone())
                    .collect::<Vec<_>>()
                    .join(" "),
            )),
            _ => None,
        })
        .collect()
}

/// Settles whatever is waiting, choosing the first affordable option of the preferred ones, travelling to where
/// each has to be settled.
pub fn decide_all(w: &mut World, prefer: &[u8]) {
    let waiting: Vec<_> = w
        .decisions
        .iter()
        .filter(|(_, d)| d.answer.is_none())
        .map(|(id, d)| (*id, d.at, d.choices.len() as u8))
        .collect();
    for (id, spot, count) in waiting {
        to(w, spot);
        if w.decisions[&id].answer.is_some() {
            continue;
        }
        let who = w.player;
        let option = prefer
            .iter()
            .copied()
            .chain((0..count).rev())
            .find(|o| w.check(who, &Action::Decide { id, option: *o }).is_ok())
            .expect("the last choice is always open");
        go(w, Action::Decide { id, option });
    }
}

/// Carries Edric through winter and the years to his death.
pub fn years(w: &mut World, prefer: &[u8]) {
    for m in Milestone::ALL {
        if w.now < m.time() {
            go(w, Action::AdvanceTo { to: m });
        }
        if w.player == EDRIC {
            decide_all(w, prefer);
        }
    }
    assert_eq!(w.phase(), Phase::Heir);
    assert!(!w.people[&EDRIC].alive);
}
