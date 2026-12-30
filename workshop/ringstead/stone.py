"""The castle: a wall that was held once and mended in a hurry, a gate with a bridge, a square keep on its mound, the church. Outside is +z."""
from cots import *
from buildings.great import cone, flag
CO = ('coursed', dict(pal='field')); KEEP = ('coursed', dict(pal='keep', row=27., wide=50.)); SL = ('slabs', dict(pal='field')); BO = ('boulders', dict(pal='field'))
def teeth(b, a, c, y, seed=1, w=36., gap=25., h=36., d=14., skin=CO, gone=.18, low=16., loops=True, solid='wall_nograb'):
    """a parapet from a to c (x, z), as one looks at it from outside, left to right: a breast wall `low` high and merlons on it, some of which have fallen"""
    r = np.random.default_rng(seed); a, c = vec(a[0], 0, a[1]), vec(c[0], 0, c[1]); L = np.linalg.norm(c - a); t = (c - a) / L; n = np.cross(t, vec(0, 1, 0)); m = max(1, round((L + gap) / (w + gap))); g = (L - m * w) / max(m - 1, 1) if m > 1 else 0; mid = -n * d / 2
    bx = lambda p, q, y0, y1, dd=d: (b.wall((p[0], p[2]), (q[0], q[2]), y0, y1, skin, solid=solid, dens=.9), b.wall(((q - n * dd)[0], (q - n * dd)[2]), ((p - n * dd)[0], (p - n * dd)[2]), y0, y1, skin, solid=solid, dens=.9)); b_ = lambda p, q, y1: b.flat(p - n * d + [0, y1, 0], q - p, n * d, SL, solid='stone')
    bx(a, c, y, y + low); b_(a, c, y + low)
    for i in range(m):
        p = a + t * i * (w + g); q = p + t * w; k = h
        if r.uniform() < gone: k = h * r.choice([0, 0, .35, .55])
        if k < 4: continue
        bx(p, q, y + low, y + low + k); Y0, Y1 = y + low + k, y + low; [b.wall((e[0], e[2]), (f[0], f[2]), Y1, Y0, skin, solid=None, dens=.9) for e, f in ((q, q - n * d), (p - n * d, p))]; b.beam(p - n * d / 2 - t * 2 + [0, Y0 + 2.4, 0], q - n * d / 2 + t * 2 + [0, Y0 + 2.4 + (r.uniform(-3, 0) if k < h else 0), 0], d + 5, 6, (0, 1, 0), SL, end=SL)
        if loops and i % 2 and k == h: z = p + t * w / 2 + n * .7; b.beam(z + [0, Y0 - 5, 0], z + [0, Y1 + 2, 0], 3.6, .5, n, 'black', ends=(0, 0), wear=0)
    return b
def corbels(b, a, c, y, out=12., step=26., h=22., skin=SL):
    a, c = vec(a[0], 0, a[1]), vec(c[0], 0, c[1]); L = np.linalg.norm(c - a); t = (c - a) / L; n = np.cross(t, vec(0, 1, 0)); m = max(2, round(L / step))
    for i in range(m + 1): p = a + t * (6 + (L - 12) * i / m); b.beam(p + n * out * .55 + [0, y - 5, 0], p - n * 2 + [0, y - 5, 0], 10, 10, (0, 1, 0), skin, end=skin, ends=(1, 0)); b.beam(p + n * out * .25 + [0, y - 15, 0], p - n * 2 + [0, y - 15, 0], 9, 10, (0, 1, 0), skin, end=skin, ends=(1, 0))
    return b
def loop(b, at, turn=0., h=46., cross=False, foot=True):
    """a slit for an archer, the stone about it cut to size"""
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); [b.beam((s * 9, h + 4, 0), (s * 9, -4, 0), 13, 3, (0, 0, 1), SL, end=SL, dens=1.) for s in (-1, 1)]; b.beam((-15, h + 9, 0), (15, h + 9, 0), 3.4, 11, (0, 1, 0), SL, end=SL); b.beam((0, h, 1.0), (0, 0, 1.0), 5.4, 1.6, (0, 0, 1), 'black', ends=(0, 0), wear=0); cross and b.beam((-9, h * .56, 1.4), (9, h * .56, 1.4), 1.2, 4.4, (0, 1, 0), 'black', ends=(0, 0), wear=0); return b.frame(o, 0, M)
def putlogs(b, a, c, ys, n, seed=2):
    """the holes the scaffolding left, never filled"""
    r = np.random.default_rng(seed); a, c = vec(a[0], 0, a[1]), vec(c[0], 0, c[1]); t = c - a; m = np.cross(unit(t), vec(0, 1, 0))
    for y in ys:
        for k in (np.arange(n) + .5) / n: p = a + t * k + m * .6; b.beam(p + [0, y + 4 + r.uniform(-3, 3), 0], p + [0, y - 4, 0], 7.5, .5, m, 'black', ends=(0, 0), wear=0)
    return b
def curtain(L, seed=1, H=238., t=44., walk=True, plain=False, props=True):
    """a length of the wall: x from -L/2 to L/2, its outer face at z = 0. It goes 150 down, into the moat"""
    b = Build(3200 + seed); r = np.random.default_rng(seed); X = L / 2; b.wall((-X, 0), (X, 0), 26, H, CO); b.four((-X, 26, 0), (X, 26, 0), (X, -150, 26), (-X, -150, 26), BO, np.linspace(0, 1, 5), (0, .5, 1), solid='wall_nograb'); b.wall((X, -t), (-X, -t), -20, H, BO); b.flat((-X, H, -t), (L, 0, 0), (0, 0, t), 'slabfloor', pal='field', solid='stone'); b.beam((-X, H - 14, 1.5), (X, H - 14, 1.5), 7, 8, (0, 1, 0), SL, ends=(0, 0)); teeth(b, (-X, 4), (X, 4), H - 2, seed, gone=.24)
    putlogs(b, (-X, 0), (X, 0), (92, 160), max(2, int(L / 95)), seed); [loop(b, (x, 118 + 8 * np.sin(x), 0), cross=r.uniform() > .6) for x in np.linspace(-X, X, max(2, round(L / 170)) + 1)[1:-1]]
    # pilasters, one of them propped with timber
    if not plain:
        for i, x in enumerate(np.linspace(-X, X, max(1, round(L / 230)) + 1)[1:-1] if L > 300 else (r.uniform(-.2, .2) * L,)): b.beam((x, H - 40 - 20 * (i % 2), 6), (x, -150, 20), 40, 20, (0, 0, 1), CO, end=SL, taper=1.25, solid='wall_nograb')
    for _ in range(max(1, int(L / 260))): x = r.uniform(-X + 40, X - 40); h = r.uniform(110, 190); b.card((x, 22 + h, 5), h * .9, h, 0, 'ivy', wear=0)
    return b
