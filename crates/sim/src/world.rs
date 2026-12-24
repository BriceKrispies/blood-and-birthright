use crate::ids::{item, person::*, place};
use crate::{Action, Event, EventId, EventKind, ItemId, Money, PersonId, PlaceId, Refusal, Time};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const VOTES_NEEDED: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stance {
    Supports,
    Undecided,
    Opposes,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub born: i32,
    pub alive: bool,
    pub place: PlaceId,
    /// Opinion of the head of House Vale, -100 to 100.
    pub opinion: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    pub now: Time,
    pub vote_at: Time,
    pub player: PersonId,
    pub warden: Option<PersonId>,
    pub treasury: Money,
    pub influence: i32,
    pub tolls_active: bool,
    /// Net monthly receipts of each holding.
    pub income: BTreeMap<PlaceId, Money>,
    pub people: BTreeMap<PersonId, Person>,
    /// The seven electors and where each stands on Edric's candidacy.
    pub council: BTreeMap<PersonId, Stance>,
    pub holder: BTreeMap<ItemId, PersonId>,
    /// Items held out to someone right now.
    pub offers: BTreeMap<ItemId, PersonId>,
    pub history: Vec<Event>,
}

impl World {
    pub fn new(seed: u64) -> Self {
        let cm = place::CROWNMARKET;
        let p = |name: &str, age, place, opinion| Person {
            name: name.into(),
            born: 1462 - age,
            alive: true,
            place,
            opinion,
        };
        let mut people = BTreeMap::from([
            (EDRIC, p("Lord Edric Vale", 32, cm, 0)),
            (YSABEL, p("Lady Ysabel Vale", 29, cm, 62)),
            (MAUD, p("Lady Maud Vale", 58, place::VALE_KEEP, 40)),
            (ALDREN, p("Lord Aldren Vale", 63, place::VALE_KEEP, 0)),
            (ELINOR, p("Lady Elinor Vale", 30, place::VALE_KEEP, 55)),
            (HUGH_VALE, p("Hugh Vale", 9, place::VALE_KEEP, 70)),
            (BERAN, p("Lord Beran Holt", 48, cm, 12)),
            (ROLF, p("Lord Rolf", 54, cm, -45)),
            (AGNES, p("Lady Agnes", 39, cm, -20)),
            (OREN, p("Bishop Oren", 61, cm, 30)),
            (SIR_HUGH, p("Sir Hugh", 60, cm, 48)),
            (FERRYMAN, p("The ferryman", 56, place::HERON_BRIDGE, 0)),
            (MASON, p("The mason", 45, place::OAKWOOD, 0)),
            (HERALD, p("The herald", 37, cm, 0)),
        ]);
        people.get_mut(&ALDREN).unwrap().alive = false;
        let mut w = World {
            seed,
            now: Time::at(1462, 10, 14, 15, 30),
            vote_at: Time::at(1462, 10, 17, 12, 0),
            player: EDRIC,
            warden: None,
            treasury: Money::gold(342),
            influence: 68,
            tolls_active: false,
            income: BTreeMap::from([
                (cm, Money::gold(34)),
                (place::VALE_KEEP, Money::gold(8)),
                (place::HERON_BRIDGE, Money(0)),
                (place::GOLDACRE, Money::gold(27)),
                (place::OAKWOOD, Money::gold(17)),
            ]),
            people,
            council: BTreeMap::from([
                (YSABEL, Stance::Supports),
                (SIR_HUGH, Stance::Supports),
                (OREN, Stance::Supports),
                (MAUD, Stance::Undecided),
                (BERAN, Stance::Undecided),
                (ROLF, Stance::Opposes),
                (AGNES, Stance::Opposes),
            ]),
            holder: BTreeMap::from([
                (item::YSABEL_LETTER, YSABEL),
                (item::FERRY_BOOK, FERRYMAN),
                (item::MASON_TALLY, MASON),
            ]),
            offers: BTreeMap::new(),
            history: Vec::new(),
        };
        let family = [EDRIC, YSABEL, MAUD, ELINOR, HUGH_VALE];
        let council: Vec<_> = w.council.keys().copied().chain([EDRIC, HERALD]).collect();
        let day = |d, h| Time::at(1462, 10, d, h, 0);
        let funeral = EventKind::Funeral { of: ALDREN };
        let f = w.record(day(9, 10), place::VALE_KEEP, funeral, &[ALDREN], &[], &family);
        let demand = EventKind::DemandMade { by: BERAN };
        w.record(day(12, 16), cm, demand, &[BERAN, EDRIC], &[f], &[BERAN, EDRIC]);
        let called = EventKind::VoteCalled { at: w.vote_at };
        w.record(day(13, 9), cm, called, &[HERALD], &[f], &council);
        let now = w.now;
        let offer = EventKind::LetterOffered {
            item: item::YSABEL_LETTER,
            to: EDRIC,
        };
        w.record(now, cm, offer, &[YSABEL], &[], &[YSABEL, EDRIC]);
        w.offers.insert(item::YSABEL_LETTER, EDRIC);
        w
    }

