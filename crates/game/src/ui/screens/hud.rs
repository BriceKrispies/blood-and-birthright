//! The street: the place name and compass, the date, the minimap, the one interaction card, the election
//! tracker, the shortcuts and the news.
use super::super::cards::{self, Card};
use super::super::data;
use super::super::draw::{Color, Rect};
use super::super::ornament::{self, Mark};
use super::super::plan::Plan;
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Screen, Tap};
use super::common::{self, known};
use super::kit;
use super::{satchel, words};
use bb_sim::world::council::VOTES_NEEDED;
use bb_sim::world::outlook::{Goto, lead};
use bb_sim::{Spot, Stance};
use glam::Vec2;
use std::f32::consts::{PI, TAU};

/// The offer waiting for the player, if any: the item and who holds it out (its holder).
pub fn pending_offer(cx: &Cx<'_>) -> Option<(bb_sim::ItemId, bb_sim::PersonId)> {
    cx.world
        .offers
        .iter()
        .find(|(_, to)| **to == cx.world.player)
        .and_then(|(i, _)| cx.world.holder.get(i).map(|from| (*i, *from)))
}

/// Where the landmarks of the opening set stand, in its metres (x, z). From the set's description.
const LANDMARKS: [(Mark, f32, f32); 4] = [
    (Mark::Cathedral, 32.0, -114.0),
    (Mark::Castle, 4.0, -90.0),
    (Mark::Bridge, 0.0, -47.0),
    (Mark::Market, 5.5, -13.0),
];

/// North lies this far to the right of -Z in the opening set.
const NORTH: f32 = 25.0 * PI / 180.0;

/// East and north components of a step in the set's x and z.
fn east_north(d: Vec2) -> Vec2 {
    let (s, c) = NORTH.sin_cos();
    Vec2::new(d.x * c + d.y * s, d.x * s - d.y * c)
}

/// Everything on the street, drawn under any overlay.
pub fn draw(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let safe = common::safe_rect(cx);

    if let Some(to) = cx.travelling {
        return journey(cx, safe, to);
    }

    // Identity and resources, top left.
    let id_right = common::identity(cx, safe.min + Vec2::new(8.0, 6.0), phone);

    // Menu (on touch and phones) and the date, top right.
    let menu = phone.then(|| Rect::new(safe.max.x - 92.0, safe.min.y + 4.0, 86.0, 48.0));
    // A phone has the date and what is at stake on one slim plate, so that the town stays open under it.
    let date_left = if phone {
        tracker_rect(cx, safe, phone).min.x
    } else {
        let right = safe.max.x - 14.0;
        let left = common::date_plate(cx, right, safe.min.y + 8.0, phone);
        // The calendar opens on the passing of time.
        let tall = theme::MIN_TARGET_DP;
        let card = Rect::new(left, safe.min.y + 2.0, right - left, tall);
        cx.hot("calendar", card);
        let taps = super::after::open(cx, Goto::Time);
        cx.hit("calendar", card, Tap::Seq(taps), true);
        left
    };
    if let Some(r) = menu {
        cx.button("hud-menu", r, "Menu", Btn::tap(Tap::Push(Screen::Pause)));
    }

    compass(cx, safe, id_right, date_left, phone);

    // What is at stake: the vote's seven shields until the council has risen, then the next thing.
    if vote_ahead(cx.world) {
        election_tracker(cx, safe, phone);
    } else {
        aim_tracker(cx, safe, phone);
    }

    // Minimap: upper left beneath the portrait on phones, bottom left on desktop.
    let mm = if phone { 46.0 } else { 86.0 };
    let mc = if phone {
        Vec2::new(safe.min.x + 14.0 + mm, safe.min.y + 68.0 + mm + cx.t(14.0) - 14.0)
    } else {
        Vec2::new(safe.min.x + mm + 18.0, safe.max.y - mm - 18.0)
    };
    minimap(cx, mc, mm);
    let mm_r = Rect::new(
        mc.x - mm - 4.0,
        mc.y - mm - 4.0,
        (mm + 4.0) * 2.0,
        (mm + 4.0) * 2.0,
    );
    cx.hit("minimap", mm_r, Tap::Push(Screen::Estates), true);

    // A screen lying over the street tells the news in its own place.
    let card = cards::card(cx.world, cx.reach, cx.near_prop, cx.sel.letter_later);
    let above = if cx.top() == Screen::Hud {
        let wide = card.as_ref().map(|c| card_width(cx, c));
        signs(cx, safe, phone, wide)
    } else {
        Rect::new(0.0, 0.0, 0.0, 0.0)
    };
    // A narrow panel over the street has the card's place.
    let aside = matches!(
        cx.top(),
        Screen::Errands
            | Screen::Travel
            | Screen::Wait
            | Screen::People
            | Screen::Confirm
            | Screen::News
            | Screen::Heir
            | Screen::Meanwhile
            | Screen::Aftermath
    );
    if let Some(card) = card.filter(|_| !aside) {
        interaction_card(cx, safe, phone, card, above);
    }
    shortcuts(cx, safe, phone);
}

/// Between places: where the player is bound and how long the way is, alone in the middle of the dark.
fn journey(cx: &mut Cx<'_>, safe: Rect, to: Spot) {
    let from = cx.sel.came_from.filter(|from| *from != to);
    let abroad = from.is_none_or(|f| f.place() != to.place());
    let head = if abroad {
        format!("On the road to {}", data::place_name(to.place()))
    } else {
        format!("To {}", to.name())
    };
    let w = safe.w().min(640.0) - 24.0;
    let size = cx.t(30.0);
    let at = Rect::new(
        safe.center().x - w * 0.5,
        safe.center().y - size * 1.4,
        w,
        size * 1.4,
    );
    let st = TextStyle::new(size, Face::Medium, theme::IVORY).align(Align::Center);
    cx.label(at, &head, st);
    ornament::divider(
        cx.list,
        at.min.x + w * 0.25,
        at.max.x - w * 0.25,
        at.max.y + 8.0,
        theme::GOLD,
    );
    let Some(from) = from else { return };
    let minutes = bb_sim::geo::travel_minutes(from, to);
    let how = match minutes {
        60 => "an hour's ride".to_string(),
        m if abroad && m % 60 == 0 => format!("{} hours' ride", m / 60),
        m if abroad => format!("{m} minutes' ride"),
        m => format!("a walk of {}", kit::span(m)),
    };
    let st = TextStyle::new(cx.t(20.0), Face::Italic, theme::GOLD_LIGHT).align(Align::Center);
    cx.label(Rect::new(at.min.x, at.max.y + 18.0, w, size), &how, st);
}

