//! Winter, the years between, and inheritance. Time moves to milestones only when the player advances to them, and
//! decisions due before a milestone must be answered first. At Edric's death his rights, property, debts, records
//! and evidence pass to Hugh, but not the office. Hugh settles the charter of Heron Bridge in person, and that choice
//! ends the campaign with one of four endings built from what happened.
use super::economy::{self, Account};
use super::schedule::Happening;
use super::toll::Link;
use super::{Spot, World};
use crate::action::{Action, Refusal};
use crate::event::EventId;
use crate::ids::{person, place};
use crate::{EventKind, Money, PersonId, Time};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Milestone {
    /// The first of December: the winter stores are eaten and the first decision is put.
    Winter1462,
    /// Lady Day in March.
    Lent1463,
    /// Hugh Vale comes of age at eighteen.
    HughAdult,
    /// Edric dies, and Hugh takes the house.
    EdricDies,
}

impl Milestone {
    pub const ALL: [Milestone; 4] = [
        Milestone::Winter1462,
        Milestone::Lent1463,
        Milestone::HughAdult,
        Milestone::EdricDies,
    ];

    pub fn time(self) -> Time {
        match self {
            Milestone::Winter1462 => Time::at(1462, 12, 1, 0, 0),
            Milestone::Lent1463 => Time::at(1463, 3, 25, 0, 0),
            Milestone::HughAdult => Time::at(1471, 9, 9, 0, 0),
            Milestone::EdricDies => Time::at(1476, 3, 2, 9, 0),
        }
    }
}

/// What the house is doing. Winter as Warden and winter in opposition have different decisions.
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
    /// The reserve is released into free grain.
    ReleaseReserve,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub label: String,
    pub effects: Vec<Effect>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    pub title: String,
    pub choices: Vec<Choice>,
    pub deadline: Time,
    pub answer: Option<u8>,
    /// What happens if the deadline passes unanswered.
    pub lapse_to: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CharterStatus {
    /// The Crown's charter, held by the house.
    Crown,
    /// Holt & Sons claim the bridge's renewal after Edric's death.
    Disputed,
    /// The bridge is leased to Holt & Sons.
    Holt,
    /// Hugh bought the company out.
    Bought,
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
    /// Pay the company two hundred gold and be done with it.
    BuyOut,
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
    /// The ledger was proven and the Crown took the bridge back.
    LedgerKept,
    /// The company was bought out, and the house pays for the bridge.
    BridgeBought,
    /// The bridge stays with Holt & Sons, and the skim with it.
    HoltCharter,
    /// Rolf holds the wardenship, and the Vale lives in opposition.
    LongOpposition,
}

