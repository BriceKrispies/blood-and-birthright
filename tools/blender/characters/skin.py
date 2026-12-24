"""Head, hands, eyes, teeth and lashes: the parts of the MakeHuman body that show, with painted textures."""
import os
import numpy as np
from PIL import Image
from mathutils import Vector
import bpy
import mh, paint, scene
from body import BASE, is_hand

_masks = {}
def mask(name, uv):
    if name not in _masks:
        _masks[name] = np.asarray(Image.open(os.path.join(mh.HUMAN, "textures", f"mpfb_{name}.jpg")).convert("L"), np.float32) / 255
    m = _masks[name]
    h, w = m.shape
    x = np.clip((uv[:, 0] * w).astype(int), 0, w - 1)
    y = np.clip(((1 - uv[:, 1]) * h).astype(int), 0, h - 1)
    return m[y, x]

def islands(faces_uv):
    """Group faces that share UV indices."""
    parent = list(range(len(faces_uv)))
    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a
    owner = {}
    for k, f in enumerate(faces_uv):
        for u in f:
            if u in owner:
                parent[find(k)] = find(owner[u])
            else:
                owner[u] = k
    out = {}
    for k in range(len(faces_uv)):
        out.setdefault(find(k), []).append(k)
    return list(out.values())

def pack(corner_uv, groups, scales, pad=0.004):
    """Shelf-pack UV islands, each enlarged by its scale, into the unit square."""
    boxes = []
    for g, s in zip(groups, scales):
        p = np.concatenate([corner_uv[k] for k in g]) * s
        boxes.append((p.min(0), p.max(0) - p.min(0)))
    order = sorted(range(len(groups)), key=lambda i: -boxes[i][1][1])
    lo, hi = 0.05, 20.0
    best = None
    for _ in range(30):
        f = (lo + hi) / 2
        x = y = row = 0.0
        place = {}
        ok = True
        for i in order:
            w, h = boxes[i][1] * f + pad
            if w > 1:
                ok = False
                break
            if x + w > 1:
                y += row
                x = row = 0.0
            place[i] = (x, y)
            x += w
            row = max(row, h)
        if ok and y + row <= 1:
            lo, best = f, (f, place)
        else:
            hi = f
    f, place = best
    out = [None] * len(corner_uv)
    for i, (g, s) in enumerate(zip(groups, scales)):
        for k in g:
            out[k] = (corner_uv[k] * s - boxes[i][0]) * f + np.array(place[i]) + pad / 2
    return out

def visible_skin(body, keep):
    """Faces of the body for which keep(vertex indices) is true."""
    return [(f, t) for f, t in BASE.faces["body"] if keep(f)]

