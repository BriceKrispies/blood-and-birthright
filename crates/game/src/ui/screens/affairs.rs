//! The house's business: what waits for an answer, what has been promised, the passing of time, the bridge and
//! the family.
use super::super::Layout;
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Tap, UiCommand};
use super::bridge::Told;
use super::charges::Charge;
use super::kit::{self, Opt};
use bb_sim::ids::{item, person::*};
use bb_sim::world::charter::{self, WITNESSES};
use bb_sim::world::journal::{callings_within, item_name};
use bb_sim::world::outlook;
use bb_sim::world::promises::{Pledge, Promise, Status};
use bb_sim::world::succession::{DecisionId, Milestone, Phase, unmet};
use bb_sim::{Action, EventKind, Spot, World};

pub const WAITING: usize = 0;
pub const PROMISES: usize = 1;
pub const TIME: usize = 2;
pub const BRIDGE: usize = 3;
pub const FAMILY: usize = 4;

const SECTIONS: [(&str, &str); 5] = [
    ("aff-waiting", "Waiting"),
    ("aff-promises", "Promises"),
    ("aff-time", "Time"),
    ("aff-bridge", "Bridge"),
    ("aff-family", "Family"),
];

pub fn draw(cx: &mut Cx<'_>) {
    let section = cx.sel.section.min(FAMILY);
    let title = "Affairs of the house";
    let leave = Some(("Leave", Tap::Home));
    // The waiting list is a page only as large as what it holds; the rest have the whole screen.
    let body = if section == WAITING {
        let wide = cx.t(720.0).min(760.0);
        let tall = waiting_height(cx, wide - 18.0);
        kit::side(cx, title, leave, wide, tall + 54.0)
    } else {
        kit::frame(cx, title, leave)
    };
    let tw = (body.w() - 4.0 * 4.0) / 5.0;
    for (i, (key, label)) in SECTIONS.iter().enumerate() {
        let r = Rect::new(body.min.x + i as f32 * (tw + 4.0), body.min.y, tw, 48.0);
        cx.button(key, r, label, Btn::tap(Tap::Section(i)).tab(i == section));
    }
    let r = Rect::new(body.min.x, body.min.y + 54.0, body.w(), body.h() - 54.0);
    match section {
        PROMISES => promises(cx, r),
        TIME => time(cx, r),
        BRIDGE => bridge(cx, r),
        FAMILY => family(cx, r),
        _ => waiting(cx, r),
    }
}

/// A heading of running text above a list of choices.
fn lead_and(cx: &mut Cx<'_>, r: Rect, lead: &[String], share: f32, opts: Vec<Opt>, columns: usize) {
    if opts.is_empty() {
        return kit::text(cx, r, lead, theme::INK);
    }
    // A phone is too short to stack them: the text goes to the left and the choices to the right.
    if cx.layout == Layout::Phone {
        let (left, right) = r.split_left(r.w() * 0.46);
        let right = Rect::new(right.min.x + 10.0, right.min.y, right.w() - 10.0, right.h());
        kit::text(cx, left, lead, theme::INK);
        return kit::options(cx, right, opts, 1);
    }
    let tall = (r.h() * share).max(48.0);
    kit::text(cx, Rect::new(r.min.x, r.min.y, r.w(), tall), lead, theme::INK);
    let list = Rect::new(r.min.x, r.min.y + tall + 6.0, r.w(), r.h() - tall - 6.0);
    kit::options(cx, list, opts, columns);
}

