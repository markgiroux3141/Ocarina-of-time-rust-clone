"""What stands in the Whorl, and what moves in it. A mesh is (points, normals, corners, uv, picture, tint); x east, y up, z south."""
from build import *
from shape import *
from shape import tube as coil
from paint import lit_at, GLOWS, POOL, TEAL
from land import Level
import clay, pictures
from mesh import tube, quad, move, norm, ball, card
r_ = lambda s: np.random.default_rng(s)
compass = lambda v: float(np.degrees(np.arctan2(v[0], -v[2])) % 360)
def floor_at(p): p = np.asarray(p, float); return np.array([p[0], float(far_floor(p[None])[0]), p[2]])
def stand(t, u=0., up=0.): return floor_at(at(t, u)) + [0, up, 0]
def right(ms):
    """triangles the right way round for their normals"""
    o = []
    for V, N, F, U, m, t in ms: V, N, F, U = np.asarray(V, float), np.asarray(N, float), np.array(F), np.array(U, float); c = V[F]; b = (np.cross(c[:, 1] - c[:, 0], c[:, 2] - c[:, 0]) * N[F].sum(1)).sum(1) < 0; F[b] = F[b][:, ::-1]; U[b] = U[b][:, ::-1]; o.append((V, N, F, U, m, t))
    return o
def drum(x, z, r, h, y, sides=9): a = np.linspace(0, TAU, sides + 1)[:-1]; V = np.array([[x + r * np.cos(q), y_, z + r * np.sin(q)] for y_ in (y, h) for q in a]); s = sides; return V, np.array([t for i in range(s) for t in ((i, s + i, s + (i + 1) % s), (i, s + (i + 1) % s, (i + 1) % s))] + [(s, s + i + 1, s + i) for i in range(1, s - 1)])
def put(o, obj, ms, L, gain=1.25, shade=None):
    ms = right(ms)
    if not ms: return
    P, N = np.concatenate([m[0] for m in ms]), np.concatenate([m[1] for m in ms]); C = np.clip((lit_at(L, P, N) if shade is None else np.ones(P.shape) * shade) * gain, 0, 1); i = 0
    for V, N, F, U, m, t in ms: c = C[i:i + len(V)]; i += len(V); o.add(obj, V, F, U, np.clip(c * t, 0, 1), m)
# ---------------------------------------------------------------- shapes
def shroom(c, h, r, seed, m='cap'):
    g = r_(seed); b = g.normal(0, .12, 2) * h; top = np.array([b[0], h, b[1]]); o = tube([(0, -8, 0), (b[0] * .3, h * .5, b[1] * .3), top], [r * .24, r * .15, r * .18], 7, 'gills', (1, 40.), caps=False); a = np.linspace(0, 1, 6); R_ = np.sin(a * np.pi / 2) * r; Y = h + r * .62 * np.cos(a * np.pi / 2) - 2
    V, N, F, U, *_ = tube(np.stack([0 * Y + top[0], Y, 0 * Y + top[2]], 1)[::-1], np.maximum(R_[::-1], .3), 11, m, (2, r * 1.25), caps=False)[0]; N = norm(V - top + [0, r * .2, 0]); U = np.stack([U[..., 0], 1 - U[..., 1]], -1); o.append((V, N, F, U, m, 1.)); q = np.linspace(0, TAU, 12); V = np.array([[top[0] + r * np.cos(x), h - 2, top[2] + r * np.sin(x)] for x in q] + [[top[0], h + 3, top[2]]]); o.append((V, np.tile([0, -1., 0], (13, 1)), np.array([(i, i + 1, 12) for i in range(11)]), np.array([[(i / 3, 1), ((i + 1) / 3, 1), (i / 3, 0)] for i in range(11)]), 'gills', .6)); return move(o, c)
def snail(R_, turns=3.6, lift=1.15, sides=9, n=58, tint=1.):
    """a small shell, a curl that climbs; about its own middle, its mouth down"""
    q = np.linspace(0, turns * TAU, n); k = np.exp(-.105 * q); r = R_ * .56 * k; w = R_ * .45 * k * sm(-.6, .5, q + .2); P = np.stack([np.cos(q) * r, R_ * lift * (1 - k) + w[0] * .9, np.sin(q) * r], 1); return tube(P[::-1], w[::-1], sides, 'shellskin', (1, R_ * 5.), tint=tint)
