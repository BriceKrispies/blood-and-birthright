//! Versioned saves. Raise [`VERSION`] when the shape changes and add a migration from the previous one.
use crate::World;
use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 1;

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
    Ok(serde_json::from_slice::<FileIn>(bytes).map_err(damaged)?.world)
}
