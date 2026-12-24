"""Edric's clothes: hose and boots, a patterned doublet, two belts, a sword and the heron cloak."""
import numpy as np
from mathutils import Vector
import cloth, motifs, paint, fit as F
from body import is_torso, is_arm, is_leg

NAVY = (0.062, 0.112, 0.200)
BLUEGREY = (0.125, 0.150, 0.235)
FIGURE = (0.230, 0.245, 0.310)
LEATHER = (0.085, 0.043, 0.024)
TAU = 2 * np.pi

def leather(colour=LEATHER, stitched=True):
    def f(q):
        P = q["P"].reshape(-1, 3)
        a = paint.noise3(P, 420, 81).reshape(q["X"].shape)
        b = paint.noise3(P, 60, 82).reshape(q["X"].shape)
        col = np.array(colour, np.float32) * (0.75 + 0.3 * a + 0.3 * b)[..., None]
        height = a * 0.8
        if stitched:
            d = np.minimum(q["Y"], q["DB"])
            st = paint.smooth(0.0016, 0.0006, np.abs(d - 0.006)) * (np.sin(q["X"] * TAU * 180) > 0)
            col = paint.mix(col, (0.30, 0.20, 0.11), st)
            height = height + st
        return col, 0.5 + 0.2 * (1 - b), 0.0, height
    return f

def steel(colour=(0.55, 0.54, 0.52), rough=0.32):
    def f(q):
        P = q["P"].reshape(-1, 3)
        a = paint.noise3(P, 300, 83).reshape(q["X"].shape)
        return np.array(colour, np.float32) * (0.8 + 0.4 * a)[..., None], rough + 0.15 * a, 1.0, a * 0.3
    return f

def mitred(q, edges):
    """Distance to the nearest of the named edges and how far along that edge, so borders turn corners cleanly."""
    along = {"DB": q["X"], "DL": q["Y"], "DR": q["Y"], "Y": q["X"], "CF": q["Y"]}
    q = dict(q, CF=np.abs(q["X"]))
    d = np.stack([q[e] for e in edges])
    win = d.argmin(0)
    a = np.stack([along[e] for e in edges])
    return d.min(0), np.take_along_axis(a, win[None], 0)[0]

def bordered(ground, width=0.055, inset=0.012, edges=("DB",), base=None, period=0.07, colour=None):
    """A gold leaf border running parallel to the named edges."""
    tile = motifs.vine_tile(period, width)
    base = base or motifs.fabric(ground)
    def f(q):
        col, r, met, h = base(q)
        r, met = np.broadcast_to(r, q["X"].shape).copy(), np.broadcast_to(met, q["X"].shape).copy()
        d, along = mitred(q, edges)
        across = d - inset - width / 2
        m = tile.sample(np.mod(along, period), across) * (np.abs(across) < width / 2)
        return motifs.embroider(col, r, met, h, m, q, motifs.GOLD if colour is None else np.array(colour, np.float32))
    return f

# Edric's colours, and those his son wears when he has grown: brighter Vale blue, a white heron without
# leaves, a mantle of pale fur, leather over the doublet and a cloak cut short at the knee.
EDRIC_STYLE = dict(cloak=NAVY, thread=motifs.GOLD, heron=(0.80, 0.68, 0.43), heron_size=0.98, sprays=True, hem=0.52, half=1.98,
                   mantle=None, jerkin=None, hose=(0.030, 0.032, 0.045), heron_drop=0.47)
HUGH_STYLE = dict(EDRIC_STYLE, cloak=(0.055, 0.150, 0.390), thread=(0.80, 0.80, 0.76), heron=(0.90, 0.88, 0.80), heron_size=0.66,
                  sprays=False, hem=0.80, half=1.75, mantle=(0.62, 0.58, 0.50), jerkin=(0.20, 0.105, 0.045), hose=(0.085, 0.058, 0.040),
                  heron_drop=0.34)
S = EDRIC_STYLE

