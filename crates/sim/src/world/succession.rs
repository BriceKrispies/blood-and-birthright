//! Winter, the years between, and inheritance. Time moves to milestones only when the player advances to them, and
//! decisions due before a milestone must be answered first. Winter as Warden and winter out of office put
//! different questions. What is chosen is remembered, and much of it decides what Hugh can do later. At Edric's
//! death his rights, property, debts, records and evidence pass to Hugh, but not the office.
use super::Trade;
use super::dialogue::Flag;
use super::economy::{self, Account};
use super::{Spot, World};
use crate::action::{Action, Refusal};
use crate::event::EventId;
use crate::ids::{item, person, place};
use crate::{EventKind, ItemId, Money, PersonId, PlaceId, Time};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Milestone {
    /// The first of December: the winter stores are eaten and winter's questions are put.
    Winter1462,
    /// Lady Day in March.
    Lent1463,
    /// The ferryman grows old.
    Years1465,
    /// Holt & Sons grow.
    Years1468,
    /// Hugh Vale comes of age at eighteen.
    HughAdult,
    /// Another wet spring tries the piers.
    Years1473,
    /// Edric dies, and Hugh takes the house.
    EdricDies,
}

impl Milestone {
    pub const ALL: [Milestone; 7] = [
        Milestone::Winter1462,
        Milestone::Lent1463,
        Milestone::Years1465,
        Milestone::Years1468,
        Milestone::HughAdult,
        Milestone::Years1473,
        Milestone::EdricDies,
    ];

    /// Each opens on a morning, when people are about.
    pub fn time(self) -> Time {
        match self {
            Milestone::Winter1462 => Time::at(1462, 12, 1, 9, 0),
            Milestone::Lent1463 => Time::at(1463, 3, 25, 9, 0),
            Milestone::Years1465 => Time::at(1465, 6, 24, 9, 0),
            Milestone::Years1468 => Time::at(1468, 9, 29, 9, 0),
            Milestone::HughAdult => Time::at(1471, 9, 9, 9, 0),
            Milestone::Years1473 => Time::at(1473, 4, 1, 9, 0),
            Milestone::EdricDies => Time::at(1476, 3, 2, 9, 0),
        }
    }
}

/// What the house is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// Before the sitting.
    Campaign,
    Warden,
    Opposition,
    /// The office was left vacant after adjourned sittings.
    Vacant,
    /// Edric is dead and Hugh holds the house.
    Heir,
    Ended,
}