/// A line with the bearings and the landmarks, turning with the player, and the place name beneath.
fn compass(cx: &mut Cx<'_>, safe: Rect, id_right: f32, date_left: f32, phone: bool) {
    let mid = safe.center().x;
    let half_room = (mid - id_right - 10.0).min(date_left - mid - 10.0);
    let half = half_room.min(if phone { 130.0 } else { 225.0 });
    if half < 60.0 {
        return;
    }
    let top = safe.min.y + 6.0;
    let name_size = cx.t(if phone { 16.0 } else { 17.0 });
    let plate = Rect::new(mid - half, top, half * 2.0, 28.0 + name_size * 1.35);
    // A soft shade, not a box: the sky shows through.
    let none = Color::NONE;
    let shade = Color::rgba(5, 10, 18, 190);
    let (l, r) = plate.split_left(half);
    cx.list.rect_gradient(l, none, shade, shade, none);
    cx.list.rect_gradient(r, shade, none, none, shade);
    let y = top + 24.0;
    ornament::divider(cx.list, mid - half, mid + half, y, theme::GOLD);
    // 240 degrees of the horizon are in view.
    let span = 120f32.to_radians();
    let heading = cx.heading;
    let place_x = |bearing: f32| -> Option<f32> {
        let mut d = (bearing - heading).rem_euclid(TAU);
        if d > PI {
            d -= TAU;
        }
        (d.abs() < span).then_some(mid + d / span * (half - 14.0))
    };
    let mut taken: Vec<f32> = Vec::new();
    let st = TextStyle::new(cx.t(16.0).min(20.0), Face::Medium, theme::IVORY).align(Align::Center);
    for (i, letter) in ["N", "E", "S", "W"].iter().enumerate() {
        if let Some(x) = place_x(i as f32 * PI * 0.5) {
            cx.label(Rect::new(x - 12.0, top, 24.0, 20.0), letter, st);
            cx.list.stroke(
                &[Vec2::new(x, y - 3.0), Vec2::new(x, y + 4.0)],
                1.2,
                theme::GOLD_LIGHT,
                false,
            );
            taken.push(x);
        }
    }
    let me = cx.position.unwrap_or(Vec2::ZERO);
    // Nearest first, so the far ones give way when two would overlap.
    let mut marks: Vec<(Mark, f32, f32)> = LANDMARKS
        .iter()
        .map(|&(m, x, z)| {
            let d = east_north(Vec2::new(x, z) - me);
            (m, d.x.atan2(d.y), d.length())
        })
        .collect();
    marks.sort_by(|a, b| a.2.total_cmp(&b.2));
    for (mark, bearing, _) in marks {
        if let Some(x) = place_x(bearing) {
            // Places that stand close together step aside a little, keeping their order by nearness.
            let free = [0.0, -18.0, 18.0, -36.0, 36.0]
                .into_iter()
                .map(|dx| x + dx)
                .find(|x| (x - mid).abs() < half - 8.0 && taken.iter().all(|t| (t - x).abs() > 16.0));
            if let Some(x) = free {
                ornament::tower_mark(cx.list, Vec2::new(x, top + 12.0), 7.5, mark, theme::IVORY);
                taken.push(x);
            }
        }
    }
    let here = cx.world.locate(cx.world.player).place();
    let ns = TextStyle::new(name_size, Face::Medium, theme::IVORY).align(Align::Center);
    cx.label(
        Rect::new(mid - half, y + 4.0, half * 2.0, name_size * 1.35),
        data::place_name(here),
        ns,
    );
}

/// Where the card begins to the right of a person, judging the width of their shoulders from how far the
/// chest is below the face.
fn card_left(head: Vec2, chest: Vec2) -> f32 {
    chest.x + (chest.y - head.y).abs().max(24.0) + 26.0
}

fn card_width(cx: &mut Cx<'_>, card: &Card) -> f32 {
    let phone = cx.layout == Layout::Phone;
    let name = TextStyle::new(cx.t(if phone { 17.0 } else { 19.0 }), Face::Medium, theme::IVORY);
    let sub = TextStyle::new(cx.t(16.0), Face::Regular, theme::IVORY);
    let nw = cx.text.measure(&card.title, &name, None).x;
    let sw = cx.text.measure(&card.sub, &sub, None).x + if card.opinion { 70.0 } else { 0.0 };
    (nw.max(sw) + 80.0).max(cx.t(if phone { 196.0 } else { 250.0 }))
}

