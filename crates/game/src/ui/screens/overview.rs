//! Overview: the head of the house, its heir, the vote, the estates, and the letter in the right panel.
use super::super::data;
use super::super::draw::{Color, Rect};
use super::super::ornament::{self, Sym};
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Screen, Tap, UiCommand};
use super::{affairs, common};
use bb_sim::action::Action;
use bb_sim::ids::{item, person::*};
use bb_sim::{EventKind, Stance};
use glam::Vec2;

pub fn draw(cx: &mut Cx<'_>, content: Rect) {
    let phone = cx.layout == Layout::Phone;
    let gap = if phone { 6.0 } else { 12.0 };
    let left_w = content.w() * if phone { 0.6 } else { 0.685 } - gap * 0.5;
    let (left, rest) = content.split_left(left_w);
    let right = rest.split_left(gap).1;

    // Left: a banner with the head of the house, then three rows.
    cx.panel(left);
    let inner = left.inset(5.0);
    let row_h = (inner.h() * if phone { 0.205 } else { 0.165 }).max(52.0);
    let (banner, rows) = inner.split_top(inner.h() - row_h * 3.0);
    banner_content(cx, banner, phone);
    for (i, (title, screen, key)) in [
        ("Dynasty", Screen::Dynasty, "dyn"),
        ("Council", Screen::Council, "council"),
        ("Estates", Screen::Estates, "estates"),
    ]
    .into_iter()
    .enumerate()
    {
        let r = Rect::new(rows.min.x, rows.min.y + i as f32 * row_h, rows.w(), row_h);
        row(cx, r, title, screen, key, phone);
    }

    // Right: the letter, and what to do with it.
    cx.panel(right);
    let right = right.inset(if phone { 9.0 } else { 12.0 });
    if cx.world.player == HUGH_VALE {
        bridge_panel(cx, right, phone);
    } else {
        letter_panel(cx, right, phone);
    }
}

