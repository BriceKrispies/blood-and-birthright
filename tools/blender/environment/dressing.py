"""What is set out at the head of Heron Bridge for the charter and for each ending: the table with the charter on it, the
toll barrier, the standards and the bunting. Written to crates/game/src/dressing/, from where dressing.rs builds them into
the program. Everything stands where the game expects it, in the coordinates of heron_bridge.json. Painted materials
only: no file carries a picture.

    /opt/bb-blender/bin/python dressing.py"""
import math
import os
import random

import numpy as np

from env_common import MB, add, sub, mul, norm, cross, write_glb
from mathutils import Vector
from mathutils.geometry import tessellate_polygon
import env_ao
import env_high
import env_place as E
import env_textures as X

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "crates", "game", "src", "dressing")
PI = math.pi

# shares of light, as all painted materials but "paint" and "rug"
NAVY = (0.008, 0.019, 0.066)
RED = (0.30, 0.016, 0.012)
OCHRE = (0.40, 0.20, 0.022)
MAROON = (0.115, 0.010, 0.012)
GREEN = (0.018, 0.095, 0.040)
CREAM = (0.62, 0.55, 0.40)
GILT = (0.40, 0.205, 0.035)
INK = (0.016, 0.011, 0.009)
SKIN = (0.66, 0.52, 0.31)     # parchment
OAK = (0.155, 0.082, 0.036)
WAX = (0.175, 0.008, 0.008)
LEATHER = (0.105, 0.036, 0.017)


# ---- shapes cut from the drawings of the banners ---------------------------------------------------

def _thin(pts, eps):
    """The points of an open line that matter, to within eps."""
    if len(pts) < 3:
        return pts
    a, b = pts[0], pts[-1]
    dx, dy = b[0] - a[0], b[1] - a[1]
    ln = math.hypot(dx, dy) or 1e-9
    far, at = max((abs((p[0] - a[0]) * dy - (p[1] - a[1]) * dx) / ln, i) for i, p in enumerate(pts[1:-1], 1))
    return _thin(pts[:at + 1], eps)[:-1] + _thin(pts[at:], eps) if far > eps else [a, b]


def cut(draw, eps=0.5, k=4):
    """A drawing (100 wide, 140 tall, y down) as flat triangles about its middle, 1 tall, y up: points and triangles."""
    art = X.Art(104 * k, 144 * k, scale=k, off=(2 * k, 2 * k))
    draw(art)
    m = np.pad(art.mask((104 * k, 144 * k)) > 0.5, 1)
    follow = {}
    ys, xs = m.nonzero()
    for y, x in zip(ys.tolist(), xs.tolist()):  # the edges of the filled squares, the filled side always to one hand
        for out, a, b in ((not m[y - 1, x], (x, y), (x + 1, y)), (not m[y, x + 1], (x + 1, y), (x + 1, y + 1)),
                          (not m[y + 1, x], (x + 1, y + 1), (x, y + 1)), (not m[y, x - 1], (x, y + 1), (x, y))):
            if out:
                follow.setdefault(a, []).append(b)
    loops = []
    while follow:
        start = next(iter(follow))
        loop, p = [], start
        while True:
            loop.append(p)
            q = follow[p].pop()
            if not follow[p]:
                del follow[p]
            p = q
            if p == start:
                break
        half = max(range(len(loop)), key=lambda i: math.dist(loop[i], loop[0]))
        line = _thin(loop[:half + 1], eps * k)[:-1] + _thin(loop[half:] + loop[:1], eps * k)[:-1]
        area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(line, line[1:] + line[:1])) / 2
        if len(line) > 2 and abs(area) > 2 * k * k:
            loops.append((area, [(((x - 1) / k - 52) / 140, (72 - (y - 1) / k) / 140) for x, y in line]))
    pts, tris = [], []
    outer = [p for a, p in loops if a > 0]
    holes = [p for a, p in loops if a < 0]
    for o in outer:
        def within(h):
            x, y = h[0]
            return sum((a[1] > y) != (b[1] > y) and x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]
                       for a, b in zip(o, o[1:] + o[:1])) % 2
        shape = [o] + [h for h in holes if within(h)]
        base = len(pts)
        flat = [p for s in shape for p in s]
        for t in tessellate_polygon([[Vector((x, y, 0.0)) for x, y in s] for s in shape]):
            a, b, c = (flat[i] for i in t)
            turn = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
            if abs(turn) > 1e-9:
                tris.append(tuple(base + i for i in (t if turn > 0 else t[::-1])))
        pts += flat
    return pts, tris


def crown(a):
    a.shape([(10, 104), (4, 46), (27, 74), (50, 30), (73, 74), (96, 46), (90, 104)], smooth=False)
    a.shape([(10, 110), (90, 110), (90, 122), (10, 122)], smooth=False)
    for c in ((4, 42), (50, 24), (96, 42)):
        a.disc(c, 7)


