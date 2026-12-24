"""Heads of hair: a close dark shell, then layers of narrow locks combed over it, then loose hairs at the hairline."""
import numpy as np
from mathutils import Vector
import beard, cards, paint, scene
from body import BASE
from cards import FULL, SPLIT, AIRY, WISP, SHORT, Locks, Surface, linear, norm, path

TAU = 2 * np.pi
S = paint.smooth

def above(C, male, recede=0.0):
    """Height over the hairline, in metres, for points of the reference head. Below zero is bare skin."""
    x, y, z = np.abs(C[..., 0]), C[..., 1], C[..., 2]
    if male:
        side = np.interp(y, [-0.03, 0.035, 0.050, 0.060, 0.070, 0.094, 0.104, 0.125, 0.16, 0.24],
                            [0.072, 0.062, 0.034, -0.030, -0.026, 0.016, -0.040, -0.072, -0.094, -0.098])
        front = np.interp(x, [0.0, 0.020, 0.036, 0.050, 0.060, 0.070, 0.076], [0.067, 0.068, 0.070, 0.058, 0.030, 0.006, 0.0])
        front = front + recede * (0.012 + 0.020 * np.exp(-((x - 0.038) / 0.016) ** 2))
    else:
        side = np.interp(y, [-0.03, 0.035, 0.050, 0.060, 0.070, 0.094, 0.104, 0.125, 0.16, 0.24],
                            [0.072, 0.056, 0.024, -0.012, 0.000, 0.018, -0.030, -0.070, -0.092, -0.096])
        front = np.interp(x, [0.0, 0.012, 0.030, 0.046, 0.058, 0.068, 0.076], [0.069, 0.074, 0.071, 0.060, 0.038, 0.010, -0.008])
        front = front + recede * 0.010
    k = S(0.062, 0.030, y)
    return z - (side * (1 - k) + front * k)

def ear(C):
    x, y, z = np.abs(C[..., 0]), C[..., 1], C[..., 2]
    return (x > 0.066) & (np.abs(y - 0.084) < 0.021) & (z < 0.012) & (z > -0.052)

def scalp(C, male, recede=0.0):
    """0 to 1: how covered the skin is."""
    return S(-0.0015, 0.0045, above(C, male, recede)) * ~ear(C)

def tint(look):
    """A colour for each lock: the person's own, lighter or darker, some of them grey."""
    def bright(c):          # locks shade each other, so each is dyed lighter and greyer than the head should look
        c = linear(c) * 1.75
        return c + (c.mean() - c) * 0.30
    base, pale, share = bright(look["hair"]), linear(look.get("grey", (0.60, 0.585, 0.565))) * 1.25, look.get("greying", 0.0)
    warm = bright(look.get("sun", tuple(np.minimum(1, np.array(look["hair"]) * [1.35, 1.25, 1.12]))))
    def one(c, rng):
        # grey comes first at the temples and beside the chin
        early = min(1.0, share * 3) * np.exp(-((abs(c[0]) - 0.055) / 0.02) ** 2) * 0.25 + min(1.0, share * 3) * 0.25 * np.exp(-(((abs(c[0]) - 0.022) / 0.010) ** 2 + ((c[2] + 0.105) / 0.02) ** 2))
        g = np.clip(share + (early if share > 0.02 else 0) + min(0.13, share * 0.8) * rng.randn(), 0, 1)
        col = base + (warm - base) * rng.rand() ** 2 * 0.8
        col = col * (1 - g) + pale * g
        return col * np.clip(1 + 0.17 * (1 - 0.5 * g) * rng.randn(), 0.6, 1.5)
    return one

