//! Complete headless campaigns through the public actions, one per route, and the failures a player can fall into.
mod common;
use bb_sim::ids::{item, person::*};
use bb_sim::world::council::{Answer, CouncilMove, Stage, Theme, view};
use bb_sim::world::dialogue::{Topic, lines_for};
use bb_sim::world::electors::{Candidate, Office};
use bb_sim::world::promises::{Pledge, Status, Term};
use bb_sim::world::succession::{CharterOption, Ending, Milestone, Phase};
use bb_sim::world::toll::{Claim, Response, Subject};
use bb_sim::{Action, EventKind, Money, PersonId, Spot, Stance, World};
use common::*;

fn talk(w: &mut World, with: PersonId, topic: Topic) {
    go(w, Action::Talk { with, topic });
}

fn take_and_read_letter(w: &mut World) {
    go(
        w,
        Action::TakeOfferedItem {
            item: item::YSABEL_LETTER,
            from: YSABEL,
        },
    );
    go(
        w,
        Action::ReadItem {
            item: item::YSABEL_LETTER,
        },
    );
}

fn collect(w: &mut World, object: bb_sim::ItemId) {
    go(w, Action::Obtain { item: object });
    go(w, Action::Inspect { item: object });
}

fn ferry_book(w: &mut World) {
    to(w, Spot::FerryLanding);
    collect(w, item::FERRY_BOOK);
}

fn guild_register(w: &mut World) {
    to(w, Spot::Guildhall);
    talk(w, CLERK, Topic::Ledger);
    collect(w, item::GUILD_REGISTER);
}

/// The letter, all four pieces and the comparisons between them, gathered on the first afternoon and next day.
fn investigate(w: &mut World) {
    take_and_read_letter(w);
    ferry_book(w);
    // The yard is a long ride; by the time he arrives the mason may have gone on to the chapel.
    while w.locate(MASON) != w.player_spot {
        to(w, w.locate(MASON));
    }
    talk(w, MASON, Topic::Ledger);
    collect(w, item::MASON_TALLY);
    to(w, Spot::Keep);
    go(
        w,
        Action::Persuade {
            who: ELINOR,
            topic: Topic::Archive,
        },
    );
    collect(w, item::SEALED_ORDER);
    at(w, 15, 8);
    guild_register(w);
    for (a, b) in [
        (item::FERRY_BOOK, item::GUILD_REGISTER),
        (item::MASON_TALLY, item::GUILD_REGISTER),
        (item::MASON_TALLY, item::SEALED_ORDER),
    ] {
        go(w, Action::Compare { a, b });
    }
}

/// Rolf has been buying the guild man and the bishop. Win them back with what each actually wants.
fn hold_the_waverers(w: &mut World) {
    to(w, Spot::Guildhall);
    go(
        w,
        Action::Appoint {
            to: SIR_HUGH,
            office: Office::GuildMaster,
        },
    );
    to(w, Spot::Cathedral);
    go(
        w,
        Action::Promise {
            to: OREN,
            term: Term::ChapelRepair {
                gold: Money::gold(40),
            },
        },
    );
}

fn investigation_campaign(seed: u64) -> World {
    let mut w = World::new(seed);
    investigate(&mut w);
    assert_eq!(w.claim(Subject::Beran), Claim::Suspected);
    at(&mut w, 16, 11);
    to(&mut w, Spot::Guildhall);
    for object in item::EVIDENCE {
        go(
            &mut w,
            Action::Present {
                item: object,
                to: AGNES,
            },
        );
    }
    assert_eq!(w.claim(Subject::Beran), Claim::Proven);
    assert_eq!(w.claim(Subject::Aldren), Claim::Proven);
    hold_the_waverers(&mut w);
    at(&mut w, 17, 9);
    sit(&mut w, Theme::Candour, Answer::Refute);
    w
}

fn hugh_asks(w: &mut World, who: PersonId) {
    if !w.people[&who].alive {
        return;
    }
    // Some hours find them at work and others at home, and riding takes time.
    for hour in [8, 11, 18] {
        let next = w.now.plus_days(1).date();
        let then = bb_sim::Time::at(next.year, next.month, next.day, hour, 0);
        go(w, Action::WaitUntil { at: then });
        to(w, w.locate(who));
        if w.locate(who) == w.player_spot {
            talk(w, who, Topic::Charter);
            return;
        }
    }
    panic!("{who:?} cannot be found");
}

fn hugh_hears_the_claim(w: &mut World) {
    hugh_asks(w, PIERS);
}