/// What the waiting tab has to say: the matter shown, or what lies ahead.
fn waiting_words(w: &World, pick: usize) -> (Option<DecisionId>, usize, Vec<String>) {
    let open: Vec<_> = w.decisions.iter().filter(|(_, d)| d.answer.is_none()).collect();
    if open.is_empty() {
        let mut lines = vec!["Nothing waits for your answer.".to_string()];
        lines.extend(outlook::aims(w).into_iter().map(|a| match a.goto {
            outlook::Goto::Time => format!("Next: {}, when you let time pass.", a.title),
            _ => a.line,
        }));
        return (None, 0, lines);
    }
    let (&id, d) = open[pick % open.len()];
    let asked = match w.speaker(id) {
        Some(v) => format!("{}: \u{201c}{}\u{201d}", w.people[&v.who].name, v.says),
        None => d.prompt.clone(),
    };
    // Where is on the ride button, or is where the player stands.
    let mut lines = vec![format!("{}, by {}.", d.title, d.deadline.date()), asked];
    if w.player_spot != d.at {
        let holding = bb_sim::ids::place_name(d.at.place());
        lines.push(format!("Go yourself and {holding} will think the better of you."));
    }
    (Some(id), open.len(), lines)
}

/// How tall the waiting tab's contents stand in a page `wide`.
fn waiting_height(cx: &mut Cx<'_>, wide: f32) -> f32 {
    let (matter, count, lines) = waiting_words(cx.world, cx.sel.pick);
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Regular, theme::INK);
    let styled: Vec<_> = lines.into_iter().map(|l| (l, st)).collect();
    let Some(id) = matter else {
        return kit::text_height(cx, &styled, wide);
    };
    let left = wide * 0.46;
    let away = cx.world.player_spot != cx.world.decisions[&id].at;
    let feet = usize::from(away) + usize::from(count > 1);
    let text = kit::text_height(cx, &styled, left) + feet as f32 * 54.0;
    let opts = answers(cx, id);
    text.max(kit::options_height(cx, &opts, wide - left - 10.0))
}

fn waiting(cx: &mut Cx<'_>, r: Rect) {
    let w = cx.world;
    let (matter, count, lead) = waiting_words(w, cx.sel.pick);
    let Some(id) = matter else {
        return kit::text(cx, r, &lead, theme::INK);
    };
    let d = &w.decisions[&id];
    // The matter on the left and its answers on the right. The ride there and the next matter lie at the
    // foot, under the matter, so that the answers keep the whole height.
    let (left, right) = r.split_left(r.w() * 0.46);
    let right = Rect::new(right.min.x + 10.0, right.min.y, right.w() - 10.0, right.h());
    let away = w.player_spot != d.at;
    let feet = usize::from(away) + usize::from(count > 1);
    let mut y = left.max.y - feet as f32 * 54.0;
    let text = Rect::new(left.min.x, left.min.y, left.w(), y - left.min.y);
    kit::text(cx, text, &lead, theme::INK);
    let opts = answers(cx, id);
    kit::options(cx, right, opts, 1);
    if away {
        let go = Action::Travel { to: d.at };
        let then = vec![Tap::Home, Tap::Arriving(id)];
        let o = kit::act_then(cx, format!("Ride to {}", d.at.name()), go, then);
        let b = Btn::tap(o.tap).primary();
        let b = if o.enabled { b } else { b.disabled(&o.note) };
        let at = Rect::new(left.min.x, y + 6.0, left.w(), 48.0);
        cx.button("ride-there", at, &o.label, b);
        y += 54.0;
    }
    if count > 1 {
        let pick = cx.sel.pick % count;
        let label = format!("Next matter ({} of {count})", pick + 1);
        let b = Btn::tap(Tap::Pick((pick + 1) % count));
        let at = Rect::new(left.min.x, y + 6.0, left.w(), 48.0);
        cx.button("next-matter", at, &label, b);
    }
}

