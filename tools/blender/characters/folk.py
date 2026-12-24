"""Clothes for everyone who is not a lead, from one description: tunic or gown, legs, hat, and what they hold."""
import numpy as np
from mathutils import Vector
import cloth, motifs, paint, fit as F
from body import is_torso, is_arm, is_leg
from edric import leather, steel, foot_shoe, bordered, mitred
from ysabel import skirt_weights

TAU = 2 * np.pi
GOLD = (0.66, 0.47, 0.22)
OCHRE = (0.62, 0.40, 0.09)
RED = (0.36, 0.045, 0.035)

def wool(colour, edge=None, edges=("DB",)):
    base = motifs.fabric(colour, 0.93, 1.3)
    def f(q):
        col, r, met, h = base(q)
        if edge is None:
            return col, r, met, h
        d, _ = mitred(q, edges)
        band = ((d > 0.006) & (d < 0.028)).astype(np.float32)
        return paint.mix(col, edge, band), r, met, h + band * 2
    return f

def party(a, b_, device=False, zc=0.0):
    """Quartered cloth for a tabard, optionally with the gold heron on it."""
    heron = motifs.heron(0.0, 0.0, 0.34, sprays=False) if device else None
    base = motifs.fabric((1.0, 1.0, 1.0), 0.9, 1.0)
    def f(q):
        col, r, met, h = base(q)
        x, z = q["P"][..., 0], q["P"][..., 2]
        q2 = ((x > 0) ^ (z > zc))[..., None]
        col = col * np.where(q2, np.array(a, np.float32), np.array(b_, np.float32))
        d, _ = mitred(q, ("DB", "DL", "DR"))
        band = ((d > 0.008) & (d < 0.028)).astype(np.float32)
        col = paint.mix(col, GOLD, band)
        r, met = np.full(x.shape, 0.9), band * 0.8
        if heron is not None:
            front = q["P"][..., 1] < 0
            m = heron.sample(np.where(front, x, -x), z - zc)
            return motifs.embroider(col, r, met, h + band, m, q)
        return col, r, met, h + band
    return f

def head_shell(b, edge_el, offset, top=1.50, drop=0.0, nt=28, ne=8):
    """A covering over the head. edge_el(theta): elevation of its lower edge; drop: cloth falling below that at the back."""
    eye = b.L["eyes"]
    centre = np.array([0.0, eye[1] + 0.085, eye[2] + 0.012])
    bvh = b.bvh(lambda d: d in ("head", "jaw", "neck"))
    th = np.linspace(0, TAU, nt + 1)
    rows = []
    for k in np.linspace(1, 0, ne):
        row = []
        for t in th:
            el = edge_el(t) + (top - edge_el(t)) * k
            d = cloth.direction(t) * np.cos(el) + np.array([0, 0, np.sin(el)])
            r = cloth.reach(bvh, centre, d, 0.25) or 0.10
            row.append(centre + d * (min(r, 0.135) + offset))
        rows.append(row)
    rows.insert(0, [centre + [0, 0, rows[0][0][2] - centre[2] + 0.004]] * (nt + 1))
    if drop:
        low = np.array(rows[-1])
        for k in (0.5, 1.0):
            row = []
            for i, t in enumerate(th):
                back = paint.smooth(0.2, -0.5, np.cos(t))
                row.append(low[i] + cloth.direction(t) * 0.035 * k * back + [0, 0, -drop * k * back])
            rows.append(row)
    return np.array(rows), centre

def revolve(centre, profile, nt=28, squash=1.0, tilt=0.0):
    """profile: (radius, height) pairs from the top down."""
    th = np.linspace(0, TAU, nt + 1)
    return np.array([[centre + np.array([np.sin(t) * r, -np.cos(t) * r * squash, z + tilt * -np.cos(t) * r]) for t in th] for r, z in profile])

