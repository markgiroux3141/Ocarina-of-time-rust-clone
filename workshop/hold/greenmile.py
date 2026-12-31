"""The green mile, painted: the foot of the road up, a wooded valley with a brook, and people of stone who've stood in it long enough for moss. climb.py says how the road, the brook
and the ground run; what's here is seen and bumped into. Painted as the Grin is (front.py); DRAFT=1 paints a quarter as fine.

The wood: some two dozen things that grow (KINDS) are painted once, each on its own, with the sun where it is here. Then they're set out by the hundred, larger or smaller and turned
a little, never so far that their bright side would look away from the sun. So a tree costs its triangles and nothing else, and those near one another are one object, which isn't drawn
when nobody sees it. Grass and flowers are cards."""
import os, sys
import numpy as np
os.environ.setdefault('WORKSHOP_WORLD', 'hold'); os.environ.setdefault('WORKSHOP_PLACE', 'mile')
HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path[:0] = [p for p in (HERE, os.path.join(SHOP, 'craft'), SHOP) if p not in sys.path]
import front as F
from front import Front, Site, Build, Chart, Dusk, vec, yaw, noise, sm, tusk, block, form, skins, mix, ramp, land, paints, boulder, lantern, COAL, CAP, CAP2, OLD, IRON, K, PITCH, cloth, prop, heap, stone_
from dwell import entrance, moves, door_id, window
from concepts.vale import picture
from buildings.designs import nature as N
from cold import _line, off, beacon
from tunnel import Mouth
import climb as C
S = C.MILE; SUN = (-.52, .80, .30)
ROAD, SIDE_ = _line([(S, 0, 1), *[(w, k, k) for w, k in zip(C.MILE_ON, (0, 1))]]), _line([(C.GROTTO, 0, 1), (C.CAIRN, 0, 1)])
# ---------------------------------------------------------------- what it's made of
@paints.skin(1)
def forest(q, **_):
    """the wood's floor: grass where there's light, moss and needles where there isn't, rock where it's steep, a road of flags half gone under leaves, and the brook's bed"""
    x, y, z = q.P[..., 0], q.P[..., 1], q.P[..., 2]; n, f, g = q.n(210, 3, 1801), q.n(38, 3, 1802), q.n(8, 2, 1803); up = land.normals(q.P)[..., 1]; hi = sm(350, 1050, y + 160 * n); d, _k = off(ROAD, x, z); p, _k = off(SIDE_, x, z); w, wy = C.brook_off(x, z)
    G = skins.SKIN['ground']; c, h = G(q, base='lush', second='moss', stone='grey', much=.55, steep='soil'); b = G(q, base='grass', second='dry', stone='grey', much=.45, steep='soil'); c, h = land.over((c, h), b, hi * .8)
    lit = land.lay('litter', x * .3, z * .3, n); c, h = land.over((c, h), lit, sm(.10, .55, q.n((160, 90, 160), 3, 1804) + .35 * f) * .85)
    r = skins.SKIN['rock'](q, pal='grey'); ledge = sm(.05, .30, q.n((230, 17, 230), 3, 1805) + .30 * f) * sm(.22, .48, up); steep = sm(.78, .60, up + .08 * f + .05 * n) * (1 - .9 * ledge); c, h = land.over((c, h), (r[0] * (.96 + .10 * n)[..., None], np.broadcast_to(r[1], x.shape)), steep); m = land.lay('moss', x * .3 + y * .2, z * .3 + y * .2, n); c, h = land.over((c, h), m, steep * sm(.05, .42, q.n((60, 34, 60), 3, 1806) + .5 * n + .2 * up) * .9)
    e = d - 46 + 17 * f + 6 * g; dirt = land.lay('dirt', x * .3, z * .3, n); c = c * (1 - .16 * sm(60, 0, e))[..., None]; c, h = land.over((c, h), dirt, sm(12, -8, e)); D, i, _o = land.cells(np.stack([x, 0 * x, z], -1), (46, 1e6, 41), 1807, .8); fl = ramp(.50 + .22 * (i - .5) + .07 * g + .05 * f, *skins.STONE['grey']) * (.50 + .50 * sm(.02, .08, D))[..., None]; fh = 3.2 * sm(.01, .11, D) + .5 * g + 1.6 * (i - .5)
    c, h = land.over((c, h), (fl, fh), sm(2, -16, e) * sm(-.42, -.05, 1.0 * n + .7 * f + .8 * (i - .5) - .55 * sm(20, 46, d) + .30)); c, h = land.over((c, h), lit, sm(4, -6, e) * sm(.16, .42, q.n((44, 60, 44), 3, 1808) + .25 * f + .5 * sm(26, 48, d)) * .9)
    t = p - 24 + 15 * f + 5 * g; c, h = land.over((c, h), dirt, sm(9, -9, t) * sm(30, 60, d) * .85)
    s = skins.SKIN['rubble'](q, pal='grey', size=(17, 9, 17)); wet = sm(26, -4, y - wy + 5 * f) * sm(170, 120, w); c, h = land.over((c, h), (s[0] * (1 - .42 * sm(8, -8, y - wy))[..., None], s[1]), wet); return c, h
def mossed(c, h, q, much, seed):
    """moss on whatever looks up"""
    up = land.normals(q.P)[..., 1]; m = sm(.0, .5, q.n((40, 26, 40), 3, seed) + .55 * up + much - .55); g = land.lay('moss', q.P[..., 0] * .4 + q.P[..., 1] * .3, q.P[..., 2] * .4 + q.P[..., 1] * .3, q.n(120, 2, seed + 1)); return land.over((c, np.broadcast_to(h, m.shape) * 1.), g, m)
