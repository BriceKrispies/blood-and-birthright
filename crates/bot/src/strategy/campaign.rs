//! The runs of section 9, played by looking at each screen and doing what that screen calls for. A route is a short
//! list of goals in the player's terms (say this to that person, fund that promise, sit at the council), and the
//! same way of getting about serves every goal: the errands, the list of people, the travel and waiting pages. After
//! the vote all routes answer what is put to them, let the years go by, settle the bridge as Hugh, read the
//! chronicle and the credits, and return to the title.
//!
//! The goals are the author's own, written with knowledge of the rules. What the bot does at any moment depends
//! only on the words on the screen and on what it has already seen itself do.

mod goals;
mod walk;

use super::pilot::{Act, Area, Seen, act, settle, wait_for};
use super::{Ctx, Outcome, Scenario, opening};
use crate::Res;
use crate::frame::Rect;
use crate::perceive::ocr;
use serde_json::json;

/// More screens than any route needs: beyond this the run is going round in circles.
const MOST_ACTIONS: u32 = 420;

pub use goals::{BARGAIN, DEFEAT, FAMILY};

pub struct Route {
    pub name: &'static str,
    goals: &'static [goals::Goal],
    /// Whether the route means to win the vote; the other one means to lose it.
    win: bool,
}

impl Scenario for &'static Route {
    fn name(&self) -> &'static str {
        self.name
    }

    fn run(&self, ctx: &mut Ctx) -> Outcome {
        match drive(ctx, self) {
            Ok(reason) => Outcome::success(reason),
            Err(e) => Outcome::failed(e.to_string()),
        }
    }
}

/// What the run has witnessed, so far.
#[derive(Default)]
struct Witnessed {
    progress: goals::Progress,
    won: bool,
    vote_lost: bool,
    heir: bool,
    chronicle: bool,
    credits: bool,
    /// Matters answered during the opposition winter.
    answered: u32,
    /// Which choice to try next when the last one changed nothing.
    choice: usize,
    spoke_with_holt: bool,
    /// Walk up to Piers Holt at the tollhouse before hearing him.
    walk_to_holt: bool,
    settle_tries: usize,
    /// The number of holdings the Estates map gave before the vote and after it was lost.
    lands_before: Option<u32>,
    lands_after: Option<u32>,
}

fn drive(ctx: &mut Ctx, route: &Route) -> Res<String> {
    opening::new_game(ctx)?;
    opening::take_the_letter(ctx)?;
    let mut w = Witnessed::default();
    let mut last = String::new();
    let mut same = 0;
    for _ in 0..MOST_ACTIONS {
        let (seen, screen) = wait_for(ctx, "a screen the strategy knows", classify)?;
        let signature = format!("{} {}", signature(&seen), w.progress.step);
        same = if signature == last { same + 1 } else { 0 };
        last = signature;
        if same >= 4 {
            return Err(format!("the same screen came back four times at {screen:?}").into());
        }
        ctx.ev.event("screen", json!({"kind": format!("{screen:?}")}))?;
        if matches!(screen, Screen::Street | Screen::Speaking | Screen::Matter) {
            ctx.scene(&seen.frame)?;
        }
        if screen == Screen::Title {
            if w.chronicle && w.credits {
                if let Some(goal) = w.progress.open(route.goals) {
                    return Err(format!("back at the title with a goal not met: {goal}").into());
                }
                if route.win && !w.won {
                    return Err("back at the title without ever having read that the vote was won".into());
                }
                if !route.win && !w.vote_lost {
                    return Err("back at the title without ever having read that the vote was lost".into());
                }
                if !route.win && w.lands_after.is_none() {
                    return Err("back at the title without having read the Vale lands after the vote".into());
                }
                ctx.ev.event("returned_to_title", json!({"method": "ocr"}))?;
                ctx.moment("Back at the title", 2, &seen.frame)?;
                return Ok(format!(
                    "{} run complete: vote {}, {} matters answered, heir played, bridge settled, chronicle and \
                     credits read, back at the title",
                    route.name,
                    if route.win { "won" } else { "lost" },
                    w.answered
                ));
            }
            return Err("the title screen came back before the story ended".into());
        }
        if !goals::pursue(ctx, &seen, screen, route.goals, &mut w)? {
            handle(ctx, &seen, screen, route, &mut w)?;
        }
    }
    Err(format!("{MOST_ACTIONS} actions did not reach the end").into())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Title,
    Confirm,
    News,
    /// Ysabel's offer to talk the result over, after the vote.
    Aftermath,
    /// The page that says what went by while time passed.
    Meanwhile,
    Heir,
    /// A scene told line by line: the company's claim, the table, the last words.
    Told,
    /// The terms of the charter, one of which Hugh seals.
    Seal,
    /// The list of people, here or elsewhere.
    People,
    Travel,
    Wait,
    /// The council in session.
    Sitting,
    Ending,
    Credits,
    Affairs,
    Errands,
    Speaking,
    /// A matter put to the player as talk, under its own title.
    Matter,
    Journal,
    Estates,
    /// One of the house's other management pages, with the tab bar.
    Management,
    Street,
}

