//! The council at its table, step by step as the simulation stages it: who came, the address, the challenge,
//! the evidence, the names called one by one and the result. Only what each elector has let be known is shown.
use super::super::Tap;
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::Cx;
use super::kit;
use super::talk::stance_word;
use bb_sim::world::council::{CouncilMove, Seat, Stage, VOTES_NEEDED, view};
use bb_sim::world::electors::{Candidate, ELECTORS};
use bb_sim::world::journal::item_name;
use bb_sim::{Action, Event, EventKind, PersonId};

/// The events of the latest sitting, as far as the player knows them.
fn this_sitting<'a>(cx: &Cx<'a>) -> Vec<&'a Event> {
    let w: &'a bb_sim::World = cx.world;
    let from = w
        .history
        .iter()
        .rposition(|e| matches!(e.kind, EventKind::SessionOpened { .. }))
        .unwrap_or(w.history.len());
    w.history[from..]
        .iter()
        .filter(|e| e.known_by.contains(&w.player))
        .collect()
}

fn seat_line(cx: &Cx<'_>, who: PersonId, seat: Option<Seat>, events: &[&Event]) -> (String, String) {
    let w = cx.world;
    let name = w.people[&who].name.clone();
    let mut state = Vec::new();
    match seat {
        Some(Seat::ByProxy(p)) => state.push(format!("by {}", w.people[&p].name)),
        Some(Seat::Absent) => state.push("chair empty".to_string()),
        _ => {}
    }
    let voted = events.iter().find_map(|e| match &e.kind {
        EventKind::VoteCast {
            by,
            candidate,
            proxy_of,
            ..
        } if proxy_of.unwrap_or(*by) == who => Some(*candidate),
        _ => None,
    });
    state.push(match voted {
        Some(Candidate::Edric) => "NAMED EDRIC".to_string(),
        Some(Candidate::Rolf) => "NAMED ROLF".to_string(),
        None => match w.known_stance(w.player, who) {
            Some(k) => stance_word(k.stance).to_string(),
            None => "not known".to_string(),
        },
    });
    (name, state.join(", "))
}

fn table(cx: &mut Cx<'_>, r: Rect, seats: &[(PersonId, Option<Seat>)], events: &[&Event]) {
    let row = (r.h() / seats.len() as f32).min(52.0);
    for (i, (who, seat)) in seats.iter().enumerate() {
        let (name, state) = seat_line(cx, *who, *seat, events);
        let at = Rect::new(r.min.x, r.min.y + i as f32 * row, r.w(), row - 2.0);
        cx.list.rect(at, theme::PANEL_LO.alpha(0.7));
        cx.portrait(
            *who,
            at.min + glam::Vec2::new(18.0, at.h() * 0.5),
            (row * 0.3).min(15.0),
        );
        let size = cx.t(theme::MIN_TEXT_DP);
        let x = at.min.x + 40.0;
        let ns = TextStyle::new(size, Face::Bold, theme::INK);
        let ss = TextStyle::new(size, Face::Italic, theme::GOLD_LIGHT);
        if row >= 42.0 {
            cx.label(Rect::new(x, at.min.y, at.w() - 44.0, at.h() * 0.5), &name, ns);
            cx.label(
                Rect::new(x, at.min.y + at.h() * 0.5, at.w() - 44.0, at.h() * 0.5),
                &state,
                ss,
            );
        } else {
            cx.label(Rect::new(x, at.min.y, at.w() * 0.4, at.h()), &name, ns);
            cx.label(
                Rect::new(x + at.w() * 0.4, at.min.y, at.w() * 0.5, at.h()),
                &state,
                ss,
            );
        }
    }
}

