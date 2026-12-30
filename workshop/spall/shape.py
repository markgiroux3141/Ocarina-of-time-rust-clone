"""Spall's shape: an old quarry under the ground, cut square, and the houses that were left standing in it when everything round them was taken away.

x east, y up, z south. One comes in from the west by a tunnel, stands on a balcony, and sees all of it down one line: the square under the old
hoist shaft, the forge on the right, the king's head on the left, and the mine at the far end. The rock is one function, solid(P): above 0 in it.
Each house is a function of its own about its own middle, cut finer (HOUSES), since a face wants smaller corners than a wall does."""
import numpy as np
from land import noise, sm
from concurrent.futures import ThreadPoolExecutor
import carve
from carve import smax
POOL = ThreadPoolExecutor(8)
LO, HI = (-1130, -150, -730), (1430, 1000, 710)
HIGH, LOW = 130., -44.                              # the balcony; the mine's floor
TERRACE = 60.
SHAFT = (0., 0., 72., 62.)                          # where daylight comes down: its middle, half its width each way
MINE = (1070., -10., 262.)                          # the chamber where they dig
SUN = np.array([.05, .995, .085]) / np.linalg.norm([.05, .995, .085])
PILLARS = [(-290., -196., 44.), (-142., 318., 46.), (292., -196., 46.), (290., 226., 42.)]
KING, DRUMS, LINTEL, GEODE = (48., TERRACE, -468., -24.), (-352., 0., 342., 128.), (468., 0., -352., 0.), (478., 0., 352., 212.)        # x, y, z, which way its front looks (0: south, 90: east)
K = 13.                                             # how large the king is, to a Tor's own head
def turned(d): a = np.radians(d); return np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
def to(h, p):
    """from a house's own axes to the cave's"""
    return np.asarray(p, float) @ turned(h[3]).T + np.array(h[:3])
def back(h, P): return (P - np.array(h[:3])) @ turned(h[3])
# ---------------------------------------------------------------- what things are cut with. Each says how deep in it a point is
def block(P, x0, x1, y0, y1, z0, z1, r=0.):
    c = np.array([x0 + x1, y0 + y1, z0 + z1]) / 2; h = np.array([x1 - x0, y1 - y0, z1 - z0]) / 2 - r; q = np.abs(P - c) - h; return r - np.linalg.norm(np.maximum(q, 0), axis=-1) - np.minimum(q.max(-1), 0)
def egg(P, c, r): r = np.array(r, float); p = P - np.array(c, float); a = np.linalg.norm(p / r, axis=-1); b = np.linalg.norm(p / (r * r), axis=-1); return -a * (a - 1) / np.maximum(b, 1e-6)
def limb(P, path, r):
    path = np.array(path, float); r = np.broadcast_to(np.asarray(r, float), (len(path),)); o = np.full(P.shape[:-1], -1e9)
    for a, b, p, q in zip(path, path[1:], r, r[1:]): e = b - a; t = np.clip(((P - a) @ e) / (e @ e), 0, 1); o = np.maximum(o, p + (q - p) * t - np.linalg.norm(P - a - t[..., None] * e, axis=-1))
    return o
def tilt(P, c, x=0., y=0., z=0.):
    """the points as something sees them that was turned about c"""
    a, b, d = np.radians([x, y, z]); Rx = np.array([[1, 0, 0], [0, np.cos(a), -np.sin(a)], [0, np.sin(a), np.cos(a)]]); Rz = np.array([[np.cos(d), -np.sin(d), 0], [np.sin(d), np.cos(d), 0], [0, 0, 1]]); R = turned(np.degrees(b)) @ Rx @ Rz; return (P - np.array(c, float)) @ R + np.array(c, float)
