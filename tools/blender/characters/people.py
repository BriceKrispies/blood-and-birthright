"""Who everyone is: build, face, colouring."""

EDRIC = {
    "outfit": "edric", "hair": "edric",
    "clips": [("edric_take", "take", dict(loop=False))],
    "grip_end": "far",
    "body": dict(male=1.0, age=29, height=1.83, muscle=0.62, weight=0.45, ideal=0.8, details={
        "chin/chin-width-decr": 0.15, "chin/chin-prominent-incr": 0.3, "chin/chin-height-decr": 0.4, "chin/chin-bones-decr": 0.1,
        "head/head-oval": 0.35, "head/head-fat-decr": 0.4, "cheek/*-cheek-bones-incr": 0.35, "cheek/*-cheek-volume-decr": 0.35,
        "nose/nose-hump-incr": 0.1, "nose/nose-width1-decr": 0.35, "nose/nose-width2-decr": 0.3, "nose/nose-scale-depth-decr": 0.2, "nose/nose-scale-horiz-decr": 0.1,
        "eyebrows/eyebrows-trans-down": 0.5, "eyes/*-eye-scale-incr": 0.3,
        "mouth/mouth-upperlip-volume-decr": 0.15, "mouth/mouth-scale-horiz-incr": 0.1,
        "neck/neck-scale-horiz-incr": 0.2,
    }),
    "look": dict(skin=(0.74, 0.54, 0.43), hair=(0.118, 0.078, 0.053), iris=(0.20, 0.17, 0.12), stubble=0.4, cheek=0.2,
                 lips=(0.60, 0.35, 0.31), liner=0.0,
                 brow=dict(shape=[(0.009, 0.0180), (0.027, 0.0218), (0.043, 0.0228), (0.056, 0.0180)], width=0.0038, count=320, dense=0.55, soft=0.45)),
}

YSABEL = {
    "outfit": "ysabel", "hair": "ysabel", "gown": True,
    "clips": [("ysabel_offer", "offer", dict(loop=True))],
    "body": dict(male=0.0, age=28, height=1.69, muscle=0.45, weight=0.42, ideal=0.9, details={
        "head/head-oval": 0.5, "head/head-fat-decr": 0.15, "chin/chin-width-decr": 0.2, "chin/chin-height-decr": 0.1,
        "cheek/*-cheek-bones-incr": 0.3, "nose/nose-width1-decr": 0.3, "nose/nose-width2-decr": 0.3, "nose/nose-scale-horiz-decr": 0.15,
        "nose/nose-point-down": 0.15, "eyes/*-eye-scale-incr": 0.35, "eyes/*-eye-height2-incr": 0.1,
        "mouth/mouth-lowerlip-volume-incr": 0.25, "mouth/mouth-upperlip-volume-incr": 0.15, "mouth/mouth-scale-horiz-decr": 0.1,
        "mouth/mouth-cupidsbow-incr": 0.3,
    }),
    "look": dict(skin=(0.82, 0.61, 0.50), hair=(0.160, 0.085, 0.050), iris=(0.23, 0.17, 0.10), stubble=0.0, cheek=0.42,
                 lips=(0.64, 0.28, 0.28), freckles=0.38, liner=0.3, lid=(0.55, 0.30, 0.26),
                 brow=dict(shape=[(0.011, 0.0235), (0.028, 0.0285), (0.043, 0.0290), (0.055, 0.0240)], width=0.0024, count=210, dense=0.42, soft=0.3)),
}

def folk(male, age, height, wear, hair, skin=(0.76, 0.56, 0.45), iris=(0.18, 0.13, 0.08), style="short", muscle=0.5, weight=0.45,
         details=None, stubble=0.25, kind="crowd", lod=True, **extra):
    """A person built from the shared townsfolk wardrobe."""
    brow = [(0.009, 0.0185), (0.027, 0.0225), (0.043, 0.0232), (0.056, 0.0185)] if male else [(0.011, 0.0235), (0.028, 0.0280), (0.043, 0.0285), (0.055, 0.0240)]
    return dict(outfit="folk", hair="folk", hair_style=style, wear=wear, kind=kind, lod=lod, gown=not male and wear.get("length") == "floor",
                skin_size=512, budget=5200, grip_end="near",
                body=dict(male=float(male), age=age, height=height, muscle=muscle, weight=weight, ideal=0.5, details=details or {}),
                look=dict(skin=skin, hair=hair, iris=iris, stubble=stubble if male else 0.0, cheek=0.3, lips=(0.62, 0.36, 0.33) if male else (0.66, 0.32, 0.31),
                          liner=0.0 if male else 0.2, brow=dict(shape=brow, width=0.0032 if male else 0.0024, count=200, dense=0.45, soft=0.4)),
                **extra)

