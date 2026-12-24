//! Pointer tracking: taps, drags with momentum, two-finger pinch, all keyed by stable pointer ids.
use super::Hit;
use glam::Vec2;

/// A press that moves further than this (dp) is a drag and never a tap.
pub const DRAG_SLOP_DP: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The pointer moved with no button held (a mouse over the window).
    Hover,
    Down,
    Move,
    Up,
    Cancel,
}

/// One touch or mouse event. `id` is stable for the life of the pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerEvent {
    pub id: u64,
    pub phase: Phase,
    /// dp.
    pub pos: Vec2,
}

#[derive(Clone, Debug)]
pub struct Track {
    pub id: u64,
    pub start: Vec2,
    pub pos: Vec2,
    pub vel: Vec2,
    pub moved: bool,
    /// The control under the press. Cleared as soon as the press becomes a drag.
    pub target: Option<Hit>,
    /// The scroll or zoom region under the press.
    pub region: Option<u64>,
    pub zoomable: bool,
}

/// Two fingers on one zoomable region. `anchor` is the content point under their midpoint at the start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pinch {
    pub region: u64,
    pub d0: f32,
    pub s0: f32,
    pub anchor: Vec2,
    pub base: f32,
}

#[derive(Default, Debug)]
pub struct Pointers {
    tracks: Vec<Track>,
    pub pinch: Option<Pinch>,
}

impl Pointers {
    pub fn push(&mut self, t: Track) {
        self.tracks.retain(|o| o.id != t.id);
        self.tracks.push(t);
    }
    pub fn get_mut(&mut self, id: u64) -> Option<&mut Track> {
        self.tracks.iter_mut().find(|t| t.id == id)
    }
    pub fn remove(&mut self, id: u64) -> Option<Track> {
        let i = self.tracks.iter().position(|t| t.id == id)?;
        Some(self.tracks.remove(i))
    }
    pub fn len(&self) -> usize {
        self.tracks.len()
    }
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }
    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }
    pub fn mark_all_moved(&mut self) {
        for t in &mut self.tracks {
            t.moved = true;
            t.target = None;
        }
    }
    /// The control a finger is holding down, while it has not become a drag.
    pub fn pressed_id(&self) -> Option<u64> {
        self.tracks
            .iter()
            .find(|t| !t.moved)
            .and_then(|t| t.target.as_ref().map(|h| h.id))
    }
}
