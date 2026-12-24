"""Builds one person: body, hair, clothes, rig, clips; saves the .blend and exports the GLB.

usage: python build.py <name> [--preview] [--lod]
"""
import os, sys, json, struct, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import bpy
from mathutils import Vector, Matrix
import scene, skin, body, people, rig, anim, hair

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
ART = f"{ROOT}/art/characters"
ASSETS = f"{ROOT}/assets/characters"

def slim(objs, budget, floor=0.0):
    """Collapse the big meshes to fit a townsperson's share; shape keys and UVs come along.

    `floor` is the least share of its triangles a mesh may keep. Garments have few to begin with: asked for more
    than that, they fall into holes."""
    total = scene.tris(objs)
    if total <= budget:
        return
    big = [o for o in objs if scene.tris([o]) > 500 and "_net_" not in o.name and o.name not in ("hat", "hood", "veil_cap")]
    spare = budget - (total - scene.tris(big))
    ratio = max(floor, spare / scene.tris(big))
    for o in big:
        bpy.ops.object.select_all(action="DESELECT")
        bpy.context.view_layer.objects.active = o
        o.select_set(True)
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.quads_convert_to_tris()
        bpy.ops.mesh.decimate(ratio=ratio)
        bpy.ops.object.mode_set(mode="OBJECT")

def build(name):
    P = people.PEOPLE[name]
    work = f"{ART}/work/{name}"
    os.makedirs(work, exist_ok=True)
    os.makedirs(ASSETS, exist_ok=True)
    scene.reset()
    b = body.Body(**P["body"])
    mod = __import__(P["outfit"])
    pre = anim.Actor(rig.Skeleton(dict(b.bones)))
    P["held"] = {s: pre.solve_wrap(s, r) for s, (_, r) in P.get("hold", {}).items()}
    P["palm"] = {s: pre.palm[s].copy() for s in "lr"}
    cloth_objs, cloth_bones, sockets, skin_faces = mod.outfit(b, work, P) if P["outfit"] in ("folk", "edric") else mod.outfit(b, work)
    factors = P["factors"] = {}
    hair_obj, brow_obj = hair.make(b, P, work, name, factors)
    cover = [([v.co[:] for v in o.data.vertices], [list(p.vertices) for p in o.data.polygons]) for o in cloth_objs + hair_obj if not o.name.endswith("_beard")]
    face = skin.Skin(b, skin_faces, P["look"], work, name, P.get("skin_size", 1024), cover).objs
    face += skin.teeth(b, work, name)
    face += skin.lashes(b, P["look"], work, name, P.get("lash", 1.0))
    eye_objs = skin.eyes(b, P["look"], work, name)
    if P.get("budget"):
        # a face is what people are told apart by, so the clothes give way first
        slim(cloth_objs, 4600, floor=0.90)
        slim(face, P.get("face_budget", 5200))
    face += brow_obj

    bones = dict(b.bones)
    bones.update(cloth_bones)
    sockets = dict(sockets)
    probe = anim.Actor(rig.Skeleton(bones), P.get("grip_end", "near"))
    for s in "lr":
        at, x_, y_, _ = probe.socket(s)
        if s == "r":        # raised on the sheet: the pinch sits low, and the other fingers show under its edge
            at = at + y_ * P.get("letter_rise", 0.0)
        sockets.setdefault(f"socket_hand_{s}", (at, f"hand_{s}"))
        g = probe.grip[s]
        print("grip", s, "pad gap %.4f" % g["gap"], "hand inside sheet %.4f" % g["bad"])
    for n, (at, parent) in sockets.items():
        bones[n] = (np.asarray(at), np.asarray(at) + [0, 0, 0.04], parent)
    sk = rig.Skeleton(bones)
    for s in "lr":
        sk.orient[f"socket_hand_{s}"] = Matrix(probe.socket(s)[1:]).transposed()
    sk.build()

    if P.get("lod"):        # a crowd shares its bodies: vertex alpha says which cloth takes another dye
        dyed = ("body", "skirt", "roll_l", "roll_r", "hood") + (() if "sleeve" in P["wear"] else ("sleeve_l", "sleeve_r"))
        for o in cloth_objs:
            scene.colour(o, 1.0, float(o.name.split(".")[0] in dyed))
        for o in eye_objs:
            scene.colour(o, 1.0)
        for o in face:
            if not o.data.color_attributes:
                scene.colour(o, 1.0)
    head = rig.join(face, f"{name}_face")
    rest = rig.join(eye_objs + cloth_objs, f"{name}_costume")
    crown = rig.join(hair_obj, f"{name}_hair")
    for o in (head, rest, crown):
        sk.bind(o)
    return b, sk, [head, rest, crown], P