fn promises(cx: &mut Cx<'_>, r: Rect) {
    let w = cx.world;
    let mut lead: Vec<String> = w
        .promises
        .values()
        .map(|p| {
            let state = match p.status {
                Status::Made => format!("Due {}", p.term.due().date()),
                Status::Due => "DUE NOW".to_string(),
                Status::Kept => "Kept".to_string(),
                Status::Broken => "Broken".to_string(),
            };
            format!(
                "To {}: {}. {state}.",
                w.people[&p.to].name,
                kit::term_words(p.term)
            )
        })
        .collect();
    if lead.is_empty() {
        lead.push("The house has given no promises. They are made face to face.".to_string());
    }
    lead.push(format!(
        "Goldacre stores: {} measures, {} of them locked away.",
        w.grain.stock, w.grain.reserve
    ));
    let mut opts = Vec::new();
    for (what, label, spot) in [
        (
            Pledge::GrainReserve,
            "Lock away the grain reserve",
            Spot::GrainStores,
        ),
        (Pledge::Chapel, "Pay for the chapel roof", Spot::Chapel),
    ] {
        let due = w
            .promises
            .values()
            .any(|p| p.term.pledge() == what && matches!(p.status, Status::Made | Status::Due));
        if !due {
            continue;
        }
        let action = Action::Endow { what };
        if w.check(w.player, &action).is_err() && w.player_spot != spot {
            let go = Action::Travel { to: spot };
            opts.push(kit::act(cx, format!("Go to {}", spot.name()), go));
        } else {
            let c = if what == Pledge::Chapel {
                Charge::Chapel
            } else {
                Charge::Grain
            };
            let open = Tap::Seq(vec![Tap::Home, Tap::Charge(c)]);
            opts.push(Opt::new(label, label, "", open));
        }
    }
    lead_and(cx, r, &lead, 0.5, opts, 2);
}

/// Walks up to whoever puts a matter and hears it.
pub fn hear(w: &World, id: DecisionId) -> Tap {
    let who = w.speaker(id).map(|v| v.who);
    let mut taps: Vec<Tap> = who
        .map(|who| Tap::Cmd(UiCommand::Approach(who)))
        .into_iter()
        .collect();
    taps.push(Tap::Matter(id, who));
    Tap::Seq(taps)
}

/// What a choice says under it: its cost, and why it cannot be taken where it cannot.
pub fn answers(cx: &Cx<'_>, id: DecisionId) -> Vec<Opt> {
    let w = cx.world;
    let d = &w.decisions[&id];
    let away = w.player_spot != d.at;
    d.choices
        .iter()
        .enumerate()
        .map(|(n, c)| {
            let action = Action::Decide { id, option: n as u8 };
            let mut o = kit::act(cx, c.label.clone(), action);
            o.note = if let Some(why) = c.needs.iter().find_map(|need| unmet(w, need)) {
                format!("{} {why}", c.cost)
            } else if away && c.rider {
                format!("{} A rider can carry it.", c.cost)
            } else if away {
                format!("{} Settle it in person.", c.cost)
            } else {
                c.cost.clone()
            };
            o
        })
        .collect()
}

/// The tab that has something in it, to open the page on.
pub fn first_full(w: &World) -> usize {
    let owed = |p: &Promise| matches!(p.status, Status::Made | Status::Due);
    if w.decisions.values().any(|d| d.answer.is_none()) {
        WAITING
    } else if w.promises.values().any(owed) {
        PROMISES
    } else if w.phase() == Phase::Heir {
        BRIDGE
    } else {
        TIME
    }
}

/// The next stretch of time the house may let pass, as a choice. `None` while the council has yet to sit, for nobody
/// should run past the vote by the way, and once there is no more.
pub fn pass_time(cx: &Cx<'_>, then: Vec<Tap>) -> Option<(Milestone, Opt)> {
    let w = cx.world;
    if !w.council_done || w.phase() == Phase::Heir {
        return None;
    }
    let m = Milestone::ALL.into_iter().find(|m| m.time() > w.now)?;
    let action = Action::AdvanceTo { to: m };
    let label = format!("Let time pass to: {}", kit::milestone_name(m));
    let mut o = kit::act_then(cx, label, action, then).primary();
    if o.enabled {
        o.note = format!("Until {}. You will be asked to confirm.", m.time().date());
    }
    Some((m, o))
}

