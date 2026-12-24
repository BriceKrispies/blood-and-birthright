//! Two ways to see and touch the game. Both deliver rendered pixels and accept the same pointer input; the desktop
//! backend also takes keys and relative mouse motion. Nothing here reads the game's own state.

pub mod cdp;
pub mod desktop;
pub mod phone;

use crate::Res;
use crate::frame::Frame;

/// Input in the coordinates of the captured frame.
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    /// A finger goes down (phone) or the left button goes down at the point (desktop). `id` names the finger.
    PointerDown {
        id: u32,
        x: i32,
        y: i32,
    },
    PointerMove {
        id: u32,
        x: i32,
        y: i32,
    },
    PointerUp {
        id: u32,
    },
    /// Desktop only: a named key, as an X keysym name such as `e`, `Tab`, `Escape`.
    Key {
        name: String,
        down: bool,
    },
    /// Desktop only: relative mouse motion in pixels.
    MouseRelative {
        dx: i32,
        dy: i32,
    },
    /// Desktop only: wheel notches; positive scrolls down.
    Wheel {
        notches: i32,
    },
}

/// The result of asking whether the game still has the user's attention.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Focus {
    Ours,
    Lost(String),
}

pub trait Backend {
    /// Short name recorded in evidence, such as `phone-chrome-touch` or `desktop-x11`.
    fn kind(&self) -> &'static str;
    /// Settings that matter for reproduction. Recorded in the run folder.
    fn settings(&self) -> serde_json::Value;
    fn capture(&mut self) -> Res<Frame>;
    fn send(&mut self, input: Input) -> Res<()>;
    fn focus(&mut self) -> Res<Focus>;
    /// Lifts every finger and releases every key and button this backend holds.
    fn release_all(&mut self);
    /// Process groups this backend started, for the memory watchdog and clean-up.
    fn process_groups(&self) -> Vec<u32>;
}
