//! The family chronicle: the ending told as what happened in this run, and why.
use super::World;
use super::charter;
use super::electors::Candidate;
use super::journal::{candidate_text, ending_title, subject_name};
use super::promises::{Status, Term};
use super::succession::Ending;
use super::toll::{Claim, Subject};
use crate::ids::{item, person};
use crate::{EventKind, PersonId};

fn list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

impl World {
    fn happened(&self, pred: impl Fn(&EventKind) -> bool) -> bool {
        self.history.iter().any(|e| pred(&e.kind))
    }

    fn opening_chapter(&self) -> String {
        let mut text = String::from(
            "In October 1462 Aldren Vale was buried, and his son Edric had the house by blood and nothing else.",
        );
        if self.happened(|k| matches!(k, EventKind::LetterRead { .. })) {
            text.push_str(" His sister put a letter in his hand under the herald's voice, and he read it.");
        } else if self.happened(|k| matches!(k, EventKind::LetterDeclined { .. })) {
            text.push_str(
                " His sister offered him a letter under the herald's voice, and he would not take it.",
            );
        } else {
            text.push_str(" His sister had something to tell him, which he never heard.");
        }
        text
    }

    fn vote_chapter(&self) -> String {
        let Some((at, elected)) = self.history.iter().rev().find_map(|e| match e.kind {
            EventKind::CouncilResult { elected, .. } => Some((e.at, elected)),
            _ => None,
        }) else {
            return String::new();
        };
        let session = self
            .history
            .iter()
            .rposition(|e| matches!(e.kind, EventKind::SessionOpened { .. }))
            .unwrap_or(0);
        let mut for_edric = Vec::new();
        let mut against = Vec::new();
        let mut why = Vec::new();
        for e in &self.history[session..] {
            if let EventKind::VoteCast {
                by,
                candidate,
                proxy_of,
                reasons,
            } = &e.kind
            {
                let voter = proxy_of.unwrap_or(*by);
                let name = self.name(voter).to_string();
                match candidate {
                    Candidate::Edric => for_edric.push(name.clone()),
                    Candidate::Rolf => against.push(name.clone()),
                }
                // Those who could have gone either way are the ones remembered.
                if ![person::ROLF, person::YSABEL].contains(&voter)
                    && let Some(r) = reasons.first()
                    && why.len() < 3
                {
                    why.push(format!(
                        "{name} gave {} reason for naming {}: \"{}\"",
                        self.people[&voter].pronoun.possessive(),
                        candidate_text(*candidate),
                        r.text
                    ));
                }
            }
        }
        let result = match elected {
            Some(Candidate::Edric) => "the chain was put on Edric",
            Some(Candidate::Rolf) => "the chain was put on Rolf",
            None => "nobody had four voices, and the chair stayed empty",
        };
        let mut text = format!("On {}, {result}.", at.date());
        if !for_edric.is_empty() {
            text.push_str(&format!(" {} named Edric.", list(&for_edric)));
        }
        if !against.is_empty() {
            text.push_str(&format!(" {} named Rolf.", list(&against)));
        }
        if !why.is_empty() {
            text.push(' ');
            text.push_str(&why.join(" "));
        }
        text
    }

    fn ledger_chapter(&self) -> String {
        let mut parts = Vec::new();
        for subject in [Subject::Beran, Subject::Aldren] {
            match self.toll.claim(subject) {
                Claim::Proven => parts.push(match subject {
                    Subject::Beran => "It was proved that the fourth silver went to Beran Holt's nephew for stone he never carried.".to_string(),
                    Subject::Aldren => "It was proved, and Edric let it be proved, that his own father had held back three silver in ten in secret, and built piers with it.".to_string(),
                }),
                Claim::Accused => parts.push(format!(
                    "{} was accused before the town, and the thing was never proved.",
                    subject_name(subject)
                )),
                _ => {}
            }
        }
        for e in &self.history {
            if let EventKind::InnocentHarmed { who } = e.kind {
                parts.push(format!(
                    "{} paid for a charge made too soon, and was not repaid.",
                    self.name(who)
                ));
            }
        }
        for object in &self.toll.concealed {
            parts.push(format!(
                "Edric put {} where nobody would read it.",
                super::journal::item_name(*object)
            ));
        }
        if self.toll.repaid.0 > 0 {
            parts.push("Beran paid sixty gold back into the chest and called it a clerical matter.".into());
        }
        if parts.is_empty() {
            // The ferryman's book was in the house's hands: what it shows is known, even if no court heard it.
            let book = self.holder.get(&item::FERRY_BOOK) == Some(&self.player)
                || self
                    .history
                    .iter()
                    .any(|e| matches!(e.kind, EventKind::Obtained { item: i, .. } if i == item::FERRY_BOOK));
            parts.push(if book {
                "The ferryman's book showed where the four in ten went: three to a purse marked with a small heron, and one to Holt and Sons for carriage of stone. No court heard it.".into()
            } else {
                "Where the missing four silver in ten had gone was not established in Edric's lifetime.".into()
            });
        }
        parts.join(" ")
    }

