"""The Grin, painted: the snow and the road, the face, its two fathers, the throat, and the room behind the eyes. grin.py says where everything is and stays what Link walks on;
what's here is only seen, but for the rocks and the furniture.

Painting is shared out as the Winding's is (city.py). What's painted is kept as long as this folder's code for it doesn't change. DRAFT=1 paints a quarter as fine."""
import hashlib, os, pickle, subprocess, sys, time
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path[:0] = [p for p in (HERE, os.path.join(SHOP, 'craft'), SHOP) if p not in sys.path]; os.environ.setdefault('WORKSHOP_WORLD', 'hold'); os.environ.setdefault('WORKSHOP_PLACE', 'grin')
import city
from city import Hold, faces, whole_skin
from concepts import heights
from concepts.heights import Site, Build, Chart, vec, yaw, noise, sm, shape_, stone_, tusk, block
from buildings import form, skins
from lib import mix, ramp, hexc
import land, paints, dwell
import grin as G
from dwell import chain, lantern, COAL, BURNT, ASH, SLAG, CAP, CAP2, PLATE, OLD, IRON, K, PITCH, T, cloth, brazier, fires, glow_, prop, heap, spikes
DRAFT = bool(os.environ.get('DRAFT')); form.DENS = .55 * (.5 if DRAFT else 1.); PARTS = 5
EX, EY = G.EYE; ROCK = dict(pal='dark')
# ---------------------------------------------------------------- what it's made of
def beside(x, z): return np.abs(x - 40 * np.sin(z / 420) * sm(400, 900, z)) - G.ROAD_W / 2
@paints.skin(1)
def drift(q, **_):
    """snow, rock where it's too steep for it, and the road where feet and fire have kept it clear"""
    x, z = q.P[..., 0], q.P[..., 2]; n, f, g = q.n(170, 3, 1401), q.n(36, 3, 1402), q.n(7, 3, 1403); c, h = skins.SKIN['vista'](q, base='snow', second='snow', stone='dark'); c = c * (1 + .05 * n)[..., None]
    r = skins.SKIN['rock'](q, pal='dark'); N = land.normals(q.P)[..., 1]; c, h = land.over((c, h), (r[0], np.broadcast_to(r[1], x.shape)), sm(1.10, 1.40, n + .55 * f + 3.2 * (1 - N)) * sm(60, 150, beside(x, z)))
    d = beside(x, z) + 20 * f + 6 * g; warm = sm(700, 60, z)
    s = sm(70, 0, d) * sm(-60, 0, d + 50); c = mix(c, c * np.array([.72, .69, .68]), s * .75); h = h - 1.5 * s      # trodden and dirty along its edges
    D, i, o = land.cells(np.stack([x, 0 * x, z], -1), (50, 1e6, 44), 1404, .8); e = sm(.02, .08, D); fl = ramp(.50 + .22 * (i - .5) + .06 * g + .05 * f, *skins.STONE['cold']) * (.45 + .55 * e)[..., None]; fl = fl * (1 - .30 * warm)[..., None]; fh = 3. * sm(.01, .11, D) + .5 * g + 1.6 * (i - .5)
    w = np.maximum(sm(.10, .03, D) * (1 - .9 * warm), sm(.55 + .8 * warm, 1.0 + .8 * warm, n + .6 * f)); fl, fh = land.over((fl, fh), skins.snow_(q), w * .92)      # snow in its joints and in its hollows
    return land.over((c, h), (fl, fh), sm(12, -10, d))
@paints.skin(1)
def farland(q, **_):
    """mountains nobody gets to: only their large shapes, as a texel there is wider than a stone"""
    P = q.P; N = land.normals(P)[..., 1]; a = q.n((520, 340, 520), 4, 1405); r = 1 - np.abs(q.n((760, 1300, 760), 4, 1406)) * 1.7; c = ramp(.40 + .15 * a + .15 * r, *skins.STONE['cold']); m = sm(.50, .70, N + .20 * a + .10 * r); return mix(c, ramp(.62 + .10 * a, '#5c7494', '#8aa4c2', '#b4c8dc', '#d4e2f0', '#eef4fc'), m), 0 * m
@paints.skin(1)
def visage(q, **_):
    """the face: rock with snow wherever it can lie, burnt round the eyes and over the lip"""
    c, h = skins.SKIN['vista'](q, base='snow', second='snow', stone='dark'); x, y = np.abs(q.P[..., 0]), q.P[..., 1]; n = q.n(60, 3, 1411); a = sm(230, 90, np.hypot(x - EX, (y - EY - 60) * .8) + 40 * n) + sm(95, 10, np.abs(np.hypot(x / 1.25, y - G.SILL) - G.HIGH - 10) + 26 * n) * (y > 260); return c * (1 - .55 * np.clip(a, 0, 1))[..., None], h
@paints.skin(1)
def maw(q, **_):
    """the throat: cold black rock at the lip; further down fire shows in its cracks"""
    z = q.P[..., 2]; t = np.clip(-z / G.LONG, 0, 1); r = skins.SKIN['crag'](q, pal='dark', veins=-1.25 + 1.0 * sm(.30, .95, t), reach=1.); w = sm(.2, 1.1, q.n((26, 120, 26), 3, 1421)); return r[0] * (1 - .35 * w)[..., None], r[1], dict(glow=r[2]['glow'] * sm(.25, .6, t)[..., None])
@paints.skin(1)
def tongue(q, **_):
    """its floor: flags worn hollow in the middle, soot at the sides, and the snow that's blown in"""
    x, z = q.P[..., 0], q.P[..., 2]; c, h = skins.SKIN['slabfloor'](q, pal='slag'); n, f = q.n(120, 3, 1431), q.n(24, 3, 1432); wide = G.way_in(z)[0]; e = np.abs(x) / wide; c = c * (1.35 - .55 * sm(.35, 1., e + .15 * n))[..., None]; m = sm(-260, 10, z + 120 * (e ** 2) + 110 * n + 30 * f) * sm(.1, .75, e + .3 * n); return land.over((c, h - 1.5 * sm(.4, 0, e)), skins.snow_(q), m)
@paints.skin(2)
def cinderbed(q, **_): return skins.SKIN['coal'](q, live=1.1)
FACE = ('visage', {}); LID = ('rock', ROCK)
# ---------------------------------------------------------------- light
class Dusk(land.Light):
    """a low winter sun outside; inside less and less of the day, and the more of the city's fire the further down"""
    now = None
    def mix(s, N, sun, sky, near):
        if s.now is None: return super().mix(N, sun, sky, near)
        k, t = s.now; nd = np.clip(N @ s.sun, 0, 1) * 1.12; L = (nd * sun)[..., None] * s.sc * .74 + (sky * (.62 + .38 * N[..., 1]))[..., None] * s.kc + ((1 - .5 * sky) * (1 - .60 * k))[..., None] * s.bc
        return L * (.42 + .58 * near)[..., None] + (k * (.15 + .36 * t ** 1.3) * (.52 - .48 * N[..., 2]) * (.35 + .65 * near))[..., None] * np.array([1., .42, .14])
