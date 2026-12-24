"""Oakwood: a village round its great oak, the timber yard that feeds the valley's repairs, and the chapel
with its spire, all shut in by the wood."""
import math
import random

from env_common import MB, add, sub, mul, norm
import env_city as C
import env_country as R
import env_nature as N
import env_moving
import env_place as E
import env_winter as W
import env_props as PR

SKY = "open"


def great_oak(P):
    mb = P.asset("great_oak")
    rng = random.Random(97)
    mb.lathe("bark", (0, 0, 0), [(1.15, -0.3), (0.82, 0.25), (0.62, 1.1), (0.56, 2.9), (0.68, 3.7), (0.2, 6.2)],
             seg=11, cap=False)
    for i in range(5):  # roots
        a = 2 * math.pi * i / 5 + 0.4
        mb.sweep("bark", [(0.55 * math.cos(a), 0.55, 0.55 * math.sin(a)), (1.55 * math.cos(a), -0.08, 1.55 * math.sin(a))],
                 [(-0.14, -0.14), (0.14, -0.14), (0.14, 0.14), (-0.14, 0.14)], (0, 1, 0))
    crowns = []
    for i in range(7):
        a = 2 * math.pi * i / 7 + rng.uniform(-0.25, 0.25)
        r = rng.uniform(3.0, 4.4)
        tip = (r * math.cos(a), rng.uniform(5.2, 7.2), r * math.sin(a))
        mid = (tip[0] * 0.45, 4.3 + rng.uniform(-0.2, 0.5), tip[2] * 0.45)
        for p, q, s in (((0, 3.1, 0), mid, 0.2), (mid, tip, 0.11)):
            ring = [(1.3 * s * math.cos(2 * math.pi * k / 9), 1.3 * s * math.sin(2 * math.pi * k / 9)) for k in range(9)]
            mb.sweep("bark", [p, q], ring, (0, 0, 1), smooth=True)
        crowns.append((tip, rng.uniform(2.0, 2.5)))
    crowns += [((0, 8.0, 0), 2.8), ((1.4, 7.4, -1.2), 2.2), ((-1.6, 7.0, 1.0), 2.2)]
    for centre, r in crowns:
        for _ in range(55):
            v, a, rr = rng.uniform(-0.8, 1), rng.uniform(0, 2 * math.pi), rng.random() ** 0.35
            flat = math.sqrt(1 - v * v)
            d = (flat * math.cos(a), v, flat * math.sin(a))
            p = add(centre, (d[0] * r * rr, d[1] * r * 0.7 * rr, d[2] * r * rr))
            k = 0.6 + 0.4 * (0.5 + 0.5 * v) * rr + rng.uniform(-0.07, 0.07)
            N.clump(mb, p, 0.66 * rng.uniform(0.75, 1.2), norm(d), (k, k * 0.96, k * 0.8), rng)
    return mb


