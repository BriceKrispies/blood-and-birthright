"""Vale Keep: a walled court under the great tower. The north range holds the family's chamber and the
archive side by side, each with its own door from the court and one between them. Aldren's chest stands open
under the archive window."""
import math
import random

from env_common import MB, add, sub, mul, norm
import env_place as E
import env_winter as W
import env_things as T
import env_country as R
from env_arcade import hang

SKY = "open"
NAVY = (0.14, 0.22, 0.55)
GOLD = (0.80, 0.58, 0.16)
RED = (0.55, 0.09, 0.07)
IN = 3.7          # ceiling of the two rooms
EAVE = 4.4


def crenels(mb, a, b, y, key="stone", t=0.5):
    ln = math.hypot(b[0] - a[0], b[1] - a[1])
    yaw = math.atan2(-(b[1] - a[1]), b[0] - a[0])
    n = max(1, int(ln / 1.5))
    for i in range(n):
        f = (i + 0.5) / n
        x, z = a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f
        mb.box(key, (x, y + 0.4, z), ln / n * 0.56, 0.8, t, ry=yaw, bevel=0.05)
        mb.box("trim", (x, y + 0.84, z), ln / n * 0.56 + 0.08, 0.1, t + 0.08, ry=yaw, bevel=0.03)


def turret(mb, x, z, r, base, top, roof=True):
    mb.lathe("stone", (x, base, z), [(r, 0.0), (r, top - base - 0.5), (r * 1.18, top - base - 0.2),
                                     (r * 1.18, top - base)], seg=14, cap=False)
    if roof:
        mb.lathe("slate", (x, top, z), [(r * 1.3, 0.0), (r * 0.62, r * 1.3), (0.0, r * 2.7)], seg=14, smooth=False,
                 cap=False)
        mb.lathe("gold", (x, top + r * 2.6, z), [(0.08, 0.0), (0.14, 0.15), (0.0, 0.55)], seg=8)


def slit(mb, x, y, z, yaw, w=0.5, h=1.4):
    mb.push((x, y, z), yaw)
    mb.box("window", (0, 0, 0.0), w, h, 0.08)
    for dy in (-h / 2 - 0.08, h / 2 + 0.08):
        mb.box("trim", (0, dy, 0.04), w + 0.3, 0.18, 0.2, bevel=0.03)
    for dx in (-w / 2 - 0.08, w / 2 + 0.08):
        mb.box("trim", (dx, 0, 0.03), 0.14, h, 0.14, bevel=0.025)
    mb.pop()


def great_tower(P, mb):
    """The thing seen from anywhere in the valley."""
    mb.shade = lambda p, n: 0.66 + 0.34 * min(1.0, max(0.0, p[1] / 12.0)) * (0.92 + 0.08 * math.sin(p[0] * 0.7 + p[1] * 0.4))
    cx, cz, w, top = -6.0, -23.6, 13.0, 20.5
    h = w / 2
    mb.box("stone_old", (cx, 1.0, cz), w + 0.8, 2.0, w + 0.8, bevel=0.3, skip=("y-",))
    mb.box("stone", (cx, top / 2, cz), w, top, w, skip=("y-",))
    for y in (6.0, 11.0, top - 0.2):
        mb.box("trim", (cx, y, cz), w + 0.5, 0.34, w + 0.5, bevel=0.06)
    for a, b in (((cx - h, cz + h), (cx + h, cz + h)), ((cx + h, cz + h), (cx + h, cz - h)),
                 ((cx + h, cz - h), (cx - h, cz - h)), ((cx - h, cz - h), (cx - h, cz + h))):
        crenels(mb, a, b, top, "stone", 0.55)
    for sx in (-1, 1):
        for sz in (-1, 1):
            turret(mb, cx + sx * h, cz + sz * h, 1.6, 12.4 if sz > 0 else 0.0, top + 2.4)
            mb.lathe("trim", (cx + sx * h, 10.8, cz + sz * h), [(0.3, 0.0), (1.65, 1.6)], seg=14, cap=False)
    for y in (10.6, 15.4):
        for x in (-3.6, 0.0, 3.6):
            slit(mb, cx + x, y, cz + h + 0.04, 0.0, 0.7, 1.7)
    for y in (8.0, 13.5):
        slit(mb, cx + h + 0.04, y, cz, math.pi / 2)
        slit(mb, cx - h - 0.04, y, cz, -math.pi / 2)
    mb.shade = None
    hang(mb, "banner_heron", (cx, 19.4, cz + h + 0.45), (1, 0, 0), 2.9, 7.0, point=0.6, back=0.45, wave_scale=0.8)
    E.beam(mb, "oak", (cx, top, cz), (cx, top + 6.5, cz), 0.12)
    T.streamer(mb, (cx, top + 6.5, cz), (cx, top + 4.6, cz), 4.6, (0.99, 0.11), (0.03, 0.055, 0.16), 0.5)