def key(a):
    a.disc((50, 32), 24)
    a.disc((50, 32), 12, fill=0)
    a.shape([(45, 52), (55, 52), (55, 134), (45, 134)], smooth=False)
    a.shape([(38, 58), (62, 58), (62, 65), (38, 65)], smooth=False)
    for y, w in ((104, 24), (120, 30)):
        a.shape([(54, y), (54 + w, y), (54 + w, y + 10), (54, y + 10)], smooth=False)


def sword(a):
    a.shape([(45, 48), (55, 48), (53, 124), (50, 138), (47, 124)], smooth=False)
    a.shape([(20, 38), (80, 38), (84, 48), (16, 48)], smooth=False)
    a.shape([(46, 14), (54, 14), (54, 40), (46, 40)], smooth=False)
    a.disc((50, 10), 8)


def scales(a):
    a.shape([(47, 8), (53, 8), (53, 122), (47, 122)], smooth=False)
    a.shape([(28, 122), (72, 122), (76, 132), (24, 132)], smooth=False)
    a.shape([(8, 24), (92, 24), (92, 30), (8, 30)], smooth=False)
    a.disc((50, 10), 7)
    for x in (16, 84):
        for dx in (-14, 14):
            a.stroke([(x, 28), (x + dx, 78)], 2.2, 2.2)
        a.shape([(x - 18, 78), (x + 18, 78), (x + 12, 92), (x - 12, 92)], smooth=False)


# ---- the table -------------------------------------------------------------------------------------

def plank(mb, c, sx, sy, sz, tone, ry=0.0, rx=0.0, rz=0.0, bevel=0.006):
    mb.box("board", c, sx, sy, sz, ry=ry, rx=rx, rz=rz, bevel=bevel, tint=tuple(v * tone for v in OAK))


def trestle_table(mb, rng):
    """Four worn planks held by battens, on two trestles with a stretcher wedged through them."""
    top, thick, z = 0.84, 0.052, -0.425
    for i, w in enumerate((0.225, 0.195, 0.22, 0.20)):
        low = (0.0, 0.0015, 0.0005, 0.002)[i]
        plank(mb, (0.012 * (i % 2) - 0.006, top - thick / 2 - low, z + w / 2), 2.2 + 0.02 * ((i * 2) % 3), thick, w - 0.005,
              (1.0, 0.82, 1.12, 0.9)[i], bevel=0.009)
        z += w + 0.003
    for x in (-0.80, 0.80):
        plank(mb, (x, 0.755, 0.0), 0.12, 0.07, 0.78, 0.75)
        for pz in (-0.31, -0.11, 0.10, 0.31):  # the pegs that hold the planks down
            mb.lathe("board", (x, top - 0.004, pz), [(0.013, 0.0), (0.012, 0.006), (0.0, 0.007)], seg=8,
                     tint=(0.075, 0.038, 0.016))
        for sg in (-1, 1):
            E.beam(mb, "board", (x, 0.05, sg * 0.36), (x, 0.73, sg * 0.20), 0.042, tint=OAK)
        plank(mb, (x, 0.045, 0.0), 0.13, 0.09, 0.90, 0.8, bevel=0.015)
        plank(mb, (x, 0.36, 0.0), 0.06, 0.13, 0.60, 0.9)
    plank(mb, (0.0, 0.36, 0.0), 1.86, 0.085, 0.034, 1.05)
    for sg in (-1, 1):
        plank(mb, (sg * 0.865, 0.37, 0.0), 0.026, 0.17, 0.05, 1.2, rz=sg * 0.05)


