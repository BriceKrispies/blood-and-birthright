"""The rest of Crownmarket town, reached on foot from the square: the guildhall, the cathedral's west
front, the watermill, the river stairs and a lane, with the places people stand and the ways out."""
import math
import random

from env_common import MB, add, sub, mul, norm
import env_arcade as A
import env_city as C
import env_country as R
import env_moving
import env_place as E
import env_things as T
import env_props as PR
import env_winter
import env_later as L
import env_hill as H

SQ = C.SQUARE_Y
PI = math.pi


def guildhall(P, mb):
    """A stone hall with its gable and open doors to the square: the guild's table, chest and register, and
    the inner doors to the council chamber."""
    x0, x1, z0, z1 = -17.0, -9.6, -5.2, 3.4
    mid, eave, rise, t = (x0 + x1) / 2, 4.1, 3.0, 0.45

    def light(s, sill=1.2):
        return E.Opening(s - 0.55, s + 0.55, sill, sill + 2.0, rise=0.55, fill="glass")

    E.wall(P, mb, (x1, z0), (x0, z0), eave, t, "stone", [E.Opening(2.4, 5.0, 0.0, 3.3, rise=1.1), light(1.0),
                                                         light(6.4)], y0=SQ)
    E.wall(P, mb, (x0, z1), (x1, z1), eave, t, "stone", [], y0=SQ, gable=rise)
    mb.face("plaster", [(mid, SQ + eave + rise, z0 + 0.04), (x1, SQ + eave, z0 + 0.04), (x0, SQ + eave, z0 + 0.04)][::-1])
    E.wall(P, mb, (x0, z0), (x0, z1), eave, t, "stone", [light(2.2), light(6.4)], y0=SQ)
    E.wall(P, mb, (x1, z1), (x1, z0), eave, t, "stone", [light(2.2), light(6.4)], y0=SQ)
    mb.push((mid, SQ, (z0 + z1) / 2), 0.0)
    C.pitched_roof(mb, x1 - x0, z1 - z0, eave, rise, "roof", over=0.45, gable_key="plaster")
    mb.pop()
    mb.box("trim", (mid, SQ + eave, z0 - 0.22), x1 - x0 + 0.5, 0.22, 0.2, bevel=0.04)
    for x in (mid - 0.7, mid + 0.7):  # lights in the gable, over the door
        mb.box("window", (x, SQ + eave + 0.85, z0 - 0.06), 0.6, 0.85, 0.08)
        mb.box("timber", (x, SQ + eave + 0.38, z0 - 0.08), 0.76, 0.09, 0.14)
        mb.box("timber", (x, SQ + eave + 1.32, z0 - 0.08), 0.76, 0.09, 0.14)
    E.pitched_ceiling(mb, x0 + 0.22, x1 - 0.22, z0 + 0.22, z1 - 0.22, SQ + eave + 0.12, rise - 0.3, rafters=1.4)
    for z in (-2.4, 0.7):
        E.truss(mb, x0 + 0.22, x1 - 0.22, z, SQ + eave - 0.25, rise - 0.5)
    E.floor(mb, "flag", x0 + 0.22, x1 - 0.22, z0 - 0.3, z1 - 0.22, SQ + 0.012, 1.5)
    for sg in (-1, 1):  # front doors thrown back against the wall
        E.plank_door(mb, mid + sg * 1.98, SQ, z0 - 0.34, 1.2, 2.5, yaw=sg * 0.08, key="planks")
    # the council doors at the end of the hall, under their arch
    for sg in (-1, 1):
        E.plank_door(mb, mid + sg * 0.6, SQ, z1 - 0.3, 1.18, 2.5, key="planks")
        mb.box("trim", (mid + sg * 1.34, SQ + 1.3, z1 - 0.32), 0.24, 2.6, 0.24, bevel=0.04)
    E.moulding(mb, "trim", [(x, y + SQ, z1 - 0.34) for x, y in E.arch_points(mid - 1.34, mid + 1.34, 2.55, 3.45)],
               (0, 0, -1), 0.24, 0.12)
    half = E.arch_points(mid - 1.2, mid + 1.2, 2.5, 3.35)
    mb.face("planks", [(x, SQ + y, z1 - 0.28) for x, y in half][::-1])
    P.block(mid, z1 - 0.34, 2.9, 0.3, SQ, 2.6)
    for x in (mid - 1.9, mid + 1.9):
        E.candle_stand(mb, x, SQ, z1 - 0.65)
        P.block(x, z1 - 0.65, 0.45, 0.45, SQ)
    A.hang(mb, "banner_lion", (x0 + 0.3, SQ + 3.9, 1.0), (0, 0, -1), 1.1, 2.5, point=0.3, back=0.02)
    A.hang(mb, "banner_heron", (x1 - 0.3, SQ + 3.9, 1.0), (0, 0, 1), 1.1, 2.5, point=0.3, back=0.02)
    # the guild's long table and benches down the west side
    tx = x0 + 1.5
    E.table(mb, tx, SQ, -0.8, 3.6, 0.95, yaw=PI / 2)
    for dx in (-0.75, 0.75):
        E.bench(mb, tx + dx, SQ, -0.8, 3.2, yaw=PI / 2)
    P.block(tx, -0.8, 2.0, 3.7, SQ, 1.0)
    for z, col in ((-1.8, (0.75, 0.68, 0.5)), (-0.2, (0.3, 0.1, 0.07))):
        mb.box("paint", (tx, SQ + 0.82, z), 0.34, 0.05, 0.26, tint=col, ry=0.3, bevel=0.008)
    E.candle(mb, tx, SQ + 0.79, -0.9, 0.24)
    E.chest(mb, x0 + 0.75, SQ, 2.6, PI / 2, 1.2)
    P.block(x0 + 0.75, 2.6, 0.7, 1.25, SQ, 0.8)
    # the register, open for view on its desk
    rx, rz = x1 - 1.3, -0.9
    E.table(mb, rx, SQ, rz, 1.2, 0.7, h=0.95, yaw=PI / 2)
    mb.box("cloth", (rx, SQ + 0.956, rz), 0.6, 0.008, 1.05, tint=(0.42, 0.08, 0.06))
    P.block(rx, rz, 0.75, 1.25, SQ, 1.1)
    P.prop("guild_register", PR.guild_register, (rx, SQ + 0.962, rz), -90.0)
    E.lantern(mb, mid + 1.6, SQ + 2.95, z0 - 0.45)
    E.lantern(mb, mid - 1.6, SQ + 2.95, z0 - 0.45)
    E.banner_pole(P, mb, "banner_lion", x0 - 0.1, SQ, z0 - 0.9, 3.9, 0.0, 0.8, 1.6, 0.25, 0.0)


