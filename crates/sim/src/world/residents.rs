//! Persistent people: the authored principal cast and about two hundred residents generated from the seed.
//! Residents have homes, work, hours and an evening place, so their whereabouts follow from the time of day.
use super::electors::Office;
use super::{Person, Pronoun, Trade, World};
use crate::geo::{Spot, home_spot};
use crate::ids::{person, place};
use crate::rng::Stream;
use crate::{EventId, EventKind, PersonId, PlaceId, Time};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const RESIDENTS: usize = 200;

const FIRST: [&str; 24] = [
    "Agata", "Bram", "Cecily", "Dunstan", "Elka", "Fenn", "Gisela", "Hob", "Isolde", "Jory", "Kit", "Lenna",
    "Merrit", "Nell", "Osric", "Pell", "Quill", "Rosamund", "Sander", "Tamsin", "Ulric", "Vesna", "Wat",
    "Yvette",
];
const LAST: [&str; 20] = [
    "Ashby", "Brisk", "Coombe", "Dunning", "Easel", "Fairlee", "Gorse", "Hallam", "Ivory", "Joyce", "Kell",
    "Lowe", "Marl", "Nettle", "Orme", "Pike", "Quarry", "Reeve", "Stoke", "Tallow",
];

/// A stretch of the day with one whereabouts, as the public knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Band {
    pub from: u32,
    pub to: u32,
    pub spot: Spot,
}

/// The fully authored principal cast, with the opening standing of each person toward the head of House Vale.
pub fn principals() -> BTreeMap<PersonId, Person> {
    use Spot::*;
    use Trade::*;
    use person::*;
    type Row = (
        PersonId,
        &'static str,
        i32,
        Trade,
        Spot,
        Spot,
        (u32, u32),
        Option<Spot>,
        i32,
        u32,
    );
    let rows: [Row; 17] = [
        (
            EDRIC,
            "Lord Edric Vale",
            1430,
            Noble,
            Keep,
            Guildhall,
            (8, 17),
            None,
            0,
            1,
        ),
        (
            YSABEL,
            "Lady Ysabel Vale",
            1433,
            Noble,
            Keep,
            Arcade,
            (8, 18),
            None,
            62,
            1,
        ),
        (
            MAUD,
            "Lady Maud Vale",
            1404,
            Noble,
            Keep,
            Keep,
            (8, 17),
            None,
            12,
            1,
        ),
        (
            ALDREN,
            "Lord Aldren Vale",
            1399,
            Noble,
            Keep,
            Keep,
            (8, 17),
            None,
            0,
            1,
        ),
        (
            ELINOR,
            "Lady Elinor Vale",
            1432,
            Noble,
            Keep,
            Keep,
            (8, 17),
            None,
            55,
            1,
        ),
        (
            HUGH_VALE,
            "Hugh Vale",
            1453,
            Child,
            Keep,
            Keep,
            (0, 0),
            None,
            70,
            1,
        ),
        (
            BERAN,
            "Lord Beran Holt",
            1414,
            Noble,
            Lanes,
            Guildhall,
            (8, 17),
            None,
            12,
            2,
        ),
        (
            ROLF,
            "Lord Rolf",
            1408,
            Noble,
            Lanes,
            CouncilChamber,
            (9, 16),
            None,
            -45,
            3,
        ),
        (
            AGNES,
            "Lady Agnes",
            1423,
            Clerk,
            Lanes,
            Guildhall,
            (8, 17),
            None,
            -20,
            4,
        ),
        (
            OREN,
            "Bishop Oren",
            1401,
            Priest,
            Cathedral,
            Cathedral,
            (6, 12),
            None,
            30,
            5,
        ),
        (
            SIR_HUGH,
            "Sir Hugh",
            1402,
            Noble,
            Lanes,
            Guildhall,
            (8, 16),
            None,
            48,
            6,
        ),
        (
            FERRYMAN,
            "The ferryman",
            1406,
            Ferryman,
            Cottages,
            FerryLanding,
            (6, 18),
            None,
            0,
            7,
        ),
        (
            MASON,
            "The mason",
            1417,
            Mason,
            Village,
            TimberYard,
            (7, 17),
            Some(Chapel),
            0,
            8,
        ),
        (
            HERALD,
            "The herald",
            1425,
            Herald,
            Lanes,
            Market,
            (8, 17),
            None,
            0,
            9,
        ),
        (
            CLERK,
            "Master Wenlow",
            1420,
            Clerk,
            Lanes,
            Guildhall,
            (8, 17),
            None,
            0,
            10,
        ),
        (
            PIERS,
            "Master Piers Holt",
            1436,
            Merchant,
            Lanes,
            Tollhouse,
            (8, 17),
            None,
            -10,
            2,
        ),
        (
            MILLER,
            "Wat Brand",
            1418,
            Miller,
            Lanes,
            Mill,
            (6, 17),
            None,
            0,
            11,
        ),
    ];
    rows.into_iter()
        .map(
            |(id, name, born, trade, home, work, hours, evening, opinion, house)| {
                let spouse = match id {
                    EDRIC => Some(ELINOR),
                    ELINOR => Some(EDRIC),
                    _ => None,
                };
                let pronoun = match id {
                    YSABEL | MAUD | ELINOR | AGNES => Pronoun::She,
                    _ => Pronoun::He,
                };
                let person = Person {
                    pronoun,
                    name: name.into(),
                    born,
                    alive: id != ALDREN,
                    trade,
                    home,
                    work,
                    hours,
                    evening,
                    opinion,
                    house,
                    spouse,
                };
                (id, person)
            },
        )
        .collect()
}

