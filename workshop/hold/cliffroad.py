"""The shelf, painted: a road cut in the Tor's south face, four times back and forth, with the wood one came out of far below. climb.py says how it runs (tall, inner, outer) and
keeps what hangs from chains; the rock and the road are here, and what one sees of them is also what Link walks on. Painted as the Grin is (front.py); DRAFT=1 paints a quarter as fine."""
import os, sys
import numpy as np
os.environ.setdefault('WORKSHOP_WORLD', 'hold'); os.environ.setdefault('WORKSHOP_PLACE', 'shelf')
HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path[:0] = [p for p in (HERE, os.path.join(SHOP, 'craft'), SHOP) if p not in sys.path]
import front as F
from front import Front, Site, Build, Chart, vec, yaw, noise, sm, tusk, block, form, skins, mix, ramp, land, paints, boulder, chain, lantern, COAL, BURNT, SLAG, CAP, CAP2, PLATE, OLD, IRON, K, PITCH, cloth, prop, heap, glow_
from dwell import entrance, moves, scaf, door_id
from concepts.heights import crane
from concepts.mountain import rails
from buildings.designs import nature
import cold, climb as C
from tunnel import Mouth
from climb import tall, inner, outer, LEGS, RISE, HALF, BACK, WIDE, END, GAPS, LIFT, DEEP
SIDE = HALF + END; TOP = 3300.; k_ = dict(dens=.8)
N3 = lambda x, y, z, size, o=3, sd=1: noise(np.stack(np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float), np.asarray(z, float)), -1), size, o, sd)
def front(y):
    """how far the shoulders on both sides stand out at that height: always a little further than the road between them"""
    y = np.asarray(y, float); return np.where(y < 0, 120 - y * .278, 120 - .64 * np.maximum(y - 409, 0))
# ---------------------------------------------------------------- what it's made of
@paints.skin(1)
def crags(q, **_):
    """the face: pale rock below, black above; grass on its ledges as far up as grass goes, and from there on snow"""
    x, y, z = q.P[..., 0], q.P[..., 1], q.P[..., 2]; n, f = q.n(260, 3, 1601), q.n(40, 3, 1602); N = land.normals(q.P)[..., 1]; hi = sm(300, 1700, y + 260 * n)
    a, b = skins.SKIN['rock'](q, pal='cold'), skins.SKIN['rock'](q, pal='dark'); c = mix(a[0], b[0], hi * .85); h = np.broadcast_to(a[1], x.shape) * 1.
    w = np.linalg.norm(np.gradient(q.P, axis=0), axis=-1); far = np.clip(.16 + .84 * sm(2.2, 7, w), 0, 1); r = 1 - np.abs(q.n((330, 560, 330), 4, 1606)) * 1.8; L = .47 + .20 * q.n((240, 170, 240), 4, 1607) + .20 * r + .10 * q.n((90, 60, 90), 3, 1608); c = mix(c, mix(ramp(L, *skins.STONE['cold']), ramp(L, *skins.STONE['dark']), hi * .8), far); h = h * (1 - .7 * far)          # from afar only its large shapes count: stones would be noise
    band = q.n((1400, 46, 1400), 3, 1603); c = c * (1 + .16 * band - .30 * sm(.34, .52, q.n((44, 700, 44), 3, 1604)) * sm(.6, .2, N))[..., None]          # its layers, and what water has drawn on it
    ledge = q.n((230, 15, 230), 3, 1605); lie = sm(.30, .55, N + .22 * f + .16 * ledge); moss = sm(.16, .46, N + .30 * f + .20 * ledge + .55 * n) * sm(900, 350, y + 220 * n); g = skins.SKIN['ground'](q, base='dry', second='lush', stone='cold', much=.3); c, h = land.over((c, h), g, np.maximum(lie * sm(1050, 500, y + 220 * n) * sm(-.35, .15, n + .5 * f), moss)); return land.over((c, h), skins.snow_(q), lie * sm(880, 1500, y + 260 * n + 60 * f))
@paints.skin(1)
def cutroad(q, **_):
    """the road: what was cut away trodden small, flags where it matters, two ruts, and at its edges whatever grows or lies at that height"""
    x, y, z = q.P[..., 0], q.P[..., 1], q.P[..., 2]; v = q.V / q.H; n, f, g = q.n(150, 3, 1611), q.n(34, 3, 1612), q.n(8, 2, 1613); c, h = skins.SKIN['ground'](q, base='gravel', second='gravel', stone='cold', much=.25); mid = np.abs(v - .46) * WIDE + 15 * f + 4 * g; hi = sm(600, 1600, y + 200 * n)
    c = c * (1.02 - .22 * hi + .08 * n)[..., None]; D, i, _o = land.cells(np.stack([x, 0 * x, z], -1), (35, 1e6, 31), 1614, .8); fl = ramp(.52 + .22 * (i - .5) + .06 * g + .06 * f, *skins.STONE['cold']) * ((.60 + .40 * sm(.02, .08, D)) * (1 - .22 * hi))[..., None]; fh = 3. * sm(.01, .11, D) + .5 * g + 1.5 * (i - .5); w = sm(74, 58, mid) * sm(-.10, .16, n + .55 * f + .7 * (i - .5)); c, h = land.over((c, h), (fl, fh), w)
    r = sm(9, 4, np.abs(np.abs((v - .46) * WIDE + 7 * q.n(120, 2, 1615)) - 24)); c = c * (1 - .20 * r)[..., None]; h = h - 1.4 * r
    m = sm(60, 84, mid); G = skins.SKIN['ground'](q, base='dry', second='lush', stone='cold', much=.2); c, h = land.over((c, h), G, m * sm(1000, 500, y + 200 * n) * sm(-.30, .05, n + .7 * f)); s = sm(660, 1750, y + 90 * n); return land.over((c, h), skins.snow_(q), np.maximum(sm(1.02, .80, s * 1.10 - .012 * (mid - 62) * -1 * (mid < 200) + 0 * s) * 0, sm(.0, .22, s - .55 + .010 * (mid - 46) + .16 * f + .10 * n)) * sm(560, 800, y))
