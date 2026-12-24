//! The authoritative world. No rendering, audio, clock or file access happens here.
//!
//! Every change goes through [`World::apply`] or [`World::advance`], and both leave [`Event`]s that say who acted,
//! why, and who knows. Views read the world and never keep their own copy of a fact.
pub mod action;
pub mod calendar;
pub mod event;
pub mod geo;
pub mod ids;
pub mod money;
pub mod rng;
pub mod save;
pub mod world;

pub use action::{Action, Refusal};
pub use calendar::Time;
pub use event::{Event, EventId, EventKind};
pub use geo::Spot;
pub use ids::{ItemId, PersonId, PlaceId};
pub use money::Money;
pub use world::{Stance, World};
