//! Overview: the head of the house, its heir, the vote, the estates, and the letter in the right panel.
use super::super::data;
use super::super::draw::Rect;
use super::super::ornament;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Screen, Tap, UiCommand};
use bb_sim::action::Action;
use bb_sim::ids::{item, person::*};
use bb_sim::{EventKind, Stance};
use glam::Vec2;

pub fn draw(cx: &mut Cx<'_>, content: Rect) {
    let phone = cx.layout == Layout::Phone;
    let gap = 10.0;
    let left_w = content.w() * if phone { 0.6 } else { 0.6 } - gap * 0.5;
    let (left, right) = content.split_left(left_w);
    let right = right.inset(0.0).split_left(gap).1;

    // Left: a banner with the head of the house, then three rows.
    let banner_h = left.h() * if phone { 0.46 } else { 0.42 };
    let (banner, rows) = left.split_top(banner_h);
    cx.panel(banner);
    banner_content(cx, banner, phone);

    let row_h = (rows.h() - 8.0) / 3.0;
    let rows_list = [
        (
            Icon::Crown,
            "Dynasty",
            heir_text(),
            Tap::Replace(Screen::Dynasty),
            "dyn",
        ),
        (
            Icon::Rings,
            "Council",
            vote_text(cx),
            Tap::Replace(Screen::Council),
            "council",
        ),
        (
            Icon::Pin,
            "Estates",
            estates_text(cx),
            Tap::Replace(Screen::Estates),
            "estates",
        ),
    ];
    for (i, (icon, title, value, tap, key)) in rows_list.into_iter().enumerate() {
        let r = Rect::new(rows.min.x, rows.min.y + i as f32 * (row_h + 4.0), rows.w(), row_h);
        cx.panel(r);
        let hit = Rect::new(r.min.x, r.min.y, r.w(), r.h());
        cx.button(key, hit, "", Btn::tap(tap));
        let ic = Vec2::new(r.min.x + 30.0, r.center().y);
        super::super::widgets::draw_icon(cx.list, icon, ic, 13.0, theme::GOLD_LIGHT);
        let title_w = if phone { 130.0 } else { 170.0 };
        let tr = Rect::new(r.min.x + 56.0, r.min.y, title_w, r.h());
        cx.label(
            tr,
            title,
            TextStyle::new(cx.t(if phone { 19.0 } else { 22.0 }), Face::Medium, theme::INK),
        );
        let vr = Rect::new(
            tr.max.x + 6.0,
            r.min.y + 4.0,
            r.w() - title_w - 110.0,
            r.h() - 8.0,
        );
        value_block(cx, vr, &value);
        if key == "council" {
            // One seal per vote needed: gold where secured, dim where not yet.
            let secured = cx.world.votes(Stance::Supports);
            for k in 0..bb_sim::world::council::VOTES_NEEDED {
                let sc = Vec2::new(vr.min.x + 170.0 + k as f32 * 30.0, r.center().y);
                let face = if k < secured {
                    theme::POSITIVE.mix(theme::GOLD, 0.3)
                } else {
                    theme::PANEL_LO
                };
                ornament::wax_seal(
                    cx.list,
                    sc,
                    if phone { 9.0 } else { 11.0 },
                    face,
                    ornament::Sym::Check,
                );
            }
        }
        super::super::ornament::chevron_right(
            cx.list,
            Vec2::new(r.max.x - 22.0, r.center().y),
            16.0,
            theme::GOLD_LIGHT,
        );
    }

    // Right: the letter, and what to do with it.
    cx.panel(right);
    letter_panel(cx, right.inset(12.0), phone);
}

fn banner_content(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let portrait_r = if phone { r.h() * 0.34 } else { r.h() * 0.36 };
    let c = Vec2::new(r.min.x + portrait_r * 1.6, r.min.y + r.h() * 0.5);
    cx.portrait(EDRIC, c, portrait_r);
    let (tx, tw) = (r.min.x + portrait_r * 3.2 + 12.0, r.w() - portrait_r * 3.2 - 80.0);
    let name = cx.world.people[&EDRIC].name.clone();
    cx.label(
        Rect::new(tx, r.min.y + 14.0, tw, 30.0),
        &name,
        TextStyle::new(cx.t(if phone { 22.0 } else { 28.0 }), Face::Bold, theme::INK),
    );
    cx.label(
        Rect::new(tx, r.min.y + 48.0, tw, 22.0),
        data::role(EDRIC),
        TextStyle::new(cx.t(17.0), Face::Italic, theme::INK),
    );
    cx.label(
        Rect::new(tx, r.min.y + 74.0, tw, 22.0),
        data::MOTTO,
        TextStyle::new(cx.t(15.0), Face::Italic, theme::INK_MUTED),
    );
    // Heraldry, top right.
    let sh = Rect::new(r.max.x - 70.0, r.min.y + 10.0, 58.0, 74.0);
    ornament::heron_shield(cx.list, sh);
    ornament::oak_sprig(
        cx.list,
        Vec2::new(r.max.x - 14.0, r.max.y - 8.0),
        Vec2::new(-0.7, -0.7),
        90.0,
        0.2,
        0.9,
    );
}