@paints.skin(1)
def oldstone(q, pal='ash', **_): c, h = skins.SKIN['slabstone'](q, pal='grey')[:2]; return mossed(c, h, q, .42, 1811)
@paints.skin(1)
def felled(q, **_):
    """the end of a great trunk: rings far enough apart to be seen from the road, bark round them, and the cracks of its drying"""
    x, y = q.U - q.W * .5, q.V - q.H * .5; m = min(q.W, q.H) / 2; o = np.hypot(x, y) / m; r = np.hypot(x - .10 * m, y + .07 * m) + .035 * m * q.m(m * .5, m * .5, 2, 2); a = np.arctan2(y + .07 * m, x - .10 * m)
    g = np.sin(r / m * 2 * np.pi * 6.5 + .5 * q.m(m * .3, m * .3, 2, 3)); ck = 0 * r
    for w, s, l in ((.5, .05, .95), (2.3, .035, .7), (-1.9, .04, .85), (-.6, .025, .5)): e = np.abs(np.angle(np.exp(1j * (a - w - .10 * np.sin(r / m * 9))))) * r / m; ck = np.maximum(ck, sm(s, s * .3, e) * sm(l, l * .8, r / m))
    bark = sm(.90, .95, o + .012 * q.m(5, 5, 2, 5)); v = .60 + .13 * g + .05 * q.m(4, 4, 2, 4) - .42 * ck - .20 * sm(.55, .0, r / m) ; c = ramp(v, *skins.WOOD['old']); c = mix(c, np.array([.10, .075, .05]) * (1 + .3 * q.m(4, 4, 2, 6))[..., None], bark); return mossed(c, .5 * g - 1.5 * ck + 1.2 * bark, q, .45, 1816)
@paints.skin(1)
def fallen(q, **_): c, h = skins.SKIN['bark'](q)[:2]; return mossed(c, h, q, .62, 1815)
@paints.skin(1)
def grotrock(q, **_): c, h = skins.SKIN['rock'](q, pal='grey')[:2]; return mossed(c, h, q, .50, 1819)
OLDS = ('oldstone', {})
@paints.skin(1)
def oldwall(q, **_): c, h = skins.SKIN['ashlar'](q, pal='grey', row=26., wide=52.)[:2]; return mossed(c, h, q, .26, 1823)
# ---------------------------------------------------------------- the ground
def even(P, a):
    """where the lines of a piece of ground belong on its picture, so that a steep part gets as much of it as it's high, and how long that is"""
    l = np.linalg.norm(np.diff(P, axis=a), axis=-1); l = np.quantile(l, .8, axis=1 - a); c = np.concatenate([[0], np.cumsum(l)]); return c / c[-1], float(c[-1])
def ground(L):
    b = Build(1); w = C.PIECE * C.CELL
    from scipy.ndimage import map_coordinates, spline_filter; k_ = C.CELL / C.SUB; soft = [spline_filter(y, 3) for y in (L.y, L.low)]
    for i, j, low in [(i, j, l) for i, j in L.pieces() for l in (0, 1)]:
        P, d, on = L.layer(i, j, low)
        if not on.any(): continue
        n = len(P); high = lambda x, z, S=soft[low]: map_coordinates(S, [((z - L.lo[1]) / k_).ravel(), ((x - L.lo[0]) / k_).ravel()], order=3, mode='nearest', prefilter=False).reshape(np.shape(x)); near = d.min(); xs, zs = P[0, :, 0], P[:, 0, 2]; tu, lu = even(P, 1); tv, lv = even(P, 0)
        c = Chart(lambda u, v, xs=xs, zs=zs, tu=tu, tv=tv, high=high: (lambda x, z: np.stack([x, high(x, z), z], -1))(np.interp(u, tu, xs), np.interp(v, tv, zs)), (lu, lv), 'forest', tu, tv, wear=0, dens=1.05 if near < 20 else (.78 if near < 180 else .36)); b.add(c); e = np.arange((n - 1) ** 2)[on.ravel()]; a = e // (n - 1) * n + e % (n - 1); T = np.stack([np.stack([a, a + n, a + n + 1], 1), np.stack([a, a + n + 1, a + 1], 1)], 1).reshape(-1, 3); U, V_ = np.meshgrid(tu, tv); r = (P.reshape(-1, 3), T, np.stack([U.ravel(), V_.ravel()], -1)); b.charts[-1].mesh = lambda r=r: r
    for G, on in L.walls:          # its sides, a dozen squares at a time
        E = np.concatenate([G[:, -5:-1], G, G[:, 1:5]], 1); S_ = [spline_filter(E[..., k], 3) for k in range(3)]; rows = len(G)
        for j in range(0, G.shape[1] - 1, 12):
            Q = G[:, j:j + 13]; n = Q.shape[1]; o = on[:, j:j + 12]
            if not o.any(): continue
            tu, lu = even(Q, 1); tv, lv = even(Q, 0); f = lambda u, v, j=j, n=n, tu=tu, tv=tv, S_=S_: (lambda r, c: np.stack([map_coordinates(s, [r.ravel(), c.ravel()], order=3, mode='mirror', prefilter=False).reshape(r.shape) for s in S_], -1))(*np.broadcast_arrays(np.interp(v, tv, np.arange(rows)), 4. + j + np.interp(u, tu, np.arange(n))))
            b.add(Chart(f, (lu, lv), 'forest', tu, tv, wear=0, dens=.72)); a, c = np.nonzero(o); a = a * n + c; T = np.stack([np.stack([a, a + n, a + n + 1], 1), np.stack([a, a + n + 1, a + 1], 1)], 1).reshape(-1, 3); U, V_ = np.meshgrid(tu, tv); r = (Q.reshape(-1, 3), T, np.stack([U.ravel(), V_.ravel()], -1)); b.charts[-1].mesh = lambda r=r: r
    return b
PEAKS = [(500, -9800, 7400, 6600), (-5200, -8200, 4200, 4200), (5600, -7600, 3900, 4200), (-7800, -600, 2900, 3600), (7400, 1200, 2700, 3500), (-6200, 6200, 2100, 3000), (5200, 7600, 2300, 3000), (0, 10400, 2500, 3400)]
def outer(L, x, z):
    P = np.stack([x, 0 * x, z], -1); y, d = L.v.h(x, z, True); r = 1 - 1.6 * np.abs(noise(P, 900, 4, 31)); H = np.max([h * np.clip(1 - np.hypot(x - cx, z - cz) / R, 0, 1) ** 1.12 for cx, cz, h, R in PEAKS], 0); base = np.interp(z, [-9000, -3300, 0, 4300, 9500], [2300, 1650, 900, 420, 150]) + H * (.82 + .28 * r) + 190 * r; k = sm(640, 2100, d); return y - (70 * sm(640, 480, d) + 420 * sm(520, 200, d)) * (1 - k) + (base - y) * k, d
