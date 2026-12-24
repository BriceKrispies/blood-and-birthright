//! Complete headless campaigns. Each route uses only `apply` and `advance`, runs from 14 October 1462 to an ending,
//! and checks the causes of what it reached.
use bb_sim::ids::{item, person::*};
use bb_sim::world::dialogue::Topic;
use bb_sim::world::electors::Office;
use bb_sim::world::succession::{CharterOption, Ending, Milestone, Phase};
use bb_sim::world::toll::{Claim, Response, Subject};
use bb_sim::{Action, EventKind, Spot, Time, World};

fn go(w: &mut World, who: bb_sim::PersonId, action: Action) {
    let label = format!("{action:?}");
    if let Err(refusal) = w.apply(who, action) {
        panic!("{label} was refused: {refusal}");
    }
}

/// Travels, then does the next thing. Keeps the routes readable.
fn to(w: &mut World, spot: Spot) {
    go(w, w.player, Action::Travel { to: spot });
}

fn at(w: &mut World, y: i32, m: u32, d: u32, h: u32) {
    go(
        w,
        w.player,
        Action::WaitUntil {
            at: Time::at(y, m, d, h, 0),
        },
    );
}

/// Runs the winter, the years and the death, settling each decision that waits with the given choice, until Hugh
/// holds the house. Milestones already passed are not advanced to again.
fn years_to_death(w: &mut World, decisions: [u8; 3]) {
    let milestones = [
        Milestone::Winter1462,
        Milestone::Lent1463,
        Milestone::HughAdult,
        Milestone::EdricDies,
    ];
    for (index, milestone) in milestones.into_iter().enumerate() {
        if w.now < milestone.time() {
            go(w, EDRIC, Action::AdvanceTo { to: milestone });
        }
        if let Some(&option) = decisions.get(index) {
            let waiting: Vec<_> = w
                .decisions
                .iter()
                .filter(|(_, d)| d.answer.is_none())
                .map(|(id, _)| *id)
                .collect();
            for id in waiting {
                go(w, EDRIC, Action::Decide { id, option });
            }
        }
    }
    assert_eq!(w.phase(), Phase::Heir);
    assert!(!w.people[&EDRIC].alive);
}

/// The first resident old enough to marry and not of the house.
fn a_stranger(w: &World) -> bb_sim::PersonId {
    w.residents()
        .find(|(_, p)| p.alive && p.spouse.is_none() && p.house != 1 && w.now.year() - p.born >= 20)
        .map(|(id, _)| *id)
        .expect("a marriageable resident")
}

fn sitting_result(w: &World) -> (Option<bb_sim::world::electors::Candidate>, usize, usize) {
    w.history
        .iter()
        .find_map(|e| match e.kind {
            EventKind::CouncilResult {
                elected, edric, rolf, ..
            } => Some((elected, edric, rolf)),
            _ => None,
        })
        .expect("the council sat")
}