def chapel(P, mb):
    x0, x1, z0, z1 = -3.5, 3.5, -31.0, -19.0
    eave, rise, t = 4.2, 3.6, 0.5

    def lancet(s):
        return E.Opening(s - 0.4, s + 0.4, 1.3, 3.4, rise=0.75, fill="glass")

    E.wall(P, mb, (x0, z1), (x1, z1), eave, t, "stone_old", [E.Opening(2.6, 4.4, 0.0, 3.1, rise=0.9)] +
           [E.Opening(s - 0.3, s + 0.3, 1.25, 3.3, rise=0.6, fill="glass") for s in (1.2, 5.8)] +
           [E.Opening(3.18, 3.82, 4.35, 5.6, rise=0.45, fill="glass")], gable=rise)
    # a cote on the gable with its bell, and a cross over all
    top = eave + rise
    for sg in (-1, 1):
        mb.box("stone", (sg * 0.48, top + 0.5, z1), 0.26, 1.5, 0.5, bevel=0.03)
    mb.box("stone", (0.0, top - 0.12, z1), 1.5, 0.34, 0.66, bevel=0.05)
    mb.push((0.0, 0.0, z1), 0.0)
    C.pitched_roof(mb, 1.22, 0.62, top + 1.24, 0.55, "slate", over=0.1, gable_key="stone")
    mb.pop()
    with mb.moving("swing_"):
        mb.lathe("gold", (0.0, top + 0.42, z1), [(0.27, 0.0), (0.21, 0.10), (0.15, 0.32), (0.08, 0.42), (0.0, 0.46)], seg=12)
        E.beam(mb, "iron", (0.0, top + 1.05, z1), (0.0, top + 0.84, z1), 0.02)
    E.beam(mb, "oak", (-0.42, top + 1.05, z1), (0.42, top + 1.05, z1), 0.05, caps=True)
    mb.box("iron", (0.0, top + 2.22, z1), 0.07, 0.95, 0.07)
    mb.box("iron", (0.0, top + 2.36, z1), 0.5, 0.07, 0.07)
    E.wall(P, mb, (x1, z0), (x0, z0), eave, t, "stone_old", [E.Opening(2.4, 4.6, 1.4, 4.6, rise=1.1, fill="glass")],
           gable=rise)
    E.wall(P, mb, (x0, z0), (x0, z1), eave, t, "stone_old", [lancet(s) for s in (2.2, 6.0, 9.8)])
    E.wall(P, mb, (x1, z1), (x1, z0), eave, t, "stone_old", [lancet(s) for s in (2.2, 6.0, 9.8)])
    mb.push((0, 0, (z0 + z1) / 2), 0.0)
    C.pitched_roof(mb, x1 - x0, z1 - z0, eave, rise, "slate", over=0.45, gable_key="stone_old")
    mb.pop()
    E.pitched_ceiling(mb, x0 + 0.24, x1 - 0.24, z0 + 0.2, z1 - 0.2, eave + 0.2, rise - 0.32, rafters=1.5)
    for z in (-28.0, -25.0, -22.0):
        E.truss(mb, x0 + 0.25, x1 - 0.25, z, eave - 0.2, rise - 0.55)
    E.floor(mb, "flag", x0 + 0.25, x1 - 0.25, z0 + 0.25, z1 + 0.25, 0.015, 1.5)
    for x in (x0 - 0.42, x1 + 0.42):
        for z in (z0 + 0.4, z0 + 4.1, z0 + 7.9, z1 - 0.4):
            if x > 0 or z < z1 - 4.0:
                mb.box("stone", (x, 1.4, z), 0.45, 2.8, 0.6, bevel=0.05)
                mb.box("trim", (x, 2.88, z), 0.55, 0.2, 0.7, bevel=0.05)
    for sg, name in ((-1, "west"), (1, "east")):  # the doors stand open, folded back inside
        P.moving(f"chapel_door_{name}", env_moving.door(0.9, 2.18, 0.9, "planks"), (sg * 0.9, 0.02, z1 - 0.3),
                 90.0 - sg * 52.0, closed_rotation_y_deg=90.0 + sg * 90.0, axis=[0, 1, 0])
    mb.box("stone", (0, 0.03, z1 + 0.55), 2.4, 0.06, 0.6, bevel=0.02)
    # altar, cross and candles
    mb.box("stone", (0, 0.55, -29.9), 2.0, 1.1, 0.8, bevel=0.04)
    mb.box("cloth", (0, 1.12, -29.9), 2.15, 0.05, 0.9, tint=(0.9, 0.85, 0.7))
    mb.box("cloth", (0, 0.72, -29.47), 0.8, 0.78, 0.03, tint=(0.42, 0.07, 0.06))
    mb.box("paint", (0, 1.62, -30.05), 0.07, 0.9, 0.05, tint=(0.82, 0.62, 0.2))
    mb.box("paint", (0, 1.78, -30.05), 0.45, 0.07, 0.05, tint=(0.82, 0.62, 0.2))
    for x in (-0.7, 0.7):
        E.candle(mb, x, 1.14, -29.9, 0.34)
    for x in (-1.9, 1.9):
        E.candle_stand(mb, x, 0.0, -29.4)
        P.block(x, -29.4, 0.45, 0.45)
    P.block(0.0, -29.9, 2.2, 0.95)
    for z in (-26.4, -24.9, -23.4):
        for sg in (-1, 1):
            E.bench(mb, sg * 1.95, 0.0, z, 2.1, back=False)
            P.block(sg * 1.95, z, 2.15, 0.45, 0.0, 0.9)
    # the bell tower beside the door, and its spire
    tx, tz, h = -5.6, -20.6, 9.4
    mb.box("stone_old", (tx, h / 2, tz), 3.0, h, 3.0, bevel=0.04)
    mb.box("stone", (tx, 0.3, tz), 3.3, 0.6, 3.3, bevel=0.06)
    for y in (4.4, 6.9, h):
        mb.box("trim", (tx, y, tz), 3.25, 0.22, 3.25, bevel=0.05)
    for yaw in (0.0, math.pi / 2, -math.pi / 2, math.pi):
        mb.push((tx, 0, tz), yaw)
        mb.box("paint", (0, 7.9, 1.505), 0.8, 1.3, 0.02, tint=(0.05, 0.04, 0.035))
        for dx in (-0.46, 0.0, 0.46):
            mb.box("trim", (dx, 7.9, 1.55), 0.12, 1.5, 0.12, bevel=0.02)
        for y in (7.55, 7.95, 8.35):
            mb.box("planks", (0, y, 1.53), 0.85, 0.06, 0.1)
        mb.box("trim", (0, 8.72, 1.55), 1.2, 0.18, 0.16, bevel=0.03)
        mb.pop()
    mb.lathe("slate", (tx, h + 0.1, tz), [(2.12, 0.0), (0.0, 6.8)], seg=4, smooth=False, phase=math.pi / 4)
    mb.box("iron", (tx, h + 7.25, tz), 0.07, 0.9, 0.07)
    mb.box("iron", (tx, h + 7.4, tz), 0.45, 0.07, 0.07)
    mb.box("window", (tx, 2.6, tz + 1.5), 0.45, 1.1, 0.06)
    for dx in (-0.29, 0.29):
        mb.box("trim", (tx + dx, 2.6, tz + 1.53), 0.14, 1.1, 0.16, bevel=0.025)
    for dy in (-0.62, 0.62):
        mb.box("trim", (tx, 2.6 + dy, tz + 1.55), 0.86, 0.15, 0.22, bevel=0.03)
    P.block(tx, tz, 3.3, 3.3)
    # the yard wall with its old graves
    rng = random.Random(61)
    for x in (5.6, 6.8, 8.0):
        for z in (-29.0, -27.0, -25.0, -23.0):
            hh = rng.uniform(0.5, 0.85)
            mb.box("stone_old", (x, hh / 2 - 0.03, z), 0.5, hh, 0.14, bevel=0.06, rz=rng.uniform(-0.06, 0.06))
            P.block(x, z, 0.55, 0.3, 0.0, 0.8)
    for a, b in (((4.6, -31.5), (9.4, -31.5)), ((9.4, -31.5), (9.4, -21.0))):
        mb.box("stone_old", ((a[0] + b[0]) / 2, 0.45, (a[1] + b[1]) / 2), abs(b[0] - a[0]) + 0.35, 0.9,
               abs(b[1] - a[1]) + 0.35, bevel=0.07)
        P.block_line(a, b, 0.4, 0.0, 0.9)