def far(L):
    """the hills round it, wood after wood, and the Tor's own mountain at the end of the road"""
    b = Build(2); G = np.linspace(-10200, 10200, 73); n = 12
    for i in range(6):
        for j in range(6):
            x, z = G[j * n:j * n + n + 1], G[i * n:i * n + n + 1]; X, Z = np.meshgrid(x, z); d = L.v.off(X, Z)[0]; skip = [(e / n, (e + 1) / n, a / n, (a + 1) / n) for a in range(n) for e in range(n) if d[a:a + 2, e:e + 2].max() < 470]
            if len(skip) < n * n: b.add(Chart(lambda u, v, x=x, z=z: (lambda X, Z: np.stack([X, outer(L, X, Z)[0], Z], -1))(x[0] + (x[-1] - x[0]) * u, z[0] + (z[-1] - z[0]) * v), (3400, 3400), ('heights', dict(tree=2000., snow=3500.)), np.linspace(0, 1, n + 1), np.linspace(0, 1, n + 1), skip=skip, wear=0, dens=.17))
    return b
# ---------------------------------------------------------------- what grows
KINDS = dict(oak=[lambda: N.oak(3, 1.55), lambda: N.oak(8, 1.75), lambda: N.oak(14, 1.45)], pine=[lambda: tall(3, 640, 132), lambda: tall(5, 740, 146), lambda: tall(11, 560, 118)], bush=[lambda: N.bush(2, .62), lambda: N.bush(9, .78)], fern=[lambda: N.fern(4, 1.0), lambda: N.fern(7, .8)], shroom=[lambda: N.shrooms(3, .62), lambda: N.shrooms(12, .75)],
    rocks=[lambda: mossy(N.rocks(2, 1.2)), lambda: mossy(N.rocks(6, 1.5)), lambda: mossy(N.rocks(9, .8))], stump=[lambda: stump()], reeds=[lambda: brown(N.reeds(3)), lambda: brown(N.reeds(8, 12))])
WIDE = dict(oak=100, pine=44, rocks=96, stump=76, bush=54, fern=50, shroom=62, reeds=0)          # how far each reaches below the height of a head: that much stays clear of the road
FOOT = dict(oak=60, pine=34, stump=40)          # a tree needs level ground only round its trunk
TRUNK = dict(oak=(34, 58), pine=(20, 34), rocks=(0, 34), stump=(24, 24), bush=(0, 20), fern=(0, 8), shroom=(0, 14), reeds=(0, 14))          # half as wide as its box, and as its foot, at its own size
def tall(seed, H, R):
    """a pine that's grown up among others: a bare trunk, with stumps of boughs, and its needles high over the road"""
    b = Build(seed); r = b.r; l = r.uniform(-16, 16, 2); b.tube([(l[0], H * .92, l[1]), (l[0] * .4, H * .45, l[1] * .4), (0, 40, 0), (0, 0, 0)], [4, 15, 22, 28], 'bark', 9, dens=.8, size=9.); N.roots(b, 21, 5, seed, long=(28, 50), high=(18, 30), th=(7, 10), dens=.75); n = 6; f = r.uniform(0, 6, n)
    for i in range(n):
        t = i / (n - 1); y = H * (1. - .56 * t); q = R * (.24 + .76 * t); h = H * (.13 + .035 * t); x, z = l * np.interp(y, [0, H], [0, 1]); w = lambda a, v, i=i: 1 + v ** 2 * (.15 * np.sin(8 * a + f[i]) + .09 * np.sin(3 * a + 2 * f[i])); d = lambda P, i=i: 5 * noise(P, 40, 2, seed + i)
        b.turned([(1, y), (q * .45, y - h * .40), (q * .82, y - h * .80), (q, y - h * 1.08)], ('needles', {}), 14, (x, z), rough=d, wob=w, wear=0, dens=.8); b.turned([(q, y - h * 1.08), (q * .3, y - h * .82), (4, y - h * .7)], ('needles', {}), 14, (x, z), rough=d, wob=lambda a, v, w=w: w(a, 1 - v), wear=0, dens=.45)
    for i in range(5): y = H * r.uniform(.16, .34); a = r.uniform(0, 6.28); u = vec(np.sin(a), 0, np.cos(a)); b.tube([u * r.uniform(34, 62) + [0, y + r.uniform(-14, 6), 0], u * 12 + [0, y, 0]], [1, 4.5], 'bark', 5, wear=0, dens=.8)
    return b
def brown(b):
    for c in b.charts:
        if c.k.get('pal') == 'dark': c.k = {**c.k, 'pal': 'old'}
    return b
def mossy(b):
    for c in b.charts: c.skin = ('grotrock', {})
    return b
