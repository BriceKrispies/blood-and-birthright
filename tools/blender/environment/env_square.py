"""The market square: cobbles, the herald's stage, striped stalls with heaped fruit, casks, spears and the
two ochre lion banners."""
import math

import env_winter

from env_common import MB, rot_y, add, sub, mul, norm, length
from env_arcade import hang
from env_city import QUAY_LEFT, QUAY_RIGHT, QUAY_STEP_X

SQUARE_Y = -1.2
PLATFORM = (5.5, -13.0)
DECK = 1.8  # deck height above the square
LION_POLES = [(2.55, -11.9), (7.85, -12.3)]
# (x, z, yaw, width)
STALLS = [(5.75, -4.7, -0.28, 2.6), (-0.8, -12.6, 0.15, 3.0), (-4.6, -9.4, 0.3, 2.8), (-8.8, -13.0, 0.45, 3.0),
          (12.2, -10.4, -0.5, 2.8), (12.9, -15.6, -0.35, 3.0)]
CRATES = [(3.45, -2.65, -0.1), (4.4, -2.35, -0.35), (4.9, -3.4, 0.15), (2.7, -5.6, 0.4), (-4.2, -7.6, 0.2),
          (10.6, -9.0, -0.4)]
CASKS = [(8.4, -5.8), (9.0, -6.4), (-2.6, -10.8), (8.6, -13.6), (-10.4, -8.2), (3.0, -14.6)]


def _vary(mb, lo=0.82, hi=1.0):
    mb.shade = lambda p, n: lo + (hi - lo) * (0.5 + 0.5 * math.sin(p[0] * 0.53 + 1.7 * math.sin(p[2] * 0.21))
                                              * math.cos(p[2] * 0.47 - p[0] * 0.11))


def ground(mb):
    _vary(mb, 0.66, 0.96)
    step = 2.0
    cells = {}
    verts, tris = [], []

    def v(x, z):
        if (x, z) not in cells:
            cells[(x, z)] = len(verts)
            verts.append((x, SQUARE_Y, z))
        return cells[(x, z)]

    for i in range(-18, 20):
        for j in range(-13, 13):
            x0, x1, z0, z1 = i * step, (i + 1) * step, j * step, (j + 1) * step
            x0, x1 = max(x0, -34.0), min(x1, 38.0)
            quay = QUAY_LEFT if x0 < QUAY_STEP_X else QUAY_RIGHT
            z0 = max(z0, quay)
            if x1 <= x0 or z1 <= z0:
                continue
            # a row of its own along the quay, so that the coping's shade stays a narrow strip
            rows = [z0, quay + 0.3, quay + 0.85, z1] if z0 == quay and z1 - quay > 1.0 else [z0, z1]
            for za, zb in zip(rows, rows[1:]):
                a, b, c, d = v(x0, za), v(x0, zb), v(x1, zb), v(x1, za)
                tris += [(a, b, c), (a, c, d)]
    mb.mesh("cobble", verts, tris, normals=[(0, 1, 0)] * len(verts))
    # plain ground beyond the houses, so that no gap between them opens onto nothing
    mb.shade = lambda p, n: 0.55
    for x0, x1, z0, z1 in ((-150.0, -34.0, QUAY_LEFT, 120.0), (38.0, 150.0, QUAY_RIGHT, 120.0),
                           (-34.0, 38.0, 26.0, 120.0)):
        mb.face("cobble", [(x0, SQUARE_Y, z0), (x0, SQUARE_Y, z1), (x1, SQUARE_Y, z1), (x1, SQUARE_Y, z0)])
    mb.shade = None


def post(mb, key, a, b, r):
    mb.sweep(key, [a, b], [(-r, -r), (r, -r), (r, r), (-r, r)], (0, 0, 1) if abs(a[0] - b[0]) + abs(a[2] - b[2])
             < 0.01 else (0, 1, 0), caps=True)


