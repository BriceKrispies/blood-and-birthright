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

def build(name):
    P = people.PEOPLE[name]
    work = f"{ART}/work/{name}"
    os.makedirs(work, exist_ok=True)
    os.makedirs(ASSETS, exist_ok=True)
    scene.reset()
    b = body.Body(**P["body"])
    outfit = __import__(P["outfit"]).outfit
    cloth_objs, cloth_bones, sockets, skin_faces = outfit(b, work)
    face = skin.Skin(b, skin_faces, P["look"], work, name, P.get("skin_size", 1024)).objs
    face += skin.teeth(b, work, name)
    face += skin.lashes(b, P["look"], work, name, P.get("lash", 1.0))
    eye_objs = skin.eyes(b, P["look"], work, name)
    hair_obj = getattr(hair, P["hair"])(b, P["look"]["hair"], work, name)

    bones = dict(b.bones)
    bones.update(cloth_bones)
    sockets = dict(sockets)
    probe = anim.Actor(rig.Skeleton(bones), P.get("grip_end", "near"))
    for s in "lr":
        sockets.setdefault(f"socket_hand_{s}", (probe.socket(s)[0], f"hand_{s}"))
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

def clips(name, sk, P):
    a = anim.Actor(sk, P.get("grip_end", "near"))
    info = {}
    gown = P.get("gown", False)
    def add(clip, poses, **extra):
        rig.bake(sk, clip, poses)
        info[clip] = dict(duration=round((len(poses) - 1) / 30, 4), loop=extra.pop("loop", True), **extra)
    add("idle", anim.idle(a, gown=gown))
    for clip, fn in (("walk", anim.walk), ("run", anim.run)):
        poses, stride = fn(a, gown)
        add(clip, poses, stride=stride, speed=round(stride / ((len(poses) - 1) / 30), 4))
    add("talk", anim.talk(a))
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
        clips(name, sk, P)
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

if __name__ == "__main__":
    main()
