//! What lies ahead of the house, and the word it is given after a sitting. Both are read from the state of the
//! world and change nothing: the next things at stake, most pressing first, and a short moment with someone who
//! cares how the vote went.
use super::Stance;
use super::World;
use super::charter;
use super::dialogue::Flag;
use super::electors::{Candidate, ELECTORS};
use super::promises::{Promise, Status, Term};
use super::succession::{Milestone, Phase};
use super::toll::{Claim, Link, Subject};
use crate::ids::item;
use crate::ids::person::*;
use crate::{Event, EventId, EventKind, ItemId, Money, PersonId, Time};

/// Where a thing is dealt with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goto {
    /// The sitting of the council.
    Chamber,
    /// The matters waiting for an answer.
    Waiting,
    Promises,
    /// Letting the months pass.
    Time,
    Bridge,
    Family,
    /// Someone to be spoken with, wherever they are.
    Person(PersonId),
    /// The letter in hand, still sealed.
    Letter,
    /// The things carried, where they are read, set side by side and shown.
    Things,
}

/// One thing at stake.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aim {
    pub title: String,
    /// What to do, or what is coming.
    pub line: String,
    /// When it falls due, where it has a day.
    pub date: Option<Time>,
    pub goto: Goto,
}

/// A way forward offered after a sitting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    /// What the player says they will do.
    pub text: String,
    pub goto: Goto,
}

/// The word given when the council has risen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aftermath {
    pub result: EventId,
    pub speaker: PersonId,
    /// What they say, a paragraph at a time.
    pub said: Vec<String>,
    /// The strongest reasons recorded at the call, each under the name of who gave it.
    pub why: Vec<String>,
    pub ways: Vec<Way>,
}

fn aim(title: impl Into<String>, line: impl Into<String>, date: Option<Time>, goto: Goto) -> Aim {
    Aim {
        title: title.into(),
        line: line.into(),
        date,
        goto,
    }
}

/// The words for a promise: what is to be done, or why it will look after itself or cannot be done.
fn duty(w: &World, p: &Promise) -> Option<String> {
    Some(match p.term {
        Term::KeepSilence => return None,
        Term::GuildLiberties if !w.tolls_active || !w.skimmed => return None,
        Term::GuildLiberties => "Guild carts must cross free, with an open count.".into(),
        Term::RestoreTolls if w.warden == Some(ROLF) => {
            "The tolls are the Warden's now. This one will break.".into()
        }
        Term::RestoreTolls => "Reopen the tolls at the tollhouse.".into(),
        Term::OpenAudit => "Open the books to her.".into(),
        Term::GrainReserve { measures, gold } => format!(
            "Lock away {measures} measures and {} gold at the grain stores.",
            gold.whole_gold()
        ),
        Term::ChapelRepair { gold } => format!("Pay {} gold for the roof at Oakwood.", gold.whole_gold()),
    })
}

/// Where a promise is made good.
fn made_good(p: &Promise) -> Goto {
    match p.term {
        Term::RestoreTolls | Term::GuildLiberties => Goto::Bridge,
        Term::OpenAudit => Goto::Person(AGNES),
        _ => Goto::Promises,
    }
}

fn milestone_words(w: &World, m: Milestone) -> (&'static str, String) {
    let stores = format!(
        "Goldacre holds {} measures, {} locked away. Let time pass when you are ready.",
        w.grain.stock, w.grain.reserve
    );
    let idle = "Nothing waits on you. Let time pass when you are ready.".to_string();
    match m {
        Milestone::Winter1462 if w.warden == Some(ROLF) => (
            "Winter, and Rolf's levy",
            format!(
                "A levy is grain the Warden takes from the farms. Goldacre holds {} measures.",
                w.grain.stock
            ),
        ),
        Milestone::Winter1462 if w.grain_free() + w.grain.reserve < super::economy::WINTER_NEED => (
            "Winter is coming",
            format!(
                "Goldacre holds {} measures and the winter eats {}. A reserve promised to Maud would cover it.",
                w.grain.stock,
                super::economy::WINTER_NEED
            ),
        ),
        Milestone::Winter1462 => ("Winter is coming", stores),
        Milestone::Lent1463 => ("The spring sowing", idle),
        Milestone::Years1465 => ("The ferryman grows old", idle),
        Milestone::Years1468 => ("Holt & Sons grow", idle),
        Milestone::HughAdult => ("Hugh comes of age", idle),
        Milestone::Years1473 => ("Another wet spring", idle),
        Milestone::EdricDies => ("The years go on", idle),
    }
}