def oriel_tower(P, mb):
    """The tower over the middle of the hall's front, which carries the arms of the house: it rises from the buttress
    between the two doors, and is what one sees first on coming in by the gate."""
    z, w, d, foot, top = -6.5, 4.6, 3.6, EAVE - 0.1, 10.4
    front = z + d / 2
    mb.shade = lambda p, n: 0.80 + 0.20 * min(1.0, max(0.0, (p[1] - 3.0) / 3.0))
    mb.box("stone", (0.0, 1.9, -5.45), 1.5, 3.8, 0.9, bevel=0.06, skip=("y-",))
    for i in range(5):  # corbelled out, course upon course
        t = (i + 1) / 5
        mb.box("trim", (0.0, 3.0 + 0.28 * i, -5.6 + (front - 0.05 + 5.6 - 0.25) * t / 2), 1.5 + (w - 1.4) * t, 0.29,
               0.5 + (front + 5.6 - 0.1) * t, bevel=0.04)
    mb.box("stone", (0.0, (foot + top) / 2, z), w, top - foot, d, bevel=0.03, skip=("y-",))
    for y in (7.0, top):
        mb.box("trim", (0.0, y, z), w + 0.3, 0.2, d + 0.3, bevel=0.05)
    x0, x1, z0, z1 = -w / 2, w / 2, z - d / 2, front
    for a, b in (((x0, z1), (x1, z1)), ((x1, z1), (x1, z0)), ((x1, z0), (x0, z0)), ((x0, z0), (x0, z1))):
        crenels(mb, a, b, top, "stone", 0.4)
    # a broad window, lit after dark, and a smaller one on each side
    for x in (-0.62, 0.0, 0.62):
        slit(mb, x, 5.7, front + 0.03, 0.0, 0.5, 1.5)
    for sg in (-1, 1):
        slit(mb, sg * (w / 2 + 0.03), 5.8, z, sg * math.pi / 2, 0.5, 1.4)
    mb.shade = None
    hang(mb, "banner_heron", (0.0, 10.15, front + 0.32), (1, 0, 0), 1.7, 2.95, point=0.4, back=0.3, wave_scale=0.6)
    for sg in (-1, 1):
        E.lantern(mb, sg * 0.95, 2.6, -5.25)
    P.block(0.0, -5.4, 1.6, 0.95, 0.0, 3.6)


def curtain(P, mb):
    mb.shade = lambda p, n: 0.62 + 0.34 * min(1.0, max(0.0, p[1] / 3.5)) * (0.92 + 0.08 * math.sin(p[0] + p[2] * 0.8))
    H_ = 5.6
    for a, b in (((-15.0, -17.0), (-15.0, 5.3)), ((-15.0, 8.1), (-15.0, 18.0)), ((15.0, 18.0), (15.0, -17.0)), ((-15.0, -17.0), (-9.0, -17.0)),
                 ((2.0, -17.0), (15.0, -17.0)), ((-15.0, 18.0), (-3.4, 18.0)), ((3.4, 18.0), (15.0, 18.0))):
        dx, dz = b[0] - a[0], b[1] - a[1]
        ln = math.hypot(dx, dz)
        yaw = math.atan2(-dz, dx)
        c = ((a[0] + b[0]) / 2, H_ / 2, (a[1] + b[1]) / 2)
        mb.box("stone_old", c, ln, H_, 1.2, ry=yaw, skip=("y-",))
        mb.box("trim", (c[0], H_ + 0.05, c[2]), ln, 0.22, 1.5, ry=yaw, bevel=0.05)
        crenels(mb, a, b, H_ + 0.15, "stone_old", 0.5)
        P.block_line(a, b, 1.2, 0.0, H_)
        for i in range(1, int(ln / 7.0) + 1):
            f = i / (int(ln / 7.0) + 1)
            x, z = a[0] + dx * f, a[1] + dz * f
            inward = (dz / ln, -dx / ln) if (dz / ln) * -x + (-dx / ln) * -z > 0 else (-dz / ln, dx / ln)
            mb.box("stone_old", (x + inward[0] * 0.8, 1.9, z + inward[1] * 0.8), 0.9, 3.8, 0.7, ry=yaw, bevel=0.1,
                   skip=("y-",))
            P.block(x + inward[0] * 0.8, z + inward[1] * 0.8, 0.95, 0.95, 0.0, 3.0)
    for x, z in ((-15.0, -17.0), (15.0, -17.0), (-15.0, 18.0), (15.0, 18.0)):
        turret(mb, x, z, 2.3, 0.0, 9.0)
        P.block_round(x, z, 2.3, 0.0, 6.0)
        for y in (3.0, 6.4):
            slit(mb, x - math.copysign(1.65, x), y, z - math.copysign(1.65, z - 0.5),
                 math.atan2(-x, -(z - 0.5)), 0.3, 1.0)
    # the gate, shut, under its arch
    for sg in (-1, 1):
        turret(mb, sg * 3.9, 18.0, 1.7, 0.0, 8.6)
        P.block_round(sg * 3.9, 18.0, 1.7, 0.0, 6.0)
    mb.shade = None
    opening = E.Opening(4.4 - 1.7, 4.4 + 1.7, 0.0, 4.2, rise=1.2)
    E.wall(P, mb, (4.4, 18.0), (-4.4, 18.0), 6.6, 0.9, "stone", [opening])
    crenels(mb, (-2.4, 18.0), (2.4, 18.0), 6.6, "stone", 0.8)
    for sg in (-1, 1):  # both leaves swung back into the court
        E.plank_door(mb, sg * 2.0, 0.0, 16.75, 1.72, 4.1, yaw=math.radians(90 + sg * 8), key="planks")
        P.block(sg * 2.0, 16.75, 0.4, 1.7)
    # the postern
    E.wall(P, mb, (-15.0, 8.2), (-15.0, 5.2), 5.6, 1.2, "stone_old", [E.Opening(0.7, 2.3, 0.0, 2.6, rise=0.6)])
    crenels(mb, (-15.0, 5.3), (-15.0, 8.1), 5.75, "stone_old", 0.5)
    E.plank_door(mb, -13.75, 0.0, 5.75, 1.6, 2.5, yaw=math.radians(8), key="planks")
    P.block(-13.75, 5.75, 1.6, 0.3)
    E.lantern(mb, -14.25, 2.55, 8.15)
    for sg in (-1, 1):
        hang(mb, "banner_heron", (sg * 2.45, 5.6, 17.42), (-1, 0, 0), 0.9, 2.3, point=0.25, back=0.12, wave_scale=0.5)


FRONT_WINDOWS = (1.9, 9.5, 13.1, 20.1)  # casements on the court front, metres from its west end


