"""Re-import every environment GLB and check the scenes against the contract.

Run with:  /opt/bb-blender/bin/python tools/blender/environment/check_assets.py [--write]
--write stores the triangle counts in the scene files; --all also requires the four props.
Checks every scene: files, textures, limits, and that each spot, standing place and seat can be used.
Exits non-zero if something is broken.
"""
import json
import math
import os
import struct
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import snow  # noqa: E402
import walking  # noqa: E402
from env_common import ASSET_DIR  # noqa: E402

MAX_BYTES = 4 * 1024 * 1024
MAX_SCENE = 8 * 1024 * 1024
MAX_SCENE_TRIANGLES = 300000
OPENING_BYTES = 13_000_000
SEASONS = ("spring", "autumn", "winter", "later")
DATED = ("instances", "collision_boxes", "walkable_areas", "props", "moving")


def during(doc, season):
    """The scene as it stands at one date."""
    out = dict(doc, **{k: [e for e in doc.get(k, []) if e.get("when") in (None, season)] for k in DATED})
    return out


def check_moving(name, doc, failures):
    for e in doc.get("moving", []):
        where = f"{name} moving {e.get('name')}"
        missing = [k for k in ("name", "file", "position", "rotation_y_deg") if k not in e]
        if missing:
            failures.append(f"{where}: lacks {missing}")
            continue
        if not os.path.exists(os.path.join(ASSET_DIR, os.path.basename(e["file"]))):
            failures.append(f"{where}: no file")
        if not e.get("pecks") and ("axis" in e) == ("end" in e):
            failures.append(f"{where}: needs an axis or an end position, and not both")
        if "axis" in e and abs(math.hypot(*e["axis"]) - 1.0) > 0.01:
            failures.append(f"{where}: axis is not a unit vector")


def triangle_count(doc):
    """Triangles as the file holds them (Blender's import drops the back faces of two-sided cards)."""
    return sum(doc["accessors"][p["indices"]]["count"] // 3 for m in doc["meshes"] for p in m["primitives"])


def gltf_json(path):
    with open(path, "rb") as f:
        head = f.read(20)
        magic, version, length = struct.unpack("<4sII", head[:12])
        assert magic == b"glTF", path
        chunk_len, chunk_type = struct.unpack("<II", head[12:20])
        return json.loads(f.read(chunk_len).decode("utf8"))


def check_one(path, name, doc_asset, failures):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=path)
    meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    lo = [1e9] * 3
    hi = [-1e9] * 3
    normals_ok = True
    for ob in meshes:
        me = ob.data
        me.calc_loop_triangles()
        if not me.loops:
            normals_ok = False
        for v in me.vertices:
            # convert to glTF space (Blender Z-up to glTF Y-up)
            g = (v.co.x, v.co.z, -v.co.y)
            for i in range(3):
                lo[i] = min(lo[i], g[i])
                hi[i] = max(hi[i], g[i])
    size = os.path.getsize(path)
    doc = gltf_json(path)
    tris = triangle_count(doc)
    images = doc.get("images", [])
    tex_issues = []
    for im in images:
        mime = im.get("mimeType")
        if mime not in ("image/jpeg", "image/png"):
            tex_issues.append(f"mime {mime}")
    for img in bpy.data.images:
        if img.name in ("Viewer Node", "Render Result"):
            continue
        w, h = img.size[0], img.size[1]
        if w and h and (w & (w - 1) or h & (h - 1)):
            tex_issues.append(f"non power of two {w}x{h}")
        if max(w, h) > 2048:
            tex_issues.append(f"too large {w}x{h}")
    missing = [m.get("name") for m in doc.get("materials", []) if "pbrMetallicRoughness" not in m]
    size_str = f"{size:>8} B"
    dims = [round(hi[i] - lo[i], 2) for i in range(3)]
    print(f"{name:20s} tris {tris:6d}  {size_str}  dims(m) x{dims[0]:7.2f} y{dims[1]:7.2f} z{dims[2]:7.2f}"
          f"  textures {len(images)} {'OK' if not tex_issues else tex_issues}")
    if size > MAX_BYTES:
        failures.append(f"{name} is over 4 MB")
    if tex_issues:
        failures.append(f"{name}: {tex_issues}")
    if not normals_ok:
        failures.append(f"{name}: no loops")
    return tris, size


# Ways on foot between scenes: scene -> the spots its exits must lead to.
EXITS = {
    "crownmarket": ["CouncilChamber", "Keep", "Crossing"],
    "council": ["Guildhall"],
    "keep": ["Lanes", "Farms"],
    "heron_bridge": ["RiverStairs"],
    "goldacre": ["Keep", "Village"],
    "oakwood": ["Farms"],
}


