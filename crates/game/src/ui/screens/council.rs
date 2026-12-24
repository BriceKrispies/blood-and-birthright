//! Council: seven electors around a carved heron table. A seal's shape and colour show where each
//! stands, as far as the player has learned it and no further.
use super::super::draw::{Color, Rect};
use super::super::ornament::{self, Sym};
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Ask, Layout, Screen, Tap};
use super::hud::stance_colour;
use super::{affairs, common, kit, people, talk};
use bb_sim::Action;
use bb_sim::ids::person::*;
use bb_sim::world::council::VOTES_NEEDED;
use bb_sim::world::dialogue::Topic;
use bb_sim::world::electors::{self, Candidate, Firmness, Hold};
use bb_sim::world::promises::{self, Term};
use bb_sim::{EventKind, PersonId, Stance};
use glam::Vec2;

/// Clockwise from the head of the table.
const SEATS: [PersonId; 7] = [MAUD, BERAN, ROLF, AGNES, OREN, SIR_HUGH, YSABEL];

fn electors(cx: &Cx<'_>) -> Vec<PersonId> {
    let mut out: Vec<PersonId> = SEATS
        .into_iter()
        .filter(|p| cx.world.council.contains_key(p))
        .collect();
    out.extend(cx.world.council.keys().filter(|p| !SEATS.contains(p)));
    out
}

/// Seal face, emblem and word for a known or unknown stance.
fn seal(stance: Option<Stance>) -> (Color, Sym, &'static str) {
    match stance {
        Some(Stance::Supports) => (Color::hex(0x4f7f2c), Sym::Check, "Means to name you"),
        Some(Stance::Undecided) => (Color::hex(0xb47c1e), Sym::Question, "Undecided"),
        Some(Stance::Opposes) => (theme::SEAL_RED, Sym::Cross, "Means to name Rolf"),
        None => (Color::hex(0x5d6068), Sym::Question, "Not known to you"),
    }
}

/// Known supporters, undecided, opponents and those not yet heard from.
fn tally(cx: &Cx<'_>) -> [usize; 4] {
    let mut n = [0; 4];
    for p in electors(cx) {
        n[match common::known(cx, p) {
            Some(Stance::Supports) => 0,
            Some(Stance::Undecided) => 1,
            Some(Stance::Opposes) => 2,
            None => 3,
        }] += 1;
    }
    n
}

/// The mark of a voice that is pledged and can still be bought: a coin, at the foot of the portrait or shield.
pub fn coin(list: &mut super::super::draw::DrawList, c: Vec2, r: f32) {
    list.circle(c, r + 1.0, theme::PANEL_LO);
    list.circle(c, r, theme::GOLD_LIGHT);
    list.ring(c, r * 0.66, (r * 0.18).max(0.8), theme::PANEL_LO);
}

/// What holds a courted elector, or what would, in one line.
fn hold_line(cx: &Cx<'_>, who: PersonId) -> Option<String> {
    let w = cx.world;
    if w.council_done || w.player != EDRIC {
        return None;
    }
    let p = w.people[&who].pronoun;
    let (subject, object) = (capital(p.subject()), p.object());
    match electors::firmness(w, who) {
        Some(Firmness::Bound(Hold::Promise)) => {
            return Some(format!("Your promise holds {object} against Rolf."));
        }
        Some(Firmness::Bound(Hold::Office)) => {
            return Some(format!("The office you gave holds {object} against Rolf."));
        }
        _ => {}
    }
    if electors::bound(w, who).is_some() {
        return None;
    }
    let (oath, chair) = match who {
        SIR_HUGH => ("guild rights", "the Guild Master's chair"),
        OREN => ("a chapel roof", "your chaplaincy"),
        MAUD => ("a grain reserve", ""),
        _ => return None,
    };
    let (may_swear, may_seat) = electors::answers_to_rolf(w, who);
    let answer = match (may_swear, may_seat) {
        (true, true) => format!("Promise {oath} or give {chair}."),
        (true, false) => format!("Promise {oath}."),
        (false, true) => format!("Give {chair}."),
        (false, false) => String::new(),
    };
    let said = if electors::courted(w, who) {
        if matches!(electors::firmness(w, who), Some(Firmness::Loose { .. })) {
            format!("Rolf has made {object} an offer. {subject} may not stand by you.")
        } else {
            format!("Rolf has made {object} an offer.")
        }
    } else if electors::firmness(w, who).is_some() {
        format!("Nothing binds {object}: {} can be bought.", p.subject())
    } else {
        return None;
    };
    Some(format!("{said} {answer}").trim_end().to_string())
}

