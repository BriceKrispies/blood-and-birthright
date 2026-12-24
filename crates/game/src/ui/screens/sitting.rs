//! The council at its table, step by step as the simulation stages it: who came, the address, the challenge,
//! the evidence, the names called one by one and the result. Only what each elector has let be known is shown.
use super::super::draw::{Color, Rect};
use super::super::ornament::{self, Sym};
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::Cx;
use super::super::{Layout, Tap};
use super::{common, kit};
use bb_sim::world::council::{CouncilMove, Seat, Stage, VOTES_NEEDED, view};
use bb_sim::world::electors::{Candidate, ELECTORS};
use bb_sim::world::journal::item_name;
use bb_sim::{Action, Event, EventKind, PersonId, Stance};
use glam::Vec2;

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

/// What a seat shows: the seal and the word under the name. A vote once named, else the chair, else what
/// the elector has let be known.
fn mark(cx: &Cx<'_>, who: PersonId, seat: Option<Seat>, events: &[&Event]) -> (Color, Sym, &'static str) {
    let w = cx.world;
    let voted = events.iter().find_map(|e| match &e.kind {
        EventKind::VoteCast {
            by,
            candidate,
            proxy_of,
            ..
        } if proxy_of.unwrap_or(*by) == who => Some(*candidate),
        _ => None,
    });
    let green = Color::hex(0x4f7f2c);
    let amber = Color::hex(0xb47c1e);
    let grey = Color::hex(0x5d6068);
    match (voted, seat) {
        (Some(Candidate::Edric), _) => (green, Sym::Check, "named Edric"),
        (Some(Candidate::Rolf), _) => (theme::SEAL_RED, Sym::Cross, "named Rolf"),
        (None, Some(Seat::Absent)) => (grey, Sym::Cross, "absent"),
        _ => match w.known_stance(w.player, who).map(|k| k.stance) {
            Some(Stance::Supports) => (green, Sym::Check, "for you"),
            Some(Stance::Undecided) => (amber, Sym::Question, "undecided"),
            Some(Stance::Opposes) => (theme::SEAL_RED, Sym::Cross, "against"),
            None => (grey, Sym::Question, "not known"),
        },
    }
}

/// The carved heron table with its seven, each with a seal and a word.
fn table(cx: &mut Cx<'_>, r: Rect, seats: &[(PersonId, Option<Seat>)], events: &[&Event]) {
    // Large lettering on a phone leaves no room for names round a circle.
    if cx.layout == Layout::Phone && cx.t(1.0) > 1.15 && seats.len() == 7 {
        return long_table(cx, r, seats, events);
    }
    let n = seats.len().max(1) as f32;
    let name_h = cx.t(16.0) * 1.2;
    let pr = (r.h() * 0.075).clamp(18.0, 40.0);
    let label_w = (cx.t(104.0)).min(r.w() * 0.34);
    let top = r.min.y + pr + 2.0;
    let bottom = r.max.y - pr - name_h * 2.0 - 2.0;
    let ry = (bottom - top) / (1.0 + (std::f32::consts::TAU / 14.0).cos());
    let rx = (r.w() * 0.5 - label_w * 0.5).min(ry * 1.45);
    let c = Vec2::new(r.center().x, top + ry);
    let tr = (rx - pr - 16.0).min(ry - pr - 10.0).max(24.0);
    ornament::council_table(cx.list, c + Vec2::new(0.0, name_h * 0.5), tr);
    for (i, (who, seat)) in seats.iter().enumerate() {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / n;
        let p = c + Vec2::new(a.cos() * rx, a.sin() * ry);
        cx.portrait(*who, p, pr);
        let (face, sym, word) = mark(cx, *who, *seat, events);
        ornament::wax_seal(cx.list, p + Vec2::new(pr * 0.82, pr * 0.62), pr * 0.4, face, sym);
        let name = common::short_name(cx, *who);
        let at = Rect::new(p.x - label_w * 0.5, p.y + pr, label_w, name_h);
        cx.list.rect(
            Rect::new(at.min.x + 2.0, at.min.y, at.w() - 4.0, name_h * 2.0),
            theme::PANEL_LO.alpha(0.82),
        );
        let ns = TextStyle::new(cx.t(16.0), Face::Medium, theme::IVORY).align(Align::Center);
        let ws = TextStyle::new(cx.t(16.0), Face::Italic, theme::GOLD_LIGHT).align(Align::Center);
        cx.label(at, &name, ns);
        cx.label(Rect::new(at.min.x, at.max.y, label_w, name_h), word, ws);
    }
}

/// The same seven round a long table: one at its head and three down each side, each with the whole name.
fn long_table(cx: &mut Cx<'_>, r: Rect, seats: &[(PersonId, Option<Seat>)], events: &[&Event]) {
    let line = cx.t(16.0) * 1.2;
    let row = (r.h() / 4.0).max(line * 2.0);
    let pr = (row * 0.34).clamp(14.0, 24.0);
    // The table stands between the two sides, with a column of its own.
    let board = 60.0;
    let cell = (r.w() - board) * 0.5;
    let middle = Vec2::new(r.center().x, r.min.y + row * 2.5);
    ornament::council_table(cx.list, middle, board * 0.5 - 4.0);
    for (i, (who, seat)) in seats.iter().enumerate() {
        let at = if i == 0 {
            Vec2::new(r.center().x - cell * 0.5, r.min.y)
        } else {
            // The others follow round the table from the head, as the circle is drawn.
            let (left, down) = if i <= 3 { (false, i) } else { (true, 7 - i) };
            let x = if left { r.min.x } else { r.max.x - cell };
            Vec2::new(x, r.min.y + down as f32 * row)
        };
        let p = at + Vec2::new(pr + 2.0, row * 0.5);
        cx.portrait(*who, p, pr);
        let (face, sym, word) = mark(cx, *who, *seat, events);
        ornament::wax_seal(cx.list, p + Vec2::new(pr * 0.82, pr * 0.62), pr * 0.42, face, sym);
        let name = common::short_name(cx, *who);
        let x = p.x + pr + 8.0;
        let text = Rect::new(x, p.y - line, at.x + cell - x, line);
        let ns = TextStyle::new(cx.t(16.0), Face::Medium, theme::IVORY);
        let ws = TextStyle::new(cx.t(16.0), Face::Italic, theme::GOLD_LIGHT);
        let ns = cx.fit(&name, ns, text.w());
        cx.label(text, &name, ns);
        let ws = cx.fit(word, ws, text.w());
        cx.label(Rect::new(x, p.y, text.w(), line), word, ws);
    }
}

/// The table on the left, what is said and done on the right.
fn halves(cx: &mut Cx<'_>, body: Rect) -> (Rect, Rect) {
    let share = if cx.layout != Layout::Phone {
        0.5
    } else if cx.t(1.0) > 1.15 {
        0.55
    } else {
        0.44
    };
    let (left, right) = body.split_left(body.w() * share);
    (
        left,
        Rect::new(right.min.x + 10.0, right.min.y, right.w() - 10.0, right.h()),
    )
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
    let title = format!("{title} \u{b7} Edric {}, Rolf {}", v.edric, v.rolf);
    let body = kit::frame(cx, &title, None);
    let (left, right) = halves(cx, body);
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
    // With only one thing to do, what is said gets most of the room.
    let share = if v.moves.len() <= 1 { 0.6 } else { 0.34 };
    let tall = (right.h() * share).max(88.0);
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
    let (left, right) = halves(cx, body);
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
