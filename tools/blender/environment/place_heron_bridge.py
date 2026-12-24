"""Heron Bridge at street level: six arches over the river with the twin-towered gate at the far end, the
tollhouse and its bar at the near end, the ferry with its rope downstream, and the bridge people's cottages
upstream. One pier and the arches beside it are newly repaired in pale stone, still shored with timber."""
import math
import random

from env_common import MB, add, sub, mul, norm, cross
import env_place as E
import env_things as T
import env_city as C
import env_winter as W
import env_later as L
import env_hill as H
import env_country as R

SKY = "open"
WATER = -4.2
SPAN0, SPAN1 = 0.0, -44.0
HALF = 3.1        # half width between parapet centres
BAYS = 6
PIER = 1.6
NEW_PIER = 2      # counted from the near bank
LANDING = -3.6
MOSSY_PIER = (0.66, 0.67, 0.55)


def stone_wet(mb, k=1.0):
    mb.shade = lambda p, n: k * (0.5 + 0.5 * min(1.0, max(0.0, (p[1] - WATER) / 1.6))) * (0.82 if n[1] < -0.3 else 1.0)


def arches(P, mb):
    """The bridge's piers and arch rings. The repaired ones are built twice: fresh and shored while Edric lives,
    weathered and grown with creeper in Hugh's time."""
    with P.during("spring", "autumn", "winter"):
        fresh_work = P.mb("pier_new")
    with P.during("later"):
        old_work = P.mb("pier_old")
    pitch = (SPAN0 - SPAN1) / BAYS
    r = (pitch - PIER) / 2
    spring = -0.55 - r
    for i in range(BAYS):
        a = pitch * i
        xm = a + pitch / 2
        curve = [(xm - r * math.cos(math.pi * k / 14), spring + r * math.sin(math.pi * k / 14)) for k in range(15)]
        outline = [(a, -5.6), (a + PIER / 2, -5.6)] + curve + [(a + pitch - PIER / 2, -5.6), (a + pitch, -5.6),
                                                               (a + pitch, 0.0), (a, 0.0)]
        repaired = i in (NEW_PIER - 1, NEW_PIER)
        stone_wet(mb)
        mb.extrude("stone_old", [outline], (0, 0, SPAN0), (0, 0, -1), (0, 1, 0), 2 * HALF + 0.3)
        for face in (-1, 1):
            x = face * (HALF + 0.19)
            for k in range(17):
                t = math.pi * (k + 0.5) / 17
                fresh = repaired and ((i == NEW_PIER - 1 and k > 7) or (i == NEW_PIER and k < 9))
                tint = (1.0, 1.0, 0.96) if fresh else ((0.80, 0.77, 0.70) if k % 2 else (0.64, 0.62, 0.57))
                for to, colour in (((fresh_work, tint), (old_work, L.MOSSY)) if fresh else ((mb, tint),)):
                    to.box("trim", (x, spring + (r + 0.23) * math.sin(t), SPAN0 - xm + (r + 0.23) * math.cos(t)), 0.2,
                           math.pi * (r + 0.3) / 17 - 0.035, 0.46, rx=-t, tint=colour)
    for i in range(1, BAYS):
        z = SPAN0 - pitch * i
        new = i == NEW_PIER
        works = (((fresh_work, "trim", (1.0, 0.99, 0.94)), (old_work, "trim", MOSSY_PIER)) if new
                 else ((mb, "stone_old", (0.92, 0.9, 0.86)),))
        for (to, key, tint), face in ((w, f) for w in works for f in (-1, 1)):
            stone_wet(to)
            xf, tip = face * (HALF + 0.12), face * (HALF + 1.9)
            bot, top = -5.6, -1.7
            a, b, c = (xf, bot, z - PIER / 2), (xf, bot, z + PIER / 2), (tip, bot, z)
            a2, b2, c2 = (xf, top, z - PIER / 2), (xf, top, z + PIER / 2), (tip, top, z)
            for q in ([a, a2, c2, c], [c, c2, b2, b]):
                to.face(key, q if face > 0 else q[::-1], tint=tint)
            cap = (xf, top + 1.0, z)
            for tri in ([a2, cap, c2], [c2, cap, b2]):
                to.face("trim", tri if face > 0 else tri[::-1], tint=tint)
            to.box(key, (face * (HALF + 0.3), -0.75, z), 0.4, 1.7, 0.75, bevel=0.06, tint=tint)
        if new:
            # fresh blocks, iron cramps and the timber shoring still standing round the pier; all of it but the
            # shoring stays, and greys
            for to, shades in ((fresh_work, ((1.0, 1.0, 0.96), (0.9, 0.88, 0.82))),
                               (old_work, (L.MOSSY, (0.56, 0.57, 0.48)))):
                stone_wet(to)
                for face in (-1, 1):
                    for k in range(5):
                        y = -4.0 + 0.5 * k
                        for j in (-1, 1):
                            to.box("trim", (face * (HALF + 0.23), y, z + j * 0.4 + 0.15 * (k % 2)), 0.2, 0.44, 0.72,
                                   bevel=0.04, tint=shades[0 if (k + j) % 2 else 1])
                        to.box("iron", (face * (HALF + 0.34), y + 0.25, z + 0.15 * (k % 2)), 0.02, 0.05, 0.3)
                to.shade = None
            for face in (-1, 1):
                L.ivy(old_work, [(face * (HALF + 0.4), -4.6, z - 0.6), (face * (HALF + 0.36), -2.6, z + 0.2),
                                 (face * (HALF + 0.34), -0.6, z - 0.3), (face * (HALF + 0.3), 0.6, z + 0.5)],
                      (face, 0.2, 0.0), 0.3)
            to = fresh_work
            x = HALF + 2.3
            for dz in (-1.25, 1.25):
                E.beam(to, "planks", (x, -5.4, z + dz), (x, 0.9, z + dz), 0.1, caps=True)
                E.beam(to, "planks", (x, -3.9, z + dz), (HALF + 0.3, -0.6, z + dz * 0.6), 0.09)
                for y in (-2.6, -0.4):
                    E.beam(to, "planks", (x, y, z + dz), (HALF + 0.1, y, z + dz), 0.08)
            for y in (-2.6, -0.4):
                E.beam(to, "planks", (x, y, z - 1.25), (x, y, z + 1.25), 0.08)
            E.beam(to, "planks", (x, -2.6, z - 1.25), (x, -0.4, z + 1.25), 0.06)
            to.box("planks", (x - 0.45, -2.48, z), 0.8, 0.08, 2.6, bevel=0.015)
            for k in range(3):
                to.box("trim", (x - 0.45, -2.26, z - 0.7 + 0.55 * k), 0.5, 0.34, 0.45, ry=0.2 * k, bevel=0.04,
                       tint=(1.0, 0.98, 0.92))
            E.barrel(to, x - 0.4, -2.44, z + 0.95, 0.2, 0.45)
    mb.shade = None