class Skin:
    """Builds the skin object. `look` is the person's colouring."""
    def __init__(self, body, faces, look, out, name, size=2048):
        self.b = body
        used = sorted({i for f, _ in faces for i in f})
        re = {i: k for k, i in enumerate(used)}
        self.used = np.array(used)
        verts = body.v[used]
        floc = [[re[i] for i in f] for f, _ in faces]
        ouv = [BASE.uv[t] for _, t in faces]
        groups = islands([t for _, t in faces])
        scales = []
        for g in groups:
            d = body.dom[faces[g[0]][0][0]]
            scales.append(1.0 if is_hand(d) else 1.7)
        nuv = pack(ouv, groups, scales)
        col, nrm, orm = self.paint(verts, floc, ouv, nuv, faces, look, size)
        half = lambda a: np.asarray(Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8)).resize((size // 2, size // 2), Image.LANCZOS), np.float32) / 255
        cp = paint.save(f"{out}/{name}_skin.jpg", col, 86)
        np_ = paint.save(f"{out}/{name}_skin_n.jpg", half(nrm), 80)
        op = paint.save(f"{out}/{name}_skin_orm.jpg", half(orm), 82)
        mat = scene.material(f"{name}_skin", image=cp, normal=np_, orm=op, rough=1.0, metal=1.0)
        W = {n: body.W[n][used] for n in body.names}
        # head and neck keep every face for the expressions; hands can lose some
        hand = [k for k, (f, _) in enumerate(faces) if is_hand(body.dom[f[0]]) or str(body.dom[f[0]]).startswith("forearm")]
        parts = [([k for k in range(len(faces)) if k not in set(hand)], True), (hand, False)]
        self.objs = []
        for chosen, keyed in parts:
            if not chosen:
                continue
            mine = sorted({i for k in chosen for i in floc[k]})
            re2 = {i: n for n, i in enumerate(mine)}
            src = used_arr = self.used[mine]
            keys = {k: d[src] for k, d in body.keys.items()} if keyed else None
            weights = scene.top4({n: body.W[n][src] for n in body.names})
            o = scene.obj(f"{name}_skin_{len(self.objs)}", verts[mine], [[re2[i] for i in floc[k]] for k in chosen],
                          [nuv[k] for k in chosen], mat, weights, keys=keys)
            if not keyed:
                m = o.modifiers.new("less", "DECIMATE")
                m.ratio = look.get("hand_detail", 0.55)
                bpy.context.view_layer.objects.active = o
                bpy.ops.object.modifier_apply(modifier=m.name)
            self.objs.append(o)

    def paint(self, verts, floc, ouv, nuv, faces, look, size):
        b = self.b
        L = b.L
        tris, attrs = [], []
        vn = b.normals[self.used]
        for f, uo, un in zip(floc, ouv, nuv):
            for i in range(1, len(f) - 1):
                c = [0, i, i + 1]
                tris.append([un[j] for j in c])
                attrs.append([np.concatenate([verts[f[j]], vn[f[j]], uo[j]]) for j in c])
        A, cov = paint.raster(np.array(tris), np.array(attrs), size)
        P = A[cov][:, :3].astype(np.float64)
        N = A[cov][:, 3:6]
        U = A[cov][:, 6:8]
        n = len(P)
        # drawn toward grey: under the warm lamps a full-coloured skin turns brick red
        base = np.array(look["skin"], np.float32)
        lum = float(base @ np.array((0.30, 0.59, 0.11), np.float32))
        col = np.tile((lum + (base - lum) * 0.62) * np.array((0.965, 1.0, 1.02), np.float32), (n, 1)).astype(np.float32)
        def blob(c, r):
            return np.exp(-(((P - c) / np.asarray(r)) ** 2).sum(1))
        def tint(rgb, w):
            nonlocal col
            col = paint.mix(col, rgb, w)
        eye, nose, mouth, chin = L["eyes"], L["nose"], L["mouth"], L["chin"]
        # mottling, warm and cool
        m1 = paint.noise3(P, 90, 1) - 0.5
        m2 = paint.noise3(P, 260, 2) - 0.5
        m3 = paint.noise3(P, 800, 3) - 0.5
        col *= (1 + m1 * 0.09 + m2 * 0.06 + m3 * 0.07)[:, None]
        col[:, 0] *= 1 + (paint.noise3(P, 130, 4) - 0.5) * 0.07
        red = look.get("red", (0.57, 0.37, 0.33))
        tint(red, blob(nose + [0, 0.006, 0], 0.014) * 0.20)
        for s in (-1, 1):
            tint(red, blob(np.array([s * 0.047, nose[1] + 0.035, nose[2] + 0.006]), (0.024, 0.03, 0.018)) * look.get("cheek", 0.3) * 0.75)
            tint((0.55, 0.36, 0.34), blob(np.array([s * 0.032, eye[1] - 0.012, eye[2] - 0.016]), (0.016, 0.02, 0.006)) * 0.22)
            tint(look.get("lid", (0.52, 0.31, 0.28)), blob(np.array([s * 0.032, eye[1] - 0.012, eye[2] + 0.010]), (0.017, 0.02, 0.007)) * 0.35)
        tint(red, mask("ears", U) * 0.18)
        hand = np.zeros(n)
        for s in ("l", "r"):
            for f in ("index", "middle", "ring", "little", "thumb"):
                for k in (2, 3):
                    j = b.bones[f"{f}{k}_{s}"][0]
                    tint(red, blob(j, 0.009) * 0.3)
                tip = b.bones[f"{f}3_{s}"][1]
                tint(red, blob(tip, 0.012) * 0.2)
        nails = mask("fingernails", U)
        tint((0.72, 0.47, 0.43), nails * 0.7)
        sun = look.get("weather", 0.0)
        if sun:     # years out of doors: brown where the light falls, blotched, pale in the folds
            high = np.clip(blob(np.array([0, eye[1], eye[2] + 0.055]), (0.06, 0.05, 0.035)) + blob(nose + [0, 0.012, 0.006], (0.022, 0.03, 0.022))
                           + sum(blob(np.array([s * 0.048, eye[1] + 0.02, eye[2] - 0.022]), (0.025, 0.035, 0.016)) for s in (-1, 1)), 0, 1)
            tint((0.46, 0.29, 0.19), high * sun * (0.30 + 0.35 * paint.noise3(P, 110, 61)))
            spots = paint.smooth(0.70, 0.82, paint.noise3(P, 230, 62)) * paint.smooth(eye[2] - 0.04, eye[2] + 0.02, P[:, 2])
            tint((0.36, 0.22, 0.15), spots * sun * 0.45)
            col *= (1 + (paint.noise3(P, 420, 63) - 0.5) * 0.22 * sun)[:, None]
            for s in (-1, 1):      # hollows under the cheekbone and round the eye
                col *= (1 - 0.13 * sun * blob(np.array([s * 0.050, eye[1] + 0.028, mouth[2] + 0.012]), (0.016, 0.03, 0.020)))[:, None]
                col *= (1 - 0.14 * sun * blob(np.array([s * 0.033, eye[1] - 0.008, eye[2] - 0.017]), (0.015, 0.018, 0.005)))[:, None]
        # stubble
        st = look.get("stubble", 0.0)
        if st:
            region = (paint.smooth(mouth[2] + 0.02, mouth[2] - 0.005, P[:, 2]) * paint.smooth(chin[2] - 0.06, chin[2] - 0.02, P[:, 2])
                      * paint.smooth(eye[1] + 0.085, eye[1] + 0.05, P[:, 1]))
            tache = blob(np.array([0, mouth[1] + 0.004, mouth[2] + 0.012]), (0.024, 0.02, 0.006))
            jaw = 0.0
            for s in (-1, 1):
                jaw = jaw + blob(np.array([s * 0.062, eye[1] + 0.06, mouth[2] - 0.004]), (0.018, 0.03, 0.03))
            region = np.clip(region + tache + jaw * 0.6, 0, 1) * (1 - mask("lips", U))
            grey = np.array(look["hair"]).mean() > 0.25
            tint((0.50, 0.47, 0.44) if grey else (0.30, 0.25, 0.23), region * st * 0.55)
            dots = paint.smooth(0.55, 0.8, paint.noise3(P, 1500, 11))
            tint((0.66, 0.63, 0.59) if grey else (0.14, 0.10, 0.08), region * dots * st)
        # lips
        lips = mask("lips", U)
        lc = np.array(look.get("lips", (0.60, 0.33, 0.30)))
        tint(lc, lips * 0.82)
        col *= (1 + lips * (paint.noise3(P * [3, 1, 0.4], 420, 12) - 0.5) * 0.25)[:, None]
        line = paint.smooth(0.0016, 0.0003, np.abs(P[:, 2] - mouth[2] + 0.001)) * lips
        tint((0.36, 0.14, 0.12), line * 0.55)
        inside = mask("inside-mouth", U) * paint.smooth(0.008, 0.013, P[:, 1] - mouth[1])
        tint((0.30, 0.10, 0.09), inside)
        fr = look.get("freckles", 0.0)
        if fr:
            region = np.clip(blob(nose + [0, 0.02, 0.02], (0.02, 0.05, 0.015)) * 1.4 + sum(
                blob(np.array([s * 0.043, nose[1] + 0.035, nose[2] + 0.018]), (0.03, 0.04, 0.022)) for s in (-1, 1))
                + blob(np.array([0, eye[1], eye[2] + 0.055]), (0.05, 0.04, 0.03)) * 0.35, 0, 1) * (1 - lips)
            d = paint.smooth(0.70, 0.80, paint.noise3(P, 420, 21)) * paint.smooth(0.3, 0.7, paint.noise3(P, 150, 22))
            tint((0.50, 0.27, 0.15), region * d * fr)
            d = paint.smooth(0.66, 0.78, paint.noise3(P, 800, 23))
            tint((0.55, 0.30, 0.18), region * d * fr * 0.6)
        # the lines of age: beside the nose and mouth, across the brow, at the corners of the eyes
        creases = np.zeros(n)
        old = look.get("age", 0.0)
        if old:
            seg = []
            for s_ in (-1, 1):
                seg.append(((s_ * 0.018, mouth[1] + 0.004, nose[2] + 0.004), (s_ * 0.031, mouth[1] + 0.012, mouth[2] - 0.004), 1.0))
                seg.append(((s_ * 0.027, mouth[1] + 0.012, mouth[2] - 0.008), (s_ * 0.026, mouth[1] + 0.012, mouth[2] - 0.022), 0.6))
                for dz in (0.006, -0.001, -0.008):
                    seg.append(((s_ * 0.050, eye[1] + 0.010, eye[2] + dz * 0.4), (s_ * 0.064, eye[1] + 0.026, eye[2] + dz), 0.6))
                seg.append(((s_ * 0.014, eye[1] - 0.008, eye[2] - 0.014), (s_ * 0.046, eye[1] + 0.000, eye[2] - 0.012), 0.55))
            for k_, z_ in enumerate((0.040, 0.052, 0.063)):
                seg.append(((-0.040 + 0.006 * k_, eye[1] - 0.004, eye[2] + z_), (0.040 - 0.004 * k_, eye[1] - 0.004, eye[2] + z_ + 0.002), 0.7))
            for a_, b_, w_ in seg:
                d_, t_ = paint.seg_dist(P, np.array(a_), np.array(b_))
                # the face is curved, so measure mostly in its own plane
                d_ = np.hypot(np.hypot(*(P - np.array(a_) - t_[:, None] * (np.array(b_) - np.array(a_)))[:, [0, 2]].T), 0)
                near = np.abs(P[:, 1] - (a_[1] + (b_[1] - a_[1]) * t_)) < 0.03
                creases = np.maximum(creases, paint.smooth(0.0031, 0.0004, d_) * near * w_ * np.sin(np.pi * np.clip(t_ * 0.9 + 0.05, 0, 1)) ** 0.5)
            creases *= old * (1 - lips)
            col *= (1 - 0.42 * creases)[:, None]
        scar = np.zeros(n)
        if look.get("scar"):
            d_, t_ = paint.seg_dist(P, np.array((0.030, eye[1] + 0.012, eye[2] - 0.020)), np.array((0.055, eye[1] + 0.035, mouth[2] + 0.006)))
            scar = paint.smooth(0.0030, 0.0006, d_) * np.sin(np.pi * np.clip(t_ * 0.9 + 0.05, 0, 1)) ** 0.5
            tint((0.80, 0.55, 0.50), scar * 0.8)
        # brows, drawn hair by hair
        hair = np.array(look["hair"], np.float32)
        rng = np.random.RandomState(5)
        brow = look["brow"]
        front = (P[:, 1] < eye[1] + 0.03) & (np.abs(P[:, 2] - eye[2] - 0.022) < 0.025)
        idx = np.nonzero(front)[0]
        Pf = P[idx]
        soft = np.zeros(len(idx))
        for s in (-1, 1):
            pts = [np.array([s * x, 0, eye[2] + z]) for x, z in brow["shape"]]
            for a_, b_ in zip(pts, pts[1:]):
                d, t = paint.seg_dist(Pf[:, [0, 2]], a_[[0, 2]], b_[[0, 2]])
                soft = np.maximum(soft, paint.smooth(brow["width"], brow["width"] * 0.2, d))
            for _ in range(brow["count"]):
                k = rng.rand() * (len(pts) - 1)
                i = min(int(k), len(pts) - 2)
                f = k - i
                p = pts[i] * (1 - f) + pts[i + 1] * f
                taper = 1 - 0.55 * (k / (len(pts) - 1)) ** 2
                p = p + [0, 0, (rng.rand() - 0.5) * brow["width"] * 1.6 * taper]
                along = pts[i + 1] - pts[i]
                along /= np.linalg.norm(along)
                direction = along * 0.8 + np.array([0, 0, 0.75 * max(0, 1 - k)]) + (rng.rand(3) - 0.5) * 0.3
                direction[1] = 0
                direction /= np.linalg.norm(direction)
                e = p + direction * (0.004 + rng.rand() * 0.004)
                d, t = paint.seg_dist(Pf[:, [0, 2]], p[[0, 2]], e[[0, 2]])
                w = paint.smooth(0.00050, 0.00005, d) * (1 - 0.6 * t) * brow["dense"]
                col[idx] = paint.mix(col[idx], hair * 1.05, w * 0.7)
        soft = soft * (0.55 + 0.45 * paint.noise3(Pf, 600, 33))
        col[idx] = paint.mix(col[idx], hair * 1.15, soft * brow.get("soft", 0.35))
        # upper lid line
        for s in ("l", "r"):
            e = L[f"eye_{s}"]
            d = np.hypot(P[:, 0] - e[0], (P[:, 2] - e[2]) * 1.9)
            ring = paint.smooth(0.004, 0.0, np.abs(d - 0.0165)) * (P[:, 1] < e[1] - 0.008) * paint.smooth(-0.001, 0.004, P[:, 2] - e[2])
            tint(hair * 0.5, ring * look.get("liner", 0.3))
        # scalp under the hair
        scalp = scalp_weight(b, P) * look.get("scalp", 1.0)
        col = paint.mix(col, hair * (0.6 + 0.6 * paint.noise3(P * [1.6, 1, 0.3], 900, 31)[:, None]), scalp)

        C = np.zeros((size, size, 3), np.float32)
        C[cov] = col
        rough = np.full(n, 0.76, np.float32) + m2 * 0.08
        rough -= blob(nose, 0.02) * 0.07
        rough -= blob(np.array([0, eye[1], eye[2] + 0.05]), (0.04, 0.04, 0.03)) * 0.04
        rough = rough * (1 - lips) + 0.58 * lips
        rough = rough * (1 - scalp) + 0.75 * scalp
        rough -= nails * 0.25
        seam = np.clip(paint.smooth(0.0022, 0.0008, np.abs(P[:, 2] - mouth[2] + 0.0005)) * lips + inside, 0, 1)
        rough = rough * (1 - seam) + 1.0 * seam
        O = np.zeros((size, size, 3), np.float32)
        O[cov] = np.stack([1 - 0.25 * seam, rough, np.zeros(n)], 1)
        height = -creases * 4.5 - scar * 2.0 + m3 * 0.5 + (paint.noise3(P, 1700, 41) - 0.5) * 0.35 + lips * paint.noise3(P * [3, 1, 0.3], 700, 42) * 1.2 + nails * 1.0
        H = np.zeros((size, size), np.float32)
        H[cov] = height
        H = paint.dilate(H, cov, 6)
        return paint.dilate(C, cov), paint.normal_from_height(H, 0.55), paint.dilate(O, cov, 6)

def hairline(b, P):
    """Lowest height that carries hair, at each point of the head."""
    eye = b.L["eyes"]
    depth = P[:, 1] - eye[1]
    ys = [-0.03, 0.035, 0.06, 0.082, 0.10, 0.125, 0.16, 0.24]
    zs = [0.072, 0.062, 0.035, -0.012, 0.022, -0.035, -0.072, -0.078]
    if b.male < 0.5:
        zs = [0.074, 0.040, 0.006, -0.010, -0.012, -0.055, -0.078, -0.082]
    line = np.interp(depth, ys, zs)
    if b.male < 0.5:
        # parted in the middle: the forehead rises to a soft point and the hair sweeps down over the temples
        arch = np.interp(np.abs(P[:, 0]), [0.0, 0.018, 0.038, 0.052, 0.064], [0.084, 0.076, 0.058, 0.036, 0.010])
        front = paint.smooth(0.075, 0.035, depth)
        line = line * (1 - front) + arch * front
    else:
        # temples: the hair comes forward and down beside the forehead
        arch = np.interp(np.abs(P[:, 0]), [0.0, 0.040, 0.054, 0.066, 0.076], [0.070, 0.066, 0.046, 0.022, 0.010])
        front = paint.smooth(0.075, 0.035, depth)
        line = line * (1 - front) + arch * front
    return eye[2] + line

def scalp_weight(b, P):
    z = hairline(b, P)
    edge = (paint.noise3(P, 350, 51) - 0.5) * 0.012
    return paint.smooth(-0.006, 0.012, P[:, 2] - z + edge) * (P[:, 2] > b.L["chin"][2] - 0.02)

def eyes(body, look, out, name):
    S = 256
    y, x = np.mgrid[0:S, 0:S]
    px, py = (x + 0.5) / S * 2 - 1, 1 - (y + 0.5) / S * 2
    r = np.hypot(px, py)
    ang = np.arctan2(py, px)
    rng = np.random.RandomState(3)
    white = np.array([0.66, 0.61, 0.58])
    col = np.tile(white, (S, S, 1)).astype(np.float32)
    col = paint.mix(col, (0.66, 0.45, 0.40), paint.smooth(0.55, 1.0, r) * 0.55)
    vein = paint.smooth(0.72, 0.85, paint.noise2(S, 7, 8)) * paint.smooth(0.55, 0.9, r)
    col = paint.mix(col, (0.62, 0.30, 0.28), vein * 0.35)
    R = look.get("iris_r", 0.47)
    iris = np.array(look["iris"], np.float32)
    fib = np.interp(ang, np.linspace(-np.pi, np.pi, 160), rng.rand(160), period=2 * np.pi)
    ic = iris * (0.6 + 0.8 * fib)[..., None]
    ic = paint.mix(ic, iris * 1.9, paint.smooth(0.75, 0.35, r / R) * 0.6)
    ic = paint.mix(ic, iris * 0.3, paint.smooth(0.72, 1.0, r / R))
    ic *= (1 - 0.35 * paint.smooth(0.0, 0.8, py / R))[..., None]
    col = paint.mix(col, ic, paint.smooth(R * 1.04, R * 0.93, r))
    col = paint.mix(col, (0.015, 0.012, 0.01), paint.smooth(R * 0.44, R * 0.36, r))
    # shade of the upper lid, and the wet catchlight
    col *= (1 - 0.30 * paint.smooth(0.05, 0.55, py))[..., None]
    col = paint.mix(col, (1, 0.98, 0.95), paint.smooth(0.085, 0.045, np.hypot(px + 0.14, py - 0.15)))
    col = paint.mix(col, (0.8, 0.8, 0.85), paint.smooth(0.05, 0.02, np.hypot(px - 0.17, py + 0.17)) * 0.6)
    mat = scene.material(f"{name}_eyes", image=paint.save(f"{out}/{name}_eyes.jpg", col), rough=0.12)
    objs = []
    for s in ("l", "r"):
        faces = BASE.faces[f"helper-{s}-eye"]
        used = sorted({i for f, _ in faces for i in f})
        re = {i: k for k, i in enumerate(used)}
        v = body.v[used]
        c = (v.max(0) + v.min(0)) / 2
        rad = (v.max(0) - v.min(0))[0] / 2
        floc = [[re[i] for i in f] for f, _ in faces]
        uv = [[((v[i][0] - c[0]) / rad * 0.5 + 0.5, (v[i][2] - c[2]) / rad * 0.5 + 0.5) for i in f] for f in floc]
        # the back half must not repeat the iris
        uv = [[(0.02, 0.5) for _ in f] if np.mean([v[i][1] for i in f]) > c[1] else u for f, u in zip(floc, uv)]
        objs.append(scene.obj(f"{name}_eye_{s}", v, floc, uv, mat, scene.rigid(f"eye_{s}", len(used))))
    return objs

def teeth(body, out, name):
    S = 128
    col = np.tile(np.array((0.55, 0.47, 0.37), np.float32), (S, S, 1))
    col *= (0.9 + 0.2 * paint.noise2(S, 9, 4))[..., None]
    mat = scene.material(f"{name}_teeth", image=paint.save(f"{out}/{name}_teeth.jpg", col), rough=0.3)
    objs = []
    for g, bone in (("helper-upper-teeth", "head"), ("helper-lower-teeth", "jaw")):
        faces = BASE.faces[g]
        used = sorted({i for f, _ in faces for i in f})
        re = {i: k for k, i in enumerate(used)}
        floc = [[re[i] for i in f] for f, _ in faces]
        uv = [[((i % 7) / 7, (i % 5) / 5) for i in f] for f in floc]
        keys = {k: d[used] for k, d in body.keys.items()}
        objs.append(scene.obj(f"{name}_{g}", body.v[used] + [0, 0.007, 0], floc, uv, mat, scene.rigid(bone, len(used)), keys=keys))
    return objs

def lashes(body, look, out, name, length=1.0):
    W, H = 512, 64
    a = np.zeros((H, W), np.float32)
    from PIL import ImageDraw
    im = Image.new("L", (W * 2, H * 2), 0)
    d = ImageDraw.Draw(im)
    rng = np.random.RandomState(9)
    for i in range(110):
        x = i * W * 2 / 110 + rng.rand() * 6
        top = H * 2 * (0.25 + rng.rand() * 0.45)
        lean = (x / (W * 2) - 0.5) * 30
        d.line([(x, H * 2), (x + lean * 0.4, (H * 2 + top) / 2), (x + lean, top)], fill=255, width=3)
    d.rectangle([0, H * 2 - 8, W * 2, H * 2], fill=255)
    a = np.asarray(im.resize((W, H), Image.LANCZOS), np.float32) / 255
    rgba = np.zeros((H, W, 4), np.float32)
    rgba[..., :3] = np.array(look["hair"]) * 0.35
    rgba[..., 3] = a
    mat = scene.material(f"{name}_lashes", image=paint.save(f"{out}/{name}_lashes.png", rgba), rough=0.6, cutout=True, double=True)
    faces, used = [], []
    for s in ("l", "r"):
        faces += BASE.faces[f"helper-{s}-eyelashes-2"]
    used = sorted({i for f, _ in faces for i in f})
    re = {i: k for k, i in enumerate(used)}
    v = body.v[used].copy()
    keys = {k: d_[used] for k, d_ in body.keys.items()}
    bodyv = body.v[BASE.group_verts("body")]
    dist = np.array([np.linalg.norm(bodyv - p, axis=1).min() for p in v])
    dist = np.clip(dist / max(np.percentile(dist, 92), 1e-5), 0, 1)
    nearest = [np.argmin(np.linalg.norm(bodyv - p, axis=1)) for p in v]
    root = bodyv[nearest]
    v = v + (v - root) * (length - 1) * dist[:, None]
    floc = [[re[i] for i in f] for f, _ in faces]
    centres = [body.L["eye_l"], body.L["eye_r"]]
    uv = []
    for f in floc:
        uv.append([((v[i][0] - centres[0 if v[i][0] > 0 else 1][0]) / 0.045 + 0.5, dist[i]) for i in f])
    return [scene.obj(f"{name}_lashes", v, floc, uv, mat, scene.rigid("head", len(used)), keys=keys)]