/// The headings of the scenes that are heard one line at a time.
const SCENES: [&str; 7] = [
    "The seal",
    "At the table",
    "company's claim",
    "remembers",
    "Holt's answer",
    "Sealed",
    "The house passes",
];

/// A line of Holt's claim that waits for a reply before the scene goes on: no button yet, only things to say.
fn answerable(s: &Seen) -> bool {
    s.has("company's claim") && s.has("Leave") && !s.has("Menu") && !s.has("Go on")
}

/// Takes a scene's one button, or says the first reply where the line waits for one. It stands at the lower right; the plate at the top can say "go on" as well.
fn told(ctx: &mut Ctx, seen: &Seen, w: &mut Witnessed) -> Res<()> {
    if !w.spoke_with_holt && seen.has("company's claim") {
        w.spoke_with_holt = true;
        ctx.ev.event("heard_holt", json!({"read": text(seen)}))?;
        ctx.moment("Piers Holt lays his claim to Heron Bridge", 1, &seen.frame)?;
    }
    if seen.has("Read the terms") {
        ctx.moment("Hugh sits down to the charter", 1, &seen.frame)?;
    }
    let below = Area {
        x0: 45,
        y0: 35,
        x1: 100,
        y1: 100,
    };
    for label in ["Read the terms", "See the bridge", "Back to the table", "Go on"] {
        if let Some(at) = seen.find_in(label, below) {
            act(ctx, seen, "hear the scene on", label, at, Act::Tap)?;
            return settle(ctx, seen, signature);
        }
    }
    // The replies stand under the Leave button, on the right.
    let under = seen.find_in("Leave", Area::ALL).map(|r| r.y + r.h);
    let reply = under.and_then(|under| {
        ocr::text_lines(&seen.words)
            .into_iter()
            .filter(|l| {
                l.conf > 60.0
                    && l.rect.y > under
                    && l.rect.center().x as u32 * 100 > seen.frame.w * 55
                    && l.text.chars().filter(|c| c.is_alphabetic()).count() >= 4
            })
            .min_by_key(|l| l.rect.y)
    });
    if let Some(reply) = reply {
        act(ctx, seen, "answer Holt", &reply.text, reply.rect, Act::Tap)?;
        return settle(ctx, seen, signature);
    }
    Err("a scene is being told with no button to go on".into())
}

