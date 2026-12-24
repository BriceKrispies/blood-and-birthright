//! Chrome shared by the screens: the backdrop, the top bar with the tab strip, the bottom bar,
//! the resource line and the date.
use super::super::draw::{Color, Rect};
use super::super::ornament;
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Screen, Tap};
use bb_sim::{PersonId, Stance, world::council::VOTES_NEEDED};
use glam::Vec2;

pub fn date_text(cx: &Cx<'_>) -> String {
    let now = cx.world.now;
    let d = now.date();
    let m = now.minute_of_day();
    format!(
        "{} {} {}, {:02}:{:02}",
        d.day,
        bb_sim::calendar::MONTHS[(d.month - 1) as usize],
        d.year,
        m / 60,
        m % 60
    )
}

/// Whether the sun is down, as the street shows it.
fn dark(now: bb_sim::calendar::Time) -> bool {
    crate::render::Light::afternoon().at(now).day < 0.5
}

/// What the player has learned of where an elector stands, or `None`.
pub fn known(cx: &Cx<'_>, who: PersonId) -> Option<Stance> {
    cx.world.known_stance(cx.world.player, who).map(|k| k.stance)
}

/// A person's name without the house, as cards and seats show it.
pub fn short_name(cx: &Cx<'_>, p: PersonId) -> String {
    let full = cx.world.people[&p].name.clone();
    let mut it = full.split_whitespace();
    match (it.next(), it.next()) {
        (Some(a), Some(b)) if matches!(a, "Lord" | "Lady" | "Bishop" | "Sir" | "Master") => {
            format!("{a} {b}")
        }
        _ => full,
    }
}

/// The identity strip: portrait with the house shield, name, gold and influence, on its own plate.
/// Returns the x of its right edge.
pub fn identity(cx: &mut Cx<'_>, origin: Vec2, phone: bool) -> f32 {
    let who = cx.world.player;
    let r = if phone { 19.0 } else { 30.0 };
    let c = origin + Vec2::new(r + 3.0, r + 3.0);
    let name = cx.world.people[&who].name.clone();
    let size = cx.t(if phone { 16.0 } else { 19.0 });
    let small = cx.t(if phone { 16.0 } else { 16.0 });
    let x = c.x + r + if phone { 16.0 } else { 20.0 };
    let style = TextStyle::new(size, Face::Medium, theme::IVORY);
    let w = cx.text.measure(&name, &style, None).x;
    let gold = format!("{} gold", cx.world.treasury.whole_gold());
    let infl = format!("{} influence", cx.world.influence);
    let st = TextStyle::new(small, Face::Medium, theme::IVORY);
    let gw = cx.text.measure(&gold, &st, None).x;
    let iw = cx.text.measure(&infl, &st, None).x;
    let stats_w = 22.0 + gw + 30.0 + 24.0 + iw;
    let right = x + w.max(stats_w) + 14.0;
    let h = size * 1.32 + small * 1.32 + 8.0;
    let plate = Rect::new(c.x, origin.y + 1.0, right - c.x, h);
    cx.plate(plate);
    cx.text(Vec2::new(x, origin.y + 3.0), &name, style);
    let y1 = origin.y + size * 1.32 + 4.0;
    ornament::divider(cx.list, x - 4.0, right - 8.0, y1, theme::GOLD);
    let y2 = y1 + 2.0;
    let mid = y2 + small * 0.66;
    ornament::coin(cx.list, Vec2::new(x + 7.0, mid), small * 0.42);
    cx.text(Vec2::new(x + 20.0, y2), &gold, st);
    let sep = x + 20.0 + gw + 14.0;
    cx.list.stroke(
        &[Vec2::new(sep, y2 + 3.0), Vec2::new(sep, y2 + small * 1.2)],
        1.0,
        theme::GOLD_DARK,
        false,
    );
    ornament::crown(cx.list, Vec2::new(sep + 18.0, mid), small * 0.42, theme::GOLD);
    cx.text(Vec2::new(sep + 32.0, y2), &infl, st);
    cx.portrait(who, c, r);
    let sw = r * 0.82;
    ornament::heron_shield(cx.list, Rect::new(c.x + r * 0.38, c.y + r * 0.18, sw, sw * 1.2));
    right
}

/// The sun and the date on a plate whose right edge is `right`. Returns the plate's left edge.
pub fn date_plate(cx: &mut Cx<'_>, right: f32, top: f32, phone: bool) -> f32 {
    let size = cx.t(if phone { 16.0 } else { 18.0 });
    let date = date_text(cx);
    let st = TextStyle::new(size, Face::Medium, theme::IVORY);
    let w = cx.text.measure(&date, &st, None).x;
    let h = size * 1.32 + 12.0;
    let plate = Rect::new(right - w - size * 2.0 - 24.0, top, w + size * 2.0 + 24.0, h);
    cx.plate(plate);
    let c = Vec2::new(plate.min.x + 12.0 + size * 0.55, plate.center().y);
    if dark(cx.world.now) {
        ornament::moon(cx.list, c, size * 0.5, theme::IVORY);
    } else {
        ornament::sun(cx.list, c, size * 0.62, theme::GOLD_LIGHT);
    }
    cx.text(Vec2::new(plate.max.x - w - 12.0, plate.min.y + 6.0), &date, st);
    plate.min.x
}

