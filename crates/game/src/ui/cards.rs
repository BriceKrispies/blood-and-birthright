//! The street's one card: who or what is before the player, and what can be done about it. The card draws it
//! and the interact keys carry it out, so both always agree.
use super::screens::bridge::Told;
use super::screens::{affairs, charges, kit, people, satchel};
use super::{Screen, Tap, UiCommand, widgets::Icon};
use bb_sim::ids::person::PIERS;
use bb_sim::ids::{item, person::YSABEL};
use bb_sim::world::council::CouncilMove;
use bb_sim::world::dialogue::Topic;
use bb_sim::world::journal::item_name;
use bb_sim::world::succession::{CharterStatus, Phase};
use bb_sim::{Action, ItemId, PersonId, Spot, World};

pub struct CardAct {
    pub key: &'static str,
    pub label: &'static str,
    pub icon: Option<Icon>,
    pub tap: Tap,
}

pub struct Card {
    /// The person shown, or `None` for the house's own business.
    pub who: Option<PersonId>,
    pub title: String,
    pub sub: String,
    /// The person's opinion of the house is shown beside their role.
    pub opinion: bool,
    /// At most two; the first is what the interact key does.
    pub acts: Vec<CardAct>,
}

fn act(key: &'static str, label: &'static str, icon: Option<Icon>, tap: Tap) -> CardAct {
    CardAct {
        key,
        label,
        icon,
        tap,
    }
}

/// Taking up an object close by, which shows it at once. Nothing is offered that the simulation would refuse,
/// and nothing once the object is gone from its place.
fn look(w: &World, object: ItemId) -> Option<(CardAct, String)> {
    let me = w.player;
    let run = |action: Action| Tap::Cmd(UiCommand::Act { actor: me, action });
    let obtain = Action::Obtain { item: object };
    w.check(me, &obtain).ok()?;
    // Its place among the things carried once taken, so that the page opens on it.
    let held = std::iter::once(item::YSABEL_LETTER)
        .chain(item::EVIDENCE)
        .filter(|i| *i == object || w.holder.get(i) == Some(&me))
        .position(|i| i == object)?;
    let keeper = w.people[w.holder.get(&object)?].name.clone();
    let sub = match w.obtain_fee(me, object) {
        Some(fee) if fee.0 > 0 => format!("{keeper} will let you, for {} gold.", fee.whole_gold()),
        _ => format!("{keeper} will let you."),
    };
    let tap = Tap::Seq(vec![
        run(obtain),
        run(Action::Inspect { item: object }),
        Tap::Push(Screen::Satchel),
        Tap::Pick(held),
    ]);
    Some((act("interact", "Take it up", Some(Icon::Journal), tap), sub))
}