def crest(P, y0=0.): return P
def roundtower(r=70., H=290., seed=1, top='flat', loops_=((0, 96), (40, 170), (-40, 170), (0, 238)), depth=150., skin=CO):
    """a drum on a sloping foot. top: 'flat', 'hoard' (a timber gallery, half its boards gone), 'cone' (a roof with holes in it)"""
    b = Build(3300 + seed); n = 16; b.lathe([(r, H), (r, 40), (r * 1.10, 0), (r * 1.36, -depth)], skin, n, solid='wall_nograb', dens=.9); R = r + 13; b.lathe([(r + 4, H * .62 + 5), (r + 4, H * .62 - 4)], SL, n); [loop(b, yaw(a) @ vec(0, y, r * np.cos(np.pi / n) + .4), a, 44, y > 200) for a, y in loops_]; sd = 3300 + seed; a = np.arange(n) * 2 * np.pi / n
    if top in ('flat', 'cone'):
        b.disc((0, H - 6, 0), (0, 1, 0), r + 8, 'slabfloor', sides=n, solid='stone', pal='field'); q = np.arange(n) * 2; [(b.beam((np.sin(t) * (r + 8), H - 5, np.cos(t) * (r + 8)), (np.sin(t) * (r - 3), H - 5, np.cos(t) * (r - 3)), 9, 10, (0, 1, 0), SL, end=SL, ends=(1, 0)), b.beam((np.sin(t) * (r + 4), H - 15, np.cos(t) * (r + 4)), (np.sin(t) * (r - 3), H - 15, np.cos(t) * (r - 3)), 8, 10, (0, 1, 0), SL, end=SL, ends=(1, 0))) for t in np.arange(20) * np.pi / 10]; b.turned([(R, H + 8), (R, H), (r - 2, H)], SL, n); m = 8; g = np.random.default_rng(sd)
        P = [(np.sin(t) * R, np.cos(t) * R) for t in np.arange(m * 2) * np.pi / m]; [b.wall(P[i], P[(i + 1) % (2 * m)], H, H + 20, skin, dens=.9) for i in range(2 * m)]; Q = [(x * (R - 13) / R, z * (R - 13) / R) for x, z in P]; [b.wall(Q[(i + 1) % (2 * m)], Q[i], H - 6, H + 20, skin, dens=.9) for i in range(2 * m)]
        for i in range(2 * m):
            j = (i + 1) % (2 * m); b.four((Q[i][0], H + 20, Q[i][1]), (Q[j][0], H + 20, Q[j][1]), (P[j][0], H + 20, P[j][1]), (P[i][0], H + 20, P[i][1]), SL)
            if i % 2 == 0: k = 34 if top == 'cone' or g.uniform() > .26 else g.choice([0, 12, 20]); k and teeth_box(b, P[i], P[j], Q[i], Q[j], H + 20, H + 20 + k, skin)
    if top == 'cone': cone(b, 0, 0, R + 8, H + 62, r * 2.0, ('shingles', dict(pal='shake', row=18., wide=13., gone=.09, ragged=2., uneven=.38)), n, ball=None, lean=(r * .10, -6)); b.beam((r * .10, H + 62 + r * 2 + 34, -6), (r * .10, H + 58 + r * 2, -6), 2.6, skin='iron', ends=(0, 0)); [b.beam((np.sin(t) * (R - 7), H + 66, np.cos(t) * (R - 7)), (np.sin(t) * (R - 7), H + 18, np.cos(t) * (R - 7)), 8, pal='tar') for t in np.arange(8) * np.pi / 4 + .58]; b.disc((0, H + 60, 0), (0, -1, 0), R, 'black', sides=n)
    if top == 'hoard':
        b.disc((0, H + 40, 0), (0, 1, 0), r, 'slabfloor', sides=n, solid='stone', pal='field'); b.lathe([(r, H + 40), (r, H)], skin, n); Z = r + 38; y0, y1 = H - 40, H + 38; g = np.random.default_rng(sd); m = 12; T = np.arange(m) * 2 * np.pi / m + .1
        for i, t0 in enumerate(T):
            t1 = t0 + 2 * np.pi / m; p = lambda t, q, y: vec(np.sin(t) * q, y, np.cos(t) * q); b.beam(p(t0, r - 4, y0), p(t0, Z + 7, y0), 8, 9, (0, 1, 0), pal='tar'); b.beam(p(t0, Z - 4, y0 - 4), p(t0, r, y0 - 46), 7, 7, (0, 1, 0), pal='tar'); b.beam(p(t0, Z, y1), p(t0, Z, y0), 7, 7, p(t0, 1, 0), pal='tar'); b.four(p(t0, r, y0 + 4), p(t1, r, y0 + 4), p(t1, Z, y0 + 4), p(t0, Z, y0 + 4), 'planks', pal='tar'); b.four(p(t1, r, y0 + 2), p(t0, r, y0 + 2), p(t0, Z, y0 + 2), p(t1, Z, y0 + 2), 'planks', pal='tar'); w = (np.linalg.norm(p(t1, Z, 0) - p(t0, Z, 0)))
            for k in range(5):
                if g.uniform() < .17: continue
                c = p(t0, Z, 0) + (p(t1, Z, 0) - p(t0, Z, 0)) * (k + .5) / 5; h = 54 + g.uniform(-5, 5); b.beam(c + [0, y0 + h, 0], c + [0, y0 - 5 + g.uniform(-4, 4), 0], w / 5 - 1.2, 3, p((t0 + t1) / 2, 1, 0), 'planks', pal='grey', dens=.9)
            if g.uniform() > .2: b.four(p(t0, r * .72, y1 + 46), p(t1, r * .72, y1 + 46), p(t1, Z + 14, y1 - 6), p(t0, Z + 14, y1 - 6), ('shingles', dict(pal='shake', row=17., wide=12., gone=.12, ragged=2., uneven=.4)), two=True)
            b.beam(p(t0, r * .5, y1 + 58), p(t0, Z + 12, y1 - 8), 6, 7, (0, 1, 0), pal='tar'); b.beam(p(t0, Z, y1 - 2), p(t1, Z, y1 - 2), 7, 7, (0, 1, 0), pal='tar')
    return b
