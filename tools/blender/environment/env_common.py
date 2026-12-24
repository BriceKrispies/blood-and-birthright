"""Shared mesh builder and GLB writer for the Crownmarket environment kit.

Everything is authored in glTF space: +Y up, metres, +X right, -Z away from the opening camera. The builder
keeps its own vertex lists and writes the GLB itself, so that UVs, normals and vertex colours reach the game
exactly as made here. Texture coordinates are projected in the same space as the positions.

Vertex colour multiplies the texture in the game's shader. It carries weathering, block-to-block variation
and soft shading. Alpha is 1 (fixed in the wind) in models set down many times, and the height above the ground in
what is built where it stands: see env_high.py.
"""
import io
import json
import contextlib
import math
import os
import random
import struct
import zlib

import numpy as np
import bpy  # noqa: F401  (makes mathutils importable)
from mathutils import Vector
from mathutils.geometry import tessellate_polygon

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
TEX_DIR = os.path.join(ROOT, "art", "environment", "textures")
ASSET_DIR = os.path.join(ROOT, "assets", "environment")
PREVIEW_DIR = os.path.join(ROOT, "art", "environment", "previews")


def _pbr(tex, tile, rough=0.85, **kw):
    return dict(albedo=tex + "_albedo.jpg", normal=tex + "_normal.jpg", tile=tile, roughness=rough, **kw)


def _flat(color, rough=0.8, **kw):
    return dict(color=color, roughness=rough, tile=1.0, **kw)


# Material registry. `tile` is the size in metres of one repeat of the texture (a pair for non-square).
# `glow` is light the surface gives off by itself; a little of it stands for the warm light bouncing
# about inside the arcade, which the game's sky-and-ground ambient does not know about.
SPECS = {
    "stone": _pbr("stone", 2.4, 0.9),
    "stone_in": _pbr("stone", 2.4, 0.9, glow=(0.030, 0.019, 0.009)),
    "vault": _pbr("plaster", 2.0, 0.92, glow=(0.026, 0.019, 0.012)),
    "stone_old": _pbr("stone_old", 2.4, 0.9),
    "trim": _pbr("trim", 1.6, 0.8),
    "trim_in": _pbr("trim", 1.6, 0.8, glow=(0.030, 0.019, 0.009)),
    "floor": _pbr("paving", 2.4, 0.85, glow=(0.022, 0.014, 0.007)),
    "cobble": _pbr("cobble", 2.0, 0.75),
    "castle": dict(albedo="castle_albedo.jpg", tile=8.0, roughness=0.9),
    "rock": _pbr("rock", 14.0, 0.92),
    # painted woodland on the far hills: named as foliage, so that the renderer greens it from March
    "canopy_hill": dict(albedo="grass_albedo.jpg", tile=9.0, roughness=0.95),
    "signs": dict(albedo="signs_albedo.jpg", roughness=0.7, tile=1.0),
    "puddle": _flat((0.17, 0.155, 0.135, 1.0), 0.1, metallic=1.0),
    "smoke": dict(albedo="smoke_alpha.png", alpha=True, double_sided=True, roughness=1.0, tile=1.0),
    "litter": dict(albedo="litter_alpha.png", alpha=True, roughness=0.95, tile=1.0),
    "tuft": dict(albedo="tuft_alpha.png", alpha=True, double_sided=True, roughness=0.9, tile=1.0),
    "plaster": _pbr("plaster", 2.0, 0.92),
    "timber": _pbr("timber", 0.75, 0.72),
    "roof": _pbr("roof", 1.6, 0.8),
    "slate": _pbr("slate", 1.8, 0.7),
    "stripe": _pbr("stripe", 1.6, 0.9, double_sided=True),
    "cloth": _pbr("cloth", 1.6, 0.92, double_sided=True),
    "window": _pbr("window", (0.6, 0.9), 0.25),
    "glow_window": dict(albedo="window_warm_albedo.jpg", tile=(0.7, 1.4), roughness=0.3, glow=(0.22, 0.14, 0.06)),
    "banner_lion": _pbr("banner_lion", (1.0, 2.0), 0.9, double_sided=True),
    "banner_heron": _pbr("banner_heron", (1.0, 2.5), 0.85, double_sided=True),
    "leaves": dict(albedo="leaf_single_alpha.png", alpha=True, double_sided=True, roughness=0.75, tile=1.0),
    "canopy": dict(albedo="leaf_canopy_alpha.png", alpha=True, double_sided=True, roughness=0.85, tile=1.0),
    "water": _flat((0.05, 0.10, 0.13, 1.0), 0.1),
    "iron": _flat((0.035, 0.035, 0.04, 1.0), 0.45),
    "steel": _flat((0.33, 0.34, 0.36, 1.0), 0.35),
    "gold": _flat((0.55, 0.36, 0.08, 1.0), 0.35),
    "paint": _flat((1.0, 1.0, 1.0, 1.0), 0.6),
    "bark": _flat((0.085, 0.055, 0.035, 1.0), 0.95),
    # the other places
    "flag": _pbr("paving", 2.4, 0.85),
    "planks": _pbr("planks", 2.0, 0.75),
    "oak": _pbr("oak", 0.9, 0.62),
    "thatch": _pbr("thatch", 1.6, 0.98),
    "dirt": _pbr("dirt", 3.0, 0.96),
    "meadow": _pbr("meadow", 3.2, 0.98),
    "field": _pbr("field", 4.0, 0.98),
    "verge": dict(albedo="verge_alpha.png", alpha=True, roughness=0.96, tile=1.0),
    "glass": dict(albedo="glass_albedo.jpg", tile=(0.8, 1.6), roughness=0.3, glow=(0.20, 0.19, 0.16)),
    "inlay": _pbr("inlay", 3.4, 0.72),
    "flame": _flat((1.0, 0.62, 0.2, 1.0), 0.8, glow=(1.6, 0.75, 0.2)),
    "ember": _flat((0.6, 0.14, 0.02, 1.0), 0.9, glow=(0.85, 0.20, 0.02)),
}


