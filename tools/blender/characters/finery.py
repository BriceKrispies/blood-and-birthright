"""What tells the great apart: patterned cloth, fur, linked chains, the veil, the pearl net and plate."""
import numpy as np
from mathutils import Vector
import cards, cloth, motifs, paint, scene, fit as F
from edric import mitred, steel

TAU = 2 * np.pi

# name -> ground, figure, repeat in metres, tile, gold thread, roughness
STUFFS = {
    "wine_brocade": ((0.23, 0.018, 0.045), (0.66, 0.45, 0.16), 0.15, motifs.damask_tile, True, 0.72),
    "black_woven": ((0.030, 0.028, 0.040), (0.215, 0.195, 0.250), 0.14, motifs.damask_tile, False, 0.80),
    "oxblood_quilt": ((0.050, 0.038, 0.042), (0.300, 0.050, 0.035), 0.11, motifs.lattice_tile, False, 0.62),
    "dove_damask": ((0.36, 0.31, 0.27), (0.55, 0.49, 0.40), 0.15, motifs.damask_tile, False, 0.85),
    "cope_brocade": ((0.74, 0.68, 0.54), (0.72, 0.52, 0.20), 0.17, motifs.damask_tile, True, 0.70),
    "blue_damask": ((0.045, 0.095, 0.27), (0.42, 0.46, 0.58), 0.13, motifs.damask_tile, False, 0.75),
}
_tiles = {}

def stuff(name, edge=None, edges=("DB",), width=0.038):
    """A patterned cloth, with a braided trim along the named edges."""
    ground, figure, cell, tile_, gold, rough = STUFFS[name]
    if name not in _tiles:
        _tiles[name] = tile_(cell)
    base = motifs.patterned(ground, figure, cell, gold=gold, rough=rough, tile_=_tiles[name])
    def f(q):
        col, r, met, h = base(q)
        if edge is None:
            return col, r, met, h
        r, met = np.broadcast_to(r, q["X"].shape).copy(), np.broadcast_to(met, q["X"].shape).copy()
        d, along = mitred(q, edges)
        band = ((d > 0.004) & (d < width)).astype(np.float32)
        braid = 0.72 + 0.28 * np.sign(np.sin(along * 420 + d * 500) * np.sin(along * 420 - d * 500))
        col = paint.mix(col, np.array(edge, np.float32) * braid[..., None], band)
        return col, r * (1 - band) + 0.5 * band, np.maximum(met, band * 0.45), h + band * (2 + braid)
    return f

def fur(colour):
    """Pelt: dark underfur with pale tips lying in tufts."""
    def f(q):
        P = q["P"].reshape(-1, 3)
        tuft = paint.noise3(P, 70, 101).reshape(q["X"].shape)
        hair = paint.noise3(P * [1.0, 1.0, 0.22], 420, 102).reshape(q["X"].shape)
        tone = 0.30 + 1.35 * paint.smooth(0.35, 0.75, hair) + 0.9 * (tuft - 0.5)
        col = np.array(colour, np.float32) * tone[..., None]
        col = col + np.array((0.16, 0.12, 0.08), np.float32) * (paint.smooth(0.62, 0.8, hair) * paint.smooth(0.4, 0.7, tuft))[..., None]
        return col, 0.96, 0.0, hair * 6 + tuft * 4
    return f

