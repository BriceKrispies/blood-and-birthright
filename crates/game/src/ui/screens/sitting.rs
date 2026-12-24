//! The council sitting, watched rather than read: the room stays in view on the left, a panel on the right
//! says who speaks, what they say and what can be done, and a slim strip along the top keeps the seven and
//! the count. Only what each elector has let be known is shown.
use super::super::Tap;
use super::super::draw::{Color, Rect};
use super::super::ornament;
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::{common, kit};
use bb_sim::world::council::{CouncilMove, ROLL, Seat, Stage, VOTES_NEEDED, view};
use bb_sim::world::electors::{Candidate, profile};
use bb_sim::world::journal::item_name;
use bb_sim::{Action, Event, EventId, EventKind, PersonId, Stance};
use glam::Vec2;

/// How long a vote's words are on the screen before its seal and the count change.
pub const REVEAL_SECONDS: f32 = 1.6;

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

/// Whose chair a vote was cast for, and for whom.
fn vote_of(e: &Event) -> Option<(PersonId, Candidate)> {
    match &e.kind {
        EventKind::VoteCast {
            by,
            candidate,
            proxy_of,
            ..
        } => Some((proxy_of.unwrap_or(*by), *candidate)),
        _ => None,
    }
}

/// The vote just spoken, whose seal is not yet set.
fn unsealed(cx: &Cx<'_>, events: &[&Event]) -> Option<EventId> {
    cx.sel.vote_age?;
    events.iter().rev().find(|e| vote_of(e).is_some()).map(|e| e.id)
}

/// What a chair shows. Each has its own shape as well as its own colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    For,
    Against,
    Undecided,
    Unknown,
    Absent,
    VotedEdric,
    VotedRolf,
}

impl Mark {
    fn words(self) -> &'static str {
        match self {
            Mark::For => "for Edric",
            Mark::Against => "against Edric",
            Mark::Undecided => "undecided",
            Mark::Unknown => "not known",
            Mark::Absent => "absent",
            Mark::VotedEdric => "named Edric",
            Mark::VotedRolf => "named Rolf",
        }
    }
}

/// What the player knows of this chair, leaving out the vote still to be sealed.
fn mark(cx: &Cx<'_>, who: PersonId, seat: Option<Seat>, events: &[&Event], hidden: Option<EventId>) -> Mark {
    let w = cx.world;
    let voted = events
        .iter()
        .filter(|e| Some(e.id) != hidden)
        .find_map(|e| vote_of(e).filter(|(p, _)| *p == who));
    match voted {
        Some((_, Candidate::Edric)) => return Mark::VotedEdric,
        Some((_, Candidate::Rolf)) => return Mark::VotedRolf,
        None => {}
    }
    if seat == Some(Seat::Absent)
        || events
            .iter()
            .any(|e| matches!(e.kind, EventKind::Absent { who: p } if p == who))
    {
        return Mark::Absent;
    }
    let stance = w
        .known_to(w.player)
        .filter(|e| Some(e.id) != hidden)
        .filter_map(|e| match &e.kind {
            EventKind::MindChanged { who: p, to, .. } if *p == who => Some(*to),
            EventKind::LeaningLearned { who: p, leaning } if *p == who => Some(*leaning),
            _ => vote_of(e).filter(|(p, _)| *p == who).map(|(_, c)| match c {
                Candidate::Edric => Stance::Supports,
                Candidate::Rolf => Stance::Opposes,
            }),
        })
        .last();
    match stance {
        Some(Stance::Supports) => Mark::For,
        Some(Stance::Undecided) => Mark::Undecided,
        Some(Stance::Opposes) => Mark::Against,
        None => Mark::Unknown,
    }
}

