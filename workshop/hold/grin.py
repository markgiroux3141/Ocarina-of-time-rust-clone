"""The Grin: the snow before the Hold, the face cut in the mountain, and the throat down to the gate. H2 in BACKLOG.md. Its sizes and what Link walks on are
here; what's seen is painted by front.py. It comes out of the picture that was chosen (concepts/mountain.py, tor_gate), at three quarters of its size. GREY=1 is the sketch it began as.

The mouth's threshold is the middle of the axes: the road comes up from the south (+z), the throat goes down to the north. Sizes are at the top, to be turned."""
from build import *
from where import SHOP
from land import noise
import winding as W
import sketch
from tunnel import Mouth
K = .75                                          # of the picture's size
HALF, HIGH, SILL = 520 * K, 390 * K, 270 * K     # the mouth: half its width, half its height, its middle's height
ROAD_W, ROAD_END, DROP = 150., 2900., 330.       # the road: how wide, where it begins, how much lower that is
LONG, DOWN = 1700., 300.                         # the throat
END = W.OUT * np.sin(np.radians(W.MOUTH)), 300.  # the gate's passage in the Winding: half its width, its height
EYE, EYE_R = (340 * K, 1010 * K), (150., 66.)    # an eye's middle (the other's across the nose), and half its width and height
LOOK = 690.                                      # the floor of the room behind the eyes
STAIR = 120.                                     # how wide its stairs are
sm = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((np.asarray(x, float) - a) / (b - a), 0, 1))
V = lambda *p: np.array(p, float)
def face(x, y):
    """how far the mountain stands out at a place on its front: the brow, the nose, the cheeks, the lip, and wild rock all round"""
    x, y = np.asarray(x, float) / K, np.asarray(y, float) / K; X = np.abs(x); P = np.stack([x, y, 0 * x], -1); f = -900 - .10 * np.maximum(y - 200, 0) + 420 * sm(1080, 800, np.hypot(X, (y - 900) * .72)); f = f + 260 * sm(110, 60, np.abs(y - (1190 + .22 * (X - 330)))) * sm(760, 640, X) + 330 * sm(170, 110, X + .10 * np.maximum(y - 800, 0)) * sm(760, 800, y) * sm(1240, 1080, y)
    f = f + 190 * sm(330, 250, np.hypot((X - 640) * 1.1, y - 760)) - 200 * sm(1, .72, np.hypot((X - 340) / 200, (y - 1010) / 95)) + 150 * sm(130, 60, np.abs(np.hypot(x / 1.30, y - 270) - 440)) + 200 * sm(640, 560, X) * sm(1420, 1460, y) * sm(1900, 1700, y); w = sm(900, 1500, np.hypot(X, (y - 900) * .8))
    return (f + w * (200 * noise(P, (900, 700, 900), 4, 3) + 260 * (.5 - np.abs(noise(P, (640, 1300, 640), 4, 7))) - .2 * np.maximum(y - 1200, 0))) * K + 300
def plain(x, z):
    """the snow: the road's own fall, a hollow beside it, banks, and a ridge across, through which one first sees the face"""
    x, z = np.asarray(x, float), np.asarray(z, float); P = np.stack([x, 0 * x, z], -1); road = -DROP * sm(-100, ROAD_END + 300, z) - 20 * sm(200, 700, z); b = np.abs(x - 40 * np.sin(z / 420) * sm(400, 900, z)); off = sm(110, 520, b)
    return road + off * (70 * noise(P, 520, 3, 21) + 16 * noise(P, 150, 3, 22) + 60) + 900 * sm(1150, 1700, np.abs(x)) + 430 * sm(230, 460, np.abs(x + 60)) * sm(230, 90, np.abs(z - 2130 - 60 * noise(P, 400, 2, 23)))
BACK = Mouth(40 * np.sin(ROAD_END / 420), float(plain(40 * np.sin(ROAD_END / 420), ROAD_END)) + 2, ROAD_END, 180, long=164., slope=(110., 190.))          # the tunnel the road comes out of
INTO = Mouth(0, -DOWN, -LONG, 0, END[0], END[1], 260.)          # and the one at the throat's end, into the city
def ridge(x, z):
    """the snow, with what the road comes through at its lower end"""
    y, z = plain(x, z), np.asarray(z, float); n = noise(np.stack(np.broadcast_arrays(np.asarray(x, float), 0., z), -1), 420, 3, 24); return y + np.maximum(BACK.o[1] + 390 + 110 * n - y, 0) * sm(2925, 3075, z)