def cathedral_front(P, mb):
    """The west front: a deep portal in three orders, a rose window and two pinnacled buttresses. Only the
    front can be visited; the doors are shut."""
    fx, z0, z1 = -17.4, -16.4, -8.4
    zm = (z0 + z1) / 2
    eave, gable = 9.0, 4.2
    E.wall(P, mb, (fx, z0), (fx, z1), eave, 0.7, "stone",
           [E.Opening((z1 - z0) / 2 - 1.5, (z1 - z0) / 2 + 1.5, 0.0, 4.6, rise=1.8, frame=None)],
           y0=SQ, gable=gable, collide=False)
    mb.box("stone_old", (-20.4, SQ + eave / 2, zm), 5.4, eave, z1 - z0 - 0.3, bevel=0.03)
    mb.push((-20.4, SQ, zm), PI / 2)
    C.pitched_roof(mb, z1 - z0, 5.4, eave, gable - 0.2, "slate", over=0.2, gable_key="stone_old")
    mb.pop()
    P.block(-20.0, zm, 6.0, z1 - z0 + 0.4, SQ, 4.0)
    # red doors bound with scrolled iron, under a carved head with a cross
    for sg in (-1, 1):
        mb.push((fx - 0.28, SQ, zm + sg * 0.755), PI / 2)
        mb.box("board", (0, 1.5, 0), 1.49, 3.0, 0.1, tint=(0.17, 0.030, 0.022), skip=("y-", "z-"))
        out = -sg  # from the hinge toward where the leaves meet, along the leaf
        hinge = -out * 0.72
        for y in (0.55, 1.55, 2.5):
            mb.box("iron", (hinge + out * 0.62, y, 0.056), 1.24, 0.07, 0.014, skip=("z-",))
            for up in (-1, 1):
                for start, size in ((0.46, 0.24),):
                    curl = [(hinge + out * (start + size * math.sin(t * 0.85)), y + up * size * (1.05 - math.cos(t * 0.85)), 0.058)
                            for t in range(6)]
                    mb.sweep("iron", curl, [(-0.018, 0.0), (0.018, 0.0), (0.0, 0.016)], (0, 0, 1))
        mb.lathe("gold", (out * 0.60, 1.25, 0.06), [(0.07, 0.0), (0.05, 0.03), (0.0, 0.035)], seg=8)
        mb.pop()
    mb.box("trim", (fx - 0.18, SQ + 3.1, zm), 0.34, 0.24, 3.0, bevel=0.03)
    head = [(fx - 0.2, SQ + y, z) for z, y in E.arch_points(zm - 1.5, zm + 1.5, 2.8, 4.6, 12) if y >= 3.0]
    mb.face("trim", ([(fx - 0.2, SQ + 3.15, zm - 1.5)] + head + [(fx - 0.2, SQ + 3.15, zm + 1.5)])[::-1])
    for h, w, dy in ((1.0, 0.13, 0.0), (0.13, 0.66, 0.14)):
        mb.box("gold", (fx - 0.16, SQ + 3.80 + dy, zm), 0.07, h, w, bevel=0.015)
    E.moulding(mb, "stone", [(fx - 0.19, SQ + 3.86 + 0.36 * math.sin(a * PI / 6), zm + 0.36 * math.cos(a * PI / 6))
                             for a in range(13)], (1, 0, 0), 0.07, 0.05)
    for sg in (-1, 1):
        E.lantern(mb, fx + 0.62, SQ + 2.5, zm + sg * 2.75)
    for k in range(3):  # the orders of the arch, each larger and less proud than the last
        w, head, proud = 1.6 + 0.34 * k, 4.75 + 0.36 * k, 0.42 - 0.12 * k
        pts = [(fx + 0.35, SQ, zm - w)] + [(fx + 0.35, SQ + y, z) for z, y in
                                          E.arch_points(zm - w, zm + w, 4.6 - 1.8 + 0.1 * k, head, 16)] \
            + [(fx + 0.35, SQ, zm + w)]
        E.moulding(mb, "trim", pts, (1, 0, 0), 0.26, proud)
    # the rose
    cy, r = SQ + 7.7, 1.55

    def ring(rad, off, n=24):
        return [(fx + off, cy + rad * math.sin(2 * PI * i / n), zm + rad * math.cos(2 * PI * i / n)) for i in range(n + 1)]

    disc = ring(r, 0.37)[:-1]
    mb.face("glass", [(p[0], p[1], p[2]) for p in disc][::-1])
    for rad, w, proud in ((r + 0.1, 0.28, 0.2), (r * 0.42, 0.1, 0.1)):
        E.moulding(mb, "trim", ring(rad, 0.36), (1, 0, 0), w, proud)
    for i in range(10):
        a = 2 * PI * i / 10
        E.beam(mb, "trim", (fx + 0.43, cy + r * 0.42 * math.sin(a), zm + r * 0.42 * math.cos(a)),
               (fx + 0.43, cy + r * math.sin(a), zm + r * math.cos(a)), 0.055)
    for y in (6.0, eave):
        mb.box("trim", (fx + 0.45, SQ + y, zm), 0.3, 0.22, z1 - z0, bevel=0.05)
    for z in (z0, z1):
        for y0, h, s in ((0.0, 6.0, 1.5), (6.0, 4.6, 1.2), (10.6, 2.2, 0.9)):
            mb.box("stone", (fx + 0.15, SQ + y0 + h / 2, z), s, h, s, bevel=0.06)
            mb.box("trim", (fx + 0.15, SQ + y0 + h, z), s + 0.22, 0.22, s + 0.22, bevel=0.05)
        mb.lathe("slate", (fx + 0.15, SQ + 12.9, z), [(0.72, 0.0), (0.0, 3.0)], seg=4, smooth=False, phase=PI / 4)
        P.block(fx + 0.15, z, 1.6, 1.6, SQ, 3.0)
    P.block(fx, zm - 2.8, 0.8, 2.4, SQ, 3.0)
    P.block(fx, zm + 2.8, 0.8, 2.4, SQ, 3.0)
    P.block(fx - 0.3, zm, 0.3, 3.2, SQ, 3.0)
    mb.box("iron", (fx, SQ + eave + gable + 0.55, zm), 0.09, 1.1, 0.09)
    mb.box("iron", (fx, SQ + eave + gable + 0.75, zm), 0.09, 0.09, 0.6)
    for i in range(2):
        mb.box("stone", (fx + 0.9 - 0.1 * i, SQ + 0.035 + 0.02 * i, zm), 1.3 - 0.4 * i, 0.03, 4.4 - 0.5 * i, bevel=0.008)