def runner(mb, x0, x1, field, trim, badge):
    """A cloth across the table, hanging down before and behind: the badge shows on the side the player sits."""
    edge, top, drop, r = 0.437, 0.8425, 0.36, 0.022
    flat, bend = 2 * (edge - r), r * PI / 2
    whole = flat + 2 * (bend + drop)

    def at(u, s, lift=0.0):
        """u across the cloth 0..1, s metres along it from the hem behind."""
        x = x0 + (x1 - x0) * u
        m = s - whole / 2
        side, m = (1.0 if m > 0 else -1.0), abs(m)
        if m <= flat / 2:
            return (x, top + lift + 0.0012 * math.sin(17 * u + 9 * s), side * m)
        m -= flat / 2
        if m < bend:
            a = m / r
            return (x, top - r + (r + lift) * math.cos(a), side * (edge - r + (r + lift) * math.sin(a)))
        m -= bend
        fold = 0.020 * math.sin(2 * PI * (2.4 * u + 0.15 * side)) * min(1.0, m / 0.18) + 0.012 * m
        return (x + 0.02 * m * math.sin(6 * u), top - r - m, side * (edge + lift + abs(fold) * 0.9 + 0.002))

    def lay(u0, u1, s0, s1, nu, ns, tint, lift=0.0):
        verts, tints, tris, normals = [], [], [], []
        for j in range(ns + 1):
            for i in range(nu + 1):
                u, s = u0 + (u1 - u0) * i / nu, s0 + (s1 - s0) * j / ns
                verts.append(at(u, s, lift))
                normals.append(norm(cross(sub(at(u, s + 0.004, lift), at(u, s - 0.004, lift)),
                                          sub(at(u + 0.004, s, lift), at(u - 0.004, s, lift)))))
                hang = max(0.0, (top - verts[-1][1]) - 0.03) / drop
                k = 1.0 - 0.22 * hang * (0.5 - 0.5 * math.sin(2 * PI * 2.4 * u))
                tints.append(tuple(c * k for c in tint))
        for j in range(ns):
            for i in range(nu):
                q = j * (nu + 1) + i
                tris += [(q, q + nu + 1, q + nu + 2), (q, q + nu + 2, q + 1)]
        mb.mesh("linen", verts, tris, normals=normals, tints=tints)

    lay(0.0, 1.0, 0.0, whole, 18, 44, field)
    for a, b in ((0.035, 0.065), (0.935, 0.965)):
        lay(a, b, 0.03, whole - 0.03, 1, 44, trim, 0.0016)
    for s in (0.03, whole - 0.05):
        lay(0.035, 0.965, s, s + 0.02, 18, 1, trim, 0.0016)
    n = 38
    for side in (0.0, whole):  # a knotted fringe
        for i in range(n):
            p = at((i + 0.5) / n, side)
            w, ln = 0.007, 0.034 + 0.008 * (i % 3)
            mb.face("linen", [(p[0] - w, p[1], p[2]), (p[0] - w * 0.6, p[1] - ln, p[2]), (p[0] + w * 0.6, p[1] - ln, p[2]),
                              (p[0] + w, p[1], p[2])], tint=trim)
    pts, tris = badge
    size = 0.25
    verts, normals = [], []
    for x, y in pts:
        u, s = 0.5 + x * size / (x1 - x0), whole - 0.20 - y * size
        verts.append(at(u, s, 0.0035))
        normals.append((0.0, 0.1, 1.0))
    mb.mesh("linen", verts, tris, normals=normals, tint=CREAM)


def parchment(mb, at, rng):
    """The charter: a sheet that wants to roll up again at head and foot, written over in a clerk's hand."""
    w, d, r = 0.42, 0.30, 0.016
    cols, rows = 10, 26
    turn = 4.2  # how far round the ends have rolled
    whole = d + 2 * r * turn

    def lie(u, s, lift=0.0):
        m = s - whole / 2
        side, m = (1.0 if m > 0 else -1.0), abs(m)
        x = at[0] + (u - 0.5) * w * (1.0 + 0.012 * math.sin(11 * s))
        if m <= d / 2:
            wave = 0.0022 * (1 + math.sin(5 * u + 14 * s)) * (0.4 + abs(2 * u - 1))
            return (x, at[1] + wave + lift, at[2] + side * m)
        a, q = (m - d / 2) / r, r * (1.0 - 0.06 * (m - d / 2) / r)
        return (x, at[1] + 0.002 + r - (q - lift) * math.cos(a), at[2] + side * (d / 2 + (q - lift) * math.sin(a)))

    verts, tints, tris, normals = [], [], [], []
    for j in range(rows + 1):
        t = 2 * j / rows - 1
        s = whole * (0.5 + 0.5 * math.copysign(abs(t) ** 0.75, t))  # rows close together where it rolls
        for i in range(cols + 1):
            u = i / cols
            verts.append(lie(u, s))
            e = 0.002
            normals.append(norm(cross(sub(lie(u, s + e), lie(u, s - e)), sub(lie(u + e, s), lie(u - e, s)))))
            k = 1.0 - 0.30 * abs(2 * u - 1) ** 6 - 0.10 * rng.random()
            k *= 0.78 if abs(s - whole / 2) > d / 2 + 0.01 else 1.0
            tints.append((SKIN[0] * k, SKIN[1] * k * (0.96 + 0.04 * k), SKIN[2] * k * (0.85 + 0.15 * k)))
    for j in range(rows):
        for i in range(cols):
            q = j * (cols + 1) + i
            tris += [(q, q + cols + 1, q + cols + 2), (q, q + cols + 2, q + 1)]
    mb.mesh("petal", verts, tris, normals=normals, tints=tints)

    def stroke(u0, u1, s, half, tint, tilt=0.0):
        mb.mesh("petal", [lie(u0, s - half + tilt, 0.0016), lie(u0, s + half + tilt, 0.0016), lie(u1, s + half, 0.0016),
                          lie(u1, s - half, 0.0016)], [(0, 1, 2), (0, 2, 3)], normals=[(0, 1, 0)] * 4, tint=tint)

    s0 = whole / 2 - d / 2
    stroke(0.09, 0.20, s0 + 0.048, 0.024, RED)                       # the great initial, gilded within
    stroke(0.115, 0.175, s0 + 0.048, 0.013, GILT)
    for a, b in ((0.24, 0.47), (0.50, 0.60), (0.63, 0.88)):          # the heading
        stroke(a, b, s0 + 0.030, 0.0050, RED)
    for line in range(9):
        s, u = s0 + 0.056 + 0.0225 * line, 0.24 if line == 0 else 0.09
        stop = 0.90 if line < 8 else 0.46
        while u < stop - 0.02:
            ln = min(rng.uniform(0.025, 0.085), stop - u)
            stroke(u, u + ln, s, 0.0021 + 0.0006 * rng.random(), INK, rng.uniform(-0.0006, 0.0006))
            for _ in range(rng.randrange(1, 4)):                     # letters that rise above and hang below
                x = u + rng.random() * (ln - 0.004)
                stroke(x, x + 0.005, s + rng.choice((-0.0035, 0.0035)), 0.0035, INK)
            u += ln + 0.014
    return s0