fn capital(word: &str) -> String {
    let mut s = word.to_string();
    s[..1].make_ascii_uppercase();
    s
}

pub fn draw(cx: &mut Cx<'_>, content: Rect) {
    let phone = cx.layout == Layout::Phone;
    let foot = if phone { 0.0 } else { 40.0 };
    let main = content.split_top(content.h() - foot).0;
    let (table_r, rest) = main.split_left(main.w() * if phone { 0.6 } else { 0.685 } - 5.0);
    let card_r = rest.split_left(if phone { 8.0 } else { 12.0 }).1;
    cx.panel(table_r);
    let inner = table_r.inset(6.0);
    let top = header(cx, inner, phone);
    if phone && inner.h() < 420.0 {
        seats_in_rows(cx, inner.split_top(top - inner.min.y).1);
    } else {
        for (corner, dir) in [
            (inner.min, Vec2::new(1.0, 1.0)),
            (Vec2::new(inner.max.x, inner.min.y), Vec2::new(-1.0, 1.0)),
            (inner.max, Vec2::new(-1.0, -1.0)),
            (Vec2::new(inner.min.x, inner.max.y), Vec2::new(1.0, -1.0)),
        ] {
            ornament::corner_foliage(cx.list, corner + dir * 3.0, dir, inner.h() * 0.2);
        }
        seats_round_table(cx, inner.split_top(top - inner.min.y).1);
        if !phone && !past(cx) {
            footer(
                cx,
                Rect::new(table_r.min.x, main.max.y + 4.0, table_r.w(), foot - 4.0),
            );
        }
    }
    cx.panel(card_r);
    if past(cx) {
        record_card(cx, card_r.inset(9.0), phone && card_r.h() < 420.0);
        return;
    }
    card(
        cx,
        card_r.inset(if phone { 9.0 } else { 6.0 }),
        phone && card_r.h() < 420.0,
    );
}

/// The title, the count and the date of the vote. Returns where the seats may start.
fn header(cx: &mut Cx<'_>, r: Rect, phone: bool) -> f32 {
    let title = TextStyle::new(cx.t(if phone { 19.0 } else { 32.0 }), Face::Medium, theme::IVORY)
        .align(Align::Center);
    let sub = TextStyle::new(cx.t(if phone { 16.0 } else { 17.0 }), Face::Italic, theme::IVORY)
        .align(Align::Center);
    let mut y = r.min.y + 2.0;
    let th = title.size * 1.25;
    let name = if past(cx) {
        "The Council of 1462"
    } else {
        "The Succession Vote"
    };
    cx.label(Rect::new(r.min.x, y, r.w(), th), name, title);
    y += th;
    let [s, u, o, unknown] = tally(cx);
    let loose = electors::loose(cx.world);
    let secured = match cx.world.warden {
        Some(w) => format!("{} is Warden", common::short_name(cx, w)),
        None if loose > 0 => format!("{s} for Edric ({loose} can be bought), {VOTES_NEEDED} needed"),
        None => format!("{s} for Edric, {VOTES_NEEDED} needed"),
    };
    let sh = sub.size * 1.3;
    let line = if past(cx) {
        // The office lapses at a death: what the council did is read from its history.
        match named(cx.world) {
            Some(who) => format!("{} was named Warden", common::short_name(cx, who)),
            None => "No Warden was named".to_string(),
        }
    } else if phone {
        let mut l = format!("{secured}  \u{2022}  {u} undecided, {o} against");
        if unknown > 0 {
            l.push_str(&format!(", {unknown} unknown"));
        }
        l
    } else {
        let mid = r.center().x;
        ornament::divider(cx.list, mid - 190.0, mid + 190.0, y + 1.0, theme::GOLD);
        y += 4.0;
        secured
    };
    cx.label(Rect::new(r.min.x, y, r.w(), sh), &line, sub);
    y += sh;
    if !phone && cx.world.warden.is_none() && !past(cx) {
        let d = cx.world.vote_at.date();
        let when = format!(
            "The Warden's office is the council's to give, not blood's: four of seven, at noon on {} {}.",
            d.day,
            bb_sim::calendar::MONTHS[(d.month - 1) as usize]
        );
        let st = TextStyle::new(cx.t(16.0), Face::Italic, theme::IVORY).align(Align::Center);
        let h = st.size * 1.3;
        cx.label(Rect::new(r.min.x + 40.0, y, r.w() - 80.0, h), &when, st);
        y += h;
    }
    y
}

