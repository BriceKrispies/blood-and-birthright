//! The draw list. Clipped, transformed, coloured triangles in device-independent points (dp).
//!
//! Vector shapes are antialiased without multisampling: every filled or stroked edge gets a one
//! pixel feather whose outer vertices have zero alpha. Text quads sample the glyph atlas.
use bytemuck::{Pod, Zeroable};
use glam::Vec2;

/// Straight-alpha sRGB colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub [u8; 4]);

impl Color {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Color([r, g, b, a])
    }
    pub const fn hex(v: u32) -> Self {
        Color([(v >> 16) as u8, (v >> 8) as u8, v as u8, 255])
    }
    pub const NONE: Color = Color([0, 0, 0, 0]);

    pub fn alpha(self, a: f32) -> Self {
        let mut c = self.0;
        c[3] = (c[3] as f32 * a.clamp(0.0, 1.0)).round() as u8;
        Color(c)
    }

    /// Linear blend in sRGB components, `t = 0` gives `self`.
    pub fn mix(self, o: Color, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mut c = [0u8; 4];
        for i in 0..4 {
            c[i] = (self.0[i] as f32 * (1.0 - t) + o.0[i] as f32 * t).round() as u8;
        }
        Color(c)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [u8; 4],
}

/// An axis-aligned rectangle in dp, `min` inclusive and `max` exclusive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect {
            min: Vec2::new(x, y),
            max: Vec2::new(x + w, y + h),
        }
    }
    pub fn from_min_size(min: Vec2, size: Vec2) -> Self {
        Rect { min, max: min + size }
    }
    pub fn w(&self) -> f32 {
        self.max.x - self.min.x
    }
    pub fn h(&self) -> f32 {
        self.max.y - self.min.y
    }
    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }
    pub fn center(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.min.x && p.y >= self.min.y && p.x < self.max.x && p.y < self.max.y
    }
    pub fn inset(&self, d: f32) -> Self {
        Rect {
            min: self.min + Vec2::splat(d),
            max: self.max - Vec2::splat(d),
        }
    }
    pub fn intersect(&self, o: &Rect) -> Rect {
        Rect {
            min: self.min.max(o.min),
            max: self.max.min(o.max).max(self.min.max(o.min)),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.w() <= 0.0 || self.h() <= 0.0
    }
    /// Splits off `n` dp from the top, returning (top, rest).
    pub fn split_top(&self, n: f32) -> (Rect, Rect) {
        let n = n.min(self.h()).max(0.0);
        (
            Rect::new(self.min.x, self.min.y, self.w(), n),
            Rect::new(self.min.x, self.min.y + n, self.w(), self.h() - n),
        )
    }
    /// Splits off `n` dp from the left, returning (left, rest).
    pub fn split_left(&self, n: f32) -> (Rect, Rect) {
        let n = n.min(self.w()).max(0.0);
        (
            Rect::new(self.min.x, self.min.y, n, self.h()),
            Rect::new(self.min.x + n, self.min.y, self.w() - n, self.h()),
        )
    }
    /// A rectangle of the given width centred in this one.
    pub fn centered(&self, w: f32, h: f32) -> Rect {
        let c = self.center();
        Rect::new(c.x - w * 0.5, c.y - h * 0.5, w, h)
    }
}

/// One scissored run of triangles, `count` indices starting at `start`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batch {
    pub clip: Option<Rect>,
    pub start: u32,
    pub count: u32,
}

#[derive(Clone, Copy, Debug)]
struct Xf {
    offset: Vec2,
    scale: f32,
}

/// Everything the renderer needs for one frame.
#[derive(Clone, Debug)]
pub struct DrawList {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub batches: Vec<Batch>,
    /// Device pixels per dp. Sets the antialiasing feather width.
    pub px_per_dp: f32,
    /// Position of the solid white texel in the atlas, the source of every untextured vertex.
    pub white_uv: [f32; 2],
    clip: Option<Rect>,
    clips: Vec<Option<Rect>>,
    xf: Vec<Xf>,
}