def timber_yard(P, mb):
    rng = random.Random(31)
    # the saw pit: a trunk on trestles over the trench, the long saw standing in its cut
    E.floor(mb, "dirt", 8.5, 25.0, -9.5, 9.5, 0.006, 3.0)
    R.verge_round(mb, 8.5, 25.0, -9.5, 9.5, 0.006, 1.1)
    mb.box("linen", (14.5, 0.012, -3.5), 3.6, 0.006, 1.0, tint=(0.012, 0.008, 0.005))
    for z in (-4.12, -2.88):
        mb.box("oak", (14.5, 0.09, z), 4.0, 0.18, 0.22, bevel=0.03)
    for x in (12.6, 16.4):
        mb.box("oak", (x, 0.86, -3.5), 0.22, 0.14, 1.7, bevel=0.03)
        for sg in (-1, 1):
            E.beam(mb, "oak", (x, 0.82, -3.5 + sg * 0.62), (x, 0.0, -3.5 + sg * 0.85), 0.07)
    R.log(mb, (11.6, 1.27, -3.5), (17.4, 1.27, -3.5), 0.34, 16)
    mb.box("iron", (15.4, 1.3, -3.5), 0.14, 1.5, 0.012)
    for y, w in ((2.08, 0.5), (0.52, 0.34)):
        E.beam(mb, "oak", (15.4 - w / 2, y, -3.5), (15.4 + w / 2, y, -3.5), 0.022, caps=True)
    for _ in range(60):
        x, z = 14.6 + rng.gauss(0, 1.2), -2.4 + rng.gauss(0, 0.5)
        mb.box("linen", (x, 0.016, z), 0.09, 0.008, 0.05, ry=rng.uniform(0, 3), tint=(0.62, 0.42, 0.19))
    P.block(14.5, -3.5, 6.1, 1.8, 0.0, 1.6)
    # the open sawshed with sawn boards drying in it
    for x in (18.5, 21.5, 24.5):
        for z in (0.5, 5.5):
            mb.box("oak", (x, 1.45, z), 0.24, 2.9, 0.24, bevel=0.04)
            mb.box("stone_old", (x, 0.08, z), 0.42, 0.16, 0.42, bevel=0.03)
            P.block(x, z, 0.3, 0.3)
    for z in (0.5, 5.5):
        E.beam(mb, "oak", (18.3, 2.95, z), (24.7, 2.95, z), 0.12, caps=True)
    mb.push((21.5, 0, 3.0), math.pi / 2)
    C.pitched_roof(mb, 5.0, 6.0, 3.05, 1.7, "slate", over=0.5, gable_key="planks")
    mb.pop()
    for cx, cz, n in ((20.0, 2.0, 7), (23.0, 4.0, 5), (16.5, 6.8, 6)):
        for i in range(n):
            y = 0.2 + 0.11 * i
            for k in range(4):
                mb.box("oak", (cx, y, cz - 0.6 + 0.4 * k), 2.5, 0.055, 0.32, tint=(1.0, 0.9, 0.68))
            for dx in (-0.9, 0.9):
                mb.box("oak", (cx + dx, y - 0.055, cz), 0.07, 0.055, 1.55)
        for dx in (-0.9, 0.9):
            mb.box("oak", (cx + dx, 0.07, cz), 0.18, 0.14, 1.7, bevel=0.02)
        P.block(cx, cz, 2.55, 1.6, 0.0, 1.0)
    # trunks waiting, stacked and chocked
    for z0 in (-8.2,):
        r = 0.36
        for row, n in enumerate((4, 3, 2)):
            for i in range(n):
                z = z0 + 0.73 * i + 0.365 * row
                R.log(mb, (17.5 + rng.uniform(-0.3, 0.3), r + 0.63 * row, z),
                      (23.0 + rng.uniform(-0.3, 0.3), r + 0.63 * row, z), r, 14)
        for x in (18.3, 22.2):
            for z in (z0 - 0.45, z0 + 2.65):
                mb.box("oak", (x, 0.18, z), 0.2, 0.36, 0.2, bevel=0.05)
        P.block(20.25, z0 + 1.1, 6.0, 3.1, 0.0, 1.8)
    # shear legs lifting the next one
    apex = (11.0, 4.6, 4.5)
    for foot in ((9.6, 0.0, 3.4), (12.4, 0.0, 3.4), (11.0, 0.0, 6.6)):
        E.beam(mb, "oak", foot, apex, 0.09, caps=True)
        P.block(foot[0], foot[2], 0.3, 0.3)
    E.beam(mb, "bark", apex, (11.0, 1.9, 4.5), 0.018)
    for sg in (-1, 1):
        E.beam(mb, "bark", (11.0, 1.9, 4.5), (11.0 + sg * 0.9, 1.0, 4.5), 0.014)
    R.log(mb, (9.6, 0.75, 4.5), (12.4, 0.75, 4.5), 0.27, 14)
    P.block(11.0, 4.5, 2.9, 0.6, 0.0, 1.3)
    # the mason's corner: dressed blocks, his bench, mallet, and the tally of loads
    bx, bz = 10.2, -7.0
    for dx, dz, y in ((0.0, -1.3, 0.25), (0.75, -1.35, 0.25), (0.35, -1.32, 0.75), (1.7, -0.9, 0.25)):
        mb.box("stone", (bx + dx, y, bz + dz), 0.7, 0.5, 0.55, bevel=0.015)
        P.block(bx + dx, bz + dz, 0.72, 0.58, 0.0, 1.0)
    E.table(mb, bx, 0.0, bz, 1.5, 0.7, h=0.86, key="planks")
    mb.box("stone", (bx + 0.45, 0.99, bz), 0.34, 0.26, 0.3, bevel=0.012)
    E.beam(mb, "oak", (bx - 0.55, 0.9, bz - 0.15), (bx - 0.3, 0.9, bz + 0.1), 0.022, caps=True)
    mb.lathe("oak", (bx - 0.57, 0.86, bz - 0.17), [(0.0, 0.0), (0.08, 0.02), (0.085, 0.12), (0.0, 0.14)], seg=10)
    P.block(bx, bz, 1.55, 0.75, 0.0, 0.9)
    P.prop("mason_tally", PR.mason_tally, (bx, 0.862, bz + 0.2), 14.0)
    W.cart(P, mb, 10.0, 0.0, 7.6, math.radians(100), "empty", 3)
    P.block(10.0, 7.6, 3.0, 1.6, 0.0, 1.2)


