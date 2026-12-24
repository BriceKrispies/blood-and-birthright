"""Re-imports exported GLBs and checks them against docs/CONTRACTS.md.

usage: python verify.py <name> [<name> ...]
"""
import os, sys, json, struct
import numpy as np
import bpy
from mathutils import Vector
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import glbpose, people

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
ASSETS = f"{ROOT}/assets/characters"
TABLE = json.load(open(f"{ASSETS}/clips.json"))
BONES = ("root pelvis spine1 spine2 chest neck head jaw eye_l eye_r " + " ".join(
    f"{n}_{s}" for s in "lr" for n in ["clavicle", "upperarm", "forearm", "hand", "thigh", "shin", "foot", "toe"]
    + [f"{f}{k}" for f in ("thumb", "index", "middle", "ring", "little") for k in (1, 2, 3)])).split()
SHAPES = ["blink", "brow_worry", "brow_down", "smile", "frown", "lips_part", "mouth_oh", "mouth_wide"]

failed = 0
def check(ok, text):
    global failed
    failed += not ok
    print(("ok   " if ok else "FAIL ") + text)

def torso_holes(arm, meshes):
    """Rays at the chest from four sides must meet the body before its middle. Arms are left out of the target,
    so that a hand in front cannot hide a hole."""
    from mathutils.bvhtree import BVHTree
    graph = bpy.context.evaluated_depsgraph_get()
    V, F = [], []
    for o in meshes:
        limb = {g.index for g in o.vertex_groups if g.name.startswith(("upperarm", "forearm", "hand", "thumb", "index", "middle", "ring", "little"))}
        arm_v = [sum(g.weight for g in v.groups if g.group in limb) > 0.5 for v in o.data.vertices]
        e = o.evaluated_get(graph)
        me = e.to_mesh()
        base = len(V)
        V += [e.matrix_world @ v.co for v in me.vertices]
        F += [[base + i for i in p.vertices] for p in me.polygons if not all(arm_v[i] for i in p.vertices)]
        e.to_mesh_clear()
    tree = BVHTree.FromPolygons(V, F)
    at = lambda b: arm.matrix_world @ arm.pose.bones[b].head
    low, high = at("spine2"), at("neck")
    holes = []
    for k in (0.0, 0.2, 0.4, 0.6, 0.75):
        for side in (-0.05, -0.017, 0.017, 0.05):
            p = low.lerp(high, k)
            for name_, d, off in (("front", Vector((0, 1.0, 0)), Vector((side, 0, 0))), ("back", Vector((0, -1.0, 0)), Vector((side, 0, 0))),
                                  ("left", Vector((-1.0, 0, 0)), Vector((0, side * 0.6, 0))), ("right", Vector((1.0, 0, 0)), Vector((0, side * 0.6, 0)))):
                hit = tree.ray_cast(p + off - d, d, 1.0)
                if hit[0] is None:
                    holes.append(f"{name_} {k:.2f} {side:+.3f}")
    return holes

