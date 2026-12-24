"""Packing what belongs to one date only (docs/CONTRACTS.md, `when`), and counting what shows together."""
import os

import env_ao
import env_common as C

SEASONS = ("autumn", "winter", "later")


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
    for name, pos, deg, whens in place.seasonal_instances:
        inst += [{"asset": name, "position": [round(v, 3) for v in pos], "rotation_y_deg": round(deg, 2), "when": w}
                 for w in whens]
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