def land(x, z): return BACK.slot(x, z, ridge(x, z))
def outline(a): return (np.abs(np.cos(a) / HALF) ** 2.6 + np.abs(np.sin(a) / HIGH) ** 2.6) ** (-1 / 2.6)
LOW = float(np.interp(0, *(lambda a: (-(SILL - np.sin(a) * outline(-a)), a))(np.linspace(0, 1.4, 400))))          # the angle at which the mouth's outline meets the ground
def throat(t):
    """how it is so far in: half its width, its height, its floor. A hall a third of the way down, where the guards sit"""
    hall = sm(.14, .26, t) * sm(.56, .44, t); return HALF * (1 - t) + END[0] * t + 90 * hall, (SILL + HIGH) * (1 - t) + END[1] * t + 90 * hall, -DOWN * sm(0, 1, t)
def bore(z, q):
    """the wall of the throat, z along and q round it from 0 (the floor, east) to pi (the floor, west): the mouth's own outline at the lip, an arch soon after"""
    w, h, y = throat(np.clip(-np.asarray(z, float) / LONG, 0, 1)); c, s = np.cos(q), np.sin(q); A = np.stack([np.sign(c) * np.abs(c) ** .55 * w, y + np.abs(s) ** .62 * h], -1); a = -LOW + q * (np.pi + 2 * LOW) / np.pi; r = outline(a); O = np.stack([np.cos(a) * r, np.maximum(SILL + np.sin(a) * r, 0)], -1); k = sm(-60, -190, z); k = np.broadcast_to(k, c.shape)[..., None] if np.ndim(k) <= np.ndim(c) else k
    return O * (1 - k) + A * k
def way_in(z): return throat(np.clip(-z / LONG, 0, 1))
def wall(g, p, q, y0, y1, look, mat='rock', holes=(), solid='wall_nograb'):
    """upright from p to q (x, z), seen from the side `look`; holes: (from, to, bottom, top) along it"""
    p, q = np.array(p, float), np.array(q, float); L = np.linalg.norm(q - p); at = lambda s, y: V(*(p + (q - p) * s / L), y)[[0, 2, 1]]; cuts = sorted({0., L, *[h[k] for h in holes for k in (0, 1)]})
    for a, b in zip(cuts, cuts[1:]):
        ys = [(y0, y1)]
        for h in holes:
            if h[0] <= a and b <= h[1]: ys = [(y0, h[2]), (h[3], y1)]
        [g.quad(at(a, u), at(b, u), at(b, v), at(a, v), look, mat, solid) for u, v in ys if v - u > .5]
def flight(g, x0, x1, z0, z1, y0, y1, h=190.):
    """stairs in a tunnel of their own"""
    n = int(abs(y1 - y0) / 16); d = np.sign(z1 - z0); f = lambda x, y, z: V(x, y, z); g.quad(f(x0, y0, z0), f(x1, y0, z0), f(x1, y1, z1), f(x0, y1, z1), (0, 1, 0), 'step', 'stone', draw=False)
    for i in range(n): a, b = z0 + (z1 - z0) * i / n, z0 + (z1 - z0) * (i + 1) / n; y = y0 + (y1 - y0) * (i + 1) / n; g.quad(f(x0, y, a), f(x1, y, a), f(x1, y, b), f(x0, y, b), (0, 1, 0), 'step'); g.quad(f(x0, y - (y1 - y0) / n, a), f(x1, y - (y1 - y0) / n, a), f(x1, y, a), f(x0, y, a), (0, 0, -d), 'step')
    for x, o in ((x0, 1), (x1, -1)): g.quad(f(x, y0, z0), f(x, y1, z1), f(x, y1 + h, z1), f(x, y0 + h, z0), (o, 0, 0), 'house', 'wall_nograb')
    g.quad(f(x0, y0 + h, z0), f(x1, y0 + h, z0), f(x1, y1 + h, z1), f(x0, y1 + h, z1), (0, -1, 0), 'house', 'wall_nograb')
