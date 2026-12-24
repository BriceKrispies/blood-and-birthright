"""Clothes for everyone who is not a lead, from one description: tunic or gown, legs, hat, and what they hold."""
import numpy as np
from mathutils import Vector
import cards, cloth, motifs, paint, scene, finery, fit as F
from body import is_torso, is_arm, is_leg
from edric import leather, steel, foot_shoe, bordered, mitred
from ysabel import skirt_weights, gown_bones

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
    emblem = {"heron": motifs.heron(0.0, 0.0, 0.34, sprays=False), "lion": motifs.banner_lion(0.0, 0.0, 0.245), None: None}[device or None]
    lines = motifs.banner_lion(0.0, 0.0, 0.245, details=True) if device == "lion" else None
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
        if emblem is not None:
            front = q["P"][..., 1] < 0
            m = emblem.sample(np.where(front, x, -x), z - zc)
            if device == "lion":      # red cloth applied to the gold and worked over with gold lines
                col = paint.mix(col, RED, m)
                col = paint.mix(col, GOLD, lines.sample(np.where(front, x, -x), z - zc) * m)
                return col, r, met, h + band + m * 2
            return motifs.embroider(col, r, met, h + band, m, q)
        return col, r, met, h + band
    return f

def gathered(base, n=7, deep=0.20):
    """Soft folds down a cloth worn on the head."""
    def f(q):
        col, r, met, h = base(q)
        u, v = q["U"] * TAU, q["V"]
        s = (0.7 * np.sin(n * u + 2.2 * np.sin(v * 4 + u)) + 0.3 * np.sin(2.3 * n * u + 5 * v)) * paint.smooth(0.05, 0.4, v)
        edge = np.exp(-((q["DB"] - 0.007) / 0.0022) ** 2)      # the stitched hem
        return col * (1 + deep * s - 0.25 * edge)[..., None], r, met, h + s * 5 - edge * 3
    return f

def hemmed(shell, outward=0.0035):
    """Turn the lower edge in on itself, so cloth has a thickness."""
    low = shell[-1]
    out = cloth.norm((low - low[:-1].mean(0)) * [1, 1, 0])
    return np.concatenate([shell, [low + out * outward - [0, 0, 0.003], low - out * 0.002 - [0, 0, 0.001], low - out * 0.004 + [0, 0, 0.008]]])

def head_shell(b, edge_el, offset, top=1.50, drop=0.0, nt=44, ne=9):
    """A covering over the head. edge_el(theta): elevation of its lower edge; drop: cloth falling below that at the back."""
    eye = b.L["eyes"]
    centre = np.array([0.0, eye[1] + 0.085, eye[2] + 0.012])
    bvh = b.bvh(lambda d: d in ("head", "jaw", "neck"))
    th = np.linspace(0, TAU, nt + 1)
    rows = []
    for k in np.linspace(1, 0, ne):
        ds, rs = [], []
        for t in th:
            el = edge_el(t) + (top - edge_el(t)) * k
            ds.append(cloth.direction(t) * np.cos(el) + np.array([0, 0, np.sin(el)]))
            rs.append(min(cloth.reach(bvh, centre, ds[-1], 0.25) or 0.10, 0.135))
        # cloth bridges an ear instead of showing it
        ring = np.array(rs[:-1])
        wide = np.max([np.roll(ring, i) for i in range(-3, 4)], 0)
        ring = np.maximum(ring, np.mean([np.roll(wide, i) for i in range(-4, 5)], 0))
        row = [centre + d * (r + offset) for d, r in zip(ds, np.append(ring, ring[0]))]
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

def fold_wave(theta, k):
    """Deep irregular folds round a skirt, -1 in the valley to 1 on the ridge; k runs from waist to hem."""
    main = np.sin(9 * theta + 1.1 * np.sin(3 * theta + 0.7) + 0.6 * k)
    return 0.78 * np.sign(main) * np.abs(main) ** 0.55 + 0.22 * np.sin(17 * theta + 2.0 + 4.0 * k)

def hanging(base, waist, hem, hip):
    """Folds painted and raised into a skirt: hanging from gathers at the waist, crumpled across the lap."""
    def f(q):
        col, r, met, h = base(q)
        x, y, z = q["P"][..., 0], q["P"][..., 1], q["P"][..., 2]
        th = np.arctan2(x, -y)
        k = np.clip((waist - z) / max(waist - hem, 0.05), 0, 1)
        s = fold_wave(th, k) * (0.35 + 0.65 * paint.smooth(0.0, 0.6, k))
        s = s + 0.55 * np.sin(31 * th + 1.5 * np.sin(5 * th)) * np.exp(-((z - waist) / 0.075) ** 2)
        lap = np.sin(z * 85 + 55 * np.abs(th) + 3.0 * np.sin(5.3 * th + z * 23)) * np.exp(-((z - hip + 0.08) / 0.07) ** 2) * np.maximum(0, np.cos(th)) ** 2
        s = s + 0.38 * lap * (0.5 + 0.5 * np.sin(7 * th + z * 31))
        col = col * np.clip(1.0 + 0.34 * s, 0.55, 1.35)[..., None]
        return col, r, met, h + s * 5.0
    return f

def creased(base):
    """A sleeve: long soft folds down it, and short deep ones in the crook of the elbow and above the wrist."""
    def f(q):
        col, r, met, h = base(q)
        u, v = q["U"] * TAU, q["V"]
        s = 0.45 * np.sin(3 * u + 7 * v + 1.3 * np.sin(2 * u))
        s = s + 0.55 * np.sin(v * 70 + 3.2 * np.sin(u) + 1.6 * np.sin(2 * u + 2)) * np.exp(-((v - 0.52) / 0.09) ** 2) * (0.5 + 0.5 * np.sin(u + 0.6))
        s = s + 0.35 * np.sin(v * 95 - 2.6 * np.sin(u + 1)) * np.exp(-((v - 0.86) / 0.06) ** 2)
        s = s * paint.smooth(0.08, 0.22, v)
        col = col * np.clip(1.0 + 0.22 * s, 0.65, 1.28)[..., None]
        return col, r, met, h + s * 4.0
    return f

def cloth_of(spec, key, edge=None, edges=("DB",)):
    """The painter for a part of someone's clothes: their rich stuff if they have one, else dyed wool."""
    if spec.get("stuff") and (key == "body" or key not in spec):
        return finery.stuff(spec["stuff"], edge, edges)
    return wool(spec.get(key, spec["body"]), edge, edges)

