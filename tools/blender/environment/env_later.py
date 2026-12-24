"""What Hugh's years have added: grown trees, creeper that has taken hold, new work and new trades."""
import math
import random

import env_arcade as A
import env_place as E
from env_common import MB

PI = math.pi
MOSSY = (0.66, 0.67, 0.55)  # pale stone after some twenty winters


def grown(P, asset, pos, yaw, factor=1.32):
    """A tree as it is in the early years, and the same tree grown for the later ones."""
    with P.during("spring", "autumn", "winter"):
        P.put(asset, pos, yaw)
    with P.during("later"):
        P.put(asset, pos, yaw, scale=factor)


def ivy(mb, path, facing, spread=0.22, per_metre=70):
    """Creeper up a wall along `path`, its leaves turned toward `facing`."""
    mb.rng = random.Random(int(abs(path[0][0] * 17 + path[0][2] * 31)) + 3)
    A.vine(mb, path, spread, per_metre, facing)


def trestle_boat(P, mb, x, z, yaw):
    """A new hull turned up on trestles, the boatwright's timber beside it."""
    mb.push((x, 0.0, z), yaw)
    for dx in (-1.1, 1.1):
        for sg in (-1, 1):
            E.beam(mb, "oak", (dx, 0.0, sg * 0.55), (dx, 0.72, sg * 0.25), 0.05, caps=True)
        E.beam(mb, "oak", (dx, 0.72, -0.5), (dx, 0.72, 0.5), 0.06, caps=True)
    keel = [(-2.3, 1.35), (-1.6, 1.62), (1.2, 1.62), (2.4, 1.2)]
    for sg in (-1, 1):  # lapped strakes from keel to gunwale
        rows = [keel] + [[(px * s, y - drop, sg * half * w) for (px, y), w in zip(keel, (0.4, 1.0, 1.0, 0.15))]
                         for s, drop, half in ((0.99, 0.14, 0.34), (0.98, 0.34, 0.6), (0.97, 0.6, 0.72))]
        rows[0] = [(px, y, 0.0) for px, y in keel]
        for k in range(3):
            for i in range(3):
                q = [rows[k][i], rows[k][i + 1], rows[k + 1][i + 1], rows[k + 1][i]]
                key, tint = "planks", ((1.0, 0.96, 0.86) if k % 2 else (0.82, 0.74, 0.62))
                mb.face(key, q[::sg], tint=tint)
                mb.face(key, q[::-sg], tint=(0.45, 0.4, 0.34))
    E.beam(mb, "oak", (-2.3, 1.36, 0), (-1.6, 1.64, 0), 0.05, caps=True)
    E.beam(mb, "oak", (-1.6, 1.64, 0), (1.2, 1.64, 0), 0.05, caps=True)
    E.beam(mb, "oak", (1.2, 1.64, 0), (2.4, 1.22, 0), 0.05, caps=True)
    for i in range(5):
        mb.box("planks", (0.1, 0.05 + 0.07 * i, 1.35 + 0.02 * (i % 2)), 3.2, 0.055, 0.5, bevel=0.01)
    mb.pop()
    c, s = abs(math.cos(yaw)), abs(math.sin(yaw))
    P.block(x, z, 4.6 * c + 3.0 * s, 4.6 * s + 3.0 * c, 0.0, 1.6)


def market_cross(P, mb, x, z, y):
    """A stone cross on three steps, raised in the square."""
    for i, r in enumerate((1.25, 0.9, 0.55)):
        mb.lathe("stone", (x, y + 0.22 * i, z), [(r, 0.0), (r, 0.18), (r - 0.04, 0.22), (0.0, 0.22)], seg=8,
                 smooth=False, phase=PI / 8)
    mb.box("trim", (x, y + 1.02, z), 0.46, 0.75, 0.46, bevel=0.06)
    mb.lathe("trim", (x, y + 1.38, z), [(0.2, 0.0), (0.15, 1.9), (0.24, 2.02), (0.17, 2.14)], seg=8, smooth=False)
    mb.box("trim", (x, y + 3.72, z), 0.14, 1.2, 0.14, bevel=0.03)
    mb.box("trim", (x, y + 3.9, z), 0.78, 0.14, 0.14, bevel=0.03)
    mb.lathe("gold", (x, y + 3.5, z), [(0.0, 0.0), (0.13, 0.08), (0.0, 0.16)], seg=8)
    P.block_round(x, z, 1.25, y, 1.6)