def range_shell(P, mb):
    """Walls, floors, ceilings and roof of the two rooms."""
    E.floor(mb, "planks", -11.0, 0.0, -15.0, -6.0, 0.02, 1.2)
    E.floor(mb, "flag", 0.0, 11.0, -15.0, -6.0, 0.02, 1.2)
    # court front: two doors and lit casements (south light falls in)
    front = [E.Opening(5.9 - 0.75, 5.9 + 0.75, 0.0, 2.75, rise=0.55, frame="trim"),
             E.Opening(16.1 - 0.75, 16.1 + 0.75, 0.0, 2.75, rise=0.55, frame="trim")]
    for s in (1.6, 9.2, 12.8, 19.8):
        front.append(E.Opening(s - 0.65, s + 0.65, 1.15, 2.9, rise=0.55, fill="lattice"))
    E.wall(P, mb, (-11.3, -6.0), (11.3, -6.0), EAVE, 0.5, "stone",
           [E.Opening(o.s0 + 0.3, o.s1 + 0.3, o.sill, o.head, o.rise, o.fill, o.frame) for o in front])
    north = [E.Opening(s - 0.6, s + 0.6, 1.25, 2.95, rise=0.55, fill="glass") for s in (5.6, 14.1, 17.4, 20.3)]
    E.wall(P, mb, (11.3, -15.0), (-11.3, -15.0), EAVE, 0.5, "stone", north)
    E.wall(P, mb, (-11.05, -15.0), (-11.05, -6.0), EAVE, 0.5, "stone")
    E.wall(P, mb, (11.05, -6.0), (11.05, -15.0), EAVE, 0.5, "stone",
           [E.Opening(4.5 - 0.5, 4.5 + 0.5, 1.4, 2.9, rise=0.45, fill="glass")])
    E.wall(P, mb, (0.0, -15.0), (0.0, -6.0), IN, 0.3, "stone", [E.Opening(4.4, 5.8, 0.0, 2.45, rise=0.45)])
    E.plank_door(mb, -5.45 - 0.72, 0.02, -6.75, 1.45, 2.3, yaw=math.radians(86))
    E.plank_door(mb, 5.45 + 0.72, 0.02, -6.75, 1.45, 2.3, yaw=math.radians(-86))
    P.block(-6.2, -6.95, 0.25, 1.3)
    P.block(6.2, -6.95, 0.25, 1.3)
    E.beamed_ceiling(mb, -10.8, 0.0, -14.8, -6.25, IN, 1.25)
    E.beamed_ceiling(mb, 0.0, 10.8, -14.8, -6.25, IN, 1.25)
    E.gable_building(P, mb, 0.0, -10.5, 9.6, 22.6, EAVE, 3.6, "slate", 1, "stone", 0.45)
    for x in (-7.5, 3.0, 8.4):
        E.chimney(mb, x, -12.6, 6.0, 2.4)
    mb.box("trim", (0.0, EAVE - 0.05, -5.74), 22.8, 0.2, 0.14, bevel=0.04)
    for x in (-10.9, 10.9):
        mb.box("stone", (x, 1.8, -5.5), 0.7, 3.6, 0.6, bevel=0.1, skip=("y-",))
        mb.box("trim", (x, 3.68, -5.5), 0.8, 0.18, 0.72, bevel=0.06)
        P.block(x, -5.5, 0.75, 0.65, 0.0, 3.0)
    for x in (-5.45, 5.45):
        mb.box("flag", (x, 0.05, -5.45), 2.2, 0.1, 0.8, bevel=0.025)
        E.lantern(mb, x + 1.15, 2.35, -5.55)
    P.walk(-11.0, -0.0, -15.0, -5.6, 0.02, "family")
    P.walk(-0.0, 11.0, -15.0, -5.6, 0.02, "archive")


