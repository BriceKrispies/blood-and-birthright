"""What the renderer has to know about a point besides its colour, baked when a place is written:
- vertex alpha is the height above the ground at the foot of the thing, from which mud, moss and the shade of a
  corner are drawn; on window panes it is a number that says whether the room behind is lit after dark;
- on what the wind moves it is how far below its fastening a point hangs, or for a flag how far from the pole;
- the river's texture is a map of its banks: red the distance from the nearest wall, bank or pier, green the
  water that piles up on the side of a pier that meets the current (which runs toward +X), blue how near a hull
  or a mooring post is."""
import math
import os
import random
import zlib

import numpy as np
from PIL import Image

import env_common as C
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

GROUND = {"cobble", "floor", "flag", "dirt", "meadow", "field", "verge", "canopy_hill"}
PANES = {"window", "glass", "glow_window"}
LOW, STEP = -1.0, 0.05  # alpha 0 is a metre below the ground; the shader's `place` turns this round
SHORE = 8.0             # metres at which the map of the banks ends, as in the shader
HULL = 1.6              # metres at which a boat is no longer felt
FLOATS = {"timber", "oak", "planks", "bark", "iron", "cloth", "board"}
FLOATS |= {"afloat_" + k for k in FLOATS}
_ground = [None]


def _alpha(h):
    return min(1.0, max(0.0, (h - LOW) / (255 * STEP)))


def prepare(name, builders):
    """Learn the ground of a place, and map its river."""
    verts, tris = [], []
    for mb in builders:
        for key in GROUND & set(mb.parts):
            p = mb.parts[key]
            base = len(verts)
            verts.extend(p["pos"])
            idx = p["idx"]
            tris.extend((base + idx[i], base + idx[i + 1], base + idx[i + 2]) for i in range(0, len(idx), 3)
                        if p["nrm"][idx[i]][1] > 0.7)
    _ground[0] = BVHTree.FromPolygons(verts, tris) if tris else None
    if any("water" in mb.parts for mb in builders):
        river(name, builders)


def _height(tree, p, n):
    o = Vector((p[0] + n[0] * 0.08, p[1] + 0.04, p[2] + n[2] * 0.08))
    hit = tree.ray_cast(o, Vector((0, -1, 0)), 14.0)
    if hit[0] is not None:
        return max(0.0, hit[3] - 0.04)
    hit = tree.ray_cast(o, Vector((0, 1, 0)), 4.0)
    return -hit[3] if hit[0] is not None else 99.0


def hung(parts):
    """The alpha of what the wind moves, which a part that stands by itself needs too."""
    for how in ("wind_", "swing_", "fly_"):
        _hung(how, {k: p for k, p in parts.items() if k.startswith(how)})


def mark(parts):
    """Give every part of a set its alpha."""
    tree = _ground[0]
    hung(parts)
    for key, p in parts.items():
        if key.startswith(("wind_", "swing_", "fly_")):
            continue
        if key in PANES:
            p["high"] = _rooms(p)
        elif tree is not None and key not in ("water", "smoke"):
            seen = {}
            out = p["high"] = []
            for pos, nrm in zip(p["pos"], p["nrm"]):
                k = (round(pos[0], 2), round(pos[1], 2), round(pos[2], 2), round(nrm[0], 1), round(nrm[2], 1))
                if k not in seen:
                    seen[k] = _alpha(_height(tree, pos, nrm))
                out.append(seen[k])
            _drop_soles(p)


def _drop_soles(p):
    """Forget the undersides of things that stand on the ground: nobody sees them, and they cost as much as a side."""
    idx, nrm, high = p["idx"], p["nrm"], p["high"]
    foot = _alpha(0.05)
    kept = []
    for i in range(0, len(idx), 3):
        t = idx[i:i + 3]
        if not all(nrm[j][1] < -0.95 and high[j] <= foot for j in t):
            kept += t
    p["idx"] = kept