def clips(name, sk, P, b):
    a = anim.Actor(sk, P.get("grip_end", "near"))
    kind = P.get("kind", "hero")
    a.sword = P["outfit"] == "edric"
    a.legs_under = P.get("wear", {}).get("length") == "calf"
    a.style, a.loose = P.get("stance"), P["outfit"] == "folk"
    # the front of the belly, so that folded hands rest on the clothes and not in them
    waist = b.bones["thigh_l"][0][2] + 0.13
    ids = body.BASE.group_verts("body")
    V = b.v[ids]
    front = V[(np.abs(V[:, 2] - waist) < 0.06) & (np.abs(V[:, 0]) < 0.10), 1].min()
    a.belly = float(front) - P.get("wear", {}).get("thick", 0.012) - 0.012
    info = {}
    gown = P.get("gown", False)
    def add(clip, poses, **extra):
        if "cloak_sleeve_l" in sk.head and not clip.startswith("sit"):
            anim.fall_sleeves(a, poses, extra.get("loop", True))
        rig.bake(sk, clip, poses)
        info[clip] = dict(duration=round((len(poses) - 1) / 30, 4), loop=extra.pop("loop", True), **extra)
    held = P.get("held")
    for s, g in (held or {}).items():
        g["what"] = P["hold"][s][0]
    add("idle", anim.carry_idle(a, held) if held else anim.idle(a, gown=gown))
    if held:
        poses, stride = anim.carry_walk(a, held, gown)
    else:
        poses, stride = anim.walk(a, gown)
    add("walk", poses, stride=stride, speed=round(stride / ((len(poses) - 1) / 30), 4))
    if kind == "hero":
        poses, stride = anim.run(a, gown)
        add("run", poses, stride=stride, speed=round(stride / ((len(poses) - 1) / 30), 4))
        add("talk", anim.talk(a))
    if kind == "crowd":
        add("look_about", anim.look_about(a, gown=gown))
    if kind == "principal":
        add("talk", anim.talk(a))
    if kind in ("hero", "principal"):
        add("sit_idle", anim.sit_idle(a))
        add("sit_talk", anim.sit_talk(a))
        add("sit_raise_hand", anim.sit_raise_hand(a), loop=False)
    if kind == "crowd" and "child" not in name:
        add("sit_idle", anim.sit_idle(a))
    if "talk" not in info:
        add("talk", anim.held_talk(a, held) if held else anim.talk(a))
    if "herald" in name:
        add("herald_proclaim", anim.herald_proclaim(a, held))
    for clip, fn, extra in P.get("clips", []):
        add(clip, getattr(anim, fn)(a), **extra)
    path = f"{ASSETS}/clips.json"
    table = json.load(open(path)) if os.path.exists(path) else {}
    table[name] = info
    json.dump(table, open(path, "w"), indent=1, sort_keys=True)