impl DrawList {
    pub fn new(px_per_dp: f32, white_uv: [f32; 2]) -> Self {
        DrawList {
            vertices: Vec::new(),
            indices: Vec::new(),
            batches: Vec::new(),
            px_per_dp,
            white_uv,
            clip: None,
            clips: Vec::new(),
            xf: vec![Xf {
                offset: Vec2::ZERO,
                scale: 1.0,
            }],
        }
    }

    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
        self.batches.clear();
        self.clip = None;
        self.clips.clear();
        self.xf.truncate(1);
        self.xf[0] = Xf {
            offset: Vec2::ZERO,
            scale: 1.0,
        };
    }

    /// Width of the antialiasing feather in dp: one device pixel.
    pub fn feather(&self) -> f32 {
        1.0 / self.px_per_dp.max(0.1)
    }

    pub fn push_offset(&mut self, offset: Vec2) {
        self.push_xf(offset, 1.0);
    }
    pub fn push_xf(&mut self, offset: Vec2, scale: f32) {
        let cur = *self.xf.last().unwrap();
        self.xf.push(Xf {
            offset: cur.offset + offset * cur.scale,
            scale: cur.scale * scale,
        });
    }
    pub fn pop_xf(&mut self) {
        if self.xf.len() > 1 {
            self.xf.pop();
        }
    }
    pub fn to_abs(&self, p: Vec2) -> Vec2 {
        let x = self.xf.last().unwrap();
        x.offset + p * x.scale
    }

    /// Clips following primitives to `rect` (local coordinates), intersected with the current clip.
    pub fn push_clip(&mut self, rect: Rect) {
        let a = Rect {
            min: self.to_abs(rect.min),
            max: self.to_abs(rect.max),
        };
        self.clips.push(self.clip);
        self.clip = Some(match self.clip {
            Some(c) => c.intersect(&a),
            None => a,
        });
    }
    pub fn pop_clip(&mut self) {
        if let Some(c) = self.clips.pop() {
            self.clip = c;
        }
    }
    pub fn current_clip(&self) -> Option<Rect> {
        self.clip
    }

    fn emit(&mut self, verts: &[Vertex], idx: &[u32]) {
        if verts.is_empty() || idx.is_empty() {
            return;
        }
        let need_new = match self.batches.last() {
            Some(b) => b.clip != self.clip,
            None => true,
        };
        if need_new {
            self.batches.push(Batch {
                clip: self.clip,
                start: self.indices.len() as u32,
                count: 0,
            });
        }
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(verts);
        self.indices.extend(idx.iter().map(|i| i + base));
        self.batches.last_mut().unwrap().count += idx.len() as u32;
    }

    fn vert(&self, p: Vec2, color: Color, uv: [f32; 2]) -> Vertex {
        let a = self.to_abs(p);
        Vertex {
            pos: [a.x, a.y],
            uv,
            color: color.0,
        }
    }

    fn solid(&self, p: Vec2, color: Color) -> Vertex {
        self.vert(p, color, self.white_uv)
    }

    /// A filled rectangle, sharp corners, no feather.
    pub fn rect(&mut self, r: Rect, color: Color) {
        self.rect_gradient(r, color, color, color, color);
    }

    /// A rectangle whose corners take the given colours (top-left, top-right, bottom-right, bottom-left).
    pub fn rect_gradient(&mut self, r: Rect, tl: Color, tr: Color, br: Color, bl: Color) {
        let v = [
            self.solid(Vec2::new(r.min.x, r.min.y), tl),
            self.solid(Vec2::new(r.max.x, r.min.y), tr),
            self.solid(Vec2::new(r.max.x, r.max.y), br),
            self.solid(Vec2::new(r.min.x, r.max.y), bl),
        ];
        self.emit(&v, &[0, 1, 2, 0, 2, 3]);
    }

    /// A textured quad from the atlas. `uv` is normalised (min, max).
    pub fn quad_uv(&mut self, r: Rect, uv: (Vec2, Vec2), color: Color) {
        let (u0, u1) = (uv.0, uv.1);
        let v = [
            self.vert(Vec2::new(r.min.x, r.min.y), color, [u0.x, u0.y]),
            self.vert(Vec2::new(r.max.x, r.min.y), color, [u1.x, u0.y]),
            self.vert(Vec2::new(r.max.x, r.max.y), color, [u1.x, u1.y]),
            self.vert(Vec2::new(r.min.x, r.max.y), color, [u0.x, u1.y]),
        ];
        self.emit(&v, &[0, 1, 2, 0, 2, 3]);
    }

    /// A convex polygon showing a piece of the atlas; `uvs` are normalised, one to a point.
    pub fn picture(&mut self, points: &[Vec2], uvs: &[Vec2], color: Color) {
        let v: Vec<Vertex> = points
            .iter()
            .zip(uvs)
            .map(|(p, t)| self.vert(*p, color, [t.x, t.y]))
            .collect();
        let idx: Vec<u32> = (2..v.len() as u32).flat_map(|i| [0, i - 1, i]).collect();
        self.emit(&v, &idx);
    }

    /// A filled polygon, simple (may be concave, must not self-intersect). Edges are antialiased.
    pub fn fill_poly(&mut self, local: &[Vec2], color: Color) {
        let mut pts: Vec<Vec2> = Vec::with_capacity(local.len());
        for &p in local {
            let a = self.to_abs(p);
            if pts
                .last()
                .is_none_or(|q: &Vec2| (*q - a).length_squared() > 1e-10)
            {
                pts.push(a);
            }
        }
        while pts.len() > 1 && (pts[0] - *pts.last().unwrap()).length_squared() <= 1e-10 {
            pts.pop();
        }
        let n = pts.len();
        if n < 3 {
            return;
        }
        let area: f32 = (0..n).map(|i| pts[i].perp_dot(pts[(i + 1) % n])).sum();
        let sgn = if area >= 0.0 { 1.0 } else { -1.0 };
        let aa = self.feather();
        let normals: Vec<Vec2> = (0..n)
            .map(|i| {
                let d = (pts[(i + 1) % n] - pts[i]).normalize_or_zero();
                Vec2::new(d.y, -d.x) * sgn
            })
            .collect();
        let outer: Vec<Vec2> = (0..n)
            .map(|i| {
                let prev = normals[(i + n - 1) % n];
                let cur = normals[i];
                let m = (prev + cur).normalize_or_zero();
                let cos = m.dot(cur).max(0.5);
                pts[i] + m * (aa / cos)
            })
            .collect();
        let clear = Color::rgba(color.0[0], color.0[1], color.0[2], 0);
        let mut verts = Vec::with_capacity(2 * n);
        for &p in &pts {
            verts.push(Vertex {
                pos: [p.x, p.y],
                uv: self.white_uv,
                color: color.0,
            });
        }
        for &p in &outer {
            verts.push(Vertex {
                pos: [p.x, p.y],
                uv: self.white_uv,
                color: clear.0,
            });
        }
        let mut idx: Vec<u32> = Vec::new();
        for t in triangulate(&pts) {
            idx.extend_from_slice(&[t[0] as u32, t[1] as u32, t[2] as u32]);
        }
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b) = (i as u32, j as u32);
            let (oa, ob) = (a + n as u32, b + n as u32);
            idx.extend_from_slice(&[a, b, ob, a, ob, oa]);
        }
        self.emit(&verts, &idx);
    }

    /// A stroked polyline with antialiased edges and mitred joins.
    pub fn stroke(&mut self, local: &[Vec2], width: f32, color: Color, closed: bool) {
        let pts: Vec<Vec2> = local.iter().map(|&p| self.to_abs(p)).collect();
        let n = pts.len();
        if n < 2 || width <= 0.0 {
            return;
        }
        // Widths are given in local units, so a zoomed drawing keeps its proportions.
        let width = width * self.xf.last().unwrap().scale;
        let segs = if closed { n } else { n - 1 };
        let seg_n: Vec<Vec2> = (0..segs)
            .map(|s| {
                let d = (pts[(s + 1) % n] - pts[s]).normalize_or_zero();
                Vec2::new(-d.y, d.x)
            })
            .collect();
        let hw = width * 0.5;
        let aa = self.feather();
        let mut l = Vec::with_capacity(n);
        let mut r = Vec::with_capacity(n);
        let mut lo = Vec::with_capacity(n);
        let mut ro = Vec::with_capacity(n);
        for i in 0..n {
            let (prev, next) = if closed {
                (Some((i + n - 1) % n), Some(i))
            } else {
                (
                    if i > 0 { Some(i - 1) } else { None },
                    if i < segs { Some(i) } else { None },
                )
            };
            let (vn, ml) = match (prev, next) {
                (Some(a), Some(b)) => {
                    let m = (seg_n[a] + seg_n[b]).normalize_or_zero();
                    let cos = m.dot(seg_n[b]).max(0.4);
                    (m, (1.0 / cos).min(2.5))
                }
                (Some(a), None) => (seg_n[a], 1.0),
                (None, Some(b)) => (seg_n[b], 1.0),
                (None, None) => (Vec2::Y, 1.0),
            };
            l.push(pts[i] + vn * (hw * ml));
            r.push(pts[i] - vn * (hw * ml));
            lo.push(pts[i] + vn * ((hw + aa) * ml));
            ro.push(pts[i] - vn * ((hw + aa) * ml));
        }
        let clear = Color::rgba(color.0[0], color.0[1], color.0[2], 0);
        let mut verts = Vec::with_capacity(4 * n);
        let mk = |p: Vec2, c: Color| Vertex {
            pos: [p.x, p.y],
            uv: self.white_uv,
            color: c.0,
        };
        for p in &l {
            verts.push(mk(*p, color));
        }
        for p in &r {
            verts.push(mk(*p, color));
        }
        for p in &lo {
            verts.push(mk(*p, clear));
        }
        for p in &ro {
            verts.push(mk(*p, clear));
        }
        let (nn, n32) = (n as u32, n as u32);
        let mut idx = Vec::new();
        for s in 0..segs as u32 {
            let i = s;
            let j = (s + 1) % nn;
            let (li, lj, ri, rj) = (i, j, nn + i, nn + j);
            let (loi, loj, roi, roj) = (2 * nn + i, 2 * nn + j, 3 * nn + i, 3 * nn + j);
            idx.extend_from_slice(&[li, lj, rj, li, rj, ri]);
            idx.extend_from_slice(&[li, lj, loj, li, loj, loi]);
            idx.extend_from_slice(&[ri, rj, roj, ri, roj, roi]);
        }
        let _ = n32;
        self.emit(&verts, &idx);
    }

    /// A filled circle, tessellated to the device resolution.
    pub fn circle(&mut self, c: Vec2, r: f32, color: Color) {
        let pts = circle_points(c, r, self.px_per_dp);
        self.fill_poly(&pts, color);
    }

    /// A ring of the given stroke width centred on radius `r`.
    pub fn ring(&mut self, c: Vec2, r: f32, width: f32, color: Color) {
        let pts = circle_points(c, r, self.px_per_dp);
        self.stroke(&pts, width, color, true);
    }
}

