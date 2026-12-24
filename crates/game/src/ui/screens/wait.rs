//! Travel and waiting. Each choice says when it ends; one that would cost the vote asks first.
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Ask, Layout, Tap};
use super::affairs;
use super::kit::{self, Opt};
use super::place_index;
use bb_sim::ids::{person::*, place};
use bb_sim::world::options::SPOTS;
use bb_sim::world::outlook;
use bb_sim::world::succession::Milestone;
use bb_sim::{Action, Time, World};

pub fn travel(cx: &mut Cx<'_>) {
    let w = cx.world;
    let section = cx.sel.section.min(4);
    let here = place::ALL[section];
    let mut opts = Vec::new();
    for spot in SPOTS.into_iter().filter(|s| s.place() == here) {
        let action = Action::Travel { to: spot };
        let mut name = spot.name().to_string();
        name[..1].make_ascii_uppercase();
        if spot == w.player_spot {
            opts.push(Opt::new(format!("act-{action:?}"), name, "", Tap::None).refused("You are here."));
            continue;
        }
        let minutes = w.cost(w.player, &action);
        let arrive = w.now.plus_minutes(minutes);
        let found: Vec<String> = w
            .people
            .iter()
            .filter(|(id, p)| {
                id.0 < FIRST_RESIDENT
                    && p.alive
                    && **id != w.player
                    && ![ALDREN, HUGH_VALE].contains(id)
                    && w.whereabouts(**id)
                        .iter()
                        .any(|b| (b.from..b.to).contains(&arrive.hour()) && b.spot == spot)
            })
            .map(|(_, p)| match p.name.strip_prefix("The ") {
                Some(rest) => format!("the {rest}"),
                None => p.name.clone(),
            })
            .collect();
        let mut note = format!("{}, arriving {}.", kit::span(minutes), kit::clock(arrive));
        if cx.layout == Layout::Phone {
            // A phone has a line for each: one name, and how many besides.
            note = format!("{}, at {}.", kit::span(minutes), kit::clock(arrive));
            match found.as_slice() {
                [] => {}
                [only] => note = format!("{note} {}.", capital(only)),
                [first, rest @ ..] => note = format!("{note} {} +{}.", capital(first), rest.len()),
            }
        } else if !found.is_empty() {
            note = format!("{note} Usually there: {}.", found.join(", "));
        }
        if kit::misses_vote(w, &action) {
            note.push_str(" The council votes without you.");
        }
        let mut o = kit::act_then(cx, name, action, vec![Tap::Home]);
        if o.enabled {
            o.note = note;
        }
        opts.push(o);
    }
    if cx.layout == Layout::Phone {
        return travel_across(cx, opts, section);
    }
    // The holdings stand in a column, their spots beside them.
    let tabs = cx.t(130.0).min(170.0);
    let wide = (tabs + cx.t(400.0)).min(640.0);
    let tall = kit::options_height(cx, &opts, wide - tabs - 26.0).max(5.0 * 52.0 - 4.0);
    // The vote's plate stands at the top right: the panel is kept beneath it, not over it.
    let safe = kit::safe(cx);
    let plate = super::hud::tracker_rect(cx, safe, false);
    let body = kit::side_under(cx, plate.max.y, "Travel", Some(("Back", Tap::Home)), wide, tall);
    let th = ((body.h() + 4.0) / 5.0 - 4.0).min(48.0);
    for (i, p) in place::ALL.into_iter().enumerate() {
        let r = Rect::new(body.min.x, body.min.y + i as f32 * (th + 4.0), tabs, th);
        let b = Btn::tap(Tap::Section(i)).tab(i == section);
        cx.button(&format!("to-{}", p.0), r, bb_sim::ids::place_name(p), b);
    }
    let list = Rect::new(
        body.min.x + tabs + 8.0,
        body.min.y,
        body.w() - tabs - 8.0,
        body.h(),
    );
    kit::options(cx, list, opts, 1);
}

fn capital(name: &str) -> String {
    let mut name = name.to_string();
    name[..1].make_ascii_uppercase();
    name
}