def finish(path, factors):
    """Give each hair material its own colour (the strand sheet is grey and the same for everyone), then store weights,
    colours, texture places and turns in the small whole-number forms glTF allows. The game rounds the first two to
    bytes anyway."""
    raw = open(path, "rb").read()
    n = struct.unpack("<I", raw[12:16])[0]
    j = json.loads(raw[20:20 + n])
    blob = raw[28 + n:]
    for m in j["materials"]:
        if m["name"] in factors:
            m["pbrMetallicRoughness"]["baseColorFactor"] = [round(x, 5) for x in factors[m["name"]]] + [1.0]
    wide = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}
    kind = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
    views = [blob[v.get("byteOffset", 0):v.get("byteOffset", 0) + v["byteLength"]] for v in j["bufferViews"]]
    done = set()
    def pack(i, to, how):
        a = j["accessors"][i]
        if i in done or "bufferView" not in a or "sparse" in a:
            return
        done.add(i)
        k = wide[a["type"]]
        x = np.frombuffer(views[a["bufferView"]], kind[a["componentType"]], a["count"] * k).reshape(-1, k)
        if a["componentType"] != 5126 and a.get("normalized"):
            x = x.astype(np.float64) / np.iinfo(kind[a["componentType"]]).max
        x = how(x)
        if x is None:
            return
        views[a["bufferView"]] = x.astype(kind[to]).tobytes()
        a["componentType"] = to
        a["normalized"] = True
        a.pop("min", None), a.pop("max", None)
    def shares(x):
        x = x / np.maximum(x.sum(1, keepdims=True), 1e-9) * 255
        low = np.floor(x)
        order = np.argsort(np.argsort(-(x - low), 1), 1)
        return low + (order < (255 - low.sum(1, keepdims=True)))
    for m in j["meshes"]:
        for p in m["primitives"]:
            at = p["attributes"]
            for key, to, how in (("WEIGHTS_0", 5121, shares), ("COLOR_0", 5121, lambda x: np.round(np.clip(x, 0, 1) * 255)),
                                 ("JOINTS_0", 5121, lambda x: x),
                                 ("TEXCOORD_0", 5123, lambda x: np.round(x * 65535) if x.min() >= 0 and x.max() <= 1 else None)):
                if key in at:
                    pack(at[key], to, how)
                    if key == "JOINTS_0":
                        j["accessors"][at[key]].pop("normalized", None)
    for a in j.get("animations", []):
        for c in a["channels"]:
            if c["target"]["path"] == "rotation":
                pack(a["samplers"][c["sampler"]]["output"], 5122, lambda x: np.round(x * 32767))
    # a joint that keeps its place and size in every clip needs no curves for them
    def still(c, a):
        node, path = j["nodes"][c["target"]["node"]], c["target"]["path"]
        x = j["accessors"][a["samplers"][c["sampler"]]["output"]]
        if path == "rotation" or path == "weights" or "sparse" in x or x["componentType"] != 5126:
            return False
        rest = node.get(path, [0.0] * 3 if path == "translation" else [1.0] * 3)
        return np.abs(np.frombuffer(views[x["bufferView"]], np.float32)[:x["count"] * 3].reshape(-1, 3) - rest).max() < 2e-5
    moving = {(c["target"]["node"], c["target"]["path"]) for a in j.get("animations", []) for c in a["channels"] if not still(c, a)}
    for a in j.get("animations", []):
        a["channels"] = [c for c in a["channels"] if (c["target"]["node"], c["target"]["path"]) in moving]
        a["samplers"] = [a["samplers"][c["sampler"]] for c in a["channels"]]
        for i, c in enumerate(a["channels"]):
            c["sampler"] = i
    # curves that say the same thing are stored once
    first, moved = {}, {}
    for i, a in enumerate(j["accessors"]):
        if "bufferView" in a and "sparse" not in a:
            what = json.dumps({k: v for k, v in a.items() if k != "bufferView"}, sort_keys=True)
            moved[i] = first.setdefault((what, views[a["bufferView"]]), i)
    for a in j.get("animations", []):
        for s in a["samplers"]:
            s["input"], s["output"] = moved.get(s["input"], s["input"]), moved.get(s["output"], s["output"])
    used = {x for a in j.get("animations", []) for s in a["samplers"] for x in (s["input"], s["output"])}
    used |= {s["inverseBindMatrices"] for s in j.get("skins", []) if "inverseBindMatrices" in s}
    for m in j["meshes"]:
        for p in m["primitives"]:
            used |= set(p["attributes"].values()) | {p["indices"]} | {x for t in p.get("targets", []) for x in t.values()}
    keep = sorted(used)
    at = {old: new for new, old in enumerate(keep)}
    j["accessors"] = [j["accessors"][i] for i in keep]
    for a in j.get("animations", []):
        for s in a["samplers"]:
            s["input"], s["output"] = at[s["input"]], at[s["output"]]
    for s in j.get("skins", []):
        if "inverseBindMatrices" in s:
            s["inverseBindMatrices"] = at[s["inverseBindMatrices"]]
    for m in j["meshes"]:
        for p in m["primitives"]:
            p["indices"] = at[p["indices"]]
            for t in [p["attributes"]] + p.get("targets", []):
                t.update({k: at[v] for k, v in t.items()})
    holders = [a for a in j["accessors"] if "bufferView" in a] + [i for i in j.get("images", [])]
    holders += [x for a in j["accessors"] if "sparse" in a for x in (a["sparse"]["indices"], a["sparse"]["values"])]
    keep = sorted({h["bufferView"] for h in holders})
    at = {old: new for new, old in enumerate(keep)}
    for h in holders:
        h["bufferView"] = at[h["bufferView"]]
    j["bufferViews"], views = [j["bufferViews"][i] for i in keep], [views[i] for i in keep]
    body = b""
    for v, data in zip(j["bufferViews"], views):
        v["byteOffset"], v["byteLength"] = len(body), len(data)
        v.pop("byteStride", None)
        body += data + bytes(-len(data) % 4)
    j["buffers"][0]["byteLength"] = len(body)
    text = json.dumps(j, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    open(path, "wb").write(struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(body)) + struct.pack("<I4s", len(text), b"JSON") + text
                           + struct.pack("<I4s", len(body), b"BIN\0") + body)