/// The price of the charter when Hugh buys it out.
const BUYOUT: Money = Money::gold(200);

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    match action {
        Action::AdvanceTo { to } => {
            if actor != w.player {
                return Err(Refusal::Requires("Only the house can advance time."));
            }
            if to.time() <= w.now {
                return Err(Refusal::Requires("That milestone has already passed."));
            }
            let blocked = w
                .decisions
                .values()
                .any(|d| d.answer.is_none() && d.deadline <= to.time());
            if blocked {
                Err(Refusal::Requires("Answer the decision waiting for you first."))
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
                Err(Refusal::Requires("Already decided."))
            } else if usize::from(*option) >= decision.choices.len() {
                Err(Refusal::Requires("No such choice."))
            } else {
                Ok(())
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
            let (pa, pb) = (&w.people[a], &w.people[b]);
            let age = |p: &super::Person| w.now.year() - p.born;
            if !pa.alive || !pb.alive || pa.spouse.is_some() || pb.spouse.is_some() {
                Err(Refusal::Requires("One of them is dead or already married."))
            } else if age(pa) < 16 || age(pb) < 16 {
                Err(Refusal::Requires("Both must be at least sixteen."))
            } else if pb.house == w.people[&person::EDRIC].house {
                Err(Refusal::Requires("Marry outside the house."))
            } else if w.treasury < Money::gold(30) {
                Err(Refusal::Requires("The treasury cannot pay the dowry."))
            } else {
                Ok(())
            }
        }
        Action::SettleCharter { option } => {
            if actor != w.player {
                return Err(Refusal::Requires("Only the house can settle the charter."));
            }
            if w.charter.status != CharterStatus::Disputed {
                return Err(Refusal::Requires("There is no charter dispute to settle."));
            }
            if w.player_spot != Spot::Tollhouse {
                return Err(Refusal::Requires("The charter is settled at the tollhouse."));
            }
            match option {
                CharterOption::ReturnToCrown => {
                    // The proof is the two inherited pieces, and it has to have been put to the auditor.
                    let proven = w.toll.audited.contains(&Link::BeranDiverted);
                    let held = [crate::ids::item::FERRY_BOOK, crate::ids::item::GUILD_REGISTER]
                        .iter()
                        .all(|i| w.holder.get(i) == Some(&actor));
                    if !proven || !held {
                        Err(Refusal::Requires(
                            "Without the book and the register, proven to the auditor, the Crown will not take the bridge back.",
                        ))
                    } else {
                        Ok(())
                    }
                }
                CharterOption::BuyOut => {
                    if w.treasury < BUYOUT {
                        Err(Refusal::Requires("The treasury cannot buy the company out."))
                    } else {
                        Ok(())
                    }
                }
                CharterOption::RenewToHolt => Ok(()),
            }
        }
        _ => Ok(()),
    }
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    match action {
        Action::AdvanceTo { to } => w.record(EventKind::Waited { until: to.time() }, &[actor], &[], &[actor]),
        Action::Decide { id, option } => {
            let effects = w.decisions[&id].choices[option as usize].effects.clone();
            w.decisions
                .get_mut(&id)
                .expect("checked before performing")
                .answer = Some(option);
            apply_effects(w, &effects);
            w.record(EventKind::DecisionMade { id, option }, &[actor], &[], &[actor])
        }
        Action::ArrangeMarriage { a, b } => {
            w.people.get_mut(&a).expect("listed").spouse = Some(b);
            w.people.get_mut(&b).expect("listed").spouse = Some(a);
            let dowry = Money::gold(30);
            w.post(Account::Treasury, Account::Outside, dowry, "dowry", None);
            w.record(EventKind::Married { a, b, dowry }, &[a, b], &[], &[actor, a, b])
        }
        Action::SettleCharter { option } => {
            let id = match option {
                CharterOption::RenewToHolt => {
                    w.charter.status = CharterStatus::Holt;
                    w.tolls_active = true;
                    w.skimmed = true;
                    w.record(
                        EventKind::CharterSettled { by: actor, option },
                        &[actor],
                        &[],
                        &[actor],
                    )
                }
                CharterOption::ReturnToCrown => {
                    w.charter.status = CharterStatus::Crown;
                    w.tolls_active = true;
                    w.skimmed = false;
                    w.record(
                        EventKind::CharterSettled { by: actor, option },
                        &[actor],
                        &[],
                        &[actor],
                    )
                }
                CharterOption::BuyOut => {
                    w.post(Account::Treasury, Account::Holt, BUYOUT, "charter buy-out", None);
                    w.charter.status = CharterStatus::Bought;
                    w.tolls_active = true;
                    w.skimmed = false;
                    w.record(
                        EventKind::CharterSettled { by: actor, option },
                        &[actor],
                        &[],
                        &[actor],
                    )
                }
            };
            let ending = choose_ending(w, option);
            w.ending = Some(ending);
            w.record(EventKind::Ended { ending }, &[actor], &[id], &[actor]);
            id
        }
        _ => unreachable!("succession performs only milestones, decisions, marriages and the charter"),
    }
}

fn apply_effects(w: &mut World, effects: &[Effect]) {
    for effect in effects {
        match effect {
            Effect::Spend(amount) => w.post(Account::Treasury, Account::Outside, *amount, "decision", None),
            Effect::Earn(amount) => w.post(Account::Outside, Account::Treasury, *amount, "decision", None),
            Effect::Influence(delta) => w.influence += delta,
            Effect::Opinion { who, delta } => {
                if let Some(p) = w.people.get_mut(who) {
                    p.opinion += delta;
                }
            }
            Effect::ReleaseReserve => {
                w.grain.reserve = 0;
            }
        }
    }
}

fn open_decision(w: &mut World, title: &str, choices: Vec<Choice>, deadline: Time, lapse_to: u8) {
    let id = DecisionId(w.next_decision);
    w.next_decision += 1;
    w.decisions.insert(
        id,
        Decision {
            title: title.into(),
            choices,
            deadline,
            answer: None,
            lapse_to,
        },
    );
    w.record(EventKind::DecisionOpened { id }, &[], &[], &[person::EDRIC]);
    w.schedule_at(deadline, Happening::DecisionLapse { id });
}

fn choice(label: &str, effects: Vec<Effect>) -> Choice {
    Choice {
        label: label.into(),
        effects,
    }
}

