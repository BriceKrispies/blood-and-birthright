//! Scenarios are state machines over what the bot sees on screen. The shared context captures frames, records
//! them, and enforces the watchdogs: memory, focus and the run's own deadline.

pub mod opening;
pub mod runs;

use crate::backend::{Backend, Focus};
use crate::control::Human;
use crate::evidence::Evidence;
use crate::frame::{Frame, Rect};
use crate::perceive::{change_score, ocr, ocr::Word};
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
    /// Time of the last frame that differed visibly from the one before it.
    pub last_change: Instant,
    last_frame: Option<Frame>,
    pub frames: u64,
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
            last_change: Instant::now(),
            last_frame: None,
            frames: 0,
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
        match &self.last_frame {
            Some(prev) => {
                if change_score(prev, &frame) > 0.5 {
                    self.last_change = Instant::now();
                }
            }
            None => self.last_change = Instant::now(),
        }
        self.ev.frame(&frame)?;
        self.last_frame = Some(frame.clone());
        Ok(frame)
    }

    /// Reads text in a region, logging what was read so the decision can be checked later.
    pub fn read(&mut self, frame: &Frame, roi: Option<Rect>) -> Res<Vec<Word>> {
        let words = ocr::read(frame, roi, &self.scratch)?;
        let text: Vec<String> = words.iter().take(60).map(|w| w.text.clone()).collect();
        self.ev
            .event("observe_text", json!({"words": text.len(), "text": text}))?;
        Ok(words)
    }

    /// Seconds since the picture last changed visibly.
    pub fn stuck_for(&self) -> Duration {
        self.last_change.elapsed()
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

pub trait Scenario {
    fn name(&self) -> &'static str;
    fn run(&self, ctx: &mut Ctx) -> Outcome;
}

pub fn by_name(name: &str) -> Option<Box<dyn Scenario>> {
    match name {
        "opening" => Some(Box::new(opening::Opening)),
        "investigation" => Some(Box::new(runs::Skeleton("investigation"))),
        "bargain" => Some(Box::new(runs::Skeleton("bargain"))),
        "family" => Some(Box::new(runs::Skeleton("family"))),
        "defeat" => Some(Box::new(runs::Skeleton("defeat"))),
        _ => None,
    }
}

pub const SCENARIOS: &[&str] = &["opening", "investigation", "bargain", "family", "defeat"];
