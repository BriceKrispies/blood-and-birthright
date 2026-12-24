//! Council: seven electors around a carved heron table. Seal shapes and colours show where each stands.
//! The selected person's card shows office, relationship, demand and actions.
use super::super::data;
use super::super::draw::Rect;
use super::super::ornament::{self, Sym};
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Tap};
use super::hud::stance_colour;
use bb_sim::world::council::VOTES_NEEDED;
use bb_sim::{EventKind, PersonId, Stance};
use glam::Vec2;

pub fn draw(cx: &mut Cx<'_>, content: Rect) {
    let phone = cx.layout == Layout::Phone;
    let (table_r, card_r) = if phone {
        content.split_left(content.w() * 0.56)
    } else {
        content.split_left(content.w() * 0.62)
    };
    let card_r = card_r.inset(if phone { 4.0 } else { 6.0 });
    cx.panel(table_r);
    let table_r = table_r.inset(6.0);
    header(cx, table_r, phone);
    seats(cx, table_r, phone);
    cx.panel(card_r);
    card(cx, card_r.inset(12.0), phone);
}

fn header(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let supports = cx.world.votes(Stance::Supports);
    let title = "The Succession Vote";
    cx.title(
        Rect::new(r.min.x, r.min.y + 4.0, r.w(), 30.0),
        title,
        if phone { 20.0 } else { 26.0 },
        Face::Bold,
    );
    let sub = format!("{supports} of {VOTES_NEEDED} votes secured");
    cx.label(
        Rect::new(r.min.x, r.min.y + if phone { 30.0 } else { 36.0 }, r.w(), 22.0),
        &sub,
        TextStyle::new(cx.t(16.0), Face::Italic, theme::INK).align(Align::Center),
    );
}

fn seats(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    // The seats sit on an ellipse below the heading, with room for the names.
    // Clear of the heading and its subtitle, so the top seat's name does not touch them.
    let top = r.min.y + 70.0;
    let c = Vec2::new(r.center().x, top + (r.max.y - top) * 0.5);
    let rx = (r.w() * 0.5 - 66.0).max(60.0);
    let ry = ((r.max.y - top) * 0.5 - 44.0).max(40.0);
    // The table: a dark ring of carved wood, a gold rim and the heron.
    let tr = rx.min(ry) * 0.62;
    // On phone the rows of seats take the whole height, so the table is left out.
    if !phone {
        cx.list.circle(c, tr + 10.0, theme::GOLD_DARK);
        cx.list.circle(c, tr + 6.0, theme::RUST.mix(theme::INK_DARK, 0.4));
        cx.list.circle(c, tr, theme::INK_DARK.mix(theme::RUST, 0.25));
        cx.list.ring(c, tr - 4.0, 1.2, theme::GOLD);
        ornament::wax_seal(
            cx.list,
            c - Vec2::new(0.0, tr * 0.12),
            tr * 0.36,
            theme::RUST,
            Sym::Heron,
        );
    }

    let people: Vec<(PersonId, Stance)> = cx.world.council.iter().map(|(p, s)| (*p, *s)).collect();
    let n = people.len().max(1);
    let selected = cx.sel.person;
    for (i, (who, stance)) in people.iter().enumerate() {
        let p = if phone {
            // Narrow screens: rows of four, so no two names share a line of sight.
            let col = (i % 4) as f32 - 1.5;
            let row = (i / 4) as f32;
            let x = r.center().x + col * (r.w() / 4.0).min(128.0);
            let y = if row < 0.5 { r.min.y + 96.0 } else { r.max.y - 62.0 };
            Vec2::new(x, y)
        } else {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / n as f32;
            c + Vec2::new(a.cos() * rx, a.sin() * ry)
        };
        let pr = if phone { 22.0 } else { 30.0 };
        let is_sel = selected == Some(*who);
        if is_sel {
            cx.list.ring(p, pr + 8.0, 2.4, theme::FOCUS);
        }
        cx.list.circle(p, pr + 3.0, stance_colour(*stance));
        cx.portrait(*who, p, pr);
        let seal_c = p + Vec2::new(pr * 0.78, pr * 0.78);
        let (face, sym) = match stance {
            Stance::Supports => (theme::WHEAT, Sym::Check),
            Stance::Undecided => (theme::GOLD_DARK, Sym::Question),
            Stance::Opposes => (theme::SEAL_RED, Sym::Cross),
        };
        ornament::wax_seal(cx.list, seal_c, pr * 0.36, face, sym);
        let name = short_name(cx, *who);
        let lw = if phone { 132.0 } else { 156.0 };
        let ls = TextStyle::new(cx.t(if phone { 14.0 } else { 16.0 }), Face::Medium, theme::INK)
            .align(Align::Center);
        cx.label(Rect::new(p.x - lw * 0.5, p.y + pr + 6.0, lw, 22.0), &name, ls);
        let hit = Rect::new(p.x - lw * 0.5, p.y - pr - 6.0, lw, pr * 2.0 + 56.0);
        cx.hit(&format!("seat-{}", who.0), hit, Tap::Person(*who), true);
    }
}