/// A milestone arrives. Winter eats the stores, the decisions are put, and at Edric's death the house passes.
pub(crate) fn milestone(w: &mut World, m: Milestone) {
    w.record_in(
        place::CROWNMARKET,
        EventKind::Milestone { which: m },
        &[],
        &[],
        &[person::EDRIC],
    );
    match m {
        Milestone::Winter1462 => {
            economy::winter_stores(w);
            let deadline = Time::at(1462, 12, 15, 0, 0);
            let choices = if w.warden == Some(person::ROLF) {
                vec![
                    choice(
                        "Petition the Crown for tenant relief.",
                        vec![
                            Effect::Influence(-10),
                            Effect::Opinion {
                                who: person::MAUD,
                                delta: 10,
                            },
                        ],
                    ),
                    choice(
                        "Hold a feast for the Goldacre tenants.",
                        vec![
                            Effect::Spend(Money::gold(40)),
                            Effect::Opinion {
                                who: person::MAUD,
                                delta: 15,
                            },
                        ],
                    ),
                    choice("Wait and see.", vec![]),
                ]
            } else {
                vec![
                    choice(
                        "Take the Goldacre surplus for the town.",
                        vec![
                            Effect::Earn(Money::gold(20)),
                            Effect::Opinion {
                                who: person::MAUD,
                                delta: -20,
                            },
                        ],
                    ),
                    choice(
                        "Open the stores to the tenants.",
                        vec![
                            Effect::Spend(Money::gold(10)),
                            Effect::Opinion {
                                who: person::MAUD,
                                delta: 20,
                            },
                        ],
                    ),
                    choice("Leave the stores as they are.", vec![]),
                ]
            };
            open_decision(w, "Winter at Goldacre", choices, deadline, 2);
        }
        Milestone::Lent1463 => {
            let deadline = Time::at(1463, 4, 10, 0, 0);
            let choices = vec![
                choice(
                    "Lend seed to the Goldacre farms.",
                    vec![
                        Effect::Spend(Money::gold(30)),
                        Effect::Opinion {
                            who: person::MAUD,
                            delta: 20,
                        },
                    ],
                ),
                choice(
                    "Sell the spring grain.",
                    vec![
                        Effect::Earn(Money::gold(30)),
                        Effect::Opinion {
                            who: person::MAUD,
                            delta: -20,
                        },
                    ],
                ),
                choice("Leave the spring as it is.", vec![]),
            ];
            open_decision(w, "Spring sowing", choices, deadline, 2);
        }
        Milestone::HughAdult => {
            let deadline = Time::at(1471, 10, 9, 0, 0);
            let choices = vec![
                choice(
                    "Let Hugh manage the Goldacre rents.",
                    vec![Effect::Opinion {
                        who: person::MAUD,
                        delta: 10,
                    }],
                ),
                choice(
                    "Keep Hugh at the Keep with his tutor.",
                    vec![Effect::Spend(Money::gold(20))],
                ),
            ];
            open_decision(w, "Hugh comes of age", choices, deadline, 1);
        }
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
    let effects = decision.choices[option as usize].effects.clone();
    apply_effects(w, &effects);
    w.record(EventKind::DecisionLapsed { id }, &[], &[], &[person::EDRIC]);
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
        &[person::YSABEL, person::MAUD],
    );
    if w.warden == Some(edric) {
        w.warden = None;
        w.record_in(
            place::CROWNMARKET,
            EventKind::OfficeLapsed { was: edric },
            &[],
            &[],
            &[person::EDRIC],
        );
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
    let known_to_edric: Vec<usize> = w
        .history
        .iter()
        .enumerate()
        .filter(|(_, e)| e.known_by.contains(&edric))
        .map(|(i, _)| i)
        .collect();
    for i in known_to_edric {
        w.history[i].known_by.insert(heir);
    }
    inherit(w, heir, Inheritance::Records);
    let held: Vec<crate::ItemId> = w
        .holder
        .iter()
        .filter(|(_, h)| **h == edric)
        .map(|(i, _)| *i)
        .collect();
    for object in held {
        w.holder.insert(object, heir);
    }
    inherit(w, heir, Inheritance::Evidence);
    inherit(w, heir, Inheritance::Reputation);
    if let Some(p) = w.people.get_mut(&heir) {
        p.trade = super::Trade::Noble;
        p.work = Spot::Keep;
        p.hours = (8, 17);
        p.opinion = p.opinion.max(0);
    }
    w.player = heir;
    w.player_spot = Spot::Keep;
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
        &[edric, heir],
        &[],
        &[heir],
    );
}

/// The ending follows from the charter choice and from who holds the office when the house passes.
fn choose_ending(w: &World, option: CharterOption) -> Ending {
    if w.warden == Some(person::ROLF) {
        return Ending::LongOpposition;
    }
    match option {
        CharterOption::ReturnToCrown => Ending::LedgerKept,
        CharterOption::BuyOut => Ending::BridgeBought,
        CharterOption::RenewToHolt => Ending::HoltCharter,
    }
}
