//! The opening: title, New Game, take the letter from the street, break its seal, read it, put it away, find it
//! again in the Journal and go back to the street. The same strategy plays the desktop window (keys where a key is
//! shown, clicks elsewhere) and the phone layout (touch only).

use super::pilot::{Area, Seen, Step, step, wait_for};
use super::{Ctx, Outcome, Scenario};
use crate::Res;
use crate::perceive::ocr;
use serde_json::json;

/// The body of Ysabel's letter as the brief has it, which the game shows on the letter and in the Journal.
pub const LETTER: &str = "I found Father's toll ledger. For every ten silver pieces collected at Heron Bridge, \
only six reached our treasury. Beran signed every page. The ferryman has the other book. Speak to him before the vote.";

/// The share of the letter's words the bot must read before it says it has read the letter.
const READ_ENOUGH: f32 = 0.8;

pub struct Opening;

impl Scenario for Opening {
    fn name(&self) -> &'static str {
        "opening"
    }

    fn run(&self, ctx: &mut Ctx) -> Outcome {
        match drive(ctx) {
            Ok(reason) => Outcome::success(reason),
            Err(e) => Outcome::failed(e.to_string()),
        }
    }
}

/// From a clean launch to the street of a new game.
pub fn new_game(ctx: &mut Ctx) -> Res<()> {
    // A desktop window that has just been sized still shows the old layout until the game draws again, and a click
    // aimed by that picture lands elsewhere. Once it has, the motto under the title is in the middle of the window.
    let desktop = ctx.has_keys();
    let (seen, _) = wait_for(ctx, "the title screen", |s| {
        let centred = || match (
            s.find_in("Still Waters", Area::ALL),
            s.find_in("Steady Wings", Area::ALL),
        ) {
            (Some(left), Some(right)) => {
                let off = (left.x as i64 + (right.x + right.w) as i64 - s.frame.w as i64).abs();
                off * 10 < s.frame.w as i64
            }
            _ => false,
        };
        let ready = s.has("Play in this tab") || (s.has("New Game") && (!desktop || centred()));
        ready.then_some(())
    })?;
    // The web build first asks how to show itself.
    if !seen.has("New Game") {
        step(
            ctx,
            &Step::tap("play in this tab", "Play in this tab", &["New Game"]),
        )?;
    }
    step(
        ctx,
        &Step::tap("choose New Game", "New Game", &["Take the letter", "Crownmarket"]).gone(&["New Game"]),
    )?;
    let (street, _) = wait_for(ctx, "the first street", |s| {
        s.has("Take the letter").then_some(())
    })?;
    ctx.moment("A new game: Ysabel holds out her letter", 1, &street.frame)?;
    Ok(())
}

/// Confirms that the letter's words are on screen, and records it once.
pub fn read_letter(ctx: &mut Ctx) -> Res<Seen> {
    let (seen, fraction) = wait_for(ctx, "the letter's words", |s| {
        let f = ocr::fraction_present(&s.words, LETTER);
        (f >= READ_ENOUGH && s.has("Heron Bridge")).then_some(f)
    })?;
    ctx.moment("Ysabel's letter about the toll ledger", 1, &seen.frame)?;
    ctx.ev.event(
        "letter_text_confirmed",
        json!({"fraction": fraction, "method": "ocr"}),
    )?;
    Ok(seen)
}

/// Takes the letter, opens it, reads it and folds it away.
pub fn take_the_letter(ctx: &mut Ctx) -> Res<()> {
    step(
        ctx,
        &Step::tap("take the letter", "Take the letter", &["Break the seal"]).key("e"),
    )?;
    step(
        ctx,
        &Step::tap("break the seal", "Break the seal", &["Fold it away"]).key("e"),
    )?;
    read_letter(ctx)?;
    ctx.human.reading(14);
    step(
        ctx,
        &Step::tap("fold the letter away", "Fold it away", &["Crownmarket"]).gone(&["Fold it away"]),
    )?;
    Ok(())
}

/// Opens the Journal from the street, finds the letter there, and closes it again.
pub fn reread_in_journal(ctx: &mut Ctx) -> Res<()> {
    step(
        ctx,
        &Step::tap("open the Journal", "Journal", &["All entries", "Close journal"])
            .within(Area::HUD_CONTROLS)
            .key("j"),
    )?;
    let (seen, fraction) = wait_for(ctx, "the letter's words in the Journal", |s| {
        let f = ocr::fraction_present(&s.words, LETTER);
        (f >= 0.6).then_some(f)
    })?;
    ctx.log_decision(
        "read the letter again",
        &seen.frame,
        json!({"fraction": fraction}),
    )?;
    ctx.human.reading(14);
    step(
        ctx,
        // "Close journal" on the desktop, "Close" at the top of the phone's page.
        &Step::tap("close the Journal", "Close", &["Crownmarket"])
            .gone(&["All entries"])
            .key("j"),
    )?;
    Ok(())
}

fn drive(ctx: &mut Ctx) -> Res<String> {
    new_game(ctx)?;
    take_the_letter(ctx)?;
    reread_in_journal(ctx)?;
    ctx.ev.event("returned_to_street", json!({"method": "ocr"}))?;
    Ok("opening complete: New Game, letter taken, opened and read by OCR, found again in the Journal, back on the street".into())
}