def slab(g, x0, x1, z0, z1, y, up=True, mat='floor'): g.quad(V(x0, y, z0), V(x1, y, z0), V(x1, y, z1), V(x0, y, z1), (0, 1 if up else -1, 0), mat, 'stone' if up else 'wall_nograb')
def build():
    g = W.Grey(); f = lambda x, y, z: V(x, y, z); r = np.random.default_rng(4)
    # the snow, and the road over it
    g.tag = 'snow'; X = np.concatenate([np.linspace(-1800, -560, 9), np.linspace(-440, 440, 11), np.linspace(560, 1800, 9)]); Z = np.linspace(-30, ROAD_END + 260, 38)
    for a, b in zip(X, X[1:]):
        for c, d in zip(Z, Z[1:]): y = lambda x, z: f(x, float(land(x, z)), z); m = (a + b) / 2; g.quad(y(a, c), y(b, c), y(b, d), y(a, d), (0, 1, 0), 'snow', 'wall_nograb' if abs(m) > 1180 else 'dirt')
    E = Z[(Z > 0) & (Z < ROAD_END - 40)]; g.tag = 'road'
    for c, d in zip(E, E[1:]): m = lambda z: 40 * np.sin(z / 420) * sm(400, 900, z); q = lambda s, z: f(m(z) + s * ROAD_W / 2, float(land(m(z), z)) + 1, z); g.quad(q(-1, c), q(1, c), q(1, d), q(-1, d), (0, 1, 0), 'floor', 'stone'); [g.quad(q(s, c), q(s, d), q(s, d) - [0, 30, 0], q(s, c) - [0, 30, 0], (s, 0, 0), 'step') for s in (-1, 1)]
    g.quad(f(-1200, -500, ROAD_END + 240), f(1200, -500, ROAD_END + 240), f(1200, 900, ROAD_END + 240), f(-1200, 900, ROAD_END + 240), (0, 0, -1), 'black', 'wall_nograb', draw=False)
    # the face
    g.tag = 'face'
    A = np.linspace(0, 2 * np.pi, 97); T = np.linspace(0, 1, 27) ** 1.5; far = lambda a: 1 / np.maximum(np.maximum(np.abs(np.cos(a)) / 2400, np.abs(np.sin(a)) / np.where(np.sin(a) > 0, 2200, 700)), 1e-6)
    def at(a, t): q = outline(a) + (far(a) - outline(a)) * t; x, y = np.cos(a) * q, SILL + np.sin(a) * q; return f(x, y, float(face(x, y)))
    for a, b in zip(A, A[1:]):
        for s, t in zip(T, T[1:]):
            q = [at(a, s), at(a, t), at(b, t), at(b, s)]; m = np.mean(q, 0)
            if m[1] < -260 or any(np.hypot((m[0] - e * EYE[0]) / (EYE_R[0] * .95), (m[1] - EYE[1]) / (EYE_R[1] * .95)) < 1 for e in (-1, 1)): continue
            n = np.cross(q[1] - q[0], q[2] - q[0]); n = n / max(np.linalg.norm(n), 1e-6); n = n * np.sign(n[2] or 1); g.quad(*q, (n[0], n[1], abs(n[2]) + .4), 'snow' if n[1] > .62 else 'rock', 'wall_nograb')
    for a, b in zip(A, A[1:]):          # the lip's thickness, back to where the throat begins, and what closes the throat round it
        p, q = at(a, 0), at(b, 0); k = lambda v: f(v[0], v[1], -50); m = (p + q) / 2; g.quad(p, q, k(q), k(p), (-m[0], SILL - m[1], 0), 'rock', 'wall_nograb')
    g.tag = 'sockets'
    for s in (-1, 1): x = s * EYE[0]; wall(g, (x - 200, -262), (x + 200, -262), EYE[1] - 130, EYE[1] + 420, (0, 0, 1), 'rock', ((96, 304, LOOK + 34, LOOK + 150),))          # behind the sockets
    # teeth, tusks, horns
    g.tag = 'teeth'
    zt = 8.
    for i, x in enumerate(np.linspace(-250, 250, 7)): y = (640 - 60 * (abs(x) / 250) ** 2) * K; g.drum(f, (x, y + 40, zt), 34, 34, 1, 'tooth', None, n=6, cap=False); drum(g, f(x, y + 40, zt), f(x, y - 110 - 26 * (i % 2), zt + 10), 36, 3, 'tooth')
    for s in (-1, 1): drum(g, f(s * 300, -10, 60), f(s * 262, 440, 110), 58, 4, 'tooth', 'wall'); P = [f(s * x * K, y * K, z * K + 300) for x, y, z in ((640, 1470, -760), (960, 1540, -640), (1190, 1800, -560), (1240, 2150, -500))]; [drum(g, p, q, a, b, 'tooth') for p, q, a, b in zip(P, P[1:], (124, 90, 45), (90, 45, 5))]
    # two of their fathers, and the road's fires
    g.tag = 'fathers'
    g.fires = []; g.bodies = [('gateplate', f(s * 590, float(land(s * 590, 210)) + 40, 210), 5.6, -s * 20) for s in (-1, 1)]
    for s in (-1, 1):
        a = np.radians(-s * 20); o = f(s * 590, float(land(s * 590, 210)) - 160, 210); fr = lambda x, y, z, o=o, a=a: o + V(x * np.cos(a) + z * np.sin(a), y, -x * np.sin(a) + z * np.cos(a)); g.box(fr, (-215, 0, -190), (215, 205, 190), 'house', top='step'); g.box(fr, (-150, 205, -90), (150, 760, 110), 'black', 'wall_nograb'); q = g.q[-6:]; g.q[-6:] = [(*p[:5], False, p[6]) for p in q]
        for z in (420, 800, 1180, 1560):
            y = float(land(s * 190, z)); g.box(lambda x, u, v, s=s, z=z, y=y: f(s * 190 + x, y + u, z + v), (-34, -40, -34), (34, 98, 34), 'house', top='step'); g.drum(lambda x, u, v, s=s, z=z, y=y: f(s * 190 + x, y + u, z + v), (0, 98, 0), 10, 34, 66, 'iron', None, n=8); g.fires.append((f(s * 190, y + 160, z), 96, 62))
    # the throat
    g.tag = 'throat'; S = np.concatenate([[50 / LONG, 90 / LONG, 140 / LONG, 200 / LONG], np.linspace(0, 1, 18)[3:]]); arch = np.linspace(0, np.pi, 13)
    def ring(t): q = [f(*p, -LONG * t) for p in bore(-LONG * t, arch)]; q[0][1] = q[-1][1] = throat(t)[2]; return q
    door = (-660., -540.)
    for t, u in zip(S, S[1:]):
        p, q = ring(t), ring(u); z0, z1 = -LONG * t, -LONG * u
        for i in range(len(arch) - 1):
            if i == 0 and z1 < door[1] and z0 > door[0]:          # the wall with the stairs' door in it
                lo, hi = max(z1, door[0]), min(z0, door[1]); wx = lambda z: p[0][0] + (q[0][0] - p[0][0]) * (z - z0) / (z1 - z0); top = lambda z: p[1][1] + (q[1][1] - p[1][1]) * (z - z0) / (z1 - z0); bx = lambda z: p[1][0] + (q[1][0] - p[1][0]) * (z - z0) / (z1 - z0); by = lambda z: way_in(z)[2]
                for a, b in ((z0, hi), (lo, z1)):
                    if a - b > 1: g.quad(f(wx(a), by(a), a), f(wx(b), by(b), b), f(bx(b), top(b), b), f(bx(a), top(a), a), (-1, 0, 0), 'rock', 'wall_nograb')
                dy = lambda z: -112 + 150.; g.tag = 'over_door'; g.quad(f(wx(hi), dy(hi), hi), f(wx(lo), dy(lo), lo), f(bx(lo), top(lo), lo), f(bx(hi), top(hi), hi), (-1, 0, 0), 'rock', 'wall_nograb'); g.tag = 'throat'; continue
            m = (p[i] + p[i + 1]) / 2; g.quad(p[i], q[i], q[i + 1], p[i + 1], (-m[0], -max(m[1] - p[0][1] - 60, 0) * 1.4, 0), 'rock', 'wall_nograb')
        g.quad(p[0], p[-1], q[-1], q[0], (0, 1, 0), 'floor', 'stone')
    g.quad(f(-HALF, 0, -51), f(HALF, 0, -51), f(HALF, 0, 20), f(-HALF, 0, 20), (0, 1, 0), 'floor', 'stone'); g.tag = 'end'; w, h, y = throat(1.); g.quad(f(-w * 1.1, y - 10, -LONG - 262), f(w * 1.1, y - 10, -LONG - 262), f(w * 1.1, y + h + 40, -LONG - 262), f(-w * 1.1, y + h + 40, -LONG - 262), (0, 0, 1), 'black', 'wall_nograb'); g.box(f, (-w, y - 20, -LONG - 270), (w, y, -LONG + 2), 'floor', top='floor'); [g.quad(f(s * w, y, -LONG), f(s * w, y, -LONG - 270), f(s * w, y + h, -LONG - 270), f(s * w, y + h, -LONG), (-s, 0, 0), 'rock', 'wall_nograb') for s in (-1, 1)]; g.quad(f(-w, y + h - 6, -LONG + 2), f(w, y + h - 6, -LONG + 2), f(w, y + h - 6, -LONG - 270), f(-w, y + h - 6, -LONG - 270), (0, -1, 0), 'rock')
    g.tag = 'ribs'
    for t in (.16, .58, .72, .86):          # ribs
        w, h, y = throat(t); z = -LONG * t
        for s in (-1, 1): g.box(f, (min(s * (w + 20), s * (w - 34)), y - 10, z - 22), (max(s * (w + 20), s * (w - 34)), y + h * .72, z + 22), 'house', 'wall_nograb'); g.fires.append((f(s * (w - 64), y + 78, z), 74, 48)); g.drum(f, (s * (w - 64), y, z), 8, 24, 80, 'iron', 'wall_nograb', n=8)
        g.box(f, (-w * .82, y + h * .72, z - 22), (w * .82, y + h * .72 + 60, z + 22), 'house', None)
    # tables, for the four who ought to be at the gate
    g.tag = 'tables'
    w, h, y = throat(.35); [g.box(f, (x - 60, y - 14, -LONG * .35 - 30), (x + 60, y + 34, -LONG * .35 + 30), 'step') for x in (-330,)]; [g.box(f, (x - 46, y - 14, z - 14), (x + 46, y + 20, z + 14), 'step') for x in (-330,) for z in (-LONG * .35 - 64, -LONG * .35 + 64)]
    # up inside the head: a landing, two flights, a landing, and the room behind the eyes
    g.tag = 'stairs'; x0 = float(way_in(-600.)[0]) - 8; a, b = x0 + 90, x0 + 90 + STAIR; c, d = b + 26, b + 26 + STAIR; y0 = -112.; mid = (y0 + LOOK) / 2; n, s = -1190., -660.; T_ = 190.; J = -1190. - STAIR
    slab(g, x0 - 30, d, door[0], door[1], y0); slab(g, x0 - 30, d, door[0], door[1], y0 + T_, False); wall(g, (x0, door[1]), (d, door[1]), y0, y0 + T_, (0, 0, -1), 'house'); wall(g, (x0, door[0]), (a, door[0]), y0, y0 + T_, (0, 0, 1), 'house'); wall(g, (b, door[0]), (d, door[0]), y0, y0 + T_, (0, 0, 1), 'house'); wall(g, (d, door[1]), (d, door[0]), y0, y0 + T_, (-1, 0, 0), 'house')
    flight(g, a, b, s, n, y0, mid); slab(g, a, d, J, n, mid); slab(g, a, d, J, n, mid + T_, False); wall(g, (a, J), (d, J), mid, mid + T_, (0, 0, 1), 'house'); wall(g, (a, J), (a, n), mid, mid + T_, (1, 0, 0), 'house'); wall(g, (d, J), (d, n), mid, mid + T_, (-1, 0, 0), 'house'); wall(g, (b, n), (c, n), mid, mid + T_, (0, 0, -1), 'house'); flight(g, c, d, n, s, mid, LOOK)
    g.tag = 'room'; front, R = -330., 430.; H = 230.; e0, e1 = LOOK + 34, LOOK + 150          # its floor, its sills and lintels
    slab(g, R, d, s, s + STAIR, LOOK); slab(g, R, d, s, s + STAIR, LOOK + T_, False); wall(g, (R, s), (c, s), LOOK, LOOK + T_, (0, 0, 1), 'house'); wall(g, (R, s + STAIR), (d, s + STAIR), LOOK, LOOK + T_, (0, 0, -1), 'house'); wall(g, (d, s), (d, s + STAIR), LOOK, LOOK + T_, (-1, 0, 0), 'house')
    back = s; slab(g, -R, R, back, front, LOOK); slab(g, -R, R, back, front, LOOK + H, False, 'house'); wall(g, (-R, back), (R, back), LOOK, LOOK + H, (0, 0, 1), 'house'); wall(g, (-R, back), (-R, front), LOOK, LOOK + H, (1, 0, 0), 'house'); wall(g, (R, back), (R, front), LOOK, LOOK + H, (-1, 0, 0), 'house', ((0, STAIR, LOOK, LOOK + T_),))
    eyes = [(R + s_ * EYE[0] - 104, R + s_ * EYE[0] + 104, e0, e1) for s_ in (-1, 1)]; wall(g, (-R, front), (R, front), LOOK, LOOK + H, (0, 0, -1), 'house', eyes)
    for s_ in (-1, 1):          # each eye's hole, out to the skin of the face, and the fire that makes it burn
        g.tag = 'eyes'; x = s_ * EYE[0]; z1 = -240.; [g.quad(f(x + u0, v0, front), f(x + u1, v1, front), f(x + u1, v1, z1), f(x + u0, v0, z1), o, 'step', 'stone' if o[1] > 0 else 'wall_nograb') for u0, v0, u1, v1, o in ((-104, e0, 104, e0, (0, 1, 0)), (-104, e1, 104, e1, (0, -1, 0)), (-104, e0, -104, e1, (1, 0, 0)), (104, e0, 104, e1, (-1, 0, 0)))]
        g.quad(f(x - 104, e0, z1 - 40), f(x + 104, e0, z1 - 40), f(x + 104, e1, z1 - 40), f(x - 104, e1, z1 - 40), (0, 0, 1), 'black', 'wall_nograb', draw=False); g.box(f, (x - 74, e0, -304), (x + 74, e0 + 16, -264), 'iron', 'wall_nograb'); g.quad(f(x - 68, e0 + 17, -300), f(x + 68, e0 + 17, -300), f(x + 68, e0 + 17, -268), f(x - 68, e0 + 17, -268), (0, 1, 0), 'glow'); g.fires.append((f(x, e0 + 16, -284), 78, 128))
    return g