def lanes(P, mb):
    """A narrow lane between two jettied houses, with washing across it and the arched way to the Keep road."""
    for z, yaw, roof, seed in ((-4.75, 0.0, "roof", 3), (1.95, PI, "slate", 12)):
        mb.push((14.2, SQ, z), yaw)
        C.house(mb, 5.8, 3.0, 2, False, roof, random.Random(seed))
        mb.pop()
        P.block(14.2, z, 6.2, 3.1, SQ, 4.0)
    wash = MB("crownmarket_washing")
    P.seasonal.setdefault(("spring", "autumn", "later"), []).append(wash)
    for x, cols in ((12.9, ((0.75, 0.7, 0.6), (0.4, 0.1, 0.07), (0.2, 0.28, 0.45))),
                    (15.2, ((0.6, 0.48, 0.2), (0.75, 0.72, 0.65)))):
        E.beam(mb, "bark", (x, SQ + 3.35, -3.4), (x, SQ + 3.35, 0.6), 0.012)
        for i, col in enumerate(cols):
            z = -2.5 + 1.05 * i
            drop = 0.45 + 0.2 * (i % 2)
            top = SQ + 3.34
            T.sheet(wash, (x, top, z - 0.3), (x, top, z + 0.3), drop, col, 3 * i + x)
    gatehouse(P, mb)
    E.fingerpost(P, mb, 16.45, -2.85, (90.0,), y=SQ)
    E.barrel(mb, 11.6, SQ, -2.85)
    P.block(11.6, -2.85, 0.65, 0.65, SQ, 0.9)
    E.crate(mb, 16.5, SQ, 0.05, 0.55, 0.2)
    P.block(16.5, 0.05, 0.6, 0.6, SQ, 0.6)


