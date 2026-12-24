//! The toll mystery. Of every ten silver taken at Heron Bridge six reached the treasury. Three of the missing
//! four paid for flood repairs that Aldren authorised in private. The fourth went to a company of Beran's nephew
//! for carriage that was never done. Each of four objects shows one part of that, and comparing two shows how
//! they connect. Only linked pieces put before the auditor or the chamber prove anything.
//!
//! Suspicion is private, accusation is public, and proof is a third state. An accusation made before the player
//! can support it lands on someone who did nothing. Beran answers for himself.
use super::economy::Account;
use super::promises::Pledge;
use super::{Spot, Trade, World};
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
    /// The ferryman's duplicate book: where each ten silver went, under Beran's signature.
    Gap,
    /// The mason's tally: three sums bought real stone; no fourth load was ever cut or carried.
    RepairsDone,
    /// Aldren's sealed order: three parts in ten, privately, for the piers.
    OrderSealed,
    /// The guild register: who Holt & Sons are, and that they had no cart to carry with.
    CompanyPaid,
}

/// A connection only comparison can establish.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Link {
    /// Book and register: the fourth silver goes to Beran's own nephew.
    BeranDiverted,
    /// Order and tally: Aldren authorised the three, and they were spent on the bridge.
    AldrenAuthorised,
    /// Tally and register: the carriage the company was paid for was never done.
    WorkNeverDone,
    /// Book and tally: the three sealed purses are the three payments the mason had.
    RepairsPaid,
    /// Order and book: the order covers three parts, and four were taken.
    FourthUnordered,
}

impl Link {
    pub const ALL: [Link; 5] = [
        Link::BeranDiverted,
        Link::AldrenAuthorised,
        Link::WorkNeverDone,
        Link::RepairsPaid,
        Link::FourthUnordered,
    ];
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
    /// Beran denies it.
    Deny,
    /// Beran pays sixty gold back to the treasury.
    Repay,
    /// Beran says Aldren ordered it, and the private order becomes common talk.
    BlameAldren,
    /// Confronted alone, Beran offers to settle it quietly.
    AskSilence,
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

/// What the player reads on the object. The account can be reasoned out from these four texts alone.
pub fn evidence_text(object: ItemId) -> Option<&'static str> {
    Some(match object {
        item::FERRY_BOOK => {
            "A ferryman's second book, swollen with damp. Page after page, one week to a page: Taken at the bridge, ten. To the Vale treasury, six. To a purse marked with a small heron, three. To H. & S., for carriage of stone, one. At the foot of every page, B. Holt. It shows where the money went. It does not show who ordered it, or what it bought."
        }
        item::MASON_TALLY => {
            "Notched sticks and a chalked slate from the timber yard. Flood year: three piers, stone cut, carted on the yard's own wagons and set. Paid in three sums by a man who showed a little heron seal and asked for no talk. Beneath, in the mason's square letters: no other carrier. No fourth load."
        }
        item::SEALED_ORDER => {
            "Your father's hand, under his privy seal of a small heron. “Let three parts in ten of the bridge money be held back and spent on the piers until the flood is paid for. The council is not to be troubled with it. Holt will keep the count.” Three parts. He writes nothing of a fourth."
        }
        item::GUILD_REGISTER => {
            "The guild's register of firms. “Holt & Sons, carriers. Master: Piers Holt, nephew to the Lord Treasurer. Entered in the spring of the flood.” In the margin, a clerk's note: cart licence never taken up. The firm owns no wagon it may lawfully drive."
        }
        _ => return None,
    })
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
        Link::WorkNeverDone => (item::MASON_TALLY, item::GUILD_REGISTER),
        Link::RepairsPaid => (item::FERRY_BOOK, item::MASON_TALLY),
        Link::FourthUnordered => (item::SEALED_ORDER, item::FERRY_BOOK),
    }
}

pub fn link_for(a: ItemId, b: ItemId) -> Option<Link> {
    Link::ALL.into_iter().find(|l| {
        let (x, y) = link_items(*l);
        (x == a && y == b) || (x == b && y == a)
    })
}

/// What setting the two side by side shows, in the player's words.
pub fn link_text(link: Link) -> &'static str {
    match link {
        Link::BeranDiverted => "the ‘H. & S.’ who had one in ten are Beran's own nephew",
        Link::AldrenAuthorised => "Father ordered three parts held back, and they went into the piers",
        Link::WorkNeverDone => {
            "the yard carted all its own stone, and Holt had no wagon: that carriage never happened"
        }
        Link::RepairsPaid => "the three heron purses are the three sums the mason was paid",
        Link::FourthUnordered => "the order covers three parts in ten, but four were taken",
    }
}

/// What this person knows of a claim.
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

/// Whether the house can support an accusation with what it has worked out, before any audit.
pub fn supportable(w: &World, subject: Subject) -> bool {
    let has = |l| w.toll.compared.contains(&l);
    match subject {
        Subject::Beran => has(Link::BeranDiverted) && has(Link::WorkNeverDone),
        Subject::Aldren => has(Link::AldrenAuthorised),
    }
}

