//! The authoritative world. Every change goes through [`World::apply`] (a person acts) or [`World::advance`]
//! (time passes, and scheduled happenings run in time order). Each subject lives in a module under `world/`.
pub mod council;
pub mod dialogue;
pub mod economy;
pub mod electors;
pub mod journal;
pub mod promises;
pub mod residents;
pub mod schedule;
pub mod succession;
pub mod toll;

use crate::action::{Action, Refusal};
use crate::geo::{Spot, travel_minutes};
use crate::ids::{item, person, person::*, place};
use crate::rng::Stream;
use crate::{Event, EventId, EventKind, ItemId, Money, PersonId, PlaceId, Time};
use council::VOTES_NEEDED;
use dialogue::Flag;
use economy::{Grain, Ledger};
use electors::{ELECTORS, Office};
use promises::{Promise, PromiseId};
use schedule::Happening;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use succession::{Charter, Decision, DecisionId, Phase};
use toll::{Claim, TollCase};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stance {
    Supports,
    Undecided,
    Opposes,
}

/// What a resident does for a living. Principals have their own trade too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trade {
    Noble,
    Clerk,
    Carter,
    Miller,
    Tollkeeper,
    Tenant,
    Labourer,
    Weaver,
    Servant,
    Guard,
    Priest,
    Merchant,
    Mason,
    Ferryman,
    Child,
    Herald,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub born: i32,
    pub alive: bool,
    pub trade: Trade,
    pub home: Spot,
    pub work: Spot,
    /// Working hours as whole hours, start inclusive, end exclusive.
    pub hours: (u32, u32),
    /// Where they go between 17:00 and 21:00, if not home.
    pub evening: Option<Spot>,
    /// Opinion of the head of House Vale, -100 to 100.
    pub opinion: i32,
    /// Household number. Households are simulated together.
    pub house: u32,
    pub spouse: Option<PersonId>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    pub now: Time,
    /// The person the player controls. Edric until his death, then Hugh Vale.
    pub player: PersonId,
    pub player_spot: Spot,
    pub warden: Option<PersonId>,
    pub council_done: bool,
    pub attempt: u8,
    /// The next sitting of the council.
    pub vote_at: Time,
    pub influence: i32,
    pub rival_influence: i32,
    pub treasury: Money,
    pub ledger: Ledger,
    pub tolls_active: bool,
    /// Whether the diversion from the toll booth is still running.
    pub skimmed: bool,
    pub last_enacted: Option<EventId>,
    /// Monthly net receipts of each holding, before the household upkeep.
    pub income: BTreeMap<PlaceId, Money>,
    pub grain: Grain,
    pub people: BTreeMap<PersonId, Person>,
    /// The seven electors and where each now stands on Edric's candidacy.
    pub council: BTreeMap<PersonId, Stance>,
    pub holder: BTreeMap<ItemId, PersonId>,
    /// Items held out to someone right now.
    pub offers: BTreeMap<ItemId, PersonId>,
    pub toll: TollCase,
    pub promises: BTreeMap<PromiseId, Promise>,
    pub proxies: BTreeMap<PersonId, PersonId>,
    pub flags: BTreeSet<Flag>,
    pub decisions: BTreeMap<DecisionId, Decision>,
    pub owner: BTreeMap<PlaceId, PersonId>,
    pub charter: Charter,
    pub ending: Option<succession::Ending>,
    pub census: Stream,
    #[serde(with = "pairs")]
    pub schedule: BTreeMap<(Time, u32), Happening>,
    pub seq: u32,
    pub next_promise: u16,
    pub next_decision: u16,
    pub history: Vec<Event>,
}