def stump(): b = Build(4); b.turned([(1, 34), (17, 33), (23, 30), (24, 14), (30, 0), (38, -10)], 'fallen', 11, rough=lambda P: 2.4 * noise(P, 26, 2, 5), wear=0, dens=.8); N.roots(b, 26, 6, 4, long=(30, 48), high=(12, 20), th=(7, 10), dens=.7); return b
LIMBO = lambda i: vec(60000 + 1600 * i, 0, 0)          # where they're painted: nobody sees that far
class Wood:
    """what stands where: (kind, which, x, y, z, how large, how far turned)"""
    def __init__(s, g, L):
        s.L, s.all, s.taken = L, [], [(p[0], p[2], 205) for _w, p, *_ in g.bodies] + [(x, z, 200) for x, z in g.crossings] + [(g.toll[0], g.toll[1], 230), (2085, 420, 190), (-2150, -940, 300)] + [(p[0], p[2], 120) for p in (g.log[0](t, 0, 0) for t in range(-440, 441, 80))]; r = np.random.default_rng(8); v = L.v; s.ends = C.MILE_ENDS
        def room(x, z, far, road, kind, q):
            """far: from what's there already; road: from the road's middle. Its edge keeps off the flags"""
            road = max(road, 52 + WIDE[kind] * q)
            if any(-80 < a < 470 and abs(q) < 330 for a, q in (m.way(x, z) for m in s.ends)): return None
            d, c, _y = (float(a) for a in v.off(x, z)); w = float(C.brook_off(np.array([x]), np.array([z]))[0][0]); p = float(off(SIDE_, np.array([x]), np.array([z]))[0][0])
            return None if c < road or p < min(road, 40 + WIDE[kind] * q) or w < (104 if kind != 'reeds' else 62) or any(np.hypot(x - a, z - b) < max(q * (1 if far > 60 else .55), 20) for a, b, q in s.taken) or any(np.hypot(x - t[2], z - t[4]) < far + (0 if t[0] in ('oak', 'pine') else -far * .5) for t in s.all) else d
        def grow(kind, n, sizes, far, road, beside, turn=36., low=.02, high=.99, deep=640, where=lambda k, d, x, z: True):
            m = 0
            for _ in range(n * 14):
                if m == n: break
                k = r.uniform(low, high); way = C.GROTTO if r.random() < .10 else (C.CAIRN if r.random() < .10 else S); x, z, _d = way.beside(k if way is S else r.random(), r.choice([-1, 1]) * r.uniform(*beside)); q = r.uniform(*sizes); d = room(x, z, far, road, kind, q)
                if d is None or d > deep or not where(k, d, x, z) or not s.level(x, z, (FOOT.get(kind) or WIDE[kind]) * q, .62 if kind not in ('oak', 'pine') else 1.05): continue
                i = int(r.integers(len(KINDS[kind]))); s.put(kind, i, x, z, q, r.uniform(-turn, turn)); m += 1
        grow('oak', 92, (.85, 1.25), 235, 225, (225, 640), high=.72, where=lambda k, d, x, z: r.random() > k * 1.1); grow('pine', 225, (.8, 1.35), 118, 128, (130, 700), where=lambda k, d, x, z: r.random() < .25 + 1.1 * k)
        grow('rocks', 70, (.6, 1.5), 90, 105, (110, 420)); grow('bush', 90, (.8, 1.4), 84, 92, (95, 330), high=.85); grow('stump', 11, (.8, 1.3), 120, 105, (110, 260)); grow('fern', 130, (.8, 1.5), 48, 66, (68, 330)); grow('shroom', 34, (.7, 1.4), 60, 82, (86, 300), high=.7)
        b = C.brook_(); at = lambda: (lambda p, o: (p[0] + o[0], p[1] + o[1]))(b.P[int(r.integers(len(b.P))), :2], r.uniform(-1, 1, 2) * 100)
        for _ in range(900):
            x, z = at(); w, wy = (float(a[0]) for a in C.brook_off(np.array([x]), np.array([z]))); y = float(L.h(x, z))
            if 60 < w < 92 and float(v.off(x, z)[1]) > 84 and -16 < y - wy < 9 and v.off(x, z)[0] < 60 and all(np.hypot(x - t[2], z - t[4]) > 74 for t in s.all if t[0] == 'reeds') and all(np.hypot(x - a, z - c) > 150 for a, c in g.crossings): s.put('reeds', int(r.integers(2)), x, z, r.uniform(.6, .95), r.uniform(-36, 36))
    def level(s, x, z, R, most):
        """whether something as wide as that stands there without showing its underside"""
        a = np.linspace(0, 2 * np.pi, 13)[:-1]; y = s.L.h(np.r_[x, x + R * np.sin(a)], np.r_[z, z + R * np.cos(a)]); return float(np.ptp(y)) < most * 2 * R
    def put(s, kind, i, x, z, k, turn): R = TRUNK[kind][1] * k; a = np.linspace(0, 2 * np.pi, 9)[:-1]; y = float(np.min(s.L.h(x + R * np.sin(a), z + R * np.cos(a)))) - (2 if kind in ('fern', 'shroom', 'reeds') else 5); s.all.append((kind, i, x, y, z, k, turn))
    def solids(s, b):
        for kind, i, x, y, z, k, t in s.all:
            w = TRUNK[kind][0] * k
            if w and float(s.L.v.off(x, z)[0]) < 80: b.frame((x, y, z), t); b.box(-w, -20, -w, w, (260 if kind != 'stump' else 34 * k), w, 'wall_nograb' if kind != 'stump' else 'wood')
            if kind == 'rocks' and float(s.L.v.off(x, z)[0]) < 80:
                for P, f in KINDS['rocks'][i]().boxes: b.boxes.append((P * k @ yaw(t).T + [x, y, z], f))
        return b.frame()