def teeth_box(b, p0, p1, q0, q1, y0, y1, skin): 
    b.wall(p0, p1, y0, y1, skin, dens=.9); b.wall(q1, q0, y0, y1, skin, dens=.9); b.wall(p1, q1, y0, y1, skin, solid=None, dens=.9); b.wall(q0, p0, y0, y1, skin, solid=None, dens=.9); return b.four((q0[0], y1, q0[1]), (q1[0], y1, q1[1]), (p1[0], y1, p1[1]), (p0[0], y1, p0[1]), SL)
def squaretower(w=64., H=300., seed=1, roof=False):
    b = Build(3400 + seed); S = CO; block(b, -w, w, -w, w, 0, H, S); [b.four((x0, 0, z0), (x1, 0, z1), (x1 * 1.22, -150, z1 * 1.22), (x0 * 1.22, -150, z0 * 1.22), BO, solid='wall_nograb') for (x0, z0), (x1, z1) in (((-w, w), (w, w)), ((w, w), (w, -w)), ((w, -w), (-w, -w)), ((-w, -w), (-w, w)))]
    for y in (H * .36, H * .72): band(b, -w, w, -w, w, y, 5, 9, SL)
    for x in (-w, w):
        for z in (-w, w): b.beam((x, H - 26, z), (x, -20, z), 30, 30, (0, 0, 1), S, end=SL, solid='wall_nograb')
    o = w + 10; b.flat((-o, H - 4, -o), (2 * o, 0, 0), (0, 0, 2 * o), 'slabfloor', pal='field', solid='stone'); C = [(-o, o), (o, o), (o, -o), (-o, -o)]
    for i in range(4): p, q = C[i], C[(i + 1) % 4]; k = w / o; corbels(b, tuple(np.array(p) * k), tuple(np.array(q) * k), H - 4, 14, 24); teeth(b, p, q, H - 6, seed * 7 + i, 30, 22, 32)
    for a in (0, 90, 180, -90): loop(b, yaw(a) @ vec(0, H * .44, w + .4), a, 48, True); loop(b, yaw(a) @ vec(-14, H * .8, w + .4), a, 34) if a % 180 == 0 else None
    return b
def stump(seed=5):
    """a tower that lost: what's left of it, and where the rest lies"""
    b = Build(3451); r = 76.; d = 24.; n = 36; g = np.random.default_rng(seed); t = np.arange(n + 1) * 2 * np.pi / n; f = lambda a: 150 + 128 * np.clip(np.cos(a - 2.6), -.95, 1) + 9 * np.sin(a * 5); top = np.array([f(x) + g.uniform(-15, 15) for x in t]); top[-1] = top[0]; tp = np.round(top / 13) * 13
    for i in range(n):
        a0, a1, h = t[i], t[i + 1], tp[i]; P = lambda a, q, y: (np.sin(a) * q, y, np.cos(a) * q); rb = lambda y: r if y > 40 else r * 1.1; b.four(P(a0, r, h), P(a1, r, h), P(a1, r, 40), P(a0, r, 40), CO, solid='wall_nograb'); b.four(P(a0, r, 40), P(a1, r, 40), P(a1, r * 1.36, -150), P(a0, r * 1.36, -150), BO, solid='wall_nograb'); b.four(P(a1, r - d, h), P(a0, r - d, h), P(a0, r - d, 0), P(a1, r - d, 0), BO, solid='wall_nograb'); b.four(P(a0, r - d, h), P(a1, r - d, h), P(a1, r, h), P(a0, r, h), BO, solid='stone')
        for j, a in ((i - 1, a0), ((i + 1) % n, a1)):
            if tp[j % n] < h: q = [P(a, r, h), P(a, r - d, h), P(a, r - d, tp[j % n]), P(a, r, tp[j % n])]; q = q if a == a1 else [q[1], q[0], q[3], q[2]]; b.four(*q, BO)
    b.disc((0, 26, 0), (0, 1, 0), r - d + 2, 'dung', sides=14, solid='dirt'); [heap(b, x, z, s, 3460 + i) for i, (x, z, s) in enumerate(((58, 96, 1.), (104, 52, .8), (12, 124, .7)))]; [b.beam((x, y, z), (x2, y2, z2), 9, 9, (0, 1, 0), pal='tar') for x, y, z, x2, y2, z2 in ((-46, 60, -20, 40, 130, 30), (-30, 40, 34, 34, 84, -40))]; weeds(b, [(np.sin(a) * (r - 11), float(np.interp(a, t, tp)) - 2, np.cos(a) * (r - 11)) for a in np.linspace(.2, 6, 20)], 24); return b
def heap(b, x, z, s=1., seed=1, y=0.):
    """squared stones as they fell"""
    g = np.random.default_rng(seed)
    for i in range(int(13 * s) + 3): a, q = g.uniform(0, 6.28), abs(g.normal(0, 30)) * s; h = max(0, (30 - q * .8)) * .55 * s; M = yaw(g.uniform(0, 360)) @ np.array([[1, 0, 0], [0, .94, -.34], [0, .34, .94]]) if i % 2 else yaw(g.uniform(0, 360)); w = g.uniform(11, 22); c = vec(x + np.sin(a) * q, y + h + 3, z + np.cos(a) * q); u, v = M @ vec(1, 0, 0), M @ vec(0, 1, 0); b.beam(c - u * w * .7, c + u * w * .7, w * .9, w * .75, v, SL, end=SL)
    b.turned([(.1, y + 15 * s), (24 * s, y + 9 * s), (46 * s, y - 3)], BO, 10, (x, z), solid='stone', rough=lambda P: 3 * noise(P, 15, 2, 3), dens=.8); return b