fn classify(s: &Seen) -> Option<Screen> {
    Some(if s.has("No, stay") {
        Screen::Confirm
    } else if s.has("Send the rider") {
        Screen::News
    } else if s.has("Not now") {
        Screen::Aftermath
    } else if s.has("Go out into") {
        Screen::Meanwhile
    } else if s.has("Take up the house") {
        Screen::Heir
    } else if s.has("Read the terms")
        || s.has("See the bridge")
        || s.has("Back to the table")
        || (s.has("Go on") && SCENES.iter().any(|t| s.has(t)))
        || (answerable(s))
    {
        Screen::Told
    } else if s.has("Set your seal") || (s.has("The seal") && s.has("renew the company")) {
        Screen::Seal
    } else if s.has("Return to title") {
        Screen::Ending
    } else if s.has("Alegreya") || s.has("MakeHuman") {
        Screen::Credits
    } else if s.has("Affairs of the house") {
        Screen::Affairs
    } else if s.has("holdings") && (s.has("Monthly income") || s.has("Vale Lands")) {
        Screen::Estates
    } else if s.has("Overview") && s.has("Council") && s.has("Estates") {
        Screen::Management
    } else if s.has("All entries") {
        Screen::Journal
    } else if goals::SITTING.iter().any(|p| s.has(p)) {
        Screen::Sitting
    } else if s.has("For an hour") {
        Screen::Wait
    } else if s.has("Elsewhere") && !s.has("Go elsewhere") {
        Screen::People
    } else if s.has("Oakwood") && s.has("Goldacre") && s.has("Vale Keep") && s.has("Esc") {
        Screen::Travel
    } else if s.has("Leave")
        && ["Speaking", "Other matters", "Reply", "is not here"]
            .iter()
            .any(|t| s.has(t))
    {
        Screen::Speaking
    } else if s.has("Leave") && s.has("Esc") && !s.has("Menu") {
        Screen::Matter
    } else if s.has("Errands") && s.has("Travel") && s.has("Affairs") {
        Screen::Errands
    } else if s.has("New Game") {
        Screen::Title
    } else if s.has("Menu") {
        Screen::Street
    } else {
        return None;
    })
}

/// The kind of screen and the sure words on it, to tell whether anything has changed. The street is only "the
/// street": its picture moves all the time, and a key that opens something there must not be pressed again while
/// the game is still answering. A picture in between two screens gives nothing.
fn signature(s: &Seen) -> String {
    let Some(screen) = classify(s) else {
        return String::new();
    };
    // Both lie over the moving street, so their words alone cannot say that anything happened.
    if matches!(screen, Screen::Street | Screen::Errands) {
        return format!("{screen:?} screen, the street behind it");
    }
    let mut words: Vec<String> = s
        .words
        .iter()
        .filter(|w| w.conf > 85.0 && w.text.chars().filter(|c| c.is_alphanumeric()).count() >= 4)
        .map(|w| w.text.to_lowercase())
        .collect();
    words.sort();
    words.dedup();
    format!("{screen:?} screen: {}", words.join(" "))
}

