//! Going on foot, as a person does: hold W, turn the view with the mouse, and watch the name card that the game
//! shows for whoever stands in front.

use crate::Res;
use crate::backend::Input;
use crate::frame::Point;
use crate::perceive::change_score;
use crate::strategy::Ctx;
use crate::strategy::pilot::{Area, Seen};
use serde_json::json;
use std::time::{Duration, Instant};

/// Looks and steps before giving up and going back to the menus.
const TRIES: u32 = 4;
/// Where the card for the person in front is shown: below the compass, above the foot of the screen.
const CARD: Area = Area {
    x0: 0,
    y0: 40,
    x1: 100,
    y1: 88,
};

fn card_of(seen: &Seen, name: &str) -> bool {
    // The card says the given name of "Lord Beran" as "Lord Beran Holt", and "Piers" as "Piers Holt".
    seen.find_in(name, CARD).is_some() && ["Speak", "Hear"].iter().any(|t| seen.find_in(t, CARD).is_some())
}

fn key(ctx: &mut Ctx, name: &str, down: bool) -> Res<()> {
    ctx.backend.send(Input::Key {
        name: name.into(),
        down,
    })
}

/// Holds W for `long`, turning by `turn` pixels of mouse movement on each picture. The pictures taken meanwhile go
/// into the video.
fn stride(ctx: &mut Ctx, long: Duration, turn: i32) -> Res<()> {
    ctx.ev.event(
        "input",
        json!({"hold": "w", "ms": long.as_millis() as u64, "mouse_dx_per_look": turn}),
    )?;
    key(ctx, "w", true)?;
    let until = Instant::now() + long;
    let held = (|| -> Res<()> {
        while Instant::now() < until {
            if turn != 0 {
                ctx.backend.send(Input::MouseRelative { dx: turn, dy: 0 })?;
            }
            ctx.observe()?;
            std::thread::sleep(Duration::from_millis(500));
        }
        Ok(())
    })();
    key(ctx, "w", false)?;
    held
}

/// From the open street, walks toward `name` until their card is shown, then speaks to them. Says whether it got
/// there; if not, the view is left on the errands, which also gives the pointer back.
pub fn up_to(ctx: &mut Ctx, name: &str, caption: &str) -> Res<bool> {
    let start = ctx.see()?;
    // A click on the open view, clear of every control, takes hold of the mouse for looking about.
    let at = Point {
        x: (start.frame.w * 89 / 100) as i32,
        y: (start.frame.h * 37 / 100) as i32,
    };
    ctx.ev.event("input", json!({"click_to_look": [at.x, at.y]}))?;
    ctx.human.tap(ctx.backend, at)?;
    let mut reached = false;
    let mut walked = 0;
    for turn_no in 0..TRIES {
        let seen = ctx.see()?;
        if seen.find_in("Menu", Area::ALL).is_none() {
            break;
        }
        let found = card_of(&seen, name);
        if found && walked > 0 {
            reached = true;
        } else {
            // Toward them if the card names them already, else sweeping wider to one side and then the other.
            let turn = match (found, turn_no) {
                (true, _) | (false, 0) => 0,
                (false, n) if n % 2 == 1 => 12 * n as i32,
                (false, n) => -12 * n as i32,
            };
            stride(ctx, Duration::from_secs(4), turn)?;
            walked += 1;
            continue;
        }
        ctx.moment(caption, 2, &seen.frame)?;
        ctx.log_decision("walked up to them", &seen.frame, json!({"to": name}))?;
        break;
    }
    let end = ctx.see()?;
    ctx.ev.event(
        "walked",
        json!({"to": name, "reached": reached, "strides": walked,
            "picture_change": change_score(&start.frame, &end.frame)}),
    )?;
    // E speaks to the person on the card; Q opens the errands. Either gives the pointer back.
    let out = if reached { "e" } else { "q" };
    ctx.ev.event("input", json!({"key": out}))?;
    key(ctx, out, true)?;
    std::thread::sleep(Duration::from_millis(120));
    key(ctx, out, false)?;
    let now = Instant::now();
    while now.elapsed() < Duration::from_secs(90) {
        let seen = ctx.see()?;
        if seen.has("Leave") || seen.has("Errands") && seen.has("Travel") {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Ok(reached)
}
