"""The council chamber: a long timber-roofed hall. Seven chairs stand round the heron table under the
Warden's empty seat and the great north window; the public is held behind a rail by the door."""
import math

from env_common import add, sub
import env_place as E
import env_winter as W

SKY = "indoors"
X0, X1, Z0, Z1 = -6.0, 6.0, -9.0, 9.0
EAVE, RISE = 5.2, 2.6
TABLE = (0.0, -2.4)
TABLE_R, SEAT_R = 1.65, 2.3
NAVY = (0.16, 0.24, 0.52)
RED = (0.55, 0.09, 0.07)


def shell(P):
    mb = P.mb("shell")
    mb.shade = lambda p, n: 0.80 + 0.2 * min(1.0, max(0.0, p[1] / 2.5)) * (0.9 + 0.1 * math.sin(p[0] * 1.7 + p[2] * 0.9))
    E.floor(mb, "flag", X0, X1, Z0, Z1, 0.0, 1.5)
    # west: four open lancets that let the afternoon in
    west = [E.Opening(s - 0.75, s + 0.75, 1.7, 4.7, rise=1.1, fill="lattice") for s in (2.4, 6.2, 10.0, 13.8)]
    E.wall(P, mb, (X0 - 0.2, Z1), (X0 - 0.2, Z0), EAVE, 0.4, "stone", west)
    east = [E.Opening(s - 0.55, s + 0.55, 2.2, 4.4, rise=0.8, fill="glass") for s in (2.6, 15.4)]
    E.wall(P, mb, (X1 + 0.2, Z0), (X1 + 0.2, Z1), EAVE, 0.4, "stone", east)
    # north: the great window over the high seat
    great = [E.Opening(6.4 - 1.9, 6.4 + 1.9, 2.9, 6.9, rise=1.9, fill="glass")]
    great += [E.Opening(c - 0.42, c + 0.42, 3.1, 5.0, rise=0.6, fill="glass") for c in (2.6, 10.2)]
    E.wall(P, mb, (X0 - 0.4, Z0 - 0.2), (X1 + 0.4, Z0 - 0.2), EAVE, 0.4, "stone", great, gable=RISE + 0.1)
    south = [E.Opening(6.4 - 1.1, 6.4 + 1.1, 0.0, 3.1, rise=0.9),
             E.Opening(3.0 - 0.45, 3.0 + 0.45, 3.4, 5.0, rise=0.6, fill="glass"),
             E.Opening(9.8 - 0.45, 9.8 + 0.45, 3.4, 5.0, rise=0.6, fill="glass")]
    E.wall(P, mb, (X1 + 0.4, Z1 + 0.2), (X0 - 0.4, Z1 + 0.2), EAVE, 0.4, "stone", south, gable=RISE + 0.1)
    for sg in (-1, 1):
        E.plank_door(mb, sg * 0.55, 0.0, Z1 + 0.33, 1.14, 3.2, key="planks")
    P.block(0, Z1 + 0.25, 2.3, 0.3)
    E.floor(mb, "flag", -1.2, 1.2, Z1, Z1 + 0.45, 0.0, 1.5)
    mb.shade = None
    E.pitched_ceiling(mb, X0, X1, Z0, Z1, EAVE, RISE, rafters=0.9)
    for z in (-6.0, -2.4, 1.2, 4.8):
        E.truss(mb, X0, X1, z, EAVE - 0.05, RISE - 0.2)
    # panelling to shoulder height, with a moulded rail
    for x, z, ln, yaw in ((X0 + 0.04, (Z0 + Z1) / 2, Z1 - Z0, math.pi / 2), (X1 - 0.04, -5.2, 7.4, math.pi / 2),
                          (X1 - 0.04, 5.2, 7.4, math.pi / 2), (-3.65, Z1 - 0.04, 4.6, 0.0),
                          (3.65, Z1 - 0.04, 4.6, 0.0), (-4.6, Z0 + 0.04, 2.7, 0.0), (4.6, Z0 + 0.04, 2.7, 0.0)):
        mb.push((x, 0, z), yaw)
        mb.box("oak", (0, 0.72, 0), ln, 1.44, 0.04, tint=(0.82, 0.78, 0.74))
        for y in (0.08, 1.46):
            mb.box("oak", (0, y, 0), ln, 0.14, 0.09, bevel=0.02)
        n = int(ln / 0.62)
        for i in range(n + 1):
            mb.box("oak", (-ln / 2 + ln * i / n, 0.76, 0), 0.07, 1.3, 0.075, bevel=0.012)
        mb.pop()
    # buttress shafts carrying the trusses
    for z in (-6.0, -2.4, 1.2, 4.8):
        for x in (X0 + 0.14, X1 - 0.14):
            mb.box("trim", (x, 2.6, z), 0.24, 5.2, 0.34, bevel=0.07)