fn heir_text() -> String {
    "Hugh Vale".to_string()
}

fn vote_text(cx: &Cx<'_>) -> String {
    let s = cx.world.votes(Stance::Supports);
    format!("{s} of {} votes", bb_sim::world::council::VOTES_NEEDED)
}

fn estates_text(cx: &Cx<'_>) -> String {
    format!(
        "{} holdings  |  {} gold a month",
        cx.world.income.len(),
        cx.world.monthly_income().whole_gold()
    )
}

/// Two-line value: a title line and a detail line, both kept inside the row.
fn value_block(cx: &mut Cx<'_>, r: Rect, s: &str) {
    let (a, b) = s
        .split_once('|')
        .map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))
        .unwrap_or((s.to_string(), String::new()));
    let l1 = TextStyle::new(cx.t(16.0), Face::Medium, theme::INK);
    if b.is_empty() {
        cx.label(r, &a, l1);
        return;
    }
    // Two lines kept together, centred in the row.
    let top = r.center().y - 22.0;
    cx.label(Rect::new(r.min.x, top, r.w(), 24.0), &a, l1);
    let l2 = TextStyle::new(cx.t(15.0), Face::Italic, theme::INK_MUTED);
    cx.label(Rect::new(r.min.x, top + 24.0, r.w(), 22.0), &b, l2);
}

fn letter_panel(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let offer = cx.world.offers.get(&item::YSABEL_LETTER).copied() == Some(EDRIC);
    let held = cx.world.holder.get(&item::YSABEL_LETTER).copied() == Some(EDRIC);
    let read = cx
        .world
        .known_to(EDRIC)
        .any(|e| matches!(e.kind, EventKind::LetterRead { by, .. } if by == EDRIC));
    let portrait_r = if phone { 26.0 } else { 34.0 };
    cx.portrait(
        YSABEL,
        Vec2::new(r.min.x + portrait_r + 4.0, r.min.y + portrait_r + 4.0),
        portrait_r,
    );
    let tx = r.min.x + portrait_r * 2.0 + 16.0;
    cx.label(
        Rect::new(tx, r.min.y + 4.0, r.w() - (tx - r.min.x), 28.0),
        "A Private Letter",
        TextStyle::new(cx.t(if phone { 20.0 } else { 24.0 }), Face::Bold, theme::INK),
    );
    cx.label(
        Rect::new(tx, r.min.y + 34.0, r.w() - (tx - r.min.x), 22.0),
        "From Lady Ysabel",
        TextStyle::new(cx.t(16.0), Face::Italic, theme::INK_MUTED),
    );
    let body_y = r.min.y + portrait_r * 2.0 + 16.0;
    let body = if offer {
        "A letter is waiting for you. Ysabel stands at your side."
    } else if held && !read {
        data::HEARTH_LINES[0]
    } else if held {
        "Brother, I found Father's toll ledger. Speak to the ferryman before the vote."
    } else {
        "No letter is waiting."
    };
    let st = TextStyle::new(cx.t(17.0), Face::Italic, theme::INK);
    let body_h = r.h() - (body_y - r.min.y) - 110.0;
    cx.paragraph(
        Rect::new(r.min.x, body_y, r.w(), body_h.max(40.0)),
        &format!("\u{201c}{body}\u{201d}"),
        st,
    );

    let by = r.max.y - 2.0 * 54.0 - 8.0;
    if offer {
        cx.button(
            "ov-open-letter",
            Rect::new(r.min.x, by, r.w(), 50.0),
            "Open the letter",
            Btn::tap(Tap::Push(Screen::Dialogue))
                .primary()
                .icon(Icon::Envelope),
        );
    } else if held && !read {
        let t = Tap::Seq(vec![
            Tap::Cmd(UiCommand::Act {
                actor: EDRIC,
                action: Action::ReadItem {
                    item: item::YSABEL_LETTER,
                },
            }),
            Tap::Replace(Screen::Journal),
        ]);
        cx.button(
            "ov-read-letter",
            Rect::new(r.min.x, by, r.w(), 50.0),
            "Read the letter",
            Btn::tap(t).primary().icon(Icon::Envelope),
        );
    } else if held {
        cx.button(
            "ov-reread",
            Rect::new(r.min.x, by, r.w(), 50.0),
            "Read it again",
            Btn::tap(Tap::Push(Screen::Journal)).icon(Icon::Envelope),
        );
    } else {
        cx.button(
            "ov-reread",
            Rect::new(r.min.x, by, r.w(), 50.0),
            "Open the Journal",
            Btn::tap(Tap::Push(Screen::Journal)).icon(Icon::Book),
        );
    }
    cx.button(
        "ov-council",
        Rect::new(r.min.x, by + 58.0, r.w(), 50.0),
        "View council",
        Btn::tap(Tap::Replace(Screen::Council)).icon(Icon::Rings),
    );
}

/// Where the vote stands, for the council rows.
pub fn stance_word(s: Stance) -> &'static str {
    match s {
        Stance::Supports => "Supports",
        Stance::Undecided => "Undecided",
        Stance::Opposes => "Opposes",
    }
}
