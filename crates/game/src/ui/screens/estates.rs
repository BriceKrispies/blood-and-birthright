//! Estates: an illustrated parchment map of the five holdings. Live overlays name them and mark the
//! suspended tolls. Select a holding for its picture, income and people.
use super::super::data;
use super::super::draw::{Color, DrawList, Rect};
use super::super::ornament;
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Screen, Tap};
use super::{affairs, common, receipts, wait};
use bb_sim::ids::{
    item,
    person::{BERAN, HUGH_VALE},
    place,
};
use bb_sim::{EventKind, PlaceId};
use glam::Vec2;

/// The map's own units. The map is drawn at the region's base scale, times the view zoom.
const MAP_W: f32 = 1000.0;
const MAP_H: f32 = 680.0;

pub fn draw(cx: &mut Cx<'_>, content: Rect) {
    let phone = cx.layout == Layout::Phone;
    let gap = if phone { 6.0 } else { 12.0 };
    let (map_panel, rest) = content.split_left(content.w() * if phone { 0.6 } else { 0.685 } - gap * 0.5);
    let card_r = rest.split_left(gap).1;
    cx.panel(map_panel);
    let head_h = heading(cx, map_panel.inset(5.0), phone);
    let map_r = map_panel.inset(6.0).split_top(head_h).1;
    // Fill the frame: the paper runs beyond the drawn land if the shapes differ.
    let fit = (map_r.w() / MAP_W)
        .max(map_r.h() / MAP_H)
        .min((map_r.w() / MAP_W).min(map_r.h() / MAP_H) * 1.25);
    let rid = cx.region_base("estates-map", map_r, true, fit);
    let view = cx.view_id(rid);
    let k = fit * view.scale;
    let origin = map_r.min + (map_r.size() - Vec2::new(MAP_W, MAP_H) * fit) * 0.5 + view.offset;
    cx.list.push_clip(map_r);
    cx.list.push_xf(origin, k);
    illustrate(cx.list);
    if let Some(pl) = cx.sel.place {
        let v = data::place_at(pl);
        let c = at(v.x, v.y) + Vec2::new(0.0, -10.0);
        for (w, a) in [(12.0, 0.25), (3.5, 1.0)] {
            let ring: Vec<Vec2> = (0..72)
                .map(|i| {
                    let t = i as f32 / 72.0 * std::f32::consts::TAU;
                    c + Vec2::new(t.cos() * 118.0, t.sin() * 82.0)
                })
                .collect();
            cx.list.stroke(&ring, w, theme::FOCUS.alpha(a), true);
        }
    }
    cx.list.pop_xf();
    // The view offset is measured from the region's corner, so centre the drawing through it.
    let rose = if phone { 0.55 } else { 0.9 };
    let corner = Vec2::new(map_r.min.x, map_r.max.y);
    cx.list.push_xf(corner + Vec2::new(48.0, -48.0) * rose, rose);
    compass_rose(cx.list, Vec2::ZERO);
    cx.list.pop_xf();
    overlays(cx, origin, k, map_r);
    cx.list.pop_clip();
    for (key, label, factor, dy) in [
        ("map-zoom-in", "+", 1.25, 102.0),
        ("map-zoom-out", "-", 0.8, 50.0),
    ] {
        cx.button(
            key,
            Rect::new(map_r.max.x - 50.0, map_r.max.y - dy, 48.0, 48.0),
            label,
            Btn::tap(Tap::Zoom { region: rid, factor }),
        );
    }

    cx.panel(card_r);
    card(
        cx,
        card_r.inset(if phone { 9.0 } else { 6.0 }),
        phone && card_r.h() < 420.0,
    );
}

fn heading(cx: &mut Cx<'_>, r: Rect, phone: bool) -> f32 {
    let title = TextStyle::new(cx.t(if phone { 18.0 } else { 32.0 }), Face::Medium, theme::IVORY)
        .align(Align::Center);
    let sub = TextStyle::new(cx.t(if phone { 16.0 } else { 17.0 }), Face::Italic, theme::IVORY)
        .align(Align::Center);
    let n = cx.world.owner.values().filter(|p| **p == cx.world.player).count();
    let line = format!(
        "{n} holdings  \u{2022}  {} per month",
        cx.world.monthly_takings().words()
    );
    let th = title.size * 1.25;
    if phone {
        let h = th + 4.0;
        let name_at = Rect::new(r.min.x + 26.0, r.min.y + 2.0, r.w() * 0.38, th);
        cx.label(name_at, "Vale Lands", title.align(Align::Left));
        let line_at = Rect::new(r.min.x + r.w() * 0.4, r.min.y + 2.0, r.w() * 0.6 - 26.0, th);
        cx.label(line_at, &line, sub.align(Align::Right));
        return h;
    }
    cx.label(Rect::new(r.min.x, r.min.y + 4.0, r.w(), th), "Vale Lands", title);
    let y = r.min.y + 4.0 + th;
    let mid = r.center().x;
    ornament::divider(cx.list, mid - 170.0, mid + 170.0, y + 1.0, theme::GOLD);
    let sh = sub.size * 1.3;
    cx.label(Rect::new(r.min.x, y + 4.0, r.w(), sh), &line, sub);
    for (corner, dir) in [
        (r.min, Vec2::new(1.0, 1.0)),
        (Vec2::new(r.max.x, r.min.y), Vec2::new(-1.0, 1.0)),
    ] {
        ornament::corner_foliage(cx.list, corner + dir * 3.0, dir, th + sh - 2.0);
    }
    th + sh + 12.0
}