def deck(P, mb):
    E.floor(mb, "cobble", -HALF, HALF, SPAN1, SPAN0, 0.005, 1.6, tint=(1.0, 0.96, 0.9))
    pitch = (SPAN0 - SPAN1) / BAYS
    with P.during("spring", "autumn", "winter"):
        pale = P.mb("parapet_new")
    with P.during("later"):
        grey = P.mb("parapet_old")
    for face in (-1, 1):
        x = face * HALF
        mb.box("trim", (face * (HALF + 0.22), -0.08, (SPAN0 + SPAN1) / 2), 0.24, 0.22, SPAN0 - SPAN1, bevel=0.04)
        z = SPAN0
        k = 0
        while z > SPAN1 + 0.1:
            z1 = max(SPAN1, z - 2.2)
            works = (((pale, (1.0, 0.98, 0.93)), (grey, L.MOSSY)) if (NEW_PIER - 0.7) * pitch < -z < (NEW_PIER + 0.7) * pitch
                     else ((mb, None),))
            for to, tint in works:
                to.box("stone", (x, 0.46, (z + z1) / 2), 0.34, 0.94, z - z1 - 0.02, bevel=0.03, tint=tint)
                to.box("trim", (x, 0.99, (z + z1) / 2), 0.48, 0.14, z - z1 - 0.02, bevel=0.045, tint=tint)
            z = z1
            k += 1
        for i in range(BAYS + 1):
            z = SPAN0 - pitch * i
            mb.box("stone", (x, 0.62, z), 0.6, 1.26, 0.6, bevel=0.07)
            mb.lathe("trim", (x, 1.25, z), [(0.34, 0.0), (0.2, 0.14), (0.06, 0.2), (0.1, 0.3), (0.0, 0.4)], seg=8)
        P.block(x, (SPAN0 + SPAN1) / 2, 0.45, SPAN0 - SPAN1, 0.0, 1.1)
    for i in (1, 3, 5):
        for face in (-1, 1):
            E.lantern(mb, face * (HALF - 0.02), 1.5, SPAN0 - pitch * i)
            E.beam(mb, "iron", (face * HALF, 1.2, SPAN0 - pitch * i), (face * HALF, 2.02, SPAN0 - pitch * i), 0.02)
    P.walk(-HALF, HALF, SPAN1 - 0.1, SPAN0 + 0.1, 0.0, "bridge")


def gate(P, mb):
    """The far gate: two round towers with tall red roofs and a passage between them under a chamber."""
    z = SPAN1 - 1.6
    mb.shade = lambda p, n: 0.72 + 0.28 * min(1.0, max(0.0, (p[1] - WATER) / 8.0))
    for sg in (-1, 1):
        x = sg * 4.3
        mb.lathe("stone", (x, WATER - 1.4, z), [(2.75, 0.0), (2.35, 4.0), (2.3, 15.4), (2.6, 16.0), (2.6, 16.5)],
                 seg=14, cap=False)
        mb.lathe("trim", (x, 5.2, z), [(2.36, 0.0), (2.52, 0.12), (2.36, 0.3)], seg=14, cap=False)
        mb.lathe("roof", (x, 10.6, z), [(2.95, 0.0), (1.55, 2.2), (0.55, 4.6), (0.0, 5.9)], seg=14, cap=False,
                 smooth=False)
        mb.lathe("gold", (x, 16.4, z), [(0.12, 0.0), (0.2, 0.2), (0.05, 0.45), (0.0, 0.7)], seg=8)
        E.beam(mb, "iron", (x, 16.9, z), (x, 18.9, z), 0.06)
        T.streamer(mb, (x, 18.9, z), (x, 17.8, z), 2.2, (0.99, 0.12), (0.03, 0.055, 0.16), 0.5)
        for y, a in ((2.0, 0.55), (7.4, 0.55), (7.4, -0.5)):
            mb.push((x, 0, z), -sg * a)
            mb.box("window", (0, y, 2.33), 0.42, 1.1, 0.12)
            mb.box("trim", (0, y - 0.66, 2.36), 0.62, 0.16, 0.22, bevel=0.03)
            mb.box("trim", (0, y + 0.66, 2.36), 0.62, 0.16, 0.22, bevel=0.03)
            mb.pop()
        P.block_round(x, z, 2.35, 0.0, 6.0)
    arch = E.arch_points(2.4 - 1.9, 2.4 + 1.9, 2.9, 4.6)
    outline = [(0.0, 0.0)] + [(0.5, 0.0)] + arch + [(4.3, 0.0), (4.8, 0.0), (4.8, 8.4), (0.0, 8.4)]
    mb.extrude("stone", [outline], (-2.4, 0, z), (1, 0, 0), (0, 1, 0), 2.4, side_key="trim")
    E.moulding(mb, "trim", [(-2.4 + s, y, z + 1.21) for s, y in [(0.5, 0.0)] + arch + [(4.3, 0.0)]], (0, 0, 1), 0.34,
               0.12)
    for i in range(7):
        x = -1.65 + 0.55 * i
        E.beam(mb, "iron", (x, 3.25, z + 0.5), (x, 4.5, z + 0.5), 0.045)
        mb.lathe("iron", (x, 3.05, z + 0.5), [(0.0, 0.0), (0.06, 0.2)], seg=4, smooth=False, cap=False)
    E.beam(mb, "iron", (-1.8, 3.6, z + 0.5), (1.8, 3.6, z + 0.5), 0.04)
    for x in (-1.3, 0.0, 1.3):
        mb.box("window", (x, 6.4, z + 1.23), 0.6, 1.2, 0.05)
        mb.box("trim", (x, 5.7, z + 1.26), 0.84, 0.14, 0.2, bevel=0.03)
    E.gable_building(P, mb, 0, z, 2.4, 4.9, 8.4, 2.4, "roof", 1, "plaster", 0.3)
    mb.shade = None
    from env_arcade import hang
    for sg in (-1, 1):
        hang(mb, "banner_heron", (sg * 3.3, 6.6, z + 2.62), (1, 0, 0), 1.3, 3.2, point=0.36, back=0.45, wave_scale=0.6)


