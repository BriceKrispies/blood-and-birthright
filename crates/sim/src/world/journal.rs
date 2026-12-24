//! The Journal and the endings. Both are built from events only, and only from what the reader knows.
use super::World;
use super::dialogue::YSABEL_LETTER_TEXT;
use super::electors::Candidate;
use super::promises::Status;
use super::succession::{CharterOption, Ending, Inheritance, Milestone};
use super::toll::{Claim, Fact, Link, Subject};
use crate::ids::item;
use crate::{Event, EventId, EventKind, ItemId, PersonId, Time};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalEntry {
    pub at: Time,
    pub text: String,
    pub event: EventId,
}

fn item_name(object: ItemId) -> &'static str {
    match object {
        item::YSABEL_LETTER => "Ysabel's letter",
        item::FERRY_BOOK => "the ferryman's duplicate book",
        item::MASON_TALLY => "the mason's tally",
        item::SEALED_ORDER => "Aldren's sealed order",
        item::GUILD_REGISTER => "the guild register",
        _ => "an object",
    }
}

fn fact_text(fact: Fact) -> &'static str {
    match fact {
        Fact::Gap => "for every ten silver collected, six reached the treasury",
        Fact::RepairsDone => "three flood repairs were paid for and the stone delivered",
        Fact::OrderSealed => "Aldren authorised three payments from the toll fund in private",
        Fact::CompanyPaid => "a fourth payment went to Holt & Sons for carriage never delivered",
    }
}

fn claim_text(claim: Claim) -> &'static str {
    match claim {
        Claim::None => "unknown",
        Claim::Suspected => "suspected",
        Claim::Accused => "accused",
        Claim::Proven => "proven",
    }
}

fn link_text(link: Link) -> &'static str {
    match link {
        Link::BeranDiverted => "the gap in the book is the fourth payment to Holt & Sons",
        Link::AldrenAuthorised => "the three orders are the three repairs in the tally",
    }
}

fn candidate_text(c: Candidate) -> &'static str {
    match c {
        Candidate::Edric => "Edric",
        Candidate::Rolf => "Rolf",
    }
}

fn ending_title(ending: Ending) -> &'static str {
    match ending {
        Ending::LedgerKept => "The Ledger Kept",
        Ending::BridgeBought => "The Bridge Bought",
        Ending::HoltCharter => "The Holt Charter",
        Ending::LongOpposition => "The Long Opposition",
    }
}

impl World {
    fn name(&self, who: PersonId) -> &str {
        &self.people[&who].name
    }