def later(P):
    """Hugh's years in Crownmarket: a market cross, young trees, the creeper grown thick, a tower rising over the
    water."""
    with P.during("later"):
        mb = P.mb("later_things")
        L.market_cross(P, mb, -5.6, -14.6, SQ)
        L.thicker_creeper(P.mb("later_creeper"))
        L.new_tower(P.mb("later_tower"), -7.0, H.height(-7.0, -84.0) - 0.5, -84.0)
        for i, (x, z) in enumerate(((-2.6, -16.4), (-8.6, -15.2), (-7.0, -18.2))):
            P.put("tree_a", (x, SQ, z), 90.0 * i, scale=0.42)
            P.block(x, z, 0.3, 0.3, SQ, 1.5)


def winter(P):
    """Braziers in the square and by the doors, wood laid in along the walls, ground-floor shutters closed."""
    with P.during("winter"):
        mb = P.mb("winter_things")
        for i, (x, z) in enumerate(((-3.6, -9.4), (3.6, -19.0), (-10.0, -5.6), (9.2, 1.9))):
            env_winter.brazier(P, mb, x, z, SQ, i)
        env_winter.woodpile(P, mb, -16.4, -18.6, 17.0, SQ, 1.8)
        env_winter.woodpile(P, mb, 12.6, 2.7, 0.0, SQ, 1.3)
        env_winter.woodpile(P, mb, 17.2, 2.9, 90.0, SQ, 1.6)
        env_winter.shuttered(mb, lambda at: at[1] < SQ + 2.4 and -24.0 < at[0] < 24.0 and -24.0 < at[2] < 12.0)