fn at(u: f32, v: f32) -> Vec2 {
    Vec2::new(u * MAP_W, v * MAP_H)
}

const INK: Color = Color::hex(0x4a3520);
const ROOF: Color = Color::hex(0xa84e30);
const STONE: Color = Color::hex(0xe3d6b2);
const WATER: Color = Color::hex(0x5c8fa8);

fn p(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn outline(l: &mut DrawList, pts: &[Vec2], fill: Color) {
    l.fill_poly(pts, fill);
    l.stroke(pts, 1.4, INK.alpha(0.85), true);
}

fn house(l: &mut DrawList, c: Vec2, s: f32, roof: Color) {
    let wall = [c + p(-s, 0.0), c + p(s, 0.0), c + p(s, -s), c + p(-s, -s)];
    outline(l, &wall, STONE);
    outline(
        l,
        &[
            c + p(-s * 1.25, -s * 0.9),
            c + p(-s * 0.55, -s * 1.9),
            c + p(s * 0.55, -s * 1.9),
            c + p(s * 1.25, -s * 0.9),
        ],
        roof,
    );
    l.rect(Rect::new(c.x - s * 0.22, c.y - s * 0.6, s * 0.44, s * 0.6), INK);
}

fn tower(l: &mut DrawList, c: Vec2, w: f32, h: f32, roof: bool) {
    outline(
        l,
        &[c + p(-w, 0.0), c + p(w, 0.0), c + p(w, -h), c + p(-w, -h)],
        STONE,
    );
    if roof {
        outline(
            l,
            &[c + p(-w * 1.3, -h), c + p(0.0, -h - w * 2.4), c + p(w * 1.3, -h)],
            ROOF,
        );
    } else {
        for i in 0..3 {
            let x = -w + i as f32 * w * 0.8;
            outline(
                l,
                &[
                    c + p(x, -h),
                    c + p(x + w * 0.4, -h),
                    c + p(x + w * 0.4, -h - 7.0),
                    c + p(x, -h - 7.0),
                ],
                STONE,
            );
        }
    }
    l.rect(Rect::new(c.x - 2.0, c.y - h * 0.7, 4.0, 9.0), INK);
}

fn flag(l: &mut DrawList, c: Vec2) {
    l.stroke(&[c, c + p(0.0, -30.0)], 1.6, INK, false);
    l.fill_poly(
        &[
            c + p(0.0, -30.0),
            c + p(24.0, -26.0),
            c + p(16.0, -22.0),
            c + p(24.0, -18.0),
            c + p(0.0, -18.0),
        ],
        theme::HERON_BLUE,
    );
}

fn tree(l: &mut DrawList, c: Vec2, s: f32, hue: usize) {
    let col = [0x55703a, 0x6b7f38, 0x9a6a28, 0xa8501f, 0x48603a][hue % 5];
    l.circle(c + p(s * 0.3, s * 0.45), s * 0.85, Color::rgba(40, 30, 10, 60));
    l.stroke(&[c, c + p(0.0, s * 0.9)], s * 0.22, INK, false);
    let col = Color::hex(col);
    for (dx, dy, k) in [(-0.45, 0.1, 0.7), (0.45, 0.1, 0.7), (0.0, -0.35, 0.8)] {
        l.circle(c + p(dx, dy) * s, s * k, col.mix(Color::hex(0x000000), 0.25));
        l.circle(c + p(dx - 0.12, dy - 0.14) * s, s * k * 0.75, col);
    }
}

fn banner(l: &mut DrawList, c: Vec2) {
    let cloth = [
        c + p(-9.0, 0.0),
        c + p(9.0, 0.0),
        c + p(9.0, 26.0),
        c + p(0.0, 20.0),
        c + p(-9.0, 26.0),
    ];
    outline(l, &cloth, theme::HERON_BLUE);
    ornament::heron(l, c + p(0.0, 11.0), 17.0, Color::hex(0xf2e6c4));
}

/// An ink hill with a shaded flank.
fn hill(l: &mut DrawList, c: Vec2, w: f32, h: f32, green: Color) {
    let ridge = ornament::curve(
        &[
            c + p(-w, 0.0),
            c + p(-w * 0.45, -h * 0.75),
            c + p(0.0, -h),
            c + p(w * 0.5, -h * 0.65),
            c + p(w, 0.0),
        ],
        false,
        6,
    );
    l.fill_poly(&ridge, green);
    let shade = [
        c + p(0.0, -h),
        c + p(w * 0.5, -h * 0.65),
        c + p(w, 0.0),
        c + p(w * 0.25, 0.0),
    ];
    l.fill_poly(&shade, Color::rgba(50, 50, 20, 55));
    l.stroke(&ridge, 1.3, INK.alpha(0.6), false);
}

fn road(l: &mut DrawList, pts: &[(f32, f32)]) {
    let q: Vec<Vec2> = pts.iter().map(|&(u, v)| at(u, v)).collect();
    let q = ornament::curve(&q, false, 10);
    l.stroke(&q, 10.0, INK.alpha(0.55), false);
    l.stroke(&q, 7.0, Color::hex(0xe4cf98), false);
}

fn boat(l: &mut DrawList, c: Vec2) {
    outline(
        l,
        &[
            c + p(-18.0, 0.0),
            c + p(18.0, 0.0),
            c + p(11.0, 8.0),
            c + p(-12.0, 8.0),
        ],
        Color::hex(0x7a4f2a),
    );
    l.stroke(&[c, c + p(0.0, -30.0)], 1.6, INK, false);
    outline(
        l,
        &[c + p(2.0, -29.0), c + p(16.0, -6.0), c + p(2.0, -5.0)],
        Color::hex(0xf2e6c4),
    );
}

const RIVER: [(f32, f32); 10] = [
    (-0.06, 0.16),
    (0.04, 0.36),
    (0.15, 0.44),
    (0.33, 0.47),
    (0.47, 0.56),
    (0.56, 0.66),
    (0.55, 0.79),
    (0.61, 0.91),
    (0.76, 0.96),
    (1.0, 0.95),
];

/// Bushes, tufts and hedges over the open meadows, kept clear of the water and the holdings.
fn scatter(l: &mut DrawList) {
    let river: Vec<Vec2> = RIVER.iter().map(|&(u, v)| at(u, v)).collect();
    let river = ornament::curve(&river, false, 12);
    let holdings: Vec<Vec2> = data::HOLDINGS
        .iter()
        .map(|&h| {
            let v = data::place_at(h);
            at(v.x, v.y)
        })
        .collect();
    for i in 0..420u32 {
        let h = i.wrapping_mul(2654435761);
        let q = p(20.0 + (h % 960) as f32, 170.0 + ((h >> 11) % 490) as f32);
        if river.iter().any(|r| r.distance(q) < 40.0) || holdings.iter().any(|c| c.distance(q) < 120.0) {
            continue;
        }
        match (h >> 23) % 9 {
            0 => tree(l, q, 8.0, i as usize),
            1 => tree(l, q, 6.0, 0),
            2 => {
                for k in 0..4 {
                    l.circle(q + p(k as f32 * 9.0, k as f32 * -2.0), 3.6, Color::hex(0x6d7c3c));
                }
            }
            _ => {
                let ink = Color::rgba(70, 80, 30, 130);
                l.stroke(
                    &[q + p(-4.0, -3.0), q, q + p(0.0, -6.0), q, q + p(4.0, -3.0)],
                    1.1,
                    ink,
                    false,
                );
            }
        }
    }
}

/// The map itself: parchment, land, coast, hills, forest, river, roads and the holdings as little
/// drawings, painted from the back forward.
fn illustrate(l: &mut DrawList) {
    l.rect(Rect::new(-3000.0, -3000.0, 7000.0, 7000.0), Color::hex(0xd9c38e));
    l.rect_gradient(
        Rect::new(-300.0, 0.0, MAP_W + 600.0, MAP_H + 500.0),
        Color::hex(0xc9c184),
        Color::hex(0xd8c585),
        Color::hex(0xb5b672),
        Color::hex(0xa9b06c),
    );
    // Open sky above the farthest range, for frames taller than the sheet.
    l.rect(
        Rect::new(-300.0, -600.0, MAP_W + 600.0, 690.0),
        Color::hex(0xc3d0cb),
    );
    // Washes of meadow and the grain of the sheet.
    for i in 0..90u32 {
        let x = (i.wrapping_mul(7919) % 1000) as f32;
        let y = (i.wrapping_mul(3571) % 680) as f32;
        let r = 14.0 + (i % 7) as f32 * 9.0;
        let col = if i % 3 == 0 {
            Color::rgba(120, 140, 60, 34)
        } else {
            Color::rgba(232, 214, 150, 40)
        };
        l.circle(p(x, y), r, col);
    }
    // The coast, where the river meets the sea.
    let shore = [
        (1.34, 0.6),
        (1.02, 0.66),
        (0.95, 0.72),
        (0.96, 0.82),
        (0.9, 0.9),
        (0.87, 1.02),
    ];
    let shore: Vec<Vec2> = shore.iter().map(|&(u, v)| at(u, v)).collect();
    let shore = ornament::curve(&shore, false, 6);
    let mut sea = shore.clone();
    sea.push(at(1.34, 1.02));
    l.stroke(&shore, 16.0, Color::hex(0xead9a4), false);
    l.fill_poly(&sea, WATER);
    l.stroke(&shore, 1.6, INK, false);
    // Ranges on the horizon, the farthest palest, then nearer hills.
    for (base, rise, col, seed) in [
        (86.0, 52.0, 0x9aa79a, 1u32),
        (112.0, 46.0, 0x93a06c, 5),
        (138.0, 34.0, 0x8a9856, 9),
    ] {
        let knots: Vec<Vec2> = (0..=22)
            .map(|i| {
                let k = (i as u32 + seed).wrapping_mul(2654435761) % 100;
                let lift = if i % 2 == 0 { 0.25 } else { 0.65 } + k as f32 / 280.0;
                p(-440.0 + i as f32 * 90.0, base - rise * lift)
            })
            .collect();
        let ridge = ornament::curve(&knots, false, 6);
        for w in ridge.windows(2) {
            let below = base + 26.0;
            l.fill_poly(&[w[0], w[1], p(w[1].x, below), p(w[0].x, below)], Color::hex(col));
        }
        l.stroke(&ridge, 1.4, INK.alpha(0.55), false);
    }
    for (u, v, w, h) in [
        (0.31, 0.21, 80.0, 30.0),
        (0.63, 0.22, 90.0, 34.0),
        (0.94, 0.5, 90.0, 40.0),
        (0.96, 0.36, 70.0, 34.0),
    ] {
        hill(l, at(u, v), w, h, Color::hex(0x93a05e));
    }
    // Goldacre's strips of wheat and fallow.
    for row in 0..4 {
        for col in 0..5 {
            let o = p(
                600.0 + col as f32 * 66.0 - row as f32 * 14.0,
                196.0 + row as f32 * 34.0,
            );
            let field = [o, o + p(62.0, -6.0), o + p(56.0, 26.0), o + p(-7.0, 31.0)];
            let wheat = (row + col) % 4 != 1;
            l.fill_poly(
                &field,
                if wheat {
                    Color::hex(0xdcb54f)
                } else {
                    Color::hex(0x9d8a4c)
                },
            );
            l.stroke(&field, 1.4, INK.alpha(0.55), true);
            for k in 1..5 {
                let t = k as f32 / 5.0;
                l.stroke(
                    &[field[0].lerp(field[1], t), field[3].lerp(field[2], t)],
                    1.0,
                    Color::rgba(110, 75, 20, 110),
                    false,
                );
            }
        }
    }
    // Forests.
    for i in 0..70u32 {
        let x = 20.0 + (i.wrapping_mul(131) % 300) as f32;
        let y = 430.0 + (i.wrapping_mul(89) % 240) as f32;
        let clearing = p(x, y).distance(at(0.18, 0.76)) < 105.0;
        if !clearing {
            tree(l, p(x, y), 11.0 + (i % 4) as f32 * 2.0, i as usize);
        }
    }
    for (u, v) in [
        (0.33, 0.24),
        (0.36, 0.27),
        (0.39, 0.23),
        (0.56, 0.3),
        (0.59, 0.33),
        (0.04, 0.54),
        (0.07, 0.57),
        (0.9, 0.4),
        (0.86, 0.6),
        (0.89, 0.63),
        (0.4, 0.86),
        (0.44, 0.9),
        (0.42, 0.72),
        (0.3, 0.6),
        (0.35, 0.37),
        (0.96, 0.24),
    ] {
        for k in 0..3 {
            tree(
                l,
                at(u, v) + p(k as f32 * 17.0 - 16.0, (k % 2) as f32 * 9.0),
                10.0,
                k,
            );
        }
    }
    scatter(l);
    road(l, &[(0.19, 0.38), (0.27, 0.5), (0.37, 0.59), (0.43, 0.56)]);
    road(l, &[(0.53, 0.54), (0.64, 0.5), (0.7, 0.42), (0.77, 0.37)]);
    road(l, &[(0.37, 0.59), (0.32, 0.68), (0.22, 0.78)]);
    road(l, &[(0.53, 0.54), (0.66, 0.6), (0.74, 0.72)]);
    road(
        l,
        &[(0.19, 0.38), (0.36, 0.3), (0.45, 0.33), (0.52, 0.22), (0.5, 0.12)],
    );
    // The river, inked along both banks, with ripples.
    let river: Vec<Vec2> = RIVER.iter().map(|&(u, v)| at(u, v)).collect();
    let river = ornament::curve(&river, false, 12);
    l.stroke(&river, 56.0, INK.alpha(0.8), false);
    l.stroke(&river, 52.0, Color::hex(0xe0cd96), false);
    l.stroke(&river, 44.0, WATER, false);
    l.stroke(&river, 22.0, Color::hex(0x6d9eb4), false);
    for (i, q) in river.iter().enumerate().skip(3).step_by(5) {
        let o = *q + p((i % 3) as f32 * 8.0 - 8.0, (i % 2) as f32 * 14.0 - 7.0);
        l.stroke(
            &[
                o + p(-8.0, 0.0),
                o + p(-3.0, -2.5),
                o + p(3.0, 0.0),
                o + p(8.0, -2.0),
            ],
            1.3,
            Color::rgba(235, 244, 240, 190),
            false,
        );
    }
    boat(l, at(0.14, 0.43));
    boat(l, at(0.56, 0.72));

    // Vale Keep on its crag.
    let k = at(0.19, 0.3);
    let crag = [
        k + p(-110.0, 56.0),
        k + p(-78.0, 8.0),
        k + p(-42.0, -4.0),
        k + p(48.0, -6.0),
        k + p(86.0, 16.0),
        k + p(112.0, 56.0),
        k + p(40.0, 66.0),
        k + p(-40.0, 62.0),
    ];
    outline(l, &crag, Color::hex(0x9c9378));
    for x in [-70.0, -30.0, 20.0, 64.0] {
        l.stroke(
            &[k + p(x, 16.0), k + p(x + 10.0, 36.0), k + p(x + 4.0, 56.0)],
            1.3,
            INK.alpha(0.6),
            false,
        );
    }
    tower(l, k + p(-12.0, -2.0), 24.0, 76.0, false);
    flag(l, k + p(-12.0, -84.0));
    outline(
        l,
        &[
            k + p(-64.0, 6.0),
            k + p(66.0, 6.0),
            k + p(66.0, -30.0),
            k + p(-64.0, -30.0),
        ],
        STONE,
    );
    for x in [-64.0, 66.0] {
        tower(l, k + p(x, 10.0), 13.0, 52.0, true);
    }
    tower(l, k + p(34.0, 8.0), 11.0, 46.0, true);
    l.circle(k + p(-18.0, -4.0), 10.0, INK);
    l.rect(Rect::new(k.x - 28.0, k.y - 4.0, 20.0, 10.0), INK);

    // Goldacre: windmill, barns and sheaves.
    let g = at(0.77, 0.31);
    outline(
        l,
        &[
            g + p(18.0, 4.0),
            g + p(52.0, 4.0),
            g + p(45.0, -52.0),
            g + p(25.0, -52.0),
        ],
        STONE,
    );
    outline(
        l,
        &[g + p(21.0, -52.0), g + p(35.0, -70.0), g + p(49.0, -52.0)],
        ROOF,
    );
    let hub = g + p(35.0, -50.0);
    for a in [0.6f32, 2.17, 3.74, 5.31] {
        let d = p(a.cos(), a.sin());
        let n = p(-d.y, d.x);
        l.stroke(&[hub, hub + d * 46.0], 2.0, INK, false);
        outline(
            l,
            &[
                hub + d * 12.0,
                hub + d * 46.0,
                hub + d * 46.0 + n * 13.0,
                hub + d * 12.0 + n * 13.0,
            ],
            Color::hex(0xf0e4c0),
        );
    }
    l.circle(hub, 4.0, INK);
    house(l, g + p(-46.0, 0.0), 17.0, ROOF);
    house(l, g + p(-8.0, 10.0), 13.0, Color::hex(0x8d6a34));
    for (x, y) in [(-70.0, 44.0), (-36.0, 52.0), (2.0, 46.0), (44.0, 56.0)] {
        outline(
            l,
            &[g + p(x - 9.0, y), g + p(x, y - 18.0), g + p(x + 9.0, y)],
            Color::hex(0xe8c35a),
        );
    }

    // Oakwood village, its chapel and timber yard.
    let o = at(0.18, 0.76);
    tower(l, o + p(16.0, -6.0), 11.0, 50.0, true);
    house(l, o + p(48.0, -4.0), 18.0, Color::hex(0x7d6a44));
    l.stroke(&[o + p(16.0, -84.0), o + p(16.0, -96.0)], 1.6, INK, false);
    l.stroke(&[o + p(11.0, -92.0), o + p(21.0, -92.0)], 1.6, INK, false);
    for (x, y, s) in [
        (-58.0, 6.0, 14.0),
        (-24.0, 24.0, 15.0),
        (30.0, 30.0, 13.0),
        (68.0, 22.0, 12.0),
        (-44.0, -30.0, 11.0),
    ] {
        house(l, o + p(x, y), s, Color::hex(0x9c7434));
    }
    for k in 0..4 {
        let c = o + p(-84.0 + k as f32 * 2.0, 40.0 - k as f32 * 6.0);
        l.stroke(&[c, c + p(30.0, 0.0)], 5.0, Color::hex(0x8a5a30), false);
    }
    for k in 0..3 {
        l.circle(
            o + p(-24.0 + k as f32 * 6.0, -16.0 - k as f32 * 13.0),
            5.0 + k as f32 * 2.0,
            Color::rgba(240, 236, 224, 150),
        );
    }
    // Sheep on the meadow.
    for (x, y) in [
        (650.0, 412.0),
        (672.0, 420.0),
        (694.0, 408.0),
        (680.0, 434.0),
        (390.0, 440.0),
        (410.0, 452.0),
    ] {
        l.circle(p(x, y), 6.0, Color::hex(0xf4eeda));
        l.circle(p(x - 6.0, y - 2.0), 2.8, INK);
    }

    // Crownmarket inside its wall, on the water.
    let c = at(0.77, 0.77);
    let ground = [
        c + p(-112.0, 34.0),
        c + p(-96.0, -50.0),
        c + p(30.0, -78.0),
        c + p(128.0, -40.0),
        c + p(120.0, 62.0),
        c + p(-30.0, 76.0),
    ];
    outline(l, &ground, Color::hex(0xd8c294));
    // Cathedral.
    outline(
        l,
        &[
            c + p(24.0, -34.0),
            c + p(82.0, -34.0),
            c + p(82.0, -62.0),
            c + p(53.0, -86.0),
            c + p(24.0, -62.0),
        ],
        STONE,
    );
    tower(l, c + p(90.0, -34.0), 10.0, 70.0, true);
    for (row, y) in [-26.0f32, 2.0, 30.0].into_iter().enumerate() {
        for i in 0..6 {
            let x = -74.0 + i as f32 * 33.0 + (row % 2) as f32 * 14.0;
            if row == 0 && x > 0.0 {
                continue;
            }
            house(
                l,
                c + p(x, y),
                11.0 + ((i + row) % 3) as f32 * 2.0,
                if (i + row) % 3 == 0 {
                    Color::hex(0x8c4034)
                } else {
                    ROOF
                },
            );
        }
    }
    // Wall, towers and gate facing the bridge road.
    outline(
        l,
        &[
            c + p(-112.0, 36.0),
            c + p(-30.0, 72.0),
            c + p(120.0, 58.0),
            c + p(120.0, 70.0),
            c + p(-30.0, 86.0),
            c + p(-112.0, 48.0),
        ],
        STONE,
    );
    for (x, y) in [
        (-112.0, 50.0),
        (-30.0, 88.0),
        (50.0, 82.0),
        (122.0, 72.0),
        (-98.0, -36.0),
    ] {
        tower(l, c + p(x, y), 9.0, 32.0, true);
    }
    l.circle(c + p(10.0, 74.0), 8.0, INK);
    for x in [-60.0, -34.0, 60.0] {
        l.stroke(
            &[c + p(x, 92.0), c + p(x, 108.0)],
            4.0,
            Color::hex(0x6d4a2a),
            false,
        );
    }

    // The Heron Bridge and its gatehouse.
    let b = at(0.47, 0.56);
    let deck = [
        b + p(-92.0, -6.0),
        b + p(92.0, -18.0),
        b + p(92.0, 8.0),
        b + p(-92.0, 20.0),
    ];
    outline(l, &deck, STONE);
    for i in 0..4 {
        let t = (i as f32 + 0.5) / 4.0;
        let base = deck[3].lerp(deck[2], t);
        let arch: Vec<Vec2> = (0..=10)
            .map(|j| {
                let a = std::f32::consts::PI * (1.0 - j as f32 / 10.0);
                base + p(a.cos() * 16.0, 2.0 - a.sin() * 17.0)
            })
            .collect();
        l.fill_poly(&arch, Color::hex(0x3d5f72));
        l.stroke(&arch, 2.0, INK, false);
    }
    tower(l, b + p(-92.0, 10.0), 12.0, 38.0, true);
    tower(l, b + p(92.0, -2.0), 12.0, 38.0, true);
    outline(
        l,
        &[
            b + p(-30.0, -10.0),
            b + p(30.0, -14.0),
            b + p(30.0, -50.0),
            b + p(-30.0, -46.0),
        ],
        STONE,
    );
    tower(l, b + p(-30.0, -6.0), 13.0, 62.0, true);
    tower(l, b + p(30.0, -10.0), 13.0, 62.0, true);
    flag(l, b + p(-30.0, -96.0));
    flag(l, b + p(30.0, -100.0));
    l.circle(b + p(0.0, -28.0), 11.0, INK);
    l.rect(Rect::new(b.x - 11.0, b.y - 28.0, 22.0, 17.0), INK);

    // Heron banners on the keep, the bridge gate and the town gate.
    for c in [
        k + p(-12.0, -40.0),
        b + p(-30.0, -34.0),
        b + p(30.0, -38.0),
        at(0.77, 0.77) + p(30.0, 68.0),
    ] {
        banner(l, c);
    }
}

fn compass_rose(l: &mut DrawList, r: Vec2) {
    l.circle(r, 42.0, Color::hex(0xe9d7a8));
    l.ring(r, 42.0, 2.0, INK);
    l.ring(r, 34.0, 1.0, INK.alpha(0.6));
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4 - std::f32::consts::FRAC_PI_2;
        let d = p(a.cos(), a.sin());
        let n = p(-d.y, d.x);
        let len = if i % 2 == 0 { 46.0 } else { 26.0 };
        let point = if i == 0 {
            theme::SEAL_RED
        } else {
            Color::hex(0x9a7430)
        };
        l.fill_poly(&[r + d * len, r + n * 7.0, r], point);
        l.fill_poly(&[r + d * len, r, r - n * 7.0], INK);
    }
    l.circle(r, 5.0, theme::GOLD);
}