def plate(r, thick=16., mat='lid', n=26):
    """a round lid, upright, seen from north and south; about its middle"""
    o = []; K = (0, .35, .7, .93, 1.); B = (1.6, 1.5, 1.2, .8, .45)
    for s in (-1, 1): V = np.array([[k * r * np.cos(a), k * r * np.sin(a), s * thick * .5 * b] for k, b in zip(K, B) for a in np.linspace(0, TAU, n + 1)]); m = n + 1; F = np.array([t for i in range(4) for j in range(n) for t in ((i * m + j, (i + 1) * m + j, (i + 1) * m + j + 1), (i * m + j, (i + 1) * m + j + 1, i * m + j + 1))]); U = np.stack([.5 - s * V[:, 0] / r * .49, .5 - V[:, 1] / r * .49], -1); o.append((V, norm(np.stack([V[:, 0] / r * .3, V[:, 1] / r * .3, 0 * V[:, 0] + s], 1)), F, U[F], mat, 1.))
    a = np.linspace(0, TAU, n + 1); V = np.array([[r * np.cos(x), r * np.sin(x), z] for z in (-thick * .23, thick * .23) for x in a]); N = V * [1, 1, 0] / r; F = np.array([t for j in range(n) for t in ((j, j + 1, n + 2 + j), (j, n + 2 + j, n + 1 + j))]); return right(o + [(V, N, F, np.stack([.5 + V[:, 0] / r * .485, .5 - V[:, 1] / r * .485], -1)[F], mat, .8)])
def cup(r=26., h=46., mat='pearl'):
    """a hollow one: outside, rim, inside and floor each by itself, since a tube that turns back on itself is wrung at the turn"""
    q = lambda *ps, **k: tube([(0, y, 0) for y, _ in ps], [r * w for _, w in ps], 11, mat, (2, 60.), caps=False, **k); a = np.linspace(0, TAU, 12); f = h * .5
    floor = (np.concatenate([[[0, f, 0]], np.stack([.62 * r * np.cos(a), 0 * a + f, .62 * r * np.sin(a)], 1)]), np.tile([0, 1., 0], (13, 1)), np.array([(0, k + 1, k + 2) for k in range(11)]), np.array([[(.5, .5), (.5 + .3 * np.cos(x), .5 + .3 * np.sin(x)), (.5 + .3 * np.cos(z), .5 + .3 * np.sin(z))] for x, z in zip(a[:-1], a[1:])]), mat, .8)
    return q((-10, 1.45), (h * .4, 1.12), (h, .86)) + q((h, .86), (h + 2, .70)) + q((f, .60), (h + 2, .70), inward=True) + [floor]
def stalk(low=-70.):
    """an eye on a stalk; it looks north, its foot at 0"""
    y = np.linspace(low, 62, 9); P = np.stack([0 * y, y, 5 * np.sin((y + 70) / 42)], 1); o = tube(P, np.interp(y, [-70, 0, 62], [13, 10.5, 9]), 9, 'stalk', (1, 64.), caps=False); e = P[-1] + [0, 13, 0]; return right(o + move(ball(19.), e) + tube([e + [0, -18, 0], e + [0, -14, 0], e + [0, -11, 0], e + [0, -8, 0]], [9, 15.2, 17.8, 19.4], 14, 'stalk', (2, 40.), caps=False))
def cluster(c, seed, n=11, big=24.):
    """eggs, heaped"""
    g = r_(seed); o = []; S = []
    for i in range(n):
        r = big * g.uniform(.55, 1.); a, d = i * 2.4, big * .72 * np.sqrt(i) * 1.05; y = r * .7 + max(0, big * 1.5 - d * .75) * (i % 2); p = np.array([np.cos(a) * d, y, np.sin(a) * d]); o += move(ball(r, 'egg', 9), p, g.uniform(0, TAU)); S.append((p, r))
    return move(o, c)
