"""Cycles contact sheets for looking at a person from several sides."""
import os, tempfile
import bpy
import numpy as np
from mathutils import Vector
from PIL import Image, ImageDraw

def setup(samples=24):
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = "CPU"
    s.cycles.samples = samples
    s.cycles.use_denoising = True
    s.render.threads_mode = "FIXED"
    s.render.threads = 2
    s.view_settings.view_transform = "Standard"
    w = bpy.data.worlds.new("w")
    s.world = w
    w.use_nodes = True
    bg = w.node_tree.nodes["Background"]
    bg.inputs["Color"].default_value = (0.32, 0.36, 0.44, 1)
    bg.inputs["Strength"].default_value = 0.9
    for name, rot, e, col in (("key", (50, 0, 35), 2.6, (1.0, 0.90, 0.76)), ("fill", (65, 0, -60), 0.7, (0.75, 0.83, 1.0)),
                              ("rim", (60, 0, 160), 1.6, (1.0, 0.86, 0.66))):
        l = bpy.data.lights.new(name, "SUN")
        l.energy, l.color, l.angle = e, col, 0.1
        o = bpy.data.objects.new(name, l)
        o.rotation_euler = [np.radians(a) for a in rot]
        s.collection.objects.link(o)
    c = bpy.data.cameras.new("cam")
    cam = bpy.data.objects.new("cam", c)
    s.collection.objects.link(cam)
    s.camera = cam

def shot(path, target, direction, height, res, lens=85):
    """Looks at target from `direction` (a vector toward the camera), framing `height` metres vertically."""
    s = bpy.context.scene
    cam = s.camera
    cam.data.lens = lens
    cam.data.sensor_fit = "VERTICAL"
    cam.data.sensor_height = 24
    d = Vector(direction).normalized()
    dist = height * lens / 24
    cam.location = Vector(target) + d * dist
    cam.rotation_euler = (-d).to_track_quat("-Z", "Y").to_euler()
    s.render.resolution_x, s.render.resolution_y = res
    s.render.filepath = path
    bpy.ops.render.render(write_still=True)
    return path

def sheet(out, views, cols_px=None):
    """views: list of (label, target, direction, height, (w,h)). Tiles them left to right in rows of 960 px."""
    tmp = tempfile.mkdtemp()
    tiles = []
    for i, (label, t, d, h, res) in enumerate(views):
        p = shot(os.path.join(tmp, f"{i}.png"), t, d, h, res)
        im = Image.open(p).convert("RGB")
        ImageDraw.Draw(im).text((4, 4), label, fill=(255, 255, 255))
        tiles.append(im)
    rows, row, x = [], [], 0
    for im in tiles:
        if x + im.width > 1440 and row:
            rows.append(row)
            row, x = [], 0
        row.append(im)
        x += im.width
    rows.append(row)
    W = max(sum(i.width for i in r) for r in rows)
    Ht = sum(max(i.height for i in r) for r in rows)
    canvas = Image.new("RGB", (W, Ht), (30, 30, 30))
    y = 0
    for r in rows:
        x = 0
        for im in r:
            canvas.paste(im, (x, y))
            x += im.width
        y += max(i.height for i in r)
    q = 90
    canvas.save(out, quality=q)
    while os.path.getsize(out) > 295_000 and q > 40:
        q -= 8
        canvas.save(out, quality=q)
    return out