/// Whom the council of 1462 gave the wardenship, if it gave it at all.
pub fn named(w: &bb_sim::World) -> Option<PersonId> {
    let given = w.history.iter().rev().find_map(|e| match e.kind {
        EventKind::CouncilResult { elected, .. } => Some(elected),
        _ => None,
    });
    match given.flatten() {
        Some(Candidate::Edric) => Some(bb_sim::ids::person::EDRIC),
        Some(Candidate::Rolf) => Some(bb_sim::ids::person::ROLF),
        None => w.warden,
    }
}

fn seats_round_table(cx: &mut Cx<'_>, r: Rect) {
    let people = electors(cx);
    let n = people.len().max(1);
    let name_h = cx.t(22.0);
    let pr = (r.h() * 0.092).clamp(26.0, 56.0);
    let top = r.min.y + pr + 6.0;
    let bottom = r.max.y - pr - name_h - 6.0;
    // Seven seats reach from the top of the circle down to sin(64 deg) below its centre.
    let ry = (bottom - top) / (1.0 + (std::f32::consts::TAU / 14.0).cos());
    let c = Vec2::new(r.center().x, top + ry);
    let rx = (ry * 1.35).min(r.w() * 0.5 - pr - 60.0);
    let tr = (ry - pr - name_h - 4.0).min(rx - pr - 26.0).max(30.0);
    ornament::council_table(cx.list, c + Vec2::new(0.0, name_h * 0.4), tr);
    let at: Vec<Vec2> = (0..n)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / n as f32;
            c + Vec2::new(a.cos() * rx, a.sin() * ry)
        })
        .collect();
    // No seat is so wide that it takes a neighbour's taps.
    let tall = pr * 2.0 + name_h + 6.0;
    let mut wide: f32 = 180.0;
    for (i, a) in at.iter().enumerate() {
        for b in &at[i + 1..] {
            if (a.y - b.y).abs() < tall {
                wide = wide.min((a.x - b.x).abs() - 2.0);
            }
        }
    }
    for (who, p) in people.iter().zip(at) {
        seat(cx, *who, p, pr, wide, false);
    }
}

fn seats_in_rows(cx: &mut Cx<'_>, r: Rect) {
    let people = electors(cx);
    let name_h = cx.t(18.0);
    let row_h = r.h() * 0.5;
    let pr = ((row_h - name_h - 8.0) * 0.5).clamp(18.0, 34.0);
    let cw = r.w() / 4.0;
    for (i, who) in people.iter().enumerate() {
        let row = i / 4;
        let in_row = if row == 0 {
            people.len().min(4)
        } else {
            people.len() - 4
        };
        let col = (i % 4) as f32 - (in_row as f32 - 1.0) * 0.5;
        let p = Vec2::new(r.center().x + col * cw, r.min.y + row as f32 * row_h + pr + 2.0);
        seat(cx, *who, p, pr, cw - 4.0, true);
    }
}

/// Whether the house has passed to the next generation: the council of 1462 is then a record.
fn past(cx: &Cx<'_>) -> bool {
    cx.world.council_done
}

fn selected(cx: &Cx<'_>) -> PersonId {
    cx.sel
        .person
        .filter(|p| cx.world.council.contains_key(p))
        // The one whose price is on the table, when nobody has been chosen.
        .unwrap_or(BERAN)
}

