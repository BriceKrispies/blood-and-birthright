"""Parts the game may move: each its own GLB with its pivot at the model's origin, listed in `moving`.

At rest a part stands at `position`, turned `rotation_y_deg` about +Y. A door's leaf runs along the model's +X from
its hinge; turning it to `closed_rotation_y_deg` shuts it. Sails and wheels turn about `axis` (in scene space)
through `position`. A ferry may be drawn anywhere on the straight line from `position` to `end`."""
import os

import env_place as E
from env_common import ASSET_DIR, MB


def door(w, h, key="oak"):
    """A builder for one leaf, `w` wide and `h` high, hinged at the origin."""
    def build(mb):
        E.plank_door(mb, w / 2, 0.0, 0.0, w, h, 0.0, key)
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
        tris = mb.export()  # (a part listed at several dates is written once over)
        entries.append(dict(name=name, file=f"assets/environment/mv_{scene}_{name}.glb",
                            position=[round(v, 3) for v in pos], rotation_y_deg=round(deg, 2), triangles=tris, **extra))
    return entries


def bytes_of(entries):
    return sum(os.path.getsize(os.path.join(ASSET_DIR, os.path.basename(e["file"]))) for e in entries)
