//! The opening: title, New Game, take the letter from the street, open the Journal, confirm the letter by reading
//! it, go back to the street. Every step waits for the text or picture it needs and gives up after a bounded time.

use super::{Ctx, Outcome, Scenario};
use crate::Res;
use crate::frame::Frame;
use crate::perceive::ocr::{self, Word};
use serde_json::json;
use std::time::{Duration, Instant};

/// The letter as the journal page shows it in the fixtures. A real game build will show other text; the scenario
/// is about this opening, and the fixtures are only there to prove the harness.
pub const LETTER: &str = "Brother, the ferryman at Heron Bridge keeps the ledger. Come before the vote.";
const STAGE_BUDGET: Duration = Duration::from_secs(25);
const POLL: Duration = Duration::from_millis(120);

pub struct Opening;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Title,
    Street,
    Taken,
    Journal,
    Return,
}

impl Stage {
    fn name(self) -> &'static str {
        match self {
            Stage::Title => "title",
            Stage::Street => "street-waiting-for-card",
            Stage::Taken => "street-waiting-for-journal",
            Stage::Journal => "journal-reading-letter",
            Stage::Return => "back-on-street",
        }
    }
}

impl Scenario for Opening {
    fn name(&self) -> &'static str {
        "opening"
    }

    fn run(&self, ctx: &mut Ctx) -> Outcome {
        match drive(ctx) {
            Ok(outcome) => outcome,
            Err(e) => Outcome::failed(e.to_string()),
        }
    }
}

fn has(words: &[Word], phrase: &str) -> Option<crate::frame::Rect> {
    ocr::find_phrase(words, phrase).map(|(r, _)| r)
}

fn drive(ctx: &mut Ctx) -> Res<Outcome> {
    let mut stage = Stage::Title;
    let mut since = Instant::now();
    let mut last_stuck_note: Option<Instant> = None;
    ctx.ev.event("stage", json!({"name": stage.name()}))?;
    loop {
        let frame: Frame = ctx.observe()?;
        let words = ctx.read(&frame, None)?;
        let next = match stage {
            Stage::Title => match has(&words, "New Game") {
                Some(r) => {
                    ctx.human.reaction();
                    ctx.log_decision(
                        "tap New Game",
                        &frame,
                        json!({"at": [r.center().x, r.center().y]}),
                    )?;
                    ctx.human.tap(ctx.backend, r.center())?;
                    Some(Stage::Street)
                }
                None => None,
            },
            Stage::Street => match has(&words, "Take the letter") {
                Some(r) => {
                    ctx.human.reading(words.len());
                    ctx.log_decision("take the letter", &frame, json!({"card": [r.x, r.y, r.w, r.h]}))?;
                    ctx.human.tap(ctx.backend, r.center())?;
                    Some(Stage::Taken)
                }
                None => None,
            },
            Stage::Taken => match (has(&words, "Journal"), has(&words, "Take the letter")) {
                (Some(r), None) => {
                    ctx.human.reaction();
                    ctx.log_decision(
                        "open Journal",
                        &frame,
                        json!({"at": [r.center().x, r.center().y]}),
                    )?;
                    ctx.human.tap(ctx.backend, r.center())?;
                    Some(Stage::Journal)
                }
                _ => None,
            },
            Stage::Journal => {
                let fraction = ocr::fraction_present(&words, LETTER);
                let heron = has(&words, "Heron Bridge");
                if fraction >= 0.6 && heron.is_some() {
                    ctx.ev.event(
                        "letter_text_confirmed",
                        json!({"fraction": fraction, "method": "ocr"}),
                    )?;
                    ctx.human.reading(words.len());
                    match has(&words, "Back") {
                        Some(r) => {
                            ctx.log_decision(
                                "return to street",
                                &frame,
                                json!({"at": [r.center().x, r.center().y]}),
                            )?;
                            ctx.human.tap(ctx.backend, r.center())?;
                            Some(Stage::Return)
                        }
                        None => None,
                    }
                } else {
                    None
                }
            }
            Stage::Return => {
                let on_street = has(&words, "Crownmarket").is_some() && has(&words, "Journal").is_some();
                if on_street && has(&words, "Take the letter").is_none() {
                    ctx.ev.event("returned_to_street", json!({"method": "ocr"}))?;
                    return Ok(Outcome::success(
                        "opening complete: letter taken, read by OCR, back on the street",
                    ));
                }
                None
            }
        };
        if let Some(s) = next {
            stage = s;
            since = Instant::now();
            ctx.ev.event("stage", json!({"name": stage.name()}))?;
        }
        if since.elapsed() > STAGE_BUDGET {
            return Ok(Outcome::failed(failure_reason(stage)));
        }
        if ctx.stuck_for() > Duration::from_secs(10)
            && last_stuck_note.is_none_or(|t| t.elapsed() > Duration::from_secs(10))
        {
            ctx.ev.event(
                "stuck",
                json!({"stage": stage.name(), "still_for_s": ctx.stuck_for().as_secs()}),
            )?;
            last_stuck_note = Some(Instant::now());
        }
        std::thread::sleep(POLL);
    }
}

fn failure_reason(stage: Stage) -> String {
    match stage {
        Stage::Title => "the 'New Game' button was not found on the title screen within 25 s".into(),
        Stage::Street => "the 'Take the letter' card never appeared on the street within 25 s".into(),
        Stage::Taken => "the 'Journal' button did not appear after taking the letter within 25 s".into(),
        Stage::Journal => "the letter text was not confirmed by OCR in the Journal within 25 s".into(),
        Stage::Return => "the bot did not return to the street within 25 s".into(),
    }
}