/// Where someone with these hours and places is at this moment.
pub fn routine(p: &Person, now: Time) -> Spot {
    let hour = now.hour();
    if p.alive && hour >= p.hours.0 && hour < p.hours.1 {
        return p.work;
    }
    match p.evening {
        Some(spot) if (17..21).contains(&hour) => spot,
        _ => p.home,
    }
}

fn holding_for(rng: &mut Stream) -> PlaceId {
    match rng.below(100) {
        0..=39 => place::CROWNMARKET,
        40..=44 => place::VALE_KEEP,
        45..=64 => place::HERON_BRIDGE,
        65..=84 => place::GOLDACRE,
        _ => place::OAKWOOD,
    }
}

type Occupation = (Trade, Spot, (u32, u32), Option<Spot>);

fn occupation(holding: PlaceId, rng: &mut Stream) -> Occupation {
    use Spot::*;
    use Trade::*;
    match holding {
        place::CROWNMARKET => match rng.below(6) {
            0 => (Carter, Market, (6, 17), None),
            1 => (Merchant, Market, (7, 18), None),
            2 => (Clerk, Guildhall, (8, 17), None),
            3 => (Weaver, Lanes, (7, 17), None),
            4 => (Labourer, Mill, (6, 17), None),
            _ => (Guard, Market, (6, 18), None),
        },
        place::VALE_KEEP => (Servant, Keep, (6, 18), None),
        place::HERON_BRIDGE => match rng.below(3) {
            0 => (Tollkeeper, Tollhouse, (6, 18), None),
            1 => (Labourer, Crossing, (6, 17), None),
            _ => (Carter, Crossing, (6, 17), None),
        },
        place::GOLDACRE => match rng.below(3) {
            0 => (Tenant, Farms, (5, 17), None),
            1 => (Carter, GrainStores, (6, 17), None),
            _ => (Labourer, GrainStores, (6, 17), None),
        },
        _ => match rng.below(3) {
            0 => (Tenant, Village, (5, 17), None),
            1 => (Mason, TimberYard, (7, 17), Some(Chapel)),
            _ => (Weaver, Village, (7, 17), None),
        },
    }
}

