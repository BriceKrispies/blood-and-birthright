"""Hair as clumps of curved, tapered strips grown over the scalp along a combing field."""
import numpy as np
from PIL import Image, ImageDraw
from mathutils import Vector
import paint, scene, skin, cloth
TAU = 2 * np.pi
from body import BASE

def texture(out, name, colour, seed=2, size=512, strands=150, sheen=0.22, tips=0.0):
    """Four locks side by side: roots at the top, ragged tips at the bottom."""
    rng = np.random.RandomState(seed)
    W = size * 2
    col = Image.new("L", (W, W), 90)
    alpha = Image.new("L", (W, W), 0)
    dc, da = ImageDraw.Draw(col), ImageDraw.Draw(alpha)
    cw = W / 4
    for c in range(4):
        da.polygon([(c * cw + cw * 0.14, 0), (c * cw + cw * 0.86, 0), (c * cw + cw * 0.80, W * 0.55), (c * cw + cw * 0.20, W * 0.55)], fill=255)
        for i in range(strands):
            u = rng.rand()
            x0 = c * cw + cw * (0.07 + 0.86 * u)
            end = W * (0.62 + 0.38 * rng.rand() ** 0.6) * (1 - 0.22 * abs(u - 0.5))
            phase, amp = rng.rand() * 1.5 + c, cw * 0.035
            tone = int(55 + 170 * rng.rand() ** 1.5)
            pts = []
            for s in range(13):
                t = s / 12
                pts.append((x0 + amp * np.sin(phase + t * 5) + (c * cw + cw / 2 - x0) * 0.35 * t * t, end * t))
            for s in range(12):
                w = max(1, int(round(8 * (1 - (s / 12) ** 2) + 1)))
                dc.line(pts[s:s + 2], fill=tone, width=w)
                da.line(pts[s:s + 2], fill=255, width=w)
    g = np.asarray(col.resize((size, size), Image.LANCZOS), np.float32) / 255
    a = np.asarray(alpha.resize((size, size), Image.LANCZOS), np.float32) / 255
    y = np.linspace(0, 1, size)[:, None]
    base = np.array(colour, np.float32)
    rgb = base * (0.45 + 1.2 * g)[..., None] * (1 - sheen / 2 + sheen * np.exp(-((y - 0.35) / 0.22) ** 2))[..., None]
    if tips:        # sun and age: the ends and here and there a whole strand are paler
        pale = paint.smooth(0.30, 0.95, np.broadcast_to(y, g.shape)) * paint.smooth(0.25, 0.75, g) + 0.6 * paint.smooth(0.70, 0.85, g)
        rgb = rgb + (np.array((0.52, 0.48, 0.44), np.float32) - rgb) * np.clip(pale * tips, 0, 1)[..., None]
    rgba = np.concatenate([np.clip(rgb, 0, 1), np.clip(a * 1.4, 0, 1)[..., None]], -1)
    c = paint.save(f"{out}/{name}_hair.png", rgba)
    n = paint.save(f"{out}/{name}_hair_n.jpg", paint.normal_from_height(g, 1.5))
    return scene.material(f"{name}_hair", image=c, normal=n, rough=0.85, cutout=True, double=True)

def norm(v):
    return v / (np.linalg.norm(v) + 1e-12)

class Scalp:
    def __init__(self, b, shrink=0.0):
        self.b = b
        self.bvh = b.bvh(lambda d: d in ("head", "jaw", "neck"))
        faces = [f for f, _ in BASE.faces["body"] if b.dom[f[0]] == "head"]
        tri = []
        for f in faces:
            tri.append(f[:3])
            if len(f) == 4:
                tri.append([f[0], f[2], f[3]])
        self.tri = np.array(tri)
        P = b.v[self.tri]
        centre = P.mean(1)
        w = skin.scalp_weight(b, centre)
        area = np.linalg.norm(np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]), axis=1)
        # leave the ears bare
        eye = b.L["eyes"]
        ear = (np.abs(centre[:, 0]) > 0.066) & (np.abs(centre[:, 1] - eye[1] - 0.098) < 0.028) & (np.abs(centre[:, 2] - eye[2] + 0.012) < 0.04)
        self.p = area * (w > 0.5) * (~ear)
        self.p /= self.p.sum()

    def sample(self, n, rng, accept=None):
        """n points spread over the scalp (best-candidate, so they do not bunch)."""
        k = n * 6
        t = rng.choice(len(self.tri), k, p=self.p)
        u, v = rng.rand(k), rng.rand(k)
        flip = u + v > 1
        u[flip], v[flip] = 1 - u[flip], 1 - v[flip]
        P = self.b.v[self.tri[t]]
        pts = P[:, 0] + (P[:, 1] - P[:, 0]) * u[:, None] + (P[:, 2] - P[:, 0]) * v[:, None]
        if accept is not None:
            pts = pts[accept(pts)]
        chosen = [0]
        d = np.linalg.norm(pts - pts[0], axis=1)
        for _ in range(min(n, len(pts)) - 1):
            i = int(d.argmax())
            chosen.append(i)
            d = np.minimum(d, np.linalg.norm(pts - pts[i], axis=1))
        return pts[chosen]

    def near(self, p):
        loc, nrm, _, _ = self.bvh.find_nearest(Vector(p))
        loc, nrm = np.array(loc), np.array(nrm)
        d = (p - loc) @ nrm
        return loc, nrm, d

