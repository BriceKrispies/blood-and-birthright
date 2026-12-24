"""What crowds the market: more stalls under awnings of other colours, goods set out on them and about them,
hand carts, hanging signs, washing, smoke from the chimneys, flowers, bunting, and the public well
with wet stones round it. Things that repeat are one model placed many times."""
import math
import random

import env_city as C
import env_country as R
import env_place as E
import env_things as T
from env_common import MB, add, sub, rot_y

SQ = C.SQUARE_Y
PI = math.pi
CREAM = (0.93, 0.88, 0.72)
WOOD = (0.20, 0.115, 0.055)
# (x, z, yaw, awning colour, trade)
STALLS = [(9.0, -16.6, -0.25, (0.16, 0.36, 0.22), "greens"), (-1.4, -17.6, 0.1, (0.14, 0.24, 0.52), "pots"),
          (2.3, -17.9, -0.05, (0.86, 0.55, 0.10), "bread"), (-10.0, -8.2, 0.55, (0.40, 0.12, 0.34), "cheese"),
          (5.4, -16.9, -0.2, (0.62, 0.12, 0.08), "bread")]
CARTS = [(-2.9, -13.9, 0.9, "pots"), (12.8, -7.3, -0.5, "greens"), (-9.6, -16.2, 1.9, "sacks")]
WELL = (-2.8, -7.1)
RED, GREEN, ORANGE, BROWN = (0.50, 0.045, 0.025), (0.30, 0.38, 0.06), (0.80, 0.32, 0.03), (0.42, 0.20, 0.06)
# geranium, marigold and mallow, and paler stocks among them (shares of light)
BLOOMS = [(0.50, 0.035, 0.03), (0.62, 0.24, 0.02), (0.42, 0.07, 0.20), (0.60, 0.50, 0.34), (0.20, 0.09, 0.36)]