/// What falls due before `m` comes round.
fn before(w: &World, m: Milestone) -> Vec<String> {
    let mut out = Vec::new();
    for p in w.promises.values() {
        let owed = matches!(p.status, Status::Made | Status::Due);
        if owed && p.term.due() <= m.time() {
            let name = &w.people[&p.to].name;
            let due = p.term.due().date();
            out.push(format!("To {name}: {}, by {due}.", kit::term_words(p.term)));
        }
    }
    for d in w.decisions.values().filter(|d| d.answer.is_none()) {
        out.push(format!("{}, to be answered by {}.", d.title, d.deadline.date()));
    }
    if m == Milestone::Winter1462 && w.warden == Some(ROLF) {
        out.push("Rolf's collectors come for his levy.".to_string());
    }
    if out.is_empty() {
        out.push("Nothing you have promised falls due before then.".to_string());
    }
    out.push(format!(
        "Goldacre holds {} measures, {} of them locked away. The treasury has {} gold.",
        w.grain.stock,
        w.grain.reserve,
        w.treasury.whole_gold()
    ));
    out
}

fn time(cx: &mut Cx<'_>, r: Rect) {
    let w = cx.world;
    let today = format!("Today is {}.", w.now.date());
    if !w.council_done {
        let open = kit::chamber_opens(w);
        let mut opts = Vec::new();
        if open > w.now {
            opts.push(kit::until(cx, "Wait until the chamber opens", open).primary());
        }
        let vote = format!(
            "The council votes on {}, with you or without you.",
            kit::when(w.vote_at)
        );
        let mut lead = vec![today, vote];
        lead.extend(kit::pending(w));
        return lead_and(cx, r, &lead, 0.5, opts, 1);
    }
    let Some((m, opt)) = pass_time(cx, Vec::new()) else {
        let line = "There is no more time to let pass: the bridge is yours to settle.".to_string();
        let mut lead = vec![today, line];
        lead.extend(kit::pending(w));
        return kit::text(cx, r, &lead, theme::INK);
    };
    // The way on at the top, what it will run past under it.
    let tall = kit::options_height(cx, std::slice::from_ref(&opt), r.w()).max(48.0);
    kit::options(cx, Rect::new(r.min.x, r.min.y, r.w(), tall), vec![opt], 1);
    let mut lead = vec![format!("{today} Before {}:", kit::milestone_name(m))];
    lead.extend(before(w, m));
    let below = Rect::new(r.min.x, r.min.y + tall + 8.0, r.w(), r.h() - tall - 8.0);
    kit::text(cx, below, &lead, theme::INK);
}