def seal(mb, sheet, at, badge, rng):
    """A round of red wax pressed flat over two tails of ribbon, the house's heron standing up from its field."""
    knot = (at[0], sheet[1] + 0.004, sheet[2] + 0.112)
    roll = sheet[2] + 0.15
    for lean, long in ((-0.20, 0.090), (0.16, 0.105)):
        path = [knot, (at[0], sheet[1] + 0.006, roll - 0.012), (at[0] + lean * 0.03, sheet[1] + 0.036, roll + 0.004),
                (at[0] + lean * 0.10, sheet[1] + 0.026, roll + 0.028), (at[0] + lean * 0.2, at[1] + 0.003, roll + 0.05),
                (at[0] + lean * 0.42, at[1] + 0.002, at[2] + long)]
        mb.sweep("petal", path, [(-0.0085, -0.0006), (0.0085, -0.0006), (0.0085, 0.0006), (-0.0085, 0.0006)], (0, 1, 0),
                 caps=True, tint=tuple(0.8 * c for c in NAVY) if lean > 0 else GILT)
    uneven = [1.0 + 0.045 * math.sin(2 * PI * (2 * t / 28 + 0.1)) + 0.03 * math.sin(2 * PI * (5 * t / 28)) +
              rng.uniform(-0.012, 0.012) for t in range(28)]
    prof = [(0.050, 0.0), (0.0555, 0.004), (0.053, 0.0095), (0.047, 0.0115), (0.042, 0.0105), (0.0395, 0.0072), (0.0, 0.0070)]

    def bulge(t, ring):
        return uneven[int(round(t * 28)) % 28] if ring < 4 else 1.0

    def tone(t, up, ring):
        k = (0.55, 0.8, 1.0, 1.15, 0.9, 0.5, 0.62)[ring]
        return tuple(c * k for c in WAX)

    mb.shell("rind", at, prof, 28, tone, bulge)
    pts, tris = badge
    size = 0.066
    low, high = at[1] + 0.0066, at[1] + 0.0098
    flat = [(at[0] + x * size, high, at[2] - y * size) for x, y in pts]
    mb.mesh("rind", [(x, low, z) for x, _, z in [(p[0] - 0.0012, 0, p[2] + 0.0014) for p in flat]], tris,
            normals=[(0, 1, 0)] * len(pts), tint=tuple(0.35 * c for c in WAX))
    mb.mesh("rind", flat, tris, normals=[(0, 1, 0)] * len(pts), tint=(0.33, 0.026, 0.020))