/// Circle for, diamond against, triangle undecided, open ring not known, empty square absent; a vote is a
/// shield with the initial of the name given.
fn seal(cx: &mut Cx<'_>, c: Vec2, r: f32, mark: Mark) {
    let green = Color::hex(0x5c9433);
    let amber = Color::hex(0xc8901f);
    let grey = Color::hex(0x8b8f99);
    let red = theme::SEAL_RED;
    let v = |x: f32, y: f32| c + Vec2::new(x * r, y * r);
    let l = &mut *cx.list;
    let line = (r * 0.2).max(1.6);
    match mark {
        Mark::For => {
            l.circle(c, r, green);
            l.stroke(
                &[v(-0.45, 0.02), v(-0.1, 0.38), v(0.5, -0.35)],
                line,
                theme::IVORY,
                false,
            );
        }
        Mark::Against => {
            l.fill_poly(&[v(0.0, -1.15), v(1.15, 0.0), v(0.0, 1.15), v(-1.15, 0.0)], red);
            l.stroke(&[v(-0.35, -0.35), v(0.35, 0.35)], line, theme::IVORY, false);
            l.stroke(&[v(0.35, -0.35), v(-0.35, 0.35)], line, theme::IVORY, false);
        }
        Mark::Undecided => {
            l.fill_poly(&[v(0.0, -1.1), v(1.15, 0.85), v(-1.15, 0.85)], amber);
            l.stroke(&[v(-0.35, 0.25), v(0.35, 0.25)], line, theme::INK_DARK, false);
        }
        Mark::Unknown => l.ring(c, r * 0.85, line, grey),
        Mark::Absent => {
            let square = [v(-0.8, -0.8), v(0.8, -0.8), v(0.8, 0.8), v(-0.8, 0.8)];
            l.stroke(&square, line, grey, true);
            l.stroke(&[v(-0.8, 0.8), v(0.8, -0.8)], line, grey, false);
        }
        Mark::VotedEdric | Mark::VotedRolf => {
            let (face, initial) = if mark == Mark::VotedEdric {
                (green, "E")
            } else {
                (red, "R")
            };
            let shield = [
                v(-1.05, -1.1),
                v(1.05, -1.1),
                v(1.05, 0.25),
                v(0.0, 1.25),
                v(-1.05, 0.25),
            ];
            l.fill_poly(&shield, face);
            l.stroke(&shield, 1.5, theme::GOLD_LIGHT, true);
            let st = TextStyle::new(r * 1.45, Face::Bold, theme::IVORY).align(Align::Center);
            cx.label(Rect::new(c.x - r, c.y - r * 1.05, r * 2.0, r * 2.0), initial, st);
        }
    }
}

/// The count as the strip has it: the session's, less the vote still to be sealed.
fn count(events: &[&Event], hidden: Option<EventId>) -> (usize, usize) {
    let votes = events
        .iter()
        .filter(|e| Some(e.id) != hidden)
        .filter_map(|e| vote_of(e));
    votes.fold((0, 0), |(e, r), (_, c)| match c {
        Candidate::Edric => (e + 1, r),
        Candidate::Rolf => (e, r + 1),
    })
}

/// The seven in roll order and the count toward four. Returns the strip's foot.
fn strip(
    cx: &mut Cx<'_>,
    seats: &[(PersonId, Option<Seat>)],
    marked: Option<PersonId>,
    events: &[&Event],
    hidden: Option<EventId>,
) -> f32 {
    let area = kit::safe(cx).inset(4.0);
    let small = cx.t(theme::MIN_TEXT_DP);
    let h = (small * 1.3 + 30.0).max(theme::MIN_TARGET_DP + 4.0);
    let r = Rect::new(area.min.x, area.min.y, area.w(), h);
    cx.list.rect(r, theme::PANEL_LO.alpha(0.88));
    ornament::gold_frame(cx.list, r, 6.0, theme::GOLD);
    let (edric, rolf) = count(events, hidden);
    let count_w = cx.t(104.0).min(r.w() * 0.18);
    let cell = (r.w() - count_w - 8.0) / seats.len().max(1) as f32;
    for (i, (who, seat)) in seats.iter().enumerate() {
        let at = Rect::new(
            r.min.x + 4.0 + i as f32 * cell,
            r.min.y + 2.0,
            cell - 2.0,
            h - 4.0,
        );
        if marked == Some(*who) {
            cx.list.rect(at, theme::PLAQUE_HI.alpha(0.28));
            ornament::gold_frame(cx.list, at, 5.0, theme::GOLD_LIGHT);
            cx.list.rect(
                Rect::new(at.min.x + 3.0, at.max.y - 3.0, at.w() - 6.0, 3.0),
                theme::GOLD_LIGHT,
            );
        }
        let m = mark(cx, *who, *seat, events, hidden);
        seal(cx, Vec2::new(at.center().x, at.min.y + 14.0), 10.0, m);
        let full = common::short_name(cx, *who);
        let st = TextStyle::new(small, Face::Medium, theme::IVORY).align(Align::Center);
        let name = if cx.text.measure(&full, &st, None).x <= at.w() - 4.0 {
            full.as_str()
        } else {
            full.split_whitespace().nth(1).unwrap_or(&full)
        };
        let room = Rect::new(at.min.x + 1.0, at.min.y + 25.0, at.w() - 2.0, at.h() - 26.0);
        cx.label(room, name, st);
        let key = format!("seat-{}", who.0);
        let shown = (cx.sel.seat != Some(*who)).then_some(*who);
        cx.hot(&key, at);
        cx.hit(&key, at, Tap::Seat(shown), true);
    }
    let st = TextStyle::new(small, Face::Medium, theme::GOLD_LIGHT).align(Align::Center);
    let x = r.max.x - count_w - 2.0;
    let half = (h - 6.0) * 0.5;
    for (i, (name, n)) in [("Edric", edric), ("Rolf", rolf)].into_iter().enumerate() {
        let at = Rect::new(x, r.min.y + 3.0 + i as f32 * half, count_w, half);
        let so_far = if n < VOTES_NEEDED {
            format!("{name} {n} of {VOTES_NEEDED}")
        } else {
            format!("{name} {n}, elected")
        };
        cx.label(at, &so_far, st);
    }
    r.max.y
}