#[test]
fn investigation_route_wins_by_audit_and_returns_the_bridge() {
    let mut w = investigation_campaign(1);
    let (elected, edric, rolf) = result(&w);
    assert_eq!(elected, Some(Candidate::Edric), "{edric}/{rolf}: {:?}", votes(&w));
    assert!(
        votes(&w)
            .iter()
            .any(|(who, c, _)| *who == AGNES && *c == Candidate::Edric)
    );
    years(&mut w, &[0]);
    hugh_hears_the_claim(&mut w);
    hugh_asks(&mut w, CLERK);
    hugh_asks(&mut w, FERRYMAN);
    hugh_asks(&mut w, MASON);
    to(&mut w, Spot::Tollhouse);
    go(
        &mut w,
        Action::SettleCharter {
            option: CharterOption::ReturnToCrown,
        },
    );
    assert_eq!(w.ending, Some(Ending::LedgerKept));
    assert!(w.reconciles());
    let text = w.ending_text().join("\n");
    assert!(
        text.contains("17 October 1462") && text.contains("never carried"),
        "{text}"
    );
    assert!(text.contains("Lady Agnes"), "{text}");
}

#[test]
fn bargain_route_is_fast_needs_a_defence_and_leaves_its_bill() {
    // The bargain alone is not enough: it costs Sir Hugh, and Rolf takes the bishop.
    let mut alone = World::new(1);
    to(&mut alone, Spot::Guildhall);
    let tolls = Action::Promise {
        to: BERAN,
        term: Term::RestoreTolls,
    };
    go(&mut alone, tolls.clone());
    at(&mut alone, 18, 9);
    assert_eq!(result(&alone).0, Some(Candidate::Rolf), "{:?}", votes(&alone));

    let mut w = World::new(1);
    to(&mut w, Spot::Guildhall);
    go(&mut w, tolls);
    at(&mut w, 16, 11);
    hold_the_waverers(&mut w);
    at(&mut w, 17, 13);
    // Edric was not in the chamber; the result still follows from the simulation.
    assert_eq!(result(&w).0, Some(Candidate::Edric), "{:?}", votes(&w));
    to(&mut w, Spot::Tollhouse);
    go(&mut w, Action::EnactTolls { honest: false });
    assert!(
        w.promises
            .values()
            .any(|p| p.term == Term::RestoreTolls && p.status == Status::Kept)
    );
    years(&mut w, &[2]);
    let asked = w
        .decisions
        .values()
        .find(|d| d.title.contains("Heron Bridge"))
        .expect("the winter's question about the bridge");
    assert!(
        asked.prompt.contains("six come out"),
        "asked as if the tolls were not running: {}",
        asked.prompt
    );
    assert!(
        w.toll_totals().diverted.0 > 0,
        "the company still takes its tenth"
    );
    hugh_hears_the_claim(&mut w);
    to(&mut w, Spot::Tollhouse);
    go(
        &mut w,
        Action::SettleCharter {
            option: CharterOption::RenewToHolt,
        },
    );
    assert_eq!(w.ending, Some(Ending::HoltCharter));
    assert!(w.reconciles());
}

fn family_campaign(seed: u64) -> World {
    let mut w = World::new(seed);
    to(&mut w, Spot::Keep);
    go(
        &mut w,
        Action::Persuade {
            who: ELINOR,
            topic: Topic::Grain,
        },
    );
    go(
        &mut w,
        Action::Promise {
            to: MAUD,
            term: Term::GrainReserve {
                measures: 200,
                gold: Money::gold(60),
            },
        },
    );
    to(&mut w, Spot::GrainStores);
    let before = w.treasury;
    go(
        &mut w,
        Action::Endow {
            what: Pledge::GrainReserve,
        },
    );
    assert_eq!(before - w.treasury, Money::gold(60));
    at(&mut w, 16, 11);
    hold_the_waverers(&mut w);
    at(&mut w, 17, 9);
    sit(&mut w, Theme::Grain, Answer::Admit);
    w
}