fn short_name(cx: &Cx<'_>, p: PersonId) -> String {
    let full = cx.world.people[&p].name.clone();
    let mut it = full.split_whitespace();
    match (it.next(), it.next()) {
        (Some(a), Some(b)) if a == "Lord" || a == "Lady" || a == "Bishop" || a == "Sir" => format!("{a} {b}"),
        _ => full,
    }
}

fn card(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let p = cx
        .sel
        .person
        .filter(|p| cx.world.council.contains_key(p))
        .unwrap_or(bb_sim::ids::person::YSABEL);
    let stance = cx.world.council.get(&p).copied().unwrap_or(Stance::Undecided);
    let bh = if phone { 46.0 } else { 54.0 };
    let gap = 8.0;
    // Header: portrait, then the name, office and age beside it.
    let pr = if phone { 26.0 } else { 46.0 };
    let c = Vec2::new(r.min.x + pr + 2.0, r.min.y + pr + 2.0);
    cx.portrait(p, c, pr);
    let tx = r.min.x + pr * 2.0 + 14.0;
    let tw = r.w() - (tx - r.min.x);
    let ns = if phone { 17.0 } else { 24.0 };
    let name = cx.world.people[&p].name.clone();
    cx.label(
        Rect::new(tx, r.min.y, tw, 26.0),
        &name,
        TextStyle::new(cx.t(ns), Face::Bold, theme::INK),
    );
    let role = format!(
        "{}  |  Age {}",
        data::role(p),
        cx.world.now.date().year - cx.world.people[&p].born
    );
    cx.label(
        Rect::new(tx, r.min.y + 26.0, tw, 20.0),
        &role,
        TextStyle::new(cx.t(14.0), Face::Italic, theme::INK_MUTED),
    );
    let op = cx.world.people[&p].opinion;
    ornament::heart(
        cx.list,
        Vec2::new(tx + 8.0, r.min.y + 58.0),
        13.0,
        theme::RUST_LIGHT,
    );
    cx.label(
        Rect::new(tx + 20.0, r.min.y + 48.0, tw - 20.0, 22.0),
        &format!("Opinion {op:+}"),
        TextStyle::new(cx.t(15.0), Face::Medium, theme::INK),
    );

    // Where they stand, with a seal.
    let sy = r.min.y + pr * 2.0 + 12.0;
    let (face, sym, word) = match stance {
        Stance::Supports => (theme::WHEAT, Sym::Check, "Supports your claim"),
        Stance::Undecided => (theme::GOLD_DARK, Sym::Question, "Undecided"),
        Stance::Opposes => (theme::SEAL_RED, Sym::Cross, "Opposes your claim"),
    };
    ornament::wax_seal(cx.list, Vec2::new(r.min.x + 12.0, sy + 12.0), 11.0, face, sym);
    cx.label(
        Rect::new(r.min.x + 30.0, sy, r.w() - 30.0, 24.0),
        word,
        TextStyle::new(
            cx.t(16.0),
            Face::Medium,
            stance_colour(stance).mix(theme::INK, 0.4),
        ),
    );

    // The demand, from what was recorded. Wrapped into the space above the actions.
    let by = r.max.y - (bh + gap) * 2.0;
    let dy = sy + 30.0;
    let demand = cx
        .world
        .history
        .iter()
        .rev()
        .any(|e| matches!(e.kind, EventKind::DemandMade { by } if by == p));
    let text = if demand {
        "He named a price for his vote. It is a request, not an agreement."
    } else {
        "No demand has been made."
    };
    let room = (by - dy - 6.0).max(0.0);
    if room > 16.0 {
        cx.paragraph(
            Rect::new(r.min.x, dy, r.w(), room),
            text,
            TextStyle::new(cx.t(15.0), Face::Italic, theme::INK),
        );
    }

    // Actions. Only what the campaign can do is enabled.
    cx.button(
        "council-promise",
        Rect::new(r.min.x, by, r.w(), bh),
        "Promise river tolls",
        Btn::tap(Tap::None)
            .icon(Icon::Waves)
            .disabled("No promise can be made in the campaign yet."),
    );
    cx.button(
        "council-audience",
        Rect::new(r.min.x, by + bh + gap, r.w(), bh),
        "Request an audience",
        Btn::tap(Tap::None)
            .icon(Icon::Crown)
            .disabled("Audiences are not in the campaign yet."),
    );
}