/// A phone's travel: the holdings in a row across the top with the way out, and under them every spot of one
/// at once.
fn travel_across(cx: &mut Cx<'_>, opts: Vec<Opt>, section: usize) {
    let area = kit::safe(cx).inset(4.0);
    let pad = 8.0;
    let wide = area.w() - 2.0 * pad;
    let room = area.h() - 2.0 * pad - 54.0;
    let tall = (2.0 * pad + 54.0 + kit::height_across(cx, &opts, wide, 0.0).min(room)).min(area.h());
    let panel = Rect::new(area.min.x, area.max.y - tall, area.w(), tall);
    cx.panel(panel);
    let inner = panel.inset(pad);
    // Each tab as wide as its name asks, so that no name is broken, and the way out after them.
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Medium, theme::INK);
    let names = place::ALL.map(bb_sim::ids::place_name);
    let asked = names.map(|n| cx.text.measure(n, &st, None).x);
    let out = 88.0;
    let spare = ((inner.w() - out - 5.0 * 4.0 - asked.iter().sum::<f32>()) / 5.0).max(0.0);
    let mut x = inner.min.x;
    for (i, p) in place::ALL.into_iter().enumerate() {
        let r = Rect::new(x, inner.min.y, asked[i] + spare, 48.0);
        let b = Btn::tap(Tap::Section(i)).tab(i == section);
        cx.button(&format!("to-{}", p.0), r, names[i], b);
        x = r.max.x + 4.0;
    }
    let leave = Rect::new(inner.max.x - out, inner.min.y, out, 48.0);
    cx.button("leave", leave, "Back", Btn::tap(Tap::Home).key("Esc"));
    let list = Rect::new(inner.min.x, inner.min.y + 54.0, inner.w(), inner.h() - 54.0);
    kit::options(cx, list, opts, 1);
}

/// The section of the travel screen that shows a holding.
pub fn section_of(p: bb_sim::PlaceId) -> usize {
    place_index(p)
}

/// The stretches of time offered from now, in the order of their ends. The chamber, when it is still to open, stands
/// last: the days before it are there to be used.
pub fn stretches(w: &World) -> Vec<(&'static str, Time)> {
    let now = w.now;
    let at = |days: i64, hour: u32| {
        let d = now.plus_days(days).date();
        Time::at(d.year, d.month, d.day, hour, 0)
    };
    let mut choices: Vec<(&str, Time)> = vec![
        ("For an hour", now.plus_minutes(60)),
        ("For three hours", now.plus_minutes(180)),
    ];
    if at(0, 18) > now {
        choices.push(("Until this evening", at(0, 18)));
    }
    choices.push(("Until tomorrow morning", at(1, 8)));
    choices.sort_by_key(|(_, t)| *t);
    let open = kit::chamber_opens(w);
    if !w.council_done && open > now {
        choices.push(("Until the chamber opens", open));
    }
    choices
}

pub fn wait(cx: &mut Cx<'_>) {
    let w = cx.world;
    // Once the vote is done, letting the months pass is the main way on.
    let onward = affairs::pass_time(cx, vec![Tap::Home])
        .map(|(_, o)| o)
        .filter(|o| o.enabled);
    let hours = stretches(w)
        .into_iter()
        .map(|(label, t)| kit::until(cx, label, t));
    let opts: Vec<Opt> = onward.into_iter().chain(next_matter(cx)).chain(hours).collect();
    let mut wide = cx.t(400.0).min(520.0);
    let room = kit::safe(cx).h() - 80.0;
    if kit::crowded(cx, &opts, wide - 18.0, room) {
        wide = kit::safe(cx).w() - 8.0;
    }
    let tall = kit::height_across(cx, &opts, wide - 18.0, room);
    let safe = kit::safe(cx);
    let plate = super::hud::tracker_rect(cx, safe, cx.layout == Layout::Phone);
    let body = kit::side_under(cx, plate.max.y, "Wait", Some(("Back", Tap::Home)), wide, tall);
    kit::options(cx, body, opts, 1);
}

