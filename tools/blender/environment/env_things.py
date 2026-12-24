"""Small things of daily life and of trade, shared by the courtyard and the market. Each is drawn about its
own foot at (x, y, z); yaw is in radians."""
import math
import random

from env_common import MB, add, sub, mul, norm, cross
import env_place as E

LINEN = [(0.60, 0.57, 0.48), (0.52, 0.47, 0.37), (0.62, 0.60, 0.53), (0.07, 0.11, 0.21), (0.27, 0.055, 0.035),
         (0.40, 0.26, 0.08), (0.10, 0.15, 0.07)]


def pot(mb, x, y, z, r=0.13, h=0.26, tint=(0.40, 0.17, 0.085), seg=12, glaze=None):
    """A thrown pot: full shoulder, drawn-in neck, rolled lip. `glaze` is a colour that has run down from the lip."""
    prof = [(r * 0.60, 0.0), (r * 0.86, h * 0.20), (r, h * 0.44), (r * 0.84, h * 0.66), (r * 0.52, h * 0.82),
            (r * 0.50, h * 0.90), (r * 0.70, h), (r * 0.52, h * 0.985), (0.0, h * 0.62)]
    share = (0.62, 0.86, 1.0, 1.02, 0.92, 0.88, 1.12, 0.35, 0.12)

    def colour(t, up, ring):
        c = glaze if glaze and 3 <= ring <= 7 and (ring > 3 or math.sin(t * 25.0 + x * 9) > -0.2) else tint
        return tuple(v * share[ring] for v in c)

    mb.shell("clay", (x, y, z), prof, seg, colour)


def basket(mb, x, y, z, r=0.22, h=0.22, fill=None, seed=0, seg=12):
    """A wicker basket, heaped with `fill` (a tint) if given."""
    cane = (0.34, 0.21, 0.085)
    share = (0.55, 0.95, 1.15, 1.05, 0.30, 0.22)
    mb.shell("wicker", (x, y, z), [(r * 0.75, 0.0), (r * 0.94, h * 0.6), (r * 1.06, h), (r * 0.98, h + 0.012),
                                   (r * 0.88, h * 0.8), (0.0, h * 0.72)], seg,
             lambda t, up, ring: tuple(c * share[ring] for c in cane))
    if fill:
        rng = random.Random(seed)
        for i in range(9):
            a, d = i * 2.4, r * 0.72 * math.sqrt(i / 9.0)
            round_fruit(mb, (x + d * math.cos(a), y + h + 0.01 + 0.06 * (1 - i / 9.0), z + d * math.sin(a)), r * 0.31,
                        tuple(c * rng.uniform(0.78, 1.08) for c in fill), rng)


def ball(seg, lats):
    """A ball without its underside, which a heap hides: an apex and rings of `seg` down to below the middle."""
    verts = [(0.0, 0.93, 0.0)]
    for k, lat in enumerate(lats):
        c, s = math.cos(math.radians(lat)), math.sin(math.radians(lat))
        verts += [(c * math.cos(2 * math.pi * (i + 0.5 * k) / seg), s, c * math.sin(2 * math.pi * (i + 0.5 * k) / seg))
                  for i in range(seg)]
    tris = [(0, 1 + (i + 1) % seg, 1 + i) for i in range(seg)]
    for k in range(len(lats) - 1):
        a, b = 1 + k * seg, 1 + (k + 1) * seg
        for i in range(seg):
            tris += [(a + i, a + (i + 1) % seg, b + i), (b + i, a + (i + 1) % seg, b + (i + 1) % seg)]
    return verts, tris


BALL = ball(8, (44.0, -18.0))
BALL_FAR = ball(6, (38.0, -25.0))
BALL_SMALL = ball(5, (25.0, -40.0))


