"""What the two country places share: roads, distant hills and round timber."""
import math
import random

from env_common import MB, add, sub, mul, norm
import env_place as E


def road(mb, pts, width, y=0.008, key="dirt"):
    """A track through the turf following pts (x, z), its edges a little irregular."""
    left, right = [], []
    fine = []
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]
        n = max(1, int(math.hypot(b[0] - a[0], b[1] - a[1]) / 2.0))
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
