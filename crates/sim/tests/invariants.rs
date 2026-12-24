//! Rules the whole world must keep: the treasury reconciles, a toll reaches the miller, nobody learns what they
//! could not hear, the residents are all there, and a save taken mid-game continues exactly as it would have.
use bb_sim::ids::{item, person::*};
use bb_sim::{Action, EventKind, Spot, World, save};

fn go(w: &mut World, who: bb_sim::PersonId, action: Action) {
    let label = format!("{action:?}");
    if let Err(refusal) = w.apply(who, action) {
        panic!("{label} was refused: {refusal}");
    }
}

#[test]
fn the_treasury_reconciles_with_the_ledger_through_a_tolled_season() {
    let mut w = World::new(4);
    go(&mut w, EDRIC, Action::Travel { to: Spot::Tollhouse });
    go(&mut w, EDRIC, Action::EnactTolls { honest: false });
    assert!(w.reconciles());
    w.advance(60 * 24 * 90);
    assert!(
        w.reconciles(),
        "the treasury equals the ledger's treasury account after 90 days"
    );
    let totals = w.toll_totals();
    assert!(totals.collected.0 > 0, "tolls were collected");
    assert_eq!(
        totals.diverted + totals.costs + totals.received,
        totals.collected,
        "every collected penny is diverted, spent on costs, or received by the treasury"
    );
}

#[test]
fn a_toll_reaches_the_miller() {
    let mut w = World::new(5);
    go(&mut w, EDRIC, Action::Travel { to: Spot::Tollhouse });
    go(&mut w, EDRIC, Action::EnactTolls { honest: false });
    w.advance(60 * 24 * 4);
    let delayed = w
        .history
        .iter()
        .find(|e| matches!(e.kind, EventKind::ShipmentDelayed { .. }))
        .expect("a shipment is delayed by the toll");
    let complaint = w
        .history
        .iter()
        .find(|e| matches!(e.kind, EventKind::MillerComplained { .. }))
        .expect("the miller complains");
    assert!(
        complaint.causes.contains(&delayed.id),
        "the complaint is caused by the delayed shipment"
    );
    assert!(complaint.at > delayed.at, "the complaint comes after the delay");
}

#[test]
fn nobody_learns_what_they_could_not_hear() {
    let mut w = World::new(6);
    go(
        &mut w,
        EDRIC,
        Action::TakeOfferedItem {
            item: item::YSABEL_LETTER,
            from: YSABEL,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::ReadItem {
            item: item::YSABEL_LETTER,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Travel {
            to: Spot::FerryLanding,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Obtain {
            item: item::FERRY_BOOK,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Inspect {
            item: item::FERRY_BOOK,
        },
    );
    assert!(
        !w.knows(BERAN, |k| matches!(
            k,
            EventKind::Inspected { .. } | EventKind::Obtained { .. }
        )),
        "Beran cannot know what Edric took from the ferryman"
    );
    assert!(
        !w.knows(MAUD, |k| matches!(k, EventKind::Inspected { .. })),
        "Maud cannot know about an inspection she did not see"
    );
    // Edric's own record is complete: he knows he took the book.
    assert!(w.knows(EDRIC, |k| matches!(k, EventKind::Obtained { .. })));
}

#[test]
fn every_resident_is_somewhere_and_the_town_is_full() {
    let w = World::new(7);
    let alive: Vec<_> = w
        .residents()
        .filter(|(_, p)| p.alive)
        .map(|(id, _)| *id)
        .collect();
    assert!(
        alive.len() >= 200,
        "about two hundred residents, found {}",
        alive.len()
    );
    for who in alive {
        assert!(!w.whereabouts(who).is_empty(), "resident {who:?} has a routine");
    }
}

#[test]
fn a_save_in_the_middle_of_the_campaign_continues_identically() {
    let mut w = World::new(8);
    go(&mut w, EDRIC, Action::Travel { to: Spot::Tollhouse });
    go(&mut w, EDRIC, Action::EnactTolls { honest: false });
    w.advance(60 * 24 * 12);
    let mut loaded = save::load(&save::save(&w)).expect("a fresh save loads");
    assert_eq!(w, loaded, "the save round-trips");
    w.advance(60 * 24 * 30);
    loaded.advance(60 * 24 * 30);
    assert_eq!(w, loaded, "the continuation from the save matches the original");
}