#[test]
fn family_route_earns_maud_without_beran_and_changes_the_winter() {
    // Maud's word alone is not enough either: Rolf buys two of those Edric counted on.
    let mut alone = World::new(1);
    to(&mut alone, Spot::Keep);
    let reserve = Term::GrainReserve {
        measures: 200,
        gold: Money::gold(60),
    };
    go(
        &mut alone,
        Action::Promise {
            to: MAUD,
            term: reserve,
        },
    );
    at(&mut alone, 18, 9);
    assert_eq!(result(&alone).0, Some(Candidate::Rolf), "{:?}", votes(&alone));

    let mut w = family_campaign(1);
    assert_eq!(result(&w).0, Some(Candidate::Edric), "{:?}", votes(&w));
    assert!(!w.promises.values().any(|p| p.term == Term::RestoreTolls));
    years(&mut w, &[1]);
    assert!(
        !w.history
            .iter()
            .any(|e| matches!(e.kind, EventKind::Famine { .. }))
    );
    let mut lean = World::new(1);
    go(
        &mut lean,
        Action::AdvanceTo {
            to: Milestone::Winter1462,
        },
    );
    assert!(
        lean.history
            .iter()
            .any(|e| matches!(e.kind, EventKind::Famine { .. }))
    );

    hugh_hears_the_claim(&mut w);
    to(&mut w, Spot::Tollhouse);
    let buy = Action::SettleCharter {
        option: CharterOption::BuyOut,
    };
    assert!(
        w.apply(HUGH_VALE, buy).is_err(),
        "nothing binding before asking or bargaining"
    );
    // With no papers at all, a partnership with the guild is still open.
    hugh_asks(&mut w, CLERK);
    to(&mut w, Spot::Tollhouse);
    let next = w.now.plus_days(1).date();
    let morning = bb_sim::Time::at(next.year, next.month, next.day, 10, 0);
    go(&mut w, Action::WaitUntil { at: morning });
    go(
        &mut w,
        Action::Negotiate {
            option: CharterOption::SharedLease,
        },
    );
    go(
        &mut w,
        Action::SettleCharter {
            option: CharterOption::SharedLease,
        },
    );
    assert_eq!(w.ending, Some(Ending::SharedBridge));
    assert!(w.reconciles());
}

#[test]
fn defeat_route_keeps_the_estates_and_offers_a_different_winter() {
    let mut w = World::new(1);
    at(&mut w, 18, 9);
    assert_eq!(result(&w).0, Some(Candidate::Rolf));
    assert_eq!(w.phase(), Phase::Opposition);
    to(&mut w, Spot::Tollhouse);
    assert!(w.apply(EDRIC, Action::EnactTolls { honest: true }).is_err());
    go(
        &mut w,
        Action::AdvanceTo {
            to: Milestone::Winter1462,
        },
    );
    let out: Vec<String> = w.decisions.values().map(|d| d.title.clone()).collect();
    let warden = {
        let mut w = investigation_campaign(1);
        go(
            &mut w,
            Action::AdvanceTo {
                to: Milestone::Winter1462,
            },
        );
        w.decisions.values().map(|d| d.title.clone()).collect::<Vec<_>>()
    };
    assert_eq!((out.len(), warden.len()), (3, 3));
    assert!(out.iter().all(|t| !warden.contains(t)), "{out:?} / {warden:?}");
    let before = w.treasury;
    decide_all(&mut w, &[0]);
    assert!(w.treasury < before, "opposition costs money");
    years(&mut w, &[0]);
    assert!(w.owner.values().all(|o| *o == HUGH_VALE));
    assert_eq!(w.warden, Some(ROLF).filter(|r| w.people[r].alive));
    hugh_hears_the_claim(&mut w);
    to(&mut w, Spot::Tollhouse);
    go(
        &mut w,
        Action::SettleCharter {
            option: CharterOption::RenewToHolt,
        },
    );
    assert!(matches!(
        w.ending,
        Some(Ending::LongOpposition | Ending::HoltCharter)
    ));
    assert!(w.reconciles());
}

#[test]
fn a_missed_vote_is_decided_without_him_and_brought_by_a_rider() {
    let mut w = World::new(2);
    to(&mut w, Spot::Village);
    at(&mut w, 17, 12);
    assert!(w.council_done);
    let knows_result = |w: &World| w.knows(EDRIC, |k| matches!(k, EventKind::CouncilResult { .. }));
    assert!(!knows_result(&w), "word has to travel to Oakwood");
    assert!(w.knows(MILLER, |k| matches!(k, EventKind::CouncilResult { .. })));
    assert!(!w.knows(MILLER, |k| matches!(k, EventKind::VoteCast { .. })));
    at(&mut w, 17, 16);
    assert!(knows_result(&w));
    assert!(w.knows(EDRIC, |k| matches!(k, EventKind::VoteCast { .. })));
    assert!(w.journal(EDRIC).iter().any(|e| e.text.starts_with("A rider")));
}

#[test]
fn a_refused_letter_can_be_asked_for_again_or_sent_for() {
    let decline = Action::DeclineOffer {
        item: item::YSABEL_LETTER,
        from: YSABEL,
    };
    let mut w = World::new(3);
    go(&mut w, decline.clone());
    assert_eq!(w.holder[&item::YSABEL_LETTER], YSABEL);
    assert!(
        lines_for(&w, EDRIC, YSABEL)[0]
            .text
            .starts_with("You didn't want it")
    );
    talk(&mut w, YSABEL, Topic::Letter);
    take_and_read_letter(&mut w);

    let mut far = World::new(3);
    go(&mut far, decline);
    to(&mut far, Spot::Keep);
    go(
        &mut far,
        Action::SendMessenger {
            to: YSABEL,
            topic: Topic::Letter,
        },
    );
    let later = far.now.plus_minutes(120);
    go(&mut far, Action::WaitUntil { at: later });
    take_and_read_letter(&mut far);
}