def tailored(base, colour, waist, sh, laced):
    """The upper half of plain clothes: seams, an opening down the front with buttons or lacing, the pull of the cloth
    from arm to arm and its gathers over the belt, and a worn, paler front."""
    colour = np.array(colour, np.float32)
    grey = colour.mean()
    trim_ = colour * 0.35 if grey > 0.22 else colour * 0.6 + np.array((0.16, 0.115, 0.06), np.float32)
    def f(q):
        col, r, met, h = base(q)
        x, y, z = q["P"][..., 0], q["P"][..., 1], q["P"][..., 2]
        th, front = np.arctan2(x, -y), (y < 0.02).astype(np.float32)
        up = np.clip((z - waist) / (sh - waist), 0, 1.2)
        # gathers rising from the belt, and folds drawn between the armpits
        s = 0.9 * np.sin(27 * th + 1.8 * np.sin(4 * th)) * np.exp(-np.clip(z - waist, 0, 1) / 0.055)
        s = s + 0.55 * np.sin(z * 58 + 9 * np.abs(x) * np.sign(0.5 - up) + 2.0 * np.sin(3 * th)) * np.exp(-((up - 0.62) / 0.20) ** 2) * paint.smooth(0.02, 0.12, np.abs(x))
        s = s + 0.40 * np.sin(6 * th + z * 14)
        col = col * np.clip(1.0 + 0.24 * s, 0.6, 1.35)[..., None]
        h = h + s * 4.0
        worn = paint.noise3(q["P"].reshape(-1, 3), 26, 131).reshape(x.shape)
        col = paint.mix(col, col * 1.35 + 0.012, paint.smooth(0.55, 0.85, worn) * 0.45 * front)
        def seam(d):
            line = np.exp(-(d / 0.0022) ** 2)
            stitch = np.exp(-((d - 0.006) / 0.0016) ** 2) * (np.sin(z * 900) > 0)
            return line, stitch
        for d, k in ((np.abs(np.abs(th) - np.pi / 2) * 0.15, 0.55), (np.abs(x) + 9 * front, 0.6)):
            line, stitch = seam(d)
            col = col * (1 - 0.5 * k * line)[..., None]
            h = h - line * 5 * k
        if laced:       # a cord crossed over a slit, from the breast to the belt
            slit = np.exp(-(x / 0.0055) ** 2) * front * (up < 0.86)
            col = col * (1 - 0.72 * slit)[..., None]
            zig = np.abs(((z / 0.030) % 2) - 1) * 2 - 1
            cord = np.maximum(np.exp(-((x - zig * 0.016) / 0.0028) ** 2), np.exp(-((x + zig * 0.016) / 0.0028) ** 2)) * front * (up < 0.86)
            col = paint.mix(col, (0.55, 0.47, 0.33), cord * 0.9)
            h = h - slit * 6 + cord * 7
        else:           # one front laid over the other, and a row of buttons
            line, stitch = seam(x - 0.016)
            col = col * (1 - (0.60 * line + 0.0) * front)[..., None]
            col = paint.mix(col, trim_ * 1.4, stitch * front * 0.6)
            step = (z % 0.048) - 0.024
            button = paint.smooth(0.0085, 0.0062, np.hypot(x, step)) * front * (up < 1.02)
            ring = paint.smooth(0.0125, 0.0085, np.hypot(x, step + 0.002)) * front * (up < 1.02)
            col = paint.mix(col * (1 - 0.55 * ring)[..., None], trim_, button)
            h = h - line * front * 7 + button * 9
        return col, r, met, h
    return f

def armoured(base):
    """A steel vambrace over the lower half of the sleeve."""
    steel_ = finery.plate()
    def f(q):
        col, r, met, h = base(q)
        c2, r2, m2, h2 = steel_(dict(q, DB=(0.93 - q["V"]) * 0.6, Y=(q["V"] - 0.60) * 0.6, DL=q["X"] * 0 + 1, DR=q["X"] * 0 + 1))
        k = ((q["V"] > 0.60) & (q["V"] < 0.93)).astype(np.float32)
        r = np.broadcast_to(r, k.shape) * (1 - k) + r2 * k
        met = np.broadcast_to(met, k.shape) * (1 - k) + m2 * k
        return col * (1 - k[..., None]) + c2 * k[..., None], r, met, h * (1 - k) + h2 * k
    return f