def drum(g, p, q, r0, r1, mat, solid=None, n=7):
    d = (q - p) / np.linalg.norm(q - p); u = np.cross(d, (0, 0, 1.) if abs(d[2]) < .8 else (1., 0, 0)); u /= np.linalg.norm(u); v = np.cross(d, u); a = np.linspace(0, 2 * np.pi, n + 1); c = lambda o, r, t: o + (u * np.cos(t) + v * np.sin(t)) * r
    for s, t in zip(a, a[1:]): g.quad(c(p, r0, s), c(p, r0, t), c(q, r1, t), c(q, r1, s), u * np.cos((s + t) / 2) + v * np.sin((s + t) / 2), mat, solid)
def colour(P, N, L):
    """a low winter sun outside, and the more of the city's fire the further down"""
    c = L.at(P, N, 24); k = sm(150, -500, P[:, 2]) * (P[:, 1] < LOOK - 20); warm = np.array([1., .52, .24]) * (.26 + .30 * np.clip(-P[:, 2:3] / LONG, 0, 1)) * (1 + .4 * np.clip(-N[:, 2:3], 0, 1)); room = (P[:, 1] > LOOK - 20) & (P[:, 2] < -100) & (np.abs(P[:, 0]) < 1100) & (P[:, 1] < LOOK + 250); stairs = (P[:, 2] < -520) & (P[:, 0] > 400); c = c + warm * k[:, None]; return np.where((room | stairs)[:, None], c * np.array([.8, .6, .45]) + np.array([.46, .31, .20]) * (.8 + .2 * N[:, 1:2]), c)
