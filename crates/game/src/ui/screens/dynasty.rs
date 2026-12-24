//! Dynasty: the living family, drawn as a tree with real connectors. Pan and zoom the tree; the selected
//! person's card offers the contextual actions.
use super::super::Screen;
use super::super::data::{self, TREE};
use super::super::draw::Rect;
use super::super::ornament::{self, Sym};
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Tap};
use super::affairs;
use super::common::{self, short_name};
use super::hud::stance_colour;
use super::people;
use bb_sim::ids::{item, person::*};
use bb_sim::{EventKind, PersonId, Stance};
use glam::Vec2;

pub fn draw(cx: &mut Cx<'_>, content: Rect) {
    let phone = cx.layout == Layout::Phone;
    let gap = if phone { 6.0 } else { 12.0 };
    let (tree_r, rest) = content.split_left(content.w() * if phone { 0.6 } else { 0.685 } - gap * 0.5);
    let card_r = rest.split_left(gap).1;
    cx.panel(tree_r);
    let inner = tree_r.inset(6.0);
    if !phone {
        let s = (inner.h() * 0.34).min(inner.w() * 0.17);
        for (c, d) in [
            (inner.min, Vec2::new(1.0, 1.0)),
            (Vec2::new(inner.max.x, inner.min.y), Vec2::new(-1.0, 1.0)),
            (inner.max, Vec2::new(-1.0, -1.0)),
            (Vec2::new(inner.min.x, inner.max.y), Vec2::new(1.0, -1.0)),
        ] {
            ornament::corner_foliage(cx.list, c + d * 4.0, d, s);
        }
    }
    // With large lettering on a phone the family needs the whole panel; their names say whose it is.
    let head_h = if phone && cx.t(1.0) > 1.15 {
        0.0
    } else {
        heading(cx, inner, phone)
    };
    tree(cx, inner.split_top(head_h).1, phone);
    cx.panel(card_r);
    card(
        cx,
        card_r.inset(if phone { 9.0 } else { 6.0 }),
        phone && card_r.h() < 420.0,
    );
}

/// The house's shield, name and motto. Returns the height taken.
fn heading(cx: &mut Cx<'_>, r: Rect, phone: bool) -> f32 {
    let title = TextStyle::new(cx.t(if phone { 20.0 } else { 36.0 }), Face::Medium, theme::IVORY);
    let motto = TextStyle::new(cx.t(if phone { 16.0 } else { 17.0 }), Face::Italic, theme::IVORY);
    let tw = cx.text.measure("House Vale", &title, None).x;
    let mw = cx.text.measure(data::MOTTO, &motto, None).x;
    let h = title.size * 1.25 + if phone { 0.0 } else { motto.size * 1.3 };
    let sh_h = if phone { h + 8.0 } else { h + 12.0 };
    let sw = sh_h * 0.8;
    let total = sw + 16.0 + tw.max(if phone { 0.0 } else { mw });
    let x = r.center().x - total * 0.5;
    let y = r.min.y + if phone { 4.0 } else { 8.0 };
    ornament::heron_shield(cx.list, Rect::new(x, y, sw, sh_h));
    let tx = x + sw + 16.0;
    cx.text(Vec2::new(tx, y), "House Vale", title);
    if !phone {
        let ly = y + title.size * 1.3;
        cx.list.stroke(
            &[Vec2::new(tx, ly), Vec2::new(tx + mw.max(tw), ly)],
            1.0,
            theme::GOLD,
            false,
        );
        cx.text(Vec2::new(tx, ly + 3.0), data::MOTTO, motto);
        for side in [-1.0f32, 1.0] {
            let edge = r.center().x + side * (total * 0.5 + 16.0);
            ornament::divider(
                cx.list,
                edge.min(edge + side * 60.0),
                edge.max(edge + side * 60.0),
                y + h * 0.45,
                theme::GOLD,
            );
        }
    }
    y - r.min.y + sh_h + 2.0
}

/// The selected person, or Ysabel if none.
fn selected(cx: &Cx<'_>) -> PersonId {
    // Whoever was last spoken to in town has no place in the tree.
    cx.sel
        .person
        .filter(|p| data::TREE.iter().any(|n| n.who == *p))
        .unwrap_or(YSABEL)
}