def family(P, mb):
    """The great bed, the fire, the table where a family ate, and a child's things."""
    bx, bz = -8.6, -12.9
    mb.box("oak", (bx, 0.35, bz), 2.0, 0.4, 2.5, bevel=0.04)
    mb.box("paint", (bx, 0.66, bz + 0.05), 1.86, 0.24, 2.3, bevel=0.1, tint=(0.88, 0.83, 0.72))
    mb.box("cloth", (bx, 0.73, bz + 0.4), 1.98, 0.14, 1.65, bevel=0.05, tint=RED)
    mb.box("cloth", (bx, 0.79, bz + 1.0), 2.0, 0.05, 0.3, bevel=0.015, tint=GOLD)
    for dx in (-0.45, 0.45):
        mb.box("paint", (bx + dx, 0.86, bz - 0.85), 0.72, 0.18, 0.4, bevel=0.08, tint=(0.93, 0.9, 0.82))
    for sx in (-1.0, 1.0):
        for sz in (-1.25, 1.25):
            mb.lathe("oak", (bx + sx, 0, bz + sz), [(0.09, 0.0), (0.07, 0.5), (0.1, 0.62), (0.055, 0.8),
                                                     (0.07, 2.4), (0.1, 2.55)], seg=10)
    mb.box("oak", (bx, 1.15, bz - 1.25), 2.0, 1.2, 0.08, bevel=0.02)
    mb.box("cloth", (bx, 2.56, bz), 2.2, 0.08, 2.7, tint=NAVY)
    for sx, sz, ry, w in ((0, 1.36, 0.0, 2.2), (-1.1, 0, math.pi / 2, 2.7), (1.1, 0, math.pi / 2, 2.7)):
        mb.box("cloth", (bx + sx, 2.38, bz + sz), w, 0.3, 0.03, ry=ry, tint=NAVY)
        mb.box("gold", (bx + sx * 1.012, 2.22, bz + sz * 1.012), w, 0.03, 0.035, ry=ry)
    for sx in (-0.98, 0.98):  # drawn-back curtains
        for k in range(4):
            E.beam(mb, "cloth", (bx + sx, 2.4, bz - 1.2 + 0.11 * k), (bx + sx, 0.75, bz - 1.16 + 0.07 * k), 0.06,
                   tint=NAVY)
    P.block(bx, bz, 2.25, 2.7, 0.0, 1.0)
    # the fire
    E.hearth(mb, -10.8, 0.02, -8.9, math.pi / 2, 2.2, 1.45)
    P.block(-10.35, -8.9, 0.9, 2.5)
    # table, chairs, bread and cups
    tx, tz = -4.6, -10.6
    E.table(mb, tx, 0.02, tz, 2.0, 1.0)
    for dx, dz, yaw in ((-0.5, -0.85, 0), (0.5, -0.85, 0), (0.0, 0.85, 180)):
        E.chair(mb, tx + dx, 0.02, tz + dz, yaw, 1.15)
    mb.lathe("paint", (tx - 0.4, 0.8, tz), [(0.13, 0.0), (0.15, 0.05), (0.09, 0.1), (0.0, 0.11)], seg=10,
             tint=(0.66, 0.42, 0.18))
    for dx, dz in ((0.2, 0.15), (0.5, -0.2)):
        mb.lathe("gold", (tx + dx, 0.8, tz + dz), [(0.045, 0.0), (0.02, 0.03), (0.02, 0.07), (0.05, 0.14)], seg=10)
    mb.lathe("paint", (tx + 0.75, 0.8, tz + 0.1), [(0.07, 0.0), (0.11, 0.09), (0.05, 0.22), (0.065, 0.26)], seg=10,
             tint=(0.48, 0.27, 0.16))
    P.block(tx, tz, 2.1, 2.2, 0.0, 1.0)
    # cradle and a wooden horse
    mb.push((-6.3, 0.02, -13.9), 0.3)
    for sg in (-1, 1):
        mb.box("oak", (sg * 0.3, 0.34, 0), 0.04, 0.34, 0.9, bevel=0.012)
        mb.box("oak", (0, 0.34 + (0.08 if sg < 0 else 0), sg * 0.45), 0.6, 0.34 + (0.16 if sg < 0 else 0), 0.04,
               bevel=0.012)
        rocker = [(0.42 * math.sin(a), 0.6 - 0.57 * math.cos(a), sg * 0.4) for a in (-0.7, -0.35, 0, 0.35, 0.7)]
        mb.sweep("oak", rocker, [(-0.03, -0.025), (0.03, -0.025), (0.03, 0.025), (-0.03, 0.025)], (0, 0, 1), caps=True)
    mb.box("paint", (0, 0.32, 0), 0.54, 0.12, 0.84, bevel=0.05, tint=(0.88, 0.83, 0.72))
    mb.box("cloth", (0, 0.4, 0.14), 0.55, 0.05, 0.54, bevel=0.015, tint=NAVY)
    mb.pop()
    P.block(-6.3, -13.9, 0.8, 1.05, 0.0, 0.7)
    mb.box("oak", (-2.0, 0.34, -13.6), 0.14, 0.2, 0.5, bevel=0.05)
    mb.box("oak", (-2.0, 0.56, -13.36), 0.1, 0.3, 0.14, rx=0.4, bevel=0.04)
    for sx in (-0.05, 0.05):
        for sz in (-0.18, 0.16):
            E.beam(mb, "oak", (-2.0 + sx, 0.25, -13.6 + sz), (-2.0 + sx * 1.8, 0.02, -13.6 + sz), 0.02)
    E.chest(mb, -1.0, 0.02, -8.2, -math.pi / 2)
    P.block(-1.0, -8.2, 0.65, 1.3)
    hang(mb, "banner_heron", (-4.6, 3.3, -14.68), (1, 0, 0), 1.3, 2.3, point=0.25, back=0.08, wave_scale=0.5)
    hang(mb, "banner_heron", (-0.22, 3.2, -12.4), (0, 0, 1), 1.0, 2.0, notch=0.2, back=0.06, wave_scale=0.5)
    T.rug(mb, -4.6, 0.028, -10.6, 3.6, 3.0, (0.12, 0.16, 0.27), (0.38, 0.10, 0.08), (0.62, 0.48, 0.26))
    for x, z in ((-7.2, -14.3), (-2.2, -6.9)):
        E.candle_stand(mb, x, 0.02, z, 1.4)
        P.block(x, z, 0.5, 0.35)


def open_chest(mb, x, y, z, w=1.35):
    """Iron-bound, its lid thrown back against the wall; linen inside and the order lying on it."""
    for dz in (-0.29, 0.29):
        mb.box("oak", (x, y + 0.27, z + dz), w, 0.5, 0.06, bevel=0.012)
    for sx in (-1, 1):
        mb.box("oak", (x + sx * (w / 2 - 0.03), y + 0.27, z), 0.06, 0.5, 0.56, bevel=0.012)
    mb.box("oak", (x, y + 0.05, z), w, 0.06, 0.6)
    mb.box("paint", (x, y + 0.42, z), w - 0.14, 0.08, 0.5, bevel=0.025, tint=(0.86, 0.82, 0.72))
    mb.push((x, y + 0.52, z - 0.32), 0.0)
    mb.box("oak", (0, 0.29, -0.09), w + 0.04, 0.6, 0.07, rx=-0.28, bevel=0.015)
    for dx in (-w * 0.36, w * 0.36):
        mb.box("iron", (dx, 0.29, -0.09), 0.07, 0.62, 0.085, rx=-0.28)
    mb.pop()
    for dx in (-w * 0.36, w * 0.36):
        mb.box("iron", (x + dx, y + 0.27, z + 0.3), 0.07, 0.52, 0.02)
    mb.box("gold", (x + 0.1, y + 0.45, z + 0.33), 0.12, 0.14, 0.025, bevel=0.008)


