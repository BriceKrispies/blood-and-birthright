//! Dynasty: the living family, drawn as a tree with real connectors. Pan and zoom the tree; the selected
//! person's card offers the contextual actions.
use super::super::data::{self, TREE};
use super::super::draw::Rect;
use super::super::ornament;
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Tap};
use bb_sim::PersonId;
use bb_sim::ids::{item, person::*};
use glam::Vec2;

pub fn draw(cx: &mut Cx<'_>, content: Rect) {
    let phone = cx.layout == Layout::Phone;
    let (tree_r, card_r) = if phone {
        content.split_left(content.w() * 0.6)
    } else {
        content.split_left(content.w() * 0.64)
    };
    let card_r = card_r.inset(if phone { 4.0 } else { 6.0 });
    cx.panel(tree_r.inset(0.0));
    tree(cx, tree_r.inset(6.0), phone);
    cx.panel(card_r);
    card(cx, card_r.inset(if phone { 10.0 } else { 12.0 }), phone);
}

/// The selected person, or Ysabel if none.
fn selected(cx: &Cx<'_>) -> PersonId {
    cx.sel.person.unwrap_or(YSABEL)
}

/// Lays the tree out so that it fits its region at rest. The unit depends only on the region's size,
/// so zoom and pan stay consistent from frame to frame.
fn tree(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let rid = cx.region("dynasty-tree", r, true);
    let view = cx.view_id(rid);
    let unit = ((r.w() - 40.0) / 4.0)
        .min((r.h() - 70.0) / 3.6)
        .clamp(30.0, 130.0);
    let pr = (unit * 0.3).clamp(14.0, 40.0);
    let at = |p: PersonId| -> Option<Vec2> {
        TREE.iter()
            .find(|n| n.who == p)
            .map(|n| Vec2::new(r.w() * 0.5 - unit + n.at.x * unit, 24.0 + n.at.y * unit))
    };

    cx.list.push_clip(r);
    cx.list.push_xf(r.min + view.offset, view.scale);
    // Marriages: a rule between spouses with a ring at its midpoint.
    for &(a, b) in &data::SPOUSES {
        if let (Some(pa), Some(pb)) = (at(a), at(b)) {
            cx.list.stroke(&[pa, pb], 2.0, theme::GOLD, false);
            ornament::rings(cx.list, (pa + pb) * 0.5, 12.0, theme::GOLD_LIGHT);
        }
    }
    // Parent connectors: from the couple's midpoint, down to a bus, then to each child.
    let mut groups: Vec<(Vec2, Vec<PersonId>)> = Vec::new();
    for (p, c) in data::CHILDREN {
        let couple = data::SPOUSES
            .iter()
            .find(|(x, y)| *x == p || *y == p)
            .copied()
            .unwrap_or((p, p));
        if let (Some(a), Some(b)) = (at(couple.0), at(couple.1)) {
            let mid = (a + b) * 0.5;
            match groups.iter_mut().find(|(m, _)| (*m - mid).length() < 1.0) {
                Some(g) => g.1.push(c),
                None => groups.push((mid, vec![c])),
            }
        }
    }
    // Edric and Elinor's child is drawn from their midpoint too.
    if let (Some(a), Some(b)) = (at(EDRIC), at(ELINOR)) {
        groups.push(((a + b) * 0.5, vec![HUGH_VALE]));
    }
    for (mid, kids) in &groups {
        let kid_pos: Vec<Vec2> = kids.iter().filter_map(|k| at(*k)).collect();
        if kid_pos.is_empty() {
            continue;
        }
        let top = kid_pos.iter().map(|p| p.y).fold(f32::MAX, f32::min) - pr - 12.0;
        // The bus runs below the parents' name labels, and above the children.
        let bus_y = (mid.y + pr + 34.0).min(top - 8.0).max(mid.y);
        cx.list
            .stroke(&[*mid, Vec2::new(mid.x, bus_y)], 2.0, theme::GOLD, false);
        let xs: Vec<f32> = kid_pos
            .iter()
            .map(|p| p.x)
            .chain(std::iter::once(mid.x))
            .collect();
        let lo = xs.iter().copied().fold(f32::MAX, f32::min);
        let hi = xs.iter().copied().fold(f32::MIN, f32::max);
        if hi - lo > 0.5 {
            cx.list.stroke(
                &[Vec2::new(lo, bus_y), Vec2::new(hi, bus_y)],
                2.0,
                theme::GOLD,
                false,
            );
        }
        for p in kid_pos {
            cx.list.stroke(
                &[Vec2::new(p.x, bus_y), Vec2::new(p.x, top)],
                2.0,
                theme::GOLD,
                false,
            );
        }
    }
    cx.list.pop_xf();

    // The people: drawn in screen space, so names stay sharp at any zoom.
    let k = view.scale;
    let prs = pr * k.clamp(0.7, 1.6);
    let to_screen = |p: Vec2| r.min + view.offset + p * k;
    let sel = selected(cx);
    for n in TREE {
        let Some(local) = at(n.who) else { continue };
        let c = to_screen(local);
        if sel == n.who {
            cx.list.ring(c, prs + 6.0, 2.4, theme::FOCUS);
        }
        cx.portrait(n.who, c, prs);
        let name = name_of(cx, n.who);
        let lw = (unit * 1.1 * k.clamp(0.8, 1.3)).max(92.0);
        let style = TextStyle::new(cx.t(if phone { 14.0 } else { 16.0 }), Face::Medium, theme::INK)
            .align(Align::Center);
        cx.label(Rect::new(c.x - lw * 0.5, c.y + prs + 4.0, lw, 22.0), &name, style);
        if n.who == EDRIC {
            ribbon(cx, c + Vec2::new(0.0, prs + 32.0), "YOU", phone);
        }
        if n.who == HUGH_VALE {
            ribbon(cx, c + Vec2::new(0.0, prs + 32.0), "Heir", phone);
        }
        // A target of at least 48 dp on screen.
        cx.hit(
            &format!("node-{}", n.who.0),
            Rect::new(c.x - 30.0, c.y - 30.0, 60.0, 60.0),
            Tap::Person(n.who),
            true,
        );
    }
    cx.list.pop_clip();

    // Zoom buttons, for players without a wheel or pinch.
    let zr = Rect::new(r.max.x - 56.0, r.max.y - 112.0, 48.0, 48.0);
    cx.button(
        "zoom-in",
        zr,
        "+",
        Btn::tap(Tap::Zoom {
            region: rid,
            factor: 1.25,
        }),
    );
    cx.button(
        "zoom-out",
        Rect::new(zr.min.x, zr.max.y + 6.0, 48.0, 48.0),
        "-",
        Btn::tap(Tap::Zoom {
            region: rid,
            factor: 0.8,
        }),
    );
}

