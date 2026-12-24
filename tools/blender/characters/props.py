"""Ysabel's sealed letter. Authored flat in glTF XY with the seal toward +Z; the origin is where it is pinched."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import bpy
from PIL import Image, ImageDraw, ImageFilter
import scene, paint, motifs, rig

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
ASSETS = f"{ROOT}/assets/characters"
W, H, T = 0.160, 0.098, 0.0042
CENTRE = np.array([-0.071, -0.030])     # from the pinched point to the middle of the letter

def paper(work):
    s = 512
    x, y = np.meshgrid(np.linspace(0, 1, s), np.linspace(0, 1, s))
    P = np.stack([x.ravel() * W, y.ravel() * H, np.zeros(s * s)], 1)
    n = (paint.noise3(P, 900, 5) - 0.5) * 0.10 + (paint.noise3(P, 90, 6) - 0.5) * 0.12 + (paint.noise3(P, 30, 7) - 0.5) * 0.10
    col = np.array((0.86, 0.78, 0.62), np.float32) * (1 + n.reshape(s, s))[..., None]
    edge = np.minimum(np.minimum(x, 1 - x) * W, np.minimum(y, 1 - y) * H)
    col = paint.mix(col, (0.55, 0.42, 0.26), paint.smooth(0.009, 0.0, edge) * 0.6)
    # the folded flaps: shadow lines and a lifted edge
    height = n.reshape(s, s) * 2
    im = Image.new("L", (s, s), 0)
    d = ImageDraw.Draw(im)
    d.line([(4, 6), (s * 0.5, s * 0.56), (s - 4, 6)], fill=255, width=4)
    d.line([(4, s - 6), (s * 0.40, s * 0.47)], fill=200, width=3)
    d.line([(s - 4, s - 6), (s * 0.60, s * 0.47)], fill=200, width=3)
    lines = np.asarray(im.filter(ImageFilter.GaussianBlur(1.5)), np.float32) / 255
    col = paint.mix(col, (0.42, 0.30, 0.17), lines * 0.75)
    height = height + lines * 3
    return (paint.save(f"{work}/letter.jpg", col), paint.save(f"{work}/letter_n.jpg", paint.normal_from_height(height, 0.8)))

def wax(work):
    s = 256
    x, y = np.meshgrid(np.linspace(-1, 1, s), np.linspace(1, -1, s))
    r, a = np.hypot(x, y), np.arctan2(y, x)
    heron = motifs.heron(0, 0, 1.0, sprays=False)
    m = heron.sample(x * 0.30, y * 0.33 - 0.015)
    m = np.asarray(Image.fromarray((m * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.2)), np.float32) / 255
    rim = np.exp(-((r - 0.76) / 0.05) ** 2)
    height = rim * 5 + m * 4 + paint.noise2(s, 24, 3) * 2
    col = np.array((0.46, 0.035, 0.035), np.float32) * (0.82 + 0.3 * paint.noise2(s, 40, 4) + 0.35 * m + 0.25 * rim)[..., None]
    return (paint.save(f"{work}/seal.jpg", col), paint.save(f"{work}/seal_n.jpg", paint.normal_from_height(height, 1.6)))

def to_blender(p):
    """glTF axes (X right, Y up, Z out) to Blender."""
    return (p[0], -p[2], p[1])

def letter():
    scene.reset()
    work = f"{ROOT}/art/characters/work/letter"
    os.makedirs(work, exist_ok=True)
    c, n = paper(work)
    mat = scene.material("letter_paper", image=c, normal=n, rough=0.82)
    nx, ny = 9, 7
    verts, faces, uvs = [], [], []
    for side, z in ((1, 1), (-1, -1)):
        base = len(verts)
        for j in range(ny):
            for i in range(nx):
                u, v = i / (nx - 1), j / (ny - 1)
                puff = (np.sin(np.pi * u) * np.sin(np.pi * v)) ** 0.5 if 0 < u < 1 and 0 < v < 1 else 0
                sag = 0.003 * ((u - 0.6) ** 2)
                verts.append(to_blender((CENTRE[0] + (u - 0.5) * W, CENTRE[1] + (v - 0.5) * H, z * T / 2 * (0.3 + puff) - sag)))
        for j in range(ny - 1):
            for i in range(nx - 1):
                a = base + j * nx + i
                f = [a, a + 1, a + nx + 1, a + nx]
                t = [(i / (nx - 1), j / (ny - 1)), ((i + 1) / (nx - 1), j / (ny - 1)), ((i + 1) / (nx - 1), (j + 1) / (ny - 1)), (i / (nx - 1), (j + 1) / (ny - 1))]
                if side < 0:
                    f, t = f[::-1], t[::-1]
                faces.append(f)
                uvs.append(t)
    # close the thin edge
    ring = [i for i in range(nx)] + [j * nx + nx - 1 for j in range(1, ny)] + [(ny - 1) * nx + i for i in range(nx - 2, -1, -1)] + [j * nx for j in range(ny - 2, 0, -1)]
    off = nx * ny
    for k, a in enumerate(ring):
        b = ring[(k + 1) % len(ring)]
        faces.append([a, a + off, b + off, b])
        uvs.append([(0.01, 0.01), (0.01, 0.02), (0.02, 0.02), (0.02, 0.01)])
    body = scene.obj("letter_sheet", verts, faces, uvs, mat, smooth=True)
    c, n = wax(work)
    red = scene.material("letter_wax", image=c, normal=n, rough=0.28)
    rng = np.random.RandomState(2)
    m = 36
    wob = 1 + 0.07 * np.convolve(rng.randn(m + 4), np.ones(5) / 2.2, "valid")[:m]
    centre = (CENTRE[0] - 0.004, CENTRE[1] - 0.001)
    verts, faces, uvs = [], [], []
    rings = ((1.0, T * 0.66), (0.90, T * 0.66 + 0.0032), (0.70, T * 0.66 + 0.0030), (0.55, T * 0.66 + 0.0022), (0.0, T * 0.66 + 0.0026))
    for r, z in rings:
        for i in range(m):
            a = i / m * 2 * np.pi
            rr = 0.0195 * r * (wob[i] if r > 0.8 else 1)
            verts.append(to_blender((centre[0] + rr * np.cos(a), centre[1] + rr * np.sin(a), z)))
    for k in range(len(rings) - 1):
        for i in range(m):
            a, b = k * m + i, k * m + (i + 1) % m
            f = [a, b, b + m, a + m]
            faces.append(f)
            uvs.append([((verts[v][0] - centre[0]) / 0.041 + 0.5, (verts[v][2] - centre[1]) / 0.041 + 0.5) for v in f])
    seal = scene.obj("letter_seal", verts, faces, uvs, red)
    o = rig.join([body, seal], "letter")
    for img in bpy.data.images:
        if img.source == "FILE":
            img.pack()
            short = "//" + os.path.basename(img.filepath_raw)
            img.filepath_raw = short
            for packed in img.packed_files:
                packed.filepath = short
    bpy.ops.wm.save_as_mainfile(filepath=f"{ROOT}/art/characters/letter.blend", compress=True)
    rig.export(f"{ASSETS}/letter.glb", [o])
    print("triangles", scene.tris([o]))
    return o

if __name__ == "__main__":
    letter()
