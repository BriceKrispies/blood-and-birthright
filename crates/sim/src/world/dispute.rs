//! The bridge dispute as it is told: who says what from Edric's death to the seal, who stands there, and what the
//! players' own choices came to. Every line rests on events in this run's history, and names them.
use super::charter::{self, WITNESSES};
use super::dialogue::Flag;
use super::journal::item_name;
use super::promises::{Pledge, Status, Term};
use super::succession::{CharterOption, CharterStatus, Ending, Inheritance, Phase};
use super::toll::{Claim, Response, Subject};
use super::{Spot, Trade, World};
use crate::event::EventId;
use crate::ids::{item, person::*};
use crate::{EventKind, PersonId};

/// One thing one person says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub who: PersonId,
    pub text: String,
    /// The events that make it true. Never empty.
    pub from: Vec<EventId>,
    /// What the listener may say back, and what comes back. Empty where nothing is put to them.
    pub retorts: Vec<Retort>,
}

/// One thing the listener may say back to a line, and the answer it gets. Both are fixed by the world when the
/// line is made, so the same line gives the same answer to the same reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retort {
    pub text: String,
    pub answer: String,
}

const SETTLEMENT: &str = "The settlement of Heron Bridge";
const CREDITOR: &str = "A creditor at the Keep";
const GROWTH: &str = "Holt & Sons grow";
const PIERS_AGAIN: &str = "The piers again";
const MASONS: &str = "The masons' account";
const FERRY: &str = "The old ferryman";
const SCHOOL: &str = "What Hugh is to learn";

fn line(who: PersonId, text: impl Into<String>, from: Vec<EventId>) -> Line {
    Line {
        who,
        text: text.into(),
        from,
        retorts: Vec::new(),
    }
}

fn with_retorts(mut l: Line, retorts: &[(&str, &str)]) -> Line {
    l.retorts = retorts
        .iter()
        .map(|(text, answer)| Retort {
            text: (*text).to_string(),
            answer: (*answer).to_string(),
        })
        .collect();
    l
}

impl World {
    /// How a matter of this title was answered, or `None` in the option if it was let lapse.
    fn settled(&self, title: &str) -> Option<(Option<u8>, EventId)> {
        self.history.iter().rev().find_map(|e| {
            let (id, option) = match e.kind {
                EventKind::DecisionMade { id, option } => (id, Some(option)),
                EventKind::DecisionLapsed { id } => (id, None),
                _ => return None,
            };
            (self.decisions.get(&id)?.title == title).then_some((option, e.id))
        })
    }

    fn inherited(&self, what: Inheritance) -> Vec<EventId> {
        self.last(|k| matches!(k, EventKind::Inherited { what: w, .. } if *w == what))
    }

    fn told(&self, who: PersonId) -> Vec<EventId> {
        self.last(|k| matches!(k, EventKind::Testimony { by } if *by == who))
    }

    fn proven(&self, subject: Subject) -> Vec<EventId> {
        self.last(
            |k| matches!(k, EventKind::ClaimChanged { subject: s, claim: Claim::Proven } if *s == subject),
        )
    }

    fn living(&self, who: PersonId) -> bool {
        self.people.get(&who).is_some_and(|p| p.alive) && who != self.player
    }

    fn disputed(&self) -> bool {
        self.phase() == Phase::Heir && self.charter.status == CharterStatus::Disputed
    }

    /// Who brings Hugh the news: the nearest of the house still living.
    pub fn teller(&self) -> Option<PersonId> {
        [ELINOR, YSABEL, MAUD, SIR_HUGH, OREN, CLERK]
            .into_iter()
            .find(|p| self.living(*p))
    }

    /// Who else of the house is in the room when he is told.
    pub fn beside_the_teller(&self) -> Option<PersonId> {
        let teller = self.teller();
        [ELINOR, YSABEL, MAUD, SIR_HUGH]
            .into_iter()
            .find(|p| self.living(*p) && Some(*p) != teller)
    }

    /// One thing Edric did that is remembered at his death, told as the chronicle tells it.
    fn remembered(&self) -> Option<(String, EventId)> {
        // The kindest and plainest first; failing those, whatever he last decided.
        const KINDLY: [(&str, u8); 10] = [
            (FERRY, 0),
            ("Spring sowing", 0),
            ("Bread for the town", 0),
            (MASONS, 0),
            (PIERS_AGAIN, 0),
            ("The Warden's levy", 0),
            (SETTLEMENT, 0),
            (SETTLEMENT, 1),
            ("An opposition", 0),
            (CREDITOR, 2),
        ];
        let tale = |title: &str, want: Option<u8>| {
            self.history.iter().rev().find_map(|e| {
                let EventKind::DecisionMade { id, option } = e.kind else {
                    return None;
                };
                let d = self.decisions.get(&id)?;
                let fits = (title.is_empty() || d.title == title) && want.is_none_or(|w| w == option);
                fits.then(|| (d.choices[usize::from(option)].tale.clone(), e.id))
            })
        };
        KINDLY
            .into_iter()
            .find_map(|(title, option)| tale(title, Some(option)))
            .or_else(|| tale("", None))
    }

    /// Whether Hugh has heard the company out.
    pub fn claim_heard(&self) -> bool {
        charter::case(self).heard_claim
    }

    /// Those who sit at the table when the charter is sealed.
    pub fn table(&self) -> Vec<PersonId> {
        let mut out = vec![PIERS];
        out.extend(self.teller());
        out.extend(
            WITNESSES
                .into_iter()
                .filter(|p| !self.told(*p).is_empty() && self.living(*p)),
        );
        let mut seen = Vec::new();
        out.retain(|p| {
            let new = !seen.contains(p);
            seen.push(*p);
            new && self.living(*p)
        });
        out
    }