def shine(m): k = np.clip(.5 + .5 * m[1][:, 1:2], 0, 1); return (*m[:5], (np.array([.86, .52, .50]) * (1 - k) + np.array([1., .95, .88]) * k) * 1.)
def tenant():
    """who lives here: asleep, its eyes drawn in; it looks north, about the floor under its middle"""
    p = os.path.join(KEEP, 'tenant_' + hashlib.sha1(src('props.py', 'clay.py')).hexdigest()[:12] + '.pkl')
    if os.path.exists(p): return pickle.load(open(p, 'rb'))
    c = clay.Clay((-300, -40, -560), (300, 470, 640), 13., 4); y = lambda *a: np.array(a, float)
    c.path([y(0, 96, -300), y(10, 140, -160), y(6, 168, 20), y(-8, 140, 220), y(-20, 80, 400), y(-6, 34, 560)], [112, 146, 162, 136, 84, 26], 40); c.ell((0, 26, 60), (222, 40, 480), 44); c.ell((4, 232, 10), (140, 104, 230), 34); c.ell((0, 92, -392), (104, 86, 110), 50)       # body, foot, mantle, head
    for i in range(26): a = i / 26 * TAU; c.ell((np.sin(a) * 216, 14, 60 + np.cos(a) * 462), (34, 20, 34), 22)
    for s in (-1, 1): c.path([y(s * 52, 158, -410), y(s * 66, 196, -440), y(s * 72, 214, -462)], [34, 28, 31], 16); c.path([y(s * 40, 66, -470), y(s * 54, 44, -512), y(s * 60, 34, -530)], [20, 14, 12], 12)
    c.ell((0, 54, -506), (58, 16, 40), 10, cut=True); c.ell((96, 250, -70), (34, 24, 30), 12, cut=True); [c.ell((np.sin(i * 1.9) * 70 * (1 + i % 2 * .5), 318 - i * 3, -150 + i * 34), (26, 16, 24), 18) for i in range(11)]; c.rough(6., 110, 3); c.tint((0, 300, 40), (120, 130, 420), (.52, .42, .50), .8, .5); c.tint((0, 20, 40), (260, 40, 520), (.95, .74, .62), .55); c.tint((0, 50, -500), (80, 34, 60), (.45, .20, .24), .9); ms = c.mesh('slug', 210.); g = r_(8)
    V, N = ms[0][:2]; k = np.nonzero((N[:, 1] > .45) & (V[:, 1] > 150) & (V[:, 2] > -260) & (V[:, 2] < 360))[0]; got = []
    for i in g.permutation(k):      # what it has grown over, and carries
        R_ = g.uniform(24, 54)
        if len(got) < 13 and all(np.linalg.norm(V[i] - q) > (R_ + r) * 1.05 for q, r in got): got.append((V[i], R_)); ms += move(snail(R_), V[i] - N[i] * R_ * .22 - [0, R_ * .1, 0], g.uniform(0, 6))
    for s in (-1, 1): ms += move(ball(43., 'shut', 18), y(s * 73, 216, -470)) 
    ms = right(ms); pickle.dump(ms, open(p, 'wb')); return ms
# ---------------------------------------------------------------- what stands there for good
STEPS = [(5.07, .10, 58), (5.31, -.12, 56), (5.55, .12, 58)]
# (the eye comes 110 over its column: from where Link shoots it has to be in the picture, so no higher than his head)
COLUMNS = dict(one=(2.42, .50, 118), two=(3.84, .70, 74), three=(5.24, .60, 34), heart=(None, None, 34))
def column(n):
    t, u, h = COLUMNS[n]; p = (footing(at(t, u, 40)) if n == 'three' else stand(t, u)) if t else floor_at(out(WINDOW + .9) * 236); return p, h
high = lambda t, k=.5: np.array([(coil(t)[0] - coil(t)[1] + WIDE * k) * np.cos(t), GUTTER, (coil(t)[0] - coil(t)[1] + WIDE * k) * np.sin(t)])      # a spot on the gutter; k: how far across it
PLUGS = [(3.86, .56), (4.17, .56)]; SEAT = 126.              # where the tube fell down: what's left of its props, and how high these are
STUB, ROCK, COVER = (5.31, 396., 178.), 36., (5.30, 362., 42., -48.)       # over the drain, a last stub of the gutter (its turn, how far out its tip is, how high) and the rock that rocks on it (how large); under it the cracked lid (and how high, how it leans)
EGGS = ((7.52, .70, 26), (7.72, -.68, 22), (7.98, .72, 28), (8.12, -.72, 24), (8.40, .70, 24), (8.56, -.66, 18), (7.60, -.80, 17))
def coil_u(t, k): return (WIDE * k - coil(t)[1]) / coil(t)[1]
PILLARS = [(.80, 158), (5.62, 194), (4.72, 246)]             # in the heart, for the one that drills: far enough in to stand behind
def shaft(t, k, y0, y1): p = high(t, k); return p[[0, 2]], y0, y1
def slab(t, dt, k0, k1):
    """the broken edge of the gutter, thick and level, so that one can take hold of it"""
    a = [high(t, k0), high(t, k1), high(t + dt, k1), high(t + dt, k0)]; top = np.array([p + [0, 2, 0] for p in a]); return np.concatenate([top, top - [0, 22, 0]])
SIDES = [(0, 1, 2, 3), (4, 5, 1, 0), (5, 6, 2, 1), (6, 7, 3, 2), (7, 4, 0, 3), (7, 6, 5, 4)]
def solid_(V):
    """the corners of a slab as triangles that look outwards"""
    c = V.mean(0); o = []
    for q in SIDES:
        for f in ((q[0], q[1], q[2]), (q[0], q[2], q[3])): a, b, d = V[list(f)]; o.append(f if np.cross(b - a, d - a) @ ((a + b + d) / 3 - c) > 0 else f[::-1])
    return np.array(o)