/// Generates the residents in households. Returns the stream that later draws on for deaths.
pub(crate) fn generate(seed: u64, people: &mut BTreeMap<PersonId, Person>) -> Stream {
    const FIRST_NAMES: usize = FIRST.len();
    let mut rng = Stream::new(seed, "residents");
    let census = Stream::new(seed, "census");
    let mut names = BTreeSet::new();
    let mut next = person::FIRST_RESIDENT;
    let mut house = 100u32;
    let mut made = 0usize;
    while made < RESIDENTS {
        house += 1;
        let holding = holding_for(&mut rng);
        let head_age = 22 + rng.below(38) as i32;
        let mut members = vec![(head_age, false)];
        if rng.below(10) < 6 {
            members.push((head_age + rng.below(7) as i32 - 3, false));
        }
        for _ in 0..rng.below(4) {
            members.push((1 + rng.below(15) as i32, true));
        }
        let head = PersonId(next);
        for (index, (age, child)) in members.into_iter().enumerate() {
            if made == RESIDENTS {
                break;
            }
            let (trade, work, hours, evening) = if child {
                (Trade::Child, home_spot(holding), (0, 0), None)
            } else {
                occupation(holding, &mut rng)
            };
            let name = loop {
                let candidate = format!(
                    "{} {}",
                    FIRST[rng.below(FIRST_NAMES as u32) as usize],
                    LAST[rng.below(LAST.len() as u32) as usize]
                );
                if names.insert(candidate.clone()) {
                    break candidate;
                }
            };
            let id = PersonId(next);
            let spouse = (index == 1 && !child).then_some(head);
            let first = name.split(' ').next().unwrap_or_default();
            let pronoun = pronoun_of(first);
            people.insert(
                id,
                Person {
                    pronoun,
                    name,
                    born: 1462 - age,
                    alive: true,
                    trade,
                    home: home_spot(holding),
                    work,
                    hours,
                    evening,
                    opinion: rng.below(81) as i32 - 30,
                    house,
                    spouse,
                },
            );
            if let Some(head_person) = spouse.and_then(|partner| people.get_mut(&partner)) {
                head_person.spouse = Some(id);
            }
            next += 1;
            made += 1;
        }
    }
    census
}

impl World {
    /// The public part of a person's day: where they can usually be found. Anyone in town can tell you this.
    pub fn whereabouts(&self, who: PersonId) -> Vec<Band> {
        let p = &self.people[&who];
        let (start, end) = p.hours;
        let evening = p.evening.unwrap_or(p.home);
        [
            Band {
                from: 0,
                to: start,
                spot: p.home,
            },
            Band {
                from: start,
                to: end,
                spot: p.work,
            },
            Band {
                from: end,
                to: 17,
                spot: p.home,
            },
            Band {
                from: 17,
                to: 21,
                spot: evening,
            },
            Band {
                from: 21,
                to: 24,
                spot: p.home,
            },
        ]
        .into_iter()
        .filter(|b| b.from < b.to)
        .collect()
    }
}

/// Once a year: residents age, children of fourteen take up work, and the old die by chance.
pub(crate) fn census(w: &mut World, year: i32) {
    mortality(w, year);
    let living: Vec<PersonId> = w
        .residents()
        .filter(|(_, p)| p.alive)
        .map(|(id, _)| *id)
        .collect();
    let mut deaths = 0u16;
    for id in living {
        let age = year - w.people[&id].born;
        if age == 14 && w.people[&id].trade == Trade::Child {
            let person = w.people.get_mut(&id).expect("the person was listed a moment ago");
            person.trade = Trade::Labourer;
            person.work = person.home;
            person.hours = (6, 17);
        }
        let risk = if age > 55 { (age - 55) as u32 * 4 } else { 0 };
        if w.census.below(100) < risk {
            if let Some(person) = w.people.get_mut(&id) {
                person.alive = false;
            }
            deaths += 1;
        }
    }
    births(w, year, deaths);
    let player = w.player;
    w.record(EventKind::Census { year, deaths }, &[], &[], &[player]);
}

fn pronoun_of(first: &str) -> Pronoun {
    match first {
        "Agata" | "Cecily" | "Elka" | "Gisela" | "Isolde" | "Lenna" | "Nell" | "Rosamund" | "Tamsin"
        | "Vesna" | "Yvette" => Pronoun::She,
        "Kit" | "Quill" | "Merrit" => Pronoun::They,
        _ => Pronoun::He,
    }
}

/// The principals who can die of age in the later years. A cared-for witness has better odds.
fn mortality(w: &mut World, year: i32) {
    use super::dialogue::Flag;
    use person::*;
    for who in [
        MAUD, BERAN, ROLF, AGNES, OREN, SIR_HUGH, FERRYMAN, MASON, HERALD, CLERK, MILLER,
    ] {
        let p = &w.people[&who];
        if !p.alive {
            continue;
        }
        let age = year - p.born;
        let mut risk = if age > 58 { (age - 58) as u32 } else { 0 };
        if who == FERRYMAN && w.flags.contains(&Flag::FerrymanPensioned) {
            risk /= 3;
        }
        if w.census.below(100) >= risk {
            continue;
        }
        if let Some(p) = w.people.get_mut(&who) {
            p.alive = false;
        }
        let place = w.people[&who].home.place();
        let player = w.player;
        w.record_in(place, EventKind::Death { of: who }, &[who], &[], &[player]);
        // What a dead witness held and never gave up is lost with them.
        let held: Vec<crate::ItemId> = w
            .holder
            .iter()
            .filter(|(_, h)| **h == who)
            .map(|(i, _)| *i)
            .collect();
        for object in held {
            // The guild does not lose its register with its clerk; the auditor, or failing her the Keep, takes it.
            if object == crate::ids::item::GUILD_REGISTER {
                let keeper = if w.people[&AGNES].alive { AGNES } else { ELINOR };
                w.holder.insert(object, keeper);
                continue;
            }
            w.holder.remove(&object);
            w.record_in(place, EventKind::ItemLost { item: object }, &[], &[], &[player]);
        }
    }
}

