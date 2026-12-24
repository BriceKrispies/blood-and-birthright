"""Hair cards: one grey strand sheet for everybody, and a builder for locks that carry their colour per vertex.

A lock is a narrow, tapering strip with a rounded cross-section. Colour runs from a dark root to a lighter tip and
differs from lock to lock, so a head of hair or a beard shades into separate clumps instead of one slab."""
import numpy as np
from PIL import Image, ImageDraw
from mathutils import Vector
import paint, scene
from body import BASE, canon

# columns of the sheet, by what they hold
FULL, SPLIT, AIRY, WISP, SHORT = (0, 1, 2), (3, 4), (5,), (6,), (7,)
COLUMNS = 8
MEAN = 0.40         # mean linear grey of the strands; vertex colours are divided by it

def norm(v):
    return v / (np.linalg.norm(v, axis=-1, keepdims=True) + 1e-12)

def linear(c):
    return np.asarray(c, float) ** 2.2

def save_strands(g, a, path):
    """Sixteen steps of each are more than a strand a pixel wide can show, and every person carries a copy."""
    im = np.round(np.stack([g, a], -1).clip(0, 1) * 15) * 17
    Image.fromarray(im.astype(np.uint8), "LA").save(path, optimize=True)

def sheet(out, name, w=512, h=256, seed=2):
    """Eight strips of strands, roots at the top: three full locks, two that split, one airy, one of a few loose hairs,
    one of short tapering hairs."""
    rng = np.random.RandomState(seed)
    k = 4
    W, H = w * k, h * k
    grey, alpha = Image.new("L", (W, H), 120), Image.new("L", (W, H), 0)
    dg, da = ImageDraw.Draw(grey), ImageDraw.Draw(alpha)
    cw = W / COLUMNS
    def strand(x0, x1, top, end, wide, tone, bow):
        pts = []
        for s in range(15):
            t = s / 14
            pts.append((x0 + (x1 - x0) * t ** 1.5 + bow * np.sin(np.pi * t), top + (end - top) * t))
        for s in range(14):
            lw = max(1, int(round(wide * (1 - 0.75 * (s / 14) ** 1.5))))
            dg.line(pts[s:s + 2], fill=tone, width=lw + 1)
            da.line(pts[s:s + 2], fill=255, width=lw)
    for c in range(COLUMNS):
        mid, half = (c + 0.5) * cw, cw * 0.44
        if c in FULL + SPLIT:
            n = 95
            points = [0.0] if c in FULL else [-0.45, 0.5]
            for i in range(n):
                u = rng.rand() * 2 - 1
                goal = min(points, key=lambda p: abs(p - u))
                x0 = mid + half * u
                x1 = mid + half * (goal + (u - goal) * (0.16 + 0.22 * rng.rand()))
                end = H * (0.99 - 0.34 * abs(u - goal) ** 1.3 - 0.16 * rng.rand())
                # strands lie over each other in tone: a few pale ones on many dark
                tone = int(np.clip(140 + 40 * rng.randn(), 60, 245))
                strand(x0, x1, H * 0.26 * rng.rand() ** 1.6, end, 11, tone, cw * 0.05 * rng.randn())
        elif c in AIRY:
            for i in range(30):
                u = rng.rand() * 2 - 1
                strand(mid + half * u, mid + half * u * 0.35, H * 0.25 * rng.rand(), H * (0.6 + 0.38 * rng.rand()), 8, int(np.clip(150 + 45 * rng.randn(), 60, 250)), cw * 0.08 * rng.randn())
        elif c in WISP:
            for i in range(9):
                u = rng.rand() * 2 - 1
                strand(mid + half * u * 0.8, mid + half * (u * 0.6 + 0.3 * rng.randn()), 0, H * (0.55 + 0.42 * rng.rand()), 7, int(np.clip(160 + 40 * rng.randn(), 80, 250)), cw * 0.12 * rng.randn())
        else:
            for i in range(17):
                u = rng.rand() * 2 - 1
                top = H * 0.25 * rng.rand()
                strand(mid + half * u * 0.85, mid + half * u * 0.7 + cw * 0.05 * rng.randn(), top, H * (0.55 + 0.42 * rng.rand()), 10, int(np.clip(150 + 40 * rng.randn(), 70, 250)), cw * 0.05 * rng.randn())
    g = np.asarray(grey.resize((w, h), Image.LANCZOS), np.float32) / 255
    a = np.asarray(alpha.resize((w, h), Image.LANCZOS), np.float32) / 255
    path = f"{out}/{name}_strands.png"
    save_strands(g, a, path)
    return path

