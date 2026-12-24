//! Stable identities. Numbers are saved, so never reuse or renumber one.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PersonId(pub u16);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlaceId(pub u16);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ItemId(pub u16);

/// The principal cast. Residents are numbered from 100.
pub mod person {
    use super::PersonId;
    pub const EDRIC: PersonId = PersonId(1);
    pub const YSABEL: PersonId = PersonId(2);
    pub const MAUD: PersonId = PersonId(3);
    pub const ALDREN: PersonId = PersonId(4);
    pub const ELINOR: PersonId = PersonId(5);
    /// Edric's son. Not [`SIR_HUGH`].
    pub const HUGH_VALE: PersonId = PersonId(6);
    pub const BERAN: PersonId = PersonId(7);
    pub const ROLF: PersonId = PersonId(8);
    pub const AGNES: PersonId = PersonId(9);
    pub const OREN: PersonId = PersonId(10);
    /// The councillor. Not [`HUGH_VALE`].
    pub const SIR_HUGH: PersonId = PersonId(11);
    pub const FERRYMAN: PersonId = PersonId(12);
    pub const MASON: PersonId = PersonId(13);
    pub const HERALD: PersonId = PersonId(14);
    pub const FIRST_RESIDENT: u16 = 100;
}
/// The five holdings.
pub mod place {
    use super::PlaceId;
    pub const CROWNMARKET: PlaceId = PlaceId(1);
    pub const VALE_KEEP: PlaceId = PlaceId(2);
    pub const HERON_BRIDGE: PlaceId = PlaceId(3);
    pub const GOLDACRE: PlaceId = PlaceId(4);
    pub const OAKWOOD: PlaceId = PlaceId(5);
}
/// Objects that exist once and are always held by someone or lie somewhere.
pub mod item {
    use super::ItemId;
    pub const YSABEL_LETTER: ItemId = ItemId(1);
    pub const FERRY_BOOK: ItemId = ItemId(2);
    pub const MASON_TALLY: ItemId = ItemId(3);
    pub const SEALED_ORDER: ItemId = ItemId(4);
    pub const GUILD_REGISTER: ItemId = ItemId(5);
}