/// A child is born for each resident lost, into a living household, so the town stays the size it was.
fn births(w: &mut World, year: i32, count: u16) {
    let parents: Vec<PersonId> = w
        .residents()
        .filter(|(_, p)| p.alive && p.trade != Trade::Child && year - p.born < 40)
        .map(|(id, _)| *id)
        .collect();
    if parents.is_empty() {
        return;
    }
    let first_free = w
        .people
        .keys()
        .next_back()
        .map_or(person::FIRST_RESIDENT, |p| p.0 + 1);
    for next in (first_free..).take(usize::from(count)) {
        let parent = w.people[&parents[w.census.below(parents.len() as u32) as usize]].clone();
        let first = FIRST[w.census.below(FIRST.len() as u32) as usize];
        let surname = parent.name.split(' ').next_back().unwrap_or("Ashby");
        let child = Person {
            name: format!("{first} {surname}"),
            pronoun: pronoun_of(first),
            born: year,
            alive: true,
            trade: Trade::Child,
            work: parent.home,
            hours: (0, 0),
            evening: None,
            spouse: None,
            ..parent
        };
        w.people.insert(PersonId(next), child);
    }
}

/// What a household cannot do without.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Need {
    /// Cheap bread.
    Bread,
    /// An open road for their goods.
    Road,
    /// Building work.
    Work,
    /// Order and safety.
    Order,
}

/// A small thing a household holds to be true. It colours how they take the news.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Belief {
    /// The Vales keep their word.
    ValesKeepFaith,
    /// A road should be free to walk.
    FreeRoads,
    /// Old Aldren was an honest man.
    AldrenWasHonest,
    /// Great houses all help themselves.
    GreatOnesTake,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Household {
    pub need: Need,
    pub belief: Belief,
    /// How the household feels toward House Vale's doings, -100 to 100.
    pub mood: i32,
}

/// One household for every house number the residents have, with a need that follows from the head's work.
pub(crate) fn households(seed: u64, people: &BTreeMap<PersonId, Person>) -> BTreeMap<u32, Household> {
    let mut rng = Stream::new(seed, "households");
    let mut out = BTreeMap::new();
    for (id, p) in people {
        if id.0 < person::FIRST_RESIDENT || p.trade == Trade::Child {
            continue;
        }
        out.entry(p.house).or_insert_with(|| {
            let need = match p.trade {
                Trade::Carter | Trade::Merchant | Trade::Weaver => Need::Road,
                Trade::Mason => Need::Work,
                Trade::Guard | Trade::Clerk | Trade::Tollkeeper => Need::Order,
                _ => Need::Bread,
            };
            let belief = [
                Belief::ValesKeepFaith,
                Belief::FreeRoads,
                Belief::AldrenWasHonest,
                Belief::GreatOnesTake,
            ][rng.below(4) as usize];
            Household {
                need,
                belief,
                mood: rng.below(21) as i32 - 10,
            }
        });
    }
    out
}

/// Something the households react to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    Tolls { honest: bool },
    Famine,
    Reserve,
    Election,
    Scandal,
}