def breach(L):
    """where they came in. A palisade stands in the gap, because stone costs money"""
    b = Build(3461); X = L / 2; g = np.random.default_rng(4); H = 238.; t = 44.; tp = lambda s: [H - 30, H - 78, H - 92, H - 140, 74, 40, 26]
    for s in (-1, 1):
        w = 27.
        for i, h in enumerate(tp(s)):
            x0, x1 = sorted((s * (X - i * w), s * (X - (i + 1) * w))); h = h + (12 if s > 0 and i % 2 else 0); b.wall((x0, 0), (x1, 0), -150, h, CO); b.wall((x1, -t), (x0, -t), -20, h, BO); b.flat((x0, h, -t), (w, 0, 0), (0, 0, t), BO, solid='stone'); nx = (tp(s) + [-20])[i + 1] + (12 if s > 0 and (i + 1) % 2 and i < 6 else 0); h > nx and (b.wall((x1, 0), (x1, -t), nx, h, BO) if s < 0 else b.wall((x0, -t), (x0, 0), nx, h, BO))
    x0, x1 = -X + 7 * 27 - 20, X - 7 * 27 + 20; b.beam((x0, -10, -10), (x1, -10, -10), 60, 40, (0, 1, 0), BO, solid='stone')
    for x in np.arange(-X + 118, X - 116, 15.): h = 158 + g.uniform(-10, 14) + (0 if abs(x) < X - 190 else 20); lean = g.uniform(-3, 3); b.tube([(x + lean, h + 16, -22), (x + lean, h, -22), (x, 0, -22)], [.8, 7, 7.8], 'timber', 7, pal='grey', dens=.9)
    [b.beam((-X + 104, y, -33), (X - 104, y, -33), 7, 11, (0, 1, 0), pal='tar') for y in (52, 118)]; [b.beam((x, 122, -34), (x + 4, -8, -104), 10, 10, (1, 0, 0), pal='tar') for x in np.linspace(-X + 130, X - 130, max(2, round((L - 260) / 90)))]; b.flat((-X + 110, 200, -14), (L - 220, 0, 0), (0, -230, 0), 'black', draw=False, two=True, solid='wall_nograb'); b.flat((X - 110, 200, -30), (220 - L, 0, 0), (0, -230, 0), 'black', draw=False, two=True, solid='wall_nograb'); [heap(b, x, z, s, 3470 + i) for i, (x, z, s) in enumerate(((-X + 200, 34, 1.2), (X - 180, 30, 1.1), (0, 40, 1.), (-X + 150, -80, .9), (X - 220, -84, 1.)))]; return b
def arched(b, at, w, h, turn=0., point=.55, skin=SL, thick=15.):
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); L = [p for p in outline(w, h, 5, point)][1:-1]
    for (x0, y0), (x1, y1) in zip(L, L[1:]):
        if abs(x1 - x0) > .1: b.flat((-w / 2, h, -1), (w, 0, 0), (0, -h, 0), CO, [[(x0 + w / 2, 0), (x1 + w / 2, 0), (x1 + w / 2, h - y1), (x0 + w / 2, h - y0)]], dens=.8)
    f = lambda k: [(x * (1 + 2 * k / w), y * (1 + k / h) if y > 0 else -8, 0) for x, y in outline(w, h, 5, point)]; b.tube([(x, y, 1) for x, y, _ in f(thick * .5)], thick * .55, skin, 6, up=(0, 0, 1), dens=.9); return b.frame(o, 0, M)
GW, GH, GS = 124., 172., 212.          # the gate's way through: how wide, how high; where the chains go in
def gatehouse():
    """two drums and a room between them for whoever lets the bridge down. The town is behind it, at -z"""
    b = Build(3501); H = 330; Rr = 86; X = 148; z0, z1 = -150, 40; w = GW / 2
    # between the towers: the way through, and the room over it
    for s in (-1, 1): x0, x1 = sorted((s * w, s * (X + 60))); b.wall(*(((-w, z1), (-w, z0)) if s < 0 else ((w, z0), (w, z1)))[::1], -30, GH, BO); b.wall((x1, z0), (x0, z0), -20, H - 40, CO)
    for s in (-1, 1): b.wall(*(((X + 60, z1 - 40), (X + 60, z0)) if s > 0 else ((-X - 60, z0), (-X - 60, z1 - 40))), -150, H - 40, CO)
    b.wall((-w - 20, z1), (w + 20, z1), GH, H - 6, CO); b.wall((w, z0), (-w, z0), GH, H - 40, CO); b.flat((-w, GH, z1), (GW, 0, 0), (0, 0, z0 - z1), 'planks', pal='tar', wide=20.); [b.beam((-w, GH - 6, z), (w, GH - 6, z), 13, 13, (0, 1, 0), pal='tar') for z in np.linspace(z0 + 20, z1 - 60, 4)]; b.flat((-w, 0, z0), (GW, 0, 0), (0, 0, z1 - z0), 'slabfloor', pal='field', solid='stone'); b.wall((-w, z1), (w, z1), -150, 0, BO); arched(b, (0, 0, z1), GW, GH); arched(b, (0, 0, z0), GW, GH, 180)
    b.flat((-X - 60, H - 40, z0), (2 * X + 120, 0, 0), (0, 0, z1 - z0), 'slabfloor', pal='field', solid='stone'); teeth(b, (X + 60, z0), (-X - 60, z0), H - 42, 61); [teeth(b, *q, H - 42, 62) for q in (((X + 60, z1 - 40), (X + 60, z0)), ((-X - 60, z0), (-X - 60, z1 - 40)))]
    # over the arch: corbels with gaps between, to drop things through
    zc = z1 + 20; corbels(b, (-w - 6, z1), (w + 6, z1), H - 26, 24, 22); b.wall((-w - 14, zc), (w + 14, zc), H - 24, H - 8, CO); b.flat((-w - 14, H - 24, zc), (2 * w + 28, 0, 0), (0, 0, z1 - zc), 'black'); teeth(b, (-w - 14, zc), (w + 14, zc), H - 10, 63, 28, 24, 28); b.flat((-w - 14, H, z1 - 30), (2 * w + 28, 0, 0), (0, 0, zc - z1 + 30), 'slabfloor', pal='field', solid='stone')
    for s in (-1, 1):
        q = roundtower(Rr, H + (0, 26)[s > 0], 71 + s, 'flat' if s < 0 else 'hoard', ((s * 6, 84), (s * 30, 176), (-s * 20, 262))); o = Build(1); o.charts = [c.moved(np.eye(3), vec(s * X, 0, z1 - 14)) for c in q.charts]; b.charts += o.charts
        b.beam((s * 52, GS + 9, z1 + 1.5), (s * 52, GS - 9, z1 + 1.5), 14, 4, (0, 0, 1), SL, end=SL); b.beam((s * 52, GS + 6, z1 + 3.8), (s * 52, GS - 6, z1 + 3.8), 7, .6, (0, 0, 1), 'black', ends=(0, 0), wear=0)
        # a door leaf each, folded back into the way; what they hang on
        b.beam((s * (w - 5), GH - 34, z0 + 64), (s * (w - 5), 2, z0 + 64), 5, 58, (0, 0, 1), ('studded', dict(bands=3)), end='timber', solid='wall_nograb'); torn(b, (s * 104, 288, 106), 34, 128, s * 14)
    # the grille, pulled up as far as it goes, its feet still showing
    [b.beam((x, GH + 4, z1 - 34), (x, 128, z1 - 34), 6, 6, (0, 0, 1), pal='tar') for x in np.linspace(-w + 8, w - 8, 8)]; [b.beam((-w, y, z1 - 34), (w, y, z1 - 34), 5, 6, (0, 1, 0), skin='iron') for y in (138, 156)]; [b.tube([(x, 130, z1 - 34), (x, 118, z1 - 34)], [4.6, .5], 'iron', 5) for x in np.linspace(-w + 8, w - 8, 8)]
    shield(b, (0, GH + 52, z1 + 1)); [lantern(b, (s * (w - 16), 150, z0 + 24), 8, .9, '#e09840', 130, .9) for s in (1,)]; return b
