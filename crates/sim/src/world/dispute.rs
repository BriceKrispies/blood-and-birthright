//! The bridge dispute as it is told: who says what from Edric's death to the seal, who stands there, and what the
//! players' own choices came to. Every line rests on events in this run's history, and names them.
use super::charter::{self, WITNESSES};
use super::dialogue::Flag;
use super::journal::item_name;
use super::promises::{Pledge, Status, Term};
use super::succession::{CharterOption, CharterStatus, Ending, Inheritance, Phase};
use super::toll::{Claim, Response, Subject};
use super::{Spot, Trade, World};
use crate::action::Action;
use crate::event::EventId;
use crate::ids::{item, person::*};
use crate::{EventKind, Money, PersonId};

/// One thing one person says.
#[derive(Clone, Debug, PartialEq)]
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
#[derive(Clone, Debug, PartialEq)]
pub struct Retort {
    pub text: String,
    pub answer: String,
    /// What saying it does, where it does something: a paper laid before Holt.
    pub action: Option<Action>,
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
            action: None,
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
    /// things to say back, and what Piers says in return rests on what Hugh holds and what the house did. Piers
    /// is Beran's nephew, and argues for a fee: nothing he offers is anything the rules cannot carry out.
    pub fn company_claim(&self) -> Vec<Line> {
        let case = charter::case(self);
        let price = case.price.whole_gold();
        let uncle_lives = self.living(BERAN);
        let mut out = vec![with_retorts(
            line(
                PIERS,
                "Lord Hugh. My firm carried for your grandfather and was never paid in full. The charter lets the carrier hold the toll until he is.",
                self.inherited(Inheritance::Rights),
            ),
            &[
                (
                    "Carried what, and to where?",
                    "Stone for the middle piers, and timber for the staging. In the flood year nobody stopped to count my carts, which has been my misfortune.",
                ),
                (
                    "Name the sum you say is unpaid.",
                    &format!(
                        "Sums are for lawyers, my lord. For {price} gold I would forget this one and go."
                    ),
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
                "Your father put two clerks on the bridge and left the door open. They wrote down every penny that crossed.",
                vec![e],
                &[
                    (
                        "And did any of those pennies come to you?",
                        "Not one. An honest book is very hard on a man who is owed.",
                    ),
                    (
                        "Then his books are clean.",
                        "From the day he opened them. My stone is older than that.",
                    ),
                ],
            ),
            Some((Some(1), e)) => say(
                "Your father took the toll off and carried the piers out of his own rents. A free bridge is not a paid debt.",
                vec![e],
                &[
                    (
                        "A bridge that takes nothing owes nothing.",
                        "The bridge, no. The house that owns it is another matter, and I am looking at it.",
                    ),
                    (
                        "He paid for those piers himself.",
                        "He paid to keep them standing. That is a later bill than the one for putting them up.",
                    ),
                ],
            ),
            Some((_, e)) => say(
                "Your father put the question of the bridge off. It has come down to you with the chairs.",
                vec![e],
                &[
                    (
                        "Then you will wait for my answer as you waited for his.",
                        "By all means. You will find I wait very comfortably beside a toll box.",
                    ),
                    (
                        "Why did you not press him?",
                        "A man wearing the Warden's chain is a poor man to press.",
                    ),
                ],
            ),
            None => {
                if let Some((honest, e)) = self.history.iter().rev().find_map(|e| match e.kind {
                    EventKind::TollsEnacted { honest, .. } => Some((honest, e.id)),
                    _ => None,
                }) {
                    if honest {
                        say(
                            "Your father opened the bridge again, with the count made where anyone could watch.",
                            vec![e],
                            &[
                                (
                                    "Then you know what it takes in.",
                                    "To the penny. So I know it can bear what I am owed.",
                                ),
                                (
                                    "Did his count find you owed anything?",
                                    "It counted carts going over, my lord. Nobody asked it what lay under them.",
                                ),
                            ],
                        );
                    } else {
                        say(
                            "Your father opened the bridge on the old arrangement, and my carriage money came to me as before.",
                            vec![e],
                            &[
                                (
                                    "Then you have been paid.",
                                    "In crumbs. I have the patience for crumbs, not the gratitude.",
                                ),
                                (
                                    "Who made this arrangement?",
                                    "It was made before his time. He had the good manners not to disturb it.",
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
            match p.status {
                Status::Broken => say(
                    "Your father promised my uncle the tolls and never gave them. We price a Vale's word accordingly.",
                    self.last(|k| matches!(k, EventKind::PromiseBroken { id: i } if *i == id)),
                    &[
                        (
                            "At what price?",
                            "Sixty gold, added to what I would take to go. I am not sentimental about it.",
                        ),
                        (
                            "That lies between him and your uncle.",
                            if uncle_lives {
                                "My uncle and I dine on Sundays. He does not keep things to himself."
                            } else {
                                "My uncle told it to me often enough. I am his heir in that, at least."
                            },
                        ),
                    ],
                ),
                Status::Kept => say(
                    "Your father promised my uncle the tolls, and gave them. I should like to find the habit runs in the family.",
                    self.last(|k| matches!(k, EventKind::PromiseKept { id: i } if *i == id)),
                    &[
                        (
                            "He promised your uncle, not you.",
                            "My uncle's affairs and mine were never far apart.",
                        ),
                        (
                            "And if I take a different road?",
                            "Then I shall have met two sorts of Vale.",
                        ),
                    ],
                ),
                _ => {}
            }
        }
        if let Some((option, e)) = self.settled(CREDITOR) {
            let (text, retorts): (&str, [(&str, &str); 2]) = match option {
                Some(0) => (
                    "He paid my note for the carriage and took a receipt. Men do not buy receipts for carts that never came.",
                    [
                        (
                            "He paid to be rid of you.",
                            "And had it written down that he paid for carriage. I am fond of that part.",
                        ),
                        (
                            "What has become of this receipt?",
                            "Mine is where a judge can ask to see it.",
                        ),
                    ],
                ),
                Some(1) => (
                    "He sold his standing timber to keep me waiting. Waiting is not paying.",
                    [
                        (
                            "You have waited very quietly since.",
                            "He had a name in this town. You are still getting yours.",
                        ),
                        (
                            "He never signed anything of yours.",
                            "No. He took a great deal of trouble not to.",
                        ),
                    ],
                ),
                Some(_) => (
                    "He told me to my face that he owed nothing. I kept the note.",
                    [
                        (
                            "Then you had your answer.",
                            "I had his. I have yet to have a court's.",
                        ),
                        (
                            "What does this note say?",
                            "Flood carriage, to Holt and Sons, unpaid. It is very short and very clear.",
                        ),
                    ],
                ),
                None => (
                    "I brought my note to his door and had no answer.",
                    [
                        (
                            "Perhaps he never saw it.",
                            "It lay with him three weeks, and your father had excellent eyes.",
                        ),
                        (
                            "Why bring it to the Keep at all?",
                            "He was out of office and at home. It seemed a neighbourly time.",
                        ),
                    ],
                ),
            };
            say(text, vec![e], &retorts);
        }
        match self.settled(GROWTH) {
            Some((Some(0), e)) => say(
                "He put his own wagons on the road sooner than hire mine. I noticed.",
                vec![e],
                &[
                    (
                        "A man may carry his own goods.",
                        "Forty-five gold on wagons? He must have disliked me very much.",
                    ),
                    ("Are our wagons in your way?", "Daily. I lift my hat to them."),
                ],
            ),
            Some((Some(1), e)) => say(
                "He signed a carriage contract with me for ready money. My advocate likes that very much.",
                vec![e],
                &[
                    (
                        "That was for our goods, not your old stone.",
                        "So it was. Yet one does not hire a carrier one believes to be a cheat.",
                    ),
                    (
                        "What did he have for his signature?",
                        "Thirty gold on the day, and my wagons. He seemed pleased with both.",
                    ),
                ],
            ),
            _ => {}
        }
        match self.settled(PIERS_AGAIN) {
            Some((Some(0), e)) => say(
                "He mended the middle pier and entered every penny. Very tidy, and not one line of it for the first stone.",
                vec![e],
                &[
                    (
                        "So he could keep a book when he chose.",
                        "When he chose. I only ask that the son should choose as well.",
                    ),
                    (
                        "Your claim is older than that book.",
                        "Considerably. Debts keep, my lord, better than piers do.",
                    ),
                ],
            ),
            Some((Some(1), e)) => say(
                "He patched the middle pier. It is patched still.",
                vec![e],
                &[
                    (
                        "Did you offer to mend it?",
                        "Nobody asked me. Your house asks very little of a carrier.",
                    ),
                    (
                        "A patch is no concern of yours.",
                        "Whatever holds up my toll concerns me.",
                    ),
                ],
            ),
            _ => {}
        }
        say(
            "It was proved that my firm took money for carriage it never did. I grant that much, and it does not touch what we did do.",
            self.proven(Subject::Beran),
            &[
                (
                    "And what did you do?",
                    "Enough to bring a suit on. The particulars I save for the judge.",
                ),
                (
                    "You owe this house money, then.",
                    "Set it against what the house owes me, and see which of us is left standing at the booth.",
                ),
            ],
        );
        say(
            "And it was proved your grandfather held silver back in secret. A man who hides his accounts has something owing in them.",
            self.proven(Subject::Aldren),
            &[
                (
                    "He spent it on the piers.",
                    "And who do you suppose brought him the stone?",
                ),
                (
                    "You helped him hide it.",
                    "I was asked to be discreet. I am very good at what I am asked.",
                ),
            ],
        );
        if self.proven(Subject::Beran).is_empty() {
            say(
                "Your father called my uncle a thief before the town and could not make it good. We have not forgotten the evening.",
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
                        "Perhaps I can make it good.",
                        "He had more years than you, and more friends. Do try.",
                    ),
                    (
                        "I am not my father.",
                        "No. He at least had met me before he made up his mind.",
                    ),
                ],
            );
        }
        say(
            "My uncle put sixty gold back into your chest. Call the account lighter, not closed.",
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
                    "A man repays what he took.",
                    "An old treasurer would pay a good deal to be let alone. It is not the same thing.",
                ),
                if uncle_lives {
                    (
                        "Then he can answer for the rest.",
                        "He is old and sleeps badly. Address yourself to me.",
                    )
                } else {
                    (
                        "He cannot answer for the rest now.",
                        "No. So you had better be content with me.",
                    )
                },
            ],
        );
        // The papers. What Hugh can quote from one depends on its having been read, and two of them can be laid
        // before Holt there and then, which brings his price down as it does anywhere.
        for (object, text) in [
            (
                item::FERRY_BOOK,
                "I am told you have the ferryman's book. Sums by a man who poles a boat, set against a charter.",
            ),
            (
                item::GUILD_REGISTER,
                "You have the guild's register, I hear. You will find my firm in it, properly entered.",
            ),
            (
                item::MASON_TALLY,
                "A mason's tally. Notched sticks! By all means take those to a court.",
            ),
            (
                item::SEALED_ORDER,
                "And your grandfather's order, under his own seal. He was a careful man.",
            ),
        ] {
            if self.holder.get(&object) != Some(&self.player) {
                continue;
            }
            let mut from = self.last(|k| matches!(k, EventKind::Obtained { item, .. } if *item == object));
            if from.is_empty() {
                from = self.inherited(Inheritance::Evidence);
            }
            if from.is_empty() {
                continue;
            }
            let read = self.toll.inspected.contains(&object);
            let retorts: [(&str, &str); 2] = match (object, read) {
                (item::FERRY_BOOK, true) => [
                    (
                        "He wrote your firm on every page.",
                        "For carriage of stone, I believe. I am obliged to him for saying so.",
                    ),
                    (
                        "Three parts went to a purse marked with a heron.",
                        "Then ask who wears herons, my lord. It is not my bird.",
                    ),
                ],
                (item::FERRY_BOOK, false) => [
                    (
                        "It was written at the bridge, week by week.",
                        "By a man who wanted paying too.",
                    ),
                    ("What do you fear is in it?", "Damp, chiefly."),
                ],
                (item::GUILD_REGISTER, true) => [
                    (
                        "There is a note in the margin.",
                        "About a licence. A licence is a fee to the guild. Stone will cross without one.",
                    ),
                    ("Entered in the spring of the flood.", "We rose to the occasion."),
                ],
                (item::GUILD_REGISTER, false) => [
                    (
                        "I have yet to read your entry.",
                        "Do. My name is spelt correctly.",
                    ),
                    (
                        "The clerk may remember more than he wrote.",
                        "Clerks remember what they are paid to file.",
                    ),
                ],
                (item::MASON_TALLY, true) => [
                    (
                        "No other carrier, it says.",
                        "The mason hires out wagons of his own. Naturally he saw no others.",
                    ),
                    (
                        "Sticks can be counted.",
                        "So can years. Where were his sticks all this while?",
                    ),
                ],
                (item::MASON_TALLY, false) => [
                    (
                        "You seem to know what is on them.",
                        "I know what a mason thinks of carriers.",
                    ),
                    (
                        "A court may like sticks better than talk.",
                        "Then I shall bring both.",
                    ),
                ],
                (_, true) => [
                    (
                        "\u{2018}Holt will keep the count,\u{2019} it says.",
                        "Then he trusted a Holt. I am touched.",
                    ),
                    (
                        "Three parts in ten for the piers. Not four.",
                        "Ask whoever counted the fourth. I am a carrier.",
                    ),
                ],
                (_, false) => [
                    ("Careful of what?", "Of who was told, my lord."),
                    (
                        "You have seen it before, then?",
                        "I have seen his seal. It was on better news than this.",
                    ),
                ],
            };
            let mut beat = with_retorts(line(PIERS, text, from), &retorts);
            let shown = match object {
                item::GUILD_REGISTER => Some((case.shown_register, 250)),
                item::MASON_TALLY => Some((case.shown_tally, 200)),
                _ => None,
            };
            if let Some((false, off)) = shown
                && !self.toll.concealed.contains(&object)
            {
                let lower = (price - off).max(150);
                let text = if object == item::GUILD_REGISTER {
                    "Read it with me: no cart licence, and no wagon."
                } else {
                    "Count the notches with me."
                };
                beat.retorts.push(Retort {
                    text: text.into(),
                    answer: format!(
                        "He reads longer than he needs to. \u{201c}We need not trouble a court. Say {lower} gold, and I go.\u{201d}"
                    ),
                    action: Some(Action::Present { item: object, to: PIERS }),
                });
            }
            out.push(beat);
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
    /// now stands. A seal the rules will not allow is answered as one that cannot yet be set.
    pub fn seal_answers(&self, option: CharterOption) -> Vec<Line> {
        use CharterOption::*;
        let c = charter::case(self);
        let price = c.price.whole_gold();
        let treasury = self.treasury.whole_gold();
        let allowed = self.check(self.player, &Action::SettleCharter { option }).is_ok();
        let mut out = Vec::new();
        let heard = self.last(|k| matches!(k, EventKind::Talked { with, .. } if *with == PIERS));
        let piers: String = match option {
            RenewToHolt => "Wise, my lord. My men need not even move their stools.".into(),
            ReturnToCrown if c.proof => {
                "The Crown reads everything and pays slowly. I see I shall have to be patient.".into()
            }
            ReturnToCrown => "The Crown, on what you can show it? I shall sleep well.".into(),
            BuyOut if self.treasury >= c.price => {
                format!(
                    "{price} gold, counted where I can see it, and you will not find me at this booth again."
                )
            }
            BuyOut => {
                format!("{price} gold, my lord, and your chest holds {treasury}. I can wait while you look.")
            }
            SharedLease if allowed => "Half. I shall want a guildsman who goes home for his dinner.".into(),
            SharedLease => "I have not said yes to half of anything.".into(),
            FreeBridge if c.has_register || c.audited => {
                "No toll, no booth, nothing left to hold. You pay dearly to be rid of one man.".into()
            }
            FreeBridge => "Lift the bar if you like. I shall have it put back by law.".into(),
        };
        out.push(line(PIERS, piers, heard));
        let teller = self.teller();
        if let Some(who) = teller {
            let text = match option {
                RenewToHolt => "So nothing changes at that booth. Be sure you can say why.",
                ReturnToCrown if c.proof => {
                    "The piers stay where your grandfather set them. Let someone else count over them."
                }
                ReturnToCrown => "They will not take it from us on your word alone.",
                BuyOut if self.treasury >= c.price => "A heavy purse for a light cart. Let it be the last.",
                BuyOut => "We haven't it. Don't offer what is not in the chest.",
                SharedLease if allowed => "Two names on it, then. See that one of them can add.",
                SharedLease => "That is not yet yours to give. Don't seal for other people.",
                FreeBridge if self.treasury < Money::gold(150) => {
                    "That wants a hundred and fifty gold. Count it first."
                }
                FreeBridge if !(c.has_register || c.audited) => "He will sue, and we shall pay for that too.",
                FreeBridge => "Then every wet spring is ours to pay for.",
            };
            out.push(line(who, text, self.inherited(Inheritance::Debts)));
        }
        let at_table = self.table();
        // Beran brings his bargain back when the seal touches the tolls; otherwise the first witness at the
        // table answers, with something different for each seal.
        let bargain = self
            .promises
            .iter()
            .find(|(_, p)| p.to == BERAN && p.term == Term::RestoreTolls)
            .filter(|_| {
                matches!(option, RenewToHolt | FreeBridge)
                    && at_table.contains(&BERAN)
                    && teller != Some(BERAN)
            });
        let beran = bargain.map(|(&id, p)| {
            let (renew, free, from) = match p.status {
                Status::Made | Status::Due => (
                    "Your father and I had an understanding about the tolls. I should hate it to have died with him.",
                    "And my tolls, my lord? One does ask.",
                    self.last(|k| matches!(k, EventKind::Promised { id: i, .. } if *i == id)),
                ),
                Status::Kept => (
                    "Your father kept faith with me over the tolls. I have been telling people it runs in the family.",
                    "You would take away the tolls your father gave me? I shall remember which of you was generous.",
                    self.last(|k| matches!(k, EventKind::PromiseKept { id: i } if *i == id)),
                ),
                Status::Broken => (
                    "A bargain everybody has heard of is so hard to forget. Your father managed it. I should not try twice.",
                    "No tolls at all. Your father only withheld mine; you are more thorough.",
                    self.last(|k| matches!(k, EventKind::PromiseBroken { id: i } if *i == id)),
                ),
            };
            (BERAN, if option == RenewToHolt { renew } else { free }, from)
        });
        let witness = beran.or_else(|| {
            [FERRYMAN, MASON, CLERK, YSABEL, SIR_HUGH, AGNES, OREN, BERAN]
                .into_iter()
                .find(|p| Some(*p) != teller && at_table.contains(p) && !self.told(*p).is_empty())
                .map(|p| (p, self.on_the_seal(p, option, c.proof), self.told(p)))
        });
        if let Some((who, text, from)) = witness {
            out.push(line(who, text, from));
        }
        out.retain(|l| !l.from.is_empty());
        out
    }

    /// One witness's word on one seal, each in their own way of talking.
    fn on_the_seal(&self, who: PersonId, option: CharterOption, proof: bool) -> &'static str {
        use CharterOption::*;
        let lines: [&str; 5] = match who {
            FERRYMAN => [
                "Lease it, then. I'll count 'em over, same as before.",
                "Let 'em send a man. I'll tell him, if he sits where I can.",
                "Pay him? He's had his purse. I saw him have it.",
                "Guild can count what it likes. I'll count after.",
                "No toll. There goes the last of my counting.",
            ],
            MASON => [
                "Lease him what you like. He still brought no stone.",
                "Tell the Crown to bring its court. With chairs.",
                "Pay him for hauling I did myself? Your coin.",
                "Guild can have half a bridge. I built it whole.",
                "Free. And who pays me to point it? The Keep, is it?",
            ],
            CLERK => [
                "I shall file the lease beside my margin note. They may quarrel quietly.",
                "If the Crown asks, I will read it my margin. Twice, if required.",
                "Whatever else you do, my lord, take a receipt.",
                "I have been ruling a second column, in hope.",
                "Then I close the account. I had grown attached to it.",
            ],
            YSABEL => [
                "After all that? I'll go on counting, then, and you'll go on hearing about it.",
                "Good. I'll tell them what I counted, slowly, so they get it down.",
                "Pay him if you like. It was still never carried.",
                "A guildsman at the book. I'll be reading over his shoulder.",
                "Nothing to count, nothing to skim. Father would have hated it.",
            ],
            SIR_HUGH => [
                "I didn't ask, last time. I'm asking now. Are you sure, lad?",
                "If the Crown wants an old man who stood by that staging, it can have me.",
                "Pay him and have him gone. I'd not enjoy watching it.",
                "There are good men in that hall, lad, if you do the choosing.",
                "The carters will drink to you. Somebody sober should watch the piers.",
            ],
            AGNES => [
                "I shall record that you knew what you knew.",
                if proof {
                    "Then I will set my name under it."
                } else {
                    "It does not add up for me yet. It will not for them."
                },
                "Enter it as a purchase, not a debt. He knows the difference.",
                "Two hands on one book. I will want to see both.",
                "No receipts, and piers to keep. I trust you have added that.",
            ],
            OREN => [
                "I can bless a lease. I should prefer not to be asked.",
                "Unto the Crown, then. I had a text ready.",
                "Paying a man to stop is not forgiving him. You may do both.",
                "Two in one yoke. Look who walks beside you.",
                "The poor cross free. I shall take some credit on Sunday.",
            ],
            _ => [
                "My nephew will be so grateful. I shall remind him how grateful.",
                "The Crown. How thorough. I do hope my health permits me to be asked.",
                "Generous to the boy. Your family always was, in its way.",
                "Half to the guild. Someone will have to teach them how we count.",
                "Nothing to count. You have put an old man quite out of work.",
            ],
        };
        lines[match option {
            RenewToHolt => 0,
            ReturnToCrown => 1,
            BuyOut => 2,
            SharedLease => 3,
            FreeBridge => 4,
        }]
    }

    /// What the seal costs in one short line, with what it rests on left to the full terms.
    pub fn price_line(&self, option: CharterOption) -> String {
        let c = charter::case(self);
        let treasury = self.treasury.whole_gold();
        match option {
            CharterOption::RenewToHolt => "Holt keeps the booth, and silver goes missing as before.".into(),
            CharterOption::ReturnToCrown => "The house gives up the bridge to the Crown's count.".into(),
            CharterOption::BuyOut => format!("{} gold. The chest holds {treasury}.", c.price.whole_gold()),
            CharterOption::SharedLease => "Half the bridge and all the bookkeeping to the guild.".into(),
            CharterOption::FreeBridge => {
                format!("150 gold to the piers, and no toll after. The chest holds {treasury}.")
            }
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
