"""Poses the skeleton of an exported GLB by reading the file itself, as the game does: rest transforms from
the nodes, replaced by whatever channels the clip carries."""
import json, struct
import numpy as np

def read(path):
    d = open(path, "rb").read()
    n = struct.unpack("<I", d[12:16])[0]
    return json.loads(d[20:20 + n]), d[28 + n:]

def values(j, blob, index):
    a = j["accessors"][index]
    view = j["bufferViews"][a["bufferView"]]
    width = {"SCALAR": 1, "VEC3": 3, "VEC4": 4}[a["type"]]
    kind = {5120: "<i1", 5121: "<u1", 5122: "<i2", 5123: "<u2", 5126: "<f4"}[a["componentType"]]
    size = np.dtype(kind).itemsize
    assert view.get("byteStride", width * size) == width * size
    start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
    v = np.frombuffer(blob, kind, a["count"] * width, start).reshape(a["count"], width)
    return v / np.iinfo(kind).max if a.get("normalized") else v

def matrix(t, q, s):
    x, y, z, w = q / np.linalg.norm(q)
    M = np.eye(4)
    M[:3, :3] = np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                          [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                          [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]) * s
    M[:3, 3] = t
    return M

def joints(j, blob, clip, when=0.0):
    """World position (glTF: +Y up) of every node, `when` being the fraction of the clip."""
    local = [[np.array(n.get("translation", (0, 0, 0)), float), np.array(n.get("rotation", (0, 0, 0, 1)), float),
              np.array(n.get("scale", (1, 1, 1)), float)] for n in j["nodes"]]
    anim = next(a for a in j["animations"] if a["name"] == clip)
    slot = {"translation": 0, "rotation": 1, "scale": 2}
    for c in anim["channels"]:
        p = c["target"]["path"]
        if p not in slot:
            continue
        s = anim["samplers"][c["sampler"]]
        t, v = values(j, blob, s["input"])[:, 0], values(j, blob, s["output"])
        i = int(np.argmin(np.abs(t - (t[0] + (t[-1] - t[0]) * when))))
        local[c["target"]["node"]][slot[p]] = v[i].astype(float)
    out = {}
    def walk(i, parent):
        M = parent @ matrix(*local[i])
        out[j["nodes"][i].get("name", str(i))] = M[:3, 3]
        for k in j["nodes"][i].get("children", []):
            walk(k, M)
    for i in j["scenes"][j.get("scene", 0)]["nodes"]:
        walk(i, np.eye(4))
    return out

def seated_faults(path, clip, seat=0.525):
    child = "_child" in path
    """What is wrong with a seated clip as exported: hips on the chair, thighs level, feet on the floor."""
    j, blob = read(path)
    faults = []
    for when in (0.0, 0.5, 1.0):
        P = joints(j, blob, clip, when)
        for s in "lr":
            hip, knee, foot = P[f"thigh_{s}"], P[f"shin_{s}"], P[f"foot_{s}"]
            if not seat + 0.04 < hip[1] < seat + 0.15:
                faults.append(f"hip {s} at {hip[1]:.2f} m, seat {seat}")
            if abs(knee[1] - hip[1]) > 0.14 or knee[2] - hip[2] < 0.25:
                faults.append(f"thigh {s} is not level and forward")
            if not 0.0 < foot[1] < (0.34 if child else 0.17):      # a child's feet dangle
                faults.append(f"foot {s} at {foot[1]:.2f} m")
    return sorted(set(faults))
