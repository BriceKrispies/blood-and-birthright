"""What a hard month brings out: shutters closed, braziers lit, wood stacked, goods covered. Objects only; the
game lays the snow and strips the leaves."""
import math
import random

import env_city as C
import env_country as R
import env_place as E

PI = math.pi
SLATE = (0.55, 0.5, 0.44)
HOT = (0.6, 0.55, 0.5)  # low enough that no snow settles on a fire


def brazier(P, mb, x, z, y=0.0, seed=0, block=True):
    """An iron basket of coals on three legs, burning."""
    rng = random.Random(900 + seed)
    for k in range(3):
        a = 2 * PI * k / 3 + 0.3
        E.beam(mb, "iron", (x + 0.3 * math.cos(a), y, z + 0.3 * math.sin(a)),
               (x + 0.16 * math.cos(a), y + 0.62, z + 0.16 * math.sin(a)), 0.018)
    mb.lathe("iron", (x, y + 0.58, z), [(0.14, 0.0), (0.27, 0.12), (0.3, 0.26)], seg=12, cap=False)
    mb.lathe("iron", (x, y + 0.58, z), [(0.28, 0.25), (0.25, 0.12), (0.0, 0.05)], seg=12, cap=False)
    mb.lathe("ember", (x, y + 0.72, z), [(0.24, 0.0), (0.12, 0.08), (0.0, 0.11)], seg=9, tint=HOT)
    for i in range(5):
        a = 2 * PI * i / 5
        r = 0.11 if i else 0.0
        E.flames(mb, x + r * math.cos(a), y + 0.76, z + r * math.sin(a), rng.uniform(0.18, 0.34), rng, 0.055)
    if block:
        P.block_round(x, z, 0.32, y, 1.0)


def woodpile(P, mb, x, z, yaw=0.0, y=0.0, length=1.6, rows=3, block=True):
    """Split logs stacked with their ends out (+z and -z before yaw, degrees), between two stakes."""
    mb.push((x, y, z), math.radians(yaw))
    n = int(length / 0.22)
    for row in range(rows):
        for i in range(n - row):
            px = -length / 2 + 0.11 + 0.11 * row + 0.22 * i
            R.log(mb, (px, 0.11 + 0.19 * row, -0.32), (px, 0.11 + 0.19 * row, 0.32), 0.105, seg=9)
    for sg in (-1, 1):
        mb.box("oak", (sg * (length / 2 + 0.05), 0.4, 0.0), 0.07, 0.8, 0.07)
    mb.pop()
    if block:
        c, s = abs(math.cos(math.radians(yaw))), abs(math.sin(math.radians(yaw)))
        P.block(x, z, (length + 0.2) * c + 0.65 * s, (length + 0.2) * s + 0.65 * c, y, 0.8)


def shutters(mb, windows, keep=lambda at: True):
    """Board shutters closed over the casements for which `keep(position)` is true."""
    for at, yaw, w, h in windows:
        if not keep(at):
            continue
        mb.push(at, math.radians(yaw))
        for sg in (-1, 1):
            mb.box("planks", (sg * (w + 0.06) / 4, 0.0, 0.13), (w + 0.06) / 2 - 0.012, h + 0.1, 0.035, skip=("z-",))
            for yy in (-h * 0.3, h * 0.3):
                mb.box("iron", (sg * (w + 0.06) / 4, yy, 0.152), (w + 0.06) / 2 - 0.06, 0.035, 0.008, skip=("z-",))
        mb.pop()


def cover(mb, x, y, z, yaw, w, d, hang=0.35, tint=SLATE, seed=0):
    """A cloth thrown over goods whose top is at height y: slack on top, falling at the sides, roped down."""
    rng = random.Random(700 + seed)
    mb.push((x, y, z), math.radians(yaw))
    nx, nz = 8, 6
    lumps = [[rng.uniform(0.0, 0.09) for _ in range(nx + 1)] for _ in range(nz + 1)]
    xs = [-w / 2 - 0.05] + [-w / 2 + w * i / (nx - 2) for i in range(nx - 1)] + [w / 2 + 0.05]
    zs = [-d / 2 - 0.05] + [-d / 2 + d * j / (nz - 2) for j in range(nz - 1)] + [d / 2 + 0.05]
    verts = []
    for j, pz in enumerate(zs):
        for i, px in enumerate(xs):
            edge = i in (0, nx) or j in (0, nz)
            yy = -hang + rng.uniform(-0.06, 0.06) if edge else 0.02 + lumps[j][i]
            verts.append((px, yy, pz))
    tris = []
    for j in range(nz):
        for i in range(nx):
            a = j * (nx + 1) + i
            tris += [(a, a + nx + 1, a + nx + 2), (a, a + nx + 2, a + 1)]
    mb.mesh("cloth", verts, tris, tint=tint)
    for px in (-w * 0.28, w * 0.28):  # ropes across
        path = [(px, -hang, -d / 2 - 0.07), (px, 0.1, -d / 2 - 0.02), (px, 0.14, 0.0), (px, 0.1, d / 2 + 0.02),
                (px, -hang, d / 2 + 0.07)]
        mb.sweep("bark", path, [(-0.012, 0.0), (0.0, -0.012), (0.012, 0.0), (0.0, 0.012)], (1, 0, 0))
    mb.pop()


def shuttered(mb, keep=lambda at: True):
    """Shutters over every casement built so far that passes `keep`."""
    shutters(mb, C.WINDOWS, keep)


def cart(P, mb, x, y, z, yaw, load="sacks", seed=0, later="sacks"):
    """A cart laden in the open months and roped under a cloth in winter. yaw in radians, as E.cart."""
    E.cart(mb, x, y, z, yaw)
    if load == "sacks":
        with P.during("spring", "autumn", *(("later",) if later == "sacks" else ())):
            goods = P.mb("loads")
            goods.push((x, y, z), yaw)
            for dx, dz, s in ((-0.25, -0.55, 1.0), (0.25, -0.35, 0.9), (-0.2, 0.15, 0.95), (0.24, 0.45, 1.0),
                              (0.0, -0.1, 0.85)):
                E.sack(goods, dx, 0.78 + (0.2 if dx == 0.0 else 0.0), dz, s)
            goods.pop()
    if later == "timber":  # the trade has changed: sawn boards where the grain rode
        with P.during("later"):
            boards = P.mb("later_loads")
            boards.push((x, y, z), yaw)
            for i in range(8):
                boards.box("planks", (-0.33 + 0.22 * (i % 4), 0.84 + 0.1 * (i // 4), 0.1 * (i % 3) - 0.1), 0.19, 0.08,
                           2.2, bevel=0.01)
            boards.pop()
    with P.during("winter"):
        cover(P.mb("winter_loads"), x, y + 1.3, z, math.degrees(yaw), 1.1, 1.8, 0.5, seed=seed)
