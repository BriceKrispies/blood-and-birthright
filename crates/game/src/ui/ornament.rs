//! Vector ornament: gold rules and filigree, woven panels, plaques, oak scrollwork, wax seals, the heron
//! and lion of the two houses, key caps and icons. Everything is drawn with the draw list, so it is
//! antialiased and scales with the view.
use super::draw::{Color, DrawList, Rect, round_rect_points};
use super::theme;
use glam::Vec2;

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// A smooth curve through the points (Catmull-Rom), `per` samples per span.
pub fn curve(p: &[Vec2], closed: bool, per: usize) -> Vec<Vec2> {
    let n = p.len();
    if n < 3 {
        return p.to_vec();
    }
    let at = |i: isize| -> Vec2 {
        if closed {
            p[i.rem_euclid(n as isize) as usize]
        } else {
            p[i.clamp(0, n as isize - 1) as usize]
        }
    };
    let spans = if closed { n } else { n - 1 };
    let mut out = Vec::with_capacity(spans * per + 1);
    for s in 0..spans as isize {
        let (a, b, c, d) = (at(s - 1), at(s), at(s + 1), at(s + 2));
        for k in 0..per {
            let t = k as f32 / per as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(
                (b * 2.0
                    + (c - a) * t
                    + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2
                    + (b * 3.0 - a - c * 3.0 + d) * t3)
                    * 0.5,
            );
        }
    }
    if !closed {
        out.push(p[n - 1]);
    }
    out
}

/// A filled smooth closed shape.
pub fn blob(list: &mut DrawList, pts: &[Vec2], color: Color) {
    list.fill_poly(&curve(pts, true, 6), color);
}

/// A stroke along a smooth curve whose width runs from `w0` to `w1`.
pub fn taper(list: &mut DrawList, pts: &[Vec2], w0: f32, w1: f32, color: Color) {
    let c = curve(pts, false, 8);
    let n = c.len();
    if n < 2 {
        return;
    }
    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);
    for i in 0..n {
        let d = (c[(i + 1).min(n - 1)] - c[i.saturating_sub(1)]).normalize_or_zero();
        let nrm = v(-d.y, d.x);
        let w = w0 + (w1 - w0) * i as f32 / (n - 1) as f32;
        left.push(c[i] + nrm * (w * 0.5));
        right.push(c[i] - nrm * (w * 0.5));
    }
    // Filled quad by quad, so tight curls cannot fold the outline over itself.
    for i in 0..n - 1 {
        list.fill_poly(&[left[i], left[i + 1], right[i + 1], right[i]], color);
    }
}

fn notched(r: Rect, n: f32) -> Vec<Vec2> {
    let n = n.min(r.w() * 0.25).min(r.h() * 0.25).max(0.0);
    // Corners bitten inward, as the references cut them.
    let mut out = Vec::new();
    let corners = [
        (v(r.max.x, r.min.y), 180.0f32, 90.0f32),
        (r.max, 270.0, 180.0),
        (v(r.min.x, r.max.y), 360.0, 270.0),
        (r.min, 90.0, 0.0),
    ];
    for (c, a0, a1) in corners {
        for k in 0..=6 {
            let a = (a0 + (a1 - a0) * k as f32 / 6.0).to_radians();
            out.push(c + v(a.cos(), a.sin()) * n);
        }
    }
    out
}

/// Two thin gold rules with bitten corners, the frame of a panel.
pub fn gold_frame(list: &mut DrawList, r: Rect, notch: f32, color: Color) {
    list.stroke(&notched(r, notch), 1.5, color, true);
    list.stroke(
        &notched(r.inset(3.5), (notch - 2.0).max(2.0)),
        0.7,
        color.alpha(0.75),
        true,
    );
    let d = (notch * 0.2).clamp(1.4, 2.4);
    for (c, s) in [
        (r.min, v(1.0, 1.0)),
        (v(r.max.x, r.min.y), v(-1.0, 1.0)),
        (r.max, v(-1.0, -1.0)),
        (v(r.min.x, r.max.y), v(1.0, -1.0)),
    ] {
        diamond(list, c + s * (notch * 0.42), d, color);
    }
}

pub fn diamond(list: &mut DrawList, c: Vec2, d: f32, color: Color) {
    list.fill_poly(
        &[c - v(0.0, d), c + v(d, 0.0), c + v(0.0, d), c - v(d, 0.0)],
        color,
    );
}

/// Gold scrollwork filling a corner. `dir` points from the corner into the panel, each part ±1.
pub fn filigree(list: &mut DrawList, corner: Vec2, dir: Vec2, size: f32, color: Color) {
    let p = |x: f32, y: f32| corner + v(x * dir.x, y * dir.y) * size;
    let w = (size * 0.045).max(0.9);
    for flip in [false, true] {
        let q = |x: f32, y: f32| if flip { p(y, x) } else { p(x, y) };
        taper(
            list,
            &[q(0.14, 0.14), q(0.45, 0.09), q(0.75, 0.13), q(1.0, 0.08)],
            w * 1.5,
            w * 0.4,
            color,
        );
        taper(
            list,
            &[
                q(0.3, 0.11),
                q(0.45, 0.24),
                q(0.56, 0.27),
                q(0.6, 0.2),
                q(0.53, 0.17),
            ],
            w,
            w * 0.3,
            color,
        );
        leaf(list, q(0.62, 0.12), q(0.82, 0.22), size * 0.07, color);
        leaf(list, q(0.24, 0.13), q(0.33, 0.33), size * 0.09, color);
    }
    leaf(list, p(0.12, 0.12), p(0.36, 0.36), size * 0.1, color);
    list.circle(p(0.13, 0.13), w * 1.3, color);
}

/// A pointed leaf from `a` to `b`, `half` wide on each side.
pub fn leaf(list: &mut DrawList, a: Vec2, b: Vec2, half: f32, color: Color) {
    let d = b - a;
    let n = v(-d.y, d.x).normalize_or_zero();
    let mut pts = Vec::with_capacity(16);
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        let w = (std::f32::consts::PI * t).sin().powf(0.85) * half;
        pts.push(a + d * t + n * w);
    }
    for i in (1..8).rev() {
        let t = i as f32 / 8.0;
        let w = (std::f32::consts::PI * t).sin().powf(0.85) * half;
        pts.push(a + d * t - n * w);
    }
    list.fill_poly(&pts, color);
}

