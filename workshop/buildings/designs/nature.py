"""What grows and lies about, for each kind of country. Every one takes a seed, and no two are the same."""
from buildings.parts import *
from buildings.designs.forest import roots, small_toadstool
from land import noise
def rng(b, *a): return b.r.uniform(*a)
def trunk(b, P, r, sides=10, amp=3., **k): return b.tube(P, r, 'bark', sides, vs=np.linspace(0, 1, max(4, len(P) + 1)), rough=lambda Q: amp * noise(Q, (40, 160, 40), 2, 5), dens=.75, **k)
def oak(seed=1, s=1., pal=None):
    """broad, for forest and field"""
    b = Build(seed); u = lambda *a: b.r.uniform(*a) * s; H = u(150, 190); l = b.r.uniform(-22, 22, 2) * s; T = vec(l[0], H, l[1]); trunk(b, [T, T * [.55, .62, .4], T * [.1, .3, .1], (0, 0, 0)], np.array([17, 21, 26, 36]) * s); roots(b, 27 * s, 6, seed, long=(34 * s, 62 * s), high=(26 * s, 40 * s), th=(9 * s, 14 * s), dens=.75); k = dict(pal=pal) if pal else {}
    for i in range(4): a = i * 1.57 + b.r.uniform(-.4, .4); q = vec(np.sin(a), 0, np.cos(a)); R = u(70, 92); c = T + q * u(60, 84) + [0, u(4, 74), 0]; b.tube([c, (c + T) / 2 + [0, 6 * s, 0], T * [.7, .72, .7]], np.array([5, 9, 14]) * s, 'bark', 6, dens=.7); crown(b, c, R, cards=30, seed=seed * 7 + i, flat=.86, size=17., **k)
    crown(b, T + [0, u(84, 106), 0], u(92, 108), cards=36, seed=seed + 60, flat=.88, size=17., **k); b.box(-24 * s, 0, -24 * s, 24 * s, 230, 24 * s); return b
def bush(seed=1, s=1.):
    b = Build(seed)
    for i in range(3): a = i * 2.1 + rng(b, 0, 1); R = rng(b, 24, 38) * s; crown(b, (np.sin(a) * 22 * s, R * .5, np.cos(a) * 22 * s), R, cards=24, seed=seed + i, flat=.86, size=10.)
    return b
def pine(seed=1, s=1., pal=None, snow=0.):
    b = Build(seed); H = rng(b, 330, 440) * s; b.tube([(4, H * .9, 0), (0, 0, 0)], [4 * s, 19 * s], 'bark', 8, dens=.75, size=9.); roots(b, 15 * s, 5, seed, long=(20 * s, 34 * s), high=(14 * s, 22 * s), th=(6 * s, 8 * s), dens=.7); n = 6; k = dict(snow=snow, **(dict(pal=pal) if pal else {})); f = b.r.uniform(0, 6, n)
    for i in range(n): t = i / (n - 1); y = H * (1.0 - .72 * t); R = (26 + 80 * t) * s; h = (62 + 34 * t) * s; w = lambda a, v, i=i: 1 + v ** 2 * (.13 * np.sin(9 * a + f[i]) + .07 * np.sin(4 * a + 2 * f[i])); d = lambda P, i=i: 4 * s * noise(P, 34 * s, 2, seed + i); b.turned([(1, y), (R * .45, y - h * .40), (R * .82, y - h * .80), (R, y - h * 1.08)], ('needles', k), 14, (0, 0), rough=d, wob=w, wear=0, dens=.8); b.turned([(R, y - h * 1.08), (R * .4, y - h * .72)], ('needles', dict(pal=('#040a08', '#081610', '#10241a', '#1a3420', '#2a4628'))), 14, rough=d, wob=lambda a, v, w=w: w(a, 1 - v), wear=0, dens=.5)
    b.box(-14 * s, 0, -14 * s, 14 * s, 200, 14 * s); return b