def shell(K, b, surf, male, recede, thick, colour, line=0.0):
    """The dark mass next to the skull, cut along the hairline."""
    C = surf.C
    up = above(C, male, recede) - line
    # single hairs lie over bare skin at the temples and the nape; a sheet there would read as a smudge
    y, z = C[:, 1], C[:, 2]
    up = up - 0.045 * S(0.028, 0.044, y) * S(0.082, 0.072, y) * S(0.058, 0.046, z) - 0.016 * S(-0.050, -0.066, z)
    up = np.where(ear(C), -0.02, up)
    index = {}
    def vertex(key, p, n, a):
        if key not in index:
            index[key] = len(K.v)
            K.v.append(p + n * (0.0007 + thick * S(0.0, 0.035, a)))
            K.n.append(n)
            K.c.append(colour)
        return index[key]
    for f, _ in BASE.faces["body"]:
        if b.dom[f[0]] not in ("head", "neck") or max(up[i] for i in f) <= 0:
            continue
        kept = []
        for k, i in enumerate(f):
            j = f[(k + 1) % len(f)]
            if up[i] > 0:
                kept.append((vertex(i, b.v[i], b.normals[i], up[i]), C[i], up[i]))
            if (up[i] > 0) != (up[j] > 0):
                a, c = max(up[i], -0.03), max(up[j], -0.03)
                t = a / (a - c)
                kept.append((vertex((min(i, j), max(i, j)), b.v[i] + (b.v[j] - b.v[i]) * t, b.normals[i] + (b.normals[j] - b.normals[i]) * t, 0.0),
                             C[i] + (C[j] - C[i]) * t, 0.0))
        if len(kept) < 3:
            continue
        K.f.append([k[0] for k in kept])
        # strands run back from the hairline; there the sheet frays
        K.uv.append([(0.030 + 0.066 * abs(((np.arctan2(c[0], 0.09 - c[1]) * 6.0) % 2.0) - 1.0), 0.72 - 0.60 * abs(((0.10 + a / 0.070) % 2.0) - 1.0)) for _, c, a in kept])

class Head:
    """What every style needs: the surface, the comb's bearings and the person's colours."""
    def __init__(self, b, look, seed):
        self.b, self.look = b, look
        self.male = b.male > 0.5
        self.surf = Surface(b)
        self.eye = b.L["eyes"]
        self.rng = np.random.RandomState(seed)
        self.recede = look.get("recede", 0.0)
        self.colour = tint(look)
        self.K = Locks()
        self.centre = self.eye + np.array([0.0, 0.090, 0.018])
    def shell(self, thick=0.006, line=0.004):
        mean = np.mean([self.colour(np.zeros(3), np.random.RandomState(k)) for k in range(40)], 0)
        shell(self.K, self.b, self.surf, self.male, self.recede, thick, mean * (0.55 + 0.25 * self.look.get('greying', 0.0)), line)
    def on(self, d, lift):
        d = norm(np.asarray(d, float))
        hit = self.surf.bvh.ray_cast(Vector(self.centre + d * 0.3), Vector(-d), 0.3)
        return self.centre + d * ((0.3 - hit[3] if hit[0] is not None else 0.085) + lift)
    def layer(self, n, where, goal, length, width, high, steps=5, wave=0.05, curl=0.1, kind=FULL + SPLIT, tone=1.0, start=None, turn=0.55, root=0.55,
              tip=1.12, taper=0.75, low=0.0034, flat=False, v_range=(1.0, 0.0), spread=0.55, falloff=0.35, stray=0.13):
        """n locks rooted where `where(C)` allows, each combed along goal(q, t) with q measured from between the eyes."""
        rng = self.rng
        P, N, C = self.surf.sample(n, where, rng)
        order = np.argsort(C[:, 2])
        hug = lambda q, t: 0.92 * S(-0.055, -0.015, q[2] - self.eye[2])
        for i in order:
            p, nn, c = P[i], N[i], C[i]
            ln = length(c) if callable(length) else length
            ln *= 0.82 + 0.36 * rng.rand()
            h = (high(c) if callable(high) else high) * (0.65 + 0.7 * rng.rand())
            tilt = np.clip(rng.randn(), -1.3, 1.3) * stray * (1.0 if self.male else 0.45)
            def g(q, t):            # no two locks run quite alike
                a = goal(q - self.eye, t)
                return a + np.cross(a, norm(q - self.centre)) * tilt
            first = g(p, 0.0) if start is None else start(c)
            hold = lambda t: low + h * np.sin(np.pi * min(1 - falloff * 0.8, 0.01 + 0.85 * t))
            pts, nr = path(self.surf, p, nn, norm(first) + nn * 0.25 + (rng.rand(3) - 0.5) * 0.18, g, ln, steps, hold, rng, turn=turn, wave=wave, curl=curl, cling=hug)
            if any(self.in_ear(q) for q in pts):
                continue
            nr = norm(np.asarray(nr) + (rng.rand(3) - 0.5) * 0.5)
            w = width * (0.75 + 0.5 * rng.rand())
            self.K.add(pts, nr, w, self.colour(c, rng) * tone, rng, kind=kind, bulge=w * 0.16, root=root, tip=tip, taper=taper, flat=flat, v_range=v_range, spread=spread)
    def in_ear(self, p):
        """Caught in the folds of the ear instead of passing over it."""
        q = np.abs(p - self.eye - np.array([0, 0.084, -0.022]))
        return abs(p[0]) > 0.060 and q[1] < 0.022 and q[2] < 0.030 and self.surf.near(p)[2] < 0.0065
    def baby(self, n, goal, length=0.018, tone=0.9, band=(0.0, 0.010)):
        """Fine short hairs that start on the bare side of the hairline and lie back over the edge."""
        edge = lambda C: (S(-0.005, 0.0005, above(C, self.male, self.recede)) * S(band[1], band[0] + 0.002, above(C, self.male, self.recede))
                          * (C[:, 1] < 0.066) * ~ear(C) * (0.22 + 0.78 * S(0.046, 0.058, C[:, 2])) * (1.0 if self.male else S(0.008, 0.020, np.abs(C[:, 0]))))
        self.layer(n, edge, goal, length, 0.0095, 0.0022, steps=2, kind=SHORT + WISP, tone=tone, root=0.85, tip=1.0, low=0.0005, flat=True, taper=0.35, curl=0.0, spread=0.2)
    def object(self, name, image, factors):
        return self.K.object(name, image, self.weights, factors=factors)
    def weights(self, V):
        return scene.rigid("head", len(V))