/// Hugh's business: the company's claim on the bridge.
fn heir_aims(w: &World, out: &mut Vec<Aim>) {
    let case = charter::case(w);
    if !case.heard_claim {
        let line = "Piers Holt claims the bridge. Nothing can be settled unheard.";
        out.push(aim("Hear Holt's claim", line, None, Goto::Person(PIERS)));
        return;
    }
    let next = charter::WITNESSES
        .into_iter()
        .find(|p| !case.witnesses.contains(p) && charter::will_testify(w, *p));
    if let Some(who) = next.filter(|_| !case.proof) {
        // "The mason" stands inside the sentence.
        let name = w.people[&who].name.replacen("The ", "the ", 1);
        let line = format!("Ask {name} what they saw, before you seal anything.");
        out.push(aim("Build the case", line, None, Goto::Person(who)));
    }
    let line = if case.proof {
        "The Crown would hear what you have. Seal the bridge one way or another.".to_string()
    } else {
        format!(
            "Holt will be gone for {} gold. The choice is yours.",
            case.price.whole_gold()
        )
    };
    out.push(aim("Settle the bridge", line, None, Goto::Bridge));
}

/// Before the vote: the open question, and what the evidence calls for next. `None` before the letter has been
/// taken, and once there is nothing further to find.
pub fn lead(w: &World) -> Option<Aim> {
    let me = w.player;
    if w.phase() != Phase::Campaign || me != EDRIC {
        return None;
    }
    let held = |i: ItemId| w.holder.get(&i) == Some(&me);
    let read = w.knows(me, |k| matches!(k, EventKind::LetterRead { .. }));
    let say = |title: &str, line: &str, goto: Goto| Some(aim(title, line, None, goto));
    if !read {
        return held(item::YSABEL_LETTER).then(|| {
            let line = "Break the seal.";
            aim("Ysabel's letter is unread", line, None, Goto::Letter)
        });
    }
    let seen = |i: ItemId| w.toll.inspected.contains(&i);
    let set = |l: Link| w.toll.compared.contains(&l);
    if item::EVIDENCE.into_iter().any(|i| held(i) && !seen(i)) {
        let line = "Read it among your things.";
        return say("Read what you carry", line, Goto::Things);
    }
    if !held(item::FERRY_BOOK) {
        let line = "The letter points to his second count.";
        return say("The ferryman holds the other book", line, Goto::Person(FERRYMAN));
    }
    if !held(item::GUILD_REGISTER) {
        let line = "The guild clerk keeps the register of firms.";
        return say("Who are H. & S.?", line, Goto::Person(CLERK));
    }
    if !set(Link::BeranDiverted) {
        let line = "Set the book beside the register.";
        return say("Lay the book by the register", line, Goto::Things);
    }
    if !held(item::MASON_TALLY) {
        let line = "The mason cut the stone for the piers.";
        return say("Was the stone ever carried?", line, Goto::Person(MASON));
    }
    if !set(Link::WorkNeverDone) {
        let line = "Set the tally beside the register.";
        return say("Lay the tally by the register", line, Goto::Things);
    }
    if w.claim(Subject::Beran) < Claim::Accused {
        let line = "You can make it good now.";
        return say("You can charge Beran", line, Goto::Things);
    }
    if !held(item::SEALED_ORDER) {
        let line = "Elinor keeps the archive keys.";
        return say("What did Father order?", line, Goto::Person(ELINOR));
    }
    None
}

