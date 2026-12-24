"""Procedural textures for the Crownmarket environment.

Everything is drawn here with numpy and PIL from fixed seeds and written to art/environment/textures/.
Opaque surfaces get albedo, normal and ORM (occlusion, roughness, no metal) maps. Foliage gets an RGBA PNG.
Heraldry is drawn as smooth filled shapes at twice the size and filtered down. Nothing is downloaded.
"""
import math
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from env_common import TEX_DIR

SEED = 1462


def rng_for(k):
    return np.random.default_rng(SEED + k)


def noise(n, seed, beta=2.0, aniso=(1.0, 1.0), cut=0.0):
    """Tileable noise in [0, 1]: white noise shaped in Fourier space."""
    white = rng_for(seed).standard_normal((n, n))
    f = np.fft.fftfreq(n)
    fx, fy = np.meshgrid(f, f)
    r = np.sqrt((fx * aniso[0]) ** 2 + (fy * aniso[1]) ** 2)
    r[0, 0] = 1.0
    amp = r ** -beta
    amp[0, 0] = 0.0
    if cut:  # drop whatever repeats fewer than `cut` times across: stretched noise makes broad bands of it
        amp *= 1.0 - np.exp(-((fx * n / cut) ** 2))
    out = np.real(np.fft.ifft2(np.fft.fft2(white) * amp))
    out -= out.min()
    return out / max(out.max(), 1e-9)


def _img(arr):
    return Image.fromarray(np.clip(arr * 255.0 + 0.5, 0, 255).astype(np.uint8))


def save(arr, name, size=None, quality=80):
    os.makedirs(TEX_DIR, exist_ok=True)
    img = _img(arr)
    if size:
        img = img.resize((size, size) if isinstance(size, int) else size, Image.LANCZOS)
    path = os.path.join(TEX_DIR, name)
    if name.endswith(".png"):
        img.save(path, optimize=True)
    else:
        img.save(path, quality=quality, optimize=True)


def emit(name, albedo, height, rough=None, ao=None, depth=6.0, size=None):
    """Write albedo and normal. `height` in [0,1]; `depth` is how strongly it tilts the normal. Roughness is a
    factor on the material, and occlusion is painted lightly into the albedo, so there is no third map."""
    h = height
    gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * 0.5
    gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * 0.5
    k = depth * h.shape[1] / 512.0
    nx, ny, nz = -gx * k, gy * k, np.ones_like(h)
    ln = np.sqrt(nx * nx + ny * ny + nz * nz)
    save(np.stack([nx / ln, ny / ln, nz / ln], -1) * 0.5 + 0.5, name + "_normal.jpg", size=size, quality=72)
    save(np.clip(albedo, 0, 1), name + "_albedo.jpg", size=size)


def coursed(name, n, courses, widths, tint, seed, joint=1.2, mortar=1.10, vary=0.045, moss=0.0, weather=1.0,
            depth=3.0):
    """Ashlar: large soft weathering over courses of nearly matching blocks, thin pale mortar set a little back."""
    rng = rng_for(seed)
    yy, xx = np.mgrid[0:n, 0:n]
    x = (xx + (noise(n, seed + 1, 2.0) - 0.5) * 3.0) % n
    y = (yy + (noise(n, seed + 2, 2.0) - 0.5) * 3.0) % n
    colour = np.zeros((n, n, 3))
    edge = np.zeros((n, n))
    ch = n / courses
    row_of = np.floor(y / ch).astype(int) % courses
    for r in range(courses):
        cuts = [0]
        while cuts[-1] < n - widths[0]:
            cuts.append(cuts[-1] + int(rng.integers(widths[0], widths[1])))
        cuts[-1] = n
        shift = int(rng.integers(0, n))
        sel = row_of == r
        xr = (x[sel] + shift) % n
        idx = np.clip(np.searchsorted(cuts, xr, side="right") - 1, 0, len(cuts) - 2)
        lo = np.array(cuts)[idx]
        hi = np.array(cuts)[idx + 1]
        local = y[sel] - r * ch
        edge[sel] = np.minimum(np.minimum(xr - lo, hi - xr), np.minimum(local, ch - local))
        value = rng.normal(1.0, vary, len(cuts))
        warm = rng.normal(0.0, vary * 0.3, len(cuts))
        cols = np.stack([tint[0] * value * (1 + warm), tint[1] * value, tint[2] * value * (1 - warm)], -1)
        colour[sel] = cols[idx]
    grain = noise(n, seed + 3, 1.3)
    fine = noise(n, seed + 4, 0.6)
    blotch = noise(n, seed + 5, 3.0)
    cloud = noise(n, seed + 7, 2.4)
    pits = np.clip((noise(n, seed + 6, 1.0) - 0.72) * 5, 0, 1)
    runs = np.clip((noise(n, seed + 9, 2.0, (1.0, 7.0), cut=6.0) - 0.56) * 3.2, 0, 1) * np.clip(cloud * 1.8 - 0.4, 0, 1)
    d1, d2, _ = cells(n, 6, seed + 10)
    crack = np.clip(1 - (d2 - d1) / 0.015, 0, 1) * np.clip((noise(n, seed + 11, 2.2) - 0.72) * 8, 0, 1)
    alb = colour * (0.92 + 0.16 * grain[..., None]) * (0.96 + 0.08 * fine[..., None])
    pale = np.clip((blotch - 0.55) * 2.5, 0, 1)[..., None] * 0.22 * weather
    alb = alb * (1 - pale) + np.array([0.80, 0.77, 0.70]) * pale
    soot = np.clip((0.5 - cloud) * 2.2, 0, 1)[..., None] * weather
    alb = alb * (1 - soot * np.array([0.14, 0.16, 0.18]))
    alb = alb * (1 - 0.14 * pits[..., None])
    alb = alb * (1 - runs[..., None] * weather * np.array([0.11, 0.12, 0.13]))
    alb = alb * (1 - 0.28 * crack[..., None] * min(1.0, weather))
    if moss:
        m = np.clip((noise(n, seed + 8, 2.0) - 0.62) * 4, 0, 1) * np.clip(1.6 - edge / (joint * 6), 0, 1)
        alb = alb * (1 - moss * m[..., None]) + np.array([0.28, 0.29, 0.15]) * moss * m[..., None]
    is_mortar = np.clip(1.6 - edge / joint, 0, 1)[..., None]
    mc = np.array(tint) * mortar * (0.94 + 0.12 * fine[..., None])
    mc = mc * (1 - soot * 0.12)
    alb = alb * (1 - is_mortar) + mc * is_mortar
    # a hair of shadow just below each joint says it is set back
    shadow = np.clip(1 - np.abs(edge - joint * 2.0) / joint, 0, 1)[..., None]
    alb = alb * (1 - 0.07 * shadow)
    face = np.clip((edge - joint * 0.5) / (joint * 2.5), 0, 1)
    height = face * 0.3 + grain * 0.2 + fine * 0.04 - pits * 0.1
    emit(name, alb, height, depth=depth)