# --- how each style is combed (q from between the eyes; t along the lock) ------------------------------------------

def back_comb(part=0.0, back=0.75, tuck=0.25):
    """Off the brow, back over the skull, down behind the ears."""
    def goal(q, t):
        s = float(np.clip((q[0] - part) / 0.022, -1, 1))        # straight back along the middle, so no gap opens there
        top = S(0.030, 0.080, q[2])
        rear = S(0.115, 0.155, q[1])
        low = S(-0.020, -0.060, q[2])
        g = np.array([s * 0.70, back, -0.10]) * top + np.array([s * 0.06, 0.42 - 0.50 * low, -1.0]) * (1 - top)
        g = g * (1 - rear) + np.array([-q[0] * 3, 0.05, -1.0]) * rear
        return g + np.array([-s * tuck * low, 0, 0])
    return goal

def fringe_comb(part=0.02):
    """From the crown forward and to the side: a short crop."""
    def goal(q, t):
        s = 1.0 if q[0] > part else -1.0
        front = S(0.10, 0.04, q[1]) * S(0.02, 0.06, q[2])
        sides = S(0.045, 0.066, abs(q[0])) * S(0.085, 0.04, q[2])
        g = np.array([s * (0.35 + 6.0 * abs(q[0])), -0.75, 0.05 - 14.0 * max(0.0, abs(q[0]) - 0.02)]) * front + (1 - front) * np.array([q[0] * 6, (q[1] - 0.11) * 6, -0.55])
        return g * (1 - sides) + np.array([0.0, -0.05 + 0.35 * S(0.05, 0.09, q[1]), -1.0]) * sides
    return goal

