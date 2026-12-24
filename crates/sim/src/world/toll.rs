//! The toll mystery. Four pieces of evidence each show one part of the account. Inspecting a piece gives its
//! fact. Comparing two pieces may establish a link. Only presenting linked pieces to the auditor proves a claim.
//! Suspicion is private, accusation is public, and proof is a separate state again.
//! Beran may answer any accusation against him.
use super::economy::Account;
use super::{Spot, World};
use crate::action::{Action, Refusal};
use crate::ids::{item, person};
use crate::{EventId, EventKind, ItemId, Money, PersonId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The two people whose conduct the evidence can touch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Subject {
    Beran,
    Aldren,
}

/// What one piece of evidence shows when it is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Fact {
    /// The ferryman's duplicate book: for every ten silver collected, six reached the treasury.
    Gap,
    /// The mason's tally: the three flood repairs were paid for and the stone was delivered.
    RepairsDone,
    /// Aldren's sealed order: he authorised three payments from the toll fund in private.
    OrderSealed,
    /// The guild register: the fourth payment went to Holt & Sons for carriage that never arrived.
    CompanyPaid,
}

/// A connection only comparison can establish.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Link {
    /// The book's gap is the fourth payment to the Holt company: Beran's relative took the money.
    BeranDiverted,
    /// The order's payments are the repairs the tally records: Aldren hid the three payments.
    AldrenAuthorised,
}