# ---------------------------------------------------------------- what stands on it
def mossline(b, *a, **k): return b.beam(*a, skin=OLDS, end=OLDS, **{**dict(dens=.95), **k})
def crossings(s, b, g, L):
    """a bridge of slabs, stones to step on, and the tree that fell where somebody ought to have built one"""
    r = np.random.default_rng(5)
    for kind, f, x, z in g.over:
        o = f(0, 0, 0); X, Z = f(1, 0, 0) - o, f(0, 0, 1) - o; M = np.stack([-X, np.cross(Z, -X), Z], 1); M /= np.linalg.norm(M, axis=0)
        if kind == 'bridge':
            b.frame(o, M=M); [mossline(b, (-68, -4 + e, q), (68, -4 + e, q), 47, 24, (0, 1, 0)) for q, e in zip(np.linspace(-102, 102, 5), r.uniform(-1.2, 1.2, 5))]; b.box(-66, -30, -124, 66, 7, 124, 'stone')
            for e in (-1, 1):
                [mossline(b, (e * 76, 14, q - 27), (e * 76, 14, q + 27), 19 + r.uniform(-1, 2), 54 + r.uniform(-4, 4), (0, 1, 0)) for q in np.linspace(-96, 96, 4)]; mossline(b, (e * 76, 45, -124), (e * 76, 45, 124), 27, 10, (0, 1, 0), n=3); [mossline(b, (e * 76, 66, q), (e * 76, -130, q), 34, 34, (0, 0, 1)) for q in (-128, 128)]; b.box(min(e * 64, e * 92), -30, -140, max(e * 64, e * 92), 50, 140)
            [mossline(b, (-98, -62, e * 132), (98, -62, e * 132), 62, 108, (0, 1, 0), n=3) for e in (-1, 1)]
            A = [vec(0, -150 + 126 * np.sin(t), 104 * np.cos(t)) for t in np.linspace(0, np.pi, 9)]; [mossline(b, p, q, 116, 26, (p + q) / 2 - vec(0, -150, 0), dens=.7) for p, q in zip(A, A[1:])]; b.frame()
        else:
            for i, c in enumerate((-92, 0, 92)): p = f(12 * (-1) ** i, 0, c); b.frame(p, r.uniform(0, 360)); b.turned([(1, 3), (30, 2.5), (39, -4), (43, -24), (46, -60)], OLDS, 10, rough=lambda P, i=i: 3 * noise(P, 26, 2, 9 + i) * (P[..., 1] < 0), wear=0, dens=1.); b.box(-32, -60, -32, 32, 2, 32, 'stone')
            b.frame()
    f, a, c = g.log; p, q = f(-330, 46, 0), f(330, 46, 0); d = (q - p) / np.linalg.norm(q - p); P = [p + (q - p) * t for t in np.linspace(1, 0, 8)]; b.tube(P, [37, 39, 40, 41, 43, 45, 47, 50], 'fallen', 12, up=(0, 1, 0), rough=lambda P: 3 * noise(P, 46, 2, 6), caps=(1, 0), cap='felled', wear=0, dens=.9); b.charts[-1].dens = 3.
    w_ = np.cross(d, (0, 1, 0)); b.frame(p + d * 6, M=np.stack([w_, -d, np.cross(w_, -d)], 1)); b.turned([(.1, 44), (24, 40), (46, 30), (62, 14), (66, 2), (58, -8), (40, -14)], ('ground', dict(base='soil', second='moss', stone='grey', much=.35, steep='soil')), 15, rough=lambda P: 9 * noise(P, 34, 3, 8), wear=0, dens=1.)          # torn out, with the earth still on it
    e = np.random.default_rng(21); rise = lambda k: np.interp(k, [0, 24, 46, 62, 66, 74], [44, 40, 30, 14, 2, -12]); M_ = np.stack([w_, -d, np.cross(w_, -d)], 1); o_ = p + d * 6
    for i in range(13):          # roots that run over it, in and out of the earth
        a_, w = i * 2 * np.pi / 13 + e.uniform(-.2, .2), e.uniform(-.7, .7); K_ = np.linspace(e.uniform(4, 22), 74, 6); A_ = a_ + w * (K_ / 74) ** 1.5; b.tube([(k * np.cos(t), rise(k) + e.uniform(-1, 5), k * np.sin(t)) for k, t in zip(K_[::-1], A_[::-1])], [6.5, 6, 5.5, 5, 4, 1.5], 'bark', 5, wear=0, dens=1.)
    for i in range(8): a_, k = i * 2.4, (1, 50, 36, 58, 28, 54, 44, 60)[i]; b.frame(o_ + M_ @ vec(k * np.cos(a_), rise(k) - 1, k * np.sin(a_)), M=M_); boulder(b, e.uniform(7, 12), 40 + i)          # and stones still held in it
    b.frame()
    for t in np.linspace(-300, 300, 7): b.frame(f(t, 46, 0), M=np.stack([d, vec(0, 1, 0), np.cross(d, (0, 1, 0))], 1)); b.box(-52, -44, -30, 52, 42, 30, 'wood'); b.box(-52, -30, -42, 52, 30, 42, 'wood')
    for t, l, e in ((-214, 96, 1), (-120, 70, -1), (238, 84, 1), (290, 60, -1)): o = f(t, 46, 0); w = np.cross(d, (0, 1, 0)) * e; b.frame(); b.tube([o + w * (30 + l) + [0, 46 + l * .3, 0], o + w * (26 + l * .5) + [0, 34, 0], o + w * 20 + [0, 12, 0]], [2, 8, 13], 'fallen', 7, wear=0, dens=.9)
    for i in range(9): a_ = i * .698; o = f(-330, 46, 0); w = np.cross(d, (0, 1, 0)); u = w * np.cos(a_) + vec(0, np.sin(a_), 0); b.tube([o - d * r.uniform(-14, 46) + u * r.uniform(108, 146), o - d * r.uniform(8, 22) + u * 78, o - d * 10 + u * 42, o - d * 4 + u * 12], [1, 6, 10, 13], 'fallen', 6, wear=0, dens=.8)
    return b.frame()
def stones(s, L, g):
    """what the Tor left standing by the road"""
    b = Build(7); r = np.random.default_rng(3)
    x, z, _y, d = S.at(.035); b.frame((x, float(L.h(x, z)), z), 180 - d)
    for e in (-1, 1): mossline(b, (e * 146, 330, 0), (e * 156, -50, 0), 84, 74, (0, 0, 1), n=4, dens=.8); b.box(e * 152 - 40, -40, -38, e * 152 + 40, 330, 38); [lantern(b, (e * 100, 232, 26), 14, 1.7, 180, 1.6)]
    mossline(b, (-236, 362, 0), (236, 362, 0), 96, 62, (0, 1, 0), n=5, dens=.8); [tusk(b, (e * 196, 388, 0), 128, 18, e * .5, .1) for e in (-1, 1)]; [cloth(b, q, 326, 40, 56, 150) for q in (-46, 46)]; b.frame()
    for who, p, k, turn in g.bodies:
        a = np.radians(180 - turn); M = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]); s.father(who, p, k, M); w = 46 * k
        if k < 3: b.frame((p[0], float(L.h(p[0], p[2])), p[2]), 180 - turn); mossline(b, (-w * .95, 2, 0), (w * .95, 2, 0), w * 1.7, 30, (0, 1, 0), n=2, dens=.8); b.box(-w * 1.05, -20, -w * 1.05, w * 1.05, 100 * k, w * 1.05)
        else: b.frame((p[0], float(L.h(p[0], p[2])), p[2]), 180 - turn); b.box(-w * .95, -20, -w * .95, w * .95, 80 * k, w * .95)
    b.frame()
    for i, (x, y, z, d) in enumerate(C.mile_poles(L.h)): beacon(s, b, x, y, z, 180 - d)
    return b.frame()