fn interaction_card(cx: &mut Cx<'_>, safe: Rect, phone: bool, card: Card, above: Rect) {
    let big = cx.t(if phone { 17.0 } else { 19.0 });
    let name_st = TextStyle::new(big, Face::Medium, theme::IVORY);
    let sub = TextStyle::new(cx.t(16.0), Face::Regular, theme::IVORY);
    let w = card_width(cx, &card);
    let row1 = big * 1.35 + cx.t(16.0) * 1.35 + 14.0;
    let act_h = theme::MIN_TARGET_DP.max(cx.t(if phone { 36.0 } else { 44.0 }));
    let h = row1 + (act_h + 4.0) * card.acts.len() as f32 + 8.0;
    // To the right of them at chest height, so that neither their face nor the player's own body is covered;
    // at the right-hand side when they are not in the picture.
    let (shortcuts_left, shortcuts_top) = shortcuts_room(cx, safe, phone);
    let (x, y, pointer) = match cx.person_at {
        Some([head, chest]) => {
            // Half the width of their shoulders, judged from how far the chest is below the face.
            let x = card_left(head, chest).min(safe.max.x - w - 8.0);
            // Lifted only where the shortcuts lie under it. A phone has it low, under the town.
            let y = if phone {
                (shortcuts_top - h - 6.0).max(chest.y - row1 * 0.5)
            } else {
                chest.y - row1 * 0.5
            };
            let y = if x + w > shortcuts_left {
                y.min(shortcuts_top - h - 4.0)
            } else {
                y
            };
            (x, y, Some(chest))
        }
        None => (safe.max.x - w - 12.0, safe.min.y + safe.h() * 0.4, None),
    };
    // Below the vote tracker where it lies over the card.
    let tracker = tracker_rect(cx, safe, phone);
    let y = if x + w > tracker.min.x {
        y.max(tracker.max.y + 4.0)
    } else {
        y
    };
    // And below the signs under the compass.
    let y = if x < above.max.x && x + w > above.min.x {
        y.max(above.max.y + 4.0)
    } else {
        y
    };
    let y = y.max(safe.min.y + 8.0).min(safe.max.y - h - 8.0);
    // Never on the shortcuts, whatever else it has had to make room for.
    let y = if x + w > shortcuts_left {
        y.min(shortcuts_top - h - 4.0)
    } else {
        y
    };
    let r = Rect::new(x, y, w, h);
    // The thin gold pointer to them.
    if let Some(chest) = pointer.filter(|c| c.x < x - 12.0) {
        let from = Vec2::new(x, y + row1 * 0.5);
        // It stops at their side, short of anything they hold before them.
        let to = Vec2::new((chest.x + (from.x - chest.x) * 0.45).min(from.x - 14.0), chest.y);
        let knee = Vec2::new(from.x - 12.0, from.y);
        cx.list.stroke(&[from, knee, to], 1.2, theme::GOLD_LIGHT, false);
        ornament::diamond(cx.list, to, 3.0, theme::GOLD_LIGHT);
    }
    cx.plate(r);
    let me = cx.world.player;
    let family = card
        .who
        .is_none_or(|p| cx.world.people[&p].house == cx.world.people[&me].house);
    let at = Vec2::new(x + 30.0, y + row1 * 0.5);
    let arms = Rect::new(x + 14.0, y + 11.0, 36.0, row1 - 20.0);
    match card.who {
        // Anyone painted is shown; the house's own wear its arms on the rim.
        Some(p) if cx.has_likeness(p, 20.0) => {
            cx.portrait(p, at, 20.0);
            if family {
                let small = Rect::new(at.x + 6.0, at.y + 5.0, 18.0, 21.0);
                ornament::heron_shield(cx.list, small);
            }
        }
        Some(p) if !family => cx.portrait(p, at, 20.0),
        _ => ornament::heron_shield(cx.list, arms),
    }
    let tx = x + 62.0;
    cx.text(Vec2::new(tx, y + 7.0), &card.title, name_st);
    let y2 = y + 7.0 + big * 1.35;
    let rw = cx.text(Vec2::new(tx, y2), &card.sub, sub).x;
    if let Some(p) = card.who.filter(|_| card.opinion) {
        let mid = y2 + cx.t(16.0) * 0.68;
        ornament::diamond(cx.list, Vec2::new(tx + rw + 11.0, mid), 2.4, theme::GOLD);
        ornament::heart(cx.list, Vec2::new(tx + rw + 30.0, mid), cx.t(16.0), theme::GOLD);
        let op = format!("{:+}", cx.world.people[&p].opinion);
        cx.text(Vec2::new(tx + rw + 42.0, y2), &op, sub);
    }
    ornament::divider(cx.list, x + 12.0, r.max.x - 12.0, y + row1, theme::GOLD);
    let mut ay = y + row1 + 5.0;
    for (i, a) in card.acts.into_iter().enumerate() {
        let at = Rect::new(x + 6.0, ay, w - 12.0, act_h);
        ay += act_h + 4.0;
        if cx.keys() {
            // The words and the key are the prompt.
            cx.hot(a.key, at);
            let cap = ["E", "F"][i.min(1)];
            // Every choice reads the same; only the key's mark tells the first from the second.
            let mark = if i == 0 { theme::GOLD_LIGHT } else { theme::GOLD };
            let ink = theme::IVORY;
            cx.prompt(at, a.icon, Some(cap), a.label, Face::Medium, ink, mark);
            cx.hit(a.key, at, a.tap, true);
        } else {
            let b = Btn::tap(a.tap).primary_if(i == 0);
            let b = match a.icon {
                Some(icon) => b.icon(icon),
                None => b,
            };
            cx.button(a.key, at, a.label, b);
        }
    }
}

/// What has just changed, under the compass: over the sky, never over the people.
/// What is said or shown under the compass, one below another: the herald's cry, the news, a way out being
/// come up to and the name of a spot just entered. Returns the room they took.
fn signs(cx: &mut Cx<'_>, safe: Rect, phone: bool, card: Option<f32>) -> Rect {
    // Narrow enough on a phone to stay clear of the vote tracker and of the player's head.
    let w = if phone { 340.0 } else { 520.0 };
    let top = safe.min.y
        + if phone {
            cx.t(14.0) * 1.35 + 40.0
        } else {
            cx.t(17.0) * 1.35 + 44.0
        };
    // Left of where the card will stand beside the person, so that neither lies on the other, and clear of
    // the minimap on a phone.
    // Only where the card rises as high as the signs do.
    let beside = cx
        .person_at
        .zip(card)
        // A phone is so short that the card always does.
        .filter(|([_, chest], _)| phone || chest.y - 40.0 < top + 140.0)
        .map(|([head, chest], wide)| card_left(head, chest).min(safe.max.x - wide - 8.0));
    let least = safe.min.x + if phone { 116.0 } else { 8.0 };
    let x = safe.center().x - w * 0.5;
    let x = beside.map_or(x, |b| x.min(b - 8.0 - w).max(least));
    let w = beside.map_or(w, |b| w.min((b - 8.0 - x).max(260.0)));
    // Nothing told lies over the tracker.
    let tracker = tracker_rect(cx, safe, phone);
    let right = tracker.min.x - 8.0;
    let (x, w) = if top < tracker.max.y && x + w > right {
        let w = w.min(right - least);
        (x.min(right - w), w)
    } else {
        (x, w)
    };
    let mid = x + w * 0.5;
    let mut y = top;
    // What the player has just done takes the herald's room; he cries on behind it.
    let news = !cx.sel.news.is_empty() && cx.sel.news_alpha > 0.0;
    let cue = cx.sel.herald.and_then(words::herald_cue);
    if let Some(line) = cue.filter(|_| cx.settings.captions && !news) {
        y += caption(cx, Rect::new(x, y, w, 0.0), "The herald", line) + 4.0;
    }
    if news {
        let least = if phone { 48.0 } else { cx.t(54.0) };
        let h = kit::news_height(cx, w, least);
        kit::news(cx, Rect::new(x, y, w, h));
        y += h + 4.0;
    }
    let at = cx.position.unwrap_or(Vec2::ZERO);
    if let Some(to) = cx.plan.way_out(at) {
        let minutes = bb_sim::geo::travel_minutes(cx.world.player_spot, to);
        let line = format!("To {} \u{b7} {}", to.name(), kit::span(minutes));
        // The sign is the way there: pressing it travels, as the Travel screen does.
        let go = kit::act_then(cx, line.clone(), bb_sim::Action::Travel { to }, vec![Tap::Home]);
        y += sign(cx, Vec2::new(mid, y), &line, Some(go)) + 4.0;
    }
    if cx.sel.spot_age.is_some() {
        let mut name = cx.world.player_spot.name().to_string();
        name[..1].make_ascii_uppercase();
        y += sign(cx, Vec2::new(mid, y), &name, None) + 4.0;
    }
    if y > top {
        Rect::new(x, top, w, y - top - 4.0)
    } else {
        Rect::new(0.0, 0.0, 0.0, 0.0)
    }
}

/// A short caption with the speaker's name. It takes no input. Returns its height.
fn caption(cx: &mut Cx<'_>, r: Rect, speaker: &str, line: &str) -> f32 {
    let name = TextStyle::new(cx.t(16.0), Face::Bold, theme::GOLD_LIGHT).align(Align::Center);
    let st = TextStyle::new(cx.t(16.0), Face::Regular, theme::IVORY).align(Align::Center);
    let name_h = cx.t(16.0) * 1.3;
    let line_h = cx.layout(line, &st, Some(r.w() - 20.0)).height;
    let h = name_h + line_h + 8.0;
    cx.list
        .rect(Rect::new(r.min.x, r.min.y, r.w(), h), theme::PANEL_LO);
    cx.label(Rect::new(r.min.x, r.min.y + 3.0, r.w(), name_h), speaker, name);
    cx.paragraph(
        Rect::new(r.min.x + 10.0, r.min.y + 3.0 + name_h, r.w() - 20.0, line_h),
        line,
        st,
    );
    h
}