def quill(mb, foot, up, length, face):
    """A goose feather: a bent shaft, bare below, with barbs on either side that part here and there."""
    side = norm(cross(up, face))
    front = norm(cross(side, up))

    def spine(t):
        return add(foot, add(mul(up, length * t), mul(side, -0.11 * length * t * t)))

    path = [spine(t / 8) for t in range(9)]
    mb.sweep("petal", path, [(-0.0021, -0.0021), (0.0021, -0.0021), (0.0021, 0.0021), (-0.0021, 0.0021)], front, caps=True,
             tint=(0.58, 0.50, 0.34))
    n = 30
    for sg, wide in ((-1.0, 0.017), (1.0, 0.030)):
        for i in range(n):
            t0, t1 = 0.34 + 0.66 * i / n, 0.34 + 0.66 * (i + 0.93) / n
            swell = math.sin(PI * min(1.0, 0.10 + 0.93 * (i / n) ** 0.8)) ** 0.6
            w = wide * swell * (1.0 - (0.35 if (i * 7 + int(sg)) % 11 == 0 else 0.0))
            a, b = spine(t0), spine(t1)
            rise = mul(up, 0.030)  # the barbs sweep toward the tip
            cup = mul(front, 0.10 * w * sg)
            c = add(add(a, mul(side, sg * w)), add(rise, cup))
            e = add(add(b, mul(side, sg * w * 0.97)), add(rise, cup))
            k = (0.80 + 0.20 * ((i * 5) % 4) / 3) * (1.0 - 0.45 * max(0.0, i / n - 0.72) / 0.28)
            near, far = tuple(v * k for v in (0.66, 0.60, 0.48)), tuple(v * k * 0.86 for v in (0.66, 0.60, 0.48))
            tri = [(0, 1, 2), (0, 2, 3)] if sg > 0 else [(0, 2, 1), (0, 3, 2)]
            mb.mesh("petal", [a, c, e, b], tri, normals=[norm(add(front, mul(side, 0.25 * sg)))] * 4,
                    tints=[near, far, far, near])


def inkwell(mb, at):
    mb.lathe("rind", at, [(0.055, 0.0), (0.057, 0.006), (0.050, 0.013), (0.047, 0.018), (0.050, 0.034), (0.043, 0.054),
                           (0.028, 0.063), (0.024, 0.070), (0.031, 0.080), (0.029, 0.084), (0.022, 0.082)], seg=20, cap=False,
             tint=(0.105, 0.11, 0.115))
    mb.lathe("rind", at, [(0.024, 0.076), (0.0, 0.0765)], seg=14, cap=False, tint=(0.006, 0.005, 0.008))
    quill(mb, add(at, (0.004, 0.048, 0.0)), norm((0.40, 1.0, -0.14)), 0.31, (0.15, 0.1, 1.0))
    # a penknife beside it, and what it pared from the last quill
    x, y, z = at[0] + 0.02, at[1], at[2] + 0.15
    mb.push((x, y, z), 0.5)
    mb.box("bark", (0.035, 0.007, 0), 0.075, 0.013, 0.015, bevel=0.004)
    mb.face("steel", [(-0.002, 0.009, 0.006), (-0.002, 0.009, -0.006), (-0.052, 0.008, -0.006), (-0.066, 0.008, -0.001),
                      (-0.052, 0.008, 0.006)])
    mb.pop()


def ledger(mb, at, badge):
    """The house's book, shut: boards of worn leather over bands, brass at the corners and two clasps."""
    w, d = 0.27, 0.35
    skin = lambda k: tuple(c * k for c in LEATHER)
    for y, k in ((0.008, 0.8), (0.073, 1.0)):
        mb.box("rind", add(at, (0.004, y, 0)), w, 0.015, d, bevel=0.005, tint=skin(k))
    mb.box("linen", add(at, (0.004, 0.0405, 0)), w - 0.030, 0.050, d - 0.024, tint=(0.50, 0.39, 0.22))
    for k in range(6):  # the gatherings
        mb.box("linen", add(at, (0.0045, 0.021 + 0.0078 * k, 0)), w - 0.0285, 0.0018, d - 0.0225, tint=(0.24, 0.17, 0.09))
    curve = [(-w / 2 + 0.010 - 0.017 * math.sin(PI * i / 8), 0.0405 - 0.040 * math.cos(PI * i / 8)) for i in range(9)]
    for i in range(8):
        a, b = curve[i], curve[i + 1]
        mb.face("rind", [add(at, (a[0], a[1], -d / 2)), add(at, (a[0], a[1], d / 2)), add(at, (b[0], b[1], d / 2)),
                         add(at, (b[0], b[1], -d / 2))], tint=skin(1.05))
    for z in (-0.115, -0.04, 0.04, 0.115):  # raised bands across the back
        mb.sweep("rind", [add(at, (x - 0.0035, y, z)) for x, y in curve], [(-0.006, -0.004), (0.006, -0.004), (0.006, 0.004),
                                                                          (-0.006, 0.004)], (0, 0, 1), tint=skin(1.35))
    top = at[1] + 0.0812
    for sx in (-1, 1):
        for sz in (-1, 1):
            c = (at[0] + 0.004 + sx * (w / 2 - 0.002), at[2] + sz * (d / 2 - 0.002))
            tri = [(c[0], top, c[1]), (c[0] - sx * 0.048, top, c[1]), (c[0], top, c[1] - sz * 0.048)]
            mb.face("gold", tri if sx * sz < 0 else tri[::-1])
            mb.lathe("gold", (c[0] - sx * 0.013, top - 0.001, c[1] - sz * 0.013), [(0.006, 0.0), (0.004, 0.004), (0.0, 0.005)],
                     seg=8)
    fore = at[0] + 0.004 + w / 2
    for z in (-0.09, 0.09):
        mb.box("rind", (fore - 0.02, top + 0.001, at[2] + z), 0.05, 0.004, 0.022, tint=skin(0.6))
        mb.box("rind", (fore + 0.003, at[1] + 0.045, at[2] + z), 0.005, 0.078, 0.022, tint=skin(0.6))
        mb.box("gold", (fore - 0.004, top + 0.002, at[2] + z), 0.022, 0.005, 0.026, bevel=0.002)
        mb.box("gold", (fore + 0.006, at[1] + 0.014, at[2] + z), 0.006, 0.022, 0.026, bevel=0.002)
    for x0, z0, x1, z1 in ((-0.095, -0.135, 0.095, -0.132), (-0.095, 0.132, 0.095, 0.135),  # a tooled border and the heron
                           (-0.095, -0.135, -0.092, 0.135), (0.092, -0.135, 0.095, 0.135)):
        mb.face("gold", [(at[0] + x0, top, at[2] + z0), (at[0] + x0, top, at[2] + z1), (at[0] + x1, top, at[2] + z1),
                         (at[0] + x1, top, at[2] + z0)])
    pts, tris = badge
    mb.mesh("gold", [(at[0] + x * 0.17, top + 0.0004, at[2] - y * 0.17) for x, y in pts], tris, normals=[(0, 1, 0)] * len(pts))


