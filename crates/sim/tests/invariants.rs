//! Rules the whole world must keep, checked on chosen moments and then across many seeded random campaigns.
mod common;
use bb_sim::ids::{item, person, person::*};
use bb_sim::rng::Stream;
use bb_sim::world::electors::{Candidate, ELECTORS};
use bb_sim::world::succession::{CharterOption, Milestone};
use bb_sim::{Action, EventKind, Spot, World, save};
use common::*;
use std::collections::BTreeMap;

#[test]
fn a_toll_reaches_the_miller_and_the_treasury_reconciles() {
    let mut w = World::new(5);
    to(&mut w, Spot::Tollhouse);
    go(&mut w, Action::EnactTolls { honest: false });
    w.advance(60 * 24 * 90);
    assert!(w.reconciles());
    let t = w.toll_totals();
    assert!(t.collected.0 > 0 && t.diverted.0 > 0);
    assert_eq!(t.diverted + t.repairs + t.costs + t.received, t.collected);
    let delayed = w
        .history
        .iter()
        .find(|e| matches!(e.kind, EventKind::ShipmentDelayed { .. }))
        .expect("a shipment is delayed by the toll");
    assert!(w.history.iter().any(|e| {
        matches!(e.kind, EventKind::MillerComplained { .. })
            && e.causes.contains(&delayed.id)
            && e.at > delayed.at
    }));
    assert!(
        w.history
            .iter()
            .any(|e| matches!(e.kind, EventKind::TownMood { .. }))
    );
}

/// The same world with every event `who` has not heard of blanked out.
fn only_what_they_know(w: &World, who: bb_sim::PersonId) -> World {
    let mut blind = w.clone();
    for e in &mut blind.history {
        if !e.known_by.contains(&who) {
            e.kind = EventKind::Waited { until: e.at };
        }
    }
    blind
}

fn judges_from_knowledge_alone(w: &World) {
    for who in ELECTORS {
        // A rumour quotes an earlier event, so whoever hears it knows of the promise it names.
        let mut blind = only_what_they_know(w, who);
        for (i, e) in w.history.iter().enumerate() {
            if let EventKind::Rumour { of, .. } = e.kind
                && e.known_by.contains(&who)
            {
                blind.history[of.0 as usize].kind = w.history[of.0 as usize].kind.clone();
                assert!(of.0 < i as u32);
            }
        }
        assert_eq!(
            w.verdict_of(who),
            blind.verdict_of(who),
            "{who:?} used something unheard"
        );
    }
}

#[test]
fn private_findings_stay_private_until_they_are_shown() {
    let mut w = World::new(6);
    go(
        &mut w,
        Action::TakeOfferedItem {
            item: item::YSABEL_LETTER,
            from: YSABEL,
        },
    );
    go(
        &mut w,
        Action::ReadItem {
            item: item::YSABEL_LETTER,
        },
    );
    to(&mut w, Spot::FerryLanding);
    go(
        &mut w,
        Action::Obtain {
            item: item::FERRY_BOOK,
        },
    );
    go(
        &mut w,
        Action::Inspect {
            item: item::FERRY_BOOK,
        },
    );
    for who in [BERAN, MAUD, AGNES, ROLF] {
        assert!(
            !w.knows(who, |k| matches!(
                k,
                EventKind::Inspected { .. } | EventKind::Suspected { .. }
            )),
            "{who:?}"
        );
    }
    judges_from_knowledge_alone(&w);
}

#[test]
fn a_save_in_the_middle_of_the_campaign_continues_identically() {
    let mut w = World::new(8);
    to(&mut w, Spot::CouncilChamber);
    at(&mut w, 17, 11);
    step(&mut w, bb_sim::world::council::CouncilMove::Enter);
    let mut loaded = save::load(&save::save(&w)).expect("a fresh save loads");
    assert_eq!(w, loaded, "the save round-trips, sitting and all");
    for world in [&mut w, &mut loaded] {
        go(
            world,
            Action::AdvanceTo {
                to: Milestone::Winter1462,
            },
        );
        decide_all(world, &[0]);
    }
    assert_eq!(w, loaded, "the continuation from the save matches the original");
}

#[derive(Clone, Copy, PartialEq)]
enum Policy {
    Anything,
    /// Walks about, talks and waits; commits to nothing.
    Idle,
    /// Idle, but hands out every office it can.
    Offices,
    /// Anything at all, but without letting time run off before the vote.
    Eager,
}

fn allowed(policy: Policy, a: &Action) -> bool {
    let idle = matches!(
        a,
        Action::Travel { .. } | Action::WaitUntil { .. } | Action::Talk { .. }
    );
    match policy {
        Policy::Anything => true,
        Policy::Idle => idle,
        Policy::Offices => idle || matches!(a, Action::Appoint { .. }),
        Policy::Eager => !matches!(a, Action::WaitUntil { .. } | Action::AdvanceTo { .. }),
    }
}

/// A random legal action: first a kind, then one of that kind, so that rare kinds get their turn.
fn pick(rng: &mut Stream, actions: &[Action]) -> Action {
    let mut kinds: BTreeMap<String, Vec<&Action>> = BTreeMap::new();
    for a in actions {
        let name = format!("{a:?}");
        let kind = name.split([' ', '(']).next().unwrap_or_default().to_string();
        kinds.entry(kind).or_default().push(a);
    }
    // Long jumps end the campaign quickly, so they are taken less often.
    let mut keys: Vec<&String> = kinds.keys().collect();
    let chosen = keys.swap_remove(rng.below(keys.len() as u32) as usize);
    let chosen = if chosen == "AdvanceTo" && !keys.is_empty() && rng.below(4) != 0 {
        keys[rng.below(keys.len() as u32) as usize]
    } else {
        chosen
    };
    let group = &kinds[chosen];
    group[rng.below(group.len() as u32) as usize].clone()
}

