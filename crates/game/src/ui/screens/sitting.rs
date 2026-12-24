//! The council sitting, watched rather than read: the room stays in view on the left, a panel on the right
//! says who speaks, what they say and what can be done, and a slim strip along the top keeps the seven and
//! the count. Only what each elector has let be known is shown.
use super::super::draw::{Color, Rect};
use super::super::ornament;
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Layout, Tap};
use super::{common, kit};
use bb_sim::ids::item;
use bb_sim::world::council::{
    CouncilMove, Ground, ROLL, Seat, Stage, VOTES_NEEDED, herald_cry, proxy_line, reaction, view, vote_line,
};
use bb_sim::world::electors::{Candidate, profile};
use bb_sim::world::journal::item_name;
use bb_sim::world::toll::{Link, link_items};
use bb_sim::{Action, Event, EventId, EventKind, ItemId, PersonId, Stance};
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
fn seal(cx: &mut Cx<'_>, c: Vec2, r: f32, mark: Mark, strength: f32) {
    let green = Color::hex(0x5c9433).alpha(strength);
    let amber = Color::hex(0xc8901f).alpha(strength);
    let grey = Color::hex(0x8b8f99).alpha(strength);
    let red = theme::SEAL_RED.alpha(strength);
    let ivory = theme::IVORY.alpha(strength);
    let dark = theme::INK_DARK.alpha(strength);
    let v = |x: f32, y: f32| c + Vec2::new(x * r, y * r);
    let l = &mut *cx.list;
    let line = (r * 0.2).max(1.6);
    match mark {
        Mark::For => {
            l.circle(c, r, green);
            l.stroke(
                &[v(-0.45, 0.02), v(-0.1, 0.38), v(0.5, -0.35)],
                line,
                ivory,
                false,
            );
        }
        Mark::Against => {
            l.fill_poly(&[v(0.0, -1.15), v(1.15, 0.0), v(0.0, 1.15), v(-1.15, 0.0)], red);
            l.stroke(&[v(-0.35, -0.35), v(0.35, 0.35)], line, ivory, false);
            l.stroke(&[v(0.35, -0.35), v(-0.35, 0.35)], line, ivory, false);
        }
        Mark::Undecided => {
            l.fill_poly(&[v(0.0, -1.1), v(1.15, 0.85), v(-1.15, 0.85)], amber);
            l.stroke(&[v(-0.35, 0.25), v(0.35, 0.25)], line, dark, false);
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
    let face = if cx.layout == Layout::Phone { 17.0 } else { 23.0 };
    // Whoever also speaks for someone absent has that written under the name.
    // From the seats while the table sits, and from the votes once it has risen.
    let proxies: Vec<(PersonId, PersonId)> = seats
        .iter()
        .filter_map(|(who, s)| match s {
            Some(Seat::ByProxy(by)) => Some((*by, *who)),
            _ => None,
        })
        .chain(events.iter().filter_map(|e| match &e.kind {
            EventKind::VoteCast {
                by,
                proxy_of: Some(absent),
                ..
            } => Some((*by, *absent)),
            _ => None,
        }))
        .collect();
    let under_names = if proxies.is_empty() { 1.3 } else { 2.5 };
    let h = (small * under_names + face * 2.0 + 14.0).max(theme::MIN_TARGET_DP + 4.0);
    let r = Rect::new(area.min.x, area.min.y, area.w(), h);
    cx.list.rect(r, theme::PANEL_LO.alpha(0.88));
    ornament::gold_frame(cx.list, r, 6.0, theme::GOLD);
    let (edric, rolf) = count(events, hidden);
    // Once names are being called, those heard stand out and the rest stay quiet.
    let calling = events.iter().any(|e| vote_of(e).is_some());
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
        let voted = matches!(m, Mark::VotedEdric | Mark::VotedRolf);
        let quiet = calling && !voted;
        let c = Vec2::new(at.center().x, at.min.y + face + 4.0);
        cx.portrait(*who, c, face);
        if quiet {
            cx.list.circle(c, face + 1.0, theme::PANEL_LO.alpha(0.6));
        }
        // The mark is set on the portrait like a seal, larger once the name has been given.
        let (size, strength) = match (voted, quiet) {
            (true, _) => (11.0, 1.0),
            (false, true) => (7.0, 0.6),
            (false, false) => (8.5, 1.0),
        };
        seal(cx, c + Vec2::new(face * 0.8, face * 0.6), size, m, strength);
        let full = common::short_name(cx, *who);
        let (weight, ink) = match (voted, calling) {
            (true, _) => (Face::Bold, theme::GOLD_LIGHT),
            (false, true) => (Face::Regular, theme::INK_MUTED.alpha(0.7)),
            (false, false) => (Face::Medium, theme::IVORY),
        };
        let st = TextStyle::new(small, weight, ink).align(Align::Center);
        let name = if cx.text.measure(&full, &st, None).x <= at.w() - 4.0 {
            full.as_str()
        } else {
            full.split_whitespace().nth(1).unwrap_or(&full)
        };
        let under = face * 2.0 + 7.0;
        let room = Rect::new(at.min.x + 1.0, at.min.y + under, at.w() - 2.0, small * 1.3);
        cx.label(room, name, st);
        // Both ends of a proxy are marked, so that neither vote is taken for the voter's own.
        let proxy = proxies.iter().find_map(|p| match (p.0 == *who, p.1 == *who) {
            (true, _) => Some(("for", p.1)),
            (_, true) => Some(("by", p.0)),
            _ => None,
        });
        if let Some((word, other)) = proxy {
            let full = common::short_name(cx, other);
            let given = full.split_whitespace().nth(1).unwrap_or(&full);
            let second = Rect::new(room.min.x, room.max.y - 1.0, room.w(), small * 1.2);
            let st = TextStyle::new(small, Face::Italic, theme::IVORY).align(Align::Center);
            cx.label(second, &format!("{word} {given}"), st);
        }
        let key = format!("seat-{}", who.0);
        let shown = (cx.sel.seat != Some(*who)).then_some(*who);
        cx.hot(&key, at);
        cx.hit(&key, at, Tap::Seat(shown), true);
    }
    let st = TextStyle::new(small, Face::Medium, theme::GOLD_LIGHT).align(Align::Center);
    let x = r.max.x - count_w - 2.0;
    // Said outright, so the count is not taken for what was pledged.
    let third = (h - 6.0) / 3.0;
    let head = TextStyle::new(small, Face::Regular, theme::IVORY).align(Align::Center);
    cx.label(
        Rect::new(x, r.min.y + 3.0, count_w, third),
        &format!("{VOTES_NEEDED} to elect"),
        head,
    );
    for (i, (name, n)) in [("Edric", edric), ("Rolf", rolf)].into_iter().enumerate() {
        let at = Rect::new(x, r.min.y + 3.0 + (i + 1) as f32 * third, count_w, third);
        let so_far = if n < VOTES_NEEDED {
            format!("{name}: {n}")
        } else {
            format!("{name} {n}, elected")
        };
        // The shield beside each name is the one set on whoever gave it: the key to the letters.
        let shield = [Mark::VotedEdric, Mark::VotedRolf][i];
        let wide = cx.text.measure(&so_far, &st, None).x;
        let mid = Vec2::new(at.center().x - wide * 0.5 - 4.0, at.center().y);
        seal(cx, mid, 8.0, shield, 1.0);
        cx.label(
            Rect::new(at.min.x + 10.0, at.min.y, at.w() - 10.0, at.h()),
            &so_far,
            st,
        );
    }
    r.max.y
}

/// The share of a phone's width kept clear of panels on the left, for the face of whoever has the floor.
const FLOOR_FACE: f32 = 0.36;

/// The room around the panel's content.
const PAD: f32 = 12.0;

/// Where the panel stands: its width, and the most height it may take.
fn panel_room(cx: &Cx<'_>, top: f32) -> (f32, f32) {
    let area = kit::safe(cx).inset(4.0);
    // The result is long reading, and a phone has little height for it: there it takes the width.
    let from = match cx.layout {
        Layout::Phone if cx.world.session.is_none() => 0.22,
        // Whoever has the floor is seen a quarter of the way across: the words have the rest.
        Layout::Phone => FLOOR_FACE,
        _ => 0.52,
    };
    let most = if cx.world.session.is_none() { 700.0 } else { 520.0 };
    let x = (cx.size.x * from).max(area.max.x - most);
    (area.max.x - x, area.max.y - top - 6.0)
}

/// The panel at the lower right, as tall as what it holds, so that the room shows above it. Its foot never
/// moves, so neither does the button that stands there.
fn panel(cx: &mut Cx<'_>, top: f32, tall: f32) -> Rect {
    let area = kit::safe(cx).inset(4.0);
    let (w, most) = panel_room(cx, top);
    let h = (tall + 2.0 * PAD).min(most);
    let r = Rect::new(area.max.x - w, area.max.y - h, w, h);
    cx.panel(r);
    // The room is left to be seen: a passing notice looks for its place in the panel.
    cx.inked.push(Rect::new(0.0, top, r.min.x, cx.size.y - top));
    r.inset(PAD)
}

/// A centred line across the panel, clear of its corners; returns what is left under it.
fn line(cx: &mut Cx<'_>, r: Rect, s: &str, size: f32, face: Face, color: Color) -> Rect {
    let st = TextStyle::new(cx.t(size), face, color).align(Align::Center);
    let h = cx.layout(s, &st, Some(r.w())).height.min(r.h());
    cx.paragraph(Rect::new(r.min.x, r.min.y, r.w(), h), s, st);
    Rect::new(r.min.x, r.min.y + h + 3.0, r.w(), (r.h() - h - 3.0).max(0.0))
}

/// One more for either name settles it. Not said while the next vote is already being spoken.
fn match_point(events: &[&Event], hidden: Option<EventId>) -> Option<String> {
    let (edric, rolf) = count(events, hidden);
    if hidden.is_some() || edric >= VOTES_NEEDED || rolf >= VOTES_NEEDED {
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
fn about(cx: &mut Cx<'_>, top: f32, who: PersonId, events: &[&Event], hidden: Option<EventId>) {
    let w = cx.world;
    let name = w.people[&who].name.clone();
    let seat = w
        .session
        .as_ref()
        .and_then(|s| s.seats.iter().find(|(p, _)| *p == who).map(|(_, s)| *s));
    let mut paras = vec![
        format!("{}. {}", kit::role(w, who), profile(who).aim),
        format!("At the table: {}.", mark(cx, who, seat, events, hidden).words()),
    ];
    // The latest thing they let be known, with its reason. A vote comes first: it is what was asked for.
    let latest = w
        .known_to(w.player)
        .filter(|e| Some(e.id) != hidden)
        .filter(|e| match &e.kind {
            EventKind::MindChanged { who: p, .. } | EventKind::LeaningLearned { who: p, .. } => *p == who,
            _ => vote_of(e).is_some_and(|(p, _)| p == who),
        })
        .last();
    if let Some(e) = latest {
        let at = if vote_of(e).is_some() { 0 } else { paras.len() };
        paras.insert(at, w.describe(e));
    }
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Regular, theme::INK);
    let styled: Vec<_> = paras.iter().map(|p| (p.clone(), st)).collect();
    let (wide, _) = panel_room(cx, top);
    let need = kit::text_height(cx, &styled, wide - 2.0 * PAD);
    let tall = cx.t(22.0) * 1.3 + 3.0 + need + 6.0 + theme::MIN_TARGET_DP;
    let r = panel(cx, top, tall);
    let body = Rect::new(r.min.x, r.min.y, r.w(), r.h() - theme::MIN_TARGET_DP - 6.0);
    let body = line(cx, body, &name, 22.0, Face::Medium, theme::GOLD_LIGHT);
    kit::text(cx, body, &paras, theme::INK);
    let b = Rect::new(
        r.min.x,
        r.max.y - theme::MIN_TARGET_DP,
        r.w(),
        theme::MIN_TARGET_DP,
    );
    cx.button("seat-back", b, "Back to the table", Btn::tap(Tap::Seat(None)));
    cx.prefer("seat-back");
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
        .then(|| {
            events.iter().rev().find_map(|e| match e.kind {
                EventKind::VoteCast { by, .. } => Some(by),
                _ => None,
            })
        })
        .flatten();
    let speaker = voter.unwrap_or(v.speaker);
    let seats: Vec<(PersonId, Option<Seat>)> = v.seats.iter().map(|(p, s)| (*p, Some(*s))).collect();
    // The seals and the count stand with the words: the strip is never behind what has been said aloud.
    let foot = strip(cx, &seats, cx.sel.seat.or(Some(speaker)), &events, None);
    if let Some(who) = cx.sel.seat {
        return about(cx, foot, who, &events, hidden);
    }
    let phone = cx.layout == Layout::Phone;
    // What is spoken has the size of talk; the reason for a vote stands under it, on a line of its own.
    let spoken = TextStyle::new(cx.t(if phone { 19.0 } else { 23.0 }), Face::Regular, theme::INK);
    let beneath = TextStyle::new(cx.t(theme::BODY_DP), Face::Italic, theme::INK_MUTED);
    let vote = events.iter().rev().find(|e| vote_of(e).is_some());
    let mut said = match vote.filter(|_| voter.is_some()) {
        Some(e) => {
            let (words, reason) = vote_words(w, e);
            let mut said = vec![(format!("\u{201c}{words}\u{201d}"), spoken)];
            // A phone has room for the weightiest reason only.
            let reason = if phone {
                reason
                    .split_inclusive(". ")
                    .take(2)
                    .collect::<String>()
                    .trim_end()
                    .to_string()
            } else {
                reason
            };
            // The herald cries the count when the next name can settle it, and when it is settled.
            let (edric, rolf) = count(&events, hidden);
            let cry = herald_cry(edric, rolf).filter(|_| hidden.is_none());
            if let Some(cry) = cry {
                let loud = TextStyle::new(spoken.size, Face::Bold, theme::GOLD_LIGHT);
                said.insert(0, (format!("Herald: \u{201c}{cry}\u{201d}"), loud));
            }
            if !reason.is_empty() {
                said.push((reason, beneath));
            }
            said
        }
        None => vec![(format!("\u{201c}{}\u{201d}", v.line), spoken)],
    };
    // What the rest of the table makes of the piece just laid down.
    let answered = (v.stage == Stage::Evidence).then(|| reaction(w)).flatten();
    for (who, words) in answered.iter().flatten().skip(1) {
        let name = &w.people[who].name;
        said.push((format!("{name}: \u{201c}{words}\u{201d}"), spoken));
    }
    if v.stage == Stage::Evidence
        && let Some(note) = papers(w, &events)
    {
        said.push((note, beneath));
    }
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
            said.push((w.describe(e), beneath));
        }
    }
    let mut opts = Vec::new();
    for (step, words) in &v.moves {
        let note = match step {
            CouncilMove::Speak(t) => format!("Speak of {}.", theme_name(*t)),
            CouncilMove::Show(i) => format!("Everyone here will have seen {}.", item_name(*i)),
            CouncilMove::Answer(a) => match bb_sim::world::council::pledge_price(w) {
                Some(price) if *a == bb_sim::world::council::Answer::Pledge => price,
                _ => answer_note(*a).to_string(),
            },
            _ => String::new(),
        };
        let action = Action::Council { step: *step };
        let mut o = kit::act_then(cx, words.clone(), action, vec![Tap::Page(0), Tap::Leaf(0)]);
        // With large lettering the words of an address say enough, and two of them fit a page.
        let terse = matches!(step, CouncilMove::Speak(_)) && cx.t(1.0) > 1.15;
        // A phone sets the answers side by side, and leaves out what only says an answer over again.
        let echo = matches!(
            step,
            CouncilMove::Speak(_)
                | CouncilMove::Answer(
                    bb_sim::world::council::Answer::Admit
                        | bb_sim::world::council::Answer::Stand
                        | bb_sim::world::council::Answer::Silence
                )
        );
        let phone = cx.layout == Layout::Phone;
        o.note = if terse || phone && echo && o.enabled {
            String::new()
        } else {
            note
        };
        opts.push(o);
    }

    if phone && opts.len() > 1 {
        // The herald is not looked at, so his business may have the whole width.
        let seen = (v.stage != Stage::Address && speaker != bb_sim::ids::person::HERALD)
            .then_some(cx.size.x * FLOOR_FACE);
        return answers_across(
            cx,
            (foot, seen),
            &w.people[&speaker].name,
            title,
            &events,
            hidden,
            said,
            opts,
        );
    }

    // Who speaks and at which step, on one line: the choices need the room.
    let head = format!("{} \u{b7} {title}", w.people[&speaker].name);
    // Where the herald cries the count, the heading need not say it too.
    let cried = said.iter().any(|(s, _)| s.starts_with("Herald:"));
    let near = match_point(&events, hidden).filter(|_| !cried);
    let (wide, most) = panel_room(cx, foot);
    let inner = wide - 2.0 * PAD;
    let mut heads = 0.0;
    for (s, face) in [(Some(&head), Face::Medium), (near.as_ref(), Face::Bold)] {
        if let Some(s) = s {
            let st = TextStyle::new(cx.t(theme::BODY_DP), face, theme::INK);
            heads += cx.layout(s, &st, Some(inner)).height + 3.0;
        }
    }
    let choices = kit::options_height(cx, &opts, inner);
    let room = most - 2.0 * PAD - heads - 6.0;
    // Words that would not stand on one page are set at the size of the answers, the reasons smaller still.
    if kit::text_height(cx, &said, inner) > room - choices {
        let body = cx.t(theme::BODY_DP);
        let small = cx.t(theme::MIN_TEXT_DP);
        for (_, st) in &mut said {
            st.size = if st.face == Face::Italic { small } else { body };
        }
    }
    // Where even that will not do, the reason is left to the seat, which tells it when pressed: what is said
    // and what the herald cries stand on the first page.
    if voter.is_some()
        && said.last().is_some_and(|(_, st)| st.face == Face::Italic)
        && kit::text_height(cx, &said, inner) + 10.0 > room - choices
    {
        said.pop();
    }
    let need = kit::text_height(cx, &said, inner);
    // With one thing to do, everything but its button is the words'. With several they leave the choices
    // most of the room.
    let keep = if opts.len() <= 1 {
        choices
    } else {
        choices.min((room - need).max(room * 0.6))
    };
    let tall = need.min((room - keep).max(96.0));
    let mut r = panel(cx, foot, heads + tall + 6.0 + choices);
    r = line(cx, r, &head, theme::BODY_DP, Face::Medium, theme::GOLD_LIGHT);
    if let Some(n) = &near {
        r = line(cx, r, n, theme::BODY_DP, Face::Bold, theme::GOLD_LIGHT);
    }
    kit::text_styled(cx, Rect::new(r.min.x, r.min.y, r.w(), tall), &said, theme::INK);
    // The last choices stand on the panel's foot, where they stood before.
    let h = choices.min(r.h() - tall - 6.0);
    let list = Rect::new(r.min.x, r.max.y - h, r.w(), h);
    kit::options(cx, list, opts, 1);
}