def round_fruit(mb, c, r, colour, rng, shape=BALL):
    """A fruit: dark in the hollow of its stalk, riper on the side that hung in the sun, dull where it lies."""
    verts, tris = shape
    sun = rng.uniform(0, 6.3)
    # reds are streaked with yellow where the leaves hid them, greens and yellows blush
    other = (colour[0] * 0.85, colour[1] + colour[0] * 0.38, colour[2]) if colour[0] > 1.6 * colour[1] else \
        (colour[0] * 1.25 + 0.05, colour[1] * 0.72, colour[2] * 0.8)
    ripe = rng.uniform(0.15, 0.75)
    tints = []
    for v in verts:
        t = max(0.0, math.cos(math.atan2(v[2], v[0]) - sun)) * ripe
        k = 0.42 if v[1] > 0.9 else 1.0 if v[1] > 0.0 else 0.66
        tints.append(tuple((a + (b - a) * t) * k for a, b in zip(colour, other)))
    normals = [norm((v[0], v[1] * (0.4 if v[1] > 0.9 else 1.0), v[2])) for v in verts]
    mb.mesh("rind", [add(c, mul(v, r * 1.05)) for v in verts], tris, normals=normals, tints=tints)


def flower(mb, at, up, r, tint, rng, petals=5):
    """An open flower looking along `up`: rounded petals that pale toward their tips round a dark eye."""
    up = norm(up)
    side = norm(cross(up, (0.0, 0.0, 1.0) if abs(up[2]) < 0.8 else (1.0, 0.0, 0.0)))
    fore = cross(up, side)
    turn = rng.uniform(0, 6.3)
    n = 2 * petals if petals > 3 else 6
    verts, tints = [add(at, mul(up, -0.3 * r))], [(0.16, 0.09, 0.015)]
    for i in range(n):
        a = turn + 2 * math.pi * i / n
        k = r * (1.0 if i % 2 else 0.62)
        verts.append(add(add(at, mul(side, k * math.cos(a))), add(mul(fore, k * math.sin(a)), mul(up, 0.12 * r * (i % 2)))))
        m = rng.uniform(0.85, 1.1) if i % 2 else 0.6
        tints.append(tuple(min(1.0, c * m) for c in tint))
    mb.mesh("petal", verts, [(0, 1 + i, 1 + (i + 1) % n) for i in range(n)], normals=[up] * (n + 1), tints=tints)


def foliage(mb, at, wide, deep, high, n, rng):
    """A cushion of pointed leaves, dark within and lighter at the tips."""
    for i in range(n):
        a, d = i * 2.4, math.sqrt((i + 0.5) / n)
        out = (math.cos(a) * wide * d, high * (1.0 - 0.75 * d * d), math.sin(a) * deep * d)
        ln = 0.55 * min(wide, deep) + 0.03
        lean = norm((out[0], 0.35 * high, out[2]))
        root = add(at, (out[0] * 0.55, out[1] * 0.45, out[2] * 0.55))
        tip = add(add(at, out), mul(lean, 0.35 * ln))
        side = mul(norm(cross(lean, (0.0, 1.0, 0.0))), 0.26 * ln)
        mid = add(mul(add(root, tip), 0.5), (0.0, 0.18 * ln, 0.0))
        k = rng.uniform(0.75, 1.2)
        light, dark = (0.085 * k, 0.16 * k, 0.03), (0.016, 0.036, 0.008)
        up = norm(add(lean, (0.0, 1.2, 0.0)))
        mb.mesh("petal", [root, add(mid, side), tip, sub(mid, side)], [(0, 1, 2), (0, 2, 3)], normals=[up] * 4,
                tints=[dark, light, tuple(1.3 * c for c in light), light])