def archive(P, mb):
    for x, z, yaw, w, seed in ((0.45, -13.0, math.pi / 2, 2.6, 5), (0.45, -7.6, math.pi / 2, 1.7, 6),
                               (10.6, -13.2, -math.pi / 2, 2.6, 7), (10.6, -7.6, -math.pi / 2, 2.2, 8),
                               (2.2, -14.45, 0.0, 2.4, 9), (8.6, -14.45, 0.0, 2.4, 10)):
        E.shelves(mb, x, 0.02, z, yaw, w, 2.9, seed=seed, scrolls=seed % 2 == 0)
        P.block(x, z, 0.5 if yaw else w + 0.1, w + 0.1 if yaw else 0.5)
    # the window wall: the chest beneath the middle window of the archive
    cx, cz = 5.7, -14.35
    open_chest(mb, cx, 0.02, cz)
    P.block(cx, cz, 1.45, 0.75, 0.0, 1.0)
    P.prop("sealed_order", None, (cx - 0.1, 0.48, cz + 0.02), 12.0)
    # the reading desk
    tx, tz = 5.4, -10.4
    E.table(mb, tx, 0.02, tz, 2.2, 1.0, 0.82)
    mb.box("oak", (tx - 0.45, 0.93, tz), 0.6, 0.05, 0.5, rx=0.3, bevel=0.012)
    for sg in (-1, 1):  # the desk's sloping cheeks, which stand on the table
        mb.extrude("oak", [[(-0.23, 0.0), (0.23, 0.0), (0.23, 0.035), (-0.23, 0.175)]], (tx - 0.45 + sg * 0.26, 0.83, tz),
                   (0, 0, 1), (0, 1, 0), 0.03)
    for sg in (-1, 1):
        mb.box("paint", (tx - 0.45 + sg * 0.14, 0.975, tz + 0.01), 0.27, 0.025, 0.42, rx=0.3, rz=-sg * 0.06,
               tint=(0.9, 0.83, 0.64))
    for i in range(3):
        mb.box("paint", (tx + 0.6, 0.85 + 0.06 * i, tz - 0.1), 0.34 - 0.03 * i, 0.055, 0.44 - 0.04 * i, ry=0.2 * i,
               bevel=0.008, tint=E.BOOK_COLOURS[i])
    mb.lathe("iron", (tx + 0.15, 0.82, tz + 0.25), [(0.045, 0.0), (0.05, 0.06), (0.02, 0.08)], seg=10)
    mb.face("paint", [(tx + 0.15, 0.9, tz + 0.25), (tx + 0.26, 1.18, tz + 0.2), (tx + 0.19, 1.04, tz + 0.24)],
            tint=(0.93, 0.9, 0.8))
    E.candle(mb, tx + 0.9, 0.82, tz + 0.25, 0.22)
    E.chair(mb, tx - 0.45, 0.02, tz + 0.85, 180.0, 1.1, seat=(0.2, 0.3, 0.2))
    P.block(tx, tz + 0.2, 2.3, 1.8, 0.0, 1.0)
    for x, z in ((3.9, -14.3), (7.4, -14.3), (10.2, -10.4)):
        E.candle_stand(mb, x, 0.02, z, 1.45, 3 if x < 9 else 1)
        P.block(x, z, 0.5, 0.35)
    # a ladder against the presses and a coffer of rolls
    for dz in (-0.25, 0.25):
        E.beam(mb, "oak", (9.6, 0.02, -12.6 + dz), (10.45, 3.0, -12.6 + dz), 0.035, caps=True)
    for i in range(1, 9):
        x, y = 9.6 + 0.85 * i / 9, 2.98 * i / 9
        E.beam(mb, "oak", (x, y, -12.85), (x, y, -12.35), 0.02)
    P.block(10.0, -12.6, 0.8, 0.7)
    E.crate(mb, 1.5, 0.02, -11.4, 0.55, 0.2)
    for i in range(7):
        a, b = 1.33 + 0.06 * i, -11.5 + 0.05 * (i % 3)
        mb.sweep("paint", [(a, 0.5, b), (a + 0.03 * (i % 3 - 1), 0.82 + 0.03 * (i % 4), b + 0.05)],
                 [(0.026 * math.cos(k * math.pi / 2), 0.026 * math.sin(k * math.pi / 2)) for k in range(4)], (0, 0, 1),
                 caps=True, tint=(0.84, 0.74, 0.52))
    P.block(1.5, -11.4, 0.65, 0.65, 0.0, 0.8)