# Painted things: no picture, the whole colour on the vertices. The renderer adds the weave or grain by name
# (surface.rs); `uv` ships texture coordinates for a grain that must follow the shape.
SPECS.update({
    "linen": _flat((1.0, 1.0, 1.0, 1.0), 0.95, double_sided=True),
    "rug": _flat((1.0, 1.0, 1.0, 1.0), 0.97),
    "sacking": _flat((1.0, 1.0, 1.0, 1.0), 0.95),
    "clay": _flat((1.0, 1.0, 1.0, 1.0), 0.62),
    "rind": _flat((1.0, 1.0, 1.0, 1.0), 0.48),
    "petal": _flat((1.0, 1.0, 1.0, 1.0), 0.75, double_sided=True),
    "board": _flat((1.0, 1.0, 1.0, 1.0), 0.8, uv=True),
    "wicker": dict(_flat((1.0, 1.0, 1.0, 1.0), 0.8, uv=True), tile=0.25),
})
# Ground on which rain stands: the same picture laid the same way, so that its rim cannot be seen. Red on a vertex is how
# near the middle of the puddle it is.
for _key in ("cobble", "dirt", "flag"):
    SPECS["wet_" + _key] = dict(SPECS[_key])


# What moves without being a part of its own: the renderer bends it in the vertex stage, by the first word of the
# material's name (surface.rs). See `MB.moving`.
SCREEN_TINTS = {"paint", "rug"}  # tinted in colours as a screen shows them, not in shares of light
MOTIONS = ("wind_", "swing_", "fly_", "afloat_")
SPECS.update({m + k: v for m in MOTIONS for k, v in list(SPECS.items())})

CHIPPED = {"stone", "stone_old", "trim"}  # worked stone, which loses its corners


# Wood whose grain runs up the texture, and so along each beam.
GRAIN = {"timber", "oak", "board"}


def rot_y(p, a):
    c, s = math.cos(a), math.sin(a)
    return (p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c)


