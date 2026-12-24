//! Money moves only as ledger postings between accounts. The treasury is kept beside the ledger and must
//! agree with it. Tolls keep four figures apart: projected (a forecast), collected (paid at the booth),
//! diverted (skimmed to the Holt company) and costs; what reaches the treasury is the rest.
use super::promises::{self, Pledge, Term};
use super::{Spot, World};
use crate::action::{Action, Refusal};
use crate::ids::{person, place};
use crate::{EventId, EventKind, Money, PersonId, PlaceId, Time};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Account {
    /// Income and costs that come from or go outside the house: a source or a sink with no balance.
    Outside,
    Treasury,
    TollBooth,
    TollCosts,
    /// The Holt company, which Beran's relative runs.
    Holt,
    /// Money tied up for the Goldacre grain reserve until it is spent.
    Reserve,
    Purse(PersonId),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub at: Time,
    pub from: Account,
    pub to: Account,
    pub amount: Money,
    pub memo: String,
    pub cause: Option<EventId>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ledger {
    pub entries: Vec<Entry>,
}

impl Ledger {
    pub fn balance(&self, account: Account) -> Money {
        self.entries
            .iter()
            .map(|e| {
                let mut m = Money(0);
                if e.to == account {
                    m += e.amount;
                }
                if e.from == account {
                    m -= e.amount;
                }
                m
            })
            .sum()
    }

    pub fn total(&self, memo: &str) -> Money {
        self.entries
            .iter()
            .filter(|e| e.memo == memo)
            .map(|e| e.amount)
            .sum()
    }
}

/// The toll figures as the Journal and the treasury show them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TollTotals {
    /// What the bridge is expected to bring in each month at full traffic. A forecast, not money.
    pub projected_month: Money,
    pub collected: Money,
    pub diverted: Money,
    pub costs: Money,
    pub received: Money,
}

/// The Goldacre stores: grain in measures, with the part set aside for the reserve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grain {
    pub stock: i32,
    pub reserve: i32,
}

pub const TOLL_PROJECTED_MONTH: Money = Money::gold(18);
/// Gross tolls per day: the projected month divided over thirty days, in pence.
const TOLL_DAY: Money = Money(144);
const TOLL_COSTS_DAY: Money = Money(12);
const UPKEEP_MONTH: Money = Money::gold(30);
/// Grain eaten by the tenants and the town each winter, in measures.
const WINTER_NEED: i32 = 400;

pub const MEMO_COLLECTED: &str = "toll collected";
pub const MEMO_DIVERTED: &str = "toll diverted";
pub const MEMO_COSTS: &str = "toll costs";
pub const MEMO_RECEIVED: &str = "toll received";

impl World {
    pub(crate) fn post(
        &mut self,
        from: Account,
        to: Account,
        amount: Money,
        memo: &str,
        cause: Option<EventId>,
    ) {
        if amount == Money(0) {
            return;
        }
        let at = self.now;
        if to == Account::Treasury {
            self.treasury += amount;
        }
        if from == Account::Treasury {
            self.treasury -= amount;
        }
        self.ledger.entries.push(Entry {
            at,
            from,
            to,
            amount,
            memo: memo.into(),
            cause,
        });
    }

    /// The treasury agrees with the ledger, and the toll booth holds nothing between cycles.
    pub fn reconciles(&self) -> bool {
        self.treasury == self.ledger.balance(Account::Treasury)
            && self.ledger.balance(Account::TollBooth) == Money(0)
    }

    pub fn toll_totals(&self) -> TollTotals {
        TollTotals {
            projected_month: TOLL_PROJECTED_MONTH,
            collected: self.ledger.total(MEMO_COLLECTED),
            diverted: self.ledger.total(MEMO_DIVERTED),
            costs: self.ledger.total(MEMO_COSTS),
            received: self.ledger.total(MEMO_RECEIVED),
        }
    }

    pub fn grain_free(&self) -> i32 {
        self.grain.stock - self.grain.reserve
    }
}

pub(crate) fn open(w: &mut World) {
    w.post(
        Account::Outside,
        Account::Treasury,
        Money::gold(342),
        "opening",
        None,
    );
    w.post(
        Account::Outside,
        Account::Purse(person::BERAN),
        Money::gold(200),
        "opening",
        None,
    );
}

/// The daily toll cycle. Only the cart traffic that pays the toll goes through the booth, so the money
/// leaves the booth in full on the same day.
pub(crate) fn collect_tolls(w: &mut World) {
    if !w.tolls_active {
        return;
    }
    let cause = w.last_enacted;
    let skim = if w.skimmed {
        Money(TOLL_DAY.0 * 2 / 5)
    } else {
        Money(0)
    };
    let received = TOLL_DAY - skim - TOLL_COSTS_DAY;
    w.post(
        Account::Outside,
        Account::TollBooth,
        TOLL_DAY,
        MEMO_COLLECTED,
        cause,
    );
    w.post(Account::TollBooth, Account::Holt, skim, MEMO_DIVERTED, cause);
    w.post(
        Account::TollBooth,
        Account::TollCosts,
        TOLL_COSTS_DAY,
        MEMO_COSTS,
        cause,
    );
    w.post(
        Account::TollBooth,
        Account::Treasury,
        received,
        MEMO_RECEIVED,
        cause,
    );
}

