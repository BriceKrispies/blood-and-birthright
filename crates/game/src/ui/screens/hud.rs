//! The street: the place name and compass, the date, the minimap, the interaction card, the election
//! tracker, the shortcuts, and the dialogue that opens from the card.
use super::super::data;
use super::super::draw::{Color, Rect};
use super::super::ornament::{self, Sym};
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Screen, Tap, UiCommand};
use super::common::date_text;
use bb_sim::Stance;
use bb_sim::action::{Action, Refusal};
use bb_sim::ids::{item, person::*};
use bb_sim::world::council::VOTES_NEEDED;
use glam::Vec2;

/// The offer waiting for the player, if any: the item and who holds it out (its holder).
pub fn pending_offer(cx: &Cx<'_>) -> Option<(bb_sim::ItemId, bb_sim::PersonId)> {
    cx.world
        .offers
        .iter()
        .find(|(_, to)| **to == EDRIC)
        .and_then(|(i, _)| cx.world.holder.get(i).map(|from| (*i, *from)))
}

/// Taking what is held out, as the card and the interact key both do.
pub fn take(item: bb_sim::ItemId, from: bb_sim::PersonId) -> UiCommand {
    UiCommand::Act {
        actor: EDRIC,
        action: Action::TakeOfferedItem { item, from },
    }
}

/// Everything on the street, drawn under any overlay.
pub fn draw(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let full = Rect::new(0.0, 0.0, cx.size.x, cx.size.y);
    let safe = Rect::new(
        cx.safe.left,
        cx.safe.top,
        full.w() - cx.safe.left - cx.safe.right,
        full.h() - cx.safe.top - cx.safe.bottom,
    );
    let _ = full;

    // Top strip: compass, place, date.
    let here = cx.world.locate(EDRIC).place();
    let place_name = data::place_name(here);
    let name_style = TextStyle::new(
        cx.t(if phone { 15.0 } else { 18.0 }),
        Face::Medium,
        theme::GOLD_LIGHT,
    )
    .align(Align::Center);
    let mid = safe.center().x;
    let name_w = if phone { 180.0 } else { 260.0 };
    let name_r = Rect::new(
        mid - name_w * 0.5,
        safe.min.y + 4.0,
        name_w,
        if phone { 22.0 } else { 26.0 },
    );
    cx.label(name_r, place_name, name_style);
    ornament::divider(
        cx.list,
        mid - name_w * 0.5,
        mid + name_w * 0.5,
        name_r.max.y + 2.0,
        theme::GOLD,
    );

    let date_style =
        TextStyle::new(cx.t(if phone { 14.0 } else { 17.0 }), Face::Medium, theme::INK).align(Align::Right);
    let date = date_text(cx);
    let dw = if phone { 160.0 } else { 240.0 };
    let date_r = Rect::new(
        safe.max.x - dw - if phone { 104.0 } else { 14.0 },
        safe.min.y + 8.0,
        dw,
        24.0,
    );
    cx.label(date_r, &date, date_style);

    // Identity and resources, top left.
    super::common::identity(cx, safe.min + Vec2::new(6.0, 4.0), phone);

    // Election tracker: seven shields. Tapping it opens the Council.
    election_tracker(cx, safe, phone);

    // Pause.
    let pr = if phone {
        Rect::new(safe.max.x - 96.0, safe.min.y + 2.0, 88.0, 48.0)
    } else {
        Rect::new(safe.max.x - 118.0, safe.min.y + 4.0, 110.0, 40.0)
    };
    cx.button("hud-menu", pr, "Menu", Btn::tap(Tap::Push(Screen::Pause)));

    // Minimap: upper left beneath the portrait on phones, bottom left on desktop.
    let mm = if phone { 52.0 } else { 88.0 };
    let mc = if phone {
        Vec2::new(safe.min.x + 14.0 + mm, safe.min.y + 96.0 + mm * 0.2)
    } else {
        Vec2::new(safe.min.x + mm + 26.0, safe.max.y - mm - 26.0)
    };
    minimap(cx, mc, mm);
    let mm_r = Rect::new(
        mc.x - mm - 4.0,
        mc.y - mm - 4.0,
        (mm + 4.0) * 2.0,
        (mm + 4.0) * 2.0,
    );
    cx.hit("minimap", mm_r, Tap::Push(Screen::Estates), true);

    // Interaction card: the person in reach and what they offer.
    if let Some((item_id, from)) = pending_offer(cx).filter(|(_, from)| cx.reach == Some(*from)) {
        let card_w = if phone { 300.0 } else { 330.0 };
        let card_h = if phone { 126.0 } else { 136.0 };
        let cx_mid = if phone {
            safe.max.x - card_w - 74.0
        } else {
            safe.max.x - card_w - 340.0
        };
        let _ = cx_mid;
        let r = Rect::new(cx_mid, safe.center().y - card_h * 0.5, card_w, card_h);
        cx.panel(r);
        let p = r.min + Vec2::new(40.0, 30.0);
        cx.portrait(from, p, 22.0);
        let name = cx.world.people[&from].name.clone();
        let name_r = Rect::new(r.min.x + 72.0, r.min.y + 10.0, card_w - 84.0, 26.0);
        cx.label(name_r, &name, TextStyle::new(cx.t(17.0), Face::Bold, theme::INK));
        let sub = format!(
            "{} | heart {:+}",
            data::role(from),
            cx.world.people[&from].opinion
        );
        let sub_r = Rect::new(r.min.x + 72.0, r.min.y + 36.0, card_w - 84.0, 22.0);
        cx.label(
            sub_r,
            &sub,
            TextStyle::new(cx.t(15.0), Face::Italic, theme::INK_MUTED),
        );
        let label = if item_id == item::YSABEL_LETTER {
            "Take the letter"
        } else {
            "Take it"
        };
        let _ = label;
        let br = Rect::new(r.min.x + 12.0, r.max.y - 56.0, card_w - 24.0, 48.0);
        cx.button(
            "interact",
            br,
            label,
            Btn::tap(Tap::Cmd(take(item_id, from)))
                .icon(Icon::Envelope)
                .primary(),
        );
    }

    // Shortcuts: management and Journal, bottom right.
    let sy = safe.max.y - if phone { 112.0 } else { 100.0 };
    let (sw, sh) = if phone { (160.0, 48.0) } else { (176.0, 40.0) };
    let sx = safe.max.x - sw - 8.0;
    let dyn_r = Rect::new(sx, sy, sw, sh);
    let jr = Rect::new(sx, sy + sh + 8.0, sw, sh);
    cx.button(
        "hud-dynasty",
        dyn_r,
        "Dynasty",
        Btn::tap(Tap::Push(Screen::Dynasty)).icon(Icon::Crown),
    );
    cx.button(
        "hud-journal",
        jr,
        "Journal",
        Btn::tap(Tap::Push(Screen::Journal)).icon(Icon::Book),
    );
}