def add(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def mul(a, s):
    return (a[0] * s, a[1] * s, a[2] * s)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def length(a):
    return math.sqrt(dot(a, a))


def norm(a):
    ln = length(a)
    return (a[0] / ln, a[1] / ln, a[2] / ln) if ln > 1e-12 else (0.0, 1.0, 0.0)


def newell(pts):
    n = [0.0, 0.0, 0.0]
    for i in range(len(pts)):
        a, b = pts[i], pts[(i + 1) % len(pts)]
        n[0] += (a[1] - b[1]) * (a[2] + b[2])
        n[1] += (a[2] - b[2]) * (a[0] + b[0])
        n[2] += (a[0] - b[0]) * (a[1] + b[1])
    return norm(tuple(n))


def planar_uv(p, n, tile):
    """Box-free planar mapping: u runs level along the face, v runs up its slope. No stretching at any yaw."""
    tu, tv = tile if isinstance(tile, (tuple, list)) else (tile, tile)
    if abs(n[1]) > 0.95:
        return (p[0] / tu, p[2] / tv)
    t = norm((n[2], 0.0, -n[0]))
    b = cross(n, t)
    return (dot(p, t) / tu, -dot(p, b) / tv)


# builders that are only ever seen from across the water
DISTANT = {"river_bridge", "hill_castle", "hill_terrain", "town_far"}


class MB:
    """Mesh builder. Geometry accumulates per material and becomes one glTF primitive per material."""

    def __init__(self, name, seed=None):
        self.name = name
        self.parts = {}
        self.motion = ""
        self.rng = random.Random(zlib.crc32((seed or name).encode()))
        self.stack = []  # (yaw, translation)
        self.tint = (1.0, 1.0, 1.0)
        self.tints = {}  # by material, over self.tint
        self.shade = None  # f(point, normal) -> multiplier

    # ---- transforms ----------------------------------------------------------------------------
    def push(self, pos=(0.0, 0.0, 0.0), ry=0.0):
        self.stack.append((ry, pos))

    def pop(self):
        self.stack.pop()

    def plot(self):
        """Where the builder now stands, for choices that follow the place."""
        return self._xf((0.0, 0.0, 0.0))

    def _xf(self, p, direction=False):
        for ry, pos in reversed(self.stack):
            if ry:
                p = rot_y(p, ry)
            if not direction:
                p = add(p, pos)
        return p

    # ---- core ----------------------------------------------------------------------------------
    @contextlib.contextmanager
    def moving(self, how):
        """What is added within moves: "wind_" cloth hanging from its upper edge, "swing_" a stiff thing hung up,
        "fly_" a flag held by its first point, "afloat_" a hull on the river. Things that touch move as one."""
        old, self.motion = self.motion, how
        yield
        self.motion = old

    def part(self, key):
        if key not in self.parts:
            self.parts[key] = dict(pos=[], nrm=[], uv=[], col=[], idx=[])
        return self.parts[key]

    def mesh(self, key, verts, tris, normals=None, uvs=None, tint=None, tints=None):
        """Add triangles. Flat shaded unless per-vertex normals are given. Coordinates are local. `tints` gives each
        vertex a colour of its own."""
        part = self.part(self.motion + key)
        tile = SPECS[key]["tile"]
        base = tint or self.tints.get(key, self.tint)
        if key in SCREEN_TINTS:
            base = tuple(c ** 2.2 for c in base)
            tints = tints and [tuple(c ** 2.2 for c in t) for t in tints]
        world = [self._xf(v) for v in verts]

        def colour(p, n, i):
            k = self.shade(p, n) if self.shade else 1.0
            c = tints[i] if tints else base
            return (min(1.0, c[0] * k), min(1.0, c[1] * k), min(1.0, c[2] * k))

        if normals is None:
            for t in tris:
                p = [world[i] for i in t]
                c = cross(sub(p[1], p[0]), sub(p[2], p[0]))
                if length(c) < 1e-10:
                    continue
                n = norm(c)
                start = len(part["pos"])
                for k, i in enumerate(t):
                    part["pos"].append(p[k])
                    part["nrm"].append(n)
                    part["uv"].append(uvs[i] if uvs else planar_uv(p[k], n, tile))
                    part["col"].append(colour(p[k], n, i))
                part["idx"].extend((start, start + 1, start + 2))
        else:
            start = len(part["pos"])
            for i, p in enumerate(world):
                n = norm(self._xf(normals[i], True))
                part["pos"].append(p)
                part["nrm"].append(n)
                part["uv"].append(uvs[i] if uvs else planar_uv(p, n, tile))
                part["col"].append(colour(p, n, i))
            for t in tris:
                part["idx"].extend(start + i for i in t)

    def face(self, key, pts, **kw):
        """A flat convex polygon, counter-clockwise seen from its front."""
        self.mesh(key, list(pts), [(0, i, i + 1) for i in range(1, len(pts) - 1)], **kw)

    def quad(self, key, a, b, c, d, **kw):
        self.face(key, [a, b, c, d], **kw)

    def poly(self, key, loops, normal, **kw):
        """A flat polygon with holes (first loop outline, others holes), facing `normal`."""
        flat = [p for loop in loops for p in loop]
        tris = tessellate_polygon([[Vector(p) for p in loop] for loop in loops])
        out = []
        for t in tris:
            a, b, c = (flat[i] for i in t)
            if dot(cross(sub(b, a), sub(c, a)), normal) < 0:
                t = (t[0], t[2], t[1])
            out.append(tuple(t))
        self.mesh(key, flat, out, **kw)

    def extrude(self, key, loops, origin, xa, ya, depth, back=True, sides=True, front=True, side_key=None,
                **kw):
        """Extrude a 2D shape with holes. Loop points are (x, y) in the frame (xa, ya) at origin; the shape
        is `depth` thick about that plane and its front faces cross(xa, ya)."""
        n = norm(cross(xa, ya))

        def at(p, off):
            return (origin[0] + xa[0] * p[0] + ya[0] * p[1] + n[0] * off,
                    origin[1] + xa[1] * p[0] + ya[1] * p[1] + n[1] * off,
                    origin[2] + xa[2] * p[0] + ya[2] * p[1] + n[2] * off)

        if front:
            self.poly(key, [[at(p, depth / 2) for p in loop] for loop in loops], n, **kw)
        if back:
            self.poly(key, [[at(p, -depth / 2) for p in loop] for loop in loops], mul(n, -1), **kw)
        if not sides:
            return
        for li, loop in enumerate(loops):
            area = sum(loop[i][0] * loop[(i + 1) % len(loop)][1] - loop[(i + 1) % len(loop)][0] * loop[i][1]
                       for i in range(len(loop)))
            want_ccw = li == 0
            if (area > 0) != want_ccw:
                loop = loop[::-1]
            for i in range(len(loop)):
                a, b = loop[i], loop[(i + 1) % len(loop)]
                self.quad(side_key or key, at(a, -depth / 2), at(b, -depth / 2), at(b, depth / 2), at(a, depth / 2), **kw)

    def box(self, key, c, sx, sy, sz, ry=0.0, bevel=0.0, rz=0.0, rx=0.0, skip=(), **kw):
        """A box centred at c, turned about its own centre by rz, then rx, then ry. `bevel` chamfers every
        edge so that masonry catches the light. `skip` drops faces: 'x-', 'x+', 'y-', 'y+', 'z-', 'z+'."""
        h = (sx / 2, sy / 2, sz / 2)
        b = min(bevel, min(h) * 0.6)
        thin = min(sx, sy, sz)
        if thin < 0.125 and key in ("timber", "oak", "planks", "iron") or thin < 0.2 and key == "timber" \
                or self.name in DISTANT:
            b = 0.0  # a chamfer on a thin lath or across the river is not seen, and costs four times the vertices

        def place(p):
            x, y, z = p
            if rz:
                cs, sn = math.cos(rz), math.sin(rz)
                x, y = x * cs - y * sn, x * sn + y * cs
            if rx:
                cs, sn = math.cos(rx), math.sin(rx)
                y, z = y * cs - z * sn, y * sn + z * cs
            return add(c, rot_y((x, y, z), ry))

        def corner(sign, axis):
            # the vertex of corner `sign` that lies on the face perpendicular to `axis`
            return tuple(sign[i] * (h[i] - (0 if i == axis else b)) for i in range(3))

        names = "xyz"
        grain = None
        if key in GRAIN:
            # Wood is sawn along its length, and no two pieces are the same piece.
            rng = random.Random(zlib.crc32(("%.2f %.2f %.2f %.2f" % (*c, sx + sy + sz)).encode()))
            longest = max(range(3), key=lambda i: h[i])
            shift = (rng.random(), rng.random())
            k = rng.uniform(0.80, 1.06)
            tone = kw.get("tint") or self.tints.get(key, self.tint)
            kw["tint"] = tuple(min(1.0, t * k * w) for t, w in zip(tone, (1.0, rng.uniform(0.96, 1.0), rng.uniform(0.9, 1.0))))

            def grain(p, axis):
                tile = SPECS[key]["tile"]
                a, b = (longest, next(i for i in range(3) if i not in (axis, longest))) if axis != longest \
                    else ((axis + 1) % 3, (axis + 2) % 3)
                return (p[b] / tile + shift[0], p[a] / tile + shift[1])
        if key == "window" and sz < 0.1:
            skip = tuple(skip) + ("x-", "x+", "y-", "y+")  # a pane: only its two faces can be seen
        if b <= 0:
            for axis in range(3):
                u, v = (axis + 1) % 3, (axis + 2) % 3
                for s in (-1, 1):
                    if names[axis] + ("+" if s > 0 else "-") in skip:
                        continue
                    pts, uvs = [], []
                    for su, sv in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                        sg = [0, 0, 0]
                        sg[axis], sg[u], sg[v] = s, su, sv
                        pts.append(place(corner(sg, axis)))
                        if grain:
                            uvs.append(grain(corner(sg, axis), axis))
                    if s < 0:
                        pts.reverse()
                        uvs.reverse()
                    self.face(key, pts, uvs=uvs or None, **kw)
            return
        tile = SPECS[key]["tile"]
        verts, normals, uvs, index, tris = [], [], [], {}, []
        centre = place((0, 0, 0))

        def vert(sg, axis):
            k = (sg, axis)
            if k not in index:
                index[k] = len(verts)
                p = place(corner(sg, axis))
                unit = tuple(float(sg[i]) if i == axis else 0.0 for i in range(3))
                n = norm(sub(place(unit), centre))
                verts.append(p)
                normals.append(n)
                uvs.append(grain(corner(sg, axis), axis) if grain else planar_uv(self._xf(p), norm(self._xf(n, True)), tile))
            return index[k]

        def emit(ids, out):
            for i in range(1, len(ids) - 1):
                t = (ids[0], ids[i], ids[i + 1])
                p0, p1, p2 = (verts[j] for j in t)
                if dot(cross(sub(p1, p0), sub(p2, p0)), sub(out, centre)) < 0:
                    t = (t[0], t[2], t[1])
                tris.append(t)

        def mid_of(sg):
            return place(tuple(sg[i] * h[i] for i in range(3)))

        for axis in range(3):
            u, v = (axis + 1) % 3, (axis + 2) % 3
            for s in (-1, 1):
                if names[axis] + ("+" if s > 0 else "-") not in skip:
                    ids = []
                    for su, sv in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                        sg = [0, 0, 0]
                        sg[axis], sg[u], sg[v] = s, su, sv
                        ids.append(vert(tuple(sg), axis))
                    out = [0, 0, 0]
                    out[axis] = s
                    emit(ids, mid_of(out))
            for su in (-1, 1):
                for sv in (-1, 1):
                    lo, hi = [0, 0, 0], [0, 0, 0]
                    lo[axis], hi[axis] = -1, 1
                    lo[u] = hi[u] = su
                    lo[v] = hi[v] = sv
                    out = [0, 0, 0]
                    out[u], out[v] = su, sv
                    emit([vert(tuple(lo), u), vert(tuple(hi), u), vert(tuple(hi), v), vert(tuple(lo), v)], mid_of(out))
        for sx_ in (-1, 1):
            for sy_ in (-1, 1):
                for sz_ in (-1, 1):
                    sg = (sx_, sy_, sz_)
                    emit([vert(sg, 0), vert(sg, 1), vert(sg, 2)], mid_of(sg))
        if key in CHIPPED and b >= 0.015:
            self._chip(verts, index, b, c)
        self.mesh(key, verts, tris, normals=normals, uvs=uvs, **kw)

    def _chip(self, verts, index, b, at):
        """Knock a corner off here and there: its three vertices move in together, so the block stays closed."""
        rng = random.Random(zlib.crc32(("%.3f %.3f %.3f" % at).encode()))
        for sg in ((sx, sy, sz) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)):
            if rng.random() > 0.22:
                continue
            mine = [i for (corner, _), i in index.items() if corner == sg]
            if len(mine) < 3:
                continue
            middle = tuple(sum(verts[i][k] for i in mine) / len(mine) for k in range(3))
            inward = norm(sub(at, middle))
            bite = rng.uniform(0.5, 1.3) * b
            for i in mine:
                verts[i] = add(verts[i], mul(inward, bite))

    def lathe(self, key, c, profile, seg=16, cap=True, smooth=True, scale=(1.0, 1.0), phase=0.0, **kw):
        """Surface of revolution about +Y. profile is a list of (radius, height) from bottom to top."""
        if smooth and 5 < seg < 14 and max(r for r, _ in profile) > 0.07:
            seg = 14  # a round post seen close must not show its sides
        tile = SPECS[key]["tile"]
        tu, tv = tile if isinstance(tile, (tuple, list)) else (tile, tile)
        rref = max(r for r, _ in profile)
        around = max(1.0, round(2 * math.pi * rref / tu))
        run = 0.0
        for i in range(len(profile) - 1):
            (r0, h0), (r1, h1) = profile[i], profile[i + 1]
            d = math.hypot(r1 - r0, h1 - h0)
            if d < 1e-6:
                continue
            nr, ny = (h1 - h0) / d, -(r1 - r0) / d
            verts, normals, uvs, tris = [], [], [], []
            for k in range(seg + 1):
                a = phase + 2 * math.pi * k / seg
                if not smooth:
                    break
                ca, sa = math.cos(a), math.sin(a)
                for r, h in ((r0, h0), (r1, h1)):
                    verts.append((c[0] + ca * r * scale[0], c[1] + h, c[2] + sa * r * scale[1]))
                    normals.append((ca * nr / scale[0], ny, sa * nr / scale[1]))
                    if abs(ny) > 0.9 and r0 + r1 > 0.6:  # a broad flat ring is laid like a floor, not wound round
                        uvs.append((verts[-1][0] / tu, verts[-1][2] / tv))
                    else:
                        uvs.append((around * (1 - k / seg), -(c[1] + run + (d if h == h1 else 0)) / tv))
            if smooth:
                for k in range(seg):
                    a0, a1, b0, b1 = 2 * k, 2 * k + 1, 2 * k + 2, 2 * k + 3
                    if r1 > 1e-5:
                        tris.append((a0, a1, b1))
                    if r0 > 1e-5:
                        tris.append((a0, b1, b0))
                self.mesh(key, verts, tris, normals=normals, uvs=uvs, **kw)
            else:
                for k in range(seg):
                    a, b = phase + 2 * math.pi * k / seg, phase + 2 * math.pi * (k + 1) / seg
                    p = [(c[0] + math.cos(t) * r * scale[0], c[1] + h, c[2] + math.sin(t) * r * scale[1])
                         for t, r, h in ((a, r0, h0), (a, r1, h1), (b, r1, h1), (b, r0, h0))]
                    if r1 < 1e-5:
                        self.face(key, [p[0], p[1], p[3]], **kw)
                    elif r0 < 1e-5:
                        self.face(key, [p[0], p[1], p[2]], **kw)
                    else:
                        self.face(key, p, **kw)
            run += d
        if cap:
            for (r, h), up in ((profile[0], False), (profile[-1], True)):
                if r <= 1e-4:
                    continue
                ring = [(c[0] + math.cos(phase + 2 * math.pi * k / seg) * r * scale[0], c[1] + h,
                         c[2] + math.sin(phase + 2 * math.pi * k / seg) * r * scale[1]) for k in range(seg)]
                if up:
                    ring.reverse()
                self.face(key, ring, **kw)

    def shell(self, key, at, profile, seg, tint, bulge=None, lean=(0.0, 0.0)):
        """A round thing that is not quite round, smooth all over. `profile` is (radius, height) from the foot up, `bulge`
        (turn 0..1, ring) -> factor on the radius, `tint` a colour or (turn, share of the height, ring) -> colour,
        `lean` how far the top hangs over."""
        top = max(h for _, h in profile) or 1.0
        n = len(profile)
        grid, tints, uvs = [], [], []
        around = max(1.0, round(2 * math.pi * max(r for r, _ in profile) / 0.25))
        run = 0.0
        for k, (r, h) in enumerate(profile):
            if k:
                run += math.hypot(r - profile[k - 1][0], h - profile[k - 1][1])
            for i in range(seg + 1):
                t = (i % seg) / seg
                a, m = 2 * math.pi * t, r * (bulge(t, k) if bulge else 1.0)
                f = (h / top) ** 1.5
                grid.append((at[0] + m * math.cos(a) + lean[0] * f, at[1] + h, at[2] + m * math.sin(a) + lean[1] * f))
                tints.append(tint(t, h / top, k) if callable(tint) else tint)
                uvs.append((around * (1 - i / seg), -run / 0.25))
        w = seg + 1
        normals = []
        for k in range(n):
            for i in range(w):
                q = (i % seg)
                along = sub(grid[min(k + 1, n - 1) * w + q], grid[max(k - 1, 0) * w + q])
                round_ = sub(grid[k * w + (q + 1) % seg], grid[k * w + (q - 1) % seg])
                m = cross(along, round_)
                normals.append(norm(m) if length(m) > 1e-9 else (0.0, 1.0 if k else -1.0, 0.0))
        tris = []
        for k in range(n - 1):
            for i in range(seg):
                a, b, c, d = k * w + i, (k + 1) * w + i, (k + 1) * w + i + 1, k * w + i + 1
                if profile[k + 1][0] > 1e-5:
                    tris.append((a, b, c))
                if profile[k][0] > 1e-5:
                    tris.append((a, c, d))
        self.mesh(key, grid, tris, normals=normals, uvs=uvs, tints=tints)

    def sweep(self, key, path, profile, up, closed_profile=True, smooth=False, caps=False, **kw):
        """Sweep a 2D profile along a path. Profile (a, b): a along the side vector cross(up, tangent),
        b along `up`. The profile is listed counter-clockwise in (a, b)."""
        n, m = len(path), len(profile)
        rings, along = [], [0.0]
        for i in range(n):
            t = norm(sub(path[min(i + 1, n - 1)], path[max(i - 1, 0)]))
            side = norm(cross(up, t))
            upv = norm(cross(t, side))
            rings.append([add(path[i], add(mul(side, a), mul(upv, b))) for a, b in profile])
            if i:
                along.append(along[-1] + length(sub(path[i], path[i - 1])))
        tile = SPECS[key]["tile"]
        tu = tile[0] if isinstance(tile, (tuple, list)) else tile
        around = [0.0]
        for j in range(1, m + 1):
            a, b = profile[j - 1], profile[j % m]
            around.append(around[-1] + math.hypot(b[0] - a[0], b[1] - a[1]))
        tangents = [norm(sub(path[min(i + 1, n - 1)], path[max(i - 1, 0)])) for i in range(n)]
        for j in range(m if closed_profile else m - 1):
            j2 = (j + 1) % m
            verts, normals, uvs, tris = [], [], [], []
            for i in range(n):
                edge = sub(rings[i][j2], rings[i][j])
                nn = norm(cross(edge, tangents[i]))
                verts += [rings[i][j], rings[i][j2]]
                if smooth:  # a round section: each normal points out from the path
                    normals += [norm(sub(rings[i][j], path[i])), norm(sub(rings[i][j2], path[i]))]
                else:
                    normals += [nn, nn]
                run = [(along[i] / tu, around[j] / tu), (along[i] / tu, around[j + 1] / tu)]
                uvs += [q[::-1] for q in run] if key in GRAIN else run
            for i in range(n - 1):
                a, b, c, d = 2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1
                tris += [(a, c, b), (a, d, c)]
            self.mesh(key, verts, tris, normals=normals, uvs=uvs, **kw)
        if caps:
            self.face(key, rings[0], **kw)
            self.face(key, rings[-1][::-1], **kw)

    def card(self, key, c, right, up, uv_rect=(0, 0, 1, 1), tint=None):
        """A textured rectangle for foliage: centre, half-width vector, half-height vector."""
        u0, v0, u1, v1 = uv_rect
        pts = [sub(sub(c, right), up), sub(add(c, right), up), add(add(c, right), up), add(sub(c, right), up)]
        self.mesh(key, pts, [(0, 1, 2), (0, 2, 3)], uvs=[(u0, v1), (u1, v1), (u1, v0), (u0, v0)], tint=tint)

    def triangles(self):
        return sum(len(p["idx"]) // 3 for p in self.parts.values())

    # ---- export --------------------------------------------------------------------------------
    def export(self, name=None):
        name = name or self.name
        os.makedirs(ASSET_DIR, exist_ok=True)
        write_glb(os.path.join(ASSET_DIR, name + ".glb"), name, self.parts)
        return self.triangles()


def write_glb(path, name, parts):
    blob = bytearray()
    views, accessors, images, textures, materials, prims = [], [], [], [], [], []
    image_index = {}

    def view(data, target=None):
        while len(blob) % 4:
            blob.append(0)
        v = {"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)}
        if target:
            v["target"] = target
        blob.extend(data)
        views.append(v)
        return len(views) - 1

    def accessor(arr, ctype, kind, target, **extra):
        accessors.append(dict(bufferView=view(arr.tobytes(), target), componentType=ctype, count=len(arr),
                              type=kind, **extra))
        return len(accessors) - 1

    def texture(file):
        if file not in image_index:
            with open(os.path.join(TEX_DIR, file), "rb") as f:
                data = f.read()
            images.append({"bufferView": view(data), "mimeType": "image/png" if file.endswith("png") else "image/jpeg",
                           "name": file.rsplit(".", 1)[0]})
            textures.append({"source": len(images) - 1, "sampler": 0})
            image_index[file] = len(textures) - 1
        return image_index[file]

    chunks = []
    for key in sorted(parts):
        p = parts[key]
        for at in range(0, len(p["idx"]), 3 * 21000):
            used, local = np.unique(np.asarray(p["idx"][at:at + 3 * 21000]), return_inverse=True)
            sub_part = {k: np.asarray(p[k])[used] for k in ("pos", "nrm", "uv", "col", "high") if k in p}
            sub_part["idx"] = local.ravel()
            chunks.append((key, sub_part))
    made = {}
    for key, p in chunks:
        spec = SPECS[key]
        pbr = {"metallicFactor": spec.get("metallic", 0.0), "roughnessFactor": spec.get("roughness", 1.0),
               "baseColorFactor": list(spec.get("color", (1.0, 1.0, 1.0, 1.0)))}
        m = {"name": key, "pbrMetallicRoughness": pbr}
        if "albedo" in spec:
            pbr["baseColorTexture"] = {"index": texture(spec["albedo"])}
        if "normal" in spec:
            m["normalTexture"] = {"index": texture(spec["normal"])}
        if "orm" in spec:
            pbr["metallicRoughnessTexture"] = {"index": texture(spec["orm"])}
        if spec.get("alpha"):
            m["alphaMode"] = "MASK"
            m["alphaCutoff"] = 0.5
        if spec.get("double_sided"):
            m["doubleSided"] = True
        if spec.get("glow"):
            m["emissiveFactor"] = list(spec["glow"])
        if key not in made:
            made[key] = len(materials)
            materials.append(m)

        pos = np.asarray(p["pos"], dtype="<f4")
        nrm = np.asarray(p["nrm"], dtype="<f4")
        uv = np.asarray(p["uv"], dtype="<f4")
        mapped = "albedo" in spec or "normal" in spec or spec.get("uv")
        if not mapped:
            uv = uv * 0  # not shipped, so it must not keep vertices apart
        col = np.ones((len(pos), 4))
        col[:, :3] = np.asarray(p["col"])
        if "high" in p:
            col[:, 3] = p["high"]
        col = (np.clip(col, 0, 1) * 255 + 0.5).astype(np.uint8)
        # Weld identical vertices: flat shading made three per triangle.
        packed = np.concatenate([pos.view(np.uint8).reshape(len(pos), -1), nrm.view(np.uint8).reshape(len(pos), -1),
                                 uv.view(np.uint8).reshape(len(pos), -1), col], axis=1)
        rows = np.ascontiguousarray(packed).view(np.dtype((np.void, packed.shape[1]))).ravel()
        _, first, inverse = np.unique(rows, return_index=True, return_inverse=True)
        pos, nrm, uv, col = pos[first], nrm[first], uv[first], col[first]
        idx = inverse.ravel()[np.asarray(p["idx"])]
        attributes = {
            "POSITION": accessor(pos, 5126, "VEC3", 34962, min=pos.min(0).tolist(), max=pos.max(0).tolist()),
            "NORMAL": accessor(nrm, 5126, "VEC3", 34962),
            "COLOR_0": accessor(col, 5121, "VEC4", 34962, normalized=True),
        }
        if mapped:  # flat colours need no texture coordinates
            attributes["TEXCOORD_0"] = accessor(uv, 5126, "VEC2", 34962)
        indices = accessor(idx.astype("<u2"), 5123, "SCALAR", 34963)
        prims.append({"attributes": attributes, "indices": indices, "material": made[key]})

    while len(blob) % 4:
        blob.append(0)
    doc = {"asset": {"version": "2.0", "generator": "crownmarket kit"}, "scene": 0, "scenes": [{"nodes": [0]}],
           "nodes": [{"mesh": 0, "name": name}], "meshes": [{"name": name, "primitives": prims}],
           "materials": materials, "accessors": accessors, "bufferViews": views, "buffers": [{"byteLength": len(blob)}]}
    if images:
        doc["images"] = images
        doc["textures"] = textures
        doc["samplers"] = [{"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497}]
    js = json.dumps(doc, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    total = 12 + 8 + len(js) + 8 + len(blob)
    with open(path, "wb") as f:
        f.write(struct.pack("<4sII", b"glTF", 2, total))
        f.write(struct.pack("<II", len(js), 0x4E4F534A) + js)
        f.write(struct.pack("<II", len(blob), 0x004E4942) + bytes(blob))