/// The screens of the tab bar, in order.
const TABS: [(&str, Screen); 4] = [
    ("Overview", Screen::Overview),
    ("Dynasty", Screen::Dynasty),
    ("Council", Screen::Council),
    ("Estates", Screen::Estates),
];

/// The safe part of the screen.
pub fn safe_rect(cx: &Cx<'_>) -> Rect {
    Rect::new(
        cx.safe.left,
        cx.safe.top,
        cx.size.x - cx.safe.left - cx.safe.right,
        cx.size.y - cx.safe.top - cx.safe.bottom,
    )
}

/// Draws the top bar and the bottom bar for a management screen and returns the content rectangle.
pub fn chrome(cx: &mut Cx<'_>, current: Screen) -> Rect {
    let phone = cx.layout == Layout::Phone;
    let full = Rect::new(0.0, 0.0, cx.size.x, cx.size.y);
    let safe = safe_rect(cx);
    // Shade falling from above and rising from below, so the chrome stands on the dimmed street.
    let dark = Color::rgba(0, 0, 0, 150);
    cx.list.rect_gradient(
        Rect::new(0.0, 0.0, full.w(), 110.0),
        dark,
        dark,
        Color::NONE,
        Color::NONE,
    );
    cx.list.rect_gradient(
        Rect::new(0.0, full.h() - 90.0, full.w(), 90.0),
        Color::NONE,
        Color::NONE,
        dark,
        dark,
    );
    let grow = (cx.text_scale - 1.0).max(0.0);
    let top_h = if phone {
        50.0 + grow * 36.0
    } else {
        74.0 + grow * 40.0
    };
    let bot_h = if phone { 56.0 } else { 46.0 };
    let (top, rest) = safe.split_top(top_h);
    let (content, bottom) = rest.split_top((rest.h() - bot_h).max(0.0));
    let id_right = identity(cx, top.min + Vec2::new(6.0, 2.0), phone);

    if phone {
        let pr = Rect::new(top.max.x - 90.0, top.min.y + 1.0, 86.0, 48.0);
        cx.button("pause", pr, "Menu", Btn::tap(Tap::Push(Screen::Pause)));
        date_plate(cx, pr.min.x - 10.0, top.min.y + 8.0, true);
    } else {
        let date_left = date_plate(cx, top.max.x - 14.0, top.min.y + 8.0, false);
        // Tabs run along the top, on a gold rule, the current one on a gilded plaque.
        let room = date_left - id_right - 56.0;
        let tw = (room / TABS.len() as f32).min(cx.t(140.0));
        let total = tw * TABS.len() as f32;
        let x0 = ((full.w() - total) * 0.5)
            .max(id_right + 28.0)
            .min(date_left - 28.0 - total);
        let y = top.min.y + 8.0;
        let h = cx.t(48.0);
        for side in [-1.0f32, 1.0] {
            let from = if side < 0.0 { x0 } else { x0 + total };
            ornament::diamond(
                cx.list,
                Vec2::new(from + side * 18.0, y + h + 4.0),
                3.5,
                theme::GOLD,
            );
        }
        cx.list.stroke(
            &[
                Vec2::new(x0 - 18.0, y + h + 4.0),
                Vec2::new(x0 + total + 18.0, y + h + 4.0),
            ],
            1.0,
            theme::GOLD,
            false,
        );
        for (i, (label, screen)) in TABS.iter().enumerate() {
            let r = Rect::new(x0 + tw * i as f32 + 8.0, y, tw - 16.0, h);
            let size = cx.t(19.0);
            if *screen == current {
                // Open, not a deed: raised and underlined, never the gold of the main choice.
                cx.list.rect(r, theme::PANEL_HI);
                cx.list.rect(
                    Rect::new(r.min.x + 6.0, r.max.y - 1.0, r.w() - 12.0, 5.0),
                    theme::GOLD_LIGHT,
                );
                let st = TextStyle::new(size, Face::Bold, theme::GOLD_LIGHT).align(Align::Center);
                cx.label(r, label, st);
            } else {
                let st = TextStyle::new(size, Face::Medium, theme::IVORY).align(Align::Center);
                cx.label(r, label, st);
            }
            cx.hit(&format!("tab-{label}"), r, Tap::Replace(*screen), true);
        }
    }

    // Bottom bar.
    if phone {
        cx.list.rect(bottom, theme::PANEL_LO.alpha(0.85));
        let back_w = 112.0;
        let tw = (bottom.w() - back_w - 8.0) / TABS.len() as f32;
        for (i, (label, screen)) in TABS.iter().enumerate() {
            let r = Rect::new(
                bottom.min.x + 4.0 + tw * i as f32,
                bottom.min.y + 2.0,
                tw - 4.0,
                bottom.h() - 4.0,
            );
            let b = Btn::tap(Tap::Replace(*screen)).tab(*screen == current);
            cx.button(&format!("tab-{label}"), r, label, b);
        }
        let back = Rect::new(
            bottom.max.x - back_w - 2.0,
            bottom.min.y + 2.0,
            back_w,
            bottom.h() - 4.0,
        );
        cx.button("back", back, "Back", Btn::tap(Tap::Pop));
    } else {
        let back = Rect::new(bottom.max.x - 154.0, bottom.min.y + 1.0, 140.0, bottom.h() - 4.0);
        cx.button("back", back, "Back", Btn::tap(Tap::Pop).key("Esc"));
        if matches!(current, Screen::Dynasty | Screen::Estates) {
            gesture_hints(cx, Vec2::new(bottom.min.x + 20.0, bottom.center().y));
        }
        if cx.keys() {
            let mut x = back.min.x - 14.0;
            for (key, label) in [("M", "Estates"), ("J", "Journal"), ("Tab", "Dynasty")] {
                x = key_hint(cx, x, bottom.center().y, key, label) - 22.0;
            }
        }
    }
    content.inset(if phone { 4.0 } else { 10.0 })
}

