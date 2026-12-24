"""Goldacre: reaped fields full of stooks, the tower mill on its rise, the great barn that holds the grain
reserve with its raised granary, and the tenants' thatched farms round their yard."""
import math
import random

from env_common import MB, add, sub, mul, norm
import env_moving
import env_place as E
import env_winter as W
import env_country as R

SKY = "open"


def sails(mb):
    """Four lattices on their whips, set square to each other and turned a little, about the hub at the origin."""
    for k in range(4):
        a = math.radians(32 + 90 * k)
        d = (math.cos(a), math.sin(a), 0.0)
        s = (-d[1], d[0], 0.0)

        def at(r, w, dz=0.12, d=d, s=s):
            return (d[0] * r + s[0] * w, d[1] * r + s[1] * w, dz)

        E.beam(mb, "oak", at(0.0, 0.0), at(8.6, 0.0), 0.09, caps=True)
        for w in (0.75, 1.5):
            E.beam(mb, "planks", at(1.8, w), at(8.5, w), 0.035, caps=True)
        r = 1.8
        while r <= 8.51:
            E.beam(mb, "planks", at(r, 0.0), at(r, 1.5), 0.035, caps=True)
            r += 0.74
        # canvas spread over the lattice and drawn into it by the wind
        n, verts, tris, tints = 6, [], [], []
        for i in range(n + 1):
            for j in range(3):
                deep = 0.10 * math.sin(math.pi * j / 2) + 0.03 * math.sin(math.pi * i * 1.5)
                verts.append(at(2.2 + 6.0 * i / n, 0.10 + 0.66 * j, 0.09 + deep))
                k = 0.88 + 0.12 * (j != 1)
                tints.append((0.56 * k, 0.49 * k, 0.36 * k))
        for i in range(n):
            for j in range(2):
                q = 3 * i + j
                tris += [(q, q + 3, q + 4), (q, q + 4, q + 1)]
        mb.mesh("linen", verts, tris, normals=[(0, 0, 1)] * len(verts), tints=tints)


def windmill(P, mb):
    cx, cz = 1.0, -27.0
    R.hill(mb, cx, cz - 1.5, 12.0, 1.4, seed=3)
    mb.shade = lambda p, n: 0.74 + 0.26 * min(1.0, max(0.0, p[1] / 6.0)) * (0.93 + 0.07 * math.sin(p[0] * 1.3 + p[1]))
    mb.lathe("stone", (cx, 0, cz), [(4.3, -0.2), (4.0, 2.0), (3.15, 11.0), (3.35, 11.3)], seg=16, cap=False)
    mb.shade = None
    mb.lathe("planks", (cx, 11.3, cz), [(3.0, -0.12), (3.55, -0.12), (3.5, 0.06), (3.0, 1.4), (1.8, 2.9), (0.0, 3.7)], seg=16, cap=False)
    mb.lathe("iron", (cx, 15.0, cz), [(0.1, 0.0), (0.02, 0.8)], seg=6, cap=False)
    # door and windows toward the yard
    E.plank_door(mb, cx, 0.1, cz + 4.22, 1.3, 2.3)
    mb.box("oak", (cx, 2.55, cz + 4.12), 1.8, 0.24, 0.4, bevel=0.05)
    for y in (4.6, 8.0):
        mb.box("window", (cx + 1.5, y, cz + 3.75 - 0.09 * y + 0.04), 0.55, 0.75, 0.3)
        mb.box("trim", (cx + 1.5, y - 0.46, cz + 3.85 - 0.09 * y), 0.8, 0.14, 0.4, bevel=0.03)
    # the sails: four lattices on their whips, set square to each other and turned a little
    hub = (cx, 11.6, cz + 4.2)
    E.beam(mb, "oak", (cx, 11.6, cz + 2.4), hub, 0.22, caps=True)
    mb.lathe("iron", (hub[0], hub[1] - 0.3, hub[2] + 0.12), [(0.0, 0.0), (0.3, 0.3), (0.0, 0.6)], seg=8)
    # they turn: a part of their own, about the axle
    P.moving("mill_sails", sails, hub, axis=[0, 0, 1])
    for i in range(3):
        E.sack(mb, cx - 2.2 - 0.55 * i, 0.0, cz + 5.2 + 0.2 * (i % 2), 0.95)
    P.block_round(cx, cz, 4.3, 0.0, 4.0)
    P.block(cx - 2.75, cz + 5.3, 1.8, 0.8, 0.0, 0.8)