/// A small plate centred under `top`. A way out carries its pin and what pressing it does. Returns its height.
fn sign(cx: &mut Cx<'_>, top: Vec2, line: &str, way: Option<kit::Opt>) -> f32 {
    let st = TextStyle::new(cx.t(16.0), Face::Medium, theme::IVORY).align(Align::Center);
    let icon = if way.is_some() { 22.0 } else { 0.0 };
    let w = cx.text.measure(line, &st, None).x + 40.0 + icon;
    let h = cx.t(16.0) * 1.35 + 10.0;
    let r = Rect::new(top.x - w * 0.5, top.y, w, h);
    cx.list.rect(r, theme::PANEL_LO.alpha(0.9));
    ornament::gold_frame(cx.list, r, 6.0, theme::GOLD);
    if let Some(go) = way {
        cx.hot(&go.key, r);
        cx.hit(&go.key, r, go.tap, go.enabled);
        super::super::widgets::draw_icon(
            cx.list,
            Icon::Pin,
            Vec2::new(r.min.x + 18.0, r.center().y),
            7.0,
            theme::GOLD_LIGHT,
        );
    }
    cx.label(
        Rect::new(r.min.x + 16.0 + icon, r.min.y + 5.0, w - 32.0 - icon, h - 10.0),
        line,
        st,
    );
    h
}

/// Where the shortcuts begin, from the left and from the top.
fn shortcuts_room(cx: &mut Cx<'_>, safe: Rect, phone: bool) -> (f32, f32) {
    let row = shortcut_row(cx, phone);
    if phone {
        let wide: f32 = row.iter().map(|b| b.width + 8.0).sum();
        (safe.max.x - wide - 6.0, safe.max.y - 62.0)
    } else {
        let wide = row.iter().map(|b| b.width).fold(0.0, f32::max);
        let tall = 4.0 * (cx.t(44.0).max(48.0) + 5.0) + 12.0;
        (safe.max.x - wide - 14.0, safe.max.y - tall - 4.0)
    }
}

struct Shortcut {
    key: &'static str,
    label: String,
    cap: &'static str,
    icon: Icon,
    screen: Screen,
    width: f32,
}

/// The shortcuts, each wide enough for its word to stand whole beside its key.
fn shortcut_row(cx: &mut Cx<'_>, phone: bool) -> Vec<Shortcut> {
    let waiting = cx.world.decisions.values().filter(|d| d.answer.is_none()).count();
    let errands = if waiting > 0 {
        format!("Errands ({waiting})")
    } else {
        "Errands".to_string()
    };
    let mut rows = vec![
        ("hud-errands", errands, "Q", Icon::Pin, Screen::Errands),
        (
            "hud-dynasty",
            "Dynasty".into(),
            "Tab",
            Icon::Crown,
            Screen::Dynasty,
        ),
        (
            "hud-journal",
            "Journal".into(),
            "J",
            Icon::Journal,
            Screen::Journal,
        ),
    ];
    if !phone {
        rows.push(("hud-menu", "Menu".into(), "Esc", Icon::Heron, Screen::Pause));
    }
    let least = cx.t(if phone { 118.0 } else { 178.0 }).min(178.0);
    let st = TextStyle::new(cx.t(18.0), Face::Medium, theme::IVORY);
    rows.into_iter()
        .map(|(key, label, cap, icon, screen)| {
            let width = if cx.keys() {
                let word = cx.text.measure(&label, &st, None).x;
                (word_left(cx, cap) + word + 10.0).max(least)
            } else {
                least
            };
            Shortcut {
                key,
                label,
                cap,
                icon,
                screen,
                width,
            }
        })
        .collect()
}

/// Where the word begins on a shortcut with its key shown.
fn word_left(cx: &mut Cx<'_>, cap: &str) -> f32 {
    62.0 + (cx.key_width(cap) * 0.5).max(14.0) + 8.0
}

fn shortcuts(cx: &mut Cx<'_>, safe: Rect, phone: bool) {
    let row = shortcut_row(cx, phone);
    // On a phone they lie in one row along the foot, so that the card has the room beside the person.
    let h = if phone { 52.0 } else { cx.t(44.0).max(48.0) };
    let gap = if phone { 8.0 } else { 5.0 };
    let n = row.len() as f32;
    let wide = row.iter().map(|b| b.width).fold(0.0, f32::max);
    let mut left = safe.max.x - row.iter().map(|b| b.width).sum::<f32>() - (n - 1.0) * gap - 10.0;
    for (i, b) in row.into_iter().enumerate() {
        let r = if phone {
            let x = left;
            left += b.width + gap;
            Rect::new(x, safe.max.y - h - 10.0, b.width, h)
        } else {
            let y = safe.max.y - (n - i as f32) * (h + gap) - 12.0;
            Rect::new(safe.max.x - wide - 10.0, y, wide, h)
        };
        let (x, y) = (r.min.x, r.min.y);
        let (key, label, icon) = (b.key, b.label.as_str(), b.icon);
        // A letter still sealed waits in the Journal.
        let sealed = b.screen == Screen::Journal && satchel::unread(cx.world);
        let tap = Tap::Push(b.screen);
        if cx.keys() {
            cx.plate(r);
            cx.hot(key, r);
            let st = TextStyle::new(cx.t(18.0), Face::Medium, theme::IVORY);
            let ic = Vec2::new(x + 22.0, r.center().y);
            if icon != Icon::Heron {
                super::super::widgets::draw_icon(cx.list, icon, ic, 11.0, theme::GOLD_LIGHT);
            }
            cx.key_cap(Vec2::new(x + 62.0, r.center().y), b.cap);
            let from = word_left(cx, b.cap);
            let at = Rect::new(x + from, y, r.w() - from - 4.0, h);
            let st = cx.fit(label, st, at.w());
            cx.label(at, label, st);
            cx.hit(key, r, tap, true);
        } else {
            let btn = Btn::tap(tap);
            let btn = if icon == Icon::Heron { btn } else { btn.icon(icon) };
            cx.button(key, r, label, btn);
        }
        if sealed {
            // Inside the shortcut's own corner, so that it is not cut by the edge of the screen.
            let at = Vec2::new(r.max.x - 14.0, r.min.y + 13.0);
            ornament::wax_seal(cx.list, at, 9.0, theme::SEAL_RED, ornament::Sym::Heron);
        }
    }
}

fn vote_ahead(w: &bb_sim::World) -> bool {
    !w.council_done && w.player == bb_sim::ids::person::EDRIC
}

/// The most pressing thing, as the tracker words it: title, line and date.
/// The aim that only waits on the years.
const YEARS: &str = "The years go on";