def tollhouse(P, mb):
    """A timber booth at the bridge head: counter and open shutter to the road, door on the landward side."""
    x0, x1, z0, z1 = -7.4, -3.9, 0.9, 4.6
    H_ = 2.7
    E.floor(mb, "planks", x0, x1, z0, z1, 0.02, 1.0)
    front = [E.Opening(0.55, 2.95, 1.05, 2.25, frame="oak")]
    E.wall(P, mb, (x1, z1), (x1, z0), H_, 0.2, "plaster", front, collide=False, face_key="oak")
    E.wall(P, mb, (x0, z0), (x0, z1), H_, 0.2, "plaster", [E.Opening(1.4, 2.3, 1.2, 2.0, fill="lattice", frame="oak")],
           face_key="oak")
    E.wall(P, mb, (x1, z0), (x0, z0), H_, 0.2, "plaster", face_key="oak")
    E.wall(P, mb, (x0, z1), (x1, z1), H_, 0.2, "plaster", [E.Opening(1.55, 2.75, 0.0, 2.15, frame="oak")],
           face_key="oak")
    P.block((x1 + x1) / 2, (z0 + z1) / 2, 0.55, z1 - z0, 0.0, 1.1)
    for x in (x0, x1):
        for z in (z0, z1):
            mb.box("oak", (x, H_ / 2, z), 0.24, H_, 0.24, bevel=0.03)
    for x, z, ln, yaw in ((x1, (z0 + z1) / 2, z1 - z0, math.pi / 2), (x0, (z0 + z1) / 2, z1 - z0, math.pi / 2),
                          ((x0 + x1) / 2, z0, x1 - x0, 0), ((x0 + x1) / 2, z1, x1 - x0, 0)):
        mb.box("oak", (x, H_ - 0.08, z), ln, 0.16, 0.28, ry=yaw, bevel=0.02)
    # counter, propped shutter and what lies on the counter
    zm = (z0 + z1) / 2
    mb.box("oak", (x1 + 0.22, 1.02, zm), 0.55, 0.09, 2.55, bevel=0.02)
    for z in (zm - 1.0, zm + 1.0):
        E.beam(mb, "oak", (x1 + 0.1, 0.55, z), (x1 + 0.42, 0.98, z), 0.035)
    mb.box("planks", (x1 + 0.55, 2.55, zm), 1.0, 0.07, 2.5, rz=-0.32, bevel=0.015)
    for z in (zm - 1.2, zm + 1.2):
        E.beam(mb, "iron", (x1 + 0.1, 2.0, z), (x1 + 0.9, 2.42, z), 0.012)
    for i, (dx, dz, n) in enumerate(((0.3, -0.5, 6), (0.22, -0.38, 3), (0.34, -0.3, 4))):
        mb.lathe("gold", (x1 + dx, 1.066, zm + dz), [(0.035, 0.0), (0.035, 0.008 * n)], seg=10)
    mb.box("paint", (x1 + 0.2, 1.085, zm + 0.35), 0.34, 0.04, 0.46, tint=(0.86, 0.78, 0.58), bevel=0.008)
    mb.box("paint", (x1 + 0.2, 1.11, zm + 0.35), 0.005, 0.006, 0.46, tint=(0.3, 0.2, 0.12))
    E.lantern(mb, x1 + 0.45, 2.0, z1 - 0.15)
    E.shelves(mb, (x0 + x1) / 2 - 0.3, 0.0, z0 + 0.32, 0.0, 1.6, 1.9, seed=11)
    P.block((x0 + x1) / 2 - 0.3, z0 + 0.32, 1.7, 0.45)
    mb.box("iron", (x0 + 0.45, 0.25, z0 + 0.45), 0.55, 0.45, 0.4, bevel=0.03)
    mb.push(((x0 + x1) / 2, 0, zm))
    E.pitched_roof(mb, x1 - x0, z1 - z0, H_, 1.9, "roof", over=0.45)
    mb.pop()
    E.plank_door(mb, x0 + 2.15 + 0.55, 0.02, z1 + 0.55, 1.1, 2.1, yaw=math.radians(100))
    P.walk(x0, x1, z0, z1, 0.02, "tollhouse")
    # the toll board on its post, and the bar raised beside the road
    mb.box("oak", (-3.55, 1.2, 0.45), 0.14, 2.4, 0.14, bevel=0.02)
    mb.box("planks", (-3.55, 1.95, 0.55), 0.85, 0.7, 0.06, bevel=0.015)
    for i in range(5):
        mb.box("paint", (-3.55, 2.18 - 0.11 * i, 0.584), 0.62 - 0.07 * (i % 3), 0.035, 0.004, tint=(0.12, 0.08, 0.05))
    P.block(-3.55, 0.5, 0.2, 0.3)
    mb.box("oak", (3.45, 0.65, 0.5), 0.24, 1.3, 0.24, bevel=0.03)
    ang = math.radians(68)
    for k in range(8):
        t0, t1 = k * 0.55 - 0.7, (k + 1) * 0.55 - 0.7
        a = (3.45 - math.cos(ang) * t0, 1.15 + math.sin(ang) * t0, 0.66)
        b = (3.45 - math.cos(ang) * t1, 1.15 + math.sin(ang) * t1, 0.66)
        E.beam(mb, "paint", a, b, 0.055, caps=True, tint=(0.62, 0.08, 0.05) if k % 2 else (0.9, 0.86, 0.74))
    mb.box("iron", (3.45 + 0.35, 0.5, 0.66), 0.32, 0.32, 0.28, bevel=0.06)
    P.block(3.5, 0.55, 0.5, 0.4)