fn seat(cx: &mut Cx<'_>, who: PersonId, p: Vec2, pr: f32, lw: f32, phone: bool) {
    let key = format!("seat-{}", who.0);
    let name = common::short_name(cx, who);
    let name_h = cx.t(if phone { 18.0 } else { 22.0 });
    let hit = Rect::new(p.x - lw * 0.5, p.y - pr - 2.0, lw, pr * 2.0 + name_h + 6.0);
    cx.hot(
        &key,
        Rect::new(p.x - pr - 6.0, p.y - pr - 6.0, pr * 2.0 + 12.0, pr * 2.0 + 12.0),
    );
    if selected(cx) == who {
        cx.list.ring(p, pr + 10.0, 5.0, theme::FOCUS.alpha(0.3));
        cx.list.ring(p, pr + 6.0, 2.0, theme::FOCUS);
    }
    cx.portrait(who, p, pr);
    let (face, sym, _) = if past(cx) {
        recorded(cx, who)
    } else {
        seal(common::known(cx, who))
    };
    ornament::wax_seal(cx.list, p + Vec2::new(pr * 0.82, pr * 0.7), pr * 0.36, face, sym);
    if matches!(electors::firmness(cx.world, who), Some(Firmness::Loose { .. })) {
        coin(cx.list, p + Vec2::new(-pr * 0.82, pr * 0.7), pr * 0.3);
    }
    let st = TextStyle::new(cx.t(if phone { 16.0 } else { 17.0 }), Face::Medium, theme::IVORY)
        .align(Align::Center);
    cx.label(Rect::new(p.x - lw * 0.5, p.y + pr + 2.0, lw, name_h), &name, st);
    cx.hit(&key, hit, Tap::Person(who), true);
}

/// The seven seats, each under one seal; the coin marks the ones Rolf can still buy, whatever they say.
fn footer(cx: &mut Cx<'_>, r: Rect) {
    let [s, u, o, unknown] = tally(cx);
    let mut items = vec![
        (Some(Stance::Supports), format!("{s} Support")),
        (Some(Stance::Undecided), format!("{u} Undecided")),
        (Some(Stance::Opposes), format!("{o} Oppose")),
    ];
    if unknown > 0 {
        items.push((None, format!("{unknown} Not known")));
    }
    let loose = electors::loose(cx.world);
    let coin_text = (loose > 0).then(|| format!("{loose} can be bought"));
    let slots = items.len() + usize::from(coin_text.is_some());
    let w = (r.w() / slots as f32).min(200.0);
    let x0 = r.center().x - w * slots as f32 * 0.5;
    ornament::divider(cx.list, r.min.x + 4.0, x0 - 8.0, r.center().y, theme::GOLD);
    ornament::divider(
        cx.list,
        x0 + w * slots as f32 + 8.0,
        r.max.x - 4.0,
        r.center().y,
        theme::GOLD,
    );
    let st = TextStyle::new(cx.t(17.0), Face::Regular, theme::IVORY);
    for (i, (stance, text)) in items.into_iter().enumerate() {
        let x = x0 + w * i as f32;
        let (face, sym, _) = seal(stance);
        ornament::wax_seal(cx.list, Vec2::new(x + 28.0, r.center().y), 13.0, face, sym);
        cx.label(Rect::new(x + 48.0, r.min.y, w - 50.0, r.h()), &text, st);
    }
    if let Some(text) = coin_text {
        let x = x0 + w * (slots - 1) as f32;
        coin(cx.list, Vec2::new(x + 28.0, r.center().y), 11.0);
        cx.label(Rect::new(x + 48.0, r.min.y, w - 50.0, r.h()), &text, st);
    }
}