#[test]
fn an_accusation_made_too_soon_hurts_the_innocent_and_proves_nothing() {
    let mut w = World::new(4);
    take_and_read_letter(&mut w);
    ferry_book(&mut w);
    go(
        &mut w,
        Action::Accuse {
            subject: Subject::Beran,
        },
    );
    assert_eq!(w.claim(Subject::Beran), Claim::Accused);
    assert_eq!(w.toll.response, Some(Response::Deny), "Beran answers for himself");
    let harmed = w.history.iter().find_map(|e| match e.kind {
        EventKind::InnocentHarmed { who } => Some(who),
        _ => None,
    });
    let victim = &w.people[&harmed.expect("somebody paid")];
    assert_eq!(victim.opinion, -80);
    assert!(
        w.apply(
            EDRIC,
            Action::Accuse {
                subject: Subject::Beran
            }
        )
        .is_err()
    );
}

#[test]
fn a_broken_promise_costs_influence_and_is_remembered() {
    let mut w = World::new(5);
    to(&mut w, Spot::Cathedral);
    at(&mut w, 15, 8);
    go(
        &mut w,
        Action::Promise {
            to: OREN,
            term: Term::ChapelRepair {
                gold: Money::gold(40),
            },
        },
    );
    let (influence, opinion) = (w.influence, w.people[&OREN].opinion);
    go(
        &mut w,
        Action::AdvanceTo {
            to: Milestone::Winter1462,
        },
    );
    decide_all(&mut w, &[2]);
    go(
        &mut w,
        Action::AdvanceTo {
            to: Milestone::Years1465,
        },
    );
    assert!(w.promises.values().any(|p| p.status == Status::Broken));
    assert!(w.influence <= influence - 10);
    assert!(w.people[&OREN].opinion < opinion);
    assert_eq!(w.leaning(OREN), Stance::Opposes);
}

#[test]
fn the_sitting_is_played_step_by_step_and_allegiance_moves_for_stated_reasons() {
    let mut w = World::new(1);
    to(&mut w, Spot::CouncilChamber);
    at(&mut w, 17, 11);
    step(&mut w, CouncilMove::Enter);
    let v = view(&w).expect("open");
    assert_eq!(v.stage, Stage::Arrivals);
    assert!(
        v.line.contains("sends Bishop Oren to speak for her"),
        "{}",
        v.line
    );
    step(&mut w, CouncilMove::Open);
    let before = w.verdict_of(AGNES).score;
    step(&mut w, CouncilMove::Speak(Theme::Candour));
    assert!(w.verdict_of(AGNES).score > before);
    let v = view(&w).expect("open");
    assert_eq!((v.stage, v.speaker), (Stage::Challenge, AGNES));
    step(&mut w, CouncilMove::Answer(Answer::Pledge));
    assert!(w.promises.values().any(|p| p.term == Term::OpenAudit));
    assert!(w.verdict_of(AGNES).reasons.iter().any(|r| r.weight > 0));
    step(&mut w, CouncilMove::Rest);
    step(&mut w, CouncilMove::Call);
    assert_eq!(votes(&w).len(), 1);
    assert_eq!(view(&w).expect("open").stage, Stage::Voting);
    // Walking out leaves the table to finish without him.
    to(&mut w, Spot::Market);
    assert!(w.session.is_none() && w.council_done);
    assert_eq!(votes(&w).len(), 7);
}

#[test]
fn the_three_two_two_opening_is_derived_and_each_elector_judges_for_themselves() {
    let w = World::new(1);
    let count = |s| w.council.values().filter(|x| **x == s).count();
    assert_eq!(
        (
            count(Stance::Supports),
            count(Stance::Undecided),
            count(Stance::Opposes)
        ),
        (3, 2, 2)
    );
    let mut judgements = std::collections::BTreeSet::new();
    for who in bb_sim::world::electors::ELECTORS {
        assert_eq!(w.council[&who], w.leaning(who), "{who:?}");
        assert_eq!(
            w.known_stance(EDRIC, who).map(|k| k.stance),
            Some(w.council[&who])
        );
        let reasons: Vec<String> = w.verdict_of(who).reasons.iter().map(|r| r.text.clone()).collect();
        assert!(judgements.insert(reasons), "{who:?} is a copy of another");
    }
}

