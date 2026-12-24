"""Who everyone is: build, face, colouring."""
import beard, faces

EDRIC = {
    "outfit": "edric", "hair": "long",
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
                 liner=0.40),
}

YSABEL = {
    "outfit": "ysabel", "hair": "rolls", "gown": True, "letter_rise": 0.056,
    "clips": [("ysabel_offer", "offer", dict(loop=True))],
    # the game turns "brow_worry" up while she holds the letter out: for her it is the whole worried face
    "body": dict(male=0.0, age=28, height=1.69, muscle=0.45, weight=0.42, ideal=0.9, mix={"brow_worry": {
        "eyebrows-left-inner-up": 3.6, "eyebrows-right-inner-up": 3.6, "eyebrows-left-down": 0.8, "eyebrows-right-down": 0.8,
        "eye-left-opened-up": 0.8, "eye-right-opened-up": 0.8, "mouth-compression": 0.5, "mouth-depression": 0.85,
        "mouth-part-later": 0.35}}, details={
        "head/head-oval": 0.5, "head/head-fat-decr": 0.15, "chin/chin-width-decr": 0.2, "chin/chin-height-decr": 0.1,
        "cheek/*-cheek-bones-incr": 0.3, "nose/nose-width1-decr": 0.3, "nose/nose-width2-decr": 0.3, "nose/nose-scale-horiz-decr": 0.15,
        "nose/nose-point-down": 0.15, "eyes/*-eye-scale-incr": 0.35, "eyes/*-eye-height2-incr": 0.1,
        "mouth/mouth-lowerlip-volume-incr": 0.25, "mouth/mouth-upperlip-volume-incr": 0.15, "mouth/mouth-scale-horiz-decr": 0.1,
        "mouth/mouth-cupidsbow-incr": 0.3,
    }),
    "look": dict(skin=(0.82, 0.61, 0.50), hair=(0.160, 0.085, 0.050), iris=(0.23, 0.17, 0.10), stubble=0.0, cheek=0.42,
                 liner=0.60),
}

def folk(male, age, height, wear, hair, stance=None, lines=None, skin=(0.76, 0.56, 0.45), iris=(0.18, 0.13, 0.08), style="short", muscle=0.5, weight=0.45,
         details=None, stubble=0.25, kind="crowd", lod=True, **extra):
    """A person built from the shared townsfolk wardrobe."""
    return dict(stance=stance, outfit="folk", hair="folk", hair_style=style, wear=wear, kind=kind, lod=lod, gown=wear.get("length") in ("floor", "calf"),
                skin_size=extra.pop("skin_size", 512), budget=extra.pop("budget", 5200), grip_end="near",
                body=dict(male=float(male), age=age, height=height, muscle=muscle, weight=weight, ideal=0.5, details=details or {}),
                look=dict(skin=skin, hair=hair, iris=iris, stubble=stubble if male else 0.0, cheek=0.3, age=(min(1.0, max(0.0, (age - 38) / 24)) if lines is None else lines), liner=0.40 if male else 0.60),
                **extra)