    /// Where the dispute holds someone: the teller at the Keep until the claim is heard, Piers at his booth, and
    /// after that the table whenever Hugh is at the tollhouse.
    pub fn held_by_the_bridge(&self, who: PersonId) -> Option<Spot> {
        if who.0 >= FIRST_RESIDENT {
            return None;
        }
        let at_booth = self.player_spot == Spot::Tollhouse;
        if !self.disputed() {
            let stays = self.ending.is_some() && at_booth && self.gathering().contains(&who);
            return stays.then_some(Spot::Tollhouse);
        }
        if who == PIERS {
            return at_booth.then_some(Spot::Tollhouse);
        }
        let teller = self.teller() == Some(who);
        // Two of the house are with him when he hears it.
        if !at_booth && self.beside_the_teller() == Some(who) {
            return (!self.claim_heard()).then_some(Spot::Keep);
        }
        if at_booth {
            let sits = (teller || !self.told(who).is_empty()) && self.claim_heard();
            return sits.then_some(Spot::Tollhouse);
        }
        (teller && !self.claim_heard()).then_some(Spot::Keep)
    }

    /// What Hugh is told when the house passes to him.
    pub fn news_of_the_death(&self) -> Vec<Line> {
        let Some(who) = self.teller().filter(|_| self.disputed()) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let death = self.last(|k| matches!(k, EventKind::Death { of } if *of == EDRIC));
        let other = self.beside_the_teller();
        let with = match other {
            Some(ELINOR) => " Your mother is here with me.",
            Some(YSABEL) => " Your aunt is here with me.",
            Some(MAUD) => " Your grandmother is here with me.",
            Some(_) => " Sir Hugh is here with me.",
            None => "",
        };
        out.push(line(
            who,
            format!("Hugh. Sit down. Your father is dead.{with}"),
            death.clone(),
        ));
        // Whoever else is there says what they will keep of him.
        let mourner = other.unwrap_or(who);
        if let Some((tale, e)) = self.remembered() {
            out.push(line(
                mourner,
                format!("This is what I will keep of him. {tale}"),
                vec![e],
            ));
        } else if mourner == YSABEL {
            let read = self.last(|k| matches!(k, EventKind::LetterRead { .. }));
            out.push(line(
                mourner,
                "I gave him a letter he might have refused, and he read it.",
                read,
            ));
        }
        out.push(line(who, "Now you. There is no one else for it.", death));
        let lapsed = self.last(|k| matches!(k, EventKind::OfficeLapsed { was } if *was == EDRIC));
        if !lapsed.is_empty() {
            let text = "He died Warden. The chain goes back to the council; it was never ours to keep.";
            out.push(line(who, text, lapsed));
        }
        out.push(line(
            who,
            "The house is yours: the land, the coin in the chest, his papers and his debts.",
            self.inherited(Inheritance::Debts),
        ));
        for (&id, p) in &self.promises {
            if !matches!(p.status, Status::Made | Status::Due) || !self.living(p.to) {
                continue;
            }
            let from = self.last(|k| matches!(k, EventKind::Promised { id: i, .. } if *i == id));
            let name = &self.people[&p.to].name;
            let text = format!(
                "He died still owing {name} {}. That is yours now too.",
                thing(p.term)
            );
            out.push(line(who, text, from));
        }
        out.push(line(
            who,
            "Piers Holt says the bridge toll is his until his carriage is paid. His men have stood at the barrier since the funeral. He is at the tollhouse, waiting to say it to your face.",
            self.inherited(Inheritance::Rights),
        ));
        out.retain(|l| !l.from.is_empty());
        out
    }