fn handle(ctx: &mut Ctx, seen: &Seen, screen: Screen, route: &Route, w: &mut Witnessed) -> Res<()> {
    match screen {
        // The words on the gold button are often read without the "Yes,".
        Screen::Confirm => confirm(ctx, seen),
        Screen::News => {
            let read = text(seen);
            if !w.vote_lost && read.contains("Rolf is Warden") {
                w.vote_lost = true;
                ctx.ev.event("vote_lost", json!({"read": read}))?;
            }
            press(ctx, seen, "send the rider away", "Send the rider", None)
        }
        // Her three ways forward are offers, not duties: the strategy goes straight to the winter.
        Screen::Aftermath => {
            // The line is small and light, so it is matched among all the words read, sure or not.
            if !w.vote_lost && seen.has("gave it to Rolf") {
                w.vote_lost = true;
                ctx.ev.event("vote_lost", json!({"read": text(seen)}))?;
            }
            ctx.ev.event("aftermath_page", json!({"read": text(seen)}))?;
            press(
                ctx,
                seen,
                "leave the talk about the vote",
                "Not now",
                Some("Escape"),
            )
        }
        Screen::Meanwhile => {
            let read = text(seen);
            if !w.progress.winter_read && read.contains("December 1462") {
                w.progress.winter_read = true;
                ctx.ev.event(
                    "first_winter",
                    json!({"hungry": read.contains("short and hungry"), "read": read}),
                )?;
                ctx.log_decision("read the first winter", &seen.frame, json!({}))?;
            }
            ctx.ev.event("meanwhile_page", json!({"read": read}))?;
            ctx.moment("Time passes: the season's page", 3, &seen.frame)?;
            press(ctx, seen, "go out into the new season", "Go out into", None)
        }
        Screen::Heir => {
            w.heir = true;
            ctx.moment("Edric Vale is dead: the house passes to Hugh", 1, &seen.frame)?;
            ctx.moment_later("Hugh Vale takes up the house", 1);
            ctx.ev.event("heir_page", json!({"read": text(seen)}))?;
            press(ctx, seen, "take up the house", "Take up the house", None)
        }
        Screen::Ending => {
            if !w.heir {
                return Err("an ending appeared before Hugh took up the house".into());
            }
            if !w.chronicle {
                w.chronicle = true;
                let title = ocr::text_lines(&seen.words)
                    .into_iter()
                    .find(|l| l.conf > 60.0 && l.text.len() > 6)
                    .map_or_else(String::new, |l| l.text);
                ctx.moment(&format!("The family chronicle: {title}"), 1, &seen.frame)?;
                ctx.ev.event("chronicle", json!({"read": text(seen)}))?;
                ctx.log_decision("read the chronicle", &seen.frame, json!({}))?;
                ctx.human.reading(14);
            }
            ctx.ev.event("chronicle_page", json!({"read": text(seen)}))?;
            if w.credits {
                press(ctx, seen, "return to the title", "Return to title", None)
            } else {
                press(ctx, seen, "open the credits", "Credits", None)
            }
        }
        Screen::Credits => {
            w.credits = true;
            ctx.ev.event("credits_shown", json!({"read": text(seen)}))?;
            press(ctx, seen, "close the credits", "Close", None)
        }
        Screen::Told => told(ctx, seen, w),
        Screen::Seal => {
            w.settle_tries += 1;
            if w.settle_tries > 6 {
                return Err("the company's lease could not be sealed".into());
            }
            // First the words are said and the table answers; only then is the seal set.
            if seen.has("Set your seal") {
                ctx.moment("The seal set to the company's lease", 1, &seen.frame)?;
                press(ctx, seen, "set the seal", "Set your seal", None)?;
                ctx.moment_later("The bridge settled", 1);
                return Ok(());
            }
            ctx.moment("The seal: what becomes of Heron Bridge", 1, &seen.frame)?;
            press(ctx, seen, "say the seal", "renew the company", None)
        }
        Screen::Errands => press(ctx, seen, "open the affairs of the house", "Affairs", None),
        // The map of the Vale lands is read before the vote and again once it is lost.
        Screen::Street
            if !route.win && (w.lands_before.is_none() || (w.vote_lost && w.lands_after.is_none())) =>
        {
            // A keyboard opens the map at once; a phone goes by the house's pages.
            if ctx.has_keys() {
                press(ctx, seen, "look at the Vale lands", "Estates", Some("m"))
            } else {
                press(ctx, seen, "open the house's pages", "Dynasty", None)
            }
        }
        Screen::Management => {
            if !route.win && (w.lands_before.is_none() || (w.vote_lost && w.lands_after.is_none())) {
                press(ctx, seen, "turn to the Estates", "Estates", None)
            } else {
                press(ctx, seen, "close the page", "Close", Some("Escape"))
            }
        }
        // Hugh walks up to the man who claims the bridge, to hear him face to face.
        Screen::Street if w.walk_to_holt && !w.spoke_with_holt => {
            w.walk_to_holt = false;
            walk::up_to(ctx, "Piers", "Hugh walks up to Piers Holt at Heron Bridge")?;
            Ok(())
        }
        Screen::Street if seen.has("Hear his claim") => {
            press(ctx, seen, "hear the claim", "Hear his claim", Some("e"))
        }
        Screen::Street if seen.has("Sit down to it") => {
            press(ctx, seen, "sit down to the charter", "Sit down to it", Some("e"))
        }
        // A matter that can be settled here is offered on a card in the street.
        Screen::Street if seen.has("Hear it") => press(ctx, seen, "hear the matter", "Hear it", Some("e")),
        // Everything else goes through the Errands.
        Screen::Street => press(ctx, seen, "open the errands", "Errands", Some("q")),
        Screen::Estates => estates(ctx, seen, w),
        Screen::Speaking => speaking(ctx, seen, w),
        Screen::Matter => matter(ctx, seen, w),
        // Opened by a touch that arrived late, on the news at the foot of a page: put it away again.
        Screen::Journal => press(ctx, seen, "close the Journal", "Close", Some("j")),
        Screen::Affairs => affairs(ctx, seen, w),
        // Pages a goal opened and is done with.
        Screen::People | Screen::Travel | Screen::Wait => {
            press(ctx, seen, "leave the page", "Leave", Some("Escape"))
        }
        Screen::Sitting => Err("the council is sitting and no goal of this route attends it".into()),
        Screen::Title => Ok(()),
    }
}