def outfit(b, out, P):
    spec = P["wear"]
    name = P["name"]
    fit = F.Fit(b)
    A = cloth.Atlas(f"{name}_cloth_wool", out, 1024, rough=0.92)
    hip, sh, neck = fit.hip, fit.sh, fit.neck
    gown = P.get("gown", False)
    waist = hip + 0.13
    eye = b.L["eyes"]
    thick = spec.get("thick", 0.012)

    # --- body of the garment
    nt = 26
    th = np.linspace(0, TAU, nt + 1)
    low = cloth.body_loft(fit.torso, [fit.axis(z) for z in np.linspace(hip + 0.04, sh - 0.10, 6)], th, thick)
    c = fit.axis(sh - 0.10)
    els = np.linspace(0.25, 1.02, 4)
    top = cloth.body_loft(fit.shoulders, [c] * len(els), th, thick + 0.001, up=els, passes=4)
    collar = []
    nb = b.bvh(lambda x: x in ("neck", "head", "jaw"))
    for z, extra in ((neck + 0.004, 0.012), (neck + 0.022, 0.008)):
        ring = []
        for t in th:
            cen = np.array([0, b.bones["neck"][0][1] * 0.5 + b.bones["head"][0][1] * 0.5 - 0.004, z])
            r = cloth.reach(nb, cen, cloth.direction(t), 0.2) or 0.062
            ring.append(cen + cloth.direction(t) * (min(r, 0.070) + extra) + [0, 0, -0.024 * max(0, np.cos(t)) ** 4])
        collar.append(ring)
    A.add("body", np.concatenate([low, top, np.array(collar)])[::-1], (0, 0, 384, 384), wool(spec["body"]), fit.torso_weights)

    # --- skirt of the tunic or gown
    hem = {"thigh": hip - 0.20, "knee": fit.knee + 0.02, "calf": fit.knee - 0.20, "floor": 0.015}[spec.get("length", "thigh")]
    nt2 = 40
    th2 = np.linspace(0, TAU, nt2 + 1)
    zz = np.linspace(waist, hem, 8)
    rows, prev = [], np.zeros(nt2 + 1)
    for j, z in enumerate(zz):
        k = j / (len(zz) - 1)
        r = np.array([fit.ring(fit.torso, max(z, hip - 0.2), t) for t in th2])
        r = np.maximum(r, prev)
        prev = r
        flare = (0.20 if gown else 0.07) * k ** 1.2
        pleat = np.cos(th2 * 11 + 0.7) * (0.020 if gown else 0.010) * k + np.cos(th2 * 5) * 0.006 * k
        rows.append([fit.axis(z) + cloth.direction(t) * (r[i] + thick + 0.004 + flare + pleat[i]) for i, t in enumerate(th2)])
    skirt = np.array(rows)
    sw = (lambda V: skirt_weights(V, waist, hip)) if gown else (lambda V: fit.skirt_weights(V, hip + 0.06, hip - 0.2, 0.8))
    A.add("skirt", skirt, (0, 384, 1024, 320), wool(spec.get("skirt", spec["body"]), spec.get("edge")), sw)

    # --- arms, legs, feet
    for i, s in enumerate("lr"):
        sho, elb, wri = (b.bones[f"{n}_{s}"][0] for n in ("upperarm", "forearm", "hand"))
        inward = np.array([-0.045 if s == "l" else 0.045, 0, -0.01])
        path = np.concatenate([cloth.along([sho + inward * 0.8, sho, elb], 7), cloth.along([elb, elb + (wri - elb) * 0.97], 6)[1:]])
        radii = np.interp(np.linspace(0, 1, len(path)), [0, 0.12, 0.3, 0.55, 0.9, 1.0], [0.040, 0.062, 0.055, 0.047, 0.034, 0.032])
        A.add(f"sleeve_{s}", cloth.tube(fit.arms[s], path, radii, 12, thick * 0.6), (384 + i * 160, 0, 160, 384), wool(spec.get("sleeve", spec["body"]), spec.get("edge")),
              fit.near_weights(lambda d, s=s: (is_arm(d) or d in (f"clavicle_{s}", "chest")) and (not str(d)[-2:] in ("_l", "_r") or str(d).endswith("_" + s))))
        h, kn, an = (b.bones[f"{n}_{s}"][0] for n in ("thigh", "shin", "foot"))
        legw = fit.near_weights(lambda d, s=s: (is_leg(d) and str(d).endswith("_" + s)) or d == "pelvis")
        if not gown:
            path = np.concatenate([cloth.along([h + [0, 0, 0.05], kn], 6), cloth.along([kn, an], 6)[1:]])
            radii = np.interp(np.linspace(0, 1, len(path)), [0, 0.25, 0.5, 0.7, 1], [0.07, 0.065, 0.048, 0.045, 0.032])
            T_ = cloth.tube(fit.leg[s], path, radii, 10, 0.004)
            T_[..., 0] = np.maximum(T_[..., 0], 0.004) if s == "l" else np.minimum(T_[..., 0], -0.004)
            A.add(f"leg_{s}", T_, (i * 128, 704, 128, 320), wool(spec["legs"]), legw)
            shaft = cloth.along([kn + (an - kn) * spec.get("boot", 0.45), an + [0, 0.005, -0.015]], 6)
            rr = np.interp(np.linspace(0, 1, 6), [0, 0.3, 0.8, 1], [0.052, 0.050, 0.038, 0.045])
            A.add(f"boot_{s}", cloth.tube(fit.leg[s], shaft, rr, 10, 0.010), (256 + i * 128, 704, 128, 224), leather(), legw)
        foot_shoe(A, b, fit, s, (256 + i * 128, 928, 128, 96), leather((0.075, 0.042, 0.024)))

    # --- belt
    def belt(z, lift, height, painter):
        rows = []
        for dz in (height / 2, -height / 2):
            rows.append([fit.axis(z + dz) + cloth.direction(t) * (max(fit.ring(fit.torso, z + dz, t), fit.ring(fit.torso, z - 0.04, t)) + lift) for t in th2])
        A.add("belt", np.array(rows), (512, 704, 384, 48), painter, fit.torso_weights)
    belt(waist, thick + 0.022, 0.045, leather() if spec.get("belt") is None else wool(spec["belt"]))

    # --- apron
    if spec.get("apron"):
        cols = list(range(-5, 6))     # the front columns of the skirt itself, laid just over it
        rows = skirt[:-1][:, [c_ % nt2 for c_ in cols]].copy()
        centre = np.stack([np.zeros(rows.shape[:2]), np.full(rows.shape[:2], fit.axis(hip)[1]), rows[..., 2]], -1)
        rows += cloth.norm(rows - centre) * 0.012
        A.add("apron", rows, (704, 0, 320, 384), wool(spec["apron"]), sw)

    # --- tabard: a panel before and behind, cut from the shape of the garment under it and laid just over it
    if spec.get("tabard"):
        t_ = spec["tabard"]
        painter = party(t_[0], t_[1], t_[2], sh - 0.24)
        grids = {n: V for n, V, *_ in A.pieces}
        upper_, lower = grids["body"].reshape(-1, nt + 1, 3), grids["skirt"].reshape(-1, nt2 + 1, 3)
        for i, (mid, nm) in enumerate(((0.0, "front"), (np.pi, "back"))):
            angles = mid + np.linspace(-1.0, 1.0, 11)
            def pick(G, m):
                cols = np.array([G[:, int(np.floor((a_ % TAU) / TAU * m))] * (1 - ((a_ % TAU) / TAU * m) % 1)
                                 + G[:, int(np.floor((a_ % TAU) / TAU * m)) + 1] * (((a_ % TAU) / TAU * m) % 1) for a_ in angles])
                return cols.transpose(1, 0, 2)
            rows = np.concatenate([pick(upper_, nt)[1:], pick(lower, nt2)[1:6]])
            centre = np.stack([np.zeros(rows.shape[:2]), np.full(rows.shape[:2], fit.axis(sh - 0.2)[1]), rows[..., 2]], -1)
            rows = rows + cloth.norm(rows - centre) * 0.014
            A.add(f"tabard_{nm}", rows, (704 + i * 160, 0, 160, 384), painter,
                  lambda V: _blend(fit, V, hip))

    # --- a short cloak behind
    if spec.get("cloak"):
        angles = np.linspace(np.pi - 1.6, np.pi + 1.6, 19)
        rows = []
        for k, z in enumerate(np.concatenate([[neck + 0.01, sh + 0.02], np.linspace(sh - 0.08, fit.knee + 0.05, 8)])):
            if k == 0:
                rows.append([np.array([0, b.bones["neck"][0][1], z]) + cloth.direction(t) * 0.085 for t in angles])
                continue
            fall = max(0.0, (sh - z) / (sh - fit.knee))
            base = [cloth.reach(fit.shoulders, fit.axis(min(z, sh - 0.02)), cloth.direction(t)) or 0.16 for t in angles]
            rows.append([fit.axis(z) + cloth.direction(t) * (min(max(base[i], 0.17), 0.23) + 0.04 + 0.10 * fall + np.sin(t * 9) * 0.022 * min(1, fall * 3)) for i, t in enumerate(angles)])
        A.add("cloak", np.array(rows), (704, 0, 320, 384), wool(spec["cloak"], spec.get("edge"), ("DB", "DL", "DR")),
              lambda V: fit.torso_weights(V))

    # --- marks of rank
    chest = lambda V: {"chest": np.ones(len(V))}
    grids = {n: V for n, V, *_ in A.pieces}
    shoulders_at = grids["body"].reshape(-1, nt + 1, 3)
    if spec.get("fur"):
        rows = []
        for j, out_ in ((-3, 0.014), (-4, 0.030), (-5, 0.034), (-7, 0.018)):
            ring = shoulders_at[j]
            centre = np.stack([np.zeros(nt + 1), np.full(nt + 1, fit.axis(sh)[1]), ring[:, 2] - 0.03], -1)
            rows.append(ring + cloth.norm(ring - centre) * out_)
        A.add("fur_collar", np.array(rows), (896, 752, 128, 96), fur_paint(spec["fur"]), fit.torso_weights)
    if spec.get("chain"):
        tree_ = cloth.tree(shoulders_at.reshape(-1, 3), [f for _, f in [(0, q) for q in cloth.grid_mesh(shoulders_at)[1]]])
        pts = []
        for t in np.linspace(-np.pi, np.pi, 40):
            z = neck - 0.015 - 0.20 * max(0.0, np.cos(t)) ** 3
            d = cloth.direction(t)
            r = cloth.reach(tree_, fit.axis(z), d, 0.4) or 0.11
            pts.append(fit.axis(z) + d * (r + 0.040 if spec.get("fur") and z > sh - 0.11 else r + 0.012))
        A.add("chain", F.sweep(np.array(pts), 0.008 * (1 + 0.45 * np.cos(np.arange(40) * np.pi)), 6, 0.6), (896, 848, 128, 48), steel((0.80, 0.60, 0.24), 0.35), chest)
    if spec.get("plate"):
        rows = []
        for j, out_ in ((-1, 0.016), (-3, 0.022), (-4, 0.026), (-6, 0.028), (-7, 0.020)):
            ring = shoulders_at[j]
            centre = np.stack([np.zeros(nt + 1), np.full(nt + 1, fit.axis(sh)[1]), ring[:, 2] - 0.03], -1)
            rows.append(ring + cloth.norm(ring - centre) * out_)
        A.add("gorget", np.array(rows), (896, 896, 128, 128), steel((0.42, 0.43, 0.46), 0.34), fit.torso_weights)

    # --- what is on the head
    hat = spec.get("hat")
    rigid = lambda V: {"head": np.ones(len(V))}
    rect = (512, 752, 256, 272)
    def edge(front, side, back):
        def f(t):
            c_ = np.cos(t)
            return side + (front - side) * max(0.0, c_) ** 1.5 + (back - side) * max(0.0, -c_)
        return f
    if hat == "coif":
        shell, _ = head_shell(b, edge(0.55, -0.45, -0.55), 0.011)
        A.add("coif", shell, rect, wool(spec["hat_colour"]), rigid)
    elif hat == "headcloth":
        shell, _ = head_shell(b, edge(0.66, -0.30, -0.42), 0.015, drop=0.12)
        A.add("headcloth", shell, rect, wool(spec["hat_colour"]), rigid)
    elif hat == "hood":
        shell, _ = head_shell(b, edge(0.50, -0.55, -0.60), 0.024, drop=0.16)
        A.add("hood", shell, rect, wool(spec["hat_colour"]), rigid)
    elif hat in ("cap", "plumed"):
        shell, centre = head_shell(b, edge(0.58, 0.20, -0.05), 0.016)
        A.add("hat", shell, rect, wool(spec["hat_colour"]), rigid)
        rim = shell[-1]
        mid = rim[:-1].mean(0)
        outward = cloth.norm((rim - mid) * [1, 1, 0])
        width = 0.055 if hat == "plumed" else 0.022
        brim = np.array([rim, rim + outward * width * 0.6 + [0, 0, 0.004], rim + outward * width + [0, 0, 0.022]])
        A.add("brim", brim, (896, 704, 128, 48), wool(spec["hat_colour"], GOLD), rigid)
        if hat == "plumed":
            top = shell[1].mean(0)
            start = rim[7] + [0, 0, 0.02]
            path = np.array([start + np.array([0.012 * k, 0.17 * k, 0.15 * np.sin(k * 2.3)]) for k in np.linspace(0, 1, 12)])
            A.add("plume", F.sweep(path, 0.004 + 0.030 * np.sin(np.pi * np.linspace(0.08, 0.96, 12)) ** 0.8, 8, 0.28, ref=(1, 0, 0)),
                  (896, 752, 128, 48), wool((0.80, 0.74, 0.64)), rigid)
    elif hat == "mitre":
        centre = np.array([0.0, eye[1] + 0.088, eye[2] + 0.075])
        th_ = np.linspace(0, TAU, 25)
        rows = []
        for k in np.linspace(1, 0, 7):
            row = []
            for t in th_:
                peak = abs(np.cos(t)) ** 0.7       # two peaks, before and behind
                z = k * (0.085 + 0.085 * peak) if k > 0.5 else k * 0.17
                w = 0.100 * (1 - 0.15 * k)
                d_ = w * (1 - 0.82 * paint.smooth(0.45, 1.0, k))
                row.append(centre + np.array([np.sin(t) * w, -np.cos(t) * d_ * 1.12, z]))
            rows.append(row)
        A.add("mitre", np.array(rows), rect, mitre_paint(centre[2]), rigid)
        shell, _ = head_shell(b, edge(0.55, -0.35, -0.45), 0.007)
        A.add("skullcap", shell, (896, 704, 128, 48), wool((0.78, 0.74, 0.64)), rigid)
    elif hat == "net":
        shell, _ = head_shell(b, edge(0.80, 0.02, -0.30), 0.022)
        A.add("net", shell, rect, net_paint(spec["hat_colour"]), rigid)
    elif hat == "helmet":
        centre = np.array([0.0, eye[1] + 0.088, eye[2] + 0.055])
        coif, _ = head_shell(b, edge(0.52, -0.75, -0.75), 0.008)
        A.add("mail_coif", coif, rect, mail(), rigid)
        prof = [(0.004, 0.105), (0.040, 0.100), (0.072, 0.083), (0.094, 0.055), (0.103, 0.022), (0.106, 0.004), (0.140, -0.016), (0.158, -0.030)]
        A.add("helmet", revolve(centre, prof, 28, 1.08), (896, 960, 128, 64), steel((0.46, 0.47, 0.50), 0.42), rigid)

    # --- what is in the hands
    for s, (what, radius) in P.get("hold", {}).items():
        g = P["held"][s]
        c, ax = np.array(g["centre"]), np.array(g["axis"])     # ax runs from the forefinger to the little finger
        hw = lambda V, s=s: {f"hand_{s}": np.ones(len(V))}
        if what == "scroll":
            path = cloth.along([c - ax * 0.14, c + ax * 0.16], 3)
            A.add("scroll", F.sweep(path, radius, 12, ref=(0, 1, 0)), (896, 800, 128, 64), wool((0.82, 0.73, 0.55), RED, ("DL", "DR")), hw)
            for end in (-0.14, 0.16):
                A.add(f"knob{end}", F.sweep(cloth.along([c + ax * (end - 0.012), c + ax * (end + 0.012)], 4), [0.006, radius * 1.15, radius * 1.15, 0.006], 10, ref=(0, 1, 0)),
                      (896, 864, 128, 48), wool((0.25, 0.12, 0.05)), hw)
        else:       # a guard's polearm: the shaft runs down from the hand along the axis
            lo, hi = 1.02, 0.98
            A.add("shaft", F.sweep(cloth.along([c - ax * hi, c, c + ax * lo], 9), radius, 8, ref=(0, 1, 0)), (896, 800, 128, 64), leather((0.20, 0.12, 0.06), False), hw)
            tip = c - ax * hi
            A.add("blade", F.sweep(cloth.along([tip, tip - ax * 0.30], 7), [0.018, 0.034, 0.030, 0.022, 0.015, 0.008, 0.001], 8, 0.22, ref=(0, 1, 0)),
                  (896, 912, 128, 48), steel((0.55, 0.57, 0.60), 0.3), hw)

    objs = A.build(scale=spec.get("scale", 1.0))
    return objs, {}, {}, F.keep_skin(b, fit)