# ---------------------------------------------------------------- the cave
def _air():
    """the blocks that were taken out: (x0, x1, y0, y1, z0, z1)"""
    r = np.random.default_rng(1204); A = []; a = lambda *b: A.append(b)
    a(-1150, -600, HIGH, HIGH + 172, -76, 76); a(-1150, -600, HIGH, HIGH + 200, -50, 50); a(-1150, -1020, HIGH, HIGH + 214, -92, 92)               # the way in, stepped in at the top
    for x in (-930, -775): a(x - 62, x + 62, HIGH + 22, HIGH + 150, -98, 98)                                                                          # where the tablets stand
    a(-640, -520, HIGH, 440, -190, 190); a(-600, -520, HIGH, 470, -150, 150)
    a(-522, 600, 0, 430, -302, 362); a(-300, 392, TERRACE, 520, -640, -290); a(-140, 300, TERRACE, 566, -620, -300)                                    # the square; the king's terrace
    a(-112, 252, 0, 330, 340, 640); a(-60, 200, 0, 372, 340, 610); a(-10, 150, 330, 660, 560, 640)                                                    # the forge, and its flue
    a(-510, -196, 0, 468, 340, 500); a(320, 640, 0, 340, -480, -280); a(320, 660, 0, 372, 340, 510)                                                   # the Drums, the Lintel, the Geode
    a(560, 880, -999, -998, 0, 1)
    for k, (w, y) in enumerate(((300, 470), (236, 502), (170, 540), (112, 580))): a(-w - 20 * (k % 2), w, 400, y, -w * .86, w * .86 + 14 * (k % 2))    # stepped in to the shaft
    x, z, w, d = SHAFT; a(x - w, x + w, 540, 1010, z - d, z + d)
    deep = (0, 0, 14, 26, 44, 66)
    def bites(p0, p1, y0, wall):
        """along a wall from p0 to p1: at each course a row of blocks taken, some deeper than others"""
        for j, (lo, hi) in enumerate(((0, 104), (104, 206), (206, 306), (306, 396))):
            t = p0
            while t < p1 - 30:
                w = r.uniform(72, 150); e = min(t + w, p1); d = deep[r.integers(len(deep))] * (1 if j else .7)
                if d: wall(t, e, max(y0, lo + y0 * (j == 0)), hi, d)
                t = e
    bites(-500, -160, 0, lambda t, e, l, h, d: a(t, e, l + TERRACE * 0, h, -302 - d, -280)); bites(-515, 340, 0, lambda t, e, l, h, d: a(t, e, l, h, 340, 362 + d)) if 0 else None
    bites(-300, -90, 0, lambda t, e, l, h, d: a(-522 - d, -500, l, h, t, e)); bites(90, 480, 0, lambda t, e, l, h, d: a(-522 - d, -500, l, h, t, e))
    bites(-280, -90, 0, lambda t, e, l, h, d: a(580, 600 + d, l, h, t, e)); bites(90, 240, 0, lambda t, e, l, h, d: a(580, 600 + d, l, h, t, e))
    bites(-300, 390, TERRACE, lambda t, e, l, h, d: a(t, e, max(l, TERRACE), h, -640 - d, -620)); bites(-100, 240, 0, lambda t, e, l, h, d: a(t, e, l, min(h, 330), 620, 640 + d * .7))
    for i in range(7):
        for j in range(5):
            u = r.integers(5) * 11.
            if u: x0, z0 = -500 + i * 156, -300 + j * 132; a(x0, x0 + 156, 400, 430 + u, z0, z0 + 132)
    return A
def _left():
    """the blocks that were left, or put there: (x0, x1, y0, y1, z0, z1, how round its edges are)"""
    B = []; b = lambda *q, r=2.: B.append((*q, r))
    b(-545, -516, HIGH - 30, HIGH + 25, -192, -92); b(-545, -516, HIGH - 30, HIGH + 25, 96, 192)             # the balcony's edge
    b(-545, -510, HIGH - 30, HIGH + 40, -122, -92, r=4); b(-545, -510, HIGH - 30, HIGH + 40, 96, 126, r=4)
    b(-130, -104, -20, TERRACE + 14, -300, -196, r=4); b(48, 74, -20, TERRACE + 14, -300, -196, r=4)
    for q in ((-522, -468, 0, 40, -300, -190), (-522, -440, 0, 78, -300, -240), (-440, -392, 0, 40, -300, -262), (-300, -238, TERRACE, TERRACE + 44, -636, -520), (-238, -190, TERRACE, TERRACE + 24, -636, -560), (330, 392, TERRACE, TERRACE + 52, -636, -540), (560, 604, 0, 46, 96, 150), (560, 604, 0, 90, 150, 236), (556, 604, 0, 54, -170, -92), (-522, -486, 0, 46, 130, 214), (-112, -84, 0, 120, 372, 640), (226, 252, 0, 120, 420, 640)): b(*[q[0], q[1], q[2] - 20, *q[3:]])
    return B