    /// The company's claim, made out of what Edric really did. Each beat may be answered: Hugh has two or three
    /// things to say back, and what Piers says in return rests on what Hugh holds and what the house did.
    pub fn company_claim(&self) -> Vec<Line> {
        let holds_register = charter::case(self).has_register;
        let mut out = vec![with_retorts(
            line(
                PIERS,
                "Lord Hugh. My firm carried for your grandfather and was never paid in full. The charter lets the carrier hold the toll until he is.",
                self.inherited(Inheritance::Rights),
            ),
            &[
                (
                    "Carried what, and to where?",
                    "Stone for the middle piers, my lord, and the timber for the staging. Ask any carter who used the road that year.",
                ),
                (
                    "Show me the sum you say is unpaid.",
                    if holds_register {
                        "It is in the guild's register under my firm's name, and you hold the register. Read it there."
                    } else {
                        "It is in my book, and my book is at the booth. Come and count it."
                    },
                ),
            ],
        )];
        let mut say = |text: &str, from: Vec<EventId>, retorts: &[(&str, &str)]| {
            if !from.is_empty() {
                out.push(with_retorts(line(PIERS, text, from), retorts));
            }
        };
        match self.settled(SETTLEMENT) {
            Some((Some(0), e)) => say(
                "Your father reopened the bridge with two clerks counting and the door open. His own clerks wrote down every penny that crossed.",
                vec![e],
                &[
                    (
                        "Did they count what your firm carried?",
                        "They counted what crossed the bridge. What I carried for the piers was never on their slate. That is my complaint.",
                    ),
                    (
                        "Then the clerks' book is an honest one?",
                        "It was honest about the tolls, and about nothing else.",
                    ),
                ],
            ),
            Some((Some(1), e)) => say(
                "Your father left the bridge free and paid for the piers himself. Free is not paid, and my account stayed open.",
                vec![e],
                &[
                    (
                        "Then why not close your account on the free bridge?",
                        "Because the town said free, and I was not the town.",
                    ),
                    (
                        "Who paid for the piers, then?",
                        "Your father did, from his own purse. My carriage was not in that purse, and I have said so for fifteen years.",
                    ),
                ],
            ),
            Some((_, e)) => say(
                "Your father put the question of the bridge off. It has come to you.",
                vec![e],
                &[
                    (
                        "It has. Then answer for what he left.",
                        "I answer for my account. The question of the bridge is yours, my lord, and I will wait for your answer at the booth.",
                    ),
                    (
                        "Then the booth stays as it is until I decide.",
                        "The booth is mine while you think.",
                    ),
                ],
            ),
            None => {
                if let Some(e) = self.history.iter().rev().find_map(|e| match e.kind {
                    EventKind::TollsEnacted { honest, .. } => Some((honest, e.id)),
                    _ => None,
                }) {
                    if e.0 {
                        say(
                            "Your father reopened the bridge on an open count.",
                            vec![e.1],
                            &[
                                (
                                    "Then his count is the honest one.",
                                    "It was honest about the tolls. I have never said otherwise.",
                                ),
                                ("Then what did your share buy?", "Nothing your father wrote down."),
                            ],
                        );
                    } else {
                        say(
                            "Your father reopened the bridge on the old arrangement, and my share went where it always had.",
                            vec![e.1],
                            &[
                                (
                                    "Who made the arrangement?",
                                    "Your father kept it, and his signature was on it, and so was Master Beran's.",
                                ),
                                (
                                    "Then you were paid the old way.",
                                    "The old way. Which is to say, not in full.",
                                ),
                            ],
                        );
                    }
                }
            }
        }
        for (&id, p) in &self.promises {
            if p.term != Term::RestoreTolls {
                continue;
            }
            let name = &self.people[&p.to].name;
            match p.status {
                Status::Broken => say(
                    &format!(
                        "He promised {name} the tolls and did not deliver them. I know what a Vale's word fetches."
                    ),
                    self.last(|k| matches!(k, EventKind::PromiseBroken { id: i } if *i == id)),
                    &[
                        (
                            "What is owed is mine now. Name the sum.",
                            "The tolls, my lord. Restore them and I will count it as paid.",
                        ),
                        (
                            "A promise my father broke is not my debt.",
                            "Then it is the house's debt, and you are the house.",
                        ),
                    ],
                ),
                Status::Kept => say(
                    &format!("He promised {name} the tolls and kept his word. Keep it for him."),
                    self.last(|k| matches!(k, EventKind::PromiseKept { id: i } if *i == id)),
                    &[
                        (
                            "Then the tolls stay while the booth stands.",
                            "They do, while they run. Keep them running.",
                        ),
                        (
                            "What did the tolls cost the town?",
                            "Ask the carters. They paid it, not I.",
                        ),
                    ],
                ),
                _ => {}
            }
        }
        if let Some((option, e)) = self.settled(CREDITOR) {
            let (text, retorts): (&str, [(&str, &str); 2]) = match option {
                Some(0) => (
                    "He paid my note for the carriage and kept the receipt. A man does not pay for what was never carried.",
                    [
                        (
                            "Show me the receipt.",
                            "It is among his papers, my lord, and it says the carriage was paid for. It is yours to find.",
                        ),
                        (
                            "A payment is not proof the stone was carried.",
                            "No. It is proof the house thought so, and that was enough for your father to pay.",
                        ),
                    ],
                ),
                Some(1) => (
                    "He sold standing timber sooner than sign anything of mine. He never made me tear up the note.",
                    [
                        (
                            "Then the note is still good?",
                            "It is good against the house. It is in my drawer.",
                        ),
                        (
                            "Why would he sell timber rather than sign?",
                            "To keep from putting his name to my account.",
                        ),
                    ],
                ),
                Some(_) => (
                    "He told me to my face that he owed nothing. I kept the note.",
                    [
                        (
                            "Then he was right, and you kept paper.",
                            "I kept the paper, my lord, and he was wrong.",
                        ),
                        (
                            "What did he owe you, by your reckoning?",
                            "The carriage for the first stone. Work the sum yourself.",
                        ),
                    ],
                ),
                None => (
                    "I brought my note to his door, and he never answered it.",
                    [
                        (
                            "I was never told of your note.",
                            "Then bring it to me now. I am answering for the house.",
                        ),
                        (
                            "Why did you not take it further?",
                            "I brought it to a Vale. That was the only court I had.",
                        ),
                    ],
                ),
            };
            say(text, vec![e], &retorts);
        }
        match self.settled(GROWTH) {
            Some((Some(0), e)) => say(
                "He put his own wagons on the road to be rid of me. I noticed.",
                vec![e],
                &[
                    (
                        "Why would he take your carrying trade?",
                        "To be rid of me, as I said. He had the wagons, and I had the debt.",
                    ),
                    (
                        "Did his wagons carry the stone?",
                        "They carried his timber. My stone went by my own carts, and nobody paid for them.",
                    ),
                ],
            ),
            Some((Some(1), e)) => say(
                "He signed a carriage contract with me for ready money. My advocate likes that very much.",
                vec![e],
                &[
                    (
                        "Was the contract honest?",
                        "Ready money is honest. The carts were not always.",
                    ),
                    (
                        "What did the contract say about the stone?",
                        "That I should carry it. That is why I want paying for it.",
                    ),
                ],
            ),
            _ => {}
        }
        match self.settled(PIERS_AGAIN) {
            Some((Some(0), e)) => say(
                "He mended the middle pier and entered every penny. None of it went to me for the first stone.",
                vec![e],
                &[
                    (
                        "Then your claim is for the first stone, and nothing else.",
                        "For the first stone, and every one that followed it. I have a list.",
                    ),
                    (
                        "Whose silver mended the pier?",
                        "The house's, my lord. Every penny of it is in his book.",
                    ),
                ],
            ),
            Some((Some(1), e)) => say(
                "He patched the middle pier. It is patched still.",
                vec![e],
                &[
                    (
                        "Patched with whose stone?",
                        "Not mine, I grant you. The yard's wagons brought it, and the yard sent the bill.",
                    ),
                    (
                        "Then the pier stands, and so does your claim?",
                        "It stands, and so does my account.",
                    ),
                ],
            ),
            _ => {}
        }
        say(
            "It was proved that this firm was paid for a load it never carried. One load is not the whole account.",
            self.proven(Subject::Beran),
            &[
                (
                    "Which load? Name it.",
                    "The stone for the middle piers. The mason's tally has the notches. Ask him.",
                ),
                (
                    "Then whose account is the rest?",
                    "The house's, my lord. It was your grandfather's order.",
                ),
            ],
        );
        say(
            "And it was proved your grandfather held silver back in secret. So he knew very well what he owed.",
            self.proven(Subject::Aldren),
            &[
                (
                    "He held it back for the piers, not for himself.",
                    "He held it back, and my firm was not in the piers' account.",
                ),
                (
                    "Then you should be thankful it was not all of it.",
                    "I thank nobody in this house.",
                ),
            ],
        );
        if self.proven(Subject::Beran).is_empty() {
            say(
                "Your father accused Master Beran before the town and never made it good.",
                self.last(|k| {
                    matches!(
                        k,
                        EventKind::Accused {
                            subject: Subject::Beran,
                            ..
                        }
                    )
                }),
                &[
                    (
                        "Then Master Beran's name is not proved.",
                        "It is not. It is said, which in this town does as well.",
                    ),
                    (
                        "My father was right to accuse him?",
                        "He was right to say it. He never put it to a court.",
                    ),
                ],
            );
        }
        say(
            "Master Beran paid sixty gold back into your chest. Call the account lighter; it is not closed.",
            self.last(|k| {
                matches!(
                    k,
                    EventKind::Responded {
                        response: Response::Repay,
                        ..
                    }
                )
            }),
            &[
                (
                    "Then what does he still owe?",
                    "What he took. Sixty is what he gave back, not what he took.",
                ),
                (
                    "So the sixty settles nothing?",
                    "It settles Beran. It does not settle my firm.",
                ),
            ],
        );
        for (object, text, retorts) in [
            (
                item::FERRY_BOOK,
                "You have the ferryman's book, I see. A ferryman's sums against a charter.",
                [
                    (
                        "It is a book of sums, not a court's.",
                        "It is kept at the bridge by the man who took the purses. Read the page.",
                    ),
                    (
                        "Is my firm's name in it?",
                        "Look for H. and S. It is there, for carriage of stone, one.",
                    ),
                ],
            ),
            (
                item::GUILD_REGISTER,
                "That is the guild register you have. My firm's name is in it, and I know what else.",
                [
                    (
                        "What else is in it?",
                        "My entry, in the clerk's hand, and a margin the clerk wrote afterwards. Ask him about the margin.",
                    ),
                    (
                        "Then the guild will stand by it?",
                        "The guild stands by what its clerk wrote. Ask the clerk.",
                    ),
                ],
            ),
            (
                item::MASON_TALLY,
                "A mason's tally. Take notched sticks to a court and see.",
                [
                    (
                        "What does the tally count?",
                        "The tally counts three piers' worth of stone. It does not count my carts. Count those yourself.",
                    ),
                    (
                        "Who cut the notches?",
                        "The yard's men, for the yard. Holt's carts were never notched.",
                    ),
                ],
            ),
            (
                item::SEALED_ORDER,
                "And your grandfather's order, with his seal. He was a careful man.",
                [
                    (
                        "What does the order say?",
                        "I have not read it, my lord. I have only been told that it exists.",
                    ),
                    (
                        "Then it was my grandfather's doing, not my father's.",
                        "Your grandfather's order, and your father's silence. It comes to the same charter.",
                    ),
                ],
            ),
        ] {
            if self.holder.get(&object) == Some(&self.player) {
                let mut from =
                    self.last(|k| matches!(k, EventKind::Obtained { item, .. } if *item == object));
                if from.is_empty() {
                    from = self.inherited(Inheritance::Evidence);
                }
                say(text, from, &retorts);
            }
        }
        out.retain(|l| !l.from.is_empty());
        out
    }

