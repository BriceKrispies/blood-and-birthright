//! The street's one other control opens this: the few things to do that are not a person in front of you.
use super::super::draw::Rect;
use super::super::ornament;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon, draw_icon};
use super::super::{Layout, Screen, Tap};
use super::{affairs, kit, wait};

pub fn draw(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let area = kit::safe(cx);
    let w = cx.world;
    let waiting = w.decisions.values().filter(|d| d.answer.is_none()).count();
    let affairs = match waiting {
        0 => "Promises, time, bridge and family.".to_string(),
        n => format!("{n} waiting for your answer."),
    };
    let travel = wait::section_of(w.player_spot.place());
    // Each errand opens over this list, so that leaving it with Back returns here.
    let go = Tap::Push;
    let rows: [(&str, &str, String, Icon, Tap); 5] = [
        (
            "errand-people",
            "People",
            "Who is here, and where the others are.".into(),
            Icon::Crown,
            go(Screen::People),
        ),
        (
            "errand-travel",
            "Travel",
            "Go elsewhere in the Vale.".into(),
            Icon::Pin,
            Tap::Seq(vec![Tap::Push(Screen::Travel), Tap::Section(travel)]),
        ),
        (
            "errand-wait",
            "Wait",
            "Let some hours pass here.".into(),
            Icon::Sun,
            go(Screen::Wait),
        ),
        (
            "errand-things",
            "Things",
            "What you carry: read, compare, show.".into(),
            Icon::Envelope,
            go(Screen::Satchel),
        ),
        (
            "errand-affairs",
            "Affairs",
            affairs,
            Icon::Book,
            Tap::Seq(vec![
                Tap::Push(Screen::Affairs),
                Tap::Section(affairs::first_full(w)),
            ]),
        ),
    ];
    let row = theme::MIN_TARGET_DP
        .max(cx.t(52.0))
        .min((area.h() - 70.0) / 5.0 - 4.0);
    let wide = cx.t(380.0).min(area.w() * 0.6);
    let h = 5.0 * (row + 4.0) + 62.0;
    let r = Rect::new(
        area.max.x - wide - 8.0,
        area.max.y - h - if phone { 4.0 } else { 12.0 },
        wide,
        h,
    );
    cx.panel(r);
    cx.title(
        Rect::new(r.min.x + 12.0, r.min.y + 6.0, r.w() - 140.0, 48.0),
        "Errands",
        22.0,
        Face::Bold,
    );
    cx.button(
        "leave",
        Rect::new(r.max.x - 128.0, r.min.y + 6.0, 120.0, 48.0),
        "Close",
        Btn::tap(Tap::Home).key("Q"),
    );
    ornament::divider(
        cx.list,
        r.min.x + 12.0,
        r.max.x - 12.0,
        r.min.y + 56.0,
        theme::GOLD,
    );
    cx.prefer("errand-people");
    let mut y = r.min.y + 60.0;
    for (key, label, note, icon, tap) in rows {
        let at = Rect::new(r.min.x + 8.0, y, r.w() - 16.0, row);
        cx.button(key, at, "", Btn::tap(tap));
        draw_icon(
            cx.list,
            icon,
            glam::Vec2::new(at.min.x + 24.0, at.center().y),
            11.0,
            theme::GOLD_LIGHT,
        );
        let x = at.min.x + 46.0;
        let name = TextStyle::new(cx.t(17.0), Face::Medium, theme::IVORY);
        let small = TextStyle::new(cx.t(16.0), Face::Italic, theme::INK_MUTED);
        let (nh, sh) = (name.size * 1.25, small.size * 1.25);
        let top = at.center().y - (nh + sh) * 0.5;
        cx.label(Rect::new(x, top, at.max.x - x - 8.0, nh), label, name);
        cx.label(Rect::new(x, top + nh, at.max.x - x - 8.0, sh), &note, small);
        y += row + 4.0;
    }
}
