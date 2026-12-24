"""The loggia the game opens in: an arcade running at an angle across the opening view, with a groin vault,
a rear wall, pierced balustrade, steps down to the square, and the creeper-hung wall at the left.

The arcade is laid out in its own frame: s runs along the line of piers (rising to the right and toward the
camera), w is the distance in from that line toward the camera. `world(s, y, w)` maps back to glTF space.
"""
import math

from env_common import MB, rot_y, add, sub, mul, norm, cross, length

ANGLE = math.radians(38.0)
ORIGIN = (0.91, 0.0, -2.1)  # the slim column seen behind Ysabel
NEAR = 2.75  # the massive pier cut by the right edge of the opening view
PIERS = [-9.9, -7.4, -4.9, -2.4, 0.0, NEAR, 5.25, 7.75, 10.2]
STEPS_BAY = (-4.9, -2.4)
SPRING = 2.75
WALL_TOP = 4.75
REAR_Z = 4.2
LEFT_X = -7.5
JOG = 0.13  # how far an arch starts in from the pier axis
SQUARE_Y = -1.2
# the short wall at the left that carries the heron banner and the creeper
STUB_JAMB = (-1.50, -1.86)
STUB_DIR = norm((-0.944, 0.0, 0.33))
STUB_LEN = 2.6


def world(s, y, w):
    p = rot_y((s, 0.0, w), -ANGLE)
    return (ORIGIN[0] + p[0], y, ORIGIN[2] + p[2])


def s_at_x(x, w=0.0):
    return (x - ORIGIN[0] + w * math.sin(ANGLE)) / math.cos(ANGLE)


def line_x(z, w):
    """World x of the line parallel to the arcade at distance w, at depth z."""
    s = (z - ORIGIN[2] - w * math.cos(ANGLE)) / math.sin(ANGLE)
    return ORIGIN[0] + s * math.cos(ANGLE) - w * math.sin(ANGLE)


def depth_at(s):
    """Distance from the arcade line to the rear wall at s."""
    return (REAR_Z - ORIGIN[2] - s * math.sin(ANGLE)) / math.cos(ANGLE)


def inside(x, z):
    """Distance of a floor point in from the arcade line."""
    return -(x - ORIGIN[0]) * math.sin(ANGLE) + (z - ORIGIN[2]) * math.cos(ANGLE)


def arch_height(u, span):
    """Height above the springing of a pointed arch of the given span, at u from its left end."""
    r = 0.62 * span
    u = min(max(u, 0.0), span)
    if u > span / 2:
        u = span - u
    return math.sqrt(max(r * r - (r - u) ** 2, 0.0))


def arch_path(a, b, y, n=12):
    """Points (s, y) of the pointed arch from a to b."""
    span = b - a
    half = [(a + span / 2 * (1 - math.cos(math.pi / 2 * i / n)), 0) for i in range(n + 1)]
    pts = [(x, y + arch_height(x - a, span)) for x, _ in half]
    return pts + [(a + b - x, h) for x, h in reversed(pts[:-1])]


ARCH_MOULD = [(-0.035, -0.15), (0.015, -0.235), (0.075, -0.235), (0.11, -0.205), (0.175, -0.265),
              (0.215, -0.25), (0.215, 0.25), (0.175, 0.265), (0.11, 0.205), (0.075, 0.235),
              (0.015, 0.235), (-0.035, 0.15)]
HOOD = [(0.215, -0.22), (0.30, -0.27), (0.30, -0.19), (0.215, -0.16)]


def stone_shade(mb, base=1.0):
    """Darker low down and under things, with slow variation, so long stone does not read as one sheet."""
    def f(p, n):
        k = base
        k *= 1.0 - 0.22 * max(0.0, 1.0 - max(p[1], 0.0) / 0.6)
        k *= 0.93 + 0.07 * math.sin(p[0] * 2.3 + p[1] * 3.1) * math.cos(p[2] * 2.9 - p[1] * 1.7)
        if n[1] < -0.3:
            k *= 0.82
        return k
    mb.shade = f


def leaf_blade(mb, key, c, ang, y, r0, height, reach, width):
    """One carved leaf of a capital: rises up the bell, then curls out at the tip. Smoothly shaded."""
    d = (math.cos(ang), 0.0, math.sin(ang))
    side = (-d[2], 0.0, d[0])
    stations = [(0.0, 0.0, 0.6), (0.34, 0.04, 0.95), (0.68, 0.22, 0.9), (0.96, 0.70, 0.55), (0.91, 0.98, 0.14)]
    verts = []
    for h, out, w in stations:
        p = add(c, add(mul(d, r0 + reach * out), (0, y + height * h, 0)))
        verts += [add(p, mul(side, width * w / 2)), add(p, mul(d, 0.026)), add(p, mul(side, -width * w / 2))]
    tris = []
    for i in range(len(stations) - 1):
        for k in (0, 1):
            a, b, e, f = 3 * i + k, 3 * i + k + 1, 3 * i + k + 4, 3 * i + k + 3
            for t in ((a, b, e), (a, e, f)):
                n = cross(sub(verts[t[1]], verts[t[0]]), sub(verts[t[2]], verts[t[0]]))
                if n[0] * d[0] + n[2] * d[2] < 0:
                    t = (t[0], t[2], t[1])
                tris.append(t)
    normals = [[0.0, 0.0, 0.0] for _ in verts]
    for t in tris:
        n = cross(sub(verts[t[1]], verts[t[0]]), sub(verts[t[2]], verts[t[0]]))
        for i in t:
            for k in range(3):
                normals[i][k] += n[k]
    uvs = [((v[0] * -d[2] + v[2] * d[0]) / 1.6, -v[1] / 1.6) for v in verts]
    mb.mesh(key, verts, tris, uvs=uvs, normals=[norm(tuple(n)) for n in normals])