def main():
    name = sys.argv[1]
    t = time.time()
    b, sk, objs, P = build(name)
    print("triangles", {o.name: scene.tris([o]) for o in objs}, scene.tris(objs), flush=True)
    if "--noclips" not in sys.argv:
        clips(name, sk, P, b)
    for img in bpy.data.images:
        if img.source == "FILE":
            if not img.packed_file:
                img.pack()
            # nothing machine-specific in the saved file
            short = "//" + os.path.basename(img.filepath_raw)
            img.filepath_raw = short
            for packed in img.packed_files:
                packed.filepath = short
    bpy.ops.wm.save_as_mainfile(filepath=f"{ART}/{name}.blend", compress=True)
    rig.export(f"{ASSETS}/{name}.glb", [sk.obj] + objs)
    finish(f"{ASSETS}/{name}.glb", P["factors"])
    print("built", name, round(time.time() - t), "s", os.path.getsize(f"{ASSETS}/{name}.glb"), "bytes")
    if P.get("lod"):
        lod(name, sk, objs, P["factors"])

def lod(name, sk, objs, factors):
    """The crowd version: one mesh under 4,000 triangles, small textures, no face shapes."""
    for o in objs:
        if o.data.shape_keys:
            o.shape_key_clear()
    one = rig.join(objs, f"{name}_lod1")
    slim([one], 3900)
    if scene.tris([one]) > 4000:
        slim([one], 3600)
    for img in bpy.data.images:
        if img.size[0] > 256:
            img.scale(img.size[0] // 4 if img.size[0] > 512 else img.size[0] // 2, img.size[1] // 4 if img.size[1] > 512 else img.size[1] // 2)
            img.pack()
    path = f"{ASSETS}/clips.json"
    table = json.load(open(path))
    table[name + "_lod1"] = {k: v for k, v in table[name].items()}
    json.dump(table, open(path, "w"), indent=1, sort_keys=True)
    rig.export(f"{ASSETS}/{name}_lod1.glb", [sk.obj, one])
    finish(f"{ASSETS}/{name}_lod1.glb", factors)
    print("lod", scene.tris([one]), os.path.getsize(f"{ASSETS}/{name}_lod1.glb"), "bytes")

if __name__ == "__main__":
    main()