def barn(P, mb, sacks):
    """The reserve: a long boarded barn under thatch, its great doors open to the south."""
    x0, x1, z0, z1 = 8.0, 21.0, -17.0, -8.0
    H_ = 3.6
    E.floor(mb, "planks", x0, x1, z0, z1, 0.02, 1.3)
    door = E.Opening(4.5, 8.5, 0.0, 3.2, frame="oak")
    E.wall(P, mb, (x0, z1), (x1, z1), H_ - 0.17, 0.3, "planks", [door], face_key="oak")
    E.wall(P, mb, (x1, z0), (x0, z0), H_ - 0.17, 0.3, "planks",
           [E.Opening(s, s + 0.5, 1.9, 2.9, frame="oak") for s in (2.5, 10.0)], face_key="oak")
    for a, b in (((x0, z0), (x0, z1)), ((x1, z1), (x1, z0))):
        E.wall(P, mb, a, b, H_, 0.3, "planks", [E.Opening(4.2, 4.8, 1.9, 2.9, frame="oak")], face_key="oak")
    for x in (x0, x0 + 4.3, x0 + 8.7, x1):
        for z in (z0, z1):
            mb.box("oak", (x, H_ / 2 - 0.14, z), 0.34, H_ - 0.28, 0.42, bevel=0.05)
    # the great doorway: a heavy frame standing out from the boards, and a sill worn down by carts
    for x in (x0 + 4.32, x0 + 8.68):
        mb.box("oak", (x, 1.58, z1 + 0.18), 0.38, 3.16, 0.24, bevel=0.04)
    mb.box("oak", (x0 + 6.5, 3.2, z1 + 0.17), 4.74, 0.2, 0.2, bevel=0.03)
    mb.box("stone_old", (x0 + 6.5, 0.015, z1 + 0.22), 4.0, 0.07, 0.5, bevel=0.02)
    mb.box("stone_old", ((x0 + x1) / 2, 0.14, z0 - 0.1), x1 - x0 + 0.5, 0.3, 0.3, bevel=0.05)
    # the hoist over the door: a hatch in a dormer, a beam out over the yard, and a sack on its way up
    hx, hz = x0 + 6.5, z1 + 0.42
    mb.box("planks", (hx, 4.4, hz - 1.3), 1.9, 2.3, 2.6, tint=(0.80, 0.84, 0.92))
    for dx in (-0.95, 0.95):
        mb.box("oak", (hx + dx, 4.35, hz + 0.02), 0.16, 2.4, 0.14, bevel=0.02)
    mb.box("oak", (hx, 3.52, hz + 0.06), 2.1, 0.18, 0.22, bevel=0.03)
    E.plank_door(mb, hx, 3.72, hz + 0.04, 1.05, 1.5)
    mb.push((hx, 0.0, hz - 1.3), 0.0)
    E.pitched_roof(mb, 1.9, 2.6, 5.5, 1.1, "thatch", over=0.32, gable_key="planks")
    mb.pop()
    E.beam(mb, "oak", (hx, 5.72, hz - 0.5), (hx, 5.72, hz + 1.25), 0.09, caps=True)
    mb.lathe("iron", (hx, 5.5, hz + 1.1), [(0.03, 0.0), (0.11, 0.04), (0.11, 0.1), (0.03, 0.14)], seg=10)
    with mb.moving("swing_"):
        E.beam(mb, "bark", (hx, 5.56, hz + 1.1), (hx, 4.35, hz + 1.1), 0.014)
        E.sack(mb, hx, 3.78, hz + 1.1, 0.95)
    # a ladder to the eave, and the last sheaves leaning by the door
    lx = x0 + 2.6
    for dx in (-0.22, 0.22):
        E.beam(mb, "oak", (lx + dx, 0.0, z1 + 1.1), (lx + dx, 3.02, z1 + 0.14), 0.032, caps=True)
    for i in range(1, 11):
        t = i / 11
        E.beam(mb, "oak", (lx - 0.22, 3.02 * t, z1 + 1.1 - 0.96 * t), (lx + 0.22, 3.02 * t, z1 + 1.1 - 0.96 * t), 0.02)
    P.block(lx, z1 + 0.7, 0.6, 1.0, 0.0, 2.5)
    for i, (dx, dz, k) in enumerate(((9.35, 0.55, 1.0), (10.0, 0.5, 0.92), (9.65, 1.0, 0.85))):
        x, z, a = x0 + dx, z1 + dz, 2.1 * i
        sheaf(mb, (x, 0.0, z), (x + 0.03 * math.cos(a), 0.66 * k, z - 0.05), (x + 0.12 * math.cos(a), 1.1 * k, z - 0.14), a, 1.45, 40)
    P.block(x0 + 9.7, z1 + 0.65, 1.0, 0.9, 0.0, 1.0)
    for sg in (-1, 1):  # the leaves thrown open
        x = (x0 + 6.5) + sg * 2.15
        P.moving(f"barn_door_{'west' if sg < 0 else 'east'}", env_moving.door(1.95, 3.1, key="planks", braced=True, tint=(0.72, 0.80, 0.92)),
                 (x0 + 6.5 + sg * 2.0, 0.02, z1 + 0.18), -90.0 + sg * 41.0,
                 closed_rotation_y_deg=-90.0 - sg * 90.0, axis=[0, 1, 0])
        P.block(x + sg * 0.55, z1 + 0.95, 1.2, 1.6, 0.0, 2.0)
    mb.push(((x0 + x1) / 2, 0, (z0 + z1) / 2), math.pi / 2)
    E.pitched_roof(mb, z1 - z0, x1 - x0, H_, 4.2, "thatch", over=0.6, gable_key="planks")
    mb.pop()
    for x in (x0 + 0.12, x1 - 0.12):  # the gables boarded on their inner side too
        mb.extrude("planks", [[(z0, H_ - 0.05), (z1, H_ - 0.05), ((z0 + z1) / 2, H_ + 4.1)]], (x, 0.0, 0.0), (0, 0, 1),
                   (0, 1, 0), 0.05)
    for x in (x0 + 4.3, x0 + 8.7):
        mb.box("oak", (x, H_ - 0.1, (z0 + z1) / 2), 0.24, 0.3, z1 - z0, bevel=0.04)
        E.beam(mb, "oak", (x, H_, (z0 + z1) / 2), (x, H_ + 4.0, (z0 + z1) / 2), 0.1)
    P.walk(x0, x1, z0, z1 + 0.5, 0.02, "barn")
    # the reserve itself: bins, heaps of sacks, the steelyard
    rng = random.Random(6)
    for cx, cz, n in ((9.5, -15.6, 14), (19.4, -15.4, 16), (19.6, -10.0, 8), (13.2, -16.0, 9)):
        for i in range(n):
            col, row = i % 4, i // 4
            with P.during("spring", "autumn", "later"):
                P.put(sacks, (cx - 0.82 + 0.55 * col + 0.14 * (row % 2), 0.02 + 0.46 * (row % 3 > 1),
                              cz - 0.3 + 0.5 * (row % 2)), rng.uniform(0, 360))
        P.block(cx, cz, 2.3, 1.3, 0.0, 1.1)
    for i, x in enumerate((15.6, 17.0)):
        mb.box("planks", (x, 0.6, -16.2), 1.3, 1.16, 1.1, bevel=0.03)
        mb.box("oak", (x, 1.21, -16.2), 1.4, 0.08, 1.2, bevel=0.02)
        P.block(x, -16.2, 1.45, 1.25, 0.0, 1.3)
    mb.box("oak", (9.0, 1.2, -10.0), 0.18, 2.4, 0.18, bevel=0.03)
    E.beam(mb, "iron", (8.9, 2.3, -10.0), (10.4, 2.45, -10.0), 0.025, caps=True)
    for x, drop in ((10.35, 0.9), (9.3, 0.5)):
        E.beam(mb, "iron", (x, 2.43, -10.0), (x, 2.43 - drop, -10.0), 0.008)
        mb.lathe("iron", (x, 2.3 - drop, -10.0), [(0.0, 0.0), (0.16, 0.02), (0.18, 0.12)], seg=12, cap=False)
    P.block(9.0, -10.0, 0.3, 0.3)
    E.table(mb, 10.4, 0.02, -12.6, 1.3, 0.75)
    mb.box("paint", (10.35, 0.83, -12.6), 0.34, 0.04, 0.46, tint=(0.86, 0.78, 0.58), bevel=0.008)
    E.candle(mb, 10.85, 0.8, -12.4, 0.16)
    P.block(10.4, -12.6, 1.35, 0.8, 0.0, 0.9)
    E.lantern(mb, 14.5, 2.55, -12.5)
    E.beam(mb, "iron", (14.5, 3.02, -12.5), (14.5, 3.6, -12.5), 0.01)
    # the granary on its staddle stones, out of reach of rats
    gx, gz = 22.5, -1.0
    for dx in (-1.5, 0.0, 1.5):
        for dz in (-1.2, 1.2):
            mb.lathe("stone_old", (gx + dx, 0, gz + dz), [(0.22, 0.0), (0.14, 0.62), (0.42, 0.72), (0.34, 0.9)], seg=10)
    mb.box("oak", (gx, 1.0, gz), 3.7, 0.2, 3.1, bevel=0.04)
    mb.box("planks", (gx, 2.1, gz), 3.4, 2.0, 2.8, bevel=0.03)
    for dx in (-1.7, -0.6, 0.6, 1.7):
        for dz in (-1.4, 1.4):
            mb.box("oak", (gx + dx, 2.1, gz + dz), 0.13, 2.0, 0.13)
    E.plank_door(mb, gx - 1.75, 1.1, gz, 0.85, 1.6, yaw=math.pi / 2)
    mb.push((gx, 0, gz), math.pi / 2)
    E.pitched_roof(mb, 2.8, 3.4, 3.1, 1.6, "thatch", over=0.4, gable_key="planks")
    mb.pop()
    for i in range(3):
        mb.box("stone", (gx - 2.3 - 0.36 * i, 0.72 - 0.26 * i, gz), 0.36, 0.14 + 0.01, 0.9, bevel=0.03)
        mb.box("stone_old", (gx - 2.3 - 0.36 * i, (0.65 - 0.26 * i) / 2, gz), 0.3, 0.65 - 0.26 * i, 0.6, bevel=0.03)
    P.block(gx - 0.7, gz, 5.3, 3.1, 0.0, 3.0)