FOLK = {
    "herald": folk(True, 41, 1.78, dict(body=(0.36, 0.045, 0.035), sleeve=(0.62, 0.40, 0.09), legs=(0.36, 0.045, 0.035), length="thigh",
                   tabard=((0.66, 0.44, 0.09), (0.66, 0.44, 0.09), "lion"), roll=(0.36, 0.045, 0.035), hat="plumed", hat_colour=(0.36, 0.045, 0.035)),
                   (0.10, 0.07, 0.05), style="long", beard="goatee", hold={"l": ("scroll", 0.020)}, kind="herald",
                   details={"nose/nose-hump-incr": 0.4, "chin/chin-width-incr": 0.2}),
    "townsman_merchant": folk(True, 52, 1.72, dict(body=(0.11, 0.17, 0.11), legs=(0.09, 0.07, 0.06), length="calf", edge=(0.30, 0.18, 0.09),
                   cloak=(0.17, 0.09, 0.05), hat="cap", hat_colour=(0.07, 0.06, 0.07)), (0.22, 0.20, 0.18), style="long", beard="forked", weight=0.72,
                   skin=(0.78, 0.55, 0.45), details={"head/head-fat-incr": 0.5, "nose/nose-width1-incr": 0.3}, stance="folded"),
    "townsman_labourer": folk(True, 27, 1.76, dict(body=(0.27, 0.19, 0.11), sleeve=(0.55, 0.50, 0.40), legs=(0.13, 0.14, 0.17), length="thigh",
                   apron=(0.20, 0.12, 0.07), hat="coif", hat_colour=(0.62, 0.56, 0.45)), (0.25, 0.14, 0.06), style="under", muscle=0.75, stubble=0.45,
                   skin=(0.66, 0.45, 0.34), details={"chin/chin-width-incr": 0.4, "head/head-square": 0.3}, stance="belt"),
    "townswoman_matron": folk(False, 48, 1.62, dict(body=(0.12, 0.16, 0.26), legs=(0.1, 0.1, 0.1), length="floor", apron=(0.68, 0.63, 0.52),
                   hat="headcloth", hat_colour=(0.74, 0.70, 0.60)), (0.16, 0.11, 0.08), style="under", weight=0.68,
                   details={"head/head-round": 0.4, "cheek/*-cheek-volume-incr": 0.3}, stance="folded"),
    "townswoman_young": folk(False, 21, 1.66, dict(body=(0.40, 0.23, 0.07), sleeve=(0.52, 0.45, 0.32), skirt=(0.19, 0.25, 0.13), legs=(0.1, 0.1, 0.1),
                   length="floor", edge=(0.55, 0.42, 0.20)), (0.36, 0.21, 0.08), style="bun", hold={"l": ("basket", 0.012)}, skin=(0.84, 0.64, 0.52),
                   details={"head/head-triangular": 0.3, "nose/nose-scale-vert-decr": 0.3}),
    "guard": folk(True, 34, 1.82, dict(body=(0.30, 0.26, 0.20), legs=(0.08, 0.08, 0.09), length="knee", thick=0.022,
                   tabard=((0.72, 0.49, 0.09), (0.72, 0.49, 0.09), "lion"), hat="helmet", boot=0.15), (0.06, 0.045, 0.035), muscle=0.8,
                   stubble=0.5, skin=(0.70, 0.48, 0.37), hold={"r": ("halberd", 0.018)}, kind="guard", style="under",
                   details={"chin/chin-width-incr": 0.5, "head/head-rectangular": 0.4, "nose/nose-width2-incr": 0.2}),
}

# Children of the town, as they are at about eight. The game scales them by their years.
FOLK.update({
    "child_boy": folk(True, 7.5, 1.30, dict(body=(0.30, 0.17, 0.075), sleeve=(0.50, 0.44, 0.33), legs=(0.12, 0.13, 0.15), length="thigh",
                   boot=0.30), (0.30, 0.18, 0.09), style="short", muscle=0.4, weight=0.45, stubble=0.0),
    # and more of the grown ones, so that a crowd is not one man in one jerkin
    "townsman_carter": folk(True, 40, 1.80, dict(body=(0.15, 0.17, 0.19), legs=(0.15, 0.11, 0.08), length="knee", thick=0.016, boot=0.12,
                   hat="felt", hat_colour=(0.17, 0.13, 0.09)), (0.20, 0.12, 0.07), style="under", beard="rough", muscle=0.8, weight=0.62, stance="belt"),
    "townsman_youth": folk(True, 20, 1.74, dict(body=(0.16, 0.20, 0.10), sleeve=(0.36, 0.30, 0.21), legs=(0.17, 0.10, 0.08), length="thigh",
                   boot=0.42), (0.28, 0.17, 0.09), style="long", muscle=0.5, weight=0.36, stubble=0.1),
    "townswoman_goodwife": folk(False, 36, 1.65, dict(body=(0.26, 0.07, 0.07), legs=(0.1, 0.1, 0.1), length="floor", edge=(0.20, 0.13, 0.09),
                   hat="coif", hat_colour=(0.72, 0.67, 0.56)), (0.24, 0.14, 0.08), style="under", weight=0.52, stance="folded"),
    "child_girl": folk(False, 7.5, 1.30, dict(body=(0.17, 0.22, 0.27), sleeve=(0.55, 0.50, 0.39), legs=(0.1, 0.1, 0.1), length="calf",
                   apron=(0.62, 0.57, 0.46)), (0.36, 0.21, 0.11), style="plaits", muscle=0.4, weight=0.45),
})

def principal(male, age, height, wear, hair, **kw):
    kw.setdefault("kind", "principal")
    d = folk(male, age, height, wear, hair, lod=False, **kw)
    d.update(skin_size=kw.get("skin_size", 1024), budget=kw.get("budget", 6000))
    return d

# Edric's and his wife's features, shared out to their son so that the likeness holds at both ages
ELINOR_FACE = {"head/head-oval": 0.3, "cheek/*-cheek-bones-incr": 0.25, "nose/nose-point-up": 0.35, "nose/nose-width1-decr": 0.2,
               "chin/chin-width-decr": 0.3, "mouth/mouth-lowerlip-volume-incr": 0.35, "eyes/*-eye-scale-incr": 0.2}
HUGH_FACE = {k: (EDRIC["body"]["details"].get(k, 0) + ELINOR_FACE.get(k, 0)) * (0.5 if k in ELINOR_FACE and k in EDRIC["body"]["details"] else 0.75)
             for k in {**EDRIC["body"]["details"], **ELINOR_FACE}}

