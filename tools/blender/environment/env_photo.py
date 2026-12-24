"""Surfaces taken from public-domain (CC0) photographs of Poly Haven, graded to the game's palette.

Two things are made here:
- `base()` replaces some of the painted textures in art/environment/textures, which the models carry;
- `library()` writes the close-range layers in crates/game/src/render/surfaces, which the renderer lays over every
  surface of the same kind. A layer holds no colour: red is how light the grain is, green and blue are its slope.

The photographs are not kept in the repository. They are fetched once into CC0_DIR (by default a folder in the
system's temporary directory). Every one is listed in docs/ASSETS.md.
"""
import io
import os
import subprocess
import tempfile

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
TEX_DIR = os.path.join(ROOT, "art", "environment", "textures")
LAYERS = os.path.join(ROOT, "crates", "game", "src", "render", "surfaces")
CC0_DIR = os.environ.get("CC0_DIR") or os.path.join(tempfile.gettempdir(), "bb-cc0")
URL = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/{0}/{0}_{1}_1k.jpg"


def photo(name, kind):
    path = os.path.join(CC0_DIR, f"{name}_{kind}.jpg")
    if not os.path.exists(path):
        os.makedirs(CC0_DIR, exist_ok=True)
        subprocess.run(["curl", "-sSf", "-m", "120", "-o", path, URL.format(name, kind)], check=True)
    img = Image.open(path)
    img = img.convert("RGB")
    if img.size[0] != img.size[1]:
        img = img.resize((1024, 1024), Image.LANCZOS)
    return np.asarray(img, dtype=np.float64) / 255.0


def lin(c):
    return np.asarray(c, dtype=np.float64) ** 2.2


def blur(a, sigma):
    """A Gaussian blur that wraps round, so that a tile stays a tile. Sigma in texels."""
    h, w = a.shape[:2]
    fy, fx = np.fft.fftfreq(h)[:, None], np.fft.fftfreq(w)[None, :]
    k = np.exp(-2 * (np.pi * sigma) ** 2 * (fx * fx + fy * fy))
    if a.ndim == 2:
        return np.fft.ifft2(np.fft.fft2(a) * k).real
    return np.stack([blur(a[..., i], sigma) for i in range(a.shape[2])], axis=-1)


def shrink(a, size):
    k = a.shape[0] // size
    if k <= 1:
        return a
    return a.reshape(size, k, size, k, *a.shape[2:]).mean(axis=(1, 3))


def bright(a):
    return a @ np.array([0.2126, 0.7152, 0.0722])


def grade(a, mean, contrast=1.0, hue=0.5, even=0.6):
    """Bring a photograph (linear) to the mean colour `mean` (as seen, 0..1). `even` takes out broad patches,
    which would show the repeat; `hue` is how much of its own colour differences it keeps."""
    n = a.shape[0]
    a = np.maximum(a, 1e-4)
    l = np.maximum(bright(a), 1e-4)
    broad = blur(np.log(l), n / 10)
    tone = np.log(l) - broad * even
    tone = (tone - tone.mean()) * contrast
    tint = np.log(a / l[..., None])
    tint -= tint.mean(axis=(0, 1))
    tone = np.where(tone > 0.45, 0.45 + (tone - 0.45) * 0.25, tone)  # a pale knot would be seen in every repeat
    out = lin(mean) * np.exp(tone[..., None] + tint * hue)
    out *= lin(mean) / out.mean(axis=(0, 1))
    return np.clip(out, 0, 1)


def slope(a, strength):
    v = a * 2 - 1
    xy = v[..., :2] * strength
    z = np.sqrt(np.maximum(1 - (xy ** 2).sum(-1), 0.05))
    n = np.concatenate([xy, z[..., None]], -1)
    return n / np.linalg.norm(n, axis=-1, keepdims=True)


def save(path, a, quality, subsampling=0):
    img = Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8), "RGB")
    img.save(path, "JPEG", quality=quality, subsampling=subsampling, optimize=True)


# Close to, the renderer's layers give the fine relief, so only large blocks need the full normal map.
FULL_RELIEF = {"stone", "cobble"}