AIR, LEFT = _air(), _left()
def ramp(x): return LOW * sm(640, 850, np.asarray(x, float))
def pillar(P, x, z, w):
    """a piece of the hill nobody took, since the roof lies on it"""
    q = np.maximum(np.abs(P[..., 0] - x), np.abs(P[..., 2] - z)); c = (np.abs(P[..., 0] - x) + np.abs(P[..., 2] - z)) * .7071; y = P[..., 1]; g = np.zeros(y.shape)
    for lo, hi, a in ((-60, 26, 15), (26, 38, 6), (150, 158, -4), (176, 184, -4), (292, 320, 8), (320, 352, 20), (352, 388, 36), (388, 480, 56)): g = np.where((y >= lo) & (y < hi), a, g)
    return np.minimum(w + g - q, (w + g) * 1.17 - c)
def mine(P):
    """how far out in the air of the mine"""
    y = P[..., 1] - ramp(P[..., 0]); Q = np.stack([P[..., 0], y, P[..., 2]], -1); a = np.maximum(block(Q, 560, 900, 0, 172, -66, 66), block(Q, 560, 900, 0, 200, -40, 40)); a = np.maximum(a, block(Q, 590, 640, 0, 226, -86, 86)); x, z, r = MINE; n = noise(P, 190, 2, 21); n2 = noise(P, 60, 2, 22)
    d = np.hypot(P[..., 0] - x, (P[..., 2] - z) * .92); h = P[..., 1] - LOW; c = np.minimum((1 - np.hypot(d / r, np.maximum(h - 70, 0) / 250.)) * 250 + 26 * n + 6 * n2, h - 3 * n2 - 14 * sm(r * .62, r * .95, d) * (n + .6)); a = np.maximum(a, c)
    for q in ((880, 1000, LOW, 150, -272, -150), (1180, 1392, LOW + 88, 210, 40, 232), (1100, 1230, LOW, 120, 150, 280)): a = np.maximum(a, block(P, *q) - 3 * n2)      # where somebody follows a vein
    return a
def _taken(P):
    s = np.full(P.shape[:-1], 60.)
    for b in AIR:       # only what's near it: there are some three hundred
        k = np.abs(P[..., 0] - (b[0] + b[1]) / 2) < (b[1] - b[0]) / 2 + 60; k &= np.abs(P[..., 2] - (b[4] + b[5]) / 2) < (b[5] - b[4]) / 2 + 60; q = P[k]; s[k] = np.minimum(s[k], -block(q, *b))
    return s
def solid(P):
    P = np.asarray(P, float); w = .7 * noise(P, 34, 2, 11) + 1.3 * noise(P, 150, 2, 12)
    if P.ndim == 2 and len(P) > 200000: s = np.concatenate(list(POOL.map(_taken, np.array_split(P, 24))))
    else: s = _taken(P)
    k = (P[..., 0] < 640) & (P[..., 0] > -660) & (P[..., 1] < 660)
    for b in LEFT: s = np.maximum(s, block(P, *b))          # (x0, x1, y0, y1, z0, z1, round)
    for x, z, h in PILLARS: s = np.where(k, np.maximum(s, pillar(P, x, z, h)), s)
    s = np.minimum(s, -mine(P)); return s + w * np.where((P[..., 1] < 3) & (P[..., 0] < 620), .5, 1.)
