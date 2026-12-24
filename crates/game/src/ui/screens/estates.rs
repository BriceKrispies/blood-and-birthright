//! Estates: an illustrated map of the five holdings, drawn in the same geography as the playable world.
//! Live overlays show income and the state of the river tolls. Select a holding for its card.
use super::super::data;
use super::super::draw::{Color, Rect};
use super::super::ornament;
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Tap};
use bb_sim::ids::place;
use glam::Vec2;

/// The map's own units. The map is drawn at the region's base scale, times the view zoom.
const MAP_W: f32 = 1000.0;
const MAP_H: f32 = 640.0;

pub fn draw(cx: &mut Cx<'_>, content: Rect) {
    let phone = cx.layout == Layout::Phone;
    let (map_r, card_r) = if phone {
        content.split_left(content.w() * 0.6)
    } else {
        content.split_left(content.w() * 0.64)
    };
    let card_r = card_r.inset(if phone { 4.0 } else { 6.0 });
    cx.panel(map_r);
    let map_r = map_r.inset(6.0);
    let fit = (map_r.w() / MAP_W).min(map_r.h() / MAP_H);
    let rid = cx.region_base("estates-map", map_r, true, fit);
    let view = cx.view_id(rid);
    let k = fit * view.scale;
    let origin = map_r.min + view.offset;
    cx.list.push_clip(map_r);
    cx.list.push_xf(origin, k);
    illustrate(cx);
    if let Some(pl) = cx.sel.place {
        let v = data::place_at(pl);
        cx.list.ring(at(v.x, v.y), 110.0, 4.0 / k.max(0.2), theme::FOCUS);
    }
    cx.list.pop_xf();
    // Labels and targets are placed in screen space so the text stays sharp.
    overlays(cx, origin, k, map_r.w() >= 520.0);
    cx.list.pop_clip();
    let zr = Rect::new(map_r.max.x - 56.0, map_r.max.y - 112.0, 48.0, 48.0);
    cx.button(
        "map-zoom-in",
        zr,
        "+",
        Btn::tap(Tap::Zoom {
            region: rid,
            factor: 1.25,
        }),
    );
    cx.button(
        "map-zoom-out",
        Rect::new(zr.min.x, zr.max.y + 6.0, 48.0, 48.0),
        "-",
        Btn::tap(Tap::Zoom {
            region: rid,
            factor: 0.8,
        }),
    );

    cx.panel(card_r);
    card(cx, card_r.inset(12.0), phone);
}

fn at(u: f32, v: f32) -> Vec2 {
    Vec2::new(u * MAP_W, v * MAP_H)
}

