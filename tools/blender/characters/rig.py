"""Armature, a small forward/inverse kinematics model for posing it, and GLB export."""
import numpy as np
import bpy
from mathutils import Vector, Quaternion, Matrix

X, Y, Z = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))

def rot(axis, degrees):
    return Quaternion(Vector(axis).normalized(), np.radians(degrees))

def frame(a, b):
    """A rotation-matrix basis from a primary direction and a second that fixes the roll."""
    x = Vector(a).normalized()
    y = Vector(b) - x * Vector(b).dot(x)
    y.normalize()
    z = x.cross(y)
    return Matrix((x, y, z)).transposed()

class Skeleton:
    def __init__(self, bones):
        """bones: {name: (head, tail, parent)}, parents listed before children."""
        order, done = [], set()
        while len(order) < len(bones):
            for n, (_, _, p) in bones.items():
                if n not in done and (p is None or p in done):
                    order.append(n)
                    done.add(n)
        self.order = order
        self.head = {n: Vector(bones[n][0]) for n in order}
        self.tail = {n: Vector(bones[n][1]) for n in order}
        self.parent = {n: bones[n][2] for n in order}
        self.obj = None
        self.orient = {}

    def build(self):
        arm = bpy.data.armatures.new("rig")
        o = bpy.data.objects.new("rig", arm)
        bpy.context.scene.collection.objects.link(o)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.mode_set(mode="EDIT")
        eb = {}
        for n in self.order:
            b = arm.edit_bones.new(n)
            b.head, b.tail = self.head[n], self.tail[n]
            if (b.tail - b.head).length < 0.008:
                b.tail = b.head + Vector((0, 0, 0.02))
            b.roll = 0
            if n in self.orient:
                m = self.orient[n].to_4x4()
                m.translation = self.head[n]
                b.matrix = m
                b.length = 0.04
            if self.parent[n]:
                b.parent = eb[self.parent[n]]
            eb[n] = b
        bpy.ops.object.mode_set(mode="OBJECT")
        self.obj = o
        self.rest = {n: arm.bones[n].matrix_local.to_quaternion() for n in self.order}
        return o

    def bind(self, mesh):
        m = mesh.modifiers.new("rig", "ARMATURE")
        m.object = self.obj
        mesh.parent = self.obj

class Pose:
    """Rotations are given in armature axes relative to the parent (X left, -Y forward, Z up)."""
    def __init__(self, sk):
        self.sk = sk
        self.q = {n: Quaternion() for n in sk.order}
        self.t = {n: Vector() for n in sk.order}
        self._cache = None

    def turn(self, bone, axis, degrees):
        if bone in self.q:
            self.q[bone] = rot(axis, degrees) @ self.q[bone]
            self._cache = None

    def move(self, bone, d):
        self.t[bone] = self.t[bone] + Vector(d)
        self._cache = None

    def globals(self):
        if self._cache is None:
            G, P = {}, {}
            sk = self.sk
            for n in sk.order:
                p = sk.parent[n]
                if p is None:
                    G[n], P[n] = self.q[n].copy(), sk.head[n] + self.t[n]
                else:
                    G[n] = G[p] @ self.q[n]
                    P[n] = P[p] + G[p] @ (sk.head[n] - sk.head[p] + self.t[n])
            self._cache = (G, P)
        return self._cache

    def point(self, bone, rest_point):
        """Where a point fixed to `bone` (given in the bind pose) is now."""
        G, P = self.globals()
        return P[bone] + G[bone] @ (Vector(rest_point) - self.sk.head[bone])

    def set_global(self, bone, g):
        G, _ = self.globals()
        p = self.sk.parent[bone]
        self.q[bone] = (G[p].inverted() @ g) if p else g.copy()
        self._cache = None

    def ik(self, upper, lower, end, target, pole):
        """Two-bone reach: put the head of `end` at target, with the middle joint toward `pole`."""
        sk = self.sk
        G, P = self.globals()
        start = P[upper]
        a0 = sk.head[lower] - sk.head[upper]
        b0 = sk.head[end] - sk.head[lower]
        la, lb = a0.length, b0.length
        to = Vector(target) - start
        d = max(abs(la - lb) + 1e-4, min(to.length, (la + lb) * 0.9995))
        u = to.normalized()
        pole = Vector(pole)
        side = (pole - u * pole.dot(u)).normalized()
        cos_a = max(-1.0, min(1.0, (la * la + d * d - lb * lb) / (2 * la * d)))
        mid = start + u * (la * cos_a) + side * (la * np.sqrt(1 - cos_a * cos_a))
        tip = start + u * d
        # the plane the joint bends in, in the bind pose: the knee points forward, the elbow back
        rest_pole = Vector((0, -1, 0)) if "shin" in lower else Vector((0, 1, 0))
        def aim(old, new):
            f0 = frame(old, rest_pole)
            f1 = frame(new, side)
            return (f1 @ f0.transposed()).to_quaternion()
        self.set_global(upper, aim(a0, mid - start))
        self.set_global(lower, aim(b0, tip - mid))

    def copy(self):
        p = Pose(self.sk)
        p.q = {n: q.copy() for n, q in self.q.items()}
        p.t = {n: t.copy() for n, t in self.t.items()}
        return p

def bake(sk, name, poses):
    """Write one clip (a list of Pose, one per frame at 30 a second) as an action on its own track."""
    o = sk.obj
    o.animation_data_create()
    act = bpy.data.actions.new(name)
    o.animation_data.action = act
    prev = {}
    moving = {n for n in sk.order if any(p.t[n].length > 1e-6 for p in poses)}
    for f, pose in enumerate(poses):
        for n in sk.order:
            R = sk.rest[n]
            q = R.inverted() @ pose.q[n] @ R
            if n in prev and q.dot(prev[n]) < 0:
                q.negate()
            prev[n] = q.copy()
            pb = o.pose.bones[n]
            pb.rotation_mode = "QUATERNION"
            pb.rotation_quaternion = q
            pb.keyframe_insert("rotation_quaternion", frame=f)
            if n in moving:
                pb.location = R.inverted() @ pose.t[n]
                pb.keyframe_insert("location", frame=f)
    track = o.animation_data.nla_tracks.new()
    track.name = name
    strip = track.strips.new(name, 0, act)
    strip.name = name
    o.animation_data.action = None
    for pb in o.pose.bones:
        pb.rotation_quaternion = (1, 0, 0, 0)
        pb.location = (0, 0, 0)

def join(objects, name):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    bpy.ops.object.join()
    objects[0].name = name
    return objects[0]

def export(path, objects):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=path, export_format="GLB", use_selection=True, export_yup=True,
        export_animations=True, export_animation_mode="NLA_TRACKS", export_force_sampling=True,
        export_morph=True, export_morph_normal=True, export_try_sparse_sk=True, export_try_omit_sparse_sk=False,
        export_tangents=False, export_vertex_color="ACTIVE", export_all_vertex_colors=False,
        export_active_vertex_color_when_no_material=False, export_image_format="AUTO", export_skins=True,
        export_optimize_animation_size=True, export_optimize_animation_keep_anim_armature=True, export_def_bones=False)
