"""Contact shading baked into vertex colours: the game's renderer has no ambient occlusion of its own.

Each vertex looks at the hemisphere over its face and is darkened by what stands close to it, so corners,
the feet of walls, the undersides of eaves, stalls and arches gain depth. Nothing about the sun goes in. Big
triangles are halved only where the shading changes across them."""
import heapq
import math

from env_common import add, sub, mul, norm, cross, length, dot  # brings in Blender, which holds mathutils
from mathutils import Vector
from mathutils.bvhtree import BVHTree

REACH = 1.4          # metres beyond which nothing shades
STRENGTH = 1.7
DARKEST = 0.55       # the most of the colour that may be taken away
MIN_EDGE = 0.55      # no edge shorter than this is halved
CHANGE = 0.05        # how far the middle may differ from the ends before a triangle is worth halving
# The winter shader lays snow on upward faces whose mean vertex colour is above 0.85 and never below 0.62.
UNDER_ROOF = 0.58    # the most an upward face under a roof may keep
OPEN_GROUND = 0.9    # the least open ground keeps, away from walls
GROUND = {"meadow", "cobble", "dirt", "field", "canopy_hill", "flag", "verge", "litter", "tuft"}
RAYS = 20
# neither shade others nor are shaded: foliage, water, fire and things that shine by themselves
LEFT_OUT = {"canopy", "leaves", "water", "flame", "ember", "tuft", "smoke", "puddle", "wet_cobble", "wet_dirt",
            "wet_flag"}

_DIRS = []
for i in range(RAYS):
    u = (i + 0.5) / RAYS
    r, phi = math.sqrt(u), i * 2.399963
    _DIRS.append((r * math.cos(phi), r * math.sin(phi), math.sqrt(1 - u)))


def _occluders(builders, placed):
    verts, tris = [], []
    for mb, pos, deg in [(b, (0.0, 0.0, 0.0), 0.0) for b in builders] + list(placed):
        c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
        for key, p in mb.parts.items():
            if key in LEFT_OUT or key == "verge":
                continue
            base = len(verts)
            verts.extend((x * c + z * s + pos[0], y + pos[1], -x * s + z * c + pos[2]) for x, y, z in p["pos"])
            idx = p["idx"]
            tris.extend((base + idx[i], base + idx[i + 1], base + idx[i + 2]) for i in range(0, len(idx), 3))
    return BVHTree.FromPolygons(verts, tris)


class _Field:
    def __init__(self, tree):
        self.tree, self.seen = tree, {}

    def __call__(self, p, n, lift=0.015):
        k = (lift, round(p[0] * 50), round(p[1] * 50), round(p[2] * 50), round(n[0] * 8), round(n[1] * 8), round(n[2] * 8))
        v = self.seen.get(k)
        if v is None:
            t = norm(cross(n, (0.0, 0.0, 1.0) if abs(n[2]) < 0.9 else (1.0, 0.0, 0.0)))
            b = cross(n, t)
            o = Vector(add(p, mul(n, lift)))
            hidden = 0.0
            for x, y, z in _DIRS:
                d = Vector((t[0] * x + b[0] * y + n[0] * z, t[1] * x + b[1] * y + n[1] * z,
                            t[2] * x + b[2] * y + n[2] * z))
                hit = self.tree.ray_cast(o, d, REACH)
                if hit[0] is not None:
                    hidden += 1.0 - hit[3] / REACH
            v = self.seen[k] = hidden / RAYS
        return v


def _inset(p, c):
    """p drawn a little toward c, so that a corner buried in a wall samples the open side of it."""
    d = sub(c, p)
    ln = length(d)
    return p if ln < 1e-6 else add(p, mul(d, min(0.45, 0.06 / ln)))


def _lerp(a, b):
    """The vertex halfway between a and b."""
    return tuple(tuple((x + y) * 0.5 for x, y in zip(u, v)) if i != 1 else norm(add(u, v))
                 for i, (u, v) in enumerate(zip(a, b)))


def _roofed(tree, p, seen):
    """True if something is overhead: three of five rays, so that a lone beam or sign does not count."""
    k = (round(p[0] * 5), round(p[1] * 10), round(p[2] * 5))
    v = seen.get(k)
    if v is None:
        up = Vector((0.0, 1.0, 0.0))
        hits = sum(tree.ray_cast(Vector((p[0] + dx, p[1] + 0.06, p[2] + dz)), up, 30.0)[0] is not None
                   for dx, dz in ((0, 0), (0.3, 0), (-0.3, 0), (0, 0.3), (0, -0.3)))
        v = seen[k] = hits >= 3
    return v


def _scaled(col, mean):
    """col brought to the given mean."""
    m = sum(col) / 3.0
    return col if m < 1e-6 else tuple(min(1.0, c * mean / m) for c in col)


