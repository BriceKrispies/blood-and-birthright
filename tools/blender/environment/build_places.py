"""Build the places other than the opening set, each with its scene description.

Run with:  /opt/bb-blender/bin/python tools/blender/environment/build_places.py [name ...]
Textures must exist already (env_textures.py, or build_all.py, writes them).
"""
import importlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import env_place  # noqa: E402

PLACES = ["council", "heron_bridge", "keep", "goldacre", "oakwood"]


def main():
    for name in sys.argv[1:] or PLACES:
        module = importlib.import_module("place_" + name)
        place = env_place.Place(name, module.SKY)
        module.build(place)
        env_place.write(place)


if __name__ == "__main__":
    main()
