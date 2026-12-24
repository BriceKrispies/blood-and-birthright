//! One input layer for touch, mouse and keyboard. The rest of the game reads only [`Input`].
use glam::Vec2;
use std::collections::HashSet;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, Touch, TouchPhase};
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Device {
    #[default]
    Touch,
    Desktop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Stick,
    Look,
    /// Belongs to the interface from start to finish.
    Interface,
}
#[derive(Clone, Copy, Debug)]
pub struct Pointer {
    pub id: u64,
    pub start: Vec2,
    pub at: Vec2,
    role: Role,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Command {
    Interact,
    /// The card's second choice.
    Second,
    Errands,
    Management,
    Journal,
    Map,
    Back,
    Up,
    Down,
    Confirm,
}

#[derive(Default)]
pub struct Input {
    pub device: Device,
    pub pointers: Vec<Pointer>,
    held: HashSet<KeyCode>,
    look: Vec2,
    wheel: f32,
    commands: Vec<Command>,
    pub left_handed: bool,
    /// Radius of the stick in pixels.
    pub stick_radius: f32,
    /// Pixels to radians, before the player's own sensitivity.
    pub touch_look: f32,
    pub mouse_look: f32,
}

impl Input {
    /// `taken` says whether the interface has a control where a touch lands.
    pub fn touch(&mut self, t: &Touch, width: f32, taken: impl Fn(Vec2) -> bool) {
        self.device = Device::Touch;
        let at = Vec2::new(t.location.x as f32, t.location.y as f32);
        match t.phase {
            TouchPhase::Started => {
                let move_side = (at.x < width * 0.5) != self.left_handed;
                let free = |p: &[Pointer], role| p.iter().all(|p| p.role != role);
                let role = match move_side {
                    _ if taken(at) => Role::Interface,
                    true if free(&self.pointers, Role::Stick) => Role::Stick,
                    false if free(&self.pointers, Role::Look) => Role::Look,
                    _ => Role::Interface,
                };
                self.pointers.retain(|p| p.id != t.id);
                self.pointers.push(Pointer {
                    id: t.id,
                    start: at,
                    at,
                    role,
                });
            }
            TouchPhase::Moved => {
                if let Some(p) = self.pointers.iter_mut().find(|p| p.id == t.id) {
                    if p.role == Role::Look {
                        self.look += (at - p.at) * self.touch_look;
                    }
                    p.at = at;
                }
            }
            TouchPhase::Ended | TouchPhase::Cancelled => self.pointers.retain(|p| p.id != t.id),
        }
    }

    pub fn key(&mut self, code: KeyCode, state: ElementState, repeat: bool) {
        self.device = Device::Desktop;
        if state == ElementState::Released {
            self.held.remove(&code);
            return;
        }
        self.held.insert(code);
        let command = match code {
            KeyCode::KeyE => Command::Interact,
            KeyCode::KeyF => Command::Second,
            KeyCode::KeyQ => Command::Errands,
            KeyCode::Tab => Command::Management,
            KeyCode::KeyJ => Command::Journal,
            KeyCode::KeyM => Command::Map,
            KeyCode::Escape => Command::Back,
            KeyCode::ArrowUp | KeyCode::ArrowLeft => Command::Up,
            KeyCode::ArrowDown | KeyCode::ArrowRight => Command::Down,
            KeyCode::Enter => Command::Confirm,
            _ => return,
        };
        if !repeat {
            self.commands.push(command);
        }
    }
    pub fn mouse_motion(&mut self, x: f64, y: f64) {
        self.device = Device::Desktop;
        self.look += Vec2::new(x as f32, y as f32) * self.mouse_look;
    }
    pub fn mouse_button(&mut self, _: MouseButton, _: ElementState) {
        self.device = Device::Desktop;
    }
    pub fn scroll(&mut self, d: MouseScrollDelta) {
        self.wheel += match d {
            MouseScrollDelta::LineDelta(_, y) => y,
            MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0,
        };
    }

    /// Lets go of everything, for lost focus, a call or a hidden page.
    pub fn release_all(&mut self) {
        self.pointers.clear();
        self.held.clear();
        self.commands.clear();
        self.look = Vec2::ZERO;
        self.wheel = 0.0;
    }

    /// Right and forward, at most length 1, and whether to run.
    pub fn movement(&self) -> (Vec2, bool) {
        if let Some(p) = self.stick() {
            let d = (p.at - p.start) / self.stick_radius;
            let len = d.length();
            // A thumb at rest wobbles; ignore the innermost part.
            if len < 0.15 {
                return (Vec2::ZERO, false);
            }
            let dir = d / len;
            return (
                Vec2::new(dir.x, -dir.y) * ((len - 0.15) / 0.85).min(1.0),
                len >= 0.98,
            );
        }
        let k = |c| self.held.contains(&c) as i32 as f32;
        let v = Vec2::new(
            k(KeyCode::KeyD) - k(KeyCode::KeyA),
            k(KeyCode::KeyW) - k(KeyCode::KeyS),
        );
        (
            v.normalize_or_zero(),
            k(KeyCode::ShiftLeft) + k(KeyCode::ShiftRight) > 0.0,
        )
    }
    pub fn stick(&self) -> Option<&Pointer> {
        self.pointers.iter().find(|p| p.role == Role::Stick)
    }
    pub fn take_look(&mut self) -> Vec2 {
        std::mem::take(&mut self.look)
    }
    pub fn take_wheel(&mut self) -> f32 {
        std::mem::take(&mut self.wheel)
    }
    pub fn take_commands(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.commands)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::{dpi::PhysicalPosition, event::DeviceId};

    fn touch(i: &mut Input, id: u64, phase: TouchPhase, x: f64, y: f64) {
        let t = Touch {
            device_id: DeviceId::dummy(),
            phase,
            location: PhysicalPosition::new(x, y),
            force: None,
            id,
        };
        i.touch(&t, 1000.0, |p| p.x > 900.0);
    }
    fn input() -> Input {
        Input {
            stick_radius: 100.0,
            touch_look: 1.0,
            ..Default::default()
        }
    }

    #[test]
    fn moving_looking_and_tapping_work_together() {
        let mut i = input();
        touch(&mut i, 1, TouchPhase::Started, 200.0, 400.0);
        touch(&mut i, 2, TouchPhase::Started, 700.0, 300.0);
        touch(&mut i, 3, TouchPhase::Started, 950.0, 300.0);
        touch(&mut i, 1, TouchPhase::Moved, 200.0, 280.0);
        touch(&mut i, 2, TouchPhase::Moved, 720.0, 300.0);
        touch(&mut i, 3, TouchPhase::Moved, 940.0, 200.0);
        assert_eq!(i.movement(), (Vec2::Y, true));
        assert_eq!(i.take_look(), Vec2::new(20.0, 0.0));
        touch(&mut i, 1, TouchPhase::Ended, 200.0, 280.0);
        assert_eq!(i.movement().0, Vec2::ZERO);
    }

    #[test]
    fn nothing_stays_held_after_an_interruption() {
        let mut i = input();
        i.key(KeyCode::KeyW, ElementState::Pressed, false);
        assert_eq!(i.movement().0, Vec2::Y);
        i.release_all();
        assert_eq!(i.movement().0, Vec2::ZERO);
        touch(&mut i, 1, TouchPhase::Started, 200.0, 400.0);
        i.release_all();
        touch(&mut i, 1, TouchPhase::Moved, 200.0, 200.0);
        assert_eq!(i.movement().0, Vec2::ZERO);
    }
}
