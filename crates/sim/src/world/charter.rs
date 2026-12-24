//! Hugh's dispute. Piers Holt holds the booth and claims the bridge until his grandfather's carriage is paid.
//! What Hugh can do about it depends on which witnesses are alive and willing, which papers came down to him,
//! what was proven, what is in the treasury, and who holds the wardenship. Renewing the lease is always open.
use super::dialogue::Flag;
use super::economy::Account;
use super::electors::Office;
use super::promises::{Pledge, Status};
use super::succession::{CharterOption, CharterStatus, Ending};
use super::toll::Link;
use super::{Spot, World};
use crate::action::{Action, Refusal};
use crate::event::EventId;
use crate::ids::{item, person, place};
use crate::{EventKind, Money, PersonId};

/// Those who can tell Hugh something about the bridge money.
pub const WITNESSES: [PersonId; 9] = [
    person::FERRYMAN,
    person::MASON,
    person::CLERK,
    person::SIR_HUGH,
    person::BERAN,
    person::OREN,
    person::AGNES,
    person::YSABEL,
    person::ELINOR,
];
/// Witnesses who saw coin or stone move themselves, and whose word a court will weigh.
pub(super) const FIRSTHAND: [PersonId; 4] =
    [person::FERRYMAN, person::MASON, person::CLERK, person::SIR_HUGH];
/// What it costs to take the toll away for good.
const FREE_PRICE: Money = Money::gold(150);

/// Whether this person will tell Hugh what they know. It turns on how the house used them.
pub fn will_testify(w: &World, who: PersonId) -> bool {
    let trust = w.people[&who].opinion
        + match who {
            person::FERRYMAN if w.flags.contains(&Flag::FerrymanPensioned) => 40,
            person::MASON if w.flags.contains(&Flag::MasonsRefused) => -60,
            person::MASON if w.flags.contains(&Flag::HughRides) => 20,
            person::CLERK if w.flags.contains(&Flag::HughGuild) => 20,
            _ => 0,
        };
    w.people[&who].alive && trust >= -20
}

/// What Hugh has in hand, as far as the dispute is concerned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub heard_claim: bool,
    pub negotiated: bool,
    /// Living witnesses who have told him what they saw.
    pub witnesses: Vec<PersonId>,
    /// The auditor certified the diversion in Edric's time.
    pub audited: bool,
    pub has_book: bool,
    pub has_register: bool,
    pub has_tally: bool,
    pub shown_register: bool,
    pub shown_tally: bool,
    /// Enough to set before the Crown, given who holds the wardenship.
    pub proof: bool,
    /// The guild will stand in as partner.
    pub guild: bool,
    /// What Piers Holt will take to be gone.
    pub price: Money,
}

pub fn case(w: &World) -> Case {
    let hugh = person::HUGH_VALE;
    let knows = |f: &dyn Fn(&EventKind) -> bool| w.knows(hugh, f);
    let heard_claim = knows(
        &|k| matches!(k, EventKind::Talked { with, topic: super::dialogue::Topic::Charter } if *with == person::PIERS),
    );
    let negotiated = knows(&|k| matches!(k, EventKind::TermsAnswered { .. }));
    let witnesses: Vec<PersonId> = WITNESSES
        .into_iter()
        .filter(|p| knows(&|k| matches!(k, EventKind::Testimony { by } if by == p)))
        .collect();
    let holds = |i| w.holder.get(&i) == Some(&hugh);
    let (has_book, has_register, has_tally) = (
        holds(item::FERRY_BOOK),
        holds(item::GUILD_REGISTER),
        holds(item::MASON_TALLY),
    );
    let audited =
        w.toll.audited.contains(&Link::BeranDiverted) && w.toll.audited.contains(&Link::WorkNeverDone);
    let shown = |object| {
        knows(
            &|k| matches!(k, EventKind::Presented { item: i, to, .. } if *i == object && *to == person::PIERS),
        )
    };
    let shown_register = shown(item::GUILD_REGISTER);
    let shown_tally = shown(item::MASON_TALLY);

    let firsthand = witnesses.iter().filter(|p| FIRSTHAND.contains(p)).count();
    let coin = has_book || witnesses.contains(&person::FERRYMAN);
    let stone = has_tally || witnesses.contains(&person::MASON) || witnesses.contains(&person::SIR_HUGH);
    let proof = if w.warden == Some(person::ROLF) {
        // Rolf's court wants it beyond argument.
        (audited && firsthand >= 1) || (has_register && has_book && has_tally && firsthand >= 2)
    } else {
        (audited && (has_register || firsthand >= 1)) || (has_register && coin && stone && firsthand >= 1)
    };

    let guild = w.flags.contains(&Flag::HughGuild)
        || w.office_holder(Office::GuildMaster).is_some()
        || w.promises
            .values()
            .any(|p| p.term.pledge() == Pledge::GuildLiberties && p.status == Status::Kept);

    let mut price = 900;
    if shown_register {
        price -= 250;
    }
    if shown_tally {
        price -= 200;
    }
    price -= 100 * firsthand.min(2) as i64;
    if audited {
        price -= 100;
    }
    if w.flags.contains(&Flag::HoltLeased) {
        price += 100;
    }
    if w.promises
        .values()
        .any(|p| p.term.pledge() == Pledge::Tolls && p.status == Status::Broken)
    {
        price += 60;
    }
    Case {
        heard_claim,
        negotiated,
        witnesses,
        audited,
        has_book,
        has_register,
        has_tally,
        shown_register,
        shown_tally,
        proof,
        guild,
        price: Money::gold(price.max(150)),
    }
}