def fur_paint(colour):
    from ysabel import fur
    return fur(colour)

def mitre_paint(z0):
    base = motifs.fabric((0.82, 0.78, 0.68), 0.8)
    def f(q):
        col, r, met, h = base(q)
        x, z = q["P"][..., 0], q["P"][..., 2] - z0
        band = ((np.abs(x) < 0.012) | (z < 0.028) | (np.abs(z - 0.075 + np.abs(x) * 0.6) < 0.005)).astype(np.float32)
        return paint.mix(col, GOLD, band), np.full(x.shape, 0.6), band * 0.8, h + band * 3
    return f

def net_paint(hair_colour):
    def f(q):
        a, b_ = q["X"] * 42 + q["Y"] * 42, q["X"] * 42 - q["Y"] * 42
        line = np.maximum(np.abs(np.sin(a * np.pi)) < 0.22, np.abs(np.sin(b_ * np.pi)) < 0.22).astype(np.float32)
        col = np.tile(np.array(hair_colour, np.float32), q["X"].shape + (1,))
        return paint.mix(col, GOLD, line), 0.7 - 0.3 * line, line * 0.8, line * 3
    return f

def _blend(fit, V, hip):
    """Torso weights above the hips, the skirt's below, so the panel moves with what it lies on."""
    up, down = fit.torso_weights(V), fit.skirt_weights(V, hip + 0.06, hip - 0.2, 0.8)
    k = paint.smooth(hip + 0.02, hip + 0.14, V[:, 2])
    out = {n: w * k for n, w in up.items()}
    for n, w in down.items():
        out[n] = out.get(n, 0) + w * (1 - k)
    return out

def mail():
    def f(q):
        u = np.sin(q["X"] * TAU * 95) * np.sin(q["Y"] * TAU * 95 + np.sin(q["X"] * TAU * 47) * 1.5)
        col = np.array((0.30, 0.31, 0.33), np.float32) * (0.75 + 0.35 * u)[..., None]
        return col, 0.5, 0.85, u * 2.5
    return f