def platform(mb):
    x, z = PLATFORM
    mb.push((x, SQUARE_Y, z))
    W, D = 3.0, 2.4
    k = 0.9
    for px in (-W / 2, 0.0, W / 2):
        for pz in (-D / 2, D / 2):
            top = DECK + (1.12 if px else 0.0)
            mb.box("oak", (px, top / 2, pz), 0.17, top, 0.17, bevel=0.02)
    for pz in (-D / 2, D / 2):
        for y in (0.14, DECK - 0.22):
            mb.box("oak", (0, y, pz), W, 0.13, 0.11, bevel=0.015)
        for half in (-1, 1):
            for sg in (-1, 1):
                mb.box("oak", (half * W / 4, DECK / 2 - 0.04, pz), math.hypot(W / 2, DECK - 0.4), 0.08, 0.06,
                       rz=sg * math.atan2(DECK - 0.4, W / 2))
    for px in (-W / 2, W / 2):
        for y in (0.14, DECK - 0.22):
            mb.box("oak", (px, y, 0), 0.11, 0.13, D, bevel=0.015)
        for sg in (-1, 1):
            mb.box("oak", (px, DECK / 2 - 0.04, 0), 0.06, 0.08, math.hypot(D, DECK - 0.4),
                   rx=sg * math.atan2(DECK - 0.4, D))
    for i in range(11):
        bz = -D / 2 - 0.02 + (D + 0.04) * (i + 0.5) / 11
        k = 0.8 + 0.3 * mb.rng.random()
        mb.box("oak", (0, DECK - 0.04, bz), W + 0.34, 0.08, (D + 0.04) / 11 - 0.012, bevel=0.01, tint=(k, k, k))
    # rails: top and middle rail with turned uprights on three sides and the front
    for ax, fixed, lo, hi in (("x", -D / 2, -W / 2, W / 2), ("x", D / 2, -W / 2, W / 2), ("z", W / 2, -D / 2, D / 2),
                              ("z", -W / 2, -D / 2, -0.2)):
        mid, ln = (lo + hi) / 2, hi - lo
        for y, t in ((DECK + 1.05, 0.11), (DECK + 0.28, 0.07)):
            mb.box("oak", (mid, y, fixed) if ax == "x" else (fixed, y, mid), ln if ax == "x" else 0.10, t,
                   0.10 if ax == "x" else ln, bevel=0.015)
        n = int(ln / 0.33)
        for i in range(1, n):
            u = lo + ln * i / n
            mb.box("oak", (u, DECK + 0.66, fixed) if ax == "x" else (fixed, DECK + 0.66, u), 0.06, 0.72, 0.06)
    # stair on the left
    for i in range(7):
        sx = -W / 2 - 0.16 - 0.26 * (6 - i)
        h = DECK * (i + 1) / 8
        mb.box("oak", (sx, h - 0.03, 0.55), 0.30, 0.06, 0.95, bevel=0.01)
    for pz in (0.07, 1.03):
        post(mb, "oak", (-W / 2 - 1.85, 0.05, pz), (-W / 2 - 0.05, DECK - 0.1, pz), 0.05)
        post(mb, "oak", (-W / 2 - 1.85, 1.0, pz), (-W / 2 - 0.05, DECK + 1.0, pz), 0.04)
        post(mb, "oak", (-W / 2 - 1.80, 0.0, pz), (-W / 2 - 1.80, 1.0, pz), 0.05)
    mb.pop()


def _dome(seg, lats):
    """A ball without its underside, which a heap hides: an apex and rings of `seg` down to below the middle."""
    verts = [(0.0, 1.0, 0.0)]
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


_DOME = _dome(8, (44.0, -18.0))
_DOME_FAR = _dome(6, (38.0, -25.0))


def fruit(mb, c, r, colour):
    """A small round fruit, smoothly lit; rounder in outline where the opening camera is close."""
    at = mb._xf(c)
    verts, tris = _DOME if math.hypot(at[0] - 0.8, at[2] - 2.3) < 14.0 else _DOME_FAR
    mb.mesh("paint", [add(c, mul(d, r * 1.05)) for d in verts], tris, normals=verts, tint=colour)


RED = (0.55, 0.06, 0.03)
ORANGE = (0.82, 0.36, 0.04)
GREEN = (0.36, 0.46, 0.07)
GRAPE = (0.16, 0.05, 0.19)
WHITE_GRAPE = (0.52, 0.56, 0.18)