/// "[key] label" ending at `right`, for keyboard users. Returns its left edge.
pub fn key_hint(cx: &mut Cx<'_>, right: f32, y: f32, key: &str, label: &str) -> f32 {
    let st = TextStyle::new(cx.t(16.0), Face::Medium, theme::IVORY);
    let w = cx.text.measure(label, &st, None).x;
    let kw = cx.key_width(key);
    let h = cx.t(22.0);
    cx.label(Rect::new(right - w, y - h * 0.5, w + 2.0, h), label, st);
    cx.key_cap(Vec2::new(right - w - 8.0 - kw * 0.5, y), key);
    right - w - 8.0 - kw
}

/// How to zoom and pan, in the words of the device in use.
pub fn gesture_hints(cx: &mut Cx<'_>, at: Vec2) {
    let text = if cx.keys() {
        ["Wheel to zoom", "Drag to pan"]
    } else {
        ["Pinch to zoom", "Drag to pan"]
    };
    let st = TextStyle::new(cx.t(16.0), Face::Italic, theme::IVORY);
    let h = cx.t(20.0);
    let mut x = at.x;
    for (i, s) in text.iter().enumerate() {
        if cx.keys() {
            ornament::mouse(cx.list, Vec2::new(x + 7.0, at.y), 20.0, theme::GOLD_LIGHT);
            x += 22.0;
        }
        let w = cx.text.measure(s, &st, None).x;
        cx.label(Rect::new(x, at.y - h * 0.5, w + 2.0, h), s, st);
        x += w + 18.0;
        if i == 0 {
            ornament::diamond(cx.list, Vec2::new(x, at.y), 3.0, theme::GOLD);
            x += 18.0;
        }
    }
}

/// A short line shown over the screen when a disabled control is tapped, or after a refused action.
pub fn toast(cx: &mut Cx<'_>, full: Rect) {
    cx.notice_line(full);
}

/// The fraction of a rectangle's width, rounded, for two-column splits.
pub fn split_ratio(r: Rect, ratio: f32, gap: f32) -> (Rect, Rect) {
    let (a, b) = r.split_left(r.w() * ratio - gap * 0.5);
    (a, b.inset(0.0).split_left(gap).1)
}

/// A parchment-free label/value row inside a panel.
pub fn stat_row(cx: &mut Cx<'_>, r: Rect, label: &str, value: &str, value_color: Color) {
    let ls = TextStyle::new(cx.t(theme::BODY_DP), Face::Regular, theme::INK_MUTED);
    let vs = TextStyle::new(cx.t(theme::BODY_DP), Face::Medium, value_color).align(Align::Right);
    let (l, rest) = r.split_left(r.w() * 0.62);
    cx.label(l, label, ls);
    cx.label(rest, value, vs);
}

/// Known supporters against the votes needed, as the reference shows them.
pub fn vote_summary(cx: &Cx<'_>) -> (usize, usize) {
    let n = cx
        .world
        .council
        .keys()
        .filter(|p| known(cx, **p) == Some(Stance::Supports))
        .count();
    (n, VOTES_NEEDED)
}

/// The icon the tab bar and shortcuts use for a screen.
pub fn screen_icon(s: Screen) -> Icon {
    match s {
        Screen::Dynasty => Icon::Crown,
        Screen::Journal => Icon::Journal,
        _ => Icon::Pin,
    }
}
