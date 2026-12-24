"""What the two country places share: roads, distant hills and round timber."""
import math
import random

from env_common import MB, add, sub, mul, norm
import env_place as E


def verge(mb, line, outward, y, width=0.75):
    """Crumbled earth along an edge `line` [(x, z)], reaching `width` to the side given by `outward` (one unit
    vector (x, z) for each point), so that track and turf do not meet in a ruled line."""
    run = 0.0
    for i in range(len(line) - 1):
        a, b = line[i], line[i + 1]
        step = math.hypot(b[0] - a[0], b[1] - a[1])
        pts, uvs = [], []
        for p, o, u in ((a, outward[i], run), (b, outward[i + 1], run + step)):
            pts.append((p[0] - o[0] * 0.04, y + 0.002, p[1] - o[1] * 0.04))
            pts.append((p[0] + o[0] * width, y + 0.001, p[1] + o[1] * width))
            uvs += [(u / 3.0, 0.02), (u / 3.0, 0.98)]
        run += step
        tris = [(0, 2, 3), (0, 3, 1)]
        e, f = (pts[2][0] - pts[0][0], pts[2][2] - pts[0][2]), (pts[3][0] - pts[0][0], pts[3][2] - pts[0][2])
        if e[1] * f[0] - e[0] * f[1] < 0:
            tris = [(t[0], t[2], t[1]) for t in tris]
        mb.mesh("verge", pts, tris, normals=[(0, 1, 0)] * 4, uvs=uvs)


def verge_round(mb, x0, x1, z0, z1, y, width=0.75):
    """A verge about a rectangle of bare ground."""
    for a, b, o in (((x0, z0), (x1, z0), (0, -1)), ((x1, z0), (x1, z1), (1, 0)), ((x1, z1), (x0, z1), (0, 1)),
                    ((x0, z1), (x0, z0), (-1, 0))):
        n = max(1, int(math.hypot(b[0] - a[0], b[1] - a[1]) / 2.0))
        verge(mb, [(a[0] + (b[0] - a[0]) * k / n, a[1] + (b[1] - a[1]) * k / n) for k in range(n + 1)],
              [o] * (n + 1), y, width)


def road(mb, pts, width, y=0.008, key="dirt"):
    """A track through the turf following pts (x, z), its edges a little irregular."""
    left, right = [], []
    fine = []
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]
        n = max(1, int(math.hypot(b[0] - a[0], b[1] - a[1]) / 1.4))
        fine += [(a[0] + (b[0] - a[0]) * k / n, a[1] + (b[1] - a[1]) * k / n) for k in range(n)]
    fine.append(pts[-1])
    for i, p in enumerate(fine):
        a, b = fine[max(i - 1, 0)], fine[min(i + 1, len(fine) - 1)]
        dx, dz = b[0] - a[0], b[1] - a[1]
        ln = math.hypot(dx, dz)
        nx, nz = -dz / ln, dx / ln
        w = width / 2 * (1.0 + 0.12 * math.sin(i * 1.7) + 0.07 * math.sin(i * 4.1))
        left.append((p[0] + nx * w, y, p[1] + nz * w))
        right.append((p[0] - nx * w, y, p[1] - nz * w))
    for i in range(len(fine) - 1):
        q = [left[i], right[i], right[i + 1], left[i + 1]]
        u = (q[1][0] - q[0][0], q[1][2] - q[0][2])
        v = (q[2][0] - q[0][0], q[2][2] - q[0][2])
        if u[1] * v[0] - u[0] * v[1] < 0:
            q = q[::-1]
        mb.face(key, q)
    if key == "dirt":
        for side in (left, right):
            out = []
            for p, c in zip(side, fine):
                dx, dz = p[0] - c[0], p[2] - c[1]
                ln = math.hypot(dx, dz) or 1.0
                out.append((dx / ln, dz / ln))
            verge(mb, [(p[0], p[2]) for p in side], out, y)