def shape():
    if not os.environ.get('GREY'): return painted()
    import city; from concepts.heights import shape_
    g = build(); n = 64; w = W.pics(); base = w['floor'].astype(float); snow = np.clip(base / base.mean() * np.array([214, 222, 236]), 0, 255).astype(np.uint8); tooth = np.clip(w['step'].astype(float) / 172 * np.array([206, 194, 168]), 0, 255).astype(np.uint8)
    def burning(o): [o.flame(p, h, w_, tongues=1 + (w_ > 80)) for p, h, w_ in g.fires]
    def bodies(o, L):
        for who, p, k, turn in g.bodies:
            v, _, F, _ = shape_(who); v, F = city.whole_skin(v, F, 2200); a = np.radians(turn); q = v[F]; fn = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]); nn = np.zeros_like(v); [np.add.at(nn, F[:, j], fn) for j in range(3)]; nn /= np.maximum(np.linalg.norm(nn, axis=1), 1e-9)[:, None]; M = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]); X = v * k @ M.T + p; o.add('fathers', X, F, np.stack([X[F][..., 0], -X[F][..., 1]], -1) / 64, np.clip(colour(X, nn @ M.T, L), 0, 1), 'house')
    sketch.save(os.path.join(WORLD, 'places', PART, 'model'), PART, g, (60, float(land(60, ROAD_END - 150)) + 14, ROAD_END - 150), colour, sun=(-.55, .55, .62), more=dict(snow=snow, tooth=tooth), also=(burning, bodies))