@paints.skin(1)
def woods(q, **_):
    """a country seen from above: tree after tree, a brook that shows between them, bare rock where it gets steep, and snow on everybody's heads"""
    x, y, z = q.P[..., 0], q.P[..., 1], q.P[..., 2]; N = land.normals(q.P)[..., 1]; n, f = q.n(900, 3, 1621), q.n(230, 3, 1622); P = np.stack([x, 0 * x, z], -1); D, i, o = land.cells(P, (118, 1e6, 118), 1623, .9); t = sm(.0, .30, D); a = ramp(.16 + .50 * t + .20 * (i - .5) + .10 * f, '#0a150c', '#16281a', '#2a4426', '#476032', '#6c7c42')
    e = sm(.16, .34, n + .5 * f); a = mix(a, ramp(.50 + .16 * f + .10 * q.n(60, 2, 1624), '#2c3a1c', '#4c5a2a', '#707a3a', '#949650', '#b8b470'), e * sm(.90, .96, N)); w = np.abs(x - brook(z)); a = mix(a, a * .62, sm(150, 70, w + 30 * f)); a = mix(a, np.array([.42, .60, .70]) * (1 + .25 * q.n((40, 1, 160), 2, 1625))[..., None], sm(48, 30, w + 14 * f))
    r = 1 - np.abs(q.n((760, 1300, 760), 4, 1406)) * 1.7; s = ramp(.42 + .15 * q.n((520, 340, 520), 4, 1405) + .15 * r, *skins.STONE['cold']); a = mix(a, s, np.maximum(sm(.80, .66, N + .10 * f), sm(-150, 350, y + 260 * n))); m = sm(.50, .70, N + .20 * f + .10 * r) * sm(500, 1300, y + 260 * n); return mix(a, ramp(.62 + .10 * f, '#5c7494', '#8aa4c2', '#b4c8dc', '#d4e2f0', '#eef4fc'), m), 0 * m
ROCK = ('crags', {})
# ---------------------------------------------------------------- the face
def still(k, x):
    """how much the rock over leg k may bulge there: not at all where a piece ends, nor over a door"""
    e = [-SIDE, SIDE] + [q for G in GAPS.values() for p in G for q in p]; return np.min([sm(0, 130, np.abs(np.asarray(x, float) - a)) for a in e], 0)
def doorless(k, x, up):
    r = 1.
    for k1, xd, _w in DOORS:
        if k1 == k: r = r * (1 - sm(150, 95, np.abs(x - xd)) * sm(330, 210, up))
    return r
LEVEL = HALF - 2 * HALF * 46 / (2 * RISE)          # from there to the end two legs lie as good as level with each other
KNOTS = np.array([q for G in GAPS.values() for p in G for q in p] + [-LEVEL, LEVEL, -SIDE, SIDE]); KNOTS = np.sort(np.concatenate([KNOTS, [x for x in np.linspace(-SIDE, SIDE, 73) if np.abs(KNOTS - x).min() > 16]]))          # every piece has its points at these, so none gapes beside another
def knots(x0, x1): x = KNOTS[(KNOTS > x0 - .01) & (KNOTS < x1 + .01)]; return (x - x0) / (x1 - x0)
def rock(b, k, x0, x1, lo, hi, amp, rows, dens=.86, tops=60., solid='wall_nograb'):
    """a piece of the face from x0 to x1, from lo up to hi; both x -> (y, z). It bulges, but not where something joins it"""
    def P(u, v):
        x = x0 + (x1 - x0) * u; (y0, z0), (y1, z1) = lo(x), hi(x); t = 1 - v; y, z = y0 + (y1 - y0) * t, z0 + (z1 - z0) * t; h = np.maximum(y1 - y0, 1); up = y - y0
        r = .62 * N3(x, y, z, (300, 380, 300), 3, 1641) + .55 * N3(x, y, z, (120, 90, 120), 3, 1642) - .42 * sm(.13, 0, np.abs(N3(x, y, z, (260, 330, 260), 3, 1643))); m = (sm(8, 90, up) if amp < 100 else sm(20, 800, up) if k == LEGS else sm(8, 90, up)) * sm(0, tops, y1 - y) * np.minimum(1, h / 260) * still(k, x) * doorless(k, x, up); return np.stack([x, y - .25 * amp * r * m, z + amp * (r + .18) * m], -1)
    h = max(abs(hi(np.array(x))[0] - lo(np.array(x))[0]) for x in (x0, x1)); b.add(Chart(P, (x1 - x0, max(h, 60)), 'crags', knots(x0, x1), np.linspace(0, 1, rows + 1), wear=0, dens=dens, solid=solid, seed=4.))