def capital(mb, c, y, r, h, abacus, key="trim_in"):
    """Carved foliate capital from the necking at y up to y + h, topped by a moulded abacus."""
    top = abacus / 2
    mb.lathe(key, c, [(r, y), (r * 1.22, y + 0.02), (r * 1.22, y + 0.05), (r * 1.02, y + 0.07),
                      (r * 1.08, y + h * 0.45), (r * 1.35, y + h * 0.70), (top * 0.92, y + h * 0.80)],
             seg=14, cap=False)
    for k in range(8):
        a = 2 * math.pi * k / 8
        leaf_blade(mb, key, c, a, y + 0.07, r * 1.04, h * 0.46, top * 0.95 - r, r * 1.05)
        leaf_blade(mb, key, c, a + math.pi / 8, y + h * 0.28, r * 1.08, h * 0.50, top * 1.12 - r, r * 0.85)
    mb.box(key, (c[0], y + h * 0.83, c[2]), abacus * 0.94, h * 0.08, abacus * 0.94, bevel=0.012)
    mb.box(key, (c[0], y + h * 0.935, c[2]), abacus * 1.08, h * 0.13, abacus * 1.08, bevel=0.022)


def shaft(mb, c, y0, y1, r, sats, sat_r, sat_d, key="trim_in"):
    """A clustered shaft of smooth turned stone with a moulded base and faint drum joints."""
    total = sat_d + sat_r if sats else r
    mb.box(key, (c[0], y0 + 0.07, c[2]), total * 2.25, 0.14, total * 2.25, bevel=0.02)
    members = [(c[0], c[2], r)]
    for k in range(sats):
        a = math.pi / 4 + 2 * math.pi * k / sats
        members.append((c[0] + math.cos(a) * sat_d, c[2] + math.sin(a) * sat_d, sat_r))
    for i, (x, z, rr) in enumerate(members):
        profile = [(rr * 1.55, y0 + 0.14), (rr * 1.6, y0 + 0.19), (rr * 1.3, y0 + 0.22), (rr * 1.12, y0 + 0.25),
                   (rr * 1.3, y0 + 0.28), (rr, y0 + 0.33)]
        mb.lathe(key, (x, 0, z), profile, seg=14 if i == 0 else 8, cap=False)
        profile = [(rr, y0 + 0.33)]
        y = y0 + 0.33 + 0.74
        while y < y1 - 0.3:
            profile += [(rr, y - 0.006), (rr * 0.982, y), (rr, y + 0.006)]
            y += 0.74
        profile.append((rr, y1))
        mb.lathe(key, (x, 0, z), profile, seg=14 if i == 0 else 8, cap=False)


def pier(mb, s):
    """Pedestal the height of the balustrade, shaft and capital."""
    steps = s in STEPS_BAY
    broad = s == STEPS_BAY[1]  # the clustered pier seen behind Ysabel's shoulder
    c = world(s, 0, -0.07 if broad else 0)
    size = {0.0: 0.46, NEAR: 0.66, STEPS_BAY[1]: 0.84}.get(s, 0.62)
    mb.box("stone", (c[0], 0.09, c[2]), size + 0.12, 0.18, size + 0.12, ry=-ANGLE, bevel=0.025)
    mb.box("stone", (c[0], 0.56, c[2]), size, 0.78, size, ry=-ANGLE, bevel=0.012)
    mb.box("trim", (c[0], 1.00, c[2]), size + 0.10, 0.11, size + 0.10, ry=-ANGLE, bevel=0.03)
    # a sunk lancet panel on the inner face of the pedestal
    if not broad:
        for du in (-0.09, 0.09):
            mb.box("trim_in", world(s + du, 0.54, size / 2 + 0.004), 0.035, 0.56, 0.025, ry=-ANGLE)
        mb.box("trim_in", world(s, 0.83, size / 2 + 0.004), 0.21, 0.035, 0.025, ry=-ANGLE)
    if steps:
        mb.box("stone", (c[0], -0.6, c[2]), size, 1.2, size, ry=-ANGLE)
    if s == 0.0:
        shaft(mb, c, 1.05, 2.30, 0.125, 4, 0.052, 0.112)
        capital(mb, c, 2.30, 0.16, SPRING - 2.30, 0.50)
    elif s == NEAR:
        shaft(mb, c, 1.05, 2.22, 0.21, 8, 0.075, 0.215)
        capital(mb, c, 2.22, 0.28, SPRING - 2.22, 0.74)
    elif broad:
        shaft(mb, c, 1.05, 2.22, 0.23, 8, 0.085, 0.255)
        capital(mb, c, 2.22, 0.33, SPRING - 2.22, 0.84)
    else:
        shaft(mb, c, 1.05, 2.28, 0.17, 4, 0.085, 0.165)
        capital(mb, c, 2.28, 0.23, SPRING - 2.28, 0.62)


def spandrel(mb, a, b, key="stone", thick=0.36):
    """The wall over one arch, in courses that follow real blocks, with the arch mouldings."""
    lo, hi = a + JOG, b - JOG
    curve = arch_path(lo, hi, SPRING, 12)
    outline = [(a, SPRING), (lo, SPRING)] + curve[1:-1] + [(hi, SPRING), (b, SPRING), (b, WALL_TOP), (a, WALL_TOP)]
    xa = rot_y((1, 0, 0), -ANGLE)
    mb.extrude(key, [outline], world(0, 0, 0), xa, (0, 1, 0), thick)
    path = [world(s, y, 0) for s, y in curve]
    inward = rot_y((0, 0, 1), -ANGLE)
    mb.sweep("trim_in", path, ARCH_MOULD, inward, smooth=False)
    mb.sweep("trim_in", path, HOOD, inward)
    mb.sweep("trim_in", path, [(p[0], -p[1]) for p in HOOD][::-1], inward)