fn election_tracker(cx: &mut Cx<'_>, safe: Rect, phone: bool) {
    let n = VOTES_NEEDED;
    let people: Vec<_> = cx.world.council.iter().collect();
    let w = if phone { 220.0 } else { 300.0 };
    let r = Rect::new(
        safe.max.x - w - if phone { 8.0 } else { 14.0 },
        safe.min.y + if phone { 56.0 } else { 40.0 },
        w,
        if phone { 48.0 } else { 74.0 },
    );
    cx.panel(r);
    let supports = cx.world.votes(Stance::Supports);
    let title_style = TextStyle::new(
        cx.t(if phone { 12.0 } else { 15.0 }),
        Face::Bold,
        theme::GOLD_LIGHT,
    );
    if !phone {
        cx.label(
            Rect::new(r.min.x + 10.0, r.min.y + 4.0, r.w() - 20.0, 20.0),
            "The Succession Vote",
            title_style,
        );
        let st = TextStyle::new(cx.t(14.0), Face::Italic, theme::INK);
        cx.label(
            Rect::new(r.min.x + 10.0, r.min.y + 24.0, r.w() - 20.0, 20.0),
            &format!("Secure {n} of {} votes", people.len()),
            st,
        );
    }
    let row_y = if phone { r.center().y } else { r.max.y - 18.0 };
    let gap = (r.w() - 20.0) / people.len().max(1) as f32;
    for (i, (_, stance)) in people.iter().enumerate() {
        let c = Vec2::new(r.min.x + 10.0 + gap * (i as f32 + 0.5), row_y);
        let s = if phone { 7.5 } else { 9.0 };
        let (face, sym) = match stance {
            Stance::Supports => (theme::WHEAT, Sym::Check),
            Stance::Undecided => (theme::GOLD_DARK, Sym::Question),
            Stance::Opposes => (theme::SEAL_RED, Sym::Cross),
        };
        ornament::wax_seal(cx.list, c, s, face, sym);
    }
    let _ = supports;
    cx.hit("vote-tracker", r, Tap::Push(Screen::Council), true);
}