def farms(P, mb):
    for i, (x, z, w, d, yaw) in enumerate(((-19.0, -7.0, 4.4, 5.2, 0.55), (-9.0, -11.0, 4.0, 4.6, -0.1),
                                           (-21.5, 14.0, 4.2, 5.0, 2.2), (-13.0, 19.5, 3.8, 4.4, math.pi + 0.2))):
        E.cottage(P, mb, x, z, w, d, yaw, roof="thatch", seed=70 + i)
    # the yard: well, cart, woodstack, pig pen
    wx, wz = -15.5, 0.0
    mb.lathe("stone_old", (wx, 0, wz), [(0.85, 0.0), (0.85, 0.75), (0.95, 0.82), (0.95, 0.92), (0.6, 0.92),
                                        (0.6, 0.1)], seg=14, cap=False)
    mb.lathe("window", (wx, 0, wz), [(0.6, 0.1), (0.0, 0.1)], seg=14, cap=False)
    for sg in (-1, 1):
        mb.box("oak", (wx + sg * 0.76, 1.47, wz), 0.12, 1.26, 0.12, bevel=0.02)
    E.beam(mb, "oak", (wx - 0.95, 2.05, wz), (wx + 0.95, 2.05, wz), 0.06, caps=True)
    with mb.moving("swing_"):
        E.beam(mb, "sacking", (wx, 2.05, wz), (wx, 1.33, wz), 0.015, tint=(0.36, 0.26, 0.14))
        E.barrel(mb, wx, 1.05, wz, 0.17, 0.3)
    P.block_round(wx, wz, 0.95, 0.0, 1.0)
    W.cart(P, mb, -8.5, 0.0, -2.8, 0.9)
    P.block(-8.5, -2.8, 2.2, 2.2, 0.0, 1.2)
    for a, b in (((-25.5, 4.6), (-21.0, 4.8)), ((-21.0, 4.8), (-20.6, 8.6)), ((-20.6, 8.6), (-25.5, 8.6))):
        E.fence(P, mb, a, b)
    mb.box("oak", (-23.0, 0.2, 6.0), 1.4, 0.3, 0.4, bevel=0.04)
    mb.box("thatch", (-24.3, 0.12, 7.4), 1.6, 0.24, 1.8, bevel=0.1)
    for x, z in ((-6.4, -7.6), (-6.0, -6.9)):
        E.barrel(mb, x, 0.0, z)
        P.block(x, z, 0.7, 0.7, 0.0, 0.9)
    # the threshing floor with its flails
    ring = [(math.cos(2 * math.pi * i / 24), math.sin(2 * math.pi * i / 24)) for i in range(25)]
    R.verge(mb, [(-1.5 + 2.95 * c, 1.5 + 2.95 * s) for c, s in ring], ring, 0.014, 0.6)
    # beaten clay, pale where the flails fall
    rim = [2.95 + 0.10 * math.sin(3 * i) + 0.07 * math.sin(7 * i) for i in range(24)]
    clay = [(-1.5, 0.02, 1.5)] + [(-1.5 + k * r * c, 0.02, 1.5 + k * r * s) for k in (0.6, 1.0)
                                  for r, (c, s) in zip(rim, ring)]
    tris = [(0, 1 + (i + 1) % 24, 1 + i) for i in range(24)]
    for i in range(24):
        j = (i + 1) % 24
        tris += [(1 + i, 1 + j, 25 + j), (1 + i, 25 + j, 25 + i)]
    with P.during("spring", "autumn", "later"):  # (in winter it lies under the snow)
        beaten = P.mb("threshing")
        beaten.mesh("clay", clay, tris, normals=[(0, 1, 0)] * 49,
                    tints=[(0.25, 0.165, 0.09)] + [(0.21, 0.135, 0.07)] * 24 + [(0.13, 0.08, 0.042)] * 24)
    # earth trodden over its edge
    R.verge(mb, [(-1.5 + 3.12 * c, 1.5 + 3.12 * s) for c, s in ring], [(-c, -s) for c, s in ring], 0.022, 0.55)
    for i in range(420):  # straw beaten out of the ears, thick in the middle
        x, z = -1.5 + mb.rng.gauss(0, 0.95), 1.5 + mb.rng.gauss(0, 0.75)
        a, ln, k = mb.rng.uniform(0, 6.3), mb.rng.uniform(0.10, 0.24), mb.rng.uniform(0.6, 1.1)
        c, s, y = math.cos(a), math.sin(a), 0.025 + 0.00004 * i
        beaten.face("linen", [(x - 0.009 * s, y, z + 0.009 * c), (x + ln * c, y + mb.rng.uniform(0, 0.02), z + ln * s),
                              (x + 0.009 * s, y, z - 0.009 * c)], tint=(0.50 * k, 0.33 * k, 0.11 * k))
    for x, z, a in ((-0.6, 2.4, 0.4), (-2.6, 1.0, 2.0)):
        E.beam(mb, "oak", (x, 0.05, z), (x + math.cos(a) * 1.3, 0.07, z + math.sin(a) * 1.3), 0.025, caps=True)
        E.beam(mb, "planks", (x, 0.07, z - 0.1), (x + math.sin(a) * 0.7, 0.07, z - math.cos(a) * 0.7), 0.035, caps=True)


