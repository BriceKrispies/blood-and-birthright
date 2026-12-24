"""Beards: where they grow, which way, and the layers that make one, from the shadow on the skin to the loose hairs.

Places are on the reference head (metres from between the eyes: x to the left, y back, z up); see body.canon."""
import numpy as np
import paint
from cards import FULL, SPLIT, AIRY, WISP, SHORT, Locks, norm, path

S = paint.smooth
# landmarks of the reference head
LIP_TOP, LIP_LOW, CORNER, NOSE, CHIN, UNDER = -0.0665, -0.0815, 0.027, -0.052, -0.106, -0.122

def zones(C, cheek=0.0, loose=0.0):
    """How strongly each point grows beard, 0 to 1, in three parts: beard, moustache, soul patch."""
    x, y, z = np.abs(C[:, 0]), C[:, 1], C[:, 2]
    # the cheek line: low and soft, from the corner of the mouth, along the cheek, up in front of the ear
    top = np.interp(y, [-0.030, 0.000, 0.018, 0.034, 0.046, 0.055, 0.062, 0.070],
                       [-0.084, -0.074, -0.070, -0.064, -0.053, -0.034, -0.008, 0.012]) - cheek * S(0.055, 0.03, y)
    low = np.interp(y, [-0.02, 0.02, 0.035, 0.05, 0.064, 0.072], [-0.130, -0.133, -0.122, -0.106, -0.092, -0.080])
    # a finger's breadth of thinning growth above the full beard and below it
    beard = S(-0.007 - 0.004 * loose, 0.011, top - z) * S(-0.009 - 0.004 * loose, 0.010, z - low) * S(0.0715, 0.0665, y)
    # bare skin beside the soul patch, under the lower lip
    mouth = np.hypot(x / 0.034, (z + 0.0745) / 0.0115)
    beard = beard * S(0.98, 1.22, mouth)
    hollow = np.hypot((x - 0.014) / 0.012, (z + 0.0880) / 0.0055)
    beard = beard * (1 - 0.92 * S(1.25, 0.7, hollow) * (y < 0.0))
    soul = S(0.0085, 0.004, x) * S(LIP_LOW + 0.0005, LIP_LOW - 0.002, z) * S(CHIN + 0.004, CHIN + 0.010, z) * (y < 0.0)
    # the moustache: from the groove under the nose, over the lip, down past the corners into the beard
    drop = np.interp(x, [0.0, 0.012, 0.024, 0.034, 0.040], [0.0, -0.001, -0.004, -0.012, -0.022])
    upper = np.interp(x, [0.0, 0.010, 0.020, 0.032, 0.040], [NOSE - 0.001, NOSE - 0.002, NOSE - 0.0045, NOSE - 0.014, NOSE - 0.028])
    tache = S(0.0015, -0.0015, z - upper) * S(-0.0015, 0.0015, z - (LIP_TOP + 0.0022 + drop)) * S(0.040, 0.034, x) * S(0.012, 0.004, y) * (0.35 + 0.65 * S(0.0008, 0.0035, x))
    return beard, tache, soul

def cover(C, cut):
    """The whole growth of one cut, for the shadow painted under it."""
    b, t, s = zones(C, cut.get("cheek_line", 0.0), cut.get("loose", 0.0))
    part = cut.get("parts", "bts")
    return np.clip(b * ("b" in part) + t * ("t" in part) + s * ("s" in part), 0, 1)

def chinness(c):
    return S(0.040, 0.012, abs(c[0])) * S(-0.086, -0.104, c[2])

def jawness(c):
    return S(-0.066, -0.100, c[2])

CUTS = {
    # length at the chin and on the cheek; bulk: how far the outer locks stand off; count of locks
    "courtly": dict(chin=0.036, cheek=0.017, bulk=0.0080, locks=300, under=150, tache=0.024, width=0.0088, taper_in=0.55),
    "elder": dict(chin=0.056, cheek=0.017, bulk=0.0105, locks=320, under=170, tache=0.030, width=0.0090, taper_in=0.75, wave=0.10),
    "rough": dict(chin=0.044, cheek=0.020, bulk=0.0115, locks=300, under=150, tache=0.024, width=0.0092, taper_in=0.25, wave=0.22, wild=0.55, curl=0.5),
    "cropped": dict(chin=0.011, cheek=0.0080, bulk=0.0018, locks=620, under=0, tache=0.011, width=0.0105, taper_in=0.3, cheek_line=0.004, close=True),
    "forked": dict(chin=0.046, cheek=0.011, bulk=0.0075, locks=280, under=130, tache=0.028, width=0.0095, taper_in=-0.35, fork=0.6),
    "goatee": dict(chin=0.026, cheek=0.0, bulk=0.0055, locks=90, under=50, tache=0.022, width=0.0085, taper_in=0.6, parts="ts", chin_only=True),
}