def river_banks(P, mb):
    E.floor(mb, "water", -170.0, 170.0, SPAN1, SPAN0, WATER, 40.0)
    mb.shade = lambda p, n: 0.55 + 0.45 * min(1.0, max(0.0, (p[1] - WATER) / 1.2))
    for z, face in ((SPAN0, -1), (SPAN1, 1)):
        for x0, x1 in ((-35.5, -HALF - 0.1), (HALF + 0.1, 35.5)):
            mb.box("stone_old", ((x0 + x1) / 2, -3.0, z - face * 0.45), x1 - x0, 6.0, 0.9, skip=("y-",))
            mb.box("trim", ((x0 + x1) / 2, -0.07, z - face * 0.3), x1 - x0, 0.16, 0.66, bevel=0.03)
    mb.shade = None
    E.shade_ground(mb, 0.72, 1.0, 0.23)
    for x0, x1 in ((-34.0, -170.0), (34.0, 170.0)):
        E.banks(mb, SPAN0, 5.0, WATER, x0, x1, -1)
        E.banks(mb, SPAN1, 5.0, WATER, x0, x1, 1)
    E.floor(mb, "meadow", -34.0, -HALF, 0.15, 60.0, -0.005, 3.0)
    E.floor(mb, "meadow", -170.0, -34.0, 3.0, 60.0, -0.005, 6.0)
    E.floor(mb, "meadow", 34.0, 170.0, 3.0, 60.0, -0.005, 6.0)
    E.floor(mb, "meadow", HALF, 34.0, 0.15, 60.0, -0.005, 3.0)
    E.floor(mb, "meadow", -34.0, -HALF, -130.0, SPAN1 - 0.15, -0.005, 5.0)
    E.floor(mb, "meadow", -170.0, -34.0, -130.0, SPAN1 - 3.0, -0.005, 8.0)
    E.floor(mb, "meadow", 34.0, 170.0, -130.0, SPAN1 - 3.0, -0.005, 8.0)
    E.floor(mb, "meadow", HALF, 34.0, -130.0, SPAN1 - 0.15, -0.005, 5.0)
    # the road: up to the bridge, along the quay to the landing and into the cottages
    E.floor(mb, "cobble", -HALF, HALF, 0.0, 9.0, 0.004, 1.5)
    E.floor(mb, "dirt", -HALF, HALF, 9.0, 40.0, 0.004, 2.0)
    E.floor(mb, "dirt", HALF, 12.0, 0.6, 3.4, 0.008, 1.5)
    E.floor(mb, "dirt", -21.0, -HALF, 6.4, 9.4, 0.006, 1.5)
    E.floor(mb, "dirt", -16.0, -11.0, 9.4, 15.0, 0.006, 1.5)
    E.floor(mb, "dirt", -HALF, HALF, -130.0, SPAN1, 0.004, 3.0)
    for x, side in ((-HALF, -1), (HALF, 1)):
        for z0, z1 in ((15.0 if side < 0 else 9.0, 40.0), (-130.0, SPAN1 - 0.2)):
            zs = [z0 + (z1 - z0) * k / 30 for k in range(31)]
            R.verge(mb, [(x, z) for z in zs], [(side, 0)] * 31, 0.004)
    R.verge_round(mb, -21.0, -HALF, 6.4, 9.4, 0.005)
    # the landing's bare ground runs out into the grass, and the paving's edge is trodden earth
    R.verge(mb, [(12.0, 0.6 + 0.7 * k) for k in range(5)], [(1, 0)] * 5, 0.006, 1.0)
    R.verge(mb, [(HALF + (12.0 - HALF) * k / 8, 3.4) for k in range(9)], [(0, 1)] * 9, 0.006, 1.0)
    R.verge(mb, [(-HALF, 0.3 + 0.76 * k) for k in range(9)], [(-1, 0)] * 9, 0.004, 0.5)
    R.verge(mb, [(HALF, 3.4 + 0.7 * k) for k in range(9)], [(1, 0)] * 9, 0.004, 0.5)
    R.verge_round(mb, -16.0, -11.0, 9.4, 15.0, 0.005)
    mb.shade = None
    P.walk(-HALF - 0.05, HALF + 0.05, 0.0, 20.0, 0.0, "road")
    P.walk(-26.0, -HALF, 0.55, 20.0, 0.0, "bank")
    P.walk(HALF, 18.0, 0.55, 16.0, 0.0, "bank")
    P.walk(-1.9, 1.9, SPAN1 - 5.0, SPAN1, 0.0, "gate")
    # posts along the quay where one could walk off
    for x in [-24.0 + 2.4 * i for i in range(9)] + [HALF + 1.4, HALF + 3.8] + [13.2, 15.6, 18.0]:
        if x < -HALF - 0.5 or x > HALF + 0.5:
            mb.box("stone_old", (x, 0.3, 0.35), 0.24, 0.62, 0.24, bevel=0.06)
            P.block(x, 0.35, 0.24, 0.24, 0.0, 0.6)


def ferry(mb):
    """The flat ferry, about the middle of its deck at the stage's level. Its mast is there to be seen from the road."""
    mb.lathe("oak", (-1.95, -0.05, -1.25), [(0.075, 0.0), (0.05, 4.9)], seg=8)
    mb.lathe("gold", (-1.95, 4.8, -1.25), [(0.0, 0.0), (0.08, 0.07), (0.0, 0.16)], seg=8)
    T.streamer(mb, (-1.95, 4.7, -1.25), (-1.95, 3.9, -1.25), 1.5, (0.98, 0.2), (0.03, 0.055, 0.16), 0.0)
    mb.box("planks", (0.0, -0.09, 0.0), 4.4, 0.16, 2.9, bevel=0.02)
    hull = [(0.0, -0.1), (0.5, -0.55), (3.9, -0.55), (4.4, -0.1)]
    mb.extrude("oak", [hull], (-2.2, -0.06, 0.0), (1, 0, 0), (0, 1, 0), 2.7)
    for pz in (-1.4, 1.4):
        for px in (-1.95, -0.7, 0.7, 1.95):
            mb.box("oak", (px, 0.45, pz), 0.11, 0.95, 0.11, bevel=0.02)
        for y in (0.55, 0.9):
            E.beam(mb, "planks", (-2.0, y, pz), (2.0, y, pz), 0.04)
    for pz in (1.4, -1.4):  # the blocks the rope runs through
        mb.box("oak", (1.2, 1.05, pz), 0.2, 0.24, 0.14, bevel=0.04)


