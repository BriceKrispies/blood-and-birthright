"""Measurements and shared garment pieces fitted to one body."""
import numpy as np
import cloth, paint
from body import BASE, is_hand, is_torso, is_leg, is_arm

class Fit:
    def __init__(self, b):
        self.b = b
        B = b.bones
        self.hip = B["thigh_l"][0][2]
        self.sh = B["upperarm_l"][0][2]
        self.neck = B["neck"][0][2]
        self.knee = B["shin_l"][0][2]
        self.ankle = B["foot_l"][0][2]
        self.torso = b.bvh(lambda d: is_torso(d) or str(d).startswith("thigh"))
        self.shoulders = b.bvh(lambda d: is_torso(d) or str(d).startswith(("thigh", "upperarm")))
        self.legs = b.bvh(lambda d: is_leg(d) or d == "pelvis")
        self.leg = {s: b.bvh(lambda d, s=s: is_leg(d) and str(d).endswith("_" + s)) for s in "lr"}
        self.arms = {s: b.bvh(lambda d, s=s: (is_arm(d) or d == f"clavicle_{s}") and str(d).endswith("_" + s)) for s in "lr"}
        ids = BASE.group_verts("body")
        P = b.v[ids]
        core = np.array([is_torso(d) for d in b.dom[ids]])
        self._core = P[core]

    def axis(self, z):
        """Centre of the trunk at height z."""
        P = self._core
        band = P[(np.abs(P[:, 2] - z) < 0.04) & (np.abs(P[:, 0]) < 0.18)]
        y = (band[:, 1].min() + band[:, 1].max()) / 2 if len(band) else 0.0
        return np.array([0.0, y, z])

    def ring(self, bvh, z, theta, default=0.13):
        r = cloth.reach(bvh, self.axis(z), cloth.direction(theta))
        return default if r is None else r

    def torso_weights(self, V):
        return self.table(self.b.nearest_weights(V, lambda d: is_torso(d)))

    def table(self, M):
        return {n: M[:, i] for i, n in enumerate(self.b.names) if M[:, i].max() > 1e-3}

    def near_weights(self, pred):
        return lambda V: self.table(self.b.nearest_weights(V, pred))

    def skirt_weights(self, V, top, low, amount=0.85):
        """Hips at the top; each side follows its thigh lower down."""
        d = paint.smooth(top, low, V[:, 2])
        t = d * amount
        left = paint.smooth(-0.06, 0.06, V[:, 0])
        return {"pelvis": 1 - t, "thigh_l": t * left, "thigh_r": t * (1 - left)}

def keep_skin(b, fit, neckline=None):
    """Body faces that stay visible: head, neck, hands and wrists, plus anything inside `neckline`."""
    hands = {s: b.bones[f"hand_{s}"][0] for s in "lr"}
    def keep(f):
        d = b.dom[f[0]]
        P = b.v[f]
        c = P.mean(0)
        if d == "neck" and neckline is None and c[2] < fit.neck + 0.008 and (abs(c[0]) > 0.066 or c[1] > b.bones["neck"][0][1]):
            return False        # the slope of the shoulder lies under the collar
        if d in ("head", "jaw", "neck") or is_hand(d):
            return True
        # the throat below the collar's dip: without it the neckline shows slits into the body
        if c[2] > fit.neck - 0.055 and abs(c[0]) < 0.075 and (neckline is not None or c[1] < b.bones["neck"][0][1]) and not str(d).startswith(("upperarm", "clavicle_")):
            return True
        if neckline is None and abs(c[0]) < 0.06 and fit.neck - 0.075 < c[2] <= fit.neck - 0.055:
            return True
        if str(d).startswith("forearm"):
            return np.linalg.norm(c - hands[d[-1]]) < 0.075
        if neckline is not None:
            return neckline(c)
        return False
    return [(f, t) for f, t in BASE.faces["body"] if keep(f)]

def buckle(centre, side, up, w, h, t):
    """A rectangular frame as a tube."""
    pts = [(-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1)]
    path = np.array([centre + side * x * w / 2 + up * y * h / 2 for x, y in pts])
    return sweep(path, t, 6)

def sweep(path, radius, n=8, squash=1.0, ref=(0, -1, 0)):
    """A tube of given radius (number or per-point) along a path, as a grid."""
    path = np.asarray(path, float)
    r = np.broadcast_to(radius, (len(path),))
    T = cloth.norm(np.gradient(path, axis=0))
    ref = np.asarray(ref, float)
    th = np.linspace(0, 2 * np.pi, n + 1)
    out = []
    u = None
    for j, c in enumerate(path):
        base = ref if u is None else u
        u2 = base - T[j] * (base @ T[j])
        if np.linalg.norm(u2) < 0.2:
            u2 = np.cross(T[j], (1.0, 0.3, 0.2))
        u = cloth.norm(u2)
        v = np.cross(T[j], u)
        out.append([c + (u * np.cos(a) + v * np.sin(a) * squash) * r[j] for a in th])
    return np.array(out)

def shoulder_join(b, s, body, sleeve, roots=3):
    """Make sleeve and body meet on one plane through the shoulder; returns the ring where they meet.

    body: (n,3) points, sleeve: (rows,columns,3) grid whose first `roots` rows lie at the shoulder. Edited in place."""
    sgn = 1 if s == "l" else -1
    sho = b.bones[f"upperarm_{s}"][0]
    k_ = min(1.0, b.height / 1.70)
    n = cloth.norm(np.array([sgn, 0.0, 0.28]))
    c = sho - n * 0.006
    d = (body - c) @ n
    m = (d > 0) & (body[:, 2] > sho[2] - 0.11 * k_) & (sgn * body[:, 0] > 0.08 * k_)
    body[m] -= n * d[m][:, None]
    top = sleeve[:roots]
    d = (top - c) @ n
    ring = []
    for i in range(sleeve.shape[1]):
        out = np.nonzero(d[:, i] > 0)[0]
        j = int(out[0]) if len(out) else -1
        if j > 0:
            t = -d[j - 1, i] / (d[j, i] - d[j - 1, i])
            ring.append(top[j - 1, i] + (top[j, i] - top[j - 1, i]) * t)
        else:
            k = j if j == 0 else roots - 1
            ring.append(top[k, i] - n * d[k, i])
    top[d < 0] -= n * d[d < 0][:, None]
    ring = np.array(ring)
    return np.concatenate([ring, ring[1:2]])