def arcade_front(mb):
    ends = [s_at_x(LEFT_X)] + PIERS
    for a, b in zip(ends, ends[1:]):
        spandrel(mb, a, b)
    for s in PIERS:
        pier(mb, s)
    # cornice, parapet and an upper floor, so the loggia is a building from the square
    a, b = ends[0], ends[-1]
    mid, ln = (a + b) / 2, b - a
    mb.box("trim", world(mid, WALL_TOP + 0.08, -0.06), ln, 0.18, 0.56, ry=-ANGLE, bevel=0.04)
    mb.box("stone", world(mid, WALL_TOP + 0.95, 0.0), ln, 1.55, 0.34, ry=-ANGLE)
    mb.box("trim", world(mid, WALL_TOP + 1.78, -0.04), ln, 0.14, 0.5, ry=-ANGLE, bevel=0.03)
    s = a + 1.2
    while s < b - 0.6:
        mb.box("window", world(s, WALL_TOP + 0.95, -0.18), 0.6, 0.9, 0.03, ry=-ANGLE)
        mb.box("trim", world(s, WALL_TOP + 1.45, -0.2), 0.8, 0.12, 0.08, ry=-ANGLE, bevel=0.02)
        mb.box("trim", world(s, WALL_TOP + 0.45, -0.2), 0.8, 0.10, 0.12, ry=-ANGLE, bevel=0.02)
        s += 2.5


# ---- balustrade ---------------------------------------------------------------------------------

def lancet(cx, half, y0, ys, yt):
    """A lancet light: straight jambs and a pointed head with one soft cusp a side, as a hole outline."""
    r = 1.55 * half
    rise = math.sqrt(r * r - (r - half) ** 2)
    end = math.acos((r - half) / r)
    right = [(half, y0)]
    for i in range(11):
        t = i / 10
        a = end * t
        x, y = half - r + r * math.cos(a), r * math.sin(a) * (yt - ys) / rise
        cusp = 1.0 - 0.30 * math.exp(-((t - 0.46) / 0.11) ** 2)
        right.append((x * cusp, ys + y - (1 - cusp) * 0.03))
    right[-1] = (0.0, yt)
    pts = right + [(-x, y) for x, y in reversed(right[:-1])]
    return [(cx + x, y) for x, y in pts]


def balustrade_bay(mb, a, b):
    ha = {0.0: 0.23, NEAR: 0.33, STEPS_BAY[1]: 0.42}.get(a, 0.31)
    hb = {0.0: 0.23, NEAR: 0.33, STEPS_BAY[1]: 0.42}.get(b, 0.31)
    lo, hi = a + ha, b - hb
    mid, ln = (lo + hi) / 2, hi - lo
    mb.box("stone", world(mid, 0.10, 0), ln, 0.20, 0.34, ry=-ANGLE, bevel=0.025)
    mb.box("trim", world(mid, 0.23, 0), ln, 0.07, 0.28, ry=-ANGLE, bevel=0.02)
    n = max(1, round(ln / 0.34))
    pitch = ln / n
    holes = [lancet(lo + pitch * (i + 0.5), pitch * 0.35, 0.32, 0.60, 0.79) for i in range(n)]
    for i in range(1, n):
        cx, r = lo + pitch * i, pitch * 0.13
        holes.append([(cx + r * math.cos(k * math.pi / 4), 0.785 + r * math.sin(k * math.pi / 4)) for k in range(8)])
    xa = rot_y((1, 0, 0), -ANGLE)
    panel = [(lo, 0.25), (hi, 0.25), (hi, 0.86), (lo, 0.86)]
    mb.extrude("trim", [panel] + holes, world(0, 0, 0), xa, (0, 1, 0), 0.14)
    inward = rot_y((0, 0, 1), -ANGLE)
    for i in range(n):
        cx = lo + pitch * (i + 0.5)
        for sgn in (1, -1):
            # a moulding that runs up one mullion, over the head and down the next
            path = [world(s, y, sgn * 0.075) for s, y in
                    [(cx + pitch * 0.45, 0.30)] + arch_path(cx - pitch * 0.45, cx + pitch * 0.45, 0.58, 6)[::-1]
                    + [(cx - pitch * 0.45, 0.30)]]
            prof = [(-0.016, 0.0), (0.0, sgn * 0.016), (0.016, 0.0)]
            mb.sweep("trim", path, prof if sgn > 0 else prof[::-1], inward, closed_profile=False)
    rail = [(-0.15, 0.86), (-0.19, 0.90), (-0.19, 0.94), (-0.14, 0.99), (-0.08, 1.015), (0.08, 1.015), (0.14, 0.99),
            (0.19, 0.94), (0.19, 0.90), (0.15, 0.86)]
    xa2 = rot_y((0, 0, -1), -ANGLE)
    # the cap is laid in long dressed slabs
    slabs = max(1, round(ln / 1.3))
    each = (ln + 0.04) / slabs
    for i in range(slabs):
        k = 0.95 + 0.07 * mb.rng.random()
        old, mb.tint = mb.tint, (k, k * 0.99, k * 0.97)
        mb.extrude("trim", [rail], world(lo - 0.02 + each * (i + 0.5), 0, 0), xa2, (0, 1, 0), each - 0.008)
        mb.tint = old