/// How far a claim against someone has got. These are distinct states, and they only move forward.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Claim {
    None,
    Suspected,
    Accused,
    Proven,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Response {
    /// Beran denies it. The accusation stands.
    Deny,
    /// Beran pays sixty gold back to the treasury. The claim stands, but the house is paid.
    Repay,
    /// Beran says Aldren ordered it, and the sealed order becomes public.
    BlameAldren,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TollCase {
    pub inspected: BTreeSet<ItemId>,
    pub concealed: BTreeSet<ItemId>,
    pub compared: BTreeSet<Link>,
    /// Pieces put in front of the auditor or the chamber.
    pub presented: BTreeSet<ItemId>,
    pub audited: BTreeSet<Link>,
    pub claims: BTreeMap<Subject, Claim>,
    pub response: Option<Response>,
    pub repaid: Money,
    pub order_public: bool,
}

impl TollCase {
    pub fn claim(&self, subject: Subject) -> Claim {
        self.claims.get(&subject).copied().unwrap_or(Claim::None)
    }
}

pub fn fact_of(item: ItemId) -> Option<Fact> {
    match item {
        item::FERRY_BOOK => Some(Fact::Gap),
        item::MASON_TALLY => Some(Fact::RepairsDone),
        item::SEALED_ORDER => Some(Fact::OrderSealed),
        item::GUILD_REGISTER => Some(Fact::CompanyPaid),
        _ => None,
    }
}

pub fn subject_of_fact(fact: Fact) -> Subject {
    match fact {
        Fact::Gap | Fact::CompanyPaid => Subject::Beran,
        Fact::RepairsDone | Fact::OrderSealed => Subject::Aldren,
    }
}

pub fn link_items(link: Link) -> (ItemId, ItemId) {
    match link {
        Link::BeranDiverted => (item::FERRY_BOOK, item::GUILD_REGISTER),
        Link::AldrenAuthorised => (item::SEALED_ORDER, item::MASON_TALLY),
    }
}

pub fn link_for(a: ItemId, b: ItemId) -> Option<Link> {
    [Link::BeranDiverted, Link::AldrenAuthorised]
        .into_iter()
        .find(|l| {
            let (x, y) = link_items(*l);
            (x == a && y == b) || (x == b && y == a)
        })
}

pub fn subject_of(link: Link) -> Subject {
    match link {
        Link::BeranDiverted => Subject::Beran,
        Link::AldrenAuthorised => Subject::Aldren,
    }
}

/// How far a claim has got, as far as this person knows.
pub fn known_claim(w: &World, who: PersonId, subject: Subject) -> Claim {
    w.known_to(who)
        .filter_map(|e| match &e.kind {
            EventKind::Suspected { subject: s } if *s == subject => Some(Claim::Suspected),
            EventKind::Accused { subject: s, .. } if *s == subject => Some(Claim::Accused),
            EventKind::ClaimChanged { subject: s, claim } if *s == subject => Some(*claim),
            _ => None,
        })
        .max()
        .unwrap_or(Claim::None)
}

fn read_letter(w: &World, actor: PersonId) -> bool {
    w.knows(
        actor,
        |k| matches!(k, EventKind::LetterRead { by, .. } if *by == actor),
    )
}

fn talked(w: &World, actor: PersonId, with: PersonId, topic: super::dialogue::Topic) -> bool {
    w.knows(
        actor,
        |k| matches!(k, EventKind::Talked { with: x, topic: t } if *x == with && *t == topic),
    )
}

/// Fee and the condition on which each piece of evidence changes hands.
fn obtain_terms(w: &World, actor: PersonId, object: ItemId) -> Result<Money, Refusal> {
    use super::dialogue::Topic;
    match object {
        item::FERRY_BOOK => {
            if read_letter(w, actor) {
                Ok(Money(0))
            } else {
                Err(Refusal::Requires(
                    "The ferryman will not part with it until you have read the letter.",
                ))
            }
        }
        item::MASON_TALLY => {
            if !talked(w, actor, person::MASON, Topic::Ledger) {
                Err(Refusal::Requires(
                    "The mason wants to talk about the ledger first.",
                ))
            } else {
                Ok(Money::gold(1))
            }
        }
        item::SEALED_ORDER => {
            if w.flags.contains(&super::dialogue::Flag::FamilyAgreed) {
                Ok(Money(0))
            } else {
                Err(Refusal::Requires(
                    "Elinor keeps the archive keys. She must agree first.",
                ))
            }
        }
        item::GUILD_REGISTER => {
            if !talked(w, actor, person::CLERK, Topic::Ledger) {
                Err(Refusal::Requires(
                    "Master Wenlow will not open the register to a stranger.",
                ))
            } else {
                Ok(Money::gold(2))
            }
        }
        _ => Err(Refusal::Requires("This cannot be obtained.")),
    }
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    match action {
        Action::Obtain { item } => {
            let holder = *w.holder.get(item).ok_or(Refusal::Requires("Nobody holds it."))?;
            if holder == actor {
                return Err(Refusal::Requires("You already have it."));
            }
            if w.locate(holder) != w.player_spot {
                return Err(Refusal::NotTogether);
            }
            let fee = obtain_terms(w, actor, *item)?;
            if w.ledger.balance(Account::Treasury) < fee {
                return Err(Refusal::Requires("The treasury cannot pay the fee."));
            }
            Ok(())
        }
        Action::Inspect { item } => {
            if w.holder.get(item) != Some(&actor) {
                Err(Refusal::NotHeld)
            } else if fact_of(*item).is_none() {
                Err(Refusal::Requires("There is nothing to read in it."))
            } else if w.toll.concealed.contains(item) {
                Err(Refusal::Requires("You have put it away."))
            } else {
                Ok(())
            }
        }
        Action::Compare { a, b } => {
            if a == b {
                Err(Refusal::Requires("Compare two different pieces."))
            } else if [a, b].iter().any(|x| w.holder.get(x) != Some(&actor)) {
                Err(Refusal::NotHeld)
            } else if [a, b].iter().any(|x| !w.toll.inspected.contains(x)) {
                Err(Refusal::Requires("Read both pieces before comparing them."))
            } else {
                Ok(())
            }
        }
        Action::Present { item, to } => {
            if w.holder.get(item) != Some(&actor) {
                Err(Refusal::NotHeld)
            } else if fact_of(*item).is_none() {
                Err(Refusal::Requires("That is not evidence."))
            } else if w.toll.concealed.contains(item) {
                Err(Refusal::Requires("You have put it away."))
            } else if w.locate(*to) != w.player_spot {
                Err(Refusal::NotTogether)
            } else {
                Ok(())
            }
        }
        Action::Conceal { item } => {
            if w.holder.get(item) != Some(&actor) {
                Err(Refusal::NotHeld)
            } else if fact_of(*item).is_none() || w.toll.concealed.contains(item) {
                Err(Refusal::Requires("There is nothing to put away."))
            } else {
                Ok(())
            }
        }
        Action::Accuse { subject } => {
            if actor != w.player {
                return Err(Refusal::Requires("Only the head of the house accuses."));
            }
            match w.toll.claim(*subject) {
                Claim::None => Err(Refusal::Requires("You have nothing to accuse him of yet.")),
                Claim::Accused | Claim::Proven => Err(Refusal::Requires("He is already accused.")),
                Claim::Suspected => Ok(()),
            }
        }
        Action::Respond { response } => {
            if actor != person::BERAN {
                return Err(Refusal::Requires("Only Beran can answer this."));
            }
            if w.toll.claim(Subject::Beran) == Claim::None {
                return Err(Refusal::Requires("Nobody has brought a charge against him."));
            }
            if w.toll.response.is_some() {
                return Err(Refusal::Requires("He has already answered."));
            }
            if *response == Response::Repay
                && w.ledger.balance(Account::Purse(person::BERAN)) < Money::gold(60)
            {
                return Err(Refusal::Requires("Beran's purse cannot cover sixty gold."));
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    match action {
        Action::Obtain { item } => {
            let from = w.holder[&item];
            let fee = obtain_terms(w, actor, item).expect("checked before performing");
            w.post(Account::Treasury, Account::Outside, fee, "fee", None);
            w.holder.insert(item, actor);
            w.record(
                EventKind::Obtained {
                    item,
                    from,
                    by: actor,
                    fee,
                },
                &[actor, from],
                &[],
                &[actor, from],
            )
        }
        Action::Inspect { item } => {
            let fact = fact_of(item).expect("checked before performing");
            w.toll.inspected.insert(item);
            let id = w.record(
                EventKind::Inspected {
                    item,
                    by: actor,
                    fact,
                },
                &[actor],
                &[],
                &[actor],
            );
            let subject = subject_of_fact(fact);
            if w.toll.claim(subject) == Claim::None {
                w.toll.claims.insert(subject, Claim::Suspected);
                w.record(EventKind::Suspected { subject }, &[actor], &[id], &[actor]);
            }
            id
        }
        Action::Compare { a, b } => {
            let link = link_for(a, b);
            if let Some(link) = link {
                w.toll.compared.insert(link);
            }
            w.record(
                EventKind::Compared {
                    a,
                    b,
                    by: actor,
                    link,
                },
                &[actor],
                &[],
                &[actor],
            )
        }
        Action::Present { item, to } => {
            let id = w.record(
                EventKind::Presented { item, by: actor, to },
                &[actor, to],
                &[],
                &[actor, to],
            );
            if to == person::AGNES {
                present_to_audit(w, actor, item, id);
            }
            id
        }
        Action::Conceal { item } => {
            w.toll.concealed.insert(item);
            w.record(EventKind::Concealed { item, by: actor }, &[actor], &[], &[actor])
        }
        Action::Accuse { subject } => {
            w.toll.claims.insert(subject, Claim::Accused);
            match subject {
                Subject::Beran => {
                    if let Some(p) = w.people.get_mut(&person::BERAN) {
                        p.opinion -= 30;
                    }
                }
                Subject::Aldren => {
                    // Aldren is dead and cannot answer, so his widow and daughter pay for the charge.
                    for family in [person::MAUD, person::YSABEL] {
                        if let Some(p) = w.people.get_mut(&family) {
                            p.opinion -= 20;
                        }
                    }
                }
            }
            w.record(EventKind::Accused { by: actor, subject }, &[actor], &[], &[actor])
        }
        Action::Respond { response } => {
            match response {
                Response::Deny => {}
                Response::Repay => {
                    w.post(
                        Account::Purse(person::BERAN),
                        Account::Treasury,
                        Money::gold(60),
                        "repayment",
                        None,
                    );
                    w.toll.repaid += Money::gold(60);
                }
                Response::BlameAldren => {
                    w.toll.order_public = true;
                    if w.toll.claim(Subject::Aldren) == Claim::None {
                        w.toll.claims.insert(Subject::Aldren, Claim::Suspected);
                    }
                }
            }
            w.toll.response = Some(response);
            w.record(
                EventKind::Responded { by: actor, response },
                &[actor],
                &[],
                &[actor],
            )
        }
        _ => unreachable!("toll performs only evidence and accusation actions"),
    }
}

/// A piece put in front of the auditor, or read out in the chamber. A link already compared is proven once both
/// of its pieces have been shown.
pub(crate) fn present_to_audit(w: &mut World, actor: PersonId, item: ItemId, cause: EventId) {
    w.toll.presented.insert(item);
    super::promises::fulfil(w, super::promises::Pledge::Audit, Some(cause));
    let ready: Vec<Link> = w
        .toll
        .compared
        .iter()
        .copied()
        .filter(|link| {
            let (x, y) = link_items(*link);
            w.toll.presented.contains(&x) && w.toll.presented.contains(&y) && !w.toll.audited.contains(link)
        })
        .collect();
    for link in ready {
        w.toll.audited.insert(link);
        let subject = subject_of(link);
        if w.toll.claim(subject) != Claim::Proven {
            w.toll.claims.insert(subject, Claim::Proven);
            w.record(
                EventKind::ClaimChanged {
                    subject,
                    claim: Claim::Proven,
                },
                &[actor],
                &[cause],
                &[actor, person::AGNES],
            );
        }
    }
}

impl World {
    /// Places where the four pieces lie, as the public knows them. Used by the interface to point people there.
    pub fn evidence_spot(&self, object: ItemId) -> Option<Spot> {
        self.holder.get(&object).map(|h| self.locate(*h))
    }
}
