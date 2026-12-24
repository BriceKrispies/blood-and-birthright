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
    """Pelt: short hairs combed down, a little darker between the tufts."""
    def f(q):
        P = q["P"].reshape(-1, 3)
        tuft = paint.noise3(P, 70, 101).reshape(q["X"].shape)
        hair = paint.noise3(P * [1.0, 1.0, 0.16], 900, 102).reshape(q["X"].shape)
        tone = 0.95 + 1.10 * paint.smooth(0.30, 0.75, hair) + 0.8 * (tuft - 0.5)
        col = np.array(colour, np.float32) * tone[..., None]
        return col, 0.96, 0.0, hair * 3 + tuft * 3
    return f

def pelt(K, grid, colour, rng, n, closed=False, length=0.034):
    """Tufts of fur lying down a grid of cloth, rows running from the top edge to the lower one, each over the roots of
    those below it. They all lie one way, as on an animal's back, and turn only slowly from place to place."""
    rows, cols = grid.shape[:2]
    base = cards.linear(colour) * (1.55 if max(colour) < 0.4 else 1.0)
    # evenly spread, by the golden ratio, so that no bare cloth is left between them
    order = sorted((((k + 0.5) / n + 0.02 * rng.randn(), (k * 0.6180339 + 0.01 * rng.randn()) % 1.0) for k in range(n)), reverse=True)
    centre = grid.mean((0, 1))
    for r, c in order:
        r, c = np.clip(r, 0, 1) * (rows - 1), c * (cols if closed else cols - 1)
        def at(r_, c_):
            r_ = min(max(r_, 0.0), rows - 1.001)
            c_ = c_ if closed else min(max(c_, 0.0), cols - 1.001)
            i, j = int(r_), int(c_) % cols
            fr, fc, k = r_ - i, c_ - int(c_), (j + 1) % cols if closed else min(j + 1, cols - 1)
            return (grid[i, j] * (1 - fc) + grid[i, k] * fc) * (1 - fr) + (grid[i + 1, j] * (1 - fc) + grid[i + 1, k] * fc) * fr
        p = at(r, c)
        down, side = cloth.norm(at(r + 0.5, c) - at(r - 0.5, c)), cloth.norm(at(r, c + 0.5) - at(r, c - 0.5))
        out = cloth.norm(np.cross(down, side))
        out = out if out @ (p - centre + [0, 0, 0.12]) > 0 else -out
        sway = 0.30 * np.sin(p[0] * 31 + 2.0 * np.sin(p[1] * 23)) + 0.16 * rng.randn()
        go = cloth.norm(down + side * sway)
        ln = length * (0.80 + 0.4 * rng.rand())
        pts = [p - go * ln * 0.25 + out * 0.001, p + go * ln * 0.30 + out * (0.006 + 0.003 * rng.rand()), p + go * ln * 0.80 + out * (0.004 + 0.005 * rng.rand())]
        patch = 1 + 0.16 * np.sin(p[0] * 47 + 1.3) * np.sin(p[2] * 61 + p[1] * 37)
        K.add(pts, [out, cloth.norm(out + go * 0.12), cloth.norm(out + go * 0.35)], 0.034 * (0.85 + 0.35 * rng.rand()), base * patch * (0.86 + 0.28 * rng.rand()), rng,
              kind=tuple(range(cards.COLUMNS)), taper=0.10, narrow=0.95, root=0.58 + 0.55 * min(1.0, base.max()), tip=1.30 - 0.3 * min(1.0, base.max()), spread=0.25, flat=True)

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

def plate():
    """Worked steel with a rolled edge and rivets."""
    def f(q):
        col, r = burnished(q)
        edge = np.minimum(q["DB"], np.minimum(q["Y"], np.minimum(q["DL"], q["DR"])))
        rivet = ((np.mod(q["X"], 0.055) - 0.0275) ** 2 + (edge - 0.022) ** 2 < 0.0042 ** 2).astype(np.float32)
        col, r, h = border(q, col, r, 0 * edge, edge, 0.0115)
        return paint.mix(col, GILT, rivet), r, 0.88, h + rivet * 4
    return f

