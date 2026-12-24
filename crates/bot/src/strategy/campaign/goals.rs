//! What a route sets out to do, and how each thing is done from whatever screen is showing.

use super::{Route, Screen, Witnessed, classify, press, signature, text, walk};
use crate::Res;
use crate::frame::Rect;
use crate::perceive::ocr;
use crate::strategy::Ctx;
use crate::strategy::pilot::{Act, Area, Seen, act, settle, wait_for};
use serde_json::json;

#[derive(Clone, Copy)]
pub enum Goal {
    /// Say to `who` the offered thing whose words include all of `words`.
    Say {
        who: &'static str,
        words: &'static [&'static str],
    },
    /// Keep the grain promise: lock the reserve away.
    FundReserve,
    /// Take the seat at the council, open on `theme`, answer the challenge with `answer`, and hear the result.
    Council {
        theme: &'static str,
        answer: &'static str,
    },
    /// Reopen the tolls on the old arrangement, as promised to the treasurer.
    ReopenTolls,
}

const CHAPEL_AND_GUILD: [Goal; 2] = [
    Goal::Say {
        who: "Sir Hugh",
        words: &["make", "guild master"],
    },
    Goal::Say {
        who: "Bishop Oren",
        words: &["promise", "chapel"],
    },
];
const BREAD: Goal = Goal::Council {
    theme: "counting loaves",
    answer: "tell you all of it",
};

pub static BARGAIN: Route = Route {
    name: "bargain",
    goals: &[
        Goal::Say {
            who: "Lord Beran",
            words: &["promise", "tolls"],
        },
        CHAPEL_AND_GUILD[0],
        CHAPEL_AND_GUILD[1],
        BREAD,
        Goal::ReopenTolls,
    ],
    win: true,
};

pub static FAMILY: Route = Route {
    name: "family",
    goals: &[
        Goal::Say {
            who: "Lady Elinor",
            words: &["grain stores"],
        },
        Goal::Say {
            who: "Lady Maud",
            words: &["promise", "measures"],
        },
        Goal::FundReserve,
        CHAPEL_AND_GUILD[0],
        CHAPEL_AND_GUILD[1],
        BREAD,
    ],
    win: true,
};

pub static DEFEAT: Route = Route {
    name: "defeat",
    goals: &[],
    win: false,
};

/// Words that only the council's own choices carry.
pub const SITTING: [&str; 7] = [
    "Votes cast",
    "I am ready",
    "counting loaves",
    "tell you all of it",
    "nothing more to show",
    "Call the next name",
    "Rise from the table",
];
/// The way out once the roll is done; its other words are not always read.
const RISE: &str = "Rise";

#[derive(Default)]
pub struct Progress {
    /// Goals met so far.
    pub step: usize,
    pub winter_read: bool,
    /// Looks at further lines of talk, at the other matters, and at further pages of them.
    beats: u32,
    other: bool,
    pages: u32,
    misses: u32,
    /// Walk to the person once arrived where they are, and picture the talk once.
    walk: bool,
    pictured: bool,
    tabs: u32,
    at_chamber: bool,
    seated: bool,
}

impl Progress {
    /// The first goal not met, in words.
    pub fn open(&self, goals: &[Goal]) -> Option<String> {
        goals.get(self.step).map(describe)
    }

    fn met(&mut self) {
        *self = Progress {
            step: self.step + 1,
            winter_read: self.winter_read,
            ..Progress::default()
        };
    }
}

fn describe(goal: &Goal) -> String {
    match goal {
        Goal::Say { who, words } => format!("say '{}' to {who}", words.join(" ")),
        Goal::FundReserve => "lock away the grain reserve".into(),
        Goal::Council { .. } => "attend the council".into(),
        Goal::ReopenTolls => "reopen the tolls".into(),
    }
}

/// Where a speaker is named.
const SPEAKER: Area = Area {
    x0: 0,
    y0: 15,
    x1: 48,
    y1: 100,
};

/// Where the column of choices begins, in hundredths of the width. A talk keeps its replies on the right of the
/// street; a long list takes the whole page, and has no "Speaking" plaque.
fn column(seen: &Seen) -> u32 {
    if seen.has("Speaking") { 47 } else { 0 }
}