/// What happened while the months passed, from what was recorded: the events from the `from`th on, and what
/// the stores and the treasury held when the wait began.
pub fn meanwhile(w: &World, from: usize, grain: i32, treasury: Money) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let began = w
        .history
        .iter()
        .skip(from)
        .map(|e| e.at.year())
        .min()
        .unwrap_or(w.now.year());
    let years = w.now.year() - began;
    let mut buried = 0;
    for e in w.history.iter().skip(from) {
        use EventKind::*;
        if let Census { deaths, .. } = e.kind {
            buried += u32::from(deaths);
            continue;
        }
        let told = matches!(
            e.kind,
            TownMood { .. }
                | Famine { .. }
                | Death { .. }
                | Married { .. }
                | PromiseDue { .. }
                | PromiseKept { .. }
                | PromiseBroken { .. }
                | DecisionLapsed { .. }
                | Appointed { .. }
                | OfficeLapsed { .. }
        );
        // His death is its own scene, not an item among the years' news.
        let his_death = matches!(
            e.kind,
            Death { of } if of == EDRIC
        ) || matches!(e.kind, OfficeLapsed { was } if was == EDRIC);
        // One feeling in most places is the feeling of the Vale, and is said once.
        if let TownMood { delta, why, .. } = &e.kind {
            let same = |k: &EventKind| matches!(k, TownMood { delta: d, why: y, .. } if y == why && (*d > 0) == (*delta > 0));
            if w.history.iter().skip(from).filter(|e| same(&e.kind)).count() > 3 {
                let feeling = if *delta > 0 { "took heart" } else { "grumbled" };
                let line = format!("The whole Vale {feeling} over {why}.");
                if !out.contains(&line) {
                    out.push(line);
                }
                continue;
            }
        }
        if told && !his_death {
            let line = w.describe(e);
            if !out.contains(&line) {
                out.push(line);
            }
        }
    }
    if buried > 0 {
        let who = if buried == 1 {
            "One old neighbour was".into()
        } else {
            format!("{buried} old neighbours were")
        };
        out.push(format!("{who} buried in the valley."));
    }
    if years > 0 {
        // Years show in the young first.
        let hugh = &w.people[&HUGH_VALE];
        if hugh.alive && w.player != HUGH_VALE {
            let age = w.now.year() - hugh.born;
            out.push(match age {
                ..=11 => format!("Hugh is {age}, and asks whose bridge it is."),
                12..=17 => format!("Hugh is {age}, and sits in when the accounts are read."),
                _ => format!("Hugh is {age}, a man grown, with opinions."),
            });
        }
        let mood = w.mood_of(crate::ids::place::GOLDACRE);
        out.push(
            match mood {
                ..=-15 => "Goldacre pays its rent and does not look up when you ride by.",
                -14..=14 => "Goldacre has no strong word for you, good or bad.",
                _ => "At Goldacre they come to the gate when you ride by.",
            }
            .to_string(),
        );
    }
    let broken = w
        .history
        .iter()
        .skip(from)
        .filter(|e| matches!(e.kind, EventKind::PromiseBroken { .. }))
        .count() as i32;
    if broken > 0 {
        let cost = broken * super::promises::BROKEN_COST;
        out.push(format!(
            "A broken word is talked of. It cost you {cost} standing."
        ));
    }
    let eaten = grain - w.grain.stock;
    if years > 0 {
        let harvest = match w.grain.stock - w.grain.reserve {
            ..560 => "The last harvest was thin",
            560..=640 => "The last harvest was fair",
            _ => "The last harvest was good",
        };
        out.push(format!(
            "{harvest}: Goldacre's barns hold {} measures.",
            w.grain.stock
        ));
    } else if eaten > 0 {
        out.push(format!(
            "{eaten} measures were eaten out of Goldacre's stores; {} are left.",
            w.grain.stock
        ));
    }
    let gold = w.treasury.whole_gold() - treasury.whole_gold();
    if gold != 0 {
        let way = if gold > 0 { "took in" } else { "paid out" };
        out.push(format!(
            "The treasury {way} {} gold, and holds {}.",
            gold.abs(),
            w.treasury.whole_gold()
        ));
    }
    // What waits comes last: it is what to do next.
    let waiting = |e: &&Event| matches!(e.kind, EventKind::DecisionOpened { .. });
    out.extend(w.history.iter().skip(from).filter(waiting).map(|e| w.describe(e)));
    if out.is_empty() {
        out.push("The weeks went quietly.".to_string());
    }
    out
}