# ---------------------------------------------------------------- the houses
def king(P):
    """a head that was to have been a hundred feet of king. One goes in at the mouth"""
    p = P / K - np.array([0, 17., 0]); m = lambda x: np.stack([np.abs(p[..., 0]), p[..., 1], p[..., 2]], -1) if x else p; q = m(1); k = 1.1; n = noise(P, 60, 2, 31) * .16
    s = egg(p, (0, 3.4, -2.5), (9.6, 8.6, 10)); s = smax(s, egg(p, (0, -3.0, 5.0), (7.6, 4.6, 6.2)), k); s = smax(s, egg(q, (7.8, -2.4, 3.8), (3.8, 4.2, 4.8)), k)
    s = smax(s, limb(q, [(8.9, -3, -1.5), (10.2, -10, 2.6), (9.2, -18.4, 6.4)], (3.6, 4.1, 4.4)), k); s = smax(s, limb(q, [(9.6, -18.4, -8), (9.6, -8, -6), (8, 0, -6)], (4.6, 4.2, 3)), k)
    s = smax(s, block(q, 8.5, 11.4, -20, -5, -10, 5.5, .8), k); s = smax(s, block(p, -11, 11, -20, -4, -13.6, -10.6, .8), k)        # so that he's a house, and not only a hat
    s = smax(s, limb(q, [(9.8, 3.4, 4.0), (5, 5.2, 9.2), (0, 3.2, 11.0)], (2.4, 3.1, 2.7)), .7); s = smax(s, limb(p, [(0, 2, 10.6), (0, -1.6, 12.4)], (1.8, 2.6)), .8); s = smax(s, egg(q, (1.9, -2.2, 12.2), (2.2, 1.7, 2.1)), .6); s = smax(s, limb(q, [(0, -4.4, 12.0), (5.2, -4.6, 9.8), (8.0, -6.6, 8.0)], (1.25, 1.35, 1.3)), .5)
    s = np.minimum(s, -egg(q, (4.6, .5, 11.0), (2.7, 1.55, 3.6))); s = np.minimum(s, -np.minimum(egg(q, (4.6, .3, 6), (1.75, 1.05, 9)), 9)); s = np.minimum(s, -egg(q, (1.55, -2.9, 14.2), (.75, .7, 1.4)))
    for a in (-1.1, .2, 1.5): s = np.minimum(s, -limb(q, [(1.0, 8.2 + a * .7, 9.6), (6.2, 8.6 + a, 6.8)], .28))                                  # what he worried about
    # the crown: finished on his right
    a = np.arctan2(p[..., 0], p[..., 2] + 2.2); r = np.hypot(p[..., 0], p[..., 2] + 2.2); u = (a / (2 * np.pi) * 14) % 1; band = np.minimum.reduce([1.25 - np.abs(r - 9.6), p[..., 1] - 8.6, 11.6 - p[..., 1]]); teeth = np.minimum.reduce([1.0 - np.abs(r - 9.7), p[..., 1] - 11, 14.6 - p[..., 1], (.30 - np.abs(u - .5)) * 4.3]); rim = np.minimum(.42 - np.abs(np.abs(p[..., 1] - 10.1) - 1.15), 1.75 - np.abs(r - 9.6)); jewel = egg(np.stack([(u - .5) * 4.3, p[..., 1] - 10.1, r - 11.0], -1), (0, 0, 0), (.8, .8, .5)); s = np.maximum.reduce([s, band, teeth, rim, jewel])
    # and what's still the block he's in, on his left; his crown never left the roof
    raw = np.maximum.reduce([block(p, 5.4, 14.6, -20, 4, -13, 4.6, .15), block(p, 7.6, 14.0, 3, 12.5, -13, 3.0, .15), block(p, 3.0, 12.4, 11, 19, -12, 1.8, .15), block(p, -1.6, 10.6, 14.5, 31, -11, -.4, .15), block(p, -4.5, 12, 24, 31, -12, 1.2, .15)]); s = np.maximum(s, raw)
    room = np.minimum(egg(p, (0, -8.0, -2.2), (8.4, 13.4, 8.9)), p[..., 1] + 17.); s = np.minimum(s, -room)
    d = q[..., 0]; top = -5.7 - .035 * d ** 2; mouth = np.minimum.reduce([5.5 - d, top - p[..., 1], p[..., 2] + 1, p[..., 1] + 17]); s = np.minimum(s, -mouth)
    for x, l in ((.95, 1.5), (2.75, 1.25), (4.4, 1.5)): s = np.maximum(s, limb(q, [(x, -5.2, 10.9 - .16 * x * x), (x, -5.9 - l, 11.2 - .16 * x * x)], (.8, .62)))
    s = np.maximum(s, limb(q, [(6.9, -18.5, 11.2), (7.5, -12.4, 13.4), (7.9, -6.4, 14.2), (7.3, -2.0, 13.6)], (1.7, 1.55, 1.05, .22)))
    return np.minimum(s + n, p[..., 1] + 18.) * K