def steps(mb):
    a, b = STEPS_BAY
    mid, ln = (a + b) / 2, b - a - 0.55
    for i in range(5):
        top = -0.24 * (i + 1)
        w = -0.25 - 0.34 * (i + 0.5)
        mb.box("stone", world(mid, (top - 1.3) / 2, w), ln, top + 1.3, 0.34, ry=-ANGLE, bevel=0.02)
        mb.box("trim", world(mid, top - 0.03, w - 0.02), ln, 0.06, 0.37, ry=-ANGLE, bevel=0.015)


def floor_and_plinth(mb):
    a, b = s_at_x(LEFT_X, -0.25), s_at_x(8.95)
    outer = [world(a, 0, -0.25), world(10.4, 0, -0.25)]
    pts = [outer[0], outer[1], (9.4, 0.0, REAR_Z + 0.3), (LEFT_X - 0.3, 0.0, REAR_Z + 0.3)]
    stone_shade(mb)
    mb.poly("floor", [pts], (0, 1, 0))
    # an inlaid band following the arcade
    mb.box("trim_in", world((a + 9.0) / 2, 0.002, 0.62), 9.0 - a, 0.006, 0.16, ry=-ANGLE)
    mid, ln = sum(STEPS_BAY) / 2, STEPS_BAY[1] - STEPS_BAY[0]
    mb.box("stone", world(mid, -0.635, -0.14), ln, 1.26, 0.22, ry=-ANGLE)  # the top riser, up to the floor
    lo = a
    for x0, x1 in ((lo, STEPS_BAY[0]), (STEPS_BAY[1], 10.4)):
        mid, ln = (x0 + x1) / 2, x1 - x0
        mb.box("stone_old", world(mid, -0.66, -0.13), ln, 1.2, 0.24, ry=-ANGLE)
        mb.box("trim", world(mid, -0.07, -0.22), ln, 0.13, 0.18, ry=-ANGLE, bevel=0.03)
        mb.box("stone", world(mid, -1.12, -0.22), ln, 0.18, 0.14, ry=-ANGLE, bevel=0.03)


# ---- vault, inner columns, rear and side walls ---------------------------------------------------

def landing(s):
    """Where the cross rib from the pier at s comes down on the rear or left wall (x, z)."""
    w = depth_at(s)
    x = world(s, 0, w)[0]
    if x >= LEFT_X:
        return (min(x, world(PIERS[-1], 0, 0)[0]), REAR_Z)
    w = (ORIGIN[0] + s * math.cos(ANGLE) - LEFT_X) / math.sin(ANGLE)
    p = world(s, 0, w)
    return (LEFT_X, p[2]) if p[2] < REAR_Z - 0.6 else (LEFT_X, REAR_Z)


def springers():
    """For every line of ribs: its foot over the arcade and its foot on the wall, both (x, z)."""
    start = world(s_at_x(LEFT_X, 0.0), 0, 0)
    out = [((LEFT_X, start[2]), (LEFT_X, start[2]))]
    for s in PIERS:
        p = world(s, 0, 0.18)
        q = landing(s)
        if s == PIERS[-1]:
            q = (p[0], p[2])
        out.append(((p[0], p[2]), q))
    return out


def vault(mb):
    """A groin vault over quadrangles whose four feet all stand on a capital: two over the arcade piers and
    two on wall responds. Each surface is the higher of the two crossing barrels, with ribs on its sides and
    diagonals."""
    feet = springers()
    mb.shade = lambda p, n: 0.76 + 0.16 * min(1.0, max(0.0, (p[1] - SPRING) / 1.6))
    ribs = []

    def lerp(a, b, t):
        return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)

    def profile_of(u):
        return arch_height(u, 1.0) / arch_height(0.5, 1.0)

    for (p0, q0), (p1, q1) in zip(feet, feet[1:]):
        span = math.dist(p0, p1)
        crown = arch_height(span / 2 - JOG, span - 2 * JOG)

        def point(f, t, rise=None, p0=p0, p1=p1, q0=q0, q1=q1, crown=crown):
            a, b = lerp(p0, p1, f), lerp(q0, q1, f)
            x, z = lerp(a, b, t)
            if rise is None:  # on a side or a diagonal, where both barrels agree
                rise = max(profile_of(f) if min(t, 1 - t) <= min(f, 1 - f) + 1e-6 else 0.0,
                           profile_of(t) if min(f, 1 - f) <= min(t, 1 - t) + 1e-6 else 0.0)
            return (x, SPRING + crown * rise * min(1.0, math.dist(a, b) / 2.0), z)

        # four triangular pieces of barrel meeting in sharp groins along the diagonals
        na, nb = 12, 5
        for piece in range(4):
            verts = []
            for i in range(na + 1):
                u = i / na
                for k in range(nb + 1):
                    d = min(u, 1 - u) * k / nb
                    f, t = ((u, d), (u, 1 - d), (d, u), (1 - d, u))[piece]
                    verts.append(point(f, t, rise=profile_of(u)))
            tris, normals = [], [[0.0, 0.0, 0.0] for _ in verts]
            for i in range(na):
                for k in range(nb):
                    a = i * (nb + 1) + k
                    for t in ((a, a + nb + 1, a + nb + 2), (a, a + nb + 2, a + 1)):
                        n = cross(sub(verts[t[1]], verts[t[0]]), sub(verts[t[2]], verts[t[0]]))
                        if length(n) < 1e-7:
                            continue
                        if n[1] > 0:
                            t, n = (t[0], t[2], t[1]), mul(n, -1)
                        tris.append(t)
                        for v in t:
                            for c in range(3):
                                normals[v][c] += n[c]
            mb.mesh("vault", verts, tris, uvs=[((x + 0.6 * y) / 2.0, (z + 0.6 * y) / 2.0) for x, y, z in verts],
                    normals=[norm(tuple(n)) if any(n) else (0.0, -1.0, 0.0) for n in normals])
        ribs.append([point(0.0, j / 14) for j in range(15)])
        ribs.append([point(1.0, j / 14) for j in range(15)])
        ribs.append([point(i / 14, 1.0) for i in range(15)])
        ribs.append([point(j / 16, j / 16) for j in range(17)])
        ribs.append([point(1 - j / 16, j / 16) for j in range(17)])
    mb.shade = None
    seen = set()
    profile = [(0.02, 0.08), (-0.05, 0.08), (-0.11, 0.04), (-0.11, -0.04), (-0.05, -0.08), (0.02, -0.08)]
    for path in ribs:
        key = (tuple(round(v, 2) for v in path[0]), tuple(round(v, 2) for v in path[-1]))
        flat = (path[-1][0] - path[0][0], 0.0, path[-1][2] - path[0][2])
        if key in seen or math.hypot(flat[0], flat[2]) < 0.5:
            continue
        seen.add(key)
        up = norm(cross((0, 1, 0), flat))
        mid = len(path) // 2
        if cross(up, sub(path[mid + 1], path[mid - 1]))[1] < 0:
            up = mul(up, -1)
        mb.sweep("trim_in", path, profile, up, closed_profile=False)


