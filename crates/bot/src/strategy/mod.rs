//! Scenarios are state machines over what the bot sees on screen. The shared context captures frames, records
//! them, and enforces the watchdogs: memory, focus and the run's own deadline.

pub mod campaign;
pub mod opening;
pub mod pilot;
pub mod runs;

use crate::backend::{Backend, Focus};
use crate::control::Human;
use crate::evidence::Evidence;
use crate::frame::Frame;
use crate::perceive::{ocr, ocr::Word};
use crate::{Res, proc};
use serde_json::json;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Success,
    Failed,
    NotImplemented,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Success => "success",
            Status::Failed => "failed",
            Status::NotImplemented => "not_implemented",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Outcome {
    pub status: Status,
    pub reason: String,
}

impl Outcome {
    pub fn success(reason: impl Into<String>) -> Outcome {
        Outcome {
            status: Status::Success,
            reason: reason.into(),
        }
    }
    pub fn failed(reason: impl Into<String>) -> Outcome {
        Outcome {
            status: Status::Failed,
            reason: reason.into(),
        }
    }
    pub fn not_implemented(reason: impl Into<String>) -> Outcome {
        Outcome {
            status: Status::NotImplemented,
            reason: reason.into(),
        }
    }
}

pub struct Ctx<'a> {
    pub backend: &'a mut dyn Backend,
    pub ev: &'a mut Evidence,
    pub human: Human,
    pub scratch: PathBuf,
    pub deadline: Instant,
    pub mem_limit_kb: u64,
    /// The words of the last picture read, so that an unchanged picture is not read twice.
    last_words: Option<(Vec<u8>, Vec<Word>)>,
    pub frames: u64,
    /// A moment waiting for a picture that shows the place and its people.
    pending: Option<(String, u8)>,
}

impl<'a> Ctx<'a> {
    pub fn new(
        backend: &'a mut dyn Backend,
        ev: &'a mut Evidence,
        seed: u64,
        scratch: PathBuf,
        budget: Duration,
        mem_mb: u64,
    ) -> Ctx<'a> {
        Ctx {
            backend,
            ev,
            human: Human::new(seed),
            scratch,
            deadline: Instant::now() + budget,
            mem_limit_kb: mem_mb * 1024,
            last_words: None,
            frames: 0,
            pending: None,
        }
    }

    /// Captures a frame and runs the watchdogs. Every decision starts here, so nothing acts on a stale picture.
    pub fn observe(&mut self) -> Res<Frame> {
        if Instant::now() > self.deadline {
            return Err("the run's time budget is spent".into());
        }
        if let Focus::Lost(why) = self.backend.focus()? {
            return Err(format!("focus lost: {why}").into());
        }
        let rss = proc::resident_kb(&self.backend.process_groups())?;
        if rss > self.mem_limit_kb {
            return Err(format!(
                "memory cap exceeded: {rss} kB resident, limit {} kB",
                self.mem_limit_kb
            )
            .into());
        }
        let frame = self.backend.capture()?;
        self.frames += 1;
        self.ev.frame(&frame)?;
        Ok(frame)
    }

    /// Looks: captures a picture and reads the words on it.
    pub fn see(&mut self) -> Res<pilot::Seen> {
        let frame = self.observe()?;
        if let Some((rgb, words)) = &self.last_words
            && *rgb == frame.rgb
        {
            return Ok(pilot::Seen {
                words: words.clone(),
                frame,
            });
        }
        let words = ocr::read(&frame, None, &self.scratch)?;
        let text: Vec<String> = ocr::text_lines(&words)
            .into_iter()
            .filter(|l| l.conf > 60.0)
            .map(|l| l.text)
            .collect();
        self.ev
            .event("observe_text", json!({"frame_ms": frame.t_ms, "lines": text}))?;
        self.last_words = Some((frame.rgb.clone(), words.clone()));
        Ok(pilot::Seen { frame, words })
    }

    /// Marks this picture as a key moment, dated by what this same picture shows.
    pub fn moment(&mut self, caption: &str, rank: u8, frame: &Frame) -> Res<()> {
        let date = match &self.last_words {
            Some((rgb, words)) if *rgb == frame.rgb => date_shown(words, frame.h),
            _ => date_shown(&ocr::read(frame, None, &self.scratch)?, frame.h),
        };
        self.ev.moment(caption, rank, &date.unwrap_or_default(), frame)
    }

    /// Marks a moment to be pictured at the next view of the street or a speaker.
    pub fn moment_later(&mut self, caption: impl Into<String>, rank: u8) {
        self.pending = Some((caption.into(), rank));
    }

    /// Called with each picture that shows a place and its people.
    pub fn scene(&mut self, frame: &Frame) -> Res<()> {
        match self.pending.take() {
            Some((caption, rank)) => self.moment(&caption, rank, frame),
            None => Ok(()),
        }
    }

    /// Whether this backend has a keyboard.
    pub fn has_keys(&self) -> bool {
        self.backend.kind() == "desktop-x11"
    }

    pub fn log_decision(&mut self, what: &str, frame: &Frame, data: serde_json::Value) -> Res<()> {
        self.ev.event(
            "decision",
            json!({"what": what, "frame_ms": frame.t_ms, "data": data}),
        )?;
        self.ev.decision(&what.replace(' ', "-"), frame)?;
        Ok(())
    }
}

