//! Scheduled happenings. They are kept in a queue ordered by time and then by creation, and [`World::advance`]
//! runs everything that falls due. Because each happening sets the clock to its own time, dividing a span of
//! minutes into several calls gives the same world as one call.
use super::economy;
use super::promises::PromiseId;
use super::residents;
use super::succession::{self, DecisionId, Milestone};
use super::{council, electors};
use crate::EventKind;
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
    /// The year's reckoning, once the first winter is past.
    Year,
    Milestone(Milestone),
    /// Lady Maud names who will vote for her.
    Proxy,
    /// A sitting the player left unfinished is completed without them.
    SessionLapse {
        attempt: u8,
    },
    /// A rider brings word of these events to the player.
    Messenger {
        from: PersonId,
        about: Vec<EventId>,
    },
    /// Someone called for has set out; they arrive now.
    Arrival {
        who: PersonId,
        topic: super::dialogue::Topic,
    },
    /// Something private is let slip to someone.
    Rumour {
        from: PersonId,
        of: EventId,
        to: PersonId,
    },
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
    w.schedule_at(Time::at(1462, 10, 16, 18, 0), Happening::Proxy);
    w.schedule_at(w.vote_at, Happening::Sitting);
    w.schedule_at(Time::at(1463, 1, 1, 0, 0), Happening::Census);
    for m in Milestone::ALL {
        w.schedule_at(m.time(), Happening::Milestone(m));
    }
    w.schedule_at(Time::at(1464, 1, 1, 12, 0), Happening::Year);
}

impl World {
    pub(crate) fn schedule_at(&mut self, at: Time, what: Happening) {
        let at = at.max(self.now);
        self.seq += 1;
        self.schedule.insert((at, self.seq), what);
    }

    /// Runs every happening due up to and including `until`, then sets the clock to `until`.
    pub(crate) fn run_until(&mut self, until: Time) {
        self.run(until, |_, _| false);
    }

    /// The same, but nobody goes on waiting when word comes of an offer that they can still answer.
    pub(crate) fn wait_until(&mut self, until: Time) {
        self.run(until, |w, what| match what {
            Happening::News { event, to } if *to == w.player => w.history.iter().any(|e| {
                e.id == *event && matches!(e.kind, EventKind::Approached { oath, chair, held: false, .. } if oath || chair)
            }),
            _ => false,
        });
    }

    fn run(&mut self, until: Time, ends_the_wait: impl Fn(&Self, &Happening) -> bool) {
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
            let stop = ends_the_wait(self, &what);
            self.fire(what);
            if stop {
                return;
            }
        }
        if until > self.now {
            self.now = until;
        }
    }

    fn fire(&mut self, what: Happening) {
        // The household's daily and weekly round is only followed closely through the first winter.
        let close = self.now < Time::at(1463, 4, 1, 0, 0);
        match what {
            Happening::Collection => {
                if close {
                    economy::collect_tolls(self);
                    let next = self.now.plus_days(1).date();
                    self.schedule_at(
                        Time::at(next.year, next.month, next.day, 18, 0),
                        Happening::Collection,
                    );
                }
            }
            Happening::Accounts => {
                if close {
                    economy::monthly_accounts(self);
                    let d = self.now.date();
                    let (y, m) = if d.month == 12 {
                        (d.year + 1, 1)
                    } else {
                        (d.year, d.month + 1)
                    };
                    self.schedule_at(Time::at(y, m, 1, 0, 0), Happening::Accounts);
                }
            }
            Happening::Shipment => {
                if close {
                    economy::shipment(self);
                    self.schedule_at(self.now.plus_days(7), Happening::Shipment);
                }
            }
            Happening::Year => {
                economy::yearly_accounts(self);
                self.schedule_at(Time::at(self.now.year() + 1, 1, 1, 12, 0), Happening::Year);
            }
            Happening::MillerTurn { cause } => economy::miller_complains(self, cause),
            Happening::News { event, to } => self.learn(to, event),
            Happening::Sitting => {
                if !self.council_done {
                    let witnessed = self.player_spot == crate::Spot::CouncilChamber;
                    council::open(self);
                    if !witnessed {
                        council::conclude(self);
                    }
                }
            }
            Happening::Proxy => council::name_proxy(self),
            Happening::SessionLapse { attempt } => {
                if attempt == self.attempt {
                    council::conclude(self);
                }
            }
            Happening::Messenger { from, about } => {
                let player = self.player;
                for event in &about {
                    self.learn(player, *event);
                }
                let spot = self.player_spot.place();
                self.record_in(
                    spot,
                    EventKind::MessengerArrived { from, about },
                    &[],
                    &[],
                    &[player],
                );
            }
            Happening::Arrival { who, topic } => super::dialogue::arrive(self, who, topic),
            Happening::Rumour { from, of, to } => {
                if self.people[&to].alive {
                    let place = self.people[&to].home.place();
                    let id = self.record_quietly(place, EventKind::Rumour { from, of }, &[], &[of], &[to]);
                    self.react(to, id);
                }
            }
            Happening::PromiseDue { id, stage } => super::promises::due(self, id, stage),
            Happening::Rival => {
                electors::rival_campaign(self);
                if self.now < Time::at(1462, 10, 16, 0, 0) {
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