def ground_(b, x0, x1, near, back, skin='cutroad', dens=1.25, rows=4):
    """what one walks on from x0 to x1, between its outer edge and its back; both x -> (y, z)"""
    def P(u, v): x = x0 + (x1 - x0) * u; (y0, z0), (y1, z1) = back(x), near(x); return np.stack([x, y0 + (y1 - y0) * v, z0 + (z1 - z0) * v], -1)
    b.add(Chart(P, (x1 - x0, abs(near(x0)[1] - back(x0)[1])), skin, knots(x0, x1), np.linspace(0, 1, rows + 1), wear=0, dens=dens, solid='stone', seed=4.))
def pieces(a, b, cuts=(), long=640.):
    """a to b in pieces no longer than that, cut wherever something changes"""
    e = sorted({a, b, *[c for c in cuts if a < c < b]}); near = lambda x: float(KNOTS[np.abs(KNOTS - x).argmin()]); return [(near(x + (y - x) * i / n), near(x + (y - x) * (i + 1) / n)) for x, y in zip(e, e[1:]) for n in [int(np.ceil((y - x) / long))] for i in range(n)]
def face():
    b = Build(1); E = lambda f, k: lambda x: (tall(k, x), f(k, x)); hole = lambda k, x: any(p < x < q for p, q in GAPS.get(k, []))
    for k in range(1, LEGS + 1):
        for x0, x1 in pieces(-SIDE, SIDE, [q for G in GAPS.get(k, []) for q in G]):
            if not hole(k, (x0 + x1) / 2): ground_(b, x0, x1, E(outer, k), E(inner, k))
        if k == LEGS: continue
        # from this leg to the next: level at the end where they meet, a wall everywhere else, and a bay in it where the next one fell off
        s = 1 if k % 2 else -1; cuts = [s * LEVEL, *[q for G in GAPS.get(k + 1, []) for q in G]]
        for x0, x1 in pieces(-SIDE, SIDE, cuts):
            x = (x0 + x1) / 2; h = abs(float(tall(k + 1, x) - tall(k, x))); rows = 13          # as many everywhere, or one piece's edge gapes beside the next
            if h < 46: ground_(b, x0, x1, E(inner, k), E(outer, k + 1), rows=2)
            elif hole(k + 1, x): back = lambda x, k=k: (tall(k, x), inner(k + 1, x)); ground_(b, x0, x1, E(inner, k), back); rock(b, k, x0, x1, back, E(inner, k + 1), 46, rows)
            else: rock(b, k, x0, x1, E(inner, k), E(outer, k + 1), 76, rows)
    for k, G in GAPS.items():          # the broken ends
        for p in G:
            for x, o in zip(p, (1, -1)):
                y1, y0, zi, zo, zb = (float(f) for f in (tall(k, x), tall(k - 1, x), inner(k, x), outer(k, x), inner(k - 1, x)))
                def P(u, v, x=x, o=o, y1=y1, y0=y0, zi=zi, zo=zo, zb=zb): w = u if o > 0 else 1 - u; f = zo + (zb - zo) * v; z = f + (zi - f) * w; y = y1 + (y0 - y1) * v; r = np.sin(np.pi * u) * np.sin(np.pi * v); return np.stack([x + o * 26 * r * (N3(x, y, z, 90, 3, 1651) + .3), y, z], -1)
                b.add(Chart(P, (WIDE, y1 - y0), 'crags', np.linspace(0, 1, 6), np.linspace(0, 1, 8), wear=0, dens=.62, solid='wall_nograb', seed=4.))
    for x0, x1 in pieces(-SIDE, SIDE): rock(b, 0, x0, x1, lambda x: (0 * x - 1900., 0 * x + 640.), E(outer, 1), 150, 26, .30); rock(b, LEGS, x0, x1, E(inner, LEGS), lambda x: (TOP + 170 * N3(x, 0, 0, 700, 3, 5), 0 * x - 2150.), 150, 22, .40, tops=200.)
    return b
def edge(y, s):
    """how the corner in front wanders, to the side and out: not by a gateway"""
    k = np.min([sm(170, 330, np.abs(y - yy - 100)) for yy, _z in WAYS], 0) if s < 0 else 1.; return 58 * k * N3(5, y, 0, (1, 330, 1), 3, 1681), 62 * k * N3(9, y, 0, (1, 260, 1), 3, 1682)
def lies(y, a, s):
    """z on a shoulder's side, so far from its corner (0 to 1): it follows the front's slope, but stands upright round a gateway, or the hole for it would be askew"""
    y = np.asarray(y, float); z = front(y)
    if s < 0:
        for yy, _z in WAYS: z = z + (front(yy + 93.) - z) * sm(.02, .15, a) * sm(420, 110, np.abs(y - yy - 93))
    return z - 1150 * a