def hollow(b, L):
    """off to the right, at the end of the side way: a hole under rock. Its front is one piece of rock, from a little way into the hole out to where it runs into the hillside"""
    m = C.HOLLOW; m.bore(b, floor=('slabfloor', 'slag'), wall=('crag', 'ash')); r = np.random.default_rng(6); v = L.v; cut, v.cut = v.cut, v.plain; A, Q = np.arange(-80, 420, 8.), np.arange(-300, 301, 12.); a, q = np.meshgrid(A, Q, indexing='ij')
    H = np.maximum.accumulate(v.h(m.o[0] + m.d[0] * a + m.r[0] * q, m.o[2] + m.d[2] * a + m.r[2] * q) - m.o[1], 0) + A[:, None] * 1e-4; v.cut = cut; Y = np.arange(20, 330, 6.); from scipy.ndimage import gaussian_filter, map_coordinates; S_ = gaussian_filter(np.stack([np.interp(Y, H[:, i], A) for i in range(len(Q))], 1), 1.5)
    hill = lambda x, y: map_coordinates(S_, [((np.clip(y, 20, 326) - 20) / 6).ravel(), ((x + 300) / 12).ravel()], order=1, mode='nearest').reshape(x.shape)          # how far in the hillside is, at that height
    def face(u, v):
        """v: from the hillside (0) to the edge of the hole (.86), and on into it (1)"""
        t = (1 - u) * np.pi; c, s = np.cos(t), np.clip(np.sin(t), 0, 1); w = np.clip(1 - v / .86, 0, 1); k = np.clip((v - .86) / .14, 0, 1); ix, iy = np.sign(c) * np.abs(c) ** .55 * 42 * (1 + .6 * k), -26 + (112 + 40 * k) * s ** .6; ox, oy = np.sign(c) * np.abs(c) ** .8 * 250, -60 + 330 * s ** .85
        x, y = ix + (ox - ix) * w ** 1.1, iy + (oy - iy) * w; e = sm(.12, .72, w); a = (6 - 26 * sm(0, .14, w) + 60 * k) * (1 - e) + (hill(x, y) - 20 * (1 - w) + 34 * sm(.8, 1., w)) * e; p = np.stack([x, y, -a], -1); n = (17 * noise(p, 74, 3, 61) + 13 * np.abs(noise(p, (60, 26, 60), 2, 62)) + 4 * noise(p, 20, 2, 63)) * sm(0, .10, w) * sm(1., .86, w)
        return p + np.stack([.35 * n * np.sign(x) * np.minimum(np.abs(x) / 60, 1), .3 * n, n], -1)
    m.frame(b); b.add(Chart(face, (860, 400), 'grotrock', np.linspace(0, 1, 37), np.concatenate([np.linspace(0, .74, 11), [.80, .86, .93, 1.]]), wear=0, dens=1., solid='wall_nograb'))
    for u, l, k in ((.24, 20, 7), (.30, 34, 10), (.37, 22, 8), (.44, 13, 7), (.52, 19, 9), (.59, 12, 6), (.65, 27, 10), (.72, 38, 11), (.78, 18, 7)):          # stone that has dripped from its edge: their upper ends are inside the rock
        p = face(np.array(u), np.array(.845)); b.tube([p + [0, 26, -10], p + [0, 7, -3], p + [0, -3, 0], p + [r.uniform(-1, 1), -l * .5, 0], p + [r.uniform(-2, 2), -l, 0]], [k * 1.9, k * 1.7, k, k * .5, .4], 'grotrock', 8, up=(0, 0, 1), rough=lambda P: 1.6 * noise(P, 12, 2, 64), wear=0, dens=1.3)
    for x, z, R in ((-128, 26, 40), (134, 20, 46), (-196, 4, 54), (206, 2, 50), (-92, 40, 20), (98, 44, 24)): p = m.o + b.M @ vec(x, 0, z); y = float(L.h(p[0], p[2])); b.frame((p[0], y + R * .12, p[2]), r.uniform(0, 360)); n = len(b.charts); boulder(b, R, int(r.integers(99))); [setattr(c, 'skin', ('grotrock', {})) for c in b.charts[n:]]; m.frame(b)
    b.lamp((0, 60, 60), (.55, .95, .70), 130, .5, False); return b.frame()
def toll(b, g, L):
    """a house for one, whose work is to ask for something"""
    b.turns, b.ways, b.shut = [], [], None; b.leaf = lambda w, p, to, e: moves(b, w, p, 0, 'leaf', **{'side': e, 'with': door_id(to), 'shuts': 130}); x, z, d = g.toll; e_ = [float(L.h(x + a, z + c)) for a in (-90, 0, 90) for c in (-90, 0, 90)]; y = float(np.median(e_)); t = 180 - (d - 90); b.frame((x, y, z), t); k = dict(dens=.95)
    block(b, -100, 100, -80, 66, -70, 138, ('oldwall', {}), solid=None); [mossline(b, (sx * 94, 142, q), (sx * 100, -70, q), 38, 38, (0, 0, 1)) for sx in (-1, 1) for q in (-74, 60)]; mossline(b, (-118, 8, 70), (-54, 8, 70), 20, 40, (0, 1, 0)); mossline(b, (54, 8, 70), (118, 8, 70), 20, 40, (0, 1, 0)); mossline(b, (-136, 154, -6), (136, 154, -6), 214, 28, (0, 1, 0), n=3, dens=.8)
    b.patch(lambda u, v: (lambda X, Z: np.stack([X * 131, 174 + 22 * (1 - X ** 6) * (1 - Z ** 6) + 3 * noise(np.stack([X * 140, 0 * X, Z * 110], -1), 60, 2, 4) - 9 * np.maximum(np.abs(X), np.abs(Z)) ** 16, -6 + Z * 102], -1))(2 * u - 1, 2 * v - 1), (280, 222), ('turfed', {}), 12, 9, wear=0, dens=1.); entrance(b, 0, 2, 66, 66, 100, 'toll'); [window(b, e * 76, 52, 66, 30, 40) for e in (-1, 1)]
    b.tube([(70, 232, -40), (72, 150, -40)], [15, 20], ('rubble', dict(pal='grey', size=(18, 12, 18))), 8, dens=.9, caps=(1, 0), cap='black'); return b.frame()