def outfit(b, out, P=None):
    global S
    S = HUGH_STYLE if (P or {}).get("style") == "hugh" else EDRIC_STYLE
    P0 = P          # the person; P is a grid of points further down
    fit = F.Fit(b)
    A = cloth.Atlas("edric_cloth_wool", out, 1024, rough=0.9)
    K = cloth.Atlas("edric_cloak_velvet", out, 1024, rough=0.9)
    G = cloth.Atlas("edric_gear", out, 1024, rough=0.5)
    hip, sh, neck = fit.hip, fit.sh, fit.neck
    waist = hip + 0.13

    # --- doublet: trunk rings, then rings closing over the shoulders to the collar
    nt = 40
    th = np.linspace(0, TAU, nt + 1)
    zs = np.linspace(hip + 0.03, sh - 0.10, 10)
    low = cloth.body_loft(fit.torso, [fit.axis(z) for z in zs], th, 0.011)
    c = fit.axis(sh - 0.10)
    els = np.linspace(0.22, 1.02, 5)
    top = cloth.body_loft(fit.shoulders, [c] * len(els), th, 0.012, up=els, passes=4)
    ncen = fit.axis(neck + 0.015)
    collar = []
    for z, extra in ((neck + 0.004, 0.012), (neck + 0.020, 0.007), (neck + 0.032, 0.008)):
        ring = []
        for t in th:
            d = cloth.direction(t)
            cen = np.array([0, b.bones["neck"][0][1] * 0.5 + b.bones["head"][0][1] * 0.5 - 0.004, z])
            r = cloth.reach(b.bvh(lambda x: x in ("neck", "head", "jaw")), cen, d, 0.2) or 0.062
            dip = 0.022 * max(0, np.cos(t)) ** 4 if z > neck + 0.01 else 0.0
            ring.append(cen + d * (min(r, 0.068) + extra) + [0, 0, -dip])
        collar.append(ring)
    G_ = np.concatenate([low, top, np.array(collar)])[::-1]
    A.add("doublet", G_, (0, 0, 640, 512),
          bordered(S["jerkin"], 0.026, 0.006, ("DB",), base=leather_cloth(S["jerkin"])) if S["jerkin"] else
          motifs.patterned(BLUEGREY, FIGURE, 0.06, tile_=motifs.lattice_tile(0.06)), fit.torso_weights)

    # --- pleated skirt of the doublet
    nt2 = 56
    th2 = np.linspace(0, TAU, nt2 + 1)
    rows = []
    prev = np.zeros(nt2 + 1)
    zz = np.linspace(waist, hip - 0.20, 10)
    for j, z in enumerate(zz):
        k = j / (len(zz) - 1)
        r = np.array([fit.ring(fit.torso, max(z, hip - 0.2), t) for t in th2])
        r = np.maximum(r, prev)
        prev = r
        pleat = np.cos(th2 * 14) * 0.011 * k ** 0.8 + np.cos(th2 * 5 + 1.3) * 0.005 * k
        rows.append([fit.axis(z) + cloth.direction(t) * (r[i] + 0.016 + 0.030 * k + pleat[i]) for i, t in enumerate(th2)])
    A.add("tunic_skirt", np.array(rows), (0, 512, 1024, 224), bordered(NAVY, 0.032, 0.008,
          base=leather_cloth(S["jerkin"]) if S["jerkin"] else motifs.patterned(BLUEGREY, FIGURE, 0.06, tile_=motifs.lattice_tile(0.06)), period=0.045),
          lambda V: fit.skirt_weights(V, hip + 0.09, hip - 0.08, 0.97))

    # --- sleeves
    for i, s in enumerate("lr"):
        sho, elb, wri = (b.bones[f"{n}_{s}"][0] for n in ("upperarm", "forearm", "hand"))
        inward = np.array([-0.05 if s == "l" else 0.05, 0, -0.01])
        path = np.concatenate([cloth.along([sho + inward * 0.8 + [0, 0, 0.005], sho, elb], 9),
                               cloth.along([elb, elb + (wri - elb) * 0.97], 9)[1:]])
        n = len(path)
        radii = np.interp(np.linspace(0, 1, n), [0, 0.12, 0.3, 0.5, 0.62, 0.9, 1.0], [0.040, 0.064, 0.058, 0.047, 0.050, 0.034, 0.031])
        P = cloth.tube(fit.arms[s], path, radii, 16, 0.006)
        # creases at the elbow and above the cuff
        T = cloth.norm(np.gradient(path, axis=0))
        k = np.linspace(0, 1, n)[:, None]
        a = np.linspace(0, TAU, 17)[None, :]
        wr = (np.exp(-((k - 0.5) / 0.09) ** 2) * np.sin(k * 140 + a * 2) * 0.006 + np.exp(-((k - 0.86) / 0.07) ** 2) * np.sin(k * 170 - a * 3) * 0.003)
        P = P + cloth.norm(P - path[:, None, :]) * wr[..., None]
        A.add(f"sleeve_{s}", P, (640 + i * 192, 0, 192, 512), motifs.patterned(BLUEGREY, FIGURE, 0.05, tile_=motifs.lattice_tile(0.05)),
              fit.near_weights(lambda d, s=s: (is_arm(d) or d in (f"clavicle_{s}", "chest")) and (not str(d)[-2:] in ("_l", "_r") or str(d).endswith("_" + s))))
        cuff = cloth.tube(fit.arms[s], cloth.along([elb + (wri - elb) * 0.86, elb + (wri - elb) * 1.0], 4), [0.036, 0.034, 0.033, 0.033], 16, 0.008)
        A.add(f"cuff_{s}", cuff, (640 + i * 192, 736, 192, 64), bordered(NAVY, 0.022, 0.004, period=0.035),
              fit.near_weights(lambda d, s=s: str(d) in (f"forearm_{s}", f"hand_{s}")))

    # --- hose and boots
    for i, s in enumerate("lr"):
        h, kn, an = (b.bones[f"{n}_{s}"][0] for n in ("thigh", "shin", "foot"))
        path = np.concatenate([cloth.along([h - [0, 0, 0.005], kn], 9), cloth.along([kn, an], 9)[1:]])
        radii = np.interp(np.linspace(0, 1, len(path)), [0, 0.25, 0.5, 0.7, 1], [0.07, 0.065, 0.048, 0.045, 0.032])
        P = cloth.tube(fit.leg[s], path, radii, 14, 0.004)
        # keep each leg on its own side of the middle
        P[..., 0] = np.maximum(P[..., 0], 0.004) if s == "l" else np.minimum(P[..., 0], -0.004)
        legw = fit.near_weights(lambda d, s=s: (is_leg(d) and str(d).endswith("_" + s)) or d == "pelvis")
        A.add(f"hose_{s}", P, (i * 256, 736, 256, 288), motifs.fabric(S["hose"]), legw)
        shaft_path = cloth.along([kn + (an - kn) * 0.18, an + [0, 0.005, -0.015]], 11)
        rr = np.interp(np.linspace(0, 1, 11), [0, 0.3, 0.8, 1], [0.055, 0.055, 0.038, 0.045])
        shaft = cloth.tube(fit.leg[s], shaft_path, rr, 14, 0.010)
        k = np.linspace(0, 1, 11)[:, None]
        shaft = shaft + cloth.norm(shaft - shaft_path[:, None, :]) * (np.exp(-((k - 0.82) / 0.1) ** 2) * np.sin(k * 190 + np.linspace(0, TAU, 15)[None, :] * 2) * 0.004)[..., None]
        G.add(f"boot_{s}", shaft, (i * 256, 0, 256, 384), leather(), legw)
        fold = cloth.tube(fit.leg[s], cloth.along([shaft_path[0] + [0, 0, 0.012], shaft_path[0] + (shaft_path[3] - shaft_path[0]) * 0.8], 3), [0.062, 0.064, 0.060], 14, 0.009)
        G.add(f"boot_top_{s}", fold, (i * 256, 384, 256, 96), leather((0.11, 0.058, 0.030)), legw)
        foot_shoe(G, b, fit, s, (512, i * 192, 256, 192), leather())

    # --- belts
    def belt(name, z_of, lift, height, rect, painter, bvh_rows):
        rows = []
        for dz in np.linspace(height / 2, -height / 2, 3):
            rows.append([fit.axis(z_of(t) + dz) + cloth.direction(t) * (bvh_rows(t, z_of(t) + dz) + lift) for t in th2])
        G.add(name, np.array(rows), rect, painter, fit.torso_weights)
    def over_skirt(t, z):
        return max(fit.ring(fit.torso, z, t), fit.ring(fit.torso, z - 0.04, t)) + 0.022
    belt("belt", lambda t: waist, 0.004, 0.048, (0, 512, 752, 64), leather(), over_skirt)
    belt("sword_belt", lambda t: waist - 0.055 - 0.035 * np.sin(t), 0.012, 0.030, (0, 576, 752, 48), leather((0.06, 0.032, 0.02)), over_skirt)
    front = fit.axis(waist) + cloth.direction(0.35) * (over_skirt(0.35, waist) + 0.008)
    side = cloth.norm(np.cross(cloth.direction(0.35), (0, 0, -1.0)))
    G.add("buckle", F.buckle(front, side, np.array([0, 0, 1.0]), 0.055, 0.058, 0.006), (768, 0, 128, 64), steel((0.75, 0.57, 0.27)), lambda V: {"pelvis": np.ones(len(V))})

    # --- sword hanging at the left hip, outside the cloak
    bones = cloak(K, G, b, fit, A.pieces[:2])
    if S.get("pelt"):
        P0["fur_locks"] = S.pop("pelt")
    sheet = K.pieces[0][1]
    theta = 1.95
    def outer(z):
        V = sheet - [0, fit.axis(z)[1], 0]
        near = (np.abs(V[:, 2] - z) < 0.10) & (np.abs(np.angle(np.exp(1j * (np.arctan2(V[:, 0], -V[:, 1]) - theta)))) < 0.25)
        return np.hypot(V[near, 0], V[near, 1]).max() if near.any() else 0.0
    far = max(over_skirt(theta, waist - 0.12) + 0.05, outer(waist - 0.1) + 0.03, outer(waist - 0.42) - 0.03)
    hang = fit.axis(waist - 0.12) + cloth.direction(theta) * far
    down = cloth.norm(np.array([0.06, 0.24, -0.96]))
    mouth = hang - down * 0.02
    tip = mouth + down * 0.66
    rigid = lambda V: {"pelvis": np.ones(len(V))}
    G.add("scabbard", F.sweep(cloth.along([mouth, tip], 12), np.interp(np.linspace(0, 1, 12), [0, 0.9, 1], [0.030, 0.021, 0.006]), 10, 0.38, ref=(1, 0, 0)),
          (768, 64, 128, 512), leather((0.055, 0.028, 0.018), False), rigid)
    for name, a_, b_, r in (("locket", 0.0, 0.075, 0.033), ("chape", 0.585, 0.655, 0.025)):
        G.add(name, F.sweep(cloth.along([mouth + down * a_, mouth + down * b_], 3), [r, r * 0.97, r * (0.95 if name == "locket" else 0.55)], 10, 0.42, ref=(1, 0, 0)),
              (896, 64 if name == "locket" else 192, 128, 128), steel((0.62, 0.50, 0.28)), rigid)
    grip_end = mouth - down * 0.135
    G.add("grip", F.sweep(cloth.along([mouth - down * 0.012, grip_end], 8), [0.015, 0.017, 0.0175, 0.017, 0.016, 0.015, 0.015, 0.014], 8),
          (896, 320, 128, 192), grip_wrap(), rigid)
    across = cloth.norm(np.cross(down, (1.0, 0, 0)))
    guard = np.array([mouth - down * 0.008 + across * x + down * (0.022 * (abs(x) / 0.1) ** 2) for x in np.linspace(-0.105, 0.105, 9)])
    G.add("guard", F.sweep(guard, np.interp(np.linspace(-1, 1, 9), [-1, -0.85, 0, 0.85, 1], [0.011, 0.007, 0.011, 0.007, 0.011]), 8), (896, 512, 128, 128), steel((0.66, 0.55, 0.30)), rigid)
    pom = grip_end - down * 0.022
    G.add("pommel", F.sweep(cloth.along([pom + down * 0.024, pom - down * 0.026], 7), [0.008, 0.023, 0.030, 0.031, 0.027, 0.018, 0.003], 12, 0.6, ref=(1, 0, 0)),
          (896, 640, 128, 128), steel((0.72, 0.57, 0.28)), rigid)
    hanger = np.array([fit.axis(waist - 0.02) + cloth.direction(theta) * (over_skirt(theta, waist - 0.02) + 0.02), mouth + down * 0.05])
    G.add("hanger", F.sweep(cloth.along(hanger, 4), 0.009, 6, 0.4), (768, 576, 128, 128), leather(stitched=False), rigid)

    sockets = {"socket_hip_l": (mouth, "pelvis")}
    objs = A.build(scale=0.5) + K.build() + G.build(scale=0.5)
    return objs, bones, sockets, F.keep_skin(b, fit)