/// What the player has heard about why this elector stands where they do, and what has been promised.
fn notes(cx: &Cx<'_>, who: PersonId) -> Vec<String> {
    let me = cx.world.player;
    let mut out: Vec<String> = hold_line(cx, who).into_iter().collect();
    let reason = cx
        .world
        .known_to(me)
        .filter_map(|e| match &e.kind {
            EventKind::MindChanged { who: w, because, .. } if *w == who => Some(because.clone()),
            _ => None,
        })
        .last();
    if let Some(r) = reason.filter(|r| !r.is_empty()) {
        out.push(r);
    }
    if cx
        .world
        .knows(me, |k| matches!(k, EventKind::DemandMade { by } if *by == who))
    {
        out.push(format!(
            "Named a price: the river tolls restored, by {}.",
            Term::RestoreTolls.due().date()
        ));
    }
    for p in cx
        .world
        .promises
        .values()
        .filter(|p| p.maker == me && p.to == who)
    {
        out.push(match p.term {
            Term::RestoreTolls => "You have promised the river tolls.".to_string(),
            _ => "You have given a promise.".to_string(),
        });
    }
    out
}

fn card(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let p = selected(cx);
    let stance = common::known(cx, p);
    let bh = if phone { 48.0 } else { 54.0 };
    let gap = if phone { 4.0 } else { 8.0 };
    let x = r.min.x + if phone { 0.0 } else { 8.0 };
    let w = r.w() - if phone { 0.0 } else { 16.0 };
    // The two buttons are made before what stands over them: one that is greyed grows to say why.
    let [first, second] = card_buttons(cx, p);
    let h1 = cx.greyed_height(first.why.as_deref(), w, bh);
    let h2 = cx.greyed_height(second.why.as_deref(), w, bh);
    let by = r.max.y - h1 - h2 - gap * 2.0;
    let name = cx.world.people[&p].name.clone();
    let them = &cx.world.people[&p];
    let age = if them.alive {
        format!("Age {}", cx.world.now.date().year - them.born)
    } else {
        "Dead".to_string()
    };
    let role = format!("{}  \u{2022}  {age}", kit::role(cx.world, p));
    let opinion = format!("Opinion {:+}", cx.world.people[&p].opinion);
    let small = cx.t(if phone { 14.0 } else { 17.0 });
    let lh = small * 1.3;
    let mut y;
    if phone {
        let pr = 22.0;
        cx.portrait(p, Vec2::new(r.min.x + pr, r.min.y + pr), pr);
        let tx = r.min.x + pr * 2.0 + 8.0;
        let tw = r.max.x - tx;
        let ns = TextStyle::new(cx.t(16.0), Face::Medium, theme::IVORY);
        cx.label(Rect::new(tx, r.min.y, tw, lh), &name, ns);
        let rs = TextStyle::new(small, Face::Italic, theme::INK_MUTED);
        cx.label(Rect::new(tx, r.min.y + lh, tw, lh), &role, rs);
        ornament::heart(
            cx.list,
            Vec2::new(tx + 7.0, r.min.y + lh * 2.5),
            12.0,
            theme::GOLD_LIGHT,
        );
        cx.label(
            Rect::new(tx + 18.0, r.min.y + lh * 2.0, tw - 18.0, lh),
            &opinion,
            TextStyle::new(small, Face::Regular, theme::IVORY),
        );
        y = r.min.y + (lh * 3.0).max(pr * 2.0) + 2.0;
    } else {
        let img = Rect::new(r.min.x, r.min.y, r.w(), r.h() * 0.36);
        cx.list.push_clip(img);
        ornament::town_view(cx.list, img);
        let none = theme::PANEL.alpha(0.0);
        cx.list.rect_gradient(
            Rect::new(img.min.x, img.max.y - 34.0, img.w(), 35.0),
            none,
            none,
            theme::PANEL,
            theme::PANEL,
        );
        cx.list.pop_clip();
        let pr = img.h() * 0.44;
        cx.portrait(p, Vec2::new(img.center().x, img.max.y - pr - 4.0), pr);
        y = img.max.y;
        let ns = TextStyle::new(cx.t(29.0), Face::Medium, theme::IVORY).align(Align::Center);
        cx.label(Rect::new(r.min.x, y, r.w(), ns.size * 1.25), &name, ns);
        y += ns.size * 1.25;
        let rs = TextStyle::new(small, Face::Regular, theme::IVORY).align(Align::Center);
        cx.label(Rect::new(r.min.x, y, r.w(), lh), &role, rs);
        y += lh;
        let ow = cx.text.measure(&opinion, &rs, None).x;
        let x = r.center().x - (ow + 20.0) * 0.5;
        ornament::heart(cx.list, Vec2::new(x + 7.0, y + lh * 0.5), 15.0, theme::GOLD_LIGHT);
        cx.label(
            Rect::new(x + 20.0, y, ow + 4.0, lh),
            &opinion,
            rs.align(Align::Left),
        );
        y += lh + 2.0;
    }
    // The phone's card is short: no rule under the head, or the buttons stand on the stance.
    if !phone {
        ornament::divider(cx.list, r.min.x + 8.0, r.max.x - 8.0, y + 2.0, theme::GOLD);
        y += 7.0;
    }

    let (face, sym, word) = seal(stance);
    let word = match electors::firmness(cx.world, p) {
        Some(Firmness::Loose { .. }) => "Yours, but can be bought",
        Some(Firmness::Bound(_)) => "Yours, and bound",
        None => word,
    };
    let sr = if phone { 11.0 } else { 19.0 };
    let tx = r.min.x + sr * 2.0 + if phone { 8.0 } else { 20.0 };
    ornament::wax_seal(cx.list, Vec2::new(tx - sr - 6.0, y + sr + 2.0), sr, face, sym);
    let colour = stance.map_or(theme::INK_MUTED, |s| stance_colour(s).mix(theme::IVORY, 0.5));
    cx.label(
        Rect::new(tx, y, r.max.x - tx, lh + 2.0),
        word,
        TextStyle::new(small + 1.0, Face::Medium, colour),
    );
    y += lh + 2.0;
    let st = TextStyle::new(small, Face::Italic, theme::IVORY);
    let width = r.max.x - tx - 4.0;
    for note in notes(cx, p) {
        let h = cx.layout(&note, &st, Some(width)).height;
        // A line that would run into the buttons is left out rather than cut in half.
        if y + h > by - 2.0 {
            continue;
        }
        cx.paragraph(Rect::new(tx, y, width, h), &note, st);
        y += h + 2.0;
    }

    for (key, y, h, plate) in [
        ("council-promise", by, h1, first),
        ("council-audience", by + h1 + gap, h2, second),
    ] {
        let mut b = Btn::tap(plate.tap).icon(plate.icon);
        if let Some(why) = &plate.why {
            b = b.disabled(why);
        }
        cx.button(key, Rect::new(x, y, w, h), &plate.label, b);
    }
}