/// One navigating row: picture, title, divider, live facts and an arrow.
fn row(cx: &mut Cx<'_>, r: Rect, title: &str, screen: Screen, key: &str, phone: bool) {
    cx.list.stroke(
        &[Vec2::new(r.min.x, r.min.y), Vec2::new(r.max.x, r.min.y)],
        1.2,
        theme::GOLD,
        false,
    );
    cx.hot(key, r);
    let h = r.h() - 8.0;
    let pic_w = if phone { 56.0 } else { (h * 2.6).min(r.w() * 0.25) };
    let pic = Rect::new(r.min.x + 8.0, r.min.y + 4.0, pic_w, h);
    match screen {
        Screen::Dynasty => {
            let pr = (h * 0.5 - 3.0).min(pic_w * 0.5);
            if !phone {
                ornament::oak_sprig(
                    cx.list,
                    Vec2::new(pic.min.x + 2.0, pic.max.y),
                    Vec2::new(0.45, -1.0),
                    h,
                    -0.12,
                    1.0,
                );
            }
            // The next generation: the heir while Edric lives, afterwards the mother who is left.
            let shown = if cx.world.player == HUGH_VALE {
                ELINOR
            } else {
                HUGH_VALE
            };
            cx.portrait(
                shown,
                Vec2::new(pic.center().x + if phone { 0.0 } else { 14.0 }, pic.center().y),
                pr,
            );
        }
        Screen::Council => {
            let c = pic.center();
            let tr = (h * 0.5).min(pic_w * 0.4);
            for dx in [-1.0f32, 1.0] {
                let chair = Rect::new(
                    c.x + dx * tr * 1.35 - tr * 0.22,
                    c.y - tr * 0.6,
                    tr * 0.44,
                    tr * 1.3,
                );
                cx.list.rect(chair, Color::hex(0x6e2a22));
                ornament::gold_frame(cx.list, chair, 3.0, theme::GOLD_DARK);
            }
            ornament::council_table(cx.list, c, tr);
        }
        _ => ornament::keep_view(cx.list, pic),
    }
    let tx = pic.max.x + if phone { 8.0 } else { 22.0 };
    let title_w = cx.t(if phone { 86.0 } else { 130.0 });
    cx.label(
        Rect::new(tx, r.min.y, title_w, r.h()),
        title,
        TextStyle::new(cx.t(if phone { 19.0 } else { 27.0 }), Face::Medium, theme::IVORY),
    );
    let div = tx + title_w + 6.0;
    cx.list.stroke(
        &[Vec2::new(div, r.min.y + 12.0), Vec2::new(div, r.max.y - 12.0)],
        1.0,
        theme::GOLD,
        false,
    );
    let vx = div + if phone { 8.0 } else { 20.0 };
    let vw = r.max.x - 28.0 - vx;
    let l1 = TextStyle::new(cx.t(if phone { 16.0 } else { 19.0 }), Face::Medium, theme::IVORY);
    let l2 = TextStyle::new(cx.t(if phone { 16.0 } else { 16.0 }), Face::Italic, theme::IVORY);
    let lh1 = cx.t(if phone { 19.0 } else { 25.0 });
    let lh2 = cx.t(if phone { 18.0 } else { 21.0 });
    let top = r.center().y - (lh1 + lh2) * 0.5;
    let (a, b) = (Rect::new(vx, top, vw, lh1), Rect::new(vx, top + lh1, vw, lh2));
    match screen {
        Screen::Dynasty => {
            if cx.world.player == EDRIC && cx.world.people[&HUGH_VALE].alive {
                cx.label(a, &cx.world.people[&HUGH_VALE].name.clone(), l1);
                let ribbon = Rect::new(vx + 4.0, b.min.y + 1.0, cx.t(86.0), lh2);
                ornament::pointed_plaque(cx.list, ribbon, theme::PLAQUE, theme::GOLD_LIGHT);
                cx.label(
                    ribbon,
                    "Heir",
                    TextStyle::new(cx.t(16.0), Face::Italic, theme::INK_DARK).align(Align::Center),
                );
            } else {
                cx.label(Rect::new(vx, r.min.y, vw, r.h()), "The family tree", l1);
            }
        }
        Screen::Council => {
            let (secured, needed) = common::vote_summary(cx);
            let seals_w = needed as f32 * cx.t(if phone { 0.0 } else { 34.0 });
            let tw = (vw - seals_w).max(60.0);
            let what = if cx.world.player == HUGH_VALE {
                "The council of 1462"
            } else {
                "Succession vote"
            };
            cx.label(Rect::new(a.min.x, a.min.y, tw, a.h()), what, l1);
            cx.label(
                Rect::new(b.min.x, b.min.y, tw, b.h()),
                &match (cx.world.warden, phone) {
                    _ if cx.world.player == HUGH_VALE => match super::council::named(cx.world) {
                        Some(w) => format!("{} was named Warden", common::short_name(cx, w)),
                        None => "No Warden was named".to_string(),
                    },
                    (Some(w), _) => format!("{} is Warden", common::short_name(cx, w)),
                    // The seals beside the words are the votes: each one counted, and the rest still wanted.
                    (None, true) => format!("{secured} of {needed} needed for Edric"),
                    (None, false) => {
                        let d = cx.world.vote_at.date();
                        format!(
                            "{secured} of {needed} needed for Edric  \u{2022}  sits {} {}",
                            d.day,
                            bb_sim::calendar::MONTHS[(d.month - 1) as usize]
                        )
                    }
                },
                l2,
            );
            if !phone {
                for k in 0..needed {
                    let c = Vec2::new(vx + tw + 16.0 + k as f32 * cx.t(34.0), r.center().y);
                    if k < secured {
                        ornament::wax_seal(
                            cx.list,
                            c,
                            13.0,
                            super::hud::stance_colour(Stance::Supports),
                            Sym::Check,
                        );
                    } else {
                        cx.list.ring(c, 11.0, 2.0, theme::GOLD);
                    }
                }
            }
        }
        _ => {
            let n = cx.world.owner.values().filter(|p| **p == cx.world.player).count();
            cx.label(a, &format!("{n} holdings"), l1);
            let m = b.center().y;
            ornament::coin(cx.list, Vec2::new(vx + 8.0, m), 8.0);
            cx.label(
                Rect::new(vx + 20.0, b.min.y, vw - 20.0, b.h()),
                &format!("+{} per month", cx.world.monthly_takings().words()),
                l2,
            );
        }
    }
    ornament::chevron_right(
        cx.list,
        Vec2::new(r.max.x - 18.0, r.center().y),
        18.0,
        theme::GOLD_LIGHT,
    );
    cx.hit(key, r, Tap::Replace(screen), true);
}