def leather_cloth(colour):
    def f(q):
        col, r, met, h = motifs.fabric(colour, 0.6, 0.4)(q)
        grain = paint.noise3(q["P"].reshape(-1, 3), 260, 91).reshape(q["X"].shape)
        seam = np.exp(-((np.abs(np.mod(q["Xu"], 0.11) - 0.055) - 0.052) / 0.0022) ** 2)
        return col * (0.80 + 0.42 * grain - 0.25 * seam)[..., None], r, met, h + grain * 0.6 - seam * 1.5
    return f

def grip_wrap():
    def f(q):
        band = 0.5 + 0.5 * np.sin((q["Y"] * 260 + q["X"] * 60) * TAU / 1.6)
        col = np.array((0.07, 0.035, 0.02), np.float32) * (0.6 + 0.8 * band)[..., None]
        return col, 0.55, 0.0, band * 1.5
    return f

def foot_shoe(G, b, fit, s, rect, painter):
    """A closed shoe lofted from heel to toe around the foot."""
    from body import BASE
    ids = BASE.group_verts("body")
    P = b.v[ids]
    mine = np.array([str(d) in (f"foot_{s}", f"toe_{s}", f"shin_{s}") for d in b.dom[ids]])
    P = P[mine & (P[:, 2] < 0.11)]
    order = P[:, 1]
    y0, y1 = order.max() + 0.006, order.min() - 0.016
    n, nt = 11, 14
    rows = []
    for k in np.linspace(0, 1, n):
        y = y0 + (y1 - y0) * k
        band = P[np.abs(P[:, 1] - np.clip(y, order.min() + 0.012, order.max() - 0.012)) < 0.018]
        cx = (band[:, 0].min() + band[:, 0].max()) / 2
        half = (band[:, 0].max() - band[:, 0].min()) / 2 + 0.008
        high = min(band[:, 2].max() + 0.008, 0.105)
        close = np.interp(k, [0, 0.07, 0.85, 0.94, 1.0], [0.25, 1.0, 1.0, 0.72, 0.1])
        row = []
        for a in np.linspace(0, 2 * np.pi, nt + 1):
            x, z = np.sin(a), np.cos(a)
            x = np.sign(x) * abs(x) ** 0.75
            z = np.sign(z) * abs(z) ** 0.75
            row.append([cx + x * half * close, y, max(0.0, high * 0.5 + z * high * 0.5 * (close if z > 0 else 1.0))])
        rows.append(row)
    w = fit.near_weights(lambda d, s=s: str(d) in (f"foot_{s}", f"toe_{s}", f"shin_{s}"))
    G.add(f"shoe_{s}", np.array(rows), rect, painter, w)