def high_seat(P):
    mb = P.mb("dais")
    # the dais and the Warden's empty chair under its canopy
    mb.box("planks", (0, 0.1, Z0 + 1.1), 7.0, 0.2, 2.2, bevel=0.02)
    P.walk(-3.5, 3.5, Z0 + 0.1, Z0 + 2.2, 0.2, "dais")
    z = Z0 + 0.7
    mb.box("oak", (0, 0.55, z), 1.0, 0.7, 0.66, bevel=0.03)
    mb.box("cloth", (0, 0.94, z + 0.03), 0.82, 0.09, 0.56, bevel=0.03, tint=RED)
    mb.box("oak", (0, 1.55, z - 0.3), 1.0, 1.5, 0.1, bevel=0.02)
    mb.box("cloth", (0, 1.6, z - 0.24), 0.68, 1.15, 0.03, tint=NAVY)
    for sg in (-1, 1):
        mb.box("oak", (sg * 0.52, 0.9, z), 0.12, 1.4, 0.7, bevel=0.03)
        mb.box("oak", (sg * 0.56, 1.45, z - 0.3), 0.13, 2.5, 0.13, bevel=0.03)
        mb.lathe("gold", (sg * 0.56, 2.7, z - 0.3), [(0.05, 0.0), (0.1, 0.09), (0.03, 0.17), (0.0, 0.34)], seg=8)
    mb.box("oak", (0, 2.62, z - 0.12), 1.34, 0.16, 0.62, bevel=0.04)
    for i in range(9):
        x = -0.56 + 0.14 * i
        mb.face("gold", [(x - 0.06, 2.55, z + 0.19), (x, 2.4, z + 0.19), (x + 0.06, 2.55, z + 0.19)])
    P.block(0, z - 0.05, 1.3, 0.75)
    from env_arcade import hang
    for x in (-2.55, 2.55):
        hang(mb, "banner_heron", (x, 4.45, Z0 + 0.16), (1, 0, 0), 1.25, 3.0, point=0.34, back=0.14, wave_scale=0.5)
    for x in (-1.9, 1.9):
        E.candle_stand(mb, x, 0.2, Z0 + 1.0, 1.5)
        P.block(x, Z0 + 1.0, 0.5, 0.3, 0.2)