def pelt(K, grid, colour, rng, n, closed=False, length=0.034):
    """Overlapping locks of fur lying down a grid of cloth, rows running from the top edge to the lower one."""
    rows, cols = grid.shape[:2]
    base = cards.linear(colour) * 2.6 + 0.004
    order = sorted(((rows - 1) * rng.rand(), rng.rand() * (cols if closed else cols - 1)) for _ in range(n))
    centre = grid.mean((0, 1))
    for r, c in reversed(order):
        def at(r_, c_):
            r_ = min(max(r_, 0.0), rows - 1.001)
            i, j = int(r_), int(c_) % cols
            fr, fc, k = r_ - i, c_ - int(c_), (j + 1) % cols if closed else min(j + 1, cols - 1)
            return (grid[i, j] * (1 - fc) + grid[i, k] * fc) * (1 - fr) + (grid[i + 1, j] * (1 - fc) + grid[i + 1, k] * fc) * fr
        p = at(r, c)
        down, side = cloth.norm(at(r + 0.5, c) - at(r - 0.5, c)), cloth.norm(at(r, c + 0.5) - at(r, c - 0.5))
        out = cloth.norm(np.cross(down, side))
        out = out if out @ (p - centre * [1, 1, 1] + [0, 0, 0.12]) > 0 else -out
        go = cloth.norm(down + side * 0.45 * (rng.rand() - 0.5) * 2 + out * 0.10)
        ln = length * (0.7 + 0.6 * rng.rand())
        pts = [p + out * 0.0005, p + go * ln + out * (0.003 + 0.006 * rng.rand()) - np.array([0, 0, 0.003])]
        K.add(pts, [out, cloth.norm(out + go * 0.4)], 0.021 * (0.8 + 0.5 * rng.rand()), base * (0.8 + 0.9 * rng.rand()), rng, kind=cards.FULL + cards.SPLIT, taper=0.4, root=0.55, tip=1.7, flat=True)

def links(A, path, normals, weights, rect, painter, pitch=0.036):
    """A chain of separate links along a path, lying turn and turn about."""
    path = np.asarray(path)
    seg = np.linalg.norm(np.diff(path, axis=0), axis=1)
    at = np.concatenate([[0], np.cumsum(seg)])
    for k, d in enumerate(np.arange(0, at[-1], pitch)):
        p = np.array([np.interp(d, at, path[:, c]) for c in range(3)])
        t = cloth.norm(np.array([np.interp(d + 0.01, at, path[:, c]) - np.interp(d - 0.01, at, path[:, c]) for c in range(3)]))
        n = cloth.norm(np.array([np.interp(d, at, normals[:, c]) for c in range(3)]))
        side = cloth.norm(np.cross(t, n))
        across = side if k % 2 == 0 else cloth.norm(side * 0.8 + n * 0.45)
        lift = n * (0.0005 if k % 2 == 0 else 0.002)
        ring = [p + lift + t * np.cos(a) * 0.0165 + across * np.sin(a) * 0.0105 for a in np.linspace(0, TAU, 10)]
        A.add(f"link_{k}", F.sweep(np.array(ring), 0.0034, 3, ref=tuple(n)), rect, painter, weights)

def collar_path(tree, centre, front=-0.62, side=0.98, back=0.72, lift=0.007, n=72):
    """A closed loop lying on the shoulders: round the nape and down across the breast."""
    pts, nrms = [], []
    for t in np.linspace(0, TAU, n):
        c = np.cos(t)
        el = side + (front - side) * max(0.0, c) ** 2 + (back - side) * max(0.0, -c) ** 2
        d = cloth.direction(t) * np.cos(el) + np.array([0, 0, np.sin(el)])
        hit = tree.ray_cast(Vector(centre + d * 0.6), Vector(-d), 0.6)
        r = 0.6 - hit[3] if hit[0] is not None else 0.14
        pts.append(centre + d * (r + lift))
        nrms.append(d)
    pts = np.array(pts)
    for _ in range(3):
        pts[1:-1] = (pts[:-2] + pts[2:] + 2 * pts[1:-1]) / 4
    for i, p in enumerate(pts):       # smoothing cuts corners: lay it back on the cloth
        d = cloth.norm(p - centre)
        hit = tree.ray_cast(Vector(centre + d * 0.6), Vector(-d), 0.6)
        if hit[0] is not None:
            pts[i] = centre + d * (0.6 - hit[3] + lift)
            n = np.array(hit[1]) * (1 if np.array(hit[1]) @ d > 0 else -1)
            nrms[i] = cloth.norm(n + d * 0.5)
    pts[-1] = pts[0]
    return pts, np.array(nrms)