#[test]
fn offices_serve_aims_offend_others_and_use_the_right_pronoun() {
    let mut w = World::new(1);
    let (beran, hugh) = (w.verdict_of(BERAN).score, w.verdict_of(SIR_HUGH).score);
    let income = w.monthly_income();
    go(
        &mut w,
        Action::Appoint {
            to: AGNES,
            office: Office::Auditor,
        },
    );
    assert!(w.monthly_income() < income, "an office costs money");
    to(&mut w, Spot::Guildhall);
    at(&mut w, 15, 9);
    assert!(w.verdict_of(BERAN).score < beran, "an auditor offends him");
    assert_eq!(w.verdict_of(SIR_HUGH).score.signum(), hugh.signum());
    assert!(
        w.verdict_of(AGNES)
            .reasons
            .iter()
            .any(|r| r.text.contains("gave her"))
    );
}

#[test]
fn every_principal_has_something_to_say_in_every_season() {
    let speakers = [
        YSABEL, MAUD, ELINOR, BERAN, ROLF, AGNES, OREN, SIR_HUGH, FERRYMAN, MASON, CLERK,
    ];
    let check = |w: &World, who: &[PersonId]| {
        for p in who.iter().filter(|p| w.people[p].alive) {
            let beats = lines_for(w, w.player, *p);
            assert!(
                !beats.is_empty() && !beats[0].replies.is_empty(),
                "{p:?} {:?}",
                w.phase()
            );
        }
    };
    let mut w = World::new(1);
    check(&w, &speakers);
    at(&mut w, 18, 9);
    check(&w, &speakers);
    let mut won = investigation_campaign(1);
    check(&won, &speakers);
    years(&mut won, &[0]);
    check(&won, &speakers);
    check(&won, &[PIERS]);
}

#[test]
fn chronicles_differ_with_the_run_and_read_as_a_story() {
    let finish = |mut w: World| {
        years(&mut w, &[0]);
        hugh_hears_the_claim(&mut w);
        to(&mut w, Spot::Tollhouse);
        go(
            &mut w,
            Action::SettleCharter {
                option: CharterOption::RenewToHolt,
            },
        );
        w.ending_text()
    };
    let audit = finish(investigation_campaign(1));
    let family = finish(family_campaign(1));
    let shared = audit.iter().filter(|p| family.contains(p)).count();
    assert!(shared <= 4, "{shared} paragraphs alike:\n{audit:#?}\n{family:#?}");
    assert!(family.join(" ").contains("a barn of grain"));
}

#[test]
fn the_letter_reads_exactly_as_the_brief_has_it() {
    let brief = "Brother,\n\nI found Father's toll ledger. For every ten silver pieces collected at Heron Bridge, only six reached our treasury.\n\nBeran signed every page.\n\nThe ferryman has the other book. Speak to him before the vote.\n\nYsabel";
    assert_eq!(bb_sim::world::dialogue::YSABEL_LETTER_TEXT, brief);
}

/// Edric campaigns on the guild and the bishop alone, gathers nothing, and leaves Hugh to find it out.
fn heir_without_papers(seed: u64) -> World {
    let mut w = World::new(seed);
    years(&mut w, &[0]);
    hugh_hears_the_claim(&mut w);
    w
}

fn settle(w: &mut World, option: CharterOption) -> Result<(), bb_sim::Refusal> {
    to(w, Spot::Tollhouse);
    w.apply(HUGH_VALE, Action::SettleCharter { option }).map(|_| ())
}

#[test]
fn hugh_can_build_the_case_himself_if_the_witnesses_lived() {
    // A seed in which the ferryman, the mason and the clerk are still alive in 1476.
    let mut w = (0..40)
        .map(heir_without_papers)
        .find(|w| [FERRYMAN, MASON, CLERK].iter().all(|p| w.people[p].alive))
        .expect("some seed spares them");
    assert!(settle(&mut w, CharterOption::ReturnToCrown).is_err());
    for (who, object) in [
        (FERRYMAN, item::FERRY_BOOK),
        (MASON, item::MASON_TALLY),
        (CLERK, item::GUILD_REGISTER),
    ] {
        hugh_asks(&mut w, who);
        go(&mut w, Action::Obtain { item: object });
    }
    settle(&mut w, CharterOption::ReturnToCrown).expect("papers and living witnesses are enough");
    assert_eq!(w.ending, Some(Ending::LedgerKept));
}

#[test]
fn dead_witnesses_and_thin_papers_close_off_solutions() {
    let mut w = (0..60)
        .map(heir_without_papers)
        .find(|w| !w.people[&FERRYMAN].alive)
        .expect("some seed loses the ferryman");
    // Nobody fetched the book while he lived, so it is not Hugh's and he cannot speak to it.
    let case = bb_sim::world::charter::case(&w);
    assert!(!case.proof && !case.witnesses.contains(&FERRYMAN));
    assert!(lines_for(&w, HUGH_VALE, FERRYMAN).is_empty());
    assert!(
        w.apply(
            HUGH_VALE,
            Action::Obtain {
                item: item::FERRY_BOOK
            }
        )
        .is_err()
    );
}