PRINCIPALS = {
    "ferryman": principal(True, 59, 1.71, dict(body=(0.16, 0.17, 0.15), sleeve=(0.34, 0.29, 0.21), legs=(0.10, 0.08, 0.06), length="thigh",
                          hat="hood", hat_colour=(0.13, 0.11, 0.08)), (0.45, 0.43, 0.40), style="under", beard="rough", budget=5000,
                          skin=(0.62, 0.41, 0.30), weight=0.4, muscle=0.7, stance="belt",
                          details={"cheek/*-cheek-volume-decr": 0.6, "nose/nose-hump-incr": 0.5, "chin/chin-prominent-incr": 0.4}),
    "mason": principal(True, 44, 1.79, dict(body=(0.36, 0.33, 0.27), legs=(0.14, 0.12, 0.10), length="thigh", apron=(0.24, 0.15, 0.08),
                       hat="coif", hat_colour=(0.55, 0.50, 0.40)), (0.16, 0.11, 0.07), style="under", beard="cropped", weight=0.62, muscle=0.85,
                       skin=(0.70, 0.49, 0.37), stance="belt", details={"head/head-square": 0.6, "nose/nose-width2-incr": 0.5, "chin/chin-width-incr": 0.5}),
    "clerk": principal(True, 36, 1.70, dict(body=(0.085, 0.082, 0.100), legs=(0.07, 0.07, 0.08), length="calf", edge=(0.55, 0.52, 0.45),
                       hat="cap", hat_colour=(0.05, 0.05, 0.06)), (0.24, 0.16, 0.09), style="short", stubble=0.15, weight=0.35, muscle=0.3,
                       skin=(0.82, 0.62, 0.51), stance="folded", details={"head/head-oval": 0.6, "nose/nose-scale-vert-incr": 0.3, "chin/chin-width-decr": 0.4}),
    "miller": principal(True, 50, 1.74, dict(body=(0.42, 0.37, 0.28), sleeve=(0.55, 0.50, 0.40), legs=(0.22, 0.17, 0.12), length="knee", apron=(0.74, 0.70, 0.60),
                        hat="coif", hat_colour=(0.70, 0.66, 0.56)), (0.34, 0.27, 0.19), style="under", stubble=0.6, weight=0.85,
                        skin=(0.80, 0.56, 0.45), stance="folded", details={"head/head-round": 0.7, "head/head-fat-incr": 0.5, "nose/nose-width1-incr": 0.5}),
    "piers": principal(True, 29, 1.80, dict(body=(0.11, 0.21, 0.20), sleeve=(0.40, 0.30, 0.12), legs=(0.13, 0.07, 0.06), length="thigh",
                       edge=(0.66, 0.47, 0.22), chain=True, hat="cap", hat_colour=(0.30, 0.17, 0.05)), (0.30, 0.16, 0.07), style="long",
                       stubble=0.3, skin=(0.78, 0.56, 0.45), stance="belt", details={"nose/nose-point-up": 0.4, "chin/chin-prominent-incr": 0.5,
                       "mouth/mouth-scale-horiz-incr": 0.3}),
    "beran": principal(True, 48, 1.76, dict(body=(0.23, 0.02, 0.045), stuff="wine_brocade", lapels=True, legs=(0.08, 0.06, 0.06), length="calf", edge=(0.55, 0.40, 0.18),
                       fur=(0.235, 0.150, 0.095), chain=True, cloak=(0.16, 0.03, 0.04), hat="cap", hat_colour=(0.20, 0.03, 0.045)),
                       (0.07, 0.05, 0.04), style="long", budget=4000, beard="courtly", weight=0.68, muscle=0.6, skin=(0.72, 0.50, 0.39),
                       details={"nose/nose-hump-incr": 0.5, "nose/nose-width1-incr": 0.25, "head/head-square": 0.35, "eyebrows/eyebrows-trans-down": 0.4}, stance="belt"),
    "maud": principal(False, 62, 1.62, dict(body=(0.38, 0.34, 0.30), stuff="dove_damask", legs=(0.1, 0.1, 0.1), length="floor", edge=(0.60, 0.50, 0.32),
                      hat="veil", hat_colour=(0.80, 0.77, 0.69), chain=True), (0.45, 0.43, 0.40), style="under",
                      skin=(0.76, 0.57, 0.47), details={"head/head-oval": 0.4, "cheek/*-cheek-volume-decr": 0.4, "nose/nose-scale-depth-incr": 0.25,
                                                        "mouth/mouth-upperlip-volume-decr": 0.5}, stance="folded"),
    "rolf": principal(True, 51, 1.83, dict(body=(0.06, 0.055, 0.06), stuff="oxblood_quilt", legs=(0.05, 0.045, 0.045), length="knee", edge=(0.42, 0.07, 0.05),
                      fur=(0.27, 0.215, 0.17), chain=True, cloak=(0.24, 0.03, 0.03), thick=0.018), (0.30, 0.27, 0.24), style="short", beard="cropped",
                      muscle=0.72, skin=(0.71, 0.49, 0.39), details={"head/head-rectangular": 0.5, "chin/chin-width-incr": 0.4,
                      "eyebrows/eyebrows-trans-down": 0.6, "mouth/mouth-scale-vert-decr": 0.4, "nose/nose-hump-incr": 0.35}, stance="belt"),
    "agnes": principal(False, 38, 1.68, dict(body=(0.035, 0.035, 0.05), stuff="black_woven", legs=(0.05, 0.05, 0.05), length="floor", edge=(0.72, 0.56, 0.28),
                       hat="net", hat_colour=(0.09, 0.055, 0.035)), (0.09, 0.055, 0.035), style="under",
                       details={"head/head-diamond": 0.3, "cheek/*-cheek-bones-incr": 0.5, "nose/nose-scale-vert-incr": 0.2, "chin/chin-prominent-incr": 0.2}, stance="folded"),
    "oren": principal(True, 66, 1.72, dict(body=(0.74, 0.70, 0.60), legs=(0.5, 0.47, 0.4), length="floor", edge=(0.66, 0.47, 0.22),
                             cloak=(0.70, 0.64, 0.50), cope=True, hat="mitre", chain=True), (0.62, 0.60, 0.57), style="under", weight=0.72, stubble=0.15,
                             skin=(0.78, 0.55, 0.46), details={"head/head-round": 0.5, "head/head-fat-incr": 0.6, "nose/nose-width2-incr": 0.4}, stance="folded", budget=5600),
    "sir_hugh": principal(True, 58, 1.85, dict(body=(0.09, 0.09, 0.11), skirt=(0.10, 0.13, 0.24), edge=(0.55, 0.45, 0.28), legs=(0.07, 0.07, 0.08), length="knee", plate=True, thick=0.022,
                          cloak=(0.06, 0.09, 0.17)), (0.50, 0.48, 0.46), style="long", budget=5500, beard="elder", muscle=0.75,
                          skin=(0.70, 0.48, 0.38), details={"head/head-rectangular": 0.3, "nose/nose-hump-incr": 0.4, "nose/nose-scale-depth-incr": 0.2}),
    "elinor": principal(False, 30, 1.65, dict(body=(0.07, 0.13, 0.28), stuff="blue_damask", legs=(0.1, 0.1, 0.1), length="floor", edge=(0.70, 0.62, 0.45),
                        chain=True), (0.30, 0.22, 0.12), style="crown", skin=(0.83, 0.63, 0.52), details=ELINOR_FACE, stance="folded"),
    "hugh_child": principal(True, 9, 1.33, dict(body=(0.07, 0.13, 0.26), legs=(0.11, 0.09, 0.08), length="thigh", edge=(0.66, 0.47, 0.22)),
                            (0.25, 0.165, 0.075), style="short", stubble=0.0, skin=(0.80, 0.60, 0.48), iris=(0.20, 0.17, 0.12), details=HUGH_FACE),
}