/// Points around a circle, dense enough for the device.
pub fn circle_points(c: Vec2, r: f32, px_per_dp: f32) -> Vec<Vec2> {
    let n = ((r * px_per_dp * 1.6).ceil() as usize).clamp(16, 160);
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            c + Vec2::new(t.cos(), t.sin()) * r
        })
        .collect()
}

/// Rounded-rectangle outline, corners of radius `r` tessellated.
pub fn round_rect_points(r: Rect, radius: f32, px_per_dp: f32) -> Vec<Vec2> {
    let rad = radius.min(r.w() * 0.5).min(r.h() * 0.5).max(0.0);
    if rad <= 0.0 {
        return vec![
            r.min,
            Vec2::new(r.max.x, r.min.y),
            r.max,
            Vec2::new(r.min.x, r.max.y),
        ];
    }
    let seg = ((rad * px_per_dp).ceil() as usize).clamp(3, 24);
    let corners = [
        (
            Vec2::new(r.max.x - rad, r.min.y + rad),
            -std::f32::consts::FRAC_PI_2,
        ),
        (Vec2::new(r.max.x - rad, r.max.y - rad), 0.0),
        (
            Vec2::new(r.min.x + rad, r.max.y - rad),
            std::f32::consts::FRAC_PI_2,
        ),
        (Vec2::new(r.min.x + rad, r.min.y + rad), std::f32::consts::PI),
    ];
    let mut out = Vec::new();
    for (c, a0) in corners {
        for k in 0..=seg {
            let a = a0 + std::f32::consts::FRAC_PI_2 * k as f32 / seg as f32;
            out.push(c + Vec2::new(a.cos(), a.sin()) * rad);
        }
    }
    out
}

