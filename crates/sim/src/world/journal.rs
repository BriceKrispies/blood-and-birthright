//! The Journal. It is built from events only, and only from what the reader knows.
use super::Stance;
use super::World;
use super::council::{Answer, Theme};
use super::dialogue::{Topic, YSABEL_LETTER_TEXT};
use super::electors::Candidate;
use super::promises::Term;
use super::succession::{CharterOption, Ending, Inheritance, Milestone};
use super::toll::{Claim, Fact, Response, Subject, link_text};
use crate::ids::{item, person};
use crate::{Event, EventId, EventKind, ItemId, PersonId, Time};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalEntry {
    pub at: Time,
    pub text: String,
    pub event: EventId,
}

pub fn item_name(object: ItemId) -> &'static str {
    match object {
        item::YSABEL_LETTER => "Ysabel's letter",
        item::FERRY_BOOK => "the ferryman's duplicate book",
        item::MASON_TALLY => "the mason's tally",
        item::SEALED_ORDER => "Aldren's sealed order",
        item::GUILD_REGISTER => "the guild register",
        _ => "an object",
    }
}

/// A thing as it is named beside the one it came from: "his duplicate book", not the ferryman's from the ferryman.
pub fn item_from(w: &World, object: ItemId, from: PersonId) -> String {
    let own = match (object, from) {
        (item::FERRY_BOOK, person::FERRYMAN) => "duplicate book",
        (item::MASON_TALLY, person::MASON) => "tally",
        (item::YSABEL_LETTER, person::YSABEL) => "letter",
        _ => return item_name(object).to_string(),
    };
    format!("{} {own}", w.people[&from].pronoun.possessive())
}

fn fact_text(fact: Fact) -> &'static str {
    match fact {
        Fact::Gap => "of each ten silver, six to the treasury, three to a heron purse, one to H. & S.",
        Fact::RepairsDone => {
            "three sums bought three piers, carted by the yard itself; there was no fourth load"
        }
        Fact::OrderSealed => "Aldren ordered three parts in ten held back for the piers, and nothing more",
        Fact::CompanyPaid => "Holt & Sons belongs to Beran's nephew and never held a cart licence",
    }
}

fn claim_text(claim: Claim) -> &'static str {
    match claim {
        Claim::None => "unknown",
        Claim::Suspected => "suspected",
        Claim::Accused => "made in public",
        Claim::Proven => "proven",
    }
}

/// "1 vote", "4 votes", "no vote".
fn votes(n: usize) -> String {
    match n {
        0 => "no vote".into(),
        1 => "1 vote".into(),
        n => format!("{n} votes"),
    }
}

/// A name in the middle of a sentence: "the ferryman", "Lady Ysabel".
fn within(name: &str) -> String {
    match name.strip_prefix("The ") {
        Some(rest) => format!("the {rest}"),
        None => name.to_string(),
    }
}

/// People known by their calling are named "The ferryman", which keeps its capital only where a sentence starts.
pub fn callings_within(mut text: String) -> String {
    for calling in ["The ferryman", "The mason", "The herald"] {
        let mut from = 0;
        while let Some(at) = text[from..].find(calling).map(|i| i + from) {
            let before = text[..at].trim_end();
            if !before.is_empty() && !before.ends_with(['.', '!', '?', ':', '“', '"', '”']) {
                text.replace_range(at..at + 1, "t");
            }
            from = at + calling.len();
        }
    }
    text
}

fn capital(s: String) -> String {
    let mut c = s.chars();
    c.next()
        .map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// "a", "a and b", "a, b and c".
fn listed(parts: &[&str]) -> String {
    match parts {
        [] => String::new(),
        [one] => (*one).to_string(),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}

pub(crate) fn candidate_text(c: Candidate) -> &'static str {
    match c {
        Candidate::Edric => "Edric",
        Candidate::Rolf => "Rolf",
    }
}

fn stance_text(s: Stance) -> &'static str {
    match s {
        Stance::Supports => "for Edric",
        Stance::Undecided => "undecided",
        Stance::Opposes => "against Edric",
    }
}