def drums(P):
    """three pieces of a pillar that fell, set on each other again by people who had no crane left"""
    y = P[..., 1]; s = np.full(y.shape, -99.); n = noise(P, 50, 2, 41) * 1.6
    for (cx, cz, r, y0, y1, t) in ((0, 0, 131, -12, 160, 0.), (9, -7, 124, 161, 262, .13), (-8, 6, 119, 263, 350, .31)):
        x, z = P[..., 0] - cx, P[..., 2] - cz; a = np.arctan2(x, z) + t; R = np.hypot(x, z); f = np.abs(((a / (2 * np.pi) * 18) % 1) - .5) * 2; s = np.maximum(s, np.minimum.reduce([r - 8 * (1 - f ** 2) ** .8 * 1.0 - R, y - y0, y1 - y, (r + 3 - R + y - y0) * .7, (r + 3 - R + y1 - y) * .7]))
    q = tilt(P, (0, 360, 0), 1.5, 14, -1); s = np.maximum(s, block(q, -124, 124, 349, 376, -124, 124, 4)); s = np.maximum(s, block(q, -100, 100, 340, 352, -100, 100, 2)); s = np.maximum(s, block(P, -86, -40, 370, 424, -70, -26, 3)); s = np.minimum(s, -block(P, -76, -50, 380, 440, -60, -36))
    b = tilt(P, (110, 340, 60), 20, 30, -34); s = np.minimum(s, -block(b, 78, 240, 268, 460, -60, 190))                                        # what broke off when it fell
    s = s + n; s = np.minimum(s, -np.minimum(101 - np.hypot(P[..., 0], P[..., 2]), np.minimum(y, 142 - y))); w = np.abs(P[..., 0]); s = np.minimum(s, -np.minimum.reduce([54 - w, 146 - y - .012 * w ** 2, P[..., 2], y]))
    for a_, yy in ((-42, 205), (18, 212), (70, 204), (-16, 306), (40, 300)): d = turned(a_) @ np.array([0, 0, 1.]); v = P - d * 118 - [0, yy, 0]; s = np.minimum(s, -np.minimum.reduce([13 - np.abs(v @ (turned(a_) @ np.array([1., 0, 0]))), 19 - np.abs(v[..., 1]), 20 - np.abs(v @ d)]))
    f = np.maximum(block(P, -72, -52, -12, 156, 96, 142, 3), block(P, 52, 72, -12, 156, 96, 142, 3)); return np.maximum.reduce([s, f, block(P, -84, 84, 140, 168, 98, 148, 4)])