def court(P, mb):
    E.shade_ground(mb, 0.7, 0.98, 0.35)
    E.floor(mb, "cobble", -15.0, 15.0, -5.75, 18.0, 0.0, 2.0)
    E.floor(mb, "dirt", -15.0, 15.0, -17.0, -5.9, -0.01, 3.0)
    mb.shade = lambda p, n: 0.62
    for x0, x1, z0, z1 in ((-90.0, -15.0, -90.0, 90.0), (15.0, 90.0, -90.0, 90.0), (-15.0, 15.0, -90.0, -17.0),
                           (-15.0, 15.0, 18.0, 90.0)):
        E.floor(mb, "meadow", x0, x1, z0, z1, -0.02, 15.0)
    mb.shade = None
    P.walk(-14.3, 14.3, -5.75, 17.4, 0.0, "court")
    P.walk(-15.3, -14.25, 5.95, 7.45, 0.0, "postern")
    P.walk(-1.7, 1.7, 17.35, 19.6, 0.0, "gate")
    # the roads away: to town through the gate, to the fields through the postern
    mb.shade = None
    E.floor(mb, "dirt", -1.8, 1.8, 17.8, 60.0, 0.006, 3.0)
    E.floor(mb, "dirt", -60.0, -15.4, 5.9, 7.5, 0.006, 3.0)
    for x, side in ((-1.8, -1), (1.8, 1)):
        R.verge(mb, [(x, 17.8 + 1.4 * k) for k in range(31)], [(side, 0)] * 31, 0.006)
    for z, side in ((5.9, -1), (7.5, 1)):
        R.verge(mb, [(-15.4 - 1.5 * k, z) for k in range(31)], [(0, side)] * 31, 0.006)
    E.fingerpost(P, mb, -12.9, 4.4, (-90.0,))
    # well
    wx, wz = -6.5, 4.5
    mb.lathe("stone_old", (wx, 0, wz), [(1.0, 0.0), (1.0, 0.8), (1.1, 0.86), (1.1, 0.98), (0.72, 0.98), (0.72, 0.1)],
             seg=18, cap=False)
    mb.lathe("window", (wx, 0, wz), [(0.72, 0.1), (0.0, 0.1)], seg=18, cap=False)
    for sg in (-1, 1):
        mb.box("oak", (wx + sg * 0.95, 1.7, wz), 0.14, 1.5, 0.14, bevel=0.02)
    mb.push((wx, 0, wz), math.pi / 2)
    E.pitched_roof(mb, 1.5, 2.2, 2.45, 0.6, "slate", over=0.15, gable_key="planks")
    mb.pop()
    E.beam(mb, "oak", (wx - 0.95, 2.0, wz), (wx + 0.95, 2.0, wz), 0.07)
    with mb.moving("swing_"):
        E.beam(mb, "sacking", (wx, 2.0, wz), (wx, 1.33, wz), 0.015, tint=(0.36, 0.26, 0.14))
        E.barrel(mb, wx, 1.05, wz, 0.18, 0.32)
    P.block_round(wx, wz, 1.1, 0.0, 1.1)
    # stable lean-to along the east wall
    for z in (2.0, 5.0, 8.0, 11.0):
        mb.box("oak", (11.2, 1.3, z), 0.18, 2.6, 0.18, bevel=0.03)
        P.block(11.2, z, 0.22, 0.22)
        E.beam(mb, "oak", (11.2, 2.55, z), (14.4, 3.6, z), 0.09)
    mb.box("oak", (11.2, 2.62, 6.5), 0.2, 0.18, 9.4, bevel=0.03)
    mb.box("planks", (12.75, 3.19, 6.5), 3.8, 0.09, 9.7, rz=0.315, bevel=0.02)
    mb.box("thatch", (12.72, 3.29, 6.5), 3.85, 0.12, 9.8, rz=0.315, bevel=0.04)
    for z in (3.5, 6.5, 9.5):
        mb.box("oak", (13.3, 0.55, z - 1.45), 1.8, 1.1, 0.08, bevel=0.02)
        mb.box("oak", (13.9, 0.62, z), 0.5, 0.14, 1.8, bevel=0.03)
        mb.box("thatch", (13.9, 0.74, z), 0.4, 0.16, 1.6, bevel=0.07)
        P.block(13.6, z - 1.45, 1.9, 0.2, 0.0, 1.1)
        P.block(13.9, z, 0.6, 1.9, 0.0, 0.8)
    W.cart(P, mb, 8.6, 0.0, 12.5, -2.4)
    P.block(8.6, 12.5, 2.4, 2.4, 0.0, 1.2)
    for x, z in ((-13.3, 10.6), (-12.5, 11.1), (-13.2, 11.7), (10.0, -3.4)):
        E.barrel(mb, x, 0.0, z)
        P.block(x, z, 0.7, 0.7, 0.0, 0.9)
    E.crate(mb, -12.0, 0.0, 9.0, 0.7, 0.3)
    P.block(-12.0, 9.0, 0.85, 0.85, 0.0, 0.8)
    # mounting block, rack of pikes, banners flanking the way to the doors
    mb.box("stone", (6.0, 0.18, 2.0), 1.0, 0.36, 0.8, bevel=0.05)
    mb.box("stone", (6.0, 0.48, 1.85), 1.0, 0.24, 0.5, bevel=0.05)
    P.block(6.0, 2.0, 1.1, 0.9, 0.0, 0.8)
    for y in (0.5, 1.5):
        mb.box("oak", (-13.9, y, 1.0), 0.12, 0.12, 3.2, bevel=0.02)
    for i in range(7):
        z = -0.4 + 0.47 * i
        E.beam(mb, "planks", (-13.75, 0.0, z), (-14.05, 3.1, z), 0.025)
        mb.lathe("steel", (-14.05, 3.1, z), [(0.03, 0.0), (0.055, 0.1), (0.0, 0.38)], seg=4, smooth=False)
    P.block(-13.9, 1.0, 0.7, 3.4, 0.0, 1.8)
    for x in (-3.4, 3.4):
        E.banner_pole(P, mb, "banner_heron", x, 0.0, -3.6, 4.4, 0.0, 0.85, 2.1, point=0.25)
    P.put("tree_a", (-10.8, 0.0, 13.6), 40.0)
    P.block(-10.8, 13.6, 0.9, 0.9)
    rng = random.Random(9)
    for _ in range(90):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(40.0, 80.0)
        P.put("grove", (r * math.cos(a), -1.0, r * math.sin(a)), rng.uniform(0, 360))