pub(crate) fn subject_name(s: Subject) -> &'static str {
    match s {
        Subject::Beran => "Beran Holt",
        Subject::Aldren => "Aldren Vale",
    }
}

pub(crate) fn ending_title(ending: Ending) -> &'static str {
    match ending {
        Ending::LedgerKept => "The Ledger Kept",
        Ending::BridgeBought => "The Bridge Bought",
        Ending::HoltCharter => "The Holt Charter",
        Ending::LongOpposition => "The Long Opposition",
        Ending::SharedBridge => "The Guild's Half",
        Ending::FreeBridge => "The Open Bridge",
    }
}

fn milestone_text(m: Milestone) -> &'static str {
    match m {
        Milestone::Winter1462 => "Winter came to the Vale.",
        Milestone::Lent1463 => "Lady Day, and the ground to be sown.",
        Milestone::Years1465 => "Midsummer 1465. The people who remember are getting old.",
        Milestone::Years1468 => "Michaelmas 1468. There are new wagons in the town.",
        Milestone::HughAdult => "Hugh Vale came of age.",
        Milestone::Years1473 => "The wet spring of 1473.",
        Milestone::EdricDies => "Edric Vale died.",
    }
}

fn inheritance_text(what: Inheritance) -> &'static str {
    match what {
        Inheritance::Rights => "the house's rights",
        Inheritance::Property => "the property and the treasury",
        Inheritance::Debts => "the debts and promises",
        Inheritance::Records => "the records and what Edric knew",
        Inheritance::Evidence => "the papers Edric held",
        Inheritance::Reputation => "the family's name",
    }
}

pub(crate) fn charter_text(option: CharterOption) -> &'static str {
    match option {
        CharterOption::RenewToHolt => "renewed to Holt & Sons",
        CharterOption::ReturnToCrown => "taken back for the Crown",
        CharterOption::BuyOut => "bought out",
        CharterOption::SharedLease => "shared with the guild",
        CharterOption::FreeBridge => "freed of its toll",
    }
}

fn term_text(term: &Term) -> &'static str {
    match term {
        Term::RestoreTolls => "the tolls restored",
        Term::OpenAudit => "the books opened to audit",
        Term::GrainReserve { .. } => "a grain reserve at Goldacre",
        Term::ChapelRepair { .. } => "the Oakwood chapel roofed",
        Term::GuildLiberties => "no toll on guild carts and an open count",
        Term::KeepSilence => "silence about the nephew's account",
    }
}

fn theme_text(t: Theme) -> &'static str {
    match t {
        Theme::Continuity => "carrying on his father's work",
        Theme::Grain => "bread for the winter",
        Theme::Trade => "the bridge and its trade",
        Theme::Candour => "an honest account",
    }
}

fn answer_text(a: Answer) -> &'static str {
    match a {
        Answer::Admit => "admitted what he did not yet know",
        Answer::Stand => "stood by his father",
        Answer::Pledge => "answered with a promise",
        Answer::Refute => "answered from the papers",
        Answer::Silence => "gave no answer",
    }
}

impl World {
    pub(crate) fn name(&self, who: PersonId) -> &str {
        &self.people[&who].name
    }

    /// Whose tables were bare first. The Pikes are the family Lady Maud buries for.
    fn short_households(&self) -> String {
        let other = self
            .residents()
            .filter(|(_, p)| p.home.place() == crate::ids::place::GOLDACRE)
            .filter_map(|(_, p)| p.name.rsplit(' ').next())
            .find(|n| *n != "Pike");
        match other {
            Some(name) => format!("The Pikes and the {name}s"),
            None => "The Pikes".into(),
        }
    }

    fn decision_title(&self, id: super::succession::DecisionId) -> String {
        self.decisions
            .get(&id)
            .map(|d| d.title.clone())
            .unwrap_or_default()
    }

    fn promise_text(&self, id: super::promises::PromiseId) -> (String, &'static str) {
        match self.promises.get(&id) {
            Some(p) => (self.name(p.to).to_string(), term_text(&p.term)),
            None => ("someone".into(), "something"),
        }
    }

