"""Render a place with the game's own renderer from eye height.

    python3 tools/blender/environment/shots_places.py SHOT_BINARY OUT_DIR scene [view ...]

Each view in VIEWS is (eye x, z, floor y, look x, y, z). The eye is 1.6 m above that floor.
"""
import json
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
VIEWS = {
    "council": {
        "from_door": (0.9, 7.6, 0.0, -0.2, 1.3, -3.0),
        "table": (3.6, 1.8, 0.0, -0.8, 0.9, -3.6),
        "public": (-1.0, -6.6, 0.2, 0.6, 1.0, 5.0),
    },
}


def main():
    binary, out, scene = sys.argv[1], sys.argv[2], sys.argv[3]
    names = sys.argv[4:] or list(VIEWS[scene])
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(ROOT, "assets", "environment", scene + ".json")) as f:
        doc = json.load(f)
    models = []
    for i in doc["instances"]:
        x, y, z = i["position"]
        path = os.path.join(ROOT, doc["assets"][i["asset"]]["file"])
        models.append(f"{path}@{x},{y},{z},{i.get('rotation_y_deg', 0)}")
    for p in doc.get("props", []):
        x, y, z = p["position"]
        models.append(f"{os.path.join(ROOT, p['file'])}@{x},{y},{z},{p.get('rotation_y_deg', 0)}")
    env = dict(os.environ, LP_NUM_THREADS="2", RAYON_NUM_THREADS="2")
    for name in names:
        v = VIEWS[scene][name]
        eye = (v[0], v[2] + 1.6, v[1])
        args = [binary, os.path.join(out, f"{scene}_{name}.png"), "1672x941", ",".join(f"{c:.3f}" for c in eye),
                ",".join(f"{c:.3f}" for c in v[3:6]), str(v[6] if len(v) > 6 else 50)] + models
        subprocess.run(args, env=env, check=True, stdout=subprocess.DEVNULL, timeout=500)
        print(scene, name, "done")


if __name__ == "__main__":
    main()