def ferry_way(P, mb, x):
    """What leads the eye down to the ferry: a rail along the quay with one gap, a lantern on each side of the
    gap, flagstones worn pale from the road to the head of the stair, boat signs, and a mast at the landing that
    stands up above the quay."""
    west, east = x - 0.3, x + 1.45
    for a, b in ((HALF + 0.35, west), (east, 18.0)):
        n = max(1, int((b - a) / 1.45 + 0.5))
        for i in range(n + 1):
            px = a + (b - a) * i / n
            mb.box("oak", (px, 0.52, 0.34), 0.13, 1.04, 0.13, bevel=0.025)
        for y in (0.58, 0.96):
            mb.box("oak", ((a + b) / 2, y, 0.34), b - a, 0.09, 0.07, bevel=0.015)
        P.block((a + b) / 2, 0.34, b - a, 0.16, 0.0, 1.1)
    for px in (west, east):
        mb.box("oak", (px, 1.4, 0.36), 0.2, 2.8, 0.2, bevel=0.04)
        mb.box("oak", (px, 2.86, 0.36), 0.3, 0.1, 0.3, bevel=0.03)
        E.lantern(mb, px, 3.04, 0.36)
        mb.lathe("iron", (px, 3.26, 0.36), [(0.19, 0.0), (0.0, 0.16)], seg=4, smooth=False, phase=math.pi / 4)
        mb.box("paint", (px, 0.3, 0.36), 0.23, 0.5, 0.23, tint=(0.82, 0.78, 0.68))
        P.block(px, 0.36, 0.24, 0.24, 0.0, 1.5)
    # the boat on a board: one at the gap, one where the quay leaves the road
    E.beam(mb, "iron", (east, 2.55, 0.36), (east + 0.95, 2.55, 0.36), 0.025, caps=True)
    E.beam(mb, "iron", (east, 2.1, 0.36), (east + 0.55, 2.55, 0.36), 0.015)
    R.sign_board(mb, (east + 0.56, 2.1, 0.36), (0.0, 1.0), "ferry", 0.68, 0.68)
    post = (HALF + 0.75, 1.0)
    mb.box("oak", (post[0], 1.2, post[1]), 0.14, 2.4, 0.14, bevel=0.03)
    R.sign_board(mb, (post[0], 2.2, post[1] + 0.02), (-0.75, 0.66), "ferry", 0.9, 0.9, 0.16)
    mb.push((post[0] + 0.12, 1.58, post[1] - 0.04), math.atan2(0.34, x - post[0]))
    mb.box("planks", (0.34, 0.0, 0.0), 0.68, 0.16, 0.05)
    mb.extrude("planks", [[(0.68, -0.14), (0.92, 0.0), (0.68, 0.14)]], (0.0, 0.0, 0.025), (1, 0, 0), (0, 1, 0), 0.05)
    mb.pop()
    P.block(post[0], post[1], 0.2, 0.2, 0.0, 1.5)
    # worn flags: pale in the middle where feet go
    rng = random.Random(44)
    a, b = (HALF + 0.1, 2.3), (x + 0.55, 0.95)
    steps = 13
    for i in range(steps):
        t = (i + 0.5) / steps
        cx, cz = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
        cut = rng.uniform(-0.18, 0.18)
        for side, (lo, hi) in enumerate(((-0.62, cut), (cut, 0.62))):
            w = hi - lo - 0.04
            k = 0.82 - 0.12 * abs(side - 0.5) + rng.uniform(-0.14, 0.04)
            mb.box("flag", (cx + rng.uniform(-0.03, 0.03), 0.004, cz + (lo + hi) / 2), 0.42 + rng.uniform(-0.04, 0.02),
                   0.04, w, bevel=0.012, ry=rng.uniform(-0.05, 0.05), tint=(k, k * 0.97, k * 0.91))
    for i, dx in enumerate((0.05, 0.62, 1.2)):
        mb.box("flag", (x + dx, 0.004, 0.66), 0.54, 0.04, 0.34, bevel=0.012, tint=(0.9, 0.87, 0.8))
    # a mast at the far end of the stage, its pennant well above the quay
    mx, mz = x + 8.0, -4.25
    mb.lathe("oak", (mx, -5.4, mz), [(0.13, 0.0), (0.07, 8.9)], seg=8)
    T.streamer(mb, (mx, 3.4, mz), (mx, 2.86, mz), 1.3, (1.0, 0.08), (0.50, 0.045, 0.03))
    mb.lathe("gold", (mx, 3.5, mz), [(0.0, 0.0), (0.09, 0.08), (0.0, 0.18)], seg=8)