    /// What someone says when Hugh asks about the bridge money. It turns on how the house used them.
    pub fn testimony(&self, who: PersonId) -> Vec<Line> {
        if !WITNESSES.contains(&who) || !self.living(who) {
            return Vec::new();
        }
        let asked = self.last(|k| matches!(k, EventKind::Talked { with, .. } if *with == who));
        let mut out = Vec::new();
        if !charter::will_testify(self, who) {
            let (text, from) = match (who, self.settled(MASONS)) {
                (MASON, Some((Some(1), e))) => (
                    "No paper, no debt, your father told me. So no paper from me either.",
                    vec![e],
                ),
                _ => ("I have nothing to say to a Vale.", asked),
            };
            out.push(line(who, text, from));
            out.retain(|l| !l.from.is_empty());
            return out;
        }
        let mut say = |text: &str, from: Vec<EventId>| {
            if !from.is_empty() {
                out.push(line(who, text, from));
            }
        };
        match who {
            FERRYMAN => {
                match self.settled(FERRY) {
                    Some((Some(0), e)) => say("Your father kept me warm when my legs went. So sit.", vec![e]),
                    Some((Some(1), e)) => say("Your father had my book off me to keep it dry.", vec![e]),
                    _ => {}
                }
                say(
                    "Stone went over by the yard's wagons. Holt's man took a purse and no cart ever came. I'll swear it.",
                    asked,
                );
            }
            MASON => {
                match self.settled(MASONS) {
                    Some((Some(0), e)) => say(
                        "Your father paid the yard what the house owed, and said whose debt it was.",
                        vec![e],
                    ),
                    Some((Some(1), e)) => say(
                        "Your father said no paper, no debt. I'll still tell you.",
                        vec![e],
                    ),
                    _ => {}
                }
                say(
                    "I built those piers. Holt carried me not a pebble. I'll say it to any court with chairs.",
                    asked,
                );
            }
            CLERK => say(
                "The Holt entry has a margin note in my own hand. It is dated and it is mine, and I will stand by it.",
                asked,
            ),
            SIR_HUGH => say(
                "I watched the piers go in. I never asked with what, and I should have.",
                asked,
            ),
            BERAN => {
                say(
                    "Your grandfather asked me to keep a quiet count. I kept two.",
                    asked,
                );
                say(
                    "Your father cried thief after me before the town.",
                    self.last(|k| {
                        matches!(
                            k,
                            EventKind::Accused {
                                subject: Subject::Beran,
                                ..
                            }
                        )
                    }),
                );
                say(
                    "I paid sixty gold back. Write that down as well.",
                    self.last(|k| {
                        matches!(
                            k,
                            EventKind::Responded {
                                response: Response::Repay,
                                ..
                            }
                        )
                    }),
                );
            }
            OREN => {
                let saw: Vec<&str> = [MASON, FERRYMAN]
                    .into_iter()
                    .filter(|p| self.living(*p))
                    .map(|p| if p == MASON { "the mason" } else { "the ferryman" })
                    .collect();
                let text = if saw.is_empty() {
                    "Those who saw the stone move are buried. I said the words over them.".to_string()
                } else {
                    format!("Ask those who saw the piers go up: {}.", saw.join(" and "))
                };
                say(&text, asked);
            }
            AGNES => {
                let mut audit = self.proven(Subject::Beran);
                if charter::case(self).audited && !audit.is_empty() {
                    say(
                        "The audit I certified for your father stands.",
                        std::mem::take(&mut audit),
                    );
                    say(
                        "Give the Crown one living soul who saw stone or coin move, and it will hear you.",
                        asked,
                    );
                } else {
                    say(
                        "The Crown wants the company's entry, proof no stone was carried, and somebody alive who saw it.",
                        asked,
                    );
                }
            }
            YSABEL => {
                let read = self.last(|k| matches!(k, EventKind::LetterRead { .. }));
                if read.is_empty() {
                    say(
                        "I offered your father a letter once, and he would not take it.",
                        self.last(|k| matches!(k, EventKind::LetterDeclined { .. })),
                    );
                } else {
                    say(
                        "I put a letter in your father's hand under the herald's voice, and he read it.",
                        read,
                    );
                }
                say(
                    "I found a second count that autumn. Of every ten silver at the bridge, six came home.",
                    asked,
                );
            }
            _ => {
                say(
                    "Your father broke your grandfather's seal and read the order. He was quiet all that evening.",
                    self.last(
                        |k| matches!(k, EventKind::Inspected { item, .. } if *item == item::SEALED_ORDER),
                    ),
                );
                say(
                    "Your grandfather put things under seal. If there is an order, it is in the archive.",
                    asked,
                );
            }
        }
        out
    }

