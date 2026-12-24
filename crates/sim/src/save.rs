//! Versioned saves. Raise [`VERSION`] when the shape changes and add a migration from the previous one.
//! Version 1 had no schedule, ledger or promises; [`migrate_v1`] carries its history and balances across.
use crate::World;
use crate::event::Event;
use crate::ids::PlaceId;
use crate::{Money, PersonId, Time};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const VERSION: u32 = 2;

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

/// The first save shape, kept only to read old saves.
#[derive(Deserialize)]
struct V1Person {
    #[allow(dead_code)]
    name: String,
    #[allow(dead_code)]
    born: i32,
    alive: bool,
    #[allow(dead_code)]
    place: PlaceId,
    opinion: i32,
}
#[derive(Deserialize)]
struct V1World {
    seed: u64,
    now: Time,
    treasury: Money,
    influence: i32,
    people: BTreeMap<PersonId, V1Person>,
    warden: Option<PersonId>,
    history: Vec<Event>,
}
#[derive(Deserialize)]
struct V1File {
    world: V1World,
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
    if header.version == 1 {
        let old: V1File = serde_json::from_slice(bytes).map_err(damaged)?;
        return Ok(migrate_v1(old.world));
    }
    Ok(serde_json::from_slice::<FileIn>(bytes).map_err(damaged)?.world)
}

/// A version 1 save becomes a world on the same seed, with its clock, treasury, influence, wardenship, opinions,
/// deaths and history. The treasury difference is posted to the ledger so that it still reconciles.
fn migrate_v1(old: V1World) -> World {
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
        "migrated from version 1",
        None,
    );
    w.history = old.history;
    w
}
