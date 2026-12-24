//! What the player is told about a vote and a promise, held against what then happens.
mod common;
use bb_sim::ids::person::*;
use bb_sim::world::dialogue::Topic;
use bb_sim::world::electors::{self, Candidate, ELECTORS, Firmness, Office};
use bb_sim::world::outlook::aftermath;
use bb_sim::world::promises::{self, Term};
use bb_sim::{Action, EventKind, Money, PersonId, Spot, World};
use common::*;

const RESERVE: Term = Term::GrainReserve {
    measures: 200,
    gold: Money::gold(60),
};
const CHAPEL: Term = Term::ChapelRepair {
    gold: Money::gold(40),
};

fn promise(w: &mut World, term: Term) {
    let who = term.to_person();
    if w.locate(who) != w.player_spot {
        let spot = w.locate(who);
        to(w, spot);
    }
    go(w, Action::Promise { to: who, term });
}

fn named(w: &World, who: PersonId) -> Candidate {
    votes(w)
        .iter()
        .find(|(by, _, _)| *by == who)
        .map(|(_, c, _)| *c)
        .or_else(|| {
            w.history.iter().find_map(|e| match e.kind {
                EventKind::VoteCast {
                    candidate,
                    proxy_of: Some(of),
                    ..
                } if of == who => Some(candidate),
                _ => None,
            })
        })
        .expect("a vote for every elector")
}

/// The vote Lady Maud casts by proxy is hers.
fn vote_of(w: &World, who: PersonId) -> Candidate {
    let by_proxy = w.history.iter().find_map(|e| match e.kind {
        EventKind::VoteCast {
            candidate,
            proxy_of: Some(of),
            ..
        } if of == who => Some(candidate),
        _ => None,
    });
    by_proxy.unwrap_or_else(|| named(w, who))
}

fn bargains() -> [Vec<Term>; 6] {
    [
        vec![],
        vec![Term::RestoreTolls],
        vec![RESERVE],
        vec![Term::RestoreTolls, CHAPEL],
        vec![Term::RestoreTolls, CHAPEL, Term::GuildLiberties],
        vec![RESERVE, Term::GuildLiberties],
    ]
}

#[test]
fn the_board_tells_a_voice_that_can_be_bought_from_one_that_holds() {
    let mut bought = 0;
    for seed in 0..8 {
        for terms in bargains() {
            let mut w = World::new(seed);
            for t in &terms {
                promise(&mut w, *t);
            }
            at(&mut w, 17, 9);
            let shown: Vec<_> = ELECTORS
                .into_iter()
                .filter_map(|p| electors::firmness(&w, p).map(|f| (p, f)))
                .collect();
            at(&mut w, 17, 13);
            for (who, firmness) in shown {
                let got = vote_of(&w, who);
                match firmness {
                    Firmness::Bound(_) => assert_eq!(got, Candidate::Edric, "{who:?} {terms:?} seed {seed}"),
                    Firmness::Loose { offered: true } => {
                        assert_eq!(got, Candidate::Rolf, "{who:?} {terms:?} seed {seed}");
                        bought += 1;
                    }
                    Firmness::Loose { offered: false } => {}
                }
            }
        }
    }
    assert!(bought > 0, "nobody was ever bought");
    // From the first afternoon the two Rolf can buy are marked, though both are pledged.
    let w = World::new(1);
    assert_eq!(electors::loose(&w), 2);
}

fn words_from(w: &World, who: PersonId) -> Option<String> {
    let name = &w.people[&who].name;
    w.journal(EDRIC)
        .into_iter()
        .map(|e| e.text)
        .find(|t| t.starts_with(&format!("Word from {name}:")))
}

#[test]
fn an_offer_is_reported_in_time_and_the_answer_it_names_holds_them() {
    let mut heard = 0;
    for seed in 0..8 {
        let mut w = World::new(seed);
        at(&mut w, 16, 14);
        let mut answers = Vec::new();
        for (who, office, term) in [
            (SIR_HUGH, Office::GuildMaster, Term::GuildLiberties),
            (OREN, Office::Chaplain, CHAPEL),
        ] {
            let Some(words) = words_from(&w, who) else {
                continue;
            };
            heard += 1;
            // Each word names a way, and alternate seeds take the one and the other.
            if seed % 2 == 0 {
                assert!(words.contains("Swear") || words.contains("Promise"), "{words}");
                answers.push((who, None, term));
            } else {
                assert!(words.contains("chair") || words.contains("chaplain"), "{words}");
                answers.push((who, Some(office), term));
            }
        }
        for (who, office, term) in &answers {
            match office {
                Some(office) => go(
                    &mut w,
                    Action::Appoint {
                        to: *who,
                        office: *office,
                    },
                ),
                None => promise(&mut w, *term),
            }
        }
        at(&mut w, 17, 13);
        for (who, _, _) in answers {
            assert_eq!(vote_of(&w, who), Candidate::Edric, "seed {seed} {who:?}");
        }
    }
    assert!(heard >= 8, "{heard}");
}

