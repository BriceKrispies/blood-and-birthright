//! Vector ornament: gold rules, plaques, oak scrollwork, wax seals, the heron shield and icons.
//! Everything here is drawn with the draw list, so it is antialiased and scales with the view.
use super::draw::{Color, DrawList, Rect};
use super::theme;
use glam::Vec2;

/// Two thin gold rules with notched (chamfered) corners, the frame of a panel.
pub fn gold_frame(list: &mut DrawList, r: Rect, notch: f32, color: Color) {
    let outer = notched(r, notch);
    list.stroke(&outer, 1.6, color, true);
    let inner = notched(r.inset(4.0), (notch - 4.0).max(2.0));
    list.stroke(&inner, 0.8, color.alpha(0.85), true);
    // A small diamond at each corner.
    let d = 3.2;
    for c in [
        r.min,
        Vec2::new(r.max.x, r.min.y),
        r.max,
        Vec2::new(r.min.x, r.max.y),
    ] {
        let p = [
            Vec2::new(c.x, c.y - d),
            Vec2::new(c.x + d, c.y),
            Vec2::new(c.x, c.y + d),
            Vec2::new(c.x - d, c.y),
        ];
        list.fill_poly(&p, color);
    }
}

fn notched(r: Rect, n: f32) -> Vec<Vec2> {
    let n = n.min(r.w() * 0.25).min(r.h() * 0.25).max(0.0);
    vec![
        Vec2::new(r.min.x + n, r.min.y),
        Vec2::new(r.max.x - n, r.min.y),
        Vec2::new(r.max.x, r.min.y + n),
        Vec2::new(r.max.x, r.max.y - n),
        Vec2::new(r.max.x - n, r.max.y),
        Vec2::new(r.min.x + n, r.max.y),
        Vec2::new(r.min.x, r.max.y - n),
        Vec2::new(r.min.x, r.min.y + n),
    ]
}

/// A horizontal rule with a small diamond at its centre, as between sections.
pub fn divider(list: &mut DrawList, x0: f32, x1: f32, y: f32, color: Color) {
    let c = (x0 + x1) * 0.5;
    list.stroke(&[Vec2::new(x0, y), Vec2::new(c - 6.0, y)], 0.9, color, false);
    list.stroke(&[Vec2::new(c + 6.0, y), Vec2::new(x1, y)], 0.9, color, false);
    let p = [
        Vec2::new(c, y - 3.0),
        Vec2::new(c + 3.0, y),
        Vec2::new(c, y + 3.0),
        Vec2::new(c - 3.0, y),
    ];
    list.fill_poly(&p, color);
}

/// A plaque with pointed ends. Used for titles and the selected tab.
pub fn pointed_plaque(list: &mut DrawList, r: Rect, fill: Color, rim: Color) {
    let p = (r.h() * 0.5).min(r.w() * 0.25);
    let cy = r.center().y;
    let pts = [
        Vec2::new(r.min.x, cy),
        Vec2::new(r.min.x + p, r.min.y),
        Vec2::new(r.max.x - p, r.min.y),
        Vec2::new(r.max.x, cy),
        Vec2::new(r.max.x - p, r.max.y),
        Vec2::new(r.min.x + p, r.max.y),
    ];
    list.fill_poly(&pts, fill);
    list.stroke(&pts, 1.3, rim, true);
}

/// A leaf-and-stem sprig from `origin` along `dir`, with lobed oak leaves in gold and rust.
/// `scale` is in dp per unit length (unit length 100 dp).
pub fn oak_sprig(list: &mut DrawList, origin: Vec2, dir: Vec2, length: f32, bend: f32, scale: f32) {
    let dir = dir.normalize_or_zero();
    let side = Vec2::new(-dir.y, dir.x);
    let steps = 24;
    let spine: Vec<Vec2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            origin + dir * (length * t) + side * (bend * (std::f32::consts::PI * t).sin() * length)
        })
        .collect();
    list.stroke(
        &spine,
        (1.6 * scale).max(1.0),
        theme::LEAF_GOLD.mix(theme::GOLD_DARK, 0.3),
        false,
    );
    let leaves = 6;
    for k in 0..leaves {
        let t = 0.18 + 0.8 * k as f32 / leaves as f32;
        let idx = ((t * steps as f32) as usize).min(steps);
        let base = spine[idx];
        let tangent = (spine[(idx + 1).min(steps)] - spine[idx.saturating_sub(1)]).normalize_or_zero();
        let nrm = Vec2::new(-tangent.y, tangent.x);
        let len = length * 0.19 * (1.0 - 0.45 * t) * scale.max(0.5);
        let rust = k % 3 == 1;
        let fill = if rust { theme::RUST } else { theme::LEAF_GOLD };
        for s in [1.0f32, -1.0] {
            let axis = (tangent * 0.7 + nrm * (0.7 * s)).normalize_or_zero();
            let perp = Vec2::new(-axis.y, axis.x);
            let mut outline = Vec::with_capacity(20);
            for j in 0..=9 {
                let u = j as f32 / 9.0;
                let w = (std::f32::consts::PI * u).sin().powf(0.8)
                    * len
                    * 0.42
                    * (1.0 + 0.22 * (3.0 * std::f32::consts::PI * u).sin().abs());
                outline.push(base + axis * (len * u) + perp * w);
            }
            for j in (0..=9).rev() {
                let u = j as f32 / 9.0;
                let w = (std::f32::consts::PI * u).sin().powf(0.8)
                    * len
                    * 0.42
                    * (1.0 + 0.22 * (3.0 * std::f32::consts::PI * u).sin().abs());
                outline.push(base + axis * (len * u) - perp * w);
            }
            list.fill_poly(&outline, fill.alpha(0.95));
        }
    }
}

