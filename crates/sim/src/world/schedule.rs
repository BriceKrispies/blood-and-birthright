//! Scheduled happenings. They are kept in a queue ordered by time and then by creation, and [`World::advance`]
//! runs everything that falls due. Because each happening sets the clock to its own time, dividing a span of
//! minutes into several calls gives the same world as one call.
use super::economy;
use super::promises::PromiseId;
use super::residents;
use super::succession::{self, DecisionId, Milestone};
use super::{council, electors};
use crate::{EventId, PersonId, Time, World};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Happening {
    /// The daily toll cycle at 18:00.
    Collection,
    /// The first of each month: holding income and household upkeep.
    Accounts,
    /// The weekly grain cart from Goldacre to the Crownmarket mill.
    Shipment,
    /// The mill's complaint, a day after a shipment was held at the toll.
    MillerTurn {
        cause: EventId,
    },
    /// Word of a public event reaches someone.
    News {
        event: EventId,
        to: PersonId,
    },
    /// A sitting of the council. Attempts repeat only when no side has a majority.
    Sitting,
    PromiseDue {
        id: PromiseId,
        stage: u8,
    },
    /// Rolf's daily campaign, until the new year.
    Rival,
    Census,
    Milestone(Milestone),
    DecisionLapse {
        id: DecisionId,
    },
}

/// Fills the queue with the happenings that the campaign starts with.
pub fn start(w: &mut World) {
    w.schedule_at(Time::at(1462, 10, 14, 18, 0), Happening::Collection);
    w.schedule_at(Time::at(1462, 11, 1, 0, 0), Happening::Accounts);
    w.schedule_at(Time::at(1462, 10, 15, 6, 0), Happening::Shipment);
    w.schedule_at(Time::at(1462, 10, 15, 10, 0), Happening::Rival);
    w.schedule_at(w.vote_at, Happening::Sitting);
    w.schedule_at(Time::at(1463, 1, 1, 0, 0), Happening::Census);
    for m in Milestone::ALL {
        w.schedule_at(m.time(), Happening::Milestone(m));
    }
}

impl World {
    pub(crate) fn schedule_at(&mut self, at: Time, what: Happening) {
        let at = at.max(self.now);
        self.seq += 1;
        self.schedule.insert((at, self.seq), what);
    }

    /// Runs every happening due up to and including `until`, then sets the clock to `until`.
    pub(crate) fn run_until(&mut self, until: Time) {
        loop {
            let key = match self.schedule.first_key_value() {
                Some((key, _)) if key.0 <= until => *key,
                _ => break,
            };
            let what = self
                .schedule
                .remove(&key)
                .expect("the key was just read from the queue");
            self.now = key.0;
            self.fire(what);
        }
        if until > self.now {
            self.now = until;
        }
    }

    fn fire(&mut self, what: Happening) {
        match what {
            Happening::Collection => {
                economy::collect_tolls(self);
                let next = self.now.plus_days(1);
                let next = Time::at(next.year(), next.date().month, next.date().day, 18, 0);
                self.schedule_at(next, Happening::Collection);
            }
            Happening::Accounts => {
                economy::monthly_accounts(self);
                let d = self.now.date();
                let (y, m) = if d.month == 12 {
                    (d.year + 1, 1)
                } else {
                    (d.year, d.month + 1)
                };
                self.schedule_at(Time::at(y, m, 1, 0, 0), Happening::Accounts);
            }
            Happening::Shipment => {
                economy::shipment(self);
                self.schedule_at(self.now.plus_days(7), Happening::Shipment);
            }
            Happening::MillerTurn { cause } => economy::miller_complains(self, cause),
            Happening::News { event, to } => self.learn(to, event),
            Happening::Sitting => council::sit(self),
            Happening::PromiseDue { id, stage } => super::promises::due(self, id, stage),
            Happening::Rival => {
                electors::rival_campaign(self);
                if self.now.year() == 1462 {
                    self.schedule_at(self.now.plus_days(1), Happening::Rival);
                }
            }
            Happening::Census => {
                let year = self.now.year();
                residents::census(self, year);
                self.schedule_at(Time::at(year + 1, 1, 1, 0, 0), Happening::Census);
            }
            Happening::Milestone(m) => succession::milestone(self, m),
            Happening::DecisionLapse { id } => succession::lapse(self, id),
        }
    }
}