    /// One line for the Journal, with the people and places named.
    pub fn describe(&self, e: &Event) -> String {
        use EventKind::*;
        match &e.kind {
            Funeral { of } => format!("The funeral of {}.", self.name(*of)),
            DemandMade { by } => format!("{} named his price for the vote.", self.name(*by)),
            VoteCalled { at } => format!("The council was called to sit on {}.", at.date()),
            LetterOffered { .. } => "Ysabel offered her sealed letter.".into(),
            LetterDeclined { by, .. } => format!("{} declined the letter.", self.name(*by)),
            ItemGiven { .. } => "Ysabel's letter passed into Edric's hand.".into(),
            LetterRead { .. } => format!("Edric read Ysabel's letter:\n\n{YSABEL_LETTER_TEXT}"),
            Travelled { to } => format!("Edric went to {}.", to.name()),
            Waited { until } => format!("Time passed until {}.", until.date()),
            Talked { with, .. } => format!("Edric spoke with {}.", self.name(*with)),
            Persuaded { who, .. } => format!(
                "{} agreed to open the family's stores and archive.",
                self.name(*who)
            ),
            Obtained { item, from, fee, .. } => format!(
                "Edric took {} from {}{}.",
                item_name(*item),
                self.name(*from),
                if fee.0 > 0 { " for a fee" } else { "" }
            ),
            Inspected { item, fact, .. } => format!("Read {}: {}.", item_name(*item), fact_text(*fact)),
            Compared { a, b, link, .. } => match link {
                Some(link) => format!(
                    "Set {} beside {}: {}.",
                    item_name(*a),
                    item_name(*b),
                    link_text(*link)
                ),
                None => format!(
                    "Set {} beside {}: they do not connect.",
                    item_name(*a),
                    item_name(*b)
                ),
            },
            Presented { item, to, .. } => format!("Showed {} to {}.", item_name(*item), self.name(*to)),
            Concealed { item, .. } => format!("Edric put {} away.", item_name(*item)),
            Accused { subject, .. } => format!("Edric accused {} in public.", subject_name(*subject)),
            ClaimChanged { subject, claim } => {
                format!(
                    "The charge against {} is {}.",
                    subject_name(*subject),
                    claim_text(*claim)
                )
            }
            Suspected { subject } => format!("Edric suspects {}.", subject_name(*subject)),
            Responded { by, response } => format!(
                "{} answered the charge: {}.",
                self.name(*by),
                match response {
                    super::toll::Response::Deny => "a denial",
                    super::toll::Response::Repay => "sixty gold repaid",
                    super::toll::Response::BlameAldren => "the order was Aldren's",
                }
            ),
            Addressed { with, .. } => match with {
                Some(object) => format!("Edric addressed the chamber and showed {}.", item_name(*object)),
                None => "Edric addressed the chamber.".into(),
            },
            Promised {
                maker, to, term, due, ..
            } => format!(
                "{} promised {} {} by {}.",
                self.name(*maker),
                self.name(*to),
                term_text(term),
                due.date()
            ),
            PromiseDue { .. } => "A promise fell due.".into(),
            PromiseKept { .. } => "A promise was kept.".into(),
            PromiseBroken { .. } => "A promise was broken.".into(),
            PromiseRevisited { by, .. } => {
                format!("{} asked for the promise to be answered again.", self.name(*by))
            }
            Endowed {
                what, gold, measures, ..
            } => format!(
                "Endowed {:?}: {} gold{}.",
                what,
                gold.whole_gold(),
                if *measures > 0 {
                    format!(", {measures} measures")
                } else {
                    String::new()
                }
            ),
            TollsEnacted { honest, .. } => format!(
                "The tolls were reopened{}.",
                if *honest { " without the skim" } else { "" }
            ),
            ShipmentDelayed { .. } => "A grain cart was held at the toll.".into(),
            MillerComplained { .. } => "The Crownmarket miller complained of late grain.".into(),
            Famine { measures } => format!("Famine at Goldacre: {measures} measures short."),
            Appointed { by, to, office } => {
                format!("{} made {} {:?}.", self.name(*by), self.name(*to), office)
            }
            ProxyGiven { by, to } => format!("{} named {} as proxy.", self.name(*by), self.name(*to)),
            VoteCast {
                by,
                candidate,
                proxy_of,
                reasons,
            } => {
                let by_proxy = proxy_of
                    .map(|o| format!(" for {}", self.name(o)))
                    .unwrap_or_default();
                let why: Vec<&str> = reasons.iter().map(|r| r.text.as_str()).collect();
                format!(
                    "{} voted for {}{}: {}",
                    self.name(*by),
                    candidate_text(*candidate),
                    by_proxy,
                    why.join(" ")
                )
            }
            Absent { who } => format!("{} was absent, and named no proxy.", self.name(*who)),
            CouncilResult {
                elected, edric, rolf, ..
            } => match elected {
                Some(c) => format!(
                    "The council voted {edric} for Edric and {rolf} for Rolf. {} is elected Warden.",
                    candidate_text(*c)
                ),
                None => format!(
                    "The council voted {edric} for Edric and {rolf} for Rolf. No majority; adjourned."
                ),
            },
            MindChanged { who, to } => format!("{} now stands for {}.", self.name(*who), candidate_text(*to)),
            Milestone { which } => milestone_text(*which).into(),
            Census { year, deaths } => format!("The census of {year}: {deaths} died in the town."),
            Married { a, b, dowry } => format!(
                "{} married {}, with a dowry of {} gold.",
                self.name(*a),
                self.name(*b),
                dowry.whole_gold()
            ),
            DecisionOpened { id } => format!("A decision waits: {}.", self.decision_title(id.0)),
            DecisionMade { id, .. } => format!("Decided: {}.", self.decision_title(id.0)),
            DecisionLapsed { id } => format!("Left unanswered: {}.", self.decision_title(id.0)),
            Death { of } => format!("{} died.", self.name(*of)),
            OfficeLapsed { was } => format!("The wardenship lapsed with the death of {}.", self.name(*was)),
            Inherited { to, what, .. } => {
                format!("{} inherited {}.", self.name(*to), inheritance_text(*what))
            }
            CharterSettled { option, .. } => format!("The bridge charter: {}.", charter_text(*option)),
            Ended { ending } => ending_title(*ending).into(),
        }
    }