def _hung(how, parts):
    """How far each point is from where its thing hangs. Pieces that touch hang together."""
    pieces = []  # box, and which points of which part
    for p in parts.values():
        p["high"] = [0.0] * len(p["pos"])
        roots = _connected(p)
        byroot = {}
        for i, r in enumerate(roots):
            byroot.setdefault(r, []).append(i)
        for points in byroot.values():
            q = [p["pos"][i] for i in points]
            pieces.append(([min(c) for c in zip(*q)], [max(c) for c in zip(*q)], [(p, points)]))
    pieces.sort(key=lambda b: b[0][0])
    of = list(range(len(pieces)))

    def find(a):
        while of[a] != a:
            a = of[a]
        return a

    for i, (lo, hi, _) in enumerate(pieces):
        for j in range(i + 1, len(pieces)):
            lo2, hi2, _ = pieces[j]
            if lo2[0] > hi[0] + 0.02:
                break
            if all(lo[k] <= hi2[k] + 0.02 and lo2[k] <= hi[k] + 0.02 for k in (1, 2)):
                of[find(j)] = find(i)
    things = {}
    for i, b in enumerate(pieces):
        things.setdefault(find(i), []).append(b)
    for thing in things.values():
        top = max(b[1][1] for b in thing)
        p, points = thing[0][2][0]
        pole = p["pos"][min(points)]
        for _, _, members in thing:
            for p, points in members:
                for i in points:
                    x, y, z = p["pos"][i]
                    give = math.hypot(x - pole[0], z - pole[2]) if how == "fly_" else top - y
                    p["high"][i] = _alpha(give + LOW)


def _rooms(p):
    """One number for every connected pane."""
    return [random.Random(zlib.crc32(repr(r).encode())).random() for r in _connected(p)]


def _connected(p):
    """For each point one that stands for all that are joined to it."""
    of = {}

    def find(a):
        while of.setdefault(a, a) != a:
            of[a] = of[of[a]]
            a = of[a]
        return a

    at = [tuple(round(c, 2) for c in q) for q in p["pos"]]
    idx = p["idx"]
    for i in range(0, len(idx), 3):
        a = find(at[idx[i]])
        for j in (1, 2):
            of[find(at[idx[i + j]])] = a
    return [find(q) for q in at]


def river(name, builders):
    sheets = [mb.parts["water"] for mb in builders if "water" in mb.parts]
    pos = np.array([q for p in sheets for q in p["pos"]])
    (x0, y, z0), (x1, _, z1) = pos.min(0), pos.max(0)
    # every line in which something solid cuts the surface
    cuts = {False: [], True: []}
    for mb in builders:
        for key, p in mb.parts.items():
            points = cuts[key in FLOATS]
            if key in ("water", "smoke", "canopy", "leaves", "tuft", "litter", "flame", "verge"):
                continue
            v, t = np.array(p["pos"]), np.array(p["idx"]).reshape(-1, 3)
            tri = v[t]
            d = tri[..., 1] - y
            cut = (d.min(1) < 0) & (d.max(1) > 0)
            for q, h in zip(tri[cut], d[cut]):
                ends = [q[i] + (q[(i + 1) % 3] - q[i]) * (h[i] / (h[i] - h[(i + 1) % 3])) for i in range(3)
                        if (h[i] < 0) != (h[(i + 1) % 3] < 0)]
                if len(ends) == 2:
                    a, b = ends
                    n = max(1, int(np.linalg.norm(b - a) / 0.12))
                    points += [a + (b - a) * k / n for k in range(n + 1)]
    w, h = 1024, 256

    def distance(points):
        cells = {(round(p[0], 1), round(p[2], 1)) for p in points
                 if x0 - 8 < p[0] < x1 + 8 and z0 - 8 < p[2] < z1 + 8}
        if not cells:
            return np.full((h, w), 99.0)
        tree = KDTree(len(cells))
        for i, (px, pz) in enumerate(cells):
            tree.insert((px, 0.0, pz), i)
        tree.balance()
        return np.array([[tree.find((x0 + (i + 0.5) / w * (x1 - x0), 0.0, z0 + (j + 0.5) / h * (z1 - z0)))[2]
                          for i in range(w)] for j in range(h)])

    far, hull = distance(cuts[False]), distance(cuts[True])
    # what stands clear of both banks meets the current
    stands = np.clip(1.3 - far / 0.25, 0, 1)
    edge = int(h * 1.6 / (z1 - z0))
    stands[:edge] = stands[-edge:] = 0
    dx = (x1 - x0) / w
    wake = np.zeros((h, w))
    for i in range(w - 2, -1, -1):
        wake[:, i] = np.maximum(wake[:, i + 1] * math.exp(-dx / 0.6), np.maximum(stands[:, i] - stands[:, max(i - 2, 0)], 0))
    img = np.stack([np.clip(far / SHORE, 0, 1), np.clip(wake, 0, 1), np.clip(1 - hull / HULL, 0, 1)], -1)
    file = f"water_{name}.jpg"
    Image.fromarray((img * 255 + 0.5).astype(np.uint8), "RGB").save(os.path.join(C.TEX_DIR, file), "JPEG", quality=92,
                                                                    subsampling=0)
    C.SPECS["water"]["albedo"] = file
    for p in sheets:
        p["uv"] = [((q[0] - x0) / (x1 - x0), (q[2] - z0) / (z1 - z0)) for q in p["pos"]]