def man(h, style, hat):
    capped = hat is not None
    lid = {"coif": 0.0, "hood": 0.012, "helmet": 0.0, "mitre": 0.004}.get(hat, 0.013)     # room between skull and hat
    high = lambda big: (lambda c: min(big, lid) if capped and c[2] > 0.02 else big)
    grown = lambda C: scalp(C, True, h.recede) * S(0.0, 0.006, above(C, True, h.recede))
    shown = (lambda C: grown(C) * (C[:, 2] < 0.075)) if capped else grown
    if style == "under" or hat in ("coif", "helmet"):
        h.shell(0.002 if hat in ("coif", "helmet", "mitre") else 0.005)
        if hat in ("coif", "helmet"):       # only the front shows under the cloth
            h.layer(40, lambda C: grown(C) * (C[:, 1] < 0.045), lambda q, t: np.array([np.sign(q[0]) * 0.8, -0.05, -0.55]), 0.026, 0.010, 0.0035, steps=3, wave=0.12)
            h.baby(40, lambda q, t: np.array([np.sign(q[0]) * 0.8, 0.2, -0.4]))
            return
        h.layer(120, lambda C: shown(C) * (C[:, 2] < 0.05), back_comb(back=0.5), 0.050, 0.011, high(0.008), steps=4, wave=0.10)
    elif style == "short":
        long_ = h.look.get("hair_length", 0.032)
        h.shell(0.0028)
        clear = lambda c: long_ * 1.15 * (1 - 0.55 * S(0.030, 0.015, abs(c[1] - 0.084)) * S(0.050, 0.025, c[2]) * S(-0.03, 0.0, c[2]))      # cut round the ear
        g = fringe_comb()
        h.layer(150, shown, g, clear, 0.018, high(0.0030), steps=2, tone=0.80, flat=True, root=0.8)
        h.layer(600, shown, g, clear, 0.0150, high(0.0040), steps=2, wave=0.05, curl=0.06, kind=AIRY + SPLIT, root=0.92, tip=1.0, taper=0.6, flat=True)
    else:
        long_ = h.look.get("hair_length", 0.110)
        w = h.look.get("wave", 0.12)
        more = h.look.get("thrift", 0.75) if capped else 1.0
        g = back_comb(h.look.get("part", 0.0), h.look.get("back", 0.75))
        ln = lambda c: long_ * (0.70 + 0.45 * S(0.02, 0.08, c[2]) + 0.15 * S(0.10, 0.05, c[1]))
        h.shell(0.003)
        h.layer(90, shown, g, ln, 0.024, high(0.006), steps=4, wave=w * 0.5, tone=0.75, flat=True)
        h.layer(int(230 * more), shown, g, ln, 0.0125, high(0.0095), steps=4, wave=w, curl=0.20, flat=True, tip=1.2)
        h.layer(int(80 * more), lambda C: shown(C) * (C[:, 2] > 0.0), g, ln, 0.0100, high(0.0115), steps=4, wave=w * 1.3, curl=0.35, tone=1.06, flat=True, tip=1.25)
        h.layer(64, lambda C: shown(C) * S(0.018, 0.010, np.abs(C[:, 0])) * (C[:, 1] < 0.10), g, ln, 0.0150, high(0.0080), steps=4, wave=w, curl=0.15, flat=True)
        h.layer(46, shown, g, ln, 0.011, high(0.015), steps=4, wave=w * 1.8, curl=0.5, kind=WISP + AIRY, flat=True, root=0.8)
    h.baby(60, lambda q, t: np.array([np.sign(q[0]) * 0.55, 0.8, 0.2]) if q[2] > 0.045 else np.array([0, 0.25, -1.0]))

def braid(K, h, line, centre, radius, turns, strands=3):
    """Three flat strands plaited along a line on the head."""
    line = np.asarray(line)
    m = len(line)
    T = np.array([norm(line[min(i + 1, m - 1)] - line[max(i - 1, 0)]) for i in range(m)])
    out = norm(line - centre)
    side = norm(np.cross(T, out))
    swell = 0.55 + 0.45 * np.sin(np.pi * np.linspace(0.05, 0.95, m)) ** 0.5
    for s in range(strands):
        t = np.linspace(0, turns * TAU, m) + s * TAU / strands
        off = side * (np.sin(t) * radius * swell)[:, None] + out * (np.sin(2 * t) * radius * 0.45)[:, None]
        nr = norm(off + out * radius * 1.2)
        # colour dips where a strand passes under
        K.add(line + off, nr, radius * 1.75, h.colour(np.zeros(3), h.rng), h.rng, kind=FULL, bulge=radius * 0.42, taper=0.0, root=0.9, tip=1.0, v_range=(0.95, 0.45), narrow=0.95)
        for i in range(m):
            f = 0.55 + 0.55 * S(-0.3, 1.0, np.sin(2 * t[i]))
            for q in range(3):
                K.c[-3 * m + 3 * i + q] = K.c[-3 * m + 3 * i + q] * f