GILT = np.array((0.62, 0.44, 0.20), np.float32)

def burnished(q, seed=103):
    """Steel rubbed bright: broad cloud no stronger than a breath, fine scratches every way."""
    P = q["P"].reshape(-1, 3)
    n = lambda f, s, k=(1, 1, 1): paint.noise3(P * list(k), f, s).reshape(q["X"].shape)
    scratch = np.maximum(n(130, seed, (1, 1, 9)), n(130, seed + 1, (7, 7, 1)))
    return np.array((0.45, 0.445, 0.435), np.float32) * (0.93 + 0.08 * n(25, seed + 2) + 0.10 * scratch)[..., None], 0.27 + 0.16 * scratch + 0.06 * n(60, seed + 3)

def border(q, col, r, h, near, width=0.016):
    """A gilt band inside the edge with a twisted roll at the edge itself, and the dirt that gathers beside it."""
    band = ((near > 0.007) & (near < width)).astype(np.float32)
    lines = np.exp(-((near - 0.0068) / 0.0010) ** 2) + np.exp(-((near - width) / 0.0010) ** 2)
    along = q["X"] + q["Y"]
    twist = np.where(near < 0.006, 0.75 + 0.25 * np.sin(along * 900), 1.0)
    leaf = np.where(band > 0, 0.80 + 0.20 * np.sign(np.sin(along * 420) * np.sin((near - 0.0115) * 700)), 1.0)
    col = paint.mix(col, GILT, band) * (twist * leaf * (1 - 0.60 * np.clip(lines, 0, 1)))[..., None]
    return col, r + 0.25 * np.clip(lines, 0, 1), h + (near < 0.006) * 3 * twist - lines * 2

def fluted(mid, waist):
    """A breastplate: flutes fanning from the waist to the breast, a gilt border, rivets for the straps."""
    def f(q):
        col, r = burnished(q)
        near = np.minimum(np.minimum(q["DL"], q["DR"]), np.minimum(q["Y"] - 0.008, q["DB"] + 0.004))
        x, z = q["P"][..., 0], q["P"][..., 2] - waist
        up = np.clip(z / 0.36, 0, 1)
        fan = x / (0.55 + 0.85 * up)            # the flutes spread as they rise
        k = np.round(fan / 0.016)
        off = (fan - k * 0.016) * (0.55 + 0.85 * up)
        on = (np.abs(k) >= 1) & (np.abs(k) <= 5)
        length = 0.30 - 0.030 * np.abs(k)
        there = on * paint.smooth(0.0, 0.02, z) * paint.smooth(length, length - 0.03, z)
        groove = np.exp(-(off / 0.0017) ** 2) * there
        lip = np.exp(-((np.abs(off) - 0.0042) / 0.0016) ** 2) * there
        col = col * (1 - 0.55 * groove + 0.16 * lip)[..., None]
        col, r, h = border(q, col, r + 0.2 * groove, lip * 2.5 - groove * 4, near)
        rivet = np.zeros_like(x)
        for a, b in ((0.095, 0.02), (0.088, 0.335), (0.135, 0.12)):
            rivet = np.maximum(rivet, paint.smooth(0.0058, 0.0044, np.hypot(np.abs(x) - a, z - b)))
        col = paint.mix(col, GILT * 1.05, rivet)
        return col, r, 0.88, h + rivet * 4
    return f

def lame():
    def f(q):
        col, r = burnished(q, 113)
        near = q["DB"]
        rivet = ((np.mod(q["X"], 0.09) - 0.045) ** 2 + (q["Y"] - 0.013) ** 2 < 0.0042 ** 2).astype(np.float32)
        col = col * (0.55 + 0.45 * paint.smooth(0.0, 0.010, q["Y"]))[..., None]        # the shade of the plate above
        col, r, h = border(q, col, r, 0 * near, near, 0.010)
        return paint.mix(col, GILT, rivet), r, 0.88, h + rivet * 3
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