fn reaction(w: &World, h: &Household, holding: PlaceId, trigger: Trigger) -> i32 {
    use Belief::*;
    match trigger {
        Trigger::Tolls { honest } => {
            let need = match h.need {
                Need::Road => -20,
                Need::Bread => -8,
                Need::Work => 6,
                Need::Order => 4,
            };
            let belief = match h.belief {
                FreeRoads => -10,
                GreatOnesTake if !honest => -10,
                ValesKeepFaith if honest => 8,
                _ => 0,
            };
            need + belief
        }
        Trigger::Famine if h.need == Need::Bread || holding == place::GOLDACRE => -30,
        Trigger::Famine => -10,
        Trigger::Reserve if holding == place::GOLDACRE => 25,
        Trigger::Reserve if h.need == Need::Bread => 10,
        Trigger::Reserve => 0,
        Trigger::Election => match (w.warden, h.belief) {
            (Some(person::EDRIC), ValesKeepFaith | AldrenWasHonest) => 15,
            (Some(person::EDRIC), GreatOnesTake) => -5,
            (Some(person::ROLF), GreatOnesTake | FreeRoads) => -4,
            (Some(person::ROLF), _) => -10,
            _ => -5,
        },
        Trigger::Scandal => match h.belief {
            AldrenWasHonest => -15,
            GreatOnesTake => 5,
            _ => -5,
        },
    }
}

/// A wedding into the house binds the other household to it and warms their neighbours.
pub(crate) fn react_wedding(w: &mut World, spouse: PersonId, cause: EventId) {
    let (house, holding) = {
        let p = &w.people[&spouse];
        (p.house, p.home.place())
    };
    let near: Vec<u32> = w
        .residents()
        .filter(|(_, p)| p.alive && p.home.place() == holding)
        .map(|(_, p)| p.house)
        .collect();
    for h in std::collections::BTreeSet::from_iter(near) {
        if let Some(h) = w.households.get_mut(&h) {
            h.mood = (h.mood + 8).min(100);
        }
    }
    if let Some(h) = w.households.get_mut(&house) {
        h.mood = (h.mood + 30).min(100);
        h.belief = Belief::ValesKeepFaith;
    }
    w.record_in(
        holding,
        EventKind::TownMood {
            holding,
            delta: 8,
            why: "the wedding".into(),
        },
        &[],
        &[cause],
        &[],
    );
    spread(w, cause);
}

/// The grown people of the valley hear of what touches them all: at once where it happened, elsewhere as fast as
/// a rider goes.
fn spread(w: &mut World, event: EventId) {
    let from = w.history[event.0 as usize].place;
    let year = w.now.year();
    let folk: Vec<(PersonId, PlaceId)> = w
        .residents()
        .filter(|(_, p)| p.alive && year - p.born >= GROWN)
        .map(|(&id, p)| (id, p.home.place()))
        .collect();
    for (to, home) in folk {
        if home == from {
            w.learn(to, event);
        } else {
            let at = w.now.plus_minutes(crate::geo::news_minutes(from, home));
            w.schedule_at(at, super::schedule::Happening::News { event, to });
        }
    }
}

/// The age from which people have opinions about bridges.
const GROWN: i32 = 14;

/// Every household takes the news by its own need and belief; each holding's shift is recorded.
pub(crate) fn react_town(w: &mut World, trigger: Trigger, cause: EventId) {
    let mut shift: BTreeMap<PlaceId, (i32, i32)> = BTreeMap::new();
    let houses: BTreeMap<u32, PlaceId> = w
        .residents()
        .filter(|(_, p)| p.alive)
        .map(|(_, p)| (p.house, p.home.place()))
        .collect();
    let deltas: Vec<(u32, PlaceId, i32)> = houses
        .iter()
        .filter_map(|(house, holding)| {
            let h = w.households.get(house)?;
            Some((*house, *holding, reaction(w, h, *holding, trigger)))
        })
        .collect();
    for (house, holding, delta) in deltas {
        if let Some(h) = w.households.get_mut(&house) {
            h.mood = (h.mood + delta).clamp(-100, 100);
        }
        let total = shift.entry(holding).or_default();
        total.0 += delta;
        total.1 += 1;
    }
    let why = match trigger {
        Trigger::Tolls { .. } => "the tolls",
        Trigger::Famine => "the hungry winter",
        Trigger::Reserve => "the grain set by",
        Trigger::Election => "the election",
        Trigger::Scandal => "the talk about the bridge money",
    };
    for (holding, (sum, n)) in shift {
        let delta = sum / n.max(1);
        if delta != 0 {
            w.record_in(
                holding,
                EventKind::TownMood {
                    holding,
                    delta,
                    why: why.into(),
                },
                &[],
                &[cause],
                &[],
            );
        }
    }
    spread(w, cause);
}

