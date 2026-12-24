"""Garment construction: lofted grids fitted to the body, painted in real-world (metre) coordinates."""
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import paint, scene

def norm(v, axis=-1):
    return v / (np.linalg.norm(v, axis=axis, keepdims=True) + 1e-12)

def tree(verts, faces):
    return BVHTree.FromPolygons([Vector(p) for p in verts], [list(f) for f in faces])

def reach(bvh, centre, d, far=0.7):
    """Distance from centre to the outermost surface in direction d, or None."""
    hit = bvh.ray_cast(Vector(centre + d * far), Vector(-d), far)
    return None if hit[0] is None else far - hit[3]

def direction(theta):
    """theta 0 faces front, growing toward the person's left."""
    return np.array([np.sin(theta), -np.cos(theta), 0.0])

def fill(r):
    """Replace missed rays by their neighbours around the ring."""
    r = np.array([np.nan if x is None else x for x in r], float)
    i = np.arange(len(r))
    ok = ~np.isnan(r)
    return np.interp(i, i[ok], r[ok], period=len(r)) if ok.any() else np.full(len(r), 0.05)

def relax(R, passes=2, closed=True):
    """Cloth bridges hollows: smooth the radii, never letting them fall inside."""
    low = R.copy()
    for _ in range(passes):
        a = np.roll(R, 1, 1) if closed else np.concatenate([R[:, :1], R[:, :-1]], 1)
        b = np.roll(R, -1, 1) if closed else np.concatenate([R[:, 1:], R[:, -1:]], 1)
        c = np.concatenate([R[:1], R[:-1]], 0)
        d = np.concatenate([R[1:], R[-1:]], 0)
        R = np.maximum(low, (a + b + c + d + 4 * R) / 8)
    return R

def body_loft(bvh, centres, thetas, offset, up=None, passes=3):
    """Rings around a vertical-ish axis. centres: (n,3); elevation `up` (radians per ring) tilts the rays."""
    R = []
    dirs = []
    for j, c in enumerate(centres):
        el = 0.0 if up is None else up[j]
        ds = [direction(t) * np.cos(el) + np.array([0, 0, np.sin(el)]) for t in thetas]
        R.append(fill([reach(bvh, c, d) for d in ds]))
        dirs.append(ds)
    R = relax(np.array(R), passes, closed=abs(thetas[-1] - thetas[0] - 2 * np.pi) < 1e-3)
    off = np.broadcast_to(offset, R.shape) if np.ndim(offset) < 2 else offset
    if np.ndim(offset) == 1:
        off = np.repeat(np.asarray(offset)[:, None], R.shape[1], 1)
    return np.asarray(centres)[:, None, :] + np.array(dirs) * (R + off)[..., None]

def tube(bvh, path, radii_min, n_theta, offset, ref=(0, -1, 0), passes=2, scale=(1.0, 1.0)):
    """Rings perpendicular to a polyline axis (sleeves, legs, boots)."""
    path = np.asarray(path, float)
    T = norm(np.gradient(path, axis=0))
    ref = np.asarray(ref, float)
    th = np.linspace(0, 2 * np.pi, n_theta + 1)
    R, D = [], []
    for j, c in enumerate(path):
        u = norm(ref - T[j] * (ref @ T[j]))
        v = np.cross(T[j], u)
        ds = [u * np.cos(a) * scale[0] + v * np.sin(a) * scale[1] for a in th]
        r = fill([reach(bvh, c, d, 0.25) if bvh else None for d in ds]) if bvh else np.zeros(len(th))
        R.append(np.maximum(r, radii_min[j]))
        D.append(ds)
    R = relax(np.array(R), passes)
    R[:, -1] = R[:, 0]
    off = np.asarray(offset, float)
    if off.ndim == 1:
        off = off[:, None]
    return path[:, None, :] + np.array(D) * (R + off)[..., None]

def along(points, n):
    """n samples spread evenly along a polyline."""
    points = np.asarray(points, float)
    d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1))])
    s = np.linspace(0, d[-1], n)
    return np.stack([np.interp(s, d, points[:, k]) for k in range(3)], 1)