/// Symbols pressed into wax.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sym {
    Heron,
    Check,
    Cross,
    Question,
}

/// A wax seal: a dark rim, a coloured face, a pressed symbol.
pub fn wax_seal(list: &mut DrawList, c: Vec2, r: f32, face: Color, sym: Sym) {
    list.circle(c + Vec2::new(0.0, r * 0.08), r, Color::rgba(20, 8, 4, 120));
    list.circle(c, r, face.mix(Color::hex(0x000000), 0.35));
    list.circle(c, r * 0.9, face);
    list.ring(
        c,
        r * 0.74,
        (r * 0.07).max(0.8),
        face.mix(Color::hex(0xffffff), 0.25).alpha(0.7),
    );
    let ink = face.mix(Color::hex(0x000000), 0.55);
    match sym {
        Sym::Heron => {
            let s = r * 0.7;
            let pts: Vec<Vec2> = HERON.iter().map(|&(x, y)| c + Vec2::new(x, y) * s).collect();
            list.fill_poly(&pts, ink);
            list.stroke(
                &[c + Vec2::new(0.05, 0.22) * s, c + Vec2::new(0.02, 0.62) * s],
                s * 0.06,
                ink,
                false,
            );
            list.stroke(
                &[c + Vec2::new(0.16, 0.2) * s, c + Vec2::new(0.18, 0.62) * s],
                s * 0.06,
                ink,
                false,
            );
        }
        Sym::Check => check(list, c, r * 0.5, ink),
        Sym::Cross => cross(list, c, r * 0.42, ink),
        Sym::Question => {
            list.ring(c - Vec2::new(0.0, r * 0.25), r * 0.22, r * 0.12, ink);
            list.circle(c + Vec2::new(0.0, r * 0.42), r * 0.1, ink);
        }
    }
}

/// A heron in profile facing right, in unit coordinates (roughly -1..1).
const HERON: [(f32, f32); 17] = [
    (-0.62, 0.12),
    (-0.42, -0.10),
    (-0.12, -0.16),
    (0.10, -0.28),
    (0.26, -0.50),
    (0.42, -0.70),
    (0.52, -0.76),
    (0.60, -0.70),
    (0.98, -0.56),
    (0.60, -0.60),
    (0.52, -0.54),
    (0.38, -0.30),
    (0.26, 0.00),
    (0.16, 0.14),
    (-0.10, 0.18),
    (-0.40, 0.24),
    (-0.60, 0.20),
];

/// The house shield: a flat top with notched corners running to a point, gold rim, heron in gold.
pub fn heron_shield(list: &mut DrawList, r: Rect) {
    let w = r.w();
    let h = r.h();
    let (x0, y0) = (r.min.x, r.min.y);
    let outline = |k: f32| -> Vec<Vec2> {
        let mut pts = vec![
            Vec2::new(x0 + w * 0.0, y0 + h * 0.10),
            Vec2::new(x0 + w * 0.5, y0 - h * 0.02 * k),
            Vec2::new(x0 + w, y0 + h * 0.10),
            Vec2::new(x0 + w, y0 + h * 0.52),
        ];
        for j in 1..=8 {
            let t = j as f32 / 8.0;
            let x = x0 + w * (1.0 - t * 0.5);
            let y = y0 + h * (0.52 + 0.48 * t * t);
            pts.push(Vec2::new(x, y));
        }
        pts.push(Vec2::new(x0 + w * 0.5, y0 + h));
        for j in (0..=8).rev() {
            let t = j as f32 / 8.0;
            let x = x0 + w * (0.5 - t * 0.5);
            let y = y0 + h * (0.52 + 0.48 * t * t);
            pts.push(Vec2::new(x, y));
        }
        pts.push(Vec2::new(x0, y0 + h * 0.52));
        pts
    };
    let shape = outline(1.0);
    list.fill_poly(&shape, theme::HERON_BLUE);
    list.stroke(&shape, (w * 0.035).max(1.2), theme::GOLD, true);
    let inner = outline(1.0)
        .iter()
        .map(|p| r.center() + (*p - r.center()) * 0.82)
        .collect::<Vec<_>>();
    list.stroke(&inner, 0.8, theme::GOLD_DARK, true);
    let c = r.center() + Vec2::new(0.0, -h * 0.04);
    let s = w * 0.36;
    let pts: Vec<Vec2> = HERON.iter().map(|&(x, y)| c + Vec2::new(x, y) * s).collect();
    list.fill_poly(&pts, theme::GOLD);
    list.stroke(
        &[c + Vec2::new(0.05, 0.22) * s, c + Vec2::new(0.02, 0.62) * s],
        s * 0.06,
        theme::GOLD,
        false,
    );
    list.stroke(
        &[c + Vec2::new(0.16, 0.2) * s, c + Vec2::new(0.18, 0.62) * s],
        s * 0.06,
        theme::GOLD,
        false,
    );
}