def landing(P, mb):
    """Steps down the quay to the ferry stage, the flat ferry and its rope to the far bank."""
    x = 8.6
    steps = 12
    for i in range(steps):
        y = -0.3 * (i + 1)
        mb.box("trim", (x + 0.36 * i + 0.18, y - 0.08, -0.85), 0.40, 0.16, 1.72, bevel=0.025, tint=(0.86, 0.84, 0.78))
        mb.box("stone_old", (x + 0.36 * i + 0.18, (y - 0.16 - 5.6) / 2, -0.85), 0.36, y - 0.16 + 5.6, 1.66,
               skip=("y-",), tint=(0.8, 0.78, 0.72))
        P.walk(x + 0.36 * i - 0.01, x + 0.36 * (i + 1) + 0.01, -1.6, 0.6 if i < 3 else -0.02, y, "steps")
    end = x + 0.36 * steps
    # a stout handrail on the river side, its head standing up where the road can see it
    E.beam(mb, "oak", (x - 0.1, 1.05, -1.64), (end, LANDING + 1.0, -1.64), 0.055, caps=True)
    for i in (0, 3, 6, 9, 12):
        top = 1.05 - 0.3 * i * (1.05 - LANDING - 1.0 + 0.0) / (0.3 * steps) if i < 12 else LANDING + 1.0
        mb.box("oak", (x + 0.36 * i, (top - 0.3 * i - 0.4) / 2, -1.64), 0.11, top + 0.3 * i + 0.4, 0.11, bevel=0.02)
    ferry_way(P, mb, x)
    # the stage
    for i in range(20):
        px = end + 0.15 + 0.3 * i
        mb.box("planks", (px, LANDING - 0.06, -2.3), 0.285, 0.12, 4.5, bevel=0.01,
               tint=(0.92, 0.88, 0.8) if i % 3 else (0.78, 0.74, 0.66))
    for px in (end + 0.2, end + 2.1, end + 4.0, end + 5.9):
        for pz in (-4.4, -0.4):
            mb.lathe("oak", (px, -5.4, pz), [(0.14, 0.0), (0.13, 2.2 if pz < -1 else 1.7)], seg=8)
    P.walk(end - 0.05, end + 6.0, -4.45, -0.02, LANDING, "landing")
    # the ferry: a flat boat with low rails, lying against the stage's downstream end; it can cross
    f0 = end + 6.15
    centre = (f0 + 2.2, LANDING, -3.1)
    P.moving("ferry", ferry, centre, end=[round(centre[0], 3), round(LANDING, 3), round(SPAN1 + 1.9, 3)])
    for pz in (-4.5, -1.7):
        P.block(f0 + 2.2, pz, 4.4, 0.2, LANDING, 1.0)
    P.walk(end + 5.9, f0 + 4.3, -4.4, -1.8, LANDING, "ferry")
    P.block(f0 + 4.4, -3.1, 0.2, 2.9, LANDING, 1.0)
    # the far mooring: a short stage under the other bank
    for i in range(14):
        mb.box("planks", (f0 + 0.3 + 0.3 * i, LANDING - 0.06, SPAN1 - 0.25), 0.285, 0.12, 1.3, bevel=0.01,
               tint=(0.88, 0.84, 0.76))
    for px in (f0 + 0.3, f0 + 4.2):
        mb.lathe("oak", (px, -5.4, SPAN1 + 0.3), [(0.14, 0.0), (0.13, 2.4)], seg=8)
    # the rope: level from bank to bank, so that the ferry's blocks ride it anywhere along the crossing
    rx = f0 + 3.4
    for z, base in ((-0.35, LANDING), (SPAN1 + 0.6, -0.1)):
        mb.box("oak", (rx, base + 1.3, z), 0.24, 2.6 if base < -1 else 2.8, 0.24, bevel=0.05)
        P.block(rx, z, 0.3, 0.3, base, 2.0)
    pts = [(rx, LANDING + 2.45, -0.35), (rx, LANDING + 1.08, -1.2), (rx, LANDING + 1.08, SPAN1 + 1.4),
           (rx, 2.5, SPAN1 + 0.6)]
    mb.sweep("paint", pts, [(-0.028, 0.0), (0.0, -0.028), (0.028, 0.0), (0.0, 0.028)], (1, 0, 0),
             tint=(0.55, 0.42, 0.24))
    # coil, pole and crates waiting to cross
    for k in range(4):
        ring = [(end + 0.8 + (0.34 - 0.03 * k) * math.cos(i * math.pi / 8), LANDING + 0.04 + 0.05 * k,
                 -3.7 + (0.34 - 0.03 * k) * math.sin(i * math.pi / 8)) for i in range(17)]
        mb.sweep("paint", ring, [(-0.028, 0.0), (0.0, -0.028), (0.028, 0.0), (0.0, 0.028)], (0, 1, 0),
                 tint=(0.55, 0.42, 0.24))
    E.beam(mb, "planks", (f0 + 0.2, LANDING + 0.1, -4.2), (f0 + 4.0, LANDING + 0.14, -3.9), 0.035, caps=True)
    E.crate(mb, end + 3.6, LANDING, -3.9, 0.6, 0.3)
    E.barrel(mb, end + 4.5, LANDING, -3.95, 0.28, 0.72)
    E.sack(mb, end + 3.0, LANDING, -4.0, 0.9)
    for dx in (3.0, 3.6, 4.5):
        P.block(end + dx, -3.95, 0.6, 0.6, LANDING, 1.0)
    # the ferryman's house above, with a bench and table under its eave
    E.cottage(P, mb, 14.0, 7.6, 3.8, 4.2, math.pi, roof="slate", seed=21)
    E.table(mb, 11.2, 0.0, 4.4, 1.1, 0.7)
    E.bench(mb, 11.2, 0.0, 5.05, 1.2, math.pi)
    P.block(11.2, 4.65, 1.25, 1.2, 0.0, 0.9)
    E.candle(mb, 11.55, 0.78, 4.55, 0.14)
    E.lantern(mb, 12.55, 1.9, 5.2)
    P.prop("ferry_book", None, (11.05, 0.78, 4.3), 24.0)
    # nets drying on poles
    for px in (15.6, 17.4):
        E.beam(mb, "timber", (px, 0.0, 2.2), (px, 2.0, 2.2), 0.05, caps=True)
    E.beam(mb, "timber", (15.6, 1.9, 2.2), (17.4, 1.9, 2.2), 0.035)
    for i in range(10):
        x = 15.7 + 0.18 * i
        E.beam(mb, "bark", (x, 1.9, 2.2), (x + 0.3, 0.5, 2.36), 0.006)
        E.beam(mb, "bark", (x + 0.3, 1.9, 2.2), (x, 0.5, 2.36), 0.006)
    P.block(16.5, 2.25, 2.0, 0.3)