/// The head of the house over the town, with the shield, name and motto.
fn banner_content(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let view = Rect::new(r.min.x, r.min.y, r.w() * 0.56, r.h());
    ornament::town_view(cx.list, view);
    // The view melts into the cloth.
    let fade = Rect::new(
        view.max.x - view.w() * 0.28,
        view.min.y,
        view.w() * 0.28 + 1.0,
        view.h(),
    );
    let solid = theme::PANEL;
    let none = solid.alpha(0.0);
    cx.list.rect_gradient(fade, none, solid, solid, none);
    let who = cx.world.player;
    let pr = (r.h() * 0.4).min(view.w() * 0.3);
    cx.portrait(
        who,
        Vec2::new(view.min.x + pr + view.w() * 0.08, view.max.y - pr - 6.0),
        pr,
    );

    let col = Rect::new(view.max.x, r.min.y, r.max.x - view.max.x, r.h());
    let mid = col.center().x;
    let name_h = cx.t(if phone { 24.0 } else { 40.0 });
    let sub_h = cx.t(if phone { 18.0 } else { 24.0 });
    let lines = name_h + sub_h * 2.0 + 8.0;
    let sh_h = (col.h() - lines - 12.0).min(if phone { 46.0 } else { 108.0 });
    let mut y = col.min.y + ((col.h() - lines - sh_h.max(0.0) - 4.0) * 0.5).max(2.0);
    if sh_h > 24.0 {
        let sw = sh_h * 0.8;
        ornament::heron_shield(cx.list, Rect::new(mid - sw * 0.5, y, sw, sh_h));
        y += sh_h + 4.0;
    }
    if !phone {
        for side in [-1.0f32, 1.0] {
            let at = Vec2::new(mid + side * (col.w() * 0.5 - 14.0), col.min.y + 12.0);
            ornament::oak_sprig(cx.list, at, Vec2::new(-side * 0.35, 1.0), 74.0, side * 0.18, 1.0);
        }
    }
    let name = cx.world.people[&who].name.clone();
    let center = |size: f32, face: Face, color| TextStyle::new(size, face, color).align(Align::Center);
    cx.label(
        Rect::new(col.min.x, y, col.w(), name_h),
        &name,
        center(cx.t(if phone { 19.0 } else { 32.0 }), Face::Medium, theme::IVORY),
    );
    y += name_h + 3.0;
    ornament::divider(cx.list, mid - col.w() * 0.4, mid + col.w() * 0.4, y, theme::GOLD);
    y += 5.0;
    cx.label(
        Rect::new(col.min.x, y, col.w(), sub_h),
        data::role(who, who),
        center(cx.t(if phone { 16.0 } else { 19.0 }), Face::Italic, theme::IVORY),
    );
    cx.label(
        Rect::new(col.min.x, y + sub_h, col.w(), sub_h),
        data::MOTTO,
        center(
            cx.t(if phone { 16.0 } else { 17.0 }),
            Face::Italic,
            theme::INK_MUTED,
        ),
    );
}