#[test]
fn investigation_route_proves_the_ledger_and_returns_the_bridge() {
    let mut w = World::new(1);
    // The letter, then the family's own word.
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
    // Edric gives the offices that Rolf also campaigns with, so each elector hears the house as well.
    go(
        &mut w,
        EDRIC,
        Action::Appoint {
            to: SIR_HUGH,
            office: Office::GuildMaster,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Appoint {
            to: OREN,
            office: Office::Chaplain,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Appoint {
            to: AGNES,
            office: Office::Auditor,
        },
    );
    // The ferryman's book, the mason's tally, Aldren's order and the guild register.
    to(&mut w, Spot::FerryLanding);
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
    to(&mut w, Spot::Chapel);
    go(
        &mut w,
        EDRIC,
        Action::Talk {
            with: MASON,
            topic: Topic::Ledger,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Obtain {
            item: item::MASON_TALLY,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Inspect {
            item: item::MASON_TALLY,
        },
    );
    to(&mut w, Spot::Keep);
    go(
        &mut w,
        EDRIC,
        Action::Persuade {
            who: ELINOR,
            topic: Topic::Archive,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Obtain {
            item: item::SEALED_ORDER,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Inspect {
            item: item::SEALED_ORDER,
        },
    );
    at(&mut w, 1462, 10, 15, 8);
    to(&mut w, Spot::Guildhall);
    go(
        &mut w,
        EDRIC,
        Action::Talk {
            with: CLERK,
            topic: Topic::Ledger,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Obtain {
            item: item::GUILD_REGISTER,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Inspect {
            item: item::GUILD_REGISTER,
        },
    );
    // Two comparisons establish the two links. Beran is accused on the book alone, then answers.
    go(
        &mut w,
        EDRIC,
        Action::Compare {
            a: item::FERRY_BOOK,
            b: item::GUILD_REGISTER,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Compare {
            a: item::SEALED_ORDER,
            b: item::MASON_TALLY,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Accuse {
            subject: Subject::Beran,
        },
    );
    assert_eq!(w.claim(Subject::Beran), Claim::Accused);
    go(
        &mut w,
        BERAN,
        Action::Respond {
            response: Response::Deny,
        },
    );
    // Agnes audits the four pieces, and the two links are proven.
    for object in item::EVIDENCE {
        go(
            &mut w,
            EDRIC,
            Action::Present {
                item: object,
                to: AGNES,
            },
        );
    }
    assert_eq!(w.claim(Subject::Beran), Claim::Proven);
    assert_eq!(w.claim(Subject::Aldren), Claim::Proven);
    // The chamber, and the sitting at noon on the seventeenth.
    at(&mut w, 1462, 10, 17, 11);
    to(&mut w, Spot::CouncilChamber);
    go(&mut w, EDRIC, Action::Address { with: None });
    go(
        &mut w,
        EDRIC,
        Action::AdvanceTo {
            to: Milestone::Winter1462,
        },
    );
    let (elected, edric, _) = sitting_result(&w);
    assert_eq!(elected, Some(bb_sim::world::electors::Candidate::Edric));
    assert!(edric >= 4);
    assert_eq!(w.warden, Some(EDRIC));
    // Edric marries his sister's choice. The dowry is paid from the treasury.
    let groom = a_stranger(&w);
    go(&mut w, EDRIC, Action::ArrangeMarriage { a: YSABEL, b: groom });
    years_to_death(&mut w, [2, 2, 1]);
    // Hugh inherits the proof, rides to the tollhouse and returns the bridge to the Crown.
    to(&mut w, Spot::Tollhouse);
    go(
        &mut w,
        HUGH_VALE,
        Action::SettleCharter {
            option: CharterOption::ReturnToCrown,
        },
    );
    assert_eq!(w.ending, Some(Ending::LedgerKept));
    assert!(w.reconciles());
    let text = w.ending_text().join("\n");
    assert!(
        text.contains("17 October 1462") || text.contains("1462"),
        "{text}"
    );
    assert!(text.contains("proven against Beran Holt"), "{text}");
}

#[test]
fn bargain_route_wins_the_vote_by_promise_and_renews_the_charter() {
    let mut w = World::new(1);
    to(&mut w, Spot::Guildhall);
    go(
        &mut w,
        EDRIC,
        Action::Promise {
            to: BERAN,
            term: bb_sim::world::promises::Term::RestoreTolls,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Appoint {
            to: SIR_HUGH,
            office: Office::GuildMaster,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Appoint {
            to: OREN,
            office: Office::Chaplain,
        },
    );
    at(&mut w, 1462, 10, 17, 11);
    to(&mut w, Spot::CouncilChamber);
    go(
        &mut w,
        EDRIC,
        Action::AdvanceTo {
            to: Milestone::Winter1462,
        },
    );
    let (elected, edric, rolf) = sitting_result(&w);
    assert_eq!(
        elected,
        Some(bb_sim::world::electors::Candidate::Edric),
        "{edric} for Edric, {rolf} for Rolf"
    );
    // The bargain is kept by reopening the bridge. The skim goes on, and Beran's share with it.
    to(&mut w, Spot::Tollhouse);
    go(&mut w, EDRIC, Action::EnactTolls { honest: false });
    assert!(w.reconciles());
    let kept = w
        .promises
        .values()
        .any(|p| p.status == bb_sim::world::promises::Status::Kept);
    assert!(kept, "the toll promise is kept by enacting it");
    years_to_death(&mut w, [2, 2, 1]);
    to(&mut w, Spot::Tollhouse);
    go(
        &mut w,
        HUGH_VALE,
        Action::SettleCharter {
            option: CharterOption::RenewToHolt,
        },
    );
    assert_eq!(w.ending, Some(Ending::HoltCharter));
    assert!(
        w.toll_totals().diverted.0 > 0,
        "the skim ran while the tolls were on"
    );
    assert!(w.reconciles());
}

#[test]
fn family_route_endows_the_reserve_and_buys_the_bridge() {
    let mut w = World::new(1);
    // Elinor opens the stores, and Maud is promised a reserve at Goldacre, while Maud names Ysabel as her proxy.
    go(
        &mut w,
        EDRIC,
        Action::Appoint {
            to: SIR_HUGH,
            office: Office::GuildMaster,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Appoint {
            to: OREN,
            office: Office::Chaplain,
        },
    );
    go(&mut w, MAUD, Action::GiveProxy { to: YSABEL });
    to(&mut w, Spot::Keep);
    go(
        &mut w,
        EDRIC,
        Action::Persuade {
            who: ELINOR,
            topic: Topic::Grain,
        },
    );
    go(
        &mut w,
        EDRIC,
        Action::Promise {
            to: MAUD,
            term: bb_sim::world::promises::Term::GrainReserve {
                measures: 200,
                gold: bb_sim::Money::gold(60),
            },
        },
    );
    to(&mut w, Spot::GrainStores);
    go(
        &mut w,
        EDRIC,
        Action::Endow {
            what: bb_sim::world::promises::Pledge::GrainReserve,
        },
    );
    assert_eq!(w.grain.reserve, 200);
    assert!(w.reconciles());
    at(&mut w, 1462, 10, 16, 12);
    go(
        &mut w,
        EDRIC,
        Action::AdvanceTo {
            to: Milestone::Winter1462,
        },
    );
    let (elected, edric, rolf) = sitting_result(&w);
    assert_eq!(
        elected,
        Some(bb_sim::world::electors::Candidate::Edric),
        "{edric} for Edric, {rolf} for Rolf"
    );
    // Winter: the stores feed the tenants, and the reserve is not touched while free grain lasts.
    years_to_death(&mut w, [2, 2, 1]);
    assert_eq!(w.grain.reserve, 200);
    to(&mut w, Spot::Tollhouse);
    go(
        &mut w,
        HUGH_VALE,
        Action::SettleCharter {
            option: CharterOption::BuyOut,
        },
    );
    assert_eq!(w.ending, Some(Ending::BridgeBought));
    assert!(w.reconciles());
}

#[test]
fn defeat_route_leaves_rolf_in_office_and_the_vale_in_opposition() {
    let mut w = World::new(1);
    // Edric does nothing before the sitting. Rolf's campaign runs without him.
    at(&mut w, 1462, 10, 17, 13);
    go(
        &mut w,
        EDRIC,
        Action::AdvanceTo {
            to: Milestone::Winter1462,
        },
    );
    let (elected, _, _) = sitting_result(&w);
    assert_eq!(elected, Some(bb_sim::world::electors::Candidate::Rolf));
    assert_eq!(w.phase(), Phase::Opposition);
    // In opposition the winter decisions are different, and the tenants' feast costs Edric money.
    let winter = *w.decisions.keys().next().unwrap();
    let before = w.treasury;
    go(
        &mut w,
        EDRIC,
        Action::Decide {
            id: winter,
            option: 1,
        },
    );
    assert!(w.treasury < before);
    years_to_death(&mut w, [1, 2, 1]);
    to(&mut w, Spot::Tollhouse);
    go(
        &mut w,
        HUGH_VALE,
        Action::SettleCharter {
            option: CharterOption::RenewToHolt,
        },
    );
    assert_eq!(w.ending, Some(Ending::LongOpposition));
    assert!(w.reconciles());
}

#[test]
fn the_time_passes_in_order_and_nobody_learns_what_they_could_not_hear() {
    let mut w = World::new(1);
    to(&mut w, Spot::Guildhall);
    go(
        &mut w,
        EDRIC,
        Action::Promise {
            to: AGNES,
            term: bb_sim::world::promises::Term::OpenAudit,
        },
    );
    // Electors learn of public events only when word reaches them.
    years_to_death_prefix(&mut w);
    for e in &w.history {
        if let EventKind::MindChanged { who, .. } = e.kind {
            let cause = e.causes.first().expect("a change has a cause");
            assert!(
                w.history[cause.0 as usize].known_by.contains(&who),
                "{who:?} changed their mind before learning of its cause"
            );
        }
    }
    let times: Vec<Time> = w.history.iter().map(|e| e.at).collect();
    assert!(
        times.windows(2).all(|pair| pair[0] <= pair[1]),
        "events are in time order"
    );
    let letter_text = bb_sim::world::dialogue::YSABEL_LETTER_TEXT;
    assert!(letter_text.starts_with("Brother,\n\nI found Father's toll ledger."));
}

/// Advances the world through the first milestone so that the history is substantial.
fn years_to_death_prefix(w: &mut World) {
    go(
        w,
        EDRIC,
        Action::AdvanceTo {
            to: Milestone::Winter1462,
        },
    );
    let id = *w.decisions.keys().next().unwrap();
    go(w, EDRIC, Action::Decide { id, option: 2 });
}

#[test]
fn the_letter_reads_exactly_as_the_brief_has_it() {
    let brief = "Brother,\n\nI found Father's toll ledger. For every ten silver pieces collected at Heron Bridge, only six reached our treasury.\n\nBeran signed every page.\n\nThe ferryman has the other book. Speak to him before the vote.\n\nYsabel";
    assert_eq!(bb_sim::world::dialogue::YSABEL_LETTER_TEXT, brief);
}