def pumpkin(mb, x, y, z, r, seed=0):
    """Ribbed and a little lopsided, with a corky stalk bent over in the hollow of the crown."""
    rng = random.Random(seed)
    skin = rng.choice(((0.58, 0.19, 0.022), (0.64, 0.25, 0.035), (0.50, 0.15, 0.02)))
    turn = rng.random()
    prof = [(0.30 * r, 0.03 * r), (0.80 * r, 0.12 * r), (1.0 * r, 0.52 * r), (0.84 * r, 0.96 * r), (0.42 * r, 1.12 * r),
            (0.0, 0.98 * r)]

    def bulge(t, ring):
        return (1.0 if round(t * 16) % 2 else 0.87) * (1.0 + 0.05 * math.sin(2 * math.pi * (t + turn)))

    def colour(t, up, ring):
        groove = 1.0 if round(t * 16) % 2 else 0.58
        k = (0.55, 0.78, 1.0, 1.05, 0.85, 0.5)[ring] * groove * (1.0 + 0.10 * math.sin(2 * math.pi * (3 * t + turn)))
        pale = 0.25 if ring == 1 and 0.2 < (t + turn) % 1.0 < 0.5 else 0.0  # where it lay on the soil
        return (skin[0] * k, (skin[1] + pale * 0.35) * k, (skin[2] + pale * 0.2) * k)

    mb.shell("rind", (x, y, z), prof, 16, colour, bulge)
    a = rng.uniform(0, 6.3)
    path = [(x, y + 0.95 * r, z), (x + 0.03 * math.cos(a), y + 1.22 * r, z + 0.03 * math.sin(a)),
            (x + 0.11 * r + 0.07 * math.cos(a), y + 1.42 * r, z + 0.07 * math.sin(a))]
    w = 0.10 * r
    mb.sweep("bark", path, [(-w, -w), (w, -w), (w, w), (-w, w)], (0.3, 0.1, 1.0), caps=True)


def rug(mb, x, y, z, w, d, field, border, thread):
    """A woven rug lying flat, w along x: a border with a line of thread in it, and a row of lozenges down the middle."""
    def patch(k, ww, dd, tint):
        mb.box("rug", (x, y + 0.0025 * k, z), ww, 0.012, dd, tint=tint, skip=("y-",))

    patch(0, w, d, thread)
    patch(1, w - 0.06, d - 0.06, border)
    patch(2, w - 0.40, d - 0.40, thread)
    patch(3, w - 0.46, d - 0.46, field)
    long_x = w >= d
    ln, half = (w if long_x else d) - 0.9, min(w, d) / 2 - 0.42
    n = max(1, round(ln / (1.5 * half)))
    step = ln / n
    for i in range(n):
        o = -ln / 2 + step * (i + 0.5)
        for k, (share, tint) in enumerate(((1.0, thread), (0.93, border), (0.55, thread), (0.47, field), (0.2, thread))):
            a, b = step / 2 * share, half * share
            pts = [(o - a, -0.0), (o, b), (o + a, 0.0), (o, -b)]
            top = y + 0.006 + 0.0025 * (4 + k)
            pts = [(x + u, top, z + v) if long_x else (x + v, top, z + u) for u, v in pts]
            mb.mesh("rug", pts, [(0, 1, 2), (0, 2, 3)] if long_x else [(0, 2, 1), (0, 3, 2)], normals=[(0, 1, 0)] * 4, tint=tint)


def sheet(mb, a, b, drop, tint, seed=0, key="linen"):
    """Cloth pegged along the line from a to b (points in space): it sags between the pegs, and falls in folds that
    deepen toward an uneven hem. One layer, seen from both sides."""
    rng = random.Random(seed)
    d = sub(b, a)
    w = math.hypot(d[0], d[2])
    out = (-d[2] / w, 0.0, d[0] / w)
    cols, rows = max(5, min(9, int(w / 0.11))), 3
    waves, phase, deep = rng.uniform(1.2, 2.4), rng.uniform(0, 6.3), rng.uniform(0.025, 0.05)
    belly = rng.uniform(-0.05, 0.05)
    slack = rng.uniform(0.02, 0.04)
    verts, tints = [], []
    for j in range(rows + 1):
        v = j / rows
        for i in range(cols + 1):
            u = i / cols
            wave = math.sin(2 * math.pi * waves * u + phase + 0.5 * v)
            fold = wave * deep * (0.25 + v) + belly * math.sin(math.pi * v * 0.6)
            y = -drop * v * (1.0 + 0.035 * math.sin(5.0 * u + phase)) - slack * math.sin(math.pi * 2 * u) ** 2 * (1 - v)
            pull = (0.5 - u) * 0.06 * v * w
            p = add(a, mul(d, u))
            verts.append((p[0] + out[0] * fold + d[0] / w * pull, p[1] + y, p[2] + out[2] * fold + d[2] / w * pull))
            k = (0.86 + 0.14 * wave) * (1.0 - 0.10 * (j == rows))
            tints.append(tuple(c * k for c in tint))
    n = cols + 1
    tris, normals = [], []
    for j in range(rows + 1):
        for i in range(n):
            across = sub(verts[j * n + min(i + 1, cols)], verts[j * n + max(i - 1, 0)])
            down = sub(verts[min(j + 1, rows) * n + i], verts[max(j - 1, 0) * n + i])
            normals.append(norm(cross(down, across)))
    for j in range(rows):
        for i in range(cols):
            q = j * n + i
            tris += [(q, q + n, q + n + 1), (q, q + n + 1, q + 1)]
    with mb.moving("wind_"):
        mb.mesh(key, verts, tris, normals=normals, tints=tints)


