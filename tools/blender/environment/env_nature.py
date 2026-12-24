"""Autumn trees: a trunk and boughs, and a crown of many alpha-cut clumps of leaves. Two near kinds that are
placed again and again, and one very light kind for the wooded hill."""
import math
import random

from env_common import MB, add, sub, mul, norm, cross


def clump(mb, c, size, outward, tint, rng, lean=0.0):
    """One clump card, shown from both sides, lit as if it faced out of the crown."""
    n = norm(add((rng.uniform(-1, 1), rng.uniform(-0.4, 1), rng.uniform(-1, 1)), mul(outward, 1.3 + lean)))
    right = norm(cross((0.1, 1.0, 0.05), n))
    up = norm(cross(n, right))
    r, u = mul(right, size), mul(up, size)
    if sum(n[k] * outward[k] for k in range(3)) < 0:
        u = mul(u, -1)  # wind it so that the front, which keeps the outward light, faces out of the crown
    heart = add(c, mul(n if sum(n[k] * outward[k] for k in range(3)) >= 0 else mul(n, -1), size * 0.55))
    pts = [sub(sub(c, r), u), sub(add(c, r), u), add(add(c, r), u), add(sub(c, r), u), heart]
    lit = [norm(add(outward, (0, 0.7, 0)))] * 5
    uv = [(0, 1), (1, 1), (1, 0), (0, 0), (0.5, 0.5)]
    if rng.random() < 0.5:
        uv = [(1, 1), (0, 1), (0, 0), (1, 0), (0.5, 0.5)]
    mb.mesh("canopy", pts, [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)], normals=lit, uvs=uv, tint=tint)


def tree(name, seed, radius, crown_h, trunk_h, count, card):
    mb = MB(name)
    rng = random.Random(seed)
    mb.lathe("bark", (0, 0, 0), [(0.42, -0.3), (0.24, 0.5), (0.18, trunk_h), (0.10, trunk_h + crown_h * 0.4)],
             seg=8)
    centre = (0.0, trunk_h + crown_h * 0.5, 0.0)
    for i in range(6):
        a = 2 * math.pi * i / 6 + rng.uniform(-0.3, 0.3)
        tip = (math.cos(a) * radius * 0.65, trunk_h + crown_h * rng.uniform(0.3, 0.8), math.sin(a) * radius * 0.65)
        mb.sweep("bark", [(0, trunk_h * 0.85, 0), mul(add(tip, (0, trunk_h, 0)), 0.5), tip],
                 [(-0.06, -0.06), (0.06, -0.06), (0.06, 0.06), (-0.06, 0.06)], (0, 0, 1))
    for i in range(count):
        v = rng.uniform(-1, 1)
        a = rng.uniform(0, 2 * math.pi)
        rr = rng.random() ** 0.35
        flat = math.sqrt(1 - v * v)
        d = (flat * math.cos(a), v, flat * math.sin(a))
        p = (d[0] * radius * rr, centre[1] + d[1] * crown_h * 0.5 * rr, d[2] * radius * rr)
        k = 0.55 + 0.45 * (0.5 + 0.5 * v) * rr + rng.uniform(-0.08, 0.08)
        clump(mb, p, card * rng.uniform(0.75, 1.2), norm(d), (k, k, k), rng)
    mb.export()
    return mb.triangles()


def grove(name):
    """A handful of small crowns for the hill and the far bank: a few crossed cards each."""
    mb = MB(name)
    rng = random.Random(41)
    colours = [(1.0, 1.0, 1.0), (0.62, 0.95, 0.7), (0.34, 0.62, 0.55), (0.30, 0.55, 0.55), (0.85, 1.0, 0.75)]
    for k in range(9):
        x, z = rng.uniform(-6.0, 6.0), rng.uniform(-4.5, 4.5)
        h = rng.uniform(3.8, 6.4)
        r = h * 0.42
        col = colours[rng.randrange(len(colours))]
        for i in range(3):
            a = 2 * math.pi * i / 3 + rng.uniform(-0.3, 0.3)
            d = (math.cos(a), 0.0, math.sin(a))
            p = (x + rng.uniform(-0.4, 0.4), h * 0.55 + rng.uniform(-0.3, 0.5), z + rng.uniform(-0.4, 0.4))
            clump(mb, p, r * rng.uniform(0.8, 1.1), d, col, rng, 2.5)
        clump(mb, (x, h * 0.78, z), r * 0.75, (0.1, 1.0, 0.1), col, rng, 2.5)  # the crown's head
    mb.export()
    return mb.triangles()


def build_all():
    return {"tree_a": tree("tree_a", 7, 3.0, 4.6, 2.4, 170, 0.62), "grove": grove("grove")}