def woman(h, style, hat):
    """Parted in the middle, drawn down over the temples and the tops of the ears to a knot at the nape."""
    capped = hat not in (None, "net")
    knot = h.on([0, 1.0, -0.46], 0.010)
    plaits = style == "plaits"
    ties = {s: h.on([s * 0.80, 0.62, -0.52], 0.010) for s in (-1.0, 1.0)}
    def goal(q, t):
        s = 1.0 if q[0] >= 0 else -1.0
        to = norm((ties[s] if plaits else knot) - h.eye - q + np.array([0, 0, 0.02]))
        front = S(0.075, 0.020, q[1])
        fall = np.array([s * 0.90, 0.62, -0.42])
        around = np.array([s * 0.05, 1.0, -0.28])
        g = fall * front + (1 - front) * (around * 0.6 + to * 0.6)
        return g
    grown = lambda C: scalp(C, False, h.recede) * (C[:, 2] > -0.05)
    parting = lambda c: min(0.052 if capped else 0.17, 0.045 + float(np.linalg.norm(c - np.array([0, 0.165, -0.045]))) * 0.95)
    lift = 0.006 if capped else 0.011
    h.shell(0.004 if capped else 0.007)
    wave = h.look.get("wave", 0.05)
    keep = (lambda C: grown(C) * (C[:, 1] < 0.09)) if capped else grown
    h.layer(60 if capped else 80, keep, goal, parting, 0.028, lift * 0.6, steps=4, stray=0.05, wave=wave * 0.5, curl=0, tone=0.66, flat=True, taper=0.45, v_range=(1.0, 0.25))
    h.layer(80 if capped else 150, keep, goal, parting, 0.0150, lift, steps=5, stray=0.06, wave=wave, curl=0.0, taper=0.5, v_range=(1.0, 0.2), root=0.55)
    # from the parting itself, over everything
    line = lambda C: grown(C) * S(0.008, 0.002, np.abs(C[:, 0])) * (C[:, 1] < 0.12)
    h.layer(36, line, goal, parting, 0.0160, lift * 1.3, steps=6, wave=wave, curl=0.0, taper=0.5, v_range=(1.0, 0.2), root=0.50)
    h.baby(70, lambda q, t: np.array([np.sign(q[0]) * 0.8, 0.35, -0.35]), length=0.022)
    if hat is not None:
        return
    if plaits:                  # a girl's two plaits, from behind the ears to the shoulders
        for s, tie in ties.items():
            line = [tie + np.array([s * (0.004 + 0.016 * np.sin(np.pi * t * 0.6)), 0.004 - 0.012 * t, 0.006 - 0.135 * t]) for t in np.linspace(0, 1, 26)]
            braid(h.K, h, line, h.centre - [0, 0, 0.10], 0.0115, 5)
            for k in range(9):  # the loose end below the ribbon
                a = TAU * k / 9
                out = np.array([np.cos(a), np.sin(a), 0.0])
                pts = np.array([line[-1] + out * (0.004 + 0.006 * t) + [0, 0, 0.004 - 0.034 * t] for t in np.linspace(0, 1, 4)])
                h.K.add(pts, np.array([out] * 4), 0.011, h.colour(np.zeros(3), h.rng), h.rng, kind=FULL + SPLIT, bulge=0.001, taper=0.6, root=0.7)
        return [tie + np.array([s * (0.004 + 0.016 * np.sin(np.pi * 0.6)), -0.008, -0.129]) for s, tie in ties.items()]
    if style in ("bun", "crown", "rolls"):
        for k, rad in enumerate((0.034, 0.017)):
            coil = [knot + np.array([np.cos(a) * rad * 1.15, 0.010 + 0.010 * k, np.sin(a) * rad * 0.85]) for a in np.linspace(0, TAU, 26)]
            braid(h.K, h, coil, knot - [0, 0.07, 0], 0.0115, 5 - 2 * k)
    if style == "rolls":        # a plait each side, from behind the ear round to the knot
        for s in (-1.0, 1.0):
            roll = [h.on([s * (1.0 - 0.85 * t ** 1.6), 0.10 + 0.90 * t, 0.16 - 0.66 * np.sin(np.pi * t * 0.62)], 0.018) for t in np.linspace(0, 1, 30)]
            braid(h.K, h, roll, h.centre, 0.0125, 7)
    if style == "crown":        # a plait laid round the head as a coronet
        ring = [h.on([np.sin(a) * 0.95, -np.cos(a) * 0.80 + 0.12, 0.90 - 0.30 * (1 - np.cos(a))], 0.015) for a in np.linspace(0, TAU, 56)]
        braid(h.K, h, ring, h.centre, 0.0125, 11)
    for s in (-1, 1):           # one loose tress before each ear
        for k in range(2):
            a = h.on([s * 1.0, -0.36 - 0.05 * k, 0.12], 0.006)
            pts = []
            for t in np.linspace(0, 1, 7):
                p = a + np.array([s * (0.002 + 0.004 * np.sin(5.5 * t + k)), 0.006 * np.sin(5.5 * t + 1.6 + k), -(0.085 - 0.018 * k) * t])
                _, n, d = h.surf.near(p)
                pts.append(p + n * max(0.0, 0.004 - d))
            nr = np.array([norm(np.array([s, -0.5, 0.0]))] * 7)
            h.K.add(np.array(pts), nr, 0.0065, h.colour(np.zeros(3), h.rng), h.rng, kind=SPLIT + AIRY, bulge=0.0008, taper=0.7)