def faces(V, mat, per=70.):
    F = solid_(V); o = []
    for f in F: a, b, d = V[f]; n = norm(np.cross(b - a, d - a)[None])[0]; k = np.argsort(np.abs(n))[:2]; o.append((V[f], np.tile(n, (3, 1)), np.array([[0, 1, 2]]), (V[f][:, k] / per)[None], mat, 1.))
    return o
def pillar(p, h, r, seed): g = r_(seed); y = np.array([-16, 4, h * .3, h * .7, h - 6, h]); return tube(np.stack([p[0] + g.normal(0, 2, 6), p[1] + y, p[2] + g.normal(0, 2, 6)], 1), r * np.array([1.5, 1.2, .92, .9, 1.08, 1.0]), 11, 'pearl', (3, 90.))
def build(o, L):
    for n in pictures.PIC: im = pictures.make(n); o.mat(n, im, pictures.PIC[n][1], 'repeat' if n not in ('lid', 'cracked', 'curl', 'eye', 'egg', 'shut') else 'clamp', 1., n in pictures.TWO, pictures.SCROLL.get(n))
    g = r_(3); ms, glow, S = [], [], []; bump = lambda V, F, s='stone': o.add('bumps', V, F, solid=s)
    for c, col, r in GLOWS:         # what shines low down is a mushroom, or an egg
        c = np.array(c); t = float(turn(c[None])[0][0]); f = floor_at(c)
        if not 0 < c[1] - f[1] < 110 or not 1.5 < t < 7.3: continue
        for j in range(5): a = j * 2.4 + c[0]; d = 0 if j == 0 else g.uniform(20, 52); p = floor_at(c + [np.cos(a) * d, 0, np.sin(a) * d]); h = g.uniform(16, 30) * (2.1 if j == 0 else 1); [glow.append((*m[:5], np.array(col) / max(col) * .7 + .3)) for m in shroom(p, h, h * .62, j + int(abs(c[0])))]
    for i, (t, u, h, r) in enumerate(((2.02, .74, 150, 84), (1.92, .60, 88, 52), (2.36, .80, 118, 66), (3.02, .72, 170, 92), (3.15, .52, 74, 44), (2.86, -.72, 70, 44), (3.62, .62, 96, 56), (4.44, .74, 120, 60))): p = stand(t, u); ms += shroom(p, h, r, i, 'cap2' if i % 3 != 1 else 'cap'); bump(*drum(p[0], p[2], r * .28, p[1] + h, p[1] - 20, 6))
    for i in range(46):         # ferns where the day gets to, and round the pool
        a, d = g.uniform(0, TAU), 140 + 210 * g.uniform() ** .8; p = at(HOLE, -.05) + [np.cos(a) * d, 0, np.sin(a) * d]; t = float(turn(p[None])[0][0])
        if 1.62 < t < 3.3 and abs(d) > 150: s = g.uniform(38, 78); p = floor_at(p); b = g.uniform(0, 3); [ms.extend(card(p + [0, s * .74, 0], s * 1.3, s * .80, b + k, 'fern', n=(0, 1, 0))) for k in (0, 1.05, 2.1)]
    for i in range(44):         # shells that lie about, larger further out
        t = g.uniform(1.7, 8.6); u = g.choice([-1, 1]) * g.uniform(.45, .8)
        if 4.8 < t < 5.8 or min(abs(t - SEPTA[n][0]) for n in SEPTA) < .10: continue
        R_ = g.uniform(8, 24) * (1.9 if i % 9 == 0 else 1); ms += move(snail(R_), stand(t, u, -R_ * .12), g.uniform(0, 6))
    for i, (t, u, R_) in enumerate(((1.80, -.70, 92), (4.02, .64, 64))): p = stand(t, u, -8); ms += move(snail(R_, sides=12, n=64), p, i * 2.); bump(*drum(p[0], p[2], R_ * .86, p[1] + R_ * .8, p[1] - 10))
    for i, (t, u, R_) in enumerate(STEPS): p = at(t, u); top = 64.; y = np.array([-160, -60, 10, top - 14, top - 3, top]); ms += tube(np.stack([0 * y + p[0], y, 0 * y + p[2]], 1), R_ * np.array([1.0, .74, .66, .92, 1.02, 1.0]), 14, 'pearl', (4, 90.)); bump(*drum(p[0], p[2], R_, top, top - 56, 12)); bump(*drum(p[0], p[2], R_ * .7, top - 50, -170, 7))
    for n in COLUMNS:
        p, h = column(n); ms += pillar(p, h, 34, len(n)); ms += move(cup(), p + [0, h - 4, 0]); bump(*drum(p[0], p[2], 40, p[1] + h + 40, p[1] - 20), 'wall_nograb')
    for i, (t, k) in enumerate(PLUGS): p = high(t, k); f = stand(t, coil_u(t, k)); ms += pillar(f, SEAT - f[1], 40, 20 + i); ms += move(cup(38., 30), [p[0], SEAT - 6, p[2]]); bump(*drum(p[0], p[2], 46, SEAT + 8, f[1] - 20, 12), 'wall_nograb')
    for t, dt, a, b in ((3.585, .05, .02, 1.02), (4.40, .055, .02, 1.02), (2.455, .10, .80, 1.10)): V = slab(t, dt, a, b); ms += faces(V, 'pearl'); bump(V, solid_(V), 'stone')
    q = stub(); ms += q; bump(q[0][0], q[0][2], 'wall_nograb')
    for i, (a, d) in enumerate(PILLARS): p = floor_at(out(a) * d); ms += pillar(p, 210, 29, 40 + i); bump(*drum(p[0], p[2], 32, p[1] + 210, p[1] - 20), 'wall_nograb')
    for i in range(6): a = PEEP + (i - 2.5) * .042; c = out(a) * (float(R(PEEP)) - 4); y = floor_(PEEP) + 74; w = 62 + 6 * (i % 2); ms += tube([c + [0, y - w, 0], c + [0, y - 14, 0], c + [0, y + 12, 0], c + [0, y + w, 0]], [9, 4.6, 4.2, 8], 7, 'pearl', (1, 60.))
    c = out(PEEP) * float(R(PEEP)); d = on(PEEP); q = np.array([c - d * 110 + [0, floor_(PEEP), 0], c + d * 110 + [0, floor_(PEEP), 0], c + d * 110 + [0, floor_(PEEP) + 150, 0], c - d * 110 + [0, floor_(PEEP) + 150, 0]]); o.add('bumps', np.concatenate([q, q]), [(0, 1, 2), (0, 2, 3), (6, 5, 4), (7, 6, 4)], solid='wall_nograb')
    for i, (t, u, big) in enumerate(EGGS): p = stand(t, u); [glow.append(shine(m)) for m in cluster(p, i, 13, big)]; bump(*drum(p[0], p[2], big * 1.7, p[1] + big * 1.5, p[1] - 10, 7))
    for i in range(9): a = CORE + .9 + i * .52; p = floor_at(out(a) * (float(heart_r(out(a)[None])[0]) - 62)); [glow.append(shine(m)) for m in cluster(p, 30 + i, 5, 13 + i % 3 * 5)] if abs((a - WINDOW + np.pi) % TAU - np.pi) > .4 else 0
    put(o, 'things', ms, L); put(o, 'glow', glow, L, shade=1.)
    # ------------ water: the third chamber, the pool, and what falls into it
    q = np.linspace(4.80, 5.84, 22); A, B_ = at(q, -1.02), at(q, 1.02); A[:, 1] = B_[:, 1] = WATER; n = len(q); V = np.concatenate([A, (A + B_) / 2, B_]); F = np.array([t for k in (0, 1) for i in range(n - 1) for t in ((k * n + i, k * n + i + 1, k * n + n + i + 1), (k * n + i, k * n + n + i + 1, k * n + n + i))]); up = np.tile([0, 1., 0], (len(V), 1));     lo, hi = V.min(0), V.max(0); o.add('wet', [[lo[0], WATER, lo[2]], [hi[0], WATER, lo[2]], [hi[0], WATER, hi[2]], [lo[0], WATER, hi[2]]], [[0, 2, 1], [0, 3, 2]], solid='water')
    c = at(HOLE, -.05); a = np.linspace(0, TAU, 25)[:-1]; V = np.concatenate([[[c[0], POOL, c[2]]], np.stack([c[0] + 214 * np.cos(a), 0 * a + POOL, c[2] + 214 * np.sin(a)], 1)]); F = np.array([(0, 1 + i, 1 + (i + 1) % 24) for i in range(24)]); put(o, 'water', [(V, np.tile([0, 1., 0], (25, 1)), F, (V[:, [0, 2]] / 150)[F], 'water', 1.)], L, 1.4)
    ax = lambda y: c + SUN * ((y - c[1]) / SUN[1]); s = norm(SUN * [1, 0, 1]); w = np.cross([0, 1, 0], s); P = [ax(1120) - s * 118, ax(820) - s * 108, ax(600) - s * 104 + [0, 0, 0]]; P += [P[-1] * [1, 0, 1] + [0, y, 0] - s * k for y, k in ((500, 8), (330, 14), (150, 18), (POOL, 20))]; P = np.array(P); W_ = np.array([24, 26, 30, 34, 40, 46, 54.]); s_ = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]); V = np.concatenate([P - w * W_[:, None], P + w * W_[:, None]]); m = len(P); F = np.array([t for i in range(m - 1) for t in ((i, m + i, m + i + 1), (i, m + i + 1, i + 1))]); U = np.concatenate([np.stack([0 * s_, s_ / 230], 1), np.stack([0 * s_ + 1, s_ / 230], 1)]); o.add('fall', V, F, U, (.86, .98, .96), 'fall')
    b = []
    for k, (off, wd) in enumerate(((0, 116), (60, 60), (-66, 74))): p = c + w * off + s * off * .3 + [0, POOL, 0]; e = p + SUN * (1080 / SUN[1]); y = norm(np.cross(SUN, [np.cos(k * 1.1), 0, np.sin(k * 1.1)])) * wd; b += quad([p - y, p + y, e + y, e - y], [(0, 1), (1, 1), (1, 0), (0, 0)], 'beam')
    [o.add('beams', V, F, U, (1., .97, .84), m) for V, N, F, U, m, t in b]
    movers(L)
