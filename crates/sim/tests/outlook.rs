//! What the house is shown to be at stake, and the word it gets after a sitting.
use bb_sim::geo::Spot;
use bb_sim::ids::{item, person::*};
use bb_sim::world::outlook::{Aftermath, Goto, aftermath, aims, lead};
use bb_sim::world::promises::Term;
use bb_sim::world::succession::{Milestone, Phase};
use bb_sim::{Action, Money, World};

fn go(w: &mut World, action: Action) {
    w.apply(w.player, action.clone())
        .unwrap_or_else(|e| panic!("{action:?}: {e}"));
}

/// Away at the Keep while the council sits, with these promises given first.
fn absent(promises: &[(Spot, Term)]) -> World {
    let mut w = World::new(1);
    for &(spot, term) in promises {
        go(&mut w, Action::Travel { to: spot });
        go(
            &mut w,
            Action::Promise {
                to: term.to_person(),
                term,
            },
        );
    }
    go(&mut w, Action::Travel { to: Spot::Keep });
    let after = w.vote_at.plus_minutes(24 * 60);
    while w.now < after {
        go(&mut w, Action::WaitUntil { at: after });
    }
    w
}

fn told(w: &World) -> Aftermath {
    let a = aftermath(w).expect("word after the sitting");
    assert!((2..=3).contains(&a.ways.len()), "{:?}", a.ways);
    assert!(!a.why.is_empty());
    a
}

#[test]
fn the_word_after_the_vote_turns_on_the_result_the_opponents_and_the_promises() {
    let lost = absent(&[]);
    assert_eq!(lost.phase(), Phase::Opposition);
    let a = told(&lost);
    assert!(a.said[0].contains("Rolf"), "{:?}", a.said);

    let tolls = (Spot::Guildhall, Term::RestoreTolls);
    let chapel = (
        Spot::Cathedral,
        Term::ChapelRepair {
            gold: Money::gold(40),
        },
    );
    let bought = absent(&[tolls, chapel]);
    let b = told(&bought);
    assert_ne!(a.said, b.said);
    assert_ne!(a.why, b.why);
    assert!(b.said.iter().any(|s| s.contains("chapel")), "{:?}", b.said);
}

#[test]
fn before_the_vote_the_letter_and_then_the_evidence_are_named() {
    let mut w = World::new(1);
    assert_eq!(lead(&w), None);
    let letter = item::YSABEL_LETTER;
    go(
        &mut w,
        Action::TakeOfferedItem {
            item: letter,
            from: YSABEL,
        },
    );
    assert_eq!(lead(&w).map(|a| a.goto), Some(Goto::Letter));
    go(&mut w, Action::ReadItem { item: letter });
    assert_eq!(lead(&w).map(|a| a.goto), Some(Goto::Person(FERRYMAN)));
    go(
        &mut w,
        Action::Travel {
            to: Spot::FerryLanding,
        },
    );
    go(
        &mut w,
        Action::Obtain {
            item: item::FERRY_BOOK,
        },
    );
    assert_eq!(lead(&w).map(|a| a.goto), Some(Goto::Things));
}

#[test]
fn something_is_always_at_stake_until_the_story_ends() {
    let mut w = World::new(1);
    assert_eq!(aims(&w)[0].goto, Goto::Chamber);
    w = absent(&[]);
    for m in Milestone::ALL {
        assert!(!aims(&w).is_empty(), "nothing to do at {}", w.now.date());
        if w.now < m.time() {
            // Answer whatever waits, with the last choice, which is always open.
            while let Some((id, at, n)) = w
                .decisions
                .iter()
                .find(|(_, d)| d.answer.is_none())
                .map(|(id, d)| (*id, d.at, d.choices.len()))
            {
                assert!(aims(&w).iter().any(|a| matches!(a.goto, Goto::Waiting(_))));
                if w.player_spot != at {
                    go(&mut w, Action::Travel { to: at });
                }
                go(
                    &mut w,
                    Action::Decide {
                        id,
                        option: n as u8 - 1,
                    },
                );
            }
            go(&mut w, Action::AdvanceTo { to: m });
        }
    }
    assert_eq!(w.player, HUGH_VALE);
    assert_eq!(aims(&w)[0].goto, Goto::Person(PIERS));
}
