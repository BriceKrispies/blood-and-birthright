"""Render the set with the game's own renderer from fixed viewpoints.

    python3 tools/blender/environment/shots.py SHOT_BINARY OUT_DIR [view ...]

SHOT_BINARY is the built `shot` example of the game crate. Cameras are made the way the game's shoulder
camera makes them, from where the walker stands and where he looks.
"""
import json
import math
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
SIZE = "1672x941"


def shoulder(at, yaw_deg, pitch=-0.02, boom=2.3):
    """Eye and target of the game's camera for a walker at `at` looking along yaw (positive turns left)."""
    y = math.radians(yaw_deg)
    c, s = math.cos(pitch), math.sin(pitch)
    gaze = (-math.sin(y) * c, s, -math.cos(y) * c)
    right = (math.cos(y), 0.0, -math.sin(y))
    pivot = (at[0] + right[0] * 0.78, at[1] + 1.62, at[2] + right[2] * 0.78)
    eye = tuple(pivot[i] - gaze[i] * boom for i in range(3))
    return eye, tuple(eye[i] + gaze[i] for i in range(3))


VIEWS = {
    "reference": shoulder((0, 0, 0), 0),
    "turn_round": shoulder((0, 0, 0), 180),
    "walk_forward": shoulder((0.7, 0, -1.5), 0),
    "herald": shoulder((2.6, -1.2, -7.6), -21, 0.08),
    "turn_left": shoulder((0, 0, 0), 75),
    "turn_right": shoulder((0, 0, 0), -70),
    "square_back": shoulder((2.0, -1.2, -14.0), 165, 0.1),
    "river": shoulder((2.0, -1.2, -17.0), -5, 0.02),
    "above": ((30.0, 45.0, 30.0), (0.0, 0.0, -30.0)),
}


def main():
    binary, out = sys.argv[1], sys.argv[2]
    names = sys.argv[3:] or ["reference", "turn_round", "walk_forward", "herald"]
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(ROOT, "assets", "environment", "crownmarket.json")) as f:
        doc = json.load(f)
    models = []
    for i in doc["instances"]:
        x, y, z = i["position"]
        path = os.path.join(ROOT, doc["assets"][i["asset"]]["file"])
        models.append(f"{path}@{x},{y},{z},{i.get('rotation_y_deg', 0)}")
    env = dict(os.environ, LP_NUM_THREADS="2", RAYON_NUM_THREADS="2")
    for name in names:
        eye, target = VIEWS[name]
        args = [binary, os.path.join(out, name + ".png"), SIZE, ",".join(f"{v:.4f}" for v in eye),
                ",".join(f"{v:.4f}" for v in target), "45"] + models
        subprocess.run(args, env=env, check=True, stdout=subprocess.DEVNULL, timeout=500)
        print(name, "done")


if __name__ == "__main__":
    main()