def stub():
    """what's left of the gutter over the drain: a broken tongue out of the wall, too narrow for what lies on it"""
    t, r, y = STUB; d = out(t); w = np.array([(58, 34), (46, 25), (34, 17), (27, 11), (21, 7.)]); return tube([d * q + [0, y - h, 0] for q, (_, h) in zip((r - 90, r - 60, r - 32, r - 9, r), w)], w, 10, 'pearl', (3, 70.))
def boulder(R_=ROCK):
    """a rock, about its own middle: a ball with pieces struck off it"""
    g = r_(12); n = norm(g.normal(size=(17, 3))); d = g.uniform(.80, 1., 17); n[0], d[0] = (0, -1, 0), .93; a, b = np.meshgrid(np.linspace(.001, np.pi - .001, 13), np.linspace(0, TAU, 19), indexing='ij'); D = np.stack([np.sin(a) * np.cos(b), np.cos(a), np.sin(a) * np.sin(b)], -1).reshape(-1, 3); q = d / np.maximum(D @ n.T, .05); i = q.argmin(1); r = np.minimum(q.min(1), 1.12); N = norm(np.where((r < 1.12)[:, None], n[i], D) * .7 + D * .3)
    F = np.array([t for i in range(12) for j in range(18) for t in ((i * 19 + j, i * 19 + j + 1, i * 19 + 20 + j), (i * 19 + j, i * 19 + 20 + j, i * 19 + 19 + j))]); U = np.stack([b.ravel() / TAU * 3, a.ravel() / np.pi * 1.5], 1); return right([(D * r[:, None] * R_, N, F, U[F], 'boulder', 1.)])