def mason(P, mb, x, z):
    """Work in hand: dressed blocks stacked, one on the banker half cut, lime slaking, a block on the shear legs."""
    rng = random.Random(61)
    for row, n in enumerate((4, 3, 2)):
        for i in range(n):
            mb.box("stone", (x + 2.0 + 0.56 * i + 0.27 * row, 0.17 + 0.34 * row, z - 0.3 + rng.uniform(-0.05, 0.05)),
                   0.53, 0.33, 0.45, bevel=0.035, ry=rng.uniform(-0.07, 0.07))
    P.block(x + 2.85, z - 0.3, 2.4, 0.6, 0.0, 1.0)
    for dx in (-0.45, 0.45):  # the banker
        mb.box("oak", (x + dx, 0.34, z + 0.2), 0.22, 0.68, 0.5, bevel=0.03)
    mb.box("planks", (x, 0.72, z + 0.2), 1.3, 0.1, 0.62, bevel=0.015)
    mb.box("stone", (x - 0.12, 0.98, z + 0.2), 0.55, 0.42, 0.45, bevel=0.03, ry=0.12)
    mb.lathe("oak", (x + 0.42, 0.77, z + 0.3), [(0.05, 0.0), (0.09, 0.02), (0.09, 0.16), (0.0, 0.17)], seg=8)
    E.beam(mb, "oak", (x + 0.42, 0.86, z + 0.3), (x + 0.42, 0.84, z + 0.55), 0.018)
    E.beam(mb, "steel", (x + 0.3, 0.79, z + 0.05), (x + 0.55, 0.79, z - 0.02), 0.012)
    P.block(x, z + 0.2, 1.4, 0.75, 0.0, 1.2)
    for _ in range(46):  # spalls underfoot
        a, r = rng.uniform(0, 6.3), rng.uniform(0.2, 1.3)
        s = rng.uniform(0.025, 0.07)
        mb.box("trim", (x + r * math.cos(a), s * 0.3, z + 0.3 + r * 0.7 * math.sin(a)), s * 1.6, s * 0.6, s,
               ry=a, tint=(0.95, 0.93, 0.88))
    # mortar tub and a sand heap
    mb.box("planks", (x - 1.6, 0.12, z + 0.1), 1.1, 0.06, 0.8)
    for sg in (-1, 1):
        mb.box("planks", (x - 1.6, 0.25, z + 0.1 + sg * 0.4), 1.16, 0.24, 0.05)
        mb.box("planks", (x - 1.6 + sg * 0.56, 0.25, z + 0.1), 0.05, 0.24, 0.8)
    mb.face("paint", [(x - 2.12, 0.29, z - 0.26), (x - 2.12, 0.29, z + 0.46), (x - 1.08, 0.29, z + 0.46),
                      (x - 1.08, 0.29, z - 0.26)], tint=(0.88, 0.86, 0.80))
    E.beam(mb, "oak", (x - 1.5, 0.3, z + 0.2), (x - 1.15, 1.15, z + 0.75), 0.022)
    P.block(x - 1.6, z + 0.1, 1.2, 0.9, 0.0, 0.5)
    mb.lathe("paint", (x - 1.5, 0.0, z - 1.0), [(0.75, 0.0), (0.45, 0.22), (0.0, 0.46)], seg=12,
             tint=(0.74, 0.60, 0.38))
    E.barrel(mb, x - 2.7, 0.0, z - 0.5, 0.3, 0.75)
    P.block(x - 2.7, z - 0.5, 0.65, 0.65, 0.0, 0.8)
    # shear legs with a block on the rope
    lx, lz = x + 1.0, z - 1.7
    head = (lx, 3.3, lz)
    for dx, dz in ((-1.1, -0.35), (1.1, -0.35), (0.0, 1.0)):
        E.beam(mb, "timber", (lx + dx, 0.0, lz + dz), (lx - dx * 0.07, 3.45, lz - dz * 0.07), 0.07, caps=True)
        P.block(lx + dx, lz + dz, 0.2, 0.2, 0.0, 1.5)
    mb.lathe("oak", (lx, 3.02, lz), [(0.0, -0.1), (0.12, -0.04), (0.12, 0.06), (0.0, 0.12)], seg=8)
    E.beam(mb, "bark", head, (lx, 1.5, lz), 0.014)
    for dx in (-0.2, 0.2):
        E.beam(mb, "bark", (lx, 1.5, lz), (lx + dx, 1.12, lz), 0.012)
    mb.box("stone", (lx, 0.95, lz), 0.55, 0.36, 0.45, bevel=0.035, ry=0.3)
    E.beam(mb, "bark", head, (lx - 1.35, 0.5, lz + 0.2), 0.012)
    mb.box("oak", (lx - 1.4, 0.3, lz + 0.2), 0.16, 0.6, 0.16, bevel=0.02)
    P.block(lx, lz, 0.6, 0.5, 0.0, 1.3)