def hill(mb, x, z, r, h, key="meadow", tint=None, seg=22, seed=0):
    rng = random.Random(seed)
    rings = [(1.0, -0.06), (0.8, 0.3), (0.55, 0.7), (0.3, 0.93), (0.0, 1.0)]
    pts = []
    for k, (rr, hh) in enumerate(rings[:-1]):
        for i in range(seg):
            a = 2 * math.pi * i / seg
            j = 1.0 + rng.uniform(-0.14, 0.14)
            pts.append((x + math.cos(a) * r * rr * j, h * hh * (rng.uniform(0.9, 1.1) if k else 1.0),
                        z + math.sin(a) * r * rr * j * 0.75))
    top = len(pts)
    pts.append((x, h, z))
    tris = []
    for k in range(len(rings) - 2):
        for i in range(seg):
            a, b = k * seg + i, k * seg + (i + 1) % seg
            tris += [(a, a + seg, b + seg), (a, b + seg, b)]
    last = (len(rings) - 2) * seg
    tris += [(last + i, top, last + (i + 1) % seg) for i in range(seg)]
    normals = [norm(((p[0] - x) / r, 0.9, (p[2] - z) / r)) for p in pts]
    mb.mesh(key, pts, tris, normals=normals, uvs=[(p[0] / 9.0, p[2] / 9.0) for p in pts], tint=tint)


def log(mb, a, b, r, seg=14, tint=None):
    """A felled trunk from a to b, its pale sawn ends showing."""
    ring = [(r * math.cos(2 * math.pi * k / seg), r * math.sin(2 * math.pi * k / seg)) for k in range(seg)]
    d = norm(sub(b, a))
    mb.sweep("bark", [a, b], ring, (0, 1, 0) if abs(d[1]) < 0.9 else (0, 0, 1), smooth=True)
    side = norm((-d[2], 0.0, d[0]))
    for p, s in ((a, -1), (b, 1)):
        q = add(p, mul(d, s * 0.012))
        pts = [add(q, add(mul(side, r * 0.93 * math.cos(2 * math.pi * k / seg)),
                          (0, r * 0.93 * math.sin(2 * math.pi * k / seg), 0))) for k in range(seg)]
        facing = mul(d, s)
        u, v = sub(pts[1], pts[0]), sub(pts[2], pts[0])
        n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        if n[0] * facing[0] + n[1] * facing[1] + n[2] * facing[2] < 0:
            pts = pts[::-1]
        mb.face("oak", pts, tint=(1.0, 0.93, 0.74))


# ---- what the season lays on the ground --------------------------------------------------------------

def scatter(regions, count, seed, avoid=()):
    """`count` points spread over the rectangles (x0, x1, z0, z1) by area, clear of the rectangles `avoid`."""
    rng = random.Random(seed)
    areas = [(x1 - x0) * (z1 - z0) for x0, x1, z0, z1 in regions]
    out, tries = [], 0
    while len(out) < count and tries < count * 30:
        tries += 1
        x0, x1, z0, z1 = rng.choices(regions, areas)[0]
        x, z = rng.uniform(x0, x1), rng.uniform(z0, z1)
        if not any(a < x < b and c < z < d for a, b, c, d in avoid):
            out.append((x, z, rng))
    return out