def assets(P):
    """The repeated things, each drawn once about its own foot."""
    names = {}

    def new(name):
        names[name] = P.asset("mk_" + name)
        return names[name]

    for name, tint in (("apples", RED), ("pears", GREEN), ("loaves", BROWN)):
        mb = new(name)
        T.basket(mb, 0.0, 0.0, 0.0, 0.24, 0.16, tint, 3)
    mb = new("pots")
    for i, (x, z, r, h) in enumerate(((0.0, 0.0, 0.14, 0.30), (0.27, 0.05, 0.10, 0.18), (-0.2, 0.14, 0.09, 0.2))):
        T.pot(mb, x, 0.0, z, r, h, ((0.40, 0.16, 0.08), (0.42, 0.24, 0.12), (0.46, 0.30, 0.15))[i], 11,
              (None, (0.10, 0.16, 0.07), (0.30, 0.15, 0.04))[i])
    mb = new("cheeses")
    for x, y, z, r in ((0.0, 0.0, 0.0, 0.18), (0.02, 0.1, 0.0, 0.16), (0.34, 0.0, 0.06, 0.13)):
        mb.lathe("paint", (x, y, z), [(r, 0.0), (r, 0.1), (0.0, 0.1)], seg=10, tint=(0.62, 0.42, 0.12))
    mb = new("greens")
    mb.box("board", (0, 0.07, 0), 0.5, 0.12, 0.36, tint=WOOD)
    for i in range(6):
        T.lumps(mb, -0.15 + 0.15 * (i % 3), 0.17, -0.08 + 0.16 * (i // 3), 0.085,
                (0.30, 0.52, 0.20) if i % 2 else (0.56, 0.68, 0.26), 0.8)
    mb = new("blooms")
    T.pot(mb, 0.0, 0.0, 0.0, 0.17, 0.30, (0.34, 0.14, 0.07), 9)
    rng = random.Random(4)
    T.foliage(mb, (0.0, 0.30, 0.0), 0.24, 0.24, 0.20, 20, rng)
    for i in range(13):
        a, d = i * 2.4, math.sqrt((i + 0.4) / 13.0)
        x, z = 0.21 * d * math.cos(a), 0.21 * d * math.sin(a)
        T.flower(mb, (x, 0.50 - 0.14 * d * d + rng.uniform(-0.02, 0.04), z), (x * 3.0, 1.0 - 0.55 * d, z * 3.0),
                 rng.uniform(0.042, 0.058), BLOOMS[(i * 3 // 4) % len(BLOOMS)], rng)
    mb = new("windowbox")
    mb.box("board", (0, 0.06, 0), 0.78, 0.13, 0.18, tint=WOOD)
    rng = random.Random(9)
    T.foliage(mb, (0.0, 0.12, 0.02), 0.40, 0.14, 0.13, 16, rng)
    for i in range(7):
        T.flower(mb, (-0.33 + 0.11 * i, 0.20 + 0.05 * (i % 2), 0.08 + 0.03 * (i % 3)), (rng.uniform(-0.5, 0.5), 0.6, 0.9),
                 0.046, BLOOMS[(i // 2) % 3], rng, 3)
    mb = new("pumpkins")
    for x, z, r in ((0.0, 0.0, 0.19), (0.3, 0.1, 0.14), (-0.2, 0.22, 0.12)):
        T.pumpkin(mb, x, 0.0, z, r, int(r * 100))
    mb = new("sack")
    E.sack(mb, 0.0, 0.0, 0.0)
    mb = new("handcart")
    mb.box("board", (0, 0.55, 0), 0.82, 0.07, 1.35, tint=WOOD)
    for sx in (-0.41, 0.41):
        mb.box("board", (sx, 0.7, 0), 0.06, 0.24, 1.35, tint=WOOD)
        E.beam(mb, "board", (sx * 0.8, 0.55, 0.66), (sx * 0.8, 0.82, 1.4), 0.025, tint=WOOD)
        E.wheel(mb, sx * 1.22, 0.4, -0.1, 0.4, PI / 2, spokes=8, key="bark")
    E.beam(mb, "board", (0.0, 0.0, 0.55), (0.0, 0.55, 0.55), 0.03, tint=WOOD)
    return names


def stall(P, mb, names, x, z, yaw, colour, trade, seed):
    """An open stall: four poles, a pitched cloth awning in two colours with a scalloped edge, a board counter."""
    rng = random.Random(seed)
    mb.push((x, SQ, z), yaw)
    for sx in (-1.25, 1.25):
        for sz, h in ((-0.75, 2.45), (0.75, 2.1)):
            mb.box("oak", (sx, h / 2, sz), 0.08, h, 0.08)
    mb.box("planks", (0, 0.86, 0.35), 2.4, 0.07, 0.85)
    mb.box("planks", (0, 0.44, 0.76), 2.4, 0.78, 0.04)
    n = 8
    for i in range(n):
        x0, x1 = -1.4 + 2.8 * i / n, -1.4 + 2.8 * (i + 1) / n
        tint = colour if i % 2 == 0 else CREAM
        roof = [(x0, 2.5, -0.85), (x0, 2.08, 1.0), (x1, 2.08, 1.0), (x1, 2.5, -0.85)]
        mb.face("cloth", roof, tint=tint)
        hem = [(x0, 2.08, 1.0), ((x0 + x1) / 2, 1.82, 1.03), (x1, 2.08, 1.0)]
        mb.face("cloth", hem, tint=tint)
    mb.pop()

    def at(dx, y, dz):
        return add((x, SQ + y, z), rot_y((dx, 0.0, dz), yaw))

    goods = {"greens": ("greens", "greens", "pears"), "pots": ("pots", "pots", "pots"),
             "bread": ("loaves", "loaves", "apples"), "cheese": ("cheeses", "loaves", "cheeses")}[trade]
    deg = math.degrees(yaw)
    with P.during("spring", "autumn", "later"):
        for i, dx in enumerate((-0.78, 0.0, 0.78)):
            P.put(names[goods[i]], at(dx, 0.9, 0.38), deg + rng.uniform(-15, 15))
        P.put(names["sack"], at(-1.6, 0.0, 0.5), rng.uniform(0, 360))
        P.put(names[goods[1]], at(1.62, 0.0, 0.55), rng.uniform(0, 360))
    c, s = abs(math.cos(yaw)), abs(math.sin(yaw))
    P.block(x, z, 2.7 * c + 1.8 * s, 2.7 * s + 1.8 * c, SQ, 1.0)


def well(P, mb):
    x, z = WELL
    mb.lathe("stone_old", (x, SQ - 0.02, z), [(0.82, 0.0), (0.82, 0.74), (0.92, 0.8), (0.92, 0.9), (0.6, 0.9),
                                               (0.6, 0.2)], seg=14, cap=False)
    mb.mesh("puddle", [(x, SQ + 0.3, z)] + [(x + 0.6 * math.cos(-k * PI / 6), SQ + 0.3, z + 0.6 * math.sin(-k * PI / 6))
                                            for k in range(12)],
            [(0, 1 + k, 1 + (k + 1) % 12) for k in range(12)], normals=[(0, 1, 0)] * 13)
    for sg in (-1, 1):
        mb.box("oak", (x + sg * 0.78, SQ + 1.55, z), 0.12, 1.4, 0.12, bevel=0.02)
    E.beam(mb, "oak", (x - 0.82, SQ + 2.05, z), (x + 0.82, SQ + 2.05, z), 0.055, caps=True)
    mb.push((x, SQ, z), PI / 2)
    E.pitched_roof(mb, 1.3, 1.9, 2.25, 0.55, "roof", over=0.16, gable_key="planks")
    mb.pop()
    with mb.moving("swing_"):
        E.beam(mb, "sacking", (x + 0.1, SQ + 2.05, z), (x + 0.1, SQ + 1.3, z), 0.013, tint=(0.36, 0.26, 0.14))
        E.barrel(mb, x + 0.1, SQ + 1.05, z, 0.14, 0.26)
    E.barrel(mb, x + 1.15, SQ, z + 0.35, 0.18, 0.34)
    P.block_round(x, z, 0.95, SQ, 1.0)
    # water slopped where pails are filled: the stones lie wet round it
    for dx, dz, rx, rz, s in ((0.25, 1.25, 0.75, 0.42, 1), (1.45, 0.75, 0.5, 0.35, 2), (-1.25, 0.5, 0.55, 0.45, 3),
                              (-0.5, 1.95, 0.35, 0.25, 4), (1.1, -0.9, 0.5, 0.35, 5), (2.2, 1.5, 0.3, 0.22, 6)):
        T.puddle(mb, x + dx, SQ + 0.006 + 0.0005 * s, z + dz, rx, rz, s)


def street_signs(mb):
    """Boards on iron brackets out from the house fronts."""
    pictures = ("loaf", "boot", "tankard", "boot", "loaf", "tankard")
    for i, n in enumerate((0, 1, 2, 3, 8, 7)):
        x, z, yaw, w, d, _, _, _ = C.HOUSES[n]
        side = 1.0 if n % 2 or n == 2 else -1.0  # (no tavern sign beside the cathedral door)
        mb.push((x, SQ, z), yaw)
        px = side * w * 0.42
        E.beam(mb, "iron", (px, 3.05, d / 2 - 0.1), (px, 3.05, d / 2 + 0.95), 0.025, caps=True)
        E.beam(mb, "iron", (px, 2.55, d / 2 - 0.05), (px, 3.02, d / 2 + 0.5), 0.015)
        with mb.moving("swing_"):
            R.sign_board(mb, (px, 2.53, d / 2 + 0.56), (1.0, 0.0), pictures[i], 0.66, 0.66, 0.05)
            for dz in (-0.24, 0.24):
                E.beam(mb, "iron", (px, 3.05, d / 2 + 0.56 + dz), (px, 2.88, d / 2 + 0.56 + dz), 0.012)
        mb.pop()


def bunting(mb):
    """Cords of little flags across the square."""
    colours = [(0.50, 0.05, 0.035), (0.66, 0.42, 0.06), (0.07, 0.14, 0.34), (0.68, 0.62, 0.48), (0.08, 0.22, 0.10)]
    for k, (a, b) in enumerate((((-12.4, 3.5, -14.0), (-1.9, 3.9, -19.0)), ((-1.9, 3.9, -19.0), (10.8, 3.4, -13.0)),
                                ((-13.0, 3.6, -5.2), (-4.6, 3.0, -15.0)), ((10.8, 3.4, -13.0), (15.8, 3.3, -3.4)))):
        d = sub(b, a)
        ln = math.hypot(d[0], d[2])
        n = int(ln / 0.42)

        def at(t):
            return (a[0] + d[0] * t, SQ + a[1] + d[1] * t - 0.45 * math.sin(PI * t), a[2] + d[2] * t)

        for i in range(8):
            E.beam(mb, "bark", at(i / 8), at((i + 1) / 8), 0.008)
        for i in range(n):
            p, q = at((i + 0.15) / n), at((i + 0.8) / n)
            tip = ((p[0] + q[0]) / 2, min(p[1], q[1]) - 0.3, (p[2] + q[2]) / 2)
            tint = colours[(i + k) % len(colours)]
            with mb.moving("wind_"):
                mb.face("linen", [p, q, tip], tint=tint)


def window_boxes(P, names):
    """Under the casements that look on the square."""
    picked = [(at, deg, w, h) for at, deg, w, h in C.WINDOWS
              if SQ + 1.0 < at[1] < SQ + 6.0 and -24.0 < at[0] < 21.0 and -23.0 < at[2] < 8.0 and w < 1.0]
    rng = random.Random(12)
    rng.shuffle(picked)
    with P.during("spring", "autumn", "later"):
        for at, deg, w, h in picked[:22]:
            a = math.radians(deg)
            P.put(names["windowbox"], (at[0] + 0.12 * math.sin(a), at[1] - h / 2 - 0.19, at[2] + 0.12 * math.cos(a)),
                  deg)


def build(P):
    names = assets(P)
    mb = P.mb("market")
    well(P, mb)
    for i, s in enumerate(STALLS):
        stall(P, mb, names, *s, seed=40 + i)
    street_signs(mb)
    # washing under the upper windows of the houses that face the square
    with P.during("spring", "autumn", "later"):
        line = P.mb("market_washing")
        for n, (y, seed) in zip((1, 3, 9, 7), ((5.35, 2), (5.1, 3), (5.2, 4), (4.3, 6))):
            x, z, yaw, w, d, _, _, _ = C.HOUSES[n]
            line.push((x, SQ, z), yaw)
            T.washing(line, (-w * 0.46, d / 2 + 0.85), (w * 0.46, d / 2 + 0.85), y, seed=seed, sag=0.18, posts=False)
            for sx in (-w * 0.46, w * 0.46):
                E.beam(line, "timber", (sx, y, d / 2), (sx, y, d / 2 + 0.9), 0.03)
            line.pop()
        bunting(P.mb("bunting"))
    for x, z, yaw, load in CARTS:
        P.put(names["handcart"], (x, SQ, z), math.degrees(yaw))
        with P.during("spring", "autumn", "later"):
            for j, dz in enumerate((-0.42, 0.05, 0.45)):
                what = "sack" if load == "sacks" else load
                P.put(names[what], add((x, SQ + 0.59, z), rot_y((0.0, 0.0, dz), yaw)), 70.0 * j, scale=0.78)
        P.block(x, z, 1.4, 1.4, SQ, 1.0)
    rng = random.Random(58)
    with P.during("spring", "autumn", "later"):
        # flower sellers' pails, by the well and by the steps
        for i, (x, z) in enumerate(((-1.15, -6.3), (-0.95, -6.95), (-1.25, -7.6), (3.9, -17.0), (0.4, -17.2),
                                    (-11.2, -6.6))):
            P.put(names["blooms"], (x, SQ, z), rng.uniform(0, 360), scale=round(rng.uniform(0.85, 1.15), 2))
        for x, z, what in ((-9.1, -7.0, "apples"), (-8.7, -9.3, "pots"), (7.9, -16.0, "pears"), (10.2, -15.8, "loaves"),
                           (0.0, -16.8, "pots"), (-2.6, -17.0, "apples"), (3.7, -18.3, "sack"), (-9.6, -6.6, "greens")):
            P.put(names[what], (x, SQ, z), rng.uniform(0, 360))
    for x, z in ((-1.15, -6.3), (-0.95, -6.95), (-1.25, -7.6)):
        P.block(x, z, 0.45, 0.45, SQ, 0.6)
    with P.during("autumn"):
        for x, z in ((-3.4, -10.9), (8.2, -17.8), (-8.3, -7.6), (11.5, -14.9)):
            P.put(names["pumpkins"], (x, SQ, z), rng.uniform(0, 360))
    window_boxes(P, names)
    near = sorted((c for c in C.CHIMNEYS if -40.0 < c[2] < 2.0 and -26.0 < c[0] < 26.0), key=lambda c: c[2])
    E.smoke(P.mb("smoke"), near[::max(1, len(near) // 6)][:6])
