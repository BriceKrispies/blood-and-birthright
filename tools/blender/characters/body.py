"""The shaped body: coordinates, landmarks, weights, expressions."""
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import mh

BASE = mh.Base()

# Shape key name -> expression unit targets.
_X = "expression/units/caucasian/"
EXPRESSIONS = {
    "blink": {"eye-left-closure": 1.0, "eye-right-closure": 1.0},
    "brow_worry": {"eyebrows-left-inner-up": 1.0, "eyebrows-right-inner-up": 1.0,
                   "eyebrows-left-down": 0.25, "eyebrows-right-down": 0.25},
    "brow_down": {"eyebrows-left-down": 1.0, "eyebrows-right-down": 1.0},
    "smile": {"mouth-corner-puller": 0.8, "mouth-elevation": 0.3},
    "frown": {"mouth-depression": 0.9, "mouth-compression": 0.2},
    "lips_part": {"mouth-part-later": 0.6, "mouth-parling": 0.5},
    "mouth_oh": {"mouth-open": 0.5, "mouth-protusion": 0.6},
    "mouth_wide": {"mouth-open": 1.0},
}

# What the face does at rest.
REST = {"eye-left-closure": 0.10, "eye-right-closure": 0.10, "mouth-compression": 0.28, "mouth-parling": -0.5}

_canon = None
def canon():
    """Every base vertex on one reference head, measured from between its eyes. Zones of the face are drawn there once
    and carried to other heads vertex by vertex."""
    global _canon
    if _canon is None:
        r = Body(male=1.0, age=35, height=1.8, muscle=0.55, weight=0.5, ideal=0.5)
        _canon = r.v - r.L["eyes"]
    return _canon