def streamer(mb, top, foot, length, toward, tint, end=0.0):
    """A flag whose upper and lower corners at the pole are `top` and `foot`, narrowing to `end` of its height."""
    n = 6
    verts, tints = [], []
    for i in range(n + 1):
        t = i / n
        for p in (top, foot):
            mid = (top[1] + foot[1]) / 2
            y = mid + (p[1] - mid) * (1 - t * (1 - max(end, 0.02))) - 0.12 * length * t * t
            verts.append((p[0] + toward[0] * length * t, y, p[2] + toward[1] * length * t))
            k = 0.86 + 0.14 * math.cos(t * 9.0)
            tints.append(tuple(c * k for c in tint))
    side = norm((-toward[1], 0.0, toward[0]))
    with mb.moving("fly_"):
        mb.mesh("linen", verts, [t for i in range(n) for t in ((2 * i, 2 * i + 1, 2 * i + 3), (2 * i, 2 * i + 3, 2 * i + 2))],
                normals=[side] * len(verts), tints=tints)


def lumps(mb, x, y, z, r, tint, flat=1.0):
    """One round thing (fruit, a cabbage, a loaf, a stone) as an eight-sided solid."""
    ring = [(x + r * math.cos(k * math.pi / 3), y, z + r * math.sin(k * math.pi / 3)) for k in range(6)]
    top, foot = (x, y + r * flat, z), (x, y - r * flat * 0.7, z)
    verts = ring + [top, foot]
    tris = []
    for k in range(6):
        a, b = k, (k + 1) % 6
        tris += [(a, 6, b), (b, 7, a)]
    normals = [norm((v[0] - x, (v[1] - y) / max(flat, 0.2), v[2] - z)) for v in verts]
    share = [0.72] * 6 + [0.9, 0.35]
    mb.mesh("paint", verts, tris, normals=normals, tints=[tuple(c * k for c in tint) for k in share])


def puddle(mb, x, y, z, rx, rz, seed=0, ground="cobble"):
    """Rain left standing on `ground`: damp at the rim, water in the middle, with stones showing through."""
    rng = random.Random(seed)
    n = 16
    verts, tints = [(x, y, z)], [(1.0, 1.0, 1.0)]
    for share, wet in ((0.85, 0.62), (1.5, 0.0)):
        for i in range(n):
            a = -2 * math.pi * i / n
            k = share * (0.9 + 0.22 * math.sin(2 * a + seed) + 0.1 * math.sin(3 * a + 2.0 * seed))
            verts.append((x + rx * k * math.cos(a), y, z + rz * k * math.sin(a)))
            tints.append((wet, wet, wet))
    tris = [(0, 1 + i, 1 + (i + 1) % n) for i in range(n)]
    for i in range(n):
        j = (i + 1) % n
        tris += [(1 + i, 1 + n + i, 1 + n + j), (1 + i, 1 + n + j, 1 + j)]
    mb.mesh("wet_" + ground, verts, tris, normals=[(0, 1, 0)] * len(verts), tints=tints)