/// Lays the tree out so that the whole of it fits its region at rest.
fn tree(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let rid = cx.region("dynasty-tree", r, true);
    let view = cx.view_id(rid);
    let name_h = cx.t(if phone { 18.0 } else { 23.0 });
    let ribbon_h = cx.t(18.0);
    // A short screen has no room under the name, so the ribbon sits on the portrait's rim.
    let below = name_h + 6.0 + if phone { 0.0 } else { ribbon_h };
    // Where there is little height the portraits and the rows close up, so that all three generations show.
    let pr = ((r.h() - 2.0 * (name_h + 18.0) - below) / 6.0).clamp(11.0, 50.0);
    let gy = ((r.h() - 2.0 * pr - below - 8.0) / 2.0)
        .min(200.0)
        .max(2.0 * pr + name_h + 4.0);
    let used = 2.0 * pr + 2.0 * gy + below;
    let y0 = pr + ((r.h() - used) * 0.5).max(4.0);
    let ux = ((r.w() - 120.0) / 3.8).min(gy * 1.25);
    let at = |p: PersonId| -> Option<Vec2> {
        TREE.iter()
            .find(|n| n.who == p)
            .map(|n| Vec2::new(r.w() * 0.5 + (n.at.x - 1.0) * ux, y0 + n.at.y / 1.6 * gy))
    };

    cx.list.push_clip(r);
    cx.list.push_xf(r.min + view.offset, view.scale);
    let gold = theme::GOLD;
    // Marriages: a rule between spouses with joined rings at its midpoint.
    for &(a, b) in &data::SPOUSES {
        if let (Some(pa), Some(pb)) = (at(a), at(b)) {
            let mid = (pa + pb) * 0.5;
            cx.list.stroke(&[pa, pb], 1.6, gold, false);
            let s = (pr * 0.5).clamp(11.0, 22.0);
            cx.list.circle(mid, s * 0.45, theme::PANEL);
            ornament::rings(cx.list, mid, s, theme::GOLD_LIGHT);
        }
    }
    // Parent connectors: from the couple's midpoint, down to a bus, then to each child.
    let groups: [((PersonId, PersonId), &[PersonId]); 2] = [
        ((ALDREN, MAUD), &[YSABEL, EDRIC]),
        ((EDRIC, ELINOR), &[HUGH_VALE]),
    ];
    for ((a, b), kids) in groups {
        let (Some(a), Some(b)) = (at(a), at(b)) else {
            continue;
        };
        let mid = (a + b) * 0.5;
        let kids: Vec<Vec2> = kids.iter().filter_map(|k| at(*k)).collect();
        let Some(first) = kids.first() else { continue };
        let bus = first.y - pr - 11.0;
        cx.list.stroke(
            &[mid + Vec2::new(0.0, 6.0), Vec2::new(mid.x, bus)],
            1.6,
            gold,
            false,
        );
        let lo = kids.iter().map(|p| p.x).fold(mid.x, f32::min);
        let hi = kids.iter().map(|p| p.x).fold(mid.x, f32::max);
        if hi - lo > 0.5 {
            cx.list
                .stroke(&[Vec2::new(lo, bus), Vec2::new(hi, bus)], 1.6, gold, false);
        }
        for p in kids {
            cx.list
                .stroke(&[Vec2::new(p.x, bus), Vec2::new(p.x, p.y - pr)], 1.6, gold, false);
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
            cx.list.ring(c, prs + 9.0, 5.0, theme::FOCUS.alpha(0.25));
            cx.list.ring(c, prs + 6.5, 2.0, theme::FOCUS);
        }
        cx.portrait(n.who, c, prs);
        if !cx.world.people[&n.who].alive {
            let b = c + Vec2::new(prs * 0.78, prs * 0.78);
            cx.list.circle(b, prs * 0.25, theme::GOLD);
            cx.list.circle(b, prs * 0.21, theme::PANEL_LO);
            let s = prs * 0.13;
            cx.list.stroke(
                &[b - Vec2::new(0.0, s), b + Vec2::new(0.0, s * 1.2)],
                1.6,
                theme::GOLD_LIGHT,
                false,
            );
            cx.list.stroke(
                &[
                    b - Vec2::new(s * 0.75, s * 0.25),
                    b + Vec2::new(s * 0.75, -s * 0.25),
                ],
                1.6,
                theme::GOLD_LIGHT,
                false,
            );
        }
        let you = n.who == cx.world.player;
        let heir = n.who == HUGH_VALE && cx.world.player == EDRIC;
        let mark = if you {
            Some("YOU")
        } else if heir {
            Some("Heir")
        } else {
            None
        };
        let mut name = short_name(cx, n.who);
        // A short screen marks them on a plaque behind the name, so no face is covered.
        if let (true, Some(mark)) = (phone, mark) {
            name = format!("{name}, {}", if you { "you" } else { mark });
        }
        let lw = (ux * 1.1 * k.clamp(0.8, 1.3)).max(96.0);
        let style = TextStyle::new(cx.t(if phone { 16.0 } else { 18.0 }), Face::Medium, theme::IVORY)
            .align(Align::Center);
        let nr = Rect::new(c.x - lw * 0.5, c.y + prs + 3.0, lw, name_h);
        match mark {
            Some(_) if phone => {
                let w = cx.text.measure(&name, &style, None).x + 24.0;
                let plaque = Rect::new(c.x - w * 0.5, nr.min.y, w, name_h);
                ornament::pointed_plaque(cx.list, plaque, theme::PLAQUE_HI, theme::GOLD_LIGHT);
                let dark = TextStyle {
                    color: theme::INK_DARK,
                    ..style
                };
                cx.label(Rect::new(c.x - w * 0.5, nr.min.y, w, name_h), &name, dark);
            }
            Some(mark) => {
                cx.label(nr, &name, style);
                let rib = Vec2::new(c.x, nr.max.y + ribbon_h * 0.5 + 1.0);
                ribbon(cx, rib, mark, ribbon_h);
            }
            None => cx.label(nr, &name, style),
        }
        // A target of at least 48 dp on screen.
        let hw = (prs + 4.0).max(30.0);
        cx.hit(
            &format!("node-{}", n.who.0),
            Rect::new(c.x - hw, c.y - hw, hw * 2.0, hw * 2.0),
            Tap::Person(n.who),
            true,
        );
    }
    cx.list.pop_clip();

    // Large lettering on a phone leaves the buttons nowhere clear of the family, and the fingers can pinch.
    if phone && cx.t(1.0) > 1.15 {
        return;
    }
    // Zoom buttons, for players without a wheel or pinch.
    // Bottom corners are empty in this tree: side by side on the left of a phone, stacked on the right
    // otherwise.
    for (i, (key, label, factor)) in [("zoom-in", "+", 1.25), ("zoom-out", "-", 0.8)]
        .into_iter()
        .enumerate()
    {
        let at = if phone {
            Vec2::new(r.min.x + 2.0 + i as f32 * 52.0, r.max.y - 50.0)
        } else {
            Vec2::new(r.max.x - 50.0, r.max.y - 102.0 + i as f32 * 52.0)
        };
        cx.button(
            key,
            Rect::new(at.x, at.y, 48.0, 48.0),
            label,
            Btn::tap(Tap::Zoom { region: rid, factor }),
        );
    }
}