def heap(mb, cx, y, cz, w, d, kind, height):
    """A mounded heap of fruit filling a w by d box."""
    r = 0.038 if kind in (GRAPE, WHITE_GRAPE) else 0.062
    layer = 0
    while True:
        lw, ld = w - layer * r * 3.0, d - layer * r * 3.0
        if lw < r * 2 or ld < r * 2 or layer * r * 1.55 > height:
            break
        nx, nz = max(1, int(lw / (r * 1.9))), max(1, int(ld / (r * 1.9)))
        top_layer = (w - (layer + 1) * r * 3.0) < r * 2 or (d - (layer + 1) * r * 3.0) < r * 2 \
            or (layer + 1) * r * 1.55 > height
        for i in range(nx):
            for j in range(nz):
                edge = i in (0, nx - 1) or j in (0, nz - 1)
                if not (edge or top_layer):
                    continue
                k = 0.75 + 0.5 * mb.rng.random()
                p = (cx - lw / 2 + lw * (i + 0.5) / nx + mb.rng.uniform(-0.012, 0.012), y + layer * r * 1.55,
                     cz - ld / 2 + ld * (j + 0.5) / nz + mb.rng.uniform(-0.012, 0.012))
                fruit(mb, p, r * mb.rng.uniform(0.85, 1.1), (kind[0] * k, kind[1] * k, kind[2] * k))
        layer += 1


def basket(mb, x, y, z, w, d, h, kind):
    """A slatted, flared crate brimming with fruit."""
    for i in range(3):
        yy = y + h * (i + 0.5) / 3
        g = 1.0 + 0.08 * i / 3
        for sg in (-1, 1):
            mb.box("bark", (x, yy, z + sg * d / 2 * g), w * g, h / 3 - 0.02, 0.025, tint=(1.0, 0.95, 0.85))
            mb.box("bark", (x + sg * w / 2 * g, yy, z), 0.025, h / 3 - 0.02, d * g)
    for sx in (-1, 1):
        for sz in (-1, 1):
            mb.box("bark", (x + sx * w / 2 * 1.04, y + h / 2, z + sz * d / 2 * 1.04), 0.05, h + 0.02, 0.05)
    mb.box("paint", (x, y + h - 0.06, z), w * 0.96, 0.02, d * 0.96, tint=(0.1, 0.06, 0.03))
    heap(mb, x, y + h - 0.01, z, w * 0.94, d * 0.94, kind, 0.2)


def pot(mb, x, y, z, h, tint):
    mb.lathe("paint", (x, y, z), [(0.0, 0.0), (h * 0.24, 0.01), (h * 0.4, h * 0.34), (h * 0.3, h * 0.66),
                                  (h * 0.14, h * 0.82), (h * 0.19, h), (0.0, h * 0.93)], seg=8, tint=tint)


def wares(mb, x, y, z, w, kind):
    """What a later year sells: crocks and jugs, or bolts of dyed cloth."""
    if kind % 2:
        for i in range(int(w / 0.24)):
            pot(mb, x - w / 2 + 0.14 + 0.24 * i, y, z + 0.14 * (i % 2) - 0.07, 0.24 + 0.08 * (i % 3),
                ((0.42, 0.17, 0.08), (0.5, 0.3, 0.14), (0.2, 0.24, 0.22))[i % 3])
    else:
        dyes = ((0.16, 0.24, 0.45), (0.5, 0.12, 0.08), (0.6, 0.45, 0.14), (0.2, 0.34, 0.2), (0.72, 0.68, 0.56))
        for row in range(2):
            for i in range(int(w / 0.2) - row):
                px = x - w / 2 + 0.11 + 0.1 * row + 0.2 * i
                mb.sweep("paint", [(px, y + 0.09 + 0.16 * row, z - 0.34), (px, y + 0.09 + 0.16 * row, z + 0.34)],
                         [(0.09 * math.cos(a * math.pi / 4), 0.09 * math.sin(a * math.pi / 4)) for a in range(8)],
                         (0, 1, 0), smooth=True, tint=dyes[(i + 2 * row + kind) % 5])