class Body:
    def __init__(self, male, age, height, muscle=0.5, weight=0.5, ideal=0.5, details=None, expressions=None, mix=None, sculpt=(), lids=0.10, lopsided=0):
        v = BASE.verts.copy()
        mh.macro(v, male, age, muscle, weight, 0.5, ideal)
        mh.details(v, details or {})
        for unit, w in dict(REST, **{"eye-left-closure": lids, "eye-right-closure": lids}).items():
            mh.apply(v, _X + unit, w)
        ground = mh.joint(BASE, v, "joint-ground")
        body = BASE.group_verts("body")
        top = v[body, 2].max()
        self.scale = height / (top - ground[2])
        self.offset = np.array([0.0, 0.0, ground[2]])
        self.v = (v - self.offset) * self.scale
        self.height = height
        self.male = male
        raw = mh.skeleton(BASE, v)
        self.bones = {k: ((h - self.offset) * self.scale, (t - self.offset) * self.scale, p)
                      for k, (h, t, p) in raw.items()}
        r = self.bones["root"]
        self.bones["root"] = (np.zeros(3), np.array([0, 0, 0.15]), None)
        self.W = mh.weights(len(v))
        self.names = list(self.W)
        M = np.stack([self.W[n] for n in self.names], 1)
        self.dom = np.array(self.names)[M.argmax(1)]
        self._relax()
        if len(sculpt) or lopsided:
            self._sculpt(sculpt, lopsided)
        self.keys = {}
        for key, units in EXPRESSIONS.items():
            units = (mix or {}).get(key, units)
            d = np.zeros_like(self.v)
            for unit, w in units.items():
                i, off = mh.target(_X + unit)
                d[i] += off * w * self.scale
            gain = (expressions or {}).get(key, 0.97 - lids if key == "blink" else 1.0)
            self.keys[key] = d * gain
        self.normals = self._normals()
        self._landmarks()

    def _sculpt(self, sculpt, lopsided):
        """What the shape targets cannot say: a broken bridge, hollow temples. Each entry is (place on the reference
        head, reach, push, sides), sides being "both" (mirrored), "l", "r" or "mid". No face is the same on both sides."""
        ids = np.array([i for i in BASE.group_verts("body") if self.dom[i] in ("head", "jaw", "neck")])
        C = canon()[ids]
        rng = np.random.RandomState(lopsided)
        some = lambda k: (rng.rand() * 0.6 + 0.4) * k * (1 if rng.rand() < 0.5 else -1)
        own = [((0, -0.045, -0.035), (0.016, 0.02, 0.018), (some(0.0014), 0, 0), "mid"),
               ((0.024, -0.02, -0.076), (0.014, 0.02, 0.010), (0, 0, some(0.0011)), "l"),
               ((0.034, -0.02, 0.018), (0.022, 0.02, 0.009), (0, 0, some(0.0015)), "r"),
               ((0.055, 0.03, -0.075), (0.03, 0.04, 0.03), (some(0.0016), 0, 0), "l"),
               ((0.0, -0.02, -0.105), (0.03, 0.03, 0.02), (some(0.0014), 0, 0), "mid")] if lopsided else []
        move = np.zeros_like(C)
        for c, r, d, sides in list(sculpt) + own:
            for s in {"both": (1, -1), "l": (1,), "r": (-1,), "mid": (1,)}[sides]:
                q = (C - np.array(c) * [s, 1, 1]) / np.array(r)
                move += np.exp(-(q ** 2).sum(1))[:, None] * np.array(d) * [s, 1, 1]
        self.v[ids] += move
    def _relax(self):
        """Lower the arms to hang beside the body and bring the feet under the hips; this is the bind pose."""
        def chain(prefixes, s):
            return sum(self.W[n] for n in self.names if n.startswith(prefixes) and n.endswith("_" + s))
        for s, sign in (("l", 1.0), ("r", -1.0)):
            for root, prefixes, goal in (("upperarm_" + s, ("upperarm", "forearm", "hand", "thumb", "index", "middle", "ring", "little"), 13.0),
                                         ("thigh_" + s, ("thigh", "shin", "foot", "toe"), 2.5)):
                h = self.bones[root][0].copy()
                end = "hand_" + s if "arm" in root else "foot_" + s
                d = self.bones[end][0] - h
                now = np.arctan2(d[0] * sign, -d[2])
                turn = (now - np.radians(goal)) * sign
                w = np.clip(chain(prefixes, s), 0, 1)
                def rot(p, w):
                    a = turn * w
                    q = p - h
                    out = q.copy()
                    out[..., 0] = q[..., 0] * np.cos(a) + q[..., 2] * np.sin(a)
                    out[..., 2] = -q[..., 0] * np.sin(a) + q[..., 2] * np.cos(a)
                    return out + h
                self.v = rot(self.v, w)
                for n, (bh, bt, p) in list(self.bones.items()):
                    if n.startswith(prefixes) and n.endswith("_" + s):
                        one = np.array(1.0)
                        self.bones[n] = (rot(bh, one), rot(bt, one), p)
        # straighten the elbows so the hands rest by the thighs, a little forward
        for s in "lr":
            h = self.bones["forearm_" + s][0].copy()
            d = self.bones["hand_" + s][0] - h
            turn = np.arctan2(-d[1], -d[2]) - np.radians(14.0)
            prefixes = ("forearm", "hand", "thumb", "index", "middle", "ring", "little")
            w = np.clip(sum(self.W[n] for n in self.names if n.startswith(prefixes) and n.endswith("_" + s)), 0, 1)
            def bend(p, w, h=h, turn=turn):
                a = turn * w
                q = p - h
                out = q.copy()
                out[..., 1] = q[..., 1] * np.cos(a) - q[..., 2] * np.sin(a)
                out[..., 2] = q[..., 1] * np.sin(a) + q[..., 2] * np.cos(a)
                return out + h
            self.v = bend(self.v, w)
            for n, (bh, bt, p) in list(self.bones.items()):
                if n.startswith(prefixes) and n.endswith("_" + s):
                    one = np.array(1.0)
                    self.bones[n] = (bend(bh, one), bend(bt, one), p)
        # feet back on the floor
        ids = BASE.group_verts("body")
        low = self.v[ids, 2].min()
        for n, (bh, bt, p) in list(self.bones.items()):
            if n != "root":
                self.bones[n] = (bh - [0, 0, low], bt - [0, 0, low], p)
        self.v = self.v - [0, 0, low]

    def _normals(self):
        n = np.zeros_like(self.v)
        for f, _ in BASE.faces["body"]:
            p = self.v[f]
            fn = np.cross(p[2] - p[0], p[3 % len(f)] - p[1]) if len(f) == 4 else np.cross(p[1] - p[0], p[2] - p[0])
            n[f] += fn
        return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)

    def _landmarks(self):
        J = lambda name: (mh.joint(BASE, self.v, name))
        v = self.v
        L = {}
        L["eye_l"], L["eye_r"] = J("joint-l-eye"), J("joint-r-eye")
        eye = (L["eye_l"] + L["eye_r"]) / 2
        L["eyes"] = eye
        ids = np.array(BASE.group_verts("body"))
        P = v[ids]
        near = (np.abs(P[:, 0]) < 0.004) & (P[:, 2] < eye[2]) & (P[:, 2] > eye[2] - 0.075) & (P[:, 1] < eye[1] + 0.02)
        L["nose"] = P[near][P[near][:, 1].argmin()]
        L["mouth"] = J("joint-mouth") * 1.0
        from skin import mask
        fm = [(i, t) for f, tc in BASE.faces["body"] for i, t in zip(f, tc)]
        ii = np.array([i for i, _ in fm])
        lm = mask("lips", BASE.uv[[t for _, t in fm]])
        L["mouth"] = self.v[ii[lm > 0.5]].mean(0)
        self.lips = np.zeros(len(v))
        self.lips[ii] = np.maximum(self.lips[ii], lm)
        L["mouth"][1] = self.v[ii[lm > 0.5]][:, 1].min()
        L["mouth"][0] = 0.0
        chin = (np.abs(P[:, 0]) < 0.004) & (P[:, 2] < L["mouth"][2] - 0.022) & (P[:, 2] > L["mouth"][2] - 0.065) & (P[:, 1] < eye[1] + 0.05)
        L["chin"] = P[chin][P[chin][:, 1].argmin()]
        L["top"] = P[P[:, 2].argmax()]
        self.L = L

    # --- geometry helpers ---
    def bvh(self, pred):
        """A ray-castable tree of the body faces whose first vertex's main bone satisfies pred."""
        faces = [f for f, _ in BASE.faces["body"] if pred(self.dom[f[0]])]
        used = sorted({i for f in faces for i in f})
        re = {i: k for k, i in enumerate(used)}
        return BVHTree.FromPolygons([Vector(self.v[i]) for i in used], [[re[i] for i in f] for f in faces])

    def nearest_weights(self, pts, pred=None):
        """Skin weights for arbitrary points, taken from the closest body vertices and blended."""
        from mathutils.kdtree import KDTree
        ids = [i for i in BASE.group_verts("body") if pred is None or pred(self.dom[i])]
        kd = KDTree(len(ids))
        for k, i in enumerate(ids):
            kd.insert(Vector(self.v[i]), k)
        kd.balance()
        M = np.stack([self.W[n] for n in self.names], 1)
        out = np.zeros((len(pts), len(self.names)))
        for a, p in enumerate(pts):
            near = kd.find_n(Vector(p), 8)
            tw = 0
            for _, k, d in near:
                w = 1.0 / (d * d + 4e-4)
                out[a] += M[ids[k]] * w
                tw += w
            out[a] /= tw
        return out

HANDS = ("hand", "thumb", "index", "middle", "ring", "little")
def is_hand(b):
    return str(b).startswith(HANDS)
def is_arm(b):
    return str(b).startswith(("upperarm", "forearm")) or is_hand(b)
def is_leg(b):
    return str(b).startswith(("thigh", "shin", "foot", "toe"))
def is_torso(b):
    return str(b).startswith(("pelvis", "spine", "chest", "clavicle", "neck", "root"))
def is_head(b):
    return str(b) in ("head", "jaw", "neck")