FOLK = {
    "herald": folk(True, 41, 1.78, dict(body=(0.36, 0.045, 0.035), sleeve=(0.62, 0.40, 0.09), legs=(0.36, 0.045, 0.035), length="thigh",
                   tabard=((0.62, 0.40, 0.09), (0.36, 0.045, 0.035), True), hat="plumed", hat_colour=(0.36, 0.045, 0.035)),
                   (0.10, 0.07, 0.05), style="long", hold={"l": ("scroll", 0.020)}, kind="herald",
                   details={"nose/nose-hump-incr": 0.4, "chin/chin-width-incr": 0.2}),
    "townsman_merchant": folk(True, 52, 1.72, dict(body=(0.11, 0.17, 0.11), legs=(0.09, 0.07, 0.06), length="calf", edge=(0.30, 0.18, 0.09),
                   cloak=(0.17, 0.09, 0.05), hat="cap", hat_colour=(0.07, 0.06, 0.07)), (0.22, 0.20, 0.18), weight=0.72,
                   skin=(0.78, 0.55, 0.45), details={"head/head-fat-incr": 0.5, "nose/nose-width1-incr": 0.3}),
    "townsman_labourer": folk(True, 27, 1.76, dict(body=(0.27, 0.19, 0.11), sleeve=(0.55, 0.50, 0.40), legs=(0.13, 0.14, 0.17), length="thigh",
                   apron=(0.20, 0.12, 0.07), hat="coif", hat_colour=(0.62, 0.56, 0.45)), (0.25, 0.14, 0.06), style="under", muscle=0.75, stubble=0.45,
                   skin=(0.66, 0.45, 0.34), details={"chin/chin-width-incr": 0.4, "head/head-square": 0.3}),
    "townswoman_matron": folk(False, 48, 1.62, dict(body=(0.12, 0.16, 0.26), legs=(0.1, 0.1, 0.1), length="floor", apron=(0.68, 0.63, 0.52),
                   hat="headcloth", hat_colour=(0.74, 0.70, 0.60)), (0.16, 0.11, 0.08), style="under", weight=0.68,
                   details={"head/head-round": 0.4, "cheek/*-cheek-volume-incr": 0.3}),
    "townswoman_young": folk(False, 21, 1.66, dict(body=(0.40, 0.23, 0.07), sleeve=(0.52, 0.45, 0.32), skirt=(0.19, 0.25, 0.13), legs=(0.1, 0.1, 0.1),
                   length="floor", edge=(0.55, 0.42, 0.20)), (0.36, 0.21, 0.08), style="bun", skin=(0.84, 0.64, 0.52),
                   details={"head/head-triangular": 0.3, "nose/nose-scale-vert-decr": 0.3}),
    "guard": folk(True, 34, 1.82, dict(body=(0.30, 0.26, 0.20), legs=(0.08, 0.08, 0.09), length="knee", thick=0.022,
                   tabard=((0.36, 0.045, 0.035), (0.36, 0.045, 0.035), True), hat="helmet", boot=0.15), (0.06, 0.045, 0.035), muscle=0.8,
                   stubble=0.5, skin=(0.70, 0.48, 0.37), hold={"r": ("halberd", 0.018)}, kind="guard",
                   details={"chin/chin-width-incr": 0.5, "head/head-rectangular": 0.4, "nose/nose-width2-incr": 0.2}),
}

PEOPLE = {"edric": EDRIC, "ysabel": YSABEL, **FOLK}
for _name, _p in PEOPLE.items():
    _p["name"] = _name