def table(mb):
    rng = random.Random(1476)
    fine, plain = cut(X.heron, 0.35), cut(X.heron, 0.7)
    mb.push((0.2, 0.0, 2.6), 0.0)
    trestle_table(mb, rng)
    runner(mb, -0.52, 0.28, NAVY, GILT, plain)
    sheet = (-0.12, 0.8455, 0.045)
    parchment(mb, sheet, rng)
    seal(mb, sheet, (0.02, 0.8445, 0.290), fine, rng)
    inkwell(mb, (0.42, 0.840, -0.08))
    ledger(mb, (-0.74, 0.8405, -0.04), plain)
    mb.pop()


# ---- the road --------------------------------------------------------------------------------------

def barrier(mb):
    """A painted bar across half the road, resting in the forks of two trestles."""
    z = -0.2
    for x in (-1.9, 0.9):
        for sg in (-1, 1):
            E.beam(mb, "board", (x, 0.0, z + sg * 0.34), (x, 1.10, z - sg * 0.10), 0.042, caps=True, tint=OAK)
        mb.box("board", (x, 0.40, z), 0.055, 0.10, 0.50, bevel=0.008, tint=tuple(0.9 * c for c in OAK))
        # a prop along the road, so that a cart cannot push it over
        E.beam(mb, "board", (x, 0.02, z - 0.75), (x, 0.60, z - 0.12), 0.032, caps=True, tint=tuple(0.8 * c for c in OAK))
        mb.lathe("iron", (x - 0.05, 0.86, z), [(0.0, -0.014), (0.022, 0.0), (0.0, 0.014)], seg=8)
    ring = [(0.064 * math.cos(PI * (2 * k + 1) / 8), 0.064 * math.sin(PI * (2 * k + 1) / 8)) for k in range(8)]
    n, x0, x1, y = 8, -2.10, 1.10, 0.985
    for i in range(n):
        a, b = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
        k = 0.88 + 0.12 * ((i * 3) % 4) / 3
        mb.sweep("board", [(a, y, z), (b, y, z)], ring, (0, 1, 0), tint=tuple(k * c for c in (RED if i % 2 == 0 else CREAM)))
    for x in (x0, x1):
        mb.sweep("iron", [(x - 0.045, y, z), (x + 0.045, y, z)], [(1.08 * a, 1.08 * b) for a, b in ring], (0, 1, 0), caps=True)
    # the chain that holds it shut
    for i in range(7):
        a, b = PI / 2 * (i % 2), y - 0.075 - 0.052 * i
        mb.sweep("iron", [(0.9 + 0.012 * math.cos(a) * math.sin(t * PI / 3), b + 0.030 * math.cos(t * PI / 3),
                           z + 0.13 + 0.012 * math.sin(a) * math.sin(t * PI / 3)) for t in range(7)],
                 [(-0.004, -0.004), (0.004, -0.004), (0.004, 0.004), (-0.004, 0.004)], (0.3, 0.2, 1.0))