def respond(mb, x, z, inward):
    """A wall shaft and capital under the foot of the ribs; `inward` points from the wall into the room."""
    c = (x + inward[0] * 0.10, 0.0, z + inward[2] * 0.10)
    shaft(mb, c, 0.0, 2.28, 0.11, 0, 0, 0)
    capital(mb, c, 2.28, 0.14, SPRING - 2.28, 0.44)


def responds(mb):
    stone_shade(mb)
    for i, (p, q) in enumerate(springers()[:-1]):
        x, z = q
        if i == 0:
            respond(mb, x, z, (0.9, 0, 0.45))
        elif x <= LEFT_X + 0.01 and z >= REAR_Z - 0.01:
            respond(mb, x, z, (0.75, 0, -0.75))
        elif x <= LEFT_X + 0.01:
            respond(mb, x, z, (1, 0, 0))
        else:
            respond(mb, x, z, (0, 0, -1))


def roof(mb):
    """Lead over the whole hall."""
    mb.shade = None
    y = WALL_TOP + 1.7
    a = s_at_x(LEFT_X, 0.1)
    pts = [world(a, y, 0.1), world(10.4, y, 0.1), (9.6, y, REAR_Z + 0.5), (LEFT_X - 0.5, y, REAR_Z + 0.5)]
    mb.poly("slate", [pts], (0, 1, 0))


def wall_with_bays(mb, at, xa, inward, marks, uses):
    """A wall along `xa` whose bays run between the wall shafts at `marks`. `at(u, y, off)` maps wall
    coordinates to world, off being out from the face. `uses` says what each bay holds."""
    x0, x1 = marks[0], marks[-1]
    yaw = math.atan2(-xa[2], xa[0])
    mid = (x0 + x1) / 2
    top = WALL_TOP + 1.7
    mb.box("stone_in", at(mid, top / 2, -0.25), x1 - x0, top, 0.5, ry=yaw)
    mb.box("trim_in", at(mid, 0.09, 0.03), x1 - x0, 0.18, 0.08, ry=yaw, bevel=0.02)
    mb.box("oak", at(mid, 0.55, 0.02), x1 - x0, 0.78, 0.05, ry=yaw)
    mb.box("trim_in", at(mid, 0.97, 0.05), x1 - x0, 0.08, 0.11, ry=yaw, bevel=0.02)
    for (a, b), use in zip(zip(marks, marks[1:]), uses):
        u = (a + b) / 2
        if use == "door":
            head = arch_path(u - 0.65, u + 0.65, 1.7, 10)
            outline = [(u - 0.65, 0.0), (u + 0.65, 0.0)] + head[::-1]
            mb.extrude("oak", [outline], at(0, 0, 0.04), xa, (0, 1, 0), 0.06)
            path = [at(s, y, 0.04) for s, y in [(u - 0.65, 0.0)] + head + [(u + 0.65, 0.0)]]
            mb.sweep("trim_in", path, [(-0.01, -0.07), (0.12, -0.07), (0.12, 0.07), (-0.01, 0.07)], inward)
            for y in (0.55, 1.45):
                mb.box("iron", at(u - 0.2, y, 0.08), 0.85, 0.06, 0.02, ry=yaw)
            mb.lathe("iron", at(u + 0.35, 1.05, 0.10), [(0.0, -0.05), (0.05, 0.0), (0.0, 0.05)], seg=8)
        elif use == "window":
            head = arch_path(u - 0.45, u + 0.45, 2.05, 10)
            outline = [(u - 0.45, 1.05), (u + 0.45, 1.05)] + head[::-1]
            mb.extrude("glow_window", [outline], at(0, 0, 0.02), xa, (0, 1, 0), 0.02, sides=False)
            path = [at(s, y, 0.03) for s, y in [(u - 0.45, 1.0)] + head + [(u + 0.45, 1.0)]]
            mb.sweep("trim_in", path, [(-0.01, -0.06), (0.09, -0.06), (0.11, 0.0), (0.09, 0.06), (-0.01, 0.06)],
                     inward)
            mb.box("trim_in", at(u, 1.02, 0.09), 1.12, 0.10, 0.18, ry=yaw, bevel=0.025)
            mb.box("trim_in", at(u, 1.77, 0.05), 0.07, 1.42, 0.06, ry=yaw)
        if use in ("window", "banner"):
            mb.box("oak", at(u, 0.46, 0.22), 1.3, 0.07, 0.42, ry=yaw, bevel=0.015)
            for sg in (-0.5, 0.5):
                mb.box("trim_in", at(u + sg, 0.21, 0.22), 0.16, 0.43, 0.34, ry=yaw, bevel=0.02)


