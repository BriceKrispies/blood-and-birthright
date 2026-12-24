"""Loads the CC0 MakeHuman/MPFB2 base body, shape targets, rig and skin weights.

Everything is returned in Blender space: metres, Z up, the person facing -Y, their left toward +X.
"""
import gzip, json, os
import numpy as np

HUMAN = os.environ.get("BB_HUMAN", "/opt/bb-human")

def _conv(a):
    """MakeHuman (decimetres, Y up, facing +Z) to Blender."""
    a = np.asarray(a, dtype=np.float64)
    return np.stack([a[..., 0], -a[..., 2], a[..., 1]], axis=-1) * 0.1

class Base:
    def __init__(self):
        v, vt, faces, g = [], [], {}, None
        with open(os.path.join(HUMAN, "3dobjs/base.obj")) as fh:
            for line in fh:
                s = line.split()
                if not s:
                    continue
                if s[0] == "v":
                    v.append([float(x) for x in s[1:4]])
                elif s[0] == "vt":
                    vt.append([float(x) for x in s[1:3]])
                elif s[0] == "g":
                    g = s[1]
                elif s[0] == "f":
                    c = [p.split("/") for p in s[1:]]
                    faces.setdefault(g, []).append(([int(p[0]) - 1 for p in c], [int(p[1]) - 1 for p in c]))
        self.verts = _conv(v)
        self.uv = np.array(vt)
        self.faces = faces

    def group_verts(self, name):
        return sorted({i for f, _ in self.faces[name] for i in f})

_cache = {}
def target(path):
    """A .target file as (indices, offsets in Blender space). `path` is relative to targets/, no extension."""
    if path not in _cache:
        p = os.path.join(HUMAN, "targets", path + ".target")
        op = open
        if not os.path.exists(p):
            p, op = p + ".gz", gzip.open
        idx, d = [], []
        with op(p, "rt") as fh:
            for line in fh:
                s = line.split()
                if len(s) == 4 and not line.startswith("#"):
                    idx.append(int(s[0]))
                    d.append([float(s[1]), float(s[2]), float(s[3])])
        _cache[path] = (np.array(idx, dtype=np.int64), _conv(d) if d else np.zeros((0, 3)))
    return _cache[path]

def apply(verts, path, w):
    i, d = target(path)
    if w and len(i):
        verts[i] += d * w

def _split(v, lo, mid, hi):
    """Three-way macro blend for a 0..1 slider."""
    if v < 0.5:
        return {lo: (0.5 - v) * 2, mid: 1 - (0.5 - v) * 2}
    return {mid: 1 - (v - 0.5) * 2, hi: (v - 0.5) * 2}

def macro(verts, male, age, muscle=0.5, weight=0.5, height=0.5, ideal=0.0, race="caucasian"):
    """age in years: 1 baby, 10 child, 25 young, 90 old."""
    if age < 10:
        a = max(0.0, (age - 1) / 9.0)
        ages = {"baby": 1 - a, "child": a}
    elif age < 25:
        a = (age - 10) / 15.0
        ages = {"child": 1 - a, "young": a}
    else:
        a = min(1.0, (age - 25) / 65.0)
        ages = {"young": 1 - a, "old": a}
    genders = {"male": male, "female": 1 - male}
    mus = _split(muscle, "minmuscle", "averagemuscle", "maxmuscle")
    wgt = _split(weight, "minweight", "averageweight", "maxweight")
    hs = {"maxheight": max(0, height - 0.5) * 2, "minheight": max(0, 0.5 - height) * 2}
    m = "macrodetails/"
    for g, gw in genders.items():
        for a, aw in ages.items():
            if gw * aw == 0:
                continue
            apply(verts, f"{m}{race}-{g}-{a}", gw * aw)
            for mn, mw in mus.items():
                for wn, ww in wgt.items():
                    k = gw * aw * mw * ww
                    if k == 0:
                        continue
                    stem = f"{m}universal-{g}-{a}-{mn}-{wn}"
                    if os.path.exists(os.path.join(HUMAN, "targets", stem + ".target.gz")):
                        apply(verts, stem, k)
                    for hn, hw in hs.items():
                        if hw:
                            apply(verts, f"{m}height/{g}-{a}-{mn}-{wn}-{hn}", k * hw)
                    if ideal:
                        p = f"{m}proportions/{g}-{a}-{mn}-{wn}-idealproportions"
                        if os.path.exists(os.path.join(HUMAN, "targets", p + ".target.gz")):
                            apply(verts, p, k * ideal)