def metric(P, centre_col):
    """Arc lengths across (X, zero at centre_col) and down (Y) a grid."""
    dx = np.linalg.norm(np.diff(P, axis=1), axis=2)
    X = np.concatenate([np.zeros((len(P), 1)), np.cumsum(dx, 1)], 1)
    X = X - X[:, centre_col][:, None]
    dy = np.linalg.norm(np.diff(P, axis=0), axis=2)
    Y = np.concatenate([np.zeros((1, P.shape[1])), np.cumsum(dy, 0)], 0)
    return X, Y

def bilinear(A, size_w, size_h):
    """Resample a (ns,nt,...) grid to (size_h,size_w,...)."""
    ns, nt = A.shape[:2]
    y = np.linspace(0, ns - 1, size_h)
    x = np.linspace(0, nt - 1, size_w)
    y0 = np.minimum(y.astype(int), ns - 2)
    x0 = np.minimum(x.astype(int), nt - 2)
    fy = (y - y0).reshape((-1, 1) + (1,) * (A.ndim - 2))
    fx = (x - x0).reshape((1, -1) + (1,) * (A.ndim - 2))
    a = A[y0][:, x0] * (1 - fx) + A[y0][:, x0 + 1] * fx
    b = A[y0 + 1][:, x0] * (1 - fx) + A[y0 + 1][:, x0 + 1] * fx
    return a * (1 - fy) + b * fy