/// A horizontal rule with a knot at its centre, as between sections.
pub fn divider(list: &mut DrawList, x0: f32, x1: f32, y: f32, color: Color) {
    let c = (x0 + x1) * 0.5;
    let gap = 9.0;
    list.stroke(&[v(x0 + 3.0, y), v(c - gap, y)], 0.9, color, false);
    list.stroke(&[v(c + gap, y), v(x1 - 3.0, y)], 0.9, color, false);
    diamond(list, v(c, y), 3.6, color);
    for s in [-1.0f32, 1.0] {
        list.ring(v(c + s * 6.0, y), 2.0, 0.9, color);
        diamond(list, v(if s < 0.0 { x0 } else { x1 }, y), 2.0, color);
    }
}

/// A plaque with pointed ends. Used for titles and the selected tab.
pub fn pointed_plaque(list: &mut DrawList, r: Rect, fill: Color, rim: Color) {
    let p = (r.h() * 0.5).min(r.w() * 0.25);
    let cy = r.center().y;
    let shape = |r: Rect, p: f32| {
        vec![
            v(r.min.x, cy),
            v(r.min.x + p * 0.55, r.min.y + r.h() * 0.2),
            v(r.min.x + p, r.min.y),
            v(r.max.x - p, r.min.y),
            v(r.max.x - p * 0.55, r.min.y + r.h() * 0.2),
            v(r.max.x, cy),
            v(r.max.x - p * 0.55, r.max.y - r.h() * 0.2),
            v(r.max.x - p, r.max.y),
            v(r.min.x + p, r.max.y),
            v(r.min.x + p * 0.55, r.max.y - r.h() * 0.2),
        ]
    };
    let pts = shape(r, p);
    list.fill_poly(&pts, fill);
    list.stroke(&pts, 1.4, rim, true);
    if r.h() >= 24.0 {
        list.stroke(&shape(r.inset(3.0), p - 3.0), 0.7, rim.alpha(0.6), true);
    }
    diamond(list, v(r.min.x - 2.0, cy), 3.0, rim);
    diamond(list, v(r.max.x + 2.0, cy), 3.0, rim);
}

/// The cloth of a panel: a deep blue gradient with a faint damask lattice.
pub fn weave(list: &mut DrawList, r: Rect, top: Color, bottom: Color) {
    list.rect_gradient(r, top, top, bottom, bottom);
    list.push_clip(r);
    let step = 11.0;
    let ink = Color::rgba(150, 180, 210, 9);
    let span = r.w() + r.h();
    let mut d = 0.0;
    while d < span {
        list.stroke(&[r.min + v(d, 0.0), r.min + v(d - r.h(), r.h())], 1.0, ink, false);
        list.stroke(&[r.min + v(d - r.h(), 0.0), r.min + v(d, r.h())], 1.0, ink, false);
        d += step;
    }
    // Edges fall into shade.
    let e = (r.w().min(r.h()) * 0.12).min(40.0);
    let (dark, none) = (Color::rgba(0, 0, 0, 90), Color::NONE);
    let (l, t) = (r.min.x, r.min.y);
    list.rect_gradient(Rect::new(l, t, e, r.h()), dark, none, none, dark);
    list.rect_gradient(Rect::new(r.max.x - e, t, e, r.h()), none, dark, dark, none);
    list.rect_gradient(Rect::new(l, t, r.w(), e), dark, dark, none, none);
    list.rect_gradient(Rect::new(l, r.max.y - e, r.w(), e), none, none, dark, dark);
    list.pop_clip();
}

/// An oak leaf with lobed edges from `base` along `axis`.
pub fn oak_leaf(list: &mut DrawList, base: Vec2, axis: Vec2, len: f32, fill: Color) {
    let axis = axis.normalize_or_zero();
    let perp = v(-axis.y, axis.x);
    let width = |u: f32| {
        (std::f32::consts::PI * u).sin().max(0.0).powf(0.6)
            * len
            * 0.27
            * (1.0 + 0.42 * (3.5 * std::f32::consts::TAU * u * 0.5).sin().abs() - 0.22)
    };
    let mut outline = Vec::with_capacity(32);
    for j in 0..=16 {
        let u = j as f32 / 16.0;
        outline.push(base + axis * (len * u) + perp * width(u));
    }
    for j in (1..16).rev() {
        let u = j as f32 / 16.0;
        outline.push(base + axis * (len * u) - perp * width(u));
    }
    list.fill_poly(&outline, fill);
    list.stroke(
        &[base, base + axis * (len * 0.75)],
        (len * 0.025).max(0.6),
        fill.mix(Color::hex(0x000000), 0.35),
        false,
    );
}

/// A leaf-and-stem sprig from `origin` along `dir`, with lobed oak leaves in gold and rust.
/// `scale` is in dp per unit length (unit length 100 dp).
pub fn oak_sprig(list: &mut DrawList, origin: Vec2, dir: Vec2, length: f32, bend: f32, scale: f32) {
    let dir = dir.normalize_or_zero();
    let side = v(-dir.y, dir.x);
    let steps = 16;
    let spine: Vec<Vec2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            origin + dir * (length * t) + side * (bend * (std::f32::consts::PI * t).sin() * length)
        })
        .collect();
    let gold = theme::LEAF_GOLD.mix(theme::GOLD_DARK, 0.25);
    taper(list, &spine, (2.4 * scale).max(1.2), 0.7, gold);
    let leaves = 5;
    let len = length * 0.2;
    for k in 0..leaves {
        let t = 0.14 + 0.72 * k as f32 / leaves as f32;
        let idx = ((t * steps as f32) as usize).min(steps - 1);
        let base = spine[idx];
        let tangent = (spine[idx + 1] - base).normalize_or_zero();
        let nrm = v(-tangent.y, tangent.x);
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let fill = if k % 4 == 2 { theme::RUST } else { theme::LEAF_GOLD };
        oak_leaf(
            list,
            base,
            tangent * 0.8 + nrm * (0.75 * s),
            len * (1.0 - 0.3 * t),
            fill,
        );
        oak_leaf(list, base, tangent * 0.9 - nrm * (0.6 * s), len * 0.6, gold);
        list.ring(base - nrm * (len * 0.3 * s), len * 0.07, 0.8, gold);
    }
    oak_leaf(list, spine[steps - 1], dir, len * 0.8, theme::LEAF_GOLD);
}