def stall(mb, goods, shut, later, x, z, yaw, W, kinds, trade=0):
    D = 1.9
    front, back = 2.55, 2.95
    for part in (mb, goods, later):
        part.push((x, SQUARE_Y, z), yaw)
    at = mb._xf((0.0, 1.03, 0.35))
    env_winter.cover(shut, at[0], at[1], at[2], math.degrees(yaw), W - 0.05, 1.04, 0.42, seed=trade)
    for sx in (-W / 2, W / 2):
        mb.box("timber", (sx, front / 2, D / 2), 0.09, front, 0.09, bevel=0.012)
        mb.box("timber", (sx, back / 2, -D / 2), 0.09, back, 0.09, bevel=0.012)
    for pz, y in ((D / 2, front), (-D / 2, back)):
        mb.box("timber", (0, y - 0.05, pz), W, 0.08, 0.08)
    # counter, hung with cloth
    mb.box("timber", (0, 0.92, 0.35), W - 0.05, 0.08, 1.0, bevel=0.015)
    mb.box("planks", (0, 0.46, 0.83), W - 0.1, 0.84, 0.03, tint=(0.92, 0.88, 0.80))
    for i, kind in enumerate(kinds):
        bw = (W - 0.15) / len(kinds)
        basket(goods, -W / 2 + 0.08 + bw * (i + 0.5), 0.96, 0.4, bw - 0.08, 0.62, 0.2, kind)
    wares(later, 0.0, 0.96, 0.35, W - 0.4, trade)
    # goods hanging from the front beam
    for i in range(int(W / 0.22)):
        px = -W / 2 + 0.15 + 0.22 * i
        drop = 0.065 * (2 + i % 3) + 0.07
        goods.box("bark", (px + 0.005, front - 0.07 - drop / 2, D / 2 - 0.04), 0.008, drop, 0.008, skip=("y-", "y+"))
        for j in range(3 + i % 3):
            fruit(goods, (px + 0.01 * (j % 2), front - 0.12 - 0.065 * j, D / 2 - 0.04), 0.042,
                  (0.62, 0.45, 0.12) if i % 2 else (0.45, 0.12, 0.06))
    # sagging striped awning with a scalloped valance
    cols, rows = 14, 6
    ow, z0, z1 = W / 2 + 0.22, -D / 2 - 0.12, D / 2 + 0.38

    def roof(u, v):
        sag = 0.09 * math.sin(math.pi * v) + 0.035 * math.sin(u * math.pi * 3) ** 2 * math.sin(math.pi * v)
        return (-ow + 2 * ow * u, back + 0.04 + (front - 0.04 - back) * v - sag, z0 + (z1 - z0) * v)

    verts, uvs, tris = [], [], []
    for j in range(rows + 1):
        for i in range(cols + 1):
            p = roof(i / cols, j / rows)
            verts.append(p)
            uvs.append((p[0] / 1.6, (p[2]) / 1.6))
    for j in range(rows):
        for i in range(cols):
            a = j * (cols + 1) + i
            tris += [(a, a + cols + 1, a + cols + 2), (a, a + cols + 2, a + 1)]
    mb.mesh("stripe", verts, tris, uvs=uvs)
    for i in range(cols * 2):
        u0, u1 = i / (cols * 2), (i + 1) / (cols * 2)
        a, b = roof(u0, 1.0), roof(u1, 1.0)
        um = (u0 + u1) / 2
        m = roof(um, 1.0)
        pts = [a, (a[0], a[1] - 0.17, a[2] + 0.01), (m[0], m[1] - 0.29, m[2] + 0.015),
               (b[0], b[1] - 0.17, b[2] + 0.01), b]
        mb.mesh("stripe", pts, [(0, 1, 2), (0, 2, 3), (0, 3, 4)], uvs=[(p[0] / 1.6, p[1] / 1.6) for p in pts])
    for part in (mb, goods, later):
        part.pop()


def cask(mb, x, z):
    mb.lathe("timber", (x, SQUARE_Y, z), [(0.27, 0.0), (0.34, 0.2), (0.36, 0.42), (0.34, 0.64), (0.27, 0.84)], seg=12)
    for y, r in ((0.07, 0.293), (0.27, 0.352), (0.57, 0.352), (0.77, 0.293)):
        mb.lathe("iron", (x, SQUARE_Y, z), [(r, y - 0.02), (r + 0.004, y + 0.02)], seg=12, cap=False)


def spear(mb, x, z, lean=0.0, top=3.3, pennon=None):
    a = (x, SQUARE_Y, z)
    b = (x + lean, SQUARE_Y + top, z - lean * 0.4)
    post(mb, "timber", a, b, 0.022)
    mb.lathe("steel", b, [(0.028, 0.0), (0.05, 0.1), (0.0, 0.36)], seg=4, smooth=False)
    if pennon:
        d = norm(sub(b, a))
        p = sub(b, mul(d, 0.05))
        q = sub(b, mul(d, 0.42))
        tip = (p[0] + 0.55, p[1] - 0.22, p[2])
        mb.face("paint", [p, q, tip], tint=pennon)
        mb.face("paint", [p, tip, q], tint=pennon)