def painted():
    """what's seen, from front.py, and what Link walks on, from here"""
    import front; from land import Level
    s = front.whole(); s.paint(); o = Level(os.path.join(WORLD, 'places', PART, 'model')); s.pack(o, [i for i, c in enumerate(s.charts) if not c[3].startswith('model:')]); s.flows(o); W.solids(o, s.grey)
    for P, f in s.boxes:
        for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): q = P[a]; n = np.cross(q[1] - q[0], q[2] - q[0]); q = q if n @ (q.mean(0) - P.mean(0)) > 0 else q[::-1]; o.add('boxes', q, [[0, 1, 2], [0, 2, 3]], solid=f)
    o.save(PART, (60, float(land(60, ROAD_END - 150)) + 14, ROAD_END - 150), scene='spot00', theme='kokiri'); print('  solid points', len(o.points), 'drawn triangles', sum(len(x) for q in o.objs.values() if q.get('render', True) for x in q['tris']), flush=True)
def eyes():
    """the eyes as things: a fire in each, and the light that fills them when it's stirred. A figure's model is drawn half a turn round"""
    from place import own
    turn = np.array([-1., 1., -1.]); o = own('eyefire'); [o.flame(V(x, 0, z) * turn, h, w, tongues=n) for x, z, h, w, n in ((0, 0, 104, 150, 5), (-46, 14, 78, 70, 2), (50, 12, 84, 74, 2))]; o.save('eyefire', (0, 0, 0), rim=(0., 0.))
    import front; o = own('eyeglow'); n = 64; y, x = np.mgrid[0:n, 0:n] / (n - 1.); r = np.hypot(x * 2 - 1, y * 2 - 1); im = lambda c0, c1, a: (np.clip(np.dstack([np.array(c0) + (np.array(c1) - c0) * np.clip(r, 0, 1)[..., None], a]), 0, 1) * 255).astype(np.uint8); o.mat('halo', im((1., .74, .30), (1., .34, .06), .50 * np.clip(1 - r, 0, 1) ** 1.6), 'blend', 'clamp', two=True); o.mat('lit', (np.clip(np.dstack([.78 + .22 * y, .20 + .62 * y ** 1.3, .03 + .30 * y ** 2, 0 * y + .93]), 0, 1) * 255).astype(np.uint8), 'blend', 'clamp', two=True)
    a = np.linspace(0, 2 * np.pi, 33)
    for s in (-1, 1):
        ex, ey = front.lid(a); E_ = lambda k, z, dy=0.: np.stack([s * (EYE[0] + ex * k), EYE[1] + dy + ey * k, 0 * a + z], -1); A, B = E_(.90, -249), E_(.80, -322, 20); P = np.concatenate([A, B]); i = np.arange(32)[:, None]; F = np.concatenate([i + [0, 1, 34], i + [0, 34, 33]]); uv = np.stack([np.concatenate([.5 + .5 * np.cos(a), .5 + .24 * np.cos(a)]), np.concatenate([.5 - .5 * np.sin(a), .42 - .30 * np.sin(a)])], -1); o.add('lit', P * turn, F, uv, 1., 'lit')
        c = V(s * EYE[0], EYE[1] + 6, -70); q = np.array([c + V(-230, 140, 0), c + V(230, 140, 0), c + V(230, -140, 30), c + V(-230, -140, 30)]); o.add('halo', q * turn, [(0, 1, 2), (0, 2, 3)], np.array([[0, 0], [1, 0], [1, 1], [0, 1.]]), 1., 'halo')
    o.save('eyeglow', (0, 0, 0), rim=(0., 0.)); fig = lambda n, model, at, **v: dict(id=n, prefab='scripted/figure', at=[round(float(x), 1) for x in at], facing=0, settings=dict(script='eyes', model='own/' + model, scale=1., radius=0, stands=False, shadow=0, remembered=False, values=v))
    return [fig('eye_a', 'eyefire', (-EYE[0], LOOK + 48, -276), wakes=1960, low=.34), fig('eye_b', 'eyefire', (EYE[0], LOOK + 48, -276), wakes=1960, low=.34), fig('eye_glow', 'eyeglow', (0, 0, 0), wakes=1960, low=.10, fades=True, sound='NA_SE_EV_FLAME_IGNITION')]