/// Scrolling oak foliage in one corner of a great panel, running along both edges.
pub fn corner_foliage(list: &mut DrawList, corner: Vec2, dir: Vec2, size: f32) {
    let p = |x: f32, y: f32| corner + v(x * dir.x, y * dir.y) * size;
    oak_sprig(
        list,
        p(0.05, 0.05),
        v(dir.x, dir.y * 0.04),
        size,
        0.07 * dir.x * dir.y,
        1.0,
    );
    oak_sprig(
        list,
        p(0.05, 0.05),
        v(dir.x * 0.04, dir.y),
        size,
        -0.07 * dir.x * dir.y,
        1.0,
    );
    for (a, b) in [((0.1, 0.1), (0.34, 0.3)), ((0.1, 0.1), (0.3, 0.36))] {
        oak_leaf(
            list,
            p(a.0, a.1),
            p(b.0, b.1) - p(a.0, a.1),
            size * 0.2,
            theme::RUST,
        );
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

/// A wax seal: an irregular rim, a coloured face, a pressed symbol.
pub fn wax_seal(list: &mut DrawList, c: Vec2, r: f32, face: Color, sym: Sym) {
    list.circle(c + v(0.0, r * 0.12), r, Color::rgba(10, 4, 2, 120));
    let rim: Vec<Vec2> = (0..36)
        .map(|i| {
            let a = i as f32 / 36.0 * std::f32::consts::TAU;
            let k = 1.0 + 0.05 * (a * 7.0).sin() + 0.03 * (a * 3.0).cos();
            c + v(a.cos(), a.sin()) * r * k
        })
        .collect();
    list.fill_poly(&rim, face.mix(Color::hex(0x000000), 0.25));
    list.circle(c, r * 0.82, face);
    list.ring(
        c,
        r * 0.72,
        (r * 0.08).max(0.8),
        face.mix(Color::hex(0xffffff), 0.3).alpha(0.75),
    );
    let ink = face.mix(Color::hex(0x000000), 0.6);
    let light = face.mix(Color::hex(0xffffff), 0.82);
    match sym {
        Sym::Heron => heron(list, c + v(0.0, r * 0.02), r * 1.25, light.mix(face, 0.45)),
        Sym::Check => check(list, c, r * 0.46, light),
        Sym::Cross => cross(list, c, r * 0.34, light),
        Sym::Question => {
            let w = (r * 0.17).max(1.2);
            let q = |x: f32, y: f32| c + v(x, y) * r;
            list.stroke(
                &curve(
                    &[
                        q(-0.24, -0.25),
                        q(-0.02, -0.46),
                        q(0.25, -0.27),
                        q(0.02, -0.02),
                        q(0.0, 0.18),
                    ],
                    false,
                    6,
                ),
                w,
                ink,
                false,
            );
            list.circle(q(0.0, 0.42), w * 0.65, ink);
        }
    }
}

/// The heron of House Vale, standing, facing left, `h` tall and centred on `c`.
pub fn heron(list: &mut DrawList, c: Vec2, h: f32, color: Color) {
    let p = |x: f32, y: f32| c + v(x, y) * h;
    let line = (h * 0.022).max(0.6);
    // Legs and feet.
    for (hip, knee, foot) in [
        ((0.0, 0.12), (0.05, 0.29), (0.01, 0.46)),
        ((0.09, 0.11), (0.13, 0.28), (0.12, 0.46)),
    ] {
        let (a, b, f) = (p(hip.0, hip.1), p(knee.0, knee.1), p(foot.0, foot.1));
        list.stroke(&[a, b, f], line, color, false);
        for toe in [(-0.09, 0.025), (-0.03, 0.04), (0.05, 0.025)] {
            list.stroke(&[f, f + v(toe.0, toe.1) * h], line * 0.8, color, false);
        }
    }
    // Body and folded wing, running into the tail.
    blob(
        list,
        &[
            p(-0.12, -0.07),
            p(0.02, -0.1),
            p(0.17, -0.03),
            p(0.27, 0.09),
            p(0.34, 0.22),
            p(0.2, 0.16),
            p(0.06, 0.17),
            p(-0.07, 0.11),
            p(-0.13, 0.02),
        ],
        color,
    );
    // The long S of the neck.
    taper(
        list,
        &[
            p(-0.07, 0.01),
            p(-0.14, -0.1),
            p(-0.04, -0.2),
            p(0.03, -0.29),
            p(-0.03, -0.38),
            p(-0.1, -0.39),
        ],
        h * 0.12,
        h * 0.05,
        color,
    );
    blob(
        list,
        &[p(-0.05, -0.43), p(-0.1, -0.445), p(-0.16, -0.39), p(-0.09, -0.36)],
        color,
    );
    list.fill_poly(&[p(-0.13, -0.415), p(-0.38, -0.33), p(-0.13, -0.375)], color);
    // The crest.
    taper(
        list,
        &[p(-0.08, -0.43), p(0.02, -0.46), p(0.11, -0.42)],
        h * 0.025,
        h * 0.006,
        color,
    );
}

/// The lion of the Crown, rampant, facing left, `h` tall and centred on `c`.
pub fn lion(list: &mut DrawList, c: Vec2, h: f32, color: Color) {
    let p = |x: f32, y: f32| c + v(x, y) * h;
    // Hind legs.
    taper(
        list,
        &[p(0.08, 0.14), p(-0.04, 0.27), p(0.04, 0.38), p(-0.1, 0.44)],
        h * 0.13,
        h * 0.06,
        color,
    );
    taper(
        list,
        &[p(0.13, 0.17), p(0.2, 0.3), p(0.15, 0.42), p(0.05, 0.47)],
        h * 0.12,
        h * 0.05,
        color,
    );
    // Body, rearing.
    blob(
        list,
        &[
            p(-0.14, -0.2),
            p(0.02, -0.16),
            p(0.17, 0.08),
            p(0.18, 0.2),
            p(0.06, 0.23),
            p(-0.04, 0.07),
            p(-0.17, -0.07),
        ],
        color,
    );
    // Forelegs raised, with claws.
    taper(
        list,
        &[p(-0.1, -0.08), p(-0.24, -0.02), p(-0.3, -0.13)],
        h * 0.1,
        h * 0.055,
        color,
    );
    taper(
        list,
        &[p(-0.09, -0.17), p(-0.2, -0.24), p(-0.33, -0.3)],
        h * 0.09,
        h * 0.05,
        color,
    );
    for paw in [(-0.3, -0.14), (-0.33, -0.3), (-0.1, 0.44), (0.05, 0.47)] {
        for k in [-1.0f32, 0.0, 1.0] {
            let a = p(paw.0, paw.1);
            leaf(list, a, a + v(-0.07, k * 0.035) * h, h * 0.012, color);
        }
    }
    // Mane in locks, head and open jaws.
    let head = p(-0.09, -0.28);
    for i in 0..9 {
        let a = -2.3 + i as f32 * 0.55;
        let d = v(a.cos(), a.sin());
        leaf(
            list,
            head + d * (h * 0.05),
            head + d * (h * 0.19) + v(0.02, 0.03) * h,
            h * 0.04,
            color,
        );
    }
    list.circle(head, h * 0.1, color);
    list.fill_poly(
        &[p(-0.13, -0.35), p(-0.27, -0.33), p(-0.26, -0.29), p(-0.15, -0.27)],
        color,
    );
    list.fill_poly(
        &[p(-0.14, -0.27), p(-0.25, -0.24), p(-0.22, -0.21), p(-0.11, -0.2)],
        color,
    );
    leaf(list, p(-0.07, -0.36), p(-0.02, -0.46), h * 0.025, color);
    // Tail, curling up behind.
    taper(
        list,
        &[
            p(0.15, 0.15),
            p(0.3, 0.08),
            p(0.3, -0.08),
            p(0.2, -0.17),
            p(0.24, -0.3),
            p(0.34, -0.33),
        ],
        h * 0.045,
        h * 0.028,
        color,
    );
    leaf(list, p(0.3, -0.31), p(0.43, -0.44), h * 0.05, color);
}

/// The outline of a heater shield filling `r`.
pub fn shield_points(r: Rect) -> Vec<Vec2> {
    let (w, h) = (r.w(), r.h());
    let p = |x: f32, y: f32| r.min + v(x * w, y * h);
    let mut pts = vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 0.45)];
    for j in 1..=8 {
        let t = j as f32 / 8.0;
        pts.push(p(1.0 - 0.5 * t * t, 0.45 + 0.55 * (1.0 - (1.0 - t) * (1.0 - t))));
    }
    for j in (0..8).rev() {
        let t = j as f32 / 8.0;
        pts.push(p(0.5 * t * t, 0.45 + 0.55 * (1.0 - (1.0 - t) * (1.0 - t))));
    }
    pts
}

