//! Time passes through scheduled happenings in time order, and the result does not depend on how minutes are divided.
use bb_sim::ids::person::*;
use bb_sim::{Action, World};

/// Two months with an active toll, a few actions along the way, and rival campaigning in the background.
fn scenario(w: &mut World, steps: &[u32]) {
    w.apply(
        EDRIC,
        Action::Travel {
            to: bb_sim::Spot::Tollhouse,
        },
    )
    .unwrap();
    w.apply(EDRIC, Action::EnactTolls { honest: false }).unwrap();
    for minutes in steps {
        w.advance(*minutes);
    }
}

#[test]
fn advancing_in_pieces_gives_the_same_world_as_advancing_at_once() {
    let day = 24 * 60;
    let mut whole = World::new(9);
    let mut pieces = World::new(9);
    scenario(&mut whole, &[60 * 24 * 40]);
    // Uneven pieces, some ending exactly on a scheduled time (18:00 and 06:00 are both boundaries). The last piece
    // makes the total come to the same forty days.
    let mut split = vec![1, 18 * 60 - 1, 1, 7 * 60 + 33, day - 1, 2, 3 * day + 5, 17, 0];
    let used: u32 = split.iter().sum();
    split.push(60 * 24 * 40 - used);
    scenario(&mut pieces, &split);
    assert_eq!(whole.now, pieces.now);
    assert_eq!(
        whole.ledger, pieces.ledger,
        "toll postings happen at the same minutes"
    );
    assert_eq!(
        whole.history, pieces.history,
        "events happen at the same minutes and in the same order"
    );
    assert_eq!(whole, pieces);
}

#[test]
fn events_are_recorded_in_time_order() {
    let mut w = World::new(3);
    scenario(&mut w, &[60 * 24 * 20]);
    let times: Vec<_> = w.history.iter().map(|e| e.at).collect();
    assert!(times.windows(2).all(|p| p[0] <= p[1]));
    assert!(w.ledger.entries.windows(2).all(|p| p[0].at <= p[1].at));
}