fn ribbon(cx: &mut Cx<'_>, c: Vec2, s: &str, h: f32) {
    let w = cx.t(62.0);
    let r = Rect::new(c.x - w * 0.5, c.y - h * 0.5, w, h);
    ornament::pointed_plaque(cx.list, r, theme::PLAQUE_HI, theme::GOLD_LIGHT);
    cx.label(
        r,
        s,
        TextStyle::new(cx.t(16.0), Face::Bold, theme::INK_DARK).align(Align::Center),
    );
}

/// How this person is bound to the family, from the tree and the simulation's marriages.
fn relations(cx: &Cx<'_>, p: PersonId) -> Vec<String> {
    let mut out = Vec::new();
    let n = |q: PersonId| short_name(cx, q);
    if let Some(s) = cx.world.people[&p].spouse {
        out.push(format!("Married to {}", n(s)));
    }
    if p == MAUD {
        out.push(format!("Widow of {}", n(ALDREN)));
    }
    let child = |a, b| format!("Child of {} and {}", n(a), n(b));
    if p == YSABEL || p == EDRIC {
        out.push(child(ALDREN, MAUD));
    }
    if p == HUGH_VALE {
        out.push(child(EDRIC, ELINOR));
    }
    let player = cx.world.player;
    let funeral = cx
        .world
        .known_to(player)
        .find(|e| matches!(e.kind, EventKind::Funeral { of } if of == p));
    if let Some(f) = funeral {
        out.push(format!("Laid to rest {}", f.at.date()));
    }
    out
}

/// The reason the player has heard for where this elector stands.
fn known_reason(cx: &Cx<'_>, p: PersonId) -> Option<String> {
    let player = cx.world.player;
    cx.world
        .known_to(player)
        .filter_map(|e| match &e.kind {
            EventKind::MindChanged { who, because, .. } if *who == p => Some(because.clone()),
            _ => None,
        })
        .last()
}

