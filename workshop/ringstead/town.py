"""Ringstead: where everything stands, the land it stands on, and the light. python workshop/ringstead/place.py makes the world."""
import json, os, sys
from things import *
import buildings.form as form
from buildings.form import unit
from buildings.site import Site, bearing
from land import along, curve
sys.path.append(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'trees')); import stock
R = lambda x, z, size, seed, o=3: noise(np.stack(np.broadcast_arrays(np.asarray(x, float), 0., np.asarray(z, float)), -1), size, o, seed)
SKY = dict(sun=(.42, .78, .46), light=dict(sun_col=(.52, .52, .50), sky_col=(.92, .95, .98), bounce=(.50, .47, .43)))
# ---------------------------------------------------------------- the walls: their corners as one goes round, and what stands on each
RING = [(210, 1227), (755, 1108), (1192, 790), (1463, 271), (1487, -367), (1274, -992), (814, -1476), (142, -1700), (-555, -1629), (-1097, -1228), (-1416, -614), (-1440, 58), (-1168, 672), (-696, 1073), (-210, 1227)]
ON = {1: ('cone', 70, 292), 2: ('square', 62, 300), 3: ('stump',), 4: ('flat', 72, 284), 5: ('square', 60, 290), 6: ('hoard', 68, 276), 7: ('flat', 74, 300), 8: ('square', 62, 296), 9: ('cone', 68, 288), 10: ('flat', 70, 280), 11: ('hoard', 70, 280), 12: ('square', 64, 304), 13: ('flat', 70, 290)}
BREACH = 3
INNER = [(-1421, -534), (-614, -433), (-41, -402), (183, -402), (708, -470), (1470, -503)]          # the castle's own wall; its gate is between the third and the fourth
GATE, HINGE, LEAF, FAR = (0, 1250), 1294., 236., 1660.
GATE_TOP, SLOT = 331, 212
KEEP_AT = (-200, 74, -1134)
P0 = np.array(RING, float)
def outside(x, z):
    """how far outside the wall, below 0 inside"""
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); d = along(x, z, [[(*p, 0.) for p in RING + RING[:1]]]); c = np.zeros(x.shape, bool)
    for (x0, z0), (x1, z1) in zip(RING, RING[1:] + RING[:1]): c ^= ((z0 > z) != (z1 > z)) & (x < (x1 - x0) * (z - z0) / (z1 - z0 + 1e-9) + x0)
    return np.where(c, -d, d)
line = lambda w, *P: [(x, z, w) for x, z in curve(P)]
WAYS = [line(40, (0, 1700), (30, 1300), (0, 1108), (47, 872), (-47, 601), (-177, 412), (-71, 164), (47, -36), (71, -249), (71, -532), (160, -740), (165, -840), (100, -896)), line(30, (47, 672), (106, 483), (71, 282), (-24, 129)), line(24, (-71, 164), (-307, 100), (-520, 92), (-650, 112)), line(24, (-24, 640), (-290, 600), (-500, 628), (-690, 640)), line(26, (71, 282), (389, 223), (661, 330), (755, 412)), line(20, (496, 271), (661, 82), (732, -24)), line(20, (47, -36), (236, -48), (389, -48)), line(18, (-71, 164), (-280, -30), (-500, -62)), line(24, (71, 872), (283, 837), (519, 813), (732, 695)), line(22, (153, -732), (472, -780), (661, -839)), line(18, (106, -614), (472, -650), (732, -662)), line(16, (106, -614), (-354, -626), (-755, -780))]
ROAD = [line(42, (0, 1640), (30, 1900), (-30, 2250), (20, 2620), (-120, 3000), (-260, 3500), (200, 4600), (1200, 6500)), line(28, (20, 2560), (500, 2500), (1100, 2640), (1900, 2500), (4000, 2700))]
ALL = WAYS + ROAD
FIELDS = [((620, 1780), (1500, 2330), 12.), ((-1560, 1500), (-560, 1980), -20.), ((-1500, 2160), (-420, 2760), 8.)]
MARKET = (-47, 389)
def field_(x, z):
    """in one of the strips where something was sown: how far in, and how far across its ridges"""
    d, a = np.full(np.shape(x), -1e3), np.zeros(np.shape(x))
    for (x0, z0), (x1, z1), t in FIELDS: e = np.minimum(np.minimum(x - x0, x1 - x), np.minimum(z - z0, z1 - z)) + 22 * R(x, z, 160, 21); c = x * np.cos(np.radians(t)) + z * np.sin(np.radians(t)); a = np.where(e > d, c, a); d = np.maximum(d, e)
    return d, a