def pelt_sheet(out, name, pale=0.0, w=512, h=128, seed=4):
    """Eight tufts of fur, roots at the top: many fine hairs side by side, gathered into a few soft points, none alike
    in length. A long pale guard hair stands here and there among the dark underfur."""
    rng = np.random.RandomState(seed)
    k = 4
    W, H = w * k, h * k
    grey, alpha = Image.new("L", (W, H), 100), Image.new("L", (W, H), 0)
    dg, da = ImageDraw.Draw(grey), ImageDraw.Draw(alpha)
    cw = W / COLUMNS
    for c in range(COLUMNS):
        mid, half = (c + 0.5) * cw, cw * 0.42
        points = np.linspace(-0.8, 0.8, 4) + rng.rand(4) * 0.25
        bend = (rng.rand() - 0.5) * 0.25
        for i in range(150):
            u = rng.rand() * 2 - 1
            goal = points[np.abs(points - u).argmin()]
            guard = i > 126
            reach = (0.62 + 0.20 * rng.rand() - 0.30 * abs(u) ** 3 - 0.35 * abs(goal - u)) * (1.22 if guard else 1.0)
            x0, x1 = mid + half * u, mid + half * np.clip(goal + (u - goal) * 0.55 + bend, -1.05, 1.05)
            tone = int(np.clip((185 + 35 * pale if guard else 112 + 62 * pale) + (30 - 14 * pale) * rng.randn(), 50, 250))
            top = H * 0.22 * rng.rand() * (0.4 + abs(u))
            pts = [(x0 + (x1 - x0) * t ** 1.4, top + (H * reach - top) * t) for t in np.linspace(0, 1, 9)]
            for s in range(8):
                lw = max(1, int(round((8 if guard else 11) * (1 - 0.8 * (s / 8) ** 1.3))))
                dg.line(pts[s:s + 2], fill=min(255, int(tone * (0.72 + 0.14 * pale + (0.5 - 0.25 * pale) * s / 8))), width=lw + 1)
                da.line(pts[s:s + 2], fill=255, width=lw)
    g = np.asarray(grey.resize((w, h), Image.LANCZOS), np.float32) / 255
    a = np.asarray(alpha.resize((w, h), Image.LANCZOS), np.float32) / 255
    path = f"{out}/{name}_pelt.png"
    save_strands(g, a, path)
    return path

class Surface:
    """The head's own surface, with every point's place on the shared reference head.

    Hairlines, beard edges and painted zones are drawn once, on the reference, and land in the right place on any face."""
    def __init__(self, b):
        self.b = b
        self.bvh = b.bvh(lambda d: d in ("head", "jaw", "neck") or str(d) == "chest" or str(d).startswith("clavicle"))
        tri = []
        for f, _ in BASE.faces["body"]:
            if b.dom[f[0]] in ("head", "jaw", "neck"):
                tri.append(f[:3])
                if len(f) == 4:
                    tri.append([f[0], f[2], f[3]])
        self.tri = np.array(tri)
        self.C = canon()
        self.lips = b.lips
        P = b.v[self.tri]
        self.area = np.linalg.norm(np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]), axis=1)

    def near(self, p):
        loc, nrm, _, _ = self.bvh.find_nearest(Vector(p))
        loc, nrm = np.array(loc), np.array(nrm)
        return loc, nrm, (p - loc) @ nrm

    def sample(self, n, density, rng, mirror=True):
        """About n roots where density(canonical points) allows, spread evenly; one half is the mirror of the other.
        Returns places, normals and canonical places."""
        C = self.C[self.tri]
        side = C.mean(1)[:, 0] > 0 if mirror else np.ones(len(C), bool)
        weight = self.area * np.clip(density(C.mean(1)), 0, 1) * side
        weight = weight / weight.sum()
        want = n // 2 if mirror else n
        k = want * 10
        t = rng.choice(len(self.tri), k, p=weight)
        u, v = rng.rand(k), rng.rand(k)
        flip = u + v > 1
        u[flip], v[flip] = 1 - u[flip], 1 - v[flip]
        bary = np.stack([1 - u - v, u, v], 1)[..., None]
        P, N, C = ((a[self.tri[t]] * bary).sum(1) for a in (self.b.v, self.b.normals, self.C))
        ok = density(C) > rng.rand(k) * 0.9
        P, N, C = P[ok], norm(N[ok]), C[ok]
        chosen = [0]
        d = np.linalg.norm(P - P[0], axis=1)
        for _ in range(min(want, len(P)) - 1):
            i = int(d.argmax())
            chosen.append(i)
            d = np.minimum(d, np.linalg.norm(P - P[i], axis=1))
        P, N, C = P[chosen], N[chosen], C[chosen]
        if mirror:
            m = np.array([-1.0, 1, 1])
            P, N, C = (np.concatenate([a, a * m]) for a in (P, N, C))
        return P, N, C