def grow(surf, cut, hair, rng, grey=0.0):
    """All the locks of one beard. hair: function(canonical point, rng) -> linear colour of one lock."""
    K = Locks()
    cheek = cut.get("cheek_line", 0.0)
    density = lambda C: zones(C, cheek)[0]
    if cut.get("chin_only"):
        density = lambda C: zones(C, cheek)[0] * S(0.034, 0.024, np.abs(C[:, 0])) * (C[:, 1] < 0.02)
    wild, wave, curl = cut.get("wild", 0.0), cut.get("wave", 0.05), cut.get("curl", 0.12)
    def shade(c, n):
        """Dark under the lip, below the jaw and along the neck."""
        lip = np.exp(-((c[0] / 0.022) ** 2 + ((c[2] + 0.087) / 0.007) ** 2))
        below = S(-0.112, -0.126, c[2])
        return (1 - 0.15 * lip) * (1 - 0.45 * below)
    def one(p, n, c, layer):
        s = np.sign(c[0]) if abs(c[0]) > 1e-4 else 1.0
        chin, jaw = chinness(c), jawness(c)
        edge = float(density(c[None])[0])
        long_ = cut["cheek"] + (cut["chin"] - cut["cheek"]) * (0.42 * jaw * (1 - chin) + chin)
        if c[2] < -0.119:            # hair from under the jaw only fills
            long_ *= 0.75
        long_ *= (0.88 + 0.24 * rng.rand()) * (0.12 + 0.88 * S(0.10, 0.90, edge)) * (1 - 0.30 * chin * min(1.0, abs(c[0]) / 0.034) ** 2)
        centre = float(p[0])
        fork = cut.get("fork", 0.0)
        def goal(q, t):
            inward = -centre * 14 * cut["taper_in"] * chin - s * 0.10 * (1 - chin)
            if fork:
                inward = s * fork * chin * t
            away = (rng.rand(3) - 0.5) * wild * 1.2
            return np.array([inward, -0.16 - 0.10 * chin + 0.42 * (chin * t) * 0.5, -1.0]) + away
        # down and forward on the cheek, down on the chin, down and forward from under the jaw
        start = np.array([-s * 0.10, -0.50 * (1 - chin) - 0.2, -1.0]) + n * (0.25 + 0.25 * chin) + (rng.rand(3) - 0.5) * (0.35 + wild)
        long_ *= 1.25 if chin < 0.5 and not cut.get('chin_only') else 1.0
        near_edge = 0.10 + 0.90 * edge * edge * S(0.0, 0.9, jaw + 0.35)
        if layer == "under":
            hold = lambda t: 0.0007 + 0.0030 * near_edge * t ** 0.7
            pts, nr = path(surf, p, n, start, goal, long_ * 0.72, 2, hold, rng, wave=wave * 0.6)
            w, tone, kind = cut["width"] * 1.5, 0.70 + 0.22 * grey, FULL
        else:
            high = cut["bulk"] * near_edge * (0.45 + 0.55 * max(chin, jaw)) * (0.65 + 0.35 * rng.rand()) * (0.65 + 0.35 * max(chin, jaw))
            hold = lambda t: 0.0010 + high * np.sin(np.pi * min(0.80, 0.10 + 0.75 * t))
            pts, nr = path(surf, p, n, start, goal, long_, 3 if chin > 0.3 else 2, hold, rng, wave=wave, curl=curl)
            w, tone = cut["width"] * (0.70 + 0.55 * rng.rand()) * (0.72 + 0.28 * max(chin, jaw)), 1.0
            kind = FULL + SPLIT if edge > 0.7 and chin > 0.3 else AIRY
            if chin < 0.3:              # on the cheek hairs lie apart, not in locks
                w *= 0.55 + 1.0 * S(0.45, 0.98, edge)
                if edge < 0.92:
                    kind = SHORT + WISP
            if cut.get("close"):        # short enough to be mostly painted: thin tufts give it a nap
                kind, w = SHORT + AIRY, cut["width"] * (0.9 + 0.4 * rng.rand())
        # the mass of the beard is a rounded block under the jaw: light it as one, with each lock turned a little
        body = norm(np.array([p[0] * 9, -0.55 - 0.3 * chin, -0.10 - 0.35 * S(-0.10, -0.125, c[2])]))
        nr = np.array([norm(k * (1 - 0.55 * chin) + body * 0.65 * (0.3 + chin)) for k in nr])
        K.add(pts, nr, w, hair(c, rng) * tone * shade(c, n), rng, kind=kind, bulge=w * 0.22, taper=0.25 if cut.get("close") or chin < 0.3 else 0.66,
              root=0.62 + 0.26 * grey, tip=1.02, spread=0.50, flat=layer == "under" or chin < 0.3 or cut.get("close", False), narrow=0.90 if cut.get("close") or chin < 0.3 else 0.45)
    if "b" in cut.get("parts", "bts") or cut.get("chin_only"):
        for layer, count in (("under", cut["under"]), ("outer", cut["locks"])):
            if count:
                for p, n, c in zip(*surf.sample(count, density, rng)):
                    one(p, n, c, layer)
        # loose short hairs feather the cheek and neck lines
        rim = lambda C: S(0.01, 0.10, density(C)) * S(0.98, 0.60, density(C))
        for p, n, c in zip(*surf.sample(cut.get("feather", 260), rim, rng)):
            s = np.sign(c[0])
            start = np.array([-s * 0.1, -0.6, -1.0]) + (rng.rand(3) - 0.5) * (0.5 + wild)
            pts, nr = path(surf, p, n, start, lambda q, t: np.array([-s * 0.05, -0.3, -1.0]), 0.0045 + 0.005 * rng.rand(), 1, lambda t: 0.0004 + 0.0010 * t, rng)
            K.add(pts, nr, 0.0065, hair(c, rng) * 0.80, rng, kind=SHORT + WISP, root=0.8, tip=1.1, spread=0.2, flat=True, narrow=1.0, taper=0.3)
        # stray hairs break the outline
        if cut["chin"] > 0.02:
            full = lambda C: density(C) * S(-0.085, -0.10, C[:, 2])
            for p, n, c in zip(*surf.sample(int(26 + 40 * wild), full, rng)):
                high = cut["bulk"] * 1.25
                start = np.array([0, -0.4, -1.0]) + n * 0.7 + (rng.rand(3) - 0.5) * 0.9
                pts, nr = path(surf, p, n, start, lambda q, t: np.array([-c[0] * 6, -0.12, -1.0]) + (rng.rand(3) - 0.5) * 0.8,
                               (0.35 + 0.75 * chinness(c)) * cut["chin"] * 1.12, 3, lambda t: 0.002 + high * t, rng, wave=0.25)
                K.add(pts, nr, 0.0065, hair(c, rng) * 1.05, rng, kind=WISP, root=0.7, tip=1.15, spread=0.2, flat=True, taper=0.5)
    if "s" in cut.get("parts", "bts"):
        for p, n, c in zip(*surf.sample(26, lambda C: zones(C)[2], rng)):
            pts, nr = path(surf, p, n, np.array([0, -0.2, -1.0]) + n * 0.25, lambda q, t: np.array([-c[0] * 10, -0.05, -1.0]), min(0.016, cut["chin"] * 0.8), 2,
                           lambda t: 0.0006 + 0.0022 * t, rng)
            K.add(pts, nr, 0.0070, hair(c, rng) * 0.85, rng, kind=SHORT + AIRY, narrow=0.9, taper=0.4, root=0.70 + 0.2 * grey, tip=1.0, spread=0.4, flat=True)
    if "t" in cut.get("parts", "bts"):
        # rows from the lip upward, so the upper hairs lie over the lower; parted in the middle, swept out and down
        P, N, C = surf.sample(cut.get("tache_locks", 130), lambda C: zones(C)[1], rng)
        for i in np.argsort(C[:, 2]):
            p, n, c = P[i], N[i], C[i]
            s = np.sign(c[0]) if abs(c[0]) > 1e-4 else 1.0
            out_ = min(1.0, abs(c[0]) / 0.026)
            start = np.array([s * (0.80 + 0.10 * out_), -0.25, -0.75 + 0.10 * out_]) + n * 0.2 + (rng.rand(3) - 0.5) * (0.22 + 0.5 * wild)
            goal = lambda q, t, s=s, o=out_: np.array([s * (0.75 - 0.75 * o * t - 0.35 * t), 0.18 * o, -0.75 - 0.5 * t])
            ln = cut["tache"] * (0.13 + (0.42 if cut.get("close") else 0.68) * out_ ** 1.6 + 0.10 * rng.rand())
            high = min(0.0042, cut["bulk"] * 0.55) * (0.7 + 0.5 * rng.rand())
            pts, nr = path(surf, p, n, start, goal, ln, 2, lambda t: 0.0008 + high * np.sin(np.pi * min(0.75, 0.15 + 0.7 * t)), rng, wave=wave * 0.5)
            K.add(pts, nr, (0.0095 if cut.get("close") else 0.0078) * (0.8 + 0.4 * rng.rand()), hair(c, rng), rng, kind=SHORT + AIRY if cut.get("close") else SHORT + AIRY + SPLIT, root=0.70 + 0.2 * grey, tip=1.05, spread=0.4,
                  taper=0.35, narrow=0.9, flat=True)
    return K
