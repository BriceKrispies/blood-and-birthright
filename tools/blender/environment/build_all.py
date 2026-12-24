"""Build every Crownmarket texture and GLB and write assets/environment/crownmarket.json.

Run with:  /opt/bb-blender/bin/python tools/blender/environment/build_all.py
Everything is repeatable from fixed seeds. Coordinates are glTF metres, origin at Edric's feet on the arcade
floor, +X right, -Z toward the square, bridge and hill. Walkable heights are absolute glTF Y.

Most assets are built where they stand and placed once at the origin, so that one texture is stored and
uploaded once. Trees and groves are placed many times.
"""
import json
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import env_ao  # noqa: E402
import env_high  # noqa: E402
import env_wear  # noqa: E402
import env_market  # noqa: E402
import env_common as C  # noqa: E402
import env_moving  # noqa: E402
import env_seasons  # noqa: E402
import env_textures  # noqa: E402
import env_arcade as A  # noqa: E402
import env_square as S  # noqa: E402
import env_city as T  # noqa: E402
import env_hill as H  # noqa: E402
import env_nature as N  # noqa: E402
import env_place as E  # noqa: E402
import env_props  # noqa: E402
import env_town  # noqa: E402

SQ = S.SQUARE_Y
# Everything that is placed once is shared out between a few files by texture, so that each texture ships
# (and is uploaded) once. A file may not pass 4 MB.
BIN_LIMIT = 3_550_000


