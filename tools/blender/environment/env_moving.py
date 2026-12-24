"""Parts the game may move: each its own GLB with its pivot at the model's origin, listed in `moving`.

At rest a part stands at `position`, turned `rotation_y_deg` about +Y. A door's leaf runs along the model's +X from
its hinge; turning it to `closed_rotation_y_deg` shuts it. Sails and wheels turn about `axis` (in scene space)
through `position`. A ferry may be drawn anywhere on the straight line from `position` to `end`."""
import os

import env_ao
import env_high
import env_place as E
from env_common import ASSET_DIR, MB


def door(w, spring, rise=0.0, key="oak", braced=False, tint=None):
    """A builder for one leaf, `w` wide, hinged at the origin: square up to `spring`, then following half of an arch
    of `rise`, so that two of them shut a doorway of width 2w. A braced leaf has ledges and a slanting brace."""
    def build(mb):
        top = [p for p in E.arch_points(0.0, 2 * w, spring, spring + rise) if p[0] <= w + 1e-6] if rise else \
            [(0.0, spring), (w, spring)]
        if top[-1][0] < w - 1e-3:
            top.append((w, spring + rise))
        mb.extrude(key, [[(0.012, 0.0), (w - 0.006, 0.0)] + [(min(max(x, 0.012), w - 0.006), y) for x, y in top[::-1]]],
                   (0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), 0.09, tint=tint)
        if braced:
            for side in (-0.066, 0.066):
                for y in (0.24, spring * 0.5, spring - 0.22):
                    mb.box("oak", (w / 2, y, side), w - 0.1, 0.17, 0.045)
                for lo, hi in ((0.24, spring * 0.5), (spring * 0.5, spring - 0.22)):
                    E.beam(mb, "oak", (0.12, lo, side), (w - 0.12, hi, side), 0.04)
            return
        for y in (0.35, spring - 0.25):
            for side in (-0.052, 0.052):
                mb.box("iron", (w * 0.38, y, side), w * 0.72, 0.07, 0.012)
        for side in (-0.06, 0.06):
            mb.lathe("iron", (w * 0.84, spring * 0.48, side), [(0.0, 0.0), (0.035, 0.02), (0.0, 0.04)], seg=8)
    return build


def write(scene, parts):
    """Export the parts of `scene`; return their entries for the scene file."""
    for f in os.listdir(ASSET_DIR):
        if f.startswith(f"mv_{scene}_") and f.endswith(".glb"):
            os.remove(os.path.join(ASSET_DIR, f))
    entries = []
    for name, builder, pos, deg, extra in parts:
        mb = MB(f"mv_{scene}_{name}")
        builder(mb)
        env_ao.bake([mb], budget=200)  # shaded by itself alone: it does not stay where it is
        env_high.hung(mb.parts)
        tris = mb.export()  # (a part listed at several dates is written once over)
        entries.append(dict(name=name, file=f"assets/environment/mv_{scene}_{name}.glb",
                            position=[round(v, 3) for v in pos], rotation_y_deg=round(deg, 2), triangles=tris, **extra))
    return entries


def bytes_of(entries):
    return sum(os.path.getsize(os.path.join(ASSET_DIR, os.path.basename(e["file"]))) for e in entries)