def cloak(K, G, b, fit, under):
    """A heavy cloak hung by simulation, with a pointed capelet; three chains of cloth bones let it swing."""
    from body import BASE
    hip, sh, neck = fit.hip, fit.sh, fit.neck
    nt = 49
    half = S["half"]
    th = np.linspace(np.pi - half, np.pi + half, nt)
    u = (th - np.pi) / half        # -1 .. 1, back centre at 0
    centre = fit.axis(sh - 0.10)
    nape = np.array([0, b.bones["neck"][0][1] + 0.004, neck + 0.008])
    els = [1.00, 0.80, 0.58, 0.34, 0.10]
    R = np.array([[cloth.reach(fit.shoulders, centre, cloth.direction(t) * np.cos(e) + np.array([0, 0, np.sin(e)])) or 0.12 for t in th] for e in els])
    for k, e in enumerate(els):         # the arms hang by the side when it is worn, so it closes in beside them
        R[k] = np.minimum(R[k], 0.215 + 0.02 * e)
    R = cloth.relax(R, 4, closed=False)
    rows = [np.array([nape + cloth.direction(t) * (0.072 + 0.008 * abs(np.sin(t))) + [0, 0, -0.035 * paint.smooth(0.6, 1.0, abs(u[i]))]
                      for i, t in enumerate(th)])]
    for e, r in zip(els, R):
        rows.append(np.array([centre + (cloth.direction(t) * np.cos(e) + np.array([0, 0, np.sin(e)])) * (r[i] + 0.018) for i, t in enumerate(th)]))
    pinned = len(rows)
    last = rows[-1]
    r0 = np.hypot(last[:, 0], last[:, 1] - centre[1])
    z0 = last[:, 2]
    hem = S["hem"] + 0.03 * u ** 2
    hang = 20
    for j in range(1, hang + 1):
        k = j / hang
        z = z0 + (hem - z0) * k
        row = []
        for i, t in enumerate(th):
            # cut fuller toward the hem; the spare cloth gathers into folds as it falls
            body = cloth.reach(fit.torso, fit.axis(max(z[i], hip - 0.1)), cloth.direction(t)) or 0.1
            base = r0[i] + (max(body + 0.075, 0.22) - r0[i]) * paint.smooth(0.0, 0.35, k)
            full = 0.20 * k ** 0.9
            wave = np.sin(u[i] * 17.0) * 0.030 * min(1.0, k * 2.5) * (1 - 0.3 * np.exp(-(u[i] / 0.3) ** 2))
            row.append(np.array([0, centre[1], z[i]]) + cloth.direction(t) * (base + full + wave))
        rows.append(np.array(row))
    ids = BASE.group_verts("body")
    re = {i: n for n, i in enumerate(ids)}
    colliders = [(b.v[ids], [[re[i] for i in f] for f, _ in BASE.faces["body"] if not is_arm(b.dom[f[0]])])]
    colliders += [(V, faces) for _, V, faces, _, _ in under]
    P = cloth.drape(np.array(rows), pinned, colliders, frames=60, bending=1.2)

    # shade the valleys of the folds
    flat = np.hypot(P[..., 0], P[..., 1] - centre[1])
    mean = flat.copy()
    for _ in range(14):
        mean[:, 1:-1] = (mean[:, :-2] + mean[:, 2:] + mean[:, 1:-1]) / 3
    shade = np.clip(1.0 + (flat - mean) * 14, 0.55, 1.4)
    shade[:pinned] = 1.0

    heron = motifs.heron(0.0, 0.0, S["heron_size"], sprays=S["sprays"])
    base = bordered(S["cloak"], 0.050, 0.014, ("DB", "DL", "DR"), colour=S["thread"])
    zc = sh - S["heron_drop"]
    def painted(q):
        col, r, met, h = base(q)
        m = heron.sample(-q["X"], q["P"][..., 2] - zc) * (q["P"][..., 1] > centre[1])
        return motifs.embroider(col, r, met, h, m, q, np.array(S["heron"], np.float32))
    bone_x = (0.17, 0.0, -0.17)
    joints = [sh - 0.04, sh - 0.33, sh - 0.62, min(S["hem"] - 0.02, sh - 0.75)]
    def weights(V):
        z = V[:, 2]
        hang_w = paint.smooth(sh + 0.01, sh - 0.14, z)
        base_w = fit.table(b.nearest_weights(V, lambda d: d in ("chest", "clavicle_l", "clavicle_r", "neck", "spine2", "upperarm_l", "upperarm_r")))
        W = {k: v * (1 - hang_w) for k, v in base_w.items()}
        wl = paint.smooth(0.0, 0.17, V[:, 0])
        wr = paint.smooth(0.0, -0.17, V[:, 0])
        cols = {"l": wl, "c": 1 - wl - wr, "r": wr}
        seg1 = paint.smooth(joints[1] + 0.12, joints[1] - 0.12, z)
        seg2 = paint.smooth(joints[2] + 0.12, joints[2] - 0.12, z)
        for c, w in cols.items():
            W[f"cloak_{c}1"] = hang_w * w * (1 - seg1)
            W[f"cloak_{c}2"] = hang_w * w * seg1 * (1 - seg2)
            W[f"cloak_{c}3"] = hang_w * w * seg2
        return W
    K.add("cloak", P, (0, 0, 1024, 768), painted, weights, shade=shade)

    # capelet: a second layer over the shoulders, ending in a point between the blades
    cap = [rows[j] + cloth.norm(rows[j] - centre) * (0.009 + 0.001 * j) + [0, 0, 0.003] for j in range(5)]
    drop = sh - 0.075 - (0.07 if S["mantle"] else 0.17) * np.maximum(0, 1 - np.abs(u) / 0.75) ** 1.3 - 0.02 * np.abs(u)
    last = cap[-1]
    for k in (0.25, 0.5, 0.75, 1.0):
        row = []
        for i in range(nt):
            z = last[i][2] + (drop[i] - last[i][2]) * k
            col_z = P[:, i, 2]
            j = int(np.clip(np.searchsorted(-col_z[4:], -z) + 4, 5, len(P) - 1))
            a_, b_ = P[j - 1, i], P[j, i]
            t = np.clip((a_[2] - z) / max(a_[2] - b_[2], 1e-4), 0, 1)
            p = a_ + (b_ - a_) * t
            p[2] = z
            out = cloth.norm(p - [0, centre[1], p[2]])
            row.append(p + out * (0.011 + 0.007 * k * (1 + np.sin(u[i] * 23.0))))
        cap.append(np.array(row))
    cap = np.array(cap)
    if S["mantle"]:     # pale fur over the shoulders, ragged at its edge
        from folk import fur_paint
        thick = cap + cloth.norm(cap - centre) * 0.012
        K.add("capelet", thick, (0, 768, 1024, 256), fur_paint(S["mantle"]), weights)
        import cards, finery
        pelt = cards.Locks()
        finery.pelt(pelt, thick, S["mantle"], np.random.RandomState(9), 700, length=0.032)
        S["pelt"] = (pelt, weights)
    else:
        K.add("capelet", cap, (0, 768, 1024, 256), bordered(NAVY, 0.042, 0.010, ("DB", "DL", "DR"), period=0.06), weights)

    # a chain across the chest holds the two sides, with a boss at each end
    chest_w = lambda V: {"chest": np.ones(len(V))}
    ends = [cap[3][0] + [0.004, -0.010, 0], cap[3][-1] + [-0.004, -0.010, 0]]
    pts = []
    for k in np.linspace(0, 1, 27):
        p = ends[0] * (1 - k) + ends[1] * k
        p = p + [0, 0, -0.045 * np.sin(np.pi * k)]
        hit = fit.shoulders.ray_cast(Vector((p[0], -0.6, p[2])), Vector((0, 1, 0)), 1.2)
        if hit[0] is not None:
            p[1] = min(p[1], hit[0][1] - 0.026)
        pts.append(p)
    G.add("chain", F.sweep(np.array(pts), 0.0052 * (1 + 0.4 * np.cos(np.arange(27) * np.pi)), 6, 0.6), (0, 640, 512, 32), steel((0.80, 0.62, 0.28), 0.35), chest_w)
    for i_, p in enumerate(ends):
        G.add(f"brooch_{i_}", F.sweep(cloth.along([p + [0, 0.006, 0], p - [0, 0.012, 0]], 4), [0.020, 0.022, 0.015, 0.002], 12, 1.0, ref=(0, 0, 1)),
              (i_ * 128, 896, 128, 64), steel((0.80, 0.62, 0.28), 0.35), chest_w)

    bones = {}
    for c, x in zip("lcr", bone_x):
        parent = "chest"
        for k in range(3):
            def at(z):
                i = int(np.argmin(np.abs(P[6, :, 0] - x)))
                j = int(np.argmin(np.abs(P[:, i, 2] - z)))
                return np.array([x, P[j, i, 1], z])
            name = f"cloak_{c}{k+1}"
            bones[name] = (at(joints[k]), at(joints[k + 1]), parent)
            parent = name
    return bones
