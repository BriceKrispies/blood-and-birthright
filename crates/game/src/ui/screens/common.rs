//! Chrome shared by the screens: the backdrop, the top bar with the tab strip, the bottom bar,
//! the resource line and the date.
use super::super::draw::{Color, Rect};
use super::super::ornament;
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Layout, Screen, Tap};
use bb_sim::{ids::person::EDRIC, world::VOTES_NEEDED};
use glam::Vec2;

/// Dark ambient backdrop with soft arches, behind every screen.
pub fn backdrop(cx: &mut Cx<'_>, r: Rect) {
    cx.list.rect_gradient(r, theme::BACKDROP, theme::PANEL_LO, theme::BACKDROP, theme::PANEL_LO.mix(theme::BACKDROP, 0.4));
    let arch = |cx: &mut Cx<'_>, x: f32, w: f32| {
        let top = r.min.y + r.h() * 0.08;
        let rr = w * 0.5;
        let pts: Vec<Vec2> = (0..=24)
            .map(|i| {
                let a = std::f32::consts::PI * i as f32 / 24.0;
                Vec2::new(x + rr + a.cos() * -rr, top + rr - a.sin() * rr)
            })
            .collect();
        cx.list.stroke(&pts, w * 0.06, theme::GOLD_DARK.alpha(0.16), false);
    };
    let w = r.w();
    for k in 0..4 {
        arch(cx, r.min.x + w * (0.06 + 0.24 * k as f32), w * 0.18);
    }
    // A low glow along the bottom: the street lit by the morning.
    let glow = Rect::new(r.min.x, r.max.y - r.h() * 0.35, w, r.h() * 0.35);
    cx.list.rect_gradient(glow, Color::rgba(0, 0, 0, 0), Color::rgba(0, 0, 0, 0), theme::BACKDROP.alpha(0.5), theme::BACKDROP.alpha(0.5));
}

pub fn date_text(cx: &Cx<'_>) -> String {
    let d = cx.world.now.date();
    format!("{} {} {}", d.day, bb_sim::calendar::MONTHS[(d.month - 1) as usize], d.year)
}

/// The identity strip: portrait, name, the resources. Returns the x of its right edge.
pub fn identity(cx: &mut Cx<'_>, origin: Vec2, phone: bool) -> f32 {
    let r = if phone { 17.0 } else { 22.0 };
    let c = origin + Vec2::new(r + 6.0, r + 6.0);
    cx.portrait(EDRIC, c, r);
    let name = cx.world.people[&EDRIC].name.clone();
    let size = cx.t(if phone { 16.0 } else { 18.0 });
    let x = origin.x + (r + 6.0) * 2.0 + 10.0;
    let style = TextStyle::new(size, Face::Bold, theme::INK);
    let w = cx.text.measure(&name, &style, None).x;
    cx.text(Vec2::new(x, origin.y + 2.0), &name, style);
    let mut at = x;
    let y2 = origin.y + size * 1.35 + 2.0;
    let gold = cx.world.treasury.whole_gold();
    ornament::coin(cx.list, Vec2::new(x + 6.0, y2 + size * 0.5), size * 0.36);
    let s = format!("{gold}");
    let st = TextStyle::new(cx.t(theme::BODY_DP - 1.0), Face::Medium, theme::INK);
    let sz = cx.text(Vec2::new(x + 18.0, y2), &s, st);
    at = at.max(x + 18.0 + sz.x);
    let ix = x + 18.0 + sz.x + 18.0;
    crown_mark(cx, Vec2::new(ix + 6.0, y2 + size * 0.5));
    let infl = format!("{}", cx.world.influence);
    let sz2 = cx.text(Vec2::new(ix + 18.0, y2), &infl, st);
    at = at.max(ix + 18.0 + sz2.x);
    origin.x + w.max(at - origin.x)
}

fn crown_mark(cx: &mut Cx<'_>, c: Vec2) {
    super::super::ornament::crown(cx.list, c, 6.0, theme::GOLD_LIGHT);
}