def washing(mb, a, b, y, seed=0, sag=0.12, posts=True):
    """A line from a to b (x, z) at height y with linen pegged along it."""
    rng = random.Random(seed)
    dx, dz = b[0] - a[0], b[1] - a[1]
    ln = math.hypot(dx, dz)
    ux, uz = dx / ln, dz / ln

    def at(s, drop=0.0):
        return (a[0] + ux * s, y - sag * math.sin(math.pi * s / ln) - drop, a[1] + uz * s)

    for i in range(6):
        E.beam(mb, "bark", at(ln * i / 6), at(ln * (i + 1) / 6), 0.008)
    if posts:
        for p in (a, b):
            E.beam(mb, "timber", (p[0], 0.0, p[1]), (p[0], y + 0.06, p[1]), 0.045, caps=True)
    s = 0.22
    while s < ln - 0.5:
        w, h = rng.uniform(0.45, 1.0), rng.uniform(0.6, 1.15)
        w = min(w, ln - 0.2 - s)
        tint = LINEN[rng.randrange(len(LINEN))]
        sheet(mb, at(s), at(s + w), h, tint, rng.random())
        s += w + rng.uniform(0.08, 0.3)


def hen(tint):
    """A builder for a hen standing at the origin and looking along +z."""
    def build(mb):
        dark = tuple((c * 0.75) ** 2.2 for c in tint)  # linen is tinted in shares of light

        def long_(front, back):
            return lambda t, ring: 1.0 + (front if math.sin(2 * math.pi * t) > 0 else back) * abs(math.sin(2 * math.pi * t)) ** 1.5

        def plumage(t, up, ring):
            k = (0.55, 0.75, 1.0, 0.95, 0.85)[ring] * (0.9 + 0.1 * (round(t * 10) % 2))
            return tuple(c * k for c in tint)

        mb.shell("paint", (0.0, 0.09, 0.0), [(0.02, 0.0), (0.075, 0.045), (0.088, 0.11), (0.06, 0.17), (0.0, 0.195)], 10,
                 plumage, long_(0.35, 0.75))
        # the neck rises from the breast to a small head
        mb.shell("paint", (0.0, 0.19, 0.075), [(0.058, 0.0), (0.036, 0.075), (0.031, 0.13), (0.026, 0.16), (0.0, 0.18)], 8,
                 lambda t, up, ring: tuple(c * (0.95 + 0.1 * up) for c in tint), None, (0.0, 0.045))
        for i, (y, z, r) in enumerate(((0.37, 0.135, 0.016), (0.382, 0.115, 0.017), (0.372, 0.095, 0.014))):
            mb.shell("paint", (0.0, y - r, z), [(r * 0.6, 0.0), (r * 0.7, r), (0.0, 2 * r)], 5, (0.68, 0.20, 0.16))
        mb.shell("paint", (0.0, 0.31, 0.142), [(0.004, 0.0), (0.011, 0.02), (0.0, 0.035)], 5, (0.66, 0.20, 0.16))
        mb.sweep("paint", [(0.0, 0.347, 0.14), (0.0, 0.338, 0.172)], [(-0.007, -0.007), (0.007, -0.007), (0.0, 0.007)],
                 (0, 1, 0), caps=True, tint=(0.68, 0.54, 0.30))
        for sx in (-0.018, 0.018):
            mb.box("paint", (sx, 0.352, 0.128), 0.008, 0.008, 0.008, tint=(0.15, 0.13, 0.11))
        # the tail, a fan of feathers held up
        for k in range(5):
            a = (k - 2) * 0.32
            tip = (0.07 * math.sin(a) + 0.02 * (k - 2), 0.33 - 0.012 * abs(k - 2), -0.215)
            mb.face("linen", [(0.012 * (k - 2), 0.19, -0.1), (tip[0] + 0.016, tip[1], tip[2]),
                              (tip[0] - 0.016, tip[1] + 0.012, tip[2] - 0.01)], tint=dark)
        for side in (-1, 1):  # folded wings
            mb.mesh("linen", [(side * 0.080, 0.235, 0.06), (side * 0.094, 0.175, 0.0), (side * 0.045, 0.215, -0.15),
                              (side * 0.066, 0.262, -0.02)], [(0, 1, 2), (0, 2, 3)],
                    normals=[(side, 0.25, 0.0)] * 4, tint=tuple((c * 0.9) ** 2.2 for c in tint))
            mb.box("paint", (side * 0.035, 0.05, 0.0), 0.011, 0.1, 0.011, tint=(0.68, 0.55, 0.32))
            mb.box("paint", (side * 0.035, 0.006, 0.018), 0.035, 0.008, 0.055, tint=(0.68, 0.55, 0.32))
    return build