    /// One line for the Journal, with the people and places named.
    pub fn describe(&self, e: &Event) -> String {
        callings_within(self.plainly(e))
    }

    fn plainly(&self, e: &Event) -> String {
        use EventKind::*;
        let player = self.name(self.player).to_string();
        let who_acted = |who: &PersonId| self.name(*who).to_string();
        match &e.kind {
            Funeral { of } => format!("The funeral of {}.", self.name(*of)),
            DemandMade { by } => format!("{} named his price for the vote.", self.name(*by)),
            VoteCalled { at } => format!("The council was called to sit on {}.", at.date()),
            LetterOffered { .. } => "Ysabel offered her sealed letter.".into(),
            LetterDeclined { by, .. } => format!("{} would not take the letter.", self.name(*by)),
            ItemGiven { .. } => "Ysabel's letter changed hands.".into(),
            LetterRead { .. } => format!("Ysabel's letter:\n\n{YSABEL_LETTER_TEXT}"),
            Travelled { to } => format!("Went to {}.", to.name()),
            Waited { until } => format!("Time passed until {}.", until.date()),
            Talked { with, topic } => match topic {
                Topic::Stance => format!("Asked {} where things stood.", self.name(*with)),
                _ => format!("Spoke with {}.", self.name(*with)),
            },
            Persuaded { who, .. } => format!(
                "{} agreed to open the family's stores and archive.",
                self.name(*who)
            ),
            Obtained { item, from, fee, .. } => format!(
                "{} gave up {}{}.",
                capital(within(self.name(*from))),
                item_from(self, *item, *from),
                if fee.0 > 0 {
                    format!(", for {} gold", fee.whole_gold())
                } else {
                    String::new()
                }
            ),
            Inspected { item, fact, .. } => format!(
                "Read {}: {}.",
                item_name(*item),
                fact_text(*fact).trim_end_matches('.')
            ),
            Compared { a, b, link, .. } => match link {
                Some(link) => format!(
                    "Set {} beside {}: {}.",
                    item_name(*a),
                    item_name(*b),
                    link_text(*link)
                ),
                None => format!(
                    "Set {} beside {}: nothing joins them.",
                    item_name(*a),
                    item_name(*b)
                ),
            },
            Presented { item, to, .. } => format!("Showed {} to {}.", item_name(*item), self.name(*to)),
            Concealed { item, .. } => format!("{} was put away.", item_name(*item)),
            Accused { by, subject } => {
                format!("{} accused {} in public.", who_acted(by), subject_name(*subject))
            }
            ClaimChanged { subject, claim } => format!(
                "The charge against {} is {}.",
                subject_name(*subject),
                claim_text(*claim)
            ),
            Suspected { subject } => format!("There is cause to suspect {}.", subject_name(*subject)),
            Responded { by, response } => match response {
                Response::Deny => format!("{} denied it.", self.name(*by)),
                Response::Repay => format!("{} paid back sixty gold.", self.name(*by)),
                Response::BlameAldren => format!("{} said the order was Aldren's.", self.name(*by)),
                Response::AskSilence => {
                    format!("{} asked, alone, for the matter to be left.", self.name(*by))
                }
            },
            Addressed { with, .. } => match with {
                Some(object) => format!("Laid {} on the council table.", item_name(*object)),
                None => "Addressed the chamber.".into(),
            },
            Promised {
                maker, to, term, due, ..
            } => format!(
                "{} promised {}: {}, by {}.",
                self.name(*maker),
                self.name(*to),
                term_text(term),
                due.date()
            ),
            PromiseDue { id } => {
                let (to, what) = self.promise_text(*id);
                format!("The promise to {to} of {what} fell due.")
            }
            PromiseKept { id } => {
                let (to, what) = self.promise_text(*id);
                format!("The promise to {to} of {what} was kept.")
            }
            PromiseBroken { id } => {
                let (to, what) = self.promise_text(*id);
                format!("The promise to {to} of {what} was broken.")
            }
            PromiseRevisited { by, .. } => {
                format!("{} asked again about the grain.", self.name(*by))
            }
            Endowed {
                what, gold, measures, ..
            } => match what {
                super::promises::Pledge::GrainReserve => format!(
                    "Locked {measures} measures away at Goldacre, for {} gold.",
                    gold.whole_gold()
                ),
                _ => format!("Paid {} gold to roof the chapel.", gold.whole_gold()),
            },
            TollsEnacted { honest, .. } => format!(
                "The tolls were reopened{}.",
                if *honest {
                    " with an open count"
                } else {
                    " on the old arrangement"
                }
            ),
            ShipmentDelayed { .. } => "A grain cart was held at the toll.".into(),
            MillerComplained { .. } => "The Crownmarket miller complained of late grain.".into(),
            Famine { measures } => format!(
                "The winter wanted {measures} measures more than Goldacre had. {} at Goldacre went short first, and the lanes in town after them.",
                self.short_households()
            ),
            Appointed { by, to, office } => {
                if *by == crate::ids::person::ROLF {
                    format!(
                        "Rolf pledged {} the office of {}.",
                        self.name(*to),
                        office.title()
                    )
                } else {
                    format!("{} made {} {}.", self.name(*by), self.name(*to), office.title())
                }
            }
            ProxyGiven { by, to } => format!(
                "{} will not come to the chamber; {} will speak for {}.",
                self.name(*by),
                self.name(*to),
                self.people[by].pronoun.object()
            ),
            VoteCast {
                by,
                candidate,
                proxy_of,
                reasons,
            } => {
                let for_other = proxy_of
                    .map(|o| format!(", speaking for {}", self.name(o)))
                    .unwrap_or_default();
                let why: Vec<&str> = reasons.iter().map(|r| r.text.as_str()).collect();
                format!(
                    "{}{} named {}. {}",
                    self.name(*by),
                    for_other,
                    candidate_text(*candidate),
                    why.join(" ")
                )
            }
            Absent { who } => {
                let p = &self.people[who];
                format!(
                    "{}'s chair was empty, and nobody spoke for {}.",
                    p.name,
                    p.pronoun.object()
                )
            }
            CouncilResult {
                elected,
                edric,
                rolf,
                attempt,
            } => match elected {
                Some(c) => format!(
                    "The council gave {} to Edric and {} to Rolf. {} is Warden.",
                    votes(*edric),
                    votes(*rolf),
                    candidate_text(*c)
                ),
                None if *attempt >= super::council::MAX_ATTEMPTS => format!(
                    "The council gave {} to Edric and {} to Rolf. Neither has four, and it will not sit again: Rolf keeps the chain in trust.",
                    votes(*edric),
                    votes(*rolf)
                ),
                None => format!(
                    "The council gave {} to Edric and {} to Rolf. Neither has four; it adjourns a week.",
                    votes(*edric),
                    votes(*rolf)
                ),
            },
            MindChanged { who, to, because } => {
                format!("{} is now {}. {because}", self.name(*who), stance_text(*to))
            }
            Milestone { which } => milestone_text(*which).into(),
            Census { year, deaths } => format!("The census of {year}: {deaths} died in the valley."),
            Married { a, b, dowry } => format!(
                "{} married {}, with a dowry of {} gold.",
                self.name(*a),
                self.name(*b),
                dowry.whole_gold()
            ),
            DecisionOpened { id } => format!("Waiting on the house: {}.", self.decision_title(*id)),
            DecisionMade { id, option } => self
                .decisions
                .get(id)
                .map(|d| format!("{}: {}", d.title, d.choices[usize::from(*option)].label))
                .unwrap_or_default(),
            DecisionLapsed { id } => format!("Left unanswered: {}.", self.decision_title(*id)),
            Death { of } => format!("{} died.", self.name(*of)),
            OfficeLapsed { was } => format!("The wardenship lapsed with the death of {}.", self.name(*was)),
            Inherited { to, what, .. } => {
                format!("{} inherited {}.", self.name(*to), inheritance_text(*what))
            }
            CharterSettled { option, .. } => format!("The bridge was {}.", charter_text(*option)),
            Ended { ending } => ending_title(*ending).into(),
            Approached {
                who,
                office,
                held,
                oath,
                chair,
            } => format!(
                "Word from {}: \u{201c}{}\u{201d}",
                self.name(*who),
                super::electors::approach_words(*who, *office, *held, *oath, *chair)
            ),
            LeaningLearned { who, leaning } => {
                format!("{} said {}.", self.name(*who), stance_text(*leaning))
            }
            Rumour { from, of } => format!(
                "Word from {}: {}",
                self.name(*from),
                self.describe(&self.history[of.0 as usize])
            ),
            MessengerSent { to, .. } => format!("Sent a rider to {}.", self.name(*to)),
            MessengerArrived { from, about } => {
                if about.is_empty() {
                    format!("{} agreed to come.", self.name(*from))
                } else if *from != crate::ids::person::HERALD {
                    format!("{} sent the rider back alone.", self.name(*from))
                } else {
                    let news: Vec<String> = about
                        .iter()
                        .map(|id| self.describe(&self.history[id.0 as usize]))
                        .collect();
                    format!("A rider from town, with news. {}", news.join(" "))
                }
            }
            SessionOpened { .. } => "The council sat.".into(),
            Spoke { theme, .. } => format!("{player} spoke to the table of {}.", theme_text(*theme)),
            Challenged { by } => format!("{} challenged the house.", self.name(*by)),
            Answered { answer, .. } => format!("{player} {}.", answer_text(*answer)),
            InnocentHarmed { who } => format!(
                "{} paid for a charge that could not be made good.",
                self.name(*who)
            ),
            Testimony { by } => format!(
                "{} told what {} saw.",
                self.name(*by),
                self.people[by].pronoun.subject()
            ),
            TermsAnswered { accepted, price, .. } => format!(
                "Piers Holt {} the terms; his price stands at {} gold.",
                if *accepted { "would take" } else { "would not take" },
                price.whole_gold()
            ),
            TownMood {
                holding, delta, why, ..
            } => format!(
                "{} {} over {why}.",
                crate::ids::place_name(*holding),
                if *delta > 0 { "took heart" } else { "grumbled" }
            ),
            ItemLost { item } => format!("{} was lost.", item_name(*item)),
        }
    }