/// The minimap, a parchment disc with the five holdings, the river and the bridge.
fn minimap(cx: &mut Cx<'_>, c: Vec2, r: f32) {
    cx.list.circle(c, r + 3.0, theme::GOLD);
    cx.list.circle(c, r + 1.0, theme::GOLD_DARK);
    cx.list.circle(c, r, theme::PARCHMENT);
    let p = |u: f32, v: f32| c + Vec2::new((u - 0.5) * 2.0 * r * 0.9, (v - 0.5) * 2.0 * r * 0.9);
    let river: Vec<Vec2> = [(0.0, 0.2), (0.3, 0.45), (0.5, 0.55), (0.8, 0.7), (1.0, 0.9)]
        .iter()
        .map(|&(u, v)| p(u, v))
        .collect();
    cx.list.stroke(&river, r * 0.16, theme::WATER, false);
    let road: Vec<Vec2> = [(0.1, 0.9), (0.4, 0.6), (0.7, 0.4), (0.9, 0.1)]
        .iter()
        .map(|&(u, v)| p(u, v))
        .collect();
    cx.list.stroke(&road, r * 0.04, theme::RUST.alpha(0.6), false);
    for pl in data::HOLDINGS {
        let v = data::place_at(pl);
        let at = p(v.x, v.y);
        cx.list.circle(at, r * 0.07, theme::INK_DARK);
    }
    let me = p(0.5, 0.52);
    cx.list.circle(me, r * 0.09, theme::SEAL_RED);
    let _ = Color::NONE;
}

/// The dialogue with Ysabel: her line and the choices, each a real action or a way out.
pub fn dialogue(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let full = Rect::new(0.0, 0.0, cx.size.x, cx.size.y);
    let safe = Rect::new(
        cx.safe.left,
        cx.safe.top,
        full.w() - cx.safe.left - cx.safe.right,
        full.h() - cx.safe.top - cx.safe.bottom,
    );
    let h = if phone {
        (safe.h() * 0.62).min(260.0)
    } else {
        300.0
    };
    let r = Rect::new(safe.min.x + 10.0, safe.max.y - h - 10.0, safe.w() - 20.0, h);
    cx.list.rect(full, theme::BACKDROP.alpha(0.35));
    cx.panel(r);
    let inner = r.inset(14.0);
    let (left, right) = inner.split_left(inner.w() * if phone { 0.5 } else { 0.5 });
    let speaker = pending_offer(cx).map(|(_, f)| f).unwrap_or(YSABEL);
    cx.portrait(speaker, Vec2::new(left.min.x + 46.0, left.min.y + 46.0), 40.0);
    cx.label(
        Rect::new(left.min.x + 96.0, left.min.y + 22.0, left.w() - 100.0, 24.0),
        &cx.world.people[&speaker].name.clone(),
        TextStyle::new(cx.t(18.0), Face::Bold, theme::INK),
    );
    cx.label(
        Rect::new(left.min.x + 96.0, left.min.y + 48.0, left.w() - 100.0, 20.0),
        data::role(speaker),
        TextStyle::new(cx.t(15.0), Face::Italic, theme::INK_MUTED),
    );
    let line = data::HEARTH_LINES[0];
    let st = TextStyle::new(cx.t(17.0), Face::Italic, theme::INK);
    cx.paragraph(
        Rect::new(left.min.x, left.min.y + 96.0, left.w(), left.h() - 96.0),
        &format!("\u{201c}{line}\u{201d}"),
        st,
    );

    // Choices on the right, each a real action.
    let offer = pending_offer(cx);
    let bh = if phone { 50.0 } else { 54.0 };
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
            let r1 = Rect::new(right.min.x, y, right.w(), bh);
            cx.button("dlg-take", r1, label, b);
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
        Stance::Supports => theme::WHEAT,
        Stance::Undecided => theme::GOLD_DARK,
        Stance::Opposes => theme::SEAL_RED,
    }
}
