"""Packing what belongs to one date only (docs/CONTRACTS.md, `when`), and counting what shows together."""
import os

import env_ao
import env_common as C
from env_place import glb_triangles

SEASONS = ("spring", "autumn", "winter", "later")


def pack(place, base, placed=(), near=None):
    """Shade and write the seasonal builders of `place` against the `base` builders. Returns the triangles of
    each file written and the instances that show them."""
    from build_all import share_out
    triangles, inst = {}, []
    for whens, builders in sorted(place.seasonal.items()):
        env_ao.bake(builders, occluders=base, placed=placed, near=near, budget=2500)
        written = share_out(builders, f"{place.name}_{'_'.join(whens)}")
        triangles.update(written)
        for name in sorted(written):
            inst += [{"asset": name, "position": [0.0, 0.0, 0.0], "rotation_y_deg": 0.0, "when": w} for w in whens]
    for name, pos, deg, whens, scale in place.seasonal_instances:
        if name in ("tree_a", "grove") and name not in triangles and os.path.exists(os.path.join(C.ASSET_DIR, name + ".glb")):
            triangles[name] = glb_triangles(os.path.join(C.ASSET_DIR, name + ".glb"))
        for w in whens:
            entry = {"asset": name, "position": [round(v, 3) for v in pos], "rotation_y_deg": round(deg, 2), "when": w}
            if scale != 1.0:
                entry["scale"] = [scale] * 3
            inst.append(entry)
    return triangles, inst


def budget(assets, inst, others, season):
    """(triangles drawn, bytes loaded) at one date. `others`: prop and moving entries."""
    shown = [i for i in inst if i.get("when") in (None, season)]
    extra = [e for e in others if e.get("when") in (None, season)]
    triangles = sum(assets[i["asset"]][0] for i in shown) + sum(e["triangles"] for e in extra)
    files = {assets[i["asset"]][1] for i in shown}
    files |= {os.path.join(C.ASSET_DIR, os.path.basename(e["file"])) for e in extra}
    return triangles, sum(os.path.getsize(f) for f in files)


def heaviest(triangles, inst, others):
    """The largest triangle count and the largest load of any one date."""
    assets = {k: (v, os.path.join(C.ASSET_DIR, k + ".glb")) for k, v in triangles.items()}
    both = [budget(assets, inst, others, s) for s in SEASONS]
    return max(t for t, _ in both), max(b for _, b in both)
