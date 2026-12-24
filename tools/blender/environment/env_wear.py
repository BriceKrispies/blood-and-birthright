"""Wear painted into vertex colour: walls are splashed and rubbed near the ground and blotched above it. Large
faces are cut at two heights so that there is something to carry the darkening."""
import math

WALLS = {"stone", "stone_old", "stone_in", "trim", "trim_in", "plaster", "castle"}
CUTS = (0.34, 1.25)
# height above the ground -> what is left of the colour
CURVE = ((0.0, 0.60), (0.34, 0.80), (1.25, 1.0))


def _blotch(x, y, z):
    a = math.sin(x * 2.3 + 1.9 * math.sin(z * 1.1 + y * 0.7)) * math.sin(z * 2.7 + 1.3 * math.sin(x * 0.9) + y * 1.9)
    b = math.sin(x * 0.61 + z * 0.83 + 2.0 * math.sin(y * 0.53))
    return 0.6 * a + 0.4 * b  # about -1..1


def _factor(h):
    if h <= CURVE[0][0]:
        return CURVE[0][1]
    for (h0, k0), (h1, k1) in zip(CURVE, CURVE[1:]):
        if h < h1:
            return k0 + (k1 - k0) * (h - h0) / (h1 - h0)
    return 1.0


def _base(levels, y):
    under = [v for v in levels if v <= y + 0.06]
    return max(under) if under else min(levels)


def _lerp(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(len(a)))


def _split(part, levels):
    """Cut the upright triangles that straddle a cut height."""
    pos, nrm, uv, col, idx = (part[k] for k in ("pos", "nrm", "uv", "col", "idx"))
    made = {}

    def cut(i, j, y):
        key = (i, j, y) if i < j else (j, i, y)
        if key not in made:
            i, j = key[0], key[1]
            t = (y - pos[i][1]) / (pos[j][1] - pos[i][1])
            made[key] = len(pos)
            pos.append(_lerp(pos[i], pos[j], t))
            nrm.append(_lerp(nrm[i], nrm[j], t))
            uv.append(_lerp(uv[i], uv[j], t))
            col.append(_lerp(col[i], col[j], t))
        return made[key]

    out = []
    for n in range(0, len(idx), 3):
        tris = [tuple(idx[n:n + 3])]
        a, b, c = (pos[i] for i in tris[0])
        upright = max(abs(nrm[i][1]) for i in tris[0]) < 0.35
        wide = math.dist(a, b) + math.dist(b, c) + math.dist(c, a) > 1.6
        if upright and wide:
            base = _base(levels, min(a[1], b[1], c[1]) + 0.2)
            for height in CUTS:
                y = base + height
                again = []
                for tri in tris:
                    below = [i for i in tri if pos[i][1] < y - 0.08]
                    above = [i for i in tri if pos[i][1] > y + 0.08]
                    if not below or not above:
                        again.append(tri)
                        continue
                    low, high = [], []
                    for k in range(3):
                        i, j = tri[k], tri[(k + 1) % 3]
                        hi, hj = pos[i][1] - y, pos[j][1] - y
                        if hi <= 1e-6:
                            low.append(i)
                        if hi >= -1e-6:
                            high.append(i)
                        if hi * hj < -1e-12:
                            m = cut(i, j, y)
                            low.append(m)
                            high.append(m)
                    for ring in (low, high):
                        again += [(ring[0], ring[k], ring[k + 1]) for k in range(1, len(ring) - 1)]
                tris = again
        for tri in tris:
            out.extend(tri)
    part["idx"] = out


def weather(builders, levels=(0.0,), near=None, only=None):
    """Age the walls of `builders`. `levels` are the heights the ground takes in the place; `near` says where
    faces are close enough to be worth cutting."""
    for mb in builders:
        for key, part in mb.parts.items():
            if key not in WALLS or not part["idx"]:
                continue
            for k in ("pos", "nrm", "uv", "col", "idx"):
                part[k] = list(part[k])
            if near is None or any(near(p) for p in part["pos"][::37]):
                _split(part, levels)
            pos, nrm, col = part["pos"], part["nrm"], part["col"]
            for i, p in enumerate(pos):
                if abs(nrm[i][1]) > 0.5 or (near is not None and not near(p)):
                    continue
                splash = _blotch(p[0] * 2.1, p[1] * 1.3, p[2] * 2.1)
                h = p[1] - _base(levels, p[1]) - 0.16 * splash
                k = _factor(h) * (1.0 - 0.11 * max(0.0, _blotch(p[0], p[1], p[2])))
                green = 1.0 - _factor(h)  # mud and moss at the foot: less blue than red
                c = col[i]
                col[i] = (c[0] * k, c[1] * k, c[2] * k * (1.0 - 0.22 * green))
