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

PEOPLE = {"edric": EDRIC, "ysabel": YSABEL}