/// The panel on the right, under the strip. The left of the picture is the room's.
fn panel(cx: &mut Cx<'_>, top: f32) -> Rect {
    let area = kit::safe(cx).inset(4.0);
    let x = (cx.size.x * 0.52).max(area.max.x - 560.0);
    let r = Rect::new(x, top + 6.0, area.max.x - x, area.max.y - top - 6.0);
    cx.panel(r);
    // The room is left to be seen: a passing notice looks for its place in the panel.
    cx.inked.push(Rect::new(0.0, top, x, cx.size.y - top));
    r.inset(10.0)
}

/// A centred line across the panel, clear of its corners; returns what is left under it.
fn line(cx: &mut Cx<'_>, r: Rect, s: &str, size: f32, face: Face, color: Color) -> Rect {
    let st = TextStyle::new(cx.t(size), face, color).align(Align::Center);
    let h = cx.layout(s, &st, Some(r.w())).height.min(r.h());
    cx.paragraph(Rect::new(r.min.x, r.min.y, r.w(), h), s, st);
    Rect::new(r.min.x, r.min.y + h + 3.0, r.w(), (r.h() - h - 3.0).max(0.0))
}

/// One more for either name settles it.
fn match_point(events: &[&Event], hidden: Option<EventId>) -> Option<String> {
    let (edric, rolf) = count(events, hidden);
    if edric >= VOTES_NEEDED || rolf >= VOTES_NEEDED {
        return None;
    }
    let near = VOTES_NEEDED - 1;
    match (edric == near, rolf == near) {
        (true, true) => Some("Three each. The next vote elects.".into()),
        (true, false) => Some("Edric has three. One more elects him.".into()),
        (false, true) => Some("Rolf has three. One more elects him.".into()),
        _ => None,
    }
}

/// What the player knows of one of the seven, in place of the step, which waits.
fn about(cx: &mut Cx<'_>, r: Rect, who: PersonId, events: &[&Event], hidden: Option<EventId>) {
    let w = cx.world;
    let name = w.people[&who].name.clone();
    let body = Rect::new(r.min.x, r.min.y, r.w(), r.h() - theme::MIN_TARGET_DP - 6.0);
    let body = line(cx, body, &name, 22.0, Face::Medium, theme::GOLD_LIGHT);
    let seat = w
        .session
        .as_ref()
        .and_then(|s| s.seats.iter().find(|(p, _)| *p == who).map(|(_, s)| *s));
    let mut paras = vec![
        format!("{}. {}", kit::role(w, who), profile(who).aim),
        format!("At the table: {}.", mark(cx, who, seat, events, hidden).words()),
    ];
    // The latest thing they let be known, with its reason.
    paras.extend(
        w.known_to(w.player)
            .filter(|e| Some(e.id) != hidden)
            .filter(|e| match &e.kind {
                EventKind::MindChanged { who: p, .. } | EventKind::LeaningLearned { who: p, .. } => *p == who,
                _ => vote_of(e).is_some_and(|(p, _)| p == who),
            })
            .last()
            .map(|e| w.describe(e)),
    );
    kit::text(cx, body, &paras, theme::INK);
    let b = Rect::new(
        r.min.x,
        r.max.y - theme::MIN_TARGET_DP,
        r.w(),
        theme::MIN_TARGET_DP,
    );
    cx.button("seat-back", b, "Back to the table", Btn::tap(Tap::Seat(None)));
}