/// The house shield: azure, gold rim, a silver heron.
pub fn heron_shield(list: &mut DrawList, r: Rect) {
    let shape = shield_points(r);
    list.fill_poly(&shape, theme::HERON_BLUE);
    list.stroke(&shape, (r.w() * 0.05).max(1.2), theme::GOLD, true);
    if r.w() >= 24.0 {
        list.stroke(
            &shield_points(r.inset(r.w() * 0.075)),
            0.7,
            theme::GOLD_DARK,
            true,
        );
    }
    heron(
        list,
        r.center() + v(r.w() * 0.02, -r.h() * 0.06),
        r.h() * 0.74,
        theme::IVORY,
    );
}

/// A lion shield of the election tracker: gold where support is known, plain grey otherwise.
pub fn lion_shield(list: &mut DrawList, r: Rect, won: bool) {
    let shape = shield_points(r);
    let (field, rim, beast) = if won {
        (Color::hex(0xd8a532), theme::GOLD_LIGHT, Color::hex(0x3b1a0c))
    } else {
        (Color::hex(0x6b6e73), Color::hex(0xa9abae), Color::hex(0x2c2f34))
    };
    list.fill_poly(&shape, field);
    list.stroke(&shape, 1.0, rim, true);
    lion(list, r.center() + v(0.0, -r.h() * 0.05), r.h() * 0.8, beast);
}

pub fn check(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    list.stroke(
        &[c + v(-s, 0.0), c + v(-s * 0.3, s * 0.7), c + v(s, -s * 0.6)],
        (s * 0.34).max(1.2),
        color,
        false,
    );
}

pub fn cross(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    let w = (s * 0.36).max(1.2);
    list.stroke(&[c + v(-s, -s), c + v(s, s)], w, color, false);
    list.stroke(&[c + v(s, -s), c + v(-s, s)], w, color, false);
}

/// An envelope with its flap, in the given rectangle.
pub fn envelope(list: &mut DrawList, r: Rect, paper: Color, line: Color) {
    list.rect(r, paper);
    let mid = v(r.center().x, r.center().y + r.h() * 0.1);
    list.stroke(
        &[r.min, v(r.max.x, r.min.y), r.max, v(r.min.x, r.max.y)],
        1.0,
        line,
        true,
    );
    list.stroke(&[r.min, mid, v(r.max.x, r.min.y)], 1.0, line, false);
    list.stroke(
        &[v(r.min.x, r.max.y), mid.lerp(v(r.min.x, r.max.y), 0.3)],
        0.8,
        line,
        false,
    );
    list.stroke(&[r.max, mid.lerp(r.max, 0.3)], 0.8, line, false);
}

/// Coins: a small stack with a face on top.
pub fn coin(list: &mut DrawList, c: Vec2, r: f32) {
    for (dx, dy) in [(-0.3, 0.55), (-0.3, 0.2), (0.3, 0.35)] {
        let at = c + v(dx, dy) * r;
        let oval = |k: f32| -> Vec<Vec2> {
            (0..20)
                .map(|i| {
                    let a = i as f32 / 20.0 * std::f32::consts::TAU;
                    at + v(a.cos() * r * 0.78 * k, a.sin() * r * 0.42 * k)
                })
                .collect()
        };
        list.fill_poly(&oval(1.0), theme::GOLD_DARK);
        list.fill_poly(&oval(0.78), theme::GOLD_LIGHT);
    }
}

/// A chevron pointing right, `s` dp tall.
pub fn chevron_right(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    list.stroke(
        &[
            c + v(-s * 0.3, -s * 0.55),
            c + v(s * 0.3, 0.0),
            c + v(-s * 0.3, s * 0.55),
        ],
        (s * 0.16).max(1.2),
        color,
        false,
    );
}

/// A map pin: a teardrop with a hole.
pub fn pin(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    let mut pts = Vec::new();
    for i in 0..=18 {
        let a = std::f32::consts::PI * (0.82 + 1.36 * i as f32 / 18.0);
        pts.push(c + v(a.cos(), a.sin()) * s * 0.38 + v(0.0, -s * 0.18));
    }
    pts.push(c + v(0.0, s * 0.52));
    list.fill_poly(&pts, color);
    list.circle(c + v(0.0, -s * 0.18), s * 0.14, theme::PANEL_LO);
}

/// Two interlocked rings, the mark of a marriage.
pub fn rings(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    list.ring(c - v(s * 0.28, 0.0), s * 0.42, (s * 0.14).max(1.0), color);
    list.ring(c + v(s * 0.28, 0.0), s * 0.42, (s * 0.14).max(1.0), color);
}