def details(verts, spec):
    """spec: {"nose/nose-hump-incr": 0.5, ...}. A name with `*-` is applied to both sides."""
    for name, w in spec.items():
        if "/*-" in name:
            for side in ("l", "r"):
                apply(verts, name.replace("*", side), w)
        else:
            apply(verts, name, w)

def joint(base, verts, name):
    return verts[base.group_verts(name)].mean(axis=0)

# Contract bone name -> (game_engine rig bone, parent)
BONES = [("root", "Root", None), ("pelvis", "pelvis", "root"), ("spine1", "spine_01", "pelvis"),
         ("spine2", "spine_02", "spine1"), ("chest", "spine_03", "spine2"), ("neck", "neck_01", "chest"),
         ("head", "head", "neck")]
for _s in ("l", "r"):
    BONES += [(f"clavicle_{_s}", f"clavicle_{_s}", "chest"), (f"upperarm_{_s}", f"upperarm_{_s}", f"clavicle_{_s}"),
              (f"forearm_{_s}", f"lowerarm_{_s}", f"upperarm_{_s}"), (f"hand_{_s}", f"hand_{_s}", f"forearm_{_s}"),
              (f"thigh_{_s}", f"thigh_{_s}", "pelvis"), (f"shin_{_s}", f"calf_{_s}", f"thigh_{_s}"),
              (f"foot_{_s}", f"foot_{_s}", f"shin_{_s}"), (f"toe_{_s}", f"ball_{_s}", f"foot_{_s}")]
    for _f, _g in (("thumb", "thumb"), ("index", "index"), ("middle", "middle"), ("ring", "ring"), ("little", "pinky")):
        for _i in (1, 2, 3):
            BONES.append((f"{_f}{_i}_{_s}", f"{_g}_0{_i}_{_s}", f"hand_{_s}" if _i == 1 else f"{_f}{_i-1}_{_s}"))

def skeleton(base, verts):
    """{name: (head, tail, parent)} fitted to the shaped body, plus jaw and eyes."""
    rig = json.load(open(os.path.join(HUMAN, "rigs/standard/rig.game_engine.json")))
    rig = rig.get("bones", rig)
    def pos(end):
        if end["strategy"] == "CUBE":
            return joint(base, verts, end["cube_name"])
        if end["strategy"] == "VERTEX":
            return verts[end["vertex_index"]].copy()
        if end["strategy"] == "MEAN":
            return verts[end["vertex_indices"]].mean(axis=0)
        return _conv(end["default_position"])
    out = {}
    for name, src, parent in BONES:
        h, t = pos(rig[src]["head"]), pos(rig[src]["tail"])
        if name == "root":
            h, t = np.zeros(3), np.array([0, 0.0, 0.15])
        out[name] = (h, t, parent)
    hh = out["head"][0]
    jaw = joint(base, verts, "joint-jaw")
    mouth = joint(base, verts, "joint-mouth")
    out["jaw"] = (jaw, mouth, "head")
    for s in ("l", "r"):
        e = joint(base, verts, f"joint-{s}-eye")
        out[f"eye_{s}"] = (e, e + np.array([0, -0.03, 0]), "head")
    return out

def weights(n_verts):
    """{contract bone: dense weight array} over all base vertices."""
    src = json.load(open(os.path.join(HUMAN, "rigs/standard/weights.game_engine.json")))["weights"]
    dflt = json.load(open(os.path.join(HUMAN, "rigs/standard/weights.default.json")))["weights"]
    out = {}
    for name, g, _ in BONES:
        a = np.zeros(n_verts)
        for i, w in src.get(g, []):
            a[i] = w
        out[name] = a
    # Jaw and tongue movement, taken out of the head's share.
    jaw = np.zeros(n_verts)
    for b in dflt:
        if b == "jaw" or b.startswith("tongue") or b in ("oris01", "oris05", "oris06", "oris06.L", "oris06.R", "oris07.L", "oris07.R"):
            for i, w in dflt[b]:
                jaw[i] += w
    jaw = np.minimum(jaw, out["head"])
    out["jaw"] = jaw
    out["head"] = out["head"] - jaw
    for s, S in (("l", "L"), ("r", "R")):
        out[f"eye_{s}"] = np.zeros(n_verts)
    return out