/// The first of the month: rents, farm and mill receipts come in, and the household is paid its upkeep.
pub(crate) fn monthly_accounts(w: &mut World) {
    let incomes: Vec<(PlaceId, Money)> = w.income.iter().map(|(p, m)| (*p, *m)).collect();
    for (_, amount) in incomes {
        w.post(
            Account::Outside,
            Account::Treasury,
            amount,
            "holding income",
            None,
        );
    }
    w.post(
        Account::Treasury,
        Account::Outside,
        UPKEEP_MONTH,
        "household upkeep",
        None,
    );
}

/// The weekly grain cart. While the tolls run it is held at the booth for a day, and that delay is recorded.
pub(crate) fn shipment(w: &mut World) {
    let Some(cause) = w.last_enacted else { return };
    if !w.tolls_active {
        return;
    }
    let delayed = w.record_in(
        place::HERON_BRIDGE,
        EventKind::ShipmentDelayed { after: cause },
        &[],
        &[cause],
        &[],
    );
    let at = w.now.plus_days(1);
    w.schedule_at(at, super::schedule::Happening::MillerTurn { cause: delayed });
}

/// The mill complains about grain that arrives late, and everyone who hears of it learns of the delay.
pub(crate) fn miller_complains(w: &mut World, cause: EventId) {
    w.record_in(
        place::CROWNMARKET,
        EventKind::MillerComplained { cause },
        &[person::MILLER],
        &[cause],
        &[person::MILLER],
    );
}

/// The winter the grain has to last. Free grain is used first, then the reserve, and any shortfall is famine.
pub(crate) fn winter_stores(w: &mut World) {
    let free = w.grain_free();
    let used_free = WINTER_NEED.min(free.max(0));
    let shortfall = WINTER_NEED - used_free;
    let used_reserve = shortfall.min(w.grain.reserve);
    w.grain.stock -= used_free + used_reserve;
    w.grain.reserve -= used_reserve;
    let famine = shortfall - used_reserve;
    if famine > 0 {
        w.record_in(
            place::GOLDACRE,
            EventKind::Famine { measures: famine },
            &[],
            &[],
            &[person::MAUD],
        );
    }
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    match action {
        Action::EnactTolls { .. } => {
            if actor != w.player {
                Err(Refusal::Requires("Only the house can reopen the bridge."))
            } else if w.tolls_active {
                Err(Refusal::Requires("The tolls are already running."))
            } else if w.player_spot != Spot::Tollhouse {
                Err(Refusal::Requires(
                    "The tollhouse must be reopened from the tollhouse.",
                ))
            } else {
                Ok(())
            }
        }
        Action::Endow { what } => check_endowment(w, actor, *what),
        _ => Ok(()),
    }
}

fn check_endowment(w: &World, actor: PersonId, what: Pledge) -> Result<(), Refusal> {
    if actor != w.player {
        return Err(Refusal::Requires("Only the head of the house can endow."));
    }
    let term = promises::open_term(w, what).ok_or(Refusal::Requires("No promise asks for this."))?;
    match (what, term) {
        (Pledge::GrainReserve, Term::GrainReserve { measures, gold }) => {
            if w.player_spot != Spot::GrainStores {
                Err(Refusal::Requires(
                    "The reserve is set aside in the Goldacre grain stores.",
                ))
            } else if !w.flags.contains(&super::dialogue::Flag::FamilyAgreed) {
                Err(Refusal::Requires(
                    "The family's stores are not yours to commit until Elinor agrees.",
                ))
            } else if w.grain_free() < measures {
                Err(Refusal::Requires("Not enough free grain at Goldacre."))
            } else if w.treasury < gold {
                Err(Refusal::Requires("The treasury cannot pay for the reserve."))
            } else {
                Ok(())
            }
        }
        (Pledge::Chapel, Term::ChapelRepair { gold }) => {
            if w.player_spot != Spot::Chapel {
                Err(Refusal::Requires("The repair is paid at Oakwood chapel."))
            } else if w.treasury < gold {
                Err(Refusal::Requires("The treasury cannot pay for the repair."))
            } else {
                Ok(())
            }
        }
        _ => Err(Refusal::Requires("That promise does not ask for this.")),
    }
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    match action {
        Action::EnactTolls { honest } => {
            w.tolls_active = true;
            w.skimmed = !honest;
            let id = w.record(
                EventKind::TollsEnacted { by: actor, honest },
                &[actor],
                &[],
                &[actor],
            );
            w.last_enacted = Some(id);
            promises::fulfil(w, Pledge::Tolls, Some(id));
            id
        }
        Action::Endow { what } => {
            let term = promises::open_term(w, what).expect("checked before performing");
            let (gold, measures) = match term {
                Term::GrainReserve { measures, gold } => {
                    w.post(Account::Treasury, Account::Reserve, gold, "grain reserve", None);
                    w.grain.reserve += measures;
                    (gold, measures)
                }
                Term::ChapelRepair { gold } => {
                    w.post(Account::Treasury, Account::Outside, gold, "chapel repair", None);
                    (gold, 0)
                }
                _ => unreachable!("checked before performing"),
            };
            let id = w.record(
                EventKind::Endowed {
                    by: actor,
                    what,
                    gold,
                    measures,
                },
                &[actor],
                &[],
                &[actor],
            );
            promises::fulfil(w, what, Some(id));
            id
        }
        _ => unreachable!("economy performs only tolls and endowments"),
    }
}