/// One button of an elector's card: what it says, and why not when it is greyed.
struct Plate {
    label: String,
    icon: Icon,
    tap: Tap,
    why: Option<String>,
}

/// The bargain this elector would take, if any, and the way to them.
fn card_buttons(cx: &Cx<'_>, p: PersonId) -> [Plate; 2] {
    let me = cx.world.player;
    let name = &cx.world.people[&p].name;
    let promise = match talk::terms().into_iter().find(|t| t.to_person() == p) {
        Some(term) => {
            let label = promise_words(term);
            let o = kit::act(cx, label, Action::Promise { to: p, term });
            // The card has no room for the price, so it is put before the word is given.
            let tap = if o.enabled {
                asked(promises::price(cx.world, term), o.tap)
            } else {
                o.tap
            };
            Plate {
                label: label.into(),
                icon: Icon::Waves,
                tap,
                why: (!o.enabled).then_some(o.note),
            }
        }
        None => Plate {
            label: "Make a promise".into(),
            icon: Icon::Waves,
            tap: Tap::None,
            why: Some(format!("{name} asks no promise of you.")),
        },
    };
    let (label, tap, why) = if cx.is_here(p) {
        let tap = Tap::Seq(vec![Tap::Home, people::speak(p)]);
        ("Speak with them", tap, None)
    } else {
        let ask = Action::SendMessenger {
            to: p,
            topic: Topic::Audience,
        };
        match cx.world.check(me, &ask) {
            Ok(()) => (
                "Request an audience",
                kit::tap(cx.world, &ask, vec![Tap::Home]),
                None,
            ),
            Err(why) => ("Request an audience", Tap::None, Some(why.to_string())),
        }
    };
    let audience = Plate {
        label: label.into(),
        icon: Icon::Crown,
        tap,
        why,
    };
    [promise, audience]
}