def shield(b, at, w=44, h=54):
    """the arms over the gate: a ring, and what was in it has been knocked out"""
    x, y, z = at; L = [(-w / 2, h), (w / 2, h), (w / 2, h * .45), (w * .28, h * .16), (0, 0), (-w * .28, h * .16), (-w / 2, h * .45)]; b.beam((x, y + h + 8, z), (x, y - 8, z), w + 18, 5, (0, 0, 1), SL, end=SL); b.flat((x - w / 2, y + h, z + 5.5), (w, 0, 0), (0, -h, 0), SL, [[(p + w / 2, h - q) for p, q in L]]); [b.tube([(x + p[0], y + p[1], z + 5), (x + q[0], y + q[1], z + 5)], 2.4, SL, 5) for p, q in zip(L, L[1:] + L[:1])]; b.tube([(x + np.sin(t) * 13, y + h * .58 + np.cos(t) * 13, z + 6) for t in np.linspace(.5, 5.4, 15)], 3., SL, 6, up=(0, 0, 1)); return b
def torn(b, at, w=34, h=110, turn=0., col='#4c201a'):
    """a banner that has hung out for some winters"""
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); b.beam((-w / 2 - 6, 0, 3), (w / 2 + 6, 0, 3), 3, pal='tar'); b.flat((-w / 2, -1, 3.4), (w, 0, 0), (0, -h, 0), 'rags', two=True, dens=1.3, wear=.3, col=col); return b.frame(o, 0, M)
def bridge(l=236., w=112.):
    """the leaf of the drawbridge, looking along it (it looks north, so its far end is at -z). Its hinge is its own middle"""
    b = Build(3511); n = 14
    for i in range(n): z0 = -l * i / n; z1 = -l * (i + 1) / n; e = R_(b, 0, 4); b.beam((0, -4, z0 - 1), (0, -4 + R_(b, -.6, .6), z1 + 1), w - e, 7, (0, 1, 0), ('planks', dict(pal='grey', along='u', wide=40.)), end='timber')
    [b.beam((x, -13, 4), (x, -13, -l), 12, 12, (0, 1, 0), pal='tar') for x in (-w / 2 + 12, 0, w / 2 - 12)]; [b.beam((-w / 2, .8, z), (w / 2, .8, z), 7, 1.6, (0, 1, 0), 'iron', end='iron') for z in (-14, -l * .5, -l + 14)]; b.beam((-w / 2, -12, -l + 6), (w / 2, -12, -l + 6), 12, 12, (0, 1, 0), pal='tar')
    for s in (-1, 1): b.tube([(s * 52, 3 + np.cos(a) * 7, -l + 16 + np.sin(a) * 7) for a in np.linspace(0, 6.283, 11)], 1.9, 'iron', 6, up=(1, 0, 0))
    return b
def chain(n=2, k=15.):
    """n links along z, about its own middle"""
    b = Build(3512)
    for i in range(n):
        z = (i - (n - 1) / 2) * k; q = np.linspace(0, 2 * np.pi, 11); a = 5.4; c = k * .66; b.tube([((np.sin(t) * a, 0, z + np.cos(t) * c) if i % 2 else (0, np.sin(t) * a, z + np.cos(t) * c)) for t in q], 2.0, 'iron', 5, up=(0, 1, 0) if i % 2 else (1, 0, 0), rust=.75)
    return b
def innergate():
    """the castle's own gate: one square tower, one way through it. The ditch it had is a midden now"""
    b = Build(3521); H = 268; W, D = 112, 74; w = 52; h = 150; k = dict(f=((W - w, 0, 2 * w, h),), b=((W - w, 0, 2 * w, h),)); block(b, -W, W, -D, D, 0, H, KEEP, k); arched(b, (0, 0, D), 2 * w, h, point=.4); arched(b, (0, 0, -D), 2 * w, h, 180, point=.4); b.wall((-w, D), (-w, -D), 0, h, BO); b.wall((w, -D), (w, D), 0, h, BO); b.flat((-w, h, D), (2 * w, 0, 0), (0, 0, -2 * D), 'planks', pal='tar'); b.flat((-w, .5, -D), (2 * w, 0, 0), (0, 0, 2 * D), 'slabfloor', pal='keep', solid='stone')
    for x in (-W, W):
        for z in (-D, D): b.beam((x, H - 30, z), (x, -8, z), 34, 34, (0, 0, 1), KEEP, end=SL, solid='wall_nograb')
    band(b, -W, W, -D, D, 176, 5, 9, SL); [loop(b, (x, 200, D + .4), 0, 42) for x in (-58, 58)]; lancet_(b, (0, 194, D + .8), 34, 52); o = 10; C = [(-W - o, D + o), (W + o, D + o), (W + o, -D - o), (-W - o, -D - o)]; b.flat((-W - o, H - 4, -D - o), (2 * W + 2 * o, 0, 0), (0, 0, 2 * D + 2 * o), 'slabfloor', pal='keep', solid='stone')
    for i in range(4): p, q = C[i], C[(i + 1) % 4]; s = np.array([W / (W + o), D / (D + o)]); corbels(b, tuple(p * s), tuple(q * s), H - 4, 13, 24); teeth(b, p, q, H - 6, 80 + i, 30, 22, 32, skin=KEEP)
    [b.beam((s * (w - 4), 118, -20), (s * (w - 4), 2, -20), 5, 50, (0, 0, 1), ('studded', dict(bands=3)), end='timber', solid='wall_nograb') for s in (-1, 1)]; return b