def peak(x, z, cx, cz, H, Rr, seed=3, sharp=1.3): d = np.hypot(x - cx, z - cz) + Rr * .13 * R(x, z, Rr * .42, seed, 4); k = np.clip(1 - d / Rr, 0, None); r = 1 - np.abs(R(x, z, Rr * .30, seed + 9, 4)); return H * (k ** sharp + .16 * r * np.minimum(k * 3, 1))
def height(x, z):
    x, z = np.asarray(x, float), np.asarray(z, float); o = outside(x, z); inn = sm(20, -60, o); y = inn * (30 * sm(700, -500, z) + 3.2 * R(x, z, 170, 5)); w = along(x, z, ALL); y = y - 3. * sm(14, -26, w) + 1.4 * R(x, z, 42, 6) * sm(-10, 40, w)
    k = np.hypot((x - KEEP_AT[0] - 40) / 1.08, z - KEEP_AT[2] - 40); y = y + (KEEP_AT[1] - 30) * sm(560, 390, k + 22 * R(x, z, 190, 8)) * sm(0, -30, o)
    out = sm(60, 0, -o); f, a = field_(x, z); y = y + sm(330, 900, o) * (34 * R(x, z, 1300, 3) + 12 * R(x, z, 400, 4)) + sm(20, 90, f) * 5 * np.sin(a / 58 * 6.2832); y = y - 136 * sm(38, 128, o) * sm(445, 262, o); c = np.maximum(np.abs(x) - 58, 0); y = np.where((z > HINGE + LEAF) & (z < FAR + 40), np.maximum(y, -4 - 3.2 * np.maximum(np.abs(x) - 60, 0)), y); y = np.where((z >= FAR - 40) & (z < FAR + 140), np.maximum(y, -2.5 - .5 * np.maximum(np.abs(x) - 66, 0) - 40 * sm(FAR + 60, FAR + 140, z)), y)
    far = np.hypot(x, z); y = y + 240 * sm(5200, 11000, far) * (.6 + .5 * R(x, z, 3000, 13)); p = np.maximum.reduce([peak(x, z, 900, -13800, 4300, 5600, 3), peak(x, z, -5600, -12500, 3000, 4300, 5), peak(x, z, 7200, -12000, 2700, 4600, 8), peak(x, z, 11500, -5000, 1700, 4000, 9), peak(x, z, -11500, -3000, 1500, 4200, 12)]); return np.where(p > 0, np.maximum(y, p - 60), y)          # where there's no mountain it mustn't hold the moat's bed up
at_y = lambda x, z: float(height(np.array(float(x)), np.array(float(z))))
WATER = -60.
LITTER = [(944, 389, 210, .8), (755, -579, 230, .8), (-826, 672, 150, .5), (-398, 313, 130, .4), (1062, 23, 110, .7), (755, 719, 150, .6)]
def drab(o, k=.60, dim=.88): c = o[0]; m = c.mean(-1, keepdims=True); return (m + (c - m) * k) * np.array([.98, .96, .92]) * dim, o[1]
@skin
def fen(q, far=False, **_):
    """the ground: thin grass, what's been trodden to mud, ruts with water in them, stones round the market cross"""
    x, y, z = q.P[..., 0], q.P[..., 1], q.P[..., 2]; k = .34 if not far else .30; U, V = x * k, z * k; n1, n2, n3 = q.n(230, 3, 1101), q.n(38, 3, 1102), q.n(110, 3, 1103); L = lambda n, a=1.: land.lay(n, U * a, V * a, n1); o = drab(L('dry')); o = land.over(o, drab(L('grass'), .52), sm(-.6, .5, n1 + .4 * n2)); o = (o[0] * (1 + .10 * n3)[..., None], o[1]); w = along(x, z, ALL); out = outside(x, z); inside = sm(10, -30, out)
    mud = L('soil'); mud = (mud[0] * (1.04 + .10 * n3 + .05 * n2)[..., None] * np.array([1., .97, .92]), mud[1]); m = sm(105, 6, w + 34 * n2 + 40 * n3) * inside * .9; m = np.maximum(m, sm(30, -14, w + 16 * n2)); m = np.maximum(m, inside * sm(.15, 1.1, n3 + .5 * n2) * .85); o = land.over(o, mud, m)
    if not far:
        d = np.hypot(x - MARKET[0], z - MARKET[1]); c = land.lay('cobble', x * .42, z * .42, n1); o = land.over(o, drab(c, .5, .92), sm(190, 120, d + 26 * n2) * sm(1.1, -.2, n3 + .5 * n2)); c = sm(6, -10, np.maximum(np.abs(x - 30) - 60, np.abs(z - 1180) - 90) + 10 * n2); o = land.over(o, drab(land.lay('cobble', x * .42, z * .42, n1), .5, .9), c * sm(1.2, 0., n3))
        rut = np.exp(-((np.abs(w + 25) - 0) / 3.8) ** 2) * sm(-1.1, .3, q.n(90, 3, 1104)); o = (o[0] * (1 - .42 * rut)[..., None], o[1] - 1.8 * rut); p = sm(.98, 1.16, q.n((62, 40, 62), 3, 1105) + .10 * n2 + .55 * sm(0, -26, w) + .15 * inside) * sm(16, -6, w) * sm(.8, .95, land.normals(q.P)[..., 1]); rim = sm(.80, .98, q.n((62, 40, 62), 3, 1105) + .10 * n2 + .55 * sm(0, -26, w) + .15 * inside) * sm(20, 0, w); o = (o[0] * (1 - .34 * rim)[..., None], o[1] * (1 - .8 * p)); sky = ramp(.52 + .10 * q.n(60, 2, 1106) + .05 * q.n((5, 5, 14), 2, 1107), '#2f3433', '#4a5253', '#6c767a', '#8f999d', '#b4bcbe'); o = (mix(o[0], sky, p * .86), o[1])
        for a, c, r, s in LITTER: g = sm(r, r * .3, np.hypot(x - a, z - c) + 30 * n2 + 20 * n3) * s * sm(-.5, .8, q.n(26, 3, 1108)); cd, hd = SKIN['dung'](q); o = land.over(o, (cd, hd), g)
        f, a = field_(x, z); s = np.sin(a / 58 * 6.2832); g = sm(0, 34, f); st = drab(L('dry', 1.2), .5, .98); row = land.over(st, mud, sm(.4, -.5, s + .5 * n2)); o = land.over(o, row, g)
        b = sm(-26, -52, y + 6 * n2) * sm(20, 40, out); o = land.over(o, (mud[0] * .82, mud[1]), b); o = (o[0] * (1 - .55 * sm(WATER + 4, WATER - 44, y))[..., None], o[1])
    N = land.normals(q.P); st = sm(.84, .68, N[..., 1] + .06 * n2) * sm(10, 60, out if not far else 0 * out + 99); r = SKIN['rock'](q, pal='field'); o = land.over(o, (r[0], np.broadcast_to(r[1], x.shape)), st * (y > -30))
    if far:
        g = np.linalg.norm(np.gradient(q.P, axis=0), axis=-1); fk = sm(9, 34, g) * sm(.90, .76, N[..., 1]); b = noise(q.P, (520, 300, 520), 4, 773); r = 1 - np.abs(noise(q.P, (900, 1500, 900), 3, 774)) * 1.6; o = (mix(o[0], ramp(.42 + .15 * b + .15 * r, *STONE['keep']), fk), o[1] * (1 - fk)); m = sm(-160, 200, y - 2300 + 150 * n1 + 60 * n2) * sm(.5, .7, N[..., 1]); w_ = skins.snow_(q); o = land.over(o, (w_[0] * .86, w_[1]), m); o = (o[0] * (1 - .25 * sm(2200, 4200, np.hypot(x, z)) * sm(-.1, .5, q.n(700, 3, 1109)))[..., None], o[1])
    return o