/// The day's date as this picture states it: on the plate at the top, or in words such as "It is". A date that
/// is a deadline ("due", "by noon") is not today's. A picture that states none gets none.
pub fn date_shown(words: &[Word], height: u32) -> Option<String> {
    let today: Vec<String> = ocr::text_lines(words)
        .into_iter()
        .filter(|l| l.conf > 60.0)
        .filter_map(|l| {
            let plate = l.rect.y < height * 16 / 100;
            let said = l.text.contains("It is ") || l.text.contains("Today is ");
            let deadline = ["noon", "needed", "make Edric"]
                .iter()
                .any(|t| l.text.contains(t));
            (said || plate && !deadline).then(|| l.text.split("due ").next().unwrap_or("").to_string())
        })
        .collect();
    date_in(&today)
}

/// The first date written in these lines, such as "14 Oct" or "1 December 1462".
fn date_in(lines: &[String]) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    lines.iter().find_map(|line| {
        let words: Vec<&str> = line.split_whitespace().collect();
        words.windows(2).enumerate().find_map(|(i, w)| {
            let day: u32 = w[0].parse().ok().filter(|d| (1..=31).contains(d))?;
            let month = w[1].trim_end_matches(|c: char| !c.is_alphabetic());
            MONTHS.iter().find(|m| month.starts_with(*m))?;
            let year = words
                .get(i + 2)
                .map(|y| y.trim_end_matches(|c: char| !c.is_ascii_digit()))
                .filter(|y| y.len() == 4 && y.starts_with("14"));
            Some(match year {
                Some(y) => format!("{day} {month} {y}"),
                None => format!("{day} {month}"),
            })
        })
    })
}

pub trait Scenario {
    fn name(&self) -> &'static str;
    fn run(&self, ctx: &mut Ctx) -> Outcome;
}

pub fn by_name(name: &str) -> Option<Box<dyn Scenario>> {
    match name {
        "opening" => Some(Box::new(opening::Opening)),
        "investigation" => Some(Box::new(runs::Skeleton("investigation"))),
        "bargain" => Some(Box::new(&campaign::BARGAIN)),
        "family" => Some(Box::new(&campaign::FAMILY)),
        "defeat" => Some(Box::new(&campaign::DEFEAT)),
        _ => None,
    }
}

/// Scenarios with a strategy behind them. The rest report that they are not implemented.
pub const IMPLEMENTED: &[&str] = &["opening", "bargain", "family", "defeat"];

pub const SCENARIOS: &[&str] = &["opening", "investigation", "bargain", "family", "defeat"];

#[cfg(test)]
mod tests {
    use super::date_in;

    #[test]
    fn a_date_is_read_with_or_without_its_year() {
        let line = |s: &str| date_in(&[s.to_string()]);
        assert_eq!(line("It is 1 December 1462.").as_deref(), Some("1 December 1462"));
        assert_eq!(line("14 Oct - vote 17 Oct").as_deref(), Some("14 Oct"));
        assert_eq!(line("Secure 4 of 7 by noon"), None);
    }
}