/// Draws the top bar and the bottom bar for a management screen and returns the content rectangle.
pub fn chrome(cx: &mut Cx<'_>, current: Screen) -> Rect {
    let phone = cx.layout == Layout::Phone;
    let full = Rect::new(0.0, 0.0, cx.size.x, cx.size.y);
    let safe = Rect::new(cx.safe.left, cx.safe.top, full.w() - cx.safe.left - cx.safe.right, full.h() - cx.safe.top - cx.safe.bottom);
    let top_h = if phone { 50.0 } else { 62.0 };
    let bot_h = if phone { 52.0 } else { 36.0 };
    let (top, rest) = safe.split_top(top_h);
    let (content_all, bottom) = {
        let (c, b) = rest.split_top((rest.h() - bot_h).max(0.0));
        (c, b)
    };
    cx.list.rect(top, theme::PANEL_LO.alpha(0.8));
    identity(cx, top.min + Vec2::new(8.0, 4.0), phone);
    let date_style = TextStyle::new(cx.t(if phone { 14.0 } else { 17.0 }), Face::Medium, theme::INK).align(Align::Right);
    let date = date_text(cx);
    let date_w = if phone { 150.0 } else { 220.0 };
    cx.text.text(cx.list, Vec2::new(top.max.x - date_w - if phone { 100.0 } else { 16.0 }, top.min.y + top_h * 0.5 - 9.0), &date, &date_style, Some(date_w));

    if phone {
        // Pause at the top right, as a 48 dp target.
        let pr = Rect::new(top.max.x - 92.0, top.min.y + 1.0, 88.0, top_h - 2.0);
        cx.button("pause", pr, "Menu", Btn::tap(Tap::Push(Screen::Pause)));
    } else {
        // Tabs run along the top, as in the references.
        let tabs = [("Overview", Screen::Overview), ("Dynasty", Screen::Dynasty), ("Council", Screen::Council), ("Estates", Screen::Estates)];
        let tw = 150.0;
        let total = tw * tabs.len() as f32;
        let x0 = top.min.x + (top.w() - total) * 0.5;
        for (i, (label, screen)) in tabs.iter().enumerate() {
            let r = Rect::new(x0 + tw * i as f32, top.min.y + 8.0, tw - 8.0, top_h - 16.0);
            let key = format!("tab-{label}");
            // Drawn first, then registered as a target: a drawn button would hide its own label.
            if *screen == current {
                super::super::ornament::pointed_plaque(cx.list, r, theme::PANEL_HI, theme::GOLD);
                let st = TextStyle::new(cx.t(17.0), Face::Bold, theme::GOLD_LIGHT).align(Align::Center);
                cx.label(r, label, st);
            } else {
                let st = TextStyle::new(cx.t(17.0), Face::Medium, theme::INK).align(Align::Center);
                cx.label(r, label, st);
            }
            cx.hit(&key, r, Tap::Replace(*screen), true);
        }
    }

    // Bottom bar.
    cx.list.rect(bottom, theme::PANEL_LO.alpha(0.8));
    if phone {
        let tabs = [("Overview", Screen::Overview), ("Dynasty", Screen::Dynasty), ("Council", Screen::Council), ("Estates", Screen::Estates)];
        let back_w = 120.0;
        let tw = (bottom.w() - back_w - 8.0) / tabs.len() as f32;
        for (i, (label, screen)) in tabs.iter().enumerate() {
            let r = Rect::new(bottom.min.x + 4.0 + tw * i as f32, bottom.min.y + 2.0, tw - 6.0, bottom.h() - 4.0);
            let selected = *screen == current;
            let b = Btn::tap(Tap::Replace(*screen));
            let b = if selected { b.primary() } else { b };
            cx.button(&format!("tab-{label}"), r, label, b);
        }
        let back = Rect::new(bottom.max.x - back_w - 4.0, bottom.min.y + 2.0, back_w, bottom.h() - 4.0);
        cx.button("back", back, "Back", Btn::tap(Tap::Pop));
    } else {
        let hint = TextStyle::new(cx.t(15.0), Face::Medium, theme::INK_MUTED);
        let line = Rect::new(bottom.min.x + 16.0, bottom.min.y + 6.0, bottom.w() - 32.0, bottom.h() - 12.0);
        let key_hint = "Tab Dynasty     J Journal     M Estates     Esc Back";
        cx.label(line, key_hint, hint.align(Align::Right));
        let back = Rect::new(bottom.min.x + 8.0, bottom.min.y + 2.0, 140.0, bottom.h() - 4.0);
        cx.button("back", back, "Back", Btn::tap(Tap::Pop));
    }
    content_all.inset(if phone { 8.0 } else { 14.0 })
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
    let (l, rest) = r.split_left(r.w() * 0.55);
    cx.label(l, label, ls);
    cx.label(rest, value, vs);
}

/// Votes secured against those needed, as the reference shows them.
pub fn vote_summary(cx: &Cx<'_>) -> (usize, usize) {
    (cx.world.votes(bb_sim::Stance::Supports), VOTES_NEEDED)
}