def bake(builders, occluders=(), placed=(), near=None, budget=30000, thaw=None):
    """Shade `builders` in place. `occluders` are further builders that stand where they were built, `placed`
    (builder, position, yaw) copies of others; `near(point)` limits the work to what the player can come to, and
    `budget` is the most triangles that halving may add. `thaw(point)` marks open ground that is to be shaded
    lightly enough for snow to lie on it."""
    tree = _occluders(list(builders) + list(occluders), placed)
    field, roofs = _Field(tree), {}
    heap, leaves, count = [], [], [0]

    def look(key, tri, depth):
        p = [v[0] for v in tri]
        c = mul(add(add(p[0], p[1]), p[2]), 1.0 / 3.0)
        face = cross(sub(p[1], p[0]), sub(p[2], p[0]))
        if length(face) < 1e-10 or (near and not near(c)):
            leaves.append((key, tri, None, None))
            return
        face = norm(face)
        if dot(face, add(add(tri[0][1], tri[1][1]), tri[2][1])) < 0:
            face = mul(face, -1.0)
        inset = [_inset(q, c) for q in p]
        # turf under a road or a floor a finger's breadth above it is not in shadow
        lift = 0.12 if key[1] in GROUND and face[1] > 0.9 else 0.015
        corner = [field(q, face, lift) for q in inset]
        up = face[1] > 0.45
        over = [_roofed(tree, q, roofs) for q in inset] if up else None
        edges = [length(sub(p[(i + 1) % 3], p[i])) for i in range(3)]
        a = max(range(3), key=lambda i: edges[i])
        if edges[a] > MIN_EDGE and depth < 10:
            b, o = (a + 1) % 3, (a + 2) % 3
            half = _inset(mul(add(p[a], p[b]), 0.5), c)
            mid, centre = field(half, face, lift), field(c, face, lift)
            off = max(abs(mid - (corner[a] + corner[b]) / 2), abs(centre - sum(corner) / 3))
            worth = off - CHANGE
            if edges[a] > 2.6 and max(corner + [mid, centre]) > 0.06:
                worth = max(worth, 0.02)
            within = [mul(add(add(q, q), c), 1.0 / 3.0) for q in p] + [mul(add(p[i], p[(i + 1) % 3]), 0.5) for i in range(3)]
            if up and len(set(over + [_roofed(tree, q, roofs) for q in within + [half, c]])) > 1:
                worth = max(worth, 0.6 if key[1] in GROUND else 0.12)  # the eaves' line must be a line, or snow creeps indoors
            if worth > 0:
                count[0] += 1
                heapq.heappush(heap, (-worth * edges[a] ** 2, count[0], key, tri, depth, a, corner, over))
                return
        leaves.append((key, tri, corner, over))

    parts = {}
    for n, mb in enumerate(builders):
        for name, part in mb.parts.items():
            if name in LEFT_OUT:
                continue
            key = (n, name)
            parts[key] = part
            vert = list(zip(part["pos"], part["nrm"], part["uv"], part["col"]))
            idx = part["idx"]
            for i in range(0, len(idx), 3):
                look(key, (vert[idx[i]], vert[idx[i + 1]], vert[idx[i + 2]]), 0)
    added = 0
    while heap and added < budget:
        _, _, key, tri, depth, a, _, _ = heapq.heappop(heap)
        b, o = (a + 1) % 3, (a + 2) % 3
        m = _lerp(tri[a], tri[b])
        look(key, (tri[a], m, tri[o]), depth + 1)
        look(key, (m, tri[b], tri[o]), depth + 1)
        added += 1
    leaves += [(key, tri, corner, over) for _, _, key, tri, _, _, corner, over in heap]

    shade, under = {}, {}
    for key, tri, corner, over in leaves:
        # a broad sheet of ground still unhalved would smear a wall's shade over the open square
        broad = key[1] in GROUND and not (over and any(over)) and length(cross(sub(tri[1][0], tri[0][0]), sub(tri[2][0], tri[0][0]))) > 2.0
        for i, v in enumerate(tri):
            k = (key, v[0], v[1])
            if corner:
                c = min(corner[i], 0.07) if broad else corner[i]
                shade[k] = min(c, shade.get(k, 1.0))
            if over is not None:
                under[k] = under.get(k, False) or over[i]
    out = {key: (dict(pos=[], nrm=[], uv=[], col=[], idx=[]), {}) for key in parts}
    for key, tri, _, _ in leaves:
        part, index = out[key]
        for v in tri:
            at = index.get(v)
            if at is None:
                at = index[v] = len(part["pos"])
                k = (key, v[0], v[1])
                col = v[3]
                open_edge = thaw is not None and key[1] in GROUND and thaw(v[0])
                if under.get(k) and not open_edge:
                    col = _scaled(col, min(UNDER_ROOF, sum(col) / 3))
                elif key[1] in GROUND and v[1][1] > 0.9:
                    col = _scaled(col, OPEN_GROUND + (1.0 - OPEN_GROUND) * min(1.0, sum(col) / 3))
                f = 1.0 - min(DARKEST, STRENGTH * shade.get(k, 0.0))
                if open_edge:
                    f = max(f, 0.9)
                part["pos"].append(v[0])
                part["nrm"].append(v[1])
                part["uv"].append(v[2])
                part["col"].append((col[0] * f, col[1] * f, col[2] * f))
            part["idx"].append(at)
    for key, part in parts.items():
        part.update(out[key][0])


def roof_over(builder, placements, occluders, placed=()):
    """Cap the upward faces of a model that is mostly set down under a roof (a sack in a barn, a book indoors)."""
    tree = _occluders(occluders, placed)
    top = max((p[1] for part in builder.parts.values() for p in part["pos"]), default=0.0)
    seen = {}
    covered = sum(_roofed(tree, (pos[0], pos[1] + top + 0.05, pos[2]), seen) for pos, _ in placements)
    if not placements or covered * 2 <= len(placements):
        return
    for part in builder.parts.values():
        part["col"] = [_scaled(c, min(UNDER_ROOF, sum(c) / 3)) if n[1] > 0.45 else c
                       for c, n in zip(part["col"], part["nrm"])]