/// A wave: the river toll mark.
pub fn waves(list: &mut DrawList, r: Rect, color: Color) {
    for row in 0..2 {
        let y0 = r.min.y + r.h() * (0.28 + 0.44 * row as f32);
        let pts: Vec<Vec2> = (0..=16)
            .map(|i| {
                let t = i as f32 / 16.0;
                v(
                    r.min.x + r.w() * t,
                    y0 + (t * std::f32::consts::TAU * 1.5).sin() * r.h() * 0.14,
                )
            })
            .collect();
        list.stroke(&pts, (r.h() * 0.13).max(1.2), color, false);
    }
}

/// A crown: the sign of the Crown.
pub fn crown(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    let p = |x: f32, y: f32| c + v(x, y) * s;
    list.fill_poly(
        &[
            p(-0.8, 0.45),
            p(-1.0, -0.45),
            p(-0.42, 0.0),
            p(0.0, -0.72),
            p(0.42, 0.0),
            p(1.0, -0.45),
            p(0.8, 0.45),
        ],
        color,
    );
    list.fill_poly(&[p(-0.8, 0.6), p(0.8, 0.6), p(0.8, 0.85), p(-0.8, 0.85)], color);
    for (x, y) in [(-1.0, -0.55), (0.0, -0.85), (1.0, -0.55)] {
        list.circle(p(x, y), s * 0.17, color);
    }
}

/// An open book, for the Journal mark.
pub fn book(list: &mut DrawList, r: Rect, cover: Color, page: Color) {
    let p = |x: f32, y: f32| r.min + v(x * r.w(), y * r.h());
    for (a, b) in [(0.0f32, 0.5f32), (1.0, 0.5)] {
        let leafs = [
            p(a, 0.12),
            p(a * 0.5 + 0.25, 0.04),
            p(b, 0.2),
            p(b, 0.96),
            p(a * 0.5 + 0.25, 0.82),
            p(a, 0.9),
        ];
        list.fill_poly(&leafs, page);
        list.stroke(&leafs, 1.3, cover, true);
        for k in 0..3 {
            let y = 0.3 + k as f32 * 0.18;
            list.stroke(
                &[p(a * 0.7 + 0.15, y), p(a * 0.2 + 0.4, y + 0.05)],
                0.8,
                cover,
                false,
            );
        }
    }
}

/// A heart, for opinion.
pub fn heart(list: &mut DrawList, c: Vec2, s: f32, color: Color) {
    let mut pts = Vec::new();
    for i in 0..32 {
        let t = i as f32 / 32.0 * std::f32::consts::TAU;
        let x = 16.0 * t.sin().powi(3);
        let y = -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
        pts.push(c + v(x, y - 2.0) * (s / 32.0));
    }
    list.fill_poly(&pts, color);
}

/// The sun by the date.
pub fn sun(list: &mut DrawList, c: Vec2, r: f32, color: Color) {
    list.circle(c, r * 0.45, color);
    for i in 0..10 {
        let a = i as f32 / 10.0 * std::f32::consts::TAU;
        let d = v(a.cos(), a.sin());
        leaf(
            list,
            c + d * (r * 0.6),
            c + d * r * if i % 2 == 0 { 1.1 } else { 0.95 },
            r * 0.1,
            color,
        );
    }
}

/// A crescent, by the date after dark.
pub fn moon(list: &mut DrawList, c: Vec2, r: f32, color: Color) {
    let arc = |centre: Vec2, r: f32, from: f32, to: f32| {
        (0..=14).map(move |i| {
            let a = from + (to - from) * i as f32 / 14.0;
            centre + v(a.cos(), a.sin()) * r
        })
    };
    // Outer edge round the left, inner edge back: the two circles meet at the horns.
    let outer: Vec<Vec2> = arc(c, r, 1.05, 5.23).collect();
    let horn = v(1.05_f32.cos(), 1.05_f32.sin()) * r;
    let inner = v(c.x + r * 0.62, c.y);
    let reach = (c + horn - inner).length();
    let turn = (c.y + horn.y - inner.y).atan2(c.x + horn.x - inner.x);
    let back: Vec<Vec2> = arc(inner, reach, std::f32::consts::TAU - turn, turn).collect();
    for i in 0..14 {
        list.fill_poly(&[outer[i], outer[i + 1], back[13 - i], back[14 - i]], color);
    }
}

/// The face of a key cap; its letters are written over it.
pub fn key_cap(list: &mut DrawList, r: Rect) {
    let outer = round_rect_points(r, 4.0, list.px_per_dp);
    list.fill_poly(&outer, theme::PANEL_LO);
    list.stroke(&outer, 1.3, theme::GOLD, true);
    list.stroke(
        &round_rect_points(r.inset(2.6), 2.5, list.px_per_dp),
        0.7,
        theme::GOLD_DARK,
        true,
    );
}

/// A mouse with its wheel, for the pan and zoom hints.
pub fn mouse(list: &mut DrawList, c: Vec2, h: f32, color: Color) {
    let r = Rect::new(c.x - h * 0.32, c.y - h * 0.5, h * 0.64, h);
    list.stroke(&round_rect_points(r, h * 0.3, list.px_per_dp), 1.3, color, true);
    list.stroke(
        &[v(c.x, r.min.y + h * 0.16), v(c.x, r.min.y + h * 0.4)],
        2.0,
        color,
        false,
    );
}