@paints.skin(1)
def turfed(q, **_): return skins.SKIN['ground'](q, base='lush', second='moss', much=.4, steep='soil')
def toll_smoke(s, g, L): x, z, d = g.toll; a = np.radians(180 - (d - 90)); p = vec(70, 236, -40); M = yaw(180 - (d - 90)); q = M @ p; s.burns.append(((x + q[0], float(L.h(x, z)) + q[1], z + q[2]), 260, 22, dict(kind='smoke', inner='#a8aaa4', thick=60, drift=(50, 70))))
def heapstones(b, g, L):
    """what he's been paid so far"""
    x, z, d = g.toll; M = yaw(180 - (d - 90)); r = np.random.default_rng(9)
    for i in range(16): R = 20 * .93 ** i; a = i * 2.4; q = 26 * (1 - i / 16); p = M @ vec(146 + np.sin(a) * q, 0, 78 + np.cos(a) * q) + [x, 0, z]; b.frame((p[0], float(L.h(p[0], p[2])) + 2 + i * 2.6, p[2]), r.uniform(0, 360)); boulder(b, R, i)
    c = M @ vec(146, 0, 78) + [x, 0, z]; b.frame((c[0], float(L.h(c[0], c[2])), c[2])); b.box(-34, -10, -34, 34, 40, 34, 'stone'); return b.frame()
def water(s, L):
    """the brook: it runs down the valley, over stones where that falls away"""
    P, Y = C.BROOK_AT; T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; n = np.stack([-T[:, 1], T[:, 0]], 1); l = np.concatenate([[0], np.cumsum(np.hypot(np.linalg.norm(np.diff(P, axis=0), axis=1), np.diff(Y)))]); V, U, Cc = [], [], []
    for i in range(len(P)): V += [vec(P[i, 0] + n[i, 0] * e * 98, Y[i], P[i, 1] + n[i, 1] * e * 98) for e in (-1, 0, 1)]; U += [((e + 1) * .5, -l[i] / 230) for e in (-1, 0, 1)]
    F_ = np.array([t for i in range(len(P) - 1) for j in (0, 1) for t in ((3 * i + j, 3 * i + j + 1, 3 * i + j + 4), (3 * i + j, 3 * i + j + 4, 3 * i + j + 3))]); V = np.array(V); q = V[F_[0]]; F_ = F_ if np.cross(q[1] - q[0], q[2] - q[0])[1] > 0 else F_[:, ::-1]; s.raw(V, F_, U, np.tile([[.80, .92, .84]], (len(V), 1)), picture('pond')[..., :3], (0, -4), 'blend', .80)
    e = P[-1] + T[-1] * 10; s.dark_end = (vec(e[0], Y[-1], e[1]), vec(n[-1, 0], 0, n[-1, 1]))
    fall = np.flatnonzero(-np.diff(Y) > 26)          # white where it drops
    Q = [vec(P[i + 1, 0] + n[i, 0] * e, Y[i + 1] + 10, P[i + 1, 1] + n[i, 1] * e) for i in fall for e in (-40, 10, 50)]
    if len(Q): s.mist(Q, 54, (.95, 1., 1.), .34)
def lawn(s, L, wood):
    """grass, flowers and ferns between it all"""
    r = np.random.default_rng(17); v = L.v
    def spots(n, lo, hi, far=52., where=None):
        k, e = r.random(n), r.choice([-1, 1], n) * r.uniform(lo, hi, n); q = np.array([(C.GROTTO if j % 9 == 0 else C.CAIRN if j % 9 == 1 else S).beside(a, o)[:2] for j, (a, o) in enumerate(zip(k, e))]); x, z = q[:, 0], q[:, 1]; d, c, _ = v.off(x, z); w, _y = C.brook_off(x, z); p = off(SIDE_, x, z)[0]; ok = (d < 90) & (c > far) & (p > 30) & (w > 92)
        for m in C.MILE_ENDS + [C.HOLLOW]: a, o = m.way(x, z); ok &= ~((a > -40) & (np.abs(o) < 330))
        for a, b, R in wood.taken: ok &= np.hypot(x - a, z - b) > R * .6
        if where: ok &= where(k, noise(np.stack([x, 0 * x, z], -1), 260, 2, 91))
        return x[ok], z[ok]
    for n, lo, hi, pic, size, sink, c, where in ((1500, 54, 330, 'tuft', (54, 34), 3, .86, None), (520, 60, 330, 'fern', (64, 46), 4, .74, lambda k, n: n > -.05), (420, 58, 260, 'daisy', (46, 30), 3, .95, lambda k, n: n > .12), (260, 58, 260, 'bell', (44, 32), 3, .92, lambda k, n: n < -.18), (420, 56, 330, 'tall', (52, 48), 4, .80, lambda k, n: k > .5)): x, z = spots(n, lo, hi, where=where); a = np.linspace(0, 2 * np.pi, 9)[:-1, None]; Y = L.h(x + size[0] * .55 * np.sin(a), z + size[0] * .55 * np.cos(a)); k = np.ptp(Y, 0) < size[1] * .5; s.cards(x[k], z[k], size, pic, c=c, y=Y.min(0)[k], sink=sink, seed=n)          # by the lowest of its corners, and none where it's steep
    # wood after wood on the slopes nobody climbs
    x, z = r.uniform(-7000, 7000, 9000), r.uniform(-6200, 7600, 9000); y, d = outer(L, x, z); k = (d > 560) & (y < 2300 + 260 * noise(np.stack([x, 0 * x, z], -1), 500, 2, 92)) & (noise(np.stack([x, 0 * x, z], -1), 700, 2, 93) > -.30); m = noise(np.stack([x, 0 * x, z], -1), 900, 2, 94) + (y - 900) / 1600 > 0
    for j, pic, size in ((k & m, 'fir', (230, 410)), (k & ~m, 'broad', (330, 330))): s.cards(x[j], z[j], size, pic, c=.80, y=y[j], sink=26, seed=int(j.sum()))