    fn word_chapter(&self) -> String {
        self.promises
            .values()
            .map(|p| {
                let to = self.name(p.to);
                let thing = match p.term {
                    Term::RestoreTolls => "the tolls",
                    Term::OpenAudit => "the books",
                    Term::GrainReserve { .. } => "a barn of grain",
                    Term::ChapelRepair { .. } => "a chapel roof",
                    Term::GuildLiberties => "free passage for the guild",
                    Term::KeepSilence => "his silence",
                };
                match p.status {
                    Status::Kept => format!("He promised {to} {thing}, and was as good as his word."),
                    Status::Broken => {
                        format!("He promised {to} {thing} and did not deliver it, and {to} did not forget.")
                    }
                    Status::Made | Status::Due => format!("He died still owing {to} {thing}."),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn years_chapter(&self) -> String {
        let mut lines = Vec::new();
        if self.happened(|k| matches!(k, EventKind::Famine { .. })) {
            lines.push("At Goldacre they buried people that first winter.".to_string());
        }
        for e in &self.history {
            match &e.kind {
                EventKind::DecisionMade { id, option } => {
                    if let Some(d) = self.decisions.get(id) {
                        lines.push(d.choices[usize::from(*option)].tale.clone());
                    }
                }
                EventKind::Married { a, b, .. } => {
                    lines.push(format!("{} married {}.", self.name(*a), self.name(*b)));
                }
                _ => {}
            }
        }
        lines.join(" ")
    }

    fn heir_chapter(&self) -> String {
        let c = charter::case(self);
        let mut text = String::from(
            "Edric died in March of 1476. Hugh had the house, the papers and the quarrel, but not the chain.",
        );
        let gone: Vec<String> = [person::FERRYMAN, person::MASON, person::CLERK, person::SIR_HUGH]
            .into_iter()
            .filter(|p| !self.people[p].alive)
            .map(|p: PersonId| self.name(p).to_string())
            .collect();
        if !gone.is_empty() {
            text.push_str(&format!(" {} had not lived to be asked.", list(&gone)));
        }
        if !c.witnesses.is_empty() {
            let names: Vec<String> = c.witnesses.iter().map(|p| self.name(*p).to_string()).collect();
            text.push_str(&format!(" He went and asked, and {} told him.", list(&names)));
        }
        let (mut papers, mut found) = (Vec::new(), Vec::new());
        for object in item::EVIDENCE {
            if self.holder.get(&object) == Some(&person::HUGH_VALE) {
                let his = self.history.iter().any(|e| {
                    matches!(e.kind, crate::EventKind::Obtained { by, item, .. }
                        if by == person::HUGH_VALE && item == object)
                });
                let name = super::journal::item_name(object).to_string();
                if his { found.push(name) } else { papers.push(name) }
            }
        }
        for (papers, how) in [(papers, "From his father he had"), (found, "For himself he got")] {
            if papers.is_empty() {
                continue;
            }
            text.push_str(&format!(" {how} {}.", list(&papers)));
        }
        text
    }

    /// The ending, as paragraphs drawn from this run. Empty until the campaign has ended.
    pub fn ending_text(&self) -> Vec<String> {
        let Some(ending) = self.ending else {
            return Vec::new();
        };
        let how = match ending {
            Ending::LedgerKept => {
                "At the tollhouse Hugh laid out what could be proved, and the Crown took back its bridge. The count is made with the door open."
            }
            Ending::BridgeBought => {
                "Hugh paid Piers Holt to go. It was a great deal of money for stone nobody carried, and he wrote that in the margin."
            }
            Ending::HoltCharter => {
                "Hugh set his seal to the company's lease. Ten silver go into the booth, and the old arithmetic comes out."
            }
            Ending::LongOpposition => {
                "With Rolf in the chair and no better card, Hugh renewed the company's lease. The Vales are still in opposition, and still pay to cross."
            }
            Ending::SharedBridge => {
                "Hugh gave the guild half the bridge and all the bookkeeping. Holt sits at the table now, where he can be watched."
            }
            Ending::FreeBridge => {
                "Hugh took the bar off the bridge. The house keeps the piers out of its own rents, and grumbles, and keeps them."
            }
        };
        let mood = self.mood_of(crate::ids::place::HERON_BRIDGE);
        let bridge = if mood > 15 {
            "At the bridge they still say a Vale can be trusted with stone."
        } else if mood < -15 {
            "At the bridge they spit, politely, when the heron goes by."
        } else {
            "At the bridge they cross, and talk about the weather."
        };
        [
            ending_title(ending).to_string(),
            self.opening_chapter(),
            self.vote_chapter(),
            self.ledger_chapter(),
            self.word_chapter(),
            self.years_chapter(),
            self.heir_chapter(),
            format!("{how} {bridge}"),
            "Still waters, steady wings.".to_string(),
        ]
        .into_iter()
        .filter(|p| !p.is_empty())
        .map(super::journal::callings_within)
        .collect()
    }
}