def gatehouse(P, mb):
    """The town's east gate at the end of the lane: an arch with both leaves swung out, and the Keep road going
    on beyond it between field walls."""
    x = 17.4
    E.wall(P, mb, (x, -3.3), (x, 0.5), 5.0, 0.8, "stone_old", [E.Opening(0.7, 3.1, 0.0, 3.6, 1.2, None, "trim")],
           y0=SQ, face_key="trim")
    P.block(x + 0.5, -1.4, 0.4, 2.4, SQ, 3.0)
    mb.box("trim", (x, SQ + 5.08, -1.4), 1.0, 0.18, 4.0, bevel=0.04)
    for k in range(4):
        mb.box("stone_old", (x, SQ + 5.45, -3.02 + 1.08 * k), 0.8, 0.56, 0.6, bevel=0.05)
    A.hang(mb, "banner_lion", (x - 0.47, SQ + 4.95, -1.4), (0.0, 0.0, 1.0), 0.9, 1.25)
    for z in (-2.95, 0.15):
        E.lantern(mb, x - 0.6, SQ + 2.7, z)
    # the leaves stand open, away from the town
    P.moving("lane_gate_north", env_moving.door(1.22, 2.38, 1.2), (x + 0.42, SQ, -2.62), -12.0,
             closed_rotation_y_deg=-90.0, axis=[0, 1, 0])
    P.moving("lane_gate_south", env_moving.door(1.22, 2.38, 1.2), (x + 0.42, SQ, -0.18), 12.0,
             closed_rotation_y_deg=90.0, axis=[0, 1, 0])
    E.floor(mb, "dirt", x - 0.4, 48.0, -2.7, -0.1, SQ + 0.012, 3.0)
    E.floor(mb, "meadow", x + 0.5, 48.0, -5.6, -2.7, SQ + 0.008, 4.0)
    E.floor(mb, "meadow", x + 0.5, 48.0, -0.1, 2.1, SQ + 0.008, 4.0)
    for z, side in ((-2.7, -1), (-0.1, 1)):
        R.verge(mb, [(x + 0.4 + 2.0 * k, z) for k in range(16)], [(0, side)] * 16, SQ + 0.012)
    for z in (-3.6, 0.9):
        for k in range(4):
            mb.box("stone_old", (20.2 + 3.4 * k, SQ + 0.45, z), 3.1, 0.9, 0.35, bevel=0.06)
            mb.box("trim", (20.2 + 3.4 * k, SQ + 0.95, z), 3.2, 0.12, 0.45, bevel=0.03)


def river_stairs(P, mb):
    """Stone stairs down the quay face to a landing where the wherry for Heron Bridge lies."""
    q = C.QUAY_RIGHT
    low = SQ - 0.45

    def stone(x0, x1, z0, z1, top):
        mb.box("stone_old", ((x0 + x1) / 2, (top - 0.1 - 3.0) / 2, (z0 + z1) / 2), x1 - x0, top + 2.9, z1 - z0, bevel=0.03)
        mb.box("stone", ((x0 + x1) / 2, top - 0.06, (z0 + z1) / 2), x1 - x0, 0.12, z1 - z0, bevel=0.02)

    stone(6.3, 8.25, q - 2.45, q, SQ + 0.008)
    stone(8.25, 8.95, q - 2.45, q, SQ - 0.22)
    stone(8.95, 15.3, q - 2.6, q, low)
    for x, y in ((6.5, SQ), (8.1, SQ), (10.4, low), (12.8, low), (15.1, low)):
        mb.box("oak", (x, y + 0.45, q - 2.45), 0.16, 0.9, 0.16, bevel=0.03)
    for a, b in (((6.5, SQ + 0.82), (8.1, SQ + 0.82)), ((10.4, low + 0.82), (12.8, low + 0.82))):
        E.beam(mb, "iron", (a[0], a[1], q - 2.45), (b[0], b[1], q - 2.45), 0.02)
    P.walk(6.4, 8.3, q - 2.25, q + 0.9, SQ, "stair_head")
    P.walk(8.2, 9.0, q - 2.25, q, SQ - 0.22, "steps")
    P.walk(8.95, 15.2, q - 2.45, q, low, "landing")
    P.block(11.5, q - 0.1, 0.72, 0.5, low, 2.0)
    # the wherry and its gangplank
    mb.push((17.8, C.RIVER_Y, q - 1.3), 0.0)
    hull = [(-2.3, 0.45), (-1.7, -0.1), (1.6, -0.1), (2.5, 0.6), (1.5, 0.34), (-1.8, 0.34)]
    mb.extrude("planks", [hull], (0, 0, 0), (1, 0, 0), (0, 1, 0), 1.25)
    for dx in (-0.9, 0.15, 1.1):
        mb.box("oak", (dx, 0.43, 0), 0.26, 0.06, 1.15, bevel=0.015)
    E.beam(mb, "oak", (-1.6, 0.55, -0.55), (1.9, 0.62, -0.72), 0.035, caps=True)
    mb.pop()
    E.beam(mb, "planks", (15.1, low - 0.02, q - 1.3), (16.3, C.RIVER_Y + 0.42, q - 1.3), 0.05, caps=True)
    E.fingerpost(P, mb, 14.6, q - 2.0, (180.0,), y=low)