def palm(seed=1, s=1.):
    b = Build(seed); H = rng(b, 210, 290) * s; l = rng(b, 40, 85) * s; P = [vec(l * v ** 1.7, H * v, 0) for v in (1, .78, .55, .3, .12, 0)]; b.tube(P, np.array([9, 10, 11, 12.5, 14, 20]) * s, 'palmbark', 9, solid='wall_nograb', dens=.9); T = P[0]
    for i in range(12):
        a = i * 2 * np.pi / 12 * 1.0 + rng(b, -.2, .2); L = rng(b, 112, 150) * s; e = .15 + .75 * (i % 2) + rng(b, -.1, .15); q = vec(np.sin(a), 0, np.cos(a)); c = vec(np.cos(a), 0, -np.sin(a)); f = lambda u, v, q=q, c=c, L=L, e=e: T + q * (L * v * (1 - .16 * v * v))[..., None] + vec(0, 1, 0) * (L * (e * v - (.62 + .5 * e) * v ** 2.2) - 13 * s * np.abs(2 * u - 1) ** 1.3)[..., None] + c * ((u - .5) * 58 * s)[..., None]; b.patch(f, (58 * s, L), 'palmleaf', 2, 5, two=True, wear=0, dens=1.1)
    for i in range(4): a = i * 1.6; c = T + vec(np.sin(a) * 9, -10, np.cos(a) * 9) * s; b.turned([(1, c[1] + 6 * s), (6 * s, c[1]), (1, c[1] - 6 * s)], ('clay', dict(pal=('#1c1008', '#3c2614', '#5e4024', '#866038', '#b08a58'))), 7, (c[0], c[2]))
    tufts(b, [(-20, 0, 0), (20, 0, 4)], 7, (22, 20), pal=('#2c2a10', '#5c5420', '#8a7c32', '#b2a048', '#d8c86c')); return b
def cactus(seed=1, s=1.):
    b = Build(seed); H = rng(b, 120, 170) * s; dome = lambda y, r: [(1, y + r * .75), (r * .6, y + r * .6), (r * .95, y + r * .1)]; b.turned(dome(H, 17 * s) + [(18 * s, H * .5), (16 * s, 0)], 'cactus', 12, solid='wall_nograb')
    for i in range(3 if s > .8 else 1): a = i * 2.3 + rng(b, 0, 1); y = H * rng(b, .3, .55); h = rng(b, 40, 66) * s; d = vec(np.sin(a), 0, np.cos(a)); Q = d * 44 * s; b.tube([Q + [0, y + h, 0], Q + [0, y + h * .5, 0], d * 41 * s + [0, y + 9 * s, 0], d * 28 * s + [0, y, 0], d * 8 * s + [0, y - 3 * s, 0]], np.array([10.5, 11, 11, 10, 9]) * s, ('cactus', dict(n=9)), 9, up=tuple(np.cross(d, (0, 1, 0)))); b.turned(dome(y + h - 1, 11 * s), ('cactus', dict(n=9)), 9, (Q[0], Q[2]))
    for a in (0, 2, 4): b.card((np.sin(a) * 6 * s, H + 22 * s, np.cos(a) * 6 * s), 13 * s, 11 * s, a * 57, 'posy', wear=0)
    return b
def dead(seed=1, s=1., pal='grey'):
    """a tree nobody mourned"""
    b = Build(seed); H = rng(b, 190, 260) * s; T = vec(rng(b, -40, 40) * s, H, rng(b, -30, 30) * s); P = [T, T * [1.1, .72, .5], T * [-.2, .4, .6], (0, 0, 0)]; trunk(b, P, np.array([5, 13, 20, 30]) * s, pal=pal); roots(b, 22 * s, 6, seed, long=(36 * s, 70 * s), high=(22 * s, 36 * s), th=(7 * s, 11 * s), pal=pal, dens=.75)
    def arm(p, d, L, r, n): q = p + d * L; m = (p + q) / 2 + b.r.normal(0, L * .10, 3); b.tube([q, m, p], [r * .35, r * .75, r], 'bark', 6, pal=pal, dens=.7, up=(.3, .1, 1), size=8.); [arm(m if i else q, unit_(d + b.r.normal(0, .55, 3) + [0, .1, 0]), L * .62, r * .55, n - 1) for i in range(2)] if n else None
    for v, i in zip((.98, .80, .62, .52), range(4)): a = i * 2.4 + rng(b, 0, .8); arm(np.array([np.interp(v, [0, .4, .72, 1], [P[k][j] for k in (3, 2, 1, 0)]) for j in range(3)]), unit_(vec(np.sin(a), rng(b, .25, .8), np.cos(a))), rng(b, 66, 100) * s, (11 if i else 6) * s, 2)
    b.box(-20 * s, 0, -20 * s, 20 * s, 220, 20 * s); return b