fn card(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let p = selected(cx);
    let bh = if phone { 48.0 } else { 54.0 };
    // The marriage button grows where it has to say why it is greyed.
    let wide = r.w() - if phone { 0.0 } else { 16.0 };
    let marry = no_marriage(cx, p);
    let under = cx.greyed_height(marry.as_deref(), wide, bh);
    let by = r.max.y - bh - under - 6.0;
    let role = if cx.world.people[&p].alive {
        format!(
            "{}  \u{2022}  Age {}",
            super::kit::role(cx.world, p),
            age_of(cx, p)
        )
    } else {
        super::kit::role(cx.world, p)
    };
    let op = cx.world.people[&p].opinion;
    let name = cx.world.people[&p].name.clone();
    let mut y = r.min.y;
    let center = |size: f32, face: Face, color| TextStyle::new(size, face, color).align(Align::Center);
    if phone {
        let pr = 26.0;
        cx.portrait(p, Vec2::new(r.min.x + pr + 3.0, y + pr + 3.0), pr);
        let tx = r.min.x + pr * 2.0 + 14.0;
        let tw = r.max.x - tx;
        cx.label(
            Rect::new(tx, y, tw, cx.t(21.0)),
            &name,
            TextStyle::new(cx.t(17.0), Face::Medium, theme::IVORY),
        );
        cx.label(
            Rect::new(tx, y + cx.t(21.0), tw, cx.t(18.0)),
            &role,
            TextStyle::new(cx.t(16.0), Face::Italic, theme::IVORY),
        );
        if p != cx.world.player && cx.world.people[&p].alive {
            let oy = y + cx.t(39.0) + cx.t(9.0);
            ornament::heart(cx.list, Vec2::new(tx + 7.0, oy), cx.t(14.0), theme::GOLD);
            cx.label(
                Rect::new(tx + 18.0, oy - cx.t(9.0), tw - 18.0, cx.t(18.0)),
                &format!("Opinion {op:+}"),
                TextStyle::new(cx.t(16.0), Face::Medium, theme::IVORY),
            );
        }
        y += (pr * 2.0 + 8.0).max(cx.t(58.0));
    } else {
        let pic = Rect::new(r.min.x, r.min.y, r.w(), r.h() * 0.36);
        ornament::town_view(cx.list, pic);
        let none = theme::PANEL.alpha(0.0);
        cx.list.rect_gradient(
            Rect::new(pic.min.x, pic.max.y - 50.0, pic.w(), 51.0),
            none,
            none,
            theme::PANEL,
            theme::PANEL,
        );
        let pr = (pic.h() * 0.42).min(r.w() * 0.3);
        cx.portrait(p, Vec2::new(pic.center().x, pic.max.y - pr - 8.0), pr);
        y = pic.max.y;
        let h = cx.t(36.0);
        cx.label(
            Rect::new(r.min.x + 6.0, y, r.w() - 12.0, h),
            &name,
            center(cx.t(28.0), Face::Medium, theme::IVORY),
        );
        y += h;
        cx.label(
            Rect::new(r.min.x, y, r.w(), cx.t(22.0)),
            &role,
            center(cx.t(17.0), Face::Regular, theme::IVORY),
        );
        y += cx.t(23.0);
        if p != cx.world.player && cx.world.people[&p].alive {
            let s = format!("Opinion  {op:+}");
            let st = center(cx.t(17.0), Face::Regular, theme::IVORY);
            let w = cx.text.measure(&s, &st, None).x;
            ornament::heart(
                cx.list,
                Vec2::new(r.center().x - w * 0.5 - 6.0, y + cx.t(11.0)),
                cx.t(17.0),
                theme::GOLD,
            );
            cx.label(Rect::new(r.min.x + 16.0, y, r.w() - 16.0, cx.t(22.0)), &s, st);
            y += cx.t(23.0);
        }
        y += 6.0;
        ornament::divider(cx.list, r.min.x + 12.0, r.max.x - 12.0, y, theme::GOLD);
        y += 8.0;
    }

    // Where they stand on the succession, if they have a voice in it.
    if cx.world.council.contains_key(&p) && cx.world.player == EDRIC {
        let stance = common::known(cx, p);
        let (word, col, sym) = match stance {
            Some(Stance::Supports) => ("Means to name you", theme::POSITIVE, Some(Sym::Check)),
            Some(Stance::Undecided) => ("Undecided", theme::GOLD_LIGHT, Some(Sym::Question)),
            Some(Stance::Opposes) => ("Means to name Rolf", theme::NEGATIVE, Some(Sym::Cross)),
            None => ("Has not told you", theme::INK_MUTED, None),
        };
        let lh = cx.t(if phone { 18.0 } else { 22.0 });
        if y + lh * 2.0 < by {
            let sr = if phone { 13.0 } else { 19.0 };
            let sc = Vec2::new(r.min.x + sr + 8.0, y + lh);
            match (stance, sym) {
                (Some(s), Some(sym)) => ornament::wax_seal(cx.list, sc, sr, stance_colour(s), sym),
                _ => cx.list.ring(sc, sr - 2.0, 2.0, theme::INK_MUTED),
            }
            let tx = sc.x + sr + 10.0;
            cx.label(
                Rect::new(tx, y, r.max.x - tx, lh),
                "The Succession Vote",
                TextStyle::new(cx.t(if phone { 16.0 } else { 19.0 }), Face::Medium, theme::IVORY),
            );
            cx.label(
                Rect::new(tx, y + lh, r.max.x - tx, lh),
                word,
                TextStyle::new(cx.t(if phone { 16.0 } else { 17.0 }), Face::Italic, col),
            );
            y += lh * 2.0 + 6.0;
        }
    }
    // The reason heard, then the family ties, as many as fit above the actions.
    let mut lines: Vec<(String, TextStyle)> = Vec::new();
    let small = cx.t(if phone { 16.0 } else { 16.0 });
    if let Some(why) = known_reason(cx, p) {
        lines.push((why, center(small, Face::Italic, theme::IVORY)));
    }
    for s in relations(cx, p) {
        lines.push((s, center(small, Face::Regular, theme::INK_MUTED)));
    }
    for (s, st) in lines {
        let h = cx.layout(&s, &st, Some(r.w() - 12.0)).height;
        if y + h > by - 4.0 {
            continue;
        }
        cx.paragraph(Rect::new(r.min.x + 6.0, y, r.w() - 12.0, h), &s, st);
        y += h + 2.0;
    }

    actions(cx, r, p, by, bh, phone);
}

