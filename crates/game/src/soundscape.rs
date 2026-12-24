//! Decides what is heard from what the player sees and does. Sounds follow the world's own record of events, so a sound
//! never claims something that did not happen.
use crate::{
    audio::{Ambience, Audio, Piece, Sound, Surface},
    scene::Sky,
    street::Walker,
    ui::{Screen, Settings},
};
use bb_sim::{EventKind, World, ids::person::YSABEL};

/// Metres from one footfall to the next, half of the walking stride.
const STEP: f32 = 0.67;

#[derive(Default)]
pub struct Soundscape {
    audio: Option<Audio>,
    asleep: bool,
    footfalls: u32,
    /// Events already heard.
    heard: usize,
    screen: Option<Screen>,
}

/// The sound an event makes for the player, if it happens where they are.
fn cue(kind: &EventKind, world: &World) -> Option<Sound> {
    match kind {
        EventKind::ItemGiven { from, to, .. } if *to == world.player || *from == YSABEL => {
            Some(Sound::LetterTake)
        }
        EventKind::LetterRead { by, .. } if *by == world.player => Some(Sound::SealBreak),
        EventKind::VoteCast { .. } if world.session.is_some() => Some(Sound::VoteStamp),
        _ => None,
    }
}

/// The piece that belongs to a screen. Management keeps the street's.
fn piece(screen: Screen) -> Piece {
    match screen {
        Screen::Sitting | Screen::Council => Piece::Council,
        Screen::Heir | Screen::Ending | Screen::Credits | Screen::Letter => Piece::Elegy,
        _ => Piece::Street,
    }
}

impl Soundscape {
    pub fn arrived(&mut self, audio: Audio) {
        self.audio = Some(audio);
    }

    pub fn suspend(&mut self) {
        self.asleep = true;
        if let Some(a) = &mut self.audio {
            a.suspend();
        }
    }

    pub fn update(
        &mut self,
        world: &World,
        walker: &Walker,
        screen: Screen,
        s: &Settings,
        awake: bool,
        sky: Sky,
    ) {
        // Everything already in the record when sound arrives, or after a load, stays silent.
        let fresh = if self.heard <= world.history.len() && self.audio.is_some() && self.heard > 0 {
            self.heard
        } else {
            world.history.len()
        };
        self.heard = world.history.len();
        let footfalls = (walker.distance / STEP) as u32;
        let stepped = footfalls > self.footfalls;
        self.footfalls = footfalls;
        let turned = self.screen.replace(screen).filter(|old| *old != screen);

        let Some(a) = &mut self.audio else { return };
        if self.asleep && awake {
            self.asleep = false;
            a.resume();
        }
        a.set_volumes(1.0, s.volume_music, s.volume_effects);
        a.music(Some(piece(screen)));
        // The town goes on behind a menu, only further off.
        let near = match screen {
            Screen::Sitting | Screen::Ending | Screen::Credits => 0.0,
            Screen::Hud | Screen::Title | Screen::Dialogue => 1.0,
            _ => 0.35,
        };
        let (near, inside) = if sky == Sky::Indoors {
            (near * 0.25, true)
        } else {
            (near, false)
        };
        let town = world.player_spot.place() == bb_sim::ids::place::CROWNMARKET;
        a.ambience(&[
            (Ambience::Market, if town { 0.7 * near } else { 0.0 }),
            (Ambience::River, 0.4 * near),
            (Ambience::Birds, 0.3 * near),
            (Ambience::Wind, 0.25 * near),
        ]);
        if stepped {
            let ground = if inside {
                Surface::Timber
            } else if walker.at.y > -0.1 {
                Surface::Stone
            } else {
                Surface::Cobble
            };
            let loud = (0.35 + 0.15 * walker.speed).min(0.9);
            a.play(Sound::Footstep(ground, footfalls as u8), loud, 0.0);
        }
        if let Some(old) = turned {
            let sound = match (old, screen) {
                (_, Screen::Journal) => Sound::PageTurn,
                (_, Screen::Hud) => Sound::UiClose,
                _ => Sound::UiOpen,
            };
            a.play(sound, 0.5, 0.0);
        }
        // A jump in time brings many events; the last few are enough.
        for e in world.history[fresh..].iter().rev().take(3) {
            if let Some(sound) = cue(&e.kind, world) {
                a.play(sound, 0.8, 0.0);
            }
        }
    }
}
