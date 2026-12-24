"""usage: python headshot.py <name> <out.jpg>: face and hair from five sides, from the saved .blend."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import preview
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
name, out = sys.argv[1:3]
bpy.ops.wm.open_mainfile(filepath=f"{ROOT}/art/characters/{name}.blend")
rig = bpy.data.objects["rig"]
for tr in rig.animation_data.nla_tracks:
    tr.mute = True
preview.setup(20)
eye = (rig.data.bones["eye_l"].head_local + rig.data.bones["eye_r"].head_local) / 2
c = (0, eye.y + 0.05, eye.z - 0.03)
views = [(n, c, d, 0.36, (430, 500)) for n, d in (("front", (0, -1, 0)), ("3q", (-0.65, -1, 0.05)), ("side", (-1, 0, 0)),
                                                  ("back", (0, 1, 0.1)), ("back3q", (0.7, 0.8, 0.15)), ("3qr", (0.7, -1, 0.1)))]
preview.sheet(out, views)