# ---------------------------------------------------------------- what moves
def own(n, ms, there, L, solid=(), gain=1.35, facing=0., shade=None):
    """a model of the world's own; a thing's is drawn half a turn round"""
    o = Level(os.path.join(WORLD, 'models', n)); h = np.array([-1., 1, -1]); a = np.radians(facing); M = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
    for V, N, F, U, m, t in right(ms):
        if m not in o.names: o.mat(m, pictures.make(m), pictures.PIC[m][1], 'repeat' if m not in ('lid', 'eye', 'shut', 'dusk') else 'clamp', 1., m in pictures.TWO)
        C = lit_at(L, V @ M + there, N @ M, 12) * gain if shade is None else np.ones(V.shape) * shade; o.add('model', V * h, F, U, np.clip(C * t, .08, 1), m)
    for V, F, s in solid: o.add('collision', np.asarray(V, float) * h, F, solid=s)
    o.save(n, (0, 0, 0), rim=(0., 0.)); json.dump(dict(about='Written by workshop/whorl/props.py. This file only gives its name.', theme='kokiri', parts=[dict(box=[4, 4, 4], material='kokiri:wall')]), open(os.path.join(WORLD, 'models', n + '.json'), 'w'), indent=1)
LIDS = dict(lid=('tenant', 176., 98, 26), hatch=(None, 90., 52, 18), second=('second', 92., 60, 18), fourth=('fourth', 76., 52, 16), fifth=('fifth', 72., 48, 14), mouth=(None, 84., 50, 18), bung=(None, 84., 48, 16))      # which hole; how wide; its middle's height over the floor, low enough that at the floor it's wider than the hole; how thick
def lid_at(n):
    """where a lid stands, and the way it looks"""
    w, r, y, th = LIDS[n]
    if n == 'hatch': return out(WINDOW) * (float(R(WINDOW + TAU)) + ROOM - 52) + [0, 250 + y, 0], compass(-out(WINDOW))
    if n == 'mouth': return out(MOUTH) * 462 + [0, y - 32, 0], compass(out(MOUTH))      # inside the tunnel, where there's rock all round it: the wall leans away outside
    if n == 'bung': return out(DRAIN) * 306 + [0, LOW + y, 0], compass(out(DRAIN))
    ts, _, _, off, _ = SEPTA[w]; m, hw, _, _ = coil(ts); near = dict(tenant=44, fifth=42).get(w, -30); t = ts - (.34 * (.7 if w == 'tenant' else 1) * hw * (1 - off * off) - near) / m; p = at(t, off); p[1] = floor_(ts) + y; return p, compass(on(ts))