def lion_banner(mb, x, z):
    pole = 5.3
    post(mb, "timber", (x, SQUARE_Y, z), (x, SQUARE_Y + pole, z), 0.045)
    mb.lathe("gold", (x, SQUARE_Y + pole, z), [(0.04, 0.0), (0.09, 0.08), (0.03, 0.16), (0.06, 0.24), (0.0, 0.42)],
             seg=8)
    mb.box("stone_old", (x, SQUARE_Y + 0.12, z), 0.5, 0.24, 0.5, bevel=0.04)
    hang(mb, "banner_lion", (x, SQUARE_Y + pole - 0.22, z + 0.16), (1, 0, 0), 1.05, 2.05, notch=0.28, back=0.16,
         wave_scale=0.6)


SEASONAL = {}  # filled by build_all: what of the square changes with the date


def build_all():
    ground_mb = MB("square_ground")
    ground(ground_mb)
    mb = MB("square_furniture")
    goods, shut, later = MB("square_goods"), MB("square_covers"), MB("square_wares")
    SEASONAL.update({("spring", "autumn"): [goods], ("winter",): [shut], ("later",): [later]})
    platform(mb)
    kinds = [[RED, GRAPE, ORANGE], [GREEN, RED, ORANGE], [ORANGE, GREEN], [RED, GRAPE, GREEN], [WHITE_GRAPE, RED],
             [ORANGE, RED, GREEN], [GREEN, GRAPE]]
    for n, ((x, z, yaw, w), k) in enumerate(zip(STALLS, kinds)):
        stall(mb, goods, shut, later, x, z, yaw, w, k, n)
    for i, (x, z, yaw) in enumerate(CRATES):
        mb.push((x, SQUARE_Y, z), yaw)
        high = (1.48, 1.36, 1.2)[i] if i < 3 else 0.0
        if high:
            mb.box("timber", (0, high / 2, 0), 0.8, high, 0.56, bevel=0.03)
        goods.push((x, SQUARE_Y, z), yaw)
        basket(goods, 0, high, 0, 0.82, 0.6, 0.36, [RED, GRAPE, WHITE_GRAPE, ORANGE, GREEN, RED][i])
        goods.pop()
        env_winter.cover(shut, x, SQUARE_Y + high + 0.3, z, math.degrees(yaw), 0.86, 0.62, 0.34, seed=20 + i)
        later.push((x, SQUARE_Y, z), yaw)
        wares(later, 0.0, high, 0.0, 0.74, i + 1)
        later.pop()
        mb.pop()
    for x, z in CASKS:
        cask(mb, x, z)
    colours = [(0.6, 0.06, 0.04), None, (0.8, 0.55, 0.08), None]
    spots = [(3.4, -13.9), (7.3, -13.8), (8.9, -12.6), (9.6, -13.3), (10.4, -11.4), (3.9, -15.4), (8.0, -15.6),
             (1.6, -14.8), (-2.2, -15.2)]
    for i, (x, z) in enumerate(spots):
        spear(mb, x, z, lean=0.05 * ((i * 5) % 3 - 1), top=3.0 + 0.14 * ((i * 7) % 5), pennon=colours[i % 4])
    for x, z in LION_POLES:
        lion_banner(mb, x, z)
    return [ground_mb, mb]


def collision(obb):
    def turned(x, z, yaw, w, d, h):
        c, s = abs(math.cos(yaw)), abs(math.sin(yaw))
        obb((x, SQUARE_Y + h / 2, z), (w * c + d * s, h, w * s + d * c))

    x, z = PLATFORM
    obb((x, SQUARE_Y + (DECK + 1.1) / 2, z), (3.2, DECK + 1.1, 2.6))
    obb((x - 2.45, SQUARE_Y + 0.9, z + 0.55), (1.9, 1.8, 1.1))
    for x, z, yaw, w in STALLS:
        turned(x, z, yaw, w, 1.9, 2.6)
    for x, z, yaw in CRATES:
        turned(x, z, yaw, 0.9, 0.66, 2.0)
    for x, z in CASKS:
        obb((x, SQUARE_Y + 0.45, z), (0.65, 0.9, 0.65))
    for x, z in LION_POLES:
        obb((x, SQUARE_Y + 1.5, z), (0.45, 3.0, 0.45))