fn letter_panel(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let offer = cx.world.offers.get(&item::YSABEL_LETTER).copied() == Some(cx.world.player);
    let held = cx.world.holder.get(&item::YSABEL_LETTER).copied() == Some(cx.world.player);
    let me = cx.world.player;
    let read = cx
        .world
        .knows(me, |k| matches!(k, EventKind::LetterRead { by, .. } if *by == me));
    let bh = if phone { 48.0 } else { 54.0 };
    let by = r.max.y - 2.0 * bh - 6.0;
    let mut y = r.min.y;
    // The picture of the desk, where there is height for it.
    if !phone && r.h() > 420.0 {
        let pic = Rect::new(r.min.x - 4.0, y - 4.0, r.w() + 8.0, r.h() * 0.34);
        ornament::letter_desk(cx.list, pic, !read);
        let none = theme::PANEL.alpha(0.0);
        cx.list.rect_gradient(
            Rect::new(pic.min.x, pic.max.y - 28.0, pic.w(), 29.0),
            none,
            none,
            theme::PANEL,
            theme::PANEL,
        );
        y = pic.max.y + 6.0;
    }
    let pr = if phone { 22.0 } else { 38.0 };
    cx.portrait(YSABEL, Vec2::new(r.min.x + pr + 4.0, y + pr + 4.0), pr);
    let tx = r.min.x + pr * 2.0 + 18.0;
    let tw = r.max.x - tx;
    let center = |size: f32, face: Face| TextStyle::new(size, face, theme::IVORY).align(Align::Center);
    let th = cx.t(if phone { 22.0 } else { 34.0 });
    let ty = y + pr + 4.0 - (th + cx.t(20.0)) * 0.5;
    cx.label(
        Rect::new(tx, ty, tw, th),
        "A Private Letter",
        center(cx.t(if phone { 18.0 } else { 26.0 }), Face::Medium),
    );
    cx.label(
        Rect::new(tx, ty + th, tw, cx.t(20.0)),
        "From Lady Ysabel",
        center(cx.t(if phone { 16.0 } else { 18.0 }), Face::Italic),
    );
    y += pr * 2.0 + 14.0;
    if !phone {
        ornament::divider(cx.list, r.min.x + r.w() * 0.3, r.max.x, y - 2.0, theme::GOLD);
        y += 8.0;
    }
    let body = if offer {
        "Ysabel holds a sealed letter out to you."
    } else if held && !read {
        let promised = cx
            .world
            .promises
            .values()
            .any(|p| p.term == bb_sim::world::promises::Term::RestoreTolls);
        if promised {
            "Ysabel's letter lies unread."
        } else {
            data::HEARTH_LINES[0]
        }
    } else if held {
        "I found Father's toll ledger. Beran signed every page."
    } else {
        "No letter is waiting."
    };
    let quoted = if held {
        format!("\u{201c}{body}\u{201d}")
    } else {
        body.to_string()
    };
    let mut st = TextStyle::new(cx.t(if phone { 16.0 } else { 18.0 }), Face::Italic, theme::IVORY);
    let room = (by - y - 6.0).max(0.0);
    while cx.layout(&quoted, &st, Some(r.w())).height > room && st.size > 14.0 {
        st.size -= 0.5;
    }
    if cx.layout(&quoted, &st, Some(r.w())).height <= room + 2.0 {
        cx.paragraph(Rect::new(r.min.x, y, r.w(), room), &quoted, st);
    }

    let first = Rect::new(r.min.x, by, r.w(), bh);
    if offer {
        cx.button(
            "ov-open-letter",
            first,
            "Open the letter",
            Btn::tap(Tap::Push(Screen::Dialogue)).icon(Icon::Envelope),
        );
    } else if held && !read {
        let t = Tap::Seq(vec![
            Tap::Cmd(UiCommand::Act {
                actor: cx.world.player,
                action: Action::ReadItem {
                    item: item::YSABEL_LETTER,
                },
            }),
            Tap::Replace(Screen::Journal),
        ]);
        cx.button(
            "ov-read-letter",
            first,
            "Read the letter",
            Btn::tap(t).icon(Icon::Envelope),
        );
    } else if held {
        cx.button(
            "ov-reread",
            first,
            "Read it again",
            Btn::tap(Tap::Push(Screen::Journal)).icon(Icon::Envelope),
        );
    } else {
        cx.button(
            "ov-reread",
            first,
            "Open the Journal",
            Btn::tap(Tap::Push(Screen::Journal)).icon(Icon::Journal),
        );
    }
    cx.button(
        "ov-council",
        Rect::new(r.min.x, by + bh + 6.0, r.w(), bh),
        "View council",
        Btn::tap(Tap::Replace(Screen::Council)).icon(Icon::Rings),
    );
}

/// The heir's pressing business in place of his father's letter.
fn bridge_panel(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let bh = if phone { 48.0 } else { 54.0 };
    let by = r.max.y - 2.0 * bh - 6.0;
    let pr = if phone { 22.0 } else { 56.0 };
    let c = Vec2::new(r.center().x, r.min.y + pr + 4.0);
    cx.portrait(PIERS, c, pr);
    let mut y = c.y + pr + 6.0;
    let title = TextStyle::new(cx.t(if phone { 18.0 } else { 26.0 }), Face::Medium, theme::IVORY)
        .align(Align::Center);
    cx.label(
        Rect::new(r.min.x, y, r.w(), title.size * 1.25),
        "The bridge claim",
        title,
    );
    y += title.size * 1.25 + 4.0;
    ornament::divider(cx.list, r.min.x + 10.0, r.max.x - 10.0, y, theme::GOLD);
    y += 6.0;
    let body = match cx.world.ending {
        Some(_) => "The bridge is settled.",
        None => "Holt & Sons claim Heron Bridge.",
    };
    let mut st = TextStyle::new(cx.t(if phone { 16.0 } else { 18.0 }), Face::Italic, theme::IVORY)
        .align(Align::Center);
    let room = (by - y - 4.0).max(0.0);
    while cx.layout(body, &st, Some(r.w())).height > room && st.size > 14.0 {
        st.size -= 0.5;
    }
    if cx.layout(body, &st, Some(r.w())).height <= room + 2.0 {
        cx.paragraph(Rect::new(r.min.x, y, r.w(), room), body, st);
    }
    let claim = Tap::Seq(vec![Tap::Push(Screen::Affairs), Tap::Section(affairs::BRIDGE)]);
    cx.button(
        "ov-bridge",
        Rect::new(r.min.x, by, r.w(), bh),
        "Open the bridge account",
        Btn::tap(claim).icon(Icon::Waves),
    );
    cx.button(
        "ov-council",
        Rect::new(r.min.x, by + bh + 6.0, r.w(), bh),
        "The council of 1462",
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