def plate(colour=(0.36, 0.335, 0.30)):
    """Worked steel: a middle ridge, rolled edges, rivets and the wear of years."""
    def f(q):
        P = q["P"].reshape(-1, 3)
        dent = paint.noise3(P, 40, 103).reshape(q["X"].shape)
        scratch = paint.noise3(P * [1, 1, 8], 160, 104).reshape(q["X"].shape)
        x = q["P"][..., 0]
        ridge = np.exp(-(x / 0.012) ** 2)
        edge = np.minimum(q["DB"], np.minimum(q["Y"], np.minimum(q["DL"], q["DR"])))
        roll = np.exp(-((edge - 0.008) / 0.004) ** 2)
        rivet = ((np.mod(q["X"], 0.055) - 0.0275) ** 2 + (edge - 0.022) ** 2 < 0.0048 ** 2).astype(np.float32)
        col = np.array(colour, np.float32) * (0.78 + 0.3 * dent + 0.14 * scratch + 0.25 * ridge + 0.28 * roll + 0.3 * rivet)[..., None]
        return col, 0.46 + 0.2 * scratch, 0.80, ridge * 4 + roll * 3 + rivet * 4 + dent * 2
    return f

def linen_veil(colour=(0.80, 0.73, 0.58)):
    base = motifs.fabric(colour, 0.85, 0.6)
    def f(q):
        col, r, met, h = base(q)
        u, v = q["U"] * TAU, q["V"]
        fold = np.sin(u * 9 + 2.0 * np.sin(u * 2 + v * 3)) * paint.smooth(0.15, 0.55, v)
        d, _ = mitred(q, ("DB",))
        band = ((d > 0.008) & (d < 0.020)).astype(np.float32)
        col = col * (1 + 0.16 * fold - 0.05 * np.sin(q["X"] * 900))[..., None]
        return paint.mix(col, (0.66, 0.50, 0.24), band), r, met, h + fold * 4 + band * 2
    return f

PEARL_V = np.array([(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)], float)
PEARL_F = [(0, 2, 4), (2, 1, 4), (1, 3, 4), (3, 0, 4), (2, 0, 5), (1, 2, 5), (3, 1, 5), (0, 3, 5)]

def pearl_net(name, shell, centre, weights):
    """A caul of gold cord over the hair with a pearl at every crossing. shell: (rows, columns, 3)."""
    ns, nt = shell.shape[:2]
    pv, pf, cv, cf = [], [], [], []
    for j in range(1, ns):
        for i in range(nt - 1):
            if (i + j) % 2:
                continue
            p = shell[j, i] + cloth.norm(shell[j, i] - centre) * 0.002
            base = len(pv)
            pv += [p + v * 0.0034 for v in PEARL_V]
            pf += [[base + k for k in f] for f in PEARL_F]
    for turn in (1, -1):
        for start in range(0, nt - 1, 2):
            path = [shell[j, (start + turn * j) % (nt - 1)] for j in range(1, ns)]
            tube = F.sweep(np.array(path), 0.0011, 3)
            base = len(cv)
            rows, cols = tube.shape[:2]
            cv += list(tube.reshape(-1, 3))
            cf += [[base + a * cols + b, base + (a + 1) * cols + b, base + (a + 1) * cols + b + 1, base + a * cols + b + 1]
                   for a in range(rows - 1) for b in range(cols - 1)]
    out = []
    for kind, v, f, mat in (("pearls", pv, pf, scene.material(f"{name}_netpearl", color=(0.78, 0.73, 0.64), rough=0.28)),
                            ("cord", cv, cf, scene.material(f"{name}_netcord", color=(0.55, 0.38, 0.12), rough=0.45, metal=0.6))):
        out.append(scene.obj(f"{name}_net_{kind}", v, f, [[(0.5, 0.5)] * len(q) for q in f], mat, weights(np.array(v))))
    return out