def walls(mb):
    stone_shade(mb)
    feet = [q for _, q in springers()]
    rear = sorted({LEFT_X} | {round(x, 3) for x, z in feet if z >= REAR_Z - 0.01 and x > LEFT_X})
    left = sorted({round(z, 3) for x, z in feet if x <= LEFT_X + 0.01} | {REAR_Z})
    uses = ["banner", "window", "banner", "window", "door", "window"]
    wall_with_bays(mb, lambda u, y, off: (u, y, REAR_Z - off), (1, 0, 0), (0, 0, -1), rear, uses)
    wall_with_bays(mb, lambda u, y, off: (LEFT_X + off, y, u), (0, 0, 1), (1, 0, 0), left,
                   ["", "window", "window", "window"])
    for (a, b), use in zip(zip(rear, rear[1:]), uses):
        if use == "banner":
            hang(mb, "banner_heron", ((a + b) / 2, 2.95, REAR_Z - 0.11), (-1, 0, 0), 0.74, 1.75, point=0.22,
                 back=0.11)
    # lanterns on the wall shafts
    for x in rear[1:-1:2]:
        y, z = 1.95, REAR_Z - 0.42
        mb.box("iron", (x, y + 0.22, REAR_Z - 0.30), 0.05, 0.05, 0.22)
        mb.shell("flame", (x, y - 0.13, z), [(0.03, 0.0), (0.058, 0.06), (0.062, 0.15), (0.045, 0.23), (0.0, 0.27)], 8,
                 (1.0, 1.0, 1.0))
        mb.box("iron", (x, y - 0.155, z), 0.18, 0.03, 0.18)
        for sx in (-1, 1):
            for sz in (-1, 1):
                mb.box("iron", (x + sx * 0.08, y, z + sz * 0.08), 0.022, 0.34, 0.022)
        mb.lathe("iron", (x, y + 0.14, z), [(0.14, 0.0), (0.0, 0.13)], seg=4, smooth=False)


def hang(mb, key, top, right, width, height, point=0.0, notch=0.0, fringe=True, rod=True, back=0.0, wave_scale=1.0, tint=None):
    """A banner hanging from `top` (middle of its rod), `right` being the direction of its texture's right.
    `point` drops a tip below the middle, `notch` cuts a swallowtail up into the foot."""
    right = norm(right)
    front = norm(cross(right, (0, 1, 0)))
    cols, rows = 10, 14

    def at(u, v):
        x = (u - 0.5) * width
        foot = height - point * abs(2 * u - 1) - notch * (1 - abs(2 * u - 1))
        y = -v * foot
        wave = wave_scale * (0.035 * math.sin(u * 7.0 + 0.8) * (0.3 + v) + 0.02 * math.sin(v * 5.0 + u * 3.0))
        p = add(top, add(mul(right, x), (0, y, 0)))
        return add(p, mul(front, wave)), (u, v * foot / height)

    verts, uvs, tris = [], [], []
    for j in range(rows + 1):
        for i in range(cols + 1):
            p, uv = at(i / cols, j / rows)
            verts.append(p)
            uvs.append(uv)
    for j in range(rows):
        for i in range(cols):
            a = j * (cols + 1) + i
            b, c, d = a + 1, a + cols + 2, a + cols + 1
            tris += [(a, c, b), (a, d, c)]
    old, mb.shade = mb.shade, None
    was, mb.motion = mb.motion, "wind_"
    mb.mesh(key, verts, tris, uvs=uvs, tint=tint)
    if fringe:
        n = int(width / 0.022)
        for i in range(n + 1):
            u = i / n
            p, _ = at(u, 1.0)
            ln = 0.07 + 0.015 * (i % 3)
            w = mul(right, 0.008)
            mb.face("gold", [sub(sub(p, w), (0, ln, 0)), sub(add(p, w), (0, ln, 0)), add(p, w), sub(p, w)])
    mb.motion = was
    if rod:
        a = add(top, mul(right, -width / 2 - 0.08))
        b = add(top, mul(right, width / 2 + 0.08))
        mb.sweep("iron", [a, b], [(-0.018, -0.018), (0.018, -0.018), (0.018, 0.018), (-0.018, 0.018)], (0, 1, 0),
                 caps=True)
        for p in (a, b):
            mb.lathe("gold", p, [(0.0, -0.04), (0.035, 0.0), (0.0, 0.04)], seg=8)
        if back:  # irons holding the crossbar off the wall or pole
            for sg in (-1, 1):
                p = add(top, mul(right, sg * (width / 2 + 0.03)))
                mb.sweep("iron", [p, sub(p, mul(front, back))],
                         [(-0.014, -0.014), (0.014, -0.014), (0.014, 0.014), (-0.014, 0.014)], (0, 1, 0), caps=True)
    mb.shade = old


# ---- the left wall and its creeper ---------------------------------------------------------------

def stub_point(u, y, off=0.0):
    """A point u along the left wall from its jamb, off out of its camera face."""
    front = (STUB_DIR[2], 0.0, -STUB_DIR[0])
    if front[2] < 0:
        front = (-front[0], 0.0, -front[2])
    return (STUB_JAMB[0] + STUB_DIR[0] * u + front[0] * off, y, STUB_JAMB[1] + STUB_DIR[2] * u + front[2] * off)