def sheaf(mb, foot, waist, head, spin, stout=1.0, ears=0):
    """A round sheaf: thick at the butt, drawn in at the tie, spreading into a ragged head of ears."""
    seg = 8
    stations = [(foot, 0.14), (add(foot, mul(sub(waist, foot), 0.45)), 0.11), (waist, 0.065),
                (add(waist, mul(sub(head, waist), 0.55)), 0.105), (head, 0.15)]
    stations = [(p, r * stout) for p, r in stations]
    verts, normals, uvs = [], [], []
    for k, (p, r) in enumerate(stations):
        for i in range(seg + 1):
            a = 2 * math.pi * i / seg + spin
            jag = (0.07 if i % 2 else -0.02) if k == len(stations) - 1 else 0.0
            verts.append((p[0] + r * math.cos(a), p[1] + jag, p[2] + r * math.sin(a)))
            normals.append((math.cos(a), 0.15, math.sin(a)))
            uvs.append((i / seg * 0.6, p[1] / 1.2))
    crown = len(verts)
    verts.append((head[0], head[1] + 0.1, head[2]))
    normals.append((0.0, 1.0, 0.0))
    uvs.append((0.3, (head[1] + 0.15) / 1.2))
    tris = []
    for k in range(len(stations) - 1):
        for i in range(seg):
            p, q = k * (seg + 1) + i, k * (seg + 1) + i + 1
            tris += [(p, q + seg + 1, q), (p, p + seg + 1, q + seg + 1)]
    last = (len(stations) - 1) * (seg + 1)
    tris += [(last + i, crown, last + i + 1) for i in range(seg)]
    mb.mesh("thatch", verts, tris, normals=[norm(n) for n in normals], uvs=uvs)
    for i in range(ears):  # single ears standing out of the head, and nodding
        a, lift, far = 2.4 * i + spin, 0.10 + 0.16 * ((i * 5) % 7) / 6, 1.0 + 0.9 * ((i * 3) % 5) / 4
        c, s, r = math.cos(a), math.sin(a), 0.10 * stout
        k = 0.75 + 0.35 * ((i * 4) % 9) / 8
        root, tip = (head[0] + r * c, head[1] - 0.06, head[2] + r * s), (head[0] + 0.17 * stout * far * c,
                                                                     head[1] + lift, head[2] + 0.17 * stout * far * s)
        for w in ((-s * 0.016, 0.0, c * 0.016), (0.0, 0.016, 0.0)):
            mb.face("linen", [sub(root, mul(w, 0.4)), sub(tip, w), add(tip, w)], tint=(0.52 * k, 0.33 * k, 0.09 * k))
            mb.face("linen", [add(tip, w), sub(tip, w), sub(root, mul(w, 0.4))], tint=(0.44 * k, 0.28 * k, 0.08 * k))