fn text(seen: &Seen) -> String {
    ocr::text_lines(&seen.words)
        .into_iter()
        .filter(|l| l.conf > 50.0)
        .map(|l| l.text)
        .collect::<Vec<_>>()
        .join(" ")
}

fn press(ctx: &mut Ctx, seen: &Seen, why: &str, target: &str, key: Option<&'static str>) -> Res<()> {
    // A key acts wherever the words are, so a label the screen breaks apart does not stop a keyboard.
    let at = match seen.find_in(target, Area::ALL) {
        Some(r) => r,
        None if key.is_some() && ctx.has_keys() => Rect::new(0, 0, 1, 1),
        None => return Err(format!("'{target}' is not on the screen to {why}").into()),
    };
    let how = key.map_or(Act::Tap, Act::Key);
    act(ctx, seen, why, target, at, how)?;
    settle(ctx, seen, signature)
}

/// Answers "Let the time pass?". The plate at the top can also say "go on" ("The years go on"), so the button is
/// sought only level with "No, stay".
fn confirm(ctx: &mut Ctx, seen: &Seen) -> Res<()> {
    let stay = seen
        .find_in("No, stay", Area::ALL)
        .ok_or("the question has gone")?;
    let top = (stay.y.saturating_sub(stay.h) * 100 / seen.frame.h).min(99);
    let beside = Area {
        x0: (stay.x + stay.w) * 100 / seen.frame.w,
        y0: top,
        x1: 100,
        y1: (top + 10).min(100),
    };
    let at = seen
        .find_in("go on", beside)
        .ok_or("no button to go on beside 'No, stay'")?;
    act(ctx, seen, "confirm", "go on", at, Act::Tap)?;
    settle(ctx, seen, signature)
}

/// The labels of the choices in the right-hand column: the first line of each block of lines there.
fn choices(seen: &Seen) -> Vec<Rect> {
    let (width, height) = (seen.frame.w, seen.frame.h);
    let mut lines: Vec<_> = ocr::text_lines(&seen.words)
        .into_iter()
        .filter(|l| {
            let c = l.rect.center();
            l.conf > 30.0
                && c.x as u32 * 100 > width * 47
                && c.x as u32 * 100 < width * 92
                && c.y as u32 * 100 > height * 21
                && c.y as u32 * 100 < height * 87
                && l.text.chars().filter(|c| c.is_alphabetic()).count() >= 4
        })
        .collect();
    lines.sort_by_key(|l| l.rect.y);
    let mut out: Vec<Rect> = Vec::new();
    let mut bottom = 0;
    for l in lines {
        let fresh = out.is_empty() || l.rect.y > bottom + height / 40;
        bottom = bottom.max(l.rect.y + l.rect.h);
        let lower = l.text.to_lowercase();
        if fresh && !lower.contains("ride to") && !lower.contains("next matter") {
            out.push(l.rect);
        }
    }
    out
}