fen.fine = 1
# ---------------------------------------------------------------- how it's put together
X0, X1, Z0, Z1, STEP = -2040, 2040, -2080, 3000, 40.
PIT = dict(at=(-826., 418.), turn=40., half=(24., 37.), cells=(29, 61, 3), deep=122.)          # the open grave: half as wide and long as it is, and the squares of ground it takes
def pit():
    """the ground round the grave's four sides: (points as (x, z), triangles), the same edge as the squares' it stands in for, and the hole's edge going round"""
    from scipy.spatial import Delaunay
    i, j, n = PIT['cells']; q = np.arange(n + 1) * STEP; X, Z = np.meshgrid(X0 + i * STEP + q, Z0 + j * STEP + q); M = yaw(PIT['turn']); W, L = PIT['half']; at = vec(PIT['at'][0], 0, PIT['at'][1]); e = [(x, -L) for x in np.linspace(-W, W, 5)[:-1]] + [(W, z) for z in np.linspace(-L, L, 7)[:-1]] + [(x, L) for x in np.linspace(W, -W, 5)[:-1]] + [(-W, z) for z in np.linspace(L, -L, 7)[:-1]]
    R_ = np.array([M @ vec(x, 0, z) + at for x, z in e])[:, [0, 2]]; P = np.stack([X.ravel(), Z.ravel()], 1); l = (np.stack([P[:, 0], 0 * P[:, 0], P[:, 1]], 1) - at) @ M; P = P[(np.abs(l[:, 0]) > W + 6) | (np.abs(l[:, 2]) > L + 6)]; A = np.concatenate([R_, P]); T = Delaunay(A).simplices; c = A[T].mean(1); l = (np.stack([c[:, 0], 0 * c[:, 0], c[:, 1]], 1) - at) @ M; return A, T[(np.abs(l[:, 0]) > W) | (np.abs(l[:, 2]) > L)], R_