/// The choice whose label and note together hold every one of `words`: its label's place, and all it says.
fn choice(seen: &Seen, words: &[&str]) -> Option<(Rect, String)> {
    let (width, height) = (seen.frame.w, seen.frame.h);
    // A talk's two tabs stand over its choices. What is read there, or between them and the first choice, is no
    // part of it.
    let top = seen.find_in("Other matters", Area::ALL).map_or(0, |r| r.y + r.h);
    let mut lines: Vec<_> = ocr::text_lines(&seen.words)
        .into_iter()
        .filter(|l| l.conf > 30.0 && l.rect.center().x as u32 * 100 > width * column(seen))
        .filter(|l| l.rect.y >= top && l.text.chars().filter(|c| c.is_alphabetic()).count() >= 4)
        .collect();
    lines.sort_by_key(|l| l.rect.y);
    let mut blocks: Vec<(Rect, u32, String)> = Vec::new();
    for l in lines {
        match blocks.last_mut() {
            Some((_, bottom, all)) if l.rect.y <= *bottom + height / 45 => {
                *bottom = (*bottom).max(l.rect.y + l.rect.h);
                all.push(' ');
                all.push_str(&l.text.to_lowercase());
            }
            _ => blocks.push((l.rect, l.rect.y + l.rect.h, l.text.to_lowercase())),
        }
    }
    blocks
        .into_iter()
        .find(|(_, _, all)| words.iter().all(|w| all.contains(w)))
        .map(|(label, _, all)| (label, all))
}

/// Whether a choice now says something else than it did, more than a word or two read differently: taken, its note
/// says why it cannot be taken again.
fn says_otherwise(before: &str, now: &str) -> bool {
    let a: Vec<&str> = before.split_whitespace().collect();
    let kept = now.split_whitespace().filter(|w| a.contains(w)).count();
    kept * 3 < a.len() * 2
}

/// Takes the one step toward the current goal that this screen allows. `false` leaves the screen to the ordinary
/// handling: there is no goal left, or the screen is not one the goal has a say in.
pub fn pursue(ctx: &mut Ctx, seen: &Seen, screen: Screen, goals: &[Goal], w: &mut Witnessed) -> Res<bool> {
    let Some(&goal) = goals.get(w.progress.step) else {
        return Ok(false);
    };
    // Questions, news and the pages between seasons are answered the same way whatever is being sought.
    if matches!(
        screen,
        Screen::Title
            | Screen::Confirm
            | Screen::News
            | Screen::Aftermath
            | Screen::Meanwhile
            | Screen::Journal
            | Screen::Heir
            | Screen::Ending
            | Screen::Credits
    ) {
        return Ok(false);
    }
    match goal {
        Goal::Say { who, words } => say(ctx, seen, screen, who, words, w)?,
        Goal::FundReserve => fund(ctx, seen, screen, w)?,
        Goal::Council { theme, answer } => council(ctx, seen, screen, theme, answer, w)?,
        Goal::ReopenTolls => reopen(ctx, seen, screen, w)?,
    }
    Ok(true)
}

fn met(ctx: &mut Ctx, goal: &str, read: &Seen, w: &mut Witnessed) -> Res<()> {
    ctx.ev
        .event("goal_met", json!({"goal": goal, "read": text(read)}))?;
    ctx.log_decision("goal met", &read.frame, json!({"goal": goal}))?;
    w.progress.met();
    Ok(())
}

/// From the street or a page with nothing to offer this goal, towards the errand that does.
fn errand(ctx: &mut Ctx, seen: &Seen, screen: Screen, row: &str) -> Res<()> {
    match screen {
        Screen::Street => press(ctx, seen, "open the errands", "Errands", Some("q")),
        Screen::Errands => press(ctx, seen, "choose an errand", row, None),
        _ => press(ctx, seen, "leave the page", "Leave", Some("Escape")),
    }
}