def outfit(b, out, P):
    spec = P["wear"]
    name = P["name"]
    fit = F.Fit(b)
    bones = gown_bones(fit)
    A = cloth.Atlas(f"{name}_cloth_wool", out, 1024, rough=0.92)
    own = []        # further sheets of cloth beside the shared one
    jewels = []
    hip, sh, neck = fit.hip, fit.sh, fit.neck
    gown = P.get("gown", False)
    waist = hip + 0.13
    eye = b.L["eyes"]
    thick = spec.get("thick", 0.012)
    kid = 0.74 if b.height < 1.45 else 1.0       # a child's limbs fill a narrower sleeve

    # --- body of the garment
    nt = 26
    th = np.linspace(0, TAU, nt + 1)
    mid = sh - 0.10
    low = cloth.body_loft(fit.torso, [fit.axis(z) for z in (hip + 0.04, waist - 0.028, waist, waist + 0.028, waist + 0.075, (waist + 0.075 + mid) / 2, mid)], th, thick)
    girth = lambda t: fit.ring(fit.torso, waist, t) + thick
    def cinch(V, angles):
        """Draw rows of a garment in at the belt and let them swell just above and below it."""
        for row in V:
            z = row[0, 2]
            away = abs(z - waist)
            if away > 0.11:
                continue
            centre = fit.axis(z)
            for i, t in enumerate(angles):
                rel = (row[i] - centre) * [1, 1, 0]
                r = np.linalg.norm(rel)
                if away < 0.032:
                    want = girth(t) - 0.002
                else:
                    want = max(r, girth(t) + 0.009 * (1 - (away - 0.032) / 0.08))
                row[i] += rel / max(r, 1e-6) * (want - r)
    cinch(low, th)
    c = fit.axis(sh - 0.10)
    els = np.linspace(0.25, 1.02, 4)
    top = cloth.body_loft(fit.shoulders, [c] * len(els), th, thick + 0.001, up=els, passes=2)
    collar = []
    nb = b.bvh(lambda x: x == "neck")       # not the jaw, or a short neck's collar juts out under the chin
    yoke = b.bvh(lambda x: x in ("neck", "head", "jaw", "chest", "clavicle_l", "clavicle_r"))
    under = [np.array([0, b.bones["neck"][0][1], neck - 0.014]) + cloth.direction(t) * (min(cloth.reach(yoke, np.array([0, b.bones["neck"][0][1], neck - 0.014]), cloth.direction(t), 0.3) or 0.07, 0.135) + 0.018) for t in th]
    collar.append(under)
    for z, extra in ((neck + 0.004, 0.013), (neck + 0.022, 0.008)):
        ring = []
        cen = np.array([0, b.bones["neck"][0][1] * 0.5 + b.bones["head"][0][1] * 0.5 - 0.004, z])
        girths = cloth.fill([cloth.reach(nb, cen, cloth.direction(t), 0.2) for t in th[:-1]])
        for _ in range(4):
            girths = (np.roll(girths, 1) + np.roll(girths, -1) + 2 * girths) / 4
        for t, r in zip(th, np.append(girths, girths[0])):
            ring.append(cen + cloth.direction(t) * (min(r, 0.092 if z < neck + 0.01 else 0.080) + extra) + [0, 0, -0.024 * max(0, np.cos(t)) ** 4])
        collar.append(ring)
    A.add("body", np.concatenate([low, top, np.array(collar)])[::-1], (0, 0, 384, 384),
          mail() if spec.get("plate") else cloth_of(spec, "body", spec["edge"], ("Y",)) if spec.get("stuff") and spec.get("edge")
          else cloth_of(spec, "body") if spec.get("stuff") else tailored(cloth_of(spec, "body"), spec["body"], waist, sh, b.male < 0.5), fit.torso_weights)

    untrimmed = next(V for n_, V, *_ in A.pieces if n_ == "body").copy()

    # --- skirt of the tunic or gown
    hem = {"thigh": hip - 0.20, "knee": fit.knee + 0.02, "calf": fit.knee - 0.20, "floor": 0.015}[spec.get("length", "thigh")]
    nt2 = 54
    th2 = np.linspace(0, TAU, nt2 + 1)
    zz = np.concatenate([[waist + 0.02, waist - 0.02, waist - 0.065], np.linspace(waist - 0.13, hem, 6)])
    rows, prev = [], np.zeros(nt2 + 1)
    for j, z in enumerate(zz):
        k = max(0.0, (waist - z) / (waist - hem))
        r = np.array([fit.ring(fit.torso, max(min(z, waist - 0.02), hip - 0.2), t) for t in th2])
        r = np.maximum(r, prev)
        prev = r
        flare = (0.20 if gown else 0.07) * k ** 1.2
        pleat = fold_wave(th2, k) * (0.004 + (0.030 if gown else 0.015) * k ** 0.8)
        rows.append([fit.axis(z) + cloth.direction(t) * (r[i] + thick + 0.004 + flare + pleat[i]) for i, t in enumerate(th2)])
    skirt = np.array(rows)
    cinch(skirt, th2)
    robe = gown or spec.get("length") in ("floor", "calf")
    sw = (lambda V: skirt_weights(V, waist, hip)) if robe else (lambda V: fit.skirt_weights(V, hip + 0.09, hip - 0.10, 0.95))
    A.add("skirt", skirt, (0, 384, 1024, 320), hanging(cloth_of(spec, "skirt", spec.get("edge")), waist, hem, hip), sw)

    # --- arms, legs, feet
    for i, s in enumerate("lr"):
        sho, elb, wri = (b.bones[f"{n}_{s}"][0] for n in ("upperarm", "forearm", "hand"))
        inward = np.array([-0.045 if s == "l" else 0.045, 0, -0.01])
        path = np.concatenate([cloth.along([sho + inward * 0.8, sho, elb], 7), cloth.along([elb, elb + (wri - elb) * 0.97], 6)[1:]])
        radii = np.interp(np.linspace(0, 1, len(path)), [0, 0.12, 0.3, 0.55, 0.9, 1.0], [0.040, 0.052, 0.053, 0.046, 0.034, 0.032]) * kid
        if spec.get("stuff") and not spec.get("plate"):     # cut as the great cut theirs, not a plain tube
            u_ = np.linspace(0, 1, len(path))
            if P["body"]["male"]:        # a full upper sleeve gathered in above the elbow
                radii = radii * np.interp(u_, [0, 0.12, 0.30, 0.48, 0.55, 1.0], [1.0, 1.04, 1.34, 1.02, 0.96, 1.0])
            else:           # close above, opening wide at the wrist
                radii = radii * np.interp(u_, [0, 0.3, 0.55, 0.72, 0.9, 1.0], [1.08, 0.94, 0.96, 1.25, 1.85, 2.05])
        sleeve = cloth.tube(fit.arms[s], path, radii, 12, thick * 0.6)
        along_, round_ = np.linspace(0, 1, len(path))[:, None], np.linspace(0, TAU, sleeve.shape[1])[None, :]
        ripple = (np.exp(-((along_ - 0.52) / 0.11) ** 2) * np.sin(along_ * 75 + 2.4 * np.sin(round_)) * 0.004
                  + np.exp(-((along_ - 0.85) / 0.09) ** 2) * np.sin(along_ * 90 - round_) * 0.0022)
        sleeve = sleeve + cloth.norm(sleeve - path[:, None, :]) * ripple[..., None]
        ring = F.shoulder_join(b, s, next(V for n_, V, *_ in A.pieces if n_ == "body"), sleeve)
        arm_w = fit.near_weights(lambda d, s=s: (is_arm(d) or d in (f"clavicle_{s}", "chest")) and (not str(d)[-2:] in ("_l", "_r") or str(d).endswith("_" + s)))
        A.add(f"sleeve_{s}", sleeve, (384 + i * 160, 0, 160, 384), creased(cloth_of(spec, "sleeve", spec.get("edge"))) if not spec.get("plate") else armoured(mail()), arm_w)
        if not spec.get("stuff") and not spec.get("plate"):
            A.add(f"roll_{s}", F.sweep(ring, 0.0065 + thick * 0.15, 8, 0.8, ref=(0, -1, 0)), (768, 752 + i * 64, 128, 64), wool(spec.get("roll", spec["body"])), arm_w)
        h, kn, an = (b.bones[f"{n}_{s}"][0] for n in ("thigh", "shin", "foot"))
        legw = fit.near_weights(lambda d, s=s: (is_leg(d) and str(d).endswith("_" + s)) or d == "pelvis")
        if spec.get("length") != "floor":
            path = np.concatenate([cloth.along([h - [0, 0, 0.005], kn], 6), cloth.along([kn, an], 6)[1:]])
            radii = np.interp(np.linspace(0, 1, len(path)), [0, 0.25, 0.5, 0.7, 1], [0.07, 0.065, 0.048, 0.045, 0.032]) * kid
            T_ = cloth.tube(fit.leg[s], path, radii, 10, 0.004)
            T_[..., 0] = np.maximum(T_[..., 0], 0.004) if s == "l" else np.minimum(T_[..., 0], -0.004)
            A.add(f"leg_{s}", T_, (i * 128, 704, 128, 320), wool(spec.get("legs", (0.09, 0.08, 0.08))), legw)
            shaft = cloth.along([kn + (an - kn) * spec.get("boot", 0.45), an + [0, 0.005, -0.015]], 6)
            rr = np.interp(np.linspace(0, 1, 6), [0, 0.3, 0.8, 1], [0.052, 0.050, 0.038, 0.045]) * kid
            A.add(f"boot_{s}", cloth.tube(fit.leg[s], shaft, rr, 10, 0.010), (256 + i * 128, 704, 128, 224), leather(), legw)
        foot_shoe(A, b, fit, s, (256 + i * 128, 928, 128, 96), leather((0.075, 0.042, 0.024)))

    # --- belt
    rows = []
    for dz in (0.022, 0.0, -0.022):
        rows.append([fit.axis(waist + dz) + cloth.direction(t) * (girth(t) + (0.007 if dz == 0 else 0.003)) for t in th2])
    A.add("belt", np.array(rows), (512, 704, 384, 48), leather() if spec.get("belt") is None else wool(spec["belt"]), fit.torso_weights)

    # --- apron
    if spec.get("apron"):
        # its own smooth cloth, hung clear of the fullest pleat at each height
        angles = np.linspace(-0.62, 0.62, 9)
        heights = np.linspace(waist - 0.02, max(hem, 0.22) + 0.06, 9)
        radii = []
        for z in heights:
            j_ = int(np.clip(np.searchsorted(-zz, -z), 1, len(zz) - 1))
            k = (zz[j_ - 1] - z) / (zz[j_ - 1] - zz[j_])
            ring = skirt[j_ - 1] * (1 - k) + skirt[j_] * k
            rr = np.linalg.norm((ring - fit.axis(z)) * [1, 1, 0], axis=1)
            rows_t = th2
            radii.append([rr[np.abs(np.angle(np.exp(1j * (rows_t - t)))) < 0.30].max() for t in angles])
        radii = np.maximum.accumulate(np.array(radii), 0)
        rows = [[fit.axis(z) + cloth.direction(t) * (radii[j_, i_] + 0.012) for i_, t in enumerate(angles)] for j_, z in enumerate(heights)]
        A.add("apron", np.array(rows), (704, 0, 320, 384), wool(spec["apron"]), sw)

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
            if t_[2] == "lion":     # a device seen close needs pixels of its own
                if i == 0:
                    T = cloth.Atlas(f"{name}_tabard_wool", out, 1024, rough=0.92)
                    own.append(T)
                T.add(f"tabard_{nm}", rows, (i * 512, 0, 512, 1024), painter, lambda V: _blend(fit, V, hip))
            else:
                A.add(f"tabard_{nm}", rows, (704 + i * 160, 0, 160, 384), painter, lambda V: _blend(fit, V, hip))

    # --- a short cloak behind
    if spec.get("cloak"):
        angles = np.linspace(np.pi - (2.55 if spec.get("cope") else 1.3), np.pi + (2.55 if spec.get("cope") else 1.3), 29 if spec.get("cope") else 19)
        # laid over the shoulders as a dome, then falling from its edge
        centre = fit.axis(sh - 0.10)
        els_ = [1.0, 0.78, 0.55, 0.32, 0.12]
        R_ = np.array([[min(cloth.reach(fit.shoulders, centre, cloth.direction(t) * np.cos(e_) + np.array([0, 0, np.sin(e_)])) or 0.13, 0.235) for t in angles] for e_ in els_])
        R_ = cloth.relax(R_, 3, closed=False)
        rows = [[np.array([0, b.bones["neck"][0][1], neck + 0.012 - 0.03 * max(0.0, np.cos(t))]) + cloth.direction(t) * 0.082 for t in angles]]
        for e_, r_ in zip(els_, R_):
            rows.append([centre + (cloth.direction(t) * np.cos(e_) + np.array([0, 0, np.sin(e_)])) * (r_[i] + 0.022 + thick) for i, t in enumerate(angles)])
        edge_ = np.array(rows[-1])
        for k in np.linspace(0, 1, 7)[1:]:
            row = []
            for i, t in enumerate(angles):
                z = edge_[i][2] + (fit.knee + 0.05 - edge_[i][2]) * k
                r_ = np.hypot(edge_[i][0], edge_[i][1] - centre[1]) + 0.05 * k + np.sin(t * 9) * 0.022 * min(1, k * 3)
                row.append(np.array([0, centre[1], z]) + cloth.direction(t) * r_)
            rows.append(row)
        def cloak_w(V):
            k = paint.smooth(sh - 0.02, sh - 0.22, V[:, 2])
            W = {n_: v * (1 - k) for n_, v in fit.torso_weights(V).items()}
            low = paint.smooth(hip + 0.08, hip - 0.08, V[:, 2])
            W["cloak_c1"] = k * (1 - low)
            W["cloak_c2"] = k * low
            return W
        painter = (finery.stuff("cope_brocade", (0.74, 0.52, 0.18), ("DB", "DL", "DR"), 0.085) if spec.get("cope")
                   else wool(spec["cloak"], spec.get("edge"), ("DB", "DL", "DR")))
        A.add("cloak", np.array(rows), (704, 0, 320, 384), painter, cloak_w)
        back = fit.axis(sh)[1] + 0.13
        bones["cloak_c1"] = (np.array([0.0, back, sh - 0.04]), np.array([0.0, back + 0.03, hip]), "chest")
        bones["cloak_c2"] = (np.array([0.0, back + 0.03, hip]), np.array([0.0, back + 0.05, fit.knee]), "cloak_c1")

    # --- marks of rank
    chest = lambda V: {"chest": np.ones(len(V))}
    shoulders_at = untrimmed.reshape(-1, nt + 1, 3)
    garment = untrimmed.reshape(-1, nt + 1, 3)
    cover = [cloth.grid_mesh(garment)]
    if spec.get("fur"):
        rows = []
        rng = np.random.RandomState(5)
        for j, out_ in ((1, 0.010), (2, 0.024), (3, 0.031), (4, 0.026), (5, 0.012)):     # a full roll, thick as the pelt is
            ring = shoulders_at[j]
            centre = np.stack([np.zeros(nt + 1), np.full(nt + 1, fit.axis(sh)[1]), ring[:, 2] - 0.03], -1)
            row = ring + cloth.norm(ring - centre) * (out_ + rng.rand(nt + 1)[:, None] * 0.004)
            row[:, 2] += (rng.rand(nt + 1) - 0.5) * (0.012 if j == 5 else 0.003)
            row[-1] = row[0]
            rows.append(row[2:-2])      # open at the throat, so that cloth and not fur lies under the chin
        A.add("fur_collar", np.array(rows), (896, 752, 128, 96), finery.fur(spec["fur"]), fit.torso_weights)
        # what lies on it sinks a little into the pelt and no further
        full = np.array(rows)
        cover.append(cloth.grid_mesh(full + cloth.norm(full - full.mean((0, 1)) + [0, 0, 0.10]) * 0.007))
        outward = lambda p: (p - [0, fit.axis(sh)[1], p[2] - 0.06])
        pelt = cards.Locks()
        P["fur_locks"] = (pelt, fit.torso_weights)
        finery.pelt(pelt, np.array(rows), spec["fur"], rng, 400 if spec.get("lapels") else 620)
        if spec.get("lapels"):      # the pelt turned back down the front of the gown
            for k_, side_ in enumerate((-1, 1)):
                band = []
                for k in np.linspace(0, 1, 7):      # short, narrowing to a point on the breast
                    z = sh - 0.015 - 0.185 * k
                    inner, width = 0.50 - 0.06 * k, 0.46 * (1 - 0.78 * k ** 1.8)
                    r = [fit.ring(fit.torso, min(z, sh - 0.1), (side_ * t) % TAU) + thick + 0.020 for t in (inner, inner + width / 2, inner + width)]
                    band.append([fit.axis(z) + cloth.direction(side_ * t) * q for t, q in zip((inner, inner + width / 2, inner + width), r)][::side_])
                band = np.array(band)
                cover.append(cloth.grid_mesh(band))
                finery.pelt(pelt, band, spec["fur"], rng, 90, length=0.030)
                A.add(f"lapel_{k_}", band, (320 - 64 * (k_ + 1) + 704, 0, 64, 384), finery.fur(spec["fur"]), fit.torso_weights)
    if spec.get("chain"):
        verts, faces = [], []
        for v_, f_ in cover:
            faces += [[i + len(verts) for i in q] for q in f_]
            verts += list(v_)
        tree_ = cloth.tree(verts, faces)
        centre = fit.axis(sh - 0.10)
        path, nrms = finery.collar_path(tree_, centre)
        gold = steel((0.80, 0.60, 0.22), 0.38)
        finery.links(A, path, nrms, fit.torso_weights, (896, 848, 128, 48), gold)
        low = path[0]
        n_ = nrms[0]
        A.add("medal", F.sweep(cloth.along([low + [0, 0, -0.030] + n_ * 0.002, low + [0, 0, -0.030] + n_ * 0.012], 4), [0.026, 0.026, 0.020, 0.002], 12, ref=(0, 0, 1)),
              (896, 848, 128, 48), gold, fit.torso_weights)
    if spec.get("plate"):
        # breast and back: plates of their own, cut out for the neck and the arms, over the mail
        B_ = cloth.Atlas(f"{name}_plate_wool", out, 1024, rough=0.4)
        own.append(B_)
        for i_, (nm, mid_, neck_dip, keel) in enumerate((("breast", 0.0, 0.056, 0.013), ("back", np.pi, 0.012, 0.0))):
            us, vs = np.linspace(-1, 1, 25), np.linspace(0, 1, 14)
            half_ = np.interp(vs, [0, 0.25, 0.50, 0.68, 0.84, 1.0], [1.42, 1.50, 1.44, 1.05, 0.80, 0.72])
            low_, reach_ = waist + 0.004, sh + 0.046 - waist
            Z = np.array([[low_ + (reach_ - neck_dip * np.exp(-(u * half_[-1] / 0.42) ** 2)) * v for u in us] for v in vs])
            R = np.array([[fit.ring(fit.torso, min(Z[j, i], sh - 0.03), (mid_ + us[i] * half_[j]) % TAU) for i in range(25)] for j in range(14)])
            R = cloth.relax(R, 6, closed=False)
            grid = []
            for j, v in enumerate(vs):
                row = []
                for i, u in enumerate(us):
                    a_ = us[i] * half_[j]
                    swell = np.sin(np.pi * min(1.0, 0.08 + v * 0.95)) ** 0.8
                    r_ = R[j, i] + thick + 0.010 + swell * (0.008 + keel * np.exp(-(a_ / 0.16) ** 2))
                    row.append(fit.axis(Z[j, i]) + cloth.direction(mid_ + a_) * r_)
                grid.append(row)
            grid = np.array(grid)
            grid[:, :, 1] = (grid[:, :, 1] + np.concatenate([grid[:1], grid[:-1]])[:, :, 1] + np.concatenate([grid[1:], grid[-1:]])[:, :, 1]) / 3
            inner = grid[-1] - (grid[-1] - fit.axis(sh)) * 0.05 - [0, 0, 0.008]        # the edge turned in: steel has a thickness
            grid = np.concatenate([grid, [inner]])
            B_.add(nm, grid[::-1], (i_ * 512, 0, 512, 640), finery.fluted(mid_, waist), fit.torso_weights)
            corners = [grid[13, 1], grid[13, 23]] if i_ == 0 else corners + [grid[13, 23], grid[13, 1]]
        c_ = fit.axis(sh - 0.10)
        for i_ in (0, 1):       # and a strap over each shoulder to hold the two together
            path = []
            for k in np.linspace(0, 1, 9):
                p = corners[i_] * (1 - k) + corners[i_ + 2] * k + [0, 0, 0.12 * np.sin(np.pi * k)]
                d = cloth.norm(p - c_)
                r_ = max((cloth.reach(fit.shoulders, c_, d) or 0.14) + thick + 0.009, 0 if 0 < k < 1 else np.linalg.norm(p - c_) + 0.002)
                path.append(c_ + d * r_)
            path = np.array(path)
            B_.add(f"strap_{i_}", np.stack([path - [0.013, 0, 0], path + [0, 0, 0.0025], path + [0.013, 0, 0]], 1), (512 + 128 * i_, 928, 128, 96), leather(), fit.torso_weights)
        # three lames hang from the waist over the skirt
        rings = []
        for k_ in range(3):
            for f_ in (0.0, 0.5, 1.0):
                z_ = waist - 0.012 - 0.036 * (k_ + f_ * 1.12)
                j_ = int(np.clip(np.searchsorted(-zz, -z_), 1, len(zz) - 1))
                m_ = (zz[j_ - 1] - z_) / (zz[j_ - 1] - zz[j_])
                ring = skirt[j_ - 1] * (1 - m_) + skirt[j_] * m_
                c_ = fit.axis(z_)
                rr = cloth.relax(np.linalg.norm((ring - c_) * [1, 1, 0], axis=1)[None, :], 8)[0]
                rings.append([c_ * [1, 1, 0] + [0, 0, z_] + cloth.direction(t) * (rr[i_] + 0.012 + 0.005 * f_ + 0.0012 * k_) for i_, t in enumerate(th2)])
        for k_ in range(3):
            B_.add(f"fauld_{k_}", np.array(rings[k_ * 3:k_ * 3 + 3]), (0, 640 + 96 * k_, 1024, 96), finery.lame(), sw)
        rows = []
        for j, out_ in ((0, 0.010), (1, 0.018), (2, 0.020)):
            ring = shoulders_at[j]
            centre = np.stack([np.zeros(nt + 1), np.full(nt + 1, fit.axis(sh)[1]), ring[:, 2] - 0.03], -1)
            rows.append(ring + cloth.norm(ring - centre) * out_)
        A.add("gorget", np.array(rows), (896, 896, 128, 128), finery.plate(), fit.torso_weights)
        for i_, s in enumerate("lr"):       # three lames to each shoulder
            sho, elb = b.bones[f"upperarm_{s}"][0], b.bones[f"forearm_{s}"][0]
            sgn = 1 if s == "l" else -1
            axis_ = cloth.norm(elb - sho)
            side = cloth.norm(np.cross(axis_, (0, 1.0, 0))) * -sgn
            front = cloth.norm(np.cross(side, axis_))
            pw = fit.near_weights(lambda d, s=s: d in (f"upperarm_{s}", f"clavicle_{s}"))
            for k_ in range(4):         # a domed cop over the joint, then plates that slide under one another
                lame = []
                shape = ((-0.052, 0.034), (-0.040, 0.060), (-0.018, 0.076), (0.012, 0.083), (0.034, 0.085)) if k_ == 0 else \
                    ((0.0, 0.074), (0.030, 0.080 - 0.002 * k_), (0.036, 0.082 - 0.002 * k_))
                for u_, r_ in shape:
                    c_ = sho + axis_ * (u_ + 0.030 * k_) + side * 0.003
                    lame.append([c_ + (side * np.cos(a_) + front * np.sin(a_)) * (r_ + thick * 0.55) for a_ in np.linspace(-2.25, 2.25, 15)])
                B_.add(f"pauldron_{s}{k_}", np.array(lame), (0, 928, 256, 96) if k_ == 0 else (256, 928, 256, 96), finery.plate() if k_ == 0 else finery.lame(), pw)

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
        shell, _ = head_shell(b, edge(0.55, -0.45, -0.55), 0.011 if P["body"]["male"] else 0.019)
        A.add("coif", hemmed(shell), rect, gathered(wool(spec["hat_colour"]), 5, 0.12), rigid)
    elif hat == "headcloth":
        shell, _ = head_shell(b, edge(0.66, -0.30, -0.42), 0.015, drop=0.12)
        A.add("headcloth", hemmed(shell), rect, gathered(wool(spec["hat_colour"])), rigid)
    elif hat == "hood":
        shell, _ = head_shell(b, edge(0.50, -0.55, -0.60), 0.024, drop=0.16)
        A.add("hood", hemmed(shell, 0.006), rect, gathered(wool(spec["hat_colour"]), 6, 0.28), rigid)
        # its cape: a loose roll about the throat, then cloth lying on the shoulders
        mid = np.array([0.0, fit.axis(sh)[1], sh - 0.06])
        rows = []
        for z_, out_, sink in ((0.018, 0.012, 0.030), (0.030, 0.022, 0.034), (0.026, 0.034, 0.036), (0.012, 0.040, 0.034)):
            c_ = np.array([0, b.bones["neck"][0][1] * 0.6 + b.bones["head"][0][1] * 0.4, neck + z_])
            rows.append([c_ + cloth.direction(t) * (0.064 + out_) + [0, 0, -sink * max(0, np.cos(t)) + 0.004 * np.sin(5 * t + z_ * 90)] for t in th2])
        for k, el in enumerate((0.95, 0.75, 0.56, 0.40)):
            rows.append([mid + (cloth.direction(t) * np.cos(el) + np.array([0, 0, np.sin(el)])) * ((cloth.reach(fit.shoulders, mid, cloth.direction(t) * np.cos(el) + np.array([0, 0, np.sin(el)])) or 0.15)
                         + 0.024 + 0.005 * np.sin(7 * t + k) * k / 3) for t in th2])
        rows = np.array(rows)
        rows[4:, :-1] = (np.roll(rows[4:, :-1], 1, 1) + np.roll(rows[4:, :-1], -1, 1) + 2 * rows[4:, :-1]) / 4
        rows[:, -1] = rows[:, 0]
        A.add("cape", rows, (704, 0, 320, 384), gathered(wool(spec["hat_colour"]), 7, 0.22), fit.torso_weights)
    elif hat in ("cap", "plumed"):
        shell, centre = head_shell(b, edge(0.58, 0.20, -0.05), 0.016 if hat == "plumed" else 0.021)
        # cloth gathered to the middle of the crown
        th_ = np.linspace(0, TAU, shell.shape[1])
        for j_, row in enumerate(shell[1:-1]):
            k_ = 1 - (j_ + 1) / (len(shell) - 1)       # 0 at the band, 1 at the top
            puff = np.sin(np.pi * min(1.0, k_ * 1.25)) ** 0.7        # full above the band, then flat, and slouched to one side
            row += cloth.norm((row - centre) * [1, 1, 0.15]) * (puff * (0.024 + 0.012 * np.sin(th_ - 0.4) + 0.0032 * np.sin(18 * th_ + 0.8 * np.sin(3 * th_))))[:, None]
            row[:, 2] -= puff * 0.010 * np.clip(np.sin(th_ - 0.4), 0, 1)
        shell[1:-1, -1] = shell[1:-1, 0]
        A.add("hat", shell, rect, wool(spec["hat_colour"]), rigid)
        rim = shell[-1]
        mid = rim[:-1].mean(0)
        outward = cloth.norm((rim - mid) * [1, 1, 0])
        width = 0.055 if hat == "plumed" else 0.022
        up_ = np.array([0, 0, 1.0])       # a rolled brim with a thickness, starting against the hair
        if hat == "cap":       # a turned-up band, soft crown spilling over it
            brim = np.array([rim - outward * 0.030 + up_ * 0.012, rim + outward * 0.006 + up_ * 0.001, rim + outward * 0.013 + up_ * 0.016, rim + outward * 0.014 + up_ * 0.034, rim + outward * 0.008 + up_ * 0.038, rim + outward * 0.002 + up_ * 0.030])
        else:
            brim = np.array([rim - outward * 0.010 - up_ * 0.001, rim + outward * width * 0.6 + up_ * 0.002, rim + outward * width + up_ * 0.016, rim + outward * (width - 0.001) + up_ * 0.021,
                         rim + outward * (width - 0.006) + up_ * 0.019, rim + outward * 0.004 + up_ * 0.008])
        A.add("brim", brim, (896, 704, 128, 48), wool(spec["hat_colour"], GOLD if spec.get("chain") or hat == "plumed" else tuple(min(1.0, c * 1.5 + 0.03) for c in spec["hat_colour"])), rigid)
        if hat == "plumed":
            top = shell[1].mean(0)
            start = rim[11] + [0, 0, 0.02]
            path = np.array([start + np.array([0.012 * k, 0.17 * k, 0.15 * np.sin(k * 2.3)]) for k in np.linspace(0, 1, 12)])
            A.add("plume", F.sweep(path, 0.004 + 0.030 * np.sin(np.pi * np.linspace(0.08, 0.96, 12)) ** 0.8, 8, 0.28, ref=(1, 0, 0)),
                  (896, 752, 128, 48), wool((0.80, 0.74, 0.64)), rigid)
    elif hat == "felt":         # a countryman's round hat, its brim turned up behind
        shell, centre = head_shell(b, edge(0.62, 0.28, 0.10), 0.013)
        crown_ = shell.copy()
        for row in crown_[1:]:
            row[:, 2] += 0.010
        crown_[0, :, 2] += 0.004
        rim, th_ = crown_[-1], np.linspace(0, TAU, shell.shape[1])
        out_ = cloth.norm((rim - rim[:-1].mean(0)) * [1, 1, 0])
        back = np.clip(-np.cos(th_), 0, 1)[:, None]
        up_ = np.array([0, 0, 1.0])
        wave = (0.004 * np.sin(3 * th_ + 0.7))[:, None] * up_
        brim = [rim + out_ * w_ + up_ * (h_ + b_ * back) + wave * k_ for w_, h_, b_, k_ in
                ((-0.004, 0.004, 0, 0), (0.020, -0.002, 0.006, 0.4), (0.046, -0.004, 0.030, 1), (0.056, 0.002, 0.046, 1.2), (0.055, 0.007, 0.048, 1.2), (0.030, 0.005, 0.016, 0.8), (0.0, 0.010, 0.004, 0))]
        A.add("hat", crown_, rect, wool(spec["hat_colour"]), rigid)
        A.add("brim", np.array(brim), (896, 704, 128, 48), wool(spec["hat_colour"]), rigid)
    elif hat == "mitre":
        mitre(A, own, b, fit, name, out, eye, rigid)
    elif hat == "net":
        shell, centre = head_shell(b, edge(0.80, 0.02, -0.30), 0.017)
        P["net"] = (shell, centre)
    elif hat == "veil":
        shell, centre = head_shell(b, edge(0.68, -0.20, -0.35), 0.017)
        A.add("veil_cap", shell, rect, finery.linen_veil(spec["hat_colour"]), rigid)
        rim = shell[-1]
        # the cloth falls from the rim, open about the face, and lies on the shoulders
        cols = [i for i in range(len(rim)) if np.cos(TAU * i / (len(rim) - 1)) < 0.45]
        mid = np.array([0.0, fit.axis(sh)[1], sh - 0.06])
        def lying(t, el):
            """On the shoulders and breast, a little above the gown, `el` up from level as seen from inside the chest."""
            d = cloth.direction(t) * np.cos(el) + np.array([0, 0, np.sin(el)])
            p = mid + d * ((cloth.reach(fit.shoulders, mid, d) or 0.14) + 0.038)
            out_ = np.hypot(p[0], p[1] - mid[1])
            return p + cloth.direction(t) * max(0.0, 0.098 - out_)
        rows = [[rim[i] for i in cols]]
        for k in np.linspace(0, 1, 5)[1:]:        # falling free from the rim to the neck
            rows.append([rim[i] * (1 - k) + lying(TAU * i / (len(rim) - 1), 0.85) * k for i in cols])
        for k in np.linspace(0, 1, 8)[1:]:        # then lying down over shoulder, breast and back, in shallow folds
            row = []
            for i in cols:
                t = TAU * i / (len(rim) - 1)
                c = np.cos(t)
                low = 0.66 - 0.85 * max(0.0, c) - 0.75 * max(0.0, -c) ** 2
                row.append(lying(t, 0.85 + (low - 0.85) * k) + cloth.direction(t) * 0.007 * np.sin(t * 11) * k)
            rows.append(row)
        def veil_w(V):
            k = paint.smooth(neck + 0.06, neck - 0.08, V[:, 2])
            W = {n_: v * k for n_, v in fit.torso_weights(V).items()}
            W["head"] = W.get("head", 0) + (1 - k)
            return W
        A.add("veil", np.array(rows), (704, 0, 320, 384), finery.linen_veil(spec["hat_colour"]), veil_w)
    elif hat == "helmet":
        centre = np.array([0.0, eye[1] + 0.088, eye[2] + 0.055])
        coif, _ = head_shell(b, edge(0.52, -0.75, -0.75), 0.008)
        A.add("mail_coif", coif, rect, mail(), rigid)
        wide = max((cloth.reach(b.bvh(lambda d: d in ("head", "jaw")), centre - [0, 0, 0.012], cloth.direction(t), 0.25) or 0.09) for t in np.linspace(0, TAU, 16)) + 0.011
        prof = [(0.004, 0.105), (0.040, 0.100), (0.072, 0.083), (0.094, 0.055), (0.103, 0.022), (0.106, 0.004), (0.140, -0.016), (0.158, -0.030)]
        prof = [(r_ * wide / 0.103, z_ + 0.014) for r_, z_ in prof]
        A.add("helmet", revolve(centre, prof, 28, 1.08), (896, 960, 128, 64), steel((0.52, 0.485, 0.43), 0.46), rigid)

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
        elif what == "basket":
            import anim, rig as R
            axis_w, palm_w = anim.BASKET
            # which way is down, seen from the hand as it will be carried
            q = (R.frame(axis_w, palm_w) @ R.frame(Vector(g["axis"]), Vector(P["palm"][s])).transposed()).to_quaternion()
            down = np.array((q.inverted() @ Vector((0, 0, -1)))[:])
            side = cloth.norm(np.cross(ax, down))
            handle = np.array([c + ax * x * 0.115 + down * 0.10 * (abs(x) ** 2) for x in np.linspace(-1, 1, 11)])
            A.add("handle", F.sweep(handle, radius, 8, ref=(0, 1, 0)), (896, 800, 128, 64), leather((0.30, 0.19, 0.08), False), hw)
            mouth = c + down * 0.10
            th_ = np.linspace(0, TAU, 21)
            bowl = np.array([[mouth + down * d_ + (ax * np.cos(t) * 0.135 + side * np.sin(t) * 0.10) * r_ for t in th_]
                             for d_, r_ in ((-0.012, 0.95), (0.0, 1.04), (0.05, 0.93), (0.11, 0.76), (0.115, 0.05))])
            A.add("basket", bowl, (896, 864, 128, 48), wicker(), hw)
            lid = np.array([[mouth + down * d_ + (ax * np.cos(t) * 0.135 + side * np.sin(t) * 0.10) * r_ for t in th_]
                            for d_, r_ in ((-0.045, 0.05), (-0.032, 0.6), (0.004, 0.96))])
            A.add("bread", lid, (896, 912, 128, 48), wool((0.62, 0.40, 0.18)), hw)
        else:       # a guard's polearm: the shaft runs down from the hand along the axis
            lo, hi = 1.02, 0.98
            A.add("shaft", F.sweep(cloth.along([c - ax * hi, c, c + ax * lo], 9), radius, 8, ref=(0, 1, 0)), (896, 800, 128, 64), leather((0.20, 0.12, 0.06), False), hw)
            tip = c - ax * hi
            A.add("blade", F.sweep(cloth.along([tip, tip - ax * 0.30], 7), [0.018, 0.034, 0.030, 0.022, 0.015, 0.008, 0.001], 8, 0.22, ref=(0, 1, 0)),
                  (896, 912, 128, 48), steel((0.55, 0.57, 0.60), 0.3), hw)

    objs = A.build(scale=spec.get("scale", 1.0), color_quality=50 if spec.get("stuff") else 76)
    for T_ in own:
        objs += T_.build(color_quality=82)
    objs += jewels
    if not (gown or spec.get("length") in ("floor", "calf")):
        bones = {k: v for k, v in bones.items() if not k.startswith("skirt_")}
    return objs, bones, {}, F.keep_skin(b, fit)

