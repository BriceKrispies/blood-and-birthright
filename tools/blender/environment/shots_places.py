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
        "way_out": (0.6, 3.6, 0.0, 0.0, 1.4, 9.0),
    },
    "heron_bridge": {
        "arrive": (1.2, 8.6, 0.0, -0.8, 2.0, -12.0),
        "ferry": (14.2, -4.0, -3.6, 22.0, -2.6, -2.6),
        "stair": (17.0, -3.4, -3.6, 8.0, -0.8, -0.6),
        "repair": (15.6, -2.2, -3.6, 2.0, -0.8, -17.0),
        "cottages": (-4.4, 8.8, 0.0, -16.0, 1.0, 7.0),
        "crossing": (0.6, -14.0, 0.0, -0.3, 2.6, -44.0),
        "way_out": (0.4, -38.0, 0.0, 0.0, 1.8, -50.0),
    },
    "keep": {
        "court": (2.0, 14.0, 0.0, -3.0, 6.0, -16.0),
        "gate": (1.5, 9.5, 0.0, -0.3, 1.6, 20.0),
        "postern": (-7.0, 8.4, 0.0, -15.0, 1.2, 6.4),
        "family": (-1.6, -6.9, 0.02, -7.6, 0.9, -12.2),
        "archive": (2.4, -7.4, 0.02, 6.6, 0.9, -13.4),
        "chest": (4.4, -12.0, 0.02, 6.1, 0.5, -14.6),
    },
    "goldacre": {
        "arrive": (-13.5, 7.5, 0.0, 4.0, 3.4, -20.0),
        "barn": (10.0, 2.0, 0.0, 14.0, 2.2, -11.0),
        "reserve": (14.4, -9.2, 0.02, 13.0, 0.7, -16.0),
        "fields": (1.0, 3.6, 0.0, 16.0, 0.6, 20.0),
        "farms": (-6.0, 4.4, 0.0, -18.0, 1.2, 0.0),
        "way_out": (-18.0, 3.6, 0.0, -28.0, 1.0, 3.4),
    },
    "oakwood": {
        "arrive": (1.0, 11.0, 0.0, -2.0, 3.4, -14.0),
        "yard": (6.6, 1.6, 0.0, 18.0, 1.2, -2.0),
        "mason": (10.9, -5.5, 0.0, 10.0, 0.85, -7.0),
        "chapel": (5.0, -9.0, 0.0, -3.0, 6.0, -23.0),
        "nave": (0.3, -20.4, 0.0, -0.2, 1.8, -30.0),
        "way_out": (0.3, 12.0, 0.0, 0.0, 1.4, 24.0),
    },
    "crownmarket": {
        "opening": (0.78, 2.3, 0.07, 0.78, 1.43, -9.7, 45),
        "guildhall": (-8.4, -11.0, -1.2, -13.5, 2.0, -3.0),
        "hall": (-13.3, -4.6, -1.2, -13.3, 0.2, 3.0),
        "cathedral": (-8.6, -7.4, -1.2, -17.4, 4.4, -13.0),
        "lanes": (9.6, -1.4, -1.2, 17.0, 0.6, -1.4),
        "stairs": (5.2, -18.4, -1.2, 14.0, -2.6, -22.0),
        "mill": (-9.0, -22.6, -1.2, -15.5, -0.6, -27.5),
        "lane_gate": (11.0, -1.4, -1.2, 20.0, 0.0, -1.4, 55),
    },
}


def scene_models(doc):
    """The `shot` arguments for a scene file at the date in SEASON (autumn, winter or later). CLOSED=1 shuts the
    doors and END=1 takes the ferry across."""
    season = os.environ.get("SEASON", "autumn")
    shown = [i for i in doc["instances"] if i.get("when") in (None, season)]
    models = []
    for i in shown:
        x, y, z = i["position"]
        path = os.path.join(ROOT, doc["assets"][i["asset"]]["file"])
        models.append(f"{path}@{x},{y},{z},{i.get('rotation_y_deg', 0)}")
    for p in [p for p in doc.get("props", []) if p.get("when") in (None, season)]:
        x, y, z = p["position"]
        models.append(f"{os.path.join(ROOT, p['file'])}@{x},{y},{z},{p.get('rotation_y_deg', 0)}")
    for m in [m for m in doc.get("moving", []) if m.get("when") in (None, season)]:
        x, y, z = m["end"] if os.environ.get("END") and "end" in m else m["position"]
        yaw = m.get("closed_rotation_y_deg", m["rotation_y_deg"]) if os.environ.get("CLOSED") else m["rotation_y_deg"]
        models.append(f"{os.path.join(ROOT, m['file'])}@{x},{y},{z},{yaw}")
    return models


def main():
    binary, out, scene = sys.argv[1], sys.argv[2], sys.argv[3]
    names = sys.argv[4:] or list(VIEWS[scene])
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(ROOT, "assets", "environment", scene + ".json")) as f:
        doc = json.load(f)
    models = scene_models(doc)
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
