"""Small things of daily life and of trade, shared by the courtyard and the market. Each is drawn about its
own foot at (x, y, z); yaw is in radians."""
import math
import random

from env_common import MB, add, sub, mul, norm, cross
import env_place as E

LINEN = [(0.90, 0.91, 0.90), (0.90, 0.91, 0.90), (0.90, 0.91, 0.90), (0.34, 0.44, 0.72), (0.66, 0.22, 0.15),
         (0.82, 0.68, 0.32), (0.36, 0.52, 0.32)]


def pot(mb, x, y, z, r=0.13, h=0.26, tint=(0.72, 0.40, 0.24), seg=8):
    mb.lathe("paint", (x, y, z), [(r * 0.62, 0.0), (r, h * 0.45), (r * 0.5, h * 0.8), (r * 0.7, h)], seg=seg,
             tint=tint)


def basket(mb, x, y, z, r=0.22, h=0.22, fill=None, seed=0, seg=9):
    """A wicker basket, heaped with `fill` (a tint) if given."""
    mb.lathe("paint", (x, y, z), [(r * 0.75, 0.0), (r, h), (r * 1.08, h + 0.02)], seg=seg, tint=(0.56, 0.40, 0.18))
    if fill:
        rng = random.Random(seed)
        for i in range(9):
            a, d = i * 2.4, r * 0.72 * math.sqrt(i / 9.0)
            lumps(mb, x + d * math.cos(a), y + h + 0.01 + 0.06 * (1 - i / 9.0), z + d * math.sin(a), r * 0.3,
                  tuple(c * rng.uniform(0.82, 1.08) for c in fill))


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
    mb.mesh("paint", verts, tris, normals=normals, tint=tint)


def puddle(mb, x, y, z, rx, rz, seed=0):
    """Water lying on the stones: a ragged dark sheet that mirrors the sky."""
    rng = random.Random(seed)
    n = 11
    rim = []
    for i in range(n):
        a = -2 * math.pi * i / n
        k = rng.uniform(0.55, 1.15)
        rim.append((x + rx * k * math.cos(a), y, z + rz * k * math.sin(a)))
    mb.mesh("puddle", [(x, y, z)] + rim, [(0, 1 + i, 1 + (i + 1) % n) for i in range(n)],
            normals=[(0, 1, 0)] * (n + 1))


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
        belly = rng.uniform(-0.1, 0.1)
        mid = at(s + w / 2, h * 1.05)
        mid = (mid[0] - uz * belly, mid[1], mid[2] + ux * belly)
        pts = [at(s, h), mid, at(s + w, h * 0.92), at(s + w), at(s)]
        tris = [(0, 1, 4), (1, 3, 4), (1, 2, 3)]
        mb.mesh("paint", pts, tris, tint=tint)
        mb.mesh("paint", pts, [t[::-1] for t in tris], tint=tint)
        s += w + rng.uniform(0.08, 0.3)


def hen(mb, x, y, z, yaw, tint=(0.86, 0.80, 0.70), peck=False):
    mb.push((x, y, z), yaw)
    lumps(mb, 0.0, 0.17, 0.0, 0.13, tint, 0.85)
    hx, hy = (0.0, 0.14) if peck else (0.0, 0.31)
    lumps(mb, hx, hy, 0.16 if peck else 0.11, 0.055, tint)
    mb.face("paint", [(0.0, hy + 0.01, 0.2 if peck else 0.15), (0.015, hy - 0.02, 0.23 if peck else 0.18),
                      (-0.015, hy - 0.02, 0.2 if peck else 0.15)], tint=(0.9, 0.6, 0.1))
    lumps(mb, hx, hy + 0.06, 0.15 if peck else 0.10, 0.022, (0.75, 0.1, 0.07))
    for side in (1, -1):
        mb.face("paint", [(0.0, 0.2, -0.08), (0.03 * side, 0.34, -0.2), (0.0, 0.17, -0.18)][::side], tint=tint)
    for sx in (-0.045, 0.045):
        mb.box("paint", (sx, 0.04, 0.0), 0.015, 0.09, 0.015, tint=(0.8, 0.55, 0.1))
    mb.pop()


def pigeon(mb, x, y, z, yaw):
    mb.push((x, y, z), yaw)
    lumps(mb, 0.0, 0.085, 0.0, 0.07, (0.46, 0.48, 0.55), 0.8)
    lumps(mb, 0.0, 0.16, 0.06, 0.032, (0.36, 0.40, 0.50))
    mb.face("paint", [(-0.03, 0.09, -0.05), (0.03, 0.09, -0.05), (0.0, 0.07, -0.16)], tint=(0.2, 0.22, 0.26))
    mb.pop()


def bird(mb, x, y, z, yaw, span=0.7, lift=0.2):
    """A bird on the wing, seen far off: two bent wings and a sliver of body."""
    mb.push((x, y, z), yaw)
    h = span / 2
    for side in (-1, 1):
        pts = [(0.0, 0.0, 0.09), (side * h * 0.55, h * lift, 0.02), (side * h, h * lift * 0.4, -0.12),
               (side * h * 0.5, h * lift * 0.7, -0.08), (0.0, 0.0, -0.08)]
        mb.face("iron", pts)
        mb.face("iron", pts[::-1])
    mb.box("iron", (0.0, 0.0, 0.0), 0.05, 0.04, 0.28)
    mb.pop()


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
                lumps(crop, x, y + 0.25, z, 0.17, (0.95, 0.46, 0.08), 0.68)
                E.beam(crop, "planks", (x, y + 0.34, z), (x + 0.03, y + 0.42, z), 0.012)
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