def lancet_(b, at, w=20, h=46, turn=0., lit=0., two=False, skin=SL):
    """a window with a round head, or two under one arch"""
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); L = outline(w, h, 4, 0.); b.flat((-w / 2, h, .6), (w, 0, 0), (0, -h, 0), ('pane', dict(col='#c87a30', bright=.7 * lit, lead=9.)) if lit else 'slot', [[(x + w / 2, h - y) for x, y in L]], wear=0); b.tube([(x * 1.16, y * 1.05, .6) for x, y in L], 4.4, skin, 5, up=(0, 0, 1)); b.beam((-w / 2 - 7, -3, 3), (w / 2 + 7, -3, 3), 8, 6, (0, 1, 0), skin, end=skin); w > 24 and b.tube([(0, h * .80, 2), (0, 0, 2)], 2.6, skin, 6); lit and b.lamp((0, h * .4, 16), (.5, .28, .10), 40, lit, False); return b.frame(o, 0, M)
def torch_(b, at): return b
KW, KD, KH, KY = 200., 172., 480., 88.          # the keep: half its width and depth, how high, and how high its door is
def keep():
    """a square of grey stone with walls as thick as a cart is long. One corner has gone. In the other, somebody has a light on"""
    b = Build(3531); W, D, H = KW, KD, KH; S = KEEP; block(b, -W, W, -D, D, 20, H, S, dict(f=((W - 34 - 58, KY - 20, 60, 100),))); [b.four((x0, 20, z0), (x1, 20, z1), (x1 + np.sign(x1) * 26, -60, z1 + np.sign(z1) * 26), (x0 + np.sign(x0) * 26, -60, z0 + np.sign(z0) * 26), BO, solid='wall_nograb') for (x0, z0), (x1, z1) in (((-W, D), (W, D)), ((W, D), (W, -D)), ((W, -D), (-W, -D)), ((-W, -D), (-W, D)))]
    b.flat((-W, H - 6, -D), (2 * W, 0, 0), (0, 0, 2 * D), 'slabfloor', pal='keep', solid='stone')
    # turrets on its corners; the one at the back right has come down and taken some of the wall with it
    for x, z, h in ((-W, D, 92), (W, D, 74), (-W, -D, 150), (W, -D, -70)):
        q = 40; x0, x1, z_0, z_1 = x - q, x + q, z - q, z + q; block(b, x0, x1, z_0, z_1, 0, H + h, S); [b.four(p0, p1, (p1[0] + np.sign(p1[0] - x) * 16, -60, p1[2] + np.sign(p1[2] - z) * 16), (p0[0] + np.sign(p0[0] - x) * 16, -60, p0[2] + np.sign(p0[2] - z) * 16), BO, solid='wall_nograb') for p0, p1 in (((x0, 0, z_1), (x1, 0, z_1)), ((x1, 0, z_1), (x1, 0, z_0)), ((x1, 0, z_0), (x0, 0, z_0)), ((x0, 0, z_0), (x0, 0, z_1)))]; b.flat((x0, H + h - 4, z_0), (2 * q, 0, 0), (0, 0, 2 * q), 'slabfloor', pal='keep', solid='stone')
        if h > 0: C = [(x0, z_1), (x1, z_1), (x1, z_0), (x0, z_0)]; [teeth(b, C[i], C[(i + 1) % 4], H + h - 6, 90 + i + int(h), 25, 18, 28, 12, S, gone=.12, low=12, loops=False) for i in range(4)]; band(b, x0, x1, z_0, z_1, H + 4, 4, 8, SL)
        else: heap(b, x - 10, z + 10, 1.1, 3539, H + h); [b.wall(*w_, H + h, H + h + y, S) for w_, y in ((((x0, z_1), (x0 + 30, z_1)), 40),)]
    c = 40; [teeth(b, *e, H - 8, 100 + i, 34, 24, 34, 14, S, gone=g) for i, (e, g) in enumerate((((((-W + c), D), (W - c, D)), .12), (((W, D - c), (W, -D + c)), .45), (((W - c, -D), (-W + c, -D)), .25), (((-W, -D + c), (-W, D - c)), .15)))]
    [b.beam((x, H - 34, s * (D + 4)), (x, -20, s * (D + 4)), 46, 24, (0, 0, 1), S, end=SL, solid='wall_nograb') for s in (-1, 1) for x in ((64,) if s > 0 else (-60, 60))]; [b.beam((s * (W + 4), H - 34, 0), (s * (W + 4), -20, 0), 46, 24, (1, 0, 0), S, end=SL, solid='wall_nograb') for s in (-1, 1)]; [band(b, -W, W, -D, D, y, 5, 10, SL) for y in (212, 356)]
    # windows: slits low down, two under one arch higher up, most of them dark
    for x, y, l in ((-104, 246, 0), (-14, 246, 0), (126, 246, 0), (-104, 386, 0), (-14, 386, .0), (126, 386, 0)): lancet_(b, (x, y, D + .8), 36, 66, 0, l)
    for s in (-1, 1): [lancet_(b, (s * (W + .8), y, z), 34, 62, s * 90, l) for z, y, l in ((-84, 246, 0), (84, 246, 0), (-84, 386, 0), (84, 386, 0))]; [loop(b, (s * (W + .4), 100, z), s * 90, 50) for z in (-84, 84)]
    [lancet_(b, (x, y, -D - .8), 34, 62, 180) for x in (-110, 0, 110) for y in (246, 386)]; loop(b, (126, 100, D + .4), 0, 50); lancet_(b, (-W, H + 72, -D + 41), 26, 44, 0, 1.); [loop(b, (x, y, D + 40.4), 0, 44) for x in (-W, W) for y in (120, 290)]
    # its stair goes up along its front, to a porch with half a roof
    x0, x1, z1 = -132, 34, D + 116; dx = -58; b.frame((dx, KY, D)); arched(b, (0, 0, 0), 60, 100, point=.0, thick=13); b.doorway((0, 0, 0), step=12); b.frame(); b.flat((x0, KY, D), (x1 - x0, 0, 0), (0, 0, z1 - D), 'slabfloor', pal='keep', solid='stone'); b.wall((x0, z1), (x1, z1), -60, KY, S); b.wall((x0, D), (x0, z1), -60, KY, S); b.wall((x1, z1), (x1, D), -60, KY, S); teeth(b, (x0, z1), (x1, z1), KY - 2, 120, 34, 26, 26, 14, S, low=18); teeth(b, (x0, D), (x0, z1), KY - 2, 121, 30, 22, 26, 14, S, low=18)
    n = 11; hi, dp = KY / n, 21.; b.frame((x1 + n * 0, 0, D + 64), 90); steps(b, 92, n, hi, dp, 0, 'slabs'); [b.beam((s * 52, KY + 10, 0), (s * 52, 8, n * dp + 4), 13, 24, (0, 1, 0), S, end=SL, solid='wall_nograb') for s in (-1, 1)]; [b.four(*(((52 + 6.5) * s, 0, n * dp) if i == 9 else p for i, p in enumerate(q)), S, solid='wall_nograb') for s in (-1, 1) for q in ([((58.5 * s), 8, n * dp), (58.5 * s, KY + 4, 0), (58.5 * s, -60, 0), (58.5 * s, -60, n * dp)] if s > 0 else [(58.5 * s, KY + 4, 0), (58.5 * s, 8, n * dp), (58.5 * s, -60, n * dp), (58.5 * s, -60, 0)],)]; b.frame()
    for x in (x0 + 10, x1 - 10): b.beam((x, KY + 134, z1 - 12), (x, KY, z1 - 12), 13, 13, (0, 0, 1), pal='tar', solid='wall_nograb'); b.beam((x, KY + 168, D + 4), (x, KY + 132, z1 + 8), 9, 11, (0, 1, 0), pal='tar')
    b.beam((x0, KY + 134, z1 - 12), (x1, KY + 134, z1 - 12), 11, 12, (0, 1, 0), pal='tar'); b.roof((x0 - 12, KY + 184, D + 2), (x1 - 40, KY + 184, D + 2), (x0 - 12, KY + 138, z1 + 16), (x1 - 62, KY + 138, z1 + 16), ('shingles', dict(pal='shake', row=18., wide=13., gone=.06, ragged=2., uneven=.38)), 6, 3, 3); [b.beam((x, KY + 174, D + 4), (x, KY + 134, z1 + 10), 6, 7, (0, 1, 0), pal='tar') for x in (x1 - 40, x1 - 20)]; lantern(b, (dx + 48, KY + 128, D + 30), 8, 1., '#e09840', 150, 1.)
    torn(b, (-W, H + 40, D + 41), 40, 190, 0); torn(b, (W, H + 40, D + 41), 40, 150, 0); [b.card((x, h - 4, z), h * .8, h + 14, t, 'ivy', wear=0) for x, z, h, t in ((126, D + 1.5, 270, 0), (W + 1.5, 70, 300, 90), (W + 1.5, -80, 210, 90), (-W - 1.5, 90, 240, -90))]
    P = (-W, H + 144, -D); b.beam((P[0], P[1] + 100, P[2]), P, 4, pal='grey'); b.patch(lambda u, v: np.stack([P[0] + 72 * u, P[1] + 96 - 30 * v - 9 * u - 12 * u * u + 4 * np.sin(5 * u), P[2] + 9 * np.sin(5 * u)], -1), (72, 30), 'rags', 7, 1, two=True, along='u', col='#4c201a', wear=0); return b