pub fn card(w: &World, reach: Option<PersonId>, near: Option<ItemId>, letter_later: bool) -> Option<Card> {
    let me = w.player;
    let run = |action: Action| Tap::Cmd(UiCommand::Act { actor: me, action });
    let person = |who: PersonId, sub: String, acts| Card {
        who: Some(who),
        title: w.people[&who].name.clone(),
        sub,
        opinion: false,
        acts,
    };
    let role = |who| kit::role(w, who);
    // The seat at the vote comes before anything anyone holds out.
    let enter = Action::Council {
        step: CouncilMove::Enter,
    };
    if w.check(me, &enter).is_ok() {
        return Some(Card {
            who: None,
            title: "The council chamber".into(),
            sub: "The table is set.".into(),
            opinion: false,
            acts: vec![act("interact", "Take your seat", None, run(enter))],
        });
    }
    let offered = w
        .offers
        .iter()
        .find(|(i, to)| **to == me && reach.is_some() && w.holder.get(i).copied() == reach);
    // Someone over the line at the next spot is walked up to before anything passes between them.
    let close = |who: PersonId, tap: Tap| {
        if w.locate(who) == w.player_spot {
            tap
        } else {
            Tap::Seq(vec![Tap::Cmd(UiCommand::Approach(who)), tap])
        }
    };
    if let (Some((&object, _)), Some(from)) = (offered, reach) {
        let take = if object == item::YSABEL_LETTER {
            "Take the letter"
        } else {
            "Take it"
        };
        let acts = vec![
            act(
                "interact",
                take,
                Some(Icon::Envelope),
                close(from, run(Action::TakeOfferedItem { item: object, from })),
            ),
            act("card-second", "Speak first", None, people::speak(from)),
        ];
        return Some(Card {
            opinion: true,
            ..person(from, role(from), acts)
        });
    }
    // The unread letter is spoken of beside her. Elsewhere it is a mark on the Journal, and whoever stands in
    // front of the player has the card.
    if satchel::unread(w) && reach == Some(YSABEL) {
        let open = Action::ReadItem {
            item: item::YSABEL_LETTER,
        };
        // Kept for later, it stays on her card until it is read.
        let (first, sub, second) = if letter_later {
            (
                "Read the letter",
                "Her letter is unread.",
                act("card-second", "Speak", None, people::speak(YSABEL)),
            )
        } else {
            (
                "Break the seal",
                "Her letter is in your hand.",
                act("card-second", "Keep it for later", None, Tap::Later),
            )
        };
        let tap = Tap::Seq(vec![Tap::Push(Screen::Letter), run(open)]);
        let acts = vec![act("interact", first, Some(Icon::Envelope), tap), second];
        return Some(person(YSABEL, sub.into(), acts));
    }
    let who = reach.filter(|_| w.session.is_none());
    // Hugh's business at the booth: first the claim, then the table.
    let disputed = w.phase() == Phase::Heir && w.charter.status == CharterStatus::Disputed;
    if disputed && w.player_spot == Spot::Tollhouse {
        let speak = who.map(|who| act("card-second", "Speak", None, people::speak(who)));
        let (who, title, sub, first) = if w.claim_heard() {
            let sit = Tap::Tell(Told::Table, 0);
            let sub = "Those concerned are here.";
            (
                None,
                "The charter",
                sub,
                act("interact", "Sit down to it", Some(Icon::Book), sit),
            )
        } else {
            let hear = run(Action::Talk {
                with: PIERS,
                topic: Topic::Charter,
            });
            let sub = "He claims the bridge.";
            (
                Some(PIERS),
                "Piers Holt",
                sub,
                act("interact", "Hear his claim", Some(Icon::Book), hear),
            )
        };
        return Some(Card {
            who,
            title: title.into(),
            sub: sub.into(),
            opinion: false,
            acts: std::iter::once(first).chain(speak).collect(),
        });
    }
    // A matter that can be settled where the player stands is put to them there.
    let waiting = w
        .decisions
        .iter()
        .find(|(_, d)| d.answer.is_none() && d.at == w.player_spot);
    if let Some((&id, d)) = waiting.filter(|_| w.session.is_none()) {
        let open = affairs::hear(w, id);
        let mut acts = vec![act("interact", "Hear it", Some(Icon::Book), open)];
        if let Some(who) = who {
            acts.push(act("card-second", "Speak", None, people::speak(who)));
        }
        return Some(Card {
            who: w.speaker(id).map(|v| v.who),
            title: d.title.clone(),
            sub: "It waits for your answer.".into(),
            opinion: false,
            acts,
        });
    }
    if let Some((object, (first, sub))) = near.and_then(|o| Some((o, look(w, o)?))) {
        let mut acts = vec![first];
        if let Some(who) = who {
            acts.push(act("card-second", "Speak", None, people::speak(who)));
        }
        let mut title = item_name(object).to_string();
        title[..1].make_ascii_uppercase();
        return Some(Card {
            who: None,
            title,
            sub,
            opinion: false,
            acts,
        });
    }
    // What the house has to open or pay for is offered where it is done.
    if let Some(c) = charges::here(w).filter(|_| w.session.is_none()) {
        let (title, sub, first) = c.card();
        let open = Tap::Charge(c);
        let mut acts = vec![act("interact", first, Some(Icon::Book), open)];
        if let Some(who) = who {
            acts.push(act("card-second", "Speak", None, people::speak(who)));
        }
        return Some(Card {
            who: None,
            title: title.into(),
            sub: sub.into(),
            opinion: false,
            acts,
        });
    }
    let who = who?;
    let acts = vec![act("interact", "Speak", None, people::speak(who))];
    Some(Card {
        opinion: true,
        ..person(who, role(who), acts)
    })
}