class Mile(Front):
    ME, NAME, OF = 'greenmile.py', 'mile', ('climb.py', 'paints.py', 'dwell.py', 'demon.py', 'front.py', 'cold.py', 'tunnel.py', 'greenmile.py')
    def __init__(s): super().__init__(); s.sun = SUN; s.light = dict(sun_col=(1.46, 1.26, .82), sky_col=(.84, 1.02, .90), bounce=(.28, .36, .22)); s.weather = {**s.weather, **dict(grime=.45, green=.5, moss=.75, damp=.3)}; s.wood, s.kinds = None, []
    def within(s, P, name): return None
    def plant(s, wood):
        """each kind once, far away, to be painted; where they stand is kept"""
        s.wood = wood
        for kind, L_ in KINDS.items():
            for i, f in enumerate(L_):
                b = f(); o = LIMBO(len(s.kinds)); n = f'model:grown{len(s.kinds)}'; s.kinds.append((kind, i, n, o))
                for c in b.charts: c = c.moved(np.eye(3), o); c.solid = None; c.dens = c.dens * dict(bush=2.2, shroom=1.7, fern=1.5, rocks=1.5).get(kind, 1.15); s.charts.append((c, s.weather, o, n))
    def light_(s):
        """everything that throws a shadow; what grows lets half the light through"""
        tri = {}; solid = []
        for (c, *_, n), (V, F_, _u) in zip(s.charts, s.meshes):
            if not len(F_) or not c.draw or c.two or c.k.get('clear'): continue
            if n.startswith('model:grown'): tri.setdefault(n, []).append(V[F_]); solid.append(V[F_])
            elif not n.startswith('model:'): solid.append(V[F_])
        solid += [X[F_] for X, F_, _n in s.stand]; T = {(k, i): np.concatenate(tri[n]) - o for k, i, n, o in s.kinds if k in ('oak', 'pine', 'bush', 'rocks', 'stump')}; leaves = [T[k, i][::1 if k != 'oak' else 1] @ (yaw(t) * q).T + [x, y, z] for k, i, x, y, z, q, t in s.wood.all if (k, i) in T]
        return Dusk(np.concatenate(solid), np.concatenate(leaves), sun=s.sun, **s.light)
    def fathers(s):
        s.rays = s.rays if getattr(s, 'rays', None) else s.light_(); pal = ('#2c2e28', '#565a4e', '#828676', '#aaac9a', '#d0d0bc'); moss = picture('mossy')[..., :3]; green = (np.clip(moss.astype(float) * [.86, 1.02, .66], 0, 255)).astype(np.uint8)
        for X, F_, n in s.stand:
            C_ = np.clip(s.rays.at(X, n, 24) * 1.25, 0, 1); q = X[F_]; fn = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]); u = n[F_][..., 1].mean(1); a = np.abs(fn).argmax(1); uv = np.stack([np.where((a == 0)[:, None], q[..., 2], q[..., 0]), np.where((a == 1)[:, None], q[..., 2], -q[..., 1])], -1) / 150; m = u + .55 * noise(q.mean(1), 60, 2, 95) > .52
            s.raw(X, F_[~m], uv[~m], C_, stone_(pal), (0, 0)); s.raw(X, F_[m], uv[m], C_, green, (0, 0))
    def flows(s, o):
        super().flows(o); s.stand_out(o)
    def stand_out(s, o):
        """each of them, wherever it stands"""
        class Kept:          # what a kind looks like, instead of putting it down there
            def __init__(k, n): k.n, k.parts, k.named = n, [], {}
            def mat(k, m, im, *a, **q): k.named[m] = o.mat(f'{k.n}_{m}', im, *a, **q); return m
            def add(k, _obj, V, F_, UV=None, C=1., mat=None, solid=None): k.parts.append((np.asarray(V, float), F_, UV, k.named[mat]))
            def flame(k, *a, **q): pass
        kept = {}; burns, s.burns = s.burns, []
        for kind, i, n, at in s.kinds: k = Kept(n[6:]); s.pack(k, [j for j, c in enumerate(s.charts) if c[3] == n]); kept[kind, i] = [(V - at, F_, UV, m) for V, F_, UV, m in k.parts]
        s.burns = burns; r = np.random.default_rng(2); A = np.array([t[2:5] for t in s.wood.all]); hill = land.Rays(np.concatenate([V[F_] for (c, *_, n), (V, F_, _u) in zip(s.charts, s.meshes) if n in ('land', 'far') and len(F_)])); sun = np.array(SUN) / np.linalg.norm(SUN); lit = hill.far(A + [0, 190, 0], sun, 9000., True) >= 8999; under = s.rays.leaves.far(A + [0, 60, 0], sun, 9000., True) < 8999
        for (kind, i, x, y, z, k, t), sunny, shade in zip(s.wood.all, lit, under):
            M = yaw(t) * k; c = (1. if sunny else .66) * r.uniform(.88, 1.) * (.74 if shade and kind not in ('oak', 'pine') else 1.)
            for V, F_, UV, m in kept[kind, i]: low = np.clip(.62 + .38 * V[:, 1:2] / 210, 0, 1) if kind in ('oak', 'pine') else 1.; o.add(f'wood_{int(np.floor(x / 900))}_{int(np.floor(z / 900))}', V @ M.T + [x, y, z], F_, UV, c * low * np.ones((len(V), 3)), m)
def whole():
    g = C.mile(False); L = g.land; s = Mile(); wood = Wood(g, L); s.put_(ground(L), 'land'); s.put_(far(L), 'far'); s.put_(crossings(s, Build(5), g, L), 'road'); s.put_(stones(s, L, g), 'road'); b = Build(16); v = L.v; cut, v.cut = v.cut, v.plain
    for m in C.MILE_ENDS: m.cover(b, lambda x, z: v.h(x, z), 'forest', .6)
    v.cut = cut; [(m.bore(b), m.house(b)) for m in C.MILE_ENDS]; s.put_(b, 'road'); s.put_(hollow(Build(18), L), 'road'); s.put_(toll(Build(8), g, L), 'hut'); s.put_(heapstones(wood.solids(Build(19)), g, L), 'road'); toll_smoke(s, g, L)
    s.plant(wood); water(s, L); lawn(s, L, wood); s.grey = g; return s
if __name__ == '__main__': whole().part(int(sys.argv[1]), sys.argv[2])