def thicker_creeper(mb):
    """The arcade's creeper after years unpruned: higher over the wall, along the rail and up the far pier."""
    mb.shade = None
    mb.rng = random.Random(77)
    front = (-A.STUB_DIR[2], 0.0, A.STUB_DIR[0])
    if front[2] < 0:
        front = (-front[0], 0.0, -front[2])
    f = A.stub_point
    A.vine(mb, [f(2.3, 3.2, 0.04), f(1.8, 3.8, 0.04), f(1.0, 3.7, 0.06), f(0.4, 3.9, 0.1)], 0.16, 110, front)
    A.vine(mb, [f(1.9, 0.0, 0.04), f(1.6, 0.9, 0.05), f(1.75, 1.7, 0.05), f(1.55, 2.5, 0.04)], 0.11, 90, front)
    A.vine(mb, [f(0.9, 0.0, 0.05), f(0.7, 0.55, 0.07), f(0.95, 0.9, 0.06)], 0.1, 90, front)
    for x, z in ((-2.4, 0.46),):
        a = A.world(x, 0.0, z)
        A.vine(mb, [a, (a[0] + 0.1, 1.1, a[2] + 0.03), (a[0] - 0.05, 2.2, a[2] + 0.02), (a[0] + 0.08, 3.1, a[2])],
               0.09, 90, (0.45, 0, 0.9))


def new_tower(mb, x, y, z):
    """A bell tower going up across the river, still caged in its scaffold."""
    mb.box("castle", (x, y + 8.0, z), 4.6, 16.0, 4.6, bevel=0.1)
    for h in (4.0, 9.0, 14.0, 16.0):
        mb.box("trim", (x, y + h, z), 5.0, 0.35, 5.0, bevel=0.06)
    for h in (6.4, 11.4):
        for dx in (-0.9, 0.9):
            mb.box("window", (x + dx, y + h, z + 2.31), 0.6, 2.0, 0.06)
    for sx in (-1, 1):
        for sz in (-1, 1):
            mb.box("castle", (x + sx * 1.8, y + 17.4 + 0.5 * (sx > 0), z + sz * 1.8), 1.0, 2.6 + sx, 1.0)
            E.beam(mb, "planks", (x + sx * 2.9, y, z + sz * 2.9), (x + sx * 2.9, y + 22.0, z + sz * 2.9), 0.14)
    for h in (13.0, 17.0, 20.5):
        for a, b in (((-1, 1), (1, 1)), ((1, 1), (1, -1)), ((1, -1), (-1, -1)), ((-1, -1), (-1, 1))):
            E.beam(mb, "planks", (x + 2.9 * a[0], y + h, z + 2.9 * a[1]), (x + 2.9 * b[0], y + h, z + 2.9 * b[1]), 0.1)
        mb.box("planks", (x, y + h + 0.12, z + 2.6), 5.8, 0.1, 0.8)
    E.beam(mb, "planks", (x + 2.9, y + 20.5, z + 2.9), (x + 7.0, y + 23.0, z + 2.9), 0.16)  # the hoist
    E.beam(mb, "bark", (x + 6.9, y + 22.9, z + 2.9), (x + 6.9, y + 15.0, z + 2.9), 0.05)
    mb.box("stone", (x + 6.9, y + 14.6, z + 2.9), 1.0, 0.7, 0.8, bevel=0.05)