def household(P, mb):
    """The life of the house in the yard: wood being split, washing out, hens, the churn and the kitchen beds."""
    # the wood yard, under the west wall
    T.chopping_block(mb, -10.6, 0.0, -2.0)
    T.logs(mb, -11.6, 0.0, -2.6, 0.4, 22, 3)
    T.logs(mb, -10.0, 0.0, -1.0, 1.9, 8, 4)
    T.sawhorse(mb, -11.2, 0.0, 0.0, 1.3)
    W.woodpile(P, mb, -13.8, 14.6, 90.0, 0.0, 2.4)
    P.block(-10.6, -2.0, 0.7, 0.7, 0.0, 0.8)
    P.block(-11.6, -2.6, 1.1, 0.9, 0.0, 0.5)
    P.block(-11.2, 0.0, 1.0, 1.7, 0.0, 1.0)
    # washing near the well, with its tub and a basket of linen
    for p in ((-9.4, 6.7), (-4.7, 8.3)):  # the posts stand all year; the linen is indoors in the frost
        E.beam(mb, "timber", (p[0], 0.0, p[1]), (p[0], 1.96, p[1]), 0.045, caps=True)
    with P.during("spring", "autumn", "later"):
        T.washing(P.mb("linen"), (-9.4, 6.7), (-4.7, 8.3), 1.9, seed=5, posts=False)
        P.block_line((-9.4, 6.7), (-4.7, 8.3), 0.4, 0.7, 1.2)  # nobody walks, and no camera looks, through a sheet
    for p in ((-9.4, 6.7), (-4.7, 8.3)):
        P.block(p[0], p[1], 0.2, 0.2, 0.0, 1.9)
    mb.lathe("oak", (-8.3, 0.0, 3.3), [(0.42, 0.0), (0.52, 0.42), (0.46, 0.42), (0.40, 0.12)], seg=14, cap=False)
    mb.face("puddle", [(-8.3 + 0.45 * math.cos(-k * math.pi / 6), 0.36, 3.3 + 0.45 * math.sin(-k * math.pi / 6))
                       for k in range(12)])
    P.block(-8.3, 3.3, 1.0, 1.0, 0.0, 0.6)
    T.basket(mb, -9.3, 0.0, 3.5, 0.3, 0.3, (0.70, 0.67, 0.58), 2)
    for x, z, rx, rz, s in ((-6.0, 5.9, 0.6, 0.4, 1), (-5.2, 3.3, 0.5, 0.35, 2), (-8.0, 4.0, 0.7, 0.5, 3)):
        T.puddle(mb, x, 0.006, z, rx, rz, s)
    T.pot(mb, -5.2, 0.0, 5.3, 0.19, 0.38)
    mb.lathe("oak", (-7.6, 0.0, 5.7), [(0.15, 0.0), (0.2, 0.3)], seg=10)
    # the kitchen door end: bench, churn, crocks, broom
    E.bench(mb, -7.4, 0.0, -5.25, 1.8, 0.0)
    P.block(-7.4, -5.25, 1.9, 0.4, 0.0, 0.5)
    T.churn(mb, -5.9, 0.0, -5.1)
    for i, (x, z, r, h) in enumerate(((-8.7, -5.3, 0.2, 0.44), (-9.15, -5.2, 0.15, 0.3), (-8.95, -4.85, 0.12, 0.22))):
        T.pot(mb, x, 0.0, z, r, h, (0.40, 0.17, 0.085) if i % 2 else (0.30, 0.20, 0.11))
    P.block(-8.9, -5.1, 0.8, 0.7, 0.0, 0.5)
    T.broom(mb, -5.0, 0.0, -5.55, math.pi)
    T.basket(mb, -7.0, 0.485, -5.25, 0.17, 0.14, (0.30, 0.38, 0.06), 8)
    # hens about, where the grain is spilt
    rng = random.Random(33)
    for i, (x, z) in enumerate(((-10.4, 5.2), (-11.3, 5.8), (-10.0, 4.6), (9.8, 3.6), (10.4, 4.5), (-4.4, 12.4),
                                (9.2, 4.9))):
        P.moving(f"hen_{i + 1}", T.hen(((0.80, 0.75, 0.66), (0.60, 0.40, 0.23), (0.33, 0.29, 0.26))[i % 3]), (x, 0.0, z),
                 math.degrees(rng.uniform(0, 6.3)), pecks=True)
    # stable: hay, a trough, buckets
    T.trough(mb, 10.4, 0.0, 6.5, math.pi / 2, 1.8)
    P.block(10.4, 6.5, 0.6, 1.9, 0.0, 0.6)
    for i, (x, y, z, a) in enumerate(((13.4, 0.0, 11.9, 0.1), (13.5, 0.46, 12.0, -0.2), (12.4, 0.0, 12.0, 0.5),
                                      (13.3, 0.0, 1.0, 1.5))):
        mb.box("thatch", (x, y + 0.23, z), 0.95, 0.46, 0.6, ry=a, bevel=0.09)
    P.block(13.0, 11.95, 1.9, 0.9, 0.0, 1.0)
    P.block(13.3, 1.0, 0.8, 1.0, 0.0, 0.5)
    T.puddle(mb, 9.7, 0.006, 7.4, 0.55, 0.4, 9)
    # kitchen beds south of the yard
    T.veg_bed(P, mb, -7.6, -3.2, 13.4, 16.4, seed=1)
    T.veg_bed(P, mb, 3.2, 7.6, 13.4, 16.4, seed=2)
    for x, z in ((-8.2, 14.0), (-8.2, 15.8), (8.2, 14.6)):
        T.bean_poles(mb, x, 0.0, z, int(x * 3 + z))
        P.block(x, z, 0.6, 0.6, 0.0, 1.6)
    E.barrel(mb, 2.6, 0.0, 15.9, 0.3, 0.7)
    P.block(2.6, 15.9, 0.65, 0.65, 0.0, 0.8)
    T.pot(mb, -2.6, 0.0, 16.3, 0.17, 0.3)


def winter(P):
    """Braziers in the court and the archive, wood along the walls, the range's ground-floor windows shuttered."""
    with P.during("winter"):
        mb = P.mb("winter_things")
        for i, (x, z, y) in enumerate(((-3.4, 6.2, 0.0), (3.6, 13.4, 0.0), (-6.5, -3.0, 0.0), (9.6, -7.2, 0.02))):
            W.brazier(P, mb, x, z, y, i)
        W.woodpile(P, mb, -13.7, -2.6, 90.0, 0.0, 2.2)
        W.woodpile(P, mb, 13.6, 4.2, 90.0, 0.0, 2.0)
        W.woodpile(P, mb, -8.4, -5.3, 0.0, 0.0, 1.8, 2)
        W.shutters(mb, [((-11.3 + s, 2.0, -5.75), 0.0, 1.3, 1.6) for s in FRONT_WINDOWS])


def build(P):
    winter(P)
    P.budget = 40000
    great_tower(P, P.mb("tower"))
    oriel_tower(P, P.mb("tower"))
    curtain(P, P.mb("curtain"))
    mb = P.mb("range")
    range_shell(P, mb)
    family(P, mb)
    archive(P, mb)
    court(P, P.mb("court"))
    mason(P, P.mb("mason"), 5.6, 4.6)
    household(P, P.mb("household"))
    F, A = (-4.6, -10.6), (5.4, -10.4)
    P.exit("Lanes", (0.0, 0.0, 16.6), 1.5)
    P.exit("Farms", (-13.3, 0.0, 6.7), 1.2)
    P.spot("Keep", (0.0, 0.0, 13.2, 0.0, -8.0),
           [(-2.6, 0.0, 0.5, 0.0, 10.0), (3.0, 0.0, -1.5, 0.0, 10.0), (-5.4, 0.02, -7.6, *F), (-4.6, 0.02, -8.3, *F),
            (-7.6, 0.02, -9.6, *F), (-2.4, 0.02, -10.6, *F), (-3.6, 0.02, -13.2, *F), (4.4, 0.0, 3.4, 0.0, 10.0)])
    P.spot("Archive", (5.4, 0.02, -8.7, 5.4, -14.0),
           [(3.0, 0.02, -11.0, *A), (7.8, 0.02, -11.0, *A), (3.6, 0.02, -12.7, 5.7, -14.0), (7.6, 0.02, -12.6, 5.7, -14.0),
            (8.4, 0.02, -8.0, *A), (2.0, 0.02, -8.0, *A)])