def cottages(P, mb):
    for i, (x, z, w, d, yaw, roof) in enumerate((
            (-12.2, 3.6, 3.6, 4.0, 0.0, "thatch"), (-19.6, 4.4, 4.0, 4.6, 0.25, "thatch"),
            (-23.0, 11.6, 3.8, 4.4, math.pi / 2, "thatch"), (-18.4, 17.0, 4.2, 4.6, math.pi - 0.15, "slate"),
            (-8.6, 15.4, 3.8, 4.2, math.pi + 0.3, "thatch"))):
        E.cottage(P, mb, x, z, w, d, yaw, roof=roof, seed=i + 3)
    E.fence(P, mb, (-17.0, 9.6), (-21.0, 9.4))
    E.fence(P, mb, (-17.0, 9.6), (-16.4, 13.4))
    E.fence(P, mb, (-5.2, 10.4), (-9.4, 10.6))
    for i in range(14):
        x, z = -20.6 + 0.55 * (i % 7), 10.4 + 1.0 * (i // 7)
        mb.lathe("paint", (x, 0.0, z), [(0.05, 0.0), (0.2, 0.12), (0.12, 0.24), (0.0, 0.3)], seg=7,
                 tint=(0.18, 0.32, 0.10) if i % 3 else (0.28, 0.40, 0.14))
    # washing line
    for px in (-14.6, -11.6):
        E.beam(mb, "timber", (px, 0.0, 11.8), (px, 1.8, 11.8), 0.045, caps=True)
    E.beam(mb, "bark", (-14.6, 1.75, 11.8), (-11.6, 1.75, 11.8), 0.008)
    for i, tint in enumerate(((0.70, 0.67, 0.58), (0.13, 0.19, 0.36), (0.66, 0.62, 0.52), (0.38, 0.09, 0.055))):
        x = -14.2 + 0.72 * i
        T.sheet(mb, (x, 1.74, 11.8), (x + 0.55, 1.74, 11.8), 0.66 + 0.08 * (i % 2), tint, i)
    P.block(-13.1, 11.8, 3.2, 0.3)
    W.cart(P, mb, -7.4, 0.0, 5.2, 1.9, later="timber")
    P.block(-7.4, 5.2, 2.6, 1.7, 0.0, 1.2)
    # woodpile and chopping block
    for i in range(15):
        row, col = i // 5, i % 5
        x = -16.6 + 0.3 * col + 0.15 * row
        mb.sweep("bark", [(x, 0.14 + 0.25 * row, 4.0), (x, 0.14 + 0.25 * row, 4.8)],
                 [(0.13 * math.cos(k * math.pi / 3), 0.13 * math.sin(k * math.pi / 3)) for k in range(6)], (0, 1, 0),
                 caps=True)
    P.block(-15.9, 4.4, 1.7, 0.95, 0.0, 0.8)
    mb.lathe("oak", (-10.0, 0.0, 9.9), [(0.28, 0.0), (0.26, 0.5)], seg=10)
    P.block(-10.0, 9.9, 0.55, 0.55, 0.0, 0.6)


def distance(P, mb):
    """Far bank: a mill village along the road, and downstream the hill of Crownmarket with its lantern."""
    for i, (x, z, yaw) in enumerate(((-13.0, -53.0, 0.4), (-22.0, -61.0, 1.4), (12.0, -56.0, -0.5),
                                     (19.0, -66.0, -1.3), (-10.0, -72.0, 0.9))):
        E.cottage(P, mb, x, z, 4.2, 4.8, yaw, roof="thatch" if i % 2 else "roof", seed=40 + i, collide=False)
    cx, cz = 74.0, -150.0
    E.shade_ground(mb, 0.55, 0.85, 0.09)
    mb.lathe("canopy_hill", (cx, -1.0, cz), [(52.0, 0.0), (38.0, 7.0), (27.0, 11.0), (20.0, 17.0), (0.0, 18.0)], seg=20,
             cap=False)
    mb.shade = None
    mb.push((cx - H.TOWER[0], 17.0 - H.TOP, cz - H.TOWER[1]))
    H.cathedral(mb)
    mb.pop()
    for dx, dz, r, top in ((-15, 6, 2.2, 26.0), (14, 8, 1.8, 24.0), (-4, 12, 1.6, 22.0)):
        mb.lathe("castle", (cx + dx, 10.0, cz + dz), [(r, 0.0), (r, top - 10.0)], seg=8, cap=False)
        mb.lathe("slate", (cx + dx, top, cz + dz), [(r * 1.25, 0.0), (0.0, r * 2.4)], seg=8, smooth=False, cap=False)
    for x0, x1 in ((-15.0, -4.0), (-4.0, 14.0)):
        mb.box("castle", (cx + (x0 + x1) / 2, 15.0, cz + 9.5), x1 - x0, 9.0, 1.4)
    rng = random.Random(12)
    for i in range(11):
        L.grown(P, "tree_a", (-44.0 + 8.2 * i + rng.uniform(-2, 2), -0.1, rng.uniform(24.0, 34.0)), rng.uniform(0, 360))
    for x, z in ((-28.0, 4.0), (-30.0, 15.0), (-6.5, 22.0), (8.0, 19.0), (22.0, 3.0), (27.0, 11.0), (-9.0, -50.0),
                 (9.0, -49.0), (-31.0, -48.0), (30.0, -50.0), (-7.0, -62.0), (8.0, -68.0)):
        L.grown(P, "tree_a", (x, -0.1, z), rng.uniform(0, 360))
        if 0.0 < z < 20.0:
            P.block(x, z, 0.8, 0.8)
    for _ in range(150):
        x, z = rng.uniform(-150.0, 150.0), rng.uniform(-135.0, -56.0)
        if abs(x) < 26.0 and z > -80.0 or abs(x - cx) < 24.0 and z < -124.0:
            continue
        P.put("grove", (x, -0.4, z), rng.uniform(0, 360))
    for _ in range(46):
        x, z = rng.uniform(-90.0, 90.0), rng.uniform(34.0, 60.0)
        P.put("grove", (x, -0.3, z), rng.uniform(0, 360))
    for side in (-1, 1):
        for i in range(10):
            P.put("grove", (side * rng.uniform(34.0, 85.0), -0.3, rng.uniform(5.0, 34.0)), rng.uniform(0, 360))


def winter(P):
    with P.during("winter"):
        mb = P.mb("winter_things")
        for i, (x, z) in enumerate(((-4.0, 6.2), (8.8, 6.4), (-9.0, 6.0))):
            W.brazier(P, mb, x, z, 0.0, i)
        W.woodpile(P, mb, -12.0, 6.4, 0.0, 0.0, 1.6)
        W.woodpile(P, mb, 16.6, 7.4, 90.0, 0.0, 1.8)
        W.woodpile(P, mb, -23.2, 7.4, 90.0, 0.0, 1.8)
        W.shuttered(mb, lambda at: at[1] < 2.4 and abs(at[0]) < 28.0 and -5.0 < at[2] < 24.0)


def later(P):
    """Hugh's years: an inn by the landing, a boatwright where nets dried, timber on the carts, saplings in the
    garden, creeper on the old stone."""
    with P.during("later"):
        mb = P.mb("later_things")
        mb.push((13.2, 0.0, 12.8), math.pi)
        C.house(mb, 5.4, 4.4, 2, False, "slate", random.Random(91))
        mb.pop()
        P.block(13.2, 12.8, 6.2, 5.4, 0.0, 4.0)
        E.beam(mb, "iron", (10.9, 2.75, 10.4), (10.9, 2.75, 9.3), 0.03, caps=True)
        mb.box("planks", (10.9, 2.3, 9.45), 0.05, 0.7, 0.62, bevel=0.015)
        E.lantern(mb, 14.6, 2.3, 10.35)
        L.trestle_boat(P, mb, 6.6, 11.8, math.radians(34))
        for x in (-3.75, 3.75):
            E.banner_pole(P, mb, "banner_heron", x, 0.0, 1.3, 4.4)
        for i, (x, z) in enumerate(((-21.0, 12.4), (-19.6, 13.6), (-20.6, 15.0))):
            P.put("tree_a", (x, -0.05, z), 77.0 * i, scale=0.34 + 0.03 * i)
        L.ivy(mb, [(-7.55, 0.1, 1.4), (-7.55, 1.4, 2.2), (-7.55, 2.5, 3.6), (-7.55, 2.6, 4.4)], (-1, 0, 0))
        L.ivy(mb, [(-7.3, 0.1, 4.72), (-6.6, 1.6, 4.72), (-4.4, 2.6, 4.72)], (0, 0, 1))
        for sg in (-1, 1):
            L.ivy(mb, [(sg * 3.3, 0.1, SPAN1 - 0.1), (sg * 3.6, 2.0, SPAN1 - 0.1), (sg * 2.9, 4.2, SPAN1 - 0.1)],
                  (0, 0, 1), 0.34, 90)


def build(P):
    P.budget = 40000
    mb = P.mb("bridge")
    arches(P, mb)
    deck(P, mb)
    gate(P, mb)
    mb = P.mb("bank")
    river_banks(P, mb)
    E.lantern(mb, -1.55, 2.55, SPAN1 - 0.25)
    E.lantern(mb, 1.55, 2.55, SPAN1 - 0.25)
    tollhouse(P, mb)
    landing(P, mb)
    cottages(P, mb)
    distance(P, P.mb("far"))
    greens = [(3.8, 20.0, 3.9, 15.0), (-24.0, -3.8, 9.8, 24.0), (-24.0, -3.8, 0.8, 6.0), (3.8, 24.0, 15.0, 30.0),
              (-20.0, -4.0, -60.0, -46.0), (4.0, 20.0, -60.0, -46.0)]
    built = [(8.0, 18.0, 3.8, 10.4), (-7.8, -3.0, 0.6, 5.0), (-25.0, -17.0, 2.0, 20.0), (-14.5, -9.8, 1.2, 6.2),
             (-10.8, -6.4, 13.0, 18.0), (-16.5, -10.5, 9.0, 15.0)]
    R.litter(P, greens, 220, seed=2, y=-0.005, avoid=built)
    R.spring_cover(P, greens, 200, seed=3, y=-0.005, avoid=built)
    winter(P)
    later(P)
    P.exit("RiverStairs", (0.0, 0.0, SPAN1 - 3.0), 1.5)
    T = (-3.9, 2.75)
    P.spot("Tollhouse", (1.0, 0.0, 6.4, -4.0, 2.0),
           [(-2.7, 0.0, 2.2, *T), (-2.6, 0.0, 3.6, *T), (-1.4, 0.0, 1.4, *T), (-5.6, 0.02, 3.4, -4.0, 2.7),
            (-4.6, 0.02, 3.9, -5.5, 2.0), (-2.2, 0.0, 5.2, *T)])
    F = (18.0, -2.5)
    P.spot("FerryLanding", (6.6, 0.0, 3.4, 12.0, -1.0),
           # The ferryman takes the first post, on the quay by his book: the landing is out of sight from above.
           [(9.6, 0.0, 0.95, 6.6, 3.4), (12.6, 0.0, 1.5, 11.2, 4.4), (11.4, 0.0, 1.0, 9.4, 2.5),
            (14.3, LANDING, -1.5, *F), (15.8, LANDING, -3.0, *F), (17.4, LANDING, -1.4, *F),
            (20.6, LANDING, -3.1, 13.0, -1.0)])
    P.spot("Crossing", (0.0, 0.0, -9.0, 0.0, -30.0),
           [(-1.8, 0.0, -14.7, 0.0, -18.0), (1.8, 0.0, -15.5, 0.0, -18.0), (-1.2, 0.0, -20.0, 1.0, -18.0),
            (1.4, 0.0, -22.0, -1.0, -20.0), (-2.0, 0.0, -27.0, 0.0, -20.0), (2.0, 0.0, -34.0, 0.0, -20.0)])
    C = (-14.0, 8.0)
    P.spot("Cottages", (-6.0, 0.0, 8.0, -16.0, 8.0),
           [(-11.0, 0.0, 7.6, *C), (-13.6, 0.0, 6.6, *C), (-15.6, 0.0, 8.4, *C), (-12.6, 0.0, 9.8, *C),
            (-19.0, 0.0, 8.4, *C), (-10.6, 0.0, 11.0, *C)])