def watermill(P, mb):
    """The town mill at the upper quay, half over the river on stone piers, its wheel in the stream."""
    q = C.QUAY_LEFT
    cx, z0, z1 = -16.3, q - 4.2, q + 3.0
    zm = (z0 + z1) / 2
    for z in (z0 + 0.4, q - 1.9):
        for x in (cx - 1.7, cx + 1.7):
            mb.box("stone_old", (x, -2.1, z), 0.6, 1.8, 0.7, bevel=0.06)
    mb.box("oak", (cx, SQ - 0.06, (z0 + q) / 2), 4.0, 0.16, q - z0, bevel=0.03)
    mb.push((cx, SQ, zm), 0.0)
    mb.box("stone_old", (0, 1.3, 0), 3.9, 2.6, z1 - z0 - 0.1, bevel=0.04)
    mb.box("plaster", (0, 3.55, 0), 4.0, 1.9, z1 - z0, tint=(0.95, 0.88, 0.76))
    for turn, width, depth, holes in ((0.0, 4.1, z1 - z0 + 0.1, (1,)), (PI / 2, z1 - z0 + 0.1, 4.1, (2, 5)),
                                      (-PI / 2, z1 - z0 + 0.1, 4.1, (2, 5))):
        mb.push((0, 0, 0), turn)
        C.framed_wall(mb, width, 2.6, 1.9, depth / 2 - 0.02, holes)
        mb.pop()
    C.pitched_roof(mb, 4.0, z1 - z0, 4.5, 2.3, "roof")
    mb.pop()
    P.block(cx, q + 1.5, 4.1, 3.1, SQ, 3.0)
    E.plank_door(mb, cx + 2.0, SQ, q + 1.4, 1.2, 2.2, yaw=PI / 2)
    mb.box("oak", (cx + 2.03, SQ + 2.32, q + 1.4), 0.2, 0.18, 1.55, bevel=0.03)
    # the wheel: two rims, floats between them, on an axle from the wall to a pier
    wx, wy, wz, r = cx + 2.9, -0.55, q - 2.0, 2.0

    def wheel(part):
        # painted boards, not photographs of them: a part with a file of its own would carry the pictures twice
        wet = (0.105, 0.075, 0.045)
        part.tints["board"] = wet
        for dx in (-0.4, 0.4):
            E.wheel(part, dx, 0.0, 0.0, r, PI / 2, 8, key="board")
        for i in range(20):
            a = 2 * PI * i / 20
            k = 0.85 + 0.3 * ((i * 7) % 5) / 4
            part.box("board", (0.0, r * math.sin(a), r * math.cos(a)), 0.95, 0.05, 0.42, rx=-a, tint=tuple(c * k for c in wet))
        E.beam(part, "board", (-0.9, 0.0, 0.0), (0.75, 0.0, 0.0), 0.13, caps=True)

    P.moving("mill_wheel", wheel, (wx, wy, wz), axis=[1, 0, 0])
    mb.box("stone_old", (wx + 0.75, -1.7, wz), 0.45, 2.4, 0.6, bevel=0.06)
    # millstones and sacks in the yard
    for x, z, lean in ((-13.9, q + 0.55, 0.0), (-13.4, q + 0.55, 0.0)):
        mb.lathe("stone_old", (x, SQ, z), [(0.62, 0.0), (0.62, 0.22), (0.12, 0.24), (0.1, 0.0)], seg=18)
        break
    P.block_round(-13.9, q + 0.55, 0.65, SQ, 0.9)
    for i, (dx, dz) in enumerate(((0.0, 0.0), (0.5, 0.12), (0.22, 0.42), (-0.05, 0.85))):
        E.sack(mb, -13.95 + dx, SQ, q + 2.4 + dz, 0.95)
    P.block(-13.7, q + 2.8, 1.1, 1.3, SQ, 0.8)