/// Labels and targets in screen space, so names stay sharp and readable at every zoom.
fn overlays(cx: &mut Cx<'_>, origin: Vec2, k: f32, map_r: Rect) {
    let phone = cx.layout == Layout::Phone;
    let pin = |pl| {
        let v = data::place_at(pl);
        let c = origin + at(v.x, v.y) * k;
        (c, Rect::new(c.x - 30.0, c.y - 30.0, 60.0, 60.0))
    };
    // What a name must keep clear of: every pin, the zoom buttons and the names already set.
    let mut taken: Vec<Rect> = data::HOLDINGS.into_iter().map(|pl| pin(pl).1).collect();
    taken.push(Rect::new(map_r.max.x - 50.0, map_r.max.y - 102.0, 48.0, 100.0));
    let mut names: Vec<Rect> = Vec::new();
    for pl in data::HOLDINGS {
        let (c, target) = pin(pl);
        cx.hit(&format!("place-{}", pl.0), target, Tap::Place(pl), true);
        let selected = cx.sel.place == Some(pl);
        let name = data::place_name(pl);
        let st = TextStyle::new(
            cx.t(if phone { 16.0 } else { 18.0 }),
            Face::Medium,
            if selected { theme::INK_DARK } else { theme::IVORY },
        )
        .align(Align::Center);
        let w = cx.text.measure(name, &st, None).x + 26.0;
        let h = st.size * 1.55;
        let pad = ((48.0 - h) * 0.5).max(0.0);
        let tall = h + pad * 2.0;
        // Below the pin if there is room, else above or beside it; kept whole inside the frame.
        let place = |x: f32, y: f32| {
            let x = x.clamp(map_r.min.x + 8.0, (map_r.max.x - w - 8.0).max(map_r.min.x + 8.0));
            let y = y.clamp(
                map_r.min.y + 2.0,
                (map_r.max.y - tall - 2.0).max(map_r.min.y + 2.0),
            );
            Rect::new(x, y, w, tall)
        };
        let under = (52.0 * k.max(0.4)).max(31.0 + pad) - pad;
        let choices = [
            place(c.x - w * 0.5, c.y + under),
            place(c.x - w * 0.5, c.y - 31.0 - tall),
            place(c.x + 31.0, c.y - tall * 0.5),
            place(c.x - 31.0 - w, c.y - tall * 0.5),
            place(c.x - w * 0.5, c.y + under + tall),
            place(c.x - w * 0.5, c.y - 31.0 - tall * 2.0),
            place(c.x + 31.0, c.y + under),
            place(c.x - 31.0 - w, c.y + under),
            place(c.x + 31.0, c.y - 31.0 - tall),
            place(c.x - 31.0 - w, c.y - 31.0 - tall),
        ];
        let clear_of = |taken: &[Rect], r: &Rect| {
            taken.iter().all(|t| {
                r.max.x.min(t.max.x) - r.min.x.max(t.min.x) <= 1.0
                    || r.max.y.min(t.max.y) - r.min.y.max(t.min.y) <= 1.0
            })
        };
        // With no clear place the name is only drawn, at least off the other names, and its pin stays the
        // thing to press.
        let found = choices.into_iter().find(|r| clear_of(&taken, r));
        let padded = found
            .or_else(|| choices.into_iter().find(|r| clear_of(&names, r)))
            .unwrap_or(choices[0]);
        taken.extend(found);
        names.push(padded);
        let lr = Rect::new(padded.min.x, padded.min.y + pad, w, h);
        let fill = if selected { theme::PLAQUE_HI } else { theme::PANEL };
        ornament::pointed_plaque(cx.list, lr, fill, theme::GOLD_LIGHT);
        cx.label(lr, name, st);
        if found.is_some() {
            cx.hit(&format!("label-{}", pl.0), padded, Tap::Place(pl), true);
        }
        if pl == place::HERON_BRIDGE && !cx.world.tolls_active {
            let s = Vec2::new(lr.max.x + 4.0, lr.min.y);
            ornament::wax_seal(cx.list, s, 10.0, theme::SEAL_RED, ornament::Sym::Cross);
        }
    }
}

