"""Sits a person on the council chamber's own chair at its own table and looks from two sides.

usage: python seated.py <name> <clip> <fraction> <out.jpg> [close]
"""
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import bpy, bmesh
from mathutils import Vector, Matrix
import preview

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
name, clip, when, out = sys.argv[1], sys.argv[2], float(sys.argv[3]), sys.argv[4]
bpy.ops.wm.open_mainfile(filepath=f"{ROOT}/art/characters/{name}.blend")
rig = bpy.data.objects["rig"]
for tr in rig.animation_data.nla_tracks:
    tr.mute = tr.name != clip
    if tr.name == clip:
        end = tr.strips[0].frame_end
bpy.context.scene.frame_set(int(end * when))

seat = json.load(open(f"{ROOT}/assets/environment/council.json"))["seats"][0]["position"]
before = set(bpy.context.scene.objects)
bpy.ops.import_scene.gltf(filepath=f"{ROOT}/assets/environment/council_1.glb")
room = [o for o in bpy.context.scene.objects if o not in before and o.type == "MESH"]
origin = Vector((seat[0], -seat[2], seat[1]))       # glTF to Blender
for o in room:
    # keep only what stands close to the chair: itself, the floor under it and the table edge
    bm = bmesh.new()
    bm.from_mesh(o.data)
    M = o.matrix_world
    gone = [f for f in bm.faces if any(abs((M @ v.co - origin).x) > 0.75 or not -1.2 < (M @ v.co - origin).y < 0.45
                                      or (M @ v.co - origin).z > 1.5 for v in f.verts)]
    bmesh.ops.delete(bm, geom=gone, context="FACES")
    bm.to_mesh(o.data)
    bm.free()
    o.matrix_world = Matrix.Translation(-origin) @ M
bpy.context.view_layer.update()
preview.setup(16)
if len(sys.argv) > 5:       # hands, hips and knees
    hand = lambda s: rig.matrix_world @ rig.pose.bones[f"middle1_{s}"].head
    views = [("left hand", hand("l"), (0.8, -0.5, 0.5), 0.28, (360, 340)), ("right hand", hand("r"), (-0.8, -0.5, 0.5), 0.28, (360, 340)),
             ("hips left", (0, -0.05, 0.62), (1, -0.15, 0.1), 0.7, (360, 340)), ("hips right", (0, -0.05, 0.62), (-1, -0.15, 0.1), 0.7, (360, 340)),
             ("knees left", (0, -0.34, 0.5), (0.75, -0.65, 0.25), 0.7, (360, 340)), ("knees right", (0, -0.34, 0.5), (-0.75, -0.65, 0.25), 0.7, (360, 340))]
else:
    views = [("side", (0, -0.2, 0.75), (1, -0.02, 0.05), 1.65, (480, 540)), ("front left", (0, -0.2, 0.75), (0.65, -0.75, 0.3), 1.65, (480, 540)),
             ("front right", (0, -0.2, 0.75), (-0.65, -0.75, 0.3), 1.65, (480, 540))]
preview.sheet(out, views)