def stub_wall(mb):
    stone_shade(mb)
    yaw = math.atan2(-STUB_DIR[2], STUB_DIR[0])
    mb.box("stone", stub_point(STUB_LEN / 2, 2.28, -0.24), STUB_LEN, 4.56, 0.48, ry=yaw, bevel=0.02)
    for yy, hh, out, key in ((0.11, 0.22, 0.09, "stone"), (SPRING, 0.13, 0.08, "trim"), (4.45, 0.2, 0.12, "trim")):
        mb.box(key, stub_point(STUB_LEN / 2, yy, -0.24), STUB_LEN, hh, 0.48 + 2 * out, ry=yaw, bevel=0.035)
    # engaged shaft and capital on the jamb, carrying an arch over to the pier beyond
    c = stub_point(-0.02, 0, -0.06)
    shaft(mb, c, 0.0, 2.28, 0.10, 0, 0, 0, key="trim")
    capital(mb, c, 2.28, 0.13, SPRING - 2.28, 0.34, key="trim")
    end = world(-2.4, SPRING, 0)
    start = (c[0], SPRING, c[2])
    flat = sub(end, start)
    span = math.hypot(flat[0], flat[2])
    path = []
    for s, h in arch_path(0.0, span, SPRING, 12):
        f = s / span
        path.append((start[0] + flat[0] * f, h, start[2] + flat[2] * f))
    up = norm(cross((0, 1, 0), flat))
    mb.sweep("trim", path, ARCH_MOULD, up)