def inside(P, name):
    """how far it's shut off from the day, and how much of the fire below it sees"""
    z = P[..., 2]
    if name in ('stairs', 'room'): return 1. + 0 * z, .36 + 0 * z
    return (sm(-20, -420, z) if name in ('throat', 'ribs', 'hall') else 0 * z), np.clip(-z / G.LONG, 0, 1)
class Front(Hold):
    ME, NAME, OF = 'front.py', 'grin', ('grin.py', 'paints.py', 'dwell.py', 'tunnel.py', 'front.py')          # the road over the snow is painted so too (cold.py)
    def __init__(s):
        Site.__init__(s, s.NAME, sun=(-.55, .50, .62), light=dict(sun_col=(1.0, .80, .60), sky_col=(.46, .56, .84), bounce=(.34, .35, .44)), weather=dict(grime=.6, green=0, moss=0, damp=.3)); s.h = lambda x, z: 0 * np.asarray(x, float); s.extra, s.who, s.n_, s.dim, s.ways = [], [], 0, 1., []; s.stacks, s.goes, s.burns, s.stand = [], [], [], []
    def put_(s, b, name, snow=0.):
        n = len(s.charts); super().set(b, name)
        for i in range(n, len(s.charts)): c, w, o, m = s.charts[i]; s.charts[i] = (c, {**w, 'snow': snow}, o, m)
        return s
    def key(s): return hashlib.sha1(b''.join(open(os.path.join(HERE, f), 'rb').read() for f in s.OF) + repr(form.DENS).encode()).hexdigest()[:12]
    def paint(s):
        t = time.time(); s.shapes(); k = s.key(); d = os.path.join(heights.ROOT, 'out', 'workshop', 'hold'); os.makedirs(d, exist_ok=True); F = [os.path.join(d, f'{s.NAME}_{k}_{i}.pkl') for i in range(PARTS)]
        [os.remove(os.path.join(d, f)) for f in os.listdir(d) if f.startswith(s.NAME + '_') and f.endswith('.pkl') and k not in f and time.time() - os.path.getmtime(os.path.join(d, f)) > 7200]
        J = [subprocess.Popen([sys.executable, os.path.join(HERE, s.ME), str(i), f], env={**os.environ, 'NUMBA_NUM_THREADS': '3'}) for i, f in enumerate(F) if not os.path.exists(f)]
        if any([j.wait() for j in J]): sys.exit('a part went wrong')
        s.pics = {}; [s.pics.update(pickle.load(open(f, 'rb'))) for f in F]; print(f'  {len(s.pics)} charts, {sum(p[0].shape[0] * p[0].shape[1] for p in s.pics.values())} texels, {sum(len(j[1]) for j in s.meshes)} triangles, {time.time() - t:.0f} s', flush=True)
    def light_(s):
        """everything that throws a shadow"""
        solid = [V[F] for (c, *_, n), (V, F, _u) in zip(s.charts, s.meshes) if len(F) and c.draw and not (c.two or c.k.get('clear') or n.startswith('model:'))]; solid += [X[F] for X, F, _n in s.stand]; return Dusk(np.concatenate(solid), None, sun=s.sun, **s.light)
    def part(s, me, file):
        t = time.time(); s.shapes(); s.rays = s.light_(); size = lambda c: [int(np.clip(np.ceil(x * form.DENS * c.dens), 3, 2040)) for x in c.size]
        ids = [i for i, (c, *_) in enumerate(s.charts) if c.draw and len(s.meshes[i][1])]; load = np.zeros(PARTS); mine = []
        for i in sorted(ids, key=lambda i: -np.prod(size(s.charts[i][0]))):
            j = int(load.argmin()); load[j] += np.prod(size(s.charts[i][0])) + 2500; j == me and mine.append(i)
        G_ = {}
        for i in mine:
            c = s.charts[i][0]; w, h = size(c); u, v = np.meshgrid((np.arange(w) + .5) / w, (np.arange(h) + .5) / h); P = c.pts(u, v).astype(np.float32)
            if c.polys is not None or c.flat is not None or (len(c.us) == 2 and len(c.vs) == 2): N = np.cross(P[-1, 0] - P[0, 0], P[0, -1] - P[0, 0]); N = np.broadcast_to(N / max(np.linalg.norm(N), 1e-9), P.shape)
            else: N = land.normals(land.gaussian_filter(P, (1.2, 1.2, 0), mode='nearest'))
            bad = ~(np.linalg.norm(N, axis=-1) > .5); N = np.where(bad[..., None], [0, 1., 0], N) if bad.any() else N; R = P
            if c.polys is None and (len(c.us) > 2 or len(c.vs) > 2): R = s.net(c, u, v).astype(np.float32); R = R + N * np.where(np.abs(R - P).max() > .3, 1.5, 0.)
            G_[i] = (P, N, w, h, R)
        sk, nr, sn = s.over(mine, G_, 3); out = {}
        for i in mine: s.rays.now = s.within(G_[i][0], s.charts[i][3]); out[i] = s.one(i, *s.charts[i][:3], *G_[i][:4], sk[i], nr[i], sn[i])
        pickle.dump(out, open(file + '.new', 'wb'), 4); os.replace(file + '.new', file); print(f'  part {me}: {len(mine)} charts, {time.time() - t:.0f} s', flush=True)
    def within(s, P, name): return inside(P, name)
    def flows(s, L):
        s.fathers(); super().flows(L)
    def fathers(s):
        """those who stand there in stone, with the snow that lies on them"""
        s.rays = s.rays if getattr(s, 'rays', None) else s.light_(); s.rays.now = None; pal = ('#25282a', '#4e5455', '#7f8685', '#adb2ae', '#d6d9d2'); y, x = np.mgrid[0:128, 0:128] * 2 * np.pi / 128; v = .74 + .10 * np.sin(x + 2 * np.sin(y)) * np.sin(y + 1.5 * np.cos(x)) + .04 * np.sin(3 * x + 1) * np.sin(4 * y); white = (np.clip(ramp(v, '#8aa4c2', '#b4c8dc', '#d4e2f0', '#eef4fc'), 0, 1) * 255).astype(np.uint8)
        for X, F, n in s.stand:
            C = np.clip(s.rays.at(X, n, 24) * 1.25, 0, 1); q = X[F]; fn = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]); u = n[F][..., 1].min(1); a = np.abs(fn).argmax(1); uv = np.stack([np.where((a == 0)[:, None], q[..., 2], q[..., 0]), np.where((a == 1)[:, None], q[..., 2], -q[..., 1])], -1) / 190; open_ = s.rays.sky(q.mean(1) + 4 * fn / np.maximum(np.linalg.norm(fn, axis=1), 1e-9)[:, None], np.tile([0., 1., 0.], (len(F), 1)), 14)[0]; m = (u > .50) & (open_ > .35)
            s.raw(X, F[~m], uv[~m], C, stone_(pal), (0, 0)); s.raw(X, F[m], uv[m], np.clip(C * 1.1, 0, 1), white, (0, 0))
    def father(s, who, at, k, M, n=4200):
        V, _N, F, _C = shape_(who); V, F = whole_skin(V, F, n); X = V * k @ M.T + at; q = X[F]; fn = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]); nn = np.zeros_like(X); [np.add.at(nn, F[:, j], fn) for j in range(3)]; nn /= np.maximum(np.linalg.norm(nn, axis=1), 1e-9)[:, None]; s.stand.append((X, F, nn))