def disc(r, th=11, m=24): k = r * .98; a = np.linspace(0, TAU, m + 1)[:-1]; V = np.array([[k * np.cos(q), k * np.sin(q), z] for z in (-th, th) for q in a]); return V, np.array([t for i in range(m) for t in ((i, (i + 1) % m, m + (i + 1) % m), (i, m + (i + 1) % m, m + i))] + [t for i in range(1, m - 1) for t in ((0, i + 1, i), (m, m + i, m + 1 + i))])
def spots():
    """where each stands: (point, the way it looks)"""
    return dict(tenant=(stand(.78, 0.), compass(on(.78))), **{n: lid_at(n) for n in LIDS}, **{'eye_' + n: (column(n)[0] + [0, column(n)[1] + 34, 0], 0.) for n in COLUMNS})
# ---------------------------------------------------------------- snails that hold on
def bowl(R_=46., h=64., wind=2.6):
    """a shell with its mouth up and level at 0, its point down"""
    q = np.linspace(0, wind * TAU, 46); k = np.exp(-.13 * q); P = np.stack([np.cos(q) * R_ * .50 * k, -h * (1 - k) - R_ * .40 * k + 2, np.sin(q) * R_ * .50 * k], 1); return tube(P, R_ * .56 * k, 10, 'shellskin', (1, R_ * 5.)) + tube([(0, -26, 0), (0, -8, 0), (0, 0, 0)], [R_ * .72, R_ * .98, R_ * 1.0], 16, 'shellskin', (3, 60.), caps=False)
def face_(c, s_=1.):
    """two small eyes on stalks and a soft head; it looks north"""
    o = move(ball(13 * s_, 'slug', 10), np.array(c, float))
    for e in (-1, 1): p = np.array(c) + [e * 7 * s_, 6 * s_, -5 * s_]; w = p + np.array([e * 5, 15, -7.]) * s_; o += tube([p, (p + w) / 2 + [e * 1, 0, 0], w], [3.4 * s_, 2.6 * s_, 2.4 * s_], 6, 'slug', (1, 30.), caps=False); o += move(ball(5.2 * s_, 'eye', 10), w + [0, 2 * s_, 0])
    return o
def hanger():
    """one that holds on overhead: its foot at 0, its shell below; it looks north, down at whoever comes"""
    foot = tube([(0, 6, 0), (0, -4, 0), (0, -16, 0), (0, -30, 0)], [44, 50, 30, 36], 14, 'slug', (3, 70.), caps=False); return right(foot + move(bowl(), (0, -28, 0)) + move(face_((0, 0, 0), .95), (0, -30, -44)))
def stopper(): """the same, pulled in and shut: something to step on"""; return right(bowl() + move([(V[:, [0, 2, 1]] * [1, 1, 1], N[:, [0, 2, 1]], F, U, m, t) for V, N, F, U, m, t in plate(45., 9.)], (0, 0, 0)))
def percher(): return right(move(snail(30., sides=10), (0, 0, 0)) + tube([(0, 2, 26), (0, 4, 0), (0, 5, -26), (0, 9, -36)], [8, 20, 18, 11], 9, 'slug', (2, 60.)) + move(face_((0, 0, 0), .9), (0, 16, -36)))
def puff():
    """a ball full of seeds on a short stalk"""
    o = tube([(0, -6, 0), (0, 10, 0), (0, 18, 0)], [8, 5, 6], 7, 'gills', (1, 40.), caps=False); a = np.linspace(0, np.pi, 8); return right(o + tube(np.stack([0 * a, 32 - 17 * np.cos(a), 0 * a], 1), np.maximum(19 * np.sin(a) ** .8, .3), 11, 'cap2', (2, 30.), caps=False))