/// The number written before "holdings" on the Estates map.
fn holdings(seen: &Seen) -> Option<u32> {
    ocr::text_lines(&seen.words).iter().find_map(|l| {
        let before = l
            .text
            .split("holding")
            .next()
            .filter(|b| b.len() < l.text.len())?;
        before.split_whitespace().last()?.parse().ok()
    })
}

fn estates(ctx: &mut Ctx, seen: &Seen, w: &mut Witnessed) -> Res<()> {
    let count = holdings(seen).ok_or("the number of holdings could not be read on the Estates map")?;
    ctx.log_decision("read the Vale lands", &seen.frame, json!({"holdings": count}))?;
    if !w.vote_lost {
        w.lands_before = Some(count);
        ctx.ev.event("lands_before_vote", json!({"holdings": count}))?;
    } else {
        let before = w.lands_before.ok_or("the lands were not read before the vote")?;
        if count < before {
            return Err(
                format!("losing the vote took lands away: {before} holdings before, {count} after").into(),
            );
        }
        w.lands_after = Some(count);
        ctx.ev.event(
            "lands_kept_after_defeat",
            json!({"holdings": count, "before": before}),
        )?;
    }
    if ctx.has_keys() {
        press(ctx, seen, "put the map away", "Estates", Some("m"))
    } else {
        press(ctx, seen, "put the map away", "Close", None)
    }
}

/// Answers a matter put as talk. One that can be put off is put off, so that what the route has already settled
/// stands; otherwise the choices are tried from the first.
fn matter(ctx: &mut Ctx, seen: &Seen, w: &mut Witnessed) -> Res<()> {
    // The answers lie under the way out; what is level with it is the matter's own title.
    let top = seen.find_in("Leave", Area::ALL).map_or(0, |r| r.y + r.h * 2);
    let offered: Vec<Rect> = choices(seen).into_iter().filter(|r| r.y > top).collect();
    let later = ocr::text_lines(&seen.words)
        .into_iter()
        .find(|l| l.text.to_lowercase().contains("put it off"))
        .map(|l| l.rect);
    let at = match later {
        Some(r) if w.choice == 0 => r,
        _ => match offered.get(w.choice) {
            Some(&r) => r,
            // Nothing left to say here: the page is closed.
            None => return press(ctx, seen, "leave the matter", "Leave", Some("Escape")),
        },
    };
    ctx.moment("A decision put to the house", 2, &seen.frame)?;
    act(ctx, seen, "answer the matter put here", "a choice", at, Act::Tap)?;
    settle(ctx, seen, signature)?;
    let now = ctx.see()?;
    // The same answers still standing under it mean that nothing was taken.
    if now.has("Put it off") || now.has("off until spring") || signature(&now) == signature(seen) {
        w.choice += 1;
        if w.choice > 3 {
            return press(ctx, &now, "leave the matter", "Leave", Some("Escape"));
        }
    } else {
        w.choice = 0;
        w.answered += 1;
        ctx.ev.event("matter_answered", json!({"read": text(seen)}))?;
    }
    Ok(())
}