def stook_asset(P):
    """Sheaves leaned together about an upright one, each tied at the waist."""
    mb = P.asset("stook")
    sheaf(mb, (0.0, 0.0, 0.0), (0.0, 0.68, 0.0), (0.0, 1.12, 0.0), 0.2)
    for k in range(6):
        a = 2 * math.pi * k / 6
        foot = (0.36 * math.cos(a), 0.0, 0.36 * math.sin(a))
        waist = (0.15 * math.cos(a), 0.62, 0.15 * math.sin(a))
        head = (0.17 * math.cos(a + 0.3), 0.98, 0.17 * math.sin(a + 0.3))
        sheaf(mb, foot, waist, head, k * 0.7)
        mb.sweep("planks", [sub(waist, (0.055, 0, 0)), add(waist, (0.055, 0, 0))],
                 [(-0.02, -0.07), (0.02, -0.07), (0.02, 0.07), (-0.02, 0.07)], (0, 1, 0))
    return mb


def fields(P, mb):
    rng = random.Random(15)
    plots = ((3.0, 27.0, 6.0, 30.0), (30.0, 80.0, -20.0, 30.0), (-70.0, -30.0, -44.0, -16.0),
             (30.0, 76.0, -70.0, -26.0), (-70.0, -30.0, 14.0, 60.0), (3.0, 60.0, 34.0, 76.0))
    with P.during("autumn", "winter", "later"):
        ripe = P.mb("fields_reaped")
    E.shade_ground(ripe, 0.78, 1.0, 0.2)
    for x0, x1, z0, z1 in plots:
        E.floor(ripe, "field", x0, x1, z0, z1, 0.012, 4.0)
    with P.during("spring"):
        young = P.mb("fields_sown")
        E.shade_ground(young, 0.84, 1.0, 0.2)
        for x0, x1, z0, z1 in plots:
            E.floor(young, "meadow", x0, x1, z0, z1, 0.012, 4.0, tint=(0.8, 1.0, 0.7))
        R.sown_rows(P, 3.4, 26.6, 6.4, 29.6, seed=5)
    stook = stook_asset(P)
    for i in range(5):
        for j in range(5):
            x, z = 6.0 + 4.6 * i + rng.uniform(-0.5, 0.5), 9.0 + 4.4 * j + rng.uniform(-0.5, 0.5)
            with P.during("autumn", "later"):
                P.put(stook, (x, 0.0, z), rng.uniform(0, 360))
                if x < 26.0 and z < 27.0:
                    P.block(x, z, 0.7, 0.7, 0.0, 1.0)
    for _ in range(90):
        x0, x1, z0, z1 = ((31.0, 74.0, -18.0, 28.0), (-68.0, -32.0, 16.0, 56.0), (32.0, 72.0, -66.0, -30.0))[rng.randrange(3)]
        with P.during("autumn", "later"):
            P.put(stook, (rng.uniform(x0, x1), 0.0, rng.uniform(z0, z1)), rng.uniform(0, 360))
    for x, z in ((-28.0, -20.0), (-33.0, -10.0), (29.0, 10.0)):  # ricks
        mb.lathe("thatch", (x, 0, z), [(2.2, 0.0), (2.5, 1.8), (2.3, 2.3), (0.0, 4.4)], seg=14, cap=False)
    for a, b in (((3.0, 5.4), (27.0, 5.4)), ((3.0, 8.4), (3.0, 27.0))):
        E.fence(P, mb, a, b)


