"""Proves the hold on the letter: renders both faces and the edge, and tests the hand's skin against the sheet.

usage: python grip.py <name> <clip> <fraction of the clip> <out.jpg>
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import bpy
from mathutils import Matrix, Vector
import preview, props

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
name, clip, when, out = sys.argv[1], sys.argv[2], float(sys.argv[3]), sys.argv[4]
bpy.ops.wm.open_mainfile(filepath=f"{ROOT}/art/characters/{name}.blend")
rig = bpy.data.objects["rig"]
for tr in rig.animation_data.nla_tracks:
    tr.mute = tr.name != clip
    if tr.name == clip:
        end = tr.strips[0].frame_end
bpy.context.scene.frame_set(int(end * when))
with bpy.data.libraries.load(f"{ROOT}/art/characters/letter.blend") as (src, dst):
    dst.objects = list(src.objects)
letter = dst.objects[0]
bpy.context.scene.collection.objects.link(letter)
M = rig.matrix_world @ rig.pose.bones["socket_hand_r"].matrix
C = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
letter.matrix_world = M @ C.inverted()
bpy.context.view_layer.update()

# hand vertices in the letter's own frame
dg = bpy.context.evaluated_depsgraph_get()
inv = M.inverted()
thumb, others = [], []
for o in bpy.context.scene.objects:
    if o.type != "MESH" or o == letter:
        continue
    groups = [g.name for g in o.vertex_groups]
    ev = o.evaluated_get(dg)
    me = ev.to_mesh()
    for v0, v in zip(o.data.vertices, me.vertices):
        if not v0.groups:
            continue
        n = groups[max(v0.groups, key=lambda g: g.weight).group]
        if not n.endswith("_r") or not n.startswith(("hand", "thumb", "index", "middle", "ring", "little")):
            continue
        p = inv @ (ev.matrix_world @ v.co)
        (thumb if n.startswith("thumb") else others).append(p[:])
    ev.to_mesh_clear()
x0, x1 = props.CENTRE[0] - props.W / 2, props.CENTRE[0] + props.W / 2
y0, y1 = props.CENTRE[1] - props.H / 2, props.CENTRE[1] + props.H / 2
for label, pts in (("thumb", np.array(thumb)), ("fingers and palm", np.array(others))):
    on = pts[(pts[:, 0] > x0) & (pts[:, 0] < x1) & (pts[:, 1] > y0) & (pts[:, 1] < y1)]
    z = on[:, 2] * 1000
    print(f"grip {clip} {label}: {len(on)} vertices over the sheet, z {z.min():.1f}..{z.max():.1f} mm, "
          f"{(np.abs(z) < 1.3).sum()} inside it")

# only the right hand and forearm are shown, so nothing hides the hold
for o in list(bpy.context.scene.objects):
    if o.type != "MESH" or o == letter:
        continue
    groups = [g.name for g in o.vertex_groups]
    keep = o.vertex_groups.new(name="keep")
    for v in o.data.vertices:
        g = max(v.groups, key=lambda g: g.weight) if v.groups else None
        n = groups[g.group] if g and g.group < len(groups) else ""
        if n.endswith("_r") and n.startswith(("hand", "thumb", "index", "middle", "ring", "little", "forearm")):
            keep.add([v.index], 1.0, "REPLACE")
    o.modifiers.new("only", "MASK").vertex_group = "keep"
preview.setup(20)
R = M.to_3x3()
at = M @ Vector((-0.14 if name == "edric" else -0.01, -0.005, 0.0))
X, Y, Z = R.col[0].normalized(), R.col[1].normalized(), R.col[2].normalized()
views = [("seal face", at, Z + Y * 0.25, 0.22, (480, 420)), ("back face", at, -Z + Y * 0.25, 0.22, (480, 420)),
         ("along the edge", at, Y + Z * 0.05, 0.16, (480, 420))]
preview.sheet(out, views)