fn affairs(ctx: &mut Ctx, seen: &Seen, w: &mut Witnessed) -> Res<()> {
    if seen.has("Collected") && seen.has("Treasury") {
        ctx.ev.event("bridge_figures", json!({"read": text(seen)}))?;
    }
    // A matter waiting shows its title and the day it falls due, or the ride to where it is settled.
    let bridge = seen.has("Treasury") && seen.has("Tolls");
    let other_page = bridge
        || ["Nothing waits", "Today is", "Goldacre stores"]
            .iter()
            .any(|t| seen.has(t));
    if !other_page && (seen.has("Ride to") || seen.has("Next matter") || text(seen).contains(", by ")) {
        if seen.has("Ride to") {
            return press(ctx, seen, "ride to where the matter is", "Ride to", None);
        }
        // The row of tabs is not among the answers.
        let top = seen.find_in("Promises", Area::ALL).map_or(0, |r| r.y + r.h * 2);
        let offered: Vec<Rect> = choices(seen).into_iter().filter(|r| r.y > top).collect();
        let Some(&at) = offered.get(w.choice) else {
            return Err(format!(
                "none of the {} choices for this matter could be taken",
                offered.len()
            )
            .into());
        };
        let before = signature(seen);
        act(ctx, seen, "answer the matter", "a choice", at, Act::Tap)?;
        settle(ctx, seen, signature)?;
        let now = ctx.see()?;
        if signature(&now) == before {
            w.choice += 1;
        } else {
            w.choice = 0;
            w.answered += 1;
            ctx.ev.event("matter_answered", json!({"read": text(&now)}))?;
            let title = ocr::text_lines(&seen.words)
                .into_iter()
                .find(|l| l.text.contains(", by "))
                .and_then(|l| l.text.split(", by ").next().map(str::to_string))
                .unwrap_or_default();
            ctx.moment_later(format!("Decided: {title}"), 2);
        }
        return Ok(());
    }
    if seen.has("Nothing waits") {
        let tab = if w.heir { "Bridge" } else { "Time" };
        return press(ctx, seen, "turn to the next section", tab, None);
    }
    if seen.has("Today is") {
        if seen.has("Let time pass") {
            if seen.has("Waiting for your answer") || seen.has("Answer what is waiting") {
                return press(ctx, seen, "see what waits", "Waiting", None);
            }
            return press(ctx, seen, "let time pass", "Let time pass", None);
        }
        return press(ctx, seen, "turn to the bridge", "Bridge", None);
    }
    if seen.has("Treasury") && seen.has("Tolls") {
        if !w.heir {
            return press(ctx, seen, "turn to the time", "Time", None);
        }
        if seen.has("Go to the tollhouse") {
            w.walk_to_holt = ctx.has_keys();
            return press(ctx, seen, "go to the tollhouse", "Go to the tollhouse", None);
        }
        if seen.has("Sit down to the charter") {
            return press(
                ctx,
                seen,
                "sit down to the charter",
                "Sit down to the charter",
                None,
            );
        }
        // At the tollhouse with the claim unheard, the card in the street asks for it.
        w.settle_tries += 1;
        if w.settle_tries > 6 {
            return Err("the company's claim could not be heard or answered".into());
        }
        return press(ctx, seen, "leave the page", "Leave", Some("Escape"));
    }
    // Any other section (promises, family): the time comes next.
    press(ctx, seen, "turn to the time", "Time", None)
}

fn speaking(ctx: &mut Ctx, seen: &Seen, w: &mut Witnessed) -> Res<()> {
    if !w.spoke_with_holt && seen.has("claim in full") {
        w.spoke_with_holt = true;
        ctx.moment("Piers Holt lays his claim to Heron Bridge", 1, &seen.frame)?;
        press(ctx, seen, "hear the company's claim", "claim in full", None)?;
        ctx.ev.event("heard_holt", json!({}))?;
        return Ok(());
    }
    press(ctx, seen, "leave the talk", "Leave", None)?;
    let now = ctx.see()?;
    if classify(&now) == Some(Screen::Street) {
        press(ctx, &now, "open the errands", "Errands", Some("q"))?;
    }
    Ok(())
}
