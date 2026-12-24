"""The far side: the ground rising from the river, the rocky wooded hill, the castle on it and the
cathedral whose lantern tower tops the skyline. All of it is built to stand on the terrain."""
import math
import random

from env_common import MB, add, sub, mul, norm, cross, planar_uv

FAR_QUAY = -62.0
CENTRE = (40.0, -142.0)
RADII = (50.0, 40.0)
TOP = 23.5
TOWER = (49.5, -140.0)


def _smooth(a, b, x):
    t = min(1.0, max(0.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def radial(x, z):
    d = math.hypot((x - CENTRE[0]) / RADII[0], (z - CENTRE[1]) / RADII[1])
    ang = math.atan2(z - CENTRE[1], x - CENTRE[0])
    return d * (1.0 + 0.09 * math.sin(ang * 5 + 1.3) + 0.05 * math.sin(ang * 11))


def height(x, z):
    """Ground height beyond the far quay."""
    base = -0.5 + min(max(0.0, FAR_QUAY - z), 55.0) * 0.135 + max(0.0, FAR_QUAY - 55.0 - z) * 0.02
    base += 0.9 * math.sin(x * 0.071) * math.sin(z * 0.053) * _smooth(0.0, 18.0, FAR_QUAY - z)
    d = radial(x, z)
    slope = _smooth(1.45, 0.82, d)
    cliff = _smooth(0.80, 0.62, d)
    ragged = 1.6 * math.sin(x * 0.29 + z * 0.17) * math.sin(z * 0.23 - x * 0.11)
    h = base + 8.0 * slope + (TOP - 8.0 - base) * cliff + ragged * slope * (1 - cliff)
    # crags: upright ribs and gullies in the steep band under the walls
    band = _smooth(0.98, 0.80, d) * _smooth(0.58, 0.68, d)
    ang = math.atan2(z - CENTRE[1], x - CENTRE[0])
    h += band * (5.0 * abs(math.sin(ang * 13 + 2.0 * math.sin(ang * 4))) - 2.0 + 1.5 * math.sin(x * 0.5 + z * 0.31))
    # a long wooded ridge behind everything
    ridge = _smooth(-178.0, -235.0, z) * (17.0 + 7.0 * math.sin(x * 0.028) + 3.0 * math.sin(x * 0.091))
    return max(h, base + ridge)


def terrain(mb):
    step = 4.0
    xs = [-228 + step * i for i in range(115)]
    zs = [FAR_QUAY - 0.4 - step * j for j in range(47)]
    rng = random.Random(3)
    pts = []
    for j, z in enumerate(zs):
        for i, x in enumerate(xs):
            jx = rng.uniform(-1.2, 1.2) if j else 0.0
            jz = rng.uniform(-1.2, 1.2) if j else 0.0
            pts.append((x + jx, height(x + jx, z + jz), z + jz))
    n = len(xs)
    sets = {"canopy_hill": [], "rock": []}
    normals = [[0.0, 0.0, 0.0] for _ in pts]
    tris = []
    for j in range(len(zs) - 1):
        for i in range(n - 1):
            a = j * n + i
            for t in ((a, a + 1, a + n + 1), (a, a + n + 1, a + n)):
                c = cross(sub(pts[t[1]], pts[t[0]]), sub(pts[t[2]], pts[t[0]]))
                if c[1] < 0:
                    t = (t[0], t[2], t[1])
                    c = mul(c, -1)
                tris.append((t, norm(c)))
                for v in t:
                    for k in range(3):
                        normals[v][k] += c[k]
    for t, nn in tris:
        steep = nn[1] < 0.74
        sets["rock" if steep else "canopy_hill"].append(t)
    mb.shade = lambda p, nn: 0.82 + 0.18 * (0.5 + 0.5 * math.sin(p[0] * 0.19 + p[2] * 0.13) * math.sin(p[2] * 0.31))
    smooth = [norm(tuple(v)) for v in normals]
    for key, faces in sets.items():
        used = sorted({v for t in faces for v in t})
        index = {v: i for i, v in enumerate(used)}
        if key == "rock":
            for t in faces:
                c = norm(cross(sub(pts[t[1]], pts[t[0]]), sub(pts[t[2]], pts[t[0]])))
                nn = [norm(add(mul(c, 0.55), mul(smooth[v], 0.45))) for v in t]
                uvs = [planar_uv(pts[v], c, 14.0) for v in t]
                mb.mesh(key, [pts[v] for v in t], [(0, 1, 2)], normals=nn, uvs=uvs, tint=(0.58, 0.55, 0.48))
        else:
            mb.mesh(key, [pts[v] for v in used], [tuple(index[v] for v in t) for t in faces],
                    uvs=[(pts[v][0] / 9.0, pts[v][2] / 9.0) for v in used],
                    normals=[smooth[v] for v in used])
    mb.shade = None
    # outcrops and boulders breaking the line of the cliff
    for k in range(110):
        a = rng.uniform(0, 2 * math.pi)
        d = rng.uniform(0.64, 0.96)
        x, z = CENTRE[0] + RADII[0] * d * math.cos(a), CENTRE[1] + RADII[1] * d * math.sin(a)
        if radial(x, z) < 0.6 or z > FAR_QUAY:
            continue
        r = rng.uniform(0.8, 2.2)
        tall = rng.uniform(1.6, 3.2)
        k = rng.uniform(0.36, 0.62)
        mb.lathe("rock", (x, height(x, z) - r * 1.5, z), [(r, 0.0), (r * 1.05, r * tall * 0.45),
                                                           (r * 0.75, r * tall * 0.82), (r * 0.4, r * tall * 0.95)],
                 seg=5, smooth=False, scale=(1.0, rng.uniform(0.5, 1.2)), phase=rng.uniform(0, 6),
                 tint=(k, k * 0.96, k * 0.90))


def ground_low(pts):
    return min(height(x, z) for x, z in pts)


def crenels(mb, a, b, y, thick):
    ln = math.hypot(b[0] - a[0], b[1] - a[1])
    yaw = math.atan2(-(b[1] - a[1]), b[0] - a[0])
    n = int(ln / 2.0)
    for i in range(n):
        f = (i + 0.5) / n
        mb.box("castle", (a[0] + (b[0] - a[0]) * f, y + 0.55, a[1] + (b[1] - a[1]) * f), 1.05, 1.1, thick + 0.25,
               ry=yaw, skip=("y-",))


def wall(mb, a, b, top, thick=2.0):
    ln = math.hypot(b[0] - a[0], b[1] - a[1])
    yaw = math.atan2(-(b[1] - a[1]), b[0] - a[0])
    low = ground_low([(a[0] + (b[0] - a[0]) * i / 8, a[1] + (b[1] - a[1]) * i / 8) for i in range(9)]) - 3.0
    c = ((a[0] + b[0]) / 2, (low + top) / 2, (a[1] + b[1]) / 2)
    mb.box("castle", c, ln, top - low, thick, ry=yaw, skip=("y-",))
    mb.box("trim", (c[0], top - 0.3, c[2]), ln, 0.35, thick + 0.55, ry=yaw)
    crenels(mb, a, b, top, thick)
    n = int(ln / 4.0)
    for i in range(n):
        f = (i + 0.5) / n
        x, z = a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f
        out = (math.sin(yaw), math.cos(yaw))
        for sg in (-1, 1):
            mb.box("window", (x + sg * out[0] * (thick / 2 + 0.03), top - 2.6, z + sg * out[1] * (thick / 2 + 0.03)),
                   0.45, 1.5, 0.05, ry=yaw)


def round_tower(mb, x, z, r, top, roof=True, seg=12):
    low = ground_low([(x + r * math.cos(a), z + r * math.sin(a)) for a in (0, 1.6, 3.1, 4.7)]) - 3.0
    mb.lathe("castle", (x, low, z), [(r * 1.18, 0.0), (r, 5.0), (r, top - low - 1.4), (r * 1.14, top - low - 0.9),
                                     (r * 1.14, top - low)], seg=seg, smooth=True)
    if roof:
        mb.lathe("slate", (x, top, z), [(r * 1.28, 0.0), (r * 0.5, r * 1.5), (0.0, r * 2.9)], seg=seg, smooth=False,
                 cap=False)
    else:
        for k in range(seg // 2):
            a = 2 * math.pi * k / (seg // 2)
            mb.box("castle", (x + r * math.cos(a), top + 0.55, z + r * math.sin(a)), 1.1, 1.1, 1.1, ry=-a)
    for k, a in enumerate((1.57, 2.3, 0.85)):
        mb.box("window", (x + math.cos(a) * (r + 0.02), top - 3.0 - k * 2.6, z + math.sin(a) * (r + 0.02)), 0.5, 1.4,
               0.3, ry=math.pi / 2 - a)


def flag(mb, x, y, z, h=4.5):
    mb.box("iron", (x, y + h / 2, z), 0.14, h, 0.14)
    pts = [(x, y + h, z), (x, y + h - 1.3, z), (x + 2.6, y + h - 0.9, z + 0.3), (x + 2.4, y + h - 0.2, z + 0.3)]
    mb.face("paint", pts, tint=(0.55, 0.05, 0.03))
    mb.face("paint", pts[::-1], tint=(0.55, 0.05, 0.03))


def hall(mb, x, z, w, d, wall_top, rise, yaw=0.0):
    low = ground_low([(x + a, z + b) for a in (-w / 2, w / 2) for b in (-d / 2, d / 2)]) - 2.0
    mb.push((x, 0, z), yaw)
    mb.box("castle", (0, (low + wall_top) / 2, 0), w, wall_top - low, d, skip=("y-",))
    for sg in (-1, 1):
        pts = [(-w / 2 - 0.3, wall_top, sg * (d / 2 + 0.4)), (w / 2 + 0.3, wall_top, sg * (d / 2 + 0.4)),
               (w / 2 + 0.3, wall_top + rise, 0), (-w / 2 - 0.3, wall_top + rise, 0)]
        mb.face("slate", pts if sg > 0 else pts[::-1])
        end = [(sg * w / 2, wall_top, d / 2), (sg * w / 2, wall_top, -d / 2), (sg * w / 2, wall_top + rise, 0)]
        mb.face("castle", end if sg > 0 else end[::-1])
    for level in range(2):
        for i in range(int(w / 2.6)):
            mb.box("window", (-w / 2 + w * (i + 0.5) / int(w / 2.6), wall_top - 2.0 - level * 3.4, d / 2 + 0.03), 0.8,
                   1.8, 0.05)
    mb.pop()


def square_tower(mb, x, z, w, top):
    low = ground_low([(x + a, z + b) for a in (-w / 2, w / 2) for b in (-w / 2, w / 2)]) - 3.0
    mb.box("castle", (x, (low + top) / 2, z), w, top - low, w, skip=("y-",))
    mb.box("trim", (x, top - 0.2, z), w + 0.5, 0.3, w + 0.5)
    h = w / 2
    for a, b in (((x - h, z + h), (x + h, z + h)), ((x + h, z + h), (x + h, z - h)), ((x - h, z - h), (x - h, z + h))):
        crenels(mb, a, b, top, 0.5)
    for k in (0, 1):
        mb.box("window", (x, top - 2.4 - k * 3.0, z + h + 0.03), 0.6, 1.3, 0.05)


def castle(mb):
    """Long low curtain walls along the crest, a few towers, a keep and halls behind."""
    y = TOP
    mb.shade = lambda p, n: 0.70 + 0.24 * _smooth(TOP - 6, TOP + 8, p[1])
    corners = [(9.0, -137.0), (15.0, -126.0), (28.0, -121.0), (42.0, -122.0), (56.0, -124.0), (68.0, -132.0),
               (68.0, -150.0), (54.0, -159.0), (28.0, -160.0), (13.0, -150.0)]
    for i, a in enumerate(corners):
        b = corners[(i + 1) % len(corners)]
        wall(mb, a, b, y + 5.2, thick=1.6)
    for i, (x, z) in enumerate(corners):
        if i in (1, 4):
            square_tower(mb, x, z, 4.2, y + 9.0)
        else:
            round_tower(mb, x, z, 1.9 if i % 2 == 0 else 1.5, y + (8.0 if i % 3 else 7.0), roof=i in (0, 5), seg=10)
    # the gatehouse
    for dx in (-2.4, 2.4):
        round_tower(mb, 35.0 + dx, -121.0, 1.6, y + 8.4, roof=False, seg=10)
    mb.box("castle", (35.0, y + 5.8, -121.3), 3.4, 2.4, 1.8)
    mb.box("window", (35.0, y + 1.5, -120.6), 2.0, 3.2, 0.2)
    hall(mb, 23.0, -139.0, 12.0, 7.0, y + 8.0, 3.6)
    square_tower(mb, 17.0, -136.0, 5.0, y + 12.5)
    square_tower(mb, 31.0, -141.0, 4.0, y + 14.0)
    flag(mb, 17.0, y + 12.5, -136.0)
    flag(mb, 31.0, y + 14.0, -141.0)
    round_tower(mb, 27.5, -134.0, 1.4, y + 12.0, seg=10)
    hall(mb, 24.0, -153.0, 14.0, 7.0, y + 8.0, 4.0)
    mb.shade = None


def pinnacle(mb, x, y, z, r, h):
    mb.lathe("castle", (x, y, z), [(r, 0.0), (r, h * 0.35)], seg=4, smooth=False, phase=math.pi / 4)
    mb.lathe("castle", (x, y + h * 0.35, z), [(r * 1.25, 0.0), (0.0, h * 0.65)], seg=4, smooth=False, phase=math.pi / 4)


def lancet(mb, x, y, z, w, h, yaw):
    """A tall pointed window on a face looking along yaw (0 = +z)."""
    mb.push((x, y, z), yaw)
    pts = [(-w / 2, 0), (w / 2, 0), (w / 2, h * 0.75), (0, h), (-w / 2, h * 0.75)]
    mb.face("window", [(px, py, 0.05) for px, py in pts])
    for sg in (-1, 1):
        mb.box("trim", (sg * (w / 2 + 0.16), h * 0.38, 0.12), 0.3, h * 0.78, 0.3)
        mb.box("trim", (sg * w * 0.28, h * 0.87, 0.12), w * 0.72, 0.24, 0.3, rz=-sg * 0.82)
    mb.box("trim", (0, h * 0.38, 0.09), 0.16, h * 0.76, 0.1)
    mb.pop()


def cathedral(mb):
    y = TOP
    tx, tz = TOWER
    mb.shade = lambda p, n: 0.68 + 0.22 * _smooth(TOP, TOP + 24, p[1])
    # nave and choir, running left and right of the tower
    for x0, x1, eave, rise in ((tx - 14.0, tx - 2.4, y + 10.5, 5.0), (tx + 2.4, tx + 12.0, y + 10.0, 4.5)):
        mid, w = (x0 + x1) / 2, x1 - x0
        mb.box("castle", (mid, (y - 3 + eave) / 2, tz), w, eave - y + 3, 9.0, skip=("y-",))
        for sg in (-1, 1):
            pts = [(x0 - 0.2, eave, tz + sg * 5.0), (x1 + 0.2, eave, tz + sg * 5.0), (x1 + 0.2, eave + rise, tz),
                   (x0 - 0.2, eave + rise, tz)]
            mb.face("slate", pts if sg > 0 else pts[::-1])
            end = x0 if sg < 0 else x1
            tri = [(end, eave, tz + 4.5), (end, eave, tz - 4.5), (end, eave + rise, tz)]
            mb.face("castle", tri if sg > 0 else tri[::-1])
        # aisle, buttresses, flying buttresses
        mb.box("castle", (mid, (y - 3 + y + 6) / 2, tz + 6.4), w, 9.0, 3.8, skip=("y-",))
        pts = [(x0, y + 6, tz + 8.4), (x1, y + 6, tz + 8.4), (x1, y + 8.2, tz + 4.5), (x0, y + 8.2, tz + 4.5)]
        mb.face("slate", pts)
        x = x0 + 0.5
        while x <= x1:
            mb.box("castle", (x, y + 2.5, tz + 9.0), 0.8, 11.0, 1.6)
            pinnacle(mb, x, y + 8.0, tz + 9.0, 0.5, 4.2)
            mb.box("castle", (x, y + 9.4, tz + 6.7), 0.5, 0.6, 5.2, rx=0.55)
            pinnacle(mb, x, eave, tz + 4.7, 0.35, 2.6)
            x += 3.4
        x = x0 + 2.2
        while x < x1 - 1:
            lancet(mb, x, y + 8.4, tz + 4.5, 1.3, eave - y - 9.0, 0.0)
            x += 3.4
    # transept gable facing the river
    mb.box("castle", (tx + 7.0, (y - 3 + y + 14) / 2, tz + 6.0), 6.0, 17.0, 6.0, skip=("y-",))
    mb.face("castle", [(tx + 4.0, y + 14, tz + 9.0), (tx + 10.0, y + 14, tz + 9.0), (tx + 7.0, y + 19.5, tz + 9.0)])
    for sg in (-1, 1):
        pts = [(tx + 7 + sg * 3.3, y + 13.8, tz + 9.2), (tx + 7 + sg * 3.3, y + 13.8, tz + 2.0),
               (tx + 7, y + 19.9, tz + 2.0), (tx + 7, y + 19.9, tz + 9.2)]
        mb.face("slate", pts if sg > 0 else pts[::-1])
        pinnacle(mb, tx + 7 + sg * 3.0, y + 14, tz + 9.0, 0.6, 5.0)
    lancet(mb, tx + 7.0, y + 6.0, tz + 9.0, 2.6, 9.0, 0.0)
    # the two slim west towers
    for sg in (-1, 1):
        x, z = tx - 14.5, tz + sg * 4.0
        mb.box("castle", (x, y + 6.5, z), 2.6, 19.0, 2.6, skip=("y-",))
        for k in range(2):
            lancet(mb, x, y + 6.0 + k * 4.5, z + 1.3, 0.7, 3.4, 0.0)
        mb.lathe("slate", (x, y + 16.0, z), [(1.55, 0.0), (0.0, 7.5)], seg=8, smooth=False, cap=False)
        for a in (-1, 1):
            for b in (-1, 1):
                pinnacle(mb, x + a * 1.2, y + 16.0, z + b * 1.2, 0.3, 3.0)
    # the lantern tower: slender, three stages, corner buttresses carried up into pinnacles
    stages = [(y - 3.0, y + 13.0, 2.6), (y + 13.0, y + 20.0, 2.25), (y + 20.0, y + 29.0, 1.95)]
    for i, (lo, hi, half) in enumerate(stages):
        mb.box("castle", (tx, (lo + hi) / 2, tz), half * 2, hi - lo, half * 2, skip=("y-",))
        mb.box("trim", (tx, hi, tz), half * 2 + 0.9, 0.5, half * 2 + 0.9)
        for a in (-1, 1):
            for b in (-1, 1):
                mb.box("castle", (tx + a * half, (lo + hi) / 2, tz + b * half), 0.75, hi - lo, 0.75, skip=("y-",))
        if i:
            for yaw, dx, dz in ((0.0, 0.0, 1.0), (math.pi / 2, 1.0, 0.0), (-math.pi / 2, -1.0, 0.0)):
                for off in (-0.62, 0.62):
                    lancet(mb, tx + dx * half + abs(dz) * off, lo + 0.9, tz + dz * half + abs(dx) * off, 0.72,
                           hi - lo - 1.7, yaw)
    for a in (-1, 1):
        for b in (-1, 1):
            pinnacle(mb, tx + a * 1.95, y + 29.0, tz + b * 1.95, 0.55, 6.0)
    for a, b in ((0, 1), (0, -1), (1, 0), (-1, 0)):
        pinnacle(mb, tx + a * 1.95, y + 29.0, tz + b * 1.95, 0.3, 3.4)
    for a in range(-1, 2):
        for b in (-1, 1):
            mb.box("castle", (tx + a * 0.95, y + 29.6, tz + b * 2.1), 0.45, 0.8, 0.35)
            mb.box("castle", (tx + b * 2.1, y + 29.6, tz + a * 0.95), 0.35, 0.8, 0.45)
    mb.lathe("slate", (tx, y + 29.2, tz), [(1.6, 0.0), (0.0, 3.6)], seg=8, smooth=False, cap=False)
    mb.shade = None


def keep_out(x, z):
    """Where the far town may not build."""
    return radial(x, z) < 0.99


def build_all():
    ground_mb = MB("hill_terrain")
    terrain(ground_mb)
    mb = MB("hill_castle")
    castle(mb)
    cathedral(mb)
    return [ground_mb, mb]
