//! Persistent people: the authored principal cast and about two hundred residents generated from the seed.
//! Residents have homes, work, hours and an evening place, so their whereabouts follow from the time of day.
use super::{Person, Trade, World};
use crate::geo::{Spot, home_spot};
use crate::ids::{person, place};
use crate::rng::Stream;
use crate::{EventKind, PersonId, PlaceId, Time};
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
    let rows: [Row; 16] = [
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
                let person = Person {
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
            people.insert(
                id,
                Person {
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
    w.record(EventKind::Census { year, deaths }, &[], &[], &[person::EDRIC]);
}