def grow(scalp, root, length, steps, direction, lift, gravity, rng, wave=(0.0, 0.0), stick=1.0):
    """A path of points from root. `direction(p)` combs; `lift(t)` is the height above the skin."""
    pts, nrms = [], []
    _, n, _ = scalp.near(root)
    p = root + n * lift(0.0)
    d = direction(root)
    d = norm(d - n * (d @ n))
    step = length / steps
    phase = rng.rand() * 6.3
    for i in range(steps + 1):
        t = i / steps
        pts.append(p.copy())
        _, n, _ = scalp.near(p)
        nrms.append(n.copy())
        if i == steps:
            break
        comb = direction(p)
        comb = norm(comb - n * (comb @ n))
        d = norm(d * 0.55 + comb * 0.45 + np.array([0, 0, -1.0]) * gravity * t)
        side = norm(np.cross(d, n))
        dd = norm(d + side * wave[0] * np.sin(phase + t * wave[1]) + n * wave[0] * 0.5 * np.cos(phase + t * wave[1] * 1.3))
        q = p + dd * step
        loc, qn, h = scalp.near(q)
        want = lift((i + 1) / steps)
        if h < want:
            q = q + qn * (want - h)
        else:
            q = q - qn * (h - want) * stick * max(0.0, 1 - gravity * t)
        p = q
    return np.array(pts), np.array(nrms)