    /// What each at the table says before the terms are read.
    pub fn at_the_table(&self) -> Vec<Line> {
        let c = charter::case(self);
        let heard = self.last(|k| matches!(k, EventKind::Talked { with, .. } if *with == PIERS));
        let mut out = vec![line(
            PIERS,
            "Say your terms, my lord, or set your seal.",
            heard.clone(),
        )];
        if let Some(who) = self.teller() {
            let mut from: Vec<EventId> = c.witnesses.iter().flat_map(|p| self.told(*p)).collect();
            from.extend(self.proven(Subject::Beran));
            // What the house says depends on what Hugh has done since last at the table, so a return is not the same talk.
            let text = if c.proof {
                "You have enough to set before the Crown, if that is your mind."
            } else if !c.witnesses.is_empty() {
                "You have asked, and they have answered. The Crown wants a witness it can hear, and more than their word."
            } else if c.negotiated {
                from.extend(heard);
                "You have heard his price. The Crown would still not hear this yet."
            } else {
                from.extend(heard);
                "Seal nothing you cannot stand on. The Crown would not hear this yet."
            };
            out.push(line(who, text, from));
        }
        for p in self.table() {
            let told = self.told(p);
            if p != PIERS && Some(p) != self.teller() && !told.is_empty() {
                let again = match p {
                    MASON => "I built them. I'll say it with my hat on or off.",
                    CLERK => {
                        "The register is as I described it. I have brought the right spectacles this time."
                    }
                    AGNES => "I certified what I saw. I will certify that I still see it.",
                    YSABEL => "I have said it to you. I would rather enjoy saying it to him.",
                    ELINOR => "I was in the room when he read it. I am in this one now.",
                    FERRYMAN => "I counted 'em over once. I can count 'em over again, if he's slow.",
                    BERAN => "I kept two counts. My nephew has heard about the first.",
                    SIR_HUGH => "I watched the piers go in. I should have asked then. I am telling you now.",
                    ROLF => "I'll not call it friendship. I'll call it what I saw.",
                    _ => "What I told you, I will say again at this table.",
                };
                out.push(line(p, again, told));
            }
        }
        out.retain(|l| !l.from.is_empty());
        out
    }

    /// Piers Holt's answer to the terms last put to him.
    pub fn answer_to_terms(&self) -> Option<Line> {
        self.history.iter().rev().find_map(|e| match e.kind {
            EventKind::TermsAnswered { option, accepted, price } => Some(line(
                PIERS,
                if accepted {
                    "I would take that. Set your seal to it and it is done.".to_string()
                } else if option == CharterOption::SharedLease {
                    format!(
                        "Share it? With the guild reading over my shoulder? No. My price to be gone is {} gold, and I'd \
                         sooner go.",
                        price.whole_gold()
                    )
                } else {
                    format!(
                        "Not on those terms. My price to be gone is {} gold.",
                        price.whole_gold()
                    )
                },
                vec![e.id],
            )),
            _ => None,
        })
    }