def heir(age, hair, clips=(), lines=0.0, **body):
    """Edric's wardrobe on another man of the house: older Edric, or Hugh grown. Played, so built like a lead."""
    d = dict(EDRIC, kind="hero", grip_end="near", clips=list(clips))
    d["body"] = dict(EDRIC["body"], age=age, **body)
    d["look"] = dict(EDRIC["look"], hair=hair, age=lines)
    return d

HEIRS = {
    "hugh": dict(heir(23, (0.25, 0.165, 0.075), details=HUGH_FACE, height=1.79, muscle=0.55), hair="tied", style="hugh"),
    "edric_old": heir(55, (0.36, 0.34, 0.32), lines=1.0, height=1.81, weight=0.6, muscle=0.55),
}

PEOPLE = {"edric": EDRIC, "ysabel": YSABEL, **FOLK, **PRINCIPALS, **HEIRS}
for _name, _p in PEOPLE.items():
    _p["name"] = _name
    _f = faces.FACE[_name]
    _p["body"] = dict(_p["body"], age=_f["age"], details=_f["details"], sculpt=_f.get("sculpt", ()), lids=_f.get("lids", 0.08), lopsided=1 + sum(map(ord, _name)))
    _p["look"] = dict(_p["look"], **{k: v for k, v in _f.items() if k not in ("age", "details", "lines", "sculpt", "lids")}, age=_f["lines"])
    if _p.get("beard"):
        _p["look"].update(cut=beard.CUTS[_p["beard"]], stubble=0.9)