class Strips:
    def __init__(self):
        self.v, self.f, self.uv, self.n = [], [], [], []

    def add(self, pts, nrms, width, rng, twist=0.25, taper=0.9, col=None, v_range=(1.0, 0.0)):
        c = rng.randint(4) if col is None else col
        u0, u1 = c * 0.25 + 0.01, c * 0.25 + 0.24
        base = len(self.v)
        m = len(pts)
        for i, (p, n) in enumerate(zip(pts, nrms)):
            t = i / (m - 1)
            d = norm(pts[min(i + 1, m - 1)] - pts[max(i - 1, 0)])
            side = norm(np.cross(d, n))
            side = norm(side + n * twist * (rng.rand() - 0.5))
            w = width * (1 - taper * t ** 1.6) * (0.45 + 0.55 * min(1, t * 4)) * 0.5
            self.v += [p - side * w, p + side * w]
            # soft, head-shaped shading rather than each card lit on its own
            self.n += [norm(n + side * -0.25), norm(n + side * 0.25)]
        for i in range(m - 1):
            a = base + 2 * i
            self.f.append([a, a + 1, a + 3, a + 2])
            va = v_range[0] + (v_range[1] - v_range[0]) * (i / (m - 1))
            vb = v_range[0] + (v_range[1] - v_range[0]) * ((i + 1) / (m - 1))
            self.uv.append([(u0, va), (u1, va), (u1, vb), (u0, vb)])

    def clump(self, pts, nrms, width, bulge, rng, col=None, taper=0.8, v_range=(1.0, 0.0)):
        """A lock with a rounded cross-section, so it has body from every side."""
        c = rng.randint(4) if col is None else col
        u0, u1 = c * 0.25 + 0.012, c * 0.25 + 0.238
        base = len(self.v)
        m = len(pts)
        for i, (p, n) in enumerate(zip(pts, nrms)):
            t = i / (m - 1)
            d = norm(pts[min(i + 1, m - 1)] - pts[max(i - 1, 0)])
            side = norm(np.cross(d, n))
            w = width * (1 - taper * t ** 2.2) * (0.6 + 0.4 * min(1, t * 3)) * 0.5
            self.v += [p - side * w, p + n * bulge * np.sin(np.pi * min(1, 0.15 + t * 0.85)), p + side * w]
            self.n += [norm(n - side * 0.35), norm(n), norm(n + side * 0.35)]
        for i in range(m - 1):
            va = v_range[0] + (v_range[1] - v_range[0]) * (i / (m - 1))
            vb = v_range[0] + (v_range[1] - v_range[0]) * ((i + 1) / (m - 1))
            for k in range(2):
                a = base + 3 * i + k
                ua, ub = u0 + (u1 - u0) * k / 2, u0 + (u1 - u0) * (k + 1) / 2
                self.f.append([a, a + 1, a + 4, a + 3])
                self.uv.append([(ua, va), (ub, va), (ub, vb), (ua, vb)])

    def cap(self, b, thickness, edge=0.06, parted=False):
        """A close shell over the whole scalp, so no skin shows; its lower edge frays into strands."""
        faces = [f for f, _ in BASE.faces["body"] if b.dom[f[0]] == "head"]
        eye = b.L["eyes"]
        ids = sorted({i for f in faces for i in f})
        P = b.v[ids]
        above = P[:, 2] - skin.hairline(b, P)
        ear = (np.abs(P[:, 0]) > 0.064) & (np.abs(P[:, 1] - eye[1] - 0.098) < 0.030) & (np.abs(P[:, 2] - eye[2] + 0.012) < 0.045)
        above = np.where(ear, -0.008, above)
        look = dict(zip(ids, range(len(ids))))
        index = {}
        def vertex(key, p, n, a):
            """One cap vertex per scalp point, shared between faces."""
            if key in index:
                return index[key]
            t = paint.smooth(-0.002, 0.040, a)
            index[key] = (len(self.v), p, a)
            self.v.append(p + n * (0.0010 + thickness(p) * t))
            self.n.append(n)
            return index[key]
        for f in faces:
            corners = [(i, b.v[i], b.normals[i], above[look[i]]) for i in f]
            if max(c[3] for c in corners) <= 0.0 or min(c[3] for c in corners) < -0.6:
                if max(c[3] for c in corners) <= 0.0:
                    continue
            # cut the face exactly where the hair begins, so the edge is a smooth line
            kept = []
            for k, c in enumerate(corners):
                d = corners[(k + 1) % len(corners)]
                if c[3] > 0:
                    kept.append(vertex(c[0], c[1], c[2], c[3]))
                if (c[3] > 0) != (d[3] > 0):
                    ca, da = max(c[3], -0.03), max(d[3], -0.03)
                    t = ca / (ca - da)
                    kept.append(vertex((min(c[0], d[0]), max(c[0], d[0])), c[1] + (d[1] - c[1]) * t, c[2] + (d[2] - c[2]) * t, 0.0))
            if len(kept) < 3:
                continue
            face, uv = [], []
            for i, p, a_ in kept:
                face.append(i)
                around = np.arctan2(p[0], p[1] - eye[1] - 0.09) * 2.4 + p[2] * 9
                u = abs((around % 2.0) - 1.0)
                v = float(np.clip(a_ / 0.05, 0.0, 1.0)) * 0.55 + edge
                if parted:      # strands run from the parting out to the sides and back
                    u = abs(((p[1] * 7 - p[2] * 5) % 2.0) - 1.0)
                    v = float(np.clip(0.92 - np.hypot(p[0], max(0.0, p[1] - eye[1] - 0.07)) * 7, edge, 0.92))
                uv.append((0.04 + 0.17 * u, v))
            self.f.append(face)
            self.uv.append(uv)

    def whiskers(self, b, length):
        """The body of a beard: a shell lying on the jaw, lips left clear, its edges fraying into strands."""
        mouth, chin, eye = b.L["mouth"], b.L["chin"], b.L["eyes"]
        V, N = b.v, b.normals
        x, y, z = V[:, 0], V[:, 1], V[:, 2]
        line = mouth[2] + 0.002 + 0.044 * paint.smooth(0.030, 0.066, np.abs(x))     # up the cheek to the ear
        deep = np.minimum(np.minimum(line - z, z - (chin[2] - 0.022)), (eye[1] + 0.092 - y) * 0.6)
        lips = np.hypot(x / 0.031, (z - mouth[2] + 0.001) / 0.012)
        deep = np.minimum(deep, (lips - 1.0) * 0.012)
        index = {}
        def vertex(i):
            if i not in index:
                t = paint.smooth(-0.004, 0.016, deep[i])
                low = paint.smooth(mouth[2] - 0.008, chin[2], z[i]) * paint.smooth(0.055, 0.015, abs(x[i]))
                p = V[i] + N[i] * (0.0008 + t * (0.0055 + 0.006 * low)) + np.array([0, -0.004, -length * 0.55]) * low * t
                index[i] = len(self.v)
                self.v.append(p)
                self.n.append(N[i])
            return index[i]
        for f, _ in BASE.faces["body"]:
            if b.dom[f[0]] not in ("head", "jaw") or max(deep[i] for i in f) <= -0.001 or min(y[i] for i in f) > eye[1] + 0.10:
                continue
            self.f.append([vertex(i) for i in f])
            uv = []
            for i in f:
                u = abs(((x[i] * 22 + 0.6 * np.sin(z[i] * 90)) % 2.0) - 1.0)
                uv.append((0.04 + 0.17 * u, float(0.34 + 0.58 * paint.smooth(-0.002, 0.014, deep[i]) - 0.30 * paint.smooth(mouth[2], chin[2], z[i]))))
            self.uv.append(uv)

    def surface(self):
        from mathutils.bvhtree import BVHTree
        return BVHTree.FromPolygons([Vector(p) for p in self.v], self.f)

    def object(self, name, mat, weights):
        o = scene.obj(name, self.v, self.f, self.uv, mat, weights(np.array(self.v)))
        o.data.normals_split_custom_set_from_vertices([Vector(n).normalized() for n in self.n])
        return o

