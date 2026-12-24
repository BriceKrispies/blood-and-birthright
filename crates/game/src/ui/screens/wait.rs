//! Travel and waiting. Each choice says when it ends; one that would cost the vote asks first.
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Ask, Tap};
use super::affairs;
use super::kit::{self, Opt};
use super::place_index;
use bb_sim::ids::{person::*, place};
use bb_sim::world::options::SPOTS;
use bb_sim::{Action, Time};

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
        if !found.is_empty() {
            note = format!("{note} Usually there: {}.", found.join(", "));
        }
        let mut o = kit::act_then(cx, name, action, vec![Tap::Home]);
        if o.enabled {
            o.note = note;
        }
        opts.push(o);
    }
    // The holdings stand in a column, their spots beside them.
    let tabs = cx.t(130.0).min(170.0);
    let wide = (tabs + cx.t(400.0)).min(640.0);
    let tall = kit::options_height(cx, &opts, wide - tabs - 26.0).max(5.0 * 52.0 - 4.0);
    let body = kit::side(cx, "Travel", Some(("Leave", Tap::Home)), wide, tall);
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

/// The section of the travel screen that shows a holding.
pub fn section_of(p: bb_sim::PlaceId) -> usize {
    place_index(p)
}

pub fn wait(cx: &mut Cx<'_>) {
    let w = cx.world;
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
    let open = w.vote_at.plus_minutes(-45);
    if !w.council_done && open > now {
        choices.push(("Until the chamber opens", open));
    }
    // Once the vote is done, letting the months pass is the main way on.
    let onward = affairs::pass_time(cx, vec![Tap::Home])
        .map(|(_, o)| o)
        .filter(|o| o.enabled);
    let hours = choices.into_iter().map(|(label, until)| {
        let mut o = kit::act_then(cx, label, Action::WaitUntil { at: until }, vec![Tap::Home]);
        o.note = format!("Until {}.", kit::when(until));
        o
    });
    let opts: Vec<Opt> = onward.into_iter().chain(hours).collect();
    let wide = cx.t(400.0).min(520.0);
    let tall = kit::options_height(cx, &opts, wide - 18.0);
    let body = kit::side(cx, "Wait", Some(("Leave", Tap::Home)), wide, tall);
    kit::options(cx, body, opts, 1);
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
    cx.button("confirm-no", no, "No, stay", Btn::tap(Tap::Pop).primary());
    cx.prefer("confirm-no");
    let go = Rect::new(body.min.x + half + 10.0, y, half, 52.0);
    cx.button(
        "confirm-yes",
        go,
        "Yes, go on",
        Btn::tap(Tap::Seq(vec![Tap::Pop, yes])),
    );
}