impl World {
    /// The latest of Rolf's offers this person knows of, as the market tells it.
    fn market_talk(&self, who: PersonId) -> Option<String> {
        let (to, office) = self
            .known_to(who)
            .filter_map(|e| match e.kind {
                EventKind::Appointed { by, to, office } if by == person::ROLF => Some((to, office)),
                _ => None,
            })
            .last()?;
        let chair = match office {
            Office::GuildMaster => "the guild's chair",
            Office::Chaplain => "a chaplain's stall",
            Office::Steward => "the stewardship of Goldacre",
            Office::Auditor => "the auditor's desk",
        };
        Some(format!(
            "Lord Rolf has offered {} {chair}. Chairs vote, I'm told.",
            self.people[&to].name
        ))
    }

    /// The average feeling of a holding's households toward the house.
    pub fn mood_of(&self, holding: PlaceId) -> i32 {
        let moods: Vec<i32> = self
            .residents()
            .filter(|(_, p)| p.alive && p.home.place() == holding && p.trade != Trade::Child)
            .filter_map(|(_, p)| self.households.get(&p.house))
            .map(|h| h.mood)
            .collect();
        moods.iter().sum::<i32>() / (moods.len() as i32).max(1)
    }

    /// What a townsperson says in passing now: their need, their belief and what they have actually heard.
    pub fn resident_line(&self, who: PersonId) -> String {
        let Some(h) = self
            .people
            .get(&who)
            .filter(|p| p.alive)
            .and_then(|p| self.households.get(&p.house))
        else {
            return String::new();
        };
        // The young talk of their own affairs.
        let born = self.people[&who].born;
        let age = self.now.year() - born;
        if age < 5 {
            return "Up!".into();
        }
        if age < GROWN {
            let lines = [
                "I counted nine herons. Nobody believes me.",
                "I'm to go straight home. This is nearly straight.",
                "Mam says bow to the blue coat. Is this it?",
                "When I'm big I'll work the pole.",
            ];
            return lines[who.0 as usize % lines.len()].into();
        }
        let hungry = self.knows(who, |k| matches!(k, EventKind::Famine { .. }));
        let tolls = self.tolls_active && self.knows(who, |k| matches!(k, EventKind::TollsEnacted { .. }));
        let elected = self.knows(who, |k| {
            matches!(k, EventKind::CouncilResult { elected: Some(_), .. })
        });
        let year = self.now.year();
        // The day a lord is buried nobody talks of tolls to his son.
        let mourning = self.player == person::HUGH_VALE
            && self.now < super::succession::Milestone::EdricDies.time().plus_days(40);
        // Neighbours do not say the same thing: each takes the next in turn.
        let here = self.locate(who);
        let turn = self
            .people
            .range(PersonId(person::FIRST_RESIDENT)..who)
            .filter(|(id, p)| p.alive && year - p.born >= GROWN && self.locate(**id) == here)
            .count();
        if mourning && turn % 2 == 0 {
            const SORRY: [&str; 6] = [
                "Sorry for your father, my lord. He knew my name.",
                "We rang the bell for him. All of it, not the short way.",
                "He stopped here once and held my horse. A lord. Held my horse.",
                "You've his walk. It gave me a turn, just now.",
                "My wife sent bread up to the Keep. It's not much. It was what there was.",
                "I never agreed with him. I'd have liked to go on not agreeing.",
            ];
            return SORRY[turn / 2 % SORRY.len()].into();
        }
        let said: &[&str] = match (h.need, self.warden) {
            (Need::Road, _) if tolls => &[
                "A penny out, a penny back. I have stopped taking the small loads.",
                "I load heavier now. The mule has views on it.",
                "I sat a day at that barrier behind a cheese cart. A day.",
            ],
            (Need::Bread, _) if tolls => &[
                "Bread's up again. They say it is the bridge.",
                "Same penny, smaller loaf. The baker says to ask the bridge.",
                "I buy yesterday's now. It's only bread that's thought about things.",
            ],
            (Need::Work, _) if tolls => &[
                "Tolls mean repairs, and repairs mean me. I'll not grumble loudly.",
                "They want four men for the piers. I've told them I'm two of them.",
                "Say what you like about tolls. I've new boots.",
            ],
            (_, Some(person::ROLF)) if elected => &[
                "New Warden. Same mud.",
                "Lord Rolf rode through. He counted the chimneys.",
                "They say he's hard. The last soft one was before my time.",
                "I doffed to him. He looked at the hat, not at me.",
                "It'll be levies. It's always levies, with the Marches.",
            ],
            (_, Some(person::EDRIC)) if elected && h.mood >= 0 && year < 1466 => &[
                "The young lord has it. His father would be pleased.",
                "Four to three, I heard. My wife says that's a lot. I say it's one.",
                "He walks about, this one. I've seen the mud on him.",
                "We had a drink on it. Then we had one on the harvest.",
                "Warden, is it? He bought a pie off me on Tuesday, same as ever.",
            ],
            (_, Some(person::EDRIC)) if elected && h.mood >= 0 => &[
                "He's kept the chair warm. Warmer than most.",
                "I've known worse. I've known them by name.",
                "He asks after my knee. It's been the same knee for years, but he asks.",
                "My girl's never known another Warden. Thinks they come with the town.",
            ],
            (_, Some(person::EDRIC)) if elected => &[
                "So it stays with the Vales. Naturally.",
                "Elected, they call it. Funny how it finds the same house.",
                "He's Warden when there's a feast. When there's a hole in the road he's a lord.",
                "I'll believe in him when the roof's mended.",
            ],
            _ => match h.belief {
                Belief::ValesKeepFaith if hungry => &[
                    "It was a thin winter, and they saw it was. I'll say no more than that.",
                    "We ate the seed oats. You don't forget the taste of next year.",
                    "They came down themselves with the cart. Late. But they came.",
                ],
                Belief::ValesKeepFaith => &[
                    "The Vales have never let us starve. Not yet.",
                    "My mother worked for that house. She'd have worked for them for nothing. Don't tell them.",
                    "If a Vale says Tuesday, it's Tuesday. Wednesday at the outside.",
                    "They know which gate sticks. That's how you tell a good lord.",
                    "I'd sooner owe a Vale than be owed by a Holt.",
                ],
                Belief::FreeRoads => &[
                    "God made rivers. Who said a man should pay to cross one?",
                    "I was born that side and wed this side. That's two tolls for one life.",
                    "A bridge is only a road that's holding its breath.",
                    "My father swam it to spite them. He had a cough ever after.",
                    "Put a gate on a thing and somebody'll stand by it with his hand out.",
                ],
                Belief::AldrenWasHonest if 1460 - born < GROWN => &[
                    "My father saw old Aldren up to his knees in the flood, shouting at masons.",
                    "They say the old lord paid his debts before breakfast. I wasn't born, but they say it.",
                    "Gran keeps a nail from the old bridge. Says Lord Aldren gave it her himself.",
                ],
                Belief::AldrenWasHonest => &[
                    "I saw old Aldren up to his knees in the flood, shouting at masons.",
                    "Lord Aldren owed me for a gate once. He walked down with it. Walked.",
                    "He'd a temper, the old lord. Never turned it on anyone smaller.",
                    "They'll say things now he can't answer. They always wait for that.",
                    "I carried his coffin, back left. He was lighter than you'd think.",
                ],
                Belief::GreatOnesTake => &[
                    "Vale or Rolf, somebody's hand is in the box.",
                    "I've noticed it's never the great ones who are asked to wait.",
                    "They mend the road up to their own gate. Have a look. It stops there.",
                    "My lord says this, my lord says that. My lord's never carried a hod.",
                    "Count your fingers after you shake on it. Any colour of coat.",
                ],
            },
        };
        // Before the vote every other neighbour has Rolf's offers to tell of, if they saw one made.
        if !self.council_done
            && turn % 2 == 0
            && let Some(line) = self.market_talk(who)
        {
            return line;
        }
        // The winter after the barns ran short, those it touched talk of nothing else.
        let thin = self.now < Time::at(1463, 4, 1, 0, 0)
            && (h.need == Need::Bread || self.people[&who].home.place() == place::GOLDACRE);
        if hungry && thin {
            const HUNGRY: [&str; 4] = [
                "We were down to the bran by Advent. The youngest would not stop asking.",
                "Goldacre's barns were swept to the boards. I saw the boards.",
                "My neighbour sold her spinning wheel for a sack. It was half a sack.",
                "The Pikes have buried a child. That is what a short barn is.",
            ];
            let line = HUNGRY[turn % HUNGRY.len()];
            // A Pike does not speak of the Pikes' child as a neighbour would.
            if !(line.contains("Pikes") && self.people[&who].name.ends_with("Pike")) {
                return line.into();
            }
        }
        let line = said[turn % said.len()];
        line.into()
    }
}
