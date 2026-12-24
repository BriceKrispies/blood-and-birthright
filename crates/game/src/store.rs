//! Saved games and settings. A save is one header line (order and label) followed by the simulation's own
//! versioned save. On the desktop they are files in the platform's data folder, written whole or not at all; in
//! the browser they are entries in local storage.
use crate::ui::Settings;
use bb_sim::{World, save};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Autosaves take turns in this many places, so a damaged one leaves the one before it.
pub const AUTO_SLOTS: u8 = 3;
pub const MANUAL_SLOTS: u8 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Slot {
    Auto(u8),
    Manual(u8),
}

impl Slot {
    pub fn all() -> impl Iterator<Item = Slot> {
        (0..MANUAL_SLOTS)
            .map(Slot::Manual)
            .chain((0..AUTO_SLOTS).map(Slot::Auto))
    }
    fn key(self) -> String {
        match self {
            Slot::Auto(n) => format!("auto{}.sav", n + 1),
            Slot::Manual(n) => format!("save{}.sav", n + 1),
        }
    }
    pub fn title(self) -> String {
        match self {
            Slot::Auto(n) => format!("Kept by the game, {}", n + 1),
            Slot::Manual(n) => format!("Save {}", n + 1),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SlotState {
    Empty,
    /// What it holds, and its place in the order of saving.
    Saved {
        label: String,
        order: u64,
    },
    /// Why it cannot be read.
    Damaged(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlotInfo {
    pub slot: Slot,
    pub state: SlotState,
}

#[derive(Serialize, Deserialize)]
struct Header {
    order: u64,
    label: String,
}

/// What a save is known by: whose, where, and on what day at what hour.
fn label_of(world: &World) -> String {
    format!(
        "{}, {}, {:02}:{:02}, {}",
        world.people[&world.player].name,
        world.now.date(),
        world.now.hour(),
        world.now.minute_of_day() % 60,
        world.player_spot.name()
    )
}

/// Where the bytes go.
pub trait Backend {
    fn read(&self, key: &str) -> Option<Vec<u8>>;
    fn write(&mut self, key: &str, data: &[u8]) -> Result<(), String>;
}

/// Kept in memory only: for tests, and where nothing else can be written.
#[derive(Default, Clone)]
pub struct Memory(pub BTreeMap<String, Vec<u8>>);

impl Backend for Memory {
    fn read(&self, key: &str) -> Option<Vec<u8>> {
        self.0.get(key).cloned()
    }
    fn write(&mut self, key: &str, data: &[u8]) -> Result<(), String> {
        self.0.insert(key.to_string(), data.to_vec());
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub struct Files(pub std::path::PathBuf);

#[cfg(not(target_arch = "wasm32"))]
impl Backend for Files {
    fn read(&self, key: &str) -> Option<Vec<u8>> {
        std::fs::read(self.0.join(key)).ok()
    }
    /// Written beside and then renamed over, so that an interruption never leaves half a file.
    fn write(&mut self, key: &str, data: &[u8]) -> Result<(), String> {
        use std::io::Write;
        let fail = |e: std::io::Error| e.to_string();
        std::fs::create_dir_all(&self.0).map_err(fail)?;
        let part = self.0.join(format!("{key}.part"));
        let mut file = std::fs::File::create(&part).map_err(fail)?;
        file.write_all(data).map_err(fail)?;
        file.sync_all().map_err(fail)?;
        drop(file);
        std::fs::rename(&part, self.0.join(key)).map_err(fail)
    }
}

/// The platform's folder for a program's own data.
#[cfg(not(target_arch = "wasm32"))]
pub fn data_dir() -> std::path::PathBuf {
    use std::path::PathBuf;
    let var = |name| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
    };
    base.unwrap_or_else(|| ".".into()).join("blood-and-birthright")
}

#[cfg(target_arch = "wasm32")]
pub struct Local;

#[cfg(target_arch = "wasm32")]
impl Local {
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }
}

#[cfg(target_arch = "wasm32")]
impl Backend for Local {
    fn read(&self, key: &str) -> Option<Vec<u8>> {
        let text = Self::storage()?.get_item(&format!("bb/{key}")).ok()??;
        Some(text.into_bytes())
    }
    fn write(&mut self, key: &str, data: &[u8]) -> Result<(), String> {
        let text = std::str::from_utf8(data).map_err(|e| e.to_string())?;
        Self::storage()
            .ok_or("this browser keeps nothing for the game")?
            .set_item(&format!("bb/{key}"), text)
            .map_err(|_| "the browser's storage is full or closed".to_string())
    }
}

pub struct Store {
    backend: Box<dyn Backend>,
    slots: Vec<SlotInfo>,
}

impl Store {
    pub fn new(backend: Box<dyn Backend>) -> Self {
        let mut store = Store {
            backend,
            slots: Vec::new(),
        };
        store.slots = Slot::all()
            .map(|slot| SlotInfo {
                slot,
                state: store.inspect(slot),
            })
            .collect();
        store
    }

    /// The store of this platform.
    pub fn platform() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        return Self::new(Box::new(Files(data_dir())));
        #[cfg(target_arch = "wasm32")]
        return Self::new(Box::new(Local));
    }

    fn parse(data: &[u8]) -> Result<(Header, World), String> {
        let cut = data.iter().position(|b| *b == b'\n').ok_or("it is cut short")?;
        let header: Header = serde_json::from_slice(&data[..cut]).map_err(|_| "its heading is unreadable")?;
        let world = save::load(&data[cut + 1..]).map_err(|e| match e {
            save::LoadError::Damaged(_) => "the record is broken".to_string(),
            save::LoadError::FromNewerGame(_) => "it was made by a newer version of the game".to_string(),
        })?;
        Ok((header, world))
    }

    fn inspect(&self, slot: Slot) -> SlotState {
        match self.backend.read(&slot.key()) {
            None => SlotState::Empty,
            Some(data) => match Self::parse(&data) {
                Ok((h, _)) => SlotState::Saved {
                    label: h.label,
                    order: h.order,
                },
                Err(why) => SlotState::Damaged(why),
            },
        }
    }

    pub fn slots(&self) -> &[SlotInfo] {
        &self.slots
    }

    fn order_of(&self, slot: Slot) -> Option<u64> {
        self.slots
            .iter()
            .find(|s| s.slot == slot)
            .and_then(|s| match s.state {
                SlotState::Saved { order, .. } => Some(order),
                _ => None,
            })
    }

    pub fn save(&mut self, slot: Slot, world: &World) -> Result<(), String> {
        let order = Slot::all().filter_map(|s| self.order_of(s)).max().unwrap_or(0) + 1;
        let label = label_of(world);
        let mut data = serde_json::to_vec(&Header {
            order,
            label: label.clone(),
        })
        .map_err(|e| e.to_string())?;
        data.push(b'\n');
        data.extend(save::save(world));
        self.backend.write(&slot.key(), &data)?;
        if let Some(info) = self.slots.iter_mut().find(|s| s.slot == slot) {
            info.state = SlotState::Saved { label, order };
        }
        Ok(())
    }

    /// Writes over the oldest autosave, taking an empty or damaged place first. An autosave that would read
    /// the same as the last one takes its place, so that no two look alike.
    pub fn autosave(&mut self, world: &World) -> Result<(), String> {
        let autos = || (0..AUTO_SLOTS).map(Slot::Auto);
        let label = label_of(world);
        let same = autos()
            .filter(|s| {
                self.slots.iter().any(|i| {
                    i.slot == *s && matches!(&i.state, SlotState::Saved { label: l, .. } if *l == label)
                })
            })
            .max_by_key(|s| self.order_of(*s));
        let slot = same
            .or_else(|| autos().min_by_key(|s| self.order_of(*s).unwrap_or(0)))
            .expect("there is at least one autosave");
        self.save(slot, world)
    }

    pub fn load(&mut self, slot: Slot) -> Result<World, String> {
        let data = self
            .backend
            .read(&slot.key())
            .ok_or_else(|| format!("{} is empty. Nothing to load here.", slot.title()))?;
        match Self::parse(&data) {
            Ok((_, world)) => Ok(world),
            Err(why) => {
                if let Some(info) = self.slots.iter_mut().find(|s| s.slot == slot) {
                    info.state = SlotState::Damaged(why.clone());
                }
                Err(format!("{} cannot be read: {why}.", slot.title()))
            }
        }
    }

    /// The newest save that can be read.
    pub fn latest(&self) -> Option<Slot> {
        Slot::all()
            .filter_map(|s| self.order_of(s).map(|o| (o, s)))
            .max()
            .map(|(_, s)| s)
    }

    pub fn settings(&self) -> Option<Settings> {
        serde_json::from_slice(&self.backend.read("settings.json")?).ok()
    }

    pub fn save_settings(&mut self, settings: &Settings) -> Result<(), String> {
        let data = serde_json::to_vec(settings).map_err(|e| e.to_string())?;
        self.backend.write("settings.json", &data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_save_is_named_and_the_one_before_it_is_offered() {
        let mut memory = Memory::default();
        let mut store = Store::new(Box::new(memory.clone()));
        let mut world = World::new(7);
        store.autosave(&world).unwrap();
        memory.0.insert(
            "auto1.sav".into(),
            store.backend.read("auto1.sav").expect("written"),
        );
        world.advance(60);
        store.autosave(&world).unwrap();
        let second = store.backend.read("auto2.sav").expect("written");
        memory
            .0
            .insert("auto2.sav".into(), second[..second.len() / 2].to_vec());
        let mut again = Store::new(Box::new(memory));
        assert!(matches!(
            again
                .slots()
                .iter()
                .find(|s| s.slot == Slot::Auto(1))
                .unwrap()
                .state,
            SlotState::Damaged(_)
        ));
        assert_eq!(again.latest(), Some(Slot::Auto(0)));
        assert!(again.load(Slot::Auto(0)).is_ok());
        assert!(again.load(Slot::Auto(1)).is_err());
    }

    #[test]
    fn two_autosaves_never_read_alike() {
        let mut store = Store::new(Box::new(Memory::default()));
        let mut world = World::new(7);
        store.autosave(&world).unwrap();
        store.autosave(&world).unwrap();
        world.advance(60);
        store.autosave(&world).unwrap();
        let labels: Vec<_> = store
            .slots()
            .iter()
            .filter_map(|s| match &s.state {
                SlotState::Saved { label, .. } => Some(label.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(labels.len(), 2, "{labels:?}");
        assert_ne!(labels[0], labels[1]);
    }

    #[test]
    fn files_are_replaced_whole_and_settings_come_back() {
        let dir = std::env::temp_dir().join(format!("bb-store-{}", std::process::id()));
        let mut store = Store::new(Box::new(Files(dir.clone())));
        let world = World::new(3);
        store.save(Slot::Manual(0), &world).unwrap();
        store.save(Slot::Manual(0), &world).unwrap();
        let settings = Settings {
            text_scale: 1.3,
            left_handed: true,
            ..Settings::default()
        };
        store.save_settings(&settings).unwrap();
        let mut again = Store::new(Box::new(Files(dir.clone())));
        assert_eq!(again.load(Slot::Manual(0)).unwrap(), world);
        assert_eq!(again.settings(), Some(settings));
        let parts = std::fs::read_dir(&dir).unwrap().filter(|f| {
            f.as_ref()
                .unwrap()
                .path()
                .extension()
                .is_some_and(|e| e == "part")
        });
        assert_eq!(parts.count(), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