def leaf(mb, p, facing, size, variant, shade=1.0):
    """One creeper or fallen leaf (the material shows both sides), lit from its facing."""
    rng = mb.rng
    n = norm(add(facing, (rng.uniform(-0.45, 0.45), rng.uniform(-0.25, 0.55), rng.uniform(-0.45, 0.45))))
    right = norm(cross((rng.uniform(-0.9, 0.9), 1.0, rng.uniform(-0.9, 0.9)), n))
    up = norm(cross(n, right))
    r, u = mul(right, size), mul(up, size)
    pts = [sub(sub(p, r), u), sub(add(p, r), u), add(add(p, r), u), add(sub(p, r), u)]
    u0, v0 = (variant % 2) * 0.5, (variant // 2) * 0.5
    uv = [(u0, v0 + 0.5), (u0 + 0.5, v0 + 0.5), (u0 + 0.5, v0), (u0, v0)]
    k = rng.uniform(0.6, 1.0) * shade
    normals = [norm(add(n, (0, 0.5, 0)))] * 4
    # No leaf may hang in front of the lens when Edric turns round at the start (eye -0.78, 1.67, -2.3, looking +z).
    x, y, depth = sub(p, (-0.78, 1.67, -2.3))
    if 0.05 < depth < 1.0 and abs(x) < depth * 0.8 and abs(y) < depth * 0.48:
        return
    mb.mesh("leaves", pts, [(0, 1, 2), (0, 2, 3)], normals=normals, uvs=uv, tint=(k, k, k))


def stem(mb, a, b, r, wander):
    """A crooked woody stem from a to b."""
    rng = mb.rng
    steps = max(2, int(length(sub(b, a)) / 0.12))
    path = [a]
    for i in range(1, steps):
        p = add(a, mul(sub(b, a), i / steps))
        path.append(add(p, (rng.uniform(-wander, wander), rng.uniform(-wander, wander), rng.uniform(-wander, wander) * 0.4)))
    path.append(b)
    mb.sweep("bark", path, [(-r, -r), (r, -r), (0.0, r)], norm((0.3, 0.3, 0.9)))


def vine(mb, path, spread, per_metre, facing, size=(0.03, 0.105)):
    """Stems along `path`, side twigs, and overlapping bunches of leaves of many sizes on the twigs."""
    rng = mb.rng
    for a, b in zip(path, path[1:]):
        seg = sub(b, a)
        ln = length(seg)
        stem(mb, a, b, 0.011, 0.03)
        for _ in range(max(1, int(ln * per_metre / 9))):
            root = add(a, mul(seg, rng.random()))
            tip = add(root, (rng.gauss(0, spread), rng.gauss(-0.03, spread), rng.gauss(0, spread * 0.4)))
            tip = add(tip, mul(facing, abs(rng.gauss(0.04, 0.03))))
            stem(mb, root, tip, 0.004, 0.02)
            for _ in range(13):
                p = add(tip, (rng.gauss(0, 0.06), rng.gauss(0, 0.06), rng.gauss(0, 0.03)))
                big = rng.random() ** 1.6
                leaf(mb, p, facing, size[0] + (size[1] - size[0]) * big, rng.choice((0, 1, 1, 2, 2, 3, 3)))
            # smaller, darker leaves behind fill the gaps and give it depth
            for _ in range(4):
                p = add(sub(tip, mul(facing, 0.035)), (rng.gauss(0, 0.07), rng.gauss(0, 0.07), 0.0))
                leaf(mb, p, facing, rng.uniform(0.04, 0.07), rng.choice((0, 3)), shade=0.55)


def creeper(mb):
    mb.shade = None
    front = norm(sub(stub_point(0, 0, 1.0), stub_point(0, 0, 0.0)))
    f = stub_point
    # over the head of the wall and trailing down beside the jamb
    vine(mb, [f(1.5, 3.5, 0.05), f(0.9, 3.25, 0.06), f(0.35, 3.0, 0.08), f(0.0, 2.95, 0.2)], 0.14, 110, front)
    vine(mb, [f(1.3, 3.05, 0.05), f(0.55, 2.95, 0.06), f(0.0, 2.7, 0.12), f(-0.1, 2.2, 0.12),
              f(-0.04, 1.8, 0.12), f(-0.12, 1.4, 0.14)], 0.07, 80, front)
    vine(mb, [f(1.15, 2.7, 0.05), f(0.95, 2.1, 0.06), f(1.05, 1.6, 0.05)], 0.09, 60, front)
    vine(mb, [f(1.9, 3.3, 0.03), f(1.55, 2.9, 0.04), f(1.25, 2.95, 0.04), f(1.0, 2.82, 0.05)], 0.11, 80, front)
    vine(mb, [f(2.2, 0.0, 0.03), f(2.1, 1.0, 0.05), f(1.9, 1.9, 0.04), f(1.9, 3.3, 0.03)], 0.1, 70, front)
    # along the arch over to the pier and round its capital
    a, b = stub_point(-0.05, 3.0, 0.1), world(-2.4, 3.0, 0.4)
    mid = mul(add(a, b), 0.5)
    q1, q3 = add(a, mul(sub(b, a), 0.25)), add(a, mul(sub(b, a), 0.75))
    vine(mb, [a, (q1[0], 3.42, q1[2]), (mid[0], 3.55, mid[2]), (q3[0], 3.35, q3[2]), b], 0.11, 100, (0.45, 0, 0.9))
    vine(mb, [(q1[0], 3.4, q1[2]), (q1[0] + 0.08, 2.95, q1[2] + 0.05), (q1[0] + 0.02, 2.72, q1[2] + 0.08)],
         0.05, 50, (0.45, 0, 0.9))
    # a spray by the far pier
    c = world(-2.4, 3.1, 0.46)
    vine(mb, [c, add(c, (0.35, -0.2, 0.1)), add(c, (0.4, -0.75, 0.12))], 0.07, 50, (0.45, 0, 0.9))
    return mb


def fallen_leaves(mb):
    """What the creeper drops on the arcade floor in autumn."""
    for _ in range(140):
        u = mb.rng.uniform(-0.2, 2.4)
        p = stub_point(u, 0.012, abs(mb.rng.gauss(0.05, 0.35)))
        leaf(mb, p, (0, 1.0, 0), mb.rng.uniform(0.03, 0.065), mb.rng.randrange(4))


def left_banner(mb):
    mb.shade = None
    top = stub_point(0.27, 2.76, 0.17)
    hang(mb, "banner_heron", top, mul(STUB_DIR, -1), 0.54, 1.48, point=0.18, back=0.17)


def build_all():
    """The arcade's builders, unexported: build_all.py shares them out between the files."""
    front = MB("arcade_front")
    stone_shade(front)
    arcade_front(front)
    for a, b in zip([None] + PIERS, PIERS):
        if a is not None and (a, b) != STEPS_BAY:
            balustrade_bay(front, a, b)
    steps(front)
    hall = MB("arcade_hall")
    floor_and_plinth(hall)
    vault(hall)
    responds(hall)
    walls(hall)
    roof(hall)
    creep = MB("arcade_creeper")
    stub_wall(creep)
    left_banner(creep)
    creeper(creep)
    return [front, hall, creep]


def collision(obb):
    """Upright, unturned boxes: the game blocks the outline of a turned one, so angled things are
    approximated by runs of small boxes."""
    def run(s0, s1, w, y0, y1, size=0.34):
        n = max(1, int(math.ceil((s1 - s0) / 0.22)))
        for i in range(n + 1):
            p = world(s0 + (s1 - s0) * i / n, (y0 + y1) / 2, w)
            obb(p, (size, y1 - y0, size))

    for a, b in zip(PIERS, PIERS[1:]):
        if (a, b) != STEPS_BAY:
            run(a + 0.3, b - 0.3, 0.0, -1.2, 1.05)
    for s in PIERS:
        obb(world(s, 0.9, 0), (0.55, 4.2, 0.55))
    run(s_at_x(LEFT_X), -9.9, 0.0, -1.2, 1.05)
    # faces stand out as far as the benches and wall shafts
    obb((0.9, 2.0, REAR_Z), (16.8, 6.4, 0.9))
    obb((LEFT_X, 2.0, (REAR_Z - 8.9) / 2), (0.9, 6.4, REAR_Z + 8.9))
    u = 0.0
    while u <= STUB_LEN:
        p = stub_point(u, 2.3, -0.24)
        obb(p, (0.46, 4.6, 0.46))
        u += 0.25


def walkable(rect):
    """Strips of floor behind the arcade line, and small squares of tread down the steps."""
    z = -8.8
    while z < REAR_Z - 0.01:
        z1 = min(z + 0.2, REAR_Z)
        x1 = min(line_x((z + z1) / 2, -0.25), 9.0)
        if x1 > LEFT_X:
            rect(LEFT_X, x1, z, z1, 0.0, "arcade_floor")
        z = z1
    a, b = STEPS_BAY
    g = 0.14
    iz = int(-9.0 / g)
    while iz * g < -1.0:
        zc = (iz + 0.5) * g
        runs = {}
        ix = int(-7.0 / g)
        while ix * g < 1.0:
            xc = (ix + 0.5) * g
            w = inside(xc, zc)
            s = (xc - ORIGIN[0]) * math.cos(ANGLE) + (zc - ORIGIN[2]) * math.sin(ANGLE)
            if a + 0.2 < s < b - 0.2 and -1.95 < w <= -0.2:
                step = min(4, max(0, int((-0.25 - w) / 0.34)))
                lo, hi = runs.get(step, (ix * g, (ix + 1) * g))
                runs[step] = (min(lo, ix * g), max(hi, (ix + 1) * g))
            ix += 1
        for step, (lo, hi) in sorted(runs.items()):
            rect(lo - 0.05, hi + 0.05, iz * g - 0.02, (iz + 1) * g + 0.02, -0.24 * (step + 1), "steps")
        iz += 1