def litter(P, regions, count, seed, y=0.0, size=1.8, avoid=()):
    """Drifts of fallen leaves, in autumn only."""
    with P.during("autumn"):
        mb = P.mb("litter")
    for x, z, rng in scatter(regions, count * 3 // 2, seed, avoid):
        h = size * rng.uniform(0.3, 0.75)
        a = rng.uniform(0, 2 * math.pi)
        c, s = math.cos(a) * h, math.sin(a) * h
        lift = y + 0.016 + rng.uniform(0, 0.006)
        pts = [(x - c, lift, z - s), (x + s, lift, z - c), (x + c, lift, z + s), (x - s, lift, z + c)]
        mb.mesh("litter", pts, [(0, 2, 1), (0, 3, 2)], normals=[(0, 1, 0)] * 4, uvs=[(0, 0), (1, 0), (1, 1), (0, 1)])


def tuft_asset(P, name, flowers):
    """A clump of spring grass about half a metre across: crossed cards, lit as the ground is."""
    mb = P.asset(name)
    rng = random.Random(name)
    for i in range(5):
        x, z = rng.uniform(-0.24, 0.24), rng.uniform(-0.24, 0.24)
        a = rng.uniform(0, math.pi)
        w, h = rng.uniform(0.14, 0.2), rng.uniform(0.15, 0.24)
        u0 = 0.0 if flowers and i < 3 else 0.5
        for turn in (0.0, math.pi / 2):
            c, s = math.cos(a + turn) * w, math.sin(a + turn) * w
            pts = [(x - c, -0.01, z - s), (x + c, -0.01, z + s), (x + c, h, z + s), (x - c, h, z - s)]
            mb.mesh("tuft", pts, [(0, 1, 2), (0, 2, 3)], normals=[(0, 1, 0)] * 4,
                    uvs=[(u0, 1), (u0 + 0.5, 1), (u0 + 0.5, 0), (u0, 0)])
    return mb


def spring_cover(P, regions, count, seed, y=0.0, avoid=()):
    """Tufts and flowers from March: instances of two clumps."""
    names = ("tuft_flowers", "tuft_grass")
    for n in names:
        if f"{P.name}_{n}" not in P.assets:
            tuft_asset(P, n, n == "tuft_flowers")
    with P.during("spring"):
        for i, (x, z, rng) in enumerate(scatter(regions, count, seed, avoid)):
            P.put(f"{P.name}_{names[i % 2]}", (x, y, z), rng.uniform(0, 360), scale=round(rng.uniform(0.8, 1.35), 2))


def sown_rows(P, x0, x1, z0, z1, seed=0):
    """A young crop coming up in drills."""
    if f"{P.name}_tuft_grass" not in P.assets:
        tuft_asset(P, "tuft_grass", False)
    rng = random.Random(seed)
    with P.during("spring"):
        z = z0 + 0.4
        while z < z1:
            x = x0 + rng.uniform(0, 0.8)
            while x < x1:
                P.put(f"{P.name}_tuft_grass", (x, 0.0, z + rng.uniform(-0.1, 0.1)), rng.uniform(0, 360),
                      scale=round(rng.uniform(0.6, 0.85), 2))
                x += rng.uniform(1.0, 1.5)
            z += 1.9


SIGNS = ("ferry", "loaf", "boot", "tankard")


def sign_board(mb, centre, facing, picture, w=0.7, h=0.7, thick=0.06):
    """A painted board in an oak frame, the picture on both faces. `facing` is the way (x, z) its first face
    looks."""
    ln = math.hypot(*facing)
    nx, nz = facing[0] / ln, facing[1] / ln
    rx, rz = nz, -nx  # to the right of someone looking at the first face
    cx, cy, cz = centre
    i = SIGNS.index(picture)
    u0, v0 = 0.5 * (i % 2), 0.5 * (i // 2)
    for side in (1.0, -1.0):
        def at(u, v, out=thick / 2 + 0.004):
            return (cx + rx * u * side + nx * out * side, cy + v, cz + rz * u * side + nz * out * side)

        pts = [at(-w / 2, -h / 2), at(w / 2, -h / 2), at(w / 2, h / 2), at(-w / 2, h / 2)]
        mb.mesh("signs", pts, [(0, 1, 2), (0, 2, 3)], normals=[(nx * side, 0.0, nz * side)] * 4,
                uvs=[(u0, v0 + 0.5), (u0 + 0.5, v0 + 0.5), (u0 + 0.5, v0), (u0, v0)])
    ry = math.atan2(nx, nz)
    for dy in (-h / 2 - 0.03, h / 2 + 0.03):
        mb.box("oak", (cx, cy + dy, cz), w + 0.12, 0.06, thick + 0.02, ry=ry)
    for du in (-w / 2 - 0.03, w / 2 + 0.03):
        mb.box("oak", (cx + rx * du, cy, cz + rz * du), 0.06, h, thick + 0.02, ry=ry)