def standards(field, trim, badge, badge_tint, side):
    """A pair of standards at the head of the bridge, the cloth free to move, on poles footed in crossed timbers."""
    pts, tris = badge

    def build(mb):
        for n, x in enumerate((-2.55 - side, 2.55 + side)):
            z, top, w, h, point = -0.9 - side, 3.28, 0.78, 1.55, 0.26
            mb.sweep("board", [(x, 0.0, z), (x, 3.55, z)], [(0.05 * math.cos(PI * k / 4), 0.05 * math.sin(PI * k / 4))
                                                          for k in range(8)], (0, 0, 1), tint=OAK)
            mb.lathe("gold", (x, 3.53, z), [(0.055, 0.0), (0.075, 0.03), (0.035, 0.07), (0.065, 0.13), (0.0, 0.27)], seg=10)
            for a in (PI / 4, -PI / 4):
                mb.box("board", (x, 0.045, z), 0.85, 0.09, 0.10, ry=a, bevel=0.012, tint=tuple(0.8 * c for c in OAK))
            for k in range(4):
                a = PI / 4 + PI / 2 * k
                E.beam(mb, "board", (x + 0.33 * math.cos(a), 0.09, z + 0.33 * math.sin(a)),
                       (x + 0.03 * math.cos(a), 0.55, z + 0.03 * math.sin(a)), 0.024, tint=OAK)
            zc = z + 0.11
            E.beam(mb, "board", (x - w / 2 - 0.09, 3.33, zc), (x + w / 2 + 0.09, 3.33, zc), 0.026, caps=True, tint=OAK)
            for sg in (-1, 1):
                mb.lathe("gold", (x + sg * (w / 2 + 0.10), 3.33, zc), [(0.0, -0.04), (0.036, 0.0), (0.0, 0.04)], seg=8)
                mb.sweep("linen", [(x + sg * (w / 2 + 0.05), 3.34, zc), (x, 3.50, z + 0.05)],
                         [(-0.007, -0.007), (0.007, -0.007), (0.007, 0.007), (-0.007, 0.007)], (0, 0, 1), tint=trim)

            def at(u, v, lift=0.0):
                foot = h - point * abs(2 * u - 1)
                wave = 0.040 * math.sin(6.3 * u + 0.8 + 2.4 * n) * (0.25 + v) + 0.018 * math.sin(5 * v + 3 * u + n)
                return (x + (u - 0.5) * w, top - v * foot, zc + 0.012 + wave + lift)

            def cloth(grid, tint, lift, both=False):
                nu, nv, f = grid
                verts, tints, normals = [], [], []
                for j in range(nv + 1):
                    for i in range(nu + 1):
                        u, v = f(i / nu, j / nv)
                        verts.append(at(u, v, lift))
                        du = sub(at(u + 0.01, v), at(u - 0.01, v))
                        dv = sub(at(u, v - 0.01), at(u, v + 0.01))
                        normals.append(norm(cross(du, dv)))
                        k = 0.84 + 0.16 * math.sin(6.3 * u + 0.8 + 2.4 * n + 0.6)
                        tints.append(tuple(c * k for c in tint))
                t = []
                for j in range(nv):
                    for i in range(nu):
                        q = j * (nu + 1) + i
                        t += [(q, q + nu + 1, q + nu + 2), (q, q + nu + 2, q + 1)]
                mb.mesh("linen", verts, t, normals=normals, tints=tints)

            with mb.moving("wind_"):
                cloth((12, 12, lambda a, b: (a, b)), field, 0.0)
                for face in (0.004, -0.004):  # sewn on both sides
                    for a0, a1 in ((0.04, 0.085), (0.915, 0.96)):
                        cloth((1, 12, lambda a, b, a0=a0, a1=a1: (a0 + (a1 - a0) * a, 0.03 + 0.94 * b)), trim, face)
                    for b0, b1 in ((0.03, 0.055), (0.935, 0.97)):
                        cloth((12, 1, lambda a, b, b0=b0, b1=b1: (0.04 + 0.92 * a, b0 + (b1 - b0) * b)), trim, face)
                    size = 0.66
                    verts = []
                    for px, py in pts:
                        u = 0.5 + px * size / w * (1 if face > 0 else -1)
                        foot = h - point * abs(2 * u - 1)
                        verts.append(at(u, (0.62 - py * size) / foot, face))
                    mb.mesh("linen", verts, tris, normals=[(0, 0, 1 if face > 0 else -1)] * len(pts),
                            tint=badge_tint)
                m = 36
                for i in range(m):  # the fringe
                    p = at((i + 0.5) / m, 1.0)
                    ln = 0.055 + 0.012 * (i % 3)
                    mb.face("linen", [(p[0] - 0.008, p[1], p[2]), (p[0] - 0.005, p[1] - ln, p[2]), (p[0] + 0.005, p[1] - ln, p[2]),
                                      (p[0] + 0.008, p[1], p[2])], tint=trim)
    return build