/// Everything at stake now, the most pressing first. Empty only once the story is over.
pub fn aims(w: &World) -> Vec<Aim> {
    let mut out = Vec::new();
    let phase = w.phase();
    match phase {
        Phase::Ended => return out,
        Phase::Heir => heir_aims(w, &mut out),
        Phase::Campaign => {
            let (title, line) = if w.attempt > 0 {
                (
                    "The council sits again",
                    "Nobody has four yet. Win another voice.",
                )
            } else {
                ("The Succession Vote", "Four of the seven seats carry it.")
            };
            out.push(aim(title, line, Some(w.vote_at), Goto::Chamber));
            out.extend(lead(w));
        }
        Phase::Warden | Phase::Opposition | Phase::Vacant => {}
    }
    for p in w.promises.values() {
        let date = match p.status {
            Status::Made => p.term.due(),
            Status::Due => p.term.due().plus_days(7),
            Status::Kept | Status::Broken => continue,
        };
        if let Some(line) = duty(w, p) {
            let title = match p.status {
                Status::Due => format!("Due now: {}", w.people[&p.to].name),
                _ => format!("Your word to {}", w.people[&p.to].name),
            };
            out.push(aim(title, line, Some(date), made_good(p)));
        }
    }
    for d in w.decisions.values().filter(|d| d.answer.is_none()) {
        let line = if d.choices.iter().any(|c| c.rider) {
            format!("Answer it at {}, or send a rider.", d.at.name())
        } else {
            format!("Answer it at {}.", d.at.name())
        };
        out.push(aim(d.title.clone(), line, Some(d.deadline), Goto::Waiting));
    }
    if matches!(phase, Phase::Warden | Phase::Opposition | Phase::Vacant) {
        if w.claim(Subject::Beran) == Claim::Accused && w.people[&AGNES].alive {
            let line = "You charged Beran and have not made it good. Show Agnes the proof.";
            out.push(aim("An open accusation", line, None, Goto::Person(AGNES)));
        }
        let decided = w.flags.contains(&Flag::BridgeKeptUp);
        if phase == Phase::Warden && !w.tolls_active && !decided && w.decisions.is_empty() {
            let line = "Heron Bridge takes no toll. Settle it at the tollhouse.";
            out.push(aim("The silent bridge", line, None, Goto::Bridge));
        }
        if let Some(m) = Milestone::ALL.into_iter().find(|m| m.time() > w.now) {
            let (title, line) = milestone_words(w, m);
            out.push(aim(title, line, Some(m.time()), Goto::Time));
        }
        if w.people[&YSABEL].alive && w.people[&YSABEL].spouse.is_none() && w.treasury >= Money::gold(30) {
            let line = "Ysabel is unmarried. A match wins a household, and the talk of its neighbours.";
            out.push(aim("A marriage", line, None, Goto::Family));
        }
    }
    // By the day, and what has none after what has; the order above settles the rest.
    out.sort_by_key(|a| (a.date.is_none(), a.date));
    out
}

/// What an elector who named Rolf is like to deal with.
fn about_opponent(who: PersonId, speaker: PersonId) -> &'static str {
    match who {
        MAUD if speaker == ELINOR => {
            "Your mother counts what her tenants will eat before she counts her son."
        }
        YSABEL => "Ysabel named him. Go to her, Edric, and don't take a speech with you.",
        AGNES => "Agnes gives her voice to accounts, not to names. Bring her one she can check.",
        BERAN => "Beran sells. Either he was not paid, or he was charged.",
        OREN => "Oren goes with whoever remembers his chapel roof.",
        MAUD => "Mother counts what her tenants will eat before she counts her son.",
        SIR_HUGH => "Sir Hugh follows the surer voice, and it was not ours.",
        _ => "Look to who named him.",
    }
}

