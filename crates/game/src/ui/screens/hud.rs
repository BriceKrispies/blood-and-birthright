//! The street: the place name and compass, the date, the minimap, the interaction card, the election
//! tracker, the shortcuts, and the dialogue that opens from the card.
use super::super::data;
use super::super::draw::{Color, Rect};
use super::super::ornament::{self, Mark};
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Screen, Tap, UiCommand};
use super::common::{self, known};
use bb_sim::Stance;
use bb_sim::action::{Action, Refusal};
use bb_sim::ids::{item, person::*};
use bb_sim::world::council::VOTES_NEEDED;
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

/// Taking what is held out, as the card and the interact key both do.
pub fn take(item: bb_sim::ItemId, from: bb_sim::PersonId) -> UiCommand {
    UiCommand::Act {
        actor: EDRIC,
        action: Action::TakeOfferedItem { item, from },
    }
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

    // Identity and resources, top left.
    let id_right = common::identity(cx, safe.min + Vec2::new(8.0, 6.0), phone);

    // Menu (on touch and phones) and the date, top right.
    let menu = phone.then(|| Rect::new(safe.max.x - 92.0, safe.min.y + 4.0, 86.0, 48.0));
    let date_right = menu.map_or(safe.max.x - 14.0, |m| m.min.x - 10.0);
    let date_left = common::date_plate(cx, date_right, safe.min.y + if phone { 10.0 } else { 8.0 }, phone);
    if let Some(r) = menu {
        cx.button("hud-menu", r, "Menu", Btn::tap(Tap::Push(Screen::Pause)));
    }

    compass(cx, safe, id_right, date_left, phone);

    // Election tracker: seven shields. Tapping it opens the Council.
    election_tracker(cx, safe, phone);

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

    if let Some((item_id, from)) = pending_offer(cx).filter(|(_, from)| cx.reach == Some(*from)) {
        interaction_card(cx, safe, phone, item_id, from);
    }
    shortcuts(cx, safe, phone);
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
    let name_size = cx.t(if phone { 14.0 } else { 17.0 });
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

fn interaction_card(
    cx: &mut Cx<'_>,
    safe: Rect,
    phone: bool,
    item_id: bb_sim::ItemId,
    from: bb_sim::PersonId,
) {
    let label = if item_id == item::YSABEL_LETTER {
        "Take the letter"
    } else {
        "Take it"
    };
    let name = cx.world.people[&from].name.clone();
    let name_st = TextStyle::new(cx.t(19.0), Face::Medium, theme::IVORY);
    let nw = cx.text.measure(&name, &name_st, None).x;
    let w = (nw + 92.0).max(cx.t(250.0));
    let row1 = cx.t(19.0) * 1.35 + cx.t(16.0) * 1.35 + 14.0;
    let act_h = theme::MIN_TARGET_DP.max(cx.t(44.0));
    let h = row1 + act_h + 10.0;
    // Beside the person, as in the reference, and clear of both thumbs.
    let x = (safe.min.x + safe.w() * if phone { 0.52 } else { 0.50 }).min(safe.max.x - w - 8.0);
    // On a phone the card also stays left of the Dynasty and Journal buttons.
    let x = if phone {
        x.min(safe.max.x - cx.t(150.0) - 20.0 - w)
    } else {
        x
    };
    let y = (safe.min.y + safe.h() * if phone { 0.40 } else { 0.56 }).min(safe.max.y - h - 8.0);
    let r = Rect::new(x, y, w, h);
    // The thin gold pointer toward her.
    cx.list.stroke(
        &[
            Vec2::new(x, y + row1 * 0.7),
            Vec2::new(x - 18.0, y + row1 * 0.7 + 4.0),
            Vec2::new(x - 52.0, y + row1 * 0.7 + 22.0),
        ],
        1.2,
        theme::GOLD_LIGHT,
        false,
    );
    cx.plate(r);
    let family = cx.world.people[&from].house == cx.world.people[&cx.world.player].house;
    if family {
        ornament::heron_shield(cx.list, Rect::new(x + 14.0, y + 11.0, 36.0, row1 - 20.0));
    } else {
        cx.portrait(from, Vec2::new(x + 32.0, y + row1 * 0.5), 19.0);
    }
    let tx = x + 66.0;
    cx.text(Vec2::new(tx, y + 7.0), &name, name_st);
    let y2 = y + 7.0 + cx.t(19.0) * 1.35;
    let sub = TextStyle::new(cx.t(16.0), Face::Regular, theme::IVORY);
    let role = data::role(from);
    let rw = cx.text(Vec2::new(tx, y2), role, sub).x;
    let mid = y2 + cx.t(16.0) * 0.68;
    ornament::diamond(cx.list, Vec2::new(tx + rw + 11.0, mid), 2.4, theme::GOLD);
    ornament::heart(cx.list, Vec2::new(tx + rw + 30.0, mid), cx.t(16.0), theme::GOLD);
    let op = format!("{:+}", cx.world.people[&from].opinion);
    cx.text(Vec2::new(tx + rw + 42.0, y2), &op, sub);
    ornament::divider(cx.list, x + 12.0, r.max.x - 12.0, y + row1, theme::GOLD);
    let act = Rect::new(x + 6.0, y + row1 + 5.0, w - 12.0, act_h);
    // The whole card takes the tap. The words and the key are the prompt.
    let tap = Tap::Cmd(take(item_id, from));
    if cx.keys() {
        cx.prompt(
            act,
            None,
            Some("E"),
            label,
            Face::Medium,
            theme::IVORY,
            theme::GOLD_LIGHT,
        );
        cx.hit("interact", r, tap, true);
    } else {
        cx.button(
            "interact",
            act,
            label,
            Btn::tap(tap).icon(Icon::Envelope).primary(),
        );
        cx.hit("interact-card", r, Tap::Cmd(take(item_id, from)), true);
    }
}

fn shortcuts(cx: &mut Cx<'_>, safe: Rect, phone: bool) {
    let mut rows = vec![
        ("hud-dynasty", "Dynasty", "Tab", Icon::Crown, Screen::Dynasty),
        ("hud-journal", "Journal", "J", Icon::Journal, Screen::Journal),
    ];
    if !phone {
        rows.push(("hud-menu", "Menu", "Esc", Icon::Heron, Screen::Pause));
    }
    let h = if phone {
        48.0
    } else {
        cx.t(44.0).max(if cx.keys() { 36.0 } else { 48.0 })
    };
    let gap = if phone { 8.0 } else { 5.0 };
    let w = cx.t(if phone { 150.0 } else { 178.0 });
    let x = safe.max.x - w - 10.0;
    let n = rows.len() as f32;
    let mut y = safe.max.y - n * h - (n - 1.0) * gap - 12.0;
    for (key, label, cap, icon, screen) in rows {
        let r = Rect::new(x, y, w, h);
        let tap = Tap::Push(screen);
        if cx.keys() {
            cx.plate(r);
            let st = TextStyle::new(cx.t(18.0), Face::Medium, theme::IVORY);
            let ic = Vec2::new(x + 22.0, r.center().y);
            if icon != Icon::Heron {
                super::super::widgets::draw_icon(cx.list, icon, ic, 11.0, theme::GOLD_LIGHT);
            }
            cx.key_cap(Vec2::new(x + 62.0, r.center().y), cap);
            cx.label(Rect::new(x + 88.0, y, w - 94.0, h), label, st);
            cx.hit(key, r, tap, true);
        } else {
            let b = Btn::tap(tap);
            let b = if icon == Icon::Heron { b } else { b.icon(icon) };
            cx.button(key, r, label, b);
        }
        y += h + gap;
    }
}

fn election_tracker(cx: &mut Cx<'_>, safe: Rect, phone: bool) {
    let mut people: Vec<bool> = cx
        .world
        .council
        .keys()
        .map(|p| known(cx, *p) == Some(Stance::Supports))
        .collect();
    people.sort_by_key(|won| !won);
    let count = people.len().max(1);
    let line = match cx.world.warden {
        Some(w) if cx.world.council_done => format!("{} is Warden", common::short_name(cx, w)),
        _ if cx.world.council_done => "The council has sat".to_string(),
        _ => format!("Secure {VOTES_NEEDED} of {count} votes"),
    };
    let title_size = cx.t(18.0);
    let line_size = cx.t(16.0);
    let (w, h) = if phone {
        (232.0, 50.0)
    } else {
        (cx.t(290.0), title_size * 1.35 + line_size * 1.35 + 56.0)
    };
    let top = safe.min.y + if phone { 58.0 } else { cx.t(18.0) * 1.32 + 28.0 };
    let r = Rect::new(safe.max.x - w - if phone { 6.0 } else { 14.0 }, top, w, h);
    cx.plate(r);
    let shields_x = if phone {
        r.min.x + 10.0
    } else {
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
        let tr = Rect::new(x, r.min.y + 6.0, r.max.x - x - 8.0, title_size * 1.35);
        cx.label(
            tr,
            "The Succession Vote",
            TextStyle::new(title_size, Face::Medium, theme::IVORY),
        );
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
        cx.label(
            Rect::new(x + 15.0, ly, r.max.x - x - 22.0, line_size * 1.35),
            &line,
            TextStyle::new(line_size, Face::Regular, theme::IVORY),
        );
        x
    };
    let gap = (r.max.x - 8.0 - shields_x) / count as f32;
    let sw = (gap - 4.0).min(if phone { 26.0 } else { 24.0 });
    let sh = sw * 1.25;
    let y = if phone {
        r.center().y - sh * 0.5
    } else {
        r.max.y - sh - 9.0
    };
    for (i, won) in people.into_iter().enumerate() {
        let c = shields_x + gap * (i as f32 + 0.5);
        ornament::lion_shield(cx.list, Rect::new(c - sw * 0.5, y, sw, sh), won);
    }
    cx.hit("vote-tracker", r, Tap::Push(Screen::Council), true);
}

/// The minimap: Crownmarket as the opening set lays it out, north up, on a parchment disc.
fn minimap(cx: &mut Cx<'_>, c: Vec2, r: f32) {
    cx.list
        .circle(c + Vec2::new(0.0, 3.0), r + 5.0, Color::rgba(0, 0, 0, 100));
    cx.list.circle(c, r + 4.0, theme::GOLD_DARK);
    cx.list.circle(c, r + 2.4, theme::GOLD);
    cx.list.circle(c, r, Color::hex(0xd9c393));
    let ring = ornament::ring_points(c, r);
    // Metres to the disc: the middle of the map is on the river's near bank.
    let k = r / 88.0;
    let p = |x: f32, z: f32| {
        let d = east_north(Vec2::new(x, z + 34.0));
        c + Vec2::new(d.x, -d.y) * k
    };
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

/// The dialogue with Ysabel: her line and the choices, each a real action or a way out.
pub fn dialogue(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let full = Rect::new(0.0, 0.0, cx.size.x, cx.size.y);
    let safe = common::safe_rect(cx);
    let h = if phone {
        (safe.h() * 0.68).min(280.0)
    } else {
        300.0
    };
    let w = (safe.w() - 20.0).min(920.0);
    let r = Rect::new(safe.center().x - w * 0.5, safe.max.y - h - 10.0, w, h);
    cx.list.rect(full, theme::BACKDROP.alpha(0.35));
    cx.panel(r);
    let inner = r.inset(18.0);
    let (left, right) = inner.split_left(inner.w() * 0.54);
    let right = right.split_left(12.0).1;
    let speaker = pending_offer(cx).map(|(_, f)| f).unwrap_or(YSABEL);
    let pr = if phone { 34.0 } else { 46.0 };
    cx.portrait(
        speaker,
        Vec2::new(left.min.x + pr + 2.0, left.min.y + pr + 2.0),
        pr,
    );
    let tx = left.min.x + pr * 2.0 + 18.0;
    cx.label(
        Rect::new(tx, left.min.y + 10.0, left.max.x - tx, 28.0),
        &cx.world.people[&speaker].name.clone(),
        TextStyle::new(cx.t(20.0), Face::Bold, theme::IVORY),
    );
    cx.label(
        Rect::new(tx, left.min.y + 40.0, left.max.x - tx, 22.0),
        data::role(speaker),
        TextStyle::new(cx.t(15.0), Face::Italic, theme::INK_MUTED),
    );
    let line = data::HEARTH_LINES[0];
    let st = TextStyle::new(cx.t(17.0), Face::Italic, theme::IVORY);
    cx.paragraph(
        Rect::new(left.min.x, left.min.y + pr * 2.0 + 14.0, left.w(), 80.0),
        &format!("\u{201c}{line}\u{201d}"),
        st,
    );

    // Choices on the right, each a real action.
    let offer = pending_offer(cx);
    let bh = 52.0;
    let mut y = right.min.y;
    match offer {
        Some((item_id, from)) => {
            let take = Action::TakeOfferedItem { item: item_id, from };
            let decline = Action::DeclineOffer { item: item_id, from };
            let (ok, why) = match cx.world.check(EDRIC, &take) {
                Ok(()) => (true, None),
                Err(e) => (false, Some(refusal_text(e))),
            };
            let label = if item_id == item::YSABEL_LETTER {
                "Take the letter"
            } else {
                "Take it"
            };
            let b = Btn::tap(Tap::Seq(vec![
                Tap::Cmd(UiCommand::Act {
                    actor: EDRIC,
                    action: take.clone(),
                }),
                Tap::Pop,
            ]));
            let b = if ok {
                b.primary()
            } else {
                b.disabled(why.as_deref().unwrap_or(""))
            };
            cx.button("dlg-take", Rect::new(right.min.x, y, right.w(), bh), label, b);
            y += bh + 8.0;
            let (ok2, why2) = match cx.world.check(EDRIC, &decline) {
                Ok(()) => (true, None),
                Err(e) => (false, Some(refusal_text(e))),
            };
            let b2 = Btn::tap(Tap::Seq(vec![
                Tap::Cmd(UiCommand::Act {
                    actor: EDRIC,
                    action: decline,
                }),
                Tap::Pop,
            ]));
            let b2 = if ok2 {
                b2
            } else {
                b2.disabled(why2.as_deref().unwrap_or(""))
            };
            cx.button(
                "dlg-decline",
                Rect::new(right.min.x, y, right.w(), bh),
                "Decline the letter",
                b2,
            );
            y += bh + 8.0;
        }
        None => {
            let t = TextStyle::new(cx.t(16.0), Face::Italic, theme::INK_MUTED);
            cx.paragraph(
                Rect::new(right.min.x, y, right.w(), 60.0),
                "The matter is already decided.",
                t,
            );
            y += 64.0;
        }
    }
    cx.button(
        "dlg-close",
        Rect::new(right.min.x, y, right.w(), bh),
        "Not now",
        Btn::tap(Tap::Pop),
    );
}

/// Words for a refusal, as the sim gives them.
pub fn refusal_text(e: Refusal) -> String {
    e.to_string()
}

/// The stance colour of a councillor, for seals.
pub fn stance_colour(s: Stance) -> Color {
    match s {
        Stance::Supports => Color::hex(0x4f7f2c),
        Stance::Undecided => Color::hex(0xb47c1e),
        Stance::Opposes => theme::SEAL_RED,
    }
}