fn invariants(w: &World, checked: &mut usize, dead: &mut BTreeMap<bb_sim::PersonId, usize>) {
    assert!(
        w.reconciles(),
        "treasury and ledger disagree at {:?}",
        w.now.date()
    );
    assert!(w.treasury.0 > -240 * 500, "the treasury has run away");
    for (i, e) in w.history.iter().enumerate().skip(*checked) {
        if let EventKind::Death { of } = e.kind {
            dead.insert(of, i);
            continue;
        }
        if !matches!(e.kind, EventKind::Funeral { .. }) {
            for a in &e.actors {
                assert!(!dead.contains_key(a), "the dead {a:?} acted: {:?}", e.kind);
            }
        }
        match &e.kind {
            EventKind::MindChanged { who, .. } if i > 0 => {
                for c in &e.causes {
                    assert!(
                        w.history[c.0 as usize].known_by.contains(who),
                        "{who:?} moved on a cause they never heard: {:?} / {:?}",
                        w.history[c.0 as usize],
                        e
                    );
                }
            }
            EventKind::Compared { by, a, b, .. } => {
                for object in [a, b] {
                    assert!(
                        w.knows(
                            *by,
                            |k| matches!(k, EventKind::Inspected { item, .. } if item == object)
                        ),
                        "compared something unread"
                    );
                }
            }
            _ => {}
        }
    }
    *checked = w.history.len();
}

/// From anywhere, answering what waits and pressing on must reach an ending.
fn finish(w: &mut World) {
    if w.ending.is_some() {
        return;
    }
    if w.player == person::EDRIC {
        for m in Milestone::ALL {
            if w.player == person::EDRIC && w.now < m.time() {
                decide_all(w, &[]);
                go(w, Action::AdvanceTo { to: m });
            }
        }
    }
    for _ in 0..8 {
        let next = w.now.plus_days(1).date();
        go(
            w,
            Action::WaitUntil {
                at: bb_sim::Time::at(next.year, next.month, next.day, 9, 0),
            },
        );
        to(w, Spot::Tollhouse);
        if w.locate(PIERS) == Spot::Tollhouse {
            break;
        }
    }
    go(
        w,
        Action::Talk {
            with: PIERS,
            topic: bb_sim::world::dialogue::Topic::Charter,
        },
    );
    go(
        w,
        Action::SettleCharter {
            option: CharterOption::RenewToHolt,
        },
    );
}

/// Plays one seeded campaign and says whether Edric was elected.
fn explore(seed: u64, policy: Policy, steps: usize) -> (bool, World) {
    let mut w = World::new(seed);
    let mut rng = Stream::new(seed, "explorer");
    let (mut checked, mut dead) = (0, BTreeMap::new());
    for _ in 0..steps {
        if w.ending.is_some() || (policy != Policy::Anything && w.council_done) {
            break;
        }
        let who = w.player;
        let actions: Vec<Action> = w
            .legal_actions(who)
            .into_iter()
            .filter(|a| allowed(policy, a))
            .collect();
        assert!(
            policy == Policy::Eager
                || actions
                    .iter()
                    .any(|a| matches!(a, Action::WaitUntil { .. } | Action::Travel { .. })),
            "only refusals are left at {:?}",
            w.now.date()
        );
        let action = pick(&mut rng, &actions);
        // Time passing can carry the other person away; the refusal then says why.
        let _ = w.apply(who, action);
        invariants(&w, &mut checked, &mut dead);
    }
    if policy != Policy::Anything && !w.council_done && w.ending.is_none() {
        w.session.is_some().then(|| w.advance(60 * 5));
        let after = w.vote_at.plus_days(16);
        go(&mut w, Action::WaitUntil { at: after });
    }
    let elected = w.history.iter().any(|e| {
        matches!(
            e.kind,
            EventKind::CouncilResult {
                elected: Some(Candidate::Edric),
                ..
            }
        )
    });
    (elected, w)
}

#[test]
fn random_campaigns_keep_the_rules_and_always_reach_an_ending() {
    let runs = 40;
    let mut won = 0;
    let mut endings = BTreeMap::new();
    for seed in 0..runs {
        let (elected, mut w) = explore(seed, Policy::Anything, 160);
        won += elected as u32;
        judges_from_knowledge_alone(&w);
        finish(&mut w);
        invariants(&w, &mut 0, &mut BTreeMap::new());
        assert_eq!(
            w.ending_text().last().map(String::as_str),
            Some("Still waters, steady wings.")
        );
        *endings
            .entry(format!("{:?}", w.ending.expect("an ending")))
            .or_insert(0) += 1;
    }
    println!("random play: elected in {won}/{runs} campaigns; endings {endings:?}");
}

/// The vote must be open to a busy player, without falling to whatever they happen to press.
#[test]
fn busy_random_play_sometimes_wins_the_vote() {
    let runs = 60;
    let won = (0..runs)
        .filter(|seed| explore(*seed, Policy::Eager, 120).0)
        .count();
    println!("busy random play: elected in {won}/{runs} campaigns");
    assert!(won > 0 && won * 2 < runs as usize, "{won}/{runs}");
}

#[test]
fn neither_doing_nothing_nor_offices_alone_wins_the_vote() {
    let runs = 60;
    for (name, policy) in [
        ("doing nothing", Policy::Idle),
        ("offices alone", Policy::Offices),
    ] {
        let won = (0..runs).filter(|seed| explore(*seed, policy, 60).0).count();
        println!("{name}: elected in {won}/{runs} campaigns");
        assert!(won * 10 < runs as usize, "{name} is a route: {won}/{runs}");
    }
}