class Town(Site):
    def __init__(s):
        super().__init__('ringstead', ground=height, weather=dict(moss=.14, green=.40, damp=.55, grime=.45), **SKY); s.extra = []; s.woods = []; s.n_ = 0; s.dim = .80; s.places = {}; s.mine = {}
    def at(s, b, x, z, turn=0., name=None, y=None, sink=3., weather=None, inside=None, foot=None):
        """it stands there. foot: how far round it the ground is looked at, so that no corner of it hangs in the air"""
        if y is None: f = foot or 0.; y = min(at_y(x + a * f, z + c * f) for a in ((0,) if not f else (-1, 0, 1)) for c in ((0,) if not f else (-1, 0, 1)))
        s.n_ += 1; n = name or f't{s.n_}'; s.places[n] = (x, y, z, turn); return s.put(both(b), (x, y - sink, z), turn, n, weather, inside=inside, gone=inside is None)
    def tree(s, kind, i, x, z, turn=0., size=1., name=None, sink=6.):
        """one grown by workshop/trees: here only what throws its shadow and what one bumps into, both unseen (`wood` draws them)"""
        s.at(stock.cast(Build(1), kind, i, size), x, z, turn, name, sink=sink); y = s.places[name or f't{s.n_}'][1] - sink; s.woods.append((kind, i, x, y, z, turn, size)); return s
    def wood(s, world):
        w = stock.Wood(world, dict(dead=3, pollard=3)); g = np.random.default_rng(6); [w.plant(*q, s.dim * g.uniform(.88, 1.06) * np.array([1., .97, .93])) for q in s.woods]; return w
    def ground_(s):
        nx, nz = round((X1 - X0) / STEP), round((Z1 - Z0) / STEP); g = Build(5); k = 11; dn = .78; pi, pj, pn = PIT['cells']
        for i in range(0, nx, k):
            for j in range(0, nz, k):
                w, h = min(k, nx - i), min(k, nz - j); a, c = X0 + i * STEP, Z0 + j * STEP; g.add(Chart(lambda u, v, a=a, c=c, w=w, h=h: (lambda x, z: np.stack([x, height(x, z), z], -1))(a + u * w * STEP, c + v * h * STEP), (w * STEP, h * STEP), 'fen', np.linspace(0, 1, w + 1), np.linspace(0, 1, h + 1), solid='ground', wear=0, dens=dn, skip=[((pi - i) / w, (pi + pn - i) / w, (pj - j) / h, (pj + pn - j) / h)]))
        o = lambda a, e: a + np.sign(e - a) * 14000 * np.linspace(0, 1, 23)[1:] ** 2.2 + 0; ax = np.concatenate([o(X0, -1e6)[::-1], np.linspace(X0, X1, nx + 1), o(X1, 1e6)]); az = np.concatenate([o(Z0, -1e6)[::-1], np.linspace(Z0, Z1, nz + 1), o(Z1, 1e6)]); ux, uz = np.linspace(0, 1, len(ax)), np.linspace(0, 1, len(az)); m = 22
        # further out it's coarse, and each strip has a picture of its own, or the fine part would eat it up
        for i0, i1, j0, j1 in ((0, m, 0, len(az) - 1), (m + nx, len(ax) - 1, 0, len(az) - 1), (m, m + nx, 0, m), (m, m + nx, m + nz, len(az) - 1)):
            A, C = ax[i0:i1 + 1], az[j0:j1 + 1]; u, v = np.linspace(0, 1, len(A)), np.linspace(0, 1, len(C)); size = lambda n: min(2000, n * 17) / form.DENS; g.add(Chart(lambda p, q, A=A, C=C, u=u, v=v: (lambda x, z: np.stack([x, height(x, z), z], -1))(np.interp(p, u, A), np.interp(q, v, C)), (size(len(A)), size(len(C))), 'fen', u, v, wear=0, dens=1., far=True))
        A, T, E = pit(); o, e = np.array([X0 + pi * STEP, Z0 + pj * STEP]), pn * STEP; g.add(Chart(lambda u, v: (lambda x, z: np.stack([x, height(x, z), z], -1))(o[0] + u * e, o[1] + v * e), (e, e), 'fen', polys=[((A[t] - o) / e).tolist() for t in T], solid='brink', wear=0, dens=dn * 1.5))
        s.add(g, np.eye(3), vec(0, 0, 0), vec(0, 0, 0), dict(moss=0, sand=0, snow=0, green=0), 'ground')
        # the grave's own sides, down to where it's too dark to see
        b = Build(81); m = vec(PIT['at'][0], 0, PIT['at'][1]); D = PIT['deep']
        for k in range(4):
            q = E[[(i + (0, 4, 10, 14)[k]) % len(E) for i in range((5, 7, 5, 7)[k])]]; n = len(q); l = np.hypot(*(q[-1] - q[0])); f = lambda u, v, q=q, n=n: (lambda x, z: np.stack([x, height(x, z) * (1 - v) + (y0 - D) * v, z], -1))(np.interp(u, np.linspace(0, 1, n), q[:, 0]), np.interp(u, np.linspace(0, 1, n), q[:, 1])); y0 = at_y(*PIT['at']); P = f(np.array([0., 1, 0]), np.array([0., 0, 1])); c = np.cross(P[2] - P[0], P[1] - P[0]) @ (m - P[0]); us = np.linspace(0, 1, n)
            b.add(Chart(f if c > 0 else (lambda u, v, f=f: f(1 - u, v)), (l, D), 'earth', us, (0, .5, 1), solid='wall_nograb'))
        M = yaw(PIT['turn']); W, L = PIT['half']; p = [M @ vec(x, 0, z) + m + [0, y0 - D, 0] for x, z in ((-W, -L), (W, -L), (-W, L))]; b.flat(p[0], p[1] - p[0], p[2] - p[0], 'black', wear=0, solid='ground'); s.add(b, np.eye(3), vec(0, 0, 0), m, dict(moss=0, sand=0, snow=0, green=0), 'pit'); return s
    def walls(s):
        q = [np.array(p, float) for p in RING]; b_ = lambda a, c: (lambda n: (np.degrees(np.arctan2(n[0], n[1])), n))((lambda t: np.array([t[1], -t[0]]) * (1 if np.array([t[1], -t[0]]) @ ((a + c) / 2) > 0 else -1))((c - a) / np.hypot(*(c - a))))
        for i, (a, c) in enumerate(zip(q, q[1:])): t, n = b_(a, c); L = float(np.hypot(*(c - a))); m = (a + c) / 2 + n * 22; s.at(breach(L - 20) if i == BREACH else curtain(L, i + 1), m[0], m[1], t, f'wall{i}', 0, 0, dict(moss=.03, green=.14) if i == BREACH else None)
        for i, k in ON.items(): p = q[i]; t = np.degrees(np.arctan2(p[0], p[1])); s.at(stump() if k[0] == 'stump' else squaretower(k[1], k[2], i) if k[0] == 'square' else roundtower(k[1], k[2], i, k[0]), p[0], p[1], t if k[0] != 'stump' else -60, f'tower{i}', 0, 0)
        s.at(gatehouse(), *GATE, 0, 'gatehouse', 0, 0); I = [np.array(p, float) for p in INNER]; y = 24
        for i, (a, c) in enumerate(zip(I, I[1:])):
            if i == 2: continue
            t = c - a; L = float(np.hypot(*t)); n = np.array([-t[1], t[0]]) / L; m = (a + c) / 2 + n * 22; s.at(curtain(L + 16, 40 + i, 196., plain=False), m[0], m[1], np.degrees(np.arctan2(n[0], n[1])), f'inner{i}', y - 10, 0)
        s.at(squaretower(52, 236, 31), -614, -433, 4, 'innert0', y, 0); s.at(roundtower(60, 226, 32, 'flat'), 708, -470, 0, 'innert1', y, 0); s.at(innergate(), 71, -402, 0, 'innergate', 25, 0); return s
    def houses(s):
        A = s.at
        A(row(), 467, 1002, -165.5, 'row', foot=60); A(alehouse(), 407, 530, -84, 'alehouse', inside='alehouse', foot=90); A(tallhouse(), -354, 782, 82, 'tallhouse', foot=60); A(smithy(), -469, 407, 78, 'smithy', foot=60); A(church(), -806, 134, 96, 'church', inside='church', foot=80); A(barn(), 944, 389, -70, 'barn', foot=100); A(longhouse(), -798, 714, 139.5, 'longhouse', inside='longhouse', foot=90); A(cot(), 570, 30, -72, 'cot', inside='cot', foot=70); A(blackhouse(), -575, -130, 58, 'blackhouse', inside='blackhouse', foot=80); A(burnt(), 890, -175, -38, 'burnt', foot=60); A(bakehouse(), 389, -249, -28, 'bakehouse', foot=70); A(cot2(), -1015, -296, 72, 'cot2', foot=70)
        A(keep(), KEEP_AT[0], KEEP_AT[2], 0, 'keep', KEEP_AT[1], 2, inside='keep'); A(hallrange(), 905, -990, -72, 'hallrange', foot=80); A(stable(), 845, -636, 176, 'stable', foot=60); A(dovecote(), -944, -862, 60, 'dovecote', foot=50); return s
    def standing(s):
        A = s.at; from objects.roster import make as O
        A(cross(), *MARKET, 20, 'cross'); A(well(), 130, 164, 24, 'well'); A(pillory(), 24, 562, 190, 'pillory'); A(stallwreck(), -268, 236, 84); A(stallwreck(), -262, 428, 98); A(noticepost(), -151, 884, 28, 'notice'); A(deadcart(), 231, 787, -40); A(gibbet(), -150, 2070, 200, 'gibbet'); A(sty(), 1140, -40, -130, 'sty', foot=30, weather=dict(moss=.02, green=.12)); A(rick(), 732, 769, 0); A(rick(3612), 880, 802, 70); A(scaffold(), -1410, -296, 90, 'scaffold', foot=40); A(line_(), -790, -186, 70, 'washing'); A(line_(), 224, -20, 88)
        [A(firebasket(), x, z) for x, z in ((-118, 1062), (128, 1056), (-52, -522), (194, -528))]; A(graves_(), -988, 392, 20, 'graves', foot=30); A(graves_(seed=3624), -1162, 330, 75, foot=30); A(graves_(((-50, 0), (0, 5), (48, -3), (-22, 90)), 3626), -1262, 166, 70, foot=30); A(newgrave(), -826, 418, 40, 'newgrave'); s.tree('dead', 1, -1038, 341, 30, 1.25, 'yew'); s.tree('dead', 2, 345, 90, -20, .95); s.tree('dead', 3, 1133, -201, 35, .9); s.tree('pollard', 1, -742, -346, 10, .95)
        A(smoulder(), 661, 589, 0, 'smoulder'); A(withers(), -1133, -72, 80, foot=20); A(withers(3640), -755, -614, 6, foot=20); A(withers(3641), -755, -744, 4, foot=20); A(withers(3642), 700, -230, 80); A(sacks_(), 781, 214, 60); A(sacks_(2, 3636), 555, -744, 0); A(ladder_(), -826, -492, 4); A(bench_(), -320, 36, 8); A(bench_(), 236, 653, -86); [A(duckboards(L, w, 3650 + i), x, z, t, weather=dict(moss=0, green=.06)) for i, (x, z, t, L, w) in enumerate(((22, 1010, 176, 150, 58), (-18, 80, 150, 130, 54), (62, -140, 172, 170, 56), (163, -790, 178, 110, 56)))]
        A(aged(O('dummy')), 389, -980, 200, 'dummy'); A(aged(O('targets')), 555, -1122, -120); A(aged(O('cart')), 566, -721, 60); A(aged(O('barrow')), -661, 495, 30); A(aged(O('choppingblock')), -556, 700, 0); A(aged(O('coop')), -520, 936, 150); A(aged(O('grindstone')), -337, 164, 80) ; A(aged(O('buckets')), 224, 164, 10); A(aged(O('haybale')), 742, -650, 100); A(aged(O('scarecrow')), 1040, 2040, 160); A(aged(O('scarecrow')), -960, 2480, 60); A(aged(O('milestone')), 86, 2540, 200, 'milestone')
        [A(heap_(sd, k), x, z, t, weather=dict(moss=.02, green=.12)) for x, z, t, k, sd in ((1355, 12, 0, 1.2, 1), (1355, -138, 60, .9, 2), (1300, 140, 20, .8, 3), (40, -1324, 0, 1.3, 4), (90, -1224, 80, .9, 5), (-1344, -426, 0, .8, 6))]
        # out in the fields
        A(cot('ash', 3108, True, 'one', .95), -520, 2070, 40, 'farcot', foot=70); [s.tree('dead', i % 3 + 1, x, z, (i * 31) % 80 - 40, k * 1.15) for i, (x, z, k) in enumerate(((430, 1760, 1.2), (-330, 2430, 1.1), (1640, 2160, 1.3), (-1640, 2060, 1.2), (300, 2300, .9), (1560, 1560, 1.), (-1720, 1020, 1.1)))]; [s.tree('pollard', i % 3 + 1, x, z, (i * 37) % 80 - 40, .86 + .07 * (i * 5 % 4)) for i, (x, z) in enumerate(((330, 1652), (560, 1596), (-300, 1660), (-560, 1590), (-840, 1420), (900, 1420), (1700, 900), (-1640, 700), (-1800, 140)))]
        q = Build(77); P = [(620, 1760), (620, 2050), (700, 2340), (1000, 2352), (1500, 2352)]; [hurdle(q, a, c, 40, R_(q, -4, 4)) for a, c in zip(P, P[1:])]; P = [(-540, 1480), (-540, 1720), (-548, 1990), (-900, 2000)]; [hurdle(q, a, c, 40, R_(q, -4, 4)) for a, c in zip(P, P[1:])]; P = [(-661, 330), (-708, 530), (-850, 601)]; s.lay(q)
        q = Build(78); P = [(-755, 365), (-720, 490), (-800, 560), (-930, 528)]; [hurdle(q, a, c, 34, R_(q, -3, 3)) for a, c in zip(P, P[1:])]; P = [(661, 530), (755, 648), (661, 719)]; [hurdle(q, a, c, 34, 2) for a, c in zip(P, P[1:])]; s.lay(q)
        b = Build(79); z0, z1 = HINGE + LEAF, FAR; b.flat((-66, 0, z0), (132, 0, 0), (0, 0, z1 - z0 + 40), 'slabfloor', pal='field', solid='stone'); b.wall((66, z0), (-66, z0), -160, 0, BO); [b.wall(*(((66, z1 + 40), (66, z0)) if e > 0 else ((-66, z0), (-66, z1 + 40))), -160, 0, BO) for e in (-1, 1)]; [b.beam((e * 72, 16, z0), (e * 72, 12, z1 - 10), 16, 34, (0, 1, 0), BO, end=SL, solid='wall_nograb') for e in (-1, 1)]; [b.beam((e * 74, 58, z0 + 12), (e * 74, -160, z0 + 12), 26, 26, (0, 0, 1), CO, end=SL, solid='wall_nograb') for e in (-1, 1)]; s.at(b, 0, 0, y=0, sink=0, name='causeway'); return s
    def lay(s, b, y=None):
        """fences: made as if the land were level, then let down on to it"""
        warp(b, lambda P: P + np.stack([0 * P[..., 0], height(P[..., 0], P[..., 2]), 0 * P[..., 0]], -1)); return s.at(b, 0, 0, y=0, sink=0)
    def edge(s):
        """as far as one can go, unseen"""
        a = 1980; P = [(-a, -1500), (-1300, -2030), (1300, -2030), (a, -1500), (a, 2500), (1250, 2930), (-1250, 2930), (-a, 2500)]; b = Build(80)
        for (x0, z0), (x1, z1) in zip(P, P[1:] + P[:1]): b.flat((x0, 700, z0), (x1 - x0, 0, z1 - z0), (0, -1000, 0), 'black', draw=False, two=True, solid='wall_nograb'); b.flat((x1, 700, z1), (x0 - x1, 0, z0 - z1), (0, -1000, 0), 'black', draw=False, two=True, solid='wall_nograb')
        return s.add(b, np.eye(3), vec(0, 0, 0), vec(0, 0, 0), None, 'edge')
    def grass(s):
        """tufts in masses, reeds along the water"""
        from vale import picture; g = np.random.default_rng(3); n = 30000; x, z = g.uniform(X0, X1, n), g.uniform(Z0, Z1, n); o = outside(x, z); y = height(x, z); w = along(x, z, ALL); f, _ = field_(x, z); near = np.min([np.hypot(x - p[0], z - p[2]) - r for p, r in s.clear()], 0); P = ('#1a1c10', '#3a3d22', '#5d5e36', '#838055', '#aaa47c'); k = (R(x, z, 210, 31) > .25) & (w > 46) & (near > 0) & (np.abs(y - WATER) > 14) & (o < -60) & (R(x, z, 110, 1103) < .3) & (z > -1500); s.cards(x[k][:900], z[k][:900], y[k][:900], (34, 22), 'tall', P)
        k = (R(x, z, 260, 32) > .05) & (w > 60) & (near > 0) & (o > 350) & (f < -10); s.cards(x[k][:3200], z[k][:3200], y[k][:3200], (52, 34), 'tall', P); k = (f > 30) & (R(x, z, 200, 33) > 0); s.cards(x[k][:900], z[k][:900], y[k][:900], (30, 26), 'tall', ('#2a2414', '#5a4e2c', '#8c7c4c', '#b09e6c', '#cfc094'))
        a = np.linspace(0, 6.283, 4000); n = 9000; x, z = g.uniform(-2000, 2000, n), g.uniform(-2050, 1720, n); y = height(x, z); o = outside(x, z); k = (np.abs(y - WATER - 2) < 11) & (R(x, z, 170, 34) > -.15) & (np.abs(x) > 120); s.cards(x[k][:1500], z[k][:1500], y[k][:1500], (30, 58), 'tall', ('#1c1e12', '#41432a', '#6b6a44', '#94906a', '#bcb696')); return s
    def clear(s):
        """what's in the way of grass, and how far round it"""
        r = dict(row=230, alehouse=210, tallhouse=150, smithy=230, church=300, barn=290, longhouse=250, cot=140, blackhouse=190, burnt=170, bakehouse=210, cot2=140, keep=330, hallrange=240, stable=220, farcot=140, cross=110, well=80, innergate=150); return [(s.places[n], q) for n, q in r.items()]
    def cards(s, x, z, y, size, pic, pal, sink=3, seed=1):
        from vale import picture
        r = np.random.default_rng(seed + len(s.extra)); m = len(x); P = np.stack([x, y, z], 1); a = r.uniform(0, np.pi, m); k = r.uniform(.7, 1.25, m)[:, None]; V = []
        for t in (0, np.pi / 2): d = np.stack([np.cos(a + t), 0 * a, np.sin(a + t)], 1) * size[0] / 2 * k; V.append(np.stack([P - d + k * [0, size[1], 0], P + d + k * [0, size[1], 0], P + d - [0, sink, 0], P - d - [0, sink, 0]], 1))
        V = np.concatenate(V).reshape(-1, 3); i = np.arange(0, len(V), 4)[:, None]; F = np.concatenate([i + [0, 1, 2], i + [0, 2, 3]]); C = np.repeat(np.tile(r.uniform(.80, 1., m), 2), 4)[:, None] * np.ones(3) * s.dim; s.extra.append((pic + str(len(s.extra)), V, F, np.tile([[0, 0], [1, 0], [1, 1], [0, 1.]], (len(V) // 4, 1)), C, picture(pic, pal), 'cutout', None, 1.)); return s
    def smoke(s, p, size, n=6, c=(.62, .63, .64), lean=(.55, -.2), opacity=.5):
        from vale import picture
        p = np.array(p, float); V = []; r = np.random.default_rng(len(s.extra))
        for i in range(n):
            q = size * (.35 + .22 * i)
            for t in (0, np.pi / 2): a = t + r.uniform(-.3, .3); d = vec(np.cos(a), 0, np.sin(a)) * q; v = vec(0, q * .72, 0); V += [p - d + v, p + d + v, p + d - v, p - d - v]
            p = p + [q * lean[0], q * .8, q * lean[1]]
        i = np.arange(0, len(V), 4)[:, None]; s.extra.append((f'smoke{len(s.extra)}', np.array(V), np.concatenate([i + [0, 1, 2], i + [0, 2, 3]]), np.tile([[0, 0], [1, 0], [1, 1], [0, 1.]], (len(V) // 4, 1)), np.array(c, float), picture('mist'), 'blend', None, opacity)); return s
    def moat(s):
        from vale import picture
        n = 30; X, Z = np.meshgrid(np.linspace(X0, X1, n), np.linspace(Z0, 1760, n)); V = np.stack([X.ravel(), 0 * X.ravel() + WATER, Z.ravel()], 1); F = np.array([t for i in range(n - 1) for j in range(n - 1) for t in ((i * n + j, i * n + j + n, i * n + j + n + 1), (i * n + j, i * n + j + n + 1, i * n + j + 1))]); m = V[F].mean(1); o = outside(m[:, 0], m[:, 2]); F = F[(o > -120) & (o < 520)]; s.extra.append(('moat', V, F, V[:, [0, 2]] / 460, .92, picture('pond', ('#15180f', '#282d1f', '#414734', '#646a52', '#969a82'))[..., :3], 'opaque', (0, 0), 1.)); s.pond = (V, F); return s
    # ---------------------------------------------------------------- what moves, the paint, the file
    def model(s, n, b, at, turn=0., hard=()):
        """a part that's a thing of its own, painted as it lies there. hard: ((x0, y0, z0, x1, y1, z1), what it's like to stand on)"""
        at = vec(*at); s.mine[n] = (at, turn, hard); s.add(both(b), yaw(turn), at, at, None, 'model:' + n); return s
    def one(s, i, c, wt, base, P, N, w, h, sky, near, sun_):
        if s.charts[i][3] == 'model:drawbridge' and N[..., 1].mean() < -.5: N = np.broadcast_to(unit(vec(0, .25, 1)), P.shape); sky = np.full_like(sky, .62); near = np.maximum(near, .8)      # its underside stands upright until it's let down, and after that nobody sees it
        return super().one(i, c, wt, base, P, N, w, h, sky, near, sun_)
    def paint(s): import paints; return paints.shared(s)
    def shape(s, path, start=(0, 0, 0)):
        from land import Level
        s.paint(); L = Level(path); s.pack(L, [i for i, c in enumerate(s.charts) if not c[3].startswith('model:')]); s.flows(L); W = os.path.dirname(os.path.dirname(os.path.dirname(path)))
        models(s, W)
        for i, (c, _, _, name) in enumerate(s.charts):
            if not c.draw and c.solid: V, F, uv = s.meshes[i]; L.add(name + '_solid', V, F, solid=c.solid)
        for P, f in s.boxes:
            for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): q = P[a]; m = np.cross(q[1] - q[0], q[2] - q[0]); L.add('boxes', q if m @ (q.mean(0) - P.mean(0)) > 0 else q[::-1], [[0, 1, 2], [0, 2, 3]], solid=f)
        L.save(s.name, start, **s.wood(W).k); print(f'{s.name}: {len(L.points)} solid points', flush=True); return s
    def flows(s, L):
        super().flows(L)
        for n, V, F, uv, c, im, alpha, scroll, op in s.extra: L.mat(n, im, alpha, 'repeat' if scroll else 'clamp', opacity=op, two=alpha != 'opaque', scroll=scroll if scroll and any(scroll) else None); L.add(n, V, F, uv, c, n)
        # the game makes a box of each patch of water that hangs together: one round the whole moat would fill the open grave as well
        (x, z), r = PIT['at'], 150; V = s.pond[0][np.unique(s.pond[1])]; (a, y, c), (b, _, d) = V.min(0), V.max(0)
        for i, (x0, x1, z0, z1) in enumerate(((a, x - r, c, d), (x + r, b, c, d), (x - r + 1, x + r - 1, c, z - r), (x - r + 1, x + r - 1, z + r, d))): L.add(f'water{i or ""}', [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]], [[0, 2, 1], [0, 3, 2]], solid='water')
def models(s, W):
    """the parts that are things of their own (`model`), each into a file"""
    from land import Level
    for n, (at, turn, hard) in s.mine.items():
        q = os.path.join(W, 'models', 'ringstead_' + n); os.makedirs(os.path.dirname(q), exist_ok=True); D = Level(q); s.pack(D, [i for i, c in enumerate(s.charts) if c[3] == 'model:' + n], at, turn)
        for (x0, y0, z0, x1, y1, z1), k in hard:
            P = np.array([[x, y, z] for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)], float) * [-1, 1, -1]; P = P[[4, 5, 6, 7, 0, 1, 2, 3]]; P = P[[1, 0, 3, 2, 5, 4, 7, 6]]
            for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): f = P[a]; m = np.cross(f[1] - f[0], f[2] - f[0]); D.add('solid', f if m @ (f.mean(0) - P.mean(0)) > 0 else f[::-1], [[0, 1, 2], [0, 2, 3]], solid=k)
        D.save('', (0, 0, 0), theme='kakariko'); json.dump(dict(about='Written by workshop/ringstead. This file only gives its name: building it in the editor replaces the model by a box.', theme='kakariko', parts=[dict(box=[4, 4, 4], material='kakariko:wall')]), open(q + '.json', 'w'), indent=1)
def heap_(seed, k): b = Build(seed); return heap(b, 0, 0, k, seed)
def town():
    s = Town(); s.ground_(); s.walls(); s.houses(); s.standing(); s.edge(); s.model('drawbridge', bridge(LEAF), (0, 0, HINGE), 180, [((-56, -14, -LEAF, 56, 0, 0), 'wood')]); s.model('chain', chain(2, 15.), (0, 90, HINGE + 110)); return s
def dress(s):
    """what needs no paint"""
    s.moat(); s.grass(); p = s.places
    def over(n, local, size, many=6, **k): x, y, z, t = p[n]; q = yaw(t) @ vec(*local) + vec(x, y, z); return s.smoke(q, size, many, **k)
    over('longhouse', (-118, 292, 0), 46); over('alehouse', (-122, 420, -30), 52, opacity=.6); over('blackhouse', (0, 244, 0), 50); over('smithy', (132, 244, -74), 54, c=(.42, .42, .43), opacity=.65); over('row', (20, 262, 0), 40); over('smoulder', (0, 30, 0), 50, 8, opacity=.7); over('cot', (0, 250, 0), 40, opacity=.35); return s