def land(P, mb):
    E.shade_ground(mb, 0.74, 1.0, 0.17)
    E.floor(mb, "meadow", -40.0, 40.0, -40.0, 40.0, 0.0, 3.0)
    for x0, x1, z0, z1 in ((-150.0, -40.0, -150.0, 150.0), (40.0, 150.0, -150.0, 150.0), (-40.0, 40.0, -150.0, -40.0),
                           (-40.0, 40.0, 40.0, 150.0)):
        E.floor(mb, "meadow", x0, x1, z0, z1, -0.004, 14.0)
    R.road(mb, [(-70.0, 3.0), (-40.0, 4.5), (-18.0, 2.5), (-6.0, 4.0), (-1.5, 1.5)], 3.0)
    R.road(mb, [(-6.0, 4.0), (-5.0, 14.0), (-6.0, 30.0), (-10.0, 80.0)], 2.8, 0.01)
    R.road(mb, [(-1.5, 1.5), (6.0, -1.0), (14.5, -5.5), (14.5, -8.0)], 2.6, 0.009)
    R.road(mb, [(-1.5, 1.5), (0.5, -10.0), (1.0, -22.5)], 2.0, 0.011)
    mb.shade = None
    for x, z, r, h, s in ((-95.0, -110.0, 55.0, 17.0, 1), (10.0, -135.0, 70.0, 22.0, 2), (105.0, -90.0, 60.0, 19.0, 4),
                          (-125.0, 30.0, 55.0, 14.0, 5), (115.0, 60.0, 60.0, 16.0, 6), (0.0, 135.0, 80.0, 15.0, 7)):
        R.hill(mb, x, z, r, h, tint=(0.95, 0.9, 0.75), seed=s)
    rng = random.Random(23)
    for _ in range(170):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(62.0, 120.0)
        x, z = r * math.cos(a), r * math.sin(a)
        P.put("grove", (x, -0.4, z), rng.uniform(0, 360))
    for x, z in ((-29.0, -2.0), (-31.0, 24.0), (-2.0, 30.0), (30.0, -12.0), (26.0, -30.0), (-15.0, -24.0),
                 (-34.0, -30.0), (31.0, 34.0)):
        P.put("tree_a", (x, -0.1, z), rng.uniform(0, 360))
        P.block(x, z, 0.8, 0.8)
    for x in (-30.0, -24.0, -18.0):  # hedge along the north of the yard
        E.fence(P, mb, (x, -20.0), (x + 4.5, -20.2))