    fn record(
        &mut self,
        at: Time,
        place: PlaceId,
        kind: EventKind,
        actors: &[PersonId],
        causes: &[EventId],
        known_by: &[PersonId],
    ) -> EventId {
        let id = EventId(self.history.len() as u32);
        self.history.push(Event {
            id,
            at,
            place,
            kind,
            actors: actors.to_vec(),
            causes: causes.to_vec(),
            known_by: BTreeSet::from_iter(known_by.iter().copied()),
        });
        id
    }

    /// Whether `actor` may do this now. The interface calls it too, to enable controls and explain why not.
    pub fn check(&self, actor: PersonId, action: &Action) -> Result<(), Refusal> {
        let me = &self.people[&actor];
        if !me.alive {
            return Err(Refusal::Dead);
        }
        match action {
            Action::TakeOfferedItem { item, from } | Action::DeclineOffer { item, from } => {
                if self.people[from].place != me.place {
                    Err(Refusal::NotTogether)
                } else if self.offers.get(item) != Some(&actor) || self.holder.get(item) != Some(from) {
                    Err(Refusal::NotOffered)
                } else {
                    Ok(())
                }
            }
            Action::ReadItem { item } if self.holder.get(item) != Some(&actor) => Err(Refusal::NotHeld),
            Action::ReadItem { .. } => Ok(()),
        }
    }

    pub fn apply(&mut self, actor: PersonId, action: Action) -> Result<EventId, Refusal> {
        self.check(actor, &action)?;
        let (now, here) = (self.now, self.people[&actor].place);
        Ok(match action {
            Action::TakeOfferedItem { item, from } => {
                self.offers.remove(&item);
                self.holder.insert(item, actor);
                let cause =
                    self.last(|k| matches!(k, EventKind::LetterOffered { item: i, .. } if *i == item));
                let kind = EventKind::ItemGiven {
                    item,
                    from,
                    to: actor,
                };
                self.record(now, here, kind, &[from, actor], &cause, &[from, actor])
            }
            Action::DeclineOffer { item, from } => {
                self.offers.remove(&item);
                let cause =
                    self.last(|k| matches!(k, EventKind::LetterOffered { item: i, .. } if *i == item));
                let kind = EventKind::LetterDeclined { item, by: actor };
                self.record(now, here, kind, &[actor, from], &cause, &[from, actor])
            }
            Action::ReadItem { item } => {
                let cause = self.last(|k| matches!(k, EventKind::ItemGiven { item: i, .. } if *i == item));
                self.record(
                    now,
                    here,
                    EventKind::LetterRead { item, by: actor },
                    &[actor],
                    &cause,
                    &[actor],
                )
            }
        })
    }

    fn last(&self, want: impl Fn(&EventKind) -> bool) -> Vec<EventId> {
        self.history
            .iter()
            .rev()
            .find(|e| want(&e.kind))
            .map(|e| e.id)
            .into_iter()
            .collect()
    }

    /// Moves the clock forward. Scheduled happenings belong here, in time order.
    pub fn advance(&mut self, minutes: u32) {
        self.now = self.now.plus_minutes(minutes as i64);
    }

    pub fn monthly_income(&self) -> Money {
        self.income.values().copied().sum()
    }
    pub fn votes(&self, stance: Stance) -> usize {
        self.council.values().filter(|s| **s == stance).count()
    }
    /// What this person knows, oldest first. The Journal shows nothing else.
    pub fn known_to(&self, who: PersonId) -> impl Iterator<Item = &Event> {
        self.history.iter().filter(move |e| e.known_by.contains(&who))
    }
}