def shoulders():
    """what the road runs up against at both ends, and the mountain on from there"""
    b = Build(2); S = ((TOP, 2050., 8), (2050., 980., 14), (980., -90., 14), (-90., -1900., 8)); mouths = [y + q for y, _z in WAYS for q in (0., 186.)]; steps = lambda y1, y0, n: np.unique(np.concatenate([np.linspace(y0, y1, n + 1), [y for y in mouths if y0 < y < y1]]).round(6))[::-1]; H = np.unique(np.concatenate([steps(*q) for q in S]))[::-1]; down = np.append((TOP - H) / (TOP + 1950), 1.)          # the corner's two sides have their points at the same heights
    for s in (-1, 1):
        for y1, y0, rows in S:
            def P(u, v, s=s, y1=y1, y0=y0):
                w = u if s > 0 else 1 - u; y = y1 + (y0 - y1) * v; ex, ez = edge(y, s); t = sm(.90, 1, w); z = lies(y, 1 - w, s) + ez * t; r = .5 + .7 * N3(s * 900, y, z, (300, 330, 300), 3, 1661) + .5 * N3(s * 900, y, z, (110, 90, 110), 3, 1662) - .3 * sm(.12, 0, np.abs(N3(s * 900, y, z, (240, 300, 240), 3, 1663))); m = sm(1, .88, w)
                if s < 0: m = m * np.min([1 - sm(190, 120, np.abs(z - zz)) * sm(330, 220, y - yy) * sm(-120, -60, y - yy) for yy, zz in WAYS], 0)
                return np.stack([s * (SIDE - 46 * np.maximum(r, 0) * m + ex * t), y, z], -1)
            hole = [(yy, *[float(front(yy + 93.) - zz - e * 92) / 1150 for e in (1, -1)]) for yy, zz in WAYS] if s < 0 else []; us = np.unique(np.concatenate([np.linspace(0, 1, 23), *[q[1:] for q in hole]])); skip = [(a, c, (y1 - yy - 186) / (y1 - y0) - 1e-6, (y1 - yy) / (y1 - y0) + 1e-6) for yy, a, c in hole if y0 < yy < y1]          # the points at its edges in every piece, or slits show between them
            b.add(Chart(P, (1150, y1 - y0), 'crags', us, (y1 - steps(y1, y0, rows)) / (y1 - y0), skip=skip, wear=0, dens=.75 if y0 > -100 and y1 < 2100 else .35, solid='wall_nograb', seed=4.))
        for a0, a1, n, dens in ((0., 1500., 20, .36), (1500., 5400., 22, .18)):
            def P(u, v, s=s, a0=a0, a1=a1):
                a = a0 + (a1 - a0) * (u if s > 0 else 1 - u); x = s * (SIDE + a); top = TOP - 1900 * sm(300, 5400, a) + 420 * N3(x, 0, 0, 900, 3, 7) * sm(0, 600, a); y = top + (-1950 - top) * v; r = N3(x, y, 0, (620, 1300, 620), 4, 1671) + .55 * N3(x, y, 0, (230, 300, 230), 3, 1672) - .5 * sm(.12, 0, np.abs(N3(x, y, 0, (520, 900, 520), 3, 1673))); ex, ez = edge(y, s); t = sm(400, 0, a); return np.stack([x + s * ex * t, y, front(y) + ez * t - .00005 * a * a + 230 * r * sm(0, 520, a) + 60 * sm(0, 300, a)], -1)
            b.add(Chart(P, (a1 - a0, 5200), 'crags', np.linspace(0, 1, n + 1), down, wear=0, dens=dens, solid=None, seed=4.))
    return b
# ---------------------------------------------------------------- the country below
PEAKS = [(8300, -2600, 5200, 3900), (9300, 2700, 4600, 3700), (7000, 7300, 3900, 3300), (2500, 10200, 4300, 3700), (-2700, 10400, 3500, 3300), (-7000, 7900, 4200, 3500), (-9700, 3100, 4900, 3900), (-8500, -2500, 5400, 4000)]
def brook(z): z = np.asarray(z, float); return 420 * np.sin(z / 1150) + 260 * np.sin(z / 520 + 1) + .10 * z
def below(x, z):
    x, z = np.asarray(x, float), np.asarray(z, float); r = 1 - 1.6 * np.abs(N3(x, 0, z, 800, 4, 31)); H = np.max([h * np.clip(1 - np.hypot(x - cx, z - cz) / R, 0, 1) ** 1.15 for cx, cz, h, R in PEAKS], 0); w = np.abs(x - brook(z))
    return DEEP + 190 * N3(x, 0, z, 1700, 3, 5) + .16 * np.maximum(w - 300, 0) - 60 * sm(260, 40, w) + H * (.80 + .30 * r) + 100 * r * sm(300, 1200, H) + 260 * sm(1300, 500, z)
def country():
    b = Build(3); G = np.linspace(-11400, 11400, 77); n = 19
    for i in range(4):
        for j in range(4):
            x, z = G[j * n:j * n + n + 1], G[i * n:i * n + n + 1]; X, Z = np.meshgrid(x, z); gone = (Z < 100) & (np.abs(X) < 3000) | (Z < -1800) & (np.abs(X) < 6500); skip = [(e / n, (e + 1) / n, a / n, (a + 1) / n) for a in range(n) for e in range(n) if gone[a:a + 2, e:e + 2].all()]
            if len(skip) < n * n: near = abs(x.mean()) < 6000 and z.mean() > 0; b.add(Chart(lambda u, v, x=x, z=z: (lambda X, Z: np.stack([X, below(X, Z), Z], -1))(x[0] + (x[-1] - x[0]) * u, z[0] + (z[-1] - z[0]) * v), (5700, 5700), 'woods', np.linspace(0, 1, n + 1), np.linspace(0, 1, n + 1), skip=skip, wear=0, dens=.40 if near else .18, seed=4.))
    return b