def hallrange():
    """where they feasted. The windows were sold"""
    b = Build(3541); W, D, H, G = 210, 96, 176, 120; b.wall((-W, D), (W, D), -10, H, KEEP); b.wall((W, D), (W, -D), -10, H, KEEP, gable=G); b.wall((W, -D), (-W, -D), -10, H, KEEP); b.wall((-W, -D), (-W, D), -10, H, KEEP, gable=G); gabled(b, W + 14, D + 20, H - 14, G + 36, sag=17, kick=6)
    for x in (-150, -50, 50): b.frame((x, 66, D + .8)); lancet_(b, (0, 0, 0), 46, 84); [b.beam((-28, y, 7), (28, y + R_(b, -5, 5), 7), 3, 13, (0, 1, 0), 'planks', pal='grey') for y in (12, 32, 53)[:3 if x != 50 else 2]]; b.frame()
    [b.beam((x, H - 24, D + 9), (x, -10, D + 17), 24, 24, (0, 0, 1), KEEP, end=SL, taper=1.3, solid='wall_nograb') for x in (-W + 8, -100, 0, 100, W - 8)]; b.frame((150, 0, D)); shutdoor(b, (0, 0, 0), 0, 58, 98, 'tar', bands=3); b.frame(); chimney(b, -W + 40, 0, H + 60, H + G + 66, 50, 44, 'boulders', 'keep', 0); lancet_(b, (W + .8, 130, 0), 34, 60, 90); lancet_(b, (-W - .8, 130, 0), 34, 60, -90); weeds(b, [(-W, 0, D + 14), (W, 0, D + 14)], 30); return b
def stable():
    """stalls for twenty horses, and one horse's worth of straw"""
    b = Build(3551); W, D = 200, 62; b.wall((W, -D), (-W, -D), 0, 156, 'planks', pal='tar', wide=17., uneven=.3); b.wall((-W, -D + 3), (W, -D + 3), 0, 156, 'planks', pal='tar', wide=17., uneven=.3); [b.wall(*(((s * W, D - 20), (s * W, -D)) if s > 0 else ((s * W, -D), (s * W, D - 20))), 0, 130, 'planks', pal='tar', wide=17., uneven=.3, two=True) for s in (-1, 1)]
    for x in np.linspace(-W + 6, W - 6, 6): b.beam((x, 112, D), (x, -6, D), 11, 11, (0, 0, 1), pal='tar', solid='wall_nograb'); b.beam((x, 154, -D + 4), (x, 108, D + 14), 8, 10, (0, 1, 0), pal='tar'); b.beam((x, 90, D), (x + (22 if x < 0 else -22), 112, D), 6, 6, pal='tar')
    for x in np.linspace(-W + 6, W - 6, 6)[1:-1]: b.beam((x, 34, -D + 4), (x, 34, D - 16), 4, 42, (0, 1, 0), ('planks', dict(pal='grey', along='v', wide=14.)), solid='wall_nograb')
    b.beam((-W, 113, D), (W, 113, D), 10, 11, (0, 1, 0), pal='tar', bend=4); b.roof((-W - 14, 172, -D - 10), (W + 14, 172, -D - 10), (-W - 14, 116, D + 26), (W + 14, 116, D + 26), 'oldthatch', 16, 6, -5, edge='oldthatch', nu=8, mossy=.7, patch=.4); b.flat((-W, 1.2, -D), (2 * W, 0, 0), (0, 0, 2 * D - 10), 'dung', wear=0); [trough(b, x, -D + 22, 0, 58) for x in (-160, 5)]; return b