class Locks:
    def __init__(self):
        self.v, self.f, self.uv, self.n, self.c = [], [], [], [], []

    def add(self, pts, nrms, width, colour, rng, kind=FULL, bulge=0.0, taper=0.75, root=0.40, tip=1.25, spread=0.55, v_range=(1.0, 0.0),
            narrow=0.6, flat=False, outward=None):
        """One lock along pts. colour is linear; root and tip scale it. A flat lock has two edges, a full one a middle too."""
        c = kind[rng.randint(len(kind))]
        u0, u1 = (c + 0.03) / COLUMNS, (c + 0.97) / COLUMNS
        if rng.rand() < 0.5:
            u0, u1 = u1, u0
        pts, nrms = np.asarray(pts), np.asarray(nrms)
        m, base = len(pts), len(self.v)
        across = 2 if flat else 3
        for i in range(m):
            t = i / (m - 1)
            d = norm(pts[min(i + 1, m - 1)] - pts[max(i - 1, 0)])
            n = nrms[i]
            side = norm(np.cross(d, n))
            n = norm(np.cross(side, d))
            w = width * (1 - taper * t ** 2.0) * (narrow + (1 - narrow) * min(1, t * 3)) * 0.5
            shade = colour * (root + (1 - root) * paint.smooth(0.0, 0.45, t) + (tip - 1) * paint.smooth(0.5, 1.0, t))
            if flat:
                row = [(-w * side, norm(n - side * spread * 0.6)), (w * side, norm(n + side * spread * 0.6))]
            else:
                row = [(-w * side, norm(n - side * spread)), (n * bulge * np.sin(np.pi * min(1, 0.2 + t * 0.7)), n), (w * side, norm(n + side * spread))]
            for q, (o, nn) in enumerate(row):
                self.v.append(pts[i] + o)
                self.n.append(nn)
                # the edges of a lock lie in the shade of its neighbours
                self.c.append(shade * (1.0 if flat or q == 1 else 0.80))
        for i in range(m - 1):
            va = v_range[0] + (v_range[1] - v_range[0]) * i / (m - 1)
            vb = v_range[0] + (v_range[1] - v_range[0]) * (i + 1) / (m - 1)
            for k in range(across - 1):
                a = base + across * i + k
                ua, ub = u0 + (u1 - u0) * k / (across - 1), u0 + (u1 - u0) * (k + 1) / (across - 1)
                self.f.append([a, a + 1, a + across + 1, a + across])
                self.uv.append([(ua, va), (ub, va), (ub, vb), (ua, vb)])

    def surface(self):
        from mathutils.bvhtree import BVHTree
        return BVHTree.FromPolygons([Vector(p) for p in self.v], self.f)

    def object(self, name, image, weights, keys=None, factors=None):
        """Colours are stored against the brightest one, which goes to the material: dark hair keeps its steps."""
        C = np.clip(np.array(self.c), 0, None)
        top = np.maximum(C.max(0), 1e-4)
        if factors is not None:
            factors[f"{name}"] = [float(x) for x in np.clip(top / MEAN, 0, 1)]
        mat = scene.material(name, image=image, rough=0.5, cutout=True, double=True)
        V = np.array(self.v)
        o = scene.obj(name, V, self.f, self.uv, mat, weights(V), keys=keys(V) if keys else None)
        scene.colour(o, C / top, 0.0 if "_fur" in name else 1.0)      # without it the shader leaves the years off
        o.data.normals_split_custom_set_from_vertices([Vector(n).normalized() for n in self.n])
        return o

def path(surf, root, normal, start, goal, length, steps, lift, rng, turn=0.7, wave=0.0, waves=1.3, curl=0.0, cling=None):
    """A strand from root that sets off along `start` and bends toward `goal(p, t)`, never nearer the skin than lift(t).
    cling(p, t) from 0 to 1 draws it back down to that height: hair lies on a skull, and hangs free below it."""
    p = root + normal * lift(0.0)
    d = norm(np.asarray(start, float))
    step = length / steps
    phase = rng.rand() * 6.28
    twist = curl * (1 if rng.rand() < 0.5 else -1)
    pts, nrms = [], []
    for i in range(steps + 1):
        t = i / steps
        _, n, h = surf.near(p)
        pts.append(p.copy())
        nrms.append(n)
        if i == steps:
            break
        want = norm(goal(p, t))
        d = norm(d * (1 - turn) + want * turn)
        side = norm(np.cross(d, n))
        a = twist * max(0.0, t - 0.35) * 2.0
        dd = norm(d * np.cos(a) + side * np.sin(a) + side * wave * np.sin(phase + t * waves * 6.28))
        q = p + dd * step
        _, qn, h = surf.near(q)
        low = lift((i + 1) / steps)
        if h < low:
            q = q + qn * (low - h)
        elif cling is not None:
            q = q - qn * (h - low) * cling(q, t)
        p = q
    pts = np.array(pts)
    for _ in range(2):      # hair bends, it does not break
        pts[1:-1] = (pts[:-2] + pts[2:] + 2 * pts[1:-1]) / 4
    return pts, np.array(nrms)