    fn decision_title(&self, id: u16) -> String {
        self.decisions
            .get(&super::succession::DecisionId(id))
            .map(|d| d.title.clone())
            .unwrap_or_default()
    }

    /// The Journal of one person: every event they know of, oldest first, with what they learned.
    pub fn journal(&self, who: PersonId) -> Vec<JournalEntry> {
        self.known_to(who)
            .map(|e| JournalEntry {
                at: e.at,
                text: self.describe(e),
                event: e.id,
            })
            .collect()
    }

    /// The ending, as paragraphs drawn from this run. Empty until the campaign has ended.
    pub fn ending_text(&self) -> Vec<String> {
        let Some(ending) = self.ending else {
            return Vec::new();
        };
        let mut lines = vec![ending_title(ending).to_string()];
        let result = self.history.iter().find_map(|e| match e.kind {
            EventKind::CouncilResult {
                edric, rolf, elected, ..
            } => Some((e.at, edric, rolf, elected)),
            _ => None,
        });
        if let Some((at, edric, rolf, elected)) = result {
            lines.push(format!(
                "On {} the council voted {edric} for Edric and {rolf} for Rolf, and {} took the wardenship.",
                at.date(),
                elected.map(candidate_text).unwrap_or("no one")
            ));
        }
        let changed: Vec<String> = self
            .history
            .iter()
            .filter(|e| matches!(e.kind, EventKind::MindChanged { .. }))
            .take(3)
            .map(|e| self.describe(e))
            .collect();
        if !changed.is_empty() {
            lines.push(format!("Minds changed: {}", changed.join(" ")));
        }
        for subject in [Subject::Beran, Subject::Aldren] {
            if self.toll.claim(subject) == Claim::Proven {
                lines.push(format!(
                    "The ledger was proven against {} by audit.",
                    subject_name(subject)
                ));
            }
        }
        let kept = self
            .promises
            .values()
            .filter(|p| p.status == Status::Kept)
            .count();
        let broken = self
            .promises
            .values()
            .filter(|p| p.status == Status::Broken)
            .count();
        lines.push(format!(
            "Of the promises made, {kept} were kept and {broken} broken."
        ));
        if let Some(charter) = self
            .history
            .iter()
            .rev()
            .find(|e| matches!(e.kind, EventKind::CharterSettled { .. }))
        {
            lines.push(format!("Hugh settled the bridge: {}.", self.describe(charter)));
        }
        lines
    }
}

fn subject_name(s: Subject) -> &'static str {
    match s {
        Subject::Beran => "Beran Holt",
        Subject::Aldren => "Aldren Vale",
    }
}

fn milestone_text(m: Milestone) -> &'static str {
    match m {
        Milestone::Winter1462 => "Winter came to the Vale.",
        Milestone::Lent1463 => "Lent began.",
        Milestone::HughAdult => "Hugh Vale came of age.",
        Milestone::EdricDies => "Edric Vale died.",
    }
}

fn inheritance_text(what: Inheritance) -> &'static str {
    match what {
        Inheritance::Rights => "the house's rights",
        Inheritance::Property => "the property and the treasury",
        Inheritance::Debts => "the debts and promises",
        Inheritance::Records => "the records and what Edric knew",
        Inheritance::Evidence => "the evidence Edric held",
        Inheritance::Reputation => "the family's name",
    }
}

fn charter_text(option: CharterOption) -> &'static str {
    match option {
        CharterOption::RenewToHolt => "renewed to Holt & Sons",
        CharterOption::ReturnToCrown => "taken back for the Crown",
        CharterOption::BuyOut => "bought out",
    }
}

fn term_text(term: &super::promises::Term) -> &'static str {
    use super::promises::Term;
    match term {
        Term::RestoreTolls => "the tolls restored",
        Term::OpenAudit => "the books opened to audit",
        Term::GrainReserve { .. } => "a grain reserve at Goldacre",
        Term::ChapelRepair { .. } => "the Oakwood chapel mended",
    }
}