def store(P, full):
    """The reserve as the winter finds it: held back (sacks to the eaves, grain in the bins) or sold off."""
    mb = P.asset("store_full" if full else "store_empty")
    mb.shade = lambda p, n: 0.6 if n[1] > 0.45 else 1.0  # under the barn's roof: no snow
    rng = random.Random(31)
    heaps = ((9.5, -15.6), (19.4, -15.4), (19.6, -10.0), (13.2, -16.0))
    if full:
        for cx, cz in heaps:
            for row, n in enumerate((8, 6, 3)):
                for i in range(n):
                    x = cx - 0.82 + 0.55 * (i % 4) + 0.2 * row
                    E.sack(mb, x, 0.02 + 0.42 * row, cz - 0.3 + 0.5 * (i // 4), rng.uniform(0.92, 1.05))
        for x in (15.6, 17.0):  # grain heaped above the bins
            mb.lathe("thatch", (x, 1.24, -16.2), [(0.66, 0.0), (0.4, 0.22), (0.0, 0.42)], seg=12, cap=False)
    else:
        for cx, cz in heaps:
            for i in range(2):  # empty sacks left lying, and what was spilled
                x, z = cx + rng.uniform(-0.8, 0.8), cz + rng.uniform(-0.4, 0.5)
                mb.box("sacking", (x, 0.05 + 0.012 * i, z), 0.56, 0.035, 0.38, ry=rng.uniform(0, 3), bevel=0.012,
                       tint=(0.31, 0.215, 0.105))
            for _ in range(26):
                x, z = cx + rng.gauss(0, 0.45), cz + rng.gauss(0, 0.3)
                mb.face("thatch", [(x - 0.04, 0.03, z), (x, 0.03, z + 0.03), (x + 0.04, 0.03, z), (x, 0.03, z - 0.03)])
        for x in (15.6, 17.0):  # the bins stand open, their lids leaned against them
            mb.box("oak", (x, 0.55, -15.55), 1.35, 1.1, 0.07, rx=-0.16, bevel=0.015)
    return mb


def winter(P):
    with P.during("winter"):
        mb = P.mb("winter_things")
        for i, (x, z) in enumerate(((-9.5, 6.6), (13.6, -5.4), (-18.6, -1.6))):
            W.brazier(P, mb, x, z, 0.0, i)
        W.woodpile(P, mb, -20.4, -2.8, 33.0, 0.0, 2.0)
        W.woodpile(P, mb, -10.0, -7.6, 0.0, 0.0, 1.8)
        W.woodpile(P, mb, -18.4, 16.4, 126.0, 0.0, 1.8)
        W.shuttered(mb, lambda at: at[1] < 2.4)
        for full in (True, False):
            asset = store(P, full)
            P.put(asset, (0.0, 0.0, 0.0))


def build(P):
    P.budget = 25000
    mb = P.mb("mill")
    windmill(P, mb)
    sacks = P.asset("sack")
    E.sack(sacks, 0.0, 0.0, 0.0)
    barn(P, P.mb("barn"), sacks)
    farms(P, P.mb("farms"))
    fields(P, P.mb("fields"))
    mb = P.mb("land")
    land(P, mb)
    greens = [(-26.0, 3.0, -21.0, 28.0), (3.0, 26.0, -6.0, 4.5), (-40.0, -28.0, -20.0, 30.0)]
    built = [(7.0, 22.0, -18.0, -6.5), (-16.0, -4.0, -4.0, 9.0), (-9.0, -2.0, 9.0, 28.0), (20.0, 25.0, -3.5, 1.5)]
    R.litter(P, greens, 240, seed=4, avoid=built)
    R.spring_cover(P, greens, 240, seed=5, avoid=built)
    winter(P)
    P.walk(-28.0, 28.0, -23.0, 30.0, 0.0, "land")
    E.fingerpost(P, mb, -4.0, 6.6, (-90.0, 0.0, 90.0))
    # the two roads out, each through a field gate
    for (x, z, yaw) in ((-27.0, 3.6, math.pi / 2), (-6.0, 27.2, 0.0)):
        mb.push((x, 0, z), yaw)
        for sg in (-1, 1):
            mb.box("oak", (sg * 2.0, 1.0, 0), 0.26, 2.0, 0.26, bevel=0.05)
            mb.lathe("oak", (sg * 2.0, 2.0, 0), [(0.18, 0.0), (0.0, 0.24)], seg=4, smooth=False, phase=math.pi / 4)
        mb.pop()
        side = (0.0, 2.0) if yaw else (2.0, 0.0)
        for sg in (-1, 1):
            a = (x + sg * side[0], z + sg * side[1])
            P.block(a[0], a[1], 0.3, 0.3)
            E.fence(P, mb, a, (x + sg * side[0] * 5.5, z + sg * side[1] * 5.5))
    for (x, z) in ((-27.0, 1.6), (-4.0, 27.2)):
        swing = math.radians(20) if x < -20 else math.radians(100)
        mb.push((x, 0, z), swing)
        for y in (0.35, 0.65, 0.95):
            mb.box("planks", (1.45, y, 0), 2.9, 0.09, 0.05)
        mb.box("oak", (2.9, 0.65, 0), 0.09, 0.8, 0.09)
        mb.box("planks", (1.45, 0.65, 0), 2.95, 0.07, 0.04, rz=0.2)
        mb.pop()
    P.block(-25.6, 1.0, 2.8, 1.1, 0.0, 1.1)
    P.block(-4.3, 25.8, 0.7, 2.9, 0.0, 1.1)
    P.exit("Keep", (-25.0, 0.0, 3.4), 1.5)
    P.exit("Village", (-6.0, 0.0, 25.0), 1.5)
    F = (-13.0, 3.0)
    P.spot("Farms", (-9.0, 0.0, 4.6, -16.0, 1.0),
           [(-12.0, 0.0, 2.0, *F), (-14.2, 0.0, 3.6, *F), (-12.4, 0.0, -3.0, *F), (-16.6, 0.0, 10.4, *F),
            (-11.4, 0.0, 11.0, *F), (-17.2, 0.0, -1.8, -15.5, 0.0)])
    G = (14.0, -10.0)
    P.spot("GrainStores", (12.4, 0.0, 3.6, 14.5, -10.0),
           [(12.6, 0.02, -10.6, *G), (16.4, 0.02, -10.2, *G), (14.5, 0.02, -13.4, *G), (17.2, 0.02, -12.8, *G),
            (17.4, 0.0, -4.0, *G), (10.0, 0.0, -5.4, *G)])
