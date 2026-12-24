"""Head, hands, eyes, teeth and lashes: the parts of the MakeHuman body that show, with painted textures."""
import os
import numpy as np
from PIL import Image
from mathutils import Vector
import bpy
import mh, paint, scene
from body import BASE, canon, is_hand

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
    def __init__(self, body, faces, look, out, name, size=2048, cover=()):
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
            scales.append(1.0 if is_hand(d) or str(d).startswith("forearm") else 2.0)
        nuv = pack(ouv, groups, scales)
        col, nrm, orm = self.paint(verts, floc, ouv, nuv, faces, look, size, cover)
        half = lambda a: np.asarray(Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8)).resize((size // 2, size // 2), Image.LANCZOS), np.float32) / 255
        cp = paint.save(f"{out}/{name}_skin.jpg", col, 86)
        np_ = paint.save(f"{out}/{name}_skin_n.jpg", nrm, 78)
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

    def shut_out(self, cover):
        """How much of the sky each vertex sees past the face itself, the hair, the hat and the collar."""
        from mathutils.bvhtree import BVHTree
        b = self.b
        V, F = [Vector(p) for p in b.v], [f for f, _ in BASE.faces["body"]]
        for v, f in cover:
            n = len(V)
            V += [Vector(p) for p in v]
            F += [[n + i for i in q] for q in f]
        tree = BVHTree.FromPolygons(V, F)
        rng = np.random.RandomState(1)
        rays = rng.randn(44, 3)
        rays /= np.linalg.norm(rays, axis=1, keepdims=True)
        out = np.zeros(len(self.used))
        for k, i in enumerate(self.used):
            n = b.normals[i]
            d = rays * np.sign(rays @ n)[:, None]
            w = d @ n
            p = Vector(b.v[i] + n * 0.0012)
            got = 0.0
            for q, wq in zip(d, w):
                hit = tree.ray_cast(p, Vector(q), 0.10)
                got += wq * (1.0 if hit[0] is None else min(1.0, hit[3] / 0.10) ** 0.8)
            out[k] = got / w.sum()
        return out

    def paint(self, verts, floc, ouv, nuv, faces, look, size, cover):
        """Every zone is placed on the reference head (C, metres from between the eyes) and carried over vertex by vertex."""
        import beard, hair as heads
        b = self.b
        tris, attrs = [], []
        vn, cn = b.normals[self.used], canon()[self.used]
        ao = self.shut_out(cover)[:, None]
        for f, uo, un in zip(floc, ouv, nuv):
            for i in range(1, len(f) - 1):
                c = [0, i, i + 1]
                tris.append([un[j] for j in c])
                attrs.append([np.concatenate([verts[f[j]], vn[f[j]], uo[j], cn[f[j]], ao[f[j]]]) for j in c])
        A, cov = paint.raster(np.array(tris), np.array(attrs), size)
        P = A[cov][:, :3].astype(np.float64)
        U = A[cov][:, 6:8]
        C = A[cov][:, 8:11].astype(np.float64)
        AO = np.clip(A[cov][:, 11], 0, 1)
        S = paint.smooth
        n = len(P)
        x, y, z = C[:, 0], C[:, 1], C[:, 2]
        ax = np.abs(x)
        male = b.male > 0.5
        old = look.get("age", 0.0)
        sun = look.get("weather", 0.0)
        head = S(-0.20, -0.17, z) * (ax < 0.15)
        def blob(c, r):
            """Soft spot, mirrored."""
            return np.exp(-(((ax - c[0]) / r[0]) ** 2 + ((y - c[1]) / r[1]) ** 2 + ((z - c[2]) / r[2]) ** 2)) * head
        base = np.array(look["skin"], np.float32)
        # drawn toward grey: under the warm lamps and the low sun a full-coloured skin turns brick red
        base = float(base @ (0.30, 0.59, 0.11)) + (base - float(base @ (0.30, 0.59, 0.11))) * 0.58
        base = (base * (1.045, 1.06, 1.085)).astype(np.float32)
        col = np.tile(base, (n, 1)).astype(np.float32)
        def times(rgb, w):
            nonlocal col
            col = col * (1 + (np.asarray(rgb, np.float32) - 1) * np.clip(w, 0, 1)[:, None])
        def tint(rgb, w):
            nonlocal col
            col = paint.mix(col, rgb, w)
        N = lambda f, seed, q=P: paint.noise3(q, f, seed)
        # blood and bone: yellower on the brow, red in the middle, cooler round the mouth and jaw
        ruddy = look.get("ruddy", 0.5 + 0.2 * sun) * 0.75
        patch = 0.65 + 0.7 * N(85, 1)
        times((1.035, 1.02, 0.95), blob((0.0, -0.02, 0.050), (0.05, 0.03, 0.026)))
        nose = np.maximum(blob((0.0, -0.045, -0.040), (0.013, 0.014, 0.012)), blob((0.014, -0.026, -0.044), (0.008, 0.012, 0.009)))
        cheeks = blob((0.045, -0.002, -0.036), (0.021, 0.026, 0.019))
        times((1.08, 0.80, 0.74), nose * ruddy * 0.85)
        times((1.08, 0.82, 0.76), cheeks * ruddy * patch * 0.85)
        times((1.06, 0.80, 0.74), mask("ears", U) * 0.75)
        times((0.93, 0.955, 0.97), S(-0.060, -0.095, z) * head * (0.75 if male else 0.25))
        # planes of the head, as a painter would push them: bone catches light, hollows do not
        bone = (blob((0.052, 0.004, -0.018), (0.017, 0.022, 0.009)) * 0.8 + blob((0.0, -0.030, -0.016), (0.0055, 0.02, 0.018)) * 0.8
                + blob((0.026, -0.024, 0.026), (0.022, 0.014, 0.007)) * 0.5 + blob((0.0, -0.028, -0.108), (0.012, 0.012, 0.008)) * 0.5)
        times((1.09, 1.08, 1.06), bone)
        lean = 0.45 + 0.35 * old + look.get("gaunt", 0.0)
        hollow = (blob((0.050, 0.018, -0.066), (0.014, 0.024, 0.018)) + blob((0.064, 0.022, 0.026), (0.010, 0.018, 0.018)) * 0.7) * lean
        times((0.80, 0.74, 0.72), hollow * 0.75)
        # round the eye: thin skin, brown and violet; deeper with years
        socket = np.maximum(blob((0.018, -0.012, 0.003), (0.010, 0.016, 0.011)), blob((0.032, -0.014, 0.0095), (0.020, 0.02, 0.0065)))
        under = blob((0.030, -0.014, -0.0135), (0.017, 0.02, 0.0060))
        times((0.74, 0.64, 0.62), socket * (0.55 + 0.25 * old))
        times((0.86, 0.74, 0.74), under * (0.45 + 0.45 * old))
        times((0.80, 0.68, 0.65), blob((0.0, -0.028, -0.0875), (0.016, 0.012, 0.0035)) * 0.55)      # under the lip
        times((0.84, 0.72, 0.70), blob((0.019, -0.025, -0.047), (0.0035, 0.010, 0.010)) * 0.55)     # beside the nostril
        # mottling
        col *= (1 + (N(60, 3) - 0.5) * 0.07 + (N(190, 4) - 0.5) * 0.06 + (N(900, 5) - 0.5) * 0.05)[:, None]
        col[:, 0] *= 1 + (N(130, 6) - 0.5) * 0.05
        col[:, 2] *= 1 - (N(110, 7) - 0.5) * 0.07
        if sun:
            high = np.clip(blob((0.0, -0.015, 0.052), (0.055, 0.04, 0.024)) + blob((0.0, -0.036, -0.024), (0.016, 0.02, 0.022)) + blob((0.050, 0.004, -0.024), (0.022, 0.03, 0.015)), 0, 1)
            times((0.93, 0.80, 0.70), high * sun * 0.60)
            marks = S(0.74, 0.84, N(150, 62)) * S(-0.05, 0.02, z) * old
            times((0.86, 0.76, 0.68), marks * sun * 0.6)
            veins = S(0.45, 0.50, N(330, 64)) * S(0.55, 0.50, N(330, 64)) * (nose + cheeks)
            times((1.02, 0.78, 0.74), veins * sun * 0.5)
        # hands
        for s in ("l", "r"):
            for f in ("index", "middle", "ring", "little", "thumb"):
                for k in (1, 2, 3):
                    j = b.bones[f"{f}{k}_{s}"][0]
                    d2 = np.exp(-(((P - j) / 0.0085) ** 2).sum(1))
                    times((1.02, 0.80, 0.75), d2 * 0.55)
                tip = b.bones[f"{f}3_{s}"][1]
                times((1.05, 0.84, 0.80), np.exp(-(((P - tip) / 0.012) ** 2).sum(1)) * 0.5)
        nails = mask("fingernails", U)
        tint(base * (1.16, 1.02, 0.98), nails * 0.65)
        times((0.62, 0.48, 0.44), np.clip(nails * (1 - nails) * 4, 0, 1) * 0.6)
        for s in ("l", "r"):       # the skin folds over each joint
            for f in ("index", "middle", "ring", "little", "thumb"):
                for k in (2, 3):
                    j = b.bones[f"{f}{k}_{s}"][0]
                    way = b.bones[f"{f}{k}_{s}"][1] - j
                    way = way / np.linalg.norm(way)
                    d2 = np.exp(-(((P - j) / 0.0085) ** 2).sum(1))
                    times((0.70, 0.55, 0.50), d2 * S(0.35, 0.95, np.sin(((P - j) @ way) * 2300 + 1.2)) * (0.45 + 0.4 * old))

        # --- lines of age: broad and shallow, with a thin core, never ruled
        crease = np.zeros(n)
        fold = np.zeros(n)
        def furrow(points, width, depth, breakup=0.35):
            pts = np.array(points, float)
            q = np.stack([ax, z], 1)
            wob = (N(140, 71) - 0.5) * 0.0022
            best = np.full(n, 9.0)
            where = np.zeros(n)
            for k in range(len(pts) - 1):
                d, t = paint.seg_dist(q, pts[k], pts[k + 1])
                take = d < best
                best = np.where(take, d, best)
                where = np.where(take, (k + t) / (len(pts) - 1), where)
            ends = np.sin(np.pi * np.clip(where * 0.90 + 0.05, 0, 1)) ** 0.6
            keep = ends * (1 - breakup * N(110, 72)) * head * (y < 0.075) * depth
            return S(width, width * 0.15, np.abs(best + wob)) * keep, S(width * 3.2, 0, best) * keep
        lines = [
            ([(0.0195, -0.041), (0.0255, -0.052), (0.0315, -0.066), (0.0335, -0.078)], 0.0022, 0.30 + 0.75 * old),       # nose to mouth
            ([(0.029, -0.081), (0.0285, -0.092), (0.027, -0.100)], 0.0018, 0.75 * old),                                  # corner of the mouth down
            ([(0.0160, -0.0085), (0.0240, -0.0155), (0.0340, -0.0175), (0.0430, -0.0145)], 0.0018, 0.20 + 0.70 * old),   # under the bag
            ([(0.0165, 0.0065), (0.024, 0.0118), (0.034, 0.0130), (0.044, 0.0085)], 0.0014, 0.55 + 0.2 * old),           # the fold of the upper lid
            ([(0.050, 0.004), (0.058, 0.010), (0.065, 0.013)], 0.0014, 0.65 * old), ([(0.051, -0.001), (0.060, 0.0), (0.067, -0.001)], 0.0013, 0.65 * old),
            ([(0.050, -0.006), (0.058, -0.011), (0.064, -0.016)], 0.0013, 0.55 * old),
            ([(0.0065, 0.012), (0.0075, 0.021), (0.0065, 0.031)], 0.0017, 0.15 + 0.75 * old * look.get("stern", 0.8)),   # between the brows
            ([(0.0, 0.0385), (0.020, 0.0405), (0.040, 0.0375)], 0.0019, 0.60 * old), ([(0.0, 0.0490), (0.018, 0.0480), (0.043, 0.0500)], 0.0019, 0.70 * old),
            ([(0.0, 0.0590), (0.016, 0.0600), (0.036, 0.0580)], 0.0018, 0.50 * old),
        ]
        for pts, width, depth in lines:
            if depth > 0.02:
                a, c = furrow(pts, width, depth)
                crease, fold = np.maximum(crease, a), np.maximum(fold, c)
        lips = mask("lips", U)
        lips = S(0.15, 0.85, lips) * head
        inside = mask("inside-mouth", U) * S(-0.004, 0.002, y)
        crease, fold = crease * (1 - lips), fold * (1 - lips)
        times((0.72, 0.62, 0.58), crease * 0.55)
        times((0.86, 0.79, 0.76), fold * 0.50)

        # --- lips: the skin's own colour with more blood in it
        upper = S(-0.0755, -0.0735, z)
        lc = np.array(look.get("lips", tuple(base * ((0.94, 0.76, 0.73) if male else (0.97, 0.76, 0.73)))), np.float32)
        tint(lc, lips * (0.62 if male else 0.80))
        times((0.94, 0.90, 0.90), lips * upper * 0.6)
        col *= (1 + lips * (paint.noise3(P * [3, 1, 0.4], 420, 12) - 0.5) * 0.18)[:, None]
        seam = np.clip(S(0.0013, 0.0003, np.abs(z + 0.0750)) * lips * S(0.028, 0.022, ax), 0, 1)
        times((0.45, 0.32, 0.30), seam * 0.8)
        tint((0.20, 0.07, 0.06), inside * S(0.026, 0.018, ax))
        tint(base * (0.62, 0.44, 0.42), inside * S(0.018, 0.026, ax))
        fr = look.get("freckles", 0.0)
        if fr:
            region = np.clip(blob((0.0, -0.03, -0.026), (0.02, 0.05, 0.015)) * 1.3 + blob((0.043, 0.0, -0.026), (0.028, 0.04, 0.020)) + blob((0, -0.02, 0.05), (0.05, 0.04, 0.03)) * 0.3, 0, 1) * (1 - lips)
            times((0.80, 0.62, 0.50), region * S(0.68, 0.80, N(430, 21)) * S(0.3, 0.7, N(150, 22)) * fr)
            times((0.85, 0.70, 0.60), region * S(0.66, 0.78, N(820, 23)) * fr * 0.6)
        scar = np.zeros(n)
        if look.get("scar"):
            d_, t_ = paint.seg_dist(np.stack([x, z], 1), np.array((0.026, -0.018)), np.array((0.047, -0.060)))
            scar = S(0.0024, 0.0004, d_ + (N(200, 73) - 0.5) * 0.0012) * np.sin(np.pi * np.clip(t_ * 0.9 + 0.05, 0, 1)) ** 0.5 * (y < 0.06) * head
            tint(base * (1.06, 0.88, 0.86), scar * 0.75)

        # --- beard: shadow of the roots under the skin, then the hairs, then the dark ground under a full beard
        tone = np.array(look.get("beard_look", {}).get("hair", look["hair"]), np.float32)
        g = look.get("beard_look", {}).get("greying", look.get("greying", 0.0))
        roots = tone * (1 - g) + np.array(look.get("grey", (0.60, 0.585, 0.565)), np.float32) * g
        cut = look.get("cut")
        st = look.get("stubble", 0.0)
        if male and st:
            region = beard.cover(C, {"cheek_line": -0.004, "loose": 1.0}) * head * (1 - lips)
            region = region * (0.65 + 0.35 * N(240, 74))
            tint(col * 0.80 + 0.20 * roots * 0.8, region * st * 0.75)
            times((0.90, 0.955, 0.985), region * st * 0.8)
            dots = S(0.52, 0.78, N(1250, 11, P * [1, 1, 0.55]))
            tint(roots * 0.85, region * dots * st * 0.55)
        if cut:
            full = beard.cover(C, cut) * head * (1 - lips)
            full = full * S(0.0, 0.85, full)
            hairs = N(1000, 13, P * [1, 0.5, 0.22])
            solid = S(0.25, 1.05, full + (hairs - 0.5) * 0.9)
            tint(roots * (0.52 + 0.42 * g + 0.40 * hairs[:, None]), solid * 0.88)

        # --- brows, hair by hair
        spec = look["brow"]
        bc = np.array(look.get("brow_look", {}).get("hair", look["hair"]), np.float32)
        bg = look.get("brow_look", {}).get("greying", look.get("greying", 0.0) * 0.8)
        bc = bc * (1 - bg) + np.array((0.52, 0.50, 0.48), np.float32) * bg
        rng = np.random.RandomState(5)
        idx = np.nonzero((np.abs(z - 0.018) < 0.022) & (y < 0.04) & (ax < 0.07) & (head > 0))[0]
        q = np.stack([x[idx], z[idx]], 1)
        soft = np.zeros(len(idx))
        for s in (-1, 1):
            at = [heads.brow_line(spec["shape"], k) * [s, 1] for k in np.linspace(0, 1, 14)]
            for k, (a_, b_) in enumerate(zip(at, at[1:])):
                d, t = paint.seg_dist(q, a_, b_)
                wide = spec["width"] * (1.0 - 0.45 * (k / 13) ** 2)
                soft = np.maximum(soft, S(wide * 1.15, wide * 0.15, d) * S(-0.5, 2.5, k) * S(14, 10, k))
            for _ in range(spec["count"]):
                k = rng.rand() ** 0.9
                wide = spec["width"] * (1.0 - 0.5 * k ** 2)
                p = heads.brow_line(spec["shape"], k) + [0, (rng.rand() - 0.5) * wide * 1.7]
                go = heads.brow_line(spec["shape"], min(1, k + 0.05)) - heads.brow_line(spec["shape"], max(0, k - 0.05))
                go = go / np.linalg.norm(go) + [0, (0.9 if male else 0.5) * max(0, 0.6 - k)] + (rng.rand(2) - 0.5) * 0.35
                e = p + go / np.linalg.norm(go) * (0.0045 + rng.rand() * 0.004)
                d, t = paint.seg_dist(q, p * [s, 1], e * [s, 1])
                w = S(0.00060, 0.00010, d) * (1 - 0.6 * t) * spec["dense"]
                col[idx] = paint.mix(col[idx], bc * 0.9, w * 0.8)
        soft = soft * (0.5 + 0.5 * N(600, 33)[idx])
        col[idx] = paint.mix(col[idx], bc * 1.1, soft * spec["soft"])
        lash = S(0.0016, 0.0002, np.abs(np.hypot((ax - 0.0305) / 0.0165, (z + 0.0005) / 0.0068) - 1) * 0.008) * (y < 0.0) * S(-0.002, 0.002, z) * head
        times((0.35, 0.28, 0.26), lash * look.get("liner", 0.45))

        # --- the scalp under the hair, fading out between the first hairs
        up = heads.above(C, male, look.get("recede", 0.0)) + (N(420, 51, P * [1, 1, 0.35]) - 0.5) * 0.010
        crown = S(0.004, 0.019, up) * ~heads.ear(C) * (head > 0) * look.get("scalp", 1.0)
        crown = crown * np.maximum(S(0.050, 0.064, z), S(0.084, 0.098, y))      # bare skin at the temples, where single hairs lie
        hg = look.get("greying", 0.0)
        hc = np.array(look["hair"], np.float32) * (1 - hg) + np.array(look.get("grey", (0.60, 0.585, 0.565)), np.float32) * hg
        tint(hc * (0.55 + 0.30 * hg + 0.35 * N(900, 31, P * [1.6, 1, 0.3])[:, None]), crown * 0.92)
        # the rims of the lids, found by how near they lie to the ball: a dark line of lash roots above, a wet pink one below
        rim = np.zeros(n, np.float32)
        above = np.zeros(n, np.float32)
        for s in ("l", "r"):
            ball = b.v[sorted({i for f, _ in BASE.faces[f"helper-{s}-eye"] for i in f})]
            mid = (ball.max(0) + ball.min(0)) / 2
            rad = (ball.max(0) - ball.min(0))[0] / 2
            to = P - mid
            gap = np.linalg.norm(to, axis=1) - rad
            front = S(0.1, -0.2, to[:, 1] / rad) * (np.abs(to[:, 2]) < rad)
            top = S(-0.10, 0.06, to[:, 2] / rad)
            rim = np.maximum(rim, S(0.0019, 0.0007, gap) * front * (1 - top))
            above = np.maximum(above, S(0.0030, 0.0009, gap) * front * top)
        tint((0.50, 0.235, 0.20), rim * 0.55)
        tint(np.array(look["hair"], np.float32) * 0.22 + 0.006, above * (0.62 if male else 0.80))
        # shade that lies in every fold and under hair, hat and collar; warm, for skin lets light through
        shut = 1 - AO
        times((0.70, 0.52, 0.46), np.clip(shut * 1.15 - 0.12, 0, 1) * 0.62)

        COL = np.zeros((size, size, 3), np.float32)
        COL[cov] = col
        rough = np.full(n, 0.70 if male else 0.66, np.float32) + (N(260, 81) - 0.5) * 0.10
        rough -= np.clip(blob((0.0, -0.02, 0.045), (0.040, 0.03, 0.024)) * 0.11 + blob((0.0, -0.045, -0.034), (0.012, 0.02, 0.02)) * 0.14 + bone * 0.05, 0, 0.2)
        rough = rough * (1 - lips) + 0.42 * lips
        rough = rough + (0.85 - rough) * np.clip(crown + (soft_full(cut, beard, C, head)), 0, 1)
        rough -= nails * 0.32
        rough = rough + (0.30 - rough) * rim
        rough = rough + (1 - rough) * np.clip(seam + inside, 0, 1)
        O = np.zeros((size, size, 3), np.float32)
        O[cov] = np.stack([np.clip(AO * 1.12, 0.12, 1) * (1 - 0.4 * seam), np.clip(rough, 0.3, 1), np.zeros(n)], 1)
        pore = N(1500, 41) * 0.6 + N(2300, 43) * 0.4
        height = (-crease * 3.2 - fold * 2.6 - scar * 1.2 + (N(520, 44) - 0.5) * (0.55 + 0.9 * old) * head
                  - S(0.45, 0.85, pore) * (0.55 + 0.35 * (nose + cheeks) + 0.3 * sun) * (1.0 if male else 0.6)
                  + lips * paint.noise3(P * [3, 1, 0.3], 700, 42) * 1.3 + nails * 1.0)
        # knuckles crumple and cords show on the back of a hand
        for s in ("l", "r"):
            for f in ("index", "middle", "ring", "little"):
                for k in (2, 3):
                    j = b.bones[f"{f}{k}_{s}"][0]
                    axis_ = b.bones[f"{f}{k}_{s}"][1] - j
                    axis_ = axis_ / np.linalg.norm(axis_)
                    d2 = np.exp(-(((P - j) / 0.0075) ** 2).sum(1))
                    height = height + d2 * np.sin(((P - j) @ axis_) * 2600) * (0.9 + old)
        H = np.zeros((size, size), np.float32)
        H[cov] = height
        H = paint.dilate(H, cov, 6)
        return paint.dilate(COL, cov), paint.normal_from_height(H, 0.42), paint.dilate(O, cov, 6)

def soft_full(cut, beard, C, head):
    return beard.cover(C, cut) * head if cut else 0.0

def eyes(body, look, out, name):
    S = 256
    y, x = np.mgrid[0:S, 0:S]
    px, py = (x + 0.5) / S * 2 - 1, 1 - (y + 0.5) / S * 2
    r = np.hypot(px, py)
    ang = np.arctan2(py, px)
    rng = np.random.RandomState(3)
    white = np.array([0.52, 0.475, 0.44])
    col = np.tile(white, (S, S, 1)).astype(np.float32)
    col = paint.mix(col, (0.34, 0.19, 0.155), paint.smooth(0.50, 1.0, np.abs(px)) * 0.80)
    vein = paint.smooth(0.72, 0.85, paint.noise2(S, 7, 8)) * paint.smooth(0.55, 0.9, r)
    col = paint.mix(col, (0.56, 0.27, 0.24), vein * 0.35)
    R = look.get("iris_r", 0.485)
    iris = np.array(look["iris"], np.float32)
    q = r / R
    fibres = lambda k, wave: np.interp(ang + wave * np.sin(q * 9 + ang * 3), np.linspace(-np.pi, np.pi, k), rng.rand(k), period=2 * np.pi)
    fib = fibres(150, 0.03) * 0.6 + fibres(60, 0.06) * 0.4
    iris = iris * 0.80 + iris.mean() * 0.16      # seen through the wet front of the eye, never a lit glass bead
    ic = iris * (0.70 + 0.70 * fib)[..., None]
    # a paler, warmer ruff about the pupil, and light gathered in the half away from the sky
    ic = paint.mix(ic, iris * np.array([1.6, 1.5, 1.4]) + [0.016, 0.012, 0.007], paint.smooth(0.70, 0.46, q + (fib - 0.5) * 0.18) * 0.6)
    ic *= (1.05 + 0.60 * paint.smooth(0.15, -0.75, py / R))[..., None]
    ic = paint.mix(ic, iris * 0.10, paint.smooth(0.80, 0.98, q) * 0.92)
    col = paint.mix(col, ic, paint.smooth(1.06, 0.93, q))
    col = paint.mix(col, (0.008, 0.007, 0.007), paint.smooth(0.43, 0.37, q))
    mat = scene.material(f"{name}_eyes", image=paint.save(f"{out}/{name}_eyes.jpg", col), rough=0.10)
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
        top += (H * 2 - top) * paint.smooth(0.55, 0.95, abs(x / W - 1))      # shorter to both corners
        lean = (x / (W * 2) - 0.5) * 30
        d.line([(x, H * 2), (x + lean * 0.4, (H * 2 + top) / 2), (x + lean, top)], fill=255, width=3)
    d.rectangle([0, H * 2 - 34, W * 2, H * 2], fill=255)
    a = np.asarray(im.resize((W, H), Image.LANCZOS), np.float32) / 255
    a = a * paint.smooth(0.78, 0.60, np.abs((np.arange(W) + 0.5) / W * 2 - 1))[None, :]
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