def trees(b, r):
    """those near enough to be trees"""
    T = [nature.pine(k, 1.) for k in (3, 5, 8, 11)]
    def tree(x, y, z, k, dens): w = T[int(r.integers(4))]; M = yaw(r.uniform(0, 360)) * k; [b.charts.append(c) for c in [c.moved(M, vec(x, y, z)) for c in w.charts] if not c.__dict__.update(solid=None, dens=c.dens * dens)]
    for _ in range(56): x, z = r.uniform(-3000, 3000), 760 + 2300 * r.random() ** 1.4; abs(x - brook(z)) > 130 and tree(x, float(below(x, z)) - 8, z, r.uniform(.8, 1.35), .22)
    return tree
# ---------------------------------------------------------------- what stands on it
DOORS = [(1, 520, 'bars'), (2, 860, 'boards'), (3, -1000, 'adit.low'), (3, 60, 'adit.high'), (4, 900, 'fallen')]
WAYS = [(0., -105.), (RISE * LEGS, -BACK * (LEGS - 1) - 105.)]          # where the road goes on through the left shoulder: height, z
ENDS = [Mouth(-SIDE, y, z, 270) for y, z in WAYS]
def spot(k, x, off=0., out=False): return vec(x, float(tall(k, x)), float((outer if out else inner)(k, x)) + off)
def gate(b, k, x, what):
    """a mine's door: a block of masonry set into the rock, since that leans back and a door doesn't"""
    b.frame(spot(k, x, 10)); block(b, -104, 104, -96, 0, -30, 158, COAL, solid='wall_nograb'); b.beam((-120, 168, -40), (120, 168, -40), 118, 24, (0, 1, 0), CAP, end=CAP, **k_); [b.beam((e * 88, 158, 6), (e * 92, -24, 10), 36, 30, (0, 0, 1), CAP, end=CAP, **k_) for e in (-1, 1)]; b.beam((-66, -14, 22), (66, -14, 22), 62, 30, (0, 1, 0), CAP2, end=CAP2, solid='stone', **k_)
    if '.' in what: entrance(b, 0, 6, 8, 84, 110, what)
    else:
        b.flat((-46, 122, 5), (92, 0, 0), (0, -118, 0), 'black', wear=0, dens=.3); b.beam((-54, 128, 8), (54, 128, 8), 16, 18, (0, 1, 0), 'timber', pal='pitch', dens=.8); [b.beam((e * 48, 124, 10), (e * 50, 0, 12), 13, skin='timber', pal='pitch', dens=.8) for e in (-1, 1)]; b.box(-60, 0, 0, 60, 140, 16); b.lamp((0, 60, 30), (1., .45, .15), 120, .9, False) if what == 'bars' else None
        if what == 'bars': [b.tube([(q, 122, 15), (q, -8, 15)], 3.2, OLD, 6, dens=1.) for q in np.linspace(-36, 36, 6)]; [b.beam((-46, y, 16), (46, y, 16), 5, 8, (0, 1, 0), OLD, end=OLD, **k_) for y in (34, 88)]; b.beam((-10, 58, 19), (12, 58, 19), 20, 8, (0, 0, 1), OLD, end=OLD, **k_)
        if what == 'boards': [b.beam((-56, y, 19 + i % 2 * 4), (56, y + t, 19 + i % 2 * 4), 23, 5, (0, 0, 1), 'planks', pal='old', dens=.9) for i, (y, t) in enumerate(((16, 7), (39, -8), (96, 10), (112, -6)))]
        if what == 'fallen':
            r = np.random.default_rng(3); o, M = b.at, b.M
            for i, (u, v, w, s) in enumerate(((-34, 6, 26, 26), (8, 4, 34, 32), (40, 6, 20, 22), (-12, 34, 16, 28), (26, 40, 12, 24), (-34, 50, 10, 20), (4, 70, 8, 22), (-64, 0, 46, 15), (62, 0, 52, 17))): b.frame(o + vec(u, v, w), r.uniform(0, 360)); boulder(b, s, 40 + i)
            b.frame(o, 0, M); b.beam((-40, 6, 40), (30, 92, 18), 12, skin='timber', pal='pitch', dens=.8); b.box(-50, 0, 0, 58, 90, 40)
    [lantern(b, (e * 88, 150, 20 if k < 3 else 30), 8, 1.05 if k < 3 else 1.5, 150, 1.5) for e in (-1, 1)]; return b.frame()