fn ribbon(cx: &mut Cx<'_>, c: Vec2, s: &str, phone: bool) {
    let w = if phone { 56.0 } else { 74.0 };
    let r = Rect::new(c.x - w * 0.5, c.y - 9.0, w, 18.0);
    ornament::pointed_plaque(cx.list, r, theme::GOLD, theme::GOLD_LIGHT);
    cx.label(
        r,
        s,
        TextStyle::new(12.0, Face::Bold, theme::INK_DARK).align(Align::Center),
    );
}

fn name_of(cx: &Cx<'_>, p: PersonId) -> String {
    let full = cx.world.people[&p].name.clone();
    let mut it = full.split_whitespace();
    match (it.next(), it.next()) {
        (Some(a), Some(b)) if a == "Lord" || a == "Lady" => format!("{a} {b}"),
        _ => full,
    }
}

fn card(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let p = selected(cx);
    let pr = if phone { 26.0 } else { 52.0 };
    let (c, tx, tw, al) = if phone {
        (
            Vec2::new(r.min.x + pr + 2.0, r.min.y + pr + 2.0),
            r.min.x + pr * 2.0 + 14.0,
            r.w() - pr * 2.0 - 14.0,
            Align::Left,
        )
    } else {
        (
            Vec2::new(r.center().x, r.min.y + pr + 10.0),
            r.min.x,
            r.w(),
            Align::Center,
        )
    };
    cx.portrait(p, c, pr);
    let ty = if phone { r.min.y } else { r.min.y + pr * 2.0 + 22.0 };
    let name = cx.world.people[&p].name.clone();
    cx.label(
        Rect::new(tx, ty, tw, 30.0),
        &name,
        TextStyle::new(cx.t(if phone { 18.0 } else { 24.0 }), Face::Bold, theme::INK).align(al),
    );
    let role = format!("{} | Age {}", data::role(p), age_of(cx, p));
    cx.label(
        Rect::new(tx, ty + 30.0, tw, 22.0),
        &role,
        TextStyle::new(cx.t(15.0), Face::Italic, theme::INK_MUTED).align(al),
    );
    let op = cx.world.people[&p].opinion;
    let oy = ty + 56.0;
    let heart_x = if phone { tx + 9.0 } else { r.center().x - 58.0 };
    ornament::heart(cx.list, Vec2::new(heart_x, oy + 11.0), 16.0, theme::RUST_LIGHT);
    let ox = if phone { tx + 24.0 } else { heart_x + 14.0 };
    cx.label(
        Rect::new(ox, oy, tw - 24.0, 22.0),
        &format!("Opinion {op:+}"),
        TextStyle::new(cx.t(16.0), Face::Medium, theme::INK).align(if phone {
            Align::Left
        } else {
            Align::Left
        }),
    );

    // Contextual actions. Only the letter is a real action so far.
    let bh = if phone { 48.0 } else { 54.0 };
    let by = r.max.y - (bh + 8.0) * 2.0;
    let letter_known = cx
        .world
        .known_to(EDRIC)
        .any(|e| matches!(e.kind, bb_sim::EventKind::ItemGiven { item: i, .. } if i == item::YSABEL_LETTER));
    if p == YSABEL && letter_known {
        cx.button(
            "dyn-letter",
            Rect::new(r.min.x, by, r.w(), bh),
            "Read her letter",
            Btn::tap(Tap::Replace(super::super::Screen::Journal)).icon(Icon::Envelope),
        );
    } else {
        cx.button(
            "dyn-letter",
            Rect::new(r.min.x, by, r.w(), bh),
            "Read her letter",
            Btn::tap(Tap::None).icon(Icon::Envelope).disabled(if p == YSABEL {
                "Her letter has not reached you yet."
            } else {
                "Only Ysabel has written to you."
            }),
        );
    }
    cx.button(
        "dyn-marry",
        Rect::new(r.min.x, by + bh + 8.0, r.w(), bh),
        "Arrange a marriage",
        Btn::tap(Tap::None)
            .icon(Icon::Rings)
            .disabled("Marriage talks are not in the campaign yet."),
    );
}

fn age_of(cx: &Cx<'_>, p: PersonId) -> i32 {
    cx.world.now.date().year - cx.world.people[&p].born
}