/// Hugh asks someone about the bridge. A willing witness's account is recorded.
pub(crate) fn hear(w: &mut World, actor: PersonId, with: PersonId, cause: EventId) {
    if !WITNESSES.contains(&with) || !will_testify(w, with) {
        return;
    }
    if !w.knows(actor, |k| matches!(k, EventKind::Testimony { by } if *by == with)) {
        w.record(
            EventKind::Testimony { by: with },
            &[with, actor],
            &[cause],
            &[with, actor],
        );
    }
}

/// Whether Piers would take these terms now.
fn accepts(c: &Case, w: &World, option: CharterOption) -> bool {
    match option {
        CharterOption::BuyOut => w.treasury >= c.price,
        CharterOption::SharedLease => {
            c.guild
                && (c.shown_register
                    || c.shown_tally
                    || !c.witnesses.is_empty()
                    || w.flags.contains(&Flag::OwnCarriers))
        }
        _ => false,
    }
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    let (option, settling) = match action {
        Action::Negotiate { option } => (*option, false),
        Action::SettleCharter { option } => (*option, true),
        _ => return Ok(()),
    };
    let fail = |text| Err(Refusal::Requires(text));
    if actor != w.player || actor != person::HUGH_VALE {
        return fail("Only the house can settle the charter.");
    }
    if w.charter.status != CharterStatus::Disputed {
        return fail("There is no charter dispute to settle.");
    }
    if w.player_spot != Spot::Tollhouse {
        return fail("This is settled at the tollhouse.");
    }
    let c = case(w);
    if !c.heard_claim {
        return fail("Hear the company's claim first.");
    }
    if !settling {
        if !matches!(option, CharterOption::BuyOut | CharterOption::SharedLease) {
            return fail("There is nothing to bargain over there.");
        }
        if w.locate(person::PIERS) != w.player_spot {
            return Err(Refusal::NotTogether);
        }
        return Ok(());
    }
    let inquired = c.negotiated || !c.witnesses.is_empty();
    match option {
        CharterOption::RenewToHolt => Ok(()),
        _ if !inquired => fail("Ask someone, or bargain, before you bind the house."),
        CharterOption::ReturnToCrown if !c.proof => fail(
            "The Crown will not move on this. It wants the company's entry, and proof that no stone was carried.",
        ),
        CharterOption::BuyOut if w.treasury < c.price => fail("The treasury cannot meet his price."),
        CharterOption::SharedLease if !accepts(&c, w, option) => {
            fail("The guild will not partner you, or Holt has no reason yet to share.")
        }
        CharterOption::SharedLease if !c.negotiated => fail("Put it to Holt first."),
        CharterOption::FreeBridge if w.treasury < FREE_PRICE => {
            fail("Keeping the piers free needs a hundred and fifty gold in hand.")
        }
        CharterOption::FreeBridge if !(c.has_register || c.audited) => {
            fail("Without Holt's entry in the guild's register, he will simply sue for the toll.")
        }
        CharterOption::FreeBridge
            if !w.flags.contains(&Flag::BridgeKeptUp) && w.mood_of(place::HERON_BRIDGE) < 0 =>
        {
            fail("Nobody at the bridge will trust a Vale to keep the piers.")
        }
        _ => Ok(()),
    }
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    match action {
        Action::Negotiate { option } => {
            let c = case(w);
            let accepted = accepts(&c, w, option);
            w.record(
                EventKind::TermsAnswered {
                    option,
                    accepted,
                    price: c.price,
                },
                &[actor, person::PIERS],
                &[],
                &[actor, person::PIERS],
            )
        }
        Action::SettleCharter { option } => {
            let c = case(w);
            let (status, tolls, skimmed) = match option {
                CharterOption::RenewToHolt => (CharterStatus::Holt, true, true),
                CharterOption::ReturnToCrown => (CharterStatus::Crown, true, false),
                CharterOption::BuyOut => {
                    w.post(Account::Treasury, Account::Holt, c.price, "charter buy-out", None);
                    (CharterStatus::Bought, true, false)
                }
                CharterOption::SharedLease => (CharterStatus::Shared, true, false),
                CharterOption::FreeBridge => {
                    w.post(
                        Account::Treasury,
                        Account::Repairs,
                        FREE_PRICE,
                        "piers fund",
                        None,
                    );
                    (CharterStatus::Free, false, false)
                }
            };
            w.charter.status = status;
            w.tolls_active = tolls;
            w.skimmed = skimmed;
            let id = w.record(
                EventKind::CharterSettled { by: actor, option },
                &[actor],
                &[],
                &[actor],
            );
            let ending = match option {
                CharterOption::RenewToHolt if w.warden == Some(person::ROLF) => Ending::LongOpposition,
                CharterOption::RenewToHolt => Ending::HoltCharter,
                CharterOption::ReturnToCrown => Ending::LedgerKept,
                CharterOption::BuyOut => Ending::BridgeBought,
                CharterOption::SharedLease => Ending::SharedBridge,
                CharterOption::FreeBridge => Ending::FreeBridge,
            };
            w.ending = Some(ending);
            w.record(EventKind::Ended { ending }, &[actor], &[id], &[actor]);
            id
        }
        _ => unreachable!("charter performs only negotiation and settlement"),
    }
}