def share_out(builders, prefix="set"):
    """Merge the builders' geometry by material, then pack materials that share textures into the files."""
    parts = {}
    for mb in builders:
        for key, p in mb.parts.items():
            dst = parts.setdefault(key, dict(pos=[], nrm=[], uv=[], col=[], idx=[]))
            base = len(dst["pos"])
            for name in ("pos", "nrm", "uv", "col"):
                dst[name].extend(p[name])
            dst["idx"].extend(base + i for i in p["idx"])
    env_high.mark(parts)
    groups = {}
    for key in parts:
        if parts[key]["idx"]:
            groups.setdefault(C.SPECS[key].get("albedo", ""), []).append(key)

    def weigh(keys):
        total = 0
        for key in keys:
            p = parts[key]
            packed = {(a, b, c, d) for a, b, c, d in zip(p["pos"], p["nrm"], p["uv"], p["col"])}
            total += len(packed) * 36 + len(p["idx"]) * 2
        for file in {C.SPECS[keys[0]].get("albedo"), C.SPECS[keys[0]].get("normal")} - {None}:
            total += os.path.getsize(os.path.join(C.TEX_DIR, file))
        return total

    bins = []
    for size, _, keys in sorted(((weigh(k), tex, k) for tex, k in groups.items()), reverse=True):
        for b in bins:
            if b[0] + size <= BIN_LIMIT:
                b[0] += size
                b[1] += keys
                break
        else:
            bins.append([size, list(keys)])
    triangles = {}
    for i, (_, keys) in enumerate(bins):
        name = f"{prefix}_{i + 1}"
        C.write_glb(os.path.join(C.ASSET_DIR, name + ".glb"), name, {k: parts[k] for k in keys})
        triangles[name] = sum(len(parts[k]["idx"]) // 3 for k in keys)
    return triangles


def trees():
    """(asset, position, yaw in degrees)."""
    rng = random.Random(8)
    out = []

    def put(asset, x, y, z):
        out.append((asset, (x, y, z), rng.uniform(0, 360)))

    for x, z in [(-24.5, -16.0), (-25.0, 8.0), (23.5, -16.6), (24.0, 4.0),
                                (-9.0, -24.4), (24.0, 9.0), (-6.0, 12.5), (6.0, 13.0), (27.0, -8.5), (33.0, 4.5),
                                (45.0, -5.0), (49.0, -1.0), (46.0, 4.0)]:
        put("tree_a", x, SQ, z)
    for x, z in [(-27.0, -40.0), (-30.0, -52.0), (34.0, -36.0), (38.0, -52.0), (-40.0, -34.0), (47.0, -40.0)]:
        put("tree_a", x, T.DECK - 0.2, z)
    # woods on the hill and in the gaps of the far town
    placed = 0
    while placed < 180:
        x = rng.uniform(-30.0, 115.0)
        z = rng.uniform(-190.0, -100.0)
        d = H.radial(x, z)
        if d < 0.70 or (d < 0.90 and z > -130 and rng.random() < 0.6) or d > 1.5 or (d < 1.06 and z > -122 and rng.random() < 0.5):
            continue
        put("grove", x, H.height(x, z) - 0.5, z)
        placed += 1
    for _ in range(58):
        x = rng.uniform(-190.0, 210.0)
        z = rng.uniform(-240.0, -185.0)
        put("grove", x, H.height(x, z) - 0.6, z)
    for _ in range(94):
        x = rng.uniform(-90.0, 110.0)
        z = rng.uniform(-112.0, -66.0)
        if H.radial(x, z) > 1.0:
            put("grove", x, H.height(x, z) - 0.3, z)
    return out


def layout(static):
    inst = []

    def add(asset, pos, deg=0.0):
        inst.append({"asset": asset, "position": [round(v, 3) for v in pos], "rotation_y_deg": round(deg, 2)})

    for name in static:
        add(name, (0.0, 0.0, 0.0))
    for asset, pos, deg in trees():
        # the big trees about the town are a size larger in Hugh's years
        if asset == "tree_a":
            for when, scale in (("spring", 1.0), ("autumn", 1.0), ("winter", 1.0), ("later", 1.28)):
                add(asset, pos, deg)
                inst[-1]["when"] = when
                if scale != 1.0:
                    inst[-1]["scale"] = [scale] * 3
        else:
            add(asset, pos, deg)
    return inst


def collision(town):
    boxes = []

    def obb(center, size, yaw=0.0):
        boxes.append({"center": [round(v, 3) for v in center], "size": [round(v, 3) for v in size],
                      "yaw_deg": round(math.degrees(yaw), 2)})

    A.collision(obb)
    S.collision(obb)
    T.collision(obb)
    for asset, pos, _ in trees():
        if asset != "grove" and abs(pos[1] - SQ) < 0.01:
            obb((pos[0], SQ + 1.5, pos[2]), (0.7, 3.0, 0.7))
    return boxes + town.boxes


def walkable(town):
    areas = []

    def rect(x0, x1, z0, z1, y, kind):
        areas.append({"kind": kind, "min": [round(x0, 3), round(z0, 3)], "max": [round(x1, 3), round(z1, 3)],
                      "y": round(y, 3)})

    A.walkable(rect)
    rect(-18.0, T.QUAY_STEP_X, T.QUAY_LEFT + 0.8, 4.2, SQ, "square")
    rect(T.QUAY_STEP_X - 0.1, 18.0, T.QUAY_RIGHT + 0.8, 4.2, SQ, "square")
    x, z = S.PLATFORM
    # not reachable on foot: recorded so that the herald can be stood on the deck
    rect(x - 1.5, x + 1.5, z - 1.2, z + 1.2, SQ + S.DECK, "herald_platform")
    return areas + town.areas


def write_json(triangles, sizes, static, town, dated):
    inst = layout(static) + dated
    inst += [{"asset": n, "position": [round(v, 3) for v in pos], "rotation_y_deg": round(deg, 2)}
             for n, pos, deg in town.instances]
    count = {}
    for i in inst:
        count[i["asset"]] = count.get(i["asset"], 0) + 1
    props = []
    for name, builder, pos, deg in town.props:
        model = env_props.build(name, builder)
        env_ao.roof_over(model, [(pos, deg)], town.static + town.arcade)
        tris = model.export()
        props.append({"name": name, "position": [round(v, 3) for v in pos], "rotation_y_deg": round(deg, 2),
                      "file": f"assets/environment/prop_{name}.glb", "triangles": tris})
    moving = env_moving.write("crownmarket", town.movers)
    instanced, loaded = env_seasons.heaviest(triangles, inst, props + moving)
    doc = {
        "version": 1,
        "units": "metres",
        "axes": "glTF: +Y up, +X right, -Z away from the camera toward the square, bridge and hill",
        "origin": "Edric's feet on the arcade floor",
        "camera_reference": {
            "position": [0.78, 1.67, 2.3],
            "yaw_deg": 0.0,
            "vertical_fov_deg": 45.0,
            "aspect": [16, 9],
            "note": "The game's opening shoulder camera, pitched 0.02 rad down."
        },
        "square_level_y": SQ,
        "assets": {k: {"file": f"assets/environment/{k}.glb", "triangles": triangles[k],
                       "bytes": sizes[k], "instances": count.get(k, 0)} for k in sorted(triangles)},
        "instances": inst,
        "sky": town.sky,
        "collision_boxes": collision(town),
        "walkable_areas": walkable(town),
        "spots": town.spots,
        "exits": town.exits,
        "props": props,
        "moving": moving,
        "budget": {"instanced_triangles": instanced, "limit_triangles": 450000,
                   "total_bytes": loaded, "limit_total_bytes": 25 * 1024 * 1024},
    }
    path = os.path.join(C.ASSET_DIR, "crownmarket.json")
    with open(path, "w") as f:
        json.dump(doc, f, indent=1)
    return doc


def main():
    os.makedirs(C.ASSET_DIR, exist_ok=True)
    env_textures.build_all()
    for f in os.listdir(C.ASSET_DIR):
        if f.endswith(".glb") and (f.startswith(("set_", "crownmarket_spring", "crownmarket_autumn", "crownmarket_mk_", "crownmarket_winter", "crownmarket_later")) or f in ("tree_a.glb", "grove.glb")):
            os.remove(os.path.join(C.ASSET_DIR, f))
    builders = A.build_all() + S.build_all()
    mb = C.MB("town_near")
    T.near_town(mb)
    builders.append(mb)
    mb = C.MB("town_far")
    T.far_town(mb, H.height, H.keep_out)
    builders.append(mb)
    mb = C.MB("river_bridge")
    T.river_and_bridge(mb)
    builders.append(mb)
    builders += H.build_all()
    town = E.Place("crownmarket", "open")
    env_town.build(town)
    env_town.winter(town)
    env_town.later(town)
    env_market.build(town)
    for whens, parts in S.SEASONAL.items():
        town.seasonal.setdefault(whens, []).extend(parts)
    builders += town.static
    fallen = C.MB("arcade_litter")
    A.fallen_leaves(fallen)
    town.seasonal.setdefault(("autumn",), []).append(fallen)
    town.arcade = builders
    far = {"town_far", "hill_terrain", "hill_castle"}
    env_ao.bake([b for b in builders if b.name not in far], near=lambda p: abs(p[0]) < 30.0 and -48.0 < p[2] < 30.0, budget=10600,
                thaw=lambda p: p[1] < -1.0 and p[2] < (-19.4 if p[0] >= -3.5 else -24.9))
    env_wear.weather([b for b in builders if b.name not in far], levels=(-1.2, 0.0),
                     near=lambda p: abs(p[0]) < 22.0 and -30.0 < p[2] < 14.0)
    env_high.prepare("crownmarket", builders)
    triangles = share_out(builders)
    extra, dated = env_seasons.pack(town, [b for b in builders if b.name not in far],
                                    near=lambda p: abs(p[0]) < 30.0 and -48.0 < p[2] < 30.0)
    static = sorted(triangles)
    triangles.update(extra)
    for name, model in town.assets.items():
        env_ao.roof_over(model, [(pos, deg) for n, pos, deg in town.instances if n == name]
                         + [(pos, deg) for n, pos, deg, _, _ in town.seasonal_instances if n == name], builders)
        triangles[name] = model.export()
    triangles.update(N.build_all())
    sizes = {k: os.path.getsize(os.path.join(C.ASSET_DIR, k + ".glb")) for k in triangles}
    doc = write_json(triangles, sizes, static, town, dated)
    print(json.dumps(doc["budget"], indent=1))
    for k in sorted(triangles):
        print(f"{k}: {triangles[k]} tris, {sizes[k]} bytes")
    print(len(doc["instances"]), "instances,", len(doc["collision_boxes"]), "boxes,",
          len(doc["walkable_areas"]), "walkable")


if __name__ == "__main__":
    main()