#[test]
fn the_price_of_the_company_falls_with_what_hugh_can_show_it() {
    let mut w = investigation_campaign(1);
    years(&mut w, &[0]);
    hugh_hears_the_claim(&mut w);
    let price = |w: &World| bb_sim::world::charter::case(w).price;
    let before = price(&w);
    for object in [item::GUILD_REGISTER, item::MASON_TALLY] {
        to(&mut w, Spot::Tollhouse);
        while w.locate(PIERS) != Spot::Tollhouse {
            let next = w.now.plus_days(1).date();
            let at = bb_sim::Time::at(next.year, next.month, next.day, 10, 0);
            go(&mut w, Action::WaitUntil { at });
        }
        go(
            &mut w,
            Action::Present {
                item: object,
                to: PIERS,
            },
        );
    }
    assert!(price(&w) < before);
    go(
        &mut w,
        Action::Negotiate {
            option: CharterOption::BuyOut,
        },
    );
    let funds = w.treasury;
    let asked = price(&w);
    settle(&mut w, CharterOption::BuyOut).expect("affordable once he has been shown the papers");
    assert_eq!(funds - w.treasury, asked);
    assert_eq!(w.ending, Some(Ending::BridgeBought));
    assert!(w.reconciles());
}

#[test]
fn a_bridge_kept_up_and_a_register_in_hand_let_hugh_free_the_crossing() {
    let mut w = investigation_campaign(1);
    years(&mut w, &[0]);
    hugh_hears_the_claim(&mut w);
    hugh_asks(&mut w, CLERK);
    hugh_asks(&mut w, AGNES);
    hugh_asks(&mut w, YSABEL);
    settle(&mut w, CharterOption::FreeBridge).expect("funds, register, upkeep and a witness");
    assert_eq!(w.ending, Some(Ending::FreeBridge));
    assert!(!w.tolls_active && w.reconciles());
}

#[test]
fn a_rider_fetches_an_elector_and_the_rival_sends_him_back() {
    let mut w = World::new(1);
    go(
        &mut w,
        Action::SendMessenger {
            to: BERAN,
            topic: Topic::Audience,
        },
    );
    go(
        &mut w,
        Action::SendMessenger {
            to: ROLF,
            topic: Topic::Audience,
        },
    );
    let later = w.now.plus_minutes(90);
    go(&mut w, Action::WaitUntil { at: later });
    assert_eq!(w.locate(BERAN), w.player_spot);
    assert!(
        w.journal(EDRIC)
            .iter()
            .any(|e| e.text.contains("sent the rider back"))
    );
}

/// Everyone who speaks is alive and where Hugh stands, and everything said rests on something that happened.
fn assert_told(w: &World, told: &[bb_sim::world::dispute::Line]) {
    for l in told {
        assert!(w.people[&l.who].alive, "{}: the dead speak", l.text);
        assert_eq!(
            w.locate(l.who),
            w.player_spot,
            "{}: said by someone elsewhere",
            l.text
        );
        assert!(!l.from.is_empty(), "{}: nothing behind it", l.text);
        assert!(l.from.iter().all(|e| (e.0 as usize) < w.history.len()));
    }
}