    /// The Journal of one person: every event they know of, oldest first. What one heir receives at one
    /// time is one entry.
    pub fn journal(&self, who: PersonId) -> Vec<JournalEntry> {
        let mut out: Vec<JournalEntry> = Vec::new();
        let mut inherited: Vec<&str> = Vec::new();
        let mut events = self.known_to(who).peekable();
        while let Some(e) = events.next() {
            let mut text = self.describe(e);
            if let EventKind::Inherited { to, what, .. } = &e.kind {
                inherited.push(inheritance_text(*what));
                let more = events.peek().is_some_and(|n| {
                    n.at == e.at && matches!(&n.kind, EventKind::Inherited { to: t, .. } if t == to)
                });
                if more {
                    continue;
                }
                text = format!("{} inherited {}.", self.name(*to), listed(&inherited));
                inherited.clear();
            }
            out.push(JournalEntry {
                at: e.at,
                text,
                event: e.id,
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::callings_within;

    #[test]
    fn a_calling_keeps_its_capital_only_at_the_start() {
        for (from, to) in [
            ("The ferryman gave up his book.", "The ferryman gave up his book."),
            (
                "Lady Agnes and The ferryman think better of you.",
                "Lady Agnes and the ferryman think better of you.",
            ),
            (
                "Done. The mason told what he saw.",
                "Done. The mason told what he saw.",
            ),
            (
                "Showed it to The mason, not to The herald.",
                "Showed it to the mason, not to the herald.",
            ),
        ] {
            assert_eq!(callings_within(from.into()), to);
        }
    }
}
