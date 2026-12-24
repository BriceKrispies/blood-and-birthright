//! Look, act, confirm. A step names the words that show what to act on, how to act, and the words that must be on
//! screen afterwards. Nothing advances on a timer: the pilot waits for what it sees, tries again only when the screen
//! still shows the unchanged target long after the input, and otherwise gives up with the words it last read.
//!
//! The game may draw only a few pictures a second, or fewer on a loaded machine without a graphics card, so every
//! limit here is generous and is counted in looks as well as in time.

use super::Ctx;
use crate::Res;
use crate::backend::Input;
use crate::frame::{Frame, Rect};
use crate::perceive::ocr::{self, Word};
use serde_json::json;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

/// How long a step may wait for what it expects.
pub const PATIENCE: Duration = Duration::from_secs(480);
/// An input is only repeated after this long with the target still unchanged, and never before [`RETRY_LOOKS`].
const RETRY_AFTER: Duration = Duration::from_secs(45);
const RETRY_LOOKS: u32 = 4;
/// How long [`settle`] waits for a change before it hands the decision back.
const SETTLE_AFTER: Duration = Duration::from_secs(90);
const RETRIES: u32 = 2;
const POLL: Duration = Duration::from_millis(400);

/// One look at the screen.
pub struct Seen {
    pub frame: Frame,
    pub words: Vec<Word>,
}

/// A part of the screen, in hundredths of its width and height.
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
}

impl Area {
    pub const ALL: Area = Area {
        x0: 0,
        y0: 0,
        x1: 100,
        y1: 100,
    };
    /// Where the street keeps its Errands, Dynasty, Journal and Menu controls.
    pub const HUD_CONTROLS: Area = Area {
        x0: 45,
        y0: 62,
        x1: 100,
        y1: 100,
    };

    fn holds(&self, r: Rect, w: u32, h: u32) -> bool {
        let c = r.center();
        let (x, y) = (c.x as u32 * 100, c.y as u32 * 100);
        x >= self.x0 * w && x <= self.x1 * w && y >= self.y0 * h && y <= self.y1 * h
    }
}

impl Seen {
    /// Where `phrase` is written inside `area`.
    pub fn find_in(&self, phrase: &str, area: Area) -> Option<Rect> {
        let words: Vec<Word> = self
            .words
            .iter()
            .filter(|w| area.holds(w.rect, self.frame.w, self.frame.h))
            .cloned()
            .collect();
        ocr::find_phrase(&words, phrase).map(|(r, _)| r)
    }

    pub fn has(&self, phrase: &str) -> bool {
        self.find_in(phrase, Area::ALL).is_some()
    }

    /// True when any one of the phrases is written somewhere.
    pub fn has_any(&self, phrases: &[&str]) -> bool {
        phrases.iter().any(|p| self.has(p))
    }

    fn summary(&self) -> String {
        let lines: Vec<String> = ocr::text_lines(&self.words)
            .into_iter()
            .filter(|l| l.conf > 70.0 && l.text.chars().filter(|c| c.is_alphabetic()).count() >= 4)
            .map(|l| l.text)
            .collect();
        lines.join(" / ")
    }
}

/// What to do to the target.
#[derive(Clone, Copy, Debug)]
pub enum Act {
    /// A finger or a mouse click on the words.
    Tap,
    /// On the desktop, the named key; on a phone, a finger on the words.
    Key(&'static str),
}

pub struct Step {
    pub name: &'static str,
    /// The words that show the thing to act on.
    pub target: &'static str,
    pub area: Area,
    pub act: Act,
    /// At least one of these must be on screen afterwards ...
    pub expect: &'static [&'static str],
    /// ... and none of these.
    pub gone: &'static [&'static str],
}

impl Step {
    pub fn tap(name: &'static str, target: &'static str, expect: &'static [&'static str]) -> Step {
        Step {
            name,
            target,
            area: Area::ALL,
            act: Act::Tap,
            expect,
            gone: &[],
        }
    }
    pub fn key(mut self, key: &'static str) -> Step {
        self.act = Act::Key(key);
        self
    }
    pub fn within(mut self, area: Area) -> Step {
        self.area = area;
        self
    }
    pub fn gone(mut self, gone: &'static [&'static str]) -> Step {
        self.gone = gone;
        self
    }

    fn done(&self, seen: &Seen) -> bool {
        seen.has_any(self.expect) && !seen.has_any(self.gone)
    }
}

/// Waits until `ready` finds something on screen.
pub fn wait_for<T>(ctx: &mut Ctx, what: &str, ready: impl Fn(&Seen) -> Option<T>) -> Res<(Seen, T)> {
    let until = Instant::now() + PATIENCE;
    loop {
        let seen = ctx.see()?;
        if let Some(t) = ready(&seen) {
            return Ok((seen, t));
        }
        if Instant::now() > until {
            ctx.ev
                .event("stuck", json!({"waiting_for": what, "read": seen.summary()}))?;
            ctx.ev.decision("stuck", &seen.frame)?;
            return Err(format!(
                "waited {} s for {what}; the screen read: {}",
                PATIENCE.as_secs(),
                seen.summary()
            )
            .into());
        }
        std::thread::sleep(POLL);
    }
}