def tied(h):
    """Brushed back from the brow and tied at the nape, the tail falling over the collar."""
    eye, surf = h.eye, h.surf
    tie = surf.near(eye + np.array([0.0, 0.20, -0.060]))[0] + np.array([0, 0.014, 0])
    def goal(q, t):
        to = norm(tie - eye - q)
        front = S(0.075, 0.015, q[1]) * S(0.03, 0.07, q[2])
        return to * (1 - front) + np.array([np.sign(q[0] - 0.012) * 0.45, 0.80, 0.22]) * front
    grown = lambda C: scalp(C, True, h.recede)
    ln = lambda c: float(np.clip(np.linalg.norm(c + eye - tie) * 1.05, 0.02, 0.17))
    h.shell(0.003)
    h.layer(110, grown, goal, ln, 0.024, 0.006, steps=5, wave=0.04, curl=0, tone=0.62, flat=True, taper=0.5, v_range=(1, 0.2))
    h.layer(190, grown, goal, ln, 0.0165, 0.012, steps=6, wave=0.06, curl=0.05, taper=0.5, v_range=(1, 0.15), root=0.5)
    h.layer(60, lambda C: grown(C) * (np.abs(C[:, 0]) > 0.052) * (C[:, 1] < 0.070), goal, ln, 0.010, 0.004, steps=6, wave=0.05, curl=0.0, taper=0.5, flat=True, root=0.7)
    h.layer(24, grown, goal, ln, 0.010, 0.017, steps=6, wave=0.2, curl=0.5, kind=WISP, flat=True, root=0.8)
    h.baby(70, lambda q, t: np.array([np.sign(q[0]) * 0.45, 0.85, 0.25]) if q[2] > 0.04 else np.array([0, 0.9, -0.35]))
    h.layer(26, lambda C: scalp(C, True) * (C[:, 1] > 0.10) * (C[:, 2] < -0.045), lambda q, t: np.array([q[0] * 2, 0.12, -1.0]), 0.045, 0.009, 0.004, steps=2, wave=0.25, kind=WISP + SHORT, flat=True, root=0.8)
    for k in range(26):
        a = TAU * k / 26
        spread = np.array([np.cos(a) * 0.016, 0.009 * np.sin(a), 0.0])
        pts = np.array([tie + spread * np.sin(np.pi * (0.2 + 0.7 * t)) * 1.1 + np.array([0.006 * np.sin(k + t * 5), 0.024 * np.sin(np.pi * t * 0.7), -(0.11 + 0.04 * h.rng.rand()) * t]) for t in np.linspace(0, 1, 7)])
        nr = np.array([norm(np.array([np.cos(a), 0.9 + np.sin(a) * 0.5, 0.1]))] * len(pts))
        h.K.add(pts, nr, 0.013, h.colour(np.zeros(3), h.rng), h.rng, kind=FULL + SPLIT, bulge=0.002, taper=0.7, root=0.6)
    return tie

def beads(name, points, size, colour, rough):
    v, f = [], []
    ico = icosphere()
    for c in points:
        n = len(v)
        v += [c + p * size for p in ico[0]]
        f += [[n + i for i in q] for q in ico[1]]
    mat = scene.material(name, color=colour, rough=rough)
    o = scene.obj(name, v, f, [[(0.5, 0.5)] * 3 for _ in f], mat, scene.rigid("head", len(v)))
    scene.colour(o, 1.0)        # joined with hair, which carries colours
    return o