def bunting(mb):
    """Lines of little flags over the free bridge, between poles wound with ribbon and green."""
    rng = random.Random(7)
    for row, z in enumerate((-0.6, -7.0, -14.0)):
        for x in (-2.7, 2.7):
            mb.sweep("board", [(x, 0.0, z), (x, 3.32, z)], [(0.045 * math.cos(PI * k / 4), 0.045 * math.sin(PI * k / 4))
                                                          for k in range(8)], (0, 0, 1), tint=OAK)
            mb.lathe("gold", (x, 3.30, z), [(0.05, 0.0), (0.062, 0.045), (0.0, 0.12)], seg=10)
            for a in (PI / 4, -PI / 4):
                mb.box("board", (x, 0.04, z), 0.62, 0.08, 0.09, ry=a, bevel=0.01, tint=tuple(0.8 * c for c in OAK))
            for turn, tint in ((0.0, RED), (PI, CREAM)):
                path = [(x + 0.049 * math.cos(turn + 0.75 * i), 0.5 + 0.085 * i, z + 0.049 * math.sin(turn + 0.75 * i)) for i in range(32)]
                mb.sweep("linen", path, [(-0.005, -0.022), (0.005, -0.022), (0.005, 0.022), (-0.005, 0.022)], (0, 1, 0), tint=tint)
            for i in range(26):  # a bunch of leaves at the head
                a, up, out = rng.uniform(0, 2 * PI), rng.uniform(2.95, 3.22), rng.uniform(0.07, 0.16)
                c, s, k = math.cos(a), math.sin(a), rng.uniform(0.6, 1.2)
                root = (x + 0.04 * c, up, z + 0.04 * s)
                tip = (x + out * c, up + rng.uniform(-0.10, 0.05), z + out * s)
                mb.face("petal", [root, (x + out * 0.6 * c - 0.03 * s, up + 0.02, z + out * 0.6 * s + 0.03 * c), tip,
                                  (x + out * 0.6 * c + 0.03 * s, up + 0.02, z + out * 0.6 * s - 0.03 * c)],
                        tint=(0.045 * k, 0.12 * k, 0.025 * k))

        def line(t):
            return (-2.7 + 5.4 * t, 3.20 - 0.30 * 4 * t * (1 - t), z + 0.05)

        path = [line(i / 18) for i in range(19)]
        mb.sweep("linen", path, [(-0.007, -0.007), (0.007, -0.007), (0.007, 0.007), (-0.007, 0.007)], (0, 1, 0),
                 tint=(0.34, 0.26, 0.15))
        n = 15
        for i in range(n):
            t = (i + 0.5) / n
            a, b = line(t - 0.36 / n), line(t + 0.36 / n)
            tint = (RED, CREAM, GILT, NAVY)[(i + row) % 4]
            mid = mul(add(a, b), 0.5)
            lean, long = rng.uniform(-0.05, 0.05), rng.uniform(0.29, 0.33)
            tip = (mid[0] + 0.02 * lean, mid[1] - long, mid[2] + lean)
            belly = lambda p, q, f: add(add(mul(p, 1 - f), mul(q, f)), (0.0, 0.0, 0.03 * math.sin(PI * f) * (1 if i % 2 else -1)))
            with mb.moving("wind_"):
                verts = [a, mid, b, belly(a, tip, 0.5), belly(mid, tip, 0.5), belly(b, tip, 0.5), tip]
                k = [1.0, 0.9, 1.0, 0.95, 0.8, 1.0, 0.9]
                mb.mesh("linen", verts, [(0, 3, 4), (0, 4, 1), (1, 4, 5), (1, 5, 2), (3, 6, 4), (4, 6, 5)],
                        normals=[norm((d, 0.1, 1.0)) for d in (-0.3, 0.0, 0.3, -0.3, 0.0, 0.3, 0.0)],
                        tints=[tuple(c * q for c in tint) for q in k])


def main():
    os.makedirs(OUT, exist_ok=True)
    pieces = dict(table=table, barrier=barrier, bunting=bunting,
                  crown=standards(RED, GILT, cut(crown), GILT, 0.0),
                  vale=standards(NAVY, GILT, cut(X.heron), CREAM, 0.0),
                  holt=standards(OCHRE, INK, cut(key), INK, 0.0),
                  rolf=standards(MAROON, INK, cut(sword), CREAM, 0.75),
                  guild=standards(GREEN, GILT, cut(scales), GILT, 0.75))
    whole = 0
    for name, build in pieces.items():
        mb = MB(name)
        build(mb)
        env_ao.bake([mb], budget=400)
        env_high.hung(mb.parts)
        path = os.path.join(OUT, name + ".glb")
        write_glb(path, name, mb.parts)
        whole += os.path.getsize(path)
        print(f"{name}: {mb.triangles()} triangles, {os.path.getsize(path)} bytes, {sorted(mb.parts)}")
    print(f"all: {whole} bytes")


if __name__ == "__main__":
    main()