/// The map itself: land, hills, water, roads, the holdings, as vector shapes in map units.
fn illustrate(cx: &mut Cx<'_>) {
    // Land beyond the edges too, so the map never shows an empty margin.
    cx.list.rect_gradient(
        Rect::new(-3000.0, -3000.0, 7000.0, 7000.0),
        Color::hex(0xa3b774),
        Color::hex(0x9fb470),
        Color::hex(0x8fa263),
        Color::hex(0x95aa68),
    );
    let full = Rect::new(0.0, 0.0, MAP_W, MAP_H);
    cx.list.rect_gradient(
        full,
        Color::hex(0xb9c98a),
        Color::hex(0xa8bb78),
        Color::hex(0x8fa263),
        Color::hex(0x9bb06d),
    );
    for (u, v, r) in [
        (0.2, 0.08, 150.0),
        (0.55, 0.05, 190.0),
        (0.9, 0.1, 140.0),
        (0.4, 0.2, 110.0),
    ] {
        let c = at(u, v);
        let pts: Vec<Vec2> = (0..=32)
            .map(|i| {
                let a = std::f32::consts::PI * i as f32 / 32.0;
                c + Vec2::new(a.cos() * r * 1.4, -a.sin() * r * 0.6)
            })
            .collect();
        cx.list.fill_poly(&pts, Color::hex(0x6f8a4c).alpha(0.6));
    }
    for i in 0..6 {
        let y = 250.0 + i as f32 * 22.0;
        cx.list.rect(
            Rect::new(640.0 + i as f32 * 10.0, y, 260.0 - i as f32 * 24.0, 16.0),
            theme::WHEAT.alpha(0.55),
        );
    }
    let river: Vec<Vec2> = [
        (0.0, 0.42),
        (0.2, 0.45),
        (0.38, 0.5),
        (0.47, 0.54),
        (0.6, 0.6),
        (0.78, 0.7),
        (1.0, 0.86),
    ]
    .iter()
    .map(|&(u, v)| at(u, v))
    .collect();
    cx.list.stroke(&river, 58.0, theme::WATER, false);
    cx.list
        .stroke(&river, 14.0, Color::hex(0x7fb4d4).alpha(0.7), false);
    let stream: Vec<Vec2> = [(0.6, 0.12), (0.62, 0.25), (0.58, 0.4), (0.62, 0.52)]
        .iter()
        .map(|&(u, v)| at(u, v))
        .collect();
    cx.list.stroke(&stream, 12.0, theme::WATER.alpha(0.8), false);
    let roads: [&[(f32, f32)]; 3] = [
        &[(0.18, 0.3), (0.3, 0.42), (0.47, 0.52)],
        &[(0.47, 0.52), (0.6, 0.4), (0.74, 0.34)],
        &[(0.47, 0.52), (0.42, 0.7), (0.2, 0.78)],
    ];
    for r in roads {
        let pts: Vec<Vec2> = r.iter().map(|&(u, v)| at(u, v)).collect();
        cx.list.stroke(&pts, 9.0, Color::hex(0xc9b27e), false);
    }
    for (u, v) in [(0.14, 0.7), (0.2, 0.84), (0.28, 0.74), (0.12, 0.84), (0.24, 0.9)] {
        cx.list.circle(at(u, v), 26.0, Color::hex(0x3f5a2c));
        cx.list.circle(
            at(u, v) + Vec2::new(-6.0, -6.0),
            16.0,
            Color::hex(0x7d6a2c).alpha(0.8),
        );
    }
    let keep = at(0.18, 0.26);
    cx.list.fill_poly(
        &[
            keep + Vec2::new(-120.0, 70.0),
            keep + Vec2::new(-30.0, -40.0),
            keep + Vec2::new(110.0, 70.0),
        ],
        Color::hex(0x7c7a6a),
    );
    castle(cx, keep, 1.0);
    bridge(cx, at(0.47, 0.54));
    let cm = at(0.72, 0.8);
    cx.list.rect(
        Rect::new(cm.x - 150.0, cm.y - 80.0, 300.0, 140.0),
        Color::hex(0xbfae8c),
    );
    castle(cx, cm + Vec2::new(0.0, -30.0), 0.7);
    let wm = at(0.8, 0.28);
    cx.list.fill_poly(
        &[
            wm + Vec2::new(-14.0, 60.0),
            wm + Vec2::new(-8.0, -20.0),
            wm + Vec2::new(8.0, -20.0),
            wm + Vec2::new(14.0, 60.0),
        ],
        Color::hex(0xe7dcc0),
    );
    cx.list.fill_poly(
        &[
            wm + Vec2::new(-30.0, -24.0),
            wm,
            wm + Vec2::new(30.0, -24.0),
            wm + Vec2::new(0.0, -50.0),
        ],
        Color::hex(0xc0683a),
    );
    let cr = at(0.92, 0.9);
    cx.list.ring(cr, 22.0, 2.0, theme::INK_DARK);
    cx.list.stroke(
        &[cr + Vec2::new(0.0, -26.0), cr + Vec2::new(0.0, 26.0)],
        2.0,
        theme::INK_DARK,
        false,
    );
    cx.list.stroke(
        &[cr + Vec2::new(-26.0, 0.0), cr + Vec2::new(26.0, 0.0)],
        2.0,
        theme::INK_DARK,
        false,
    );
}

fn castle(cx: &mut Cx<'_>, c: Vec2, s: f32) {
    let w = 120.0 * s;
    let stone = Color::hex(0xd8cba6);
    cx.list
        .rect(Rect::new(c.x - w * 0.5, c.y - 60.0 * s, w, 80.0 * s), stone);
    for dx in [-0.5f32, 0.5] {
        cx.list.rect(
            Rect::new(c.x + dx * w - 14.0 * s, c.y - 92.0 * s, 28.0 * s, 110.0 * s),
            stone,
        );
        cx.list.fill_poly(
            &[
                Vec2::new(c.x + dx * w - 18.0 * s, c.y - 92.0 * s),
                Vec2::new(c.x + dx * w, c.y - 124.0 * s),
                Vec2::new(c.x + dx * w + 18.0 * s, c.y - 92.0 * s),
            ],
            theme::RUST_LIGHT,
        );
    }
    cx.list.rect(
        Rect::new(c.x - 14.0 * s, c.y - 30.0 * s, 28.0 * s, 50.0 * s),
        Color::hex(0x3a2e1e),
    );
}

fn bridge(cx: &mut Cx<'_>, c: Vec2) {
    let w = 190.0;
    let stone = Color::hex(0xcfc3a4);
    cx.list.rect(Rect::new(c.x - w * 0.5, c.y - 26.0, w, 46.0), stone);
    for i in 0..3 {
        let x = c.x - w * 0.36 + i as f32 * w * 0.36;
        cx.list.circle(Vec2::new(x, c.y + 26.0), 24.0, theme::WATER);
    }
    for dx in [-0.5f32, 0.5] {
        cx.list
            .rect(Rect::new(c.x + dx * w - 16.0, c.y - 84.0, 32.0, 90.0), stone);
        cx.list.fill_poly(
            &[
                Vec2::new(c.x + dx * w - 20.0, c.y - 84.0),
                Vec2::new(c.x + dx * w, c.y - 118.0),
                Vec2::new(c.x + dx * w + 20.0, c.y - 84.0),
            ],
            theme::RUST_LIGHT,
        );
    }
}

