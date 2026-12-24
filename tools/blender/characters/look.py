"""Renders the built person from the saved .blend: usage: python look.py <name> [set] [out.jpg]"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import bpy
import preview

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
name = sys.argv[1]
which = sys.argv[2] if len(sys.argv) > 2 else "body"
out = sys.argv[3] if len(sys.argv) > 3 else f"{ROOT}/art/characters/previews/{name}_{which}.jpg"
bpy.ops.wm.open_mainfile(filepath=f"{ROOT}/art/characters/{name}.blend")
rig = bpy.data.objects["rig"]
clip = None
for a in sys.argv[4:]:
    clip, frame = a.split("@")
if rig.animation_data:
    for tr in rig.animation_data.nla_tracks:
        tr.mute = tr.name != clip
if clip:
    bpy.context.scene.frame_set(int(frame))
preview.setup(24)
bones = rig.data.bones
eye = (bones["eye_l"].head_local + bones["eye_r"].head_local) / 2
H = eye.z + 0.12
def posed(n):
    return rig.matrix_world @ rig.pose.bones[n].head
os.makedirs(os.path.dirname(out), exist_ok=True)
mid = (0, 0, H / 2)
if which == "body":
    views = [("front", mid, (0, -1, 0.05), H * 1.08, (300, 640)), ("3q", mid, (-0.7, -0.7, 0.08), H * 1.08, (300, 640)),
             ("side", mid, (1, 0, 0.05), H * 1.08, (360, 640)), ("back", mid, (0, 1, 0.08), H * 1.08, (360, 640))]
elif which == "face":
    c = (0, eye.y, eye.z - 0.04)
    views = [("front", c, (0, -1, 0), 0.32, (480, 560)), ("3q", c, (-0.65, -1, 0.05), 0.32, (480, 560)), ("side", c, (-1, 0, 0), 0.32, (480, 560))]
elif which == "hands":
    views = []
    for s, sign in (("l", 1), ("r", -1)):
        h = posed(f"middle1_{s}")
        views += [(f"{s} outer", h, (sign, -0.3, 0.1), 0.24, (360, 420)), (f"{s} front", h, (sign * 0.1, -1, 0.1), 0.24, (360, 420))]
elif which == "upper":
    c = (0, 0, eye.z - 0.3)
    views = [("front", c, (0, -1, 0.05), 0.85, (480, 640)), ("back", c, (0, 1, 0.1), 0.85, (480, 640)), ("back3q", c, (0.6, 1, 0.1), 0.85, (480, 640))]
elif which == "back":
    views = [("back", (0, 0, H * 0.6), (0.12, 1, 0.08), H * 0.85, (640, 760)), ("back3q", (0, 0, H * 0.55), (-0.7, 0.8, 0.1), H * 0.95, (460, 760))]
preview.sheet(out, views)
print(out)