def trough(mb, x, y, z, yaw, length=1.6):
    mb.push((x, y, z), yaw)
    mb.box("stone_old", (0, 0.14, 0), length, 0.1, 0.55, bevel=0.02)
    for sz in (-0.24, 0.24):
        mb.box("stone_old", (0, 0.36, sz), length, 0.36, 0.09, bevel=0.025)
    for sx in (-length / 2 + 0.05, length / 2 - 0.05):
        mb.box("stone_old", (sx, 0.36, 0), 0.1, 0.36, 0.42, bevel=0.025)
    mb.face("puddle", [(-length / 2, 0.46, -0.2), (-length / 2, 0.46, 0.2), (length / 2, 0.46, 0.2),
                       (length / 2, 0.46, -0.2)])
    mb.pop()


def broom(mb, x, y, z, yaw):
    mb.push((x, y, z), yaw)
    E.beam(mb, "oak", (0, 0.28, 0.32), (0, 1.55, 0.0), 0.018)
    for k in range(7):
        a = -0.3 + 0.1 * k
        E.beam(mb, "thatch", (0, 0.34, 0.31), (a * 0.5, 0.0, 0.40 + 0.03 * (k % 2)), 0.016)
    mb.pop()


def churn(mb, x, y, z):
    mb.lathe("oak", (x, y, z), [(0.19, 0.0), (0.13, 0.62), (0.15, 0.66), (0.04, 0.68)], seg=10)
    E.beam(mb, "oak", (x, y + 0.66, z), (x, y + 1.05, z), 0.016, caps=True)
    for h in (0.1, 0.5):
        r = 0.19 - 0.06 * h / 0.62 + 0.006
        mb.lathe("iron", (x, y + h, z), [(r, 0.0), (r - 0.004, 0.035)], seg=10, cap=False)


def logs(mb, x, y, z, yaw, n=18, seed=1):
    """A heap of split billets thrown down, not yet stacked."""
    rng = random.Random(seed)
    mb.push((x, y, z), yaw)
    for i in range(n):
        layer = 0 if i < n * 0.6 else 1
        cx, cz = rng.gauss(0, 0.32 - 0.14 * layer), rng.gauss(0, 0.24 - 0.1 * layer)
        a = rng.uniform(0, math.pi)
        d = (math.cos(a) * 0.22, rng.uniform(-0.03, 0.03), math.sin(a) * 0.22)
        c = (cx, 0.08 + 0.13 * layer, cz)
        ring = [(0.085 * math.cos(k * math.pi / 2), 0.085 * math.sin(k * math.pi / 2)) for k in range(4)]
        mb.sweep("bark" if i % 3 else "planks", [sub(c, d), add(c, d)], ring, (0, 1, 0), caps=True)
    mb.pop()


def chopping_block(mb, x, y, z):
    mb.lathe("oak", (x, y, z), [(0.33, 0.0), (0.29, 0.52)], seg=11)
    E.beam(mb, "oak", (x + 0.02, y + 0.55, z), (x + 0.42, y + 0.92, z + 0.1), 0.022, caps=True)
    mb.box("iron", (x + 0.02, y + 0.57, z - 0.005), 0.07, 0.17, 0.2, rz=-0.8, bevel=0.01)


def sawhorse(mb, x, y, z, yaw):
    mb.push((x, y, z), yaw)
    for sx in (-0.5, 0.5):
        for sz in (-1, 1):
            E.beam(mb, "timber", (sx, 0.0, sz * 0.32), (sx, 0.72, -sz * 0.16), 0.04)
    E.beam(mb, "bark", (-0.85, 0.72, 0.0), (0.85, 0.72, 0.0), 0.12, caps=True)
    mb.box("steel", (0.15, 0.95, 0.0), 0.02, 0.1, 0.8, rz=0.12)
    for sz in (-0.42, 0.42):
        mb.box("oak", (0.155, 1.01, sz), 0.035, 0.24, 0.05)
    mb.pop()