pub fn check(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    list.stroke(
        &[
            c + Vec2::new(-s, 0.0),
            c + Vec2::new(-s * 0.3, s * 0.7),
            c + Vec2::new(s, -s * 0.6),
        ],
        (s * 0.34).max(1.2),
        color,
        false,
    );
}

pub fn cross(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    let w = (s * 0.3).max(1.2);
    list.stroke(&[c + Vec2::new(-s, -s), c + Vec2::new(s, s)], w, color, false);
    list.stroke(&[c + Vec2::new(s, -s), c + Vec2::new(-s, s)], w, color, false);
}

/// An envelope with its flap, in the given rectangle.
pub fn envelope(list: &mut DrawList, r: Rect, paper: Color, line: Color) {
    list.rect(r, paper);
    list.stroke(
        &[
            r.min,
            Vec2::new(r.center().x, r.center().y + r.h() * 0.1),
            Vec2::new(r.max.x, r.min.y),
            r.max,
            r.min.with_y(r.max.y),
            Vec2::new(r.min.x, r.max.y),
        ],
        0.9,
        line,
        false,
    );
    list.stroke(
        &[
            r.min,
            r.center() + Vec2::new(0.0, r.h() * 0.1),
            Vec2::new(r.max.x, r.min.y),
        ],
        0.9,
        line,
        false,
    );
}

/// A coin: a gold disc with a rim.
pub fn coin(list: &mut DrawList, c: Vec2, r: f32) {
    list.circle(c, r, theme::GOLD_DARK);
    list.circle(c, r * 0.86, theme::GOLD);
    list.ring(c, r * 0.6, (r * 0.12).max(0.8), theme::GOLD_LIGHT);
}

/// A chevron pointing right, `s` dp tall.
pub fn chevron_right(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    list.stroke(
        &[
            c + Vec2::new(-s * 0.4, -s * 0.6),
            c + Vec2::new(s * 0.4, 0.0),
            c + Vec2::new(-s * 0.4, s * 0.6),
        ],
        (s * 0.16).max(1.2),
        color,
        false,
    );
}

/// A map pin: a teardrop with a hole.
pub fn pin(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    let mut pts = Vec::new();
    for i in 0..=16 {
        let a = std::f32::consts::PI * (0.5 + 2.0 * i as f32 / 16.0);
        pts.push(c + Vec2::new(a.cos(), a.sin()) * s * 0.5 + Vec2::new(0.0, -s * 0.3));
    }
    pts.push(c + Vec2::new(0.0, s * 0.6));
    list.fill_poly(&pts, color);
    list.circle(c + Vec2::new(0.0, -s * 0.3), s * 0.18, theme::PANEL_LO);
}

/// Two interlocked rings, the mark of a marriage.
pub fn rings(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    list.ring(c - Vec2::new(s * 0.3, 0.0), s * 0.45, (s * 0.18).max(1.0), color);
    list.ring(c + Vec2::new(s * 0.3, 0.0), s * 0.45, (s * 0.18).max(1.0), color);
}

/// A wave: the river toll mark.
pub fn waves(list: &mut DrawList, r: Rect, color: Color) {
    for row in 0..2 {
        let y0 = r.min.y + r.h() * (0.35 + 0.35 * row as f32);
        let pts: Vec<Vec2> = (0..=16)
            .map(|i| {
                let t = i as f32 / 16.0;
                Vec2::new(
                    r.min.x + r.w() * t,
                    y0 + (t * std::f32::consts::TAU * 1.5).sin() * r.h() * 0.12,
                )
            })
            .collect();
        list.stroke(&pts, (r.h() * 0.12).max(1.2), color, false);
    }
}

/// A crown: the sign of the Crown.
pub fn crown(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    let pts = [
        c + Vec2::new(-s, s * 0.5),
        c + Vec2::new(-s, -s * 0.5),
        c + Vec2::new(-s * 0.4, s * 0.1),
        c + Vec2::new(0.0, -s * 0.7),
        c + Vec2::new(s * 0.4, s * 0.1),
        c + Vec2::new(s, -s * 0.5),
        c + Vec2::new(s, s * 0.5),
    ];
    list.fill_poly(&pts, color);
}

/// A bound book, closed, for the Journal mark.
pub fn book(list: &mut DrawList, r: Rect, cover: Color, page: Color) {
    list.rect(r, cover);
    list.rect(r.inset(r.h() * 0.12), page);
}

/// A heart, for opinion.
pub fn heart(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    let mut pts = Vec::new();
    for i in 0..=24 {
        let t = i as f32 / 24.0 * std::f32::consts::TAU;
        let x = 16.0 * t.sin().powi(3);
        let y = -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
        pts.push(c + Vec2::new(x, y) * (s / 34.0));
    }
    list.fill_poly(&pts, color);
}