fn aim_words(cx: &Cx<'_>) -> Option<(bb_sim::world::outlook::Aim, [(String, TextStyle); 3])> {
    let aim = bb_sim::world::outlook::aims(cx.world).into_iter().next()?;
    // The day of a death is nobody's appointment.
    let date = aim
        .date
        .filter(|_| aim.title != YEARS)
        .map_or(String::new(), |t| {
            let d = t.date();
            let month = bb_sim::calendar::MONTHS[(d.month - 1) as usize];
            format!("{} {month} {}", d.day, d.year)
        });
    let size = cx.t(16.0);
    let words = [
        (
            aim.title.clone(),
            TextStyle::new(cx.t(17.0), Face::Medium, theme::GOLD_LIGHT),
        ),
        (
            aim.line.clone(),
            TextStyle::new(size, Face::Regular, theme::IVORY),
        ),
        (date, TextStyle::new(size, Face::Italic, theme::IVORY)),
    ];
    Some((aim, words))
}

/// Where the tracker stands.
pub(super) fn tracker_rect(cx: &mut Cx<'_>, safe: Rect, phone: bool) -> Rect {
    if phone {
        // Beside the menu, in the one row along the top.
        let lines = slim_lines(cx);
        let mut wide: f32 = 0.0;
        for (s, st) in &lines {
            wide = wide.max(cx.text.measure(s, st, None).x);
        }
        // A dp to spare, so the line that was measured does not wrap by a rounding.
        let w = (wide + 21.0).clamp(150.0, cx.t(204.0).min(218.0));
        let mut tall = 0.0;
        for (s, st) in &lines {
            tall += cx.layout(s, st, Some(w - 20.0)).height;
        }
        let shields = if vote_ahead(cx.world) { 20.0 } else { 0.0 };
        let h = (tall + shields + 8.0).max(theme::MIN_TARGET_DP);
        return Rect::new(safe.max.x - 92.0 - 6.0 - w, safe.min.y + 4.0, w, h);
    }
    let (w, h) = if !vote_ahead(cx.world) {
        let w = cx.t(300.0);
        let tall: f32 = aim_words(cx).map_or(0.0, |(_, words)| {
            words
                .iter()
                .filter(|(s, _)| !s.is_empty())
                .map(|(s, st)| cx.layout(s, st, Some(w - 20.0)).height + 2.0)
                .sum()
        });
        (w, (tall + 14.0 + cx.t(WAY_DP)).max(52.0))
    } else {
        let w = cx.t(310.0);
        let more = lead(cx.world).map_or(0.0, |_| LEAD_DP);
        let goal = cx.layout(GOAL, &goal_style(cx), Some(w - BANNER_DP)).height;
        let loose = loose_words(cx.world).map_or(0.0, |_| cx.t(16.0) * 1.35);
        let line = cx.layout(&by_noon(cx), &line_style(cx), Some(w - BANNER_DP - 15.0));
        (w, goal + line.height + 56.0 + more + loose)
    };
    let top = safe.min.y + cx.t(18.0) * 1.32 + 28.0;
    Rect::new(safe.max.x - w - 14.0, top, w, h)
}

/// What the vote is for.
const GOAL: &str = "Four of seven votes\nmake Edric Warden";
/// The width of the desktop's vote plate that its words leave free: the banner and the margins.
const BANNER_DP: f32 = 70.0;

fn goal_style(cx: &Cx<'_>) -> TextStyle {
    TextStyle::new(cx.t(18.0), Face::Medium, theme::IVORY)
}

fn line_style(cx: &Cx<'_>) -> TextStyle {
    TextStyle::new(cx.t(16.0), Face::Regular, theme::IVORY)
}

/// What is had and needed, and the hour it is needed by.
fn by_noon(cx: &Cx<'_>) -> String {
    let d = cx.world.vote_at.date();
    let month = bb_sim::calendar::MONTHS[(d.month - 1) as usize];
    let when = if d == cx.world.now.date() {
        "noon today".to_string()
    } else {
        format!("noon, {} {month}", d.day)
    };
    format!("{} by {when}", standing_words(cx))
}

/// The height of the plate's foot that says what pressing it does.
const WAY_DP: f32 = 28.0;
/// The height of the vote plate's own button for what the evidence calls for.
const LEAD_DP: f32 = 54.0;

fn lead_style(cx: &Cx<'_>) -> TextStyle {
    TextStyle::new(cx.t(16.0), Face::Medium, theme::GOLD_LIGHT).align(Align::Center)
}

/// Where the vote tracker leads: to the council, or to the letter while it is still sealed.
fn tracker_taps(cx: &Cx<'_>) -> Tap {
    match lead(cx.world) {
        Some(a) if a.goto == Goto::Letter => Tap::Seq(super::after::open(cx, a.goto)),
        _ => Tap::Push(Screen::Council),
    }
}

/// How many of the seven are known to be for the house, and how many there are.
fn pledged(cx: &Cx<'_>) -> (usize, usize) {
    let had = cx
        .world
        .council
        .keys()
        .filter(|p| known(cx, **p) == Some(Stance::Supports))
        .count();
    (had, cx.world.council.len())
}

/// How many of those counted for the house could still be bought.
fn loose_words(w: &bb_sim::World) -> Option<String> {
    match bb_sim::world::electors::loose(w) {
        0 => None,
        1 => Some("Rolf can still buy 1".into()),
        n => Some(format!("Rolf can still buy {n}")),
    }
}

/// What the house has and what it needs.
fn standing_words(cx: &Cx<'_>) -> String {
    format!("{} for Edric, {VOTES_NEEDED} needed", pledged(cx).0)
}

/// The words of the phone's slim plate: what is at stake, and the day.
fn slim_lines(cx: &Cx<'_>) -> Vec<(String, TextStyle)> {
    let short = |t: bb_sim::Time| {
        let d = t.date();
        // The plate is narrow and the town is under it: the month is cut short here.
        format!(
            "{} {}",
            d.day,
            &bb_sim::calendar::MONTHS[(d.month - 1) as usize][..3]
        )
    };
    let now = cx.world.now;
    let small = TextStyle::new(cx.t(14.0), Face::Regular, theme::IVORY).align(Align::Center);
    let title = TextStyle::new(cx.t(14.0), Face::Medium, theme::GOLD_LIGHT).align(Align::Center);
    if vote_ahead(cx.world) {
        let vote = cx.world.vote_at;
        let by = if vote.date() == now.date() {
            "vote at noon".to_string()
        } else {
            format!("{}th at noon", vote.date().day)
        };
        let had = pledged(cx).0;
        let day = format!("{} \u{b7} {had} now, {by}", short(now));
        // Two short lines, so that the plate stands no lower than it did and the town is seen under it.
        let goal = format!("{VOTES_NEEDED} of 7 votes make Edric Warden");
        let mut lines = vec![(goal, small), (day, small)];
        lines.extend(loose_words(cx.world).map(|words| (words, small)));
        if let Some(aim) = lead(cx.world) {
            lines.push((aim.title, title));
        }
        return lines;
    }
    let Some(aim) = bb_sim::world::outlook::aims(cx.world).into_iter().next() else {
        return vec![(common::date_text(cx), small)];
    };
    let day = match aim.date.filter(|_| aim.title != YEARS) {
        Some(due) => format!("{} \u{b7} due {} {}", short(now), short(due), due.date().year),
        None => common::date_text(cx),
    };
    vec![(aim.title, title), (day, small)]
}