def check_exits(label, name, doc, built, season, failures):
    """Each way out is on the ground, away from the posts, and whoever comes back through it can walk to the
    arrival post of the spot they asked for."""
    exits = doc.get("exits")
    if exits is None:
        if name != "crownmarket" or "spots" in doc:
            failures.append(f"{label}: no exits")
        return
    if sorted(e["to"] for e in exits) != sorted(EXITS[name]):
        failures.append(f"{label}: exits lead to {[e['to'] for e in exits]}, wanted {EXITS[name]}")
        return
    ground = walking.Ground(doc)
    posts = [(spot, p["position"]) for spot, v in doc["spots"].items() for p in [v["arrive"]] + v["stand"]]
    first = [0.0, 0.0, 0.0] if name == "crownmarket" else next(iter(doc["spots"].values()))["arrive"]["position"]
    reached = ground.reachable(first)
    for i, e in enumerate(exits):
        x, y, z = e["position"]
        r = e["radius"]
        where = f"{label} exit to {e['to']}"
        if not 1.2 <= r <= 1.8:
            failures.append(f"{where}: radius {r}")
        h = ground.height(x, y, z)
        if h is None or abs(h - y) > 0.02:
            failures.append(f"{where}: ground is {h}, not {y}")
            continue
        for k in range(8):
            a = math.pi * k / 4
            h = ground.height(x + math.cos(a), y, z + math.sin(a))
            if h is None or abs(h - y) > 0.5:
                failures.append(f"{where}: less than 1 m inside walkable ground")
                break
        if not walking.got_to(reached, (x, y, z)):
            failures.append(f"{where}: cannot be reached on foot")
        near = min(posts, key=lambda s: math.dist((x, z), (s[1][0], s[1][2])))
        d = math.dist((x, z), (near[1][0], near[1][2]))
        if d < 3.0:
            failures.append(f"{where}: only {d:.2f} m from a post of {near[0]}")
        for other in exits[i + 1:]:
            if math.dist(e["position"], other["position"]) < r + other["radius"] + 1.0:
                failures.append(f"{where}: too close to the exit to {other['to']}")
        # someone arriving through this exit from the scene it leads to, bound for any spot reached that way
        other = next((n for n, spots in SPOTS.items() if e["to"] in spots), None)
        if other not in built:
            continue
        back = [b["to"] for b in built[other].get("exits", []) if b["to"] in SPOTS[name]]
        if not back:
            failures.append(f"{where}: no exit in {other} leads back")
        for spot in back:
            goal = doc["spots"][spot]["arrive"]["position"]
            d = math.hypot(goal[0] - x, goal[2] - z)
            t = (r + 0.4) / d
            start = (x + (goal[0] - x) * t, y, z + (goal[2] - z) * t)
            h = ground.height(*start)
            if h is None or ground.clearance(start[0], h, start[2]) < walking.RADIUS:
                failures.append(f"{where}: no room to arrive beside it")
            elif not walking.straight(ground, (start[0], h, start[2]), goal):
                failures.append(f"{where}: the way to the {spot} arrival post is not clear")


def check_apart(name, doc, failures):
    """The spots of one scene must be far enough apart that walking to another one can be told."""
    items = list(doc["spots"].items())
    for i, (a, va) in enumerate(items):
        for b, vb in items[i + 1:]:
            d = min(math.dist(p["position"], q["position"]) for p in [va["arrive"]] + va["stand"]
                    for q in [vb["arrive"]] + vb["stand"])
            if d <= 3.2:
                failures.append(f"{name}: {a} and {b} have posts only {d:.2f} m apart")


# The spots each scene must hold (docs/CONTRACTS.md, "The other places").
SPOTS = {
    "crownmarket": ["Arcade", "Market", "Guildhall", "Cathedral", "RiverStairs", "Lanes", "Mill"],
    "council": ["CouncilChamber"],
    "keep": ["Keep", "Archive"],
    "heron_bridge": ["Tollhouse", "FerryLanding", "Crossing", "Cottages"],
    "goldacre": ["GrainStores", "Farms"],
    "oakwood": ["Village", "TimberYard", "Chapel"],
}