def sculpted(sc, root, length, steps, comb, height, rng, gravity=0.2, wave=0.0, waves=1.6, curl=0.0):
    """A lock path held at a set height over the skull: height(t) gives volume, curl turns the tip."""
    _, n, _ = sc.near(root)
    p = root + n * height(0.0)
    d = comb(root)
    d = norm(d - n * (d @ n))
    step = length / steps
    phase = rng.rand() * 2 * np.pi
    pts, nrms = [], []
    turn = curl * (1 if rng.rand() < 0.5 else -1)
    for i in range(steps + 1):
        t = i / steps
        _, n, _ = sc.near(p)
        pts.append(p.copy())
        nrms.append(n)
        if i == steps:
            break
        c = comb(p)
        d = norm(d * 0.5 + norm(c - n * (c @ n)) * 0.5 + np.array([0, 0, -1.0]) * gravity * t)
        side = norm(np.cross(d, n))
        ang = turn * max(0.0, t - 0.4) * 2.2
        dd = d * np.cos(ang) + side * np.sin(ang)
        q = p + dd * step + side * wave * step * np.sin(phase + t * waves * 2 * np.pi)
        _, qn, h = sc.near(q)
        want = height((i + 1) / steps)
        keep = 1 - gravity * t * 0.8 if h > want else 1.0
        p = q + qn * (want - h) * keep
    return np.array(pts), np.array(nrms)

def head_weights(v):
    return scene.rigid("head", len(v))

def edric(b, colour, out, name):
    """Thick, tousled brown waves: swept across the brow, full over the ears and down to the collar."""
    rng = np.random.RandomState(11)
    mat = texture(out, name, colour, seed=4)
    sc = Scalp(b)
    eye = b.L["eyes"]
    crown = np.array([-0.02, eye[1] + 0.13, eye[2] + 0.11])
    def top_of(p):
        return paint.smooth(0.01, 0.085, p[2] - eye[2])
    def comb(p):
        d = norm(p - crown)
        front = paint.smooth(0.085, 0.02, p[1] - eye[1]) * top_of(p)
        sweep = norm(np.array([0.9, -0.05, -0.15]) if p[0] > -0.03 else np.array([-0.8, 0.15, -0.35]))
        d = d * (1 - front) + sweep * front
        side = paint.smooth(0.05, 0.072, abs(p[0]))
        d = d * (1 - 0.6 * side) + norm(np.array([0, 0.55, -0.83])) * 0.6 * side
        back = paint.smooth(0.11, 0.16, p[1] - eye[1])
        return norm(d * (1 - back) + np.array([0, 0.1, -1.0]) * back)
    s = Strips()
    s.cap(b, lambda p: 0.007 + 0.009 * top_of(p))
    for layer, (count, width, high, length) in enumerate(((74, 0.044, 0.009, 0.072), (76, 0.036, 0.015, 0.064))):
        for root in sc.sample(count, rng):
            front = (root[1] - eye[1] < 0.06) and root[2] > eye[2] + 0.04
            side = abs(root[0]) > 0.055 and root[2] < eye[2] + 0.06
            ln = length * (1.25 if front else 1.0) * (0.85 + 0.3 * rng.rand())
            vol = high * (0.75 + 0.6 * top_of(root) - (0.15 if side else 0.0)) * (0.8 + 0.4 * rng.rand())
            ht = lambda t, vol=vol: 0.004 + vol * np.sin(np.pi * (0.12 + 0.72 * t))
            pts, nr = sculpted(sc, root, ln, 6, comb, ht, rng, gravity=0.10 if front else 0.22,
                               wave=0.26, waves=1.0, curl=0.40 if layer else 0.20)
            s.clump(pts, nr, width, 0.007, rng, taper=0.72)
    return s.object(f"{name}_hair", mat, head_weights)