/// Draws the phone's plate's words from `y` down.
fn slim_words(cx: &mut Cx<'_>, r: Rect, mut y: f32) {
    for (s, st) in slim_lines(cx) {
        let at = Rect::new(r.min.x + 10.0, y, r.w() - 20.0, r.max.y - y);
        y += cx.paragraph(at, &s, st);
    }
}

/// What the aim plate says it will do when pressed.
fn way_words(cx: &Cx<'_>, goto: Goto) -> String {
    match goto {
        Goto::Person(who) if cx.is_here(who) => "Speak".to_string(),
        Goto::Person(_) => "Where to find them".to_string(),
        Goto::Chamber => "Go to the chamber".to_string(),
        Goto::Waiting(_) => "See the matter".to_string(),
        Goto::Promises => "See the promise".to_string(),
        Goto::Time => "Let time pass".to_string(),
        Goto::Bridge => "Go to the bridge".to_string(),
        Goto::Family => "See the family".to_string(),
        Goto::Things => "Open your things".to_string(),
        Goto::Letter => "Read the letter".to_string(),
    }
}

/// Where pressing toward an aim leads. Travel asks where to, as it does from the errands.
fn toward(cx: &Cx<'_>, goto: Goto) -> Tap {
    let w = cx.world;
    let tollhouse = bb_sim::Spot::Tollhouse;
    if goto == Goto::Bridge && w.player_spot != tollhouse {
        let section = super::wait::section_of(tollhouse.place());
        return Tap::Seq(vec![Tap::Push(Screen::Travel), Tap::Section(section)]);
    }
    Tap::Seq(super::after::open(cx, goto))
}

/// The foot of a pressable plate: what it does, and a chevron.
fn way_line(cx: &mut Cx<'_>, r: Rect, words: &str) {
    let st = TextStyle::new(cx.t(16.0), Face::Bold, theme::GOLD_LIGHT).align(Align::Center);
    ornament::divider(cx.list, r.min.x + 12.0, r.max.x - 12.0, r.min.y, theme::GOLD);
    cx.label(
        Rect::new(r.min.x + 8.0, r.min.y + 2.0, r.w() - 16.0, r.h() - 2.0),
        &format!("{words} \u{203a}"),
        st,
    );
}

fn aim_tracker(cx: &mut Cx<'_>, safe: Rect, phone: bool) {
    let r = tracker_rect(cx, safe, phone);
    let Some((aim, words)) = aim_words(cx) else {
        return;
    };
    // A button, so that it looks and answers like one under finger, mouse and keys.
    let tap = toward(cx, aim.goto);
    cx.button("aim-tracker", r, "", Btn::tap(tap));
    if phone {
        slim_words(cx, r, r.min.y + 4.0);
        let chevron = TextStyle::new(cx.t(22.0), Face::Bold, theme::GOLD_LIGHT).align(Align::Center);
        cx.label(
            Rect::new(r.max.x - 16.0, r.min.y, 14.0, r.h()),
            "\u{203a}",
            chevron,
        );
    } else {
        let mut y = r.min.y + 7.0;
        for (s, st) in &words {
            if !s.is_empty() {
                let at = Rect::new(r.min.x + 10.0, y, r.w() - 20.0, r.max.y - y);
                y += cx.paragraph(at, s, *st) + 2.0;
            }
        }
        let foot = cx.t(WAY_DP);
        way_line(
            cx,
            Rect::new(r.min.x, r.max.y - foot, r.w(), foot - 3.0),
            &way_words(cx, aim.goto),
        );
    }
}

fn election_tracker(cx: &mut Cx<'_>, safe: Rect, phone: bool) {
    let loose = |p| {
        let f = bb_sim::world::electors::firmness(cx.world, p);
        matches!(f, Some(bb_sim::world::electors::Firmness::Loose { .. }))
    };
    let mut people: Vec<(bool, bool)> = cx
        .world
        .council
        .keys()
        .map(|p| (known(cx, *p) == Some(Stance::Supports), loose(*p)))
        .collect();
    people.sort_by_key(|(won, loose)| (!won, *loose));
    let count = people.len().max(1);
    let line = by_noon(cx);
    let line_size = cx.t(16.0);
    let r = tracker_rect(cx, safe, phone);
    cx.plate(r);
    // What the evidence calls for is a button of its own along the foot of the desktop's plate.
    let more = lead(cx.world).filter(|_| !phone);
    let mut h = r.h();
    if let Some(a) = &more {
        let at = Rect::new(r.min.x + 6.0, r.max.y - LEAD_DP + 2.0, r.w() - 12.0, 48.0);
        let tap = toward(cx, a.goto);
        cx.button("aim-lead", at, "", Btn::tap(tap));
        let st = lead_style(cx);
        let words = format!("{} \u{203a}", a.title);
        let tall = cx.layout(&words, &st, Some(at.w() - 16.0)).height.min(at.h());
        let y = at.center().y - tall * 0.5;
        cx.paragraph(Rect::new(at.min.x + 8.0, y, at.w() - 16.0, tall), &words, st);
        h -= LEAD_DP;
    }
    if phone {
        // Seven small shields over what is had and needed.
        let (sw, sh, step) = (13.0, 16.0, 18.0);
        let left = r.center().x - step * count as f32 * 0.5;
        for (i, (won, loose)) in people.into_iter().enumerate() {
            let x = left + step * i as f32 + (step - sw) * 0.5;
            ornament::lion_shield(cx.list, Rect::new(x, r.min.y + 6.0, sw, sh), won);
            if loose {
                let at = Vec2::new(x + sw * 0.5, r.min.y + 6.0 + sh - 1.0);
                super::council::coin(cx.list, at, 4.0);
            }
        }
        slim_words(cx, r, r.min.y + 24.0);
        let tap = tracker_taps(cx);
        cx.hit("vote-tracker", r, tap, true);
        return;
    }
    let shields_x = {
        // The Crown's banner down the left side.
        let banner = Rect::new(r.min.x + 8.0, r.min.y + 8.0, 44.0, h - 16.0);
        cx.list.rect(banner, Color::hex(0x1f3c6b));
        cx.list.stroke(
            &[
                banner.min,
                Vec2::new(banner.max.x, banner.min.y),
                banner.max,
                Vec2::new(banner.min.x, banner.max.y),
            ],
            1.2,
            theme::GOLD,
            true,
        );
        ornament::lion(cx.list, banner.center() + Vec2::new(1.0, 6.0), 40.0, theme::GOLD);
        ornament::crown(
            cx.list,
            Vec2::new(banner.center().x, banner.min.y + 11.0),
            7.0,
            theme::GOLD_LIGHT,
        );
        let x = banner.max.x + 10.0;
        let wide = r.w() - BANNER_DP;
        let tall = cx.layout(GOAL, &goal_style(cx), Some(wide)).height;
        let tr = Rect::new(x, r.min.y + 6.0, wide, tall);
        cx.paragraph(tr, GOAL, goal_style(cx));
        cx.list.stroke(
            &[
                Vec2::new(x, tr.max.y + 1.0),
                Vec2::new(r.max.x - 10.0, tr.max.y + 1.0),
            ],
            0.9,
            theme::GOLD,
            false,
        );
        let ly = tr.max.y + 4.0;
        ornament::diamond(
            cx.list,
            Vec2::new(x + 5.0, ly + line_size * 0.68),
            4.0,
            theme::GOLD,
        );
        let st = line_style(cx);
        let wide = r.w() - BANNER_DP - 15.0;
        let under = cx.layout(&line, &st, Some(wide)).height;
        cx.paragraph(Rect::new(x + 15.0, ly, wide, under), &line, st);
        if let Some(words) = loose_words(cx.world) {
            let at = Rect::new(x + 15.0, ly + under, r.max.x - x - 22.0, line_size * 1.35);
            let st = TextStyle::new(line_size, Face::Italic, theme::IVORY);
            cx.label(at, &words, st);
        }
        x
    };
    let gap = (r.max.x - 8.0 - shields_x) / count as f32;
    let sw = (gap - 4.0).min(24.0);
    let sh = sw * 1.25;
    let y = r.min.y + h - sh - 9.0;
    for (i, (won, loose)) in people.into_iter().enumerate() {
        let c = shields_x + gap * (i as f32 + 0.5);
        ornament::lion_shield(cx.list, Rect::new(c - sw * 0.5, y, sw, sh), won);
        if loose {
            super::council::coin(cx.list, Vec2::new(c, y + sh - 2.0), sw * 0.26);
        }
    }
    // The rest of the plate opens the council.
    let above = Rect::new(r.min.x, r.min.y, r.w(), h);
    cx.hot("vote-tracker", above);
    let tap = tracker_taps(cx);
    cx.hit("vote-tracker", above, tap, true);
}