/// Once the vote is done: the hours to the next thing that wants an answer, by name. It stops the morning before
/// the day, while there is still time to act, and at the turn of a season that brings new matters.
fn next_matter(cx: &Cx<'_>) -> Option<Opt> {
    let w = cx.world;
    if !w.council_done {
        return None;
    }
    let dated: Vec<_> = outlook::aims(w)
        .into_iter()
        .filter(|a| !matches!(a.goto, outlook::Goto::Time | outlook::Goto::Chamber))
        .filter_map(|a| a.date.map(|d| (d, a.title)))
        .collect();
    let season = Milestone::ALL.into_iter().find(|m| m.time() > w.now)?.time();
    let (due, name) = dated
        .into_iter()
        .filter(|(due, _)| *due < season)
        .min_by_key(|(due, _)| *due)
        .map_or_else(|| (season, None), |(due, name)| (due, Some(name)));
    let label = "Until the next matter is due";
    let Some(name) = name else {
        // Nothing has a day before the season turns, so the season is the next thing.
        let mut o = kit::until(cx, label, season);
        o.note = format!("New matters on {}.", season.date());
        return Some(o);
    };
    let day = due.plus_days(-1).date();
    let eve = Time::at(day.year, day.month, day.day, 8, 0);
    if eve <= w.now {
        let why = format!("{name} is due {}.", due.date());
        return Some(Opt::new("next-due", label, "", Tap::None).refused(why));
    }
    let mut o = kit::until(cx, label, eve);
    o.note = format!("{name}, due {}. Until {}.", due.date(), kit::when(eve));
    Some(o)
}

/// The question before something that costs an appointment or cannot be undone.
pub fn confirm(cx: &mut Cx<'_>) {
    let Some(Ask { title, lines, yes }) = cx.sel.ask.clone() else {
        return;
    };
    let wide = cx.t(460.0).min(560.0);
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Regular, theme::INK);
    let paras: Vec<_> = lines.iter().map(|l| (l.clone(), st)).collect();
    let need = kit::text_height(cx, &paras, wide - 18.0);
    let body = kit::side(cx, &title, None, wide, need + 60.0);
    let tall = body.h() - 60.0;
    kit::text(
        cx,
        Rect::new(body.min.x, body.min.y, body.w(), tall),
        &lines,
        theme::INK,
    );
    let half = (body.w() - 10.0) * 0.5;
    let y = body.max.y - 52.0;
    let no = Rect::new(body.min.x, y, half, 52.0);
    cx.button("confirm-no", no, "No, stay", Btn::tap(Tap::Pop));
    cx.prefer("confirm-no");
    let go = Rect::new(body.min.x + half + 10.0, y, half, 52.0);
    cx.button(
        "confirm-yes",
        go,
        "Yes, go on",
        Btn::tap(Tap::Seq(vec![Tap::Pop, yes])).primary(),
    );
}

#[cfg(test)]
mod tests {
    use super::{kit, stretches};
    use bb_sim::{Action, Time, World};

    #[test]
    fn the_wait_list_runs_in_the_order_of_its_ends() {
        let mut w = World::new(1);
        // Fifteen minutes past three: "For three hours" ends after "Until this evening".
        w.now = Time::at(1462, 10, 14, 15, 15);
        let ends: Vec<_> = stretches(&w).into_iter().map(|(_, t)| t).collect();
        assert!(ends.len() >= 3);
        assert!(ends.windows(2).all(|p| p[0] <= p[1]), "out of order: {ends:?}");
        let names: Vec<_> = stretches(&w).into_iter().map(|(n, _)| n).collect();
        let evening = names.iter().position(|n| *n == "Until this evening").unwrap();
        let three = names.iter().position(|n| *n == "For three hours").unwrap();
        assert!(evening < three, "{names:?}");
    }

    #[test]
    fn waiting_past_the_vote_says_that_rolf_wins_unless_four_hold() {
        let w = World::new(1);
        let past = Action::WaitUntil {
            at: Time::at(1462, 10, 17, 12, 15),
        };
        let told = kit::crossings(&w, &past).join(" ");
        assert!(
            told.contains("Rolf wins unless four of the seven name you"),
            "{told}"
        );
        assert!(
            told.contains("Rolf can still buy 2 of those you count on"),
            "{told}"
        );
        let short = Action::WaitUntil {
            at: Time::at(1462, 10, 15, 8, 0),
        };
        assert!(kit::crossings(&w, &short).is_empty());
    }
}