def round_table(P):
    mb = P.mb("table")
    x, z = TABLE
    r = TABLE_R
    n = 40
    ring = [(x + r * math.cos(2 * math.pi * i / n), 0.79, z - r * math.sin(2 * math.pi * i / n)) for i in range(n)]
    uvs = [((p[0] - x) / (2 * r) + 0.5, (p[2] - z) / (2 * r) + 0.5) for p in ring]
    mb.mesh("inlay", ring + [(x, 0.79, z)], [(i, (i + 1) % n, n) for i in range(n)],
            uvs=uvs + [(0.5, 0.5)], normals=[(0, 1, 0)] * (n + 1))
    mb.lathe("oak", (x, 0, z), [(r - 0.04, 0.66), (r + 0.06, 0.70), (r + 0.09, 0.76), (r + 0.04, 0.81),
                                (r - 0.005, 0.79)], seg=40, cap=False)
    mb.lathe("oak", (x, 0, z), [(r - 0.18, 0.62), (r - 0.04, 0.66)], seg=40, cap=False)
    for i in range(8):
        a = 2 * math.pi * i / 8 + 0.39
        px, pz = x + (r - 0.34) * math.cos(a), z + (r - 0.34) * math.sin(a)
        mb.lathe("oak", (px, 0, pz), [(0.11, 0.0), (0.13, 0.07), (0.055, 0.14), (0.1, 0.36), (0.06, 0.56),
                                      (0.1, 0.65)], seg=10, cap=False)
        E.beam(mb, "oak", (px, 0.12, pz), (x, 0.12, z), 0.04)
        mb.lathe("gold", (x + (r + 0.07) * math.cos(a), 0.74, z + (r + 0.07) * math.sin(a)),
                 [(0.0, -0.05), (0.055, 0.0), (0.0, 0.06)], seg=8)
    mb.lathe("oak", (x, 0, z), [(0.3, 0.0), (0.16, 0.2), (0.22, 0.66)], seg=10)
    # the carpet under it
    def disc(rad, y, tint):
        pts = [(x + rad * math.cos(2 * math.pi * i / 36), y, z - rad * math.sin(2 * math.pi * i / 36))
               for i in range(36)]
        mb.mesh("cloth", pts, [(0, i, i + 1) for i in range(1, 35)], normals=[(0, 1, 0)] * 36, tint=tint)

    disc(3.15, 0.006, (0.75, 0.55, 0.14))
    disc(3.0, 0.011, NAVY)
    # the charter, its seal and a quill
    mb.push((x + 0.62, 0.792, z + 0.72), 0.5)
    mb.box("paint", (0, 0.002, 0), 0.42, 0.004, 0.55, tint=(0.88, 0.80, 0.60))
    for i in range(9):
        mb.box("paint", (-0.02, 0.0046, -0.22 + 0.04 * i), 0.3 - 0.015 * (i % 3), 0.0006, 0.009,
               tint=(0.22, 0.15, 0.09))
    mb.lathe("paint", (0.09, 0.004, 0.2), [(0.045, 0.0), (0.035, 0.014), (0.0, 0.014)], seg=12, cap=False,
             tint=(0.5, 0.05, 0.04))
    mb.face("paint", [(-0.2, 0.02, 0.22), (0.02, 0.03, 0.04), (0.3, 0.02, -0.3), (0.12, 0.03, -0.2),
                      (-0.04, 0.025, -0.04)][::-1], tint=(0.93, 0.9, 0.8))
    E.beam(mb, "gold", (-0.22, 0.02, 0.24), (0.26, 0.025, -0.26), 0.004)
    mb.pop()
    P.block_round(x, z, TABLE_R + 0.05, 0.0, 0.85)
    for k in range(7):
        a = 2 * math.pi * k / 7
        sx, sz = x + SEAT_R * math.sin(a), z - SEAT_R * math.cos(a)
        yaw = E.face_to((sx, sz), TABLE)
        E.chair(mb, sx, 0.0, sz, yaw)
        P.block(sx, sz, 0.5, 0.5, 0.0, 1.3)
        P.seats.append({"name": f"seat_{k + 1}", "position": [round(sx, 3), 0.0, round(sz, 3)], "yaw_deg": yaw})
    P.seats.append({"name": "challenger", "position": [0.0, 0.0, 1.35], "yaw_deg": 180.0})
    # a mark in the floor where one who would be Warden stands to speak
    for rad, y, tint in ((0.55, 0.014, (0.75, 0.55, 0.14)), (0.48, 0.018, NAVY)):
        pts = [(rad * math.cos(2 * math.pi * i / 24), y, 1.35 - rad * math.sin(2 * math.pi * i / 24))
               for i in range(24)]
        mb.mesh("cloth", pts, [(0, i, i + 1) for i in range(1, 23)], normals=[(0, 1, 0)] * 24, tint=tint)
    E.chandelier(mb, x, 3.5, z, r=1.05, n=12, drop=1.9)
    E.beam(mb, "iron", (x, 5.4, z), (x, EAVE + RISE - 0.35, z), 0.015)


