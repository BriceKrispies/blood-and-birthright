"""Ysabel's gown: an embroidered velvet bodice with a square neck, a long pleated skirt, hanging sleeves and jewels."""
import numpy as np
from mathutils import Vector
import cloth, motifs, paint, fit as F
from body import is_torso, is_arm, is_leg
from edric import leather, steel, foot_shoe

TAU = 2 * np.pi
RED = (0.300, 0.048, 0.062)
DEEP = (0.235, 0.032, 0.048)
CREAM = (0.80, 0.73, 0.60)
GOLD = (0.66, 0.47, 0.22)

def velvet(ground, figure=GOLD, cell=0.13, strength=0.5):
    """Red velvet with a fine gold-thread figure."""
    tile = motifs.damask_tile(cell)
    base = motifs.fabric(ground, 0.82, 0.5)
    def f(q):
        col, r, met, h = base(q)
        r, met = np.full(q["X"].shape, r), np.zeros(q["X"].shape)
        m = motifs.tile(tile, q["X"], -q["Y"])
        P = q["P"].reshape(-1, 3)
        worn = paint.smooth(0.25, 0.75, paint.noise3(P, 28, 91)).reshape(m.shape)
        col = col * (1 + 0.20 * m[..., None])
        return motifs.embroider(col, r, met, h * 0.6, m * (0.35 + 0.65 * worn), q, np.array(figure, np.float32), strength)
    return f

def trim(ground, width, inset, edges, base=None, pearls=False):
    """Borders of gold scrollwork, optionally with a row of stitched pearls."""
    tile = motifs.vine_tile(0.075, width)
    base = base or motifs.fabric(ground)
    def f(q):
        col, r, met, h = base(q)
        r, met = np.broadcast_to(r, q["X"].shape).copy(), np.broadcast_to(met, q["X"].shape).copy()
        along = {"DB": q["X"], "DL": q["Y"], "DR": q["Y"], "Y": q["X"], "CF": q["Y"]}
        q = dict(q, CF=np.abs(q["X"]))
        for e in edges:
            across = q[e] - inset - width / 2
            m = tile.sample(np.mod(along[e], 0.075), across) * (np.abs(across) < width / 2)
            col, r, met, h = motifs.embroider(col, r, met, h, m, q)
            if pearls:
                d = np.hypot(np.mod(along[e], 0.016) - 0.008, q[e] - inset - width - 0.004)
                p = paint.smooth(0.0042, 0.0028, d)
                col = paint.mix(col, (0.90, 0.86, 0.78), p)
                r = r * (1 - p) + 0.25 * p
                h = h + p * 3
        return col, r, met, h
    return f

