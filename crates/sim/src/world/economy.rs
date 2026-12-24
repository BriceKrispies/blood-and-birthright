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
    /// The Holt company, which Beran's nephew runs.
    Holt,
    /// The private repair purse for the bridge piers.
    Repairs,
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
    /// The holding that paid or was paid for, where one did.
    #[serde(default)]
    pub place: Option<PlaceId>,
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
    /// Paid to the Holt company for nothing.
    pub diverted: Money,
    /// Held back for the bridge piers, as Aldren's order has it.
    pub repairs: Money,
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
/// Grain eaten by the tenants and the town this winter, in measures. The stores alone do not cover it.
pub(crate) const WINTER_NEED: i32 = 700;

pub const MEMO_COLLECTED: &str = "toll collected";
pub const MEMO_DIVERTED: &str = "toll diverted";
pub const MEMO_REPAIRS: &str = "toll held for repairs";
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
            place: None,
        });
    }

    /// Completes the latest entry with what only becomes known after it: the event it belongs to, or the holding.
    pub(crate) fn note_entry(&mut self, cause: Option<EventId>, place: Option<PlaceId>) {
        if let Some(e) = self.ledger.entries.last_mut() {
            e.cause = e.cause.or(cause);
            e.place = e.place.or(place);
        }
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
            repairs: self.ledger.total(MEMO_REPAIRS),
            costs: self.ledger.total(MEMO_COSTS),
            received: self.ledger.total(MEMO_RECEIVED),
        }
    }

    /// What a month of the bridge would come to under an open count or on the old arrangement, as things
    /// stand: (to the treasury, held for the piers, to Holt & Sons).
    pub fn toll_month(&self, honest: bool) -> (Money, Money, Money) {
        let s = split(self, 30, !honest);
        (s.received, s.repairs, s.holt)
    }

    /// What the bridge brings the house in a month as things stand: what reaches the treasury, after costs and any
    /// share taken off. Nothing while the tolls are not running.
    pub fn toll_month_received(&self) -> Money {
        if self.tolls_active {
            self.toll_month(!self.skimmed).0
        } else {
            Money(0)
        }
    }

    /// The household's monthly income as the screens state it: the holdings' rents and the bridge's tolls.
    pub fn monthly_takings(&self) -> Money {
        self.monthly_income() + self.toll_month_received()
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

struct Split {
    gross: Money,
    repairs: Money,
    holt: Money,
    costs: Money,
    received: Money,
}

/// The sharing of so many days' takings.
fn split(w: &World, days: i64, skimmed: bool) -> Split {
    let free_guild = w
        .promises
        .values()
        .any(|p| p.term.pledge() == Pledge::GuildLiberties && p.status != promises::Status::Broken);
    let gross = Money(TOLL_DAY.0 * days * if free_guild { 3 } else { 4 } / 4);
    let (repairs, holt) = if skimmed {
        (Money(gross.0 * 3 / 10), Money(gross.0 / 10))
    } else {
        (Money(0), Money(0))
    };
    let costs = Money(TOLL_COSTS_DAY.0 * days);
    let received = gross - repairs - holt - costs;
    Split {
        gross,
        repairs,
        holt,
        costs,
        received,
    }
}

/// The daily toll cycle. Under the old arrangement three in ten are held for the piers and one goes to Holt &
/// Sons. A sworn liberty for the guild's carts takes a quarter off the takings.
pub(crate) fn collect_tolls(w: &mut World) {
    collect_days(w, 1);
}

fn collect_days(w: &mut World, days: i64) {
    if !w.tolls_active {
        return;
    }
    let cause = w.last_enacted;
    let Split {
        gross,
        repairs,
        holt,
        costs,
        received,
    } = split(w, days, w.skimmed);
    w.post(Account::Outside, Account::TollBooth, gross, MEMO_COLLECTED, cause);
    w.post(Account::TollBooth, Account::Repairs, repairs, MEMO_REPAIRS, cause);
    w.post(Account::TollBooth, Account::Holt, holt, MEMO_DIVERTED, cause);
    w.post(Account::TollBooth, Account::TollCosts, costs, MEMO_COSTS, cause);
    w.post(
        Account::TollBooth,
        Account::Treasury,
        received,
        MEMO_RECEIVED,
        cause,
    );
}

/// The first of the month during the first winter: rents, farm and mill receipts come in, and the household is
/// paid its upkeep.
pub(crate) fn monthly_accounts(w: &mut World) {
    let incomes: Vec<(PlaceId, Money)> = w.income.iter().map(|(p, m)| (*p, *m)).collect();
    for (place, amount) in incomes {
        if amount == Money(0) {
            continue;
        }
        w.post(
            Account::Outside,
            Account::Treasury,
            amount,
            "holding income",
            None,
        );
        w.note_entry(None, Some(place));
    }
    w.post(
        Account::Treasury,
        Account::Outside,
        UPKEEP_MONTH,
        "household upkeep",
        None,
    );
}

/// The later years are reckoned once a year. Most of what comes in goes out again on the household, the harvest
/// and repairs; what is left over is a quarter of one month's surplus, with a month of the bridge's takings.
pub(crate) fn yearly_accounts(w: &mut World) {
    let surplus = w.monthly_income() - UPKEEP_MONTH;
    let kept = Money(surplus.0 / 4);
    let income = Money(w.monthly_income().0 * 12);
    w.post(
        Account::Outside,
        Account::Treasury,
        income,
        "the year's rents and receipts",
        None,
    );
    w.post(
        Account::Treasury,
        Account::Outside,
        income - kept,
        "the year's household, harvest and repairs",
        None,
    );
    collect_days(w, 30);
    // A year is eaten and a harvest brought in, some better than others.
    let good = (w.now.year() * 37 + 5).rem_euclid(9) * 25;
    w.grain.stock = w.grain.reserve + 500 + good;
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
        let id = w.record_in(
            place::GOLDACRE,
            EventKind::Famine { measures: famine },
            &[],
            &[],
            // The head of the house hears it with the winter, not again from each place he rides to.
            &[person::MAUD, w.player],
        );
        super::residents::react_town(w, super::residents::Trigger::Famine, id);
    }
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    match action {
        Action::EnactTolls { .. } => {
            if actor != w.player {
                Err(Refusal::Requires("Only the house can reopen the bridge."))
            } else if w.warden == Some(person::ROLF) {
                Err(Refusal::Requires("The Warden holds the bridge now."))
            } else if actor != person::EDRIC {
                Err(Refusal::Requires("The charter is in dispute."))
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
        (Pledge::GrainReserve, Term::GrainReserve { gold, .. }) => {
            if w.player_spot != Spot::GrainStores {
                Err(Refusal::Requires(
                    "The reserve is set aside in the Goldacre grain stores.",
                ))
            } else if !w.flags.contains(&super::dialogue::Flag::FamilyAgreed) {
                Err(Refusal::Requires(
                    "The family's stores are not yours to commit until Elinor agrees.",
                ))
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
            super::residents::react_town(w, super::residents::Trigger::Tolls { honest }, id);
            id
        }
        Action::Endow { what } => {
            let term = promises::open_term(w, what).expect("checked before performing");
            let (gold, measures) = match term {
                Term::GrainReserve { measures, gold } => {
                    w.post(Account::Treasury, Account::Reserve, gold, "grain reserve", None);
                    // The gold buys the measures: the reserve is new grain, locked in its own barn.
                    w.grain.stock += measures;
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
            if what == Pledge::GrainReserve {
                super::residents::react_town(w, super::residents::Trigger::Reserve, id);
            }
            id
        }
        _ => unreachable!("economy performs only tolls and endowments"),
    }
}