def check_places(label, name, doc, failures):
    """Spots, stands and seats: on the ground, clear of everything solid and reachable on foot."""
    if "spots" not in doc:
        if name != "crownmarket":
            failures.append(f"{label}: no spots")
        return
    missing = [s for s in SPOTS[name] if s not in doc["spots"]]
    extra = [s for s in doc["spots"] if s not in SPOTS[name]]
    if missing or extra:
        failures.append(f"{label}: spots missing {missing}, unknown {extra}")
    if doc.get("sky") not in ("open", "indoors"):
        failures.append(f"{label}: sky is {doc.get('sky')!r}")
    ground = walking.Ground(doc)
    first = [0.0, 0.0, 0.0] if name == "crownmarket" else next(iter(doc["spots"].values()))["arrive"]["position"]
    reached = ground.reachable(first)
    count = 0
    for spot, v in doc["spots"].items():
        if len(v["stand"]) < 4:
            failures.append(f"{label} {spot}: fewer than four places to stand")
        places = [("arrive", v["arrive"])] + [(f"stand {i}", s) for i, s in enumerate(v["stand"])]
        for label, place in places:
            x, y, z = place["position"]
            where = f"{label} {spot} {label} at ({x}, {y}, {z})"
            count += 1
            h = ground.height(x, y, z)
            if h is None or abs(h - y) > 0.02:
                failures.append(f"{where}: ground is {h}")
                continue
            if ground.clearance(x, y, z) < walking.RADIUS + 0.02:
                failures.append(f"{where}: not clear ({ground.clearance(x, y, z):.2f} m)")
            if not walking.got_to(reached, (x, y, z)):
                failures.append(f"{where}: cannot be reached on foot")
    for seat in doc.get("seats", []):
        x, y, z = seat["position"]
        if ground.height(x, y, z) is None:
            failures.append(f"{label}: {seat['name']} is not over walkable ground")
    if name == "council" and len(doc.get("seats", [])) != 8:
        failures.append("council: needs seven seats and the challenger's place")
    print(f"  {count} arrival and standing places checked, {sum(map(len, reached.values()))} grid points reached")


def main():
    failures = []
    seen = {}
    props_found = []
    built = {}
    for name in SPOTS:
        path = os.path.join(ASSET_DIR, name + ".json")
        if os.path.exists(path):
            with open(path) as f:
                built[name] = json.load(f)
    for name in SPOTS:
        path = os.path.join(ASSET_DIR, name + ".json")
        if not os.path.exists(path):
            print(f"{name}: not built")
            continue
        with open(path) as f:
            doc = json.load(f)
        opening = name == "crownmarket"
        print(f"== {name}")
        tris, sizes = {}, {}
        files = [(k, os.path.join(ASSET_DIR, k + ".glb")) for k in sorted(doc["assets"])]
        files += [(e["name"], os.path.join(ASSET_DIR, os.path.basename(e["file"])))
                  for e in doc.get("props", []) + doc.get("moving", [])]
        for key, file in files:
            if file not in seen:
                seen[file] = check_one(file, key, None, failures)
            tris[key], sizes[file] = seen[file]
        props_found += [p["name"] for p in doc.get("props", [])]
        check_moving(name, doc, failures)
        unknown = {e.get("when") for k in DATED for e in doc.get(k, [])} - {None, *SEASONS}
        if unknown:
            failures.append(f"{name}: unknown dates {unknown}")
        limit_bytes = OPENING_BYTES if opening else MAX_SCENE
        limit_tris = MAX_SCENE_TRIANGLES
        worst = (0, 0)
        for season in SEASONS:
            now = during(doc, season)
            drawn = sum(tris[i["asset"]] for i in now["instances"]) + sum(
                e["triangles"] for e in now["props"] + now["moving"])
            used = {os.path.join(ASSET_DIR, i["asset"] + ".glb") for i in now["instances"]}
            used |= {os.path.join(ASSET_DIR, os.path.basename(e["file"])) for e in now["props"] + now["moving"]}
            total = sum(sizes[f] for f in used)
            worst = (max(worst[0], drawn), max(worst[1], total))
            label = f"{name} in {season}"
            print(f"  {season}: {total} bytes (limit {limit_bytes}); {drawn} triangles (limit {limit_tris})")
            if total > limit_bytes:
                failures.append(f"{label}: {total} bytes is over the limit")
            if drawn > limit_tris:
                failures.append(f"{label}: {drawn} triangles is over the limit")
            if season == "winter":
                snow.check(name, [(os.path.join(ASSET_DIR, i["asset"] + ".glb"), i["position"],
                                   i.get("rotation_y_deg", 0.0)) for i in now["instances"]]
                           + [(os.path.join(ASSET_DIR, os.path.basename(e["file"])), e["position"],
                               e.get("rotation_y_deg", 0.0)) for e in now["props"] + now["moving"]],
                           now["walkable_areas"], {}, failures)
            check_places(label, name, now, failures)
            if "spots" in doc:
                check_apart(label, now, failures)
            check_exits(label, name, now, built, season, failures)
        if "--write" in sys.argv:
            for key in doc["assets"]:
                doc["assets"][key]["triangles"] = tris[key]
            doc["budget"]["instanced_triangles"], doc["budget"]["total_bytes"] = worst
            with open(path, "w") as f:
                json.dump(doc, f, indent=1)
    if len(sys.argv) > 1 and "--all" in sys.argv:
        for prop in ("ferry_book", "mason_tally", "sealed_order", "guild_register"):
            if prop not in props_found:
                failures.append(f"prop {prop} is in no scene")
    if failures:
        print("FAILURES:")
        for x in failures:
            print(" -", x)
        sys.exit(1)
    print("all checks pass")


if __name__ == "__main__":
    main()
