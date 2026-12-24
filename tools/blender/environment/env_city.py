"""The town: timber houses with jetties, dormers, chimneys and glazed windows round the square; the quays,
the headlands and the many-arched Heron Bridge over the river; and the roofs stepping up the far bank."""
import math
import random

from env_common import MB, rot_y, add, sub, mul, norm

SQUARE_Y = -1.2
RIVER_Y = -1.9
QUAY_LEFT = -26.0  # the square's river edge steps out: farther on the left than on the right
QUAY_RIGHT = -20.5
QUAY_STEP_X = -3.5
NEAR_QUAY = QUAY_LEFT
FAR_QUAY = -62.0
BRIDGE_Z = -46.0
HEADS = (-24.0, 31.0)  # the inner faces of the two headlands the bridge lands on
DECK = 4.4
# (x, z, yaw, width, depth, floors, gable_front, roof)
HOUSES = [
    (-1.9, -21.6, 0.0, 4.6, 4.6, 2, True, "roof"),
    (-7.3, -19.4, 0.12, 5.2, 5.4, 3, True, "roof"),
    (-14.2, -16.8, 0.3, 4.0, 4.6, 2, False, "slate"),
    (-20.6, -4.6, 1.57, 6.4, 5.4, 2, False, "roof"),
    (-20.4, 3.0, 1.57, 5.6, 5.2, 3, True, "slate"),
    (-14.2, 9.4, 2.9, 6.0, 5.4, 2, True, "roof"),
    (-22.0, -21.2, 0.4, 5.4, 5.4, 2, True, "roof"),
    (18.4, -15.4, -0.45, 5.6, 5.4, 2, True, "roof"),
    (19.8, -8.6, -1.25, 5.4, 5.2, 3, False, "slate"),
    (20.2, 5.0, -1.57, 5.8, 5.2, 3, True, "roof"),
    (13.8, 9.2, -2.9, 5.6, 5.0, 2, False, "slate"),
    (26.4, -14.6, -0.2, 5.2, 5.2, 3, True, "roof"),
]


WINDOWS = []  # (position, yaw in degrees, width, height) of every casement built, for winter shutters


def window(mb, x, y, z, w=0.6, h=0.9, shutters=False):
    """A casement set proud of a wall that faces +z."""
    at, ahead = mb._xf((x, y, z)), mb._xf((x, y, z + 1.0))
    WINDOWS.append((at, math.degrees(math.atan2(ahead[0] - at[0], ahead[2] - at[2])), w, h))
    mb.box("window", (x, y, z + 0.015), w, h, 0.03, skip=("z-",))
    for dy in (-h / 2 - 0.04, h / 2 + 0.04):
        mb.box("timber", (x, y + dy, z + 0.05), w + 0.2, 0.08, 0.10, skip=("z-", "x-", "x+"))
    for dx in (-w / 2 - 0.03, w / 2 + 0.03):
        mb.box("timber", (x + dx, y, z + 0.035), 0.07, h, 0.07, skip=("z-", "y-", "y+"))
    if shutters:
        for sg in (-1, 1):
            mb.box("timber", (x + sg * (w * 0.75 + 0.07), y, z + 0.04), w * 0.45, h, 0.05, tint=(0.55, 0.75, 0.6))


# limewash as households differ: cream, ochre, rose, grey-green, old white, umber
WASHES = [(0.98, 0.93, 0.82), (1.0, 0.80, 0.52), (0.98, 0.72, 0.62), (0.76, 0.84, 0.70), (0.96, 0.96, 0.92),
          (0.80, 0.68, 0.52)]
TIMBERS = [(1.0, 1.0, 1.0), (0.66, 0.66, 0.68), (1.0, 0.72, 0.56), (1.0, 0.90, 0.72)]


