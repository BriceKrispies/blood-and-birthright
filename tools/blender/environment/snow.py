"""The two rules the winter shader rests on. It lays snow on upward faces whose mean vertex colour is above 0.85
and never below 0.62, so floors and tables under a roof must be 0.62 at most and open ground 0.9 or more away
from walls. It also knows foliage by its material's name."""
import json
import math
import struct

ROOFED_MOST = 0.62   # under a roof nothing that looks up may be lighter than this
OPEN_LEAST = 0.85    # open ground away from walls is lighter than this
GROUND = {"meadow", "cobble", "dirt", "field", "canopy_hill", "flag", "verge", "litter", "tuft"}
FOLIAGE = ("leaf", "leaves", "canopy")
WALL_REACH = 1.6
_FORMAT = {5121: ("B", 1), 5123: ("H", 2), 5125: ("I", 4), 5126: ("f", 4)}


def read(path):
    """[(material name, masked, positions, normals, colours, indices)] of a GLB."""
    with open(path, "rb") as f:
        data = f.read()
    n = struct.unpack_from("<I", data, 12)[0]
    doc, blob = json.loads(data[20:20 + n]), data[28 + n:]

    def get(i):
        a = doc["accessors"][i]
        view = doc["bufferViews"][a["bufferView"]]
        code, size = _FORMAT[a["componentType"]]
        width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
        stride = view.get("byteStride") or width * size
        at = view.get("byteOffset", 0) + a.get("byteOffset", 0)
        rows = [struct.unpack_from(f"<{width}{code}", blob, at + k * stride) for k in range(a["count"])]
        if a.get("normalized"):
            top = 255.0 if size == 1 else 65535.0
            rows = [tuple(v / top for v in r) for r in rows]
        return rows

    out = []
    for mesh in doc["meshes"]:
        for p in mesh["primitives"]:
            m = doc["materials"][p["material"]]
            at = p["attributes"]
            out.append((m["name"], m.get("alphaMode") == "MASK", get(at["POSITION"]), get(at["NORMAL"]),
                        get(at["COLOR_0"]) if "COLOR_0" in at else None, [r[0] for r in get(p["indices"])]))
    return out


def _placed(parts, pos, deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    for name, _, p, n, col, idx in parts:
        pts = [(x * c + z * s + pos[0], y + pos[1], -x * s + z * c + pos[2]) for x, y, z in p]
        for i in range(0, len(idx), 3):
            k = idx[i:i + 3]
            up = sum(n[j][1] for j in k) / 3
            mean = sum(sum(col[j][:3]) for j in k) / 9 if col else 1.0
            yield name, [pts[j] for j in k], up, mean


def check(name, placed, areas, cache, failures):
    """`placed`: (path, position, yaw) of every model that shows in winter. Only what is within 8 m of the
    walkable `areas` is judged: nobody comes to the rest."""
    tris = []
    for path, pos, deg in placed:
        if path not in cache:
            cache[path] = read(path)
            for material, masked, *_ in cache[path]:
                # banners and awning fringes are cut out too, but they are cloth and face sideways
                if masked and ("leaf" in material or "canopy" in material) and not any(w in material for w in FOLIAGE):
                    failures.append(f"{name}: foliage material {material} would not be known as leaves")
        tris.extend(_placed(cache[path], pos, deg))
    roof, walls = {}, {}
    for material, p, up, _ in tris:
        if any(w in material for w in FOLIAGE):
            continue
        xs, zs = [q[0] for q in p], [q[2] for q in p]
        cells = [(i, j) for i in range(math.floor(min(xs)), math.floor(max(xs)) + 1)
                 for j in range(math.floor(min(zs)), math.floor(max(zs)) + 1)]
        for c in cells:
            roof.setdefault(c, []).append(p)
        if abs(up) < 0.4 and max(q[1] for q in p) - min(q[1] for q in p) > 0.5:
            for c in cells:
                walls.setdefault(c, []).append((min(xs), max(xs), min(zs), max(zs), min(q[1] for q in p),
                                                max(q[1] for q in p)))

    def covered(x, y, z, top=1e9):
        for a, b, c in roof.get((math.floor(x), math.floor(z)), ()):
            d = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2])
            if abs(d) < 1e-9:
                continue
            u = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / d
            v = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / d
            if u >= 0 and v >= 0 and u + v <= 1 and y + 0.25 < u * a[1] + v * b[1] + (1 - u - v) * c[1] < top:
                return True
        return False

    def by_wall(x, y, z):
        for i in range(math.floor(x - WALL_REACH), math.floor(x + WALL_REACH) + 1):
            for j in range(math.floor(z - WALL_REACH), math.floor(z + WALL_REACH) + 1):
                for x0, x1, z0, z1, y0, y1 in walls.get((i, j), ()):
                    if (x0 - WALL_REACH < x < x1 + WALL_REACH and z0 - WALL_REACH < z < z1 + WALL_REACH
                            and y0 < y + 1.5 and y1 > y + 0.3):
                        return True
        return False

    def buried(x, y, z):
        """Paving that runs on under a raised floor, where nothing can see it."""
        return covered(x, y, z, y + 1.5)

    indoor = indoor_bad = ground = ground_bad = 0.0
    for material, p, up, mean in tris:
        if up < 0.7 or any(w in material for w in FOLIAGE):
            continue
        u = [p[1][i] - p[0][i] for i in range(3)]
        v = [p[2][i] - p[0][i] for i in range(3)]
        area = 0.5 * math.hypot(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        x, y, z = (sum(q[i] for q in p) / 3 for i in range(3))
        near = any(a["min"][0] - 8 < x < a["max"][0] + 8 and a["min"][1] - 8 < z < a["max"][1] + 8 for a in areas)
        if area < 0.002 or not near or material == "cobble" and buried(x, y, z):
            continue
        # covered from five points: clearly under a roof; from none: clearly in the open
        hits = sum(covered(x + dx, y, z + dz) for dx, dz in ((0, 0), (0.7, 0), (-0.7, 0), (0, 0.7), (0, -0.7)))
        if hits == 5:
            indoor += area
            indoor_bad += area if mean > ROOFED_MOST else 0.0
        elif hits == 0 and material in GROUND and not by_wall(x, y, z):
            ground += area
            ground_bad += area if mean < OPEN_LEAST else 0.0
    print(f"  snow: {indoor:.0f} m2 under roofs ({indoor_bad:.1f} too light), "
          f"{ground:.0f} m2 of open ground ({ground_bad:.1f} too dark)")
    if indoor_bad > 0.01 * indoor + 0.5:
        failures.append(f"{name}: {indoor_bad:.1f} m2 under roofs would gather snow")
    if ground_bad > 0.05 * ground + 1.0:
        failures.append(f"{name}: {ground_bad:.1f} m2 of open ground would stay bare in winter")