/// A phone's sitting where there is a choice to make: the panel takes the width under the strip, the words
/// that have been spoken fold to the size of the answers, and every answer stands in view, two across.
#[allow(clippy::too_many_arguments)]
fn answers_across(
    cx: &mut Cx<'_>,
    (top, face_at): (f32, Option<f32>),
    speaker: &str,
    title: &str,
    events: &[&Event],
    hidden: Option<EventId>,
    mut said: Vec<(String, TextStyle)>,
    mut opts: Vec<kit::Opt>,
) {
    let mut area = kit::safe(cx).inset(4.0);
    let pad = 8.0;
    for (_, st) in &mut said {
        st.size = cx.t(theme::BODY_DP);
    }
    // Beside the speaker's face where the words and answers stand there whole, across the screen if not.
    if let Some(x) = face_at {
        let narrow = area.max.x - x.max(area.min.x) - 2.0 * pad;
        let tall = kit::text_height(cx, &said, narrow) + kit::height_across(cx, &opts, narrow, 0.0);
        if tall + 50.0 <= area.max.y - top {
            area = Rect::new(x, area.min.y, area.max.x - x, area.h());
        }
    }
    let wide = area.w() - 2.0 * pad;
    // One line of heading: who speaks, and what is at stake if the next name settles it.
    let at = match_point(events, hidden).unwrap_or_else(|| title.to_string());
    let head = format!("{speaker} \u{b7} {at}");
    let heading = TextStyle::new(cx.t(theme::BODY_DP), Face::Medium, theme::GOLD_LIGHT);
    let heading_h = cx.layout(&head, &heading, Some(wide)).height + 3.0;
    let room = area.max.y - top - 4.0 - 2.0 * pad - heading_h;
    let need = kit::text_height(cx, &said, wide);
    // The notes under the answers are kept only while they cost the words nothing.
    if need + 6.0 + kit::height_across(cx, &opts, wide, 0.0) > room {
        opts.iter_mut().for_each(|o| o.note.clear());
    }
    let choices = kit::height_across(cx, &opts, wide, (room - need - 6.0).max(0.0));
    let tall = need.min((room - choices - 6.0).max(48.0));
    let h = (2.0 * pad + heading_h + tall + 6.0 + choices).min(area.max.y - top - 4.0);
    let panel = Rect::new(area.min.x, area.max.y - h, area.w(), h);
    cx.panel(panel);
    let r = panel.inset(pad);
    let r = line(cx, r, &head, theme::BODY_DP, Face::Medium, theme::GOLD_LIGHT);
    kit::text_styled(cx, Rect::new(r.min.x, r.min.y, r.w(), tall), &said, theme::INK);
    let y = r.min.y + tall + 6.0;
    kit::options(cx, Rect::new(r.min.x, y, r.w(), r.max.y - y), opts, 1);
}