def cells(n, count, seed, jitter=0.7):
    """Voronoi over a jittered grid: distance to the nearest and second point, and the cell's random value."""
    rng = rng_for(seed)
    pts = []
    for j in range(count):
        for i in range(count):
            pts.append(((i + 0.5 * (j % 2) + 0.5 + jitter * (rng.random() - 0.5)) / count,
                        (j + 0.5 + jitter * (rng.random() - 0.5)) / count, rng.random()))
    yy, xx = (np.mgrid[0:n, 0:n] + 0.5) / n
    warp = (noise(n, seed + 1, 2.0) - 0.5) * 0.35 / count
    xx = xx + warp
    yy = yy + (noise(n, seed + 2, 2.0) - 0.5) * 0.35 / count
    d1 = np.full((n, n), 9.0)
    d2 = np.full((n, n), 9.0)
    tone = np.zeros((n, n))
    for px, py, t in pts:
        dx = (xx - px + 0.5) % 1.0 - 0.5
        dy = (yy - py + 0.5) % 1.0 - 0.5
        d = np.sqrt(dx * dx + dy * dy) * count
        near = d < d1
        d2 = np.where(near, d1, np.minimum(d2, d))
        tone = np.where(near, t, tone)
        d1 = np.where(near, d, d1)
    return d1, d2, tone


def cobbles():
    n = 512
    d1, d2, tone = cells(n, 14, 40)
    gap = d2 - d1
    stone = np.clip(gap / 0.42, 0, 1)
    dome = np.sqrt(np.clip(1 - (d1 / 0.85) ** 2, 0, 1)) * stone ** 0.5
    fine = noise(n, 43, 0.8)
    blotch = noise(n, 44, 2.4)
    base = np.stack([0.50 + 0.16 * tone, 0.46 + 0.13 * tone, 0.41 + 0.09 * tone], -1)
    warm = np.clip((tone * 7.3 % 1.0) - 0.7, 0, 1)[..., None]
    base = base + warm * np.array([0.22, 0.08, -0.02])
    alb = base * (0.8 + 0.4 * fine[..., None]) * (0.82 + 0.36 * blotch[..., None]) * (0.82 + 0.28 * dome[..., None])
    m = np.clip(1 - gap / 0.14, 0, 1)[..., None]
    alb = alb * (1 - m) + np.array([0.17, 0.14, 0.10]) * (0.7 + 0.6 * fine[..., None]) * m
    emit("cobble", alb, dome * 0.9 + fine * 0.08, depth=12.0)


def paving():
    coursed("paving", 512, 4, (100, 190), (0.72, 0.62, 0.48), 50, joint=1.4, mortar=0.72, vary=0.05, weather=1.2,
            depth=3.0)


def rock():
    """Crag: upright fissures, ledges and patches of scrub."""
    n = 512
    big = noise(n, 60, 2.2, (2.6, 1.0))
    cracks = np.abs(noise(n, 61, 2.0, (3.0, 1.0)) - 0.5) * 2
    ledge = noise(n, 65, 2.2, (1.0, 3.5))
    fine = noise(n, 62, 1.0)
    alb = np.array([0.40, 0.37, 0.32]) * (0.45 + 1.05 * big[..., None]) * (0.88 + 0.24 * fine[..., None])
    crack = np.clip(1 - cracks * 7, 0, 1)
    alb = alb * (1 - 0.55 * crack[..., None])
    alb = alb * (0.8 + 0.4 * ledge[..., None])
    green = np.clip((noise(n, 63, 2.4) - 0.58) * 4, 0, 1)[..., None]
    alb = alb * (1 - green) + np.array([0.27, 0.27, 0.13]) * (0.7 + 0.6 * fine[..., None]) * green
    emit("rock", alb, big * 0.8 - crack * 0.3 + ledge * 0.3 + fine * 0.1, depth=11.0)


def grass():
    n = 512
    d1, d2, tone = cells(n, 22, 64, 1.0)
    fine = noise(n, 67, 0.9)
    big = noise(n, 68, 2.6)
    crown = np.sqrt(np.clip(1 - (d1 / 0.8) ** 2, 0, 1))
    pal = np.array([[0.30, 0.31, 0.12], [0.45, 0.33, 0.12], [0.50, 0.25, 0.09], [0.24, 0.27, 0.13],
                    [0.55, 0.42, 0.16]])
    col = pal[(tone * 4.999).astype(int)]
    wood = np.clip((big - 0.42) * 5, 0, 1)[..., None]
    meadow = np.array([0.39, 0.37, 0.19]) * (0.75 + 0.5 * fine[..., None])
    alb = meadow * (1 - wood) + col * (0.45 + 0.75 * crown[..., None]) * (0.75 + 0.5 * fine[..., None]) * wood
    emit("grass", alb, crown * wood[..., 0] * 0.8 + fine * 0.2, depth=8.0)


def plaster():
    """Old limewash: mottled, streaked below where rain gets in, cracked, and here and there fallen away."""
    n = 512
    fine = noise(n, 70, 1.2)
    mott = noise(n, 71, 2.8)
    alb = np.array([0.86, 0.78, 0.63]) * (0.82 + 0.3 * mott[..., None]) * (0.93 + 0.13 * fine[..., None])
    damp = np.clip((noise(n, 72, 2.2, (1.0, 0.25)) - 0.62) * 3, 0, 1)[..., None]
    alb = alb * (1 - damp * np.array([0.18, 0.22, 0.28]))
    runs = np.clip((noise(n, 73, 2.0, (1.0, 7.0), cut=6.0) - 0.56) * 3.0, 0, 1)[..., None]
    alb = alb * (1 - runs * np.array([0.15, 0.19, 0.23]))
    d1, d2, _ = cells(n, 5, 74)
    crack = np.clip(1 - (d2 - d1) / 0.014, 0, 1) * np.clip((noise(n, 78, 2.2) - 0.68) * 7, 0, 1)
    alb = alb * (1 - 0.32 * crack[..., None])
    fallen = np.clip((noise(n, 79, 2.6) - 0.85) * 14, 0, 1)
    under = np.array([0.66, 0.54, 0.40]) * (0.75 + 0.5 * fine[..., None])
    alb = alb * (1 - fallen[..., None]) + under * fallen[..., None]
    emit("plaster", alb, fine * 0.35 + mott * 0.4 - crack * 0.3 - fallen * 0.25, depth=3.0)