# ---------------------------------------------------------------- outside
Y = lambda x, z: float(G.land(np.array(float(x)), np.array(float(z))))
def snow():
    b = Build(1); X = np.concatenate([np.linspace(-1800, -560, 9), np.linspace(-440, 440, 11), np.linspace(560, 1800, 9)]); Z = np.linspace(-30, G.ROAD_END + 260, 38)
    for i0, i1, dens in ((0, 8, .45), (8, 20, 1.15), (20, 28, .45)):
        for j0, j1 in ((0, 9), (9, 18), (18, 23), (23, 27), (27, 37)):
            xs, zs = X[i0:i1 + 1], Z[j0:j1 + 1]; us, vs = (xs - xs[0]) / (xs[-1] - xs[0]), (zs - zs[0]) / (zs[-1] - zs[0]); b.add(Chart(lambda u, v, x0=xs[0], x1=xs[-1], z0=zs[0], z1=zs[-1]: (lambda x, z: np.stack([x, G.land(x, z), z], -1))(x0 + (x1 - x0) * u, z0 + (z1 - z0) * v), ((xs[-1] - xs[0]) * (1 if dens > 1 else 1.7), (zs[-1] - zs[0]) * (2.2 if 18 <= j0 < 27 else 1)), 'drift', us, vs, wear=0, dens=dens))
    # the country round it, where nobody can go: the slopes go on up at the sides, and behind one it falls away to the valley and other mountains
    peaks = [(-5200, 1400, 3000, 3000), (-4300, 4300, 2300, 2400), (5100, 900, 2700, 2900), (4500, 3900, 2500, 2500), (-6400, 7600, 3700, 3300), (-2700, 8600, 2700, 2500), (700, 10200, 3900, 3300), (3300, 8300, 2900, 2500), (6700, 7400, 3500, 3200)]
    def out(x, z):
        P = np.stack([x, 0 * x, z], -1); a = np.abs(x); d = np.maximum(sm(1800, 2500, a), sm(3160, 3700, z)); y = G.land(np.clip(x, -1800, 1800), np.clip(z, -30, 3160)); r = 1 - 1.6 * np.abs(noise(P, 700, 4, 31)); low = -1700 * sm(3160, 5600, z) - 500 * sm(2300, 4000, a) * sm(3160, 4200, z); H = np.max([h * np.clip(1 - np.hypot(x - cx, z - cz) / R, 0, 1) ** 1.12 for cx, cz, h, R in peaks], 0)
        return y + low + d * (H * (.80 + .30 * r) + 150 * r)
    for x0, x1, z0, z1, n, m in ((-6600, -1800, -900, 3160, 22, 19), (1800, 6600, -900, 3160, 22, 19), (-9000, 9000, 3160, 11400, 56, 30)): b.add(Chart(lambda u, v, x0=x0, x1=x1, z0=z0, z1=z1: (lambda x, z: np.stack([x, out(x, z), z], -1))(x0 + (x1 - x0) * u, z0 + (z1 - z0) * v), (x1 - x0, z1 - z0), 'farland', np.unique(np.concatenate([np.linspace(0, 1, n + 1), (X - x0) / (x1 - x0) if n > 50 else []])), np.linspace(0, 1, m + 1), wear=0, dens=.16))
    return b
def skin(x, y):
    """how far the mountain stands out, with what the sketch leaves out: the nostrils, the lines beside them, and rock as rock is"""
    X = np.abs(x); P = np.stack([x, y, 0 * x], -1); g = lambda a, c, w, h: np.exp(-((X - a) / w) ** 2 - ((y - c) / h) ** 2); hi = sm(120, 420, y); f = G.face(x, y) + 85 * g(92, 612, 46, 42) - 95 * g(78, 590, 24, 15)
    l = np.abs(X - (150 + 1.05 * np.maximum(660 - y, 0) ** .92)); f = f - 34 * sm(34, 6, l) * sm(400, 470, y) * sm(670, 620, y) + 24 * sm(90, 40, l) * sm(38, 60, l) * sm(400, 470, y) * sm(670, 620, y)
    return f + (.25 + .75 * hi) * (17 * noise(P, 95, 3, 4) - 22 * sm(.16, 0, np.abs(noise(P, 210, 3, 9))))
def lid(a):
    """the edge of an eye, from its middle: flat above, round below, its outer corner the higher"""
    c, s = np.cos(a), np.sin(a); x = 138 * np.sign(c) * np.abs(c) ** .85; return x, (np.where(s > 0, 44, 58) * np.sign(s) * np.abs(s) ** .9) + .20 * x + 3