/// The same tap, with the price read out first. A question already asked takes the price into it.
fn asked(price: String, tap: Tap) -> Tap {
    match tap {
        Tap::Ask(mut ask) => {
            ask.lines.insert(0, price);
            Tap::Ask(ask)
        }
        yes => Tap::Ask(Box::new(Ask {
            title: "Give your word?".into(),
            lines: vec![price],
            yes,
        })),
    }
}

fn promise_words(term: Term) -> &'static str {
    match term {
        Term::RestoreTolls => "Promise river tolls",
        Term::OpenAudit => "Promise an audit",
        Term::GrainReserve { .. } => "Promise a reserve",
        Term::ChapelRepair { .. } => "Promise a chapel roof",
        Term::GuildLiberties => "Promise guild rights",
        Term::KeepSilence => "Promise silence",
    }
}

/// How an elector stood in 1462, as far as the head of the house has it on record.
fn recorded(cx: &Cx<'_>, who: PersonId) -> (Color, Sym, &'static str) {
    let voted = cx.world.known_to(cx.world.player).find_map(|e| match &e.kind {
        EventKind::VoteCast {
            by,
            candidate,
            proxy_of,
            ..
        } if proxy_of.unwrap_or(*by) == who => Some(*candidate),
        _ => None,
    });
    match voted {
        Some(Candidate::Edric) if cx.world.player == bb_sim::ids::person::EDRIC => {
            (Color::hex(0x4f7f2c), Sym::Check, "Named you")
        }
        Some(Candidate::Edric) => (Color::hex(0x4f7f2c), Sym::Check, "Named your father"),
        Some(Candidate::Rolf) => (theme::SEAL_RED, Sym::Cross, "Named Rolf"),
        None => (Color::hex(0x5d6068), Sym::Question, "No vote recorded"),
    }
}

/// The second card of an heir: who they were at the vote and what can be done with them now.
fn record_card(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let p = selected(cx);
    let person = &cx.world.people[&p];
    let (name, alive) = (person.name.clone(), person.alive);
    let bh = if phone { 48.0 } else { 54.0 };
    let by = r.max.y - (bh + 6.0) * 2.0;
    let pr = if phone { 22.0 } else { 52.0 };
    let c = Vec2::new(r.center().x, r.min.y + pr + 4.0);
    cx.portrait(p, c, pr);
    let mut y = c.y + pr + 4.0;
    let line = |cx: &mut Cx<'_>, s: &str, size: f32, face: Face, y: &mut f32| {
        let st = TextStyle::new(cx.t(size), face, theme::IVORY).align(Align::Center);
        if *y + st.size * 1.25 <= by {
            cx.label(Rect::new(r.min.x, *y, r.w(), st.size * 1.25), s, st);
            *y += st.size * 1.25;
        }
    };
    line(cx, &name, if phone { 17.0 } else { 27.0 }, Face::Medium, &mut y);
    let role = kit::role(cx.world, p);
    line(cx, &role, 15.0, Face::Italic, &mut y);
    let (_, _, word) = recorded(cx, p);
    line(cx, word, 16.0, Face::Regular, &mut y);
    let state = if alive {
        format!("Opinion of you {:+}", cx.world.people[&p].opinion)
    } else {
        "Since dead".to_string()
    };
    line(cx, &state, 15.0, Face::Regular, &mut y);
    let first = Rect::new(r.min.x, by, r.w(), bh);
    let tap = if cx.is_here(p) {
        people::speak(p)
    } else {
        Tap::Talk(p)
    };
    let speak = Btn::tap(Tap::Seq(vec![Tap::Home, tap])).icon(Icon::Crown);
    let speak = if alive {
        speak
    } else {
        speak.disabled("The dead give no audience.")
    };
    cx.button("council-audience", first, "Seek them out", speak);
    let tap = Tap::Seq(vec![Tap::Push(Screen::Affairs), Tap::Section(affairs::BRIDGE)]);
    let second = Rect::new(r.min.x, by + bh + 6.0, r.w(), bh);
    cx.button(
        "council-bridge",
        second,
        "The bridge claim",
        Btn::tap(tap).icon(Icon::Waves),
    );
}
