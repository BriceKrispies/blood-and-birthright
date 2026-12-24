//! Everything a person could do right now. The interface builds menus from it, and tests play through it.
use super::World;
use super::council::{Answer, CouncilMove, Theme};
use super::dialogue::Topic;
use super::electors::{ELECTORS, Office};
use super::promises::{Pledge, Term};
use super::succession::{CharterOption, Milestone};
use super::toll::Subject;
use crate::action::Action;
use crate::geo::Spot;
use crate::ids::{item, person};
use crate::{Money, PersonId, Time};

/// Every spot a player can travel to.
pub const SPOTS: [Spot; 19] = [
    Spot::Arcade,
    Spot::Market,
    Spot::Guildhall,
    Spot::CouncilChamber,
    Spot::Cathedral,
    Spot::RiverStairs,
    Spot::Lanes,
    Spot::Mill,
    Spot::Keep,
    Spot::Archive,
    Spot::Tollhouse,
    Spot::FerryLanding,
    Spot::Crossing,
    Spot::Cottages,
    Spot::GrainStores,
    Spot::Farms,
    Spot::Village,
    Spot::TimberYard,
    Spot::Chapel,
];

const TOPICS: [Topic; 10] = [
    Topic::Ledger,
    Topic::Archive,
    Topic::Grain,
    Topic::Chapel,
    Topic::Tolls,
    Topic::Charter,
    Topic::Letter,
    Topic::Stance,
    Topic::Aldren,
    Topic::Winter,
];

impl World {
    /// The actions that pass [`World::check`] for this person now.
    pub fn legal_actions(&self, actor: PersonId) -> Vec<Action> {
        use Action::*;
        let mut all: Vec<Action> = Vec::new();
        let here = self.locate(actor);
        let near: Vec<PersonId> = self
            .people
            .iter()
            .filter(|(id, p)| id.0 < person::FIRST_RESIDENT && p.alive && **id != actor)
            .map(|(id, _)| *id)
            .filter(|id| self.locate(*id) == here)
            .collect();
        let objects: Vec<_> = self.holder.keys().copied().collect();
        all.extend(SPOTS.into_iter().filter(|s| *s != here).map(|to| Travel { to }));
        let date = self.now.plus_days(1).date();
        all.push(WaitUntil {
            at: self.now.plus_minutes(180),
        });
        all.push(WaitUntil {
            at: Time::at(date.year, date.month, date.day, 8, 0),
        });
        all.push(WaitUntil {
            at: self.vote_at.plus_minutes(-45),
        });
        for &o in &objects {
            for from in &near {
                all.push(TakeOfferedItem { item: o, from: *from });
                all.push(DeclineOffer { item: o, from: *from });
            }
            all.push(ReadItem { item: o });
            all.push(Obtain { item: o });
            all.push(Inspect { item: o });
            all.push(Conceal { item: o });
            for &b in &objects {
                if o < b {
                    all.push(Compare { a: o, b });
                }
            }
            all.extend(near.iter().map(|to| Present { item: o, to: *to }));
        }
        for &with in &near {
            all.extend(TOPICS.into_iter().map(|topic| Talk { with, topic }));
        }
        for topic in [Topic::Archive, Topic::Grain] {
            all.push(Persuade {
                who: person::ELINOR,
                topic,
            });
        }
        all.push(SendMessenger {
            to: person::YSABEL,
            topic: Topic::Letter,
        });
        for to in ELECTORS {
            all.push(SendMessenger {
                to,
                topic: Topic::Audience,
            });
            all.extend(Office::ALL.into_iter().map(|office| Appoint { to, office }));
        }
        for subject in [Subject::Beran, Subject::Aldren] {
            all.push(Accuse { subject });
        }
        for step in [
            CouncilMove::Enter,
            CouncilMove::Open,
            CouncilMove::Speak(Theme::Continuity),
            CouncilMove::Speak(Theme::Grain),
            CouncilMove::Speak(Theme::Trade),
            CouncilMove::Speak(Theme::Candour),
            CouncilMove::Answer(Answer::Admit),
            CouncilMove::Answer(Answer::Stand),
            CouncilMove::Answer(Answer::Pledge),
            CouncilMove::Answer(Answer::Refute),
            CouncilMove::Answer(Answer::Silence),
            CouncilMove::Rest,
            CouncilMove::Call,
        ] {
            all.push(Council { step });
        }
        all.extend(item::EVIDENCE.into_iter().map(|i| Council {
            step: CouncilMove::Show(i),
        }));
        for term in [
            Term::RestoreTolls,
            Term::OpenAudit,
            Term::GrainReserve {
                measures: 200,
                gold: Money::gold(60),
            },
            Term::ChapelRepair {
                gold: Money::gold(40),
            },
            Term::GuildLiberties,
            Term::KeepSilence,
        ] {
            all.push(Promise {
                to: term.to_person(),
                term,
            });
        }
        all.push(Endow {
            what: Pledge::GrainReserve,
        });
        all.push(Endow { what: Pledge::Chapel });
        all.push(EnactTolls { honest: true });
        all.push(EnactTolls { honest: false });
        all.extend(Milestone::ALL.into_iter().map(|to| AdvanceTo { to }));
        for (id, d) in &self.decisions {
            if d.answer.is_none() {
                all.extend((0..d.choices.len() as u8).map(|option| Decide { id: *id, option }));
            }
        }
        if let Some(b) = self
            .residents()
            .find(|(_, p)| p.alive && p.spouse.is_none() && self.now.year() - p.born >= 20)
            .map(|(id, _)| *id)
        {
            all.push(ArrangeMarriage { a: person::YSABEL, b });
        }
        for option in [
            CharterOption::RenewToHolt,
            CharterOption::ReturnToCrown,
            CharterOption::BuyOut,
            CharterOption::SharedLease,
            CharterOption::FreeBridge,
        ] {
            all.push(Negotiate { option });
            all.push(SettleCharter { option });
        }
        all.retain(|a| self.check(actor, a).is_ok());
        all
    }
}