def trim():
    n = 512
    fine = noise(n, 75, 0.9)
    mott = noise(n, 76, 2.5)
    pits = np.clip((noise(n, 77, 1.1) - 0.7) * 6, 0, 1)
    alb = np.array([0.69, 0.60, 0.47]) * (0.86 + 0.26 * mott[..., None]) * (0.95 + 0.1 * fine[..., None])
    alb = alb * (1 - 0.14 * pits[..., None])
    emit("trim", alb, mott * 0.3 + fine * 0.15 - pits * 0.15, depth=3.0)


def timber():
    n = 512
    g = noise(n, 80, 2.4, (1.0, 14.0))
    fine = noise(n, 81, 1.0, (1.0, 4.0))
    rings = 0.5 + 0.5 * np.sin(g * 40.0)
    alb = np.array([0.27, 0.19, 0.125]) * (0.85 + 0.2 * rings[..., None]) * (0.8 + 0.4 * fine[..., None])
    emit("timber", alb, rings * 0.4 + fine * 0.3, depth=4.0)


def tiles(name, rows, cols, base, seed, moss):
    n = 512
    rng = rng_for(seed)
    yy, xx = np.mgrid[0:n, 0:n]
    rh, cw = n / rows, n / cols
    row = (yy // rh).astype(int) % rows
    off = (row % 2) * (cw / 2)
    col = ((xx + off) // cw).astype(int) % cols
    lx = ((xx + off) % cw) / cw
    ly = (yy % rh) / rh
    r = rng.random((rows, cols))
    tone = r[row, col]
    r2 = rng.random((rows, cols))[row, col]
    lip = 1.0 - 0.18 * (1 - ((lx - 0.5) * 2) ** 2)  # rounded lower edge of each tile
    below = ly > lip
    height = np.where(below, 0.15, 0.25 + 0.75 * ly)
    gap = np.clip(np.minimum(lx, 1 - lx) * cw / 2.5, 0, 1)
    height = height * gap
    fine = noise(n, seed + 1, 1.0)
    big = noise(n, seed + 2, 2.6)
    colr = np.array(base) * (0.68 + 0.62 * tone[..., None])
    colr = colr + (r2 > 0.82)[..., None] * np.array([-0.06, 0.02, 0.05])
    alb = colr * (0.85 + 0.3 * fine[..., None]) * (0.72 + 0.32 * ly[..., None])
    alb = alb * np.where(below, 0.45, 1.0)[..., None] * (0.5 + 0.5 * gap[..., None])
    m = np.clip((big - 0.6) * 4, 0, 1)[..., None] * moss
    alb = alb * (1 - m) + np.array([0.33, 0.30, 0.17]) * m
    emit(name, alb, height, depth=10.0)


def stripes():
    n = 512
    yy, xx = np.mgrid[0:n, 0:n]
    band = (xx // (n // 8)) % 2 == 0
    fine = noise(n, 90, 0.7)
    fold = noise(n, 91, 2.6, (1.0, 0.3))
    alb = np.where(band[..., None], np.array([0.58, 0.08, 0.05]), np.array([0.88, 0.78, 0.57]))
    weave = 0.5 + 0.5 * np.sin(xx * math.pi / 3) * np.sin(yy * math.pi / 3)
    alb = alb * (0.86 + 0.14 * weave[..., None]) * (0.75 + 0.5 * fold[..., None]) * (0.92 + 0.16 * fine[..., None])
    emit("stripe", alb, fold * 0.8 + weave * 0.03, depth=5.0)


def cloth():
    n = 256
    yy, xx = np.mgrid[0:n, 0:n]
    weave = 0.5 + 0.25 * np.sin(xx * math.pi / 2) + 0.25 * np.sin(yy * math.pi / 2)
    fine = noise(n, 92, 1.6)
    alb = np.array([0.55, 0.45, 0.30]) * (0.8 + 0.2 * weave[..., None]) * (0.8 + 0.4 * fine[..., None])
    emit("cloth", alb, weave * 0.1 + fine * 0.4, depth=3.0)


def windows():
    """Leaded lights: one casement, 0.6 x 0.9 m, diamond panes in a timber frame."""
    w, h = 256, 384
    yy, xx = np.mgrid[0:h, 0:w]
    a = ((xx + yy) / 36.0) % 1.0
    b = ((xx - yy) / 36.0) % 1.0
    lead = (np.minimum(a, 1 - a) < 0.07) | (np.minimum(b, 1 - b) < 0.07)
    pane = (np.floor((xx + yy) / 36.0) * 7 + np.floor((xx - yy) / 36.0) * 13) % 11 / 11.0
    frame = (xx < 18) | (xx > w - 19) | (yy < 18) | (yy > h - 19) | (np.abs(xx - w // 2) < 8)
    for name, glass in (("window", (0.10, 0.15, 0.17)), ("window_warm", (0.92, 0.66, 0.34))):
        alb = np.array(glass) * (0.6 + 0.8 * pane[..., None])
        alb = np.where(lead[..., None], np.array([0.06, 0.06, 0.06]), alb)
        alb = np.where(frame[..., None], np.array([0.20, 0.12, 0.07]), alb)
        if name == "window":
            height = np.where(frame, 0.9, np.where(lead, 0.6, pane * 0.3))
            emit(name, alb, height, depth=4.0, size=(256, 512))
        else:
            save(alb, name + "_albedo.jpg", size=(256, 512))


# ---- heraldry -----------------------------------------------------------------------------------

def curve(points, n=14, closed=False):
    """Catmull-Rom through control points."""
    pts = list(points)
    pts = [pts[-1]] + pts + pts[:2] if closed else [pts[0]] + pts + [pts[-1]]
    out = []
    for i in range(1, len(pts) - 2):
        p0, p1, p2, p3 = pts[i - 1], pts[i], pts[i + 1], pts[i + 2]
        for k in range(n):
            t = k / n
            out.append(tuple(0.5 * (2 * p1[j] + (p2[j] - p0[j]) * t + (2 * p0[j] - 5 * p1[j] + 4 * p2[j] - p3[j]) * t * t
                                    + (3 * p1[j] - p0[j] - 3 * p2[j] + p3[j]) * t * t * t) for j in (0, 1)))
    if not closed:
        out.append(points[-1])
    return out


class Art:
    """Draws in a 100-unit-wide space onto a mask."""

    def __init__(self, w, h, scale=None, off=(0, 0)):
        self.img = Image.new("L", (w, h), 0)
        self.d = ImageDraw.Draw(self.img)
        self.k = scale or w / 100.0
        self.off = off

    def p(self, q):
        return (q[0] * self.k + self.off[0], q[1] * self.k + self.off[1])

    def shape(self, pts, fill=255, smooth=True):
        q = curve(pts, closed=True) if smooth else pts
        self.d.polygon([self.p(a) for a in q], fill=fill)

    def disc(self, c, r, fill=255):
        x, y = self.p(c)
        r *= self.k
        self.d.ellipse([x - r, y - r, x + r, y + r], fill=fill)

    def stroke(self, pts, w0, w1, fill=255):
        q = curve(pts, 40)
        for i, a in enumerate(q):
            self.disc(a, (w0 + (w1 - w0) * i / (len(q) - 1)) / 2, fill)

    def leaf(self, base, ang, ln, wd, fill=255):
        c, s = math.cos(ang), math.sin(ang)

        def r(u, v):
            return (base[0] + u * c - v * s, base[1] + u * s + v * c)

        self.shape([r(0, 0), r(ln * 0.3, wd * 0.5), r(ln * 0.7, wd * 0.36), r(ln, 0), r(ln * 0.7, -wd * 0.36),
                    r(ln * 0.3, -wd * 0.5)], fill)

    def mask(self, size):
        return np.asarray(self.img.resize(size, Image.LANCZOS)).astype(float) / 255.0


def lion(a):
    """A lion rampant facing the hoist, in a box 100 wide and 140 tall."""
    # tail: rises behind the back and ends in a three-lobed tuft
    a.stroke([(68, 96), (84, 100), (93, 86), (86, 70), (76, 60), (78, 45), (87, 37)], 7.5, 4.0)
    a.shape([(86, 41), (80, 33), (83, 24), (89, 17), (90, 27), (97, 23), (94, 34), (99, 36), (93, 42)])
    a.leaf((90, 82), -0.5, 10, 5)
    a.leaf((79, 62), 2.9, 10, 5)
    # body: deep chest, narrow waist, round haunch
    a.shape([(33, 42), (46, 36), (58, 44), (60, 58), (62, 70), (73, 80), (76, 92), (70, 102), (58, 101), (52, 92),
             (52, 80), (44, 74), (35, 66), (31, 54)])
    # standing hind leg
    a.stroke([(68, 92), (66, 106), (58, 114)], 17, 9)
    a.stroke([(58, 113), (67, 122), (66, 129), (58, 134)], 8.5, 6.5)
    # lifted hind leg
    a.stroke([(62, 92), (50, 90), (38, 96)], 16, 9)
    a.stroke([(39, 95), (38, 106), (31, 111), (23, 111)], 8.5, 6.5)
    # forelegs
    a.stroke([(40, 50), (30, 49), (21, 44), (15, 38)], 13, 6.5)
    a.stroke([(41, 60), (33, 68), (23, 70), (15, 66)], 12, 6.5)
    for c, ang in (((14, 37), 3.9), ((13, 65), 3.6), ((21, 112), 3.0), ((56, 134), 2.9)):
        a.disc(c, 4.4)
        for k in (-0.75, 0.0, 0.75):
            d = ang + k
            a.shape([(c[0] + 2.8 * math.cos(d - 0.5), c[1] + 2.8 * math.sin(d - 0.5)),
                     (c[0] + 7.6 * math.cos(d), c[1] + 7.6 * math.sin(d)),
                     (c[0] + 9.6 * math.cos(d + 0.5), c[1] + 9.6 * math.sin(d + 0.5)),
                     (c[0] + 3.4 * math.cos(d + 0.5), c[1] + 3.4 * math.sin(d + 0.5))])
    # tufts of hair at the elbows and hocks
    a.leaf((38, 54), 1.2, 9, 4)
    a.leaf((64, 108), 0.2, 9, 4)
    a.leaf((40, 100), 0.6, 8, 3.5)
    # mane: locks sweeping back from the head
    for base, ang, ln in (((34, 22), -0.75, 17), ((39, 27), -0.25, 19), ((41, 34), 0.15, 20), ((41, 41), 0.55, 19),
                          ((37, 46), 1.0, 17), ((31, 45), 1.45, 14), ((36, 20), -1.25, 12)):
        a.leaf((base[0] - 3, base[1]), ang, ln, 9)
    a.disc((34, 32), 12.5)
    # head, with open jaws and a curling tongue
    a.shape([(40, 20), (32, 15), (24, 17), (18, 22), (10, 24), (9, 29), (17, 30), (25, 31), (30, 34), (20, 36),
             (13, 37), (15, 42), (23, 43), (33, 42), (40, 36)])
    a.shape([(32, 17), (33, 6), (38, 10), (41, 19)])
    a.stroke([(24, 34), (15, 33), (9, 35), (6, 32)], 2.8, 1.2)


def lion_details(a):
    a.disc((24, 23), 1.7)
    a.stroke([(20, 20), (25, 19), (29, 21)], 1.0, 0.8)
    for pts in ([(32, 24), (40, 25), (47, 22)], [(33, 31), (42, 33), (51, 33)], [(32, 37), (40, 42), (48, 46)],
                [(58, 64), (62, 76), (72, 82)], [(52, 92), (60, 86), (70, 88)], [(34, 58), (42, 62), (48, 72)],
                [(36, 47), (41, 49), (44, 55)]):
        a.stroke(pts, 1.3, 0.5)


def heron(a):
    """A heron standing in profile, facing the hoist, in a box 100 wide and 140 tall."""
    a.shape([(42, 62), (52, 54), (64, 56), (74, 66), (82, 80), (93, 98), (78, 92), (66, 86), (54, 84), (44, 76)])
    a.stroke([(48, 68), (40, 58), (41, 48), (50, 40), (52, 30), (46, 23)], 13, 5.5)
    a.disc((43, 22), 5.4)
    a.shape([(40, 18.5), (26, 23), (9, 30), (27, 27), (42, 26.5)], smooth=False)
    a.stroke([(46, 19), (56, 17), (66, 21)], 2.0, 0.6)
    a.stroke([(47, 21), (55, 22), (62, 28)], 1.4, 0.5)
    # breast plumes
    for x, y in ((43, 66), (46, 72), (51, 77)):
        a.leaf((x, y), 2.0, 11, 3.6)
    # legs and toes
    for hip, knee, foot in (((55, 82), (51, 101), (55, 122)), ((65, 84), (64, 103), (71, 121))):
        a.stroke([hip, knee], 3.4, 2.2)
        a.stroke([knee, foot], 2.2, 2.0)
        for dx, dy in ((-10, 4), (-6, 7), (7, 4)):
            a.stroke([foot, (foot[0] + dx * 0.6, foot[1] + dy * 0.35), (foot[0] + dx, foot[1] + dy)], 2.0, 0.8)


def heron_details(a):
    a.disc((42, 21), 1.3)
    for i, pts in enumerate(([(50, 62), (64, 66), (80, 84)], [(52, 68), (64, 73), (76, 86)],
                             [(50, 74), (60, 79), (70, 85)])):
        a.stroke(pts, 1.5, 0.5)
    a.stroke([(46, 58), (58, 58), (68, 64)], 1.3, 0.6)


def foliage_border(a, height):
    """Two vines climbing the sides and one along the head, with paired leaves and buds."""
    for side in (0, 1):
        def m(q):
            return (100 - q[0], q[1]) if side else q

        pts = [m((10 + 3.0 * math.sin(i * 1.45), 8 + i * (height - 40) / 11)) for i in range(12)]
        a.stroke(pts, 2.0, 1.4)
        for i in range(1, 11):
            x, y = 10 + 3.0 * math.sin(i * 1.45), 8 + i * (height - 40) / 11
            for dirx in (-1, 1):
                ang = -math.pi / 2 + dirx * 0.95
                base = m((x, y + dirx * 2))
                if side:
                    ang = math.pi - ang
                a.leaf(base, ang, 9.5, 5.0)
            a.disc(m((x + 5.0 * (-1 if i % 2 else 1), y + 8)), 1.5)
    a.stroke([(12, 9), (30, 6), (50, 10), (70, 6), (88, 9)], 1.8, 1.8)
    for x in (24, 38, 50, 62, 76):
        a.leaf((x, 8), -1.8 if x < 50 else -1.35, 7, 3.6)
        a.leaf((x, 8), 1.2 if x < 50 else 1.9, 7, 3.6)
    for x0 in (20, 80):
        a.stroke([(x0, height - 34), (50 + (x0 - 50) * 0.45, height - 24), (50, height - 31)], 1.6, 1.2)
        a.leaf((50 + (x0 - 50) * 0.6, height - 28), 1.57 + (x0 - 50) * 0.012, 9, 4.5)


def banner(name, height, field, layers, frame_px):
    """`height` is in the 100-wide drawing space. layers: list of (draw function, colour, placement)."""
    w, h = 512, 1024
    ss = 2
    sx = w * ss / 100.0
    fine = noise(512, 95, 0.8)
    folds = noise(1024, 96, 2.8, (6.0, 1.0))[:h, :w]
    big = noise(1024, 97, 2.2)[:h, :w]
    yy, xx = np.mgrid[0:h, 0:w]
    img = np.array(field) * np.ones((h, w, 3))
    img *= (0.82 + 0.36 * big[..., None])
    # The texture is stretched to the cloth, so vertical units are h/height while horizontal are w/100.
    for fn, colour, place in layers:
        k, ox, oy = place
        art = Art(w * ss, int(height * sx), scale=sx * k, off=(ox * sx, oy * sx))
        fn(art)
        m = art.mask((w, h))[..., None]
        soft = np.asarray(Image.fromarray((m[..., 0] * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(3)))
        shadow = (soft / 255.0)[..., None]
        img = img * (1 - 0.3 * np.roll(shadow, (4, 3), (0, 1)))
        img = img * (1 - m) + np.array(colour) * (0.85 + 0.3 * big[..., None]) * m
    edge = np.minimum(np.minimum(xx, w - 1 - xx), np.minimum(yy, h - 1 - yy))
    for lo, hi in ((0, frame_px), (frame_px + 8, frame_px + 13)):
        band = ((edge >= lo) & (edge < hi))[..., None]
        img = np.where(band, np.array([0.80, 0.60, 0.20]) * (0.75 + 0.5 * fine[np.ix_(yy[:, 0] % 512, xx[0] % 512)]
                                                              )[..., None], img)
    img *= (0.84 + 0.32 * folds)[..., None]
    # the weave is painted at the size that ships, so that the threads survive
    small = np.asarray(_img(img).resize((256, 512), Image.LANCZOS)).astype(float) / 255.0
    sy, sx_ = np.mgrid[0:512, 0:256]
    threads = 0.5 + 0.25 * np.cos(sx_ * math.pi / 2) + 0.25 * np.cos(sy * math.pi / 2)
    slub = noise(512, 98, 1.0, (1.0, 6.0))[:, :256]
    small = small * (0.80 + 0.22 * threads + 0.16 * (slub - 0.5))[..., None]
    save(small, name + "_albedo.jpg", quality=82)
    h = np.asarray(_img(folds).resize((256, 512))).astype(float) / 255.0
    emit_h = h * 0.6 + threads * 0.12
    gx = (np.roll(emit_h, -1, 1) - np.roll(emit_h, 1, 1)) * 3
    gy = (np.roll(emit_h, -1, 0) - np.roll(emit_h, 1, 0)) * 3
    ln = np.sqrt(gx * gx + gy * gy + 1)
    save(np.stack([-gx / ln, gy / ln, 1 / ln], -1) * 0.5 + 0.5, name + "_normal.jpg")


def banners():
    def with_details(fn, det):
        return [fn, det]

    gold = (0.84, 0.64, 0.24)
    red = (0.50, 0.06, 0.04)
    ochre = (0.68, 0.43, 0.10)
    # Lion banner: 1 x 2 cloth, so the drawing space is 100 x 200.
    banner("banner_lion", 200.0, ochre,
           [(lion, red, (0.90, 5.0, 25.0)), (lion_details, ochre, (0.90, 5.0, 25.0))], 14)
    navy = (0.045, 0.10, 0.24)
    cream = (0.86, 0.82, 0.68)
    banner("banner_heron", 250.0, navy,
           [(lambda a: foliage_border(a, 250.0), gold, (1.0, 0.0, 0.0)),
            (heron, cream, (0.92, 2.0, 50.0)), (heron_details, navy, (0.92, 2.0, 50.0))], 10)


# ---- foliage ------------------------------------------------------------------------------------

LEAF_COLOURS = [(0.55, 0.09, 0.04), (0.74, 0.27, 0.05), (0.78, 0.50, 0.10), (0.42, 0.18, 0.06)]


def maple_points(cx, cy, r, ang):
    """A five-lobed leaf outline with toothed edges."""
    lobes = [(0.0, 1.0), (0.38, 0.55), (0.95, 0.92), (1.35, 0.48), (2.05, 0.66), (2.6, 0.34), (math.pi, 0.16)]
    half = []
    for i, (a, rr) in enumerate(lobes):
        half.append((a, rr))
        if i + 1 < len(lobes):
            a2, r2 = lobes[i + 1]
            half.append((a + (a2 - a) * 0.3, rr * 0.7 + r2 * 0.3 + 0.04))
            half.append((a + (a2 - a) * 0.55, rr * 0.45 + r2 * 0.55 - 0.05))
    full = half + [(-a, rr) for a, rr in reversed(half[1:-1])]
    return [(cx + r * rr * math.sin(a + ang), cy - r * rr * math.cos(a + ang)) for a, rr in full]


def _leaf(d, cx, cy, r, ang, colour, shade):
    rgb = tuple(int(min(255, c * shade * 255)) for c in colour)
    d.polygon(maple_points(cx, cy, r, ang), fill=rgb + (255,))
    vein = tuple(int(min(255, c * shade * 1.35 * 255)) for c in colour) + (255,)
    for a, ln in ((0.0, 0.85), (0.95, 0.72), (-0.95, 0.72), (2.0, 0.45), (-2.0, 0.45)):
        d.line([(cx, cy), (cx + r * ln * math.sin(a + ang), cy - r * ln * math.cos(a + ang))], fill=vein,
               width=max(1, int(r / 22)))
    d.line([(cx, cy), (cx - r * 0.55 * math.sin(ang), cy + r * 0.55 * math.cos(ang))], fill=(72, 34, 16, 255),
           width=max(1, int(r / 16)))


def _bleed(img, colour):
    """Give transparent texels a leaf colour, so that smaller mips do not darken toward black."""
    a = np.asarray(img).astype(float)
    empty = a[..., 3] < 128
    a[empty, :3] = np.array(colour) * 255
    return Image.fromarray(a.astype(np.uint8))


def foliage():
    rng = rng_for(100)
    n = 512
    # Single leaves: a 2 x 2 atlas.
    img = Image.new("RGBA", (n * 2, n * 2), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    for i in range(4):
        _leaf(d, n * (i % 2) + n * 0.5, n * (i // 2) + n * 0.52, n * 0.47, rng.uniform(-0.15, 0.15),
              LEAF_COLOURS[i], 1.0)
    _bleed(img.resize((n, n), Image.LANCZOS), (0.6, 0.22, 0.06)).save(os.path.join(TEX_DIR, "leaf_single_alpha.png"),
                                                                     optimize=True)
    # A clump of many leaves for tree crowns, dense in the middle and ragged at the edge.
    img = Image.new("RGBA", (n * 2, n * 2), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    for _ in range(260):
        a, rr = rng.uniform(0, 2 * math.pi), math.sqrt(rng.random())
        cx, cy = n + rr * n * 0.82 * math.cos(a), n + rr * n * 0.82 * math.sin(a)
        colour = LEAF_COLOURS[int(rng.choice(4, p=[0.18, 0.4, 0.3, 0.12]))]
        shade = 0.62 + 0.5 * (1 - (cy / (n * 2))) + rng.uniform(-0.15, 0.15)
        _leaf(d, cx, cy, n * rng.uniform(0.13, 0.19), rng.uniform(-3.1, 3.1), colour, shade)
    _bleed(img.resize((n // 2, n // 2), Image.LANCZOS), (0.62, 0.28, 0.07)).save(os.path.join(TEX_DIR, "leaf_canopy_alpha.png"),
                                                                      optimize=True)


def planks():
    """Oak boards, mid brown, five to the tile."""
    n = 512
    rng = rng_for(131)
    yy, xx = np.mgrid[0:n, 0:n]
    g = noise(n, 132, 2.3, (1.0, 14.0))
    fine = noise(n, 133, 1.0, (1.0, 4.0))
    bw = n / 5.0
    col = (xx // bw).astype(int) % 5
    tone = rng.uniform(0.86, 1.14, 5)[col]
    seam = np.clip(2.0 - np.minimum(xx % bw, bw - xx % bw), 0, 1)
    ends = rng.integers(0, n, 5)[col]
    butt = np.clip(2.0 - np.abs(((yy - ends) % n) - n / 2), 0, 1)
    rings = 0.5 + 0.5 * np.sin(g * 34.0)
    alb = np.array([0.47, 0.31, 0.17]) * (tone * (0.91 + 0.14 * rings) * (0.88 + 0.24 * fine))[..., None]
    alb = alb * (1 - 0.45 * np.maximum(seam, butt))[..., None]
    emit("planks", alb, rings * 0.15 + fine * 0.1 - np.maximum(seam, butt) * 0.6, depth=3.0)


def meadow():
    """Turf underfoot, the same the year round: short blades and worn, drier patches. What the season drops or
    grows on it (leaves, tufts, flowers) lies on top and is dated."""
    n = 512
    blades = noise(n, 191, 1.2, (5.0, 1.0))
    fine = noise(n, 192, 0.6)
    patch = noise(n, 193, 2.6)
    dry = np.clip((noise(n, 194, 2.2) - 0.58) * 2.4, 0, 1)[..., None]
    alb = np.array([0.23, 0.29, 0.11]) * (1 - dry) + np.array([0.34, 0.33, 0.15]) * dry
    alb = alb * ((0.7 + 0.6 * blades) * (0.85 + 0.3 * fine) * (0.88 + 0.24 * patch))[..., None]
    emit("meadow", alb, blades * 0.3 + fine * 0.2, depth=3.0)


def litter():
    """Fallen leaves, lying thick in places: a cutout laid over turf and earth in autumn."""
    n = 512
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    rng = rng_for(195)
    for _ in range(70):
        a, rr = rng.uniform(0, 2 * math.pi), rng.uniform(0, 1) ** 1.05
        x, y = n / 2 + rr * n * 0.45 * math.cos(a), n / 2 + rr * n * 0.45 * math.sin(a)
        _leaf(d, x, y, rng.uniform(10.0, 17.0), rng.uniform(-3.1, 3.1),
              LEAF_COLOURS[int(rng.integers(4))], rng.uniform(0.7, 1.0))
    img = img.resize((256, 256), Image.LANCZOS)
    _bleed(img, (0.55, 0.25, 0.07)).save(os.path.join(TEX_DIR, "litter_alpha.png"), optimize=True)


def tufts():
    """Spring ground cover for crossed cards: a clump of grass blades with daisies, buttercups and speedwell.
    The left half carries flowers, the right half is grass alone."""
    w, h = 1024, 512
    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    rng = rng_for(196)
    for half in (0, 1):
        for _ in range(95):
            x = half * 512 + 256 + rng.normal(0, 90)
            x = min(max(x, half * 512 + 40), half * 512 + 472)
            top = rng.uniform(90, 400)
            lean = rng.uniform(-70, 70)
            tip = min(max(x + lean, half * 512 + 8), half * 512 + 504)
            g = int(rng.uniform(100, 180))
            d.polygon([(x - 11, h), (x + 11, h), (tip, top)], fill=(int(g * 0.46), int(g * 0.76), int(g * 0.22), 255))
    for k in range(24):
        x, y = rng.uniform(60, 450), rng.uniform(100, 330)
        col = [(250, 248, 235), (250, 248, 235), (245, 200, 30), (110, 130, 230)][k % 4]
        d.line([(x, h - 60), (x, y)], fill=(70, 120, 30, 255), width=8)
        r = rng.uniform(17, 27)
        for p in range(6):
            a = 2 * math.pi * p / 6
            d.ellipse([x + r * 0.7 * math.cos(a) - r * 0.55, y + r * 0.7 * math.sin(a) - r * 0.55,
                       x + r * 0.7 * math.cos(a) + r * 0.55, y + r * 0.7 * math.sin(a) + r * 0.55], fill=col + (255,))
        d.ellipse([x - r * 0.45, y - r * 0.45, x + r * 0.45, y + r * 0.45], fill=(235, 170, 20, 255))
    img = img.resize((256, 128), Image.LANCZOS)
    _bleed(img, (0.22, 0.38, 0.08)).save(os.path.join(TEX_DIR, "tuft_alpha.png"), optimize=True)


def signs():
    """Painted shop and way signs, four to the sheet: a ferry boat, a loaf, a boot and a tankard, each flat
    bright shapes that read from across a street."""
    n = 1024
    img = Image.new("RGB", (n, n), (226, 210, 170))
    d = ImageDraw.Draw(img)

    def cell(i):
        return (i % 2) * 512, (i // 2) * 512

    def P_(o, pts):
        return [(o[0] + x, o[1] + y) for x, y in pts]

    grounds = [(226, 210, 170), (120, 36, 28), (38, 66, 52), (36, 48, 82)]
    for i, col in enumerate(grounds):
        x, y = cell(i)
        d.rectangle([x, y, x + 511, y + 511], fill=col)
        d.rectangle([x + 18, y + 18, x + 493, y + 493], outline=(196, 150, 60), width=16)
    o = cell(0)  # the ferry: a boat with its ferryman poling, on three waves
    dark, wood = (60, 34, 20), (140, 80, 36)
    d.polygon(P_(o, [(52, 290), (460, 290), (400, 372), (120, 372)]), fill=wood, outline=dark, width=12)
    d.line(P_(o, [(62, 290), (450, 290)]), fill=dark, width=18)
    d.ellipse([o[0] + 214, o[1] + 92, o[0] + 276, o[1] + 154], fill=dark)
    d.polygon(P_(o, [(208, 286), (222, 160), (272, 160), (296, 286)]), fill=(150, 44, 30))
    d.line(P_(o, [(350, 70), (196, 346)]), fill=dark, width=18)
    d.line(P_(o, [(250, 190), (318, 140)]), fill=(150, 44, 30), width=26)
    for k, yy in enumerate((398, 430, 462)):
        pts = [(46 + 20 * j + 10 * k, yy + 13 * math.sin(j * 1.25)) for j in range(21)]
        d.line(P_(o, pts), fill=(36, 74, 130), width=15, joint="curve")
    o = cell(1)  # a loaf
    d.ellipse([o[0] + 80, o[1] + 150, o[0] + 432, o[1] + 380], fill=(214, 160, 76), outline=(70, 36, 16), width=14)
    for k in range(3):
        x = 170 + 80 * k
        d.line(P_(o, [(x, 190), (x - 34, 300)]), fill=(120, 70, 30), width=22)
    o = cell(2)  # a boot
    d.polygon(P_(o, [(170, 80), (300, 80), (290, 280), (420, 330), (430, 400), (170, 400)]), fill=(196, 140, 70),
              outline=(30, 20, 12), width=14)
    d.rectangle([o[0] + 164, o[1] + 390, o[0] + 438, o[1] + 430], fill=(30, 20, 12))
    o = cell(3)  # a tankard
    d.ellipse([o[0] + 296, o[1] + 190, o[0] + 420, o[1] + 340], outline=(214, 196, 150), width=34)
    d.rectangle([o[0] + 130, o[1] + 150, o[0] + 334, o[1] + 420], fill=(176, 180, 190), outline=(20, 20, 30), width=14)
    for cx in (156, 212, 268, 316):
        d.ellipse([o[0] + cx - 44, o[1] + 96, o[0] + cx + 44, o[1] + 184], fill=(245, 240, 222))
    img = img.resize((512, 512), Image.LANCZOS)
    img.save(os.path.join(TEX_DIR, "signs_albedo.jpg"), quality=86, optimize=True)


def smoke():
    """A wisp: a ragged column, thin and dense at the foot, broad and full of holes above."""
    n = 512
    yy, xx = np.mgrid[0:n, 0:n] / (n - 1.0)
    up = 1.0 - yy
    wander = (noise(n, 197, 2.6) - 0.5) * 0.35
    half = 0.08 + 0.34 * up
    core = 1.0 - np.abs(xx - 0.5 - wander - 0.08 * np.sin(up * 7.0)) / half
    puff = noise(n, 198, 2.0)
    wisp = noise(n, 199, 1.1)
    alpha = np.clip((core * 0.75 + (puff - 0.5) * 1.3 + (wisp - 0.5) * 0.9 - 0.12 - 0.42 * up) * 7.0, 0, 1)
    alpha[:4] = 0.0
    shade = 0.80 + 0.2 * puff
    alb = np.stack([shade * 0.95, shade * 0.95, shade], -1)
    img = _img(np.concatenate([alb, alpha[..., None]], -1))
    img.resize((128, 256), Image.LANCZOS).save(os.path.join(TEX_DIR, "smoke_alpha.png"), optimize=True)


def oak():
    """Planed oak for furniture: long grain and no joints, so that small parts do not look tiled."""
    n = 512
    g = noise(n, 135, 2.5, (12.0, 1.0))
    fine = noise(n, 136, 1.1, (6.0, 1.0))
    broad = noise(n, 137, 2.8)
    rings = 0.5 + 0.5 * np.sin(g * 30.0)
    alb = np.array([0.46, 0.29, 0.155]) * ((0.95 + 0.08 * rings) * (0.9 + 0.2 * fine) * (0.9 + 0.2 * broad))[..., None]
    emit("oak", alb, rings * 0.2 + fine * 0.2, depth=2.5)


def thatch():
    n = 512
    straw = noise(n, 141, 1.2, (1.0, 9.0), cut=14.0)
    clump = noise(n, 142, 2.4)
    yy, _ = np.mgrid[0:n, 0:n]
    lap = ((yy + clump * 30) % 128) / 128.0
    alb = np.array([0.62, 0.47, 0.22]) * (0.6 + 0.66 * straw)[..., None] * (0.9 + 0.16 * clump)[..., None]
    alb = alb * (1 - 0.3 * np.clip((lap - 0.82) * 6, 0, 1))[..., None]
    emit("thatch", alb, straw * 0.6 + lap * 0.4, depth=5.0)


def dirt():
    n = 512
    mott = noise(n, 151, 2.4)
    fine = noise(n, 152, 0.8)
    stones = np.clip((noise(n, 153, 1.4) - 0.7) * 7, 0, 1)
    alb = np.array([0.40, 0.31, 0.20]) * (0.75 + 0.5 * mott)[..., None] * (0.85 + 0.3 * fine)[..., None]
    alb = alb * (1 - stones[..., None]) + np.array([0.52, 0.47, 0.38]) * stones[..., None]
    emit("dirt", alb, mott * 0.2 + stones * 0.4 + fine * 0.1, depth=4.0)


def verge():
    """The ragged edge of a track: the same earth, breaking up into crumbs toward the turf (top of the picture
    solid, bottom clear)."""
    w, h = 512, 128
    mott = noise(512, 151, 2.4)[:h]
    fine = noise(512, 152, 0.8)[:h]
    alb = np.array([0.40, 0.31, 0.20]) * (0.75 + 0.5 * mott)[..., None] * (0.85 + 0.3 * fine)[..., None]
    across = np.linspace(0.0, 1.0, h)[:, None] * np.ones((h, w))
    ragged = (noise(512, 154, 2.0)[:h] - 0.5) * 0.9 + (noise(512, 155, 0.9)[200:200 + h] - 0.5) * 0.7
    alpha = np.clip((0.55 - across - ragged) * 8 + 0.5, 0, 1)
    alpha[:3] = 1.0
    alpha[-3:] = 0.0
    save(np.concatenate([alb, alpha[..., None]], -1), "verge_alpha.png")


def field():
    """Reaped ground: ragged tufts of stubble over dry earth, loosely in drills."""
    n = 512
    yy, xx = np.mgrid[0:n, 0:n]
    wob = noise(n, 161, 1.8) * 60
    drill = 0.5 + 0.5 * np.cos((xx + wob) * math.pi * 2 * 8 / n)
    tuft = noise(n, 162, 0.9, (1.0, 3.0))
    patch = noise(n, 163, 2.6)
    fine = noise(n, 164, 0.5)
    straw = np.clip(0.55 + (drill - 0.5) * 0.45 + (tuft - 0.5) * 2.4 + (fine - 0.5) * 1.4, 0, 1)[..., None]
    alb = np.array([0.47, 0.36, 0.19]) * (1 - straw) + np.array([0.64, 0.51, 0.25]) * straw
    alb = alb * (0.8 + 0.4 * patch)[..., None]
    emit("field", alb, straw[..., 0] * 0.5 + tuft * 0.2, depth=4.0)


def glass():
    """Small leaded quarries of greenish white glass, lit from outside."""
    n = 512
    yy, xx = np.mgrid[0:n, 0:n]
    u = (xx + yy * 0.5) * 6 / n
    v = (xx - yy * 0.5) * 6 / n
    lead = np.clip(1.6 - np.minimum(np.abs(u - np.round(u)), np.abs(v - np.round(v))) * 40, 0, 1)
    pane = (np.floor(u) * 7 + np.floor(v) * 13).astype(int) % 11
    tone = rng_for(171).uniform(0.82, 1.08, 11)[pane]
    alb = np.array([0.80, 0.82, 0.70]) * (tone * (0.9 + 0.2 * noise(n, 172, 2.0)))[..., None]
    alb = alb * (1 - lead[..., None]) + np.array([0.10, 0.09, 0.08]) * lead[..., None]
    save(np.clip(alb, 0, 1), "glass_albedo.jpg")


def inlay():
    """The council table seen from above: dark walnut, a ring of gilt oak leaves and the Vale heron."""
    n = 1024
    g = noise(n, 181, 2.4, (10.0, 1.0))
    alb = np.array([0.30, 0.17, 0.09]) * (0.8 + 0.3 * (0.5 + 0.5 * np.sin(g * 30)))[..., None]
    a = Art(n, n)
    for r, w in ((47.0, 1.0), (44.0, 0.45), (25.0, 0.5)):
        for i in range(600):
            t = 2 * math.pi * i / 600
            a.disc((50 + r * math.cos(t), 50 + r * math.sin(t)), w)
    for i in range(36):
        t = 2 * math.pi * i / 36
        r = 34.5 + 1.6 * math.sin(i * 2.1)
        base = (50 + r * math.cos(t), 50 + r * math.sin(t))
        for sg in (-1, 1):
            a.leaf(base, t + math.pi / 2 + sg * 0.75, 8.0, 3.8)
        a.stroke([base, (50 + 34.5 * math.cos(t + 0.17), 50 + 34.5 * math.sin(t + 0.17))], 0.8, 0.8)
    gold = a.mask((n, n))[..., None]
    b = Art(n, n, scale=n / 100.0 * 0.34, off=(n * 0.335, n * 0.27))
    heron(b)
    bird = b.mask((n, n))[..., None]
    alb = alb * (1 - gold) + np.array([0.72, 0.52, 0.22]) * gold
    alb = alb * (1 - bird) + np.array([0.82, 0.72, 0.46]) * bird
    emit("inlay", alb, (gold + bird)[..., 0] * 0.25, depth=2.0, size=512)


def build_all():
    os.makedirs(TEX_DIR, exist_ok=True)
    for f in os.listdir(TEX_DIR):
        os.remove(os.path.join(TEX_DIR, f))
    coursed("stone", 512, 8, (80, 165), (0.67, 0.57, 0.44), 1)
    coursed("stone_old", 512, 8, (60, 140), (0.55, 0.50, 0.41), 11, vary=0.07, moss=0.5, weather=1.3)
    # for things far off: nearly plain, with faint courses a quarter of a metre high
    coursed("castle", 512, 32, (20, 48), (0.66, 0.62, 0.55), 21, joint=0.7, mortar=0.90, vary=0.025, moss=0.25,
            weather=1.5, depth=1.5)
    trim()
    paving()
    cobbles()
    rock()
    grass()
    plaster()
    timber()
    tiles("roof", 10, 8, (0.60, 0.27, 0.14), 82, 0.6)
    tiles("slate", 12, 9, (0.27, 0.31, 0.37), 85, 0.3)
    stripes()
    cloth()
    windows()
    banners()
    foliage()
    planks()
    meadow()
    litter()
    tufts()
    signs()
    smoke()
    oak()
    thatch()
    dirt()
    verge()
    field()
    glass()
    inlay()


if __name__ == "__main__":
    build_all()
    print("textures written to", TEX_DIR)