def make(b, P, out, name, factors):
    """Hair, brows and beard. Returns (objects that ride on the head, objects that follow the expressions)."""
    look, style = P["look"], P.get("hair_style", P["hair"])
    hat = P.get("wear", {}).get("hat")
    h = Head(b, look, P.get("seed", 11))
    image = cards.sheet(out, name)
    extra = []
    tie = ribbons = None
    if style in ("tied",):
        tie = tied(h)
    elif h.male:
        man(h, style, hat)
    else:
        ribbons = woman(h, style, hat)
    hair = h.object(f"{name}_hair", image, factors)
    if ribbons:
        rings = [p + np.array([np.cos(a) * 0.0105, np.sin(a) * 0.0105, z]) for p in ribbons for z in (-0.004, 0.004) for a in np.linspace(0, TAU, 10)]
        extra.append(beads(f"{name}_ribbon_velvet", rings, 0.0050, look.get("ribbon", (0.45, 0.06, 0.05)), 0.7))
    if tie is not None:
        ring = [tie + np.array([np.cos(a) * 0.018, 0.004, np.sin(a) * 0.010]) for a in np.linspace(0, TAU, 16)]
        extra.append(beads(f"{name}_ribbon_velvet", ring, 0.0070, (0.05, 0.13, 0.35), 0.7))
    if style in ("rolls", "crown"):
        surface = h.K.surface()
        at = []
        for a in np.linspace(-1.75, 1.75, 38):
            d = norm(np.array([np.sin(a), -0.42 + 0.55 * (1 - np.cos(a)), np.cos(a)]))
            hit = surface.ray_cast(Vector(h.centre + d * 0.3), Vector(-d), 0.3)
            at.append(h.centre + d * ((0.3 - hit[3] if hit[0] is not None else 0.095) + 0.0022))
        at = np.array(at)
        at[1:-1] = (at[:-2] + at[2:] + 2 * at[1:-1]) / 4
        extra.append(beads(f"{name}_pearl", at, 0.0040, (0.66, 0.60, 0.50), 0.3))
    if P.get("net"):         # the caul is drawn over the finished hair
        import finery
        net, centre = P.pop("net")
        surface = h.K.surface()
        net = net.copy()
        for row in net:
            for i, p in enumerate(row):
                d = norm(p - centre)
                hit = surface.ray_cast(Vector(centre + d * 0.3), Vector(-d), 0.3)
                if hit[0] is not None:
                    row[i] = centre + d * (0.3 - hit[3] + 0.0012)
        # drawn even, then let down again until every cord lies on the hair and none runs under it
        lay = np.linalg.norm(net - centre, axis=2)
        smooth_ = lay.copy()
        for _ in range(2):
            smooth_[1:-1] = (smooth_[:-2] + smooth_[2:] + 2 * smooth_[1:-1]) / 4
            smooth_[:, :-1] = (np.roll(smooth_[:, :-1], 1, 1) + np.roll(smooth_[:, :-1], -1, 1) + 2 * smooth_[:, :-1]) / 4
            smooth_[:, -1] = smooth_[:, 0]
        lay = np.maximum(smooth_, lay)
        net = centre + norm(net - centre) * lay[..., None]
        for o in finery.pearl_net(name, net, centre, lambda V: scene.rigid("head", len(V))):
            scene.colour(o, 1.0)
            extra.append(o)
    if P.get("fur_locks"):
        fur, hold = P.pop("fur_locks")
        pale = float(np.clip((np.mean(fur.c) - 0.12) / 0.25, 0, 1))
        extra.append(fur.object(f"{name}_fur_hair", cards.pelt_sheet(out, name, pale), hold, factors=factors))
    if P.get("beard"):
        cut = beard.CUTS[P["beard"]]
        own = dict(look, **look.get("beard_look", {}))
        K = beard.grow(h.surf, cut, tint(own), np.random.RandomState(P.get("seed", 5)), own.get("greying", 0.0))
        jaw = lambda V: b_weights(b, V)
        extra.append(K.object(f"{name}_beard", image, jaw, factors=factors))
    return [hair] + extra, [brows(b, h.surf, look, image, name, factors)]