def fur_paint(colour):
    from ysabel import fur
    return fur(colour)

def mitre(A, own, b, fit, name, out, eye, rigid):
    """Two stiff peaked faces, one before and one behind, joined at the temples, soft silk folded between them; and two
    ribbons down the back."""
    T = cloth.Atlas(f"{name}_mitre_wool", out, 512, rough=0.8)
    own.append(T)
    centre = np.array([0.0, eye[1] + 0.088, eye[2] + 0.036])
    skull = b.bvh(lambda d: d in ("head", "jaw"))
    fitted = lambda t: max(cloth.reach(skull, centre + [0, 0, z], cloth.direction(t), 0.25) or 0.09 for z in (0.0, 0.012)) + 0.010
    high, half = 0.225, 0.47        # how tall, and where the sides begin to slope in
    us, vs = np.linspace(-1, 1, 17), np.linspace(0, 1, 13)
    faces = {}
    for way, mid in (("front", 0.0), ("back", np.pi)):
        grid = []
        for v in vs:
            row = []
            wide = 1.06 if v < half else 1.06 * (1 - ((v - half) / (1 - half)) ** 1.12) + 0.004
            for u in us:
                base = centre + cloth.direction(mid + u * np.pi / 2) * fitted(mid + u * np.pi / 2)
                lean = 1 - 0.62 * v ** 1.25
                # the bow of the brow flattens toward the point, and the face leans a little inward
                # and above the temples its sides draw away from the other face, up to the point
                part = max(0.0, (v - half) / (1 - half)) ** 0.8
                deep = (base[1] - centre[1]) * (1 - part) + np.cos(mid) * -fitted(mid) * part
                flat = centre[1] + deep * lean + (0.006 * np.sin(np.pi * v) * (1 - u * u)) * (-1 if way == "front" else 1)
                row.append([base[0] * wide * (1 + 0.05 * np.sin(np.pi * min(1, v / half) / 2)), flat, centre[2] + high * v])
            grid.append(row)
        faces[way] = np.array(grid)
    for i, (way, grid) in enumerate(faces.items()):
        T.add(f"mitre_{way}", grid[::-1], (i * 256, 0, 256, 320), mitre_paint(centre[2], high, half), rigid)
    # the silk between: from the sloping edge of one face to that of the other, sunk in the middle
    edge = lambda G: np.concatenate([G[5:, 0], G[-1:, 8], G[5:, -1][::-1]])
    f_, r_ = edge(faces["front"]), edge(faces["back"])
    f_, r_ = f_, r_[::-1] if np.sign(f_[0][0]) != np.sign(r_[0][0]) else r_
    fold = []
    for k in np.linspace(0, 1, 7):
        row = f_ * (1 - k) + r_ * k
        row[:, 2] -= np.sin(np.pi * k) * np.maximum(0, row[:, 2] - centre[2] - high * half * 0.72) * 0.92 + 0.002
        fold.append(row * [0.985, 1, 1])
    T.add("mitre_silk", np.array(fold), (0, 320, 256, 192), wool((0.42, 0.05, 0.05)), rigid)
    # ribbons, from the band at the back over the collar and down between the shoulders
    for i, s in enumerate((-1, 1)):
        start = centre + cloth.direction(np.pi - s * 0.33) * (fitted(np.pi - s * 0.33) + 0.003) + [0, 0, 0.004]
        rows = []
        for k in np.linspace(0, 1, 11):
            z = start[2] - 0.26 * k
            x = start[0] * (1 + 0.45 * k)
            hit = (cloth.reach(fit.shoulders, np.array([x, fit.axis(fit.sh)[1], min(z, fit.sh + 0.05)]), np.array([0, 1.0, 0]), 0.4) or 0.0) + 0.050
            lie = fit.axis(fit.sh)[1] + hit
            y = max(start[1] + 0.012 * np.sin(np.pi * min(1, k * 1.6)), lie if z < fit.sh + 0.08 else -9)
            w = 0.0155 + 0.004 * k
            rows.append([[x - w, y + 0.001, z], [x, y + 0.0035, z], [x + w, y + 0.001, z]])
        def falling(V):
            k = paint.smooth(fit.sh + 0.10, fit.sh, V[:, 2])
            return {"head": 1 - k, "chest": k}
        T.add(f"ribbon_{i}", np.array(rows), (256 + i * 128, 320, 128, 192), ribbon_paint(), falling)