pub fn draw(cx: &mut Cx<'_>) {
    let w = cx.world;
    let events = this_sitting(cx);
    let hidden = unsealed(cx, &events);
    let Some(v) = view(w) else {
        return result(cx, &events, hidden);
    };
    let title = match v.stage {
        Stage::Arrivals => "the council gathers",
        Stage::Address => "your address",
        Stage::Challenge => "a challenge",
        Stage::Evidence => "evidence",
        Stage::Voting => "the roll",
    };
    // Who speaks: while names are called, the one whose vote was last heard.
    let voter = (v.stage == Stage::Voting)
        .then(|| events.iter().rev().find_map(|e| vote_of(e)))
        .flatten()
        .map(|(p, _)| p);
    let speaker = voter.unwrap_or(v.speaker);
    let seats: Vec<(PersonId, Option<Seat>)> = v.seats.iter().map(|(p, s)| (*p, Some(*s))).collect();
    let foot = strip(cx, &seats, cx.sel.seat.or(Some(speaker)), &events, hidden);
    let mut r = panel(cx, foot);
    if let Some(who) = cx.sel.seat {
        return about(cx, r, who, &events, hidden);
    }
    // Who speaks and at which step, on one line: the choices need the room.
    let head = format!("{} \u{b7} {title}", w.people[&speaker].name);
    r = line(cx, r, &head, theme::BODY_DP, Face::Medium, theme::GOLD_LIGHT);
    if let Some(near) = match_point(&events, hidden) {
        r = line(cx, r, &near, theme::BODY_DP, Face::Bold, theme::GOLD_LIGHT);
    }

    let mut said = vec![if voter.is_some() {
        v.line.clone()
    } else {
        format!("\u{201c}{}\u{201d}", v.line)
    }];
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
    // The words take what they need, up to their share; the choices have the rest.
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Regular, theme::INK);
    let need: f32 = said
        .iter()
        .map(|s| cx.layout(s, &st, Some(r.w())).height + 8.0)
        .sum();
    // With one thing to do, everything but its button is theirs.
    let most = if v.moves.len() <= 1 {
        r.h() - theme::MIN_TARGET_DP - 14.0
    } else {
        r.h() * 0.4
    };
    let tall = need.min(most.max(96.0));
    kit::text(cx, Rect::new(r.min.x, r.min.y, r.w(), tall), &said, theme::INK);
    let list = Rect::new(r.min.x, r.min.y + tall + 6.0, r.w(), r.h() - tall - 6.0);
    let mut opts = Vec::new();
    for (step, words) in &v.moves {
        let note = match step {
            CouncilMove::Speak(t) => format!("Speak of {}.", theme_name(*t)),
            CouncilMove::Show(i) => format!("Everyone here will have seen {}.", item_name(*i)),
            CouncilMove::Answer(a) => answer_note(*a).to_string(),
            _ => String::new(),
        };
        let action = Action::Council { step: *step };
        let mut o = kit::act_then(cx, words.clone(), action, vec![Tap::Page(0), Tap::Leaf(0)]);
        // With large lettering the words of an address say enough, and two of them fit a page.
        let terse = matches!(step, CouncilMove::Speak(_)) && cx.t(1.0) > 1.15;
        o.note = if terse { String::new() } else { note };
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

/// After the last name: what the council decided in large words, then why each said so.
fn result(cx: &mut Cx<'_>, events: &[&Event], hidden: Option<EventId>) {
    let w = cx.world;
    let seats: Vec<(PersonId, Option<Seat>)> = ROLL.into_iter().map(|p| (p, None)).collect();
    let last = events.iter().rev().find_map(|e| vote_of(e)).map(|(p, _)| p);
    let foot = strip(cx, &seats, cx.sel.seat.or(last), events, hidden);
    let mut r = panel(cx, foot);
    if let Some(who) = cx.sel.seat {
        return about(cx, r, who, events, hidden);
    }
    let decided = events.iter().rev().find_map(|e| match e.kind {
        EventKind::CouncilResult {
            elected, edric, rolf, ..
        } => Some((e, elected, edric, rolf)),
        _ => None,
    });
    let large = match decided {
        Some((_, Some(Candidate::Edric), ..)) => "Edric is Warden",
        Some((_, Some(Candidate::Rolf), ..)) => "Rolf is Warden",
        Some((_, None, ..)) => "Nobody is Warden yet",
        None => "Word has not reached you",
    };
    r = line(cx, r, large, 30.0, Face::Bold, theme::GOLD_LIGHT);
    let mut paras = Vec::new();
    if let Some((e, ..)) = decided {
        paras.push(w.describe(e));
    }
    paras.extend(
        events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::VoteCast { .. } | EventKind::Absent { .. }))
            .map(|e| w.describe(e)),
    );
    // The name called last is heard first, before its seal is set.
    if hidden.is_some()
        && let Some(e) = events.iter().rev().find(|e| Some(e.id) == hidden)
    {
        paras.insert(0, w.describe(e));
    }
    let tall = r.h() - theme::MIN_TARGET_DP - 6.0;
    if paras.is_empty() {
        paras.push("The council has voted.".to_string());
    }
    kit::text(cx, Rect::new(r.min.x, r.min.y, r.w(), tall), &paras, theme::INK);
    let b = Rect::new(r.min.x, r.max.y - 52.0, r.w(), 52.0);
    cx.button("rise", b, "Rise from the table", Btn::tap(Tap::Home).primary());
}
