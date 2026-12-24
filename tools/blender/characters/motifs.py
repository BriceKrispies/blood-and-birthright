"""Embroidery and weave patterns, drawn as vector shapes and sampled in metres."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
import paint

def bez(p0, p1, p2, p3, n=40):
    t = np.linspace(0, 1, n)[:, None]
    p0, p1, p2, p3 = map(np.array, (p0, p1, p2, p3))
    return (1 - t) ** 3 * p0 + 3 * (1 - t) ** 2 * t * p1 + 3 * (1 - t) * t ** 2 * p2 + t ** 3 * p3

class Canvas:
    """Drawing space in metres: x to the right, y upward."""
    def __init__(self, x0, x1, y0, y1, ppm=1400):
        self.x0, self.y1, self.ppm = x0, y1, ppm
        self.size = (int((x1 - x0) * ppm), int((y1 - y0) * ppm))
        self.gold = Image.new("L", self.size, 0)
        self.d = ImageDraw.Draw(self.gold)

    def pt(self, p):
        return ((p[0] - self.x0) * self.ppm, (self.y1 - p[1]) * self.ppm)

    def poly(self, pts, fill=255):
        self.d.polygon([self.pt(p) for p in pts], fill=fill)

    def stroke(self, pts, w0, w1=None, fill=255):
        """A line whose width tapers from w0 to w1 metres."""
        w1 = w0 if w1 is None else w1
        n = len(pts)
        for i, p in enumerate(pts):
            r = (w0 + (w1 - w0) * i / max(1, n - 1)) * self.ppm / 2
            x, y = self.pt(p)
            self.d.ellipse([x - r, y - r, x + r, y + r], fill=fill)
            if i:
                self.d.line([self.pt(pts[i - 1]), (x, y)], fill=fill, width=max(1, int(2 * r)))

    def leaf(self, base, angle, length, width, fill=255, vein=True):
        a = np.array([np.cos(angle), np.sin(angle)])
        b = np.array([-a[1], a[0]])
        t = np.linspace(0, 1, 24)
        lobes = 1 + 0.22 * np.abs(np.sin(t * 3.6 * np.pi))
        half = np.sin(np.pi * t ** 0.8) * width / 2 * lobes
        left = base + np.outer(t * length, a) + np.outer(half, b)
        right = base + np.outer(t * length, a) - np.outer(half, b)
        self.poly(list(left) + list(right[::-1]), fill)
        if vein:
            self.stroke([base + a * length * k for k in np.linspace(0.05, 0.75, 12)], width * 0.08, width * 0.02, fill=90)

    def sample(self, X, Y):
        a = np.asarray(self.gold.filter(ImageFilter.GaussianBlur(0.6)), np.float32) / 255
        x = ((X - self.x0) * self.ppm).astype(int)
        y = ((self.y1 - Y) * self.ppm).astype(int)
        inside = (x >= 0) & (x < a.shape[1]) & (y >= 0) & (y < a.shape[0])
        return np.where(inside, a[np.clip(y, 0, a.shape[0] - 1), np.clip(x, 0, a.shape[1] - 1)], 0)

def heron(cx=0.0, cy=0.0, s=1.0, sprays=True):
    """The heron of Vale standing among leaves. About 0.55 m wide and 0.7 m tall at s=1."""
    c = Canvas(cx - 0.33 * s, cx + 0.33 * s, cy - 0.40 * s, cy + 0.42 * s)
    def P(x, y):
        return np.array([cx + x * s, cy + y * s])
    def B(a, b, d, e, n=40):
        return bez(P(*a), P(*b), P(*d), P(*e), n)
    # body: breast round, tail drawn out to the lower left
    top = B((0.045, 0.07), (-0.02, 0.10), (-0.09, 0.035), (-0.165, -0.105))
    low = B((-0.165, -0.105), (-0.07, -0.065), (0.055, -0.085), (0.075, -0.005))
    front = B((0.075, -0.005), (0.09, 0.035), (0.08, 0.065), (0.045, 0.07))
    c.poly(list(top) + list(low) + list(front))
    # tail plumes
    for k in range(4):
        c.stroke(B((-0.07 - k * 0.012, -0.02), (-0.11 - k * 0.012, -0.06), (-0.135 - k * 0.012, -0.10), (-0.15 - k * 0.016, -0.155 + k * 0.008)), 0.020 * s, 0.002 * s)
    # neck
    neck = list(B((0.045, 0.055), (0.11, 0.10), (-0.035, 0.13), (-0.015, 0.195))) + list(B((-0.015, 0.195), (0.0, 0.245), (0.04, 0.245), (0.062, 0.232)))
    c.stroke(neck, 0.052 * s, 0.026 * s)
    # head, beak, crest
    h = P(0.063, 0.232)
    c.d.ellipse([*c.pt(h + [-0.022 * s, 0.018 * s]), *c.pt(h + [0.022 * s, -0.018 * s])], fill=255)
    c.poly([P(0.078, 0.244), P(0.205, 0.205), P(0.076, 0.220)])
    c.stroke(B((0.05, 0.245), (0.0, 0.262), (-0.035, 0.25), (-0.075, 0.222)), 0.009 * s, 0.002 * s)
    c.d.ellipse([*c.pt(h + [0.001 * s, 0.009 * s]), *c.pt(h + [0.011 * s, -0.001 * s])], fill=40)
    # wing feathers cut into the body
    for k in range(5):
        y = 0.050 - k * 0.022
        c.stroke(B((0.035 - k * 0.006, y), (-0.02, y + 0.012), (-0.07, y - 0.025), (-0.135, -0.095 - k * 0.002)), 0.0045 * s, 0.001 * s, fill=60)
    for k in range(3):
        c.stroke(B((0.052, 0.045 - k * 0.03), (0.06, 0.03 - k * 0.03), (0.055, 0.015 - k * 0.03), (0.04, 0.01 - k * 0.03)), 0.004 * s, fill=110)
    # legs
    for x0, knee, foot in ((-0.02, (-0.045, -0.16), (-0.03, -0.285)), (0.03, (0.045, -0.165), (0.04, -0.285))):
        c.stroke([P(x0, -0.06), P(*knee)], 0.012 * s, 0.009 * s)
        c.stroke([P(*knee), P(*foot)], 0.009 * s, 0.008 * s)
        for dx, dy in ((0.065, -0.008), (0.045, -0.025), (-0.035, -0.012)):
            c.stroke([P(*foot), P(foot[0] + dx, foot[1] + dy)], 0.007 * s, 0.002 * s)
    if sprays:
        stems = [((0.02, -0.31), (-0.12, -0.33), (-0.27, -0.24), (-0.24, -0.02)),
                 ((0.02, -0.31), (0.16, -0.34), (0.28, -0.22), (0.23, -0.03)),
                 ((-0.215, -0.20), (-0.27, -0.06), (-0.17, 0.05), (-0.21, 0.17)),
                 ((0.205, -0.21), (0.26, -0.07), (0.15, 0.04), (0.22, 0.15))]
        rng = np.random.RandomState(8)
        for st in stems:
            pts = B(*st, n=60)
            c.stroke(pts, 0.011 * s, 0.004 * s)
            for i in range(6, 60, 7):
                d = pts[min(i + 1, 59)] - pts[i - 1]
                a = np.arctan2(d[1], d[0])
                side = 1 if (i // 7) % 2 else -1
                c.leaf(pts[i], a + side * (0.75 + rng.rand() * 0.3), (0.056 + rng.rand() * 0.02) * s, 0.030 * s)
            c.leaf(pts[-1], np.arctan2(*(pts[-1] - pts[-3])[::-1]), 0.055 * s, 0.028 * s)
    return c

def lion(cx=0.0, cy=0.0, s=1.0, ppm=1400):
    """A lion rampant facing its own right: reared, forepaws out, tail curled over its back. About s high."""
    c = Canvas(cx - 0.55 * s, cx + 0.55 * s, cy - 0.55 * s, cy + 0.55 * s, ppm)
    P = lambda x, y: (cx + x * s, cy + y * s)
    def limb(pts, w0, w1):
        c.stroke([P(*p) for p in pts], w0 * s, w1 * s)
    def B(a, b_, d, e, w0, w1):
        c.stroke(bez(P(*a), P(*b_), P(*d), P(*e)), w0 * s, w1 * s)
    B((0.10, -0.16), (0.04, -0.02), (-0.02, 0.06), (-0.10, 0.16), 0.17, 0.19)          # trunk, haunch to chest
    for k in range(11):                                                                 # mane
        a = -0.4 + k * 0.52
        c.leaf(np.array(P(-0.13, 0.22)), a, 0.17 * s, 0.075 * s, vein=False)
    c.poly([P(*p) for p in ((-0.10, 0.34), (-0.20, 0.40), (-0.31, 0.35), (-0.33, 0.30), (-0.25, 0.29), (-0.31, 0.24), (-0.22, 0.20), (-0.10, 0.24))])
    c.poly([P(*p) for p in ((-0.12, 0.38), (-0.10, 0.46), (-0.05, 0.38))])                 # ear
    limb([(-0.12, 0.12), (-0.24, 0.10), (-0.36, 0.20), (-0.42, 0.26)], 0.085, 0.050)    # forelegs
    limb([(-0.10, 0.04), (-0.24, -0.04), (-0.34, 0.02), (-0.43, 0.02)], 0.085, 0.050)
    limb([(0.08, -0.15), (-0.04, -0.24), (0.00, -0.36), (-0.14, -0.42)], 0.11, 0.052)   # hind legs
    limb([(0.14, -0.17), (0.20, -0.30), (0.17, -0.38), (0.26, -0.45)], 0.11, 0.052)
    for x, y, a in ((-0.42, 0.26, 2.4), (-0.43, 0.02, 3.1), (-0.14, -0.42, 3.4), (0.26, -0.45, -0.3)):
        for d in (-0.6, 0.0, 0.6):                                                     # claws
            c.leaf(np.array(P(x, y)), a + d, 0.075 * s, 0.028 * s, vein=False)
    B((0.14, -0.14), (0.50, -0.14), (0.20, 0.18), (0.30, 0.34), 0.045, 0.035)            # tail
    B((0.30, 0.34), (0.36, 0.46), (0.18, 0.50), (0.18, 0.38), 0.035, 0.030)
    for a in (-2.2, -1.6, -1.0):
        c.leaf(np.array(P(0.18, 0.39)), a, 0.13 * s, 0.045 * s, vein=False)
    return c

def banner_lion(cx, cy, width, details=False, px=1024):
    """The lion of the town exactly as it flies on the banners: the environment's own drawing, `width` metres
    across, facing the viewer's left. With `details`, the lines drawn over it (eye, mane, muscle)."""
    here = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../environment")
    if here not in sys.path:
        sys.path.append(here)
    import env_textures as E
    art = E.Art(px, px * 7 // 5)
    E.lion(art)
    c = Canvas(cx - width / 2, cx + width / 2, cy - width * 0.7, cy + width * 0.7, px / width)
    body = art.mask(c.size)
    if details:
        lines = E.Art(px, px * 7 // 5)
        E.lion_details(lines)
        body = body * lines.mask(c.size)
    c.gold = Image.fromarray((body * 255).astype(np.uint8))
    return c

def vine_tile(period=0.09, width=0.06, ppm=2400):
    """One repeat of a border: two straight rules with paired leaves on a straight stem between them."""
    c = Canvas(0, period, -width / 2, width / 2, ppm)
    for y in (-width * 0.43, width * 0.43):
        c.stroke([(x, y) for x in np.linspace(-0.01, period + 0.01, 60)], width * 0.11)
    c.stroke([(x, 0.0) for x in np.linspace(-0.01, period + 0.01, 60)], width * 0.055)
    for shift in (-period, 0.0, period):
        base = np.array([period * 0.18 + shift, 0.0])
        for sgn in (-1, 1):
            c.leaf(base, sgn * 0.62, min(period * 0.55, width * 0.50), width * 0.23, vein=False)
        x, r = period * 0.82 + shift, width * 0.07
        c.d.ellipse([*c.pt((x - r, r)), *c.pt((x + r, -r))], fill=255)
    return c

def lattice_tile(cell=0.07, ppm=2400):
    """A small diagonal lattice with a quatrefoil in each diamond."""
    c = Canvas(0, cell, 0, cell, ppm)
    for k in (-1, 0, 1):
        for a_, b_ in (((0, k), (1, k + 1)), ((0, k + 1), (1, k))):
            c.stroke([(cell * (a_[0] + (b_[0] - a_[0]) * t), cell * (a_[1] + (b_[1] - a_[1]) * t)) for t in np.linspace(-0.05, 1.05, 60)], cell * 0.030)
    for cx, cy in ((cell / 2, 0), (cell / 2, cell), (0, cell / 2), (cell, cell / 2)):
        for q in range(4):
            c.leaf(np.array([cx, cy]), np.pi / 4 + q * np.pi / 2 + np.pi / 4, cell * 0.17, cell * 0.11, vein=False)
    return c

def damask_tile(cell=0.11, ppm=2000):
    """An ogee lattice with a pomegranate flower, repeatable in both directions."""
    w, h = cell, cell * 1.4
    c = Canvas(0, w, 0, h, ppm)
    for ox in (-w, 0, w):
        for side in (-1, 1):
            pts = [(ox + w / 2 + side * w / 2 * np.sin(np.pi * t) , t * h) for t in np.linspace(0, 1, 60)]
            c.stroke(pts, w * 0.045)
    def flower(cx, cy, s):
        for a in range(7):
            ang = np.pi / 2 + (a - 3) * 0.55
            c.leaf(np.array([cx, cy]), ang, s * 1.0, s * 0.42, vein=False)
        c.d.ellipse([*c.pt((cx - s * 0.3, cy + s * 0.3)), *c.pt((cx + s * 0.3, cy - s * 0.3))], fill=255)
        c.d.ellipse([*c.pt((cx - s * 0.14, cy + s * 0.14)), *c.pt((cx + s * 0.14, cy - s * 0.14))], fill=0)
        for side in (-1, 1):
            c.leaf(np.array([cx, cy - s * 0.2]), -np.pi / 2 + side * 0.9, s * 0.8, s * 0.3, vein=False)
        c.stroke([(cx, cy - s * 0.2), (cx, cy - s * 1.1)], s * 0.1)
    flower(w / 2, h / 2, w * 0.23)
    for x in (0, w):
        for y in (0, h):
            flower(x, y, w * 0.23)
    return c

def tile(c, X, Y):
    w, h = c.size[0] / c.ppm, c.size[1] / c.ppm
    return c.sample(c.x0 + np.mod(X - c.x0, w), c.y1 - h + np.mod(Y - (c.y1 - h), h))

def weave(q, fine=900):
    """Cloth grain: returns (tone multiplier, height)."""
    P = q["P"].reshape(-1, 3)
    a = paint.noise3(P, fine, 61).reshape(q["X"].shape)
    b = paint.noise3(P, 120, 62).reshape(q["X"].shape)
    c = paint.noise3(P, 24, 63).reshape(q["X"].shape)
    thread = 0.5 + 0.5 * np.sin(q["X"] * 2 * np.pi * 240) * np.sin(q["Y"] * 2 * np.pi * 240)
    return 1 + (a - 0.5) * 0.22 + (b - 0.5) * 0.14 + (c - 0.5) * 0.18, a * 0.5 + thread * 0.4

def fabric(colour, rough=0.92, pile=1.0):
    def f(q):
        tone, h = weave(q)
        col = np.array(colour, np.float32) * tone[..., None]
        return col, rough, 0.0, h * 0.5 * pile
    return f

GOLD = np.array((0.74, 0.56, 0.26), np.float32)

def embroider(col, rough, metal, height, m, q, colour=GOLD, strength=1.0):
    """Lay gold thread where mask m is set: colour, sheen, a raised stitched surface."""
    P = q["P"].reshape(-1, 3)
    stitch = paint.noise3(P * [1.0, 1.0, 0.35], 1100, 71).reshape(m.shape)
    thread = np.sin((q["X"] + q["Y"] * 0.7) * 2 * np.pi * 300)
    g = colour * (0.72 + 0.42 * stitch + 0.12 * thread)[..., None]
    col = col * (1 - m[..., None] * strength) + g * m[..., None] * strength
    rough = rough * (1 - m) + (0.46 + 0.2 * stitch) * m
    metal = metal * (1 - m) + 0.55 * m
    height = height + m * (1.6 + 0.6 * thread + 0.5 * stitch)
    return col, rough, metal, height

def patterned(ground, figure, cell=0.11, gold=False, rough=0.85, tile_=None):
    tile_ = tile_ or damask_tile(cell)
    def f(q):
        col, r, met, h = fabric(ground, rough)(q)
        r, met = np.full(q["X"].shape, r), np.zeros(q["X"].shape)
        m = tile(tile_, q["Xu"], -q["Yu"])
        tone, _ = weave(q)
        if gold:
            return embroider(col, r, met, h, m, q, np.array(figure, np.float32), 0.95)
        col = col * (1 - m[..., None]) + np.array(figure, np.float32) * tone[..., None] * m[..., None]
        return col, r - 0.2 * m, met, h + m * 0.7
    return f