pub fn draw(cx: &mut Cx<'_>) {
    let w = cx.world;
    let events = this_sitting(cx);
    let Some(v) = view(w) else {
        return result(cx, &events);
    };
    let title = match v.stage {
        Stage::Arrivals => "The council gathers",
        Stage::Address => "Your address",
        Stage::Challenge => "A challenge",
        Stage::Evidence => "Evidence",
        Stage::Voting => "The names are called",
    };
    let title = format!("{title} | Edric {}, Rolf {}", v.edric, v.rolf);
    let body = kit::frame(cx, &title, None);
    let (left, right) = body.split_left((body.w() * 0.36).min(340.0));
    let right = Rect::new(right.min.x + 10.0, right.min.y, right.w() - 10.0, right.h());
    let seats: Vec<(PersonId, Option<Seat>)> = v.seats.iter().map(|(p, s)| (*p, Some(*s))).collect();
    table(cx, left, &seats, &events);

    let speaker = w.people[&v.speaker].name.clone();
    let mut said = vec![format!("{speaker}: \u{201c}{}\u{201d}", v.line)];
    // Changes of mind since the last word was spoken.
    let since = events
        .iter()
        .rposition(|e| {
            matches!(
                e.kind,
                EventKind::Spoke { .. } | EventKind::Answered { .. } | EventKind::Addressed { .. }
            )
        })
        .unwrap_or(events.len());
    for e in &events[since..] {
        if let EventKind::MindChanged { .. } = e.kind {
            said.push(w.describe(e));
        }
    }
    let tall = (right.h() * 0.34).max(88.0);
    kit::text(
        cx,
        Rect::new(right.min.x, right.min.y, right.w(), tall),
        &said,
        theme::INK,
    );
    let list = Rect::new(
        right.min.x,
        right.min.y + tall + 6.0,
        right.w(),
        right.h() - tall - 6.0,
    );
    let mut opts = Vec::new();
    for (step, words) in &v.moves {
        let note = match step {
            CouncilMove::Speak(t) => format!("Speak of {}.", theme_name(*t)),
            CouncilMove::Show(i) => format!("Everyone here will have seen {}.", item_name(*i)),
            CouncilMove::Answer(a) => answer_note(*a).to_string(),
            CouncilMove::Call => format!("{VOTES_NEEDED} of seven elect."),
            _ => String::new(),
        };
        let action = Action::Council { step: *step };
        let mut o = kit::act_then(cx, words.clone(), action, vec![Tap::Page(0), Tap::Leaf(0)]);
        o.note = note;
        opts.push(o);
    }
    kit::options(cx, list, opts, 1);
}

fn theme_name(t: bb_sim::world::council::Theme) -> &'static str {
    use bb_sim::world::council::Theme;
    match t {
        Theme::Continuity => "your father's work",
        Theme::Grain => "bread for the winter",
        Theme::Trade => "the bridge and its trade",
        Theme::Candour => "an honest account",
    }
}

fn answer_note(a: bb_sim::world::council::Answer) -> &'static str {
    use bb_sim::world::council::Answer;
    match a {
        Answer::Admit => "Admit what you do not know.",
        Answer::Stand => "Stand by your father without reserve.",
        Answer::Pledge => "Bind the house with a promise, here.",
        Answer::Refute => "Answer with what your papers show.",
        Answer::Silence => "Let it pass.",
    }
}

/// After the last name: what the council decided, and why each said so.
fn result(cx: &mut Cx<'_>, events: &[&Event]) {
    let w = cx.world;
    let body = kit::frame(cx, "The council has voted", None);
    let (left, right) = body.split_left((body.w() * 0.36).min(340.0));
    let right = Rect::new(right.min.x + 10.0, right.min.y, right.w() - 10.0, right.h());
    let seats: Vec<(PersonId, Option<Seat>)> = ELECTORS.into_iter().map(|p| (p, None)).collect();
    table(cx, left, &seats, events);
    let mut paras: Vec<String> = events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::CouncilResult { .. }))
        .map(|e| w.describe(e))
        .collect();
    paras.extend(
        events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::VoteCast { .. } | EventKind::Absent { .. }))
            .map(|e| w.describe(e)),
    );
    if paras.is_empty() {
        paras.push("Word of the result has not reached you.".to_string());
    }
    let tall = right.h() - 58.0;
    kit::text(
        cx,
        Rect::new(right.min.x, right.min.y, right.w(), tall),
        &paras,
        theme::INK,
    );
    let b = Rect::new(right.min.x, right.max.y - 52.0, right.w(), 52.0);
    cx.button(
        "rise",
        b,
        "Rise from the table",
        super::super::widgets::Btn::tap(Tap::Home).primary(),
    );
}