def planks_(b, r):
    """what they hung across where the shelf fell off: just where climb.py has them"""
    for x0, x1, y, z, w in C.PLANKS:
        n = max(3, int((x1 - x0) / 27)); [b.beam((a, y - 5 + r.uniform(-1.2, 1.2), z - 62 + r.uniform(-9, 5)), (a, y - 5 + r.uniform(-1.2, 1.2), z + 62 + r.uniform(-5, 9)), (x1 - x0) / n - 2.5, 7, (0, 1, 0), 'planks', pal=('old', 'dark', 'oak')[int(r.integers(3))], dens=.9) for a in x0 + (np.arange(n) + .5) * (x1 - x0) / n]
        for s in (-1, 1): b.beam((x0 - 5, y - 14, z + s * 46), (x1 + 5, y - 14, z + s * 46), 13, 12, (0, 1, 0), 'timber', pal='pitch', dens=.9)
        for a in (x0 + 7, x1 - 7):
            up = vec(a, y + 330, z - WIDE * .5 + 30); b.beam(up + [0, 0, -60], up + [0, 0, 8], 15, 15, (0, 1, 0), OLD, end=OLD, **k_)
            for s in (-1, 1): chain(b, up, (a, y - 12, z + s * 58), 15)
def warn(b, k, x, o):
    """a post with a rag on it at every broken edge"""
    p = spot(k, x + o * 26, -16, True); b.frame(p, r_(x)); b.beam((3, 116, 0), (0, -26, 0), 11, skin='timber', pal='pitch', dens=.8); cloth(b, 15 * o, 112, 3, 22, 58); tusk(b, (0, 112, 0), 30, 5, .2 * o, 0); b.box(-7, 0, -7, 7, 110, 7); b.frame()
r_ = lambda x: 23 * np.sin(x)
def tower(s, b, r):
    """the hoist: two posts before the cliff and a wheel between them, and a jetty out to it from the last landing"""
    top, mid, x, z0, z = RISE * LEGS, RISE * 2, LIFT[0], -BACK * (LEGS - 1), LIFT[2]; T = dict(skin='timber', pal='pitch', dens=.6); H = top + 300
    for e in (-1, 1):
        b.beam((x + e * 86, H, z), (x + e * 86, -560, z), 19, **T); b.beam((x + e * 86, -420, z), (x + e * 120, -900, z - 330), 17, **T)
        for y in np.arange(150, top + 200, 330): b.beam((x + e * 97, y - 11, z), (x + e * 97, y + 11, z), 3, 26, (1, 0, 0), OLD, end=OLD, **k_)
        for y in (mid + 60, mid + 420, top - 250): b.beam((x + e * 86, y, z), (x + e * 60, y + 30, -BACK - 40), 11, **T)          # what ties it to the rock
    [b.beam((x - 112, y, z), (x + 112, y, z), 26, 22, (0, 1, 0), **T) for y in (H - 20, top + 196)]
    b.tube([(x - 16, top + 246, z), (x + 16, top + 246, z)], 44, OLD, 16, up=(0, 1, 0), caps=(1, 1), cap=OLD, dens=.8); b.beam((x - 92, top + 246, z), (x + 92, top + 246, z), 9, skin=OLD, **k_); [chain(b, (x + e * 44, top + 246 + 4, z + q), (x + e * 44, 6, z + q), 17) for e in (-1, 1) for q in (-30,)]
    n = 40; [b.beam((x - 66 + r.uniform(-7, 3), top - 5, q), (x + 66 + r.uniform(-3, 7), top - 5, q), 22, 8, (0, 1, 0), 'planks', pal=('old', 'dark', 'oak')[int(r.integers(3))], dens=.8) for q in np.arange(z0 - 4, 6, 24.4)]
    for e in (-1, 1): b.beam((x + e * 56, top - 26, z0 - 10), (x + e * 56, top - 26, 8), 16, 24, (0, 1, 0), **T); [b.beam((x + e * 56, top - 30, q), (x + e * 56, mid - 30, q), 17, **T) for q in (z0 + 150, z0 + 380, z0 + 610)]; [b.beam((x + e * 56, top - 250, q), (x + e * 56, top - 40, q + 190), 11, **T) for q in (z0 + 150, z0 + 380)]
    for q in (z0 + 150, z0 + 380, z0 + 610): [b.beam((x - 60, y, q), (x + 60, y, q), 12, **T) for y in (mid + 260, mid + 560)]; b.beam((x - 56, mid + 270, q), (x + 56, mid + 550, q), 9, **T)
    for e in (-1, 1): [b.beam((x + e * 62, top + 62, q), (x + e * 62, top - 20, q), 9, **T) for q in np.arange(z0 + 60, 0, 130)]; [b.beam((x + e * 62, top + y, z0 + 50), (x + e * 62, top + y, -6), 5, 9, (0, 1, 0), **T) for y in (34, 60)]
    lantern(b, (x + 62, top + 68, -2), 4, 1.3, 170, 1.6); lantern(b, (x, top + 180, z), 24, 1.6, 200, 1.6)
    # what goes up and down in it, as large as Link's piece of ground there
    w = Build(6); [w.beam((-72, -4, q), (72, -4, q), 22, 8, (0, 1, 0), 'planks', pal=('old', 'dark', 'oak')[i % 3], dens=1.) for i, q in enumerate(np.linspace(-61, 61, 6))]; [w.beam((e * 64, -14, -72), (e * 64, -14, 72), 14, 12, (0, 1, 0), OLD, end=OLD, dens=.9) for e in (-1, 1)]; [w.beam((-72, 1, e * 69), (72, 1, e * 69), 5, 5, (0, 1, 0), OLD, end=OLD, dens=.9) for e in (-1, 1)]; [w.beam((e * 74, 130, -30), (e * 74, -16, -30), 7, 9, (0, 0, 1), OLD, end=OLD, dens=.9) for e in (-1, 1)]; w.beam((-74, 130, -30), (74, 130, -30), 9, 9, (0, 1, 0), OLD, end=OLD, dens=.9); b.lift = w
