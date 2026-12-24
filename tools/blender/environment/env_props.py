"""The four things the player picks up and examines. Each is its own model with its origin under its middle."""
import math
import os

import env_common as C
from env_common import MB

PI = math.pi
CREAM = (0.86, 0.78, 0.58)


def _book(mb, w, t, d, leather, pages_shade=1.0):
    """A bound book lying flat, spine at -x: boards, rounded spine, inset leaves."""
    cover = 0.008
    mb.box("paint", (0, cover / 2, 0), w, cover, d, bevel=0.003, tint=leather)
    mb.box("paint", (0, t - cover / 2, 0), w, cover, d, bevel=0.003, tint=leather)
    spine = [(-w / 2 + 0.004, 0.0), (-w / 2 - 0.012, t * 0.2), (-w / 2 - 0.018, t * 0.5), (-w / 2 - 0.012, t * 0.8),
             (-w / 2 + 0.004, t)]
    mb.extrude("paint", [spine], (0, 0, 0), (1, 0, 0), (0, 1, 0), d, tint=leather)
    for z in (-d * 0.3, -d * 0.1, d * 0.1, d * 0.3):  # raised bands
        mb.box("paint", (-w / 2 - 0.012, t / 2, z), 0.016, t * 0.86, 0.012, bevel=0.004,
               tint=tuple(c * 1.25 for c in leather))
    n = 7
    for i in range(n):
        y = cover + (t - 2 * cover) * (i + 0.5) / n
        k = pages_shade * (0.92 if i % 2 else 1.0)
        mb.box("paint", (-0.003, y, 0), w - 0.022, (t - 2 * cover) / n, d - 0.018, skip=("y-", "y+", "x-"),
               tint=tuple(c * k for c in CREAM))


def ferry_book(mb):
    """The ferryman's duplicate toll book: small, water-stained, held shut with a strap."""
    leather = (0.30, 0.17, 0.09)
    _book(mb, 0.17, 0.055, 0.24, leather, 0.86)
    for y, sx in ((0.0565, 0.168), (-0.001, 0.168)):
        mb.box("paint", (0.004, y, 0.03), sx, 0.004, 0.03, tint=(0.16, 0.09, 0.05))
    mb.box("paint", (0.09, 0.028, 0.03), 0.005, 0.062, 0.03, tint=(0.16, 0.09, 0.05))
    mb.box("gold", (0.045, 0.0605, 0.03), 0.028, 0.005, 0.038, bevel=0.002)
    # a tide line across the cover, and the paper label
    mb.box("paint", (-0.008, 0.0556, -0.055), 0.09, 0.001, 0.06, tint=(0.78, 0.68, 0.48))
    for i in range(3):
        mb.box("paint", (-0.008, 0.0563, -0.07 + 0.015 * i), 0.062 - 0.008 * i, 0.0006, 0.004, tint=(0.12, 0.08, 0.06))
    stain = [(-0.085, 0.07), (-0.04, 0.052), (0.0, 0.068), (0.045, 0.058), (0.085, 0.075), (0.085, 0.12), (-0.085, 0.12)]
    mb.face("paint", [(x, 0.0554, z) for x, z in stain][::-1], tint=(0.19, 0.11, 0.07))


def mason_tally(mb):
    """A squared hazel tally with the loads of stone cut into it: ones, fives and the split mark."""
    notches = [(0.030, 0.004, 0.005), (0.040, 0.004, 0.005), (0.050, 0.004, 0.005), (0.060, 0.004, 0.005),
               (0.074, 0.011, 0.010), (0.096, 0.004, 0.005), (0.106, 0.004, 0.005), (0.116, 0.004, 0.005),
               (0.136, 0.017, 0.012), (0.165, 0.004, 0.005), (0.175, 0.004, 0.005), (0.195, 0.011, 0.010),
               (0.218, 0.011, 0.010), (0.240, 0.004, 0.005)]
    ln, h = 0.30, 0.026
    top = [(ln, h)]
    for x, w, deep in reversed(notches):
        top += [(x + w, h), (x + w / 2, h - deep), (x, h)]
    top.append((0.006, h))
    outline = [(0.0, 0.004), (0.006, 0.0), (ln - 0.004, 0.0), (ln, 0.006)] + top + [(0.0, h - 0.006)]
    mb.extrude("oak", [outline], (-ln / 2, 0, 0), (1, 0, 0), (0, 1, 0), 0.024, tint=(1.0, 0.92, 0.74))
    for x in (0.256, 0.272):
        mb.box("paint", (-ln / 2 + x, h / 2, 0.0125), 0.003, h * 0.9, 0.001, rz=0.5, tint=(0.12, 0.07, 0.04))
    thong = [(-ln / 2 + 0.285, 0.013, 0.013), (-ln / 2 + 0.33, 0.004, 0.035), (-ln / 2 + 0.35, 0.004, 0.0),
             (-ln / 2 + 0.33, 0.004, -0.035), (-ln / 2 + 0.285, 0.013, -0.013)]
    mb.sweep("paint", thong, [(-0.003, -0.003), (0.003, -0.003), (0.003, 0.003), (-0.003, 0.003)], (0, 1, 0),
             tint=(0.33, 0.18, 0.09))