impl World {
    pub fn new(seed: u64) -> Self {
        let cm = place::CROWNMARKET;
        let mut people = residents::principals();
        let census = residents::generate(seed, &mut people);
        let mut w = World {
            seed,
            now: Time::at(1462, 10, 14, 15, 30),
            player: EDRIC,
            player_spot: Spot::Arcade,
            warden: None,
            council_done: false,
            attempt: 0,
            vote_at: Time::at(1462, 10, 17, 12, 0),
            influence: 68,
            rival_influence: 60,
            treasury: Money(0),
            ledger: Ledger::default(),
            tolls_active: false,
            skimmed: true,
            last_enacted: None,
            income: BTreeMap::from([
                (cm, Money::gold(34)),
                (place::VALE_KEEP, Money::gold(8)),
                (place::HERON_BRIDGE, Money(0)),
                (place::GOLDACRE, Money::gold(27)),
                (place::OAKWOOD, Money::gold(17)),
            ]),
            grain: Grain {
                stock: 600,
                reserve: 0,
            },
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
                (item::SEALED_ORDER, ELINOR),
                (item::GUILD_REGISTER, CLERK),
            ]),
            offers: BTreeMap::new(),
            toll: TollCase::default(),
            promises: BTreeMap::new(),
            proxies: BTreeMap::new(),
            flags: BTreeSet::new(),
            decisions: BTreeMap::new(),
            owner: place::ALL.iter().map(|p| (*p, EDRIC)).collect(),
            charter: Charter::default(),
            ending: None,
            census,
            schedule: BTreeMap::new(),
            seq: 0,
            next_promise: 1,
            next_decision: 1,
            history: Vec::new(),
        };
        economy::open(&mut w);
        let day = |d, h| Time::at(1462, 10, d, h, 0);
        let family = [EDRIC, YSABEL, MAUD, ELINOR, HUGH_VALE];
        let funeral = EventKind::Funeral { of: ALDREN };
        let f = w.push_quiet(day(9, 10), place::VALE_KEEP, funeral, &[ALDREN], &[], &family);
        let demand = EventKind::DemandMade { by: BERAN };
        w.push_quiet(day(12, 16), cm, demand, &[BERAN, EDRIC], &[f], &[BERAN, EDRIC]);
        let called = EventKind::VoteCalled { at: w.vote_at };
        let mut council: Vec<PersonId> = ELECTORS.to_vec();
        council.push(EDRIC);
        council.push(HERALD);
        w.push_quiet(day(13, 9), cm, called, &[HERALD], &[f], &council);
        let now = w.now;
        let offer = EventKind::LetterOffered {
            item: item::YSABEL_LETTER,
            to: EDRIC,
        };
        w.push_quiet(now, cm, offer, &[YSABEL], &[], &[YSABEL, EDRIC]);
        w.offers.insert(item::YSABEL_LETTER, EDRIC);
        schedule::start(&mut w);
        w
    }

    /// Records an event that is already part of the opening history. Nobody reacts to it.
    fn push_quiet(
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

    /// Appends an event at the place of its first actor and lets everyone it reaches react.
    pub(crate) fn record(
        &mut self,
        kind: EventKind,
        actors: &[PersonId],
        causes: &[EventId],
        known_by: &[PersonId],
    ) -> EventId {
        let place = self.event_place(actors);
        self.record_in(place, kind, actors, causes, known_by)
    }

    /// Records an event at a given holding, for events whose place is not one of the actors' places.
    pub(crate) fn record_in(
        &mut self,
        place: PlaceId,
        kind: EventKind,
        actors: &[PersonId],
        causes: &[EventId],
        known_by: &[PersonId],
    ) -> EventId {
        let at = self.now;
        let mut known: BTreeSet<PersonId> = known_by.iter().copied().collect();
        known.extend(actors.iter().copied());
        let public = kind.is_public();
        if public {
            known.extend(self.present_at(place));
        }
        let id = self.push_quiet(at, place, kind.clone(), actors, causes, &[]);
        self.history[id.0 as usize].known_by = known.clone();
        if public {
            for who in dialogue::news_recipients() {
                if !known.contains(&who) && self.people[&who].alive {
                    let delay = crate::geo::news_minutes(place, self.people[&who].home.place());
                    self.schedule_at(at.plus_minutes(delay), Happening::News { event: id, to: who });
                }
            }
        }
        if !matches!(kind, EventKind::MindChanged { .. }) {
            for who in known {
                self.react(who, id);
            }
        }
        id
    }

    fn event_place(&self, actors: &[PersonId]) -> PlaceId {
        actors
            .first()
            .map(|p| self.locate(*p).place())
            .unwrap_or(place::CROWNMARKET)
    }

    /// Someone learns of an event. Electors reconsider their vote, and the miller's complaint reaches Maud.
    pub(crate) fn learn(&mut self, who: PersonId, event: EventId) {
        let known = &mut self.history[event.0 as usize].known_by;
        if !known.insert(who) {
            return;
        }
        self.react(who, event);
    }

    fn react(&mut self, who: PersonId, event: EventId) {
        if ELECTORS.contains(&who) {
            electors::reconsider(self, who, event);
        }
        if who == MAUD {
            promises::revisit_grain(self, event);
        }
    }

    /// Where someone is right now. Principals' whereabouts follow their routines, the player's are stored.
    pub fn locate(&self, p: PersonId) -> Spot {
        if p == self.player {
            self.player_spot
        } else {
            residents::routine(&self.people[&p], self.now)
        }
    }

    pub fn present_at(&self, holding: PlaceId) -> Vec<PersonId> {
        self.people
            .iter()
            .filter(|(id, person)| {
                person.alive && **id != self.player && self.locate(**id).place() == holding
            })
            .map(|(id, _)| *id)
            .chain(
                (self.player_spot.place() == holding && self.people[&self.player].alive)
                    .then_some(self.player),
            )
            .collect()
    }

    /// Whether `actor` may do this now. The interface calls it too, to enable controls and explain why not.
    pub fn check(&self, actor: PersonId, action: &Action) -> Result<(), Refusal> {
        let me = self.people.get(&actor).ok_or(Refusal::Dead)?;
        if !me.alive {
            return Err(Refusal::Dead);
        }
        if self.ending.is_some() {
            return Err(Refusal::Requires("The campaign has ended."));
        }
        use Action::*;
        match action {
            TakeOfferedItem { .. } | DeclineOffer { .. } | ReadItem { .. } => {
                self.check_letter(actor, action)
            }
            Travel { .. } | WaitUntil { .. } => self.check_move(actor, action),
            Talk { .. } | Persuade { .. } => dialogue::check(self, actor, action),
            Obtain { .. } | Inspect { .. } | Compare { .. } | Present { .. } | Conceal { .. } => {
                toll::check(self, actor, action)
            }
            Accuse { .. } | Respond { .. } => toll::check(self, actor, action),
            Address { .. } => council::check(self, actor, action),
            EnactTolls { .. } | Endow { .. } => economy::check(self, actor, action),
            Promise { .. } => promises::check(self, actor, action),
            GiveProxy { .. } | Appoint { .. } => electors::check(self, actor, action),
            AdvanceTo { .. } | Decide { .. } | ArrangeMarriage { .. } | SettleCharter { .. } => {
                succession::check(self, actor, action)
            }
        }
    }

    /// Minutes the action takes. The interface shows this before the player confirms.
    pub fn cost(&self, actor: PersonId, action: &Action) -> i64 {
        use Action::*;
        match action {
            Travel { to } => travel_minutes(self.locate(actor), *to),
            WaitUntil { at } => (at.0 - self.now.0).max(0),
            Talk { .. } => 15,
            Persuade { .. } => 20,
            Obtain { .. } => 10,
            Inspect { .. } => 30,
            Compare { .. } => 10,
            Present { .. } | Conceal { .. } => 5,
            Accuse { .. } | Respond { .. } => 10,
            Address { .. } => 0,
            Promise { .. } => 10,
            Endow { .. } => 60,
            EnactTolls { .. } => 30,
            AdvanceTo { to } => (to.time().0 - self.now.0).max(0),
            ArrangeMarriage { .. } => 60,
            SettleCharter { .. } => 30,
            TakeOfferedItem { .. }
            | DeclineOffer { .. }
            | ReadItem { .. }
            | GiveProxy { .. }
            | Appoint { .. } => 0,
            Decide { .. } => 0,
        }
    }

    /// Validates, spends the time the action takes, then performs it. Returns the event it left.
    /// If the clock moving on makes the action impossible, time still passes and the refusal says why.
    pub fn apply(&mut self, actor: PersonId, action: Action) -> Result<EventId, Refusal> {
        self.check(actor, &action)?;
        let cost = self.cost(actor, &action);
        if cost > 0 {
            let until = self.now.plus_minutes(cost);
            self.run_until(until);
            // Waiting moves the clock to the very time the action names, and advancing to a milestone may end the
            // actor's life (Edric's death), so neither is checked again.
            if !matches!(action, Action::AdvanceTo { .. } | Action::WaitUntil { .. }) {
                self.check(actor, &action)?;
            }
        }
        Ok(self.perform(actor, action))
    }

    fn perform(&mut self, actor: PersonId, action: Action) -> EventId {
        use Action::*;
        match action {
            TakeOfferedItem { .. } | DeclineOffer { .. } | ReadItem { .. } => {
                self.perform_letter(actor, action)
            }
            Travel { to } => {
                self.player_spot = to;
                self.record(EventKind::Travelled { to }, &[actor], &[], &[actor])
            }
            WaitUntil { at } => self.record(EventKind::Waited { until: at }, &[actor], &[], &[actor]),
            Talk { .. } | Persuade { .. } => dialogue::perform(self, actor, action),
            Obtain { .. }
            | Inspect { .. }
            | Compare { .. }
            | Present { .. }
            | Conceal { .. }
            | Accuse { .. }
            | Respond { .. } => toll::perform(self, actor, action),
            Address { .. } => council::perform(self, actor, action),
            EnactTolls { .. } | Endow { .. } => economy::perform(self, actor, action),
            Promise { .. } => promises::perform(self, actor, action),
            GiveProxy { .. } | Appoint { .. } => electors::perform(self, actor, action),
            AdvanceTo { .. } | Decide { .. } | ArrangeMarriage { .. } | SettleCharter { .. } => {
                succession::perform(self, actor, action)
            }
        }
    }

    fn check_move(&self, actor: PersonId, action: &Action) -> Result<(), Refusal> {
        match action {
            Action::WaitUntil { at } if *at <= self.now => {
                Err(Refusal::Requires("That hour has already passed."))
            }
            _ => {
                let _ = actor;
                Ok(())
            }
        }
    }

    fn check_letter(&self, actor: PersonId, action: &Action) -> Result<(), Refusal> {
        match action {
            Action::TakeOfferedItem { item, from } | Action::DeclineOffer { item, from } => {
                if self.locate(*from) != self.locate(actor) {
                    Err(Refusal::NotTogether)
                } else if self.offers.get(item) != Some(&actor) || self.holder.get(item) != Some(from) {
                    Err(Refusal::NotOffered)
                } else {
                    Ok(())
                }
            }
            Action::ReadItem { item } if self.holder.get(item) != Some(&actor) => Err(Refusal::NotHeld),
            _ => Ok(()),
        }
    }

    fn perform_letter(&mut self, actor: PersonId, action: Action) -> EventId {
        match action {
            Action::TakeOfferedItem { item, from } => {
                self.offers.remove(&item);
                self.holder.insert(item, actor);
                let cause = self.last_offer(item);
                let kind = EventKind::ItemGiven {
                    item,
                    from,
                    to: actor,
                };
                self.record(kind, &[from, actor], &cause, &[from, actor])
            }
            Action::DeclineOffer { item, from } => {
                self.offers.remove(&item);
                let cause = self.last_offer(item);
                let kind = EventKind::LetterDeclined { item, by: actor };
                self.record(kind, &[actor, from], &cause, &[from, actor])
            }
            Action::ReadItem { item } => {
                let cause = self.last(|k| matches!(k, EventKind::ItemGiven { item: i, .. } if *i == item));
                self.record(
                    EventKind::LetterRead { item, by: actor },
                    &[actor],
                    &cause,
                    &[actor],
                )
            }
            _ => unreachable!("perform_letter only takes letter actions"),
        }
    }

    fn last_offer(&self, item: ItemId) -> Vec<EventId> {
        self.last(|k| matches!(k, EventKind::LetterOffered { item: i, .. } if *i == item))
    }

    pub(crate) fn last(&self, want: impl Fn(&EventKind) -> bool) -> Vec<EventId> {
        self.history
            .iter()
            .rev()
            .find(|e| want(&e.kind))
            .map(|e| e.id)
            .into_iter()
            .collect()
    }

    /// Moves the clock forward. Scheduled happenings run in time order, so the result does not depend
    /// on how a span of minutes is divided between calls.
    pub fn advance(&mut self, minutes: u32) {
        let until = self.now.plus_minutes(minutes as i64);
        self.run_until(until);
    }

    pub fn phase(&self) -> Phase {
        succession::phase(self)
    }

    pub fn treasury(&self) -> Money {
        self.treasury
    }

    pub fn monthly_income(&self) -> Money {
        self.income.values().copied().sum()
    }

    pub fn votes(&self, stance: Stance) -> usize {
        self.council.values().filter(|s| **s == stance).count()
    }

    pub fn claim(&self, subject: toll::Subject) -> Claim {
        self.toll.claim(subject)
    }

    /// What this person knows, oldest first. The Journal shows nothing else.
    pub fn known_to(&self, who: PersonId) -> impl Iterator<Item = &Event> {
        self.history.iter().filter(move |e| e.known_by.contains(&who))
    }

    pub fn knows(&self, who: PersonId, pred: impl Fn(&EventKind) -> bool) -> bool {
        self.known_to(who).any(|e| pred(&e.kind))
    }

    pub fn residents(&self) -> impl Iterator<Item = (&PersonId, &Person)> {
        self.people
            .iter()
            .filter(|(id, _)| id.0 >= person::FIRST_RESIDENT)
    }

    /// Whether the vote has a majority of four of seven yet.
    pub fn has_majority(&self, candidate: electors::Candidate) -> bool {
        council::tally(self, candidate) >= VOTES_NEEDED
    }

    pub fn office_holder(&self, office: Office) -> Option<PersonId> {
        electors::office_holder(self, office)
    }
}

/// Maps whose keys are not strings are saved as lists of pairs, because JSON object keys must be strings.
mod pairs {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<K, V, S>(map: &BTreeMap<K, V>, serializer: S) -> Result<S::Ok, S::Error>
    where
        K: Serialize + Ord,
        V: Serialize,
        S: Serializer,
    {
        serializer.collect_seq(map.iter())
    }

    pub fn deserialize<'de, K, V, D>(deserializer: D) -> Result<BTreeMap<K, V>, D::Error>
    where
        K: Deserialize<'de> + Ord,
        V: Deserialize<'de>,
        D: Deserializer<'de>,
    {
        Ok(Vec::<(K, V)>::deserialize(deserializer)?.into_iter().collect())
    }
}