def build(P):
    guildhall(P, P.mb("guildhall"))
    cathedral_front(P, P.mb("cathedral_front"))
    lanes(P, P.mb("lanes"))
    mb = P.mb("river_stairs")
    river_stairs(P, mb)
    watermill(P, P.mb("watermill"))

    E.fingerpost(P, mb, -12.0, -13.7, (180.0,), y=SQ)  # the way down to the mill

    low = SQ - 0.45
    P.exit("CouncilChamber", (-13.3, SQ, 1.6), 1.2)
    P.exit("Keep", (16.0, SQ, -1.4), 1.2)
    P.exit("Crossing", (13.7, low, -21.75), 1.2)

    B = (0.85, -0.55)  # where Ysabel stands
    P.spot("Arcade", (-2.4, 0.0, 0.6, *B),
           [(-2.2, 0.0, 2.2, *B), (-4.6, 0.0, 1.4, *B), (-4.8, 0.0, -1.2, *B), (-5.8, 0.0, -3.4, 4.0, -12.0),
            (-0.6, 0.0, 2.6, *B), (2.2, 0.0, 2.8, *B)])
    M = (2.5, -9.5)
    P.spot("Market", (1.4, SQ, -8.6, 5.5, -13.0),
           [(3.0, SQ, -10.2, *M), (0.2, SQ, -7.4, *M), (4.8, SQ, -9.4, *M), (6.6, SQ, -10.2, *M),
            (1.6, SQ, -11.0, *M), (7.2, SQ, -7.8, *M)])
    G = (-13.3, -1.8)
    P.spot("Guildhall", (-13.3, SQ, -2.0, -13.3, 3.0),
           [(-14.6, SQ, -3.7, *G), (-12.2, SQ, -3.4, *G), (-11.4, SQ, -2.4, *G), (-13.3, SQ, -4.3, *G),
            (-12.2, SQ, -6.6, -13.3, -3.0), (-14.6, SQ, -6.8, -13.3, -3.0)])
    K = (-17.4, -12.4)
    P.spot("Cathedral", (-12.6, SQ, -10.9, *K),
           [(-14.6, SQ, -12.4, -12.6, -11.0), (-13.6, SQ, -10.2, -15.0, -12.0), (-14.9, SQ, -10.4, -13.4, -10.4),
            (-12.4, SQ, -13.0, *K), (-12.2, SQ, -9.9, *K), (-15.8, SQ, -12.6, -12.0, -11.0)])
    S_ = (12.0, -21.6)
    P.spot("RiverStairs", (10.0, low, -21.7, 17.0, -21.8),
           [(10.4, low, -22.2, *S_), (9.4, low, -21.0, *S_), (7.6, SQ, -21.6, *S_), (7.2, SQ, -18.6, *S_),
            (9.0, SQ, -18.4, *S_), (11.0, SQ, -18.4, *S_)])
    L = (12.6, -1.4)
    P.spot("Lanes", (12.3, SQ, -1.4, 17.4, -1.4),
           [(12.6, SQ, -2.5, *L), (12.7, SQ, -0.3, *L), (10.8, SQ, -1.4, *L), (10.2, SQ, -5.4, *L),
            (10.0, SQ, 1.4, *L), (11.2, SQ, -0.1, *L)])
    W = (-12.0, -24.0)
    P.spot("Mill", (-10.4, SQ, -23.4, -16.3, -26.0),  # with the wheel in view beside the miller
           [(-13.0, SQ, -24.2, *W), (-7.2, SQ, -25.0, *W), (-13.6, SQ, -22.0, *W), (-5.0, SQ, -23.5, *W),
            (-5.2, SQ, -24.7, *W), (-6.2, SQ, -23.3, *W)])