/// A small drawing of a place, for compass and map marks. `s` is half its width.
pub fn tower_mark(list: &mut DrawList, c: Vec2, s: f32, kind: Mark, color: Color) {
    let p = |x: f32, y: f32| c + v(x, y) * s;
    let w = (s * 0.14).max(0.9);
    let line = |list: &mut DrawList, pts: &[(f32, f32)], closed: bool| {
        let q: Vec<Vec2> = pts.iter().map(|&(x, y)| p(x, y)).collect();
        list.stroke(&q, w, color, closed);
    };
    match kind {
        Mark::Cathedral => {
            line(
                list,
                &[
                    (-0.9, 0.9),
                    (-0.9, 0.0),
                    (-0.45, -0.35),
                    (0.0, 0.0),
                    (0.9, 0.0),
                    (0.9, 0.9),
                ],
                false,
            );
            line(
                list,
                &[(0.1, 0.0), (0.1, -0.6), (0.45, -1.15), (0.8, -0.6), (0.8, 0.0)],
                false,
            );
            line(list, &[(-0.9, 0.9), (0.9, 0.9)], false);
        }
        Mark::Castle => {
            line(
                list,
                &[
                    (-0.9, 0.9),
                    (-0.9, -0.5),
                    (-0.6, -0.5),
                    (-0.6, -0.2),
                    (-0.35, -0.2),
                    (-0.35, -0.8),
                    (0.35, -0.8),
                    (0.35, -0.2),
                    (0.6, -0.2),
                    (0.6, -0.5),
                    (0.9, -0.5),
                    (0.9, 0.9),
                ],
                true,
            );
            line(list, &[(-0.2, 0.9), (-0.2, 0.3), (0.2, 0.3), (0.2, 0.9)], false);
        }
        Mark::Bridge => {
            line(list, &[(-1.1, -0.1), (1.1, -0.1)], false);
            for x in [-0.65f32, 0.0, 0.65] {
                line(
                    list,
                    &[
                        (x - 0.28, 0.7),
                        (x - 0.2, 0.25),
                        (x, 0.15),
                        (x + 0.2, 0.25),
                        (x + 0.28, 0.7),
                    ],
                    false,
                );
            }
            line(list, &[(-1.1, -0.1), (-1.1, 0.7)], false);
            line(list, &[(1.1, -0.1), (1.1, 0.7)], false);
        }
        Mark::Market => {
            line(list, &[(-1.0, -0.1), (0.0, -0.8), (1.0, -0.1)], true);
            line(
                list,
                &[(-0.75, -0.1), (-0.75, 0.8), (0.75, 0.8), (0.75, -0.1)],
                false,
            );
            line(
                list,
                &[(0.0, -0.8), (0.0, -1.15), (0.35, -1.0), (0.0, -0.9)],
                false,
            );
        }
    }
}

/// The kinds of landmark drawn on the compass and the minimap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Cathedral,
    Castle,
    Bridge,
    Market,
}

/// Cuts a polygon to the inside of a convex ring (Sutherland-Hodgman). Both run the same way round as
/// increasing angle.
pub fn clip_convex(pts: Vec<Vec2>, ring: &[Vec2]) -> Vec<Vec2> {
    let mut out = pts;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let side = |p: Vec2| (b - a).perp_dot(p - a);
        let input = std::mem::take(&mut out);
        for k in 0..input.len() {
            let (p, q) = (input[k], input[(k + 1) % input.len()]);
            let (sp, sq) = (side(p), side(q));
            if sp >= 0.0 {
                out.push(p);
            }
            if (sp >= 0.0) != (sq >= 0.0) {
                out.push(p.lerp(q, sp / (sp - sq)));
            }
        }
        if out.is_empty() {
            break;
        }
    }
    out
}

/// Points of a circle for [`clip_convex`].
pub fn ring_points(c: Vec2, r: f32) -> Vec<Vec2> {
    (0..48)
        .map(|i| {
            let a = i as f32 / 48.0 * std::f32::consts::TAU;
            c + v(a.cos(), a.sin()) * r
        })
        .collect()
}

/// A dashed line.
pub fn dashed(list: &mut DrawList, pts: &[Vec2], width: f32, dash: f32, color: Color) {
    for w in pts.windows(2) {
        let len = w[0].distance(w[1]);
        let mut d = 0.0;
        while d < len {
            let a = w[0].lerp(w[1], d / len);
            let b = w[0].lerp(w[1], ((d + dash) / len).min(1.0));
            list.stroke(&[a, b], width, color, false);
            d += dash * 1.9;
        }
    }
}

/// A painted view of Crownmarket in vectors: sky, the castle and cathedral on their hill, the roofs,
/// the river and the Heron Bridge. Used behind portraits.
pub fn town_view(list: &mut DrawList, r: Rect) {
    list.push_clip(r);
    let (w, h) = (r.w(), r.h());
    let p = |x: f32, y: f32| r.min + v(x * w, y * h);
    let sky = (Color::hex(0x7f9dbd), Color::hex(0xd9cdb4));
    list.rect_gradient(r, sky.0, sky.0, sky.1, sky.1);
    for (x, y, k) in [(0.18, 0.2, 1.0), (0.62, 0.12, 0.8), (0.9, 0.3, 0.6)] {
        for (dx, dy, s) in [(0.0, 0.0, 1.0), (0.05, 0.02, 0.7), (-0.05, 0.025, 0.65)] {
            list.circle(
                p(x + dx, y + dy),
                h * 0.07 * k * s,
                Color::rgba(245, 238, 224, 90),
            );
        }
    }
    blob(
        list,
        &[
            p(0.2, 0.7),
            p(0.42, 0.45),
            p(0.56, 0.36),
            p(0.76, 0.38),
            p(0.92, 0.55),
            p(1.02, 0.7),
            p(0.6, 0.72),
        ],
        Color::hex(0x6f7b72),
    );
    // Castle and cathedral in the blue distance.
    let far = Color::hex(0x5d6680);
    let mut block = |x: f32, y: f32, bw: f32, bh: f32, roof: f32| {
        list.rect(Rect::from_min_size(p(x, y), v(bw * w, bh * h)), far);
        if roof > 0.0 {
            list.fill_poly(&[p(x, y), p(x + bw * 0.5, y - roof), p(x + bw, y)], far);
        }
    };
    block(0.47, 0.34, 0.2, 0.1, 0.0);
    block(0.46, 0.27, 0.035, 0.17, 0.07);
    block(0.55, 0.25, 0.035, 0.19, 0.08);
    block(0.65, 0.29, 0.035, 0.15, 0.06);
    block(0.73, 0.28, 0.11, 0.14, 0.07);
    block(0.79, 0.14, 0.032, 0.28, 0.12);
    // Roofs along the far bank.
    let roofs = [Color::hex(0x9c5a3e), Color::hex(0x7d4a39), Color::hex(0xb06c48)];
    for i in 0..22 {
        let x = i as f32 / 21.0 * 1.04 - 0.04;
        let y = 0.58 + ((i * 7) % 5) as f32 * 0.022;
        let bw = 0.055;
        list.rect(
            Rect::from_min_size(p(x, y), v(bw * w, (0.74 - y) * h)),
            Color::hex(0xc4ad8c),
        );
        list.fill_poly(
            &[p(x - 0.008, y), p(x + bw * 0.5, y - 0.085), p(x + bw + 0.008, y)],
            roofs[i % 3],
        );
        list.rect(
            Rect::from_min_size(p(x + bw * 0.4, y + 0.03), v(0.008 * w, 0.035 * h)),
            Color::hex(0x4a3b30),
        );
    }
    // River and bridge.
    list.rect_gradient(
        Rect::from_min_size(p(0.0, 0.73), v(w, 0.27 * h)),
        Color::hex(0x6f93b0),
        Color::hex(0x6f93b0),
        Color::hex(0x35536e),
        Color::hex(0x35536e),
    );
    for k in 0..7 {
        let y = 0.79 + k as f32 * 0.03;
        let x = 0.1 + ((k * 5) % 7) as f32 * 0.11;
        list.stroke(
            &[p(x, y), p(x + 0.16, y)],
            1.0,
            Color::rgba(230, 240, 250, 70),
            false,
        );
    }
    let stone = Color::hex(0xb9ad95);
    list.rect(Rect::from_min_size(p(0.34, 0.66), v(0.66 * w, 0.055 * h)), stone);
    for i in 0..5 {
        let x = 0.34 + i as f32 * 0.14;
        list.rect(Rect::from_min_size(p(x, 0.71), v(0.03 * w, 0.1 * h)), stone);
        let arch: Vec<Vec2> = (0..=10)
            .map(|j| {
                let a = std::f32::consts::PI * (1.0 - j as f32 / 10.0);
                p(x + 0.085 + a.cos() * 0.055, 0.775 - a.sin() * 0.06)
            })
            .collect();
        list.stroke(&arch, (h * 0.018).max(1.0), stone, false);
    }
    // Autumn boughs over the top.
    for (x, y, dx, dy) in [
        (0.0, 0.02, 1.0, 0.35),
        (1.0, 0.0, -1.0, 0.5),
        (0.3, -0.02, 1.0, 0.25),
    ] {
        for k in 0..9 {
            let t = k as f32 / 9.0;
            let at = p(x, y) + v(dx * t * h * 0.7, dy * t * h * 0.35 + (k % 3) as f32 * h * 0.03);
            let col = [Color::hex(0xb4621f), Color::hex(0x8c3b1c), Color::hex(0xcb8d2b)][k % 3];
            oak_leaf(
                list,
                at,
                v((k as f32 * 2.1).cos(), (k as f32 * 2.1).sin().abs()),
                h * 0.11 * (1.1 - t * 0.5),
                col,
            );
        }
    }
    list.pop_clip();
}