def framed_wall(mb, width, y0, h, z, windows=(), brace=True):
    """Timber framing laid over plaster on a wall facing +z."""
    for y in (y0 + 0.09, y0 + h - 0.09):
        mb.box("timber", (0, y, z + 0.035), width, 0.18, 0.07, skip=("z-",))
    n = max(2, int(round(width / 0.85)))
    for i in range(n + 1):
        x = -width / 2 + width * i / n
        x = max(-width / 2 + 0.08, min(width / 2 - 0.08, x))
        mb.box("timber", (x, y0 + h / 2, z + 0.03), 0.14 if i in (0, n) else 0.10, h, 0.06, skip=("z-", "y-", "y+"))
    pitch = width / n
    for i in range(n):
        x = -width / 2 + pitch * (i + 0.5)
        if i in windows:
            window(mb, x, y0 + h * 0.55, z + 0.03, min(0.62, pitch - 0.2), h * 0.46, shutters=False)
            mb.box("timber", (x, y0 + h * 0.24, z + 0.03), pitch, 0.09, 0.06, skip=("z-", "x-", "x+"))
        elif brace and (i in (0, n - 1) or i % 3 == 0):
            a = math.atan2(h - 0.36, pitch - 0.1)
            sg = 1 if i < n / 2 else -1
            mb.box("timber", (x, y0 + h / 2, z + 0.025), math.hypot(pitch - 0.1, h - 0.36), 0.09, 0.05, rz=sg * a,
                   skip=("z-", "x-", "x+"))
        else:
            mb.box("timber", (x, y0 + h * 0.5, z + 0.028), pitch, 0.09, 0.055, skip=("z-", "x-", "x+"))


def pitched_roof(mb, width, depth, eave, rise, roof, over=0.38, gable_key="plaster"):
    """Ridge along z. Two slabs with thickness, bargeboards, ridge tiles and framed gables at z = +-depth/2."""
    half = width / 2 + over
    y_edge = eave - over * rise / (width / 2)
    ridge = eave + rise
    slope = math.hypot(half, ridge - y_edge)
    ang = math.atan2(ridge - y_edge, half)
    dz = depth + 2 * over
    for sg in (-1, 1):
        mb.box(roof, (sg * half / 2, (ridge + y_edge) / 2 + 0.05, 0), slope, 0.11, dz, rz=-sg * ang)
        for z in (-dz / 2 + 0.05, dz / 2 - 0.05):
            mb.box("timber", (sg * half / 2, (ridge + y_edge) / 2 - 0.04, z), slope, 0.17, 0.07, rz=-sg * ang)
    mb.box("roof", (0, ridge + 0.11, 0), 0.22, 0.16, dz + 0.04, bevel=0.05)
    for z, face in ((depth / 2, 1), (-depth / 2, -1)):
        pts = [(-width / 2, eave, z), (width / 2, eave, z), (0, ridge, z)]
        mb.face(gable_key, pts if face > 0 else pts[::-1])
        zf = z + face * 0.03
        mb.box("timber", (0, eave + rise * 0.5, zf), 0.12, rise, 0.06, skip=("y-", "y+"))
        mb.box("timber", (0, eave + rise * 0.45, zf), width * 0.52, 0.11, 0.06, skip=("x-", "x+"))
        for sg in (-1, 1):
            mb.box("timber", (sg * width * 0.17, eave + rise * 0.22, zf), math.hypot(width * 0.3, rise * 0.45), 0.09,
                   0.05, rz=-sg * math.atan2(rise * 0.45, width * 0.3))


CHIMNEYS = []  # where each pot smokes from, for the market


def chimney(mb, x, z, y0, h):
    CHIMNEYS.append(mb._xf((x, y0 + h + 0.55, z)))
    mb.box("stone_old", (x, y0 + h * 0.3, z), 0.55, h * 0.6, 0.55, bevel=0.02)
    mb.box("stone_old", (x, y0 + h * 0.8, z), 0.54, h * 0.4, 0.54, bevel=0.02, tint=(0.66, 0.62, 0.58))
    mb.box("stone", (x, y0 + h + 0.06, z), 0.7, 0.14, 0.7, bevel=0.03, tint=(0.46, 0.42, 0.39))
    for dx in (-0.13, 0.13):
        mb.lathe("roof", (x + dx, y0 + h + 0.13, z), [(0.1, 0.0), (0.08, 0.34), (0.11, 0.38)], seg=8,
                 tint=(0.45, 0.38, 0.34))


