"""The opening set as the camera sees it: Edric from behind, Ysabel offering the letter.

usage: python compose.py <out.jpg> [clip fraction]
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
from mathutils import Vector, Matrix
import preview

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
out = sys.argv[1]
when = float(sys.argv[2]) if len(sys.argv) > 2 else 0.5
bpy.ops.wm.read_factory_settings(use_empty=True)

def bring(name):
    with bpy.data.libraries.load(f"{ROOT}/art/characters/{name}.blend") as (src, dst):
        dst.objects = list(src.objects)
    for o in dst.objects:
        bpy.context.scene.collection.objects.link(o)
    return dst.objects

def pose(rig, clip, fraction):
    for tr in rig.animation_data.nla_tracks:
        tr.mute = tr.name != clip
        if tr.name == clip:
            end = tr.strips[0].frame_end
    return int(end * fraction)

ys = bring("ysabel")
yrig = next(o for o in ys if o.type == "ARMATURE")
ed = bring("edric")
erig = next(o for o in ed if o.type == "ARMATURE")
letter = bring("letter")[0]
f = pose(yrig, "ysabel_offer", when)
pose(erig, "idle", 0.1)
yrig.location = (0.85, 0.55, 0)
erig.rotation_euler = (0, 0, 3.14159)
bpy.context.scene.frame_set(f)
for o in ys:
    if o.type == "MESH" and o.data.shape_keys and "face" in o.name:
        o.data.shape_keys.key_blocks["brow_worry"].value = 1.0
        o.data.shape_keys.key_blocks["lips_part"].value = 0.7
bpy.context.view_layer.update()
pb = yrig.pose.bones["socket_hand_r"]
rest = yrig.data.bones["socket_hand_r"].matrix_local
# glTF attaches the prop at the socket's matrix, in glTF axes; in Blender that is the socket's own frame
C = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
letter.matrix_world = yrig.matrix_world @ pb.matrix @ C.inverted()
preview.setup(28)
s = bpy.context.scene
cam = s.camera
cam.data.sensor_fit = "VERTICAL"
cam.data.sensor_height = 24
import math
cam.data.lens = 12 / math.tan(math.radians(44) / 2)
eye, at = Vector((1.12, -1.75, 1.70)), Vector((0.64, 0.3, 1.33))
cam.location = eye
cam.rotation_euler = (at - eye).to_track_quat("-Z", "Y").to_euler()
s.render.resolution_x, s.render.resolution_y = 960, 540
if len(sys.argv) > 3:      # close-up of the letter in her hand
    bpy.context.view_layer.update()
    p = yrig.matrix_world @ pb.matrix.translation
    cam.location = p + Vector((0.05, -0.62, 0.10))
    cam.rotation_euler = (p - cam.location).to_track_quat("-Z", "Y").to_euler()
    cam.data.lens = 70
    s.render.resolution_x, s.render.resolution_y = 640, 480
s.render.filepath = os.path.abspath(out)
s.render.image_settings.file_format = "JPEG"
s.render.image_settings.quality = 88
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
bpy.ops.render.render(write_still=True)