def village(P, mb):
    for i, (x, z, w, d, yaw, roof) in enumerate((
            (-14.0, -6.0, 4.6, 5.4, math.pi / 2, "thatch"), (-13.0, 4.0, 4.0, 4.8, math.pi / 2 + 0.2, "slate"),
            (-12.5, 13.5, 4.4, 5.0, 2.35, "thatch"), (10.0, 16.0, 4.2, 5.0, -2.3, "thatch"),
            (-17.0, -16.0, 4.0, 4.6, 0.8, "thatch"), (17.0, 17.5, 4.0, 4.4, -1.9, "slate"))):
        E.cottage(P, mb, x, z, w, d, yaw, roof=roof, seed=110 + i)
    mb.push((13.5, 0, -17.5), -0.35)  # the reeve's house, two floors with a jetty
    C.house(mb, 5.4, 5.0, 2, True, "slate", random.Random(8))
    mb.pop()
    P.block(13.5, -17.5, 6.8, 6.6)
    # the green: a bench round the great oak, the well, the stocks of faggots
    oak = great_oak(P)
    P.put(oak, (-5.5, 0.0, -5.0), 25.0)
    P.block_round(-5.5, -5.0, 1.0)
    for k in range(6):
        a = 2 * math.pi * k / 6
        x, z = -5.5 + 1.75 * math.cos(a), -5.0 + 1.75 * math.sin(a)
        E.bench(mb, x, 0.0, z, 1.75, yaw=math.pi / 2 - a)
        P.block_round(x, z, 0.5, 0.0, 0.9)
    wx, wz = -7.0, 8.0
    mb.lathe("stone_old", (wx, 0, wz), [(0.85, 0.0), (0.85, 0.75), (0.95, 0.82), (0.95, 0.92), (0.6, 0.92),
                                        (0.6, 0.1)], seg=14, cap=False)
    mb.lathe("window", (wx, 0, wz), [(0.6, 0.1), (0.0, 0.1)], seg=14, cap=False)
    P.block_round(wx, wz, 0.95, 0.0, 1.0)
    for sg in (-1, 1):
        E.beam(mb, "oak", (wx + sg * 0.78, 0.8, wz), (wx + sg * 0.78, 2.15, wz), 0.06, caps=True)
    E.beam(mb, "oak", (wx - 0.95, 2.05, wz), (wx + 0.95, 2.05, wz), 0.06, caps=True)
    with mb.moving("swing_"):
        E.beam(mb, "sacking", (wx, 2.05, wz), (wx, 1.33, wz), 0.015, tint=(0.36, 0.26, 0.14))
        E.barrel(mb, wx, 1.07, wz, 0.15, 0.28)
    for x, z in ((-10.6, -1.2), (-10.4, 9.6)):
        for i in range(6):
            R.log(mb, (x - 0.5, 0.13 + 0.22 * (i // 3), z + 0.26 * (i % 3)),
                  (x + 0.5, 0.13 + 0.22 * (i // 3), z + 0.26 * (i % 3)), 0.12, 10)
        P.block(x, z + 0.26, 1.1, 0.85, 0.0, 0.7)
    E.lantern(mb, 1.75, 3.0, -18.55)


def wood(P, mb):
    E.shade_ground(mb, 0.72, 1.0, 0.18)
    E.floor(mb, "meadow", -40.0, 40.0, -44.0, 34.0, 0.0, 3.0)
    for x0, x1, z0, z1 in ((-120.0, -40.0, -120.0, 120.0), (40.0, 120.0, -120.0, 120.0), (-40.0, 40.0, -120.0, -44.0),
                           (-40.0, 40.0, 34.0, 120.0)):
        E.floor(mb, "meadow", x0, x1, z0, z1, -0.004, 14.0)
    R.road(mb, [(0.0, 80.0), (1.5, 40.0), (0.0, 22.0), (0.0, 10.0), (-0.5, 0.0), (0.0, -10.0), (0.0, -18.6)], 2.8)
    R.road(mb, [(0.0, 2.0), (4.0, 1.0), (9.0, 0.5)], 2.6, 0.011)
    mb.shade = None
    for x, z, r, h, s in ((-80.0, -95.0, 55.0, 20.0, 11), (40.0, -110.0, 60.0, 26.0, 12), (110.0, -20.0, 55.0, 18.0, 13),
                          (-115.0, 25.0, 55.0, 16.0, 14), (30.0, 120.0, 70.0, 14.0, 15)):
        R.hill(mb, x, z, r, h, tint=(0.8, 0.82, 0.7), seed=s)
    rng = random.Random(77)

    def copse_clear(x, z):  # a grove reaches nine metres from where it is set
        return not (-31.0 < x < 37.0 and -45.0 < z < 33.0) and not (abs(x) < 12.0 and z > 0)

    n = 0
    while n < 300:  # the wood stands close round the clearing
        x, z = rng.uniform(-75.0, 75.0), rng.uniform(-80.0, 62.0)
        if copse_clear(x, z) and math.hypot(x, z * 0.9) < 72.0:
            P.put("grove", (x, -0.3, z), rng.uniform(0, 360))
            n += 1
    n = 0
    placed = []
    while n < 46:
        x, z = rng.uniform(-33.0, 39.0), rng.uniform(-46.0, 35.0)
        inner = (-21.0 < x < 27.0 and -37.0 < z < 23.0) or (abs(x) < 4.0 and z > 0)
        if not inner and all(math.hypot(x - a, z - b) > 4.2 for a, b in placed):
            placed.append((x, z))
            P.put("tree_a", (x, -0.1, z), rng.uniform(0, 360))
            P.block(x, z, 0.8, 0.8)
            n += 1


def winter(P):
    with P.during("winter"):
        mb = P.mb("winter_things")
        for i, (x, z) in enumerate(((-7.6, -1.2), (17.6, 3.0), (3.6, -15.8))):
            W.brazier(P, mb, x, z, 0.0, i)
        W.woodpile(P, mb, -10.4, -8.8, 90.0, 0.0, 1.8)
        W.woodpile(P, mb, -10.2, 9.4, 70.0, 0.0, 1.8)
        W.woodpile(P, mb, 7.6, 15.4, 50.0, 0.0, 1.6)
        W.shuttered(mb, lambda at: at[1] < 2.4)


def build(P):
    P.budget = 35000
    mb = P.mb("chapel")
    chapel(P, mb)
    timber_yard(P, P.mb("yard"))
    village(P, P.mb("village"))
    mb = P.mb("wood")
    wood(P, mb)
    greens = [(-21.0, -2.0, -33.0, 23.0), (2.0, 27.0, -33.0, -3.0), (2.0, 26.0, 4.0, 23.0)]
    built = [(-4.0, 4.0, -34.0, -17.0)]
    R.litter(P, greens, 300, seed=6, avoid=built)
    R.spring_cover(P, greens, 250, seed=7, avoid=built)
    winter(P)
    P.walk(-22.0, 27.5, -34.0, 24.0, 0.0, "clearing")
    E.fingerpost(P, mb, 2.2, 14.0, (0.0,))
    for sg in (-1, 1):  # the field gate on the road to Goldacre, standing open
        mb.box("oak", (sg * 2.1, 1.0, 21.4), 0.26, 2.0, 0.26, bevel=0.05)
        mb.lathe("oak", (sg * 2.1, 2.0, 21.4), [(0.18, 0.0), (0.0, 0.24)], seg=4, smooth=False, phase=math.pi / 4)
        E.fence(P, mb, (sg * 2.1, 21.4), (sg * 9.0, 22.6))
    P.exit("Farms", (0.0, 0.0, 19.4), 1.5)
    V = (-1.0, 5.0)
    P.spot("Village", (0.0, 0.0, 9.0, -4.0, -2.0),
           [(-2.6, 0.0, 4.0, *V), (1.6, 0.0, 3.2, *V), (-5.0, 0.0, 1.0, *V), (-8.6, 0.0, 5.6, *V),
            (-3.8, 0.0, 12.0, *V), (2.6, 0.0, 9.6, *V)])
    G = (12.0, -2.0)
    P.spot("TimberYard", (7.6, 0.0, 0.6, 15.0, -2.0),
           [(12.4, 0.0, -1.0, *G), (15.6, 0.0, 1.6, *G), (10.4, 0.0, -5.4, 10.2, -7.0), (8.4, 0.0, -2.6, *G),
            (15.0, 0.0, -6.0, *G), (15.0, 0.0, 4.4, *G)])
    A = (0.0, -29.0)
    P.spot("Chapel", (0.0, 0.0, -13.6, 0.0, -24.0),
           [(0.0, 0.0, -28.0, *A), (-0.3, 0.0, -21.6, *A), (-1.9, 0.0, -28.0, *A), (1.9, 0.0, -28.0, *A),
            (2.2, 0.0, -16.6, *A), (-2.4, 0.0, -15.8, *A)])
