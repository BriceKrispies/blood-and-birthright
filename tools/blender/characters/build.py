"""Builds one person: body, hair, clothes, rig, clips; saves the .blend and exports the GLB.

usage: python build.py <name> [--preview] [--lod]
"""
import os, sys, json, time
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
    big = [o for o in objs if scene.tris([o]) > 500 and "_net_" not in o.name]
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
    face = skin.Skin(b, skin_faces, P["look"], work, name, P.get("skin_size", 1024)).objs
    face += skin.teeth(b, work, name)
    face += skin.lashes(b, P["look"], work, name, P.get("lash", 1.0))
    eye_objs = skin.eyes(b, P["look"], work, name)
    hair_obj = (hair.folk(b, P["look"]["hair"], work, name, P["hair_style"], P.get("beard", 0.0)) if P["hair"] == "folk" else getattr(hair, P["hair"])(b, P["look"]["hair"], work, name))
    if P.get("budget"):
        # the head gets what the clothes can spare: a face is what people are told apart by
        hair_tris = scene.tris(hair_obj if isinstance(hair_obj, list) else [hair_obj])
        slim(cloth_objs, max(3200, 5600 - hair_tris // 2), floor=0.92)
        spent = scene.tris(cloth_objs + eye_objs) + hair_tris
        slim(face, max(P["budget"] - 1500, min(8200, 11900 - spent)))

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

    head = rig.join(face, f"{name}_face")
    rest = rig.join(eye_objs + (hair_obj if isinstance(hair_obj, list) else [hair_obj]) + cloth_objs, f"{name}_costume")
    for o in (head, rest):
        sk.bind(o)
    return b, sk, [head, rest], P

def clips(name, sk, P, b):
    a = anim.Actor(sk, P.get("grip_end", "near"))
    kind = P.get("kind", "hero")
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
    if kind == "crowd":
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
    print("built", name, round(time.time() - t), "s", os.path.getsize(f"{ASSETS}/{name}.glb"), "bytes")
    if P.get("lod"):
        lod(name, sk, objs)

def lod(name, sk, objs):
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
    print("lod", scene.tris([one]), os.path.getsize(f"{ASSETS}/{name}_lod1.glb"), "bytes")

if __name__ == "__main__":
    main()