class Atlas:
    """One costume texture shared by several garments. Regions are given in pixels."""
    def __init__(self, name, out, size=2048, rough=0.85):
        self.name, self.out, self.size = name, out, size
        self.col = np.zeros((size, size, 3), np.float32) + 0.1
        self.orm = np.zeros((size, size, 3), np.float32)
        self.orm[..., 0], self.orm[..., 1] = 1, rough
        self.h = np.zeros((size, size), np.float32)
        self.pieces = []

    def add(self, name, P, rect, painter, weights, centre_col=None, flip=False, shade=None):
        """P: (ns,nt,3) grid. rect: x,y,w,h in pixels. painter(q) -> colour, roughness, metal, height."""
        x, y, w, h = rect
        ns, nt = P.shape[:2]
        X, Y = metric(P, nt // 2 if centre_col is None else centre_col)
        pad = 3
        iw, ih = w - 2 * pad, h - 2 * pad
        q = {"X": bilinear(X, iw, ih), "Y": bilinear(Y, iw, ih), "P": bilinear(P, iw, ih)}
        q["DL"] = q["X"] - bilinear(X[:, 0], 2, ih)[:, :1] if False else q["X"] - bilinear(X[:, :1] @ np.ones((1, 2)), iw, ih)
        q["DR"] = bilinear(X[:, -1:] @ np.ones((1, 2)), iw, ih) - q["X"]
        q["DB"] = bilinear(np.ones((2, 1)) @ Y[-1:, :], iw, ih) - q["Y"]
        q["U"] = np.tile(np.linspace(0, 1, iw), (ih, 1))
        q["V"] = np.tile(np.linspace(0, 1, ih)[:, None], (1, iw))
        # straight coordinates for all-over patterns, so they do not shear where the rows differ in length
        q["Xu"] = (q["U"] - 0.5) * np.mean(X[:, -1] - X[:, 0])
        q["Yu"] = q["V"] * np.mean(Y[-1, :])
        col, rough, metal, height = painter(q)
        if shade is not None:
            col = col * bilinear(shade, iw, ih)[..., None]
        def put(dst, src):
            src = np.broadcast_to(src, (ih, iw) + dst.shape[2:])
            dst[y:y + h, x:x + w] = np.pad(src, ((pad, pad), (pad, pad)) + ((0, 0),) * (dst.ndim - 2), mode="edge")
        put(self.col, col)
        put(self.orm, np.stack([np.ones((ih, iw)), np.broadcast_to(rough, (ih, iw)), np.broadcast_to(metal, (ih, iw))], -1))
        put(self.h, height)
        s = self.size
        u = (x + pad + 0.5 + np.linspace(0, 1, nt) * (iw - 1)) / s
        v = 1 - (y + pad + 0.5 + np.linspace(0, 1, ns) * (ih - 1)) / s
        V = P.reshape(-1, 3)
        faces, uvs = [], []
        for j in range(ns - 1):
            for i in range(nt - 1):
                a = j * nt + i
                f = [a, a + nt, a + nt + 1, a + 1]
                c = [(u[i], v[j]), (u[i], v[j + 1]), (u[i + 1], v[j + 1]), (u[i + 1], v[j])]
                if flip:
                    f, c = f[::-1], c[::-1]
                faces.append(f)
                uvs.append(c)
        W = weights(V)
        self.pieces.append((name, V, faces, uvs, W))

    def add_cards(self, name, quads, rect, weights):
        """Loose quads sharing one patch of the sheet already painted."""
        x, y, w, h = rect
        s = self.size
        V, faces, uvs = [], [], []
        for k, q in enumerate(quads):
            u0 = (x + 6 + (k * 37) % (w - 30)) / s
            faces.append([len(V) + i for i in range(4)])
            uvs.append([(u0, 1 - (y + 6) / s), (u0 + 16 / s, 1 - (y + 6) / s), (u0 + 16 / s, 1 - (y + h - 6) / s), (u0, 1 - (y + h - 6) / s)])
            V += list(q)
        V = np.array(V)
        self.pieces.append((name, V, faces, uvs, weights(V)))

    def build(self, double=True, normal_strength=1.0, color_quality=85, scale=1.0):
        base = f"{self.out}/{self.name}"
        from PIL import Image
        c = paint.save(base + ".jpg", self.col, color_quality)
        if scale != 1.0:
            Image.open(c).resize((int(self.size * scale),) * 2, Image.LANCZOS).save(c, quality=color_quality)
        small = int(self.size * scale) // 2
        n = paint.normal_from_height(self.h, normal_strength)
        np_ = paint.save(base + "_n.jpg", n, 88)
        o = paint.save(base + "_orm.jpg", self.orm)
        for p in (np_, o):
            Image.open(p).resize((small, small), Image.LANCZOS).save(p, quality=82)
        mat = scene.material(self.name, image=c, normal=np_, orm=o, rough=1.0, metal=1.0, double=double)
        objs = []
        for name, V, faces, uvs, W in self.pieces:
            # closed seams: weld points that coincide
            objs.append(scene.obj(name, V, faces, uvs, mat, scene.top4(W)))
        return objs


def drape(P, pinned, colliders, frames=70, bending=0.6):
    """Let a grid hang under gravity against the colliders (Blender's cloth solver). The top `pinned` rows stay."""
    import bpy
    ns, nt = P.shape[:2]
    faces = [[j * nt + i, (j + 1) * nt + i, (j + 1) * nt + i + 1, j * nt + i + 1] for j in range(ns - 1) for i in range(nt - 1)]
    made = []
    def add(name, verts, fs):
        me = bpy.data.meshes.new(name)
        me.from_pydata([tuple(map(float, v)) for v in verts], [], [list(map(int, f)) for f in fs])
        o = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(o)
        made.append(o)
        return o
    for k, (v, f) in enumerate(colliders):
        o = add(f"hit{k}", v, f)
        o.modifiers.new("c", "COLLISION")
        o.collision.thickness_outer = 0.008
        o.collision.cloth_friction = 8
    cloth = add("cloth", P.reshape(-1, 3), faces)
    g = cloth.vertex_groups.new(name="pin")
    g.add(list(range(pinned * nt)), 1.0, "REPLACE")
    m = cloth.modifiers.new("cloth", "CLOTH")
    s = m.settings
    s.vertex_group_mass = "pin"
    s.quality = 8
    s.mass = 0.25
    s.tension_stiffness = s.compression_stiffness = 25
    s.shear_stiffness = 8
    s.bending_stiffness = bending
    s.air_damping = 3
    m.collision_settings.collision_quality = 3
    m.collision_settings.distance_min = 0.007
    m.point_cache.frame_start, m.point_cache.frame_end = 1, frames
    scene_ = bpy.context.scene
    for f in range(1, frames + 1):
        scene_.frame_set(f)
    ev = cloth.evaluated_get(bpy.context.evaluated_depsgraph_get())
    out = np.array([v.co[:] for v in ev.to_mesh().vertices]).reshape(ns, nt, 3)
    for o in made:
        bpy.data.objects.remove(o, do_unlink=True)
    scene_.frame_set(0)
    return out

def grid_mesh(P):
    ns, nt = P.shape[:2]
    return P.reshape(-1, 3), [[j * nt + i, (j + 1) * nt + i, (j + 1) * nt + i + 1, j * nt + i + 1] for j in range(ns - 1) for i in range(nt - 1)]