fn read_letter(w: &World, actor: PersonId) -> bool {
    w.knows(actor, |k| matches!(k, EventKind::LetterRead { .. }))
}

fn talked(w: &World, actor: PersonId, with: PersonId) -> bool {
    use super::dialogue::Topic;
    w.knows(
        actor,
        |k| matches!(k, EventKind::Talked { with: x, topic: Topic::Ledger | Topic::Charter } if *x == with),
    )
}

/// Fee and the condition on which each piece of evidence changes hands.
fn obtain_terms(w: &World, actor: PersonId, object: ItemId) -> Result<Money, Refusal> {
    // Hugh never had a letter. What opens a hand to him is how the house used its keeper.
    if actor == person::HUGH_VALE {
        let holder = w.holder[&object];
        if holder != person::ELINOR && !super::charter::will_testify(w, holder) {
            return Err(Refusal::Requires("They will not trust the house with it."));
        }
        if object == item::FERRY_BOOK || object == item::SEALED_ORDER {
            return Ok(Money(0));
        }
    }
    match object {
        item::FERRY_BOOK => {
            if read_letter(w, actor) {
                Ok(Money(0))
            } else {
                Err(Refusal::Requires(
                    "The ferryman will not own to a second book to someone who has not read the letter.",
                ))
            }
        }
        item::MASON_TALLY => {
            if talked(w, actor, person::MASON) {
                Ok(Money::gold(1))
            } else {
                Err(Refusal::Requires(
                    "The mason wants to know why you are asking first.",
                ))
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
            if talked(w, actor, person::CLERK) {
                Ok(Money::gold(2))
            } else {
                Err(Refusal::Requires(
                    "Master Wenlow will not open the register to someone who has not said why.",
                ))
            }
        }
        _ => Err(Refusal::Requires("This cannot be obtained.")),
    }
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    match action {
        Action::Obtain { item } => {
            let holder = *w.holder.get(item).ok_or(Refusal::Requires("It is lost."))?;
            if holder == actor {
                return Err(Refusal::Requires("You already have it."));
            }
            if !w.people[&holder].alive {
                return Err(Refusal::Dead);
            }
            if w.locate(holder) != w.player_spot {
                return Err(Refusal::NotTogether);
            }
            let fee = obtain_terms(w, actor, *item)?;
            if w.treasury < fee {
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
            } else if !w.people.get(to).is_some_and(|p| p.alive) {
                Err(Refusal::Dead)
            } else if *to == actor || w.locate(*to) != w.player_spot {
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
            match known_claim(w, actor, *subject) {
                Claim::None => Err(Refusal::Requires(
                    "You have a loss, not yet a thief. Lay one account beside another and see where the silver parted.",
                )),
                Claim::Accused | Claim::Proven => Err(Refusal::Requires("That charge is already made.")),
                Claim::Suspected => Ok(()),
            }
        }
        Action::Respond { response } => {
            if actor != person::BERAN {
                return Err(Refusal::Requires("Only Beran can answer this."));
            }
            let confronted = w.knows(
                actor,
                |k| matches!(k, EventKind::Presented { to, .. } if *to == person::BERAN),
            );
            if known_claim(w, actor, Subject::Beran) < Claim::Accused && !confronted {
                return Err(Refusal::Requires("Nobody has brought a charge against him."));
            }
            if w.toll.response.is_some_and(|r| r != Response::AskSilence) {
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

/// Beran's own choice of answer to a public charge, from his situation: whether the charge can be made good,
/// whether he has a bargain to protect, and whether he can throw it on the dead.
fn beran_chooses(w: &World) -> Response {
    let heir_of_bargain = super::promises::open_term(w, Pledge::Tolls).is_some();
    let can_be_made_good = supportable(w, Subject::Beran);
    if !can_be_made_good {
        Response::Deny
    } else if w.toll.compared.contains(&Link::FourthUnordered) {
        // They already have the order; blaming the dead buys nothing.
        Response::Repay
    } else if heir_of_bargain {
        Response::Deny
    } else {
        Response::BlameAldren
    }
}

fn answer_for_beran(w: &mut World, response: Response) {
    let action = Action::Respond { response };
    if w.check(person::BERAN, &action).is_ok() {
        perform(w, person::BERAN, action);
    }
}

/// Someone who did nothing wrong pays for a charge that could not be supported.
fn harm_innocent(w: &mut World, subject: Subject, cause: EventId) {
    let victim = match subject {
        // Beran says his collectors must have pocketed it, and turns one out.
        Subject::Beran => w
            .people
            .iter()
            .find(|(_, p)| p.alive && p.trade == Trade::Tollkeeper)
            .map(|(id, _)| *id),
        Subject::Aldren => Some(person::MAUD),
    };
    let Some(who) = victim else { return };
    if subject == Subject::Beran
        && let Some(p) = w.people.get_mut(&who)
    {
        p.trade = Trade::Labourer;
        p.opinion = -80;
    }
    w.record_in(
        crate::ids::place::HERON_BRIDGE,
        EventKind::InnocentHarmed { who },
        &[],
        &[cause],
        &[who],
    );
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    match action {
        Action::Obtain { item } => {
            let from = w.holder[&item];
            let fee = obtain_terms(w, actor, item).expect("checked before performing");
            w.post(Account::Treasury, Account::Outside, fee, "fee", None);
            w.holder.insert(item, actor);
            let id = w.record(
                EventKind::Obtained {
                    item,
                    from,
                    by: actor,
                    fee,
                },
                &[actor, from],
                &[],
                &[actor, from],
            );
            if fee != Money(0) {
                w.note_entry(Some(id), None);
            }
            id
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
            if known_claim(w, actor, subject) == Claim::None {
                if w.toll.claim(subject) == Claim::None {
                    w.toll.claims.insert(subject, Claim::Suspected);
                }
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
            if to == person::BERAN
                && w.toll.response.is_none()
                && known_claim(w, person::BERAN, Subject::Beran) < Claim::Accused
                && matches!(item, item::FERRY_BOOK | item::GUILD_REGISTER)
            {
                answer_for_beran(w, Response::AskSilence);
            }
            id
        }
        Action::Conceal { item } => {
            w.toll.concealed.insert(item);
            let id = w.record(EventKind::Concealed { item, by: actor }, &[actor], &[], &[actor]);
            // Ysabel knows what there was to find and soon notices what is missing; the auditor notices only
            // what she has already been shown.
            let at = w.now.plus_days(1);
            w.schedule_at(
                at,
                super::schedule::Happening::News {
                    event: id,
                    to: person::YSABEL,
                },
            );
            if w.toll.presented.contains(&item) {
                w.schedule_at(
                    at,
                    super::schedule::Happening::News {
                        event: id,
                        to: person::AGNES,
                    },
                );
            }
            id
        }
        Action::Accuse { subject } => {
            let sound = supportable(w, subject);
            if w.toll.claim(subject) < Claim::Accused {
                w.toll.claims.insert(subject, Claim::Accused);
            }
            super::promises::break_silence(w, subject);
            let id = w.record(EventKind::Accused { by: actor, subject }, &[actor], &[], &[actor]);
            if !sound {
                harm_innocent(w, subject, id);
            }
            super::residents::react_town(w, super::residents::Trigger::Scandal, id);
            if subject == Subject::Beran && w.people[&person::BERAN].alive {
                // Word reaches him at once: he was named.
                w.learn(person::BERAN, id);
                let response = beran_chooses(w);
                answer_for_beran(w, response);
            }
            id
        }
        Action::Respond { response } => {
            match response {
                Response::Deny | Response::AskSilence => {}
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
                    if w.toll.claim(Subject::Aldren) < Claim::Accused {
                        w.toll.claims.insert(Subject::Aldren, Claim::Accused);
                    }
                }
            }
            w.toll.response = Some(response);
            let id = w.record(
                EventKind::Responded { by: actor, response },
                &[actor],
                &[],
                &[actor, w.player],
            );
            if response == Response::BlameAldren {
                w.record(
                    EventKind::Accused {
                        by: actor,
                        subject: Subject::Aldren,
                    },
                    &[actor],
                    &[id],
                    &[actor, w.player],
                );
            }
            id
        }
        _ => unreachable!("toll performs only evidence and accusation actions"),
    }
}

/// A piece put in front of the auditor, or laid on the council table. A link the house has already worked out is
/// proven once both of its pieces have been shown.
pub(crate) fn present_to_audit(w: &mut World, actor: PersonId, item: ItemId, cause: EventId) {
    w.toll.presented.insert(item);
    super::promises::fulfil(w, Pledge::Audit, Some(cause));
    let ready: Vec<Link> = w
        .toll
        .compared
        .iter()
        .copied()
        .filter(|link| {
            let (x, y) = link_items(*link);
            w.toll.presented.contains(&x) && w.toll.presented.contains(&y)
        })
        .collect();
    w.toll.audited.extend(ready);
    for subject in [Subject::Beran, Subject::Aldren] {
        let proven = match subject {
            Subject::Beran => {
                w.toll.audited.contains(&Link::BeranDiverted) && w.toll.audited.contains(&Link::WorkNeverDone)
            }
            Subject::Aldren => w.toll.audited.contains(&Link::AldrenAuthorised),
        };
        if proven && w.toll.claim(subject) != Claim::Proven {
            w.toll.claims.insert(subject, Claim::Proven);
            super::promises::break_silence(w, subject);
            let mut room = vec![actor, person::AGNES];
            room.extend(w.history[cause.0 as usize].known_by.iter().copied());
            w.record(
                EventKind::ClaimChanged {
                    subject,
                    claim: Claim::Proven,
                },
                &[actor],
                &[cause],
                &room,
            );
        }
    }
}

impl World {
    /// What the keeper of a piece would ask for it now, or `None` while they would not part with it.
    pub fn obtain_fee(&self, actor: PersonId, object: ItemId) -> Option<Money> {
        self.holder.get(&object)?;
        obtain_terms(self, actor, object).ok()
    }

    /// Where the holder of a piece is now. `None` once it is lost.
    pub fn evidence_spot(&self, object: ItemId) -> Option<Spot> {
        self.holder.get(&object).map(|h| self.locate(*h))
    }
}