def braid(strips, path, centre, radius, rng, turns, strands=3):
    """Three flat strands plaited along a path on the head."""
    path = np.asarray(path)
    m = len(path)
    T = np.array([norm(path[min(i + 1, m - 1)] - path[max(i - 1, 0)]) for i in range(m)])
    out = np.array([norm(p - centre) for p in path])
    side = np.array([norm(np.cross(t, o)) for t, o in zip(T, out)])
    swell = 0.55 + 0.45 * np.sin(np.pi * np.linspace(0.05, 0.95, m)) ** 0.5
    for s in range(strands):
        t = np.linspace(0, turns * 2 * np.pi, m) + s * 2 * np.pi / strands
        pts = path + side * (np.sin(t) * radius * swell)[:, None] + out * (np.sin(2 * t) * radius * 0.45)[:, None]
        for i in range(m):
            out_i = norm(pts[i] - path[i] + out[i] * radius)
            pts[i] = pts[i]
        nr = np.array([norm(pts[i] - path[i] + out[i] * radius * 1.2) for i in range(m)])
        strips.clump(pts, nr, radius * 1.9, radius * 0.45, rng, col=s, taper=0.0, v_range=(0.85, 0.4))

def ysabel(b, colour, out, name):
    """Parted in the middle and smoothed over the ears into braided rolls, with a band of pearls on top."""
    rng = np.random.RandomState(23)
    mat = texture(out, name, colour, seed=6, sheen=0.32)
    sc = Scalp(b)
    eye = b.L["eyes"]
    centre = np.array([0.0, eye[1] + 0.095, eye[2] + 0.02])
    def on_head(d, lift_):
        d = norm(d)
        hit = sc.bvh.ray_cast(Vector(centre + d * 0.3), Vector(-d), 0.3)
        r = 0.3 - hit[3] if hit[0] is not None else 0.085
        return centre + d * (r + lift_)
    s = Strips()
    full = lambda p: 0.006 + 0.006 * paint.smooth(0.02, 0.09, p[2] - eye[2]) + 0.006 * paint.smooth(0.05, 0.08, abs(p[0]))
    s.cap(b, full, 0.24, parted=True)
    # the two sides of the head: from the parting, down over the temples and the tops of the ears, and back
    for side in (-1.0, 1.0):
        gather = on_head(np.array([side * 0.75, 0.62, -0.42]), 0.016)
        part = [on_head(np.array([side * 0.035, -0.66, 0.75]), 0.0), on_head(np.array([side * 0.02, -0.15, 0.99]), 0.0),
                on_head(np.array([side * 0.035, 0.55, 0.83]), 0.0)]
        for k in range(18):
            u = k / 17
            a, c, z = part
            start = (a * (1 - 2 * u) + c * 2 * u) if u < 0.5 else (c * (2 - 2 * u) + z * (2 * u - 1))
            temple = on_head(np.array([side * 0.80, -0.70 + 1.15 * u, 0.36 + 0.22 * u]), 0.0)
            ear = on_head(np.array([side * 1.0, -0.05 + 0.62 * u, -0.02 + 0.05 * u]), 0.0)
            end = gather + np.array([0, 0.004 * np.sin(k), 0.008 * np.cos(k * 2)])
            path = cloth.along([start, temple, ear, end], 12)
            for _ in range(3):
                path[1:-1] = (path[:-2] + path[2:] + 2 * path[1:-1]) / 4
            pts = []
            for t, p in zip(np.linspace(0, 1, 12), path):
                _, n, hh = sc.near(p)
                want = 0.006 + 0.015 * np.sin(np.pi * t) ** 0.7 + 0.0035 * (k % 3) * min(1.0, t * 4)
                pts.append(p + n * (want - hh))
            nr = [sc.near(p)[1] for p in pts]
            s.clump(np.array(pts), np.array(nr), 0.029, 0.005, rng, taper=0.3, v_range=(0.97, 0.3))
        # a plaited roll behind the ear, coiling down to the nape
        roll = []
        for t in np.linspace(0, 1, 34):
            d = np.array([side * (1.0 - 0.80 * t ** 1.8), 0.10 + 0.90 * t, 0.20 - 0.78 * np.sin(np.pi * t * 0.64)])
            roll.append(on_head(d, 0.020 + 0.010 * max(0.0, 1 - t * 2.5)))
        braid(s, roll, centre, 0.0140, rng, 7)
    # smooth back hair drawn down into the rolls
    for root in sc.sample(60, rng, lambda p: p[:, 1] > eye[1] + 0.10):
        goal = on_head(np.array([0.0, 1.0, -0.45]), 0.0)
        pts, nr = sculpted(sc, root, 0.085, 5, lambda p, goal=goal: norm(goal - p + np.array([0, 0, -0.02])),
                           lambda t: 0.006 + 0.008 * np.sin(np.pi * t), rng, gravity=0.05, wave=0.12)
        s.clump(pts, nr, 0.028, 0.003, rng, taper=0.5)
    # the low knot
    base = on_head(np.array([0, 1.0, -0.42]), 0.020)
    for k, rad in enumerate((0.036, 0.018)):
        coil = [base + np.array([np.cos(a) * rad * 1.15, 0.010 * k + np.sin(a * 2) * 0.003, np.sin(a) * rad * 0.8])
                for a in np.linspace(0, 2 * np.pi, 30)]
        braid(s, coil, base - [0, 0.07, 0], 0.0105, rng, 6 - 2 * k)
    # one soft tendril in front of each ear
    for side in (-1, 1):
        anchor = on_head(np.array([side * 1.0, -0.28, 0.10]), 0.012)
        for k in range(2):
            pts = []
            for t in np.linspace(0, 1, 14):
                a = t * 11 + k * 2.5
                curl = 0.006 * min(1.0, t * 2.5)
                p = anchor + np.array([side * (0.004 + 0.012 * np.sin(np.pi * t) + np.cos(a) * curl), 0.012 * t + np.sin(a) * curl + 0.008 * k,
                                       -(0.15 - 0.035 * k) * t])
                _, n, h = sc.near(p)
                pts.append(p + n * (0.007 - h) if h < 0.007 else p)
            nr = np.array([norm(np.array([side, -0.3, 0.1]))] * len(pts))
            s.clump(np.array(pts), nr, 0.011, 0.003, rng, taper=0.75)
    obj = s.object(f"{name}_hair", mat, head_weights)

    # the pearl band lies on the finished hair, from behind one ear over the top to the other
    surface = s.surface()
    pv, pf = [], []
    ico = icosphere()
    for a in np.linspace(-1.75, 1.75, 40):
        d = norm(np.array([np.sin(a), -0.36 + 0.55 * (1 - np.cos(a)), np.cos(a)]))
        hit = surface.ray_cast(Vector(centre + d * 0.3), Vector(-d), 0.3)
        r = 0.3 - hit[3] if hit[0] is not None else 0.095
        c = centre + d * (r + 0.0024)
        base = len(pv)
        pv += [c + v * 0.0043 for v in ico[0]]
        pf += [[base + i for i in f] for f in ico[1]]
    pearl = scene.material(f"{name}_pearl", color=(0.66, 0.60, 0.50), rough=0.3)
    pearls = scene.obj(f"{name}_pearls", pv, pf, [[(0.5, 0.5)] * len(f) for f in pf], pearl, head_weights(np.array(pv)))
    return [obj, pearls]