pub fn phase(w: &World) -> Phase {
    if w.ending.is_some() {
        Phase::Ended
    } else if w.player == person::HUGH_VALE {
        Phase::Heir
    } else if !w.council_done {
        Phase::Campaign
    } else {
        match w.warden {
            Some(person::EDRIC) => Phase::Warden,
            Some(person::ROLF) => Phase::Opposition,
            _ => Phase::Vacant,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DecisionId(pub u16);

/// A consequence of a choice. Money moves through the ledger; opinions move the people themselves.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    Spend(Money),
    Earn(Money),
    Influence(i32),
    Opinion {
        who: PersonId,
        delta: i32,
    },
    /// Grain put into (or taken from) the Goldacre stores.
    Grain(i32),
    /// The reserve is released into free grain.
    ReleaseReserve,
    /// A holding's monthly receipts change for good.
    Income {
        holding: PlaceId,
        delta: Money,
    },
    Mood {
        holding: PlaceId,
        delta: i32,
    },
    Remember(Flag),
    /// The bridge starts taking tolls honestly, or stops.
    Tolls(bool),
    /// A piece the house holds or can still get is put safely in the keep archive.
    Archive(ItemId),
}

/// What a choice cannot be made without.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Need {
    Funds(Money),
    Influence(i32),
    Reserve(i32),
    Holds(ItemId),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    /// What the player decides, in the player's words.
    pub label: String,
    /// What it costs and risks, shown before confirming.
    pub cost: String,
    /// How the family chronicle remembers it.
    pub tale: String,
    /// An order or a postponement, which a rider can carry. The rest is done face to face.
    #[serde(default)]
    pub rider: bool,
    pub needs: Vec<Need>,
    pub effects: Vec<Effect>,
}

/// Who may put a matter to the house, what they say, and what they answer to each choice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    pub who: PersonId,
    /// What they are in this matter, where that says more than their own standing. Empty otherwise.
    pub role: String,
    /// The question in their words.
    pub says: String,
    /// One line for each choice, in the choices' order.
    pub replies: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    pub title: String,
    /// Who is asking, and what for.
    pub prompt: String,
    /// Where it has to be settled.
    pub at: Spot,
    pub choices: Vec<Choice>,
    pub deadline: Time,
    pub answer: Option<u8>,
    /// What happens if the deadline passes unanswered.
    pub lapse_to: u8,
    /// Who puts it, the fittest first. Empty in saves made before matters had speakers.
    #[serde(default)]
    pub by: Vec<Voice>,
    /// When it was answered. Whoever put it stays until time moves on.
    #[serde(default)]
    pub answered: Option<Time>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CharterStatus {
    /// The Crown's charter, held by the house.
    Crown,
    /// Holt & Sons claim the bridge after Edric's death.
    Disputed,
    /// The bridge is leased to Holt & Sons.
    Holt,
    /// Hugh bought the company out.
    Bought,
    /// The guild and the house hold it between them.
    Shared,
    /// Nobody pays to cross.
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Charter {
    pub status: CharterStatus,
}

impl Default for Charter {
    fn default() -> Self {
        Charter {
            status: CharterStatus::Crown,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CharterOption {
    /// Renew the lease to Holt & Sons. The skim goes on.
    RenewToHolt,
    /// Take the bridge back for the Crown, on proof of the diversion.
    ReturnToCrown,
    /// Pay the company to be gone.
    BuyOut,
    /// Hold the bridge with the guild, which keeps the accounts.
    SharedLease,
    /// Abolish the toll and keep the piers from the house's own purse.
    FreeBridge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Inheritance {
    Rights,
    Property,
    Debts,
    Records,
    Evidence,
    Reputation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Ending {
    /// The diversion was proved and the Crown took the bridge back.
    LedgerKept,
    /// The company was bought out.
    BridgeBought,
    /// The bridge stays with Holt & Sons, and the skim with it.
    HoltCharter,
    /// Rolf holds the wardenship, and the company holds the bridge.
    LongOpposition,
    /// The guild and the house hold the bridge together.
    SharedBridge,
    /// The bridge is free.
    FreeBridge,
}

/// Whether the house can meet what a choice asks for, and if not, why.
pub fn unmet(w: &World, need: &Need) -> Option<&'static str> {
    match need {
        Need::Funds(m) => (w.treasury < *m).then_some("The treasury cannot bear it."),
        Need::Influence(n) => (w.influence < *n).then_some("The house has not the influence."),
        Need::Reserve(n) => (w.grain.reserve < *n).then_some("No reserve was set aside."),
        Need::Holds(i) => (w.holder.get(i) != Some(&w.player)).then_some("You do not have the paper for it."),
    }
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    match action {
        Action::AdvanceTo { to } => {
            if actor != w.player {
                return Err(Refusal::Requires("Only the house can advance time."));
            }
            if to.time() <= w.now {
                return Err(Refusal::Requires("That milestone has already passed."));
            }
            if w.player == person::HUGH_VALE {
                return Err(Refusal::Requires("Settle the bridge first."));
            }
            let blocked = w
                .decisions
                .values()
                .any(|d| d.answer.is_none() && d.deadline <= to.time());
            if blocked {
                Err(Refusal::Requires("Answer what is waiting for you first."))
            } else {
                Ok(())
            }
        }
        Action::Decide { id, option } => {
            if actor != w.player {
                return Err(Refusal::Requires("Only the house decides."));
            }
            let decision = w
                .decisions
                .get(id)
                .ok_or(Refusal::Requires("No such decision."))?;
            if decision.answer.is_some() {
                return Err(Refusal::Requires("Already decided."));
            }
            let choice = decision
                .choices
                .get(usize::from(*option))
                .ok_or(Refusal::Requires("No such choice."))?;
            if w.player_spot != decision.at && !choice.rider {
                return Err(Refusal::Requires(
                    "This has to be settled in person, where it is.",
                ));
            }
            match choice.needs.iter().find_map(|n| unmet(w, n)) {
                Some(why) => Err(Refusal::Requires(why)),
                None => Ok(()),
            }
        }
        Action::ArrangeMarriage { a, b } => {
            if actor != w.player {
                return Err(Refusal::Requires("Only the house arranges marriages."));
            }
            if a == b {
                return Err(Refusal::Requires("Two different people must marry."));
            }
            if ![person::YSABEL, person::HUGH_VALE].contains(a) {
                return Err(Refusal::Requires("Only the children of the house are arranged."));
            }
            let (Some(pa), Some(pb)) = (w.people.get(a), w.people.get(b)) else {
                return Err(Refusal::Requires("No such person."));
            };
            let age = |p: &super::Person| w.now.year() - p.born;
            if !pa.alive || !pb.alive || pa.spouse.is_some() || pb.spouse.is_some() {
                Err(Refusal::Requires("One of them is dead or already married."))
            } else if age(pa) < 16 || age(pb) < 16 {
                Err(Refusal::Requires("Both must be at least sixteen."))
            } else if pb.house == w.people[&person::EDRIC].house {
                Err(Refusal::Requires("Marry outside the house."))
            } else if b.0 < person::FIRST_RESIDENT {
                Err(Refusal::Requires("The great houses do not marry on a vote."))
            } else if !matches!(
                pb.trade,
                Trade::Noble | Trade::Clerk | Trade::Merchant | Trade::Miller | Trade::Mason | Trade::Tenant
            ) {
                Err(Refusal::Requires(
                    "Their household has no table to bring to yours.",
                ))
            } else if w.treasury < Money::gold(30) {
                Err(Refusal::Requires("The treasury cannot pay the dowry."))
            } else {
                Ok(())
            }
        }
        _ => Ok(()),
    }
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    match action {
        // Time has already passed. Edric may have died on the way, so the record is the new head's.
        Action::AdvanceTo { to } => {
            let who = w.player;
            // The account of the months has told him how each holding took them: no rider tells it again.
            for e in &mut w.history {
                if matches!(e.kind, EventKind::TownMood { .. }) {
                    e.known_by.insert(who);
                }
            }
            w.record(EventKind::Waited { until: to.time() }, &[who], &[], &[who])
        }
        Action::Decide { id, option } => {
            let effects = w.decisions[&id].choices[option as usize].effects.clone();
            let came = (w.player_spot == w.decisions[&id].at).then(|| w.player_spot.place());
            let now = w.now;
            let d = w.decisions.get_mut(&id).expect("checked before performing");
            d.answer = Some(option);
            d.answered = Some(now);
            let event = w.record(EventKind::DecisionMade { id, option }, &[actor], &[], &[actor]);
            apply_effects(w, &effects, event);
            if let Some(holding) = came {
                came_in_person(w, holding, event);
            }
            event
        }
        Action::ArrangeMarriage { a, b } => {
            w.people.get_mut(&a).expect("listed").spouse = Some(b);
            w.people.get_mut(&b).expect("listed").spouse = Some(a);
            let dowry = Money::gold(30);
            w.post(Account::Treasury, Account::Outside, dowry, "dowry", None);
            let id = w.record(EventKind::Married { a, b, dowry }, &[a, b], &[], &[actor, a, b]);
            super::residents::react_wedding(w, b, id);
            w.influence += WEDDING_INFLUENCE;
            id
        }
        _ => unreachable!("succession performs only milestones, decisions and marriages"),
    }
}

/// The ride is worth taking: the holding sees who came.
fn came_in_person(w: &mut World, holding: PlaceId, cause: EventId) {
    let delta = IN_PERSON_MOOD;
    apply_effects(w, &[Effect::Mood { holding, delta }], cause);
    let kind = EventKind::TownMood {
        holding,
        delta,
        why: "the lord coming in person".into(),
    };
    w.record_in(holding, kind, &[], &[cause], &[w.player]);
}

/// A wedding is talked of, and the house is asked to more tables.
const WEDDING_INFLUENCE: i32 = 10;

fn apply_effects(w: &mut World, effects: &[Effect], cause: EventId) {
    for effect in effects {
        match effect {
            Effect::Spend(amount) => w.post(
                Account::Treasury,
                Account::Outside,
                *amount,
                "decision",
                Some(cause),
            ),
            Effect::Earn(amount) => w.post(
                Account::Outside,
                Account::Treasury,
                *amount,
                "decision",
                Some(cause),
            ),
            Effect::Influence(delta) => w.influence += delta,
            Effect::Opinion { who, delta } => {
                if let Some(p) = w.people.get_mut(who) {
                    p.opinion = (p.opinion + delta).clamp(-100, 100);
                }
            }
            Effect::Grain(n) => w.grain.stock = (w.grain.stock + n).max(w.grain.reserve),
            Effect::ReleaseReserve => w.grain.reserve = 0,
            Effect::Income { holding, delta } => {
                if let Some(income) = w.income.get_mut(holding) {
                    *income += *delta;
                }
            }
            Effect::Mood { holding, delta } => {
                let houses: Vec<u32> = w
                    .residents()
                    .filter(|(_, p)| p.home.place() == *holding)
                    .map(|(_, p)| p.house)
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect();
                for house in houses {
                    if let Some(h) = w.households.get_mut(&house) {
                        h.mood = (h.mood + delta).clamp(-100, 100);
                    }
                }
            }
            Effect::Remember(flag) => {
                w.flags.insert(*flag);
            }
            Effect::Tolls(on) => {
                w.tolls_active = *on;
                w.skimmed = false;
                if *on {
                    w.last_enacted = Some(cause);
                    super::promises::fulfil(w, super::promises::Pledge::Tolls, Some(cause));
                }
            }
            Effect::Archive(object) => {
                if w.holder.get(object).is_some_and(|h| w.people[h].alive) {
                    w.holder.insert(*object, w.player);
                }
            }
        }
    }
}

struct Put {
    title: &'static str,
    prompt: &'static str,
    at: Spot,
    weeks: i64,
    choices: Vec<Choice>,
    by: Vec<Voice>,
}

fn open_decision(w: &mut World, put: Put) {
    let id = DecisionId(w.next_decision);
    w.next_decision += 1;
    let deadline = w.now.plus_days(7 * put.weeks);
    let lapse_to = put.choices.len() as u8 - 1;
    w.decisions.insert(
        id,
        Decision {
            title: put.title.into(),
            prompt: put
                .by
                .first()
                .map_or_else(|| put.prompt.into(), |v| v.says.clone()),
            at: put.at,
            choices: put.choices,
            deadline,
            answer: None,
            lapse_to,
            by: put.by,
            answered: None,
        },
    );
    let player = w.player;
    w.record(EventKind::DecisionOpened { id }, &[], &[], &[player]);
    w.schedule_at(deadline, super::schedule::Happening::DecisionLapse { id });
}

fn voice(who: PersonId, role: &str, says: &str, replies: [&str; 3]) -> Voice {
    Voice {
        who,
        role: role.into(),
        says: says.into(),
        replies: replies.map(String::from).to_vec(),
    }
}

/// Two townspeople of a calling, the second to stand in if the first cannot.
fn folk(w: &World, trade: Trade, role: &str, says: &str, replies: [&str; 3]) -> Vec<Voice> {
    let year = w.now.year();
    w.residents()
        .filter(|(_, p)| p.alive && p.trade == trade && year - p.born >= 18)
        .take(2)
        .map(|(&who, _)| voice(who, role, says, replies))
        .collect()
}

/// The ferryman's grandson: the youngest grown man who drives a cart.
fn grandson(w: &World, says: &str, replies: [&str; 3]) -> Option<Voice> {
    let year = w.now.year();
    w.residents()
        .filter(|(_, p)| p.alive && p.trade == Trade::Carter && p.pronoun == super::Pronoun::He)
        .filter(|(_, p)| (18..=35).contains(&(year - p.born)))
        .max_by_key(|(_, p)| p.born)
        .map(|(&who, _)| voice(who, "The ferryman's grandson", says, replies))
}

impl World {
    /// Who puts a matter: the first of its speakers who lives, is not the head of the house and is not already
    /// putting an earlier one. `None` leaves the place to speak for itself.
    pub fn speaker(&self, id: DecisionId) -> Option<&Voice> {
        let mut taken = Vec::new();
        for (&other, d) in &self.decisions {
            let waits = d.answer.is_none() || d.answered == Some(self.now);
            if other != id && !waits {
                continue;
            }
            let voice = d.by.iter().find(|v| {
                v.who != self.player
                    && !taken.contains(&v.who)
                    && self.people.get(&v.who).is_some_and(|p| p.alive)
            });
            if other == id {
                return voice;
            }
            taken.extend(voice.map(|v| v.who));
        }
        None
    }

    /// Where a matter holds someone: at its place while it waits, and until time moves on once answered.
    pub fn held_by_a_matter(&self, who: PersonId) -> Option<Spot> {
        self.decisions.iter().find_map(|(&id, d)| {
            let waits = d.answer.is_none() || d.answered == Some(self.now);
            (waits && self.speaker(id).is_some_and(|v| v.who == who)).then_some(d.at)
        })
    }
}

fn choice(label: &str, cost: &str, tale: &str, needs: Vec<Need>, effects: Vec<Effect>) -> Choice {
    Choice {
        label: label.into(),
        cost: cost.into(),
        tale: tale.into(),
        rider: false,
        needs,
        effects,
    }
}

impl Choice {
    fn by_rider(mut self) -> Self {
        self.rider = true;
        self
    }
}

/// What the people of a holding think of a lord who comes himself to settle their matter.
pub const IN_PERSON_MOOD: i32 = 4;

fn likes(who: PersonId, delta: i32) -> Effect {
    Effect::Opinion { who, delta }
}
fn mood(holding: PlaceId, delta: i32) -> Effect {
    Effect::Mood { holding, delta }
}
fn gold(n: i64) -> Money {
    Money::gold(n)
}

/// How the first winter's question about the bridge is put: with the barrier up since the old lord died, or with the
/// new Warden's own tolls already running.
struct BridgeSoFar {
    prompt: &'static str,
    says: &'static str,
    replies: [&'static str; 3],
    /// What is said, what it costs and how it is told afterwards.
    open: [&'static str; 3],
    /// What is said and how it is told afterwards.
    free: [&'static str; 2],
    wait: [&'static str; 3],
}

impl BridgeSoFar {
    fn of(w: &World) -> Self {
        let shut = BridgeSoFar {
            prompt: "The carters want an answer before the thaw. So does the man who counted the takings.",
            says: "Carters want to know before the thaw, my lord. So do I, that did the counting.",
            replies: [
                "Then I'll count true, and so will the other one.",
                "Free, then. There's carts will bless you, and piers that won't.",
                "Spring. I've waited on lords before.",
            ],
            open: [
                "Tolls again, counted in the open by two clerks.",
                "Fifteen gold to set up. Carters and the guild will grumble; Beran loses his share.",
                "He reopened the bridge with two clerks counting and the door left open.",
            ],
            free: [
                "Keep the bridge free and carry the piers ourselves.",
                "He left the bridge free and paid for its piers out of his own rents.",
            ],
            wait: [
                "Put it off until spring.",
                "No coin, but 8 standing. Everyone concerned takes it as an answer.",
                "He put off the question of the bridge, and it stayed put off.",
            ],
        };
        let lifted = [
            "Lift the toll and carry the piers ourselves.",
            "He lifted his own toll before the thaw and paid for the piers out of his own rents.",
        ];
        match (w.tolls_active, w.skimmed) {
            (false, _) => shut,
            (true, false) => BridgeSoFar {
                prompt: "The open count has run since the vote on borrowed clerks. The carters ask whether it is to last.",
                says: "Your clerk's count and mine agree, my lord. First time in years. Carters ask if it's to last.",
                replies: [
                    "Two clerks, then, and paid. I'll have someone to argue with.",
                    "You open it and you lift it. There's carts will bless you, and piers that won't.",
                    "I'll tell them you're thinking. They'll know what that means.",
                ],
                open: [
                    "It is to last. Two clerks of our own, and the door open.",
                    "Fifteen gold to set up. Carters and the guild will grumble; Beran loses his share.",
                    "He put two clerks on the bridge for good, counting with the door left open.",
                ],
                free: lifted,
                wait: [
                    "Ask me again in spring.",
                    "No coin, but 8 standing. Everyone concerned takes it as an answer.",
                    "He would not say whether the open count was to last.",
                ],
            },
            (true, true) => BridgeSoFar {
                prompt: "The tolls have run since the vote on the old arrangement, and the ferryman still counts carts.",
                says: "I still count them over, my lord. Ten go in the box and six come out. Same as your father's time.",
                replies: [
                    "Then I'll count true, and so will the other one.",
                    "Nothing in the box, nothing out of it. That's one way.",
                    "Aye. That's what he said, too.",
                ],
                open: [
                    "Then we count in the open, from today, with two clerks.",
                    "Fifteen gold to set up. Carters and the guild will grumble; Beran loses his share.",
                    "He was told the box was light, and put two clerks on it with the door left open.",
                ],
                free: lifted,
                wait: [
                    "Let it lie until spring.",
                    "No coin, but 8 standing. Everyone concerned takes it as an answer.",
                    "He was told the box was light, and let it lie.",
                ],
            },
        }
    }
}

/// Winter for a Warden: the bridge, the masons' old debt, and bread.
fn warden_winter(w: &mut World) {
    use person::*;
    use place::*;
    // What is asked depends on what the bridge has been doing since the vote.
    let bridge = BridgeSoFar::of(w);
    open_decision(
        w,
        Put {
            title: "The settlement of Heron Bridge",
            prompt: bridge.prompt,
            at: Spot::Tollhouse,
            weeks: 2,
            by: {
                let (says, replies) = (bridge.says, bridge.replies);
                let mut by = vec![voice(FERRYMAN, "", says, replies)];
                by.extend(folk(
                    w,
                    Trade::Tollkeeper,
                    "Who counted the takings",
                    says,
                    replies,
                ));
                by
            },
            choices: vec![
                choice(
                    bridge.open[0],
                    bridge.open[1],
                    bridge.open[2],
                    vec![Need::Funds(gold(15))],
                    vec![
                        Effect::Spend(gold(15)),
                        Effect::Tolls(true),
                        likes(AGNES, 15),
                        likes(BERAN, -20),
                        likes(FERRYMAN, 20),
                        mood(HERON_BRIDGE, -5),
                    ],
                ),
                choice(
                    bridge.free[0],
                    "Forty gold now and three a month from the Keep's receipts. The town will remember it.",
                    bridge.free[1],
                    vec![Need::Funds(gold(40))],
                    vec![
                        Effect::Spend(gold(40)),
                        Effect::Tolls(false),
                        Effect::Income {
                            holding: VALE_KEEP,
                            delta: Money(-720),
                        },
                        Effect::Remember(Flag::BridgeKeptUp),
                        mood(HERON_BRIDGE, 20),
                        mood(CROWNMARKET, 10),
                        likes(SIR_HUGH, 15),
                    ],
                ),
                choice(
                    bridge.wait[0],
                    bridge.wait[1],
                    bridge.wait[2],
                    vec![],
                    vec![Effect::Influence(-8), likes(BERAN, -10)],
                )
                .by_rider(),
            ],
        },
    );
    open_decision(
        w,
        Put {
            title: "The masons' account",
            prompt: "The yard is still owed for the last pointing of your father's piers. No paper says so but yours.",
            at: Spot::TimberYard,
            weeks: 3,
            by: {
                let replies = [
                    "In daylight, too. The yard will remember that.",
                    "No paper. We'll remember there was none.",
                    "Looking. My lads can't eat that.",
                ];
                let says =
                    "We pointed your father's piers, and the last of it is not paid. No paper says so.";
                let mut by = vec![voice(MASON, "", says, replies)];
                by.extend(folk(w, Trade::Mason, "Of the yard", says, replies));
                by
            },
            choices: vec![
                choice(
                    "Pay it, and thank them in daylight.",
                    "Fifty gold. It admits your father's private works.",
                    "He paid the masons what his father owed them, and said whose debt it was.",
                    vec![Need::Funds(gold(50))],
                    vec![
                        Effect::Spend(gold(50)),
                        Effect::Remember(Flag::MasonsPaid),
                        likes(MASON, 40),
                        mood(OAKWOOD, 15),
                    ],
                ),
                choice(
                    "No paper, no debt.",
                    "Costs nothing today. The mason will not forget it.",
                    "He would not pay the masons for work no paper showed.",
                    vec![],
                    vec![
                        Effect::Remember(Flag::MasonsRefused),
                        likes(MASON, -60),
                        mood(OAKWOOD, -15),
                    ],
                ),
                choice(
                    "Say you will look into it.",
                    "Costs a little standing in Oakwood.",
                    "The masons were told their account was being looked into.",
                    vec![],
                    vec![likes(MASON, -20), mood(OAKWOOD, -5)],
                )
                .by_rider(),
            ],
        },
    );
    open_decision(
        w,
        Put {
            title: "Bread for the town",
            prompt: "Lanes families are at the guildhall door by seven. Goldacre has what there is.",
            at: Spot::GrainStores,
            weeks: 2,
            by: {
                let replies = [
                    "God keep you. I'll have the stones turning tonight.",
                    "Downriver grain. Dear, but they'll eat.",
                    "The town eats, then. Goldacre won't thank you.",
                ];
                let says = "There's Lanes folk at the guildhall door by seven. Goldacre has what there is.";
                let mut by = vec![voice(MILLER, "", says, replies)];
                by.extend(folk(w, Trade::Carter, "From the grain stores", says, replies));
                by
            },
            choices: vec![
                choice(
                    if w.grain.reserve > 0 {
                        "Open the reserve."
                    } else {
                        "Open the reserve, if there is one."
                    },
                    "Spends the grain you locked away. There will be none for another bad year.",
                    "In the hard weeks he broke open the reserve and fed the lanes.",
                    vec![Need::Reserve(1)],
                    vec![
                        Effect::ReleaseReserve,
                        mood(CROWNMARKET, 20),
                        mood(GOLDACRE, 10),
                        likes(OREN, 15),
                    ],
                ),
                choice(
                    "Buy grain from downriver.",
                    "Thirty-five gold at winter prices.",
                    "He bought grain from downriver at winter prices and did not complain of it.",
                    vec![Need::Funds(gold(35))],
                    vec![
                        Effect::Spend(gold(35)),
                        Effect::Grain(150),
                        mood(CROWNMARKET, 12),
                        likes(MAUD, 10),
                    ],
                )
                .by_rider(),
                choice(
                    "Take the Goldacre share for the town.",
                    "Twenty gold to the treasury. Your mother's tenants go short.",
                    "He took Goldacre's share for the town, and Goldacre ate turnips.",
                    vec![],
                    vec![Effect::Earn(gold(20)), mood(GOLDACRE, -25), likes(MAUD, -30)],
                )
                .by_rider(),
            ],
        },
    );
}

/// Winter out of office: Rolf's levy on the tenants, building an opposition, and a creditor.
fn opposition_winter(w: &mut World) {
    use person::*;
    use place::*;
    open_decision(
        w,
        Put {
            title: "The Warden's levy",
            prompt: "Rolf's collectors want grain for the watch from every Vale farm, by Twelfth Night.",
            at: Spot::Farms,
            weeks: 2,
            by: folk(
                w,
                Trade::Guard,
                "Rolf's collector",
                "The Warden wants grain for his watch from every Vale farm, by Twelfth Night.",
                [
                    "Paid in full. I'd not have thought it of you.",
                    "Thin barns this year. I'll take your word, for now.",
                    "The farms it is. They'll not love either of us.",
                ],
            ),
            choices: vec![
                choice(
                    "Pay the levy for the tenants.",
                    "Forty gold. Goldacre keeps its grain.",
                    "Out of office, he paid his tenants' levy from his own chest.",
                    vec![Need::Funds(gold(40))],
                    vec![Effect::Spend(gold(40)), mood(GOLDACRE, 25), likes(MAUD, 20)],
                )
                .by_rider(),
                choice(
                    "Hide the grain in the old malt cellars.",
                    "No coin, but 10 standing. If it is talked of, Rolf will have the law of it.",
                    "He hid his tenants' grain under the malt house and met the collectors smiling.",
                    vec![],
                    vec![
                        Effect::Remember(Flag::GrainHidden),
                        Effect::Influence(-10),
                        mood(GOLDACRE, 10),
                        likes(AGNES, -15),
                    ],
                ),
                choice(
                    "Let the farms pay.",
                    "Nothing from the house. A great deal from the farms.",
                    "He let the farms pay Rolf's levy.",
                    vec![],
                    vec![Effect::Grain(-120), mood(GOLDACRE, -25), likes(MAUD, -25)],
                )
                .by_rider(),
            ],
        },
    );
    open_decision(
        w,
        Put {
            title: "An opposition",
            prompt: "Three councillors will dine with you if you ask. Asking is noticed.",
            at: Spot::Guildhall,
            weeks: 4,
            by: {
                let replies = [
                    "Then lay the table. We will come, and be seen coming.",
                    "The Crown is slow, but it reads. I will not say I advised it.",
                    "As you like. Others will not sit still.",
                ];
                let says = "Three of us on the council would dine with you, if you asked. Asking is noticed.";
                let mut by = vec![voice(OREN, "", says, replies), voice(SIR_HUGH, "", says, replies)];
                by.extend(folk(w, Trade::Priest, "Of the council", says, replies));
                by
            },
            choices: vec![
                choice(
                    "Host them, and keep hosting them.",
                    "Twenty gold and fifteen influence.",
                    "He kept a table for Rolf's opponents all that winter.",
                    vec![Need::Funds(gold(20)), Need::Influence(15)],
                    vec![
                        Effect::Spend(gold(20)),
                        Effect::Influence(-15),
                        Effect::Remember(Flag::AlliesGathered),
                        likes(SIR_HUGH, 20),
                        likes(OREN, 10),
                        likes(CLERK, 20),
                    ],
                ),
                choice(
                    "Send the toll figures to the Crown.",
                    "Ten gold for a lawyer. Needs the ferryman's book.",
                    "He sent the ferryman's figures to the Crown and waited.",
                    vec![Need::Funds(gold(10)), Need::Holds(item::FERRY_BOOK)],
                    vec![
                        Effect::Spend(gold(10)),
                        Effect::Remember(Flag::CrownPetitioned),
                        likes(ROLF, -20),
                        likes(AGNES, 15),
                        mood(HERON_BRIDGE, 10),
                    ],
                ),
                choice(
                    "Bide, and be seen to bide.",
                    "Costs 5 standing while others move.",
                    "He kept his head down and let Rolf have the town.",
                    vec![],
                    vec![Effect::Influence(-5)],
                )
                .by_rider(),
            ],
        },
    );
    open_decision(
        w,
        Put {
            title: "A creditor at the Keep",
            prompt: "Holt & Sons present your father's note for flood carriage, now that no chain protects you.",
            at: Spot::Keep,
            weeks: 3,
            by: {
                let replies = [
                    "Paid, and here is your receipt. So we did carry.",
                    "Selling trees to be rid of me? They grow slowly.",
                    "We'll keep the note, then. Paper is patient.",
                ];
                let says = "Your father's note for flood carriage, my lord. No chain to hide behind now.";
                let mut by = vec![voice(PIERS, "", says, replies)];
                by.extend(folk(w, Trade::Carter, "Holt's man", says, replies));
                by
            },
            choices: vec![
                choice(
                    "Pay it and take their receipt.",
                    "Sixty gold, and it reads as an admission that they carried.",
                    "He paid Holt & Sons for carriage and kept their receipt.",
                    vec![Need::Funds(gold(60))],
                    vec![
                        Effect::Spend(gold(60)),
                        Effect::Remember(Flag::HoltLeased),
                        likes(BERAN, 15),
                    ],
                ),
                choice(
                    "Sell standing timber to hold them off.",
                    "Oakwood earns four gold less each month from now on.",
                    "He sold the Oakwood timber sooner than sign anything of Holt's.",
                    vec![],
                    vec![
                        Effect::Earn(gold(30)),
                        Effect::Income {
                            holding: OAKWOOD,
                            delta: gold(-4),
                        },
                        mood(OAKWOOD, -10),
                    ],
                )
                .by_rider(),
                choice(
                    "Refuse the note to their faces.",
                    "Costs 12 standing in town. They will keep the note.",
                    "He told Holt & Sons to their faces that he owed them nothing.",
                    vec![],
                    vec![Effect::Influence(-12), likes(BERAN, -15), likes(FERRYMAN, 15)],
                ),
            ],
        },
    );
}

/// A milestone arrives: the winter eats, questions are put, and at Edric's death the house passes.
pub(crate) fn milestone(w: &mut World, m: Milestone) {
    use person::*;
    use place::*;
    if w.ending.is_some() || !w.people[&EDRIC].alive {
        return;
    }
    w.record_in(CROWNMARKET, EventKind::Milestone { which: m }, &[], &[], &[EDRIC]);
    match m {
        Milestone::Winter1462 => {
            economy::winter_stores(w);
            if w.warden == Some(EDRIC) {
                warden_winter(w);
            } else {
                opposition_winter(w);
            }
        }
        Milestone::Lent1463 => open_decision(
            w,
            Put {
                title: "Spring sowing",
                prompt: "The reeve wants to know what goes in the ground, and who pays for it.",
                at: Spot::Farms,
                weeks: 2,
                by: folk(
                    w,
                    Trade::Tenant,
                    "The reeve",
                    "What goes in the ground, my lord, and who pays for it?",
                    [
                        "Seed from the house. They'll not forget that spring.",
                        "Sold? Then we sow thin and pray.",
                        "Same as last year, then.",
                    ],
                ),
                choices: vec![
                    choice(
                        "Lend the tenants seed.",
                        "Thirty gold, repaid in loyalty and slowly in rents.",
                        "He lent seed that spring and never pressed for it.",
                        vec![Need::Funds(gold(30))],
                        vec![
                            Effect::Spend(gold(30)),
                            Effect::Income {
                                holding: GOLDACRE,
                                delta: gold(3),
                            },
                            mood(GOLDACRE, 20),
                            likes(MAUD, 15),
                        ],
                    ),
                    choice(
                        "Sell the seed corn while the price is high.",
                        "Thirty gold in hand; thinner farms after.",
                        "He sold the seed corn at a good price, once.",
                        vec![],
                        vec![
                            Effect::Earn(gold(30)),
                            Effect::Income {
                                holding: GOLDACRE,
                                delta: gold(-5),
                            },
                            mood(GOLDACRE, -20),
                            likes(MAUD, -20),
                        ],
                    )
                    .by_rider(),
                    choice(
                        "Sow as last year.",
                        "Nothing changes.",
                        "The farms were sown as they had always been.",
                        vec![],
                        vec![],
                    )
                    .by_rider(),
                ],
            },
        ),
        Milestone::Years1465 => open_decision(
            w,
            Put {
                title: "The old ferryman",
                prompt: "His legs are gone and his grandson works the pole. He still has things in his head nobody else has.",
                at: Spot::FerryLanding,
                weeks: 8,
                by: {
                    let mut by = vec![voice(
                        FERRYMAN,
                        "",
                        "My legs are gone and the boy works the pole. There's things in my head nobody else has.",
                        [
                            "A fire and a chair. I'll go on remembering for you.",
                            "Take it, then, before the damp does.",
                            "The boy'll see to me. He'll not see to what I know.",
                        ],
                    )];
                    by.extend(grandson(
                        w,
                        "Grandfather is past the pole. He still has things in his head nobody else has.",
                        [
                            "He'll sit warm. I'm obliged to you.",
                            "Have the book. It's no use to a pole.",
                            "I'll see to him, then.",
                        ],
                    ));
                    by
                },
                choices: vec![
                    choice(
                        "Settle a pension on him for life.",
                        "Twenty-four gold. He lives warm, and remembers.",
                        "He pensioned the ferryman, who had a fire to sit by for the years he had left, and somebody to tell.",
                        vec![Need::Funds(gold(24))],
                        vec![
                            Effect::Spend(gold(24)),
                            Effect::Remember(Flag::FerrymanPensioned),
                            likes(FERRYMAN, 50),
                            mood(HERON_BRIDGE, 10),
                        ],
                    ),
                    choice(
                        "Ask him for his book, to keep safe at the Keep.",
                        "Six gold. The paper survives, whatever becomes of him.",
                        "He brought the ferryman's book to the archive before the damp had it.",
                        vec![Need::Funds(gold(6))],
                        vec![
                            Effect::Spend(gold(6)),
                            Effect::Remember(Flag::BookArchived),
                            Effect::Archive(item::FERRY_BOOK),
                        ],
                    ),
                    choice(
                        "Leave him to his grandson.",
                        "Nothing from the house.",
                        "The ferryman was left to his grandson.",
                        vec![],
                        vec![likes(FERRYMAN, -10)],
                    )
                    .by_rider(),
                ],
            },
        ),
        Milestone::Years1468 => open_decision(
            w,
            Put {
                title: "Holt & Sons grow",
                prompt: "Piers Holt has six wagons now and offers to carry all the Vale's goods on a long contract.",
                at: Spot::Guildhall,
                weeks: 6,
                by: {
                    let replies = [
                        "Your own wagons. We shall be neighbours on the road.",
                        "Done. You will not regret the ready money.",
                        "By the load, then. I can wait.",
                    ];
                    let says =
                        "Six wagons now. Holt and Sons will carry all the Vale's goods, on a long contract.";
                    let mut by = vec![voice(PIERS, "", says, replies)];
                    by.extend(folk(w, Trade::Carter, "Holt's man", says, replies));
                    by
                },
                choices: vec![
                    choice(
                        "Build our own carriers instead.",
                        "Forty-five gold. Three a month more in receipts, and no need of him.",
                        "He put the house's own wagons on the road rather than hire Holt's.",
                        vec![Need::Funds(gold(45))],
                        vec![
                            Effect::Spend(gold(45)),
                            Effect::Income {
                                holding: CROWNMARKET,
                                delta: gold(3),
                            },
                            Effect::Remember(Flag::OwnCarriers),
                            likes(PIERS, -20),
                        ],
                    ),
                    choice(
                        "Sign the contract.",
                        "Thirty gold on signing. His claim on the bridge will read better for it.",
                        "He signed a carriage contract with Piers Holt for ready money.",
                        vec![],
                        vec![
                            Effect::Earn(gold(30)),
                            Effect::Remember(Flag::HoltLeased),
                            likes(PIERS, 25),
                        ],
                    ),
                    choice(
                        "Hire by the load, as before.",
                        "Nothing changes.",
                        "He went on hiring carts by the load.",
                        vec![],
                        vec![],
                    ),
                ],
            },
        ),
        Milestone::HughAdult => open_decision(
            w,
            Put {
                title: "What Hugh is to learn",
                prompt: "He is eighteen. He will hold all this, and you will not always be there to tell him what it is.",
                at: Spot::Keep,
                weeks: 6,
                by: {
                    let says = "He is eighteen. He will hold all this, and we will not always be by to tell him what it is.";
                    let replies = [
                        "Candles and old paper, then. He will know what we signed.",
                        "He will come home muddy, and knowing their names.",
                        "The guild will have him. See that they give him back.",
                        "His own way, then. I hope it is a good one.",
                    ]
                    .map(String::from);
                    [ELINOR, YSABEL]
                        .into_iter()
                        .map(|who| Voice {
                            who,
                            role: String::new(),
                            says: says.into(),
                            replies: replies.to_vec(),
                        })
                        .collect()
                },
                choices: vec![
                    choice(
                        "The archive: every paper, and what it means.",
                        "Twelve gold for a tutor in law.",
                        "Hugh Vale spent his nineteenth year in the archive with a lawyer and bad candles.",
                        vec![Need::Funds(gold(12))],
                        vec![
                            Effect::Spend(gold(12)),
                            Effect::Remember(Flag::HughReads),
                            likes(AGNES, 15),
                        ],
                    ),
                    choice(
                        "The road: the tenants, the yards, the river.",
                        "Twelve gold. They will talk to him as to one of their own.",
                        "Hugh Vale spent his nineteenth year on the road and came home knowing names.",
                        vec![Need::Funds(gold(12))],
                        vec![
                            Effect::Spend(gold(12)),
                            Effect::Remember(Flag::HughRides),
                            likes(MASON, 20),
                            likes(FERRYMAN, 20),
                            mood(HERON_BRIDGE, 10),
                        ],
                    ),
                    choice(
                        "The guild: bind him apprentice to the guildhall.",
                        "Twelve gold. The guild will treat him as its own.",
                        "Hugh Vale sat at the foot of the guild table and learned who paid whom.",
                        vec![Need::Funds(gold(12))],
                        vec![
                            Effect::Spend(gold(12)),
                            Effect::Remember(Flag::HughGuild),
                            likes(CLERK, 20),
                            mood(CROWNMARKET, 10),
                        ],
                    ),
                    choice(
                        "Let him find his own way.",
                        "Costs nothing.",
                        "Hugh Vale was left to find his own way, and found several.",
                        vec![],
                        vec![],
                    ),
                ],
            },
        ),
        Milestone::Years1473 => open_decision(
            w,
            Put {
                title: "The piers again",
                prompt: "A wet spring. The mason's apprentice says the middle pier is drinking.",
                at: Spot::Crossing,
                weeks: 6,
                by: folk(
                    w,
                    Trade::Mason,
                    "The mason's apprentice",
                    "A wet spring, my lord, and the middle pier is drinking.",
                    [
                        "Done right and written down. Master would have liked that.",
                        "A patch. I'll be back to it.",
                        "It has stood. So had the last one, till it didn't.",
                    ],
                ),
                choices: vec![
                    choice(
                        "Repair it properly, and write down who was paid what.",
                        "Fifty-five gold.",
                        "He mended the middle pier and entered every penny where anyone could read it.",
                        vec![Need::Funds(gold(55))],
                        vec![
                            Effect::Spend(gold(55)),
                            Effect::Remember(Flag::BridgeKeptUp),
                            mood(HERON_BRIDGE, 20),
                        ],
                    ),
                    choice(
                        "Patch it.",
                        "Fifteen gold, and it will want doing again.",
                        "He patched the middle pier.",
                        vec![Need::Funds(gold(15))],
                        vec![Effect::Spend(gold(15))],
                    ),
                    choice(
                        "It has stood this long.",
                        "Nothing, unless it falls.",
                        "He said the pier had stood this long.",
                        vec![],
                        vec![mood(HERON_BRIDGE, -20)],
                    ),
                ],
            },
        ),
        Milestone::EdricDies => death(w),
    }
}

/// A decision whose deadline passes is settled by its default choice.
pub(crate) fn lapse(w: &mut World, id: DecisionId) {
    let Some(decision) = w.decisions.get(&id).cloned() else {
        return;
    };
    if decision.answer.is_some() {
        return;
    }
    let option = decision.lapse_to;
    if let Some(d) = w.decisions.get_mut(&id) {
        d.answer = Some(option);
    }
    let player = w.player;
    let event = w.record(EventKind::DecisionLapsed { id }, &[], &[], &[player]);
    apply_effects(w, &decision.choices[option as usize].effects, event);
}

/// Edric dies. The office does not pass; everything else does.
fn death(w: &mut World) {
    let edric = person::EDRIC;
    let heir = person::HUGH_VALE;
    if let Some(p) = w.people.get_mut(&edric) {
        p.alive = false;
    }
    w.record_in(
        place::VALE_KEEP,
        EventKind::Death { of: edric },
        &[edric],
        &[],
        &[person::YSABEL, person::ELINOR, heir],
    );
    if w.warden == Some(edric) {
        w.warden = None;
        w.record_in(
            place::CROWNMARKET,
            EventKind::OfficeLapsed { was: edric },
            &[],
            &[],
            &[heir],
        );
    }
    if w.warden.is_some_and(|who| !w.people[&who].alive) {
        w.warden = None;
    }
    for owner in w.owner.values_mut() {
        *owner = heir;
    }
    inherit(w, heir, Inheritance::Rights);
    inherit(w, heir, Inheritance::Property);
    for promise in w.promises.values_mut() {
        if promise.maker == edric {
            promise.maker = heir;
        }
    }
    inherit(w, heir, Inheritance::Debts);
    for event in &mut w.history {
        if event.known_by.contains(&edric) {
            event.known_by.insert(heir);
        }
    }
    inherit(w, heir, Inheritance::Records);
    for holder in w.holder.values_mut() {
        if *holder == edric {
            *holder = heir;
        }
    }
    inherit(w, heir, Inheritance::Evidence);
    inherit(w, heir, Inheritance::Reputation);
    // Loyalties are to persons: what people felt for the father comes down halved.
    for (id, p) in &mut w.people {
        if *id != heir {
            p.opinion /= 2;
        }
    }
    if let Some(p) = w.people.get_mut(&heir) {
        p.trade = super::Trade::Noble;
        p.work = Spot::Keep;
        p.hours = (8, 17);
    }
    w.player = heir;
    w.player_spot = Spot::Keep;
    w.offers.clear();
    w.audiences.clear();
    w.tolls_active = true;
    w.skimmed = true;
    w.charter.status = CharterStatus::Disputed;
}

fn inherit(w: &mut World, heir: PersonId, what: Inheritance) {
    let edric = person::EDRIC;
    w.record_in(
        place::VALE_KEEP,
        EventKind::Inherited {
            from: edric,
            to: heir,
            what,
        },
        &[heir],
        &[],
        &[heir],
    );
}