def ribbon_paint():
    base = motifs.fabric((0.74, 0.69, 0.58), 0.8)
    def f(q):
        col, r, met, h = base(q)
        near = np.minimum(np.minimum(q["DL"], q["DR"]), q["DB"])
        band = ((near < 0.0035) | ((q["DB"] < 0.050) & (np.mod(q["DB"], 0.016) < 0.007))).astype(np.float32)
        fringe = (q["DB"] < 0.014) * (0.55 + 0.45 * np.sign(np.sin(q["X"] * 2600)))
        col = paint.mix(col, GOLD, band)
        col = np.where((q["DB"] < 0.014)[..., None], np.array(GOLD) * fringe[..., None], col)
        return col, 0.85 - 0.35 * band, band * 0.7, h + band * 3
    return f

def mitre_paint(z0, high, half):
    """White silk, a gold band about the brow and up the middle, gold cord along the slopes, a flower worked on each side."""
    base = motifs.fabric((0.80, 0.755, 0.65), 0.75)
    def f(q):
        col, r, met, h = base(q)
        x, z = np.abs(q["P"][..., 0]), q["P"][..., 2] - z0
        edge = np.minimum(q["DL"], q["DR"])
        gold = np.maximum((x < 0.0135), (z < 0.034)).astype(np.float32)
        gold = np.maximum(gold, ((edge < 0.0075) & (z > high * half)))
        rim = np.maximum(np.exp(-((x - 0.0125) / 0.0012) ** 2) * (z > 0.034), np.exp(-((np.abs(z - 0.0185) - 0.0145) / 0.0014) ** 2))
        dx, dz = x - 0.044, z - 0.078
        a, d = np.arctan2(dz, dx), np.hypot(dx, dz)
        flower = ((d < 0.0165 * (0.62 + 0.38 * np.abs(np.cos(2 * a)))) & (d > 0.0045)).astype(np.float32)
        weave = 0.86 + 0.14 * np.sign(np.sin((q["X"] + q["Y"]) * 1500) * np.sin((q["X"] - q["Y"]) * 1500))
        g = np.maximum(gold, flower)
        col = paint.mix(col, np.array(GOLD, np.float32), g) * np.where(g > 0, weave, 1.0)[..., None] * (1 - 0.35 * rim)[..., None]
        # stones set round the band and up the middle, red and blue by turns
        across = np.where(z < 0.034, q["X"], z - 0.018)
        off = np.where(z < 0.034, z - 0.0185, q["P"][..., 0])
        n_ = np.round(across / 0.031)
        stone = (((across - n_ * 0.031) / 0.0068) ** 2 + (off / 0.0056) ** 2 < 1) & (gold > 0) & ((z < 0.034) | (x < 0.0135))
        tone = np.where((np.mod(n_, 2) < 0.5)[..., None], np.array((0.45, 0.03, 0.04)), np.array((0.05, 0.10, 0.36)))
        col = np.where(stone[..., None], tone, col)
        return col, np.where(stone, 0.22, 0.80 - 0.38 * g), np.where(stone, 0.0, g * 0.75), h + g * 2.5 + stone * 5 + rim * 2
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
    up, down = fit.torso_weights(V), fit.skirt_weights(V, hip + 0.09, hip - 0.10, 0.95)
    k = paint.smooth(hip + 0.02, hip + 0.14, V[:, 2])
    out = {n: w * k for n, w in up.items()}
    for n, w in down.items():
        out[n] = out.get(n, 0) + w * (1 - k)
    return out

def wicker():
    def f(q):
        u = np.sin(q["X"] * TAU * 45) * np.sign(np.sin(q["Y"] * TAU * 55))
        col = np.array((0.36, 0.23, 0.10), np.float32) * (0.8 + 0.3 * u)[..., None]
        return col, 0.85, 0.0, u * 3
    return f

def mail():
    def f(q):
        u = np.sin(q["X"] * TAU * 95) * np.sin(q["Y"] * TAU * 95 + np.sin(q["X"] * TAU * 47) * 1.5)
        col = np.array((0.30, 0.31, 0.33), np.float32) * (0.75 + 0.35 * u)[..., None]
        return col, 0.5, 0.85, u * 2.5
    return f