# where somebody walks up and down with half a house on his back (climb.py): nothing stands in his way there but what's flat against the wall
WALKED = {1: (-1180, 1280), 2: (120, 1330)}
KEPT = [(2, 1590, 'heap', 50), (2, 1500, 'barrow', 74), (2, 1700, 'keg', 44), (1, 690, 'crate_', 16), (1, -250, 'crate_', 16), (1, -1330, 'keg', 42), (2, -460, 'barrow', 60), (2, -1130, 'sacks', 40), (2, 180, 'crate_', 16), (3, -860, 'barrow', 60), (3, -1180, 'heap', 44), (3, 210, 'keg', 40), (3, 980, 'sacks', 40), (4, 1090, 'heap', 50), (4, 700, 'crate_', 40), (4, -420, 'barrow', 60), (4, -1240, 'keg', 40)]
def lean(k, x):
    """a frame that lies on the road there: x along it, as steep as it is, so that all of something's feet touch"""
    d = vec(20, float(tall(k, x + 10) - tall(k, x - 10)), 0); d /= np.linalg.norm(d); return np.stack([d, vec(-d[1], d[0], 0), vec(0, 0, 1)], 1)
def derrick(b, k, x, load, r):
    """a crane, on a platform of its own outside the edge: level, and out of everybody's way"""
    o = spot(k, x, 24, True); o[1] = float(max(tall(k, x - 66), tall(k, x + 66))) + 1; b.frame(o); T = dict(skin='timber', pal='pitch', dens=.8); n = 6
    [b.beam((-72 + r.uniform(-6, 2), -5, z), (72 + r.uniform(-2, 6), -5, z), 21, 9, (0, 1, 0), 'planks', pal=('old', 'dark', 'oak')[i % 3], dens=.9) for i, z in enumerate(np.linspace(-12, 112, n + 1))]; b.box(-70, -14, -22, 70, 0, 122, 'wood')
    for e in (-1, 1): b.beam((e * 58, -18, -60), (e * 58, -18, 120), 18, 17, (0, 1, 0), **T); b.beam((e * 58, -24, 104), (e * 58, -240, -110), 15, **T)
    b.beam((-70, -20, 108), (70, -20, 108), 13, 12, (0, 1, 0), **T); p = b.w((0, 0, 50)); w = crane(5 + k, 360, 300, load); M = yaw(-90) * .60; [b.charts.append(c) for c in [c.moved(M, p) for c in w.charts] if not c.__dict__.update(solid=None, dens=c.dens * .8)]; b.lamps += [(M @ q + p, c, a * .7, d) for q, c, a, d in w.lamps]; b.box(-12, 0, 38, 12, 210, 62); return b.frame()
def hung(b, k, x, r):
    """a scaffold that hangs on the wall, high enough for whoever walks under it"""
    p = spot(k, x, 0); y0 = max(float(tall(k, x + e * 140)) for e in (-1, 1)) - p[1] + 286; b.frame(p); T = dict(skin='timber', pal='pitch', dens=.7); h = float(tall(k + 1, x) - tall(k, x)); back = lambda y: -110 * y / h - 34
    for i, (y, z1) in enumerate(((y0, 84), (y0 + 130, 58))):
        if y + 100 > h: break
        m = 4 - i; [b.beam((-134 + r.uniform(-14, 6), y - 5, z), (134 + r.uniform(-6, 14), y - 5, z), (z1 + 20) / m - 2, 9, (0, 1, 0), 'planks', dens=.8, pal=('dark', 'old', 'oak')[(j + i) % 3]) for j, z in enumerate(-20 + (np.arange(m) + .5) * (z1 + 20) / m)]; b.box(-136, y - 12, -40, 136, y, z1, 'wood')
        for a in (-112, 0, 112): b.beam((a, y - 16, back(y)), (a, y - 16, z1 + 6), 13, 13, (0, 1, 0), **T); b.beam((a, y - 20, z1 - 12), (a, y - 72, back(y - 72) + 8), 11, **T); b.beam((a, y + 74, z1), (a, y - 16, z1), 9, **T)
        [b.beam((-130, y + q, z1), (130, y + q, z1), 5, 8, (0, 1, 0), **T) for q in (38, 70)]
    lantern(b, (-112, y0 - 22, 78), 10, 1.8, 170, 1.6); cloth(b, 58, y0 + 112, 88, 60, 92); b.beam((30, y0 + 13, 30), (74, y0 + 13, 40), 30, 26, (0, 1, 0), COAL, end=COAL, **K); return b.frame()