fn promise_line(w: &World, p: &Promise, lost: bool) -> String {
    let name = &w.people[&p.to].name;
    let due = p.term.due().date();
    match p.term {
        Term::RestoreTolls if lost => {
            format!("You offered {name} the tolls, and they are Rolf's to give now. He will remember it.")
        }
        Term::RestoreTolls => format!("{name} has your word on the tolls, by {due}."),
        Term::OpenAudit => format!("{name} has your word on the books."),
        Term::GrainReserve { .. } => format!("{name} has your word on the grain, by {due}."),
        Term::ChapelRepair { .. } => format!("{name} has your word on the chapel, by {due}."),
        Term::GuildLiberties => format!("{name} has your word for the guild's carts, by {due}."),
        Term::KeepSilence => format!("And {name} has your silence. Keep it or do not."),
    }
}

/// The last result the player has heard of.
fn heard_result(w: &World) -> Option<&Event> {
    w.known_to(w.player)
        .filter(|e| matches!(e.kind, EventKind::CouncilResult { .. }))
        .last()
}

/// The word given to Edric once he has the result of the latest sitting.
pub fn aftermath(w: &World) -> Option<Aftermath> {
    if w.player != EDRIC || w.ending.is_some() {
        return None;
    }
    let result = heard_result(w)?;
    let EventKind::CouncilResult {
        elected, edric, rolf, ..
    } = result.kind
    else {
        return None;
    };
    // The names called at that sitting.
    let votes: Vec<_> = w.history[..result.id.0 as usize]
        .iter()
        .rev()
        .take_while(|e| !matches!(e.kind, EventKind::SessionOpened { .. }))
        .filter_map(|e| match &e.kind {
            EventKind::VoteCast {
                by,
                candidate,
                proxy_of,
                reasons,
            } => Some((proxy_of.unwrap_or(*by), *candidate, reasons)),
            _ => None,
        })
        .collect();
    let won = elected == Some(Candidate::Edric);
    let lost = elected == Some(Candidate::Rolf) || (elected.is_none() && w.council_done);
    let against: Vec<PersonId> = ELECTORS
        .into_iter()
        .filter(|p| *p != ROLF)
        .filter(|p| votes.iter().any(|(q, c, _)| q == p && *c == Candidate::Rolf))
        .collect();
    let alive = |p: PersonId| w.people[&p].alive;
    let speaker = if alive(YSABEL) && !against.contains(&YSABEL) {
        YSABEL
    } else {
        ELINOR
    };
    let name = |p: PersonId| w.people[&p].name.clone();

    let mut said = vec![match elected {
        Some(Candidate::Edric) => {
            let chair = if speaker == YSABEL {
                "Father's"
            } else {
                "Your father's"
            };
            format!("You carried it, {edric} to {rolf}. {chair} chair, and none of it by blood.")
        }
        Some(Candidate::Rolf) => format!("They gave it to Rolf, {rolf} to {edric}. Sit a moment."),
        None if !w.council_done => format!(
            "Nobody has four. They sit again on {}, and it is not lost.",
            w.vote_at.date()
        ),
        None => {
            "They cannot choose, and they are done trying. Rolf keeps the chain until they can.".to_string()
        }
    }];
    // The opponent with the most weighty reason.
    let weight = |p: PersonId| {
        votes
            .iter()
            .find(|v| v.0 == p)
            .map_or(0, |v| v.2.iter().map(|r| r.weight.abs()).max().unwrap_or(0))
    };
    let chief = against
        .iter()
        .copied()
        .max_by_key(|p| (weight(*p), u16::MAX - p.0));
    match chief {
        Some(p) if !won => said.push(about_opponent(p, speaker).to_string()),
        Some(_) => {
            let names: Vec<String> = against.iter().map(|p| name(*p)).collect();
            said.push(format!("Not all of them. Against you: {}.", names.join(", ")));
        }
        None if won => said.push("Not a voice against you but his own.".to_string()),
        None => {}
    }
    // Anyone the house had counted its own when the table sat, and who named Rolf: who, and what weighed.
    let sat = w.history[..result.id.0 as usize]
        .iter()
        .rposition(|e| matches!(e.kind, EventKind::SessionOpened { .. }))
        .unwrap_or(0);
    for &p in &against {
        let counted = w.history[..sat]
            .iter()
            .filter(|e| e.known_by.contains(&EDRIC))
            .filter_map(|e| match e.kind {
                EventKind::MindChanged { who, to, .. } if who == p => Some(to),
                EventKind::LeaningLearned { who, leaning } if who == p => Some(leaning),
                _ => None,
            })
            .last()
            == Some(Stance::Supports);
        let why = votes.iter().find(|v| v.0 == p).and_then(|v| v.2.first());
        if let Some(why) = why.filter(|_| counted) {
            said.push(format!(
                "{} was counted yours and named Rolf. {}",
                name(p),
                why.text
            ));
        }
    }
    let open: Vec<&Promise> = w
        .promises
        .values()
        .filter(|p| matches!(p.status, Status::Made | Status::Due))
        .collect();
    said.extend(open.iter().map(|p| promise_line(w, p, lost)));
    if open.is_empty() && !won {
        said.push("You promised nobody anything. That is something to spend.".to_string());
    }

    let side = if won { Candidate::Edric } else { Candidate::Rolf };
    let mut reasons: Vec<(i32, PersonId, &str)> = votes
        .iter()
        .filter(|v| v.1 == side && v.0 != ROLF)
        .filter_map(|v| v.2.first().map(|r| (r.weight.abs(), v.0, r.text.as_str())))
        .collect();
    reasons.sort_by_key(|r| (-r.0, r.1.0));
    let why = reasons
        .into_iter()
        .take(3)
        .map(|(_, p, text)| format!("{}: {text}", name(p)))
        .collect();

    let way = |text: String, goto: Goto| Way { text, goto };
    let mut ways = Vec::new();
    if won {
        if let Some(p) = open.iter().find(|p| duty(w, p).is_some()) {
            ways.push(way(format!("Make good my word to {}.", name(p.to)), made_good(p)));
        }
        if !w.tolls_active {
            ways.push(way("Settle Heron Bridge.".into(), Goto::Bridge));
        }
        let short = w.grain_free() + w.grain.reserve < super::economy::WINTER_NEED;
        let promised = w
            .promises
            .values()
            .any(|p| matches!(p.term, Term::GrainReserve { .. }));
        if short && !promised && alive(MAUD) {
            ways.push(way(
                "Ask Maud what it takes to fill the barns before winter.".into(),
                Goto::Person(MAUD),
            ));
        } else {
            ways.push(way("Look to the stores before winter.".into(), Goto::Time));
        }
    } else {
        if let Some(p) = chief.filter(|p| alive(*p)) {
            ways.push(way(format!("Go and hear {}.", name(p)), Goto::Person(p)));
        }
        if !w.council_done {
            ways.push(way(
                "Be in the chamber when they sit again.".into(),
                Goto::Chamber,
            ));
        } else {
            if w.people[&YSABEL].spouse.is_none() && alive(YSABEL) && w.treasury >= Money::gold(30) {
                ways.push(way(
                    "Find a marriage that brings us friends.".into(),
                    Goto::Family,
                ));
            }
            ways.push(way("Make ready for winter under Rolf.".into(), Goto::Time));
            if ways.len() < 2 {
                ways.push(way("Go to the bridge and see what is left.".into(), Goto::Bridge));
            }
        }
    }
    ways.truncate(3);
    if elected.is_none() && w.council_done {
        for x in &mut ways {
            x.text = x.text.replace(" under Rolf", ", with Rolf keeping the chain");
        }
    }
    Some(Aftermath {
        result: result.id,
        speaker,
        said,
        why,
        ways,
    })
}