def gob(): a = np.linspace(0, np.pi, 7); return right([(*m[:5], .95) for m in tube(np.stack([0 * a, -12 * np.cos(a), 0 * a], 1), np.maximum(13 * np.sin(a), .3), 9, 'gob', (2, 14.), caps=False)])
LADDER = (2.505, 1.13)                                       # hangs from the gutter's edge
def ladder(h=236., w=26.):
    """threads and rungs, as mussels hold on by; upright, seen from the south; its top at 0"""
    o = []; g = r_(4)
    for x in (-w, w): y = np.linspace(0, -h, 14); o += tube(np.stack([x + 1.6 * np.sin(y / 17 + x), y, 0 * y], 1), 3.6 + .6 * np.sin(y / 9), 6, 'thread', (1, 30.))
    for i in range(int(h // 18)): y = -10 - i * 18; o += tube([(-w - 2, y + g.uniform(-1, 1), 0), (0, y - 2, 1), (w + 2, y + g.uniform(-1, 1), 0)], [3.4, 3.0, 3.4], 6, 'shellskin', (1, 24.))
    return right(o)
def ladder_at():
    t, k = LADDER; p = high(t, k); q = high(t, 0.); d = norm(((p - q) * [1, 0, 1])[None])[0]; return p + [0, 2, 0], compass(-d)      # its rungs look away from the wall
def mark(shut):
    """an eye let into the great lid, about its own middle; it looks north. Open, or the same one shut"""
    a = np.linspace(0, TAU, 15); ring = [m for m in tube(np.stack([27 * np.cos(a), 27 * np.sin(a), 0 * a - 2], 1), 6.5, 6, 'pearl', (4, 40.), caps=False, up=(0, 0, 1))]
    return right(move(ball(24., 'shut', 12), (0, 0, 2)) + ring) if shut else ball(24.6, 'eye', 12)
def movers(L):
    s = spots()
    for n, (w, r, y, th) in LIDS.items(): p, f = s[n]; own(n, plate(r, th), p, L, [(*disc(r, 11 if n in ('lid', 'hatch') else 9), 'wall_nograb')], 1.5, f)
    own('cover', plate(80., 14., 'cracked'), out(COVER[0]) * COVER[1] + [0, LOW + COVER[2], 0], L, [(*disc(78., 7), 'wall_nograb')], 1.6, compass(out(COVER[0])))
    own('mark_open', mark(False), None, L, shade=1.); own('mark_shut', mark(True), None, L, shade=.8)
    own('boulder', boulder(), out(STUB[0]) * (STUB[1] + 20) + [0, STUB[2] + 50, 0], L, gain=1.8)
    own('eyestalk', stalk(), None, L, shade=1.); own('eyeshort', stalk(5.), None, L, shade=1.); tenant(); p, f = s['tenant']; own('tenant_lids', [m for e in (-1, 1) for m in move(ball(43. * .6, 'shut', 18), (e * 73 * .6, 216 * .6, -(470 - 330) * .6))], None, L, shade=.72)
    own('shade', [(np.array([[0, 3, 0]] + [[150 * np.cos(q), 3, 150 * np.sin(q)] for q in np.linspace(0, TAU, 25)]), np.tile([0, 1., 0], (26, 1)), np.array([(0, i, i + 1) for i in range(1, 25)]), np.array([[(.5, .5), (.5 + .5 * np.cos(a), .5 + .5 * np.sin(a)), (.5 + .5 * np.cos(b), .5 + .5 * np.sin(b))] for a, b in zip(np.linspace(0, TAU, 25)[:-1], np.linspace(0, TAU, 25)[1:])]), 'dusk', 1.)], None, L, shade=1.)
    c = high(3.86, .56); own('hanger', hanger(), c + [0, 110, 0], L, gain=1.9); own('stopper', stopper(), c, L, [(*drum(0, 0, 44, 5, -30, 14), 'stone')], 1.9); own('percher', percher(), high(4.9), L, gain=1.9); own('puff', puff(), stand(3.2, .3), L, gain=1.7); own('gob', gob(), None, L, shade=1.)
    p, f = ladder_at(); V = np.array([(-22, 14, 1.5), (22, 14, 1.5), (22, -236, 1.5), (-22, -236, 1.5)], float); B_ = np.array([(-22, 19, -2.5), (22, 19, -2.5), (22, 0, -2.5), (-22, 0, -2.5)], float); own('ladder', ladder(), p, L, [(V, np.array([(0, 2, 1), (0, 3, 2)]), 'ladder'), (B_, np.array([(0, 1, 2), (0, 2, 3)]), 'ladder_top')], 1.7, f)      # the second is for going down
