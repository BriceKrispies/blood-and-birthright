"""Texture painting: rasterise UV triangles so every texel knows where it is on the body."""
import numpy as np
from PIL import Image

def raster(tris_uv, attrs, size):
    """tris_uv (n,3,2) in 0..1 with v up; attrs (n,3,k). Returns (size,size,k) and a coverage mask."""
    out = np.zeros((size, size, attrs.shape[2]), np.float32)
    cov = np.zeros((size, size), bool)
    px = tris_uv[..., 0] * size - 0.5
    py = (1 - tris_uv[..., 1]) * size - 0.5
    for t in range(len(tris_uv)):
        x, y, a = px[t], py[t], attrs[t]
        x0, x1 = max(int(np.floor(x.min())) - 1, 0), min(int(np.ceil(x.max())) + 1, size - 1)
        y0, y1 = max(int(np.floor(y.min())) - 1, 0), min(int(np.ceil(y.max())) + 1, size - 1)
        if x1 < x0 or y1 < y0:
            continue
        den = (y[1] - y[2]) * (x[0] - x[2]) + (x[2] - x[1]) * (y[0] - y[2])
        if abs(den) < 1e-9:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1 + 1), np.arange(y0, y1 + 1))
        w0 = ((y[1] - y[2]) * (gx - x[2]) + (x[2] - x[1]) * (gy - y[2])) / den
        w1 = ((y[2] - y[0]) * (gx - x[2]) + (x[0] - x[2]) * (gy - y[2])) / den
        w2 = 1 - w0 - w1
        m = (w0 >= -0.02) & (w1 >= -0.02) & (w2 >= -0.02)
        if not m.any():
            continue
        val = w0[m, None] * a[0] + w1[m, None] * a[1] + w2[m, None] * a[2]
        out[gy[m], gx[m]] = val
        cov[gy[m], gx[m]] = True
    return out, cov

def dilate(img, cov, steps=8):
    img, cov = img.copy(), cov.copy()
    for _ in range(steps):
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            c = np.roll(cov, (dy, dx), (0, 1))
            fill = c & ~cov
            img[fill] = np.roll(img, (dy, dx), (0, 1))[fill]
            cov |= fill
    if (~cov).any():
        img[~cov] = img[cov].mean(axis=0)
    return img

_perm = np.random.RandomState(7).rand(256, 256, 256).astype(np.float32) if False else None
def _hash(ix, iy, iz, seed):
    h = (ix * 374761393 + iy * 668265263 + iz * 1442695041 + seed * 1013904223) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFF).astype(np.float32) / 65535.0

def noise3(p, freq, seed=0):
    """Value noise, 0..1, on (n,3) points."""
    q = p * freq
    i = np.floor(q).astype(np.int64)
    f = q - i
    f = f * f * (3 - 2 * f)
    out = 0
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                w = (f[:, 0] if dx else 1 - f[:, 0]) * (f[:, 1] if dy else 1 - f[:, 1]) * (f[:, 2] if dz else 1 - f[:, 2])
                out = out + w * _hash(i[:, 0] + dx, i[:, 1] + dy, i[:, 2] + dz, seed)
    return out

def noise2(size, cell, seed=0):
    r = np.random.RandomState(seed).rand(max(2, size // cell), max(2, size // cell))
    im = Image.fromarray((r * 255).astype(np.uint8)).resize((size, size), Image.BICUBIC)
    return np.asarray(im, np.float32) / 255.0

def mix(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return a * (1 - t) + np.asarray(b, np.float32) * t

def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)

def seg_dist(p, a, b):
    ab = b - a
    t = np.clip(((p - a) @ ab) / (ab @ ab + 1e-12), 0, 1)
    return np.linalg.norm(p - a - t[:, None] * ab, axis=1), t

def normal_from_height(h, strength):
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * 0.5 * strength
    dy = (np.roll(h, 1, 0) - np.roll(h, -1, 0)) * 0.5 * strength
    n = np.stack([-dx, -dy, np.ones_like(h)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return n * 0.5 + 0.5

def save(path, arr, quality=92):
    a = (np.clip(arr, 0, 1) * 255 + 0.5).astype(np.uint8)
    im = Image.fromarray(a)
    if path.endswith(".jpg"):
        im.save(path, quality=quality)
    else:
        im.save(path, optimize=True)
    return path