def lintel(P):
    """stones on end and stones across: how one builds with nothing but backs"""
    r = np.random.default_rng(77); s = np.full(P.shape[:-1], -99.); y = P[..., 1]; W, D = 150, 96; n = noise(P, 42, 2, 51) * 2.4
    def up(x, z, w, d, h, t): q = tilt(P, (x, 0, z), r.uniform(-2.5, 2.5), t, r.uniform(-2.5, 2.5)); return smax(block(q, x - w, x + w, -16, h, z - d, z + d, 7), -99 * np.ones(y.shape))
    for x, z, w, d, h, t in ((-W, D - 6, 25, 22, 158, 6), (W, D - 6, 26, 22, 160, -7), (-W, -D, 26, 24, 160, 5), (W, -D, 25, 24, 156, 9), (-76, D, 17, 20, 158, 0), (74, D, 18, 20, 157, 3), (0, -D - 4, 30, 18, 158, 2)): s = np.maximum(s, up(x, z, w, d, h, t))
    def course(a, b, t):
        """a wall of what fitted, from a to b"""
        a, b = np.array(a, float), np.array(b, float); L = np.linalg.norm(b - a); e = (b - a) / L; o = np.full(y.shape, -99.); f = np.array([e[1], -e[0]]); u = (P[..., 0] - a[0]) * e[0] + (P[..., 2] - a[1]) * e[1]; v = (P[..., 0] - a[0]) * f[0] + (P[..., 2] - a[1]) * f[1]; lo = -14.
        for j, hi in enumerate((44, 88, 126, 160)):
            c = 0.
            while c < L: w = min(r.uniform(34, 74), L - c) if L - c > 30 else L - c; g = r.uniform(-2.5, 2.5); o = np.maximum(o, block(np.stack([u, y, v], -1), c - 1, c + w + 1, lo - 1, hi + 1, -t / 2 + g, t / 2 + g, 5)); c += w
            lo = hi
        return np.maximum(o, block(np.stack([u, y, v], -1), -4, L + 4, -14, 158, -6, 6))          # and what's behind the joints
    for a, b in (((-W, D - 4), (-76, D)), ((74, D), (W, D - 4)), ((-W, -D), (-W, D)), ((W, D), (W, -D)), ((W, -D), (0, -D)), ((0, -D), (-W, -D))): s = np.maximum(s, course(a, b, 26))
    s = np.minimum(s, -np.minimum.reduce([19 - np.abs(P[..., 0] - W), 15 - np.abs(P[..., 2] + 4), 16 - np.abs(y - 106)])); s = np.minimum(s, -np.minimum.reduce([19 - np.abs(P[..., 0] + W), 15 - np.abs(P[..., 2] - 12), 16 - np.abs(y - 106)]))
    q = tilt(P, (-90, 160, 0), 1.4, 2, 1.2); s = np.maximum(s, block(q, -198, -14, 158, 200, -132, 142, 9)); q = tilt(P, (90, 160, 0), -1.0, -3, -1.6); s = np.maximum(s, block(q, -11, 200, 157, 204, -128, 150, 9)); q = tilt(P, (0, 200, 0), 1, 24, 2.); s = np.maximum(s, block(q, -64, 62, 199, 238, -58, 66, 8)); return s + n
def geode(P):
    """a stone as large as a house, with a hollow in it, that split when they rolled it out of the mine"""
    c = np.array([0, 84., -14]); q = P - c; n = 9 * noise(P, 90, 2, 61) + 3.4 * noise(P, 30, 2, 62); s = egg(q, (0, 0, 0), (170, 156, 158)) + n; i = egg(q, (0, 4, 6), (126, 122, 122)) + 4 * noise(P, 60, 2, 63); s = np.minimum(s, -i); f = q @ np.array([.10, .30, .95]) - 66 - 5 * noise(P, 44, 2, 64); s = np.minimum(s, -f); return np.minimum(s, P[..., 1] + 20)
def half(P):
    """the rest of it"""
    q = tilt(P, (0, 30, 0), 14, 0, -10); n = 5 * noise(P, 50, 2, 65); s = egg(q, (0, 42, 0), (78, 70, 74)) + n; s = np.minimum(s, -egg(q, (0, 46, 0), (54, 50, 51))); return np.minimum(np.minimum(s, 46 + 3 * noise(P, 30, 2, 66) - q[..., 1]), P[..., 1] + 20)
HALF = (322., 0., 420., 20.)
# name: (function, where, from, to in its own axes, how fine, how many triangles, how many texels a unit)
HOUSES = dict(king=(king, KING, (-215, -20, -190), (215, 470, 215), 5.2, 13000, .62), drums=(drums, DRUMS, (-150, -16, -150), (150, 432, 156), 5.6, 7000, .62), lintel=(lintel, LINTEL, (-206, -18, -140), (208, 246, 158), 5.6, 7500, .62), geode=(geode, GEODE, (-190, -22, -190), (190, 256, 130), 7., 4600, .6), half=(half, HALF, (-96, -22, -96), (96, 90, 96), 6., 1300, .6))
def footing(p, by=300):
    """where something let go at p comes to rest on the rock"""
    p = np.asarray(p, float); y = np.arange(0, by, 1.); a = solid(np.stack([0 * y + p[0], p[1] - y, 0 * y + p[2]], 1)) > 0; return np.array([p[0], p[1] - y[np.argmax(a)] if a.any() else p[1], p[2]])
