"""The clips. Feet are placed by inverse kinematics against a floor that moves at exactly the stated stride."""
import numpy as np
from mathutils import Vector
import rig
from rig import X, Y, Z, rot, frame

TAU = 2 * np.pi
FINGERS = ("index", "middle", "ring", "little")

def ss(a, b, x):
    t = min(1.0, max(0.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)

class Actor:
    """Measurements of one skeleton, and the pose pieces the clips are built from."""
    def __init__(self, sk, end="near"):
        """end: which end of the letter this person holds (near the prop's origin, or the far one)."""
        self.sk = sk
        self.end = end
        self.style, self.loose, self.belly = None, False, -0.19
        self.sword = False      # one hangs at the left hip
        self.legs_under = False      # a robe with shins beneath it must stay outside them
        h = sk.head
        self.ankle = {s: h[f"foot_{s}"].copy() for s in "lr"}
        self.hip = h["thigh_l"].z
        self.palm, self.along, self.across = {}, {}, {}
        for s, sign in (("l", 1), ("r", -1)):
            along = (h[f"middle1_{s}"] - h[f"hand_{s}"]).normalized()
            across = (h[f"little1_{s}"] - h[f"index1_{s}"]).normalized()
            n = along.cross(across).normalized()
            if n.x * sign > 0:
                n = -n
            self.along[s], self.across[s], self.palm[s] = along, across, n
        self.grip = {s: self.solve_pinch(s) for s in "lr"}

    # --- hands
    def curl_axis(self, s, f):
        a, b = self.sk.head[f"{f}1_{s}"], self.sk.head[f"{f}3_{s}"]
        return (b - a).normalized().cross(self.palm[s]).normalized()

    def fingers(self, pose, s, curls, thumb=(0, 3, 4), spread=0.0):
        """curls: degrees per finger joint, one triple per finger (index..little)."""
        for i, (f, c) in enumerate(zip(FINGERS, curls)):
            if spread:      # fanned from the knuckle, the first finger toward the thumb and the little one away
                pose.turn(f"{f}1_{s}", self.along[s].cross(-self.across[s]).normalized(), spread * (1.5 - i))
            ax = self.curl_axis(s, f)
            for k in range(3):
                pose.turn(f"{f}{k+1}_{s}", ax, c[k])
        a, b = self.sk.head[f"thumb1_{s}"], self.sk.head[f"thumb3_{s}"]
        d = (b - a).normalized()
        toward = (self.palm[s] + self.across[s] * 0.8).normalized()
        ax = d.cross(toward).normalized()
        for k in range(3):
            pose.turn(f"thumb{k+1}_{s}", ax, thumb[k])

    def pinch(self, pose, s, g, opening=0.0):
        """Thumb and forefinger meet on a thin flat thing; the other fingers curl behind it."""
        grip = self.grip[s]
        def mix(rest, to):
            return [rest[k] * (1 - g) + to[k] * g - opening * 14 for k in range(3)]
        curls = [mix(rest, to) for rest, to in zip(((-4, 2, 2), (0, 6, 3), (4, 9, 4), (7, 10, 5)), self.grip_curls(grip["x"]))]
        self.fingers(pose, s, curls, thumb=tuple(mix((27, 8, 10), grip["thumb"])))

    def solve_pinch(self, s):
        """A grip on the letter: thumb pad on one face, finger pads and every other finger on the far side.

        Searches joint angles within human limits and the direction the sheet leaves the hand, against the
        sheet's real size, so that no part of the hand passes through it."""
        rng = np.random.RandomState(1)
        guess = np.array([22.0, 28, 14, 10, 12, 10, 55, 80, 50])
        lo = np.array([0.0, 0, 0, -10, 0, 0, 30, 45, 25])
        hi = np.array([60.0, 75, 45, 40, 45, 55, 85, 100, 70])
        step = np.array([14.0, 14, 10, 10, 10, 10, 12, 12, 10])
        sk = self.sk
        parts = [("thumb", k) for k in (2, 3)] + [(f, k) for f in FINGERS for k in (1, 2, 3)]
        angles = np.radians(np.arange(-110, 111, 5.0))

        def evaluate(x):
            p = rig.Pose(sk)
            self.fingers(p, s, self.grip_curls(x), thumb=tuple(x[3:6]))
            pts, side, need = [], [], []
            for f, k in parts:
                n = f"{f}{k}_{s}"
                for t in (0.15, 0.55, 0.9 if k == 3 else 1.0):
                    pts.append(p.point(n, sk.head[n].lerp(sk.tail[n], t))[:])
                    side.append(1.0 if f == "thumb" else -1.0)
                    need.append(0.0088 if f == "thumb" else (0.0055 if k == 3 else 0.0095))
            for f in FINGERS:
                for t in (0.45, 0.75):
                    pts.append(sk.head[f"hand_{s}"].lerp(sk.head[f"{f}1_{s}"], t)[:])
                    side.append(-1.0)
                    need.append(0.015)
            i_, t_ = (p.point(f"{n}3_{s}", sk.head[f"{n}3_{s}"].lerp(sk.tail[f"{n}3_{s}"], 0.6)) for n in ("index", "thumb"))
            mid, gap = (i_ + t_) / 2, (i_ - t_).length
            N = (t_ - i_).normalized()
            d0 = self.along[s] - N * self.along[s].dot(N)
            d0.normalize()
            N_ = np.array(N[:])
            E = np.cos(angles)[:, None] * np.array(d0[:]) + np.sin(angles)[:, None] * np.array(N.cross(d0)[:])
            X = -E if self.end == "near" else E
            Yv = np.cross(N_, X)
            rel = np.array(pts) - np.array(mid[:])
            along = rel @ E.T                      # points x angles
            up = rel @ Yv.T
            h = (rel @ N_)[:, None]
            side = np.array(side)[:, None]
            inside = (along > -0.014) & (along < 0.154) & (up > -0.084) & (up < 0.024)
            bad = np.where(inside, np.maximum(0, np.array(need)[:, None] - side * h), 0).sum(0)
            cost = bad * 25 + np.abs(angles) * 0.0012
            k = int(np.argmin(cost))
            score = abs(gap - 0.0150) * 14 + cost[k] + 0.00002 * np.abs(x - guess).mean()
            return score, dict(index=tuple(x[:3]), thumb=tuple(x[3:6]), x=x.copy(), gap=gap, at=mid, axis=N,
                               ext=Vector(E[k]), bad=float(bad[k]))

        best, found = 1e9, None
        for it in range(900):
            x = np.clip(guess + rng.randn(9) * step, lo, hi) if it else guess
            score, g = evaluate(x)
            if score < best:
                best, found, guess = score, g, x.copy()
            if it % 180 == 179:
                step = step * 0.6
        return found

    # --- round things: a staff, a rolled paper
    def solve_wrap(self, s, radius):
        """Curl every finger until it rests on a rod of this radius lying across the palm."""
        sk = self.sk
        knuckles = (sk.head[f"index1_{s}"] + sk.head[f"little1_{s}"]) / 2
        centre = knuckles + self.palm[s] * (radius + 0.012) - self.along[s] * 0.014
        axis = self.across[s].copy()
        want = radius + 0.008
        def away(p):
            d = p - centre
            return (d - axis * d.dot(axis)).length
        curls, thumb = [], [0.0, 0.0, 0.0]
        for i, f in enumerate(FINGERS):
            c = [0.0, 0.0, 0.0]
            for k, top in enumerate((90, 100, 70)):
                best = None
                for ang in range(0, top + 1, 3):
                    c[k] = float(ang)
                    pose = rig.Pose(sk)
                    self.fingers(pose, s, [tuple(c) if g == f else (0, 0, 0) for g in FINGERS], thumb=(0, 0, 0))
                    n = f"{f}{k+1}_{s}"
                    d = min(away(pose.point(n, sk.head[n].lerp(sk.tail[n], t))) for t in (0.6, 1.0))
                    cost = abs(d - want) + (max(0, want - 0.003 - d) * 20)
                    if best is None or cost < best[0]:
                        best = (cost, float(ang))
                c[k] = best[1]
            curls.append(tuple(c))
        rng = np.random.RandomState(2)
        best = None
        for it in range(500):
            x = np.clip(rng.rand(3) * (50, 50, 60), 0, (45, 50, 60))
            pose = rig.Pose(sk)
            self.fingers(pose, s, curls, thumb=tuple(x))
            tip = away(pose.point(f"thumb3_{s}", sk.head[f"thumb3_{s}"].lerp(sk.tail[f"thumb3_{s}"], 0.8)))
            mid = away(pose.point(f"thumb2_{s}", sk.tail[f"thumb2_{s}"]))
            cost = abs(tip - want - 0.004) + max(0, want - mid) * 10
            if best is None or cost < best[0]:
                best = (cost, tuple(x))
        return dict(curls=curls, thumb=best[1], centre=centre, axis=axis, radius=radius)

    def wrap(self, pose, s, grip):
        self.fingers(pose, s, grip["curls"], thumb=grip["thumb"])

    def carry(self, pose, s, grip, wrist, axis, palm):
        """Put the wrist at `wrist` with the held rod's axis along `axis` and the palm turned toward `palm`."""
        g = (frame(axis, palm) @ frame(grip["axis"], self.palm[s]).transposed()).to_quaternion()
        self.reach(pose, s, wrist, g @ self.along[s], g @ self.palm[s], elbow=(0, 0.5, -0.8))
        self.wrap(pose, s, grip)

    def grip_curls(self, x):
        m = tuple(x[6:9])
        return [tuple(x[:3]), m, (m[0] + 8, m[1] + 5, m[2] + 5), (m[0] + 13, m[1] + 5, m[2] + 5)]

    def socket(self, s):
        """(position, x, y, z) of the hand socket in the rest pose: the prop's own axes, seal toward the thumb."""
        g = self.grip[s]
        x = -g["ext"] if self.end == "near" else g["ext"]
        at = g["at"] if self.end == "near" else g["at"] + g["ext"] * 0.14
        return at, x, g["axis"].cross(x), g["axis"]

    def held(self, s, ext, face):
        """Hand directions that send the held letter off along `ext` with its thumb side toward `face`."""
        grip = self.grip[s]
        g = (frame(ext, face) @ frame(grip["ext"], grip["axis"]).transposed()).to_quaternion()
        return g @ self.along[s], g @ self.palm[s]

    def relaxed(self, pose, s, more=0.0):
        if self.loose:      # townsfolk at ease: fingers together and curled, not spread
            self.fingers(pose, s, [(14 + more, 22 + more, 14), (20 + more, 30 + more, 18), (24 + more, 34 + more, 20), (28 + more, 38 + more, 24)],
                         thumb=(24, 10, 12))
            return
        self.fingers(pose, s, [(2 + more, 9 + more, 5), (6 + more, 14 + more, 7), (10 + more, 18 + more, 9), (13 + more, 21 + more, 11)], thumb=(27, 8, 10))

    def hand(self, pose, s, along, palm):
        """Orient the hand so the fingers point `along` with the palm facing `palm`."""
        f0 = frame(self.along[s], self.palm[s])
        f1 = frame(along, palm)
        pose.set_global(f"hand_{s}", (f1 @ f0.transposed()).to_quaternion())
        # a forearm carries about half of the hand's twist
        G, P = pose.globals()
        fore = f"forearm_{s}"
        axis = (P[f"hand_{s}"] - P[fore]).normalized()
        d = G[fore].inverted() @ G[f"hand_{s}"]
        rest_axis = (self.sk.head[f"hand_{s}"] - self.sk.head[fore]).normalized()
        proj = rest_axis * Vector((d.x, d.y, d.z)).dot(rest_axis)
        twist = rig.Quaternion((d.w, proj.x, proj.y, proj.z))
        twist.normalize()
        ang = twist.angle if twist.angle <= np.pi else twist.angle - 2 * np.pi
        half = rig.Quaternion(twist.axis, ang * 0.5) if abs(ang) > 1e-3 else rig.Quaternion()
        hand_global = G[f"hand_{s}"].copy()
        pose.q[fore] = pose.q[fore] @ half
        pose._cache = None
        pose.set_global(f"hand_{s}", hand_global)

    def reach(self, pose, s, wrist, along, palm, elbow=(0, 0.6, -0.5)):
        sign = 1 if s == "l" else -1
        pole = Vector(elbow)
        pole.x += sign * 0.45
        pose.ik(f"upperarm_{s}", f"forearm_{s}", f"hand_{s}", wrist, pole)
        self.hand(pose, s, along, palm)

    def hang_close(self, pose, s):
        """An arm at ease by the side: upper arm in, elbow soft, palm to the thigh."""
        sign = 1 if s == "l" else -1
        rest = self.sk.head[f"hand_{s}"]
        w = pose.point("chest", rest + Vector((-sign * 0.022, -0.035, 0.050)))
        self.reach(pose, s, w, (-sign * 0.04, -0.22, -1), (-sign, 0.25, 0), elbow=(0, 0.7, -0.4))
        self.relaxed(pose, s)

    def rest_arms(self, pose):
        """How this person stands when doing nothing with their hands."""
        waist = self.sk.head["thigh_l"].z + 0.13
        if self.style == "folded":
            for s, sign, dy, dz in (("l", 1, -0.024, -0.005), ("r", -1, -0.082, 0.014)):
                w = pose.point("spine1", Vector((sign * 0.100, self.belly + dy, waist + dz)))
                self.reach(pose, s, w, (-sign, -0.20, -0.30), (-sign * 0.2, 1, 0.05), elbow=(sign * 0.35, 0.15, -0.55))
                if s == "l":    # flat on the belt, so that it is at rest when the other hand leaves it to speak
                    self.fingers(pose, s, [(3, 12, 8), (5, 14, 9), (7, 16, 10), (10, 19, 12)], thumb=(12, 5, 6))
                else:
                    self.fingers(pose, s, [(12, 24, 16), (20, 32, 18), (28, 36, 20), (34, 40, 22)], thumb=(24, 10, 12))
            return
        if self.style == "belt":
            w = pose.point("spine1", Vector((-0.175, self.belly + 0.035, waist - 0.015)))
            self.reach(pose, "r", w, (0.62, -0.20, -0.76), (0.25, 1, 0.0), elbow=(0, 0.7, -0.4))
            self.fingers(pose, "r", [(22, 40, 26), (30, 48, 30), (36, 52, 32), (42, 56, 34)], thumb=(-6, 2, 8))
            self.hang_close(pose, "l")
            return
        for s in "lr":
            if self.loose:
                self.hang_close(pose, s)
            else:
                self.hang(pose, s)
                self.relaxed(pose, s)

    def hang(self, pose, s, wrist_offset=(0, 0, 0)):
        """The arm resting at the side, elbow slightly bent."""
        sign = 1 if s == "l" else -1
        rest = self.sk.head[f"hand_{s}"]
        w = pose.point("chest", rest + Vector((sign * 0.012, -0.012, 0.012))) + Vector(wrist_offset)
        self.reach(pose, s, w, (sign * 0.02, -0.12, -1), (-sign, 0.18, 0))

    # --- body
    def plant(self, pose, s, at=None, pitch=0.0, yaw=0.0, toe=0.0):
        """Foot at `at` (ankle position), pitched toes-down by `pitch` degrees."""
        sign = 1 if s == "l" else -1
        at = self.ankle[s] if at is None else Vector(at)
        pose.ik(f"thigh_{s}", f"shin_{s}", f"foot_{s}", at, (sign * 0.08, -1, 0))
        pose.set_global(f"foot_{s}", rot(Z, yaw) @ rot(X, pitch))
        if toe is not None:
            pose.set_global(f"toe_{s}", rot(Z, yaw) @ rot(X, toe))

    def breathe(self, pose, t, amount=1.0):
        b = np.sin(t) * amount
        pose.turn("spine2", X, -0.7 * b)
        pose.turn("chest", X, -0.9 * b)
        pose.turn("neck", X, 1.1 * b)
        for s, sign in (("l", 1), ("r", -1)):
            pose.turn(f"clavicle_{s}", Y, -sign * 0.9 * b)

    def cloak(self, pose, lift, sway=0.0, phase=0.0):
        for i, c in enumerate("lcr"):
            for k in range(3):
                n = f"cloak_{c}{k+1}"
                wave = np.sin(phase - k * 0.9 + i * 0.7)
                pose.turn(n, X, lift * (1.0, 0.55, 0.45)[k] + sway * wave * (0.4 + 0.3 * k))
                pose.turn(n, Y, sway * 0.5 * np.sin(phase * 0.5 - k * 0.6 + i))

    def skirts(self, pose, amount_l, amount_r, sway=0.0, phase=0.0):
        for d in ("f", "b", "l", "r"):
            for k in (1, 2):
                n = f"skirt_{d}{k}"
                if d == "f":
                    pose.turn(n, X, -max(0.0, max(amount_l, amount_r)) * 0.5)
                elif d == "b":
                    pose.turn(n, X, max(0.0, -min(amount_l, amount_r)) * 0.5)
                if sway:
                    pose.turn(n, Y, sway * np.sin(phase - k))

    def blank(self):
        return rig.Pose(self.sk)

    def standing(self, t=0.0, shift=0.0, hands=True):
        """Weight mostly on one leg, the other knee soft. shift: -1 right leg .. +1 left leg."""
        p = self.blank()
        p.move("pelvis", (0.022 * shift, 0.0, -0.012 - 0.003 * abs(shift)))
        p.turn("pelvis", Y, -2.6 * shift)
        p.turn("spine1", Y, 1.6 * shift)
        p.turn("chest", Y, 1.4 * shift)
        p.turn("neck", Y, -0.5 * shift)
        for s in "lr":
            self.plant(p, s)
        self.breathe(p, t)
        if hands:
            self.rest_arms(p)
        return p

def loop(n):
    """n frames where the last repeats the first."""
    return [(i, (i % (n - 1)) / (n - 1)) for i in range(n)]

def idle(a, seconds=4.0, gown=False):
    out = []
    for _, u in loop(int(seconds * 30) + 1):
        w = u * TAU
        p = a.standing(w * 2, 0.55 + 0.25 * np.sin(w))
        p.turn("head", Z, 3.0 * np.sin(w + 0.8))
        p.turn("head", X, 1.2 * np.sin(w * 2 + 0.3))
        a.cloak(p, 0.0, 0.6, w)
        a.skirts(p, 0, 0, 0.3, w)
        out.append(p)
    return out

def gait(a, stride, period, duty, lift, bob, lean, arm, running=False, gown=False):
    """stride: metres travelled per cycle (two steps)."""
    n = int(round(period * 30)) + 1
    speed = stride / ((n - 1) / 30)
    out = []
    travel = stride * duty          # ground covered while one foot is down
    ankle_h = a.ankle["l"].z
    heel_back, ball_fwd = 0.055, 0.125
    start = -travel * (0.46 if not running else 0.35)
    strike = 0.0 if running else 16.0
    push = 38.0
    def contact(s, k):
        """Ankle and pitch while the foot is on the floor, k in 0..1 of the stance."""
        x = a.ankle[s].x * (0.72 if not gown else 0.62)
        y = start + travel * k
        pitch = 0.0
        ankle = Vector((x, y, ankle_h))
        toe = 0.0
        if k < 0.16 and strike:
            pitch = -strike * (1 - k / 0.16)
            heel = Vector((x, y + heel_back, 0))
            ankle = heel + rot(X, pitch) @ Vector((0, -heel_back, ankle_h))
            toe = pitch
        elif k > 0.62:
            pitch = push * ss(0.62, 1.0, k) ** 1.0
            ball = Vector((x, y - ball_fwd, 0))
            ankle = ball + rot(X, pitch) @ Vector((0, ball_fwd, ankle_h))
        return ankle, pitch, toe
    def foot(s, phase):
        if phase < duty:
            return contact(s, phase / duty)
        k = (phase - duty) / (1 - duty)
        a0, p0, _ = contact(s, 1.0)
        a1, p1, _ = contact(s, 0.0)
        # leave and arrive moving with the floor, so there is no jerk and no skid
        m = travel / duty * (1 - duty)
        k2, k3 = k * k, k * k * k
        y = (2 * k3 - 3 * k2 + 1) * a0.y + (k3 - 2 * k2 + k) * m + (-2 * k3 + 3 * k2) * a1.y + (k3 - k2) * m
        z = a0.z + (a1.z - a0.z) * ss(0, 1, k) + lift * np.sin(np.pi * min(1.0, k * 1.08)) ** 2 * (1 - 0.25 * k)
        pitch = p0 + (p1 - p0) * ss(0.05, 0.85, k)
        return Vector((a0.x, y, z)), pitch, pitch * 0.35 if pitch < 0 else pitch * (1 - ss(0.0, 0.4, k)) * 0.0
    for i in range(n):
        u = (i % (n - 1)) / (n - 1)
        w = u * TAU
        p = a.blank()
        mid = duty / 2
        height = -bob[0] + bob[1] * (np.cos(2 * (w - mid * TAU)) if not running else -np.cos(2 * (w - mid * TAU)))
        p.move("pelvis", (0.018 * np.cos(w - mid * TAU) * (0.4 if running else 1), 0, height))
        yaw = 5.0 * np.cos(w)
        p.turn("pelvis", Z, yaw)
        p.turn("pelvis", Y, -2.5 * np.cos(w - mid * TAU))
        p.turn("spine1", X, lean * 0.4)
        p.turn("spine2", X, lean * 0.35)
        p.turn("chest", X, lean * 0.25 + 0.8 * np.sin(2 * w))
        p.turn("spine2", Z, -yaw * 0.9)
        p.turn("chest", Z, -yaw * 0.9)
        p.turn("chest", Y, 1.2 * np.cos(w - mid * TAU))
        p.turn("neck", X, -lean * 0.5)
        p.turn("head", X, -lean * 0.5 - 0.6 * np.sin(2 * w))
        p.turn("head", Z, yaw * 0.7)
        swings = {}
        for s, ph in (("l", u), ("r", (u + 0.5) % 1)):
            ankle, pitch, toe = foot(s, ph)
            a.plant(p, s, ankle, pitch, toe=toe)
            swings[s] = (ankle.y - (start + travel / 2)) / (travel / 2 + 1e-6)
        for s, sign in (("l", 1), ("r", -1)):
            to = w - (np.pi if s == "l" else 0)      # forward when the other foot leads
            swing, late = np.cos(to), np.cos(to - 0.35)      # the forearm follows a little behind
            head = a.sk.head
            sho, elb, wri = (head[f"{n}_{s}"] for n in ("upperarm", "forearm", "hand"))
            upper, fore = (elb - sho).length, (wri - elb).length
            out_ = (wri.x - sho.x) / abs(wri.z - sho.z) + sign * 0.03
            if s == "l" and a.sword:        # round the hilt at the hip
                out_ += (0.09 if not running else 0.05) * (0.55 - 0.45 * swing)
            # both from the vertical, in degrees, forward positive
            if running:
                shoulder, bend = -10 + 30 * swing, 90 - 4 * late
                inward = -sign * (0.16 + 0.16 * late)
            else:
                shoulder, bend = (2.5 + 18 * swing) * arm / 17, 8 + (17 * (late + 1) / 2) * (0.5 + 0.5 * arm / 17)
                inward = out_ * 0.5 - sign * 0.05 * max(0.0, late)
            down = rot(X, -shoulder) @ Vector((out_, 0, -1)).normalized()
            lower = rot(X, -(shoulder + bend)) @ Vector((inward, 0, -1)).normalized()
            at = p.point("chest", sho)
            elbow = at + down * upper
            wrist = elbow + lower * fore
            pole = elbow - (at + wrist) / 2
            pole.normalize()
            a.reach(p, s, wrist, lower, (-sign, 0.0 if running else 0.15, 0), elbow=(pole.x - sign * 0.45, pole.y, pole.z))
            if running:     # a loose fist, the thumb over the first finger
                a.fingers(p, s, [(40, 56, 32), (46, 62, 36), (50, 64, 38), (54, 66, 40)], thumb=(26, 16, 22))
            else:
                a.fingers(p, s, [(19, 25, 14), (22, 29, 16), (25, 32, 18), (28, 35, 20)], thumb=(30, 10, 14))
        a.cloak(p, (20 if running else 5) + (3 if running else 1.5) * np.sin(2 * w), 4.0 if running else 1.8, 2 * w)
        k = 23 if gown else 9      # a long hem is carried by the shins and kept off the shoes
        a.skirts(p, swings["l"] * k, swings["r"] * k, 2.0, w * 2)
        out.append(p)
    return out

def walk(a, gown=False):
    stride = 1.14 if gown else 1.34
    return gait(a, stride, 34 / 30 if not gown else 33 / 30, 0.61, 0.085, (0.040, 0.014), 3.0, 17.0 if not gown else 10.0, gown=gown), stride

def run(a, gown=False):
    stride = 1.9 if gown else 2.4
    return gait(a, stride, 22 / 30, 0.36, 0.20, (0.060, 0.028), 7.5, 30.0, running=True, gown=gown), stride

def phrases(u):
    """Two things said, with the hand settling between them: (how far the hand is out, the beat of the words)."""
    g = max(ss(0.04, 0.17, u) * (1 - ss(0.38, 0.50, u)), ss(0.54, 0.66, u) * (1 - ss(0.84, 0.97, u)))
    return g, np.sin(u * TAU * 7) * g

def speaking_hand(a, p, s, rest, along0, palm0, curls0, g, beat):
    """From rest, the hand comes up and forward, turns its palm up and opens: fingers easy, a little apart."""
    sign = 1 if s == "l" else -1
    sh = p.point("chest", a.sk.head[f"upperarm_{s}"])
    out = sh + Vector((sign * 0.07, -0.27, -0.25 + 0.022 * beat))
    along = Vector(along0).normalized().slerp(Vector((sign * 0.34, -1.0, 0.10 + 0.10 * beat)).normalized(), g)
    q = Vector(palm0).normalized().rotation_difference(Vector((-sign * 0.20, -0.05, 1.0)).normalized())
    palm = rig.Quaternion().slerp(q, g) @ Vector(palm0).normalized()
    wrist = Vector(rest).lerp(out, g) + Vector((sign * 0.02, -0.02, 0.05)) * np.sin(np.pi * g)
    a.reach(p, s, wrist, along, palm, elbow=(0, 0.7, -0.5))
    open_ = [(8, 14, 9), (9, 15, 10), (10, 17, 11), (12, 20, 13)]
    curls = [[c0 * (1 - g) + c1 * g for c0, c1 in zip(x, y)] for x, y in zip(curls0, open_)]
    a.fingers(p, s, curls, thumb=(27 - 21 * g, 8 - 5 * g, 10 - 5 * g), spread=3.0 * g)

def talk(a, seconds=4.0):
    out = []
    hanging = [(4, 10, 8), (8, 14, 10), (12, 18, 12), (16, 22, 14)]
    for _, u in loop(int(seconds * 30) + 1):
        w = u * TAU
        p = a.standing(w * 2, 0.6)
        g, beat = phrases(u)
        rest = p.point("hand_r", a.sk.head["hand_r"])
        a.hang(p, "r")
        a.relaxed(p, "r")
        if g > 0:
            speaking_hand(a, p, "r", rest, (-0.02, -0.12, -1), (1, 0.18, 0), hanging, g, beat)
        p.turn("head", X, 2.5 * np.sin(w * 4) * g + 1.0 * np.sin(w * 2))
        p.turn("head", Z, 4 * np.sin(w) - 3 * g)
        p.turn("head", Y, 3 * np.sin(w * 3) * g)
        mouth = g * max(0.0, np.sin(w * 13) * 0.6 + np.sin(w * 7 + 1) * 0.4)
        p.turn("jaw", X, 7.5 * mouth)
        a.cloak(p, 0.0, 0.5, w)
        a.skirts(p, 0, 0, 0.3, w)
        out.append(p)
    return out


def offer(a, seconds=5.0):
    """The letter goes out to her left side of the picture while she watches the crowd over her other shoulder."""
    out = []
    n = int(seconds * 30) + 1
    for i in range(n):
        u = i / (n - 1)
        w = u * TAU
        g = ss(0.04, 0.30, u) * (1 - ss(0.84, 0.99, u))
        p = a.blank()
        p.move("pelvis", (-0.028 * g, -0.006 * g, -0.016))
        p.turn("pelvis", Z, -7 * g)
        p.turn("pelvis", Y, 2.5 * g)
        for s in "lr":
            a.plant(p, s, yaw=(-6 if s == "r" else 4))
        a.breathe(p, w * 3, 1.0)
        # the body leans after the hand; head and eyes go the other way, to the crowd
        p.turn("spine1", Z, -4 * g)
        p.turn("chest", Z, -6 * g)
        p.turn("chest", X, 3 * g)
        flick = ss(0.45, 0.52, u) * (1 - ss(0.66, 0.74, u))
        p.turn("neck", Z, (22 - 6 * flick) * g)
        p.turn("head", Z, (30 - 12 * flick) * g + 2 * np.sin(w * 2))
        p.turn("head", X, 5 * g)
        p.turn("head", Y, -4 * g)
        for s in ("l", "r"):
            # the eyes dart there ahead of the head, hold, and come back
            dart = ss(0.42, 0.45, u) * (1 - ss(0.62, 0.66, u)) + ss(0.72, 0.74, u) * (1 - ss(0.78, 0.80, u))
            p.turn(f"eye_{s}", Z, (14 - 30 * dart) * g)
        a.hang(p, "r")
        a.relaxed(p, "r")
        rest = p.point("hand_r", a.sk.head["hand_r"])
        sh = p.point("chest", a.sk.head["upperarm_r"])
        wrist = sh + Vector((-0.17, -0.39, -0.22 + 0.008 * np.sin(w * 3)))
        along0, palm0 = Vector((-0.02, -0.12, -1)), Vector((1, 0.18, 0))
        if g > 0:
            along1, palm1 = a.held("r", Vector((-0.93, -0.36, -0.08)), Vector((0.05, -0.62, 0.78)))
            a.reach(p, "r", rest.lerp(wrist, g), along0.lerp(along1, g).normalized(), palm0.lerp(palm1, g).normalized(), elbow=(0, 0.5, -0.9))
        a.pinch(p, "r", g)
        # the other hand gathers her skirt
        a.hang(p, "l", (0.02 * g, -0.07 * g, 0.05 * g))
        a.fingers(p, "l", [(14 + 30 * g, 20 + 40 * g, 10 + 20 * g)] * 4, thumb=(6 * g, 12 * g, 16 * g))
        a.cloak(p, 0, 0, 0)
        out.append(p)
    return out

def take(a, seconds=4.0, point=(-0.20, -0.45, 1.05)):
    """Edric reaches with his right hand, closes thumb and finger on the letter and draws it to him."""
    out = []
    n = int(seconds * 30) + 1
    for i in range(n):
        u = i / (n - 1)
        w = u * TAU
        g = ss(0.04, 0.34, u)
        back = ss(0.55, 0.85, u)
        p = a.standing(w * 2, 0.4 - 0.7 * g * (1 - back), hands=False)
        a.hang(p, "l")
        a.relaxed(p, "l")
        a.hang(p, "r")
        rest = p.point("hand_r", a.sk.head["hand_r"])
        p.turn("spine2", X, 5 * g * (1 - back))
        p.turn("chest", Z, 6 * g * (1 - back))
        p.turn("head", X, 9 * g)
        p.turn("head", Z, -6 * g)
        reach_at = Vector(point)
        keep = p.point("chest", a.sk.head["upperarm_r"] + Vector((0.08, -0.30, -0.31)))
        wrist = rest.lerp(reach_at, g).lerp(keep, back)
        wrist.z += 0.05 * np.sin(np.pi * g) * (1 - back)
        along1, palm1 = a.held("r", Vector((0.05, -1.0, -0.05)), Vector((0.1, -0.1, 1.0)))
        along2, palm2 = a.held("r", Vector((0.75, -0.55, 0.25)), Vector((0.05, 0.60, 0.80)))
        along = Vector((-0.02, -0.12, -1)).lerp(along1, g).lerp(along2, back)
        palm = Vector((1, 0.18, 0)).lerp(palm1, g).lerp(palm2, back)
        a.reach(p, "r", wrist, along.normalized(), palm.normalized(), elbow=(0, 0.6, -0.7))
        a.pinch(p, "r", ss(0.20, 0.42, u), opening=np.sin(np.pi * ss(0.05, 0.42, u)))
        out.append(p)
    return out


# --- crowd, herald, guard --------------------------------------------------------------------------------------

def look_about(a, seconds=6.0, gown=False):
    """A second crowd idle: shifts to the other leg and turns to see what is going on."""
    out = []
    for _, u in loop(int(seconds * 30) + 1):
        w = u * TAU
        p = a.standing(w * 3, -0.5 - 0.3 * np.sin(w))
        p.turn("spine2", Z, 7 * np.sin(w))
        p.turn("neck", Z, 12 * np.sin(w + 0.3))
        p.turn("head", Z, 16 * np.sin(w + 0.5))
        p.turn("head", X, 2 + 3 * np.sin(w * 2))
        a.cloak(p, 0.0, 0.5, w)
        a.skirts(p, 0, 0, 0.3, w)
        out.append(p)
    return out

def herald_pose(a, p, held, w, speak):
    """Scroll held upright before him in the left hand, right hand open to the square."""
    sh = p.point("chest", a.sk.head["upperarm_l"])
    a.carry(p, "l", held["l"], sh + Vector((0.115, -0.17, -0.25 + 0.008 * np.sin(w))), Vector((0.05, -0.12, -1.0)), Vector((-1.0, 0.10, 0.0)))
    if speak <= 0:
        a.hang(p, "r")
        a.relaxed(p, "r")
        return
    rest = p.point("hand_r", a.sk.head["hand_r"])
    a.hang(p, "r")
    sr = p.point("chest", a.sk.head["upperarm_r"])
    wrist = sr + Vector((-0.20 - 0.05 * np.sin(w * 2), -0.30, -0.02 + 0.05 * np.sin(w * 3)))
    along = Vector((-0.02, -0.12, -1)).lerp(Vector((-0.55, -0.75, 0.35)), speak)
    palm = Vector((1, 0.18, 0)).lerp(Vector((0.35, -0.35, 0.85)), speak)
    a.reach(p, "r", rest.lerp(wrist, speak), along.normalized(), palm.normalized(), elbow=(0, 0.4, -0.9))
    a.fingers(p, "r", [(8, 12, 8), (16, 22, 14), (24, 30, 18), (32, 36, 22)], thumb=(-4, 4, 6))

def herald_proclaim(a, held, seconds=6.0):
    out = []
    for _, u in loop(int(seconds * 30) + 1):
        w = u * TAU
        speak = ss(0.08, 0.22, u) * (1 - ss(0.82, 0.95, u))
        p = a.standing(w * 3, 0.45 * np.sin(w), hands=False)
        p.turn("chest", X, -3 * speak)
        p.turn("chest", Z, 6 * np.sin(w * 2) * speak)
        p.turn("head", X, -7 * speak)
        p.turn("head", Z, 18 * np.sin(w * 2 + 0.4) * speak)
        mouth = speak * max(0.0, np.sin(w * 17) * 0.6 + np.sin(w * 29) * 0.4)
        p.turn("jaw", X, 9 * mouth)
        herald_pose(a, p, held, w, speak)
        out.append(p)
    return out

BASKET = (Vector((0, 1.0, 0)), Vector((-1.0, 0, 0)))      # handle's axis and the palm, in the world

def basket_arm(a, p, grip):
    """The handle hangs from curled fingers, the basket clear of the skirt."""
    wrist = a.sk.head["upperarm_l"] + Vector((0.13, -0.10, -0.40))
    a.carry(p, "l", grip, wrist, *BASKET)

def use_hands(a, p, held, w):
    for s in "lr":
        g = held.get(s)
        if g is None:
            if a.style == "belt" and s == "r":
                a.rest_arms(p)
            else:
                a.hang_close(p, s)
        elif g["what"] == "scroll":
            herald_pose(a, p, held, w, 0)
        elif g["what"] == "basket":
            basket_arm(a, p, g)
        else:
            guard_arm(a, p, g)

def carry_idle(a, held, seconds=4.0):
    """Holding what they hold: a scroll, a staff, a basket."""
    out = []
    for _, u in loop(int(seconds * 30) + 1):
        w = u * TAU
        p = a.standing(w * 2, 0.35 + 0.2 * np.sin(w), hands=False)
        p.turn("head", Z, 6.0 * np.sin(w + 0.8))
        use_hands(a, p, held, w)
        out.append(p)
    return out

def guard_arm(a, p, grip):
    wrist = a.sk.head["upperarm_r"] + Vector((-0.11, -0.20, -0.33))
    a.carry(p, "r", grip, wrist, Vector((0, 0, -1.0)), Vector((1.0, 0.1, 0)))

def carry_walk(a, held, gown=False):
    poses, stride = walk(a, gown)
    for i, p in enumerate(poses):
        for s, g in held.items():
            if g["what"] == "scroll":
                herald_pose(a, p, held, i / (len(poses) - 1) * TAU, 0)
            elif g["what"] == "basket":
                basket_arm(a, p, g)
            else:
                guard_arm(a, p, g)
    return poses, stride

# --- the council: seated -------------------------------------------------------------------------------------

SEAT = 0.525        # top of the cushion on the chamber's chairs; the person's origin is the seat's position

def sitting(a, breath, lap=True):
    p = a.blank()
    p.move("pelvis", (0.0, 0.045, SEAT + 0.092 - a.sk.head["thigh_l"].z))
    p.turn("spine1", X, -2.0)
    p.turn("chest", X, 2.5)
    for s, sign in (("l", 1), ("r", -1)):
        # short legs do not reach the floor flat: the knees stay up on the seat and the toes go down to it
        head = a.sk.head
        shin = (head[f"foot_{s}"] - head[f"shin_{s}"]).length
        short = max(0.0, (SEAT + 0.092 - 0.085) - (a.ankle[s].z + shin * 0.98))
        ankle = Vector((a.ankle[s].x * 1.2, -0.35 + min(0.10, short * 0.9), a.ankle[s].z + short))
        p.ik(f"thigh_{s}", f"shin_{s}", f"foot_{s}", ankle, (sign * 0.12, -0.6, 1.0))
        toes = min(32.0, short * 420.0)
        p.set_global(f"foot_{s}", rot(Z, sign * 5) @ rot(X, toes))
        p.set_global(f"toe_{s}", rot(Z, sign * 5) @ rot(X, toes * 0.3))
    a.breathe(p, breath, 0.8)
    if "skirt_f1" in a.sk.head:     # the gown goes over the lap and falls from the knees
        G, _ = p.globals()
        thigh = G["thigh_l"].slerp(G["thigh_r"], 0.5)
        k = 0.0 if a.legs_under else 1.0
        for d, inward, narrow in (("f", 0.0, 0.0), ("l", -0.07 * k, -0.08 * k), ("r", 0.07 * k, 0.08 * k)):
            p.set_global(f"skirt_{d}1", thigh)
            G, _ = p.globals()
            p.set_global(f"skirt_{d}2", G["shin_l"].slerp(G["shin_r"], 0.5))
            # the cloth lies down on the legs instead of standing off them, and still reaches the floor
            down = Vector((inward, 0.0, -0.035 if a.legs_under else -0.068))
            under = Vector((narrow, 0.0, 0.085))
            G, _ = p.globals()
            p.move(f"skirt_{d}1", G["pelvis"].inverted() @ down)
            p.move(f"skirt_{d}2", G[f"skirt_{d}1"].inverted() @ under)
        # behind, she sits on it: it runs along the underside of the thighs and falls behind the calves
        p.set_global("skirt_b1", thigh)
        G, _ = p.globals()
        p.set_global("skirt_b2", G["shin_l"].slerp(G["shin_r"], 0.5))
        G, _ = p.globals()
        p.move("skirt_b1", G["pelvis"].inverted() @ Vector((0.0, 0.0, 0.125)))
        G, _ = p.globals()
        p.move("skirt_b2", G["skirt_b1"].inverted() @ Vector((0.0, 0.0, -0.075)))
    if "cloak_c2" in a.sk.head:     # the cloak hangs to the seat and is sat upon
        p.set_global("cloak_c1", rot(X, -2))
        p.set_global("cloak_c2", rot(X, -84))
    else:
        a.cloak(p, 6.0)
    if lap:
        for s, sign in (("l", 1), ("r", -1)):
            lap_hand(a, p, s, sign)
        hang_sleeves(a, p)
    return p

def fall_sleeves(a, poses, loop):
    """The long end of a wide sleeve hangs plumb under the forearm, a little behind its swing."""
    for i, p in enumerate(poses):
        before = poses[(i - 3) % (len(poses) - 1) if loop else max(0, i - 3)]
        for s in "lr":
            n, arm = f"cloak_sleeve_{s}", f"forearm_{s}"
            late = before.globals()[0][arm].slerp(rig.Quaternion(), 0.92)
            p.set_global(n, late)

def hang_sleeves(a, p):
    for s in "lr":
        n = f"cloak_sleeve_{s}"
        if n in a.sk.head:
            G, _ = p.globals()
            p.set_global(n, G[f"forearm_{s}"].slerp(rig.Quaternion(), 0.7))
            G, _ = p.globals()      # drawn in over the lap, inside the arms of the chair
            p.move(n, G[a.sk.parent[n]].inverted() @ Vector((-0.075 if s == "l" else 0.075, 0.0, 0.02)))

def lap_wrist(a, s, sign):
    gown = "skirt_f1" in a.sk.head
    return Vector((sign * 0.105, -0.14, SEAT + (0.203 if gown else 0.188)))

def lap_hand(a, p, s, sign):
    a.reach(p, s, lap_wrist(a, s, sign), (-sign * 0.22, -1.0, -0.20), (0, 0, -1.0), elbow=(0, 0.8, -0.3))
    a.fingers(p, s, [(8, 14, 10), (14, 20, 12), (18, 24, 14), (22, 28, 16)], thumb=(0, 6, 8))

def sit_idle(a, seconds=5.0):
    out = []
    for _, u in loop(int(seconds * 30) + 1):
        w = u * TAU
        p = sitting(a, w * 2)
        p.turn("head", Z, 9.0 * np.sin(w))
        p.turn("head", X, 2.0 * np.sin(w * 2 + 0.5))
        out.append(p)
    return out

ARM_TOP = 0.685     # the chair's arm rails: top, how far out, and they run from the back to 0.26 in front
ARM_X = 0.25
ON_ARM = [(1, 8, 10), (4, 12, 14), (7, 16, 18), (10, 20, 22)]    # fingers lying over the end of the rail

def arm_wrist(sign):
    return Vector((sign * (ARM_X - 0.004), -0.135, ARM_TOP + 0.044))

def arm_hand(a, p, s, sign):
    a.reach(p, s, arm_wrist(sign), (0.0, -1.0, -0.10), (0, 0, -1.0), elbow=(0, 0.8, -0.3))
    a.fingers(p, s, ON_ARM, thumb=(2, 10, 14), spread=1.5)

def sit_talk(a, seconds=4.0):
    out = []
    for _, u in loop(int(seconds * 30) + 1):
        w = u * TAU
        g, beat = phrases(u)
        p = sitting(a, w * 2, lap=False)
        arm_hand(a, p, "l", 1)
        arm_hand(a, p, "r", -1)
        if g > 0:
            speaking_hand(a, p, "r", arm_wrist(-1), (0.0, -1.0, -0.13), (0, 0, -1.0), ON_ARM, g, beat)
        hang_sleeves(a, p)
        p.turn("chest", X, 3 * g)
        p.turn("head", X, 2.5 * np.sin(w * 4) * g)
        p.turn("head", Z, 6 * np.sin(w) * g)
        p.turn("jaw", X, 7.5 * g * max(0.0, np.sin(w * 13) * 0.6 + np.sin(w * 7 + 1) * 0.4))
        out.append(p)
    return out

def sit_raise_hand(a, seconds=3.0):
    """The vote: the right hand goes up beside the shoulder, palm to the table, and comes down again."""
    out = []
    n = int(seconds * 30) + 1
    for i in range(n):
        u = i / (n - 1)
        g = ss(0.05, 0.32, u) * (1 - ss(0.72, 0.96, u))
        p = sitting(a, u * TAU * 2, lap=False)
        lap_hand(a, p, "l", 1)
        sh = p.point("chest", a.sk.head["upperarm_r"])
        up = sh + Vector((-0.17, -0.20, 0.10))
        low = lap_wrist(a, "r", -1)
        wrist = low.lerp(up, g) + Vector((-0.06, -0.10, 0)) * np.sin(np.pi * g)
        along = Vector((0.22, -1.0, -0.2)).lerp(Vector((0.0, -0.12, 1.0)), g)
        palm = Vector((0, 0, -1.0)).lerp(Vector((0.1, -1.0, -0.1)), g)
        a.reach(p, "r", wrist, along.normalized(), palm.normalized(), elbow=(0, 0.2, -1.0))
        a.fingers(p, "r", [(2, 6, 4), (4, 8, 6), (6, 10, 8), (8, 12, 10)], thumb=(0, 4, 6))
        p.turn("head", X, -2 * g)
        hang_sleeves(a, p)
        out.append(p)
    return out

def held_talk(a, held, seconds=4.0):
    out = carry_idle(a, held, seconds)
    for i, p in enumerate(out):
        u = i / (len(out) - 1)
        g = ss(0.02, 0.2, u) * (1 - ss(0.78, 0.96, u))
        w = u * TAU
        p.turn("head", X, 3.0 * np.sin(w * 4) * g)
        p.turn("head", Y, 3.0 * np.sin(w * 3) * g)
        p.turn("jaw", X, 7.5 * g * max(0.0, np.sin(w * 13) * 0.6 + np.sin(w * 7 + 1) * 0.4))
    return out