/// Ear-clipping triangulation of a simple polygon. Falls back to a fan if no ear is found.
pub fn triangulate(p: &[Vec2]) -> Vec<[usize; 3]> {
    let n = p.len();
    if n < 3 {
        return Vec::new();
    }
    let area: f32 = (0..n).map(|i| p[i].perp_dot(p[(i + 1) % n])).sum();
    let sgn = if area >= 0.0 { 1.0 } else { -1.0 };
    let mut idx: Vec<usize> = (0..n).collect();
    let mut out = Vec::with_capacity(n);
    let mut guard = 0usize;
    while idx.len() > 3 && guard < 100_000 {
        guard += 1;
        let m = idx.len();
        let mut found = None;
        for k in 0..m {
            let (i0, i1, i2) = (idx[(k + m - 1) % m], idx[k], idx[(k + 1) % m]);
            let (a, b, c) = (p[i0], p[i1], p[i2]);
            if (b - a).perp_dot(c - b) * sgn <= 1e-9 {
                continue;
            }
            let inside = idx.iter().any(|&q| {
                if q == i0 || q == i1 || q == i2 {
                    return false;
                }
                let x = p[q];
                let d1 = (b - a).perp_dot(x - a) * sgn;
                let d2 = (c - b).perp_dot(x - b) * sgn;
                let d3 = (a - c).perp_dot(x - c) * sgn;
                d1 >= -1e-6 && d2 >= -1e-6 && d3 >= -1e-6
            });
            if !inside {
                found = Some(k);
                break;
            }
        }
        match found {
            Some(k) => {
                let m = idx.len();
                out.push([idx[(k + m - 1) % m], idx[k], idx[(k + 1) % m]]);
                idx.remove(k);
            }
            None => break,
        }
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    } else if idx.len() > 3 {
        for k in 1..idx.len() - 1 {
            out.push([idx[0], idx[k], idx[k + 1]]);
        }
    }
    out
}