fn said(lines: &[bb_sim::world::dispute::Line]) -> String {
    lines
        .iter()
        .map(|l| l.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// From Edric's death to every seal, checking what is said on the way.
fn play_the_dispute(mut w: World) {
    let news = w.news_of_the_death();
    assert!(!news.is_empty(), "somebody tells him");
    assert_told(&w, &news);
    hugh_hears_the_claim(&mut w);
    assert_told(&w, &w.company_claim());
    // Every beat of the claim can be answered, and in two or three ways.
    for l in w.company_claim() {
        assert!((2..=3).contains(&l.retorts.len()), "no answer to: {}", l.text);
    }
    for (who, object) in [
        (FERRYMAN, Some(item::FERRY_BOOK)),
        (MASON, Some(item::MASON_TALLY)),
        (CLERK, Some(item::GUILD_REGISTER)),
        (AGNES, None),
        (YSABEL, None),
        (ELINOR, None),
        (SIR_HUGH, None),
        (BERAN, None),
        (OREN, None),
    ] {
        if !w.people[&who].alive {
            continue;
        }
        hugh_asks(&mut w, who);
        let told = w.testimony(who);
        assert!(!told.is_empty(), "{who:?} says nothing");
        assert_told(&w, &told);
        if let Some(item) = object
            && w.holder[&item] != HUGH_VALE
            && w.check(HUGH_VALE, &Action::Obtain { item }).is_ok()
        {
            go(&mut w, Action::Obtain { item });
        }
    }
    to(&mut w, Spot::Tollhouse);
    for item in [item::GUILD_REGISTER, item::MASON_TALLY] {
        if w.holder[&item] == HUGH_VALE {
            go(&mut w, Action::Present { item, to: PIERS });
        }
    }
    for option in [CharterOption::BuyOut, CharterOption::SharedLease] {
        go(&mut w, Action::Negotiate { option });
        assert_told(&w, &w.answer_to_terms().into_iter().collect::<Vec<_>>());
    }
    assert_told(&w, &w.at_the_table());
    for p in w.table() {
        assert_eq!(w.locate(p), Spot::Tollhouse, "{p:?} has left the table");
    }
    // Whichever seal Hugh names, those at the table answer it, and what they say rests on something.
    for option in [
        CharterOption::RenewToHolt,
        CharterOption::ReturnToCrown,
        CharterOption::BuyOut,
        CharterOption::SharedLease,
        CharterOption::FreeBridge,
    ] {
        let answers = w.seal_answers(option);
        assert!(!answers.is_empty(), "{option:?}: nobody answers it");
        assert_told(&w, &answers);
    }
    for (option, ending) in [
        (CharterOption::RenewToHolt, None),
        (CharterOption::ReturnToCrown, Some(Ending::LedgerKept)),
        (CharterOption::BuyOut, Some(Ending::BridgeBought)),
        (CharterOption::SharedLease, Some(Ending::SharedBridge)),
        (CharterOption::FreeBridge, Some(Ending::FreeBridge)),
    ] {
        let mut after = w.clone();
        settle(&mut after, option).unwrap_or_else(|e| panic!("{option:?}: {e}"));
        let rolf = after.warden == Some(ROLF);
        let expected = ending.unwrap_or(if rolf {
            Ending::LongOpposition
        } else {
            Ending::HoltCharter
        });
        assert_eq!(after.ending, Some(expected));
        assert!(!after.last_words().is_empty());
        assert_told(&after, &after.last_words());
        for p in after.gathering() {
            assert!(after.people[&p].alive);
        }
        let causes = after.consequences();
        assert!(!causes.is_empty() && causes.iter().all(|c| !c.1.is_empty()));
    }
}

#[test]
fn a_wardens_heir_can_set_any_of_the_seals_and_hears_only_what_happened() {
    let mut w = (1..40)
        .map(|seed| {
            let mut w = investigation_campaign(seed);
            years(&mut w, &[0]);
            w
        })
        .find(|w| [FERRYMAN, MASON, CLERK].iter().all(|p| w.people[p].alive))
        .expect("some seed spares them");
    let claim = said(&w.clone().company_claim());
    assert!(claim.contains("proved"), "the audit is thrown at him: {claim}");
    w.player_spot = Spot::Keep;
    play_the_dispute(w);
}

#[test]
fn a_loser_s_heir_can_set_any_of_the_seals_and_hears_only_what_happened() {
    let w = (0..80)
        .map(|seed| {
            let mut w = World::new(seed);
            // The piers mended, the ferryman pensioned, the boy bound to the guild, the masons paid.
            for m in Milestone::ALL {
                if w.now < m.time() {
                    go(&mut w, Action::AdvanceTo { to: m });
                }
                if w.player == EDRIC {
                    let open: Vec<_> = w
                        .decisions
                        .iter()
                        .filter(|(_, d)| d.answer.is_none())
                        .map(|(&id, d)| (id, d.at, d.title.clone()))
                        .collect();
                    for (id, at, title) in open {
                        to(&mut w, at);
                        let option = if title == "What Hugh is to learn" { 2 } else { 0 };
                        if w.decisions[&id].answer.is_none() {
                            let who = w.player;
                            let option = [option, 2]
                                .into_iter()
                                .find(|&option| w.check(who, &Action::Decide { id, option }).is_ok())
                                .expect("one is open");
                            go(&mut w, Action::Decide { id, option });
                        }
                    }
                }
            }
            w
        })
        .find(|w| w.warden == Some(ROLF) && [FERRYMAN, MASON, CLERK].iter().all(|p| w.people[p].alive))
        .expect("some seed leaves Rolf in the chair and the witnesses alive");
    let claim = said(&w.company_claim());
    // He never took the letter, held no audit and accused nobody.
    assert!(!claim.contains("proved") && !claim.contains("accused"), "{claim}");
    let mut at_the_booth = w.clone();
    at_the_booth.player_spot = Spot::Tollhouse;
    assert!(!said(&at_the_booth.testimony(YSABEL)).contains("he read it"));
    assert!(!said(&at_the_booth.testimony(AGNES)).contains("audit I certified"));
    play_the_dispute(w);
}

#[test]
fn a_wedding_binds_a_household_and_the_town_hears_who_is_warden() {
    let mut w = family_campaign(3);
    let resident = |w: &World, at: bb_sim::PlaceId| {
        w.people
            .iter()
            .find(|(id, p)| {
                id.0 >= bb_sim::ids::person::FIRST_RESIDENT
                    && p.alive
                    && p.home.place() == at
                    && p.born < 1446
            })
            .map(|(id, _)| *id)
            .unwrap()
    };
    let there = resident(&w, bb_sim::ids::place::OAKWOOD);
    let after = w.vote_at.plus_days(3);
    go(&mut w, Action::WaitUntil { at: after });
    assert!(
        w.knows(there, |k| matches!(k, bb_sim::EventKind::CouncilResult { .. })),
        "Oakwood never heard who won"
    );
    let suitors: Vec<_> = w
        .people
        .keys()
        .copied()
        .filter(|b| {
            let a = Action::ArrangeMarriage { a: YSABEL, b: *b };
            w.check(EDRIC, &a).is_ok()
        })
        .collect();
    assert!(suitors.len() >= 3, "only {} matches", suitors.len());
    let b = suitors[0];
    let (standing, house) = (w.influence, w.people[&b].house);
    let mood = w.households[&house].mood;
    go(&mut w, Action::ArrangeMarriage { a: YSABEL, b });
    assert!(w.influence > standing && w.households[&house].mood > mood);
}

/// A reply that lays a paper before Holt is one the rules allow, and it does to his price what he says it does.
#[test]
fn a_paper_laid_before_holt_in_the_claim_brings_his_price_to_what_he_names() {
    let mut w = investigation_campaign(1);
    years(&mut w, &[0]);
    hugh_hears_the_claim(&mut w);
    to(&mut w, Spot::Tollhouse);
    let offered: Vec<_> = w
        .company_claim()
        .iter()
        .flat_map(|l| l.retorts.iter())
        .filter_map(|r| r.action.clone())
        .collect();
    assert_eq!(offered.len(), 2, "the register and the tally");
    for action in offered {
        let answer = w
            .company_claim()
            .iter()
            .flat_map(|l| l.retorts.clone())
            .find(|r| r.action.as_ref() == Some(&action))
            .expect("still offered")
            .answer;
        go(&mut w, action);
        let price = bb_sim::world::charter::case(&w).price.whole_gold();
        assert!(answer.contains(&format!("Say {price} gold")), "{price}: {answer}");
    }
}

/// Carries a campaign to the spring of 1473 and puts Edric in front of his grown son.
fn father_and_son(mut w: World, prefer: &[u8]) -> World {
    for m in Milestone::ALL {
        if w.now < m.time() && m != Milestone::EdricDies {
            go(&mut w, Action::AdvanceTo { to: m });
            decide_all(&mut w, prefer);
        }
    }
    let there = w.locate(HUGH_VALE);
    to(&mut w, there);
    w
}

/// The last talk: he is asked, he says one thing drawn from what Edric did, Edric answers, and it is over.
fn last_talk(mut w: World) -> String {
    let beats = lines_for(&w, EDRIC, HUGH_VALE);
    let at = beats.len() - 1;
    let ask = beats[at].replies[1].action.clone().expect("he can be asked");
    go(&mut w, ask);
    let beats = lines_for(&w, EDRIC, HUGH_VALE);
    assert_eq!(beats.len(), at + 1, "one thing takes the question's place");
    let said = beats[at].text;
    let answer = beats[at].replies[0]
        .action
        .clone()
        .expect("answering him is kept");
    go(&mut w, answer);
    let beats = lines_for(&w, EDRIC, HUGH_VALE);
    assert_eq!(beats.len(), at + 1);
    assert_ne!(beats[at].text, said, "it is not said twice");
    said.to_string()
}

#[test]
fn the_last_talk_follows_what_edric_did() {
    // An audit that proved it on Aldren weighs more than anything else.
    let audited = last_talk(father_and_son(investigation_campaign(1), &[0]));
    assert!(audited.contains("your own father"), "{audited}");
    // With no letter and no audit, it is what he did in the winters between.
    let plain = last_talk(father_and_son(World::new(1), &[0]));
    assert!(!plain.contains("prove"), "{plain}");
    let turned_away = last_talk(father_and_son(World::new(1), &[1]));
    assert!(plain != audited && turned_away != audited);
}

/// A son of twenty is not given a child's lines.
#[test]
fn the_boy_grows_out_of_what_he_said() {
    let w = father_and_son(World::new(1), &[0]);
    for beat in lines_for(&w, EDRIC, HUGH_VALE) {
        assert!(!beat.text.contains("horses") && !beat.text.contains("Whose bridge"));
    }
}