/// What was said as a name was given, and why, as the count has it.
fn vote_words(w: &bb_sim::World, e: &Event) -> (String, String) {
    let EventKind::VoteCast {
        by,
        candidate,
        proxy_of,
        reasons,
    } = &e.kind
    else {
        return (w.describe(e), String::new());
    };
    let name = match candidate {
        Candidate::Edric => "Edric",
        Candidate::Rolf => "Rolf",
    };
    let leading = reasons.first().map_or("", |r| r.text.as_str());
    let words = match proxy_of {
        Some(of) => proxy_line(w, *by, *of, *candidate),
        None => vote_line(*by, *candidate, Ground::of(leading)).to_string(),
    };
    // Who named whom, then what weighed. Of Rolf's own name there is nothing to add.
    let why: Vec<&str> = reasons.iter().map(|r| r.text.as_str()).collect();
    let who = match proxy_of {
        Some(of) => format!("{}, for {},", w.people[by].name, w.people[of].name),
        None => w.people[by].name.clone(),
    };
    let why = if *by == bb_sim::ids::person::ROLF {
        String::new()
    } else {
        format!(" {}", why.join(" "))
    };
    (words, format!("{who} named {name}.{why}"))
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

/// What the house's own papers are worth at the table, while evidence is asked for: why the letter is not
/// offered, what would agree with what lies there, and where such a thing is kept, as far as the player can know.
fn papers(w: &bb_sim::World, events: &[&Event]) -> Option<String> {
    let held = |i: ItemId| w.holder.get(&i) == Some(&w.player) && !w.toll.concealed.contains(&i);
    let laid: Vec<ItemId> = events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Addressed { with, .. } => with,
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    if held(item::YSABEL_LETTER) {
        out.push("Ysabel's letter stays with you: it says where to look, and proves no sum.".to_string());
    }
    // Only pieces that have been read tell what would bear them out.
    let lies = |i| laid.contains(&i) && w.toll.inspected.contains(&i);
    let backed = |i| {
        Link::ALL.into_iter().any(|l| {
            let (a, b) = link_items(l);
            (a == i && (held(b) || laid.contains(&b))) || (b == i && (held(a) || laid.contains(&a)))
        })
    };
    if lies(item::FERRY_BOOK) && !backed(item::FERRY_BOOK) {
        out.push(
            "A second paper to agree with the book: the guild's register of firms, kept by the guild clerk, \
             or the mason's tally at Oakwood."
                .to_string(),
        );
    } else if lies(item::MASON_TALLY) && !backed(item::MASON_TALLY) {
        out.push("A second paper to agree with the tally: the guild's register of firms.".to_string());
    } else if let Some(second) = item::EVIDENCE.into_iter().find(|&b| {
        held(b)
            && !laid.contains(&b)
            && Link::ALL.into_iter().any(|l| {
                let (x, y) = link_items(l);
                (x == b && laid.contains(&y)) || (y == b && laid.contains(&x))
            })
    }) {
        let mut name = item_name(second).to_string();
        name[..1].make_ascii_uppercase();
        out.push(format!("{name} bears on what lies there."));
    }
    (!out.is_empty()).then(|| out.join(" "))
}

/// After the last name: what the council decided in large words, then why each said so.
fn result(cx: &mut Cx<'_>, events: &[&Event], hidden: Option<EventId>) {
    let w = cx.world;
    let seats: Vec<(PersonId, Option<Seat>)> = ROLL.into_iter().map(|p| (p, None)).collect();
    let last = events.iter().rev().find_map(|e| vote_of(e)).map(|(p, _)| p);
    let foot = strip(cx, &seats, cx.sel.seat.or(last), events, hidden);
    if let Some(who) = cx.sel.seat {
        return about(cx, foot, who, events, hidden);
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
        Some((_, None, ..)) if w.council_done => "Rolf keeps the chain",
        Some((_, None, ..)) => "Nobody is Warden yet",
        None => "Word has not reached you",
    };
    // A wardenship that hung on the last name is told as one.
    let close = decided.and_then(|(_, _, e, r)| herald_cry(e.into(), r.into()));
    let large = match close {
        Some(_) => format!("Four to three: {large}"),
        None => large.to_string(),
    };
    let large = large.as_str();
    let mut paras: Vec<String> = close
        .iter()
        .map(|c| format!("Herald: \u{201c}{c}\u{201d}"))
        .collect();
    if let Some((e, ..)) = decided {
        paras.push(w.describe(e));
    }
    paras.extend(
        events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::VoteCast { .. } | EventKind::Absent { .. }))
            .map(|e| w.describe(e)),
    );
    if paras.is_empty() {
        paras.push("The council has voted.".to_string());
    }
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Regular, theme::INK);
    let styled: Vec<_> = paras.iter().map(|p| (p.clone(), st)).collect();
    let (wide, most) = panel_room(cx, foot);
    let need = kit::text_height(cx, &styled, wide - 2.0 * PAD);
    let tall = cx.t(30.0) * 1.3 + 3.0 + need + 6.0 + 52.0;
    let rise = Btn::tap(Tap::Home).primary();
    // Where the reasons will not stand on one page, each vote has a line, and its reason when pressed.
    if tall + 2.0 * PAD > most {
        let votes: Vec<(PersonId, Candidate)> = events.iter().filter_map(|e| vote_of(e)).collect();
        let rows = (votes.len() + 2) / 2;
        let head = cx.t(24.0) * 1.3 + 3.0;
        let mut r = panel(cx, foot, head + rows as f32 * 52.0 - 4.0);
        r = line(cx, r, large, 24.0, Face::Bold, theme::GOLD_LIGHT);
        let cell = |i: usize| {
            let w = (r.w() - 6.0) * 0.5;
            let at = Vec2::new(
                r.min.x + (i % 2) as f32 * (w + 6.0),
                r.min.y + (i / 2) as f32 * 52.0,
            );
            Rect::new(at.x, at.y, w, 48.0)
        };
        for (i, (who, c)) in votes.iter().enumerate() {
            let name = common::short_name(cx, *who);
            let for_whom = match c {
                Candidate::Edric => "Edric",
                Candidate::Rolf => "Rolf",
            };
            let b = Btn::tap(Tap::Seat(Some(*who)));
            cx.button(
                &format!("vote-{}", who.0),
                cell(i),
                &format!("{name}: {for_whom}"),
                b,
            );
        }
        cx.button("rise", cell(votes.len()), "Rise", rise);
        cx.prefer("rise");
        return;
    }
    let mut r = panel(cx, foot, tall);
    r = line(cx, r, large, 30.0, Face::Bold, theme::GOLD_LIGHT);
    let words = Rect::new(r.min.x, r.min.y, r.w(), r.h() - 52.0 - 6.0);
    kit::text(cx, words, &paras, theme::INK);
    let b = Rect::new(r.min.x, r.max.y - 52.0, r.w(), 52.0);
    cx.button("rise", b, "Rise from the table", rise);
    kit::prefer_reading(cx, "rise");
}
