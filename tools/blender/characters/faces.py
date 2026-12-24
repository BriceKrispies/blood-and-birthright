"""What makes each face its own: shape targets, brows, eyes, complexion, hair and how the years sit on them.

`details` replace the person's shape targets; `age` is the age the body is shaped at (the CC0 data ages faces gently, so
old people are shaped older than they are); `lines` is how deep the painted furrows go. Eyes stay small and lidded and the
bones adult: enlarging eyes or shrinking noses and chins makes dolls."""

def brow(shape="level", width=0.0050, dense=0.75, soft=0.45, count=230, tufts=24, length=0.0095):
    return dict(shape=shape, width=width, count=count, dense=dense, soft=soft, tufts=tufts, length=length)

FACE = {
    # --- the council ------------------------------------------------------------------------------------
    "maud": dict(age=76, lines=0.95, brow=brow("sloping", 0.0040, 0.55, 0.30, 170, 16, 0.008), iris=(0.24, 0.27, 0.28), skin=(0.70, 0.53, 0.44),
                 weather=0.25, gaunt=0.25, hair=(0.42, 0.38, 0.34), greying=0.75, details={
        "head/head-oval": 0.5, "head/head-scale-vert-incr": 0.35, "head/head-scale-horiz-decr": 0.25, "cheek/*-cheek-volume-decr": 0.7,
        "cheek/*-cheek-bones-incr": 0.7, "nose/nose-hump-incr": 0.35, "nose/nose-scale-vert-incr": 0.35, "nose/nose-point-down": 0.4,
        "nose/nose-width1-decr": 0.3, "mouth/mouth-upperlip-volume-decr": 0.5, "mouth/mouth-angles-down": 0.35, "eyes/*-eye-bag-incr": 0.55,
        "eyes/*-eye-height2-decr": 0.25, "chin/chin-prominent-incr": 0.35}),
    "agnes": dict(age=42, lines=0.35, brow=brow("arched", 0.0050, 0.85, 0.55, 240, 24), iris=(0.13, 0.085, 0.045), skin=(0.66, 0.48, 0.375),
                  hair=(0.13, 0.09, 0.065), details={
        "head/head-diamond": 0.4, "head/head-fat-decr": 0.3, "cheek/*-cheek-bones-incr": 0.8, "cheek/*-cheek-volume-decr": 0.5,
        "nose/nose-hump-incr": 0.6, "nose/nose-scale-vert-incr": 0.5, "nose/nose-width1-decr": 0.3, "nose/nose-scale-depth-incr": 0.25,
        "eyes/*-eye-height2-decr": 0.35, "eyes/*-eye-corner2-up": 0.3, "chin/chin-prominent-incr": 0.5, "chin/chin-height-incr": 0.25,
        "chin/chin-bones-incr": 0.35, "mouth/mouth-upperlip-volume-decr": 0.2, "mouth/mouth-lowerlip-volume-incr": 0.15}),
    "elinor": dict(age=30, lines=0.05, brow=brow("arched", 0.0038, 0.60, 0.42, 200, 20, 0.008), iris=(0.22, 0.28, 0.32), skin=(0.715, 0.545, 0.450),
                   hair=(0.34, 0.215, 0.130), wave=0.06, freckles=0.2, details={
        "head/head-oval": 0.6, "cheek/*-cheek-bones-incr": 0.55, "cheek/*-cheek-volume-decr": 0.15, "chin/chin-prominent-incr": 0.20,
        "chin/chin-width-decr": 0.25, "nose/nose-scale-vert-incr": 0.15, "nose/nose-width1-decr": 0.3, "nose/nose-width2-decr": 0.25,
        "eyes/*-eye-corner2-up": 0.25, "eyes/*-eye-scale-incr": 0.30, "mouth/mouth-scale-horiz-incr": 0.10, "mouth/mouth-lowerlip-volume-incr": 0.55,
        "mouth/mouth-upperlip-volume-incr": 0.45, "mouth/mouth-cupidsbow-incr": 0.4, "eyebrows/eyebrows-trans-forward": 0.1}),
    "beran": dict(age=50, lines=0.50, brow=brow("heavy", 0.0068, 0.95, 0.65, 340, 34, 0.011), iris=(0.14, 0.09, 0.05), skin=(0.63, 0.445, 0.345),
                  weather=0.20, hair=(0.165, 0.110, 0.080), greying=0.05, wave=0.16, hair_length=0.115, details={
        "head/head-square": 0.45, "head/head-scale-horiz-incr": 0.25, "head/head-fat-incr": 0.2, "nose/nose-hump-incr": 0.55,
        "nose/nose-width1-incr": 0.3, "nose/nose-width2-incr": 0.3, "nose/nose-volume-incr": 0.3, "eyebrows/eyebrows-trans-down": 0.55,
        "eyebrows/eyebrows-trans-forward": 0.8, "cheek/*-cheek-bones-incr": 0.3, "mouth/mouth-lowerlip-volume-incr": 0.3}),
    "rolf": dict(age=60, lines=0.75, brow=brow("knit", 0.0060, 0.80, 0.50, 280, 28, 0.010), iris=(0.24, 0.29, 0.32), skin=(0.62, 0.44, 0.35),
                 weather=0.60, scar=True, gaunt=0.3, hair=(0.24, 0.185, 0.145), greying=0.48, recede=0.8, hair_length=0.030, details={
        "head/head-rectangular": 0.65, "chin/chin-width-incr": 0.55, "chin/chin-height-incr": 0.3, "chin/chin-bones-incr": 0.6,
        "nose/nose-hump-incr": 0.6, "nose/nose-scale-vert-incr": 0.25, "cheek/*-cheek-volume-decr": 0.7, "cheek/*-cheek-bones-incr": 0.5,
        "eyes/*-eye-push1-in": 0.3, "eyes/*-eye-height2-decr": 0.35, "eyebrows/eyebrows-trans-down": 0.7, "eyebrows/eyebrows-trans-forward": 0.8,
        "mouth/mouth-scale-vert-decr": 0.35, "mouth/mouth-angles-down": 0.35}),
    "sir_hugh": dict(age=68, lines=0.85, brow=brow("heavy", 0.0066, 0.75, 0.45, 300, 32, 0.012), iris=(0.26, 0.31, 0.35), skin=(0.635, 0.455, 0.365),
                     weather=0.55, hair=(0.30, 0.27, 0.245), greying=0.72, grey=(0.55, 0.535, 0.515), recede=0.6, wave=0.14, hair_length=0.135, details={
        "head/head-scale-vert-incr": 0.35, "head/head-oval": 0.2, "nose/nose-scale-depth-incr": 0.35, "nose/nose-scale-vert-incr": 0.35,
        "nose/nose-hump-incr": 0.5, "nose/nose-width2-incr": 0.2, "cheek/*-cheek-bones-incr": 0.7, "cheek/*-cheek-volume-decr": 0.5,
        "eyes/*-eye-bag-incr": 0.4, "eyes/*-eye-corner2-down": 0.25, "eyebrows/eyebrows-trans-down": 0.5, "eyebrows/eyebrows-trans-forward": 0.8}),
    "oren": dict(age=74, lines=0.75, brow=brow("sloping", 0.0052, 0.60, 0.30, 220, 24, 0.012), iris=(0.24, 0.24, 0.22), skin=(0.69, 0.495, 0.405),
                 weather=0.15, ruddy=0.9, hair=(0.44, 0.42, 0.40), greying=0.85, details={
        "head/head-round": 0.5, "head/head-fat-incr": 0.65, "head/head-scale-horiz-incr": 0.2, "neck/neck-double-incr": 0.6,
        "neck/neck-scale-horiz-incr": 0.3, "cheek/*-cheek-volume-incr": 0.5, "nose/nose-volume-incr": 0.55, "nose/nose-point-width-incr": 0.4,
        "nose/nose-width3-incr": 0.3, "eyes/*-eye-scale-decr": 0.25, "eyes/*-eye-bag-incr": 0.6, "mouth/mouth-upperlip-volume-decr": 0.35,
        "eyebrows/eyebrows-trans-forward": 0.4}),
    # --- house and town ---------------------------------------------------------------------------------
    "ferryman": dict(age=70, lines=0.95, brow=brow("knit", 0.0064, 0.75, 0.45, 280, 30, 0.012), iris=(0.22, 0.25, 0.25), skin=(0.565, 0.395, 0.305), weather=0.80,
                     gaunt=0.4, hair=(0.33, 0.29, 0.25), greying=0.62, grey=(0.55, 0.53, 0.50), details={
        "head/head-diamond": 0.3, "cheek/*-cheek-volume-decr": 0.85, "cheek/*-cheek-bones-incr": 0.65, "nose/nose-hump-incr": 0.6,
        "nose/nose-point-down": 0.35, "nose/nose-scale-depth-incr": 0.25, "chin/chin-prominent-incr": 0.4, "mouth/mouth-upperlip-volume-decr": 0.4,
        "eyes/*-eye-push1-in": 0.3, "eyes/*-eye-height2-decr": 0.35, "ears/*-ear-scale-incr": 0.3, "eyebrows/eyebrows-trans-forward": 0.7}),
    "mason": dict(age=48, lines=0.45, brow=brow("heavy", 0.0062, 0.85, 0.55, 300, 30), skin=(0.60, 0.42, 0.325), weather=0.45, hair=(0.21, 0.135, 0.085), greying=0.08, details={
        "head/head-square": 0.7, "head/head-scale-horiz-incr": 0.3, "nose/nose-width1-incr": 0.5, "nose/nose-width2-incr": 0.5,
        "nose/nose-greek-incr": 0.3, "chin/chin-width-incr": 0.6, "neck/neck-scale-horiz-incr": 0.6, "mouth/mouth-scale-horiz-incr": 0.25,
        "eyebrows/eyebrows-trans-forward": 0.6}),
    "clerk": dict(age=38, lines=0.20, brow=brow("level", 0.0046, 0.65, 0.40, 210, 22), skin=(0.70, 0.53, 0.43), hair=(0.26, 0.17, 0.105), hair_length=0.034, stubble=0.35, details={
        "head/head-oval": 0.6, "head/head-scale-horiz-decr": 0.4, "nose/nose-scale-vert-incr": 0.5, "nose/nose-width1-decr": 0.4,
        "chin/chin-prominent-decr": 0.35, "chin/chin-width-decr": 0.3, "cheek/*-cheek-volume-decr": 0.4, "eyebrows/eyebrows-trans-forward": 0.3}),
    "miller": dict(age=54, lines=0.45, brow=brow("level", 0.0050, 0.60, 0.40, 230, 24), skin=(0.68, 0.485, 0.39), ruddy=1.0, weather=0.2, hair=(0.34, 0.25, 0.165), greying=0.2, details={
        "head/head-round": 0.6, "head/head-fat-incr": 0.7, "neck/neck-double-incr": 0.5, "nose/nose-volume-incr": 0.45,
        "nose/nose-point-width-incr": 0.5, "cheek/*-cheek-volume-incr": 0.45, "eyes/*-eye-scale-decr": 0.2, "mouth/mouth-scale-horiz-incr": 0.35,
        "ears/*-ear-wing-incr": 0.4, "eyebrows/eyebrows-trans-forward": 0.4}),
    "piers": dict(age=31, lines=0.05, brow=brow("arched", 0.0050, 0.75, 0.45, 230, 24), iris=(0.20, 0.29, 0.21), skin=(0.665, 0.485, 0.385), hair=(0.32, 0.185, 0.095),
                  wave=0.20, hair_length=0.105, stubble=0.45, details={
        "head/head-triangular": 0.25, "chin/chin-prominent-incr": 0.5, "chin/chin-cleft-incr": 0.5, "chin/chin-bones-incr": 0.3,
        "cheek/*-cheek-bones-incr": 0.55, "cheek/*-cheek-volume-decr": 0.35, "mouth/mouth-scale-horiz-incr": 0.5, "mouth/mouth-angles-up": 0.25,
        "nose/nose-scale-depth-incr": 0.15, "nose/nose-width1-decr": 0.2, "eyebrows/eyebrows-trans-forward": 0.5}),
    "herald": dict(age=44, lines=0.35, brow=brow("arched", 0.0054, 0.80, 0.50, 250, 26), skin=(0.64, 0.455, 0.355), weather=0.2, hair=(0.14, 0.095, 0.070), wave=0.14, hair_length=0.105, details={
        "head/head-invertedtriangular": 0.35, "nose/nose-scale-depth-incr": 0.4, "nose/nose-hump-incr": 0.4, "nose/nose-width1-decr": 0.2,
        "chin/chin-height-incr": 0.25, "cheek/*-cheek-volume-decr": 0.4, "cheek/*-cheek-bones-incr": 0.4, "mouth/mouth-scale-horiz-incr": 0.25,
        "eyebrows/eyebrows-trans-forward": 0.6}),
    "guard": dict(age=38, lines=0.25, brow=brow("heavy", 0.0062, 0.85, 0.55, 290, 28), skin=(0.61, 0.43, 0.335), weather=0.35, hair=(0.13, 0.09, 0.065), stubble=0.95, details={
        "head/head-rectangular": 0.5, "chin/chin-width-incr": 0.5, "chin/chin-bones-incr": 0.6, "nose/nose-width2-incr": 0.4,
        "nose/nose-hump-incr": 0.35, "nose/nose-septumangle-incr": 0.3, "eyebrows/eyebrows-trans-down": 0.5, "eyebrows/eyebrows-trans-forward": 0.7,
        "neck/neck-scale-horiz-incr": 0.5}),
    "townsman_labourer": dict(age=29, lines=0.05, brow=brow("level", 0.0054, 0.75, 0.45, 240, 24), skin=(0.60, 0.42, 0.32), weather=0.3, hair=(0.30, 0.18, 0.095), stubble=0.75, details={
        "head/head-square": 0.3, "nose/nose-point-up": 0.25, "nose/nose-width2-incr": 0.35, "ears/*-ear-wing-incr": 0.6,
        "mouth/mouth-scale-horiz-incr": 0.45, "chin/chin-width-incr": 0.35, "cheek/*-cheek-bones-incr": 0.35, "eyebrows/eyebrows-trans-forward": 0.5}),
    "townsman_merchant": dict(age=60, lines=0.55, brow=brow("sloping", 0.0056, 0.70, 0.40, 240, 24), skin=(0.67, 0.485, 0.39), ruddy=0.8, weather=0.2, hair=(0.25, 0.19, 0.145), greying=0.30, details={
        "head/head-fat-incr": 0.55, "neck/neck-double-incr": 0.5, "nose/nose-scale-depth-incr": 0.3, "nose/nose-width3-incr": 0.4,
        "eyes/*-eye-scale-decr": 0.2, "eyes/*-eye-bag-incr": 0.5, "mouth/mouth-lowerlip-volume-incr": 0.4, "eyebrows/eyebrows-trans-forward": 0.5}),
    "townswoman_matron": dict(age=58, lines=0.55, brow=brow("level", 0.0046, 0.60, 0.35, 200, 20), skin=(0.665, 0.485, 0.385), weather=0.3, ruddy=0.8, hair=(0.24, 0.17, 0.12), greying=0.2, details={
        "head/head-round": 0.45, "cheek/*-cheek-volume-incr": 0.35, "cheek/*-cheek-bones-incr": 0.3, "nose/nose-width1-incr": 0.3,
        "mouth/mouth-scale-horiz-incr": 0.3, "neck/neck-double-incr": 0.35, "chin/chin-bones-incr": 0.2}),
    "townswoman_young": dict(age=25, lines=0.0, brow=brow("arched", 0.0044, 0.65, 0.40, 200, 20), iris=(0.21, 0.29, 0.23), skin=(0.70, 0.52, 0.415), freckles=0.55, hair=(0.40, 0.25, 0.125), details={
        "head/head-triangular": 0.3, "head/head-oval": 0.3, "cheek/*-cheek-bones-incr": 0.5, "chin/chin-prominent-incr": 0.2,
        "nose/nose-width1-decr": 0.1, "mouth/mouth-scale-horiz-incr": 0.25, "mouth/mouth-lowerlip-volume-incr": 0.3}),
    # --- the leads -------------------------------------------------------------------------------------
    "edric": dict(age=33, lines=0.12, brow=brow("heavy", 0.0056, 0.85, 0.55, 300, 30), iris=(0.21, 0.17, 0.11), skin=(0.665, 0.480, 0.380), hair=(0.185, 0.120, 0.080), stubble=0.75,
                  wave=0.20, hair_length=0.100, part=-0.022, details={
        "chin/chin-prominent-incr": 0.4, "chin/chin-bones-incr": 0.35, "head/head-oval": 0.25, "head/head-fat-decr": 0.3,
        "cheek/*-cheek-bones-incr": 0.55, "cheek/*-cheek-volume-decr": 0.4, "nose/nose-hump-incr": 0.25, "nose/nose-width1-decr": 0.15,
        "eyebrows/eyebrows-trans-down": 0.5, "eyebrows/eyebrows-trans-forward": 0.7, "neck/neck-scale-horiz-incr": 0.2}),
    "edric_old": dict(age=62, lines=0.70, brow=brow("heavy", 0.0062, 0.80, 0.50, 300, 30, 0.011), iris=(0.21, 0.17, 0.11), skin=(0.655, 0.475, 0.380), weather=0.25, hair=(0.24, 0.175, 0.13), greying=0.50, stubble=0.6,
                      recede=0.5, wave=0.18, hair_length=0.105, part=-0.022, details={
        "chin/chin-prominent-incr": 0.4, "chin/chin-bones-incr": 0.35, "head/head-oval": 0.25, "cheek/*-cheek-bones-incr": 0.6,
        "cheek/*-cheek-volume-decr": 0.55, "nose/nose-hump-incr": 0.3, "nose/nose-width1-decr": 0.15, "eyes/*-eye-bag-incr": 0.35,
        "eyebrows/eyebrows-trans-down": 0.55, "eyebrows/eyebrows-trans-forward": 0.8, "neck/neck-scale-horiz-incr": 0.2}),
    "ysabel": dict(age=31, lines=0.05, brow=brow("arched", 0.0038, 0.65, 0.45, 210, 20, 0.008), iris=(0.24, 0.18, 0.10), skin=(0.715, 0.540, 0.445), hair=(0.25, 0.135, 0.080), freckles=0.35, wave=0.07, details={
        "head/head-oval": 0.5, "chin/chin-prominent-incr": 0.25, "chin/chin-bones-incr": 0.25, "cheek/*-cheek-bones-incr": 0.6,
        "cheek/*-cheek-volume-decr": 0.25, "nose/nose-width1-decr": 0.15, "nose/nose-hump-incr": 0.15, "nose/nose-scale-vert-incr": 0.15,
        "eyes/*-eye-scale-incr": 0.25, "eyes/*-eye-corner2-up": 0.2, "mouth/mouth-lowerlip-volume-incr": 0.50, "mouth/mouth-upperlip-volume-incr": 0.40, "mouth/mouth-cupidsbow-incr": 0.4,
        "eyebrows/eyebrows-trans-forward": 0.15}),
    # the heir: his father's jaw and brows, his mother's mouth and colouring
    "hugh": dict(age=26, lines=0.0, brow=brow("heavy", 0.0054, 0.80, 0.50, 270, 28), iris=(0.22, 0.27, 0.31), skin=(0.68, 0.50, 0.40), hair=(0.30, 0.185, 0.105), stubble=0.6, details={
        "chin/chin-prominent-incr": 0.45, "chin/chin-bones-incr": 0.35, "head/head-oval": 0.3, "cheek/*-cheek-bones-incr": 0.55,
        "cheek/*-cheek-volume-decr": 0.25, "nose/nose-hump-incr": 0.15, "nose/nose-scale-vert-incr": 0.15, "eyebrows/eyebrows-trans-down": 0.45,
        "eyebrows/eyebrows-trans-forward": 0.6, "mouth/mouth-lowerlip-volume-incr": 0.3, "mouth/mouth-scale-horiz-incr": 0.25, "neck/neck-scale-horiz-incr": 0.25}),
    "hugh_child": dict(age=10, lines=0.0, brow=brow("level", 0.0040, 0.50, 0.32, 160, 14), iris=(0.22, 0.27, 0.31), skin=(0.72, 0.54, 0.44), hair=(0.33, 0.205, 0.115), hair_length=0.046, freckles=0.3, details={
        "nose/nose-point-up": 0.25, "chin/chin-prominent-incr": 0.2, "mouth/mouth-lowerlip-volume-incr": 0.25, "cheek/*-cheek-bones-incr": 0.2}),
}