def unit_(d): return d / np.linalg.norm(d)
def rocks(seed=1, s=1., pal='grey', n=3):
    b = Build(seed)
    for i in range(n):
        a, R = i * 2.2 + rng(b, 0, 1), (rng(b, 34, 50) * (1 - .3 * i)) * s; x, z = np.sin(a) * 46 * s * (i > 0), np.cos(a) * 46 * s * (i > 0); f = rng(b, .75, 1.3); g = lambda P, i=i, R=R: R * .34 * noise(P, R * 1.1, 2, seed * 5 + i); b.turned([(np.sin(t) * R, R * f * (.42 + .72 * np.cos(t))) for t in np.linspace(.05, 2.4, 7)], ('rock', dict(pal=pal)), 9, (x, z), rough=g); b.box(x - R * .7, 0, z - R * .7, x + R * .7, R * f * .95, z + R * .7, 'stone')
    return b
def stones(seed=1, h=150., pal='cold'):
    """a standing stone with writing nobody reads any more"""
    b = Build(seed); w, d = 27, 13; f = lambda y: 1 - .22 * (y / h) ** 2; pts = lambda y: [(-w * f(y), -d * f(y)), (w * f(y), -d * f(y)), (w * f(y), d * f(y)), (-w * f(y), d * f(y))]; A, B = pts(h), pts(-8); q = dict(solid='wall_nograb', pal=pal)
    for i, sk in ((3, 'runes'), (2, 'slabstone'), (1, 'slabstone'), (0, 'slabstone')): j = (i - 1) % 4; o = lambda p, y: (p[0] + h * .05 * (y > 0), y, p[1]); b.four(o(A[i], h), o(A[j], h - 9 * (j in (1, 2))), o(B[j], -8), o(B[i], -8), sk, np.linspace(0, 1, 3), np.linspace(0, 1, 4), bulge=2., **q)
    b.four((A[0][0] + h * .05, h, A[0][1]), (A[1][0] + h * .05, h - 9, A[1][1]), (A[2][0] + h * .05, h, A[2][1]), (A[3][0] + h * .05, h, A[3][1]), 'slabstone', pal=pal); b.lamp((0, h * .55, 40), (.25, .62, .74), 50, .5, False); return b
def fern(seed=1, s=1., pal=None):
    b = Build(seed); T = vec(0, 2, 0); k = dict(pal=pal) if pal else {}
    for i in range(8): a = i * .785 + rng(b, -.2, .2); L = rng(b, 34, 50) * s; q, c = vec(np.sin(a), 0, np.cos(a)), vec(np.cos(a), 0, -np.sin(a)); b.patch(lambda u, v, q=q, c=c, L=L: T + q * (L * v)[..., None] + vec(0, 1, 0) * (L * (1.15 * v - 1.15 * v * v))[..., None] + c * ((u - .5) * 20 * s)[..., None], (20 * s, L * 1.2), 'palmleaf', 1, 4, two=True, wear=0, dens=1.3, **k)
    return b
def reeds(seed=1, n=9): b = Build(seed); [b.card((x, h - 4, z), 26, h, t, 'tuft', wear=0, pal=('#141f10', '#33421c', '#5c6a2c', '#8a8c44', '#c0b86c')) for x, z, h, t in zip(b.r.normal(0, 26, n), b.r.normal(0, 26, n), b.r.uniform(34, 66, n), b.r.uniform(-90, 90, n))]; [(b.tube([(x, h, z), (x * .9, -4, z)], .9, 'timber', 4), b.tube([(x, h + 3, z), (x, h - 11, z)], 2.6, 'timber', 6, pal='dark', caps=(1, 1))) for x, z, h in zip(b.r.normal(0, 22, 4), b.r.normal(0, 22, 4), b.r.uniform(56, 82, 4))]; return b
def lilies(seed=1, n=6): b = Build(seed); [b.flat((x - r, .8 + i * .12, z - r), (2 * r, 0, 0), (0, 0, 2 * r), 'lily', wear=0, dens=1.4) for i, (x, z, r) in enumerate(zip(b.r.normal(0, 44, n), b.r.normal(0, 44, n), b.r.uniform(11, 20, n)))]; return b
def shrooms(seed=1, s=1., pal=None): b = Build(seed); [small_toadstool(b, x * s, z * s, h * s, r * s, pal=pal, lean=(x * .12, z * .12)) for x, z, h, r in zip(b.r.normal(0, 24, 5), b.r.normal(0, 24, 5), b.r.uniform(12, 44, 5), b.r.uniform(9, 26, 5))]; return b
