"""Shared parts for the places other than the opening set: the scene description, walls with doors and
windows, roofs and ceilings, furniture, small buildings and ground.

Coordinates are glTF metres. Yaw in the scene files: 0 faces +Z and turns counter-clockwise seen from above.
"""
import contextlib
import json
import math
import os
import random

import env_common as C
from env_common import MB, add, sub, mul, norm, cross, length, rot_y
from env_city import CHIMNEYS, pitched_roof, chimney, framed_wall, window, WASHES, TIMBERS

PI = math.pi


def face_to(p, q):
    """Scene yaw in degrees of someone at p (x, z) looking at q (x, z)."""
    return round(math.degrees(math.atan2(q[0] - p[0], q[1] - p[1])), 1) % 360.0


class Place:
    def __init__(self, name, sky):
        self.name, self.sky = name, sky
        self.static = []      # builders placed once, where they stand
        self.assets = {}      # name -> builder placed many times
        self.instances = []   # (asset name, position, yaw)
        self.shared = []      # (asset name, position, yaw): tree_a and grove, already built
        self.boxes, self.areas = [], []
        self.spots, self.props, self.seats, self.exits = {}, [], [], []
        self.when = None      # the dates that what is being built belongs to, or None for always
        self.seasonal, self.seasonal_instances = {}, []
        self.movers = []      # (name, builder, position, yaw, extra): parts the game may move
        self.first_chimney = len(CHIMNEYS)
        self.budget = 35000   # triangles that contact shading may add

    def mb(self, name):
        b = MB(f"{self.name}_{name}")
        (self.seasonal.setdefault(self.when, []) if self.when else self.static).append(b)
        return b

    def asset(self, name):
        b = MB(f"{self.name}_{name}")
        self.assets[b.name] = b
        return b

    @contextlib.contextmanager
    def during(self, *seasons):
        """What is built, placed or blocked inside belongs to these dates only."""
        before, self.when = self.when, tuple(seasons)
        try:
            yield
        finally:
            self.when = before

    def dated(self, entries, entry):
        """Add a scene-file entry, once for each date it belongs to."""
        entries.extend([dict(entry, when=w) for w in self.when] if self.when else [entry])

    def put(self, mb_or_name, pos, deg=0.0, scale=1.0):
        name = mb_or_name if isinstance(mb_or_name, str) else mb_or_name.name
        if self.when:
            self.seasonal_instances.append((name, pos, deg, self.when, scale))
            return
        (self.shared if name in ("tree_a", "grove") else self.instances).append((name, pos, deg))

    # ---- walking -------------------------------------------------------------------------------
    def obb(self, center, size):
        self.dated(self.boxes, {"center": [round(v, 3) for v in center], "size": [round(v, 3) for v in size], "yaw_deg": 0.0})

    def block(self, x, z, sx, sz, y=0.0, h=3.0):
        self.obb((x, y + h / 2, z), (sx, h, sz))

    def block_round(self, x, z, r, y=0.0, h=1.5):
        self.block(x, z, 1.42 * r, 1.42 * r, y, h)
        self.block(x, z, 2.0 * r, 0.9 * r, y, h)
        self.block(x, z, 0.9 * r, 2.0 * r, y, h)

    def block_line(self, a, b, thick, y=0.0, h=3.0):
        """A wall or fence from a to b, as upright boxes (a turned box would block too much)."""
        dx, dz = b[0] - a[0], b[1] - a[1]
        ln = math.hypot(dx, dz)
        if ln < 1e-3:
            return
        if abs(dx) < 1e-3:
            self.block((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, thick, ln, y, h)
        elif abs(dz) < 1e-3:
            self.block((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, ln, thick, y, h)
        else:
            n = max(1, int(ln / max(0.25, thick * 0.6)))
            for i in range(n + 1):
                self.block(a[0] + dx * i / n, a[1] + dz * i / n, thick, thick, y, h)

    def walk(self, x0, x1, z0, z1, y=0.0, kind="floor"):
        self.dated(self.areas, {"kind": kind, "min": [round(x0, 3), round(z0, 3)], "max": [round(x1, 3), round(z1, 3)],
                                "y": round(y, 3)})

    # ---- people and things ---------------------------------------------------------------------
    def spot(self, name, arrive, stand):
        """arrive and each stand: (x, y, z, look_x, look_z)."""
        def one(p):
            return {"position": [round(p[0], 3), round(p[1], 3), round(p[2], 3)],
                    "yaw_deg": face_to((p[0], p[2]), (p[3], p[4]))}

        self.spots[name] = {"arrive": one(arrive), "stand": [one(p) for p in stand]}

    def exit(self, to, pos, radius=1.4):
        """A way out on foot to the spot `to` in another scene."""
        self.exits.append({"to": to, "position": [round(v, 3) for v in pos], "radius": radius})

    def moving(self, name, builder, pos, deg=0.0, **extra):
        for w in self.when or (None,):
            self.movers.append((name, builder, pos, deg, dict(extra, when=w) if w else extra))

    def prop(self, name, builder, pos, deg=0.0):
        self.props.append((name, builder, pos, deg))


# ---- writing ----------------------------------------------------------------------------------------

def write(place):
    from build_all import share_out  # the same packing as the opening set
    import env_seasons
    import env_ao
    import env_high
    import env_props
    import env_wear
    placed = [(place.assets[n], pos, deg) for n, pos, deg in place.instances if n in place.assets]
    near = lambda p: abs(p[0]) < 36.0 and -58.0 < p[2] < 40.0  # noqa: E731
    env_ao.bake(place.static, placed=placed, near=near, budget=place.budget)
    env_wear.weather(place.static, near=near)
    for n, asset in place.assets.items():
        env_ao.roof_over(asset, [(pos, deg) for m, pos, deg in place.instances if m == n]
                       + [(pos, deg) for m, pos, deg, _, _ in place.seasonal_instances if m == n], place.static)
    prefix = place.name
    here = [c for c in CHIMNEYS[place.first_chimney:] if near(c)]
    if here:
        share = [c for i, c in enumerate(here) if i % 3 != 2][:6]  # not every hearth is lit
        place.mb("smoke")
        smoke(place.static[-1], share)
    for f in os.listdir(C.ASSET_DIR):
        if f.startswith(prefix + "_") and f.endswith(".glb"):
            os.remove(os.path.join(C.ASSET_DIR, f))
    env_high.prepare(prefix, place.static)
    triangles = share_out(place.static, prefix)
    static = sorted(triangles)
    extra, dated = env_seasons.pack(place, place.static, placed, near)
    triangles.update(extra)
    for name, b in place.assets.items():
        triangles[name] = b.export()
    inst = [{"asset": n, "position": [0.0, 0.0, 0.0], "rotation_y_deg": 0.0} for n in static]
    for n, pos, deg in place.instances + place.shared:
        inst.append({"asset": n, "position": [round(v, 3) for v in pos], "rotation_y_deg": round(deg, 2)})
    inst += dated
    for n, _, _ in place.shared:
        if n not in triangles:
            triangles[n] = glb_triangles(os.path.join(C.ASSET_DIR, n + ".glb"))
    sizes = {k: os.path.getsize(os.path.join(C.ASSET_DIR, k + ".glb")) for k in triangles}
    count = {}
    for i in inst:
        count[i["asset"]] = count.get(i["asset"], 0) + 1
    props = []
    for name, builder, pos, deg in place.props:
        model = env_props.build(name, builder)
        env_ao.roof_over(model, [(pos, deg)], place.static)
        tris = model.export()
        props.append({"name": name, "position": [round(v, 3) for v in pos], "rotation_y_deg": round(deg, 2),
                      "file": f"assets/environment/prop_{name}.glb", "triangles": tris})
    prop_bytes = sum(os.path.getsize(os.path.join(C.ASSET_DIR, f"prop_{p['name']}.glb")) for p in props)
    import env_moving
    moving = env_moving.write(prefix, place.movers)
    most_triangles, most_bytes = env_seasons.heaviest(triangles, inst, props + moving)
    first = next(iter(place.spots.values()))["arrive"]
    doc = {
        "version": 1,
        "units": "metres",
        "axes": "glTF: +Y up; yaw 0 faces +Z and turns counter-clockwise seen from above",
        "origin": "the floor or ground at the middle of the place",
        "sky": place.sky,
        "camera_reference": {"position": [first["position"][0], first["position"][1] + 1.6, first["position"][2]],
                             "yaw_deg": first["yaw_deg"], "vertical_fov_deg": 45.0, "aspect": [16, 9]},
        "assets": {k: {"file": f"assets/environment/{k}.glb", "triangles": triangles[k], "bytes": sizes[k],
                       "instances": count.get(k, 0)} for k in sorted(triangles)},
        "instances": inst,
        "collision_boxes": place.boxes,
        "walkable_areas": place.areas,
        "spots": place.spots,
        "exits": place.exits,
        "props": props,
        "moving": moving,
        "budget": {"instanced_triangles": most_triangles, "limit_triangles": 300000, "total_bytes": most_bytes,
                   "limit_total_bytes": 8 * 1024 * 1024},
    }
    if place.seats:
        doc["seats"] = place.seats
    with open(os.path.join(C.ASSET_DIR, prefix + ".json"), "w") as f:
        json.dump(doc, f, indent=1)
    b = doc["budget"]
    print(f"{prefix}: {b['total_bytes']} bytes, {b['instanced_triangles']} triangles drawn, {len(place.boxes)} boxes, "
          f"{len(place.areas)} walkable, {len(inst)} instances")
    for k in sorted(triangles):
        print(f"  {k}: {triangles[k]} tris {sizes[k]} B x{count.get(k, 0)}")
    return doc


def glb_triangles(path):
    import struct
    with open(path, "rb") as f:
        head = f.read(20)
        n = struct.unpack("<I", head[12:16])[0]
        doc = json.loads(f.read(n))
    return sum(doc["accessors"][p["indices"]]["count"] // 3 for m in doc["meshes"] for p in m["primitives"])


# ---- surfaces ---------------------------------------------------------------------------------------

def shade_ground(mb, lo=0.8, hi=1.0, scale=0.4):
    mb.shade = lambda p, n: lo + (hi - lo) * (0.5 + 0.5 * math.sin(p[0] * scale + 1.7 * math.sin(p[2] * scale * 0.4))
                                              * math.cos(p[2] * scale * 0.9 - p[0] * scale * 0.2))


def floor(mb, key, x0, x1, z0, z1, y=0.0, step=2.0, **kw):
    """A level sheet facing up, gridded so that vertex colour can vary across it."""
    nx, nz = max(1, int((x1 - x0) / step + 0.5)), max(1, int((z1 - z0) / step + 0.5))
    verts = [(x0 + (x1 - x0) * i / nx, y, z0 + (z1 - z0) * j / nz) for j in range(nz + 1) for i in range(nx + 1)]
    tris = []
    for j in range(nz):
        for i in range(nx):
            a = j * (nx + 1) + i
            tris += [(a, a + nx + 1, a + nx + 2), (a, a + nx + 2, a + 1)]
    mb.mesh(key, verts, tris, normals=[(0, 1, 0)] * len(verts), **kw)


def banks(mb, z_near, z_far, water, x0, x1, side=1, key="meadow"):
    """A natural river bank running from x0 to x1: a wandering slope from the ground at z_near down into the
    water toward z_far."""
    n = max(2, int(abs(x1 - x0) / 3.0))
    top, foot = [], []
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i / n
        away = min(1.0, abs(x - x0) / 9.0)
        wob = (math.sin(x * 0.19) * 1.4 + math.sin(x * 0.53 + 1.0) * 0.6) * away
        top.append((x, -0.006, z_near + side * wob))
        foot.append((x, water - 0.6, z_near + side * (wob + 0.4 + (z_far - 0.4) * away)))
    for i in range(n):
        # where it leaves a wall it is so steep and so bent that each half has to be turned to the river by itself
        toward = (0.0, 0.3, 1.0 if foot[i + 1][2] > top[i + 1][2] else -1.0)
        for t in ((top[i], foot[i], foot[i + 1]), (top[i], foot[i + 1], top[i + 1])):
            up = cross(sub(t[1], t[0]), sub(t[2], t[0]))
            mb.face(key, t if sum(a * b for a, b in zip(up, toward)) > 0 else t[::-1])
        flat = [top[i], top[i + 1], (top[i + 1][0], -0.006, z_near - side * 3.2), (top[i][0], -0.006, z_near - side * 3.2)]
        if cross(sub(flat[1], flat[0]), sub(flat[2], flat[0]))[1] < 0:
            flat = flat[::-1]
        mb.face("meadow", flat)


def arch_points(s0, s1, spring, apex, n=8):
    """A pointed arch from (s0, spring) over to (s1, spring)."""
    hw = (s1 - s0) / 2
    rise = apex - spring
    mid = (s0 + s1) / 2
    if rise <= 1e-6:
        return [(s0, spring), (s1, spring)]
    if rise < hw:  # flatter than a half circle: a plain segmental curve
        return [(mid - hw * math.cos(PI * i / (2 * n)), spring + rise * math.sin(PI * i / (2 * n)))
                for i in range(2 * n + 1)]
    c = (rise * rise - hw * hw) / (2 * hw)
    r = c + hw
    top = math.atan2(rise, -c)
    left = []
    for i in range(n + 1):
        a = PI + (top - PI) * i / n
        left.append((mid + c + r * math.cos(a), spring + r * math.sin(a)))
    right = [(2 * mid - x, y) for x, y in left[::-1][1:]]
    return left + right


class Opening:
    """A hole in a wall between s0 and s1 (metres along it): a door when the sill is at the floor."""

    def __init__(self, s0, s1, sill, head, rise=0.0, fill=None, frame="trim"):
        self.s0, self.s1, self.sill, self.head, self.rise, self.fill, self.frame = s0, s1, sill, head, rise, fill, frame

    def outline(self):
        pts = [(self.s0, self.sill)]
        pts += arch_points(self.s0, self.s1, self.head - self.rise, self.head)
        pts.append((self.s1, self.sill))
        return pts


def wall(P, mb, a, b, height, thick=0.4, key="stone", openings=(), y0=0.0, collide=True, face_key=None, gable=0.0):
    """A wall from a to b (x, z), with its openings cut through, framed, and filled. Its two faces look
    to either side of the line."""
    dx, dz = b[0] - a[0], b[1] - a[1]
    ln = math.hypot(dx, dz)
    xa = (dx / ln, 0.0, dz / ln)
    origin = (a[0], y0, a[1])
    doors = sorted([o for o in openings if o.sill <= 0.01], key=lambda o: o.s0)
    outline = [(0.0, 0.0)]
    for d in doors:
        outline += d.outline()
    outline += [(ln, 0.0), (ln, height)] + ([(ln / 2, height + gable)] if gable else []) + [(0.0, height)]
    holes = [o.outline() for o in openings if o.sill > 0.01]
    mb.extrude(key, [outline] + holes, origin, xa, (0.0, 1.0, 0.0), thick, side_key=face_key or "trim")
    n = cross(xa, (0.0, 1.0, 0.0))

    def at(s, y, off=0.0):
        return (a[0] + xa[0] * s + n[0] * off, y0 + y, a[1] + xa[2] * s + n[2] * off)

    for o in openings:
        if o.frame:
            path = o.outline()
            for off in (thick / 2, -thick / 2):
                pts = [at(s, y, off) for s, y in path]
                if o.sill > 0.01:
                    pts.append(pts[0])
                moulding(mb, o.frame, pts, n if off > 0 else mul(n, -1), 0.09, 0.06)
        if o.fill == "glass":
            glaze(mb, at, o)
        elif o.fill == "lattice":
            lattice(mb, at, o)
        elif o.fill == "bars":
            for i in range(1, 4):
                s = o.s0 + (o.s1 - o.s0) * i / 4
                beam(mb, "iron", at(s, o.sill), at(s, o.head - o.rise * 0.4), 0.035)
    if collide:
        s = 0.0
        for d in doors:
            P.block_line((a[0] + xa[0] * s, a[1] + xa[2] * s), (a[0] + xa[0] * d.s0, a[1] + xa[2] * d.s0), thick, y0,
                         height)
            s = d.s1
        P.block_line((a[0] + xa[0] * s, a[1] + xa[2] * s), (b[0], b[1]), thick, y0, height)


def beam(mb, key, a, b, r, caps=False, **kw):
    up = (0, 1, 0)
    if abs(a[0] - b[0]) + abs(a[2] - b[2]) < 0.01:
        up = (0, 0, 1)
    mb.sweep(key, [a, b], [(-r, -r), (r, -r), (r, r), (-r, r)], up, caps=caps, **kw)


def moulding(mb, key, pts, out, width, proud):
    """A flat raised band following pts on a wall whose outward normal is `out`, segment by segment."""
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]
        d = sub(b, a)
        if length(d) < 1e-4:
            continue
        t = norm(d)
        side = mul(norm(cross(out, t)), width / 2)
        ext = mul(t, width * 0.3)
        a2, b2 = sub(a, ext), add(b, ext)
        o = mul(out, proud)
        q = [add(sub(a2, side), o), add(sub(b2, side), o), add(add(b2, side), o), add(add(a2, side), o)]
        if sum(cross(sub(q[1], q[0]), sub(q[2], q[0]))[k] * out[k] for k in range(3)) < 0:
            q = q[::-1]
        mb.face(key, q)
        for u, v in ((q[0], q[1]), (q[2], q[3])):
            mb.face(key, [sub(u, o), sub(v, o), v, u])


def glaze(mb, at, o):
    """Leaded glass set in the middle of the wall, with stone mullions and a transom."""
    path = o.outline()
    pts = [at(s, y) for s, y in path]
    n = norm(sub(at(o.s0, 0, 1.0), at(o.s0, 0, 0.0)))
    for side in (0.01, -0.01):
        loop = [add(p, mul(n, side)) for p in pts]
        mb.poly("glass", [loop], mul(n, 1 if side > 0 else -1))
    w = o.s1 - o.s0
    lights = max(1, int(w / 0.55))
    for i in range(1, lights):
        s = o.s0 + w * i / lights
        top = o.head - o.rise * abs(2 * i / lights - 1) * 0.9
        beam(mb, "trim", at(s, o.sill), at(s, top - 0.05), 0.045)
    spring = o.head - o.rise
    if spring - o.sill > 1.6:
        beam(mb, "trim", at(o.s0, o.sill + (spring - o.sill) * 0.55), at(o.s1, o.sill + (spring - o.sill) * 0.55), 0.04)
    if o.rise:
        for i in range(lights):
            s0, s1 = o.s0 + w * i / lights, o.s0 + w * (i + 1) / lights
            head = arch_points(s0, s1, spring - 0.3, spring + 0.12, 5)
            for u, v in zip(head, head[1:]):
                beam(mb, "trim", at(*u), at(*v), 0.03)


def lattice(mb, at, o, pitch=0.3):
    """Open leadwork: diamonds of thin bars through which the sun falls."""
    w = o.s1 - o.s0
    top = o.head - o.rise * 0.5
    h = top - o.sill
    for slope in (1.6, -1.6):
        span = h / abs(slope)
        c = -span + pitch / 2
        while c < w:
            s0, s1 = max(0.0, c), min(w, c + span)
            if s1 - s0 > 0.05:
                y0, y1 = (s0 - c) * abs(slope), (s1 - c) * abs(slope)
                if slope < 0:
                    y0, y1 = h - y0, h - y1
                beam(mb, "iron", at(o.s0 + s0, o.sill + y0), at(o.s0 + s1, o.sill + y1), 0.011)
            c += pitch
    lights = max(1, int(w / 0.6))
    for i in range(1, lights):
        beam(mb, "trim", at(o.s0 + w * i / lights, o.sill), at(o.s0 + w * i / lights, top), 0.04)
    for y in (top, o.sill + h * 0.55):
        beam(mb, "trim", at(o.s0, y), at(o.s1, y), 0.04)


def plank_door(mb, x, y, z, w, h, yaw=0.0, key="oak"):
    """A boarded door with iron strap hinges, standing in the plane of its own x axis."""
    mb.push((x, y, z), yaw)
    mb.box(key, (0, h / 2, 0), w, h, 0.09, bevel=0.012)
    for yy in (0.35, h - 0.4):
        for side in (-0.052, 0.052):
            mb.box("iron", (-w * 0.12, yy, side), w * 0.72, 0.07, 0.012)
    for side in (-0.06, 0.06):
        mb.lathe("iron", (w * 0.34, h * 0.48, side), [(0.0, 0.0), (0.035, 0.02), (0.0, 0.04)], seg=8)
    mb.pop()


def gable_building(P, mb, x, z, w, d, eave, rise, roof="roof", yaw_quarter=0, gable_key="plaster", over=0.4):
    """A pitched roof on a footprint; the ridge runs along the building's own z."""
    mb.push((x, 0, z), yaw_quarter * PI / 2)
    pitched_roof(mb, w, d, eave, rise, roof, over=over, gable_key=gable_key)
    mb.pop()


def truss(mb, x0, x1, z, y, rise, key="oak"):
    """An arch-braced roof truss spanning x0..x1 at depth z, springing from y."""
    mid = (x0 + x1) / 2
    for sg, x in ((1, x0), (-1, x1)):
        beam(mb, key, (x, y, z), (mid, y + rise, z), 0.11)
        brace = [(x, y - 1.1, z)]
        for i in range(1, 8):
            t = i / 8
            brace.append((x + sg * (mid - x0) * 0.62 * t, y - 1.1 + (1.1 + rise * 0.55) * math.sin(t * PI / 2), z))
        mb.sweep(key, brace, [(-0.08, -0.08), (0.08, -0.08), (0.08, 0.08), (-0.08, 0.08)], (0, 0, 1))
        mb.box("trim", (x + sg * 0.12, y - 1.22, z), 0.34, 0.24, 0.34, bevel=0.05)
    beam(mb, key, (x0 + (x1 - x0) * 0.27, y + rise * 0.55, z), (x1 - (x1 - x0) * 0.27, y + rise * 0.55, z), 0.1)
    beam(mb, key, (mid, y + rise * 0.55, z), (mid, y + rise, z), 0.09)


def pitched_ceiling(mb, x0, x1, z0, z1, y, rise, key="planks", rafters=0.9):
    """The underside of a roof seen from within: two boarded slopes and their rafters, ridge along z."""
    mid = (x0 + x1) / 2
    mb.face(key, [(x0, y, z0), (mid, y + rise, z0), (mid, y + rise, z1), (x0, y, z1)], tint=(0.8, 0.76, 0.7))
    mb.face(key, [(mid, y + rise, z0), (x1, y, z0), (x1, y, z1), (mid, y + rise, z1)], tint=(0.8, 0.76, 0.7))
    z = z0 + rafters / 2
    while z < z1:
        for x in (x0, x1):
            beam(mb, "oak", (x, y - 0.06, z), (mid, y + rise - 0.06, z), 0.05)
        z += rafters
    for x, yy in ((mid, y + rise - 0.14), (x0 + 0.1, y), (x1 - 0.1, y)):
        beam(mb, "oak", (x, yy, z0), (x, yy, z1), 0.1)


def beamed_ceiling(mb, x0, x1, z0, z1, y, pitch=1.3):
    mb.face("planks", [(x0, y, z0), (x1, y, z0), (x1, y, z1), (x0, y, z1)], tint=(0.75, 0.7, 0.62))
    z = z0 + pitch / 2
    while z < z1:
        mb.box("oak", ((x0 + x1) / 2, y - 0.12, z), x1 - x0, 0.22, 0.2, bevel=0.03)
        z += pitch


# ---- furniture ----------------------------------------------------------------------------------------

def table(mb, x, y, z, w, d, h=0.78, yaw=0.0, key="oak"):
    mb.push((x, y, z), yaw)
    mb.box(key, (0, h - 0.04, 0), w, 0.08, d, bevel=0.015)
    for sx in (-1, 1):
        for sz in (-1, 1):
            mb.lathe(key, (sx * (w / 2 - 0.1), 0, sz * (d / 2 - 0.1)),
                     [(0.05, 0.0), (0.065, 0.08), (0.035, 0.16), (0.055, h * 0.55), (0.04, h - 0.18), (0.06, h - 0.07)],
                     seg=8)
        mb.box(key, (sx * (w / 2 - 0.1), 0.16, 0), 0.06, 0.07, d - 0.2)
        mb.box(key, (sx * (w / 2 - 0.1), h - 0.14, 0), 0.05, 0.12, d - 0.2)
    for sz in (-1, 1):
        mb.box(key, (0, h - 0.14, sz * (d / 2 - 0.1)), w - 0.2, 0.12, 0.05)
    mb.box(key, (0, 0.16, 0), w - 0.2, 0.06, 0.08)
    mb.pop()


def chair(mb, x, y, z, yaw, tall=1.35, seat=None):
    """A joined chair facing +z before yaw (degrees), with a high pierced back."""
    mb.push((x, y, z), math.radians(yaw))
    for sx in (-0.25, 0.25):
        mb.box("oak", (sx, 0.23, 0.22), 0.065, 0.46, 0.065, bevel=0.008)
        mb.box("oak", (sx, tall / 2, -0.23), 0.07, tall, 0.07, bevel=0.01)
        mb.lathe("gold", (sx, tall, -0.23), [(0.028, 0.0), (0.036, 0.03), (0.0, 0.075)], seg=8)
        mb.box("oak", (sx, 0.66, 0.0), 0.075, 0.05, 0.52, bevel=0.008)
        mb.box("oak", (sx, 0.55, 0.2), 0.05, 0.2, 0.05)
        mb.box("oak", (sx, 0.14, 0.0), 0.04, 0.05, 0.45)
    mb.box("oak", (0, 0.43, 0), 0.58, 0.06, 0.55, bevel=0.01)
    mb.box("cloth", (0, 0.49, 0.02), 0.5, 0.07, 0.46, bevel=0.025, tint=seat or (0.5, 0.09, 0.08))
    mb.box("oak", (0, tall - 0.09, -0.23), 0.44, 0.13, 0.045, bevel=0.012)
    mb.box("oak", (0, 0.66, -0.23), 0.44, 0.08, 0.045)
    mb.box("cloth", (0, (0.7 + tall - 0.16) / 2, -0.225), 0.32, tall - 0.86, 0.035, tint=seat or (0.5, 0.09, 0.08))
    mb.pop()


def bench(mb, x, y, z, length_, yaw=0.0, back=False):
    mb.push((x, y, z), yaw)
    mb.box("oak", (0, 0.45, 0), length_, 0.07, 0.36, bevel=0.012)
    for sx in (-length_ / 2 + 0.12, length_ / 2 - 0.12):
        mb.box("oak", (sx, 0.21, 0), 0.07, 0.42, 0.34, bevel=0.01)
        if back:
            mb.box("oak", (sx, 0.66, -0.16), 0.06, 0.44, 0.05)
    mb.box("oak", (0, 0.2, 0), length_ - 0.24, 0.07, 0.05)
    if back:
        mb.box("oak", (0, 0.82, -0.17), length_, 0.14, 0.05, bevel=0.01)
    mb.pop()


def candle(mb, x, y, z, h=0.16, lit=True):
    mb.lathe("paint", (x, y, z), [(0.018, 0.0), (0.016, h)], seg=6, tint=(0.92, 0.86, 0.66))
    if lit:
        mb.lathe("flame", (x, y + h + 0.01, z), [(0.0, 0.0), (0.016, 0.022), (0.0, 0.065)], seg=5, cap=False)


def candle_stand(mb, x, y, z, h=1.35, arms=3):
    mb.lathe("iron", (x, y, z), [(0.2, 0.0), (0.05, 0.08), (0.025, 0.14), (0.02, h)], seg=8)
    mb.box("iron", (x, y + h, z), 0.5 if arms > 1 else 0.05, 0.025, 0.03)
    for dx in ((-0.22, 0.0, 0.22) if arms == 3 else (0.0,)):
        mb.lathe("iron", (x + dx, y + h, z), [(0.02, 0.0), (0.05, 0.03)], seg=8, cap=False)
        candle(mb, x + dx, y + h + 0.02, z, 0.18)


def chandelier(mb, x, y, z, r=0.8, n=10, drop=1.4):
    pts = [(x + r * math.cos(2 * PI * i / 20), y, z + r * math.sin(2 * PI * i / 20)) for i in range(21)]
    mb.sweep("iron", pts, [(-0.025, -0.02), (0.025, -0.02), (0.025, 0.02), (-0.025, 0.02)], (0, 1, 0))
    for i in range(n):
        a = 2 * PI * i / n
        p = (x + r * math.cos(a), y, z + r * math.sin(a))
        mb.lathe("iron", p, [(0.02, 0.0), (0.05, 0.035)], seg=6, cap=False)
        candle(mb, p[0], p[1] + 0.03, p[2], 0.14)
    for i in range(4):
        a = 2 * PI * i / 4 + PI / 4
        beam(mb, "iron", (x + r * math.cos(a), y, z + r * math.sin(a)), (x, y + drop, z), 0.01)


def tongue(mb, key, x, y, z, h, w, lean, phase):
    """One round, twisting tongue of fire."""
    seg = 6
    rings = [(0.0, 0.55), (0.14, 1.0), (0.32, 0.82), (0.52, 0.55), (0.74, 0.30), (0.9, 0.13)]
    verts, normals = [], []
    for t, r in rings:
        cx = x + lean * t * t + 0.35 * w * math.sin(t * 6.0 + phase)
        cz = z + 0.2 * w * math.cos(t * 5.0 + phase)
        for i in range(seg):
            c, sn = math.cos(2 * math.pi * i / seg + t * 2.0), math.sin(2 * math.pi * i / seg + t * 2.0)
            verts.append((cx + w * r * c, y + h * t, cz + w * r * sn * 0.6))
            normals.append(norm((c, 0.3, sn)))
    top = len(verts)
    verts.append((x + lean + 0.35 * w * math.sin(6.0 + phase), y + h, z + 0.2 * w * math.cos(5.0 + phase)))
    normals.append((0.0, 1.0, 0.0))
    tris = []
    for k in range(len(rings) - 1):
        for i in range(seg):
            p, q = k * seg + i, k * seg + (i + 1) % seg
            tris += [(p, q + seg, q), (p, p + seg, q + seg)]
    last = (len(rings) - 1) * seg
    tris += [(last + i, top, last + (i + 1) % seg) for i in range(seg)]
    mb.mesh(key, verts, tris, normals=normals, tint=(0.6, 0.6, 0.6))  # a fire gathers no snow


def flames(mb, x, y, z, h, rng, w=0.08):
    """An orange tongue of fire and a shorter bright one licking before it."""
    lean, phase = rng.uniform(-0.07, 0.07), rng.uniform(0.0, 6.3)
    tongue(mb, "ember", x, y, z, h, w * 0.8, lean, phase)
    tongue(mb, "flame", x + w * 0.35, y, z + w * 0.7, h * 0.55, w * 0.5, -lean, phase + 2.0)


def hearth(mb, x, y, z, yaw, w=2.2, h=1.5):
    """A hooded stone fireplace against a wall, opening toward +z, with logs and flames."""
    mb.push((x, y, z), yaw)
    mb.box("flag", (0, 0.06, 0.45), w + 0.3, 0.12, 0.9, bevel=0.02)
    for sg in (-1, 1):
        mb.box("trim", (sg * (w / 2 - 0.12), h / 2, 0.24), 0.24, h, 0.48, bevel=0.04)
    mb.box("trim", (0, h + 0.14, 0.27), w + 0.14, 0.28, 0.58, bevel=0.05)
    hood = [(-w / 2, h + 0.28, 0.5), (w / 2, h + 0.28, 0.5), (w / 4, h + 1.6, 0.18), (-w / 4, h + 1.6, 0.18)]
    mb.face("stone", hood)
    for sg in (-1, 1):
        mb.face("stone", [(sg * w / 2, h + 0.28, 0.0), (sg * w / 2, h + 0.28, 0.5), (sg * w / 4, h + 1.6, 0.18),
                          (sg * w / 4, h + 1.6, 0.0)][::sg])
    mb.face("stone_old", [(-w / 2 + 0.24, 0.12, 0.03), (w / 2 - 0.24, 0.12, 0.03), (w / 2 - 0.24, h, 0.03),
                          (-w / 2 + 0.24, h, 0.03)], tint=(0.22, 0.18, 0.15))
    for i, (dx, dy) in enumerate(((-0.2, 0.2), (0.22, 0.2), (0.0, 0.33))):
        beam(mb, "bark", (dx - 0.4, dy, 0.2 + 0.08 * i), (dx + 0.4, dy + 0.04, 0.38 - 0.05 * i), 0.065, caps=True)
    rng = random.Random(5)
    for i in range(9):
        fx = -0.4 + 0.1 * i
        flames(mb, fx, 0.25, 0.3 + 0.035 * (i % 3), rng.uniform(0.35, 0.75) * (1 - abs(fx)), rng)
    mb.pop()


def chest(mb, x, y, z, yaw, w=1.2):
    mb.push((x, y, z), yaw)
    mb.box("oak", (0, 0.29, 0), w, 0.5, 0.58, bevel=0.015)
    lid = [(-0.3, 0.54), (-0.26, 0.64), (-0.12, 0.71), (0.12, 0.71), (0.26, 0.64), (0.3, 0.54)]
    mb.extrude("oak", [lid], (0, 0, 0), (0, 0, 1), (0, 1, 0), w + 0.04)
    for sx in (-w * 0.36, 0.0, w * 0.36):
        mb.box("iron", (sx, 0.29, 0), 0.07, 0.52, 0.6)
        strap = [(sx, v + 0.008, u) for u, v in lid]
        mb.sweep("iron", strap, [(-0.035, -0.006), (0.035, -0.006), (0.035, 0.006), (-0.035, 0.006)], (0, 1, 0))
    mb.box("gold", (0.18, 0.46, 0.3), 0.12, 0.15, 0.03, bevel=0.008)
    for sx in (-w / 2 + 0.06, w / 2 - 0.06):
        for sz in (-0.23, 0.23):
            mb.box("oak", (sx, 0.04, sz), 0.1, 0.08, 0.1)
    mb.pop()


BOOK_COLOURS = [(0.42, 0.10, 0.07), (0.16, 0.20, 0.34), (0.35, 0.24, 0.12), (0.18, 0.28, 0.17), (0.52, 0.40, 0.24),
                (0.30, 0.08, 0.10)]


def shelves(mb, x, y, z, yaw, w=1.8, h=2.4, seed=1, scrolls=False):
    """An open press of ledgers (or rolls), facing +z."""
    rng = random.Random(seed)
    mb.push((x, y, z), yaw)
    for sx in (-w / 2, 0.0, w / 2):
        mb.box("oak", (sx, h / 2, 0), 0.07, h, 0.42, bevel=0.008)
    mb.box("oak", (0, h / 2, -0.2), w, h, 0.03)
    mb.box("oak", (0, h + 0.05, 0.02), w + 0.16, 0.12, 0.5, bevel=0.02)
    levels = 5
    for level in range(levels):
        sy = 0.08 + (h - 0.1) * level / levels
        mb.box("oak", (0, sy, 0), w, 0.05, 0.42)
        px = -w / 2 + 0.06
        while px < w / 2 - 0.1:
            if abs(px) < 0.09:
                px = 0.09
            if scrolls and level % 2:
                for k in range(3):
                    r = 0.035
                    cx, cy = px + r, sy + 0.06 + k * 0.066
                    mb.sweep("paint", [(cx, cy, -0.15), (cx, cy, rng.uniform(0.06, 0.17))],
                             [(r * math.cos(a), r * math.sin(a)) for a in (0, 1.57, 3.14, 4.71)], (0, 1, 0),
                             caps=True, tint=(0.80, 0.70, 0.48))
                px += 0.085
                continue
            bw = rng.uniform(0.045, 0.11)
            bh = rng.uniform(0.26, (h - 0.1) / levels - 0.07)
            if rng.random() < 0.08:
                px += bw
                continue
            col = BOOK_COLOURS[rng.randrange(len(BOOK_COLOURS))]
            mb.box("paint", (px + bw / 2, sy + 0.025 + bh / 2, 0.02 + rng.uniform(-0.02, 0.02)), bw - 0.006, bh, 0.3,
                   tint=col, skip=("z-", "y-"))
            mb.box("gold", (px + bw / 2, sy + 0.025 + bh * 0.8, 0.175), bw - 0.012, 0.012, 0.004, skip=("z-",))
            px += bw
    mb.pop()


def barrel(mb, x, y, z, r=0.34, h=0.85, key="oak"):
    mb.lathe(key, (x, y, z), [(r * 0.8, 0.0), (r * 0.95, h * 0.22), (r, h * 0.5), (r * 0.95, h * 0.78),
                              (r * 0.8, h)], seg=12)
    for t, k in ((0.08, 0.86), (0.3, 0.985), (0.7, 0.985), (0.92, 0.86)):
        mb.lathe("iron", (x, y, z), [(r * k, h * t - 0.022), (r * k + 0.006, h * t + 0.022)], seg=12, cap=False)


def sack(mb, x, y, z, s=1.0, tint=(0.31, 0.215, 0.105)):
    """A full sack slumped on its base: creased toward the tie, bulging where it will, the neck fallen to one side."""
    rng = random.Random(round(x * 97 + z * 61 + s * 13, 2))
    k = rng.uniform(0.82, 1.12)
    phase, sag = rng.random(), rng.uniform(0.05, 0.11)
    prof = [(0.24, 0.0), (0.315, 0.07), (0.30, 0.24), (0.245, 0.40), (0.13, 0.51), (0.05, 0.545), (0.105, 0.63),
            (0.0, 0.60)]
    creased = (0.0, 0.02, 0.05, 0.10, 0.22, 0.05, 0.28, 0.0)
    lean = 2 * PI * rng.random()

    def bulge(t, ring):
        belly = 1.0 + sag * math.sin(2 * PI * (2 * t + phase)) * (1.0 if ring in (1, 2, 3) else 0.3)
        return belly * (1.0 + creased[ring] * (1 if round(t * 12) % 2 else -1))

    def colour(t, up, ring):
        m = k * (0.62 if ring == 0 else 0.45 if ring == 5 else 0.72 if ring == 4 else 1.0)
        m *= 1.0 - 0.14 * (round(t * 12) % 2) * (creased[ring] > 0.04)
        return tuple(c * m for c in tint)

    mb.shell("sacking", (x, y, z), [(r * s, h * s) for r, h in prof], 12, colour, bulge,
             (0.10 * s * math.cos(lean), 0.10 * s * math.sin(lean)))


def crate(mb, x, y, z, s=0.6, yaw=0.0):
    mb.push((x, y, z), yaw)
    mb.box("planks", (0, s / 2, 0), s, s, s, bevel=0.012)
    for sx in (-s / 2, s / 2):
        for sz in (-s / 2, s / 2):
            mb.box("oak", (sx, s / 2, sz), 0.06, s + 0.03, 0.06)
    for yy in (0.03, s - 0.03):
        mb.box("oak", (0, yy, s / 2), s, 0.06, 0.05)
        mb.box("oak", (0, yy, -s / 2), s, 0.06, 0.05)
    mb.pop()


def wheel(mb, x, y, z, r, yaw=0.0, spokes=10, key="oak"):
    """A cart wheel standing in its own x-y plane."""
    mb.push((x, y, z), yaw)
    rim = [(r * math.cos(2 * PI * i / 20), r * math.sin(2 * PI * i / 20), 0) for i in range(21)]
    mb.sweep(key, rim, [(-0.035, -0.035), (0.035, -0.035), (0.035, 0.035), (-0.035, 0.035)], (0, 0, 1))
    for i in range(spokes):
        a = 2 * PI * i / spokes
        beam(mb, key, (0, 0, 0), (r * math.cos(a), r * math.sin(a), 0), 0.022)
    mb.sweep(key, [(0, 0, -0.1), (0, 0, 0.1)], [(0.09 * math.cos(a), 0.09 * math.sin(a)) for a in
                                               [i * PI / 4 for i in range(8)]], (0, 1, 0), caps=True)
    mb.pop()


def cart(mb, x, y, z, yaw, load=None):
    mb.push((x, y, z), yaw)
    for sg in (-1, 1):
        wheel(mb, sg * 0.72, 0.55, 0.0, 0.55, PI / 2)
        mb.box("oak", (sg * 0.58, 0.95, 0.0), 0.06, 0.34, 1.9, bevel=0.01)
        beam(mb, "oak", (sg * 0.4, 0.75, 0.9), (sg * 0.3, 0.35, 2.4), 0.04, caps=True)
    mb.box("iron", (0, 0.55, 0), 1.44, 0.06, 0.06)
    mb.box("planks", (0, 0.74, 0), 1.12, 0.09, 1.9)
    for sz in (-0.95, 0.95):
        mb.box("oak", (0, 0.95, sz), 1.1, 0.3, 0.05, bevel=0.01)
    if load == "sacks":
        for dx, dz, s in ((-0.25, -0.55, 1.0), (0.25, -0.35, 0.9), (-0.2, 0.15, 0.95), (0.24, 0.45, 1.0),
                          (0.0, -0.1, 0.85)):
            sack(mb, dx, 0.78 + (0.2 if dx == 0.0 else 0.0), dz, s)
    mb.pop()


def fence(P, mb, a, b, h=0.95, collide=True, y=0.0):
    """Split oak posts with two rails."""
    ln = math.hypot(b[0] - a[0], b[1] - a[1])
    n = max(1, int(ln / 1.7))
    for i in range(n + 1):
        t = i / n
        x, z = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
        mb.box("timber", (x, y + h / 2 - 0.05, z), 0.12, h + 0.1, 0.12, ry=mb.rng.uniform(-0.4, 0.4), tint=(1, 0.95, 0.9))
    for yy in (h * 0.45, h * 0.82):
        for i in range(n):
            t0, t1 = i / n, (i + 1) / n
            beam(mb, "planks", (a[0] + (b[0] - a[0]) * t0, y + yy + mb.rng.uniform(-0.03, 0.03),
                                a[1] + (b[1] - a[1]) * t0),
                 (a[0] + (b[0] - a[0]) * t1, y + yy + mb.rng.uniform(-0.03, 0.03), a[1] + (b[1] - a[1]) * t1), 0.035)
    if collide:
        P.block_line(a, b, 0.16, y, h)


def lantern(mb, x, y, z):
    """A horn lantern hanging from a hook."""
    for dy in (0.0, 0.26):
        mb.box("iron", (x, y + dy, z), 0.17, 0.025, 0.17)
    for sx in (-0.07, 0.07):
        for sz in (-0.07, 0.07):
            mb.box("iron", (x + sx, y + 0.13, z + sz), 0.015, 0.26, 0.015)
    # the flame seen through horn: bright at the heart and fading toward the frame
    mb.shell("flame", (x, y + 0.02, z), [(0.03, 0.0), (0.052, 0.05), (0.056, 0.13), (0.04, 0.20), (0.0, 0.235)], 8,
             (1.0, 1.0, 1.0))
    mb.lathe("iron", (x, y + 0.27, z), [(0.11, 0.0), (0.0, 0.09)], seg=4, phase=PI / 4, smooth=False, cap=False)
    beam(mb, "iron", (x, y + 0.36, z), (x, y + 0.5, z), 0.008)


def cottage(P, mb, x, z, w, d, yaw, roof="thatch", seed=0, door=True, collide=True):
    """A one-floor house of plaster and timber under a steep roof, gable to the front (+z before yaw, radians)."""
    rng = random.Random(seed)
    h = rng.uniform(2.2, 2.5)
    k = rng.uniform(0.82, 1.0)
    mb.push((x, 0, z), yaw)
    mb.box("stone_old", (0, 0.2, 0), w + 0.08, 0.4, d + 0.08, bevel=0.03)
    pick = random.Random(seed * 31 + 5)
    wash = tuple(min(1.0, c * k * 1.04) for c in WASHES[pick.randrange(len(WASHES))])
    mb.tints["timber"] = TIMBERS[pick.randrange(len(TIMBERS))]
    mb.box("plaster", (0, 0.4 + (h - 0.4) / 2, 0), w - 0.05, h - 0.4, d - 0.05, tint=wash)
    for turn, width, depth in ((0.0, w, d), (PI / 2, d, w), (-PI / 2, d, w), (PI, w, d)):
        mb.push((0, 0, 0), turn)
        framed_wall(mb, width, 0.4, h - 0.4, depth / 2 - 0.02, brace=True)
        if turn:
            window(mb, rng.uniform(-0.6, 0.6), 1.45, depth / 2 + 0.06, 0.6, 0.55, shutters=True)
        mb.pop()
    mb.tints.pop("timber")
    if door:
        dx = -w * 0.22
        plank_door(mb, dx, 0.02, d / 2 + 0.07, 0.95, 1.95)
        mb.box("oak", (dx, 2.04, d / 2 + 0.07), 1.2, 0.13, 0.16, bevel=0.02)
        window(mb, w * 0.22, 1.35, d / 2 + 0.07, 0.75, 0.6, shutters=True)
    rise = w * (0.62 if roof == "thatch" else 0.52)
    over = 0.5 if roof == "thatch" else 0.35
    pitched_roof(mb, w, d, h, rise, roof, over=over)
    if roof == "thatch":
        # the thick rounded edge of the thatch
        half = w / 2 + over
        y_edge = h - over * rise / (w / 2)
        for z_ in (-d / 2 - over, d / 2 + over):
            mb.sweep("thatch", [(-half, y_edge, z_), (0, h + rise, z_), (half, y_edge, z_)],
                     [(0.11 * math.cos(a), 0.11 * math.sin(a)) for a in [i * PI / 3 for i in range(6)]], (0, 0, 1))
        for sg in (-1, 1):
            mb.sweep("thatch", [(sg * half, y_edge, -d / 2 - over), (sg * half, y_edge, d / 2 + over)],
                     [(0.12 * math.cos(a), 0.12 * math.sin(a)) for a in [i * PI / 3 for i in range(6)]], (0, 1, 0))
    chimney(mb, w * 0.26, -d * 0.22, h + rise * 0.25, rise * 0.85 + 0.55)
    mb.pop()
    if collide:
        c, s = abs(math.cos(yaw)), abs(math.sin(yaw))
        P.block(x, z, w * c + d * s + 0.1, w * s + d * c + 0.1)


def smoke(mb, chimneys):
    """A column of smoke over each chimney: two crossed sheets that widen as they rise. The renderer fills them with
    rising puffs, by the height on the sheet, and lets the wind carry their upper part."""
    for n, (x, y, z) in enumerate(chimneys):
        h, rows = 4.2 + 0.6 * (n % 3), 6
        for turn in (0.3, 0.3 + PI / 2):
            c, s = math.cos(turn), math.sin(turn)
            pts, uvs = [], []
            for j in range(rows + 1):
                t = j / rows
                w, lean = 0.24 + 1.15 * t ** 0.8, 1.5 * t * t
                for sg in (-1, 1):
                    pts.append((x + lean + sg * c * w, y + h * t, z + 0.3 * lean + sg * s * w))
                    uvs.append((0.5 + 0.5 * sg, 1.0 - t))
            tris = [q for j in range(rows) for q in ((2 * j, 2 * j + 1, 2 * j + 3), (2 * j, 2 * j + 3, 2 * j + 2))]
            mb.mesh("smoke", pts, tris, normals=[(0, 1, 0)] * len(pts), uvs=uvs)


def fingerpost(P, mb, x, z, arms, y=0.0):
    """A way-mark: a post with a pointing board for each road. arms are headings in degrees (0 = +z)."""
    mb.box("oak", (x, y + 1.25, z), 0.16, 2.5, 0.16, bevel=0.03)
    mb.lathe("oak", (x, y + 2.5, z), [(0.12, 0.0), (0.0, 0.18)], seg=4, smooth=False, phase=PI / 4)
    for i, deg in enumerate(arms):
        yy = y + 2.22 - 0.3 * i
        mb.push((x, yy, z), math.radians(deg) - PI / 2)
        pts = [(0.05, -0.11), (0.82, -0.11), (1.0, 0.0), (0.82, 0.11), (0.05, 0.11)]
        mb.extrude("planks", [pts], (0, 0, 0), (1, 0, 0), (0, 1, 0), 0.05)
        for k in (-1, 1):
            mb.box("paint", (0.44, 0.0, k * 0.028), 0.54, 0.05, 0.004, tint=(0.13, 0.08, 0.05))
        mb.pop()
    P.block(x, z, 0.2, 0.2, y, 2.0)


def banner_pole(P, mb, key, x, y, z, h=4.6, yaw=0.0, w=0.9, hgt=2.0, point=0.0, notch=0.0):
    from env_arcade import hang
    mb.push((x, y, z), yaw)
    beam(mb, "oak", (0, 0, 0), (0, h, 0), 0.05)
    mb.lathe("gold", (0, h, 0), [(0.04, 0.0), (0.09, 0.08), (0.03, 0.16), (0.06, 0.24), (0.0, 0.4)], seg=8)
    mb.box("stone_old", (0, 0.1, 0), 0.45, 0.2, 0.45, bevel=0.04)
    hang(mb, key, (0, h - 0.2, 0.16), (1, 0, 0), w, hgt, point=point, notch=notch, back=0.16, wave_scale=0.6)
    mb.pop()
    P.block(x, z, 0.4, 0.4, y, 2.0)