def veg_bed(P, mb, x0, x1, z0, z1, y=0.0, seed=0, dated=True):
    """A raised bed of kitchen stuff: young rows in spring, heads and gourds in autumn, bare in winter."""
    rng = random.Random(seed)
    for z in (z0, z1):
        mb.box("planks", ((x0 + x1) / 2, y + 0.11, z), x1 - x0 + 0.08, 0.22, 0.07, bevel=0.012)
    for x in (x0, x1):
        mb.box("planks", (x, y + 0.11, (z0 + z1) / 2), 0.07, 0.22, z1 - z0 - 0.06, bevel=0.012)
    E.floor(mb, "dirt", x0 + 0.03, x1 - 0.03, z0 + 0.03, z1 - 0.03, y + 0.15, 1.0, tint=(0.66, 0.54, 0.42))
    P.block((x0 + x1) / 2, (z0 + z1) / 2, x1 - x0 + 0.1, z1 - z0 + 0.1, y, 0.4)
    rows = max(2, int((z1 - z0) / 0.55))
    plants = []
    for r in range(rows):
        z = z0 + (z1 - z0) * (r + 0.5) / rows
        n = max(2, int((x1 - x0) / 0.42))
        for i in range(n):
            plants.append((r, x0 + (x1 - x0) * (i + 0.5) / n + rng.uniform(-0.04, 0.04), z + rng.uniform(-0.04, 0.04)))
    seasons = (("autumn", "later"), ("spring",)) if dated else ((None,),)
    for when in seasons:
        with P.during(*when):
            crop = P.mb("crops")
        for r, x, z in plants:
            spring = when == ("spring",)
            kind = r % 3
            if kind == 0:  # cabbages
                s = 0.07 if spring else 0.14
                lumps(crop, x, y + 0.15 + s * 0.6, z, s, (0.34, 0.54, 0.24), 0.8)
                for k in range(5):
                    a = 1.26 * k + x
                    crop.face("paint", [(x, y + 0.16, z), (x + s * 2.1 * math.cos(a - 0.5), y + 0.17 + s * 0.6,
                              z + s * 2.1 * math.sin(a - 0.5)), (x + s * 2.1 * math.cos(a + 0.5), y + 0.17 + s * 0.6,
                              z + s * 2.1 * math.sin(a + 0.5))][::-1], tint=(0.24, 0.42, 0.18))
            elif kind == 1:  # leeks and herbs: blades
                h = 0.14 if spring else 0.34
                for k in range(5):
                    a = 1.31 * k + z
                    tip = (x + 0.09 * math.cos(a), y + 0.15 + h * (0.7 + 0.08 * k), z + 0.09 * math.sin(a))
                    pts = [(x - 0.018, y + 0.15, z), (x + 0.018, y + 0.15, z), tip]
                    crop.face("paint", pts, tint=(0.30, 0.52, 0.22))
                    crop.face("paint", pts[::-1], tint=(0.30, 0.52, 0.22))
            elif spring:  # sweet peas and pot marigolds coming out
                for k in range(3):
                    lumps(crop, x + 0.07 * (k - 1), y + 0.24 + 0.05 * (k % 2), z, 0.035,
                          [(0.95, 0.75, 0.15), (0.92, 0.92, 0.86), (0.66, 0.30, 0.66)][(k + int(x * 3)) % 3])
                lumps(crop, x, y + 0.19, z, 0.09, (0.28, 0.46, 0.18), 0.6)
            elif int(x * 7) % 2:
                pumpkin(crop, x, y + 0.14, z, 0.17, int(x * 31 + z * 17))
            else:
                lumps(crop, x, y + 0.2, z, 0.12, (0.30, 0.48, 0.16), 0.5)


def bean_poles(mb, x, y, z, seed=0):
    rng = random.Random(seed)
    top = (x, y + 1.7, z)
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        foot = (x + 0.34 * math.cos(a), y, z + 0.34 * math.sin(a))
        E.beam(mb, "timber", foot, add(top, (-0.04 * math.cos(a), 0.12, -0.04 * math.sin(a))), 0.014)
        for i in range(5):
            t = (i + rng.random()) / 6.0
            p = add(foot, mul(sub(top, foot), t))
            lumps(mb, p[0], p[1], p[2], rng.uniform(0.05, 0.09), (0.30, 0.48, 0.18), 0.7)