/// Why no marriage can be arranged for this person, if none can: the house arranges one in each generation.
fn no_marriage(cx: &Cx<'_>, p: PersonId) -> Option<String> {
    let me = cx.world.player;
    let person = &cx.world.people[&p];
    let (name, alive, spouse) = (&person.name, person.alive, person.spouse);
    let wed = if me == HUGH_VALE { HUGH_VALE } else { YSABEL };
    if p != wed {
        let whom = if wed == me {
            "your own".to_string()
        } else {
            format!("{}'s", cx.world.people[&wed].name)
        };
        Some(format!("The house has only {whom} marriage to arrange."))
    } else if !alive {
        Some(format!("{name} is dead."))
    } else {
        spouse.map(|s| format!("{name} is married to {}.", cx.world.people[&s].name))
    }
}

/// What can be done with the person on the card.
fn actions(cx: &mut Cx<'_>, r: Rect, p: PersonId, by: f32, bh: f32, phone: bool) {
    let x = r.min.x + if phone { 0.0 } else { 8.0 };
    let w = r.w() - if phone { 0.0 } else { 16.0 };
    let first = Rect::new(x, by, w, bh);
    let me = cx.world.player;
    let person = &cx.world.people[&p];
    let (name, alive) = (person.name.clone(), person.alive);
    let letter_known = cx.world.knows(
        me,
        |k| matches!(k, EventKind::ItemGiven { item: i, .. } if *i == item::YSABEL_LETTER),
    );
    if p == YSABEL && letter_known && me == EDRIC {
        let b = Btn::tap(Tap::Replace(Screen::Journal)).icon(Icon::Envelope);
        cx.button("dyn-letter", first, "Read her letter", b);
    } else {
        let tap = if cx.is_here(p) {
            Tap::Seq(vec![Tap::Home, people::speak(p)])
        } else {
            Tap::Seq(vec![Tap::Home, Tap::Talk(p)])
        };
        let b = Btn::tap(tap).icon(Icon::Envelope);
        let why = if p == me {
            "This is you.".to_string()
        } else {
            format!("{name} is dead.")
        };
        let b = if p == me || !alive { b.disabled(&why) } else { b };
        cx.button("dyn-letter", first, "Seek them out", b);
    }

    let why = no_marriage(cx, p);
    let under = cx.greyed_height(why.as_deref(), w, bh);
    let tap = Tap::Seq(vec![Tap::Push(Screen::Affairs), Tap::Section(affairs::FAMILY)]);
    let b = Btn::tap(tap).icon(Icon::Rings);
    let b = match &why {
        Some(why) => b.disabled(why),
        None => b,
    };
    let second = Rect::new(x, by + bh + 4.0, w, under);
    cx.button("dyn-marry", second, "Arrange a marriage", b);
}

fn age_of(cx: &Cx<'_>, p: PersonId) -> i32 {
    cx.world.now.date().year - cx.world.people[&p].born
}