def house(mb, w, d, floors, gable_front, roof, rng):
    """A house standing at y = 0 with its front to +z."""
    ground = 2.75
    storey = 2.35
    jet = 0.34
    k = 0.9 + 0.12 * rng.random()
    # by the plot, so that neighbours differ without moving anything else that chance decides
    pick = random.Random(int(abs(w * 977 + d * 131 + floors * 7 + mb.plot()[0] * 53 + mb.plot()[2] * 29)))
    wash = tuple(min(1.0, c * k) for c in WASHES[pick.randrange(len(WASHES))])
    wood = TIMBERS[pick.randrange(len(TIMBERS))]
    mb.box("stone_old", (0, ground / 2, 0), w - 0.12, ground, d - 0.12, bevel=0.03)
    mb.box("stone", (0, 0.18, 0), w, 0.36, d, bevel=0.04)
    front = d / 2 - 0.06
    # door under a stone arch, and shop windows with plank shutters let down
    door = -w * 0.24
    mb.box("timber", (door, 1.05, front + 0.02), 0.95, 2.1, 0.08, bevel=0.015)
    mb.box("stone_old", (door, 0.07, front + 0.34), 1.3, 0.14, 0.5, bevel=0.05, tint=(0.96, 0.94, 0.88))
    for sg in (-1, 1):
        for y0_, y1_, k_ in ((0.0, 0.8, 0.82), (0.8, 1.45, 0.58), (1.45, 2.16, 1.0)):
            mb.box("stone", (door + sg * 0.56, (y0_ + y1_) / 2, front + 0.06), 0.18, y1_ - y0_, 0.14, bevel=0.015,
                   tint=(k_, k_ * 0.97, k_ * 0.92))
        mb.box("stone", (door + sg * 0.3, 2.27, front + 0.06), 0.66, 0.18, 0.14, rz=-sg * 0.32, bevel=0.025)
    window(mb, w * 0.2, 1.45, front, 1.25, 1.0)
    mb.box("timber", (w * 0.2, 0.85, front + 0.28), 1.55, 0.07, 0.5, bevel=0.015)
    y = ground
    cw, cd = w, d
    for level in range(1, floors):
        cw, cd = cw + jet * (0.6 if level == 1 else 0.3), cd + jet * (1.6 if level == 1 else 0.8)
        for i in range(int(cw / 0.8)):
            x = -cw / 2 + 0.3 + 0.8 * i
            mb.box("timber", (x, y - 0.08, 0), 0.14, 0.18, cd + 0.02, skip=("y+", "z-"))
            mb.box("timber", (x, y - 0.27, d / 2 + 0.05), 0.11, 0.3, 0.11, rx=0.55, skip=("y+", "z-"))
        mb.box("plaster", (0, y + storey / 2, 0), cw - 0.06, storey, cd - 0.06, tint=wash)
        mb.tints["timber"] = wood
        n = max(2, int(round(cw / 0.85)))
        lit = tuple(i for i in range(n) if i % 2 == (1 if n % 2 else 0)) or (0,)
        for turn, width, depth, holes in ((0.0, cw, cd, lit), (math.pi / 2, cd, cw, (1, 4)),
                                          (-math.pi / 2, cd, cw, (1, 4))):  # nothing can see the back
            mb.push((0, 0, 0), turn)
            framed_wall(mb, width, y, storey, depth / 2 - 0.03, holes)
            mb.pop()
        y += storey
    mb.tints.pop("timber", None)
    rise = (cw if gable_front else cd) * 0.56
    if gable_front:
        pitched_roof(mb, cw, cd, y, rise, roof)
        window(mb, 0.0, y + rise * 0.28, cd / 2 + 0.05, 0.6, 0.62)
    else:
        mb.push((0, 0, 0), math.pi / 2)
        pitched_roof(mb, cd, cw, y, rise, roof)
        mb.pop()
        # dormers on the front slope
        for x in (-cw * 0.24, cw * 0.24):
            zf = cd * 0.30
            base = y + rise * (1 - zf / (cd / 2)) - 0.1
            mb.box("plaster", (x, base + 0.45, zf - 0.35), 0.95, 0.9, 0.9)
            window(mb, x, base + 0.48, zf + 0.10, 0.55, 0.62)
            mb.push((x, 0, zf - 0.4))
            pitched_roof(mb, 0.95, 0.9, base + 0.9, 0.48, roof, over=0.14)
            mb.pop()
    chimney(mb, (cw * 0.28 if gable_front else cw * 0.36), -cd * 0.22, y + rise * 0.25, rise * 0.85 + 0.7)


