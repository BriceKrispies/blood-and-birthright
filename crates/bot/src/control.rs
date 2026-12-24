//! Human-scale timing and pointer gestures. Every pause comes from a seeded generator, so a run can be reproduced
//! with its recorded seed, but no two taps are timed the same way.

use crate::Res;
use crate::backend::{Backend, Input};
use crate::frame::Point;
use std::thread::sleep;
use std::time::Duration;

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// xorshift64*, enough for timing jitter.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn range(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.next_u64() % (hi - lo + 1)
    }
}

pub struct Human {
    pub rng: Rng,
}

impl Human {
    pub fn new(seed: u64) -> Human {
        Human { rng: Rng::new(seed) }
    }

    fn sleep_ms(ms: u64) {
        sleep(Duration::from_millis(ms));
    }

    /// The time it takes to notice a prompt and decide.
    pub fn reaction(&mut self) {
        let ms = self.rng.range(350, 800);
        Self::sleep_ms(ms);
    }

    /// Time spent reading `words` words of new text before choosing anything.
    pub fn reading(&mut self, words: usize) {
        let base = 400 + 180 * words.min(14) as u64;
        let ms = base + self.rng.range(0, 300);
        Self::sleep_ms(ms);
    }

    /// Small pause between gestures, as a thumb settles.
    pub fn settle(&mut self) {
        let ms = self.rng.range(120, 260);
        Self::sleep_ms(ms);
    }

    /// A finger or click on a point: down, a short hold, up.
    pub fn tap(&mut self, b: &mut dyn Backend, p: Point) -> Res<()> {
        b.send(Input::PointerDown {
            id: 1,
            x: p.x,
            y: p.y,
        })?;
        let hold = self.rng.range(70, 140);
        Self::sleep_ms(hold);
        b.send(Input::PointerUp { id: 1 })?;
        self.settle();
        Ok(())
    }
}