/// The centre of a scene's ground and the scale that fits all of it into a disc of radius `r`.
fn fit(plan: &Plan, r: f32) -> (Vec2, f32) {
    let points: Vec<Vec2> = plan
        .floors
        .iter()
        .flat_map(|[a, b]| [*a, *b, Vec2::new(a.x, b.y), Vec2::new(b.x, a.y)])
        .chain(plan.spots.iter().map(|s| s.1))
        .chain(plan.exits.iter().map(|e| e.1))
        .collect();
    if points.is_empty() {
        return (Vec2::ZERO, r / 30.0);
    }
    let low = points.iter().fold(Vec2::MAX, |a, b| a.min(*b));
    let high = points.iter().fold(Vec2::MIN, |a, b| a.max(*b));
    let middle = (low + high) * 0.5;
    let far = points.iter().map(|q| q.distance(middle)).fold(6.0, f32::max);
    (middle, (r - 7.0) / far)
}

/// A scene drawn from its own floors and walls: a yard and its ways out of doors, a room plan indoors.
fn ground_plan(cx: &mut Cx<'_>, c: Vec2, r: f32, k: f32, p: &dyn Fn(f32, f32) -> Vec2) {
    let ring = ornament::ring_points(c, r);
    let area = |cx: &mut Cx<'_>, [a, b]: [Vec2; 2], col: Color| {
        let q = vec![p(a.x, a.y), p(b.x, a.y), p(b.x, b.y), p(a.x, b.y)];
        cx.list.fill_poly(&ornament::clip_convex(q, &ring), col);
    };
    let file = crate::scene::file(cx.world.player_spot);
    let indoors = file == crate::scene::file(bb_sim::Spot::CouncilChamber);
    cx.list
        .circle(c, r, Color::hex(if indoors { 0x7d6a4c } else { 0xaab07a }));
    // The river under Heron Bridge, as the set lays it.
    if file == crate::scene::file(bb_sim::Spot::Crossing) {
        let water = [Vec2::new(-170.0, -44.0), Vec2::new(170.0, 0.0)];
        area(cx, water, Color::hex(0x6f9fb5));
    }
    // Floors are drawn twice so that neighbouring pieces join under one outline.
    let edge = Color::hex(0x6e5330);
    for &[a, b] in &cx.plan.floors {
        let out = Vec2::splat(1.4 / k);
        area(cx, [a.min(b) - out, a.max(b) + out], edge);
    }
    for &floor in &cx.plan.floors {
        area(cx, floor, Color::hex(0xead7a6));
    }
    for &wall in &cx.plan.walls {
        area(cx, wall, Color::hex(0x8d6a45));
    }
}

/// The spots where people are to be found, and the ways out.
fn plan_marks(cx: &mut Cx<'_>, c: Vec2, r: f32, p: &dyn Fn(f32, f32) -> Vec2) {
    let within = |q: Vec2, room: f32| c + (q - c).clamp_length_max(r - room);
    for &(spot, at) in &cx.plan.spots {
        let q = p(at.x, at.y);
        if q.distance(c) < r - 4.0 {
            let here = spot == cx.world.player_spot;
            cx.list.circle(q, 3.6, theme::INK_DARK);
            let fill = if here {
                theme::GOLD_LIGHT
            } else {
                Color::hex(0xfffbee)
            };
            cx.list.circle(q, 2.2, fill);
        }
    }
    for &(_, at, _) in &cx.plan.exits {
        let q = within(p(at.x, at.y), 6.0);
        ornament::diamond(cx.list, q, 7.0, theme::INK_DARK);
        ornament::diamond(cx.list, q, 4.6, theme::SEAL_RED);
    }
}