    /// The last words at the bridge, once it is sealed.
    pub fn last_words(&self) -> Vec<Line> {
        let Some(ending) = self.ending else {
            return Vec::new();
        };
        let sealed = self.last(|k| matches!(k, EventKind::CharterSettled { .. }));
        let of_house = |first: PersonId| {
            [first, ELINOR, YSABEL]
                .into_iter()
                .find(|p| self.living(*p))
                .or_else(|| self.teller())
        };
        let (piers, first, house) = match ending {
            Ending::LedgerKept => (
                "Then I shall count for the Crown, or not at all.",
                YSABEL,
                "What your father began, you have finished. It will be counted with the door open.",
            ),
            Ending::BridgeBought => (
                "Paid. You will not see my wagons at this booth again.",
                ELINOR,
                "A great deal of money for stone nobody carried. Still, the booth is ours.",
            ),
            Ending::HoltCharter => (
                "Ten silver into the booth, my lord, and the old arithmetic out of it.",
                ELINOR,
                "You have bought us quiet. Do not call it anything else.",
            ),
            Ending::LongOpposition => (
                "Rolf in the chair and my name on the booth. I am content.",
                ELINOR,
                "Then we pay to cross like anyone, and we wait.",
            ),
            Ending::SharedBridge => (
                "Half, and a guildsman reading over my shoulder. I have had worse partners.",
                YSABEL,
                "Now there are two hands on the book, and either one can read it.",
            ),
            Ending::FreeBridge => (
                "No bar, no booth. Then there is nothing here for me.",
                YSABEL,
                "Let them cross. We will look after the stones.",
            ),
        };
        let mut out = vec![line(PIERS, piers, sealed.clone())];
        if let Some(who) = of_house(first) {
            out.push(line(who, house, sealed));
        }
        out
    }

    /// What those at the table say once Hugh has named the seal he means to set. Holt answers for his price, the
    /// house through whoever speaks for it, and one witness who has spoken, each as they are and as the bridge
    /// now stands. Every line rests on something that happened.
    pub fn seal_answers(&self, option: CharterOption) -> Vec<Line> {
        let mut out = Vec::new();
        let heard = self.last(|k| matches!(k, EventKind::Talked { with, .. } if *with == PIERS));
        let piers = match option {
            CharterOption::RenewToHolt => "Renewed, then. The booth goes on as your father left it.",
            CharterOption::ReturnToCrown => "The Crown's count. Let a clerk read my book, then.",
            CharterOption::BuyOut => "Then count it out in front of me, and I will go.",
            CharterOption::SharedLease => {
                "Half, then. I want the guild's name in the book and mine in the margin."
            }
            CharterOption::FreeBridge => {
                "No toll. Then I will sell my timber and say nothing more about the bridge."
            }
        };
        out.push(line(PIERS, piers, heard));
        let teller = self.teller();
        if let Some(who) = teller {
            let text = match (who, option) {
                (ELINOR, CharterOption::RenewToHolt) => "Then we keep the quarrel and pay for the quiet.",
                (ELINOR, CharterOption::ReturnToCrown) => "The Crown will take its time over us. Let it.",
                (ELINOR, CharterOption::BuyOut) => "We pay for the booth, then. Let it be the last payment.",
                (ELINOR, CharterOption::SharedLease) => {
                    "The guild's name goes beside ours. Make sure it reads both."
                }
                (ELINOR, CharterOption::FreeBridge) => {
                    "Free, then. Keep the piers standing, or the town will remember who did not."
                }
                (YSABEL, CharterOption::RenewToHolt) => {
                    "Then the old count goes on, and the book stays shut."
                }
                (YSABEL, CharterOption::ReturnToCrown) => "Good. Let the Crown read what I found.",
                (YSABEL, CharterOption::BuyOut) => {
                    "You would pay Holt to keep the book shut. Pay him, and I will still count it."
                }
                (YSABEL, CharterOption::SharedLease) => {
                    "The guild will read it honestly, I think. Make them."
                }
                (YSABEL, CharterOption::FreeBridge) => "No toll. Then nobody is asked to pay for the past.",
                (_, CharterOption::RenewToHolt) => "Renewed. Write it down so that it can be read.",
                (_, CharterOption::ReturnToCrown) => {
                    "The Crown, then. Write down why, so that it can be read."
                }
                (_, CharterOption::BuyOut) => "Bought, then. Write down the price, so that it can be read.",
                (_, CharterOption::SharedLease) => "Shared, then. Write down who holds which half.",
                (_, CharterOption::FreeBridge) => "Free, then. Write down who keeps the piers.",
            };
            out.push(line(who, text, self.inherited(Inheritance::Debts)));
        }
        // The witness who says the most about this seal: Beran when a bargain of Edric's is still in his keeping,
        // else the first of the others who has spoken and is at the table.
        let bargain = self
            .promises
            .iter()
            .find(|(_, p)| p.to == BERAN && p.term == Term::RestoreTolls);
        let beran = bargain.and_then(|(&id, p)| {
            let (text, from) = match p.status {
                Status::Made | Status::Due => (
                    "Everybody has heard of your father's bargain, my lord, and I have not forgotten it. Seal this, and tell me what you mean to do with it.",
                    self.last(|k| matches!(k, EventKind::Promised { id: i, .. } if *i == id)),
                ),
                Status::Kept => (
                    "The tolls ran, as your father promised. I am not asking for more. I am reminding you of what I was given.",
                    self.last(|k| matches!(k, EventKind::PromiseKept { id: i } if *i == id)),
                ),
                Status::Broken => (
                    "Your father broke our bargain. Do not make the same one twice.",
                    self.last(|k| matches!(k, EventKind::PromiseBroken { id: i } if *i == id)),
                ),
            };
            Some((BERAN, text, from))
        });
        let at_table = self.table();
        let witness = match beran {
            Some(line) if at_table.contains(&BERAN) && teller != Some(BERAN) => Some(line),
            _ => [FERRYMAN, MASON, CLERK, SIR_HUGH, OREN, AGNES, BERAN]
                .into_iter()
                .filter(|p| Some(*p) != teller && at_table.contains(p) && !self.told(*p).is_empty())
                .map(|p| {
                    let text = match (p, option) {
                        (FERRYMAN, CharterOption::FreeBridge) => {
                            "No toll, then the purses are old news. I'll still swear to them."
                        }
                        (FERRYMAN, _) => "I'll swear to the purses. I'll not swear to a lease.",
                        (MASON, _) => "I built them. Whatever paper you seal, the piers went in.",
                        (CLERK, _) => "Seal on the register, and I will stand by my margin.",
                        (SIR_HUGH, _) => "I watched the piers go in. I'll not argue the seal with you.",
                        (AGNES, _) => "The Crown wants a witness it can hear. Seal it, and I will report it.",
                        (OREN, _) => "God keeps the other book. Seal nothing you would not show Him.",
                        _ => "I kept two counts. Seal what you like; I know which one is true.",
                    };
                    (p, text, self.told(p))
                })
                .next(),
        };
        if let Some((who, text, from)) = witness {
            out.push(line(who, text, from));
        }
        out.retain(|l| !l.from.is_empty());
        out
    }