def church():
    """St Someone's. The name was over the door, on a board, and the board was wanted for something"""
    b = Build(3561); w, H = 70, 318; zt = 60; S = CO; q = dict(f=((w - 30, 0, 60, 100),)); b.frame((0, 0, zt)); block(b, -w, w, -w, w, -10, 0, BO); block(b, -w, w, -w, w, 0, H, S, q); arched(b, (0, 0, w), 60, 100, point=.5); b.doorway((0, 0, w), step=14.); [band(b, -w, w, -w, w, y, 5, 9, SL) for y in (134, 226)]
    for x in (-w, w):
        for z in (-w, w): b.beam((x, 214, z), (x, -10, z), 32, 32, (0, 0, 1), S, end=SL, solid='wall_nograb')
    for a in (0, 90, -90, 180): b.frame(vec(0, 0, zt), a); [(lancet_(b, (x, 246, w + .8), 22, 48), [b.beam((x - 10, 250 + k * 8, w + 2), (x + 10, 250 + k * 8, w + 2), 2, 5, (0, 1, .5), pal='grey') for k in range(5)]) for x in (-20, 20)]; b.frame()
    lancet_(b, (0, 152, zt + w + .8), 34, 58); o = w + 7; b.frame((0, 0, zt)); C = [(-o, o), (o, o), (o, -o), (-o, -o)]; [corbels(b, tuple(np.array(C[i]) * .91), tuple(np.array(C[(i + 1) % 4]) * .91), H - 2, 10, 24) for i in range(4)]; [teeth(b, C[i], C[(i + 1) % 4], H - 4, 140 + i, 28, 20, 24, 12, S, gone=.3, loops=False, low=12) for i in range(4)]; b.flat((-o, H, -o), (2 * o, 0, 0), (0, 0, 2 * o), 'slabfloor', pal='field')
    k = 58; tip = (7, H + 132, -4); [b.patch(lambda u, v, c0=c0, c1=c1: vec(*tip) * (1 - v[..., None]) + (vec(*c0) * (1 - u[..., None]) + vec(*c1) * u[..., None]) * v[..., None], (k * 1.5, 150), ('shingles', dict(pal='shake', row=17., wide=12., gone=.10, ragged=2., uneven=.4)), 3, 5) for c0, c1 in (((-k, H + 4, k), (k, H + 4, k)), ((k, H + 4, k), (k, H + 4, -k)), ((k, H + 4, -k), (-k, H + 4, -k)), ((-k, H + 4, -k), (-k, H + 4, k)))]; b.beam((7, H + 172, -4), (7, H + 126, -4), 4, skin='iron', ends=(1, 0)); b.beam((-6, H + 156, -4), (20, H + 154, -4), 3.4, skin='iron'); b.frame()
    # the nave, its roof open over the far end
    W, z1, z0, h, G = 100, -8, -330, 146, 112; Lz = z1 - z0; [b.wall(*(((W, z1), (W, z0)) if s > 0 else ((-W, z0), (-W, z1))), -10, h, BO) for s in (-1, 1)]; b.wall((W, z0), (-W, z0), -10, h, BO, gable=G); b.wall((-W, z1), (W, z1), -10, h, BO, gable=G)
    for s in (-1, 1): [lancet_(b, (s * (W + .8), 46, z), 26, 74, s * 90, l) for z, l in ((-70, 0), (-160, .55), (-250, 0))]; [b.beam((s * (W + 8), 112, z), (s * (W + 17), -10, z), 24, 24, (1, 0, 0), S, end=SL, taper=1.3, solid='wall_nograb') for z in (-28, -115, -205, -318)]
    lancet_(b, (0, 70, z0 - .8), 50, 96, 180); X = W + 20; T = h + G + 16; y = h - 14; e = z0 + 118; SK = ('shingles', dict(pal='lead', row=19., wide=14., gone=.05, ragged=1.8, uneven=.34)); b.roof((0, T, e), (0, T, z1 + 4), (-X, y, e + 26), (-X, y, z1 + 4), SK, 8, 6, 5); b.roof((0, T, z1 + 4), (0, T, e), (X, y, z1 + 4), (X, y, e - 40), SK, 8, 6, 5); b.beam((0, T - 10, e + 20), (0, T - 14, z0 + 4), 9, 11, (0, 1, 0), pal='tar', bend=5)
    for z, l, r in ((e - 8, 1, .5), (e - 36, .6, 1), (e - 64, 1, .3), (e - 92, .35, 1)): [b.beam((0, T - 12, z), vec(0, T - 12, z) + f * vec(s * (W + 6), h - T + 14, 0), 8, 8, (0, 0, 1), pal='tar', ends=(0, 1)) for s, f in ((-1, l), (1, r))]
    [b.card((s * (W + 1.5), hh, z), 62, hh + 8, s * 90, 'ivy', wear=0) for s, z, hh in ((1, -290, 130), (-1, -72, 120), (-1, -300, 138))]; weeds(b, [(w + 20, 0, 130), (W + 24, 0, -20), (W + 24, 0, -340), (-W - 24, 0, -340), (-W - 24, 0, -20), (-w - 20, 0, 130)], 70, 1.2); return b
def wall_(): return curtain(520, 2)
def breach_(): return breach(560)
def round_(): return roundtower(70, 290, 1, 'cone')
def hoard_(): return roundtower(70, 280, 2, 'hoard')
def flat_(): return roundtower(72, 290, 4)
def square_(): return squaretower()