def outfit(b, out):
    fit = F.Fit(b)
    bones = gown_bones(fit)     # also tells the skirt weights where this wearer's knees are
    A = cloth.Atlas("ysabel_cloth_velvet", out, 2048, rough=0.85)
    L = cloth.Atlas("ysabel_linen", out, 1024, rough=0.8)
    G = cloth.Atlas("ysabel_jewels", out, 512, rough=0.35)
    hip, sh, neck = fit.hip, fit.sh, fit.neck
    waist = hip + 0.175
    chest_z = sh - 0.105

    skin_bvh = b.bvh(lambda d: is_torso(d) or str(d).startswith("upperarm"))
    def press(p, off=0.009):
        """The point of the gown that lies over the body nearest to p."""
        loc, n, _, _ = skin_bvh.find_nearest(Vector(p))
        loc, n = np.array(loc), np.array(n)
        d = (np.array(p) - loc) @ n
        return p if d > off * 2.5 else loc + n * off
    def body_point(x, z, front):
        o = np.array([x, -0.6 if front else 0.6, z])
        hit = skin_bvh.ray_cast(Vector(o), Vector((0, 1 if front else -1, 0)), 1.2)
        y_ = hit[0][1] if hit[0] is not None else fit.axis(z)[1]
        return np.array([x, y_ + (-0.009 if front else 0.009), z])
    # half the neckline, from the middle of the front, over the shoulder, to the middle of the back
    front = [body_point(x, z, True) for x, z in ((0.0, chest_z), (0.040, chest_z), (0.076, chest_z + 0.004), (0.098, chest_z + 0.016),
                                                 (0.108, chest_z + 0.050), (0.116, sh - 0.030))]
    over = [press(np.array([x, fit.axis(sh)[1] + dy, sh + 0.06])) for x, dy in ((0.130, -0.035), (0.138, 0.0), (0.130, 0.030))]
    back = [body_point(x, z, False) for x, z in ((0.122, sh - 0.010), (0.100, sh - 0.050), (0.055, sh - 0.058), (0.0, sh - 0.060))]
    half = np.array(front + over + back)
    nt = 48
    line = cloth.along(half, nt // 2 + 1)
    line = np.concatenate([line, (line[::-1] * [-1, 1, 1])[1:]])
    line = np.array([press(p) for p in line])
    th = np.linspace(0, TAU, nt + 1)
    ks = np.linspace(0, 1, 12)
    rows = []
    for k in ks:
        row = []
        for i, t in enumerate(th):
            low = fit.axis(waist - 0.02) + cloth.direction(t) * (fit.ring(fit.torso, waist - 0.02, t) + 0.010)
            row.append(press(low + (line[i] - low) * k) if 0 < k < 1 else (low if k == 0 else line[i]))
        rows.append(np.array(row))
    bodice = np.array(rows)[::-1]
    A.add("bodice", bodice, (0, 0, 1536, 576), trim(RED, 0.030, 0.004, ("Y",), velvet(RED)), fit.torso_weights, centre_col=0)
    # a narrow edge of chemise showing above it
    outward = cloth.norm(line - np.array([fit.axis(p[2] - 0.03) for p in line]))
    lace = np.array([line + [0, 0, 0.009] - outward * 0.004, line + outward * 0.001])
    L.add("chemise", lace, (0, 0, 1024, 64), lace_paint(), fit.torso_weights, centre_col=0)

    # --- skirt: from the waist to the floor, gathered into deep folds
    nt2 = 56
    th2 = np.linspace(-np.pi, np.pi, nt2 + 1)
    ns = 17
    rows, shade = [], np.ones((ns, nt2 + 1))
    base_r = np.array([fit.ring(fit.torso, waist, t) for t in th2])
    hip_r = np.array([max(fit.ring(fit.torso, z, t) for z in (hip + 0.08, hip, hip - 0.06)) for t in th2])
    rng = np.random.RandomState(6)
    ph = rng.rand(4) * TAU
    for j in range(ns):
        k = j / (ns - 1)
        z = waist + (0.012 - waist) * k
        row = []
        for i, t in enumerate(th2):
            bell = base_r[i] + (hip_r[i] - base_r[i]) * paint.smooth(0.0, 0.2, k) + 0.016
            back = max(0.0, -np.cos(t))
            flare = 0.24 * k ** 1.15 + 0.10 * back * k ** 2.2
            main = np.sin(13 * t + ph[0] + 0.8 * np.sin(2 * t + ph[1]))
            fold = np.sign(main) * abs(main) ** 0.6 * 0.7 + 0.3 * np.sin(23 * t + ph[2] + k * 2)
            amp = 0.006 + 0.040 * paint.smooth(0.08, 0.9, k)
            row.append(fit.axis(max(z, hip)) * [1, 1, 0] + [0, 0, z] + cloth.direction(t) * (bell + flare + fold * amp))
            shade[j, i] = 1.0 + 0.42 * fold * paint.smooth(0.0, 0.5, k)
        rows.append(row)
    skirt = np.array(rows)
    A.add("skirt", skirt, (0, 576, 2048, 896), trim(DEEP, 0.075, 0.012, ("DB", "CF"), velvet(DEEP, cell=0.17, strength=0.42)),
          lambda V: skirt_weights(V, waist, hip), shade=shade)

    # --- sleeves: a close upper sleeve, a linen undersleeve, and the great hanging sleeve over it
    for i, s in enumerate("lr"):
        sgn = 1 if s == "l" else -1
        sho, elb, wri = (b.bones[f"{n}_{s}"][0] for n in ("upperarm", "forearm", "hand"))
        arm_w = fit.near_weights(lambda d, s=s: (is_arm(d) or d in (f"clavicle_{s}", "chest")) and (not str(d)[-2:] in ("_l", "_r") or str(d).endswith("_" + s)))
        inward = np.array([-0.018 * sgn, 0, -0.004])
        upper = np.concatenate([cloth.along([sho + inward + [0, 0, 0.0], sho + [0, 0, 0.006], elb], 9), cloth.along([elb, elb + (wri - elb) * 0.25], 3)[1:]])
        radii = np.interp(np.linspace(0, 1, len(upper)), [0, 0.15, 0.3, 1.0], [0.030, 0.050, 0.044, 0.034])
        sleeve = cloth.tube(fit.arms[s], upper, radii, 16, 0.005)
        ring = F.shoulder_join(b, s, next(V for n_, V, *_ in A.pieces if n_ == "bodice"), sleeve)
        from folk import creased
        A.add(f"sleeve_{s}", sleeve, (1536 + i * 256, 0, 256, 320), creased(trim(RED, 0.022, 0.003, ("DB",), velvet(RED, cell=0.09))), arm_w)
        A.add(f"roll_{s}", F.sweep(ring, 0.010, 6, 0.8), (i * 256, 1536, 256, 64), trim(RED, 0.012, 0.004, ("DB",), velvet(RED, cell=0.09)), arm_w)
        lower = cloth.along([elb - (elb - sho) * 0.05, elb, elb + (wri - elb) * 0.98], 11)
        rr = np.interp(np.linspace(0, 1, 11), [0, 0.3, 0.9, 1], [0.038, 0.034, 0.027, 0.026])
        L.add(f"under_{s}", cloth.tube(fit.arms[s], lower, rr, 14, 0.005), (i * 256, 64, 256, 256), linen(CREAM), arm_w)
        cuff = cloth.tube(fit.arms[s], cloth.along([elb + (wri - elb) * 0.9, elb + (wri - elb) * 1.0], 3), [0.030, 0.029, 0.029], 14, 0.007)
        L.add(f"cuff_{s}", cuff, (i * 256, 320, 256, 64), trim((0.52, 0.34, 0.18), 0.016, 0.003, ("Y",)), arm_w)
        hang_sleeve(A, L, G, b, fit, s, i)

    # --- shoes under the hem
    for i, s in enumerate("lr"):
        foot_shoe(G, b, fit, s, (256 + i * 128, 256, 128, 128), leather((0.12, 0.05, 0.04)))

    girdle(G, A, fit, b, waist, skirt)
    jewels(G, b, fit)

    for s in "lr":
        elb, wri = b.bones[f"forearm_{s}"][0], b.bones[f"hand_{s}"][0]
        a_ = elb + (wri - elb) * 0.55
        bones[f"cloak_sleeve_{s}"] = (a_, a_ + np.array([0, 0.06, -0.30]), f"forearm_{s}")

    def neck_open(c):
        # everything above the neckline, taken where it crosses this x
        if abs(c[0]) > 0.142 or c[2] > neck + 0.1:
            return False
        side = half[:8] if c[1] < fit.axis(c[2])[1] else half[7:]
        xs, zs = side[:, 0], side[:, 2]
        order = np.argsort(xs)
        return c[2] > np.interp(abs(c[0]), xs[order], zs[order]) - 0.022
    objs = A.build(scale=0.5) + L.build(scale=0.5) + G.build()
    return objs, bones, {}, F.keep_skin(b, fit, neck_open)

KNEE = 0.50

def gown_bones(fit):
    global KNEE
    KNEE = fit.knee
    """Two bones to each side of a long skirt, turning at the hip and the knee so that it can sit."""
    bones = {}
    for d in "fblr":
        top = fit.axis(fit.hip)
        knee = np.array([0.0, top[1], fit.knee])
        bones[f"skirt_{d}1"] = (top, knee, "pelvis")
        bones[f"skirt_{d}2"] = (knee, np.array([0.0, top[1], fit.ankle]), f"skirt_{d}1")
    return bones

def skirt_weights(V, waist, hip):
    d = paint.smooth(hip + 0.06, 0.55, V[:, 2])
    low = paint.smooth(KNEE + 0.09, KNEE - 0.07, V[:, 2])
    rel = V[:, :2] - [0.0, 0.0]
    ang = np.arctan2(rel[:, 0], -rel[:, 1])
    W = {}
    lobes = {"f": np.maximum(0, np.cos(ang)) ** 2, "b": np.maximum(0, -np.cos(ang)) ** 2,
             "l": np.maximum(0, np.sin(ang)) ** 2, "r": np.maximum(0, -np.sin(ang)) ** 2}
    top = paint.smooth(hip + 0.07, hip - 0.07, V[:, 2])
    W["pelvis"] = 1 - top * 0.9
    for k, w in lobes.items():
        W[f"skirt_{k}1"] = top * 0.9 * w * (1 - low)
        W[f"skirt_{k}2"] = top * 0.9 * w * low
    return W

def linen(colour):
    def f(q):
        col, r, met, h = motifs.fabric(colour, 0.8, 0.7)(q)
        fine = np.sin(q["X"] * TAU * 55 + np.sin(q["Y"] * 90) * 1.2)
        return col * (0.93 + 0.09 * fine)[..., None], r, met, h + fine
    return f

def lace_paint():
    def f(q):
        col, r, met, h = motifs.fabric((0.86, 0.81, 0.70), 0.8)(q)
        g = np.abs(np.sin(q["X"] * TAU * 80))
        return col * (0.85 + 0.2 * g)[..., None], r, met, h + g * 2
    return f

def fur(colour):
    def f(q):
        P = q["P"].reshape(-1, 3)
        a = paint.noise3(P * [1, 1, 0.4], 500, 95).reshape(q["X"].shape)
        b = paint.noise3(P, 140, 96).reshape(q["X"].shape)
        return np.array(colour, np.float32) * (0.62 + 0.55 * a + 0.2 * b)[..., None], 0.95, 0.0, a * 3
    return f

def hang_sleeve(A, L, G, b, fit, s, i):
    """A wide sleeve that opens from the elbow; its long side falls behind the hand, lined in pale silk."""
    sgn = 1 if s == "l" else -1
    sho, elb, wri = (b.bones[f"{n}_{s}"][0] for n in ("upperarm", "forearm", "hand"))
    fore = wri - elb
    n, nt = 10, 24
    th = np.linspace(0, TAU, nt + 1)
    start = elb + (sho - elb) * 0.22
    out_rows = []
    for j in range(n):
        k = j / (n - 1)
        p = start + (elb - start) * min(1, k / 0.3) if k < 0.3 else elb + fore * 0.80 * (k - 0.3) / 0.7
        axis = cloth.norm((elb - start) if k < 0.3 else fore)
        back = np.array([0, 1.0, 0]) - axis * axis[1]
        back = cloth.norm(back)
        side = np.cross(axis, back)
        opening = paint.smooth(0.15, 1.0, k)
        row = []
        for t in th:
            # t = 0 lies behind the arm, where the cloth hangs longest
            c, sn = np.cos(t), np.sin(t)
            hang = max(0.0, c) ** 1.5
            r = 0.050 + 0.055 * opening
            # the weight of the cloth draws it straight down behind the wrist, in flutes that deepen toward the hem
            drop = 0.40 * opening ** 1.6 * hang
            ripple = (0.010 + 0.012 * hang) * opening * np.sin(t * 9 + i)
            q = p + back * (c * (r * (1 - 0.30 * hang * opening) + ripple) + drop * 0.10) + side * sn * (r * (1 - 0.20 * opening) + ripple) + np.array([0, 0, -1.0]) * drop
            row.append(q)
        out_rows.append(row)
    P = np.array(out_rows)
    s_ = s
    def w(V):
        arm = fit.table(b.nearest_weights(V, lambda d: str(d) in (f"upperarm_{s_}", f"forearm_{s_}")))
        # the long fall follows its own bone, so it can hang under a raised arm
        past = (V - wri) @ cloth.norm(fore)
        t = paint.smooth(-0.05, 0.13, past)
        W = {k: v * (1 - t) for k, v in arm.items()}
        W[f"cloak_sleeve_{s_}"] = t
        return W
    A.add(f"hang_{s}", P, (1024 + i * 512, 320, 512, 256), trim(RED, 0.032, 0.006, ("DB",), velvet(RED, cell=0.11)), w)
    centre = P.mean(1, keepdims=True)
    # the lining lies a finger's breadth inside the velvet and is carried by the same bones, so neither shows through
    round_ = np.gradient(P, axis=1)
    round_[:, 0] = round_[:, -1] = P[:, 1] - P[:, -2]
    normal = np.cross(np.gradient(P, axis=0), round_)
    normal /= np.linalg.norm(normal, axis=-1, keepdims=True) + 1e-9
    normal *= np.sign((normal * (P - centre)).sum(-1).mean())
    inner = P - normal * np.linspace(0.004, 0.013, n)[:, None, None]
    L.add(f"lining_{s}", inner, (i * 512, 384, 512, 320), linen(CREAM), lambda V: w(P.reshape(-1, 3)))
    rim = np.array([P[-2] + (P[-2] - centre[-2]) * 0.03, P[-1] + (P[-1] - centre[-1]) * 0.05, P[-1] + cloth.norm(fore) * 0.012,
                    inner[-1], inner[-2]])
    L.add(f"fur_{s}", rim, (i * 512, 704, 512, 64), fur((0.82, 0.76, 0.64)), w)

def jewel(G, name, at, r, rect, colour, weights, squash=1.0, rough=0.15, metal=0.0):
    P = F.sweep(cloth.along([at + [0, 0, r * squash], at - [0, 0, r * squash]], 5), [r * 0.15, r * 0.82, r, r * 0.82, r * 0.15], 7)
    def paint_(q):
        return np.array(colour, np.float32) * np.ones(q["X"].shape + (1,), np.float32), rough, metal, q["X"] * 0
    G.add(name, P, rect, paint_, weights)

def girdle(G, A, fit, b, waist, skirt):
    th = np.linspace(0, TAU, 49)
    def z_of(t):
        return waist - 0.085 * max(0.0, np.cos(t)) ** 6
    def radius(t, z):
        r = fit.ring(fit.torso, z, t)
        j = int(np.clip((skirt[0, 0, 2] - z) / (skirt[0, 0, 2] - skirt[-1, 0, 2]) * (len(skirt) - 1), 0, len(skirt) - 1))
        i = int(round(((t + np.pi) % TAU) / TAU * (skirt.shape[1] - 1)))
        rs = np.linalg.norm((skirt[j, i] - fit.axis(max(z, fit.hip)))[:2])
        return max(r + 0.014, rs + 0.004)
    rows = [[fit.axis(z_of(t) + dz) + cloth.direction(t) * (radius(t, z_of(t) + dz) + 0.006) for t in th] for dz in (0.013, 0.0, -0.013)]
    G.add("girdle", np.array(rows), (0, 0, 512, 48), links(), fit.torso_weights)
    pel = lambda V: {"pelvis": np.ones(len(V))}
    pel = lambda V: {"pelvis": np.ones(len(V))}
    front = fit.axis(z_of(0)) + cloth.direction(0) * (radius(0, z_of(0)) + 0.012)
    jewel(G, "clasp", front, 0.019, (0, 48, 64, 64), (0.62, 0.46, 0.20), pel, rough=0.35, metal=1.0)
    jewel(G, "stone", front + [0, -0.013, 0], 0.008, (64, 48, 64, 64), (0.30, 0.02, 0.04), pel)
    # the long end of the girdle falling down the front of the skirt
    chain = []
    for z in np.linspace(z_of(0) - 0.02, 0.45, 18):
        chain.append(fit.axis(max(z, fit.hip)) * [1, 1, 0] + [0, 0, z] + cloth.direction(0.06) * (radius(0.06, z) + 0.006))
    fall = np.array(chain)
    ribbon = np.array([[p + [-0.006, 0, 0], p + [0.0, -0.002, 0], p + [0.006, 0, 0]] for p in fall])
    G.add("fall", ribbon, (320, 48, 64, 208), links(vertical=True), lambda V: skirt_weights(V, waist, fit.hip))
    jewel(G, "drop", fall[-1] + [0, -0.004, -0.02], 0.015, (384, 48, 64, 64), (0.72, 0.55, 0.24), lambda V: skirt_weights(V, waist, fit.hip), 1.5, 0.3, 1.0)

def links(vertical=False):
    """Hinged gold plaques."""
    def f(q):
        a, c = (q["Y"], q["X"]) if vertical else (q["X"], q["Y"] - q["Y"].max() / 2)
        u = np.mod(a, 0.030) - 0.015
        plate = paint.smooth(0.0125, 0.0105, np.abs(u))
        ring = paint.smooth(0.0018, 0.0006, np.abs(np.hypot(u, c) - 0.0075))
        gem = paint.smooth(0.0045, 0.003, np.hypot(u, c))
        col = np.array((0.62, 0.46, 0.21), np.float32) * (0.45 + 0.55 * plate + 0.35 * ring)[..., None]
        col = paint.mix(col, (0.35, 0.03, 0.05), gem * (np.mod(a, 0.060) < 0.030))
        col = paint.mix(col, (0.86, 0.83, 0.74), gem * (np.mod(a, 0.060) >= 0.030))
        return col, 0.34, 1.0 - gem, plate * 2 + ring + gem * 2
    return f

def jewels(G, b, fit):
    """A fine chain with a pendant, and pearl drops at the ears."""
    bvh = b.bvh(lambda d: is_torso(d) or d == "neck")
    pts = []
    for t in np.linspace(-np.pi, np.pi, 48):
        dip = max(0.0, np.cos(t)) ** 6
        z = fit.neck + 0.014 - 0.085 * dip - 0.008 * max(0.0, np.cos(t))
        guess = fit.axis(z) + cloth.direction(t) * 0.085
        guess[1] += (fit.axis(fit.neck - 0.02)[1] - fit.axis(z)[1]) * (1 - dip)
        loc, n, _, _ = bvh.find_nearest(Vector(guess))
        pts.append(np.array(loc) + np.array(n) * 0.0016)
    q = np.array(pts)
    for _ in range(4):
        q[1:-1] = (q[:-2] + q[2:] + 2 * q[1:-1]) / 4
    pts = list(q)
    w = fit.near_weights(lambda d: is_torso(d))
    G.add("necklace", F.sweep(pts, 0.0014, 5), (448, 48, 64, 208), links(vertical=True), w)
    low = min(pts, key=lambda p: p[2])
    jewel(G, "pendant", low + [0, -0.004, -0.012], 0.008, (0, 112, 64, 64), (0.72, 0.55, 0.24), w, 1.4, 0.3, 1.0)
    jewel(G, "pendant_drop", low + [0, -0.004, -0.028], 0.006, (64, 112, 64, 64), (0.88, 0.85, 0.78), w)
    head = b.bones["head"]
    from body import BASE
    from skin import mask
    ids, uvs = zip(*[(i, t) for f, tc in BASE.faces["body"] for i, t in zip(f, tc)])
    ears = np.array(ids)[mask("ears", BASE.uv[list(uvs)]) > 0.5]
    for k, side in enumerate((1, -1)):
        E = b.v[ears[b.v[ears, 0] * side > 0]]
        lobe = E[E[:, 2].argmin()] + [side * 0.003, -0.002, -0.004]
        hw = lambda V: {"head": np.ones(len(V))}
        jewel(G, f"stud{k}", lobe, 0.0038, (128, 112, 64, 64), (0.72, 0.55, 0.24), hw, rough=0.3, metal=1.0)
        jewel(G, f"pearl{k}", lobe + [0, 0, -0.018], 0.0068, (192, 112, 64, 64), (0.90, 0.87, 0.80), hw, 1.35)