    /// What the seal costs in one short line, with what it rests on left to the full terms.
    pub fn price_line(&self, option: CharterOption) -> String {
        let c = charter::case(self);
        let treasury = self.treasury.whole_gold();
        match option {
            CharterOption::RenewToHolt => "The old arithmetic stays. Silver goes missing as before.".into(),
            CharterOption::ReturnToCrown => "The house gives up the bridge to the Crown's count.".into(),
            CharterOption::BuyOut => format!("{} gold. The chest holds {treasury}.", c.price.whole_gold()),
            CharterOption::SharedLease => "Half the bridge and all the bookkeeping to the guild.".into(),
            CharterOption::FreeBridge => format!("150 gold to the piers. The chest holds {treasury}."),
        }
    }

    /// Who is to be seen at the bridge as the seal leaves it.
    pub fn gathering(&self) -> Vec<PersonId> {
        let Some(ending) = self.ending else {
            return Vec::new();
        };
        use Trade::*;
        let (named, folk): (&[PersonId], &[Trade]) = match ending {
            Ending::LedgerKept => (&[YSABEL, ELINOR, AGNES, CLERK], &[Guard, Tollkeeper, Carter]),
            Ending::BridgeBought => (
                &[ELINOR, YSABEL, FERRYMAN, MASON],
                &[Tollkeeper, Carter, Merchant],
            ),
            Ending::HoltCharter => (&[PIERS, ELINOR], &[Carter, Carter, Merchant, Labourer, Carter]),
            Ending::LongOpposition => (&[PIERS, ROLF, ELINOR], &[Guard, Carter, Labourer]),
            Ending::SharedBridge => (&[PIERS, CLERK, YSABEL, ELINOR], &[Merchant, Weaver, Carter]),
            Ending::FreeBridge => (
                &[ELINOR, YSABEL, FERRYMAN],
                &[
                    Carter, Weaver, Labourer, Merchant, Tenant, Carter, Labourer, Weaver,
                ],
            ),
        };
        let mut out: Vec<PersonId> = named.iter().copied().filter(|p| self.living(*p)).collect();
        for l in self.last_words() {
            if !out.contains(&l.who) {
                out.push(l.who);
            }
        }
        let year = self.now.year();
        for trade in folk {
            let next = self
                .residents()
                .find(|(id, p)| p.alive && p.trade == *trade && year - p.born >= 18 && !out.contains(id));
            out.extend(next.map(|(&id, _)| id));
        }
        out
    }

