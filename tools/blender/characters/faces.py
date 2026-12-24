"""What makes each face its own: shape targets taken well into their range, brows, eyes and complexion.

`details` replace the person's shape targets; `age` is the age the body is shaped at (the CC0 data ages
faces gently, so old people are shaped older than they are); the rest goes into the painted skin."""

def brow(shape="level", width=0.0032, dense=0.45, soft=0.4, count=220):
    pts = {
        "level":   [(0.009, 0.0185), (0.027, 0.0220), (0.043, 0.0228), (0.056, 0.0188)],
        "heavy":   [(0.006, 0.0160), (0.026, 0.0195), (0.043, 0.0205), (0.058, 0.0165)],
        "knit":    [(0.007, 0.0135), (0.026, 0.0200), (0.043, 0.0230), (0.057, 0.0190)],
        "arched":  [(0.012, 0.0225), (0.030, 0.0305), (0.043, 0.0312), (0.055, 0.0240)],
        "high":    [(0.011, 0.0255), (0.028, 0.0290), (0.043, 0.0290), (0.055, 0.0255)],
        "soft":    [(0.011, 0.0230), (0.028, 0.0260), (0.043, 0.0265), (0.054, 0.0230)],
        "sloping": [(0.010, 0.0270), (0.027, 0.0262), (0.043, 0.0235), (0.056, 0.0175)],
    }[shape]
    return dict(shape=pts, width=width, count=count, dense=dense, soft=soft)