def write():
    begin(); y = lambda x, z: round(float(land(x, z)) + 14, 1); t = lambda z: round(float(way_in(z)[2]) + 4, 1); z = ROAD_END - 150
    sp = dict(road=BACK.arrive(), start=BACK.arrive(), ridge=dict(at=[0, y(0, 1700), 1700], facing=0), mouth=dict(at=[0, y(0, 420), 420], facing=0), throat=dict(at=[0, t(-300), -300], facing=0), hall=dict(at=[60, t(-600), -600], facing=90), city=INTO.arrive(), eyes=dict(at=[0, LOOK + 4, -520], facing=180))
    from creatures import creatures
    c = creatures('portcullis', 'gateplate', 'hobnail', 'lamellar', 'quarry', 'haul'); T = [INTO.leave('down', 'winding.gate'), BACK.leave('back', 'snow.top')] + eyes(); paths = {}
    T.append(dict(id='box', prefab='chests/big', at=[-372, LOOK + 1, -420], facing=90, settings=dict(holds='heart_piece')))          # what one climbs up to the eyes for
    T += [dict(id='snowing', prefab='air/snow', at=[0, -700, 2300], facing=160, settings=dict(count=320, size=[9000, 4000, 4480], wind=4.)), dict(id='wind', prefab='sounds/everywhere', at=[0, 0, 0], settings=dict(what='sandstorm'))] + [dict(id=f'crackle_{i}', prefab='sounds/here', at=[round(float(x), 1) for x in p], settings=dict(what='torch')) for i, p in enumerate((V(190, y(190, 420) + 150, 420), V(-190, y(-190, 1180) + 150, 1180), V(-300, t(-1000) + 80, -986)))]
    def put(who, x, y_, z_, d, says, scale=1., name=None, **v): c(T, who, (0, 0, 0), d, scale=scale, name=name or f'{who}_{len(T)}', friend='friend' in c.known[who], values=dict(says=list(says), **v)); T[-1]['at'] = [x, y_, z_]; return T[-1]
    put('portcullis', -150, y(-150, 250), 250, 195, ("...", "Gate's open.\n\nI'm the gate.")); put('gateplate', 165, y(165, 330), 330, 190, ("You walked all the way up here in\nTHAT?", "Go in if you're going in. You're\nletting the warm out."))
    put('hobnail', -330, t(-500), -500, 180, ("We're on guard.\n\nIt's warmer to be on guard in here.",)); put('lamellar', -330, t(-690), -690, 0, ("Your move.\n\nNot you.",)); put('quarry', 250, LOOK + 2, -420, 180, ("I light the eyes.\n\nSomebody comes over the ridge, I\nmake them glower. Did you jump?\n\nTell me you jumped.", "You can see everybody from up here.\nNobody ever looks up.", "The box? Somebody dropped it in the\nsnow, running.\n\nIt doesn't burn. I tried."))
    p = [[60., y(60, z_), z_] for z_ in (620, 1000, 1400, 1760)]; paths['down_the_road'] = p; k = put('haul', *p[0], 180, ("Uphill it's heavy.\n\nDownhill it's heavy and behind you.",), walks=46, watches=None); k['settings']['path'] = 'down_the_road'
    json.dump(dict(like='death_mountain_trail', music='none', time_passes=False, sees=14000, haze='#aab6cc', spawns=sp, paths=paths, things=T), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1)