    /// What the choices made in this run led to, each with the events behind it.
    pub fn consequences(&self) -> Vec<(String, Vec<EventId>)> {
        if self.ending.is_none() {
            return Vec::new();
        }
        let c = charter::case(self);
        let mut out: Vec<(String, Vec<EventId>)> = Vec::new();
        let mut note = |text: &str, from: Vec<EventId>| {
            if !from.is_empty() {
                out.push((text.to_string(), from));
            }
        };
        let both = |e: EventId, mut more: Vec<EventId>| {
            more.insert(0, e);
            more
        };
        if let Some((Some(0), e)) = self.settled(FERRY)
            && !self.told(FERRYMAN).is_empty()
        {
            note(
                "Edric pensioned the ferryman, and he lived to tell Hugh what he saw.",
                both(e, self.told(FERRYMAN)),
            );
        }
        match self.settled(MASONS) {
            Some((Some(0), e)) if !self.told(MASON).is_empty() => note(
                "Edric paid the masons, and their master spoke for the house.",
                both(e, self.told(MASON)),
            ),
            Some((Some(1), e)) if self.told(MASON).is_empty() => note(
                "Edric would not pay the masons, and Hugh had no word from them.",
                vec![e],
            ),
            _ => {}
        }
        if c.audited {
            note(
                "The audit Edric answered to stood behind Hugh.",
                self.proven(Subject::Beran),
            );
        }
        if let Some((Some(1), e)) = self.settled(GROWTH) {
            note("The contract Edric signed raised Holt's price.", vec![e]);
        }
        if let Some((Some(0), e)) = self.settled(CREDITOR) {
            note(
                "The receipt Edric took from Holt raised his price: it owned that they had carried.",
                vec![e],
            );
        }
        for (&id, p) in &self.promises {
            if p.term == Term::RestoreTolls && p.status == Status::Broken {
                note(
                    "Edric's broken word over the tolls raised Holt's price.",
                    self.last(|k| matches!(k, EventKind::PromiseBroken { id: i } if *i == id)),
                );
            }
        }
        let asked: Vec<&str> = c.witnesses.iter().map(|p| self.people[p].name.as_str()).collect();
        if !asked.is_empty() {
            let from = c.witnesses.iter().flat_map(|p| self.told(*p)).collect();
            note(&format!("Hugh went and asked: {}.", asked.join(", ")), from);
        }
        for object in [item::GUILD_REGISTER, item::MASON_TALLY] {
            note(
                &format!(
                    "Hugh put {} before Holt, and his price came down.",
                    item_name(object)
                ),
                self.last(
                    |k| matches!(k, EventKind::Presented { item: i, to, .. } if *i == object && *to == PIERS),
                ),
            );
        }
        if self.ending == Some(Ending::LongOpposition) {
            note(
                "The vote was lost in Edric's time, and Rolf held the chair when Hugh came to seal.",
                self.last(|k| matches!(k, EventKind::CouncilResult { .. })),
            );
        }
        match self.settled(SETTLEMENT) {
            Some((Some(0), e)) => note("Edric's open count left the bridge's books in daylight.", vec![e]),
            Some((Some(1), e)) => note(
                "Edric left the bridge free once, and paid for its piers himself.",
                vec![e],
            ),
            _ => {}
        }
        if let Some((Some(0), e)) = self.settled(PIERS_AGAIN) {
            note(
                "The pier Edric had mended still held, so the bridge Hugh came to was sound.",
                vec![e],
            );
        }
        if self.ending == Some(Ending::SharedBridge) {
            if let Some((Some(0), e)) = self.settled(GROWTH) {
                note("Edric's own wagons gave the guild reason to share.", vec![e]);
            }
            if let Some((Some(2), e)) = self.settled(SCHOOL) {
                note(
                    "Hugh's year at the guild table brought the guild beside him.",
                    vec![e],
                );
            }
        }
        if let Some(e) = self.history.iter().rev().find_map(|e| match e.kind {
            EventKind::CharterSettled { option, .. } => Some((option, e.id)),
            _ => None,
        }) {
            note(sealed_as(e.0), vec![e.1]);
        }
        out
    }
}

fn thing(term: Term) -> &'static str {
    match term {
        Term::RestoreTolls => "the tolls",
        Term::OpenAudit => "an open audit",
        Term::GrainReserve { .. } => "a barn of grain",
        Term::ChapelRepair { .. } => "a chapel roof",
        Term::GuildLiberties => "free passage for the guild",
        Term::KeepSilence => "his silence",
    }
}

fn sealed_as(option: CharterOption) -> &'static str {
    match option {
        CharterOption::RenewToHolt => "Hugh set his seal to the company's lease.",
        CharterOption::ReturnToCrown => "Hugh gave the bridge back to the Crown.",
        CharterOption::BuyOut => "Hugh bought the company out.",
        CharterOption::SharedLease => "Hugh shared the bridge with the guild.",
        CharterOption::FreeBridge => "Hugh took the toll off the bridge.",
    }
}

fn listed(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// What a choice at the table rests on, and what it costs.
pub fn terms(w: &World, option: CharterOption) -> (String, String) {
    let c = charter::case(w);
    let mut held = Vec::new();
    for (has, what) in [
        (c.audited, "the certified audit"),
        (c.has_register, "the guild register"),
        (c.has_book, "the ferryman's book"),
        (c.has_tally, "the mason's tally"),
        (!c.witnesses.is_empty(), "living witnesses"),
    ] {
        if has {
            held.push(what);
        }
    }
    let held = if held.is_empty() {
        "nothing you can show".to_string()
    } else {
        listed(&held)
    };
    // What has moved his price, and which way, counted as the price itself is.
    let (mut down, mut up) = (Vec::new(), Vec::new());
    for (has, what) in [
        (c.shown_register, "the register you showed"),
        (c.shown_tally, "the tally you showed"),
        (
            c.witnesses.iter().any(|p| charter::FIRSTHAND.contains(p)),
            "what witnesses saw",
        ),
        (c.audited, "the audit"),
    ] {
        if has {
            down.push(what);
        }
    }
    if w.flags.contains(&Flag::HoltLeased) {
        up.push("what Edric paid or signed to Holt");
    }
    if w.promises
        .values()
        .any(|p| p.term.pledge() == Pledge::Tolls && p.status == Status::Broken)
    {
        up.push("the broken promise on the tolls");
    }
    let mut price = if down.is_empty() {
        "His price. Nothing you have shown brings it down.".to_string()
    } else {
        format!("His price, brought down by {}.", listed(&down))
    };
    if !up.is_empty() {
        price += &format!(" It is put up by {}.", listed(&up));
    }
    let treasury = w.treasury.whole_gold();
    match option {
        CharterOption::RenewToHolt => (
            "Needs nothing proved.".into(),
            "Holt keeps the booth, and silver goes missing as before.".into(),
        ),
        CharterOption::ReturnToCrown => (
            format!("Rests on {held}."),
            "The house gives up the bridge to the Crown's count.".into(),
        ),
        CharterOption::BuyOut => (
            price,
            format!("{} gold. The chest holds {treasury}.", c.price.whole_gold()),
        ),
        CharterOption::SharedLease => (
            "Needs the guild beside you and Holt's assent.".into(),
            "Half the bridge and all the bookkeeping to the guild.".into(),
        ),
        CharterOption::FreeBridge => (
            "Needs the guild's register, with Holt's entry, or the audit.".into(),
            format!("150 gold to the piers, and no toll after. The chest holds {treasury}."),
        ),
    }
}
