"""Small helpers that put numpy data into Blender."""
import os
import bpy
import numpy as np

def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.fps = 30
    return s

def material(name, color=None, image=None, normal=None, orm=None, rough=0.6, metal=0.0, cutout=False, double=False):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    b = nt.nodes.get("Principled BSDF")
    b.inputs["Roughness"].default_value = rough
    b.inputs["Metallic"].default_value = metal
    def tex(path, data=False):
        t = nt.nodes.new("ShaderNodeTexImage")
        t.image = bpy.data.images.load(os.path.abspath(path), check_existing=True)
        if data:
            t.image.colorspace_settings.name = "Non-Color"
        return t
    if color is not None:
        b.inputs["Base Color"].default_value = (*color, 1)
    if image:
        t = tex(image)
        nt.links.new(t.outputs["Color"], b.inputs["Base Color"])
        if cutout:
            r = nt.nodes.new("ShaderNodeMath")
            r.operation = "GREATER_THAN"
            r.inputs[1].default_value = 0.45
            nt.links.new(t.outputs["Alpha"], r.inputs[0])
            nt.links.new(r.outputs[0], b.inputs["Alpha"])
    if normal:
        t = tex(normal, True)
        n = nt.nodes.new("ShaderNodeNormalMap")
        nt.links.new(t.outputs["Color"], n.inputs["Color"])
        nt.links.new(n.outputs["Normal"], b.inputs["Normal"])
    if orm:
        t = tex(orm, True)
        sep = nt.nodes.new("ShaderNodeSeparateColor")
        nt.links.new(t.outputs["Color"], sep.inputs["Color"])
        nt.links.new(sep.outputs["Green"], b.inputs["Roughness"])
        nt.links.new(sep.outputs["Blue"], b.inputs["Metallic"])
    m.use_backface_culling = not double
    return m

def obj(name, verts, faces, uvs=None, mat=None, weights=None, smooth=True, keys=None):
    """faces: lists of vertex indices; uvs: matching list of per-corner (u,v); weights: {bone: per-vertex array}."""
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(map(float, p)) for p in verts], [], [list(map(int, f)) for f in faces])
    me.update()
    if uvs is not None:
        layer = me.uv_layers.new(name="UVMap")
        flat = np.array([c for f in uvs for c in f], np.float32).ravel()
        layer.data.foreach_set("uv", flat)
    if smooth:
        me.polygons.foreach_set("use_smooth", [True] * len(me.polygons))
    if mat:
        me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    for bone, w in (weights or {}).items():
        nz = np.nonzero(w > 1e-3)[0]
        if not len(nz):
            continue
        g = o.vertex_groups.new(name=bone)
        for i in nz:
            g.add([int(i)], float(w[i]), "REPLACE")
    if keys:
        o.shape_key_add(name="Basis", from_mix=False)
        for k, d in keys.items():
            sk = o.shape_key_add(name=k, from_mix=False)
            sk.value = 0.0
            sk.data.foreach_set("co", (np.asarray(verts) + d).astype(np.float32).ravel())
    return o

def top4(weights):
    """Keep the four strongest bones per vertex and make them add to one."""
    names = list(weights)
    M = np.stack([weights[n] for n in names], 1)
    if M.shape[1] > 4:
        cut = np.sort(M, axis=1)[:, -4][:, None]
        M = np.where(M >= np.maximum(cut, 1e-4), M, 0)
    M /= M.sum(1, keepdims=True) + 1e-12
    return {n: M[:, i] for i, n in enumerate(names)}

def rigid(bone, n):
    return {bone: np.ones(n)}

def tris(objects):
    return sum(len(p.vertices) - 2 for o in objects if o.type == "MESH" for p in o.data.polygons)

def colour(o, rgb, alpha=1.0):
    """Per-vertex linear colour; the exporter writes it and the game multiplies the texture by it."""
    a = o.data.color_attributes.new(name="Color", type="FLOAT_COLOR", domain="POINT")
    c = np.full((len(o.data.vertices), 4), alpha, np.float32)
    c[:, :3] = rgb
    a.data.foreach_set("color", c.ravel())
    o.data.color_attributes.active_color = a
