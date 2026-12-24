//! The street's one card: who or what is before the player, and what can be done about it. The card draws it
//! and the interact keys carry it out, so both always agree.
use super::screens::{kit, people, satchel};
use super::{Screen, Tap, UiCommand, widgets::Icon};
use bb_sim::ids::{item, person::YSABEL};
use bb_sim::world::council::CouncilMove;
use bb_sim::{Action, PersonId, World};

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

pub fn card(w: &World, reach: Option<PersonId>, letter_later: bool) -> Option<Card> {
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
                run(Action::TakeOfferedItem { item: object, from }),
            ),
            act("card-second", "Speak first", None, people::speak(from)),
        ];
        return Some(Card {
            opinion: true,
            ..person(from, role(from), acts)
        });
    }
    if satchel::unread(w) && !letter_later {
        let open = Action::ReadItem {
            item: item::YSABEL_LETTER,
        };
        let acts = vec![
            act(
                "interact",
                "Break the seal",
                Some(Icon::Envelope),
                Tap::Seq(vec![Tap::Push(Screen::Letter), run(open)]),
            ),
            act("card-second", "Keep it for later", None, Tap::Later),
        ];
        return Some(person(YSABEL, "Her letter is in your hand.".into(), acts));
    }
    let who = reach.filter(|_| w.session.is_none())?;
    let acts = vec![act("interact", "Speak", None, people::speak(who))];
    Some(Card {
        opinion: true,
        ..person(who, role(who), acts)
    })
}