def hugh(b, colour, out, name):
    """Straight, brushed back from the brow and tied at the nape, the tail falling over the collar."""
    rng = np.random.RandomState(31)
    mat = texture(out, name, colour, seed=8, sheen=0.34)
    sc = Scalp(b)
    eye = b.L["eyes"]
    tie = sc.near(np.array([0.0, eye[1] + 0.22, eye[2] - 0.055]))[0] + np.array([0, 0.016, 0])
    s = Strips()
    s.cap(b, lambda p: 0.006 + 0.006 * paint.smooth(0.02, 0.09, p[2] - eye[2]), 0.3)
    def comb(p):
        front = paint.smooth(0.08, 0.02, p[1] - eye[1]) * paint.smooth(0.02, 0.07, p[2] - eye[2])
        back = norm(tie - p + np.array([0, 0.02, 0]))
        up = np.array([0.35 if p[0] > 0.01 else -0.35, 0.8, 0.45])
        return norm(back * (1 - front) + norm(up) * front)
    for count, width, high, length in ((70, 0.040, 0.010, 0.085), (60, 0.030, 0.016, 0.075)):
        for root in sc.sample(count, rng):
            near = min(1.0, np.linalg.norm(root - tie) / length)
            lift = lambda t, root=root, high=high: 0.004 + high * np.sin(np.pi * (0.12 + 0.7 * t)) * (1.0 + 0.5 * paint.smooth(0.06, 0.10, root[2] - eye[2]))
            pts, nr = sculpted(sc, root, length * max(0.4, near), 6, comb, lift, rng, gravity=0.04, wave=0.10)
            s.clump(pts, nr, width, 0.005, rng, taper=0.45)
    for k in range(18):         # the tail
        a = TAU * k / 18
        spread = np.array([np.cos(a) * 0.020, 0.010 * np.sin(a), 0.0])
        pts = np.array([tie + spread * np.sin(np.pi * (0.15 + 0.7 * t)) + np.array([0.008 * np.sin(k + t * 5), 0.028 * np.sin(np.pi * t * 0.7), -(0.13 + 0.035 * (k % 3) / 2) * t]) for t in np.linspace(0, 1, 8)])
        nr = np.array([norm(np.array([np.cos(a), 1.0, 0.1]))] * len(pts))
        s.clump(pts, nr, 0.022, 0.004, rng, taper=0.7)
    for side in (-1, 1):        # a loose lock at each temple
        start = sc.near(np.array([side * 0.045, eye[1] - 0.005, eye[2] + 0.07]))[0]
        for k in range(3):
            pts = np.array([sc.near(start + np.array([side * (0.030 * t + 0.003 * k), 0.045 * t, -0.085 * t ** 1.5]))[0] for t in np.linspace(0, 1, 8)])
            nr = np.array([sc.near(p)[1] for p in pts])
            s.clump(pts + nr * 0.009, nr, 0.014, 0.003, rng, taper=0.7)
    obj = s.object(f"{name}_hair", mat, head_weights)
    ring = [tie + np.array([np.cos(a) * 0.021, 0.004, np.sin(a) * 0.011]) for a in np.linspace(0, TAU, 17)]
    pv, pf = [], []
    ico = icosphere()
    for c in ring:
        base = len(pv)
        pv += [c + v * 0.0075 for v in ico[0]]
        pf += [[base + i for i in f] for f in ico[1]]
    ribbon = scene.material(f"{name}_ribbon_velvet", color=(0.05, 0.13, 0.35), rough=0.7)
    return [obj, scene.obj(f"{name}_ribbon", pv, pf, [[(0.5, 0.5)] * len(f) for f in pf], ribbon, head_weights(np.array(pv)))]