/// A sealed letter and a quill on a table by a leaded window.
pub fn letter_desk(list: &mut DrawList, r: Rect, sealed: bool) {
    list.push_clip(r);
    let (w, h) = (r.w(), r.h());
    let p = |x: f32, y: f32| r.min + v(x * w, y * h);
    list.rect_gradient(
        r,
        Color::hex(0x2a1c14),
        Color::hex(0x3a2718),
        Color::hex(0x1b120d),
        Color::hex(0x1b120d),
    );
    // The window.
    let win = Rect::from_min_size(p(0.36, 0.0), v(w * 0.56, h * 0.58));
    list.rect_gradient(
        win,
        Color::hex(0xa9c3da),
        Color::hex(0xd9d8c8),
        Color::hex(0xe8c896),
        Color::hex(0xc9b595),
    );
    for (x, hh) in [(0.55, 0.2), (0.62, 0.3), (0.7, 0.18), (0.78, 0.24)] {
        list.rect(
            Rect::from_min_size(p(x, 0.55 - hh), v(w * 0.04, h * hh)),
            Color::hex(0x8a8aa0),
        );
        list.fill_poly(
            &[p(x, 0.55 - hh), p(x + 0.02, 0.48 - hh), p(x + 0.04, 0.55 - hh)],
            Color::hex(0x8a8aa0),
        );
    }
    let lead = Color::hex(0x3a2e24);
    list.push_clip(win);
    let mut x = -0.4;
    while x < 1.4 {
        list.stroke(&[p(x, 0.0), p(x + 0.3, 0.58)], 1.0, lead, false);
        list.stroke(&[p(x + 0.3, 0.0), p(x, 0.58)], 1.0, lead, false);
        x += 0.11;
    }
    list.pop_clip();
    for x in [0.36, 0.64, 0.92] {
        list.stroke(&[p(x, 0.0), p(x, 0.6)], (w * 0.018).max(2.0), lead, false);
    }
    // Books.
    for (i, col) in [0x5a2a1e, 0x3c2b18, 0x4a3320].into_iter().enumerate() {
        let y = 0.2 + i as f32 * 0.14;
        let b = Rect::from_min_size(p(0.02 + i as f32 * 0.015, y), v(w * 0.24, h * 0.12));
        list.rect(b, Color::hex(col));
        list.stroke(
            &[p(0.04, y + 0.03), p(0.24, y + 0.03)],
            1.2,
            theme::GOLD_DARK,
            false,
        );
        list.stroke(
            &[p(0.04, y + 0.09), p(0.24, y + 0.09)],
            1.2,
            theme::GOLD_DARK,
            false,
        );
    }
    // Table with the light across it.
    list.rect_gradient(
        Rect::from_min_size(p(0.0, 0.6), v(w, h * 0.4)),
        Color::hex(0x7a4f2c),
        Color::hex(0xa06b3a),
        Color::hex(0x4a2e1a),
        Color::hex(0x3a2414),
    );
    for k in 0..5 {
        let y = 0.66 + k as f32 * 0.075;
        list.stroke(
            &[p(0.0, y), p(1.0, y - 0.015)],
            1.0,
            Color::rgba(30, 14, 6, 120),
            false,
        );
    }
    // The letter, lying at a slant.
    let a = p(0.14, 0.66);
    let b = p(0.6, 0.55);
    let c = p(0.74, 0.82);
    let d = p(0.26, 0.93);
    list.fill_poly(
        &[a + v(5.0, 6.0), b + v(5.0, 6.0), c + v(5.0, 6.0), d + v(5.0, 6.0)],
        Color::rgba(0, 0, 0, 100),
    );
    list.fill_poly(&[a, b, c, d], Color::hex(0xecdcb8));
    let mid = p(0.45, 0.76);
    list.fill_poly(&[a, b, mid], Color::hex(0xf6e9c9));
    list.stroke(&[a, mid, b], 1.0, Color::hex(0xa68d62), false);
    list.stroke(&[d, mid, c], 0.8, Color::hex(0xc2a979), false);
    if sealed {
        wax_seal(list, mid, (h * 0.085).min(w * 0.07), theme::SEAL_RED, Sym::Heron);
    }
    // Inkwell and quill.
    let ink = p(0.84, 0.76);
    let s = h * 0.1;
    blob(
        list,
        &[
            ink + v(-s, -s * 0.3),
            ink + v(s, -s * 0.3),
            ink + v(s * 1.2, s * 0.8),
            ink + v(-s * 1.2, s * 0.8),
        ],
        Color::hex(0x15100c),
    );
    list.ring(ink + v(0.0, -s * 0.3), s * 0.45, 2.0, theme::GOLD_DARK);
    let tip = ink + v(0.0, -s * 0.3);
    let end = p(0.95, 0.14);
    let side = v(-(end - tip).y, (end - tip).x).normalize_or_zero() * h * 0.06;
    blob(
        list,
        &[
            tip.lerp(end, 0.3),
            tip.lerp(end, 0.55) - side,
            tip.lerp(end, 0.85) - side * 0.7,
            end,
            tip.lerp(end, 0.75) + side * 0.5,
            tip.lerp(end, 0.45) + side * 0.4,
        ],
        Color::hex(0xf1ead8),
    );
    list.stroke(&[tip, end], 1.3, Color::hex(0xa9987a), false);
    list.pop_clip();
}