def emit(name, albedo, normal, size=512, quality=70):
    save(os.path.join(TEX_DIR, name + "_albedo.jpg"), shrink(albedo, size) ** (1 / 2.2), quality, 2)
    if normal is not None:
        full = name in FULL_RELIEF
        n = shrink(normal, size if full else size // 2)
        n /= np.linalg.norm(n, axis=-1, keepdims=True)
        save(os.path.join(TEX_DIR, name + "_normal.jpg"), n * 0.5 + 0.5, 42 if full else 75)


# name: photograph, mean colour, contrast, hue kept, evening out, normal strength
BASE = {
    "stone": ("medieval_blocks_03", (0.69, 0.60, 0.475), 0.68, 0.9, 0.7, 1.3),
    "stone_old": ("sandstone_blocks_05", (0.56, 0.52, 0.43), 0.72, 0.7, 0.6, 0.8),
    "plaster": ("medieval_wall_01", (0.80, 0.715, 0.56), 0.70, 0.35, 0.75, 0.7),
    "paving": ("sandstone_blocks_08", (0.62, 0.54, 0.43), 2.3, 1.2, 0.5, 3.0),
    "cobble": ("cobblestone_floor_08", (0.50, 0.44, 0.37), 1.0, 1.5, 0.8, 1.0),
    "timber": ("rough_wood", (0.30, 0.225, 0.165), 1.0, 0.8, 0.6, 1.0),
    "oak": ("dark_wood", (0.365, 0.305, 0.245), 0.85, 0.3, 0.8, 0.8),
    "planks": ("weathered_planks", (0.40, 0.295, 0.205), 1.3, 0.4, 0.5, 1.0),
    "roof": ("roof_tiles_14", (0.53, 0.285, 0.185), 1.0, 1.0, 0.55, 1.0),
    "slate": ("roof_slates_02", (0.285, 0.315, 0.365), 1.1, 1.0, 0.6, 1.3),
    "dirt": ("brown_mud_dry", (0.42, 0.33, 0.235), 0.55, 1.0, 0.95, 0.5),
    "meadow": ("leafy_grass", (0.30, 0.34, 0.165), 1.2, 1.0, 0.8, 0.8),
    "thatch": ("thatch_roof_angled", (0.50, 0.42, 0.285), 1.0, 0.5, 0.7, 1.0),
    "rock": ("rock_pitted_mossy", (0.44, 0.42, 0.37), 1.0, 0.8, 0.5, 1.0),
    "trim": ("worn_rock_natural_01", (0.70, 0.61, 0.48), 0.6, 0.5, 0.8, 0.6),
}


def base(names=None):
    for name in names or BASE:
        source, mean, contrast, hue, even, bump = BASE[name]
        a, n = photo(source, "diff") ** 2.2, slope(photo(source, "nor_gl"), bump)
        if name == "oak":  # its grain lies level in the photograph, and stands in the game
            a, n = np.rot90(a), np.rot90(n)
            n = np.stack([-n[..., 1], n[..., 0], n[..., 2]], -1)
        emit(name, grade(a, mean, contrast, hue, even), n)


# ---- the renderer's layers ----------------------------------------------------------------------------------

def noise(n, seed, low, high, stretch=(1.0, 1.0), fall=1.0):
    """Tiling noise between two frequencies (waves per tile), 0..1 with mean a half."""
    r = np.random.default_rng(seed)
    f = np.fft.fft2(r.standard_normal((n, n)))
    fy, fx = np.fft.fftfreq(n)[:, None] * n * stretch[1], np.fft.fftfreq(n)[None, :] * n * stretch[0]
    k = np.hypot(fx, fy)
    band = np.where((k >= low) & (k <= high), 1.0 / np.maximum(k, 1.0) ** fall, 0.0)
    a = np.fft.ifft2(f * band).real
    a /= a.std()
    return np.clip(0.5 + a * 0.2, 0, 1)


def grunge(n=512):
    """red: broad stains; green: runs down a wall; blue: the breakup of moss, lichen and chips"""
    blotch = noise(n, 1, 1, 60, fall=1.5)
    runs = noise(n, 2, 6, 90, stretch=(1.0, 14.0), fall=0.9)
    speck = noise(n, 3, 8, 200, fall=1.0)
    return np.stack([blotch, runs, speck], -1)


def wicker(n=512, across=8, up=16):
    """Canes woven in and out of upright stakes: red how light, green and blue the slope."""
    y, x = np.mgrid[0:n, 0:n] / n
    row = np.floor(y * up)
    v = y * up - row
    cane = np.sqrt(np.clip(1 - (2 * v - 1) ** 2, 0, 1))
    over = np.sin(np.pi * (x * across + row))  # each cane passes before the stakes its neighbour passes behind
    h = cane * (0.55 + 0.45 * over)
    stake = np.sqrt(np.clip(1 - ((x * across % 1.0 - 0.5) / 0.22) ** 2, 0, 1)) * 0.55
    h = blur(np.maximum(h, stake), 1.5)
    gx, gy = np.roll(h, -1, 1) - np.roll(h, 1, 1), np.roll(h, 1, 0) - np.roll(h, -1, 0)
    k = 0.32 / np.sqrt((gx ** 2 + gy ** 2).mean()) * 0.5
    tone = 0.16 + 0.62 * h + (noise(n, 9, 4, 120, stretch=(1.0, 0.2)) - 0.5) * 0.35
    return np.stack([np.clip(tone, 0, 1), np.clip(0.5 - gx * k, 0, 1), np.clip(0.5 - gy * k, 0, 1)], -1)


def ripples(n=512):
    """Wind waves on a tile: red the height, green and blue the slope."""
    r = np.random.default_rng(5)
    f = np.fft.fft2(r.standard_normal((n, n)))
    ky, kx = np.fft.fftfreq(n)[:, None] * n, np.fft.fftfreq(n)[None, :] * n
    k = np.maximum(np.hypot(kx, ky), 1e-6)
    along = np.abs(kx * 0.92 + ky * 0.38) / k
    band = np.where((k > 3) & (k < 110), k ** -2.1, 0.0) * (0.12 + along ** 3)
    h = f * band
    gx = np.fft.ifft2(h * 1j * kx).real
    gy = np.fft.ifft2(h * 1j * ky).real
    h = np.fft.ifft2(h).real
    s = np.sqrt((gx ** 2 + gy ** 2).mean())
    return np.stack([0.5 + 0.17 * h / h.std(), 0.5 + 0.17 * gx / s, 0.5 + 0.17 * gy / s], -1)


def layer(source, bump=1.0, contrast=1.0, even=1.0, size=512):
    a, n = photo(source, "diff") ** 2.2, photo(source, "nor_gl")
    l = np.log(np.maximum(bright(a), 1e-3))
    l = l - blur(l, l.shape[0] / 14) * even
    l = l - l.mean()
    l *= 0.16 * contrast / l.std()
    v = (n[..., :2] * 2 - 1) * bump
    v = v - blur(v, l.shape[0] / 14)
    l, v = shrink(l, size), shrink(v, size)
    return np.stack([0.5 + l, 0.5 + 0.5 * v[..., 0], 0.5 + 0.5 * v[..., 1]], -1)


# In the order the renderer numbers them: see `Finish` in render/mod.rs.
def layers():
    return [
        ("grunge", grunge()),
        ("ripples", ripples()),
        ("stone", layer("sandstone_cracks", 1.0, 0.9)),
        ("plaster", layer("plastered_wall", 1.6, 0.6)),
        ("wood", layer("rough_wood", 1.0, 1.1, even=0.7)),
        ("cloth", layer("hessian_230", 0.9, 0.9)),
        ("grit", layer("brown_mud_dry", 0.8, 1.0)),
        ("turf", layer("leafy_grass", 0.9, 1.0)),
        ("bark", layer("bark_brown_02", 1.0, 1.1)),
        ("metal", layer("rust_coarse_01", 1.0, 0.8)),
        ("wicker", wicker()),
    ]


def library():
    os.makedirs(LAYERS, exist_ok=True)
    for name, a in layers():
        save(os.path.join(LAYERS, name + ".jpg"), a, 62 if name == "cloth" else 80)


if __name__ == "__main__":
    base()
    library()