def _heron_stamp(mb, y, s):
    body = [(-0.1, -0.05), (0.25, -0.15), (0.6, 0.05), (0.95, 0.5), (0.45, 0.28), (0.05, 0.22)]
    neck = [(-0.1, -0.05), (0.05, 0.1), (-0.22, -0.35), (-0.1, -0.62), (-0.26, -0.72), (-0.36, -0.52), (-0.38, -0.2)]
    head = [(-0.26, -0.72), (-0.1, -0.62), (-0.85, -0.42)]
    legs = [[(0.18, 0.2), (0.26, 0.2), (0.17, 0.85), (0.11, 0.85)], [(0.42, 0.22), (0.5, 0.2), (0.55, 0.82), (0.49, 0.83)]]
    for shape in [body, neck, head] + legs:
        mb.poly("paint", [[(x * s, y, z * s) for x, z in shape]], (0, 1, 0), tint=(0.72, 0.16, 0.10))


def sealed_order(mb):
    """Aldren's order to pay for the flood works: folded in thirds, tied and sealed with the heron."""
    w, d = 0.21, 0.13
    mb.box("paint", (0, 0.006, 0), w, 0.012, d, bevel=0.004, tint=CREAM)
    flap = [(-w / 2, -d / 2), (w / 2, -d / 2), (0.012, 0.012), (-0.012, 0.012)]
    mb.face("paint", [(x, 0.0128, z) for x, z in flap][::-1], tint=(0.93, 0.86, 0.66))
    mb.box("paint", (0.052, 0.013, 0), 0.018, 0.0015, d + 0.004, tint=(0.05, 0.10, 0.30))
    for sg, x in ((-1, 0.046), (1, 0.066)):
        mb.box("paint", (x + sg * 0.006, 0.002, d / 2 + 0.028), 0.012, 0.002, 0.062, ry=sg * 0.22, tint=(0.05, 0.10, 0.30))
    rim = [(0.0, 0.0125), (0.033, 0.0125), (0.035, 0.017), (0.031, 0.022), (0.026, 0.019), (0.0, 0.019)]
    mb.push((0.02, 0, 0.012))
    mb.lathe("paint", (0, 0, 0), rim, seg=20, cap=False, tint=(0.48, 0.05, 0.04))
    _heron_stamp(mb, 0.0196, 0.022)
    mb.pop()


def guild_register(mb):
    """The masons' and carters' guild register: a great ledger with brass corners and ribbon markers."""
    leather = (0.34, 0.08, 0.06)
    w, t, d = 0.30, 0.095, 0.42
    _book(mb, w, t, d, leather)
    for x in (-w / 2 + 0.035, w / 2 - 0.028):
        for z in (-d / 2 + 0.03, d / 2 - 0.03):
            mb.box("gold", (x, t + 0.002, z), 0.052, 0.006, 0.052, bevel=0.002)
            mb.lathe("gold", (x, t + 0.004, z), [(0.012, 0.0), (0.008, 0.008), (0.0, 0.01)], seg=8, cap=False)
    mb.box("paint", (0.01, t + 0.002, -0.06), 0.16, 0.004, 0.09, tint=CREAM)
    for i in range(3):
        mb.box("paint", (0.01, t + 0.0045, -0.085 + 0.022 * i), 0.12 - 0.02 * i, 0.001, 0.008, tint=(0.14, 0.09, 0.06))
    mb.lathe("gold", (0.01, t, 0.07), [(0.04, 0.0), (0.03, 0.01), (0.012, 0.016), (0.0, 0.018)], seg=10, cap=False)
    for x, col in ((-0.04, (0.06, 0.10, 0.32)), (0.05, (0.66, 0.45, 0.08))):
        mb.box("paint", (x, t * 0.55, d / 2 + 0.004), 0.018, t * 0.5, 0.003, tint=col)
        mb.box("paint", (x, 0.002, d / 2 + 0.03), 0.018, 0.003, 0.06, tint=col)
    for z in (-d * 0.25, d * 0.25):
        mb.box("iron", (w / 2 + 0.001, t / 2, z), 0.006, t + 0.006, 0.026)


PROPS = {"ferry_book": ferry_book, "mason_tally": mason_tally, "sealed_order": sealed_order,
         "guild_register": guild_register}


def build(name, builder=None):
    mb = MB("prop_" + name)
    (builder or PROPS[name])(mb)
    return mb


def export(name, builder=None):
    mb = build(name, builder)
    mb.export()
    return mb.triangles()
