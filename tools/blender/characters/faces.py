"""What makes each face its own: shape targets, brows, eyes, complexion, hair and how the years sit on them.

`details` replace the person's shape targets; `age` is the age the body is shaped at (the CC0 data ages faces gently, so
old people are shaped older than they are); `lines` is how deep the painted furrows go. Eyes stay small and lidded and the
bones adult: enlarging eyes or shrinking noses and chins makes dolls."""

def brow(shape="level", width=0.0050, dense=0.75, soft=0.45, count=230, tufts=24, length=0.0095):
    return dict(shape=shape, width=width, count=count, dense=dense, soft=soft, tufts=tufts, length=length)

CHILD = {
    "head/head-age-decr": 0.6, "head/head-round": 0.35, "cheek/*-cheek-volume-incr": 0.45, "cheek/*-cheek-bones-decr": 0.4, "chin/chin-bones-decr": 0.5,
    "chin/chin-prominent-decr": 0.15, "nose/nose-hump-decr": 0.4, "nose/nose-scale-vert-decr": 0.35, "nose/nose-volume-decr": 0.2, "eyes/*-eye-scale-incr": 0.15,
    "eyebrows/eyebrows-trans-backward": 0.3, "mouth/mouth-angles-up": 0.25, "neck/neck-scale-horiz-decr": 0.6, "neck/neck-scale-depth-decr": 0.5,
    "torso/measure-shoulder-dist-decr": 0.4,
}