def b_weights(b, V):
    """A beard follows the jaw: weights from the skin it grows on, not from its own tips."""
    M = b.nearest_weights(V, lambda d: d in ("head", "jaw"))
    names = b.names
    jaw = M[:, names.index("jaw")]
    return {"jaw": jaw, "head": 1 - jaw}

BROW = {     # on the reference head: the line the hairs grow along, from the nose outward (x, z)
    "level": [(0.012, 0.0150), (0.028, 0.0195), (0.043, 0.0205), (0.055, 0.0155)],
    "heavy": [(0.009, 0.0130), (0.027, 0.0180), (0.044, 0.0195), (0.055, 0.0135)],
    "knit": [(0.009, 0.0115), (0.027, 0.0185), (0.044, 0.0205), (0.055, 0.0140)],
    "arched": [(0.013, 0.0155), (0.030, 0.0225), (0.043, 0.0240), (0.056, 0.0165)],
    "sloping": [(0.012, 0.0195), (0.028, 0.0200), (0.043, 0.0180), (0.056, 0.0115)],
}

def brow_line(shape, k):
    pts = np.array(BROW[shape])
    at = np.linspace(0, 1, len(pts))
    return np.array([np.interp(k, at, pts[:, 0]), np.interp(k, at, pts[:, 1])])

def brows(b, surf, look, image, name, factors):
    """Small tufts along the brow over the painted hairs; they move with the expressions."""
    spec = look["brow"]
    K, rng = Locks(), np.random.RandomState(4)
    one = tint(dict(look, **look.get("brow_look", {})))
    C = surf.C
    ids = np.array([i for i in BASE.group_verts("body") if b.dom[i] == "head" and C[i, 1] < 0.03 and abs(C[i, 2]) < 0.05])
    roots = []
    n = spec.get("tufts", 24)
    for s in (-1, 1):
        for i in range(n):
            k = (i + rng.rand()) / n
            x, z = brow_line(spec["shape"], k)
            z += (rng.rand() - 0.5) * spec["width"] * 0.9 * (1 - 0.5 * k)
            near = ids[np.argsort(np.hypot(C[ids, 0] - s * x, C[ids, 2] - z))[:4]]
            w = 1 / (np.hypot(C[near, 0] - s * x, C[near, 2] - z) + 1e-4)
            w /= w.sum()
            p = (b.v[near] * w[:, None]).sum(0)
            q, nn, _ = surf.near(p)
            if np.linalg.norm(q - p) > 0.004:      # no tuft on the lid below
                continue
            p = q
            x2, z2 = brow_line(spec["shape"], min(1.0, k + 0.06))
            along = norm(np.array([s * (x2 - x), 0.0, z2 - z + 0.0035 * max(0.0, 0.40 - k) * (3 if b.male > 0.5 else 1.5) + (rng.rand() - 0.5) * 0.001]))
            along = norm(along - nn * (along @ nn))
            ln = spec.get("length", 0.0095) * (0.8 + 0.5 * rng.rand())
            pts = np.array([p + nn * 0.0003, p + nn * 0.0009 + along * ln * 0.5, p + nn * 0.0002 + along * ln])
            K.add(pts, [nn] * 3, spec["width"] * 0.95, one(np.zeros(3), rng), rng, kind=SHORT, root=0.8, tip=1.0, flat=True, taper=0.35, spread=0.15, narrow=0.9)
            roots += [near[0]] * 6
    roots = np.array(roots)
    keys = lambda V: {k: d[roots] for k, d in b.keys.items()}
    return K.object(f"{name}_brow_hair", image, lambda V: scene.rigid("head", len(V)), keys=keys, factors=factors)

def icosphere():
    t = (1 + 5 ** 0.5) / 2
    v = np.array([(-1, t, 0), (1, t, 0), (-1, -t, 0), (1, -t, 0), (0, -1, t), (0, 1, t), (0, -1, -t), (0, 1, -t),
                  (t, 0, -1), (t, 0, 1), (-t, 0, -1), (-t, 0, 1)], float)
    v /= np.linalg.norm(v[0])
    f = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8),
         (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]
    return v, f