fn bridge(cx: &mut Cx<'_>, r: Rect) {
    let w = cx.world;
    let totals = w.toll_totals();
    // Where the money goes is told only to one who has found out that it goes anywhere.
    let shares = w.known_to(w.player).any(|e| match e.kind {
        EventKind::LetterRead { item: i, .. } => i == item::YSABEL_LETTER,
        EventKind::Inspected { item: i, .. } => i == item::FERRY_BOOK || i == item::SEALED_ORDER,
        _ => false,
    });
    let gone = if shares {
        format!(
            "diverted {}, held for the piers {}, ",
            totals.diverted.whole_gold(),
            totals.repairs.whole_gold()
        )
    } else {
        String::new()
    };
    let mut lead = vec![format!(
        "Tolls {}. Collected {}, {gone}costs {}, received {} gold. Treasury {} gold.",
        if w.tolls_active { "running" } else { "suspended" },
        totals.collected.whole_gold(),
        totals.costs.whole_gold(),
        totals.received.whole_gold(),
        w.treasury.whole_gold()
    )];
    let mut opts = Vec::new();
    let go = |cx: &Cx<'_>, opts: &mut Vec<Opt>, to: Spot| {
        if cx.world.player_spot != to {
            let a = Action::Travel { to };
            let name = format!("Go to {}", to.name());
            opts.push(kit::act_then(cx, name, a, vec![Tap::Home]));
        }
    };
    if w.phase() == Phase::Heir {
        // The record of what Hugh has, and where to go next. Nothing is decided from this page.
        let c = charter::case(w);
        let list = |v: &[&str]| {
            if v.is_empty() {
                "none".to_string()
            } else {
                v.join(", ")
            }
        };
        if !c.heard_claim {
            lead.push(
                "Piers Holt claims the bridge. Hear him out at the tollhouse before anything can be bound."
                    .to_string(),
            );
        } else {
            let names: Vec<&str> = c.witnesses.iter().map(|p| w.people[p].name.as_str()).collect();
            let papers: Vec<&str> = item::EVIDENCE
                .into_iter()
                .filter(|i| w.holder.get(i) == Some(&w.player))
                .map(item_name)
                .collect();
            let told = format!("Witnesses who have told you: {}.", list(&names));
            lead.push(callings_within(told));
            lead.push(format!("Papers in your hand: {}.", list(&papers)));
            lead.push(format!(
                "Holt's price to be gone: {} gold. {}",
                c.price.whole_gold(),
                if c.proof {
                    "The Crown would hear what you have."
                } else {
                    "Not yet enough for the Crown."
                }
            ));
        }
        let unasked = WITNESSES
            .into_iter()
            .find(|p| w.people[p].alive && !c.witnesses.contains(p) && charter::will_testify(w, *p));
        if w.player_spot == Spot::Tollhouse && c.heard_claim {
            let sit = Tap::Seq(vec![Tap::Home, Tap::Tell(Told::Table, 0)]);
            opts.push(Opt::new("sit-down", "Sit down to the charter", "", sit).primary());
        } else {
            go(cx, &mut opts, Spot::Tollhouse);
        }
        if c.heard_claim
            && let Some(p) = unasked
        {
            let spot = super::people::usually(w, p);
            lead.push(format!(
                "{} has not been asked, and is usually at {}.",
                w.people[&p].name,
                spot.name()
            ));
            if spot != Spot::Tollhouse {
                go(cx, &mut opts, spot);
            }
        }
    } else {
        if !w.tolls_active {
            go(cx, &mut opts, Spot::Tollhouse);
        }
        let honest = Action::EnactTolls { honest: true };
        if w.check(w.player, &honest).is_ok() {
            let open = Tap::Seq(vec![Tap::Home, Tap::Charge(Charge::Tolls)]);
            let how = "Hear what each way means.";
            opts.push(Opt::new("open-tolls", "Open the tolls", how, open).primary());
        }
    }
    lead_and(cx, r, &lead, 0.5, opts, 1);
}

fn family(cx: &mut Cx<'_>, r: Rect) {
    let w = cx.world;
    let a = if w.player == HUGH_VALE { HUGH_VALE } else { YSABEL };
    let name = w.people[&a].name.clone();
    if let Some(spouse) = w.people[&a].spouse {
        let line = format!("{name} is married to {}.", w.people[&spouse].name);
        return kit::text(cx, r, &[line], theme::INK);
    }
    let mut matches: Vec<_> = w
        .residents()
        .filter(|(b, _)| w.check(w.player, &Action::ArrangeMarriage { a, b: **b }).is_ok())
        .collect();
    matches.sort_by_key(|(id, p)| (-p.opinion, id.0));
    let opts: Vec<Opt> = matches
        .into_iter()
        .take(6)
        .map(|(&b, p)| {
            let label = format!(
                "{}, {}, {}",
                p.name,
                w.now.year() - p.born,
                kit::role(w, b).to_lowercase()
            );
            let mut o = kit::act(cx, label, Action::ArrangeMarriage { a, b });
            o.note = format!("Opinion of the house {:+}. Dowry 30 gold.", p.opinion);
            o
        })
        .collect();
    let lead = if opts.is_empty() {
        if w.treasury.whole_gold() < 30 {
            "The treasury cannot pay a dowry.".to_string()
        } else {
            format!("There is no match to arrange for {name} now.")
        }
    } else {
        format!("A marriage for {name}.")
    };
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Italic, theme::INK);
    let h = cx.paragraph(r, &lead, st);
    let list = Rect::new(r.min.x, r.min.y + h + 8.0, r.w(), r.h() - h - 8.0);
    kit::options(cx, list, opts, 2);
}