fn say(ctx: &mut Ctx, seen: &Seen, screen: Screen, who: &str, words: &[&str], w: &mut Witnessed) -> Res<()> {
    let p = &mut w.progress;
    match screen {
        Screen::Speaking if seen.find_in(who, SPEAKER).is_none() => {
            press(ctx, seen, "leave the talk with someone else", "Leave", None)
        }
        Screen::Speaking if seen.has("is not here") => {
            p.walk = ctx.has_keys();
            press(ctx, seen, "go to them", "Go to", None)
        }
        Screen::Speaking => {
            p.walk = false;
            if !p.pictured {
                p.pictured = true;
                ctx.moment(&format!("Speaking with {who}"), 1, &seen.frame)?;
            }
            if let Some((at, said)) = choice(seen, words) {
                let before = signature(seen);
                act(ctx, seen, "say what the goal needs", words[0], at, Act::Tap)?;
                settle(ctx, seen, signature)?;
                let now = ctx.see()?;
                let taken = choice(&now, words).is_none_or(|(_, now)| says_otherwise(&said, &now));
                if signature(&now) != before && taken {
                    let goal = format!("say '{}' to {who}", words.join(" "));
                    met(ctx, &goal, &now, w)?;
                    let after = ctx.see()?;
                    if classify(&after) == Some(Screen::Speaking) {
                        press(ctx, &after, "take leave", "Leave", None)?;
                    }
                } else {
                    w.progress.misses += 1;
                    if w.progress.misses > 2 {
                        return Err(format!("{who} would not take '{}'", words.join(" ")).into());
                    }
                }
                Ok(())
            } else if seen.has("More choices") && p.pages < 3 {
                p.pages += 1;
                turn(ctx, seen, "see more choices", "More choices")
            } else if seen.has("Something else on your mind") && p.beats < 3 {
                p.beats += 1;
                turn(ctx, seen, "ask what else", "Something else on your mind")
            } else if seen.has("Other matters") && !p.other {
                p.other = true;
                turn(ctx, seen, "look at other matters", "Other matters")
            } else {
                Err(format!("{who} offers nothing about '{}'", words.join(" ")).into())
            }
        }
        Screen::People => {
            if seen.find_in(who, Area::ALL).is_some() {
                press(ctx, seen, "choose the person", who, None)
            } else if p.tabs < 4 {
                p.tabs += 1;
                let tab = if seen.has("usually at") {
                    "Here"
                } else {
                    "Elsewhere"
                };
                press(ctx, seen, "look at the other list", tab, None)
            } else {
                Err(format!("{who} is in neither list of people").into())
            }
        }
        Screen::Street if p.walk => {
            p.walk = false;
            walk::up_to(ctx, who, &format!("On foot to {who}"))?;
            Ok(())
        }
        _ => errand(ctx, seen, screen, "People"),
    }
}

/// What is written in the column of choices, long and surely read lines only.
fn offered(seen: &Seen) -> Vec<String> {
    ocr::text_lines(&seen.words)
        .into_iter()
        .filter(|l| l.conf > 80.0 && l.rect.center().x as u32 * 100 > seen.frame.w * column(seen))
        .filter(|l| l.text.len() >= 12)
        .map(|l| l.text.to_lowercase())
        .collect()
}

/// Presses a control that turns the list of choices over, and waits until most of what was offered is gone. One
/// word read differently is not a turned page.
fn turn(ctx: &mut Ctx, seen: &Seen, why: &str, target: &str) -> Res<()> {
    let before = offered(seen);
    let at = seen
        .find_in(target, Area::ALL)
        .ok_or_else(|| format!("'{target}' is not on the screen to {why}"))?;
    act(ctx, seen, why, target, at, Act::Tap)?;
    wait_for(ctx, "other choices", |s| {
        let now = offered(s);
        let kept = before.iter().filter(|l| now.contains(l)).count();
        (!now.is_empty() && kept * 2 <= before.len()).then_some(())
    })?;
    Ok(())
}

fn fund(ctx: &mut Ctx, seen: &Seen, screen: Screen, w: &mut Witnessed) -> Res<()> {
    if screen != Screen::Affairs {
        return errand(ctx, seen, screen, "Affairs");
    }
    if !seen.has("Goldacre stores") {
        return press(ctx, seen, "turn to the promises", "Promises", None);
    }
    if seen.has("Go to the grain stores") {
        return press(
            ctx,
            seen,
            "go to the grain stores",
            "Go to the grain stores",
            None,
        );
    }
    ctx.ev.event("stores_before", json!({"read": text(seen)}))?;
    ctx.log_decision("read the stores before", &seen.frame, json!({}))?;
    press(
        ctx,
        seen,
        "lock away the reserve",
        "Lock away the grain reserve",
        None,
    )?;
    let now = ctx.see()?;
    if now.has("Lock away the grain reserve") {
        w.progress.misses += 1;
        if w.progress.misses > 2 {
            return Err("the reserve could not be locked away".into());
        }
        return Ok(());
    }
    ctx.ev.event("reserve_funded", json!({"read": text(&now)}))?;
    met(ctx, "lock away the grain reserve", &now, w)
}

