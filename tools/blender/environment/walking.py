"""A copy of the walking rules of crates/game/src/street.rs, to check a layout without building the game."""
import collections
import math

RADIUS = 0.32
STEP = 0.2
CELL = 2.0


class Ground:
    def __init__(self, doc):
        self.boxes, self.areas = collections.defaultdict(list), collections.defaultdict(list)
        for b in doc["collision_boxes"]:
            a = math.radians(b.get("yaw_deg", 0.0))
            s, c = abs(math.sin(a)), abs(math.cos(a))
            h = [v / 2 for v in b["size"]]
            r = (h[0] * c + h[2] * s, h[1], h[0] * s + h[2] * c)  # a turned box blocks its upright outline
            lo = [b["center"][i] - r[i] for i in range(3)]
            hi = [b["center"][i] + r[i] for i in range(3)]
            for cell in self._cells(lo[0] - 1, hi[0] + 1, lo[2] - 1, hi[2] + 1):
                self.boxes[cell].append((lo, hi))
        for g in doc["walkable_areas"]:
            for cell in self._cells(g["min"][0], g["max"][0], g["min"][1], g["max"][1]):
                self.areas[cell].append((g["min"], g["max"], g["y"]))

    @staticmethod
    def _cells(x0, x1, z0, z1):
        for i in range(int(math.floor(x0 / CELL)), int(math.floor(x1 / CELL)) + 1):
            for j in range(int(math.floor(z0 / CELL)), int(math.floor(z1 / CELL)) + 1):
                yield i, j

    def _near(self, table, x, z):
        return table.get((int(math.floor(x / CELL)), int(math.floor(z / CELL))), ())

    def height(self, x, y, z):
        best = None
        for lo, hi, gy in self._near(self.areas, x, z):
            if lo[0] <= x <= hi[0] and lo[1] <= z <= hi[1] and gy <= y + 0.45 and (best is None or gy > best):
                best = gy
        return best

    def clearance(self, x, y, z):
        best = 9.0
        for lo, hi in self._near(self.boxes, x, z):
            if y + 1.7 < lo[1] or y + 0.4 > hi[1]:
                continue
            best = min(best, math.hypot(x - min(max(x, lo[0]), hi[0]), z - min(max(z, lo[2]), hi[2])))
        return best

    def walk(self, p, dx, dz):
        x, y, z = p[0] + dx, p[1], p[2] + dz
        for _ in range(3):
            for lo, hi in self._near(self.boxes, x, z):
                if y + 1.7 < lo[1] or y + 0.4 > hi[1]:
                    continue
                nx, nz = min(max(x, lo[0]), hi[0]), min(max(z, lo[2]), hi[2])
                ax, az = x - nx, z - nz
                d = math.hypot(ax, az)
                if d >= RADIUS:
                    continue
                if d > 1e-4:
                    x, z = nx + ax / d * RADIUS, nz + az / d * RADIUS
                else:
                    depth, ox, oz = min((x - lo[0], -1, 0), (hi[0] - x, 1, 0), (z - lo[2], 0, -1), (hi[2] - z, 0, 1))
                    x, z = x + ox * (depth + RADIUS), z + oz * (depth + RADIUS)
        h = self.height(x, y, z)
        if h is not None and y - h < 0.6:
            return (x, h, z)
        return p

    def reachable(self, start, limit=400000):
        """Every place a walker starting at `start` can get to, one per grid cell."""
        start = tuple(start)
        # cells are counted from the start, so that whole steps never round two places into one
        key = lambda q: (round((q[0] - start[0]) / STEP), round(q[1] / 0.2), round((q[2] - start[2]) / STEP))
        seen = {key(start): start}
        todo = collections.deque([start])
        while todo and len(seen) < limit:
            p = todo.popleft()
            for dx, dz in ((STEP, 0), (-STEP, 0), (0, STEP), (0, -STEP)):
                q = self.walk(p, dx, dz)
                k = key(q)
                if k not in seen:
                    seen[k] = q
                    todo.append(q)
        flat = collections.defaultdict(list)
        for q in seen.values():
            flat[(int(math.floor(q[0])), int(math.floor(q[2])))].append(q)
        return flat


def straight(ground, a, b):
    """True if a walker can go from a straight to b without being turned aside or stopped."""
    p = tuple(a)
    total = math.hypot(b[0] - a[0], b[2] - a[2])
    n = max(1, int(total / 0.1))
    dx, dz = (b[0] - a[0]) / n, (b[2] - a[2]) / n
    for i in range(1, n + 1):
        p = ground.walk(p, a[0] + dx * i - p[0], a[2] + dz * i - p[2])
        if math.hypot(p[0] - a[0] - dx * i, p[2] - a[2] - dz * i) > 0.05:
            return False
    return abs(p[1] - b[1]) < 0.1


def got_to(flat, p, near=0.3):
    for i in (-1, 0, 1):
        for j in (-1, 0, 1):
            for q in flat.get((int(math.floor(p[0])) + i, int(math.floor(p[2])) + j), ()):
                if math.hypot(q[0] - p[0], q[2] - p[2]) <= near and abs(q[1] - p[1]) < 0.1:
                    return True
    return False