fn send(ctx: &mut Ctx, act: Act, at: Rect) -> Res<()> {
    match act {
        Act::Key(name) if ctx.has_keys() => {
            ctx.ev.event("input", json!({"key": name}))?;
            ctx.backend.send(Input::Key {
                name: name.into(),
                down: true,
            })?;
            let hold = ctx.human.rng.range(90, 180);
            std::thread::sleep(Duration::from_millis(hold));
            ctx.backend.send(Input::Key {
                name: name.into(),
                down: false,
            })?;
            Ok(())
        }
        _ => {
            let p = at.center();
            ctx.ev.event("input", json!({"tap": [p.x, p.y]}))?;
            ctx.human.tap(ctx.backend, p)
        }
    }
}

/// Reads, then acts on a place already found: the decision is logged with its picture.
pub fn act(ctx: &mut Ctx, seen: &Seen, why: &str, target: &str, at: Rect, how: Act) -> Res<()> {
    ctx.ev.event("stage", json!({"name": why}))?;
    ctx.human.reaction();
    ctx.human.reading(seen.words.len().min(14));
    ctx.log_decision(
        why,
        &seen.frame,
        json!({"target": target, "at": [at.x, at.y, at.w, at.h]}),
    )?;
    send(ctx, how, at)
}

/// Whether two signatures differ by more than the odd word read differently: fewer than five words in six shared.
fn differs(a: &str, b: &str) -> bool {
    let (a, b): (BTreeSet<&str>, BTreeSet<&str>) = (a.split(' ').collect(), b.split(' ').collect());
    let shared = a.intersection(&b).count();
    shared * 6 < a.union(&b).count() * 5
}

/// Waits until the screen says something else than `before` did, as `signature` sees it. An unchanged screen is not
/// an error here: the caller decides what to try next.
pub fn settle(ctx: &mut Ctx, before: &Seen, signature: fn(&Seen) -> String) -> Res<()> {
    let was = signature(before);
    let sent = Instant::now();
    let mut looks = 0;
    loop {
        std::thread::sleep(POLL);
        let seen = ctx.see()?;
        looks += 1;
        // A picture with hardly a word on it is one in between, such as the dark between two places.
        let now = signature(&seen);
        if differs(&was, &now) && now.len() > 12 {
            ctx.ev.event(
                "confirmed",
                json!({"after_ms": sent.elapsed().as_millis() as u64}),
            )?;
            return Ok(());
        }
        if looks >= RETRY_LOOKS && sent.elapsed() > SETTLE_AFTER {
            ctx.ev.event(
                "unchanged",
                json!({"after_ms": sent.elapsed().as_millis() as u64}),
            )?;
            return Ok(());
        }
    }
}

/// Carries out one step and returns the screen that confirmed it.
pub fn step(ctx: &mut Ctx, s: &Step) -> Res<Seen> {
    ctx.ev.event("stage", json!({"name": s.name}))?;
    let (seen, mut at) = wait_for(ctx, &format!("'{}'", s.target), |seen| {
        seen.find_in(s.target, s.area)
    })?;
    ctx.human.reaction();
    ctx.human.reading(seen.words.len().min(14));
    let how = match s.act {
        Act::Key(k) if ctx.has_keys() => format!("key {k}"),
        _ => format!("tap {}", s.target),
    };
    ctx.log_decision(
        s.name,
        &seen.frame,
        json!({"target": s.target, "how": how, "at": [at.x, at.y, at.w, at.h]}),
    )?;
    send(ctx, s.act, at)?;
    let mut sent = Instant::now();
    let until = Instant::now() + PATIENCE;
    let (mut unchanged, mut retries) = (0, 0);
    loop {
        std::thread::sleep(POLL);
        let seen = ctx.see()?;
        if s.done(&seen) {
            ctx.ev.event(
                "confirmed",
                json!({"step": s.name, "after_ms": sent.elapsed().as_millis() as u64, "retries": retries}),
            )?;
            return Ok(seen);
        }
        match seen.find_in(s.target, s.area) {
            Some(r) => {
                unchanged += 1;
                at = r;
            }
            None => unchanged = 0,
        }
        if unchanged >= RETRY_LOOKS && sent.elapsed() > RETRY_AFTER && retries < RETRIES {
            retries += 1;
            ctx.ev
                .event("retry", json!({"step": s.name, "attempt": retries}))?;
            send(ctx, s.act, at)?;
            sent = Instant::now();
            unchanged = 0;
        }
        if Instant::now() > until {
            ctx.ev
                .event("stuck", json!({"step": s.name, "read": seen.summary()}))?;
            ctx.ev.decision("stuck", &seen.frame)?;
            return Err(format!(
                "after '{}', none of {:?} appeared (or {:?} stayed) within {} s; the screen read: {}",
                s.name,
                s.expect,
                s.gone,
                PATIENCE.as_secs(),
                seen.summary()
            )
            .into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::differs;

    #[test]
    fn one_word_read_differently_is_not_a_change() {
        let page = "affairs screen: waiting promises time bridge family nothing waits your answer today";
        assert!(!differs(page, page));
        assert!(!differs(page, &page.replace("today", "toaay")));
        assert!(differs(
            page,
            "affairs screen: waiting promises time bridge family today october milestone winter"
        ));
    }
}
