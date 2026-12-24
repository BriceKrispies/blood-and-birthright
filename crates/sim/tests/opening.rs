use bb_sim::ids::{item::YSABEL_LETTER, person::*, place};
use bb_sim::{Action, EventKind, Refusal, Stance, Time, World, save};

fn take() -> Action {
    Action::TakeOfferedItem {
        item: YSABEL_LETTER,
        from: YSABEL,
    }
}

#[test]
fn opening_facts_match_the_brief() {
    let w = World::new(1);
    assert_eq!(w.now.date().to_string(), "14 October 1462");
    assert_eq!(w.vote_at, Time::at(1462, 10, 17, 12, 0));
    assert_eq!((w.treasury.whole_gold(), w.influence), (342, 68));
    assert_eq!((w.income.len(), w.monthly_income().whole_gold()), (5, 86));
    let tally = [Stance::Supports, Stance::Undecided, Stance::Opposes].map(|s| w.votes(s));
    assert_eq!(tally, [3, 2, 2]);
}

#[test]
fn a_letter_can_be_read_only_by_whoever_holds_it() {
    let mut w = World::new(1);
    let read = Action::ReadItem { item: YSABEL_LETTER };
    assert_eq!(w.apply(EDRIC, read.clone()), Err(Refusal::NotHeld));
    let given = w.apply(EDRIC, take()).unwrap();
    assert_eq!(w.apply(EDRIC, take()), Err(Refusal::NotOffered));
    let seen = w.apply(EDRIC, read).unwrap();
    assert_eq!(w.history[seen.0 as usize].causes, [given]);
    assert!(
        !w.known_to(BERAN)
            .any(|e| matches!(e.kind, EventKind::ItemGiven { .. }))
    );
}

#[test]
fn a_declined_letter_stays_with_ysabel() {
    let mut w = World::new(1);
    w.apply(
        EDRIC,
        Action::DeclineOffer {
            item: YSABEL_LETTER,
            from: YSABEL,
        },
    )
    .unwrap();
    assert_eq!(w.holder[&YSABEL_LETTER], YSABEL);
    assert_eq!(w.check(EDRIC, &take()), Err(Refusal::NotOffered));
}

#[test]
fn nobody_takes_a_letter_from_another_town() {
    let mut w = World::new(1);
    w.people.get_mut(&EDRIC).unwrap().place = place::OAKWOOD;
    assert_eq!(w.check(EDRIC, &take()), Err(Refusal::NotTogether));
}

#[test]
fn a_save_round_trips_and_bad_files_are_refused() {
    let mut w = World::new(7);
    w.apply(EDRIC, take()).unwrap();
    let bytes = save::save(&w);
    assert_eq!(save::load(&bytes).unwrap(), w);
    assert!(matches!(
        save::load(&bytes[..bytes.len() / 2]),
        Err(save::LoadError::Damaged(_))
    ));
    assert_eq!(
        save::load(br#"{"version":999}"#),
        Err(save::LoadError::FromNewerGame(999))
    );
}