def furnishings(P):
    mb = P.mb("furnishings")
    # the clerk's table with the vote papers, box and ink
    cx, cz = 3.9, -5.4
    E.table(mb, cx, 0.0, cz, 1.7, 0.85)
    for i, (dx, dz, n) in enumerate(((-0.55, 0.05, 9), (-0.2, -0.12, 4))):
        for k in range(n):
            mb.box("paint", (cx + dx + 0.004 * (k % 3), 0.782 + 0.006 * k, cz + dz), 0.22, 0.005, 0.3,
                   ry=0.02 * (k % 4), tint=(0.9, 0.83, 0.64))
    mb.box("oak", (cx + 0.3, 0.92, cz - 0.1), 0.34, 0.28, 0.3, bevel=0.02)
    mb.box("iron", (cx + 0.3, 1.062, cz - 0.1), 0.16, 0.006, 0.035)
    mb.box("gold", (cx + 0.3, 0.93, cz + 0.055), 0.07, 0.09, 0.01)
    mb.lathe("iron", (cx + 0.62, 0.78, cz + 0.12), [(0.05, 0.0), (0.055, 0.07), (0.025, 0.09)], seg=10)
    mb.face("paint", [(cx + 0.62, 0.86, cz + 0.12), (cx + 0.70, 1.16, cz + 0.05), (cx + 0.66, 1.0, cz + 0.11)],
            tint=(0.93, 0.9, 0.8))
    E.candle(mb, cx + 0.7, 0.78, cz - 0.25, 0.2)
    E.chair(mb, cx, 0.0, cz - 0.75, 0.0, 1.1, seat=(0.2, 0.3, 0.2))
    P.block(cx, cz - 0.3, 1.8, 1.55, 0.0, 1.0)
    # hearth on the east wall with arms over it
    E.hearth(mb, X1 - 0.02, 0.0, -0.2, -math.pi / 2, 2.6, 1.7)
    P.block(X1 - 0.45, -0.2, 0.9, 2.9)
    from env_arcade import hang
    hang(mb, "banner_heron", (X1 - 0.62, 4.9, -0.2), (0, 0, 1), 0.8, 1.6, point=0.2, back=0.1, wave_scale=0.4)
    for z in (-4.2, 3.6):
        hang(mb, "banner_lion", (X1 - 0.12, 4.6, z), (0, 0, 1), 0.9, 1.9, notch=0.25, back=0.1, wave_scale=0.5)
    # blue hangings between the west windows
    for z in (-3.0, 0.8, 4.6):
        hang(mb, "cloth", (X0 + 0.14, 4.2, z), (0, 0, -1), 1.1, 2.5, point=0.22, back=0.1, wave_scale=1.6, tint=(0.34, 0.50, 1.0))
    E.shelves(mb, -5.6, 0.0, -7.2, math.pi / 2, 1.8, 2.4, seed=3)
    P.block(-5.6, -7.2, 0.5, 1.9)
    E.chest(mb, 5.45, 0.0, -7.6, -math.pi / 2)
    P.block(5.45, -7.6, 0.65, 1.3)
    for x, z in ((-5.3, 7.9), (5.3, 7.9), (5.3, -2.6), (5.3, 2.2)):
        E.candle_stand(mb, x, 0.0, z, 1.45)
        P.block(x, z, 0.5, 0.4)
    # the rail that holds back the public, with its gate standing open
    for sg in (-1, 1):
        a, b = sg * 1.0, sg * 5.95
        for y, t in ((1.0, 0.11), (0.16, 0.08)):
            mb.box("oak", ((a + b) / 2, y, 3.2), abs(b - a), t, 0.13, bevel=0.025)
        x = 1.15
        while x < 5.9:
            mb.lathe("oak", (sg * x, 0.2, 3.2), [(0.035, 0.0), (0.055, 0.22), (0.028, 0.4), (0.04, 0.75)], seg=8,
                     cap=False)
            x += 0.27
        for x in (1.0, 3.4, 5.85):
            mb.box("oak", (sg * x, 0.57, 3.2), 0.17, 1.14, 0.17, bevel=0.035)
            mb.lathe("oak", (sg * x, 1.14, 3.2), [(0.08, 0.0), (0.1, 0.07), (0.0, 0.15)], seg=8)
        P.block((a + b) / 2, 3.2, abs(b - a) + 0.1, 0.2, 0.0, 1.1)
    for z in (4.6, 5.9, 7.2):
        for sg in (-1, 1):
            E.bench(mb, sg * 3.6, 0.0, z, 2.8, math.pi, back=True)
            P.block(sg * 3.6, z, 2.9, 0.45, 0.0, 0.9)


def winter(P):
    with P.during("winter"):
        mb = P.mb("winter_things")
        for i, (x, z) in enumerate(((-4.9, 5.2), (4.7, 5.6))):
            W.brazier(P, mb, x, z, 0.0, i)
        W.woodpile(P, mb, 5.55, 2.0, 90.0, 0.0, 1.0)


def build(P):
    winter(P)
    P.budget = 30000
    shell(P)
    high_seat(P)
    round_table(P)
    furnishings(P)
    P.walk(X0 + 0.05, X1 - 0.05, Z0 + 0.1, Z1 - 0.05, 0.0)
    T = TABLE
    P.exit("Guildhall", (0.0, 0.0, 7.7), 1.2)
    P.spot("CouncilChamber", (0.0, 0.0, 4.4, 0.0, -2.4),
           [(0.0, 0.0, 2.35, *T), (-3.6, 0.0, 2.3, *T), (3.6, 0.0, 2.3, *T), (-4.6, 0.0, -0.4, *T),
            (4.3, 0.0, -3.0, *T), (-1.6, 0.0, 4.2, *T), (1.6, 0.0, 4.1, *T), (-3.0, 0.0, -6.2, *T),
            (2.4, 0.2, -7.3, *T)])