/// Pins, labels and targets in screen space. On a narrow map only the selected holding is labelled.
fn overlays(cx: &mut Cx<'_>, origin: Vec2, k: f32, all_labels: bool) {
    for pl in data::HOLDINGS {
        let v = data::place_at(pl);
        let c = origin + at(v.x, v.y) * k;
        cx.hit(
            &format!("place-{}", pl.0),
            Rect::new(c.x - 30.0, c.y - 30.0, 60.0, 60.0),
            Tap::Place(pl),
            true,
        );
        let selected = cx.sel.place == Some(pl);
        if !all_labels && !selected {
            cx.list.circle(c, 6.0, theme::GOLD_LIGHT);
            continue;
        }
        let name = data::place_name(pl);
        let income = cx.world.income.get(&pl).map(|m| m.whole_gold()).unwrap_or(0);
        let ns = TextStyle::new(cx.t(16.0), Face::Bold, theme::GOLD_LIGHT).align(Align::Center);
        let is = TextStyle::new(cx.t(14.0), Face::Italic, theme::INK).align(Align::Center);
        let nw = cx.text.measure(name, &ns, None).x;
        let iw = cx.text.measure(&format!("{income} gold a month"), &is, None).x;
        let lw = (nw.max(iw) + 28.0).max(110.0);
        let lh = 50.0;
        let lr = Rect::new(c.x - lw * 0.5, c.y + 20.0, lw, lh);
        ornament::pointed_plaque(cx.list, lr, theme::PANEL, theme::GOLD);
        cx.label(Rect::new(lr.min.x, lr.min.y + 3.0, lr.w(), 22.0), name, ns);
        cx.label(
            Rect::new(lr.min.x, lr.min.y + 25.0, lr.w(), 20.0),
            &format!("{income} gold a month"),
            is,
        );
    }
}

fn card(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let pl = cx.sel.place.unwrap_or(place::HERON_BRIDGE);
    let name = data::place_name(pl);
    let img_h = if phone { r.h() * 0.16 } else { r.h() * 0.3 };
    let img = Rect::new(r.min.x, r.min.y, r.w(), img_h);
    cx.list.rect_gradient(
        img,
        Color::hex(0x4c7aa0),
        Color::hex(0x7fa6c2),
        Color::hex(0x8c7650),
        Color::hex(0x6d5d3c),
    );
    ornament::heron_shield(cx.list, Rect::new(img.max.x - 40.0, img.min.y + 6.0, 30.0, 38.0));
    let mut y = img.max.y + 6.0;
    let bh = if phone { 48.0 } else { 54.0 };
    let b1 = r.max.y - (bh + 8.0) * 2.0;
    let title = if phone { 20.0 } else { 26.0 };
    cx.label(
        Rect::new(r.min.x, y, r.w(), 30.0),
        name,
        TextStyle::new(cx.t(title), Face::Bold, theme::INK).align(Align::Center),
    );
    y += 30.0;
    let tolls = if cx.world.tolls_active {
        "Active"
    } else {
        "Suspended"
    };
    cx.label(
        Rect::new(r.min.x, y, r.w(), 22.0),
        &format!("Toll status  |  {tolls}"),
        TextStyle::new(cx.t(15.0), Face::Italic, theme::INK_MUTED).align(Align::Center),
    );
    y += 26.0;
    let inc = cx.world.income.get(&pl).map(|m| m.whole_gold()).unwrap_or(0);
    // Keep the income row clear of the actions below it.
    let row_y = y.min(b1 - 28.0);
    super::common::stat_row(
        cx,
        Rect::new(r.min.x, row_y, r.w(), 24.0),
        "Monthly income",
        &format!("{inc} gold"),
        theme::INK,
    );
    let tolls_reason = if pl == place::HERON_BRIDGE {
        "Tolls cannot be restored in the campaign yet."
    } else {
        "Only the bridge has tolls."
    };
    cx.button(
        "est-tolls",
        Rect::new(r.min.x, b1, r.w(), bh),
        "Restore river tolls",
        Btn::tap(Tap::None).icon(Icon::Waves).disabled(tolls_reason),
    );
    cx.button(
        "est-travel",
        Rect::new(r.min.x, b1 + bh + 8.0, r.w(), bh),
        "Travel there",
        Btn::tap(Tap::None)
            .icon(Icon::Pin)
            .disabled("Travel is not in the campaign yet."),
    );
}