/// The carved council table with the heron inlaid and the charter lying on it.
pub fn council_table(list: &mut DrawList, c: Vec2, r: f32) {
    list.circle(c + v(0.0, r * 0.08), r * 1.04, Color::rgba(0, 0, 0, 120));
    list.circle(c, r, Color::hex(0x2a170d));
    list.circle(c, r * 0.95, Color::hex(0x5a3520));
    list.circle(c, r * 0.85, Color::hex(0x3c2214));
    list.ring(c, r * 0.9, (r * 0.012).max(0.8), theme::GOLD_DARK);
    // Laurels of pale inlay.
    let inlay = Color::hex(0xa9793f);
    for side in [-1.0f32, 1.0] {
        for k in 0..8 {
            let a = std::f32::consts::FRAC_PI_2 + side * (0.25 + k as f32 * 0.3);
            let at = c + v(a.cos(), a.sin()) * r * 0.68;
            let t = v(-a.sin(), a.cos()) * side;
            oak_leaf(list, at, t + v(a.cos(), a.sin()) * 0.5, r * 0.2, inlay);
            oak_leaf(list, at, t - v(a.cos(), a.sin()) * 0.6, r * 0.14, inlay);
        }
    }
    heron(list, c + v(0.0, -r * 0.24), r * 0.72, Color::hex(0xd3a862));
    for k in 0..6 {
        let a = std::f32::consts::FRAC_PI_6 + k as f32 * std::f32::consts::FRAC_PI_3;
        let at = c + v(a.cos(), a.sin()) * r * 0.95;
        list.circle(at, r * 0.075, Color::hex(0x2a170d));
        list.circle(at - v(r * 0.01, r * 0.015), r * 0.05, Color::hex(0x8a5a30));
    }
    // Charter, quill and seal.
    let p = |x: f32, y: f32| c + v(x, y) * r;
    list.fill_poly(
        &[p(-0.36, 0.12), p(0.14, 0.06), p(0.2, 0.62), p(-0.3, 0.68)],
        Color::hex(0xe8d5a8),
    );
    for k in 0..5 {
        let y = 0.2 + k as f32 * 0.08;
        list.stroke(
            &[p(-0.28, y + 0.015), p(0.09, y - 0.03)],
            0.9,
            Color::hex(0x8d7450),
            false,
        );
    }
    wax_seal(list, p(0.1, 0.58), r * 0.11, theme::SEAL_RED, Sym::Heron);
    taper(
        list,
        &[p(-0.02, 0.5), p(0.18, 0.2), p(0.42, 0.02)],
        r * 0.02,
        r * 0.1,
        Color::hex(0xf1ead8),
    );
}

/// A keep on its crag with fields below, for the estates row.
pub fn keep_view(list: &mut DrawList, r: Rect) {
    list.push_clip(r);
    let (w, h) = (r.w(), r.h());
    let p = |x: f32, y: f32| r.min + v(x * w, y * h);
    list.rect_gradient(
        r,
        Color::hex(0x8aa7c2),
        Color::hex(0xa9bccb),
        Color::hex(0xd8cfb0),
        Color::hex(0xd8cfb0),
    );
    blob(
        list,
        &[
            p(0.3, 0.75),
            p(0.6, 0.35),
            p(0.85, 0.5),
            p(1.1, 0.3),
            p(1.1, 1.1),
            p(0.3, 1.1),
        ],
        Color::hex(0x6f8a52),
    );
    blob(
        list,
        &[
            p(-0.1, 0.6),
            p(0.3, 0.5),
            p(0.7, 0.75),
            p(1.1, 0.65),
            p(1.1, 1.1),
            p(-0.1, 1.1),
        ],
        Color::hex(0x8f9a48),
    );
    for k in 0..6 {
        let x = 0.52 + k as f32 * 0.085;
        list.stroke(&[p(x, 0.76), p(x + 0.1, 1.0)], h * 0.03, theme::WHEAT, false);
    }
    blob(
        list,
        &[
            p(0.06, 0.9),
            p(0.14, 0.58),
            p(0.32, 0.5),
            p(0.5, 0.62),
            p(0.58, 0.92),
        ],
        Color::hex(0x7d776a),
    );
    let stone = Color::hex(0xd9ceb0);
    let roof = Color::hex(0x8c4b34);
    for (x, y, bw, bh) in [
        (0.17, 0.36, 0.3, 0.22),
        (0.14, 0.24, 0.08, 0.34),
        (0.43, 0.3, 0.08, 0.28),
        (0.27, 0.14, 0.09, 0.3),
    ] {
        list.rect(Rect::from_min_size(p(x, y), v(bw * w, bh * h)), stone);
        if bw < 0.2 {
            list.fill_poly(
                &[p(x - 0.01, y), p(x + bw * 0.5, y - 0.13), p(x + bw + 0.01, y)],
                roof,
            );
        }
    }
    list.stroke(&[p(0.315, 0.02), p(0.315, 0.12)], 1.0, theme::INK_DARK, false);
    list.fill_poly(
        &[p(0.315, 0.02), p(0.38, 0.05), p(0.315, 0.08)],
        theme::HERON_BLUE,
    );
    list.rect(
        Rect::from_min_size(p(0.29, 0.46), v(0.05 * w, 0.12 * h)),
        Color::hex(0x3a2e22),
    );
    list.pop_clip();
}
