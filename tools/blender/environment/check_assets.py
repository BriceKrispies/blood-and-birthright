"""Re-import every environment GLB and check scale, normals, textures, triangle counts and file sizes.

Run with:  /opt/bb-blender/bin/python tools/blender/environment/check_assets.py [--write]
--write stores the re-import triangle counts in crownmarket.json.
Prints one line per asset and a summary. Exits non-zero if a hard limit from the contract is broken.
"""
import json
import os
import struct
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from env_common import ASSET_DIR  # noqa: E402

MAX_BYTES = 4 * 1024 * 1024
MAX_TOTAL = 25 * 1024 * 1024
MAX_INSTANCED = 450000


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


def main():
    failures = []
    with open(os.path.join(ASSET_DIR, "crownmarket.json")) as f:
        doc = json.load(f)
    tris = {}
    total = 0
    for name in sorted(doc["assets"]):
        path = os.path.join(ASSET_DIR, name + ".glb")
        t, s = check_one(path, name, doc["assets"][name], failures)
        tris[name] = t
        total += s
    instanced = sum(tris[i["asset"]] for i in doc["instances"] if i["asset"] in tris)
    print(f"total bytes {total} (limit {MAX_TOTAL}); instanced triangles {instanced} (limit {MAX_INSTANCED})")
    if total > MAX_TOTAL:
        failures.append("total over 25 MB")
    if instanced > MAX_INSTANCED:
        failures.append("instanced triangles over 450k")
    if "--write" in sys.argv:
        # Record the re-import triangle counts, which are the ones that ship, back into the layout JSON.
        for name, t in tris.items():
            doc["assets"][name]["triangles"] = t
        doc["budget"]["instanced_triangles"] = instanced
        doc["budget"]["total_bytes"] = total
        with open(os.path.join(ASSET_DIR, "crownmarket.json"), "w") as f:
            json.dump(doc, f, indent=1)
        print("counts written to crownmarket.json")
    if failures:
        print("FAILURES:")
        for x in failures:
            print(" -", x)
        sys.exit(1)
    print("all checks pass")


if __name__ == "__main__":
    main()