FACE = {
    # --- the council ------------------------------------------------------------------------------------
    "maud": dict(age=80, brow=brow("sloping", 0.0022, 0.35, 0.25), iris=(0.24, 0.27, 0.28), skin=(0.74, 0.57, 0.47), weather=0.55, details={
        "head/head-oval": 0.7, "head/head-scale-vert-incr": 0.45, "head/head-scale-horiz-decr": 0.35, "cheek/*-cheek-volume-decr": 0.9,
        "cheek/*-cheek-bones-incr": 0.7, "nose/nose-hump-incr": 0.45, "nose/nose-scale-vert-incr": 0.55, "nose/nose-point-down": 0.6,
        "nose/nose-width1-decr": 0.4, "mouth/mouth-upperlip-volume-decr": 0.9, "mouth/mouth-lowerlip-volume-decr": 0.6,
        "mouth/mouth-angles-down": 0.6, "eyes/*-eye-bag-incr": 0.7, "eyes/*-eye-height2-decr": 0.3, "chin/chin-prominent-incr": 0.35}),
    "agnes": dict(age=38, brow=brow("high", 0.0030, 0.65, 0.5), iris=(0.10, 0.07, 0.04), skin=(0.70, 0.52, 0.40), details={
        "head/head-diamond": 0.7, "head/head-fat-decr": 0.3, "cheek/*-cheek-bones-incr": 0.9, "cheek/*-cheek-volume-decr": 0.5,
        "nose/nose-hump-incr": 0.9, "nose/nose-scale-vert-incr": 0.75, "nose/nose-point-down": 0.35, "nose/nose-width1-decr": 0.5,
        "nose/nose-scale-depth-incr": 0.35, "eyes/*-eye-height2-decr": 0.55, "eyes/*-eye-trans-in": 0.25, "chin/chin-prominent-incr": 0.6,
        "chin/chin-height-incr": 0.3, "mouth/mouth-scale-horiz-decr": 0.35, "mouth/mouth-upperlip-volume-decr": 0.55}),
    "elinor": dict(age=29, brow=brow("soft", 0.0022, 0.35, 0.25), iris=(0.20, 0.28, 0.36), skin=(0.85, 0.67, 0.56), details={
        "head/head-round": 0.6, "head/head-triangular": 0.35, "nose/nose-point-up": 0.75, "nose/nose-scale-vert-decr": 0.55,
        "nose/nose-width1-decr": 0.3, "nose/nose-curve-concave": 0.6, "eyes/*-eye-scale-incr": 0.55, "eyes/*-eye-trans-out": 0.45,
        "eyes/*-eye-height2-incr": 0.3, "chin/chin-width-decr": 0.6, "chin/chin-height-decr": 0.55, "cheek/*-cheek-volume-incr": 0.45,
        "mouth/mouth-lowerlip-volume-incr": 0.6, "mouth/mouth-scale-horiz-decr": 0.3, "mouth/mouth-cupidsbow-incr": 0.5,
        "forehead/forehead-scale-vert-incr": 0.3}),
    "beran": dict(age=48, brow=brow("heavy", 0.0048, 0.8, 0.65, 340), iris=(0.09, 0.06, 0.035), skin=(0.70, 0.50, 0.39), weather=0.25, details={
        "head/head-square": 0.7, "head/head-scale-horiz-incr": 0.4, "head/head-fat-incr": 0.3, "nose/nose-hump-incr": 0.7,
        "nose/nose-width1-incr": 0.5, "nose/nose-width2-incr": 0.4, "nose/nose-volume-incr": 0.5, "eyebrows/eyebrows-trans-down": 0.6,
        "eyebrows/eyebrows-trans-forward": 0.6, "eyes/*-eye-scale-decr": 0.2, "chin/chin-width-incr": 0.4, "mouth/mouth-lowerlip-volume-incr": 0.4}),
    "rolf": dict(age=60, brow=brow("knit", 0.0042, 0.6, 0.5, 280), iris=(0.22, 0.27, 0.30), skin=(0.70, 0.50, 0.40), weather=0.85, scar=True, details={
        "head/head-rectangular": 0.9, "chin/chin-width-incr": 0.85, "chin/chin-height-incr": 0.55, "chin/chin-bones-incr": 0.8,
        "nose/nose-hump-incr": 0.85, "nose/nose-scale-vert-incr": 0.3, "cheek/*-cheek-volume-decr": 0.75, "cheek/*-cheek-bones-incr": 0.45,
        "eyes/*-eye-push1-in": 0.45, "eyes/*-eye-height2-decr": 0.45, "eyebrows/eyebrows-trans-down": 0.8, "eyebrows/eyebrows-trans-forward": 0.6,
        "mouth/mouth-scale-vert-decr": 0.7, "mouth/mouth-scale-horiz-incr": 0.4, "mouth/mouth-angles-down": 0.5}),
    "sir_hugh": dict(age=70, brow=brow("heavy", 0.0050, 0.55, 0.45, 300), iris=(0.24, 0.30, 0.34), skin=(0.69, 0.49, 0.39), weather=0.9, details={
        "head/head-scale-vert-incr": 0.5, "head/head-oval": 0.3, "nose/nose-scale-depth-incr": 0.65, "nose/nose-scale-vert-incr": 0.6,
        "nose/nose-hump-incr": 0.55, "nose/nose-width2-incr": 0.35, "forehead/forehead-scale-vert-incr": 0.65, "cheek/*-cheek-bones-incr": 0.8,
        "cheek/*-cheek-volume-decr": 0.5, "eyes/*-eye-bag-incr": 0.5, "eyebrows/eyebrows-trans-down": 0.3}),
    "oren": dict(age=78, brow=brow("sloping", 0.0026, 0.28, 0.2), iris=(0.20, 0.22, 0.22), skin=(0.80, 0.58, 0.49), weather=0.35, details={
        "head/head-round": 0.9, "head/head-fat-incr": 1.0, "head/head-scale-horiz-incr": 0.35, "neck/neck-double-incr": 0.9,
        "neck/neck-scale-horiz-incr": 0.5, "cheek/*-cheek-volume-incr": 0.8, "nose/nose-volume-incr": 0.9, "nose/nose-point-width-incr": 0.8,
        "nose/nose-width3-incr": 0.5, "eyes/*-eye-scale-decr": 0.55, "eyes/*-eye-bag-incr": 0.8, "mouth/mouth-scale-horiz-decr": 0.45,
        "mouth/mouth-upperlip-volume-decr": 0.5, "chin/chin-height-decr": 0.4}),
    # --- house and town ---------------------------------------------------------------------------------
    "ferryman": dict(age=75, brow=brow("knit", 0.0045, 0.5, 0.4, 280), skin=(0.62, 0.41, 0.30), weather=1.0, details={
        "head/head-diamond": 0.5, "cheek/*-cheek-volume-decr": 1.0, "cheek/*-cheek-bones-incr": 0.7, "nose/nose-hump-incr": 0.9,
        "nose/nose-point-down": 0.7, "nose/nose-scale-depth-incr": 0.4, "chin/chin-prominent-incr": 0.6, "mouth/mouth-upperlip-volume-decr": 0.8,
        "eyes/*-eye-push1-in": 0.4, "eyes/*-eye-height2-decr": 0.5, "ears/*-ear-scale-incr": 0.5}),
    "mason": dict(age=46, brow=brow("heavy", 0.0044, 0.6, 0.55), skin=(0.62, 0.42, 0.31), weather=0.5, details={
        "head/head-square": 0.9, "head/head-scale-horiz-incr": 0.45, "nose/nose-width1-incr": 0.8, "nose/nose-width2-incr": 0.8,
        "nose/nose-greek-incr": 0.4, "nose/nose-scale-vert-decr": 0.35, "chin/chin-width-incr": 0.9, "chin/chin-cleft-incr": 0.5,
        "neck/neck-scale-horiz-incr": 0.7, "mouth/mouth-scale-horiz-incr": 0.35}),
    "clerk": dict(age=36, brow=brow("soft", 0.0026, 0.4, 0.3), skin=(0.84, 0.66, 0.55), details={
        "head/head-oval": 0.7, "head/head-scale-horiz-decr": 0.55, "nose/nose-scale-vert-incr": 0.7, "nose/nose-width1-decr": 0.7,
        "nose/nose-width2-decr": 0.5, "chin/chin-prominent-decr": 0.7, "chin/chin-width-decr": 0.6, "mouth/mouth-scale-horiz-decr": 0.5,
        "eyes/*-eye-trans-in": 0.4, "forehead/forehead-scale-vert-incr": 0.5}),
    "miller": dict(age=54, brow=brow("level", 0.0030, 0.35, 0.3), skin=(0.79, 0.56, 0.45), weather=0.3, details={
        "head/head-round": 0.8, "head/head-fat-incr": 0.8, "neck/neck-double-incr": 0.6, "nose/nose-volume-incr": 0.6,
        "nose/nose-point-width-incr": 0.9, "nose/nose-point-up": 0.4, "cheek/*-cheek-volume-incr": 0.6, "eyes/*-eye-scale-decr": 0.35,
        "mouth/mouth-scale-horiz-incr": 0.5, "ears/*-ear-wing-incr": 0.6}),
    "piers": dict(age=28, brow=brow("arched", 0.0028, 0.45, 0.35), iris=(0.18, 0.30, 0.22), skin=(0.80, 0.59, 0.47), details={
        "head/head-triangular": 0.6, "nose/nose-point-up": 0.6, "nose/nose-scale-depth-incr": 0.2, "chin/chin-prominent-incr": 0.7,
        "chin/chin-cleft-incr": 0.8, "chin/chin-width-decr": 0.3, "mouth/mouth-scale-horiz-incr": 0.8, "mouth/mouth-angles-up": 0.5,
        "eyes/*-eye-trans-out": 0.3}),
    "herald": dict(age=42, brow=brow("arched", 0.0030, 0.5, 0.4), skin=(0.76, 0.54, 0.43), weather=0.2, details={
        "head/head-invertedtriangular": 0.6, "head/head-scale-horiz-decr": 0.3, "nose/nose-scale-depth-incr": 0.6, "nose/nose-hump-incr": 0.5,
        "nose/nose-width1-decr": 0.4, "chin/chin-triangle": 0.6, "chin/chin-height-incr": 0.35, "cheek/*-cheek-volume-decr": 0.4,
        "mouth/mouth-scale-horiz-incr": 0.45}),
    "guard": dict(age=36, brow=brow("heavy", 0.0046, 0.65, 0.6), skin=(0.68, 0.47, 0.36), weather=0.45, scar=False, details={
        "head/head-rectangular": 0.6, "head/head-fat-incr": 0.25, "chin/chin-width-incr": 0.7, "chin/chin-bones-incr": 0.6,
        "nose/nose-width2-incr": 0.7, "nose/nose-hump-incr": 0.35, "nose/nose-septumangle-incr": 0.4, "eyebrows/eyebrows-trans-down": 0.6,
        "neck/neck-scale-horiz-incr": 0.6, "eyes/*-eye-scale-decr": 0.3}),
    "townsman_labourer": dict(age=23, brow=brow("level", 0.0038, 0.5, 0.45), skin=(0.66, 0.45, 0.34), weather=0.3, details={
        "head/head-round": 0.4, "head/head-square": 0.3, "nose/nose-point-up": 0.7, "nose/nose-scale-vert-decr": 0.5,
        "nose/nose-width2-incr": 0.4, "ears/*-ear-wing-incr": 0.9, "mouth/mouth-scale-horiz-incr": 0.6, "chin/chin-width-incr": 0.4}),
    "townsman_merchant": dict(age=58, brow=brow("sloping", 0.0034, 0.4, 0.35), skin=(0.78, 0.55, 0.45), weather=0.3, details={
        "head/head-fat-incr": 0.75, "head/head-oval": 0.4, "neck/neck-double-incr": 0.7, "nose/nose-scale-depth-incr": 0.4,
        "nose/nose-width3-incr": 0.6, "eyes/*-eye-scale-decr": 0.4, "eyes/*-eye-bag-incr": 0.6, "mouth/mouth-lowerlip-volume-incr": 0.6,
        "mouth/mouth-angles-down": 0.3}),
    "townswoman_matron": dict(age=58, brow=brow("soft", 0.0028, 0.35, 0.3), skin=(0.76, 0.54, 0.43), weather=0.4, details={
        "head/head-round": 0.75, "cheek/*-cheek-volume-incr": 0.7, "nose/nose-width1-incr": 0.5, "nose/nose-scale-vert-decr": 0.4,
        "eyes/*-eye-trans-out": 0.3, "mouth/mouth-scale-horiz-incr": 0.4, "neck/neck-double-incr": 0.5, "chin/chin-height-decr": 0.3}),
    "townswoman_young": dict(age=20, brow=brow("arched", 0.0020, 0.35, 0.2), iris=(0.19, 0.30, 0.24), skin=(0.85, 0.65, 0.52), freckles=0.5, details={
        "head/head-triangular": 0.8, "chin/chin-width-decr": 0.7, "nose/nose-scale-vert-decr": 0.6, "nose/nose-point-up": 0.55,
        "eyes/*-eye-scale-incr": 0.5, "eyes/*-eye-trans-in": 0.2, "mouth/mouth-scale-horiz-decr": 0.4, "mouth/mouth-upperlip-volume-incr": 0.4}),
    # --- the heir: his father's jaw and low brows, his mother's eyes, nose and mouth -------------------
    "hugh": dict(age=23, brow=brow("heavy", 0.0038, 0.5, 0.45, 260), iris=(0.20, 0.29, 0.36), skin=(0.78, 0.58, 0.46), stubble=0.55, details={
        "head/head-square": 0.35, "head/head-oval": 0.2, "chin/chin-width-incr": 0.45, "chin/chin-prominent-incr": 0.45,
        "chin/chin-cleft-incr": 0.6, "cheek/*-cheek-bones-incr": 0.5, "nose/nose-point-up": 0.55, "nose/nose-width1-decr": 0.3,
        "nose/nose-curve-concave": 0.35, "eyes/*-eye-scale-incr": 0.5, "eyes/*-eye-trans-out": 0.3, "eyebrows/eyebrows-trans-down": 0.5,
        "mouth/mouth-lowerlip-volume-incr": 0.45, "mouth/mouth-scale-horiz-incr": 0.3, "neck/neck-scale-horiz-incr": 0.3}),
    "hugh_child": dict(age=9, brow=brow("soft", 0.0026, 0.35, 0.3, 160), iris=(0.20, 0.29, 0.36), skin=(0.83, 0.63, 0.51), freckles=0.3, details={
        "head/head-round": 0.4, "nose/nose-point-up": 0.6, "nose/nose-width1-decr": 0.2, "eyes/*-eye-scale-incr": 0.45,
        "eyes/*-eye-trans-out": 0.3, "chin/chin-cleft-incr": 0.5, "mouth/mouth-lowerlip-volume-incr": 0.4, "cheek/*-cheek-volume-incr": 0.3}),
}