#[test]
fn the_market_talks_of_rolfs_chairs() {
    let mut w = World::new(1);
    to(&mut w, Spot::Market);
    at(&mut w, 15, 12);
    let said = w
        .residents()
        .filter(|(id, _)| w.locate(**id) == Spot::Market)
        .map(|(id, _)| w.resident_line(*id))
        .any(|line| line.starts_with("Lord Rolf has offered"));
    assert!(said);
}

#[test]
fn after_the_vote_he_is_told_who_left_him_and_why() {
    let mut w = World::new(1);
    promise(&mut w, Term::RestoreTolls);
    to(&mut w, Spot::Keep);
    at(&mut w, 18, 9);
    let told = aftermath(&w).expect("word after the sitting").said.join(" ");
    // The bishop wavered in private, so it is the sitting that shows it.
    assert!(
        told.contains("Bishop Oren was counted yours and named Rolf. Rolf has pledged him the"),
        "{told}"
    );
    // Sir Hugh turned in the open, and that was told when it happened.
    let turned = "Sir Hugh is now against Edric. Rolf has pledged him the Guild Master.";
    assert!(w.journal(EDRIC).iter().any(|e| e.text == turned));
}

/// The names a price warns of are the ones who then think the worse of the claim, and no others.
#[test]
fn a_promise_says_who_will_mind_and_what_breaking_it_costs() {
    for term in [
        Term::RestoreTolls,
        RESERVE,
        CHAPEL,
        Term::GuildLiberties,
        Term::OpenAudit,
    ] {
        let mut w = World::new(1);
        let who = term.to_person();
        if w.locate(who) != w.player_spot {
            let spot = w.locate(who);
            to(&mut w, spot);
        }
        let price = promises::price(&w, term);
        let others: Vec<PersonId> = ELECTORS.into_iter().filter(|p| *p != who && *p != ROLF).collect();
        let before: Vec<i32> = others.iter().map(|p| w.verdict_of(*p).score).collect();
        go(&mut w, Action::Promise { to: who, term });
        // Long enough for Beran to have let it be known, and too short for Rolf's next morning.
        let later = w.now.plus_minutes(7 * 60);
        wait(&mut w, later);
        for (p, was) in others.iter().zip(before) {
            let name = w.people[p].name.replace(" Vale", "");
            assert_eq!(
                w.verdict_of(*p).score < was,
                price.contains(&name),
                "{p:?} {term:?}: {price}"
            );
        }
        assert!(price.contains("10 influence"), "{price}");
    }
    let mut w = World::new(1);
    let price = promises::price(&w, RESERVE);
    for figure in [
        "60 gold of 342",
        "200 measures",
        "1 December 1462",
        "hold 600",
        "eats 700",
        "Elinor",
    ] {
        assert!(price.contains(figure), "{figure}: {price}");
    }
    let influence = w.influence;
    to(&mut w, Spot::Keep);
    go(
        &mut w,
        Action::Promise {
            to: MAUD,
            term: RESERVE,
        },
    );
    let later = bb_sim::Time::at(1462, 12, 10, 9, 0);
    wait(&mut w, later);
    assert_eq!(influence - w.influence, 10);
}

#[test]
fn elinor_has_a_price_and_takes_it_once() {
    let mut w = World::new(1);
    to(&mut w, Spot::Keep);
    let before = w.influence;
    go(
        &mut w,
        Action::Persuade {
            who: ELINOR,
            topic: Topic::Archive,
        },
    );
    assert_eq!(before - w.influence, 10);
    let mut poor = World::new(1);
    to(&mut poor, Spot::Keep);
    poor.influence = 9;
    let ask = Action::Persuade {
        who: ELINOR,
        topic: Topic::Grain,
    };
    let why = poor.check(EDRIC, &ask).expect_err("she is not paid").to_string();
    assert!(why.contains("10 influence"), "{why}");
}

#[test]
fn a_wait_ends_when_an_offer_comes_that_can_still_be_answered() {
    let mut w = World::new(1);
    let noon = w.vote_at;
    let before = noon.plus_minutes(-45);
    go(&mut w, Action::WaitUntil { at: before });
    assert!(w.now < before, "slept through Rolf's offer");
    let heard = |w: &World| {
        w.history
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Approached { .. }) && e.known_by.contains(&EDRIC))
            .count()
    };
    assert_eq!(heard(&w), 1);
    // Whoever waits on has heard it, and is not held up by the same word twice.
    let mut waits = 1;
    while w.now < before {
        go(&mut w, Action::WaitUntil { at: before });
        waits += 1;
    }
    assert!(waits <= 3, "{waits} waits");
}