fn council(
    ctx: &mut Ctx,
    seen: &Seen,
    screen: Screen,
    theme: &str,
    answer: &str,
    w: &mut Witnessed,
) -> Res<()> {
    let p = &mut w.progress;
    if screen == Screen::Sitting {
        if !p.seated {
            p.seated = true;
            ctx.moment("The council sits: Edric takes his seat", 1, &seen.frame)?;
        }
        if (seen.has("is Warden") || seen.has("elected")) && !w.won {
            if seen.has("Edric is Warden") || seen.has("Edric has") || !seen.has("Rolf is Warden") {
                w.won = true;
            } else {
                return Err("the council gave the wardenship to Rolf".into());
            }
            ctx.ev.event("council_won", json!({"read": text(seen)}))?;
            ctx.moment("The vote: Edric is Warden", 1, &seen.frame)?;
            ctx.log_decision("read the result", &seen.frame, json!({}))?;
        }
        let Some(say) = [
            "I am ready",
            theme,
            answer,
            "nothing more to show",
            "Call the next name",
            RISE,
        ]
        .into_iter()
        .find(|c| seen.has(c)) else {
            return Err("the council offers nothing this route would say".into());
        };
        press(ctx, seen, "speak at the council", say, None)?;
        if say == RISE {
            if !w.won {
                return Err("rose from the table without having read that the vote was won".into());
            }
            let now = ctx.see()?;
            return met(ctx, "attend the council", &now, w);
        }
        return Ok(());
    }
    match screen {
        Screen::Street if seen.has("Take your seat") => {
            press(ctx, seen, "take the seat", "Take your seat", Some("e"))
        }
        Screen::Travel => {
            if choice_anywhere(seen, "council chamber", "You are here") {
                p.at_chamber = true;
                press(ctx, seen, "leave the travel page", "Leave", Some("Escape"))
            } else {
                press(
                    ctx,
                    seen,
                    "go to the council chamber",
                    "The council chamber",
                    None,
                )?;
                w.progress.at_chamber = true;
                Ok(())
            }
        }
        Screen::Wait if seen.has("Until the chamber opens") => press(
            ctx,
            seen,
            "wait for the chamber to open",
            "Until the chamber opens",
            None,
        ),
        Screen::Wait => Err("the chamber is open and no seat is offered".into()),
        Screen::Errands => errand(ctx, seen, screen, if p.at_chamber { "Wait" } else { "Travel" }),
        _ => errand(ctx, seen, screen, "Travel"),
    }
}

/// Whether `note` stands just under `label`, as a choice's own note does.
fn choice_anywhere(seen: &Seen, label: &str, note: &str) -> bool {
    match (seen.find_in(label, Area::ALL), seen.find_in(note, Area::ALL)) {
        (Some(l), Some(n)) => n.y >= l.y && n.y < l.y + l.h * 3 && n.x.abs_diff(l.x) < seen.frame.w / 8,
        _ => false,
    }
}

fn reopen(ctx: &mut Ctx, seen: &Seen, screen: Screen, w: &mut Witnessed) -> Res<()> {
    if seen.has("Tolls running") {
        ctx.ev.event("tolls_reopened", json!({"read": text(seen)}))?;
        ctx.moment_later("The tolls reopened, as promised", 2);
        return met(ctx, "reopen the tolls", seen, w);
    }
    // The tollhouse offers to open them, and then asks which way.
    if seen.has("on the old arrangement") {
        w.progress.misses += 1;
        if w.progress.misses > 2 {
            return Err("the tolls could not be reopened".into());
        }
        ctx.moment("At the tollhouse: which way to open the bridge", 2, &seen.frame)?;
        let why = "reopen the tolls as promised";
        return press(ctx, seen, why, "on the old arrangement", None);
    }
    if seen.has("Open the tolls") {
        let key = (screen == Screen::Street).then_some("e");
        return press(ctx, seen, "open the tolls", "Open the tolls", key);
    }
    if screen != Screen::Affairs {
        return errand(ctx, seen, screen, "Affairs");
    }
    // Away from the tollhouse the bridge page offers only the way there.
    if seen.has("Go to the tollhouse") {
        return press(ctx, seen, "go to the tollhouse", "Go to the tollhouse", None);
    }
    press(ctx, seen, "turn to the bridge", "Bridge", None)
}

#[cfg(test)]
mod tests {
    use super::says_otherwise;

    #[test]
    fn a_taken_choice_says_otherwise_and_a_misread_word_does_not() {
        let offer = "make them guild master costs 15 influence and 4 gold a month from crownmarket";
        assert!(!says_otherwise(offer, &offer.replace("month", "rnonth")));
        assert!(says_otherwise(
            offer,
            "make them guild master that office has already been given."
        ));
    }
}
