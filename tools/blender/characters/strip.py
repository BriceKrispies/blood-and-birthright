"""usage: python strip.py <name> <clip> <out.jpg> [frames] [dir_x,dir_y]: frames of one clip side by side."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import preview

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
name, clip, out = sys.argv[1:4]
n = int(sys.argv[4]) if len(sys.argv) > 4 else 8
d = [float(x) for x in (sys.argv[5] if len(sys.argv) > 5 else "1,0").split(",")]
bpy.ops.wm.open_mainfile(filepath=f"{ROOT}/art/characters/{name}.blend")
rig = bpy.data.objects["rig"]
for tr in rig.animation_data.nla_tracks:
    tr.mute = tr.name != clip
    if tr.name == clip:
        end = int(tr.strips[0].frame_end)
preview.setup(8)
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
import tempfile
from PIL import Image, ImageDraw
tmp = tempfile.mkdtemp()
tiles = []
for i in range(n):
    f = round(end * i / n)
    bpy.context.scene.frame_set(f)
    p = preview.shot(f"{tmp}/{i}.png", (0, 0, 0.93), (d[0], d[1], 0.05), 2.0, (300, 520))
    im = Image.open(p).convert("RGB")
    ImageDraw.Draw(im).text((4, 4), f"{clip} {f}", fill=(255, 255, 255))
    tiles.append(im)
cols = min(n, 4)
sheet = Image.new("RGB", (300 * cols, 520 * ((n + cols - 1) // cols)))
for i, im in enumerate(tiles):
    sheet.paste(im, ((i % cols) * 300, (i // cols) * 520))
q = 85
sheet.save(out, quality=q)
while os.path.getsize(out) > 295_000 and q > 35:
    q -= 8
    sheet.save(out, quality=q)