FACE = {
    # --- the council ------------------------------------------------------------------------------------
    "maud": dict(age=76, lines=0.95, brow=brow("sloping", 0.0040, 0.55, 0.30, 170, 16, 0.008), iris=(0.24, 0.27, 0.28), skin=(0.70, 0.53, 0.44),
                 weather=0.25, gaunt=0.25, hair=(0.42, 0.38, 0.34), greying=0.75, details={
        "head/head-oval": 0.5, "head/head-scale-vert-incr": 0.35, "head/head-scale-horiz-decr": 0.25, "cheek/*-cheek-volume-decr": 0.7,
        "cheek/*-cheek-bones-incr": 0.7, "nose/nose-hump-incr": 0.35, "nose/nose-scale-vert-incr": 0.35, "nose/nose-point-down": 0.4,
        "nose/nose-width1-decr": 0.3, "mouth/mouth-upperlip-volume-decr": 0.5, "mouth/mouth-angles-down": 0.35, "eyes/*-eye-bag-incr": 0.55,
        "eyes/*-eye-height2-decr": 0.25, "chin/chin-prominent-incr": 0.35}),
    "agnes": dict(age=44, lines=0.38, brow=brow("arched", 0.0042, 0.60, 0.28, 210, 22, 0.008), iris=(0.13, 0.085, 0.045), skin=(0.695, 0.515, 0.415),
                  hair=(0.15, 0.10, 0.075), greying=0.06, details={
        "head/head-oval": 0.35, "head/head-diamond": 0.2, "cheek/*-cheek-bones-incr": 0.8, "cheek/*-cheek-volume-decr": 0.3, "chin/chin-width-decr": 0.35,
        "chin/chin-bones-decr": 0.3, "chin/chin-prominent-incr": 0.15, "nose/nose-hump-incr": 0.35, "nose/nose-scale-vert-incr": 0.3, "nose/nose-width1-decr": 0.4,
        "nose/nose-width2-decr": 0.2, "eyes/*-eye-height2-decr": 0.15, "eyes/*-eye-corner2-up": 0.3, "eyes/*-eye-scale-incr": 0.15,
        "eyebrows/eyebrows-trans-backward": 0.4, "eyebrows/eyebrows-trans-up": 0.2, "neck/neck-scale-horiz-decr": 0.6, "neck/neck-scale-depth-decr": 0.3,
        "mouth/mouth-upperlip-volume-incr": 0.15, "mouth/mouth-lowerlip-volume-incr": 0.4, "mouth/mouth-angles-down": 0.45, "mouth/mouth-scale-horiz-decr": 0.15}),
    "elinor": dict(age=30, lines=0.05, brow=brow("arched", 0.0038, 0.60, 0.42, 200, 20, 0.008), iris=(0.22, 0.28, 0.32), skin=(0.715, 0.545, 0.450),
                   hair=(0.34, 0.215, 0.130), wave=0.06, freckles=0.2, details={
        "head/head-oval": 0.6, "cheek/*-cheek-bones-incr": 0.55, "cheek/*-cheek-volume-decr": 0.15, "chin/chin-prominent-incr": 0.20,
        "chin/chin-width-decr": 0.25, "nose/nose-scale-vert-incr": 0.15, "nose/nose-width1-decr": 0.3, "nose/nose-width2-decr": 0.25,
        "eyes/*-eye-corner2-up": 0.25, "eyes/*-eye-scale-incr": 0.30, "mouth/mouth-scale-horiz-incr": 0.10, "mouth/mouth-lowerlip-volume-incr": 0.55,
        "mouth/mouth-upperlip-volume-incr": 0.45, "mouth/mouth-cupidsbow-incr": 0.4, "eyebrows/eyebrows-trans-forward": 0.1}),
    "beran": dict(age=50, lids=-0.10, lines=0.50, brow=brow("arched", 0.0058, 0.62, 0.28, 270, 28, 0.010), iris=(0.14, 0.09, 0.05), skin=(0.63, 0.445, 0.345),
                  weather=0.20, hair=(0.165, 0.110, 0.080), greying=0.05, wave=0.16, hair_length=0.115, thrift=0.62, sculpt=[((0, -0.040, -0.014), (0.007, 0.02, 0.011), (0, -0.0035, 0), "mid")], details={
        "head/head-square": 0.15, "head/head-scale-horiz-incr": 0.35, "head/head-fat-incr": 0.75, "cheek/*-cheek-volume-incr": 0.55, "neck/neck-double-incr": 0.4,
        "nose/nose-hump-incr": 0.8, "nose/nose-curve-convex": 0.65, "nose/nose-point-down": 0.6, "nose/nose-scale-depth-incr": 0.2, "nose/nose-scale-vert-incr": 0.2,
        "eyebrows/eyebrows-trans-down": 0.25, "eyebrows/eyebrows-trans-forward": 0.5, "eyes/*-eye-scale-decr": 0.2, "eyes/*-eye-bag-incr": 0.45,
        "eyes/*-eye-height2-decr": 0.25, "mouth/mouth-lowerlip-volume-incr": 0.6, "mouth/mouth-scale-horiz-decr": 0.15, "forehead/forehead-scale-vert-incr": 0.3}),
    "rolf": dict(age=60, lids=0.0, lines=0.75, brow=brow("knit", 0.0060, 0.80, 0.50, 280, 28, 0.010), iris=(0.24, 0.29, 0.32), skin=(0.62, 0.44, 0.35),
                 weather=0.60, scar=True, gaunt=0.3, hair=(0.24, 0.185, 0.145), greying=0.48, recede=0.6, hair_length=0.021, sculpt=[((0, -0.040, -0.017), (0.012, 0.02, 0.009), (0.0036, 0.0022, 0), "mid"), ((0, -0.047, -0.037), (0.012, 0.02, 0.010), (-0.0022, 0, 0), "mid")], details={
        "head/head-square": 0.9, "head/head-scale-vert-decr": 0.25, "chin/chin-width-incr": 0.85, "chin/chin-bones-incr": 1.0, "chin/chin-cleft-incr": 0.5,
        "nose/nose-scale-vert-decr": 0.35, "nose/nose-width1-incr": 0.35, "nose/nose-width2-incr": 0.7, "nose/nose-septumangle-incr": 0.3, "nose/nose-scale-depth-decr": 0.15,
        "eyes/*-eye-height2-decr": 0.45, "eyebrows/eyebrows-trans-down": 0.95, "eyebrows/eyebrows-trans-forward": 1.0, "cheek/*-cheek-volume-decr": 0.35,
        "cheek/*-cheek-bones-incr": 0.35, "mouth/mouth-trans-up": 0.55, "mouth/mouth-scale-vert-decr": 0.25, "mouth/mouth-angles-down": 0.4, "mouth/mouth-scale-horiz-incr": 0.3,
        "neck/neck-scale-horiz-incr": 0.5}),
    "sir_hugh": dict(age=68, lines=0.85, brow=brow("sloping", 0.0060, 0.70, 0.40, 280, 30, 0.012), iris=(0.26, 0.31, 0.35), skin=(0.635, 0.455, 0.365),
                     weather=0.55, hair=(0.30, 0.27, 0.245), greying=0.72, grey=(0.55, 0.535, 0.515), recede=0.6, wave=0.10, hair_length=0.140, gaunt=0.6, sculpt=[((0.066, 0.018, 0.028), (0.016, 0.022, 0.020), (-0.0055, 0.001, 0), "both"), ((0.052, 0.018, -0.052), (0.016, 0.022, 0.016), (-0.0035, 0.002, 0), "both")], details={
        "head/head-scale-vert-incr": 0.75, "head/head-scale-horiz-decr": 0.5, "head/head-rectangular": 0.25, "forehead/forehead-scale-vert-incr": 0.3,
        "nose/nose-scale-vert-incr": 0.75, "nose/nose-scale-depth-incr": 0.35, "nose/nose-width1-decr": 0.5, "nose/nose-width2-decr": 0.3, "nose/nose-width3-decr": 0.2,
        "nose/nose-hump-incr": 0.25, "cheek/*-cheek-bones-incr": 1.0, "cheek/*-cheek-volume-decr": 1.0, "eyes/*-eye-bag-incr": 0.5, "eyes/*-eye-corner2-down": 0.45,
        "eyebrows/eyebrows-trans-down": 0.3, "eyebrows/eyebrows-trans-forward": 0.8, "chin/chin-height-incr": 0.4, "mouth/mouth-scale-horiz-decr": 0.2}),
    "oren": dict(age=74, lines=0.75, brow=brow("sloping", 0.0052, 0.60, 0.30, 220, 24, 0.012), iris=(0.24, 0.24, 0.22), skin=(0.69, 0.495, 0.405),
                 weather=0.15, ruddy=0.9, hair=(0.44, 0.42, 0.40), greying=0.85, details={
        "head/head-round": 0.5, "head/head-fat-incr": 0.65, "head/head-scale-horiz-incr": 0.2, "neck/neck-double-incr": 0.6,
        "neck/neck-scale-horiz-incr": 0.3, "cheek/*-cheek-volume-incr": 0.5, "nose/nose-volume-incr": 0.55, "nose/nose-point-width-incr": 0.4,
        "nose/nose-width3-incr": 0.3, "eyes/*-eye-scale-decr": 0.25, "eyes/*-eye-bag-incr": 0.6, "mouth/mouth-upperlip-volume-decr": 0.35,
        "eyebrows/eyebrows-trans-forward": 0.4}),
    # --- house and town ---------------------------------------------------------------------------------
    "ferryman": dict(age=70, lines=0.95, brow=brow("knit", 0.0064, 0.75, 0.45, 280, 30, 0.012), iris=(0.22, 0.25, 0.25), skin=(0.565, 0.395, 0.305), weather=0.80,
                     gaunt=0.1, hair=(0.33, 0.29, 0.25), greying=0.62, grey=(0.55, 0.53, 0.50), sculpt=[((0.036, -0.02, 0.016), (0.022, 0.02, 0.010), (0, 0, -0.0028), "l"), ((0, -0.038, -0.016), (0.010, 0.02, 0.012), (0, 0.0030, 0), "mid")], details={
        "head/head-round": 0.45, "head/head-scale-horiz-incr": 0.55, "head/head-scale-vert-decr": 0.3, "cheek/*-cheek-bones-incr": 0.9, "cheek/*-cheek-volume-decr": 0.35,
        "nose/nose-scale-vert-decr": 0.4, "nose/nose-width1-incr": 0.7, "nose/nose-width2-incr": 1.0, "nose/nose-width3-incr": 0.9, "nose/nose-scale-depth-decr": 0.35,
        "nose/nose-point-width-incr": 0.8, "nose/nose-volume-incr": 0.5, "nose/nose-flaring-incr": 0.4, "eyes/l-eye-height2-decr": 0.95, "eyes/r-eye-height2-decr": 0.35,
        "eyes/l-eye-eyefold-down": 0.7, "eyes/*-eye-push1-in": 0.3, "eyebrows/eyebrows-trans-down": 0.5, "eyebrows/eyebrows-trans-forward": 0.7,
        "mouth/mouth-scale-horiz-incr": 0.5, "mouth/mouth-upperlip-volume-decr": 0.4, "ears/*-ear-scale-incr": 0.5, "ears/*-ear-wing-incr": 0.4}),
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
    "herald": dict(thrift=0.60, age=44, lines=0.35, brow=brow("arched", 0.0054, 0.80, 0.50, 250, 26), skin=(0.64, 0.455, 0.355), weather=0.2, hair=(0.14, 0.095, 0.070), wave=0.14, hair_length=0.105, details={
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
    "townsman_merchant": dict(age=60, thrift=0.44, lines=0.55, brow=brow("sloping", 0.0056, 0.70, 0.40, 240, 24), skin=(0.67, 0.485, 0.39), ruddy=0.8, weather=0.2, hair=(0.25, 0.19, 0.145), greying=0.30, details={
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
                  wave=0.20, hair_length=0.100, part=-0.022, lids=0.0, details={
        "chin/chin-prominent-incr": 0.45, "chin/chin-bones-incr": 0.45, "chin/chin-cleft-incr": 0.3, "head/head-oval": 0.2, "head/head-fat-decr": 0.4,
        "cheek/*-cheek-bones-incr": 0.75, "cheek/*-cheek-volume-decr": 0.65, "nose/nose-hump-incr": 0.45, "nose/nose-scale-vert-incr": 0.25, "nose/nose-width1-decr": 0.1,
        "eyebrows/eyebrows-trans-down": 0.35, "eyebrows/eyebrows-trans-forward": 0.8, "eyes/*-eye-height2-incr": 0.40, "eyes/*-eye-scale-incr": 0.12,
        "mouth/mouth-angles-down": 0.55, "mouth/mouth-lowerlip-volume-incr": 0.25, "neck/neck-scale-horiz-incr": 0.25}),
    "edric_old": dict(age=62, lines=0.70, brow=brow("heavy", 0.0062, 0.80, 0.50, 300, 30, 0.011), iris=(0.21, 0.17, 0.11), skin=(0.655, 0.475, 0.380), weather=0.25, hair=(0.24, 0.175, 0.13), greying=0.50, stubble=0.6,
                      recede=0.5, wave=0.18, hair_length=0.105, part=-0.022, lids=0.02, details={
        "chin/chin-prominent-incr": 0.45, "chin/chin-bones-incr": 0.45, "chin/chin-cleft-incr": 0.3, "head/head-oval": 0.2, "neck/neck-double-incr": 0.2,
        "cheek/*-cheek-bones-incr": 0.75, "cheek/*-cheek-volume-decr": 0.65, "nose/nose-hump-incr": 0.5, "nose/nose-scale-vert-incr": 0.35, "nose/nose-width1-decr": 0.1,
        "eyebrows/eyebrows-trans-down": 0.45, "eyebrows/eyebrows-trans-forward": 0.9, "eyes/*-eye-height2-incr": 0.25, "eyes/*-eye-bag-incr": 0.4,
        "mouth/mouth-angles-down": 0.6, "neck/neck-scale-horiz-incr": 0.25}),
    "ysabel": dict(age=31, lids=0.02, lines=0.05, brow=brow("arched", 0.0038, 0.65, 0.45, 210, 20, 0.008), iris=(0.24, 0.18, 0.10), skin=(0.715, 0.540, 0.445), hair=(0.25, 0.135, 0.080), freckles=0.35, wave=0.07, details={
        "head/head-oval": 0.5, "chin/chin-prominent-incr": 0.25, "chin/chin-bones-incr": 0.25, "cheek/*-cheek-bones-incr": 0.6,
        "cheek/*-cheek-volume-decr": 0.25, "nose/nose-width1-decr": 0.15, "nose/nose-hump-incr": 0.15, "nose/nose-scale-vert-incr": 0.15,
        "eyes/*-eye-scale-incr": 0.25, "eyes/*-eye-corner2-up": 0.2, "mouth/mouth-lowerlip-volume-incr": 0.50, "mouth/mouth-upperlip-volume-incr": 0.40, "mouth/mouth-cupidsbow-incr": 0.4,
        "eyebrows/eyebrows-trans-forward": 0.15}),
    # the heir: his father's jaw and brows, his mother's mouth and colouring
    "hugh": dict(age=26, lines=0.0, brow=brow("level", 0.0048, 0.75, 0.45, 250, 24, 0.0085), iris=(0.22, 0.27, 0.31), skin=(0.70, 0.52, 0.425), hair=(0.30, 0.185, 0.105), stubble=0.35, lids=0.0, details={
        "chin/chin-prominent-incr": 0.30, "chin/chin-width-decr": 0.30, "chin/chin-cleft-incr": 0.3, "head/head-oval": 0.65, "cheek/*-cheek-bones-incr": 0.35,
        "nose/nose-hump-incr": 0.15, "nose/nose-point-up": 0.25, "nose/nose-width1-decr": 0.35, "nose/nose-width2-decr": 0.25, "eyebrows/eyebrows-trans-down": 0.15,
        "eyebrows/eyebrows-trans-forward": 0.45, "eyes/*-eye-height2-incr": 0.45, "eyes/*-eye-scale-incr": 0.25, "eyes/*-eye-corner2-up": 0.2,
        "mouth/mouth-lowerlip-volume-incr": 0.50, "mouth/mouth-upperlip-volume-incr": 0.35, "mouth/mouth-cupidsbow-incr": 0.35, "mouth/mouth-angles-down": 0.45,
        "neck/neck-scale-horiz-incr": 0.1}),
    "hugh_child": dict(age=10, lines=0.0, brow=brow("level", 0.0040, 0.50, 0.32, 160, 14), iris=(0.22, 0.27, 0.31), skin=(0.72, 0.54, 0.44), hair=(0.33, 0.205, 0.115), hair_length=0.046, freckles=0.3, details={
        "nose/nose-point-up": 0.25, "chin/chin-prominent-incr": 0.2, "mouth/mouth-lowerlip-volume-incr": 0.25, "cheek/*-cheek-bones-incr": 0.2}),
    # --- more of the town
    "townsman_carter": dict(age=46, lines=0.45, brow=brow("heavy", 0.0060, 0.80, 0.50, 280, 28), iris=(0.17, 0.12, 0.07), skin=(0.60, 0.425, 0.325), weather=0.6, ruddy=0.8,
                        hair=(0.25, 0.155, 0.095), greying=0.05, details={
        "head/head-rectangular": 0.5, "head/head-scale-horiz-incr": 0.25, "nose/nose-hump-incr": 0.6, "nose/nose-width2-incr": 0.6, "nose/nose-volume-incr": 0.4,
        "nose/nose-scale-vert-incr": 0.3, "cheek/*-cheek-bones-incr": 0.6, "chin/chin-width-incr": 0.4, "eyes/*-eye-height2-decr": 0.35, "ears/*-ear-scale-incr": 0.3,
        "eyebrows/eyebrows-trans-down": 0.5, "eyebrows/eyebrows-trans-forward": 0.8, "neck/neck-scale-horiz-incr": 0.5}),
    "townsman_youth": dict(age=22, lines=-0.05, brow=brow("arched", 0.0048, 0.65, 0.42, 220, 22), iris=(0.21, 0.26, 0.24), skin=(0.685, 0.505, 0.405), freckles=0.3, ruddy=0.7,
                       hair=(0.32, 0.20, 0.115), wave=0.24, hair_length=0.092, stubble=0.18, details={
        "head/head-oval": 0.7, "head/head-scale-horiz-decr": 0.35, "nose/nose-scale-vert-incr": 0.3, "nose/nose-width1-decr": 0.3, "nose/nose-point-up": 0.2,
        "chin/chin-prominent-decr": 0.15, "chin/chin-width-decr": 0.2, "cheek/*-cheek-volume-decr": 0.35, "mouth/mouth-upperlip-volume-incr": 0.3,
        "mouth/mouth-lowerlip-volume-incr": 0.35, "ears/*-ear-wing-incr": 0.5, "eyebrows/eyebrows-trans-forward": 0.3}),
    "townswoman_goodwife": dict(age=42, lines=0.25, brow=brow("level", 0.0044, 0.60, 0.38, 200, 20), iris=(0.18, 0.13, 0.08), skin=(0.675, 0.495, 0.395), weather=0.15, ruddy=0.7,
                            hair=(0.27, 0.165, 0.10), details={
        "head/head-square": 0.25, "head/head-scale-vert-incr": 0.25, "cheek/*-cheek-bones-incr": 0.5, "nose/nose-hump-incr": 0.4, "nose/nose-scale-vert-incr": 0.25,
        "nose/nose-width2-incr": 0.2, "chin/chin-prominent-incr": 0.35, "chin/chin-bones-incr": 0.3, "mouth/mouth-scale-horiz-incr": 0.2, "eyes/*-eye-corner2-down": 0.3}),
    # --- children: a big brow over a small face, round cheeks, a short soft nose, no bone showing -----------------
    "child_boy": dict(age=6.0, lines=-0.38, lids=0.0, brow=brow("level", 0.0034, 0.42, 0.30, 150, 12, 0.007), iris=(0.20, 0.15, 0.09), skin=(0.715, 0.535, 0.430), ruddy=0.9,
                  hair=(0.36, 0.23, 0.13), hair_length=0.040, freckles=0.55, details={**CHILD, "ears/*-ear-wing-incr": 0.7, "nose/nose-point-up": 0.35, "mouth/mouth-scale-horiz-incr": 0.2}),
    "child_girl": dict(age=6.0, lines=-0.38, lids=0.0, brow=brow("arched", 0.0030, 0.40, 0.30, 140, 12, 0.006), iris=(0.22, 0.27, 0.29), skin=(0.735, 0.560, 0.460), ruddy=0.9,
                   hair=(0.40, 0.245, 0.140), wave=0.05, freckles=0.25, details={**CHILD, "nose/nose-point-up": 0.25, "mouth/mouth-lowerlip-volume-incr": 0.2}),
}