/// A close view of the holding, cut from the same drawing as the map.
fn picture(cx: &mut Cx<'_>, r: Rect, pl: PlaceId) {
    let v = data::place_at(pl);
    let focus = at(v.x, v.y) + Vec2::new(0.0, -20.0);
    let k = r.h() / 190.0;
    cx.list.push_clip(r);
    cx.list.push_xf(r.center() - focus * k, k);
    illustrate(cx.list);
    cx.list.pop_xf();
    let none = theme::PANEL.alpha(0.0);
    cx.list.rect_gradient(
        Rect::new(r.min.x, r.max.y - 36.0, r.w(), 37.0),
        none,
        none,
        theme::PANEL,
        theme::PANEL,
    );
    cx.list.pop_clip();
}

fn card(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let pl = cx.sel.place.unwrap_or(place::HERON_BRIDGE);
    let name = data::place_name(pl);
    let bh = if phone { 48.0 } else { 54.0 };
    let bridge = pl == place::HERON_BRIDGE;
    // The book and the way there; at the bridge the tolls share the book's row.
    let buttons = 2.0;
    let b1 = r.max.y - (bh + 4.0) * buttons;
    let mut y = r.min.y;
    if !phone {
        let img = Rect::new(r.min.x, y, r.w(), r.h() * 0.36);
        picture(cx, img, pl);
        y = img.max.y;
    }
    let title = cx.t(if phone { 18.0 } else { 30.0 });
    cx.label(
        Rect::new(r.min.x, y, r.w(), title * 1.3),
        name,
        TextStyle::new(title, Face::Medium, theme::IVORY).align(Align::Center),
    );
    y += title * 1.3;
    let small = cx.t(if phone { 16.0 } else { 17.0 });
    let lh = small * 1.34;
    if bridge {
        let tolls = if cx.world.tolls_active {
            "Active"
        } else {
            "Suspended"
        };
        cx.label(
            Rect::new(r.min.x, y, r.w(), lh),
            &format!("Toll status  \u{2022}  {tolls}"),
            TextStyle::new(small, Face::Italic, theme::IVORY).align(Align::Center),
        );
        y += lh;
    }
    y += 3.0;
    ornament::divider(cx.list, r.min.x + 8.0, r.max.x - 8.0, y, theme::GOLD);
    y += 5.0;

    // The bridge's income is its tolls that reach the house; the holdings' is their rent.
    let income = if bridge {
        cx.world.toll_month_received()
    } else {
        cx.world.income.get(&pl).copied().unwrap_or_default()
    };
    let mut rows: Vec<(Option<Icon>, &str, String, Color)> =
        vec![(Some(Icon::Coin), "Monthly income", income.words(), theme::IVORY)];
    if bridge && !cx.world.tolls_active {
        let with = cx.world.toll_month(true).0;
        rows.push((
            Some(Icon::Waves),
            "With tolls",
            format!("+{}", with.words()),
            theme::POSITIVE,
        ));
    }
    if pl == place::GOLDACRE {
        rows.push((
            None,
            "Grain stored",
            format!("{} measures", cx.world.grain.stock),
            theme::IVORY,
        ));
    }
    let homes = cx
        .world
        .residents()
        .filter(|(_, p)| p.alive && p.home.place() == pl)
        .count();
    if homes > 0 {
        rows.push((None, "Residents", format!("{homes}"), theme::IVORY));
        rows.push((
            None,
            "Household mood",
            format!("{:+}", cx.world.mood_of(pl)),
            theme::IVORY,
        ));
    }
    for (icon, label, value, color) in rows {
        if y + lh > b1 - 2.0 {
            break;
        }
        let x = r.min.x + 8.0;
        if let Some(i) = icon {
            super::super::widgets::draw_icon(
                cx.list,
                i,
                Vec2::new(x + 8.0, y + lh * 0.5),
                8.0,
                theme::GOLD_LIGHT,
            );
        }
        let ls = TextStyle::new(small, Face::Regular, theme::IVORY);
        let vs = TextStyle::new(small, Face::Medium, color).align(Align::Right);
        let row = Rect::new(x + 22.0, y, r.max.x - x - 30.0, lh);
        cx.label(row.split_left(row.w() * 0.62).0, label, ls);
        cx.label(row.split_left(row.w() * 0.5).1, &value, vs);
        y += lh;
    }

    // What presses on this holding, from what the player has heard.
    let demand = bridge
        && cx.world.knows(
            cx.world.player,
            |k| matches!(k, EventKind::DemandMade { by } if *by == BERAN),
        );
    let letter = bridge
        && cx.world.knows(
            cx.world.player,
            |k| matches!(k, EventKind::LetterRead { item: i, .. } if *i == item::YSABEL_LETTER),
        );
    let mut notes = Vec::new();
    if demand && !cx.world.council_done {
        notes.push(format!(
            "{} named his price for the vote.",
            common::short_name(cx, BERAN)
        ));
    }
    if letter {
        notes.push("Ysabel's letter disputes what reached the treasury from here.".to_string());
    }
    let winter = cx.world.now < bb_sim::Time::at(1463, 4, 1, 0, 0);
    if pl == place::GOLDACRE
        && winter
        && cx
            .world
            .knows(cx.world.player, |k| matches!(k, EventKind::Famine { .. }))
    {
        notes.push("The barns ran short this winter.".to_string());
    }
    let st = TextStyle::new(small, Face::Italic, theme::IVORY);
    for note in notes {
        let h = cx.layout(&note, &st, Some(r.w() - 48.0)).height;
        if y + h + 6.0 > b1 {
            break;
        }
        ornament::wax_seal(
            cx.list,
            Vec2::new(r.min.x + 20.0, y + h * 0.5 + 4.0),
            12.0,
            theme::RUST,
            ornament::Sym::Heron,
        );
        cx.paragraph(Rect::new(r.min.x + 40.0, y + 4.0, r.w() - 48.0, h), &note, st);
        y += h + 8.0;
    }

    let x = r.min.x + if phone { 0.0 } else { 8.0 };
    let w = r.w() - if phone { 0.0 } else { 16.0 };
    let mut by = b1;
    // Both open the page where the choice is made and each refusal says why.
    let book = if bridge {
        receipts::TOLLS
    } else if receipts::has_book(cx.world, pl) {
        receipts::HOLDING
    } else {
        receipts::TREASURY
    };
    let book = Tap::Seq(vec![Tap::Push(Screen::Receipts), Tap::Section(book)]);
    if bridge {
        // The claim is pressed by the heir, and the ledger of the tolls by anyone: each button names the screen it opens.
        let heir = cx.world.player == HUGH_VALE;
        let half = if heir { (w - 4.0) * 0.5 } else { w };
        if heir {
            let tap = Tap::Seq(vec![Tap::Push(Screen::Affairs), Tap::Section(affairs::BRIDGE)]);
            cx.button(
                "est-claim",
                Rect::new(x, by, half, bh),
                "The bridge claim",
                Btn::tap(tap),
            );
        }
        cx.button(
            "est-tolls",
            Rect::new(x + w - half, by, half, bh),
            "Toll ledger",
            Btn::tap(book),
        );
    } else {
        cx.button(
            "est-receipts",
            Rect::new(x, by, w, bh),
            "Receipts",
            Btn::tap(book).icon(Icon::Coin),
        );
    }
    by += bh + 4.0;
    let section = wait::section_of(pl);
    let travel = Tap::Seq(vec![Tap::Push(Screen::Travel), Tap::Section(section)]);
    cx.button(
        "est-travel",
        Rect::new(x, by, w, bh),
        "Travel there",
        Btn::tap(travel).icon(Icon::Pin),
    );
}