def work(s, B, r):
    """what's done here, leg by leg"""
    tree = trees(B[0], r); b = B
    for k, x, load in ((1, -500, 'slab'), (3, 1150, 'pot'), (4, -900, 'slab')): derrick(b[k], k, x, load, r)
    hung(b[1], 1, -930, r); hung(b[2], 2, 390, r)
    for k, x, v in ((2, -820, 1), (3, 330, 0), (4, 480, 1)): p = spot(k, x, -4); p[1] = min(float(tall(k, x + e * 134)) for e in (-1, 1)); b[k].frame(p); scaf(b[k], v); [b[k].box(a - 9, 0, 98, a + 9, 330, 116) for a in (-124, 0, 124)]; b[k].frame()          # as low as its lowest foot
    for k, x, what, off in KEPT:
        b[k].frame(spot(k, x, off), M=lean(k, x)); q = 1.5
        if what == 'heap': heap(b[k], 0, 0, 52, 40, 'oregravel', -6, int(x) % 9); b[k].box(-36, 0, -36, 36, 26, 36)
        else: prop(b[k], what, (0, -.6, 0), r.uniform(0, 360) if abs(off) > 30 else r.uniform(-14, 14), q); b[k].box(-24, 0, -24, 24, 44, 24, 'wood')
        b[k].frame()
    for k, a, z in ((1, 520, 1080), (3, -1000, -1190), (4, 900, 1090)): x = np.linspace(a, z, 5); o = 1 if z > a else -1; rails(b[k], [q - [0, 5, 0] for q in [spot(k, a, 22), spot(k, a + 6 * o, 66)] + [spot(k, q, 92) for q in x[1:]]], 34)
    for k, G in GAPS.items():
        for p, q in G: warn(b[k], k, p, -1); warn(b[k], k, q, 1)
    # rocks along the back and the edge, more of them the less it's looked after
    for i in range(96):
        k = int(r.integers(1, LEGS + 1)); x = r.uniform(-SIDE + 60, SIDE - 60); e = r.random() < .45; s = r.uniform(7, 13) if e else r.uniform(9, 30); s = s if e or not (k in WALKED and WALKED[k][0] < x < WALKED[k][1]) else min(s, 15)
        if any(p - 40 < x < q + 40 for p, q in GAPS.get(k, [])) or any(k == k1 and abs(x - xd) < 150 for k1, xd, _ in DOORS) or any(k == k1 and abs(x - xp) < 90 for k1, xp, *_ in KEPT) or any(k == k1 and abs(x - xs) < 170 for k1, xs in ((2, -820), (3, 330), (4, 480))) or (x < -HALF and k in (1, 4)) or k < LEGS and abs(float(tall(k + 1, x) - tall(k, x))) < 60 or k > 1 and abs(float(tall(k - 1, x) - tall(k, x))) < 60: continue
        p = spot(k, x, -s - r.uniform(2, 10) if e else r.uniform(-4, 14), e); b[k].frame(p - [0, s * .25, 0], r.uniform(0, 360)); boulder(b[k], s, i); b[k].frame()
    for k, x, y in ((1, 120, 210), (2, 1180, 300), (3, -120, 330), (4, 160, 330), (4, -640, 330)): h = float(tall(k + 1, x) - tall(k, x)) if k < LEGS else 900; q = min(y, h - 30); p = spot(k, x, 4 - 110 * q / h + 26); b[k].frame(p); b[k].beam((-52, q, -40), (-52, q, 6), 9, **PITCH); b[k].beam((52, q, -40), (52, q, 6), 9, **PITCH); cloth(b[k], 0, q - 2, 2, 84, min(170, q - 60)); b[k].frame()
def poles(): return [(s * (SIDE - 74), RISE * k, -BACK * k + (-26 if k == 0 else 84)) for k in range(LEGS + 1) for s in (-1, 1) if (k % 2 == 1) == (s > 0)][:LEGS + 1]
class Crag(Front):
    ME, NAME, OF = 'cliffroad.py', 'shelf', ('climb.py', 'paints.py', 'dwell.py', 'demon.py', 'front.py', 'cold.py', 'tunnel.py', 'cliffroad.py')
    def __init__(s): super().__init__(); s.sun = (-.45, .60, .66); s.light = dict(sun_col=(1.08, .93, .76), sky_col=(.54, .66, .86), bounce=(.36, .36, .36))
    def within(s, P, name): return None
def whole():
    g = C.shelf(False); s = Crag(); r = np.random.default_rng(12); s.put_(face(), 'face'); s.put_(shoulders(), 'face'); s.put_(country(), 'far'); B = [Build(20 + k) for k in range(LEGS + 1)]
    for b in B: b.turns, b.ways, b.shut = [], [], None; b.leaf = lambda w, p, to, e, b=b: moves(b, w, p, 0, 'leaf', **{'side': e, 'with': door_id(to), 'shuts': 130})
    work(s, B, r); [gate(B[k], k, x, w) for k, x, w in DOORS]; [(m.bore(b), m.posts(b)) for m, b in zip(ENDS, (B[1], B[4]))]; [cold.beacon(s, B[min(max(i, 1), 4)], x, y, z, 0) for i, (x, y, z) in enumerate(poles()) if 0 < i < LEGS]; h = Build(9); planks_(h, r); tower(s, h, r); s.lift = h.lift
    [s.put_(b, 'road', sn) for b, sn in zip(B, (0., 0., 0., .22, .6))]; s.put_(h, 'road', .1); s.grey = g; at = vec(LIFT[0], 1040, LIFT[2]); s.movers['hoist'] = (at, 0., dict(script='lift', values={})); s.add(h.lift, np.eye(3), at, at, None, 'model:hoist'); return s
if __name__ == '__main__': whole().part(int(sys.argv[1]), sys.argv[2])