def near_town(mb):
    rng = random.Random(5)
    for x, z, yaw, w, d, floors, gable, roof in HOUSES:
        mb.push((x, SQUARE_Y, z), yaw)
        house(mb, w, d, floors, gable, roof, rng)
        mb.pop()


# ---- far houses ---------------------------------------------------------------------------------

WALLS = [(1.0, 0.95, 0.85), (0.9, 0.78, 0.62), (0.82, 0.72, 0.6), (1.0, 0.88, 0.7), (0.72, 0.66, 0.58)]
ROOFS = [("roof", (1.0, 1.0, 1.0)), ("roof", (0.82, 0.78, 0.75)), ("roof", (1.0, 0.85, 0.7)), ("slate", (1.0, 1.0, 1.0))]


def small_house(mb, x, y, z, w, d, h, yaw, rng):
    """A far-off house: walls, a gable roof, dark window slots and a chimney."""
    mb.push((x, y, z), yaw)
    wall = WALLS[rng.randrange(len(WALLS))]
    roof, rt = ROOFS[rng.randrange(len(ROOFS))]
    key = "plaster" if rng.random() < 0.7 else "castle"
    mb.box(key, (0, h / 2 - 0.6, 0), w, h + 1.2, d, tint=wall, skip=("y-", "y+"))
    rise = w * rng.uniform(0.45, 0.72)
    half = w / 2 + 0.25
    ridge = h + rise
    eave = h - 0.25 * rise / (w / 2)
    for sg in (-1, 1):
        pts = [(sg * half, eave, d / 2 + 0.2), (sg * half, eave, -d / 2 - 0.2), (0, ridge, -d / 2 - 0.2),
               (0, ridge, d / 2 + 0.2)]
        mb.face(roof, pts if sg > 0 else pts[::-1], tint=rt)
    for zz, face in ((d / 2, 1), (-d / 2, -1)):
        pts = [(-w / 2, h, zz), (w / 2, h, zz), (0, ridge, zz)]
        mb.face(key, pts if face > 0 else pts[::-1], tint=wall)
    for level in range(int(h // 2)):
        for i in range(int(w // 2.3)):
            px = -w / 2 + w * (i + 0.5) / int(w // 2.3)
            py = 1.1 + level * 2.0
            mb.face("window", [(px - 0.25, py - 0.4, d / 2 + 0.03), (px + 0.25, py - 0.4, d / 2 + 0.03),
                               (px + 0.25, py + 0.4, d / 2 + 0.03), (px - 0.25, py + 0.4, d / 2 + 0.03)])
    if key == "plaster":
        for yy in (h * 0.5, h - 0.1):
            mb.face("timber", [(-w / 2, yy - 0.07, d / 2 + 0.05), (w / 2, yy - 0.07, d / 2 + 0.05),
                              (w / 2, yy + 0.07, d / 2 + 0.05), (-w / 2, yy + 0.07, d / 2 + 0.05)])
        for px in (-w / 2 + 0.06, w / 2 - 0.06):
            mb.face("timber", [(px - 0.055, h * 0.5, d / 2 + 0.05), (px + 0.055, h * 0.5, d / 2 + 0.05),
                              (px + 0.055, h, d / 2 + 0.05), (px - 0.055, h, d / 2 + 0.05)])
    if rng.random() < 0.55:
        mb.box("stone_old", (w * 0.22, h + rise * 0.75, 0), 0.45, rise * 0.8, 0.45, skip=("y-",))
    mb.pop()


def tower_house(mb, x, y, z, r, h, rng):
    mb.lathe("castle", (x, y - 0.5, z), [(r, 0.0), (r, h + 0.5)], seg=8, smooth=False, cap=False)
    mb.lathe("slate", (x, y + h, z), [(r * 1.25, 0.0), (0.0, r * 3.2)], seg=8, smooth=False, cap=False)


def far_town(mb, height, keep_out):
    """Roofs covering the far bank and climbing the foot of the hill."""
    rng = random.Random(17)
    z = FAR_QUAY - 3.5
    row = 0
    while z > -128:
        x = -92.0 + (row % 2) * 2.6
        while x < 112:
            px, pz = x + rng.uniform(-1.6, 1.6), z + rng.uniform(-1.6, 1.6)
            x += rng.uniform(4.2, 5.8)
            if keep_out(px, pz) or rng.random() < 0.07:
                continue
            w, d = rng.uniform(3.6, 5.6), rng.uniform(4.0, 6.0)
            y = min(height(px + a, pz + b) for a in (-w / 2, w / 2) for b in (-d / 2, d / 2))
            if rng.random() < 0.025:
                tower_house(mb, px, y, pz, rng.uniform(1.4, 2.0), rng.uniform(8, 12), rng)
                continue
            yaw = rng.choice((0.0, 0.0, math.pi / 2)) + rng.uniform(-0.3, 0.3)
            small_house(mb, px, y, pz, w, d, rng.uniform(3.2, 6.0), yaw, rng)
        z -= 5.6
        row += 1
    # a parish church and its spire on the left, seen beyond the roofs
    for cx, cz, h in ((-38.0, -92.0, 19.0), (70.0, -100.0, 14.0)):
        y = height(cx, cz)
        mb.box("castle", (cx, y + h / 2, cz), 4.2, h, 4.2)
        for sg in (-1, 1):
            mb.box("window", (cx + sg * 0.8, y + h - 2.6, cz + 2.14), 0.8, 2.6, 0.06)
            for sz in (-1, 1):
                mb.lathe("castle", (cx + sg * 2.0, y + h, cz + sz * 2.0), [(0.4, 0.0), (0.0, 2.6)], seg=4)
        mb.lathe("slate", (cx, y + h, cz), [(2.6, 0.0), (0.0, 10.0)], seg=8, smooth=False)
        mb.box("castle", (cx + 8.0, y + h * 0.22, cz), 12.0, h * 0.45, 6.0)
        mb.push((cx + 8.0, y + h * 0.445, cz), math.pi / 2)
        pitched_roof(mb, 6.0, 12.0, 0.0, 4.0, "slate", gable_key="castle")
        mb.pop()


# ---- river, quays and bridge --------------------------------------------------------------------

def water(mb):
    def sheet(x0, x1, z0, z1):
        mb.face("water", [(x0, RIVER_Y, z0), (x1, RIVER_Y, z0), (x1, RIVER_Y, z1), (x0, RIVER_Y, z1)])

    sheet(-140, QUAY_STEP_X, QUAY_LEFT, FAR_QUAY)
    sheet(QUAY_STEP_X, 140, QUAY_RIGHT, FAR_QUAY)


def quay(mb, x0, x1, z, facing, top):
    """A quay wall from x0 to x1 with its face at z, looking along facing (+1 to +z, -1 to -z)."""
    ln, mid = x1 - x0, (x0 + x1) / 2
    mb.shade = lambda p, n: 0.55 + 0.45 * min(1.0, max(0.0, (p[1] - RIVER_Y) / 0.9))
    mb.box("stone_old", (mid, (top - 3.0) / 2, z - facing * 0.5), ln, top + 3.0, 1.0)
    mb.shade = None
    mb.box("stone", (mid, top + 0.04, z - facing * 0.35), ln, 0.16, 0.8, bevel=0.03)
    x = x0 + 3.0
    while x < x1:
        mb.box("stone", (x, (top - 2.6) / 2, z + facing * 0.12), 0.7, top + 2.5, 0.4, bevel=0.05)
        x += 6.0


def bridge_arch_top(x, xm, r, spring):
    return spring + math.sqrt(max(r * r - (x - xm) ** 2, 0.0))


def bridge(mb):
    x0, x1 = HEADS[0] - 0.6, HEADS[1] + 0.6
    bays = 6
    pitch = (x1 - x0) / bays
    pw = 1.8
    r = (pitch - pw) / 2
    spring = DECK - 0.7 - r
    z = BRIDGE_Z
    mb.tint = (0.82, 0.86, 0.90)  # weathered grey against the warm town behind
    mb.shade = lambda p, n: (0.55 + 0.45 * min(1.0, max(0.0, (p[1] - RIVER_Y) / 1.6))) * (0.8 if n[1] < -0.3 else 1.0)
    for i in range(bays):
        a = x0 + pitch * i
        xm = a + pitch / 2
        curve = [(xm - r * math.cos(math.pi * k / 16), spring + r * math.sin(math.pi * k / 16)) for k in range(17)]
        outline = ([(a, -2.6), (a + pw / 2, -2.6)] + curve + [(a + pitch - pw / 2, -2.6), (a + pitch, -2.6),
                   (a + pitch, DECK), (a, DECK)])
        mb.extrude("castle", [outline], (0, 0, z), (1, 0, 0), (0, 1, 0), 5.0, side_key="castle")
        # ring of voussoirs standing proud on both faces
        for face in (-1, 1):
            for k in range(19):
                t = math.pi * (k + 0.5) / 19
                mb.box("trim", (xm - (r + 0.24) * math.cos(t), spring + (r + 0.24) * math.sin(t), z + face * 2.53),
                       math.pi * (r + 0.3) / 19 - 0.04, 0.46, 0.16, rz=math.pi / 2 - t,
                       tint=(1.0, 0.97, 0.92) if k % 2 else (0.82, 0.8, 0.76))
    for i in range(bays + 1):
        px = x0 + pitch * i
        for face in (-1, 1):
            zf = z + face * 2.5
            tip = z + face * 4.1
            bot, top = -2.6, 0.8
            a, b, c = (px - pw / 2, bot, zf), (px + pw / 2, bot, zf), (px, bot, tip)
            a2, b2, c2 = (px - pw / 2, top, zf), (px + pw / 2, top, zf), (px, top, tip)
            for quad in ([a, c, c2, a2], [c, b, b2, c2]):
                mb.face("castle", quad if face > 0 else quad[::-1])
            cap = [a2, c2, b2, (px, top + 0.9, zf)]
            for tri in ([cap[0], cap[1], cap[3]], [cap[1], cap[2], cap[3]]):
                mb.face("trim", tri if face > 0 else tri[::-1])
            mb.box("castle", (px, (DECK + 0.8) / 2, z + face * 2.62), 0.6, DECK - 0.4, 0.28, bevel=0.04)
    mb.shade = None
    for face in (-1, 1):
        zf = z + face * 2.42
        mb.box("trim", ((x0 + x1) / 2, DECK + 0.05, z + face * 2.62), x1 - x0, 0.22, 0.24, bevel=0.04)
        mb.box("castle", ((x0 + x1) / 2, DECK + 0.6, zf), x1 - x0, 0.9, 0.34)
        mb.box("trim", ((x0 + x1) / 2, DECK + 1.1, zf), x1 - x0, 0.14, 0.46, bevel=0.04)
        for i in range(bays + 1):
            mb.box("castle", (x0 + pitch * i, DECK + 0.75, zf), 0.62, 1.36, 0.56, bevel=0.06)
    mb.box("cobble", ((x0 + x1) / 2, DECK - 0.04, z), x1 - x0, 0.1, 4.8)
    mb.tint = (1.0, 1.0, 1.0)


def gatehouse(mb, x, z):
    """A bridge-end tower with a dark passage facing along the bridge."""
    mb.box("castle", (x, DECK / 2 + 4.6, z - 3.4), 4.0, DECK + 9.2, 3.0, bevel=0.1)
    mb.box("trim", (x, DECK + 6.9, z - 3.4), 4.4, 0.3, 3.4, bevel=0.06)
    mb.lathe("slate", (x, DECK + 9.2, z - 3.4), [(3.1, 0.0), (0.0, 4.8)], seg=4, phase=math.pi / 4, smooth=False)
    for y in (DECK + 2.0, DECK + 5.0):
        mb.box("window", (x - 0.8, y, z - 1.86), 0.5, 1.1, 0.05)
        mb.box("window", (x + 0.8, y, z - 1.86), 0.5, 1.1, 0.05)


def headlands(mb):
    """The banks the bridge lands on: walled ground reaching into the river on either side."""
    rng = random.Random(29)
    for side, edge in ((-1, HEADS[0]), (1, HEADS[1])):
        far = side * 130.0
        lo, hi = sorted((edge, far))
        mb.box("cobble", ((lo + hi) / 2, DECK - 1.6, (NEAR_QUAY - 8 + FAR_QUAY) / 2 - 2),
               hi - lo, 3.0, -FAR_QUAY + NEAR_QUAY - 8, skip=("y-",))
        # river face along x = edge
        mb.box("castle", (edge - side * 0.02, (DECK - 3.1) / 2, (NEAR_QUAY + FAR_QUAY) / 2), 0.9, DECK + 2.9,
               NEAR_QUAY - FAR_QUAY)
        mb.box("trim", (edge, DECK - 0.04, (NEAR_QUAY + FAR_QUAY) / 2), 1.2, 0.2, NEAR_QUAY - FAR_QUAY, bevel=0.04)
        z = NEAR_QUAY - 2.0
        while z > FAR_QUAY + 2:
            mb.box("castle", (edge - side * 0.45, 0.3, z), 0.5, DECK + 1.4, 0.9, bevel=0.06)
            z -= 6.0
        # sloping front down to the square's quay
        mb.box("castle", ((lo + hi) / 2, 0.0, NEAR_QUAY - 8.0), hi - lo, DECK - 0.2 + 2.6, 0.8)
        gatehouse(mb, edge + side * 2.4, BRIDGE_Z)
        for row, z in enumerate((-37.0, -55.0, -61.0, -31.0 - 6.0)):
            x = edge + side * (6.0 + row % 2 * 2.0)
            while abs(x) < 95:
                small_house(mb, x, DECK - 0.1, z + rng.uniform(-1.2, 1.2), rng.uniform(4.2, 5.6), rng.uniform(4.0, 5.0),
                            rng.uniform(3.4, 5.6), rng.uniform(-0.25, 0.25), rng)
                x += side * rng.uniform(5.8, 7.0)


def boats(mb):
    for x, z, yaw in ((-6.0, -31.0, 0.1), (3.5, -29.0, -0.2), (14.0, -34.0, 0.3), (18.0, -55.0, 0.4)):
        mb.push((x, RIVER_Y, z), yaw)
        mb.motion = "afloat_"
        hull = [(-2.2, 0.35), (-1.6, -0.05), (1.6, -0.05), (2.4, 0.5), (1.5, 0.3), (-1.7, 0.28)]
        mb.extrude("timber", [hull], (0, 0, 0), (1, 0, 0), (0, 1, 0), 1.0)
        for dx in (-0.9, -0.3, 0.35):
            mb.lathe("timber", (dx, 0.3, 0.05 * dx), [(0.2, 0.0), (0.27, 0.27), (0.2, 0.55)], seg=8)
        mb.box("timber", (1.1, 0.9, 0), 0.07, 1.4, 0.07)
        mb.motion = ""
        mb.pop()


def river_and_bridge(mb):
    water(mb)
    quay(mb, HEADS[0], QUAY_STEP_X, QUAY_LEFT, -1, SQUARE_Y)
    quay(mb, QUAY_STEP_X, 140.0, QUAY_RIGHT, -1, SQUARE_Y)
    quay(mb, HEADS[0], HEADS[1], FAR_QUAY, 1, -0.4)
    mb.box("stone_old", (QUAY_STEP_X - 0.45, -2.1, (QUAY_LEFT + QUAY_RIGHT) / 2), 0.9, 1.8, QUAY_RIGHT - QUAY_LEFT)
    # mooring posts and a sagging chain along the square's edge
    for x0, x1, z in ((HEADS[0] + 1.0, QUAY_STEP_X - 1.0, QUAY_LEFT + 0.35), (QUAY_STEP_X, 30.0, QUAY_RIGHT + 0.35)):
        x = x0
        while x <= x1:
            stairs = x0 == QUAY_STEP_X and 5.0 < x + 1.2 < 9.6  # the river stairs leave the edge here
            if not (stairs and x > 5.0):
                mb.box("stone_old", (x, SQUARE_Y + 0.35, z), 0.26, 0.7, 0.26, bevel=0.05)
            if x + 2.4 <= x1 and not stairs:
                pts = [(x + 2.4 * i / 6, SQUARE_Y + 0.6 - 0.22 * math.sin(math.pi * i / 6), z) for i in range(7)]
                mb.sweep("iron", pts, [(-0.02, -0.02), (0.02, -0.02), (0.02, 0.02), (-0.02, 0.02)], (0, 1, 0))
            x += 2.4
    bridge(mb)
    headlands(mb)
    boats(mb)


def collision(obb):
    for x, z, yaw, w, d, floors, _, _ in HOUSES:
        c, s = abs(math.cos(yaw)), abs(math.sin(yaw))
        obb((x, SQUARE_Y + 3.5, z), (w * c + d * s, 7.0, w * s + d * c))
    obb(((HEADS[0] + HEADS[1]) / 2, 1.8, BRIDGE_Z), (HEADS[1] - HEADS[0] + 1.2, 6.0, 5.2))