def verify(name):
    path = f"{ASSETS}/{name}.glb"
    raw = open(path, "rb").read()
    j = json.loads(raw[20:20 + struct.unpack("<I", raw[12:16])[0]])
    check(True, f"{name}: {len(raw)} bytes")
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = 30
    bpy.ops.import_scene.gltf(filepath=path)
    meshes = [o for o in bpy.context.scene.objects if o.type == "MESH" and o.name != "Icosphere"]
    tris = sum(len(p.vertices) - 2 for o in meshes for p in o.data.polygons)
    prop = name == "letter"
    lod = name.endswith("_lod1")
    lead = name in ("edric", "ysabel", "edric_old", "hugh")
    limit = 4000 if lod else (35000 if lead else (23000 if name in people.PRINCIPALS else 18000))
    check(tris <= limit, f"{name}: {tris} triangles (limit {limit})")
    check(all(im.get("mimeType") in ("image/jpeg", "image/png") for im in j.get("images", [])), f"{name}: images are jpeg/png")
    check(not set(j.get("extensionsRequired", [])), f"{name}: no required extensions")
    if prop:
        return
    check(len(raw) <= (3_000_000 if lead else 2_000_000), f"{name}: size within the phone budget")
    arm = next(o for o in bpy.context.scene.objects if o.type == "ARMATURE")
    bones = arm.data.bones
    missing = [b for b in BONES if b not in bones]
    check(len(j["skins"]) == 1, f"{name}: one skin")
    check(len(bones) <= 80, f"{name}: {len(bones)} bones")
    if not lod:
        check(not missing, f"{name}: contract bones present {missing}")
        shapes = set()
        for m in j["meshes"]:
            shapes |= set(m.get("extras", {}).get("targetNames", []))
        check(set(SHAPES) <= shapes, f"{name}: shape keys by name")
        check({"socket_hand_l", "socket_hand_r"} <= set(bones.keys()), f"{name}: hand sockets")
    worst = max(len([g for g in v.groups if g.weight > 1e-4]) for o in meshes for v in o.data.vertices)
    loose = sum(1 for o in meshes for v in o.data.vertices if abs(sum(g.weight for g in v.groups) - 1) > 0.02)
    check(worst <= 4 and loose == 0, f"{name}: at most {worst} weights a vertex, {loose} not normalised")
    arm.data.pose_position = "REST"
    bpy.context.view_layer.update()
    pts = np.array([(o.matrix_world @ v.co)[:] for o in meshes for v in o.data.vertices])
    lo, hi = pts.min(0), pts.max(0)
    check(abs(lo[2]) < 0.012 and (1.2 if name == "hugh_child" else 1.45) < hi[2] < 2.1, f"{name}: feet at {lo[2]:.3f}, top at {hi[2]:.3f} m")
    at = lambda b: arm.matrix_world @ bones[b].head_local
    check(at("toe_l").y < at("foot_l").y and at("hand_l").x > at("hand_r").x, f"{name}: faces glTF +Z, left hand on +X")
    arm.data.pose_position = "POSE"
    names = [a["name"] for a in j["animations"]]
    want = set(TABLE[name])
    check(want <= set(names), f"{name}: clips {names}")
    base = name.replace("_lod1", "")
    if not lod and base in ("ysabel", "sir_hugh", "oren", "maud", "beran", "rolf", "agnes", "elinor", "piers", "clerk"):
        check({"sit_idle", "sit_talk", "sit_raise_hand", "talk"} <= set(names), f"{name}: the council's clips")
    if not lod and base.startswith("town"):
        check({"sit_idle", "talk"} <= set(names), f"{name}: sits and speaks")
    # read from the file itself: the exporter has dropped unchanging poses before, leaving people standing
    for clip in names:
        if clip.startswith("sit_"):
            faults = glbpose.seated_faults(path, clip)
            check(not faults, f"{name}: {clip} seated in the file {faults[:3]}")
    if not lod:
        check("talk" in names, f"{name}: can speak")
    for clip, info in TABLE[name].items():
        tracks = arm.animation_data.nla_tracks
        for t in tracks:
            t.mute = True
        arm.animation_data.action = None
        for pb in arm.pose.bones:
            pb.matrix_basis.identity()
        tr = next(t for t in tracks if t.name == clip or t.strips[0].action.name.startswith(clip))
        tr.mute = False
        bpy.context.scene.frame_set(1)
        frames = int(round(info["duration"] * 30))
        P = []
        for f in range(frames + 1):
            bpy.context.scene.frame_set(int(tr.strips[0].frame_start) + f)
            P.append({b: np.array((arm.matrix_world @ arm.pose.bones[b].head)[:]) for b in ["pelvis"] + [f"{n}_{s}" for n in ("foot", "toe", "hand", "forearm", "upperarm", "shin", "thigh") for s in "lr"]})
        if clip in ("idle", "sit_idle", "sit_talk", "walk", "ysabel_offer"):
            bpy.context.scene.frame_set(int(tr.strips[0].frame_start) + frames // 3)
            holes = torso_holes(arm, meshes)
            check(not holes, f"{name} {clip}: the chest has no holes ({len(holes)} rays through: {holes[:4]})")
        if info["loop"]:
            gap = max(np.linalg.norm(P[0][b] - P[-1][b]) for b in P[0])
            worst_b = max(P[0], key=lambda b: np.linalg.norm(P[0][b] - P[-1][b]))
            if gap >= 0.004:
                print("      worst", worst_b, P[0][worst_b].round(3), P[-1][worst_b].round(3), P[1][worst_b].round(3), tr.strips[0].frame_start, tr.strips[0].frame_end)
            check(gap < 0.004, f"{name} {clip}: loops (first/last differ {gap * 1000:.1f} mm)")
        bend = []
        for q in P:
            for s in "lr":
                for a, b, c in (("upperarm", "forearm", "hand"), ("thigh", "shin", "foot")):
                    u, v = q[f"{b}_{s}"] - q[f"{a}_{s}"], q[f"{c}_{s}"] - q[f"{b}_{s}"]
                    bend.append(np.degrees(np.arccos(np.clip(u @ v / np.linalg.norm(u) / np.linalg.norm(v), -1, 1))))
        check(max(bend) < 150, f"{name} {clip}: elbows and knees bend at most {max(bend):.0f} degrees")
        if "stride" in info:
            # while a foot is flat on the floor it must travel back exactly at the stated speed
            step = info["stride"] / frames
            rest = {b: (arm.matrix_world @ bones[b].head_local)[2] for b in ("foot_l", "foot_r", "toe_l", "toe_r")}
            slip, n = [], 0
            for s in "lr":
                flat = [abs(q[f"foot_{s}"][2] - rest[f"foot_{s}"]) < 0.008 and abs(q[f"toe_{s}"][2] - rest[f"toe_{s}"]) < 0.008 for q in P]
                for f in range(frames):
                    if flat[f] and flat[f + 1]:
                        slip.append(abs((P[f + 1][f"foot_{s}"][1] - P[f][f"foot_{s}"][1]) - step))
            if slip:
                check(np.mean(slip) < 0.006 and max(slip) < 0.015, f"{name} {clip}: stride {info['stride']} m, foot slip per frame mean "
                      f"{np.mean(slip) * 1000:.1f} mm, worst {max(slip) * 1000:.1f} mm over {len(slip)} flat frames")
            else:
                print(f"note {name} {clip}: no frame pair with a flat foot")

# no names means every file: checking nothing must never pass
names = sys.argv[1:] or sorted(f[:-4] for f in os.listdir(ASSETS) if f.endswith(".glb"))
assert names, "nothing to check"
for n in names:
    verify(n)
print("checked", len(names), "files")
print("failed checks:", failed)