def folk(b, colour, out, name, style="short", beard=0.0):
    """Lighter hair for townsfolk: a textured cap, a few clumps, and a bun for women."""
    rng = np.random.RandomState(7)
    mat = texture(out, name, colour, seed=6, size=256, strands=90)
    sc = Scalp(b)
    eye = b.L["eyes"]
    crown = np.array([0.0, eye[1] + 0.13, eye[2] + 0.11])
    s = Strips()
    s.cap(b, lambda p: 0.004 if style in ("bun", "under") else 0.011 if style == "crown" else 0.008, 0.2, parted=style in ("bun", "under", "crown"))
    def comb(p):
        d = norm(p - crown)
        front = paint.smooth(0.08, 0.02, p[1] - eye[1]) * paint.smooth(0.02, 0.07, p[2] - eye[2])
        side = np.array([1.0 if p[0] > -0.02 else -1.0, 0.25, -0.25])
        return norm((d + np.array([0, 0.25, -0.5])) * (1 - front) + side * front)
    if style in ("short", "long"):
        length = 0.06 if style == "short" else 0.085
        for root in sc.sample(46 if style == "short" else 26 if beard else 76, rng):
            ht = lambda t: 0.004 + 0.008 * np.sin(np.pi * (0.15 + 0.7 * t))
            pts, nr = sculpted(sc, root, length * (0.8 + 0.4 * rng.rand()), 4, comb, ht, rng, gravity=0.3, wave=0.2)
            s.clump(pts, nr, 0.040 if style == "short" else 0.050, 0.005, rng, taper=0.7 if style == "short" else 0.55)
    beard_obj = []
    if beard:       # many narrow strands of its own paler-tipped hair, short and close on the cheeks
        mouth, chin = b.L["mouth"], b.L["chin"]
        ids = np.where(np.array([d in ("head", "jaw") for d in b.dom]))[0]
        P = b.v[ids]
        low = (P[:, 2] < mouth[2] - 0.010) & (P[:, 2] > chin[2] - 0.014) & (P[:, 1] < eye[1] + 0.068)
        side = np.abs(P[:, 0]) > 0.038
        cheeks = side & (P[:, 2] < mouth[2] + 0.030) & (P[:, 2] >= mouth[2] - 0.010) & (P[:, 1] < eye[1] + 0.090) & (P[:, 1] > eye[1] + 0.02)
        tache = (np.abs(P[:, 0]) < 0.027) & (P[:, 2] > mouth[2] + 0.008) & (P[:, 2] < mouth[2] + 0.018) & (P[:, 1] < mouth[1] + 0.022)
        bs = Strips()
        bmat = texture(out, f"{name}_beard", tuple(np.array(colour) * 1.5 + 0.02), seed=9, size=192, strands=110, sheen=0.12, tips=1.2)
        bs.whiskers(b, beard)
        for mask, count, ln, w, hang in ((low, 56, beard * 0.80, 0.019, 1.0), (tache, 24, 0.022, 0.008, 0.5)):
            pool = P[mask]
            if not len(pool):
                continue
            for root in pool[rng.choice(len(pool), count, replace=len(pool) < count)]:
                root = root + (rng.rand(3) - 0.5) * 0.006
                _, n, _ = sc.near(root)
                if mask is tache:
                    d = norm(np.array([np.sign(root[0] + 1e-4), -0.1, -0.55]))
                else:
                    d = norm(np.array([-root[0] * 2.0 + (rng.rand() - 0.5) * 0.7, -0.12, -1.0]))
                length_ = ln * (0.6 + 0.8 * rng.rand())
                stand = (0.004 + 0.006 * rng.rand()) * hang
                pts = np.array([root + n * (0.0012 + stand * np.sin(np.pi * min(t, 0.75))) + d * length_ * (t - 0.15) for t in np.linspace(0, 1, 3)])
                bs.add(pts, np.array([n] * 3), w, rng, twist=0.5, taper=0.55)
        beard_obj = [bs.object(f"{name}_beard", bmat, head_weights)]
    if style in ("bun", "crown"):
        centre = np.array([0.0, eye[1] + 0.10, eye[2] - 0.02])
        _, n, _ = sc.near(centre + [0, 0.12, -0.04])
        base = sc.near(centre + [0, 0.12, -0.04])[0]
        for k in range(2):
            path = [base + n * (0.012 + 0.012 * k) + np.array([np.cos(a), 0, np.sin(a)]) * (0.040 - 0.014 * k) for a in np.linspace(0, TAU, 20)]
            braid(s, path, base, 0.012, rng, 3)
    if style != "crown":
        hair_ = s.object(f"{name}_hair", mat, head_weights)
        return [hair_] + beard_obj if beard_obj else hair_
    # a plait laid round the head as a coronet, with pearls set along its front
    centre = np.array([0.0, eye[1] + 0.092, eye[2] + 0.015])
    def round_head(a, lift_):
        d = norm(np.array([np.sin(a) * 0.93, -np.cos(a) * 0.93, 0.80 - 0.42 * (1 - np.cos(a))]))
        hit = sc.bvh.ray_cast(Vector(centre + d * 0.3), Vector(-d), 0.3)
        return centre + d * ((0.3 - hit[3] if hit[0] is not None else 0.09) + lift_)
    braid(s, [round_head(a, 0.016) for a in np.linspace(0.0, TAU, 46)], centre, 0.0115, rng, 11)
    for side in (-1, 1):       # soft locks over the temples
        for k in range(7):
            pts = np.array([round_head(side * (0.25 + 1.45 * t), 0.012 - 0.006 * t) - [0, 0, (0.020 + 0.006 * k) * t ** 0.7] for t in np.linspace(0.02 + 0.05 * k, 1, 9)])
            s.clump(pts, np.array([sc.near(p)[1] for p in pts]), 0.024, 0.004, rng, taper=0.45)
    obj = s.object(f"{name}_hair", mat, head_weights)
    surface = s.surface()
    pv, pf = [], []
    ico = icosphere()
    for a in np.linspace(-1.9, 1.9, 34):
        c = round_head(a, 0.030)
        d = norm(c - centre)
        hit = surface.ray_cast(Vector(centre + d * 0.3), Vector(-d), 0.3)
        if hit[0] is not None:
            c = centre + d * (0.3 - hit[3] + 0.002)
        base = len(pv)
        pv += [c + v * 0.0042 for v in ico[0]]
        pf += [[base + i for i in f] for f in ico[1]]
    pearl = scene.material(f"{name}_pearl", color=(0.68, 0.63, 0.53), rough=0.3)
    return [obj, scene.obj(f"{name}_pearls", pv, pf, [[(0.5, 0.5)] * len(f) for f in pf], pearl, head_weights(np.array(pv)))]

def icosphere():
    t = (1 + 5 ** 0.5) / 2
    v = np.array([(-1, t, 0), (1, t, 0), (-1, -t, 0), (1, -t, 0), (0, -1, t), (0, 1, t), (0, -1, -t), (0, 1, -t),
                  (t, 0, -1), (t, 0, 1), (-t, 0, -1), (-t, 0, 1)], float)
    v /= np.linalg.norm(v[0])
    f = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8),
         (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]
    return v, f
