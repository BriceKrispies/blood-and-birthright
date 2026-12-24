//! The authoritative world. Every change goes through [`World::apply`] (a person acts) or [`World::advance`]
//! (time passes, and scheduled happenings run in time order). Each subject lives in a module under `world/`.
pub mod charter;
pub mod chronicle;
pub mod council;
pub mod dialogue;
pub mod dispute;
pub mod economy;
pub mod electors;
pub mod journal;
mod lines;
pub mod options;
pub mod outlook;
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

/// How someone is spoken of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pronoun {
    #[default]
    He,
    She,
    They,
}

impl Pronoun {
    pub fn subject(self) -> &'static str {
        match self {
            Pronoun::He => "he",
            Pronoun::She => "she",
            Pronoun::They => "they",
        }
    }
    pub fn object(self) -> &'static str {
        match self {
            Pronoun::He => "him",
            Pronoun::She => "her",
            Pronoun::They => "them",
        }
    }
    pub fn possessive(self) -> &'static str {
        match self {
            Pronoun::He => "his",
            Pronoun::She => "her",
            Pronoun::They => "their",
        }
    }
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
    #[serde(default)]
    pub pronoun: Pronoun,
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
    /// The declared, public stance of each of the seven electors. Their private leaning is [`World::leaning`].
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
    pub households: BTreeMap<u32, residents::Household>,
    /// What was said in the chamber that each elector in the room still weighs.
    pub regard: BTreeMap<PersonId, Vec<electors::Reason>>,
    /// The sitting in progress, if the player is playing one.
    pub session: Option<council::Session>,
    /// People who have come at the house's asking, where to, and until when.
    pub audiences: BTreeMap<PersonId, (Spot, Time)>,
    pub rival_order: Stream,
}

impl World {
    pub fn new(seed: u64) -> Self {
        let cm = place::CROWNMARKET;
        let mut people = residents::principals();
        let census = residents::generate(seed, &mut people);
        let households = residents::households(seed, &people);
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
            council: BTreeMap::new(),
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
            households,
            regard: BTreeMap::new(),
            session: None,
            audiences: BTreeMap::new(),
            rival_order: Stream::new(seed, "rival"),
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
        let called = w.push_quiet(day(13, 9), cm, called, &[HERALD], &[f], &council);
        // Where the seven stand on the day follows from who they are, and the town already talks of it.
        for who in ELECTORS {
            let verdict = electors::judge(&w, who);
            let to = verdict.leaning();
            w.council.insert(who, to);
            let because = verdict.chief_reason().to_string();
            w.push_quiet(
                day(13, 10),
                cm,
                EventKind::MindChanged { who, to, because },
                &[who],
                &[called],
                &council,
            );
        }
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

    /// Records something only those named know of. Nobody reacts and no news travels.
    pub(crate) fn record_quietly(
        &mut self,
        place: PlaceId,
        kind: EventKind,
        actors: &[PersonId],
        causes: &[EventId],
        known_by: &[PersonId],
    ) -> EventId {
        let now = self.now;
        self.push_quiet(now, place, kind, actors, causes, known_by)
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
            let mut recipients = dialogue::news_recipients();
            recipients.push(self.player);
            recipients.sort();
            recipients.dedup();
            for who in recipients {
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

    pub(crate) fn react(&mut self, who: PersonId, event: EventId) {
        // A family member takes a public charge against Aldren to heart when it reaches them.
        let slandered = matches!(
            self.history[event.0 as usize].kind,
            EventKind::Accused {
                by,
                subject: toll::Subject::Aldren,
            } if by != BERAN
        );
        if slandered
            && (who == MAUD || who == YSABEL)
            && let Some(p) = self.people.get_mut(&who)
        {
            p.opinion = (p.opinion - 20).max(-100);
        }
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
            return self.player_spot;
        }
        if let Some((spot, until)) = self.audiences.get(&p)
            && *until > self.now
        {
            return *spot;
        }
        if let Some(spot) = self.held_by_a_matter(p)
            && self.people[&p].alive
        {
            return spot;
        }
        if let Some(spot) = self.held_by_the_bridge(p)
            && self.people[&p].alive
        {
            return spot;
        }
        let person = &self.people[&p];
        // On the morning of the vote the electors come to the chamber. Lady Maud does not ride to town.
        if !self.council_done
            && p != MAUD
            && ELECTORS.contains(&p)
            && self.now.date() == self.vote_at.date()
            && (10..14).contains(&self.now.hour())
        {
            return Spot::CouncilChamber;
        }
        residents::routine(person, self.now)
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
            Talk { .. } | Persuade { .. } | SendMessenger { .. } => dialogue::check(self, actor, action),
            Obtain { .. } | Inspect { .. } | Compare { .. } | Present { .. } | Conceal { .. } => {
                toll::check(self, actor, action)
            }
            Accuse { .. } | Respond { .. } => toll::check(self, actor, action),
            Council { .. } => council::check(self, actor, action),
            EnactTolls { .. } | Endow { .. } => economy::check(self, actor, action),
            Promise { .. } => promises::check(self, actor, action),
            GiveProxy { .. } | Appoint { .. } => electors::check(self, actor, action),
            AdvanceTo { .. } | Decide { .. } | ArrangeMarriage { .. } => {
                succession::check(self, actor, action)
            }
            Negotiate { .. } | SettleCharter { .. } => charter::check(self, actor, action),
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
            Council { .. } | SendMessenger { .. } => 0,
            Promise { .. } => 10,
            Endow { .. } => 60,
            EnactTolls { .. } => 30,
            AdvanceTo { to } => (to.time().0 - self.now.0).max(0),
            ArrangeMarriage { .. } => 60,
            Negotiate { .. } | SettleCharter { .. } => 30,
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
        // Leaving the table, or letting time run, finishes a sitting without the house's further say.
        if matches!(
            action,
            Action::Travel { .. } | Action::WaitUntil { .. } | Action::AdvanceTo { .. }
        ) {
            council::conclude(self);
        }
        let cost = self.cost(actor, &action);
        if cost > 0 {
            let until = self.now.plus_minutes(cost);
            if matches!(action, Action::WaitUntil { .. }) {
                self.wait_until(until);
            } else {
                self.run_until(until);
            }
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
            WaitUntil { .. } => self.record(EventKind::Waited { until: self.now }, &[actor], &[], &[actor]),
            Talk { .. } | Persuade { .. } | SendMessenger { .. } => dialogue::perform(self, actor, action),
            Obtain { .. }
            | Inspect { .. }
            | Compare { .. }
            | Present { .. }
            | Conceal { .. }
            | Accuse { .. }
            | Respond { .. } => toll::perform(self, actor, action),
            Council { .. } => council::perform(self, actor, action),
            EnactTolls { .. } | Endow { .. } => economy::perform(self, actor, action),
            Promise { .. } => promises::perform(self, actor, action),
            GiveProxy { .. } | Appoint { .. } => electors::perform(self, actor, action),
            AdvanceTo { .. } | Decide { .. } | ArrangeMarriage { .. } => {
                succession::perform(self, actor, action)
            }
            Negotiate { .. } | SettleCharter { .. } => charter::perform(self, actor, action),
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
            Action::ReadItem { item } if *item != item::YSABEL_LETTER => {
                Err(Refusal::Requires("Look it over closely instead."))
            }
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
