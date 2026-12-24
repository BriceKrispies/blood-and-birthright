//! Versioned saves. Raise [`VERSION`] when the shape changes and add a migration from the previous one.
//! Versions 1 and 2 are read by [`migrate`], which carries clock, balances, offices and history across.
use crate::World;
use crate::event::Event;
use crate::{Money, PersonId, Time};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const VERSION: u32 = 3;

#[derive(Debug, PartialEq, Eq)]
pub enum LoadError {
    Damaged(String),
    FromNewerGame(u32),
}
#[derive(Deserialize)]
struct Header {
    version: u32,
}
#[derive(Serialize)]
struct FileOut<'a> {
    version: u32,
    world: &'a World,
}
#[derive(Deserialize)]
struct FileIn {
    world: World,
}

/// The fields that versions 1 and 2 share and that still mean the same.
#[derive(Deserialize)]
struct OldPerson {
    alive: bool,
    opinion: i32,
}
#[derive(Deserialize)]
struct OldWorld {
    seed: u64,
    now: Time,
    treasury: Money,
    influence: i32,
    people: BTreeMap<PersonId, OldPerson>,
    warden: Option<PersonId>,
    history: Vec<serde_json::Value>,
}
#[derive(Deserialize)]
struct OldFile {
    world: OldWorld,
}

pub fn save(world: &World) -> Vec<u8> {
    serde_json::to_vec(&FileOut {
        version: VERSION,
        world,
    })
    .expect("the world always serializes")
}

pub fn load(bytes: &[u8]) -> Result<World, LoadError> {
    let damaged = |e: serde_json::Error| LoadError::Damaged(e.to_string());
    let header: Header = serde_json::from_slice(bytes).map_err(damaged)?;
    if header.version > VERSION {
        return Err(LoadError::FromNewerGame(header.version));
    }
    if header.version < VERSION {
        let old: OldFile = serde_json::from_slice(bytes).map_err(damaged)?;
        return Ok(migrate(old.world));
    }
    Ok(serde_json::from_slice::<FileIn>(bytes).map_err(damaged)?.world)
}

/// An old save becomes a world on the same seed, with its clock, treasury, influence, wardenship, opinions,
/// deaths and history. Events whose meaning has since changed are left out. The treasury difference is posted to
/// the ledger so that it still reconciles.
fn migrate(old: OldWorld) -> World {
    let mut w = World::new(old.seed);
    w.now = old.now;
    w.influence = old.influence;
    w.warden = old.warden;
    w.council_done = old.warden.is_some();
    for (id, p) in old.people {
        if let Some(person) = w.people.get_mut(&id) {
            person.opinion = p.opinion;
            person.alive = p.alive;
        }
    }
    let delta = old.treasury - w.treasury;
    w.post(
        crate::world::economy::Account::Outside,
        crate::world::economy::Account::Treasury,
        delta,
        "migrated from an older save",
        None,
    );
    let kept: Vec<Event> = old
        .history
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect();
    if !kept.is_empty() {
        w.history = kept;
        for (i, e) in w.history.iter_mut().enumerate() {
            e.id = crate::EventId(i as u32);
            e.causes.retain(|c| (c.0 as usize) < i);
        }
    }
    // The queue starts again from the clock that was saved.
    let now = w.now;
    w.schedule.retain(|key, _| key.0 > now);
    w
}