def mountain():
    b = Build(2); n, m = 192, 48; far = lambda a: 1 / np.maximum(np.maximum(np.abs(np.cos(a)) / 2400, np.abs(np.sin(a)) / np.where(np.sin(a) > 0, 2200, 700)), 1e-6)
    def P(u, v): a = np.pi * 1.5 - 2 * np.pi * u; t = (1 - v) ** 1.5; q = G.outline(a) + (far(a) - G.outline(a)) * t; x, y = np.cos(a) * q, G.SILL + np.sin(a) * q; return np.stack([x, y, skin(x, y)], -1)
    cut = 26 / m          # nearer the mouth finer
    for i in range(4):
        for v0, v1, dim, dens in ((0., cut, (2900, 1500), .85), (cut, 1., (1050, 640), 1.45)):
            vs = np.linspace(0, 1, m + 1); vs = vs[(vs > v0 - 1e-6) & (vs < v1 + 1e-6)]; c = Chart(lambda u, v, i=i, v0=v0, v1=v1: P((u + i) / 4, v0 + (v1 - v0) * v), dim, FACE[0], np.linspace(0, 1, n // 4 + 1), (vs - v0) / (v1 - v0), wear=0, dens=dens, seed=4.); whole = c.mesh
            def mesh(whole=whole):
                V, F, uv = whole(); e = np.zeros(len(V), bool)
                for s in (-1, 1): x = V[:, 0] * s - EX; y = V[:, 1] - EY - .20 * x - 3; e |= np.hypot(x / 149, y / np.where(y > 0, 48, 63)) < 1          # no larger than the lids can cover
                return V, F[~(e[F].any(1) | (V[F][..., 1].max(1) < -300))], uv
            b.add(c); b.charts[-1].mesh = mesh
    # the lip, back to where the throat begins
    b.add(Chart(lambda u, v: (lambda a: (lambda x, y, z0: np.stack([x * (1 - .05 * np.sin(np.pi * v)), G.SILL + (y - G.SILL) * (1 - .05 * np.sin(np.pi * v)), z0 + (-51 - z0) * v], -1))(np.cos(a) * G.outline(a), G.SILL + np.sin(a) * G.outline(a), skin(np.cos(a) * G.outline(a), G.SILL + np.sin(a) * G.outline(a))))(np.pi * 1.5 - 2 * np.pi * u), (2300, 260), LID, np.linspace(0, 1, n + 1), np.linspace(0, 1, 5), wear=0, dens=.75))
    for s in (-1, 1):          # the lids: carved, thicker than the rock about them, and over them the brow
        def L(u, v, s=s):
            a = 2 * np.pi * u * s + (0 if s > 0 else np.pi); x, y = lid(a); k = .92 + .95 * sm(.12, 1, v) * (1 - .0 * v); X = s * EX + s * x * k if s > 0 else -(EX + x * k); y = EY + y * k + (26 * np.sin(np.pi * np.clip(v * 1.2, 0, 1)) * np.clip(np.sin(a), 0, 1)); z = skin(X, y); return np.stack([X, y, np.where(v < .13, -246 + (np.maximum(z, -190) + 246) * sm(0, .13, v), np.maximum(z, -190 + 80 * v)) + 30 * np.sin(np.pi * np.clip(v, 0, 1)) ** .6 - 26 * sm(.8, 1, v)], -1)
        b.add(Chart(L, (780, 210), LID, np.linspace(0, 1, 49), np.array([0, .07, .14, .28, .45, .65, .85, 1]), wear=0, dens=1.1))
        def hole(u, v, s=s):          # from the eye's edge in to the hole in the room's wall
            a = -2 * np.pi * u * s + (0 if s > 0 else np.pi); x, y = lid(a); X = s * EX + s * x * .92 if s > 0 else -(EX + x * .92); o = np.stack([X, EY + y * .92, -246 + 0 * x], -1); c, d = np.cos(a), np.sin(a); r = 1 / np.maximum(np.abs(c) / 104, np.abs(d) / 58 + 1e-9); return o * (1 - v[..., None]) + np.stack([s * EX + (s if s > 0 else -1) * c * r, G.LOOK + 92 + d * r, -331 + 0 * x], -1) * v[..., None]
        b.add(Chart(hole, (520, 90), ('sootwall', dict(pal='burnt', row=20., wide=40.)), np.linspace(0, 1, 33), (0, .5, 1), wear=0, dens=1.)); b.lamp((s * EX, EY + 8, -262), (1., .50, .16), 120, 3.2, False); b.lamp((s * EX, EY - 10, -150), (1., .44, .13), 150, 2.4, False)
    b.lamp((0, 230, -120), (1., .42, .12), 260, 1.6, False); return b
def bones():
    """teeth, tusks and horns, and the ice under the brow"""
    b = Build(3); zt = 8.; r = np.random.default_rng(12); k = G.K
    for i, x in enumerate(np.linspace(-250, 250, 7)): y = (640 - 60 * (abs(x) / 250) ** 2) * k; w = 1.12 - .10 * (i % 2); b.tube([(x, y + 44, zt - 4), (x, y - 20, zt + 14), (x + r.uniform(-4, 4), y - 74, zt + 16), (x + r.uniform(-8, 8), y - 112 - 26 * (i % 2), zt + 4)], [38 * w, 35 * w, 21 * w, 2.5], 'bone', 9, dens=1., wear=.6)
    for s in (-1, 1): b.tube([(s * 252, 446, 128), (s * 262, 350, 142), (s * 280, 170, 112), (s * 300, -14, 58)], [4, 22, 46, 60], 'bone', 12, dens=.9, wear=1.); [b.turned([(.1 + 62 - 12 * j, 26 + 34 * j), (68 - 10 * j, 20 + 34 * j), (62 - 12 * j, 12 + 34 * j)], OLD, 14, (s * (298 - 5 * j), 62 + 9 * j), dens=.7) for j in range(2)]
    for s in (-1, 1):
        H = [vec(s * x * k, y * k, z * k + 300) for x, y, z in ((1250, 2190, -470), (1236, 2010, -520), (1190, 1800, -560), (1100, 1650, -596), (960, 1540, -640), (800, 1490, -700), (620, 1460, -780))]; b.tube(H, [3, 22, 46, 68, 90, 108, 128], 'bone', 14, up=(0, 0, 1), dens=.75, rough=lambda P: 3.5 * noise(P, 60, 2, 5) - 5 * (np.abs((np.linalg.norm(P - H[-1], axis=-1) / 42) % 1 - .5) < .12)); b.tube([H[-2] * .45 + H[-1] * .55, H[-1]], [131, 142], OLD, 16, up=(0, 0, 1), dens=.6)
    for x in np.concatenate([r.uniform(60, 420, 20) * r.choice([-1, 1], 20), r.uniform(-330, 330, 8)]):
        y = 893 + .22 * (abs(x) - 248) - 46; z = float(skin(np.array(x), np.array(y + 26.))); L = r.uniform(20, 70); b.tube([(x, y + 16, z - 12), (x, y - L * .4, z - 8), (x, y - L, z - 8)], [r.uniform(5, 9), 4, .4], 'ice', 5, dens=.8, wear=0)
    return b
def boulder(b, k, sd):
    """a rock: a square drawn over a dome, so that it has no point where all meets"""
    def P(u, v):
        x, z = 2 * u - 1, 2 * v - 1; m = np.maximum(np.abs(x), np.abs(z)); l = np.maximum(np.hypot(x, z), 1e-6); t = m * np.pi * .62; o = np.stack([x / l * np.sin(t) * 1.08, np.cos(t) * .92, z / l * np.sin(t)], -1); w = noise(o + sd, .95, 3, sd); return o * (k * (1 + .30 * w - .16 * sm(.12, 0, np.abs(noise(o - sd, .8, 2, sd + 1)))))[..., None]
    return b.patch(P, (2.9 * k, 2.9 * k), LID, 10, 10, dens=.9, solid='wall_nograb', wear=.5)
def stones(s):
    """the two plinths, the fires along the road, rocks, and what became of some who came"""
    b = Build(4); r = np.random.default_rng(8)
    for e in (-1, 1):
        a = -e * 20; at = vec(e * 590, Y(e * 590, 210) - 160, 210); M = yaw(a); b.frame(at, M=M); block(b, -200, 200, -176, 176, -60, 182, BURNT if 0 else COAL, solid=None); [b.beam((-216, y, z), (216, y, z), d, h, (0, 1, 0), CAP, end=CAP, dens=.8, n=3) for y, h, z, d in ((191, 28, 0, 384),)]; b.beam((-212, -10, 0), (212, -10, 0), 376, 60, (0, 1, 0), CAP, end=CAP, dens=.6)
        [spikes(b, [(x, 205, 172)], 34, 7) for x in (-190, 190)]; cloth(b, 0, 172, 180, 120, 150); b.frame(); s.father('gateplate', vec(e * 590, Y(e * 590, 210) + 40, 210), 5.6, M)
    P = {}
    for e in (-1, 1):
        for z in (420, 800, 1180, 1560):
            x = e * 190; y = Y(x, z); b.frame((x, y, z), 0); b.beam((0, 84, 0), (0, -44, 0), 60, 60, (0, 0, 1), COAL, dens=1., n=1); b.beam((0, 101, 0), (0, 82, 0), 84, 84, (0, 0, 1), CAP, end=CAP, dens=1.); b.beam((0, 8, 0), (0, -44, 0), 76, 76, (0, 0, 1), CAP, end=CAP, dens=.8); b.turned([(35, 164), (41, 160), (34, 142), (17, 122), (8, 116), (10, 104), (20, 100)], IRON, 12, dens=1.); b.turned([(35, 163), (30, 154), (.1, 151)], ('coal', dict(live=1.)), 12, dens=1., wear=0); b.lamp((0, 206, 0), (1., .50, .16), 190, 2.3, False); s.burns.append(((x, y + 150, z), 108, 66, dict(tongues=3))); P[e, z] = vec(x, y, z)
            [b.tube([(41 * np.sin(t), 160, 41 * np.cos(t)), (48 * np.sin(t), 172, 48 * np.cos(t)), (44 * np.sin(t), 188, 44 * np.cos(t))], [3.4, 2.8, .4], OLD, 5, dens=1.) for t in np.radians([45, 135, 225, 315])]; b.frame()
        for z0, z1 in ((420, 800), (1180, 1560)): chain(b, P[e, z0] + [0, 92, 38], P[e, z1] + [0, 92, -38], 15, 42)
    # rocks. Nobody can walk through them
    for x, z, k in ((-330, 560, 46), (-420, 620, 74), (420, 700, 58), (-300, 1010, 34), (520, 1020, 96), (330, 1370, 40), (-690, 1240, 70), (-300, 1760, 44), (360, 1880, 70), (-420, 1960, 88), (300, 2420, 52), (-330, 2520, 74), (520, 2660, 110), (-700, 2780, 130), (240, 2790, 30), (840, 1560, 150), (-900, 900, 160), (880, 540, 130), (-880, 2100, 150)):
        b.frame((x, Y(x, z), z), r.uniform(0, 360)); sd = int(r.integers(99)); w = r.uniform(.8, 1.25); boulder(b, k, sd); b.frame()
    # spears that came to nothing, each with what's left of somebody's colours
    for x, z, a, t in ((-150, 1990, 14, 40), (175, 2060, -10, 200), (215, 2010, 21, 120), (-265, 1480, -17, 300), (260, 980, 12, 20), (-250, 690, 24, 160)):
        b.frame((x, Y(x, z), z), t); q = np.radians(a); d = vec(np.sin(q), np.cos(q), 0); b.beam(d * 118, d * -20, 4.6, **PITCH); b.tube([d * 146, d * 128, d * 116], [.4, 6, 3], IRON, 5, up=(0, 0, 1), dens=1.); b.four(d * 112, d * 112 + [46, -10, 6], d * 74 + [34, -22, 9], d * 68, ('warcloth', dict(col=('#23405c', '#3c5a2c', '#6a5a2a')[int(r.integers(3))], mark='#b0a488')), two=True, bulge=5, dens=1.2); b.frame()
    for e, x, z in ((-1, -196, 2120), (1, 134, 2120)):          # in the gap of the ridge: whose road it is
        y = Y(x, z); b.frame((x, y, z), 0); b.beam((0, 330, 0), (0, -40, 0), 17, **PITCH); [b.turned([(12, h + 7), (15, h), (12, h - 7)], OLD, 8, dens=.8) for h in (60, 190, 306)]; cloth(b, 0, 292, 12, 84, 190); [tusk(b, (c * 9, 322, 0), 74, 10, c * .75, .0) for c in (-1, 1)]; lantern(b, (0, 150, 16), 4, 1.7, 120, 1.4); b.box(-14, 0, -14, 14, 200, 14); b.frame()
    return b
def buried():
    """a third father, who fell long ago: his helm, out of the snow, looking at the road"""
    b = Build(5); a, c = np.radians(17), np.radians(-13); Rz = np.array([[np.cos(a), -np.sin(a), 0], [np.sin(a), np.cos(a), 0], [0, 0, 1]]); Rx = np.array([[1, 0, 0], [0, np.cos(c), -np.sin(c)], [0, np.sin(c), np.cos(c)]]); b.frame((-470, Y(-470, 1370) - 34, 1370), M=yaw(74) @ Rx @ Rz * 1.25); S = ('rock', dict(pal='cold')); E_ = ('slabstone', dict(pal='cold')); k = dict(dens=.8, wear=.6)
    at = lambda t, r, y: vec(np.sin(t) * r, y, np.cos(t) * r); ring = lambda r, y, t0=-180, t1=180, n=25: [at(np.radians(t), r, y) for t in np.linspace(t0, t1, n)]
    b.turned([(3, 198), (34, 192), (64, 172), (86, 138), (97, 96), (99, 40), (94, -50)], S, 20, rough=lambda P: 2.4 * noise(P, 46, 3, 6), solid='wall_nograb', **k); b.tube(ring(101, 98), 10, E_, 6, up=(0, 1, 0), **k); b.tube([vec(0, 100 + 104 * np.sin(t), 104 * np.cos(t)) for t in np.linspace(0, np.pi, 13)], 9, E_, 6, up=(1, 0, 0), **k)
    for y0, y1, w in ((86, 58, 54), (42, -34, 42)): b.patch(lambda u, v, y0=y0, y1=y1, w=w: (lambda t, y: np.stack([np.sin(t) * 104, y, np.cos(t) * 104], -1))(np.radians((2 * u - 1) * w), y0 + (y1 - y0) * v), (w * 3.6, y0 - y1), 'black', 9, 1, wear=0, dens=.3)          # the slit he looked through, and his mouth
    for t in np.radians([-36, -24, -12, 0, 12, 24, 36]): b.beam(at(t, 108, 46), at(t, 104, -40), 8, 10, at(t, 1, 0), E_, end=E_, **k)
    b.tube(ring(105, 50, -58, 58, 13), 9, E_, 6, up=(0, 1, 0), **k); b.beam((0, 100, 108), (0, 44, 110), 17, 14, (0, 0, 1), E_, end=E_, **k); [b.tube([at(np.radians(e * 62), 104, 98), at(np.radians(e * 66), 106, 20), at(np.radians(e * 60), 100, -44)], [9, 15, 8], E_, 6, up=(0, 0, 1), **k) for e in (-1, 1)]
    b.tube([vec(216, 196, 26), vec(190, 146, 20), vec(150, 112, 8), vec(90, 100, 0)], [2, 14, 23, 29], E_, 10, up=(0, 0, 1), **k); b.tube([vec(-158, 118, 10), vec(-126, 106, 4), vec(-90, 100, 0)], [21, 25, 29], E_, 10, up=(0, 0, 1), rough=lambda P: 2.5 * noise(P, 14, 2, 3), caps=(1, 0), cap=S, **k); return b.frame()          # one of his horns is broken off
# ---------------------------------------------------------------- the throat
def gorge(g):
    b = Build(6); Z = np.unique(np.round(np.concatenate([[-50, -90, -140, -200], np.linspace(-300, -G.LONG, 15)]), 2)); Z = np.unique(np.concatenate([Z, [-540., -660.]]))[::-1]; q = np.linspace(0, np.pi, 13); q = np.unique(np.concatenate([q, (q[1:] + q[:-1]) / 2]))
    parts = np.array_split(np.arange(len(Z) - 1), 3)
    for ids in parts:
        zs = Z[ids[0]:ids[-1] + 2]; z0, z1 = zs[0], zs[-1]; us, vs = q / np.pi, (zs - z0) / (z1 - z0)
        def P(u, v, z0=z0, z1=z1):
            z = z0 + (z1 - z0) * v; a = (1 - u) * np.pi; p = G.bore(z, a); w, h, y = G.way_in(z); o = np.stack([p[..., 0], p[..., 1] - y - h * .35], -1); o = o / np.maximum(np.linalg.norm(o, axis=-1, keepdims=True), 1.); e = np.stack([p[..., 0], p[..., 1], z], -1); up = p[..., 1] - y; amp = 74 * sm(30, 190, up) * sm(-50, -170, z) * sm(-G.LONG, -G.LONG + 150, z); amp = amp * (1 - sm(160, 90, np.abs(z + 600)) * (p[..., 0] > 0) * sm(330, 200, up)); d = amp * np.clip(.34 + .9 * noise(e, (330, 260, 330), 4, 1451) - .8 * sm(.2, 0, np.abs(noise(e, (300, 420, 300), 3, 1452))), -.06, 1.3)
            return e + np.stack([o[..., 0] * d, o[..., 1] * d, 0 * z], -1)
        b.add(Chart(lambda u, v, P=P: P(u, v), (1150, z0 - z1), 'maw', us, vs, skip=[(22 / 24 - 1e-3, 1.01, (-540 - z0) / (z1 - z0) - 1e-6, (-660 - z0) / (z1 - z0) + 1e-6)], wear=0, dens=.95))
        b.add(Chart(lambda u, v, z0=z0, z1=z1: (lambda z: (lambda w, h, y: np.stack([(2 * u - 1) * (w + 26) , y + .6 - .0 * z, z], -1))(*G.way_in(z)))(z0 + (z1 - z0) * (1 - v)), (640, z0 - z1), 'tongue', np.linspace(0, 1, 7), 1 - vs[::-1], wear=0, dens=1.05))
    b.add(Chart(lambda u, v: np.stack([(2 * u - 1) * 400, .6 + 0 * u, -51 + 71 * v], -1), (800, 71), 'tongue', (0, 1), (0, 1), wear=0, dens=1.05)); faces(b, g, 'over_door', over=dict(rock='maw')); return b
def end(g):
    b = Build(7); G.INTO.bore(b, front=14.); w, h, y = G.throat(1.); z = -G.LONG
    for e in (-1, 1): b.beam((e * (w - 14), y + h, z + 10), (e * (w - 14), y, z + 10), 62, 70, (0, 0, 1), CAP2, end=CAP, n=2, **K); b.lamp((e * w * .4, y + 90, z + 60), (1., .44, .13), 200, 1.2, False)
    b.beam((-w - 10, y + h - 30, z + 14), (w + 10, y + h - 30, z + 14), 84, 72, (0, 1, 0), CAP2, end=CAP, **K)
    # what could come down, and never does
    z += 150; w, h, y = [float(v) for v in G.way_in(z)]; [b.beam((x, y + h + 30, z), (x, y + h - 96, z), 13, 13, (0, 0, 1), OLD, **K) for x in np.linspace(-w * .72, w * .72, 9)]; [b.tube([(x, y + h - 96, z), (x, y + h - 130, z)], [7, .6], IRON, 5, dens=.8) for x in np.linspace(-w * .72, w * .72, 9)]; [b.beam((-w * .8, y + h - q, z + 5), (w * .8, y + h - q, z + 5), 9, 15, (0, 1, 0), OLD, end=OLD, **K) for q in (24, 82)]; return b
def back():
    """where the road comes out of the hill"""
    b = Build(17); G.BACK.cover(b, G.ridge, 'drift', .6); G.BACK.bore(b); return G.BACK.house(b)
def ribs(g):
    """what holds it open: dressed stone in four places, and between them something's ribs"""
    b = Build(8)
    for t in (.16, .58, .72, .86):
        w, h, y = [float(v) for v in G.throat(t)]; z = -G.LONG * t
        for s in (-1, 1): b.beam((s * (w - 8), y + h * .74, z), (s * (w - 8), y - 4, z), 52, 44, (0, 0, 1), COAL, dens=.9, n=2); b.beam((s * (w - 10), y + 26, z), (s * (w - 10), y - 4, z), 64, 56, (0, 0, 1), CAP, end=CAP, **K); b.beam((s * (w - 12), y + h * .74, z), (s * (w - 12), y + h * .70, z), 72, 58, (0, 0, 1), CAP2, end=CAP2, **K); b.beam((s * (w - 4), y + h * .70, z), (s * w * .52, y + h * .72 + 44, z), 44, 40, (0, 1, 0), COAL, end=COAL, **K)
        b.beam((-w * .84, y + h * .72 + 32, z), (w * .84, y + h * .72 + 32, z), 46, 62, (0, 1, 0), COAL, end=COAL, dens=.8, n=2); b.beam((-w * .86, y + h * .72 + 66, z), (w * .86, y + h * .72 + 66, z), 60, 12, (0, 1, 0), CAP, end=CAP, **K); cloth(b, 0, y + h * .72 + 8, z + 26, 74, 150 if t < .6 else 96)
        for s in (-1, 1): brazier(b, s * (w - 74), y, z, .84); chain(b, (s * w * .42, y + h * .72, z), (s * w * .42, y + h * .72 - 40, z), 7); lantern(b, (s * w * .42, y + h * .72 - 36, z), 4, 2., 160, 1.5)
    for t in (.085, .255, .305, .415, .465, .515, .65, .79):
        z = -G.LONG * t; w, h, y = [float(v) for v in G.way_in(z)]
        for s in (-1, 1):
            if s > 0 and -690 < z < -510: continue
            a = .0006 + 1.30 * np.linspace(0, 1, 9) ** 1.7; p = [(lambda q: vec(q[0] * .965, y + (q[1] - y) * .965, z - 26 * np.sin(c * 1.3)))(G.bore(np.array(z), np.array(c if s > 0 else np.pi - c))) for c in a][::-1]; b.tube(p, np.array([3, 9, 14, 17, 19, 21, 23, 26, 30]) * (.75 + .25 * h / 500), ('bone', dict(pal=('#140e0a', '#3a2c20', '#6e5a42', '#a08a68', '#cbb890'))), 8, up=(0, 0, 1), dens=.8)
    return b
def lies(b, x, z, turn=0.):
    """there on the throat's floor, along its fall"""
    y = lambda q: float(G.way_in(q)[2]); a = np.arctan2(y(z + 30) - y(z - 30), 60.); c, s = np.cos(a), np.sin(a); return b.frame((x, y(z), z), M=np.array([[1, 0, 0], [0, c, s], [0, -s, c]]) @ yaw(turn))
def hall(g):
    """where those sit who ought to be at the gate: a table, a game, weapons on the wall, barrels, and a cage nobody's in just now"""
    b = Build(9); w, h, y = [float(v) for v in G.throat(.35)]; z = -G.LONG * .35; b.frame((-330, y, z), 0); b.beam((-60, 28, 0), (60, 28, 0), 62, 12, (0, 1, 0), CAP, end=CAP, dens=1.2); [b.beam((x, 23, 0), (x, -6, 0), 22, 46, (0, 0, 1), COAL, end=COAL, **K) for x in (-38, 38)]
    for e in (-1, 1): b.turned([(.1, 20), (30, 20), (34, 15), (31, -8)], CAP2, 9, (0, e * 64), rough=lambda P: 1.6 * noise(P, 16, 2, 5), dens=.9)
    [b.turned([(.1, 38), (4.4, 38), (5, 34)], ('metal', dict(pal='brass', rust=.4)) if i % 3 else OLD, 7, (x_, z_), dens=1.4) for i, (x_, z_) in enumerate(((-6, 4), (4, -9), (9, 12), (-14, -14), (16, -2), (-20, 8), (0, 18)))]; b.turned([(7, 49), (8, 47), (6, 36), (4, 34)], OLD, 8, (42, -14), dens=1.2); b.turned([(7, 49), (8, 47), (6, 36), (4, 34)], OLD, 8, (-46, 12), dens=1.2); prop(b, 'candle', (34, 34, 16), 0, 1.6, 1.) if 0 else fires(b, 36, 34, 18, .22); b.turned([(5, 39), (4, 34), (9, 34)], 'bone', 7, (36, 18), dens=1.2); glow_(b, (0, 96, 0), 150, 1.5); b.frame()
    lantern(b, (-330, y + h * .80, z), 70, 2.8, 300, 3.2); X = float(G.way_in(z)[0])
    for zz in (z + 70, z - 70): lies(b, -X + 26, zz, 90); prop(b, 'weaponrack', (0, 0, 14), 0, 1.5); b.box(-50, 0, -20, 50, 80, 34); b.frame()
    b.frame((-X + 20, y, z), 90); [cloth(b, x, 250, 16, 60, 130) for x in (-96, 96)]; b.frame()
    for x, zz, k in ((-X + 60, z + 190, 1.6), (-X + 98, z + 214, 1.3), (-X + 54, z - 196, 1.6)): lies(b, x, zz, 30); prop(b, 'keg', (0, 0, 0), 0, k); b.box(-17 * k, 0, -17 * k, 17 * k, 40 * k, 17 * k, 'wood'); b.frame()
    # opposite, beside the way up: coal for the eyes, in a heap, and the sledge it comes on
    lies(b, X - 70, z + 160); heap(b, 0, 0, 62, 46, 'coal', 0, 5); b.box(-34, 0, -34, 34, 34, 34); b.frame(); lies(b, X - 88, z - 190, -24); [b.beam((x, 6, -52), (x, 6, 52), 6, 12, (0, 1, 0), 'timber', pal='pitch', dens=.8) for x in (-24, 24)]; [b.beam((-32, 14, q), (32, 14, q), 15, 5, (0, 1, 0), 'planks', dens=.8) for q in (-42, -21, 0, 21, 42)]; heap(b, 0, 4, 26, 22, 'coal', 16, 8); b.box(-30, 0, -52, 30, 30, 52, 'wood'); b.frame()
    # the way up: a frame of dressed stone
    b.frame((X - 8, y + 2 + float(G.way_in(-600.)[2]) - y, -600.), -90)
    for e in (-1, 1): b.beam((e * 72, 164, 6), (e * 72, -8, 6), 30, 44, (0, 0, 1), CAP, end=CAP, **K); lantern(b, (e * 78, 150, 30), 6, 1.7, 130, 1.4)
    b.beam((-104, 172, 8), (104, 172, 8), 54, 32, (0, 1, 0), CAP2, end=CAP, **K); [tusk(b, (e * 66, 186, 14), 54, 10, e * .5, .1) for e in (-1, 1)]; b.frame()
    c = vec(150, y + h * .52, z - 250); chain(b, (c[0], y + h * .98, c[2]), c + [0, 118, 0], 16); b.frame(c, 20); [b.beam((38 * np.sin(q), 96, 38 * np.cos(q)), (38 * np.sin(q), 0, 38 * np.cos(q)), 4.4, skin=OLD, **K) for q in np.linspace(0, 2 * np.pi, 13)[:-1]]; [b.turned([(38, yy + 4), (42, yy), (38, yy - 4)], OLD, 12, dens=.8) for yy in (0, 48, 96)]; b.turned([(4, 122), (20, 112), (42, 97)], OLD, 12, dens=.7); b.turned([(.1, 3), (40, 3), (40, -3), (.1, -4)], PLATE, 12, dens=.8); b.frame(); return b
# ---------------------------------------------------------------- up inside the head
SKY = dict(house=BURNT, step=CAP, floor=('slabfloor', dict(pal='burnt')))
def stairs(g):
    b = Build(10); faces(b, g, 'stairs', over=SKY); x0 = float(G.way_in(-600.)[0]) - 8; a, c, d = x0 + 90, x0 + 236, x0 + 146 + 2 * G.STAIR - 0; lantern(b, (x0 + 60, 74, -548), 8, 1.7, 180, 2.6); lantern(b, (x0 + 60, 74, -652), 8, 1.7, 180, 2.6); mid = (-112 + G.LOOK) / 2
    for i in range(3): t = (i + .7) / 3.4; lantern(b, (a + 12, -112 + (mid + 112) * t + 150, -660 - 530 * t), 8, 1.5, 190, 3.); lantern(b, (c + G.STAIR - 12, mid + (G.LOOK - mid) * t + 150, -1190 + 530 * t), 8, 1.5, 190, 3.)
    lantern(b, ((a + d) / 2, mid + 184, -1250), 14, 2., 230, 3.2); lantern(b, (520, G.LOOK + 184, -600), 10, 1.8, 220, 3.); return b
def room(g):
    """behind the eyes: a stoker's room. Two fires that are never let out, coal, a bed, and the best view of the road there is"""
    b = Build(11); faces(b, g, 'room', over=SKY); y = G.LOOK; R, front, back = 430., -330., -660.; H = 230.
    for x in (-430, -140, 140, 430): b.beam((x, y + H - 14, back), (x, y + H - 14, front), 32, 28, (0, 1, 0), CAP2, end=CAP2, **K); [b.beam((x, y + H - 28, z), (x, y, z), 32, 26, (1, 0, 0), CAP, end=CAP, **K) for z in (front - 8, back + 8)] if abs(x) < 400 else 0
    for s in (-1, 1):          # round each eye, on the inside: a mouth of stone with a hood, and the iron that keeps the coals in
        x = s * EX; [b.beam((x + e * 118, y + 168, front - 8), (x + e * 118, y, front - 8), 28, 36, (0, 0, 1), CAP, end=CAP, **K) for e in (-1, 1)]; b.beam((x - 138, y + 172, front - 12), (x + 138, y + 172, front - 12), 48, 30, (0, 1, 0), CAP2, end=CAP, **K); b.beam((x - 104, y + 18, front - 10), (x + 104, y + 18, front - 10), 30, 34, (0, 1, 0), CAP, end=CAP, **K); b.beam((x - 90, y + 42, -300), (x + 90, y + 42, -300), 8, 18, (0, 1, 0), PLATE, end=OLD, **K); b.flat((x - 96, y + 46, -250), (192, 0, 0), (0, 0, -48), 'cinderbed', wear=0, two=True, dens=1.); b.beam((x - 96, y + 44, -252), (x + 96, y + 44, -252), 9, 26, (0, 1, 0), OLD, end=OLD, **K); b.lamp((x, y + 70, front - 60), (1., .50, .17), 260, 3.6, False)
    b.frame((62, y, back + 78), 0); heap(b, 0, 0, 92, 62, 'coal', 0, 3); b.box(-60, 0, -60, 60, 44, 52); b.beam((-74, 88, -52), (-88, 3, -20), 5, **PITCH); b.beam((-86, 12, -24), (-92, 1, -10), 22, 3, skin=OLD, **K); b.frame()
    b.frame((-330, y, back + 96), 90); b.beam((0, 14, -62), (0, 14, 62), 76, 14, (0, 1, 0), CAP, end=CAP, **K); [b.beam((0, 8, e * 44), (0, 0, e * 44), 60, 18, (0, 0, 1), COAL, end=COAL, **K) for e in (-1, 1)]; b.patch(lambda u, v: np.stack([(u - .5) * 88, 24 - 15 * np.abs(2 * u - 1) ** 9 + 1.6 * np.sin(v * 8 + 5 * u), -24 + v * 84], -1), (88, 84), ('hide', dict(s=5)), 11, 7, two=True, wear=.3); b.turned([(.1, 33), (12, 31), (17, 25), (15, 19)], CAP2, 8, (0, -46), rough=lambda P: 1.6 * noise(P, 12, 2, 7)); b.box(-40, 0, -64, 40, 22, 64, 'stone'); b.frame()
    b.turned([(.1, 24), (20, 24), (23, 19), (21, 0)], CAP2, 9, (0, front - 74), dens=.9) if 0 else [b.turned([(.1, y + 24), (20, y + 24), (23, y + 19), (21, y)], CAP2, 9, (-76, front - 44), dens=.9)]
    b.frame((-90, y, back + 14), 0); prop(b, 'weaponrack', (0, 0, 10), 0, 1.35); b.box(-50, 0, 0, 50, 70, 32); b.frame(); cloth(b, 172, y + 196, back + 14, 90, 110); lantern(b, (-300, y + H - 8, -500), 26, 2.2, 230, 2.8); lantern(b, (240, y + H - 8, -520), 26, 2.2, 230, 2.8); return b
def whole():
    g = G.build(); s = Front()
    s.put_(snow(), 'land'); s.put_(mountain(), 'face'); s.put_(bones(), 'bones', .85); s.put_(stones(s), 'road', .85); s.put_(buried(), 'road', .85); s.put_(gorge(g), 'throat'); s.put_(end(g), 'throat'); s.put_(back(), 'road', .6); s.put_(ribs(g), 'ribs'); s.put_(hall(g), 'hall'); s.put_(stairs(g), 'stairs'); s.put_(room(g), 'room')
    for e in (-1, 1): s.burns += [((e * 78, 604, float(skin(np.array(78.), np.array(590.))) + 40), 330, 26, dict(kind='smoke', inner='#b4b6bc', thick=90, drift=(e * 60, 150)))]
    s.mist([(0, -110, -1130), (90, -60, -900)], [330, 330], (1., .44, .13), .34, .8); s.grey = g; return s
if __name__ == '__main__': whole().part(int(sys.argv[1]), sys.argv[2])