/// The opening set as a map-maker would paint it: river, bridge, square, roofs and the hill.
fn crownmarket_plan(cx: &mut Cx<'_>, c: Vec2, r: f32, k: f32, p: &dyn Fn(f32, f32) -> Vec2) {
    let ring = ornament::ring_points(c, r);
    let area = |cx: &mut Cx<'_>, x0: f32, z0: f32, x1: f32, z1: f32, col: Color| {
        let q = vec![p(x0, z0), p(x1, z0), p(x1, z1), p(x0, z1)];
        let q = ornament::clip_convex(q, &ring);
        cx.list.fill_poly(&q, col);
    };
    let water = Color::hex(0x6f9fb5);
    let bank = Color::hex(0xbfa976);
    // The hill behind the far bank.
    let hill: Vec<Vec2> = (0..32)
        .map(|i| {
            let a = i as f32 / 32.0 * TAU;
            p(16.0 + a.cos() * 44.0, -98.0 + a.sin() * 36.0)
        })
        .collect();
    cx.list
        .fill_poly(&ornament::clip_convex(hill, &ring), Color::hex(0xaab07a));
    area(cx, -130.0, -62.0, 130.0, -33.8, water);
    // The banks that carry the bridge's two ends.
    area(cx, -30.0, -62.0, -19.0, -44.0, bank);
    area(cx, 19.0, -50.0, 30.0, -33.8, bank);
    area(cx, -40.0, -33.8, 40.0, -32.0, Color::hex(0x8d7a55));
    area(cx, -20.0, -32.0, 30.0, -1.6, Color::hex(0xead7a6));
    area(cx, -8.35, -1.6, 7.65, 3.55, Color::hex(0x8d7a55));
    area(cx, -19.8, -49.0, 19.8, -45.0, Color::hex(0xf1e3bd));
    for x in [-12.9, -6.45, 0.0, 6.45, 12.9] {
        area(cx, x - 0.8, -50.5, x + 0.8, -43.5, Color::hex(0x6d5c3e));
    }
    let roof = Color::hex(0xb4603c);
    let edge = Color::hex(0x6e3522);
    let houses: [(f32, f32, f32); 14] = [
        (-6.8, -17.0, 4.6),
        (21.0, -26.0, 4.6),
        (-13.2, -23.5, 4.2),
        (-27.5, -9.0, 4.2),
        (-20.5, -14.0, 4.0),
        (14.5, -18.5, 4.0),
        (-40.0, -69.0, 4.0),
        (4.0, -69.0, 4.0),
        (-29.0, -72.0, 4.0),
        (15.0, -72.0, 4.0),
        (-18.0, -69.0, 4.0),
        (26.0, -69.0, 4.0),
        (-7.0, -72.0, 4.0),
        (37.0, -72.0, 4.0),
    ];
    for (x, z, s) in houses {
        area(cx, x - s, z - s * 0.8, x + s, z + s * 0.8, edge);
        area(
            cx,
            x - s + 0.9,
            z - s * 0.8 + 0.9,
            x + s - 0.9,
            z + s * 0.8 - 0.9,
            roof,
        );
    }
    for (x, z) in [
        (1.4, -7.4),
        (8.9, -8.4),
        (-3.2, -8.6),
        (-8.6, -10.5),
        (12.5, -15.2),
    ] {
        area(cx, x - 1.6, z - 1.1, x + 1.6, z + 1.1, Color::hex(0x9c3a2c));
    }
    area(cx, 3.9, -14.3, 7.1, -11.7, Color::hex(0x6d4a2a));
    for (x, z) in [
        (-24.0, -5.0),
        (-33.0, -30.0),
        (34.0, -20.0),
        (-30.0, -2.0),
        (25.0, -6.0),
        (-30.0, -75.0),
        (-8.0, -82.0),
        (33.0, -79.0),
    ] {
        let at = p(x, z);
        if at.distance(c) < r - 4.0 * k {
            cx.list.circle(at, 3.2 * k, Color::hex(0x6f7d35));
        }
    }
    // The castle walls and the cathedral on the hill, drawn as the map-maker would.
    let walls = [p(-16.0, -107.0), p(24.0, -107.0), p(24.0, -73.0), p(-16.0, -73.0)];
    let walls = ornament::clip_convex(walls.to_vec(), &ring);
    if walls.len() > 2 {
        cx.list
            .stroke(&walls, (2.6 * k).max(1.4), Color::hex(0x6d6450), true);
    }
    for (mark, x, z, s) in [
        (Mark::Castle, 4.0, -88.0, 11.0),
        (Mark::Cathedral, 30.0, -100.0, 11.0),
    ] {
        let at = p(x, z);
        if at.distance(c) < r - s * k {
            ornament::tower_mark(cx.list, at, (s * k).max(4.0), mark, theme::INK_DARK);
        }
    }
}

/// The minimap: Crownmarket as the opening set lays it out, north up, on a parchment disc.
fn minimap(cx: &mut Cx<'_>, c: Vec2, r: f32) {
    cx.list
        .circle(c + Vec2::new(0.0, 3.0), r + 5.0, Color::rgba(0, 0, 0, 100));
    cx.list.circle(c, r + 4.0, theme::GOLD_DARK);
    cx.list.circle(c, r + 2.4, theme::GOLD);
    cx.list.circle(c, r, Color::hex(0xd9c393));
    // Each place has its own plan; Crownmarket's is painted, the others are drawn from their own ground.
    let scene = crate::scene::file(cx.world.player_spot);
    let (middle, k) = if scene == crate::scene::file(bb_sim::Spot::Arcade) {
        // Metres to the disc: the middle of the map is on the river's near bank.
        (Vec2::new(0.0, -34.0), r / 88.0)
    } else {
        fit(cx.plan, r)
    };
    let p = |x: f32, z: f32| {
        let d = east_north(Vec2::new(x, z) - middle);
        c + Vec2::new(d.x, -d.y) * k
    };
    if scene == crate::scene::file(bb_sim::Spot::Arcade) {
        crownmarket_plan(cx, c, r, k, &p);
    } else {
        ground_plan(cx, c, r, k, &p);
    }
    plan_marks(cx, c, r, &p);
    cx.list.ring(c, r - 1.0, 2.0, Color::rgba(90, 60, 20, 90));

    // The player: an arrow pointing the way they face.
    let me = cx.position.unwrap_or(Vec2::ZERO);
    let at = p(me.x, me.y);
    let at = c + (at - c).clamp_length_max(r - 8.0);
    let (s, co) = cx.heading.sin_cos();
    let fwd = Vec2::new(s, -co);
    let side = Vec2::new(co, s);
    let a = (r * 0.17).max(9.0);
    let arrow = [
        at + fwd * a,
        at - fwd * a * 0.7 + side * a * 0.62,
        at - fwd * a * 0.25,
        at - fwd * a * 0.7 - side * a * 0.62,
    ];
    cx.list.stroke(&arrow, 2.4, theme::INK_DARK, true);
    cx.list.fill_poly(&arrow, Color::hex(0xfffbee));

    // North.
    let n = c + Vec2::new(0.0, -r - 1.0);
    cx.list.circle(n, 10.0, theme::GOLD);
    cx.list.circle(n, 8.6, theme::PANEL_LO);
    cx.label(
        Rect::new(n.x - 9.0, n.y - 10.0, 18.0, 20.0),
        "N",
        TextStyle::new(13.0, Face::Bold, theme::IVORY).align(Align::Center),
    );
}

/// The stance colour of a councillor, for seals.
pub fn stance_colour(s: Stance) -> Color {
    match s {
        Stance::Supports => Color::hex(0x4f7f2c),
        Stance::Undecided => Color::hex(0xb47c1e),
        Stance::Opposes => theme::SEAL_RED,
    }
}
