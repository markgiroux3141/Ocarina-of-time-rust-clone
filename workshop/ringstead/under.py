"""What's under the church of Ringstead: a vault that a grave fell into, a gallery of the old dead, the bones of everybody else, the foot of the well,
and the crypt of the kings. North to south, going down. As with any inside it's a place of its own; x east, z south, 0 the floor one falls on to."""
import json, os, subprocess, sys
from within import *
from stone import SL
from worn import noise, cells, ramp, sm, mix, hexc, tint, hsh, SKIN, skin
HERE = os.path.dirname(os.path.abspath(__file__))
LOW, DEEP = -72., -108.          # the gallery's floor and the bone room's; the crypt's
GAL = (300., 840.); BONES = (940., 1320.); HALF = 190.; WELL = (440., 1130.); CRYPT = (0., 1750.); ROUND = 300.
RW = 109.; RC = 289.8          # from their middles to their flat sides
GATE = (0., LOW, 1331.); STAIR = (-650., LOW + 144, 1130.); WIDE = 88.; TALL = 92.          # and any way through
DIM = dict(pal='field', tone=.44)
# ---------------------------------------------------------------- what it's made of
def front(u): s = 2 * u - 1; return np.pi * s * (.5 + .5 * s * s)          # round a head from its back to its back; the face, in the middle, has twice the paint
SOCK, NOSE = (.41, .505, .235, .088), (.0, .625, .085, .050)          # where they are: how far round, how far down, half as wide and half as high
def hollow(o, a, v, soft=1.): d = np.hypot((np.abs(a) - o[0]) / o[2], (v - o[1] - .10 * (np.abs(a) - o[0]) * (o[0] > 0)) / o[3]); return sm(1.12 * soft, .62, d)
@skin
def head(q, k=1., **_):
    """a skull's bone, all round it, with the dark of its eyes and nose and the gaps between its teeth. The shape's in skull1"""
    c, h = SKIN['bone'](q, **OLDBONE[1]); a, v = front(q.U / q.W), q.V / q.H; hole = np.maximum(hollow(SOCK, a, v), hollow(NOSE, a, v)); teeth = sm(.70, .72, v) * sm(.80, .785, v) * sm(.62, .54, np.abs(a)); gap = sm(.80, .97, np.abs(np.cos(a * 19))); line = sm(.012, .004, np.abs(v - .712)) * sm(.62, .5, np.abs(a)); side = sm(.30, .1, np.hypot((np.abs(a) - 1.15) / 1., (v - .55) / .5)); under = sm(.80, .90, v)
    c = c * (1.06 + .14 * teeth * (1 - gap) - .22 * side)[..., None]; dark = np.clip(.93 * hole + .62 * teeth * gap + .30 * line + .6 * under, 0, .95); return mix(c, hexc('#120d08') + 0 * c, dark), h * .4
@skin
def notes(q, **_):
    """her stone: seven signs cut in it, and gilt that has mostly gone. An arrow for each button that has one, a ring for the one that hasn't"""
    c, h = SKIN['slabs'](q, pal='keep'); c = c * 1.12; W, H = q.W, q.H; n = 7; ways = ('l', 'r', 'd', 'l', 'r', 'd', 'a'); s = W / 9.4; m = 0 * q.U
    for i, w in enumerate(ways):
        x = (q.U - W * (.14 + .12 * i)) / s; low = dict(l=.44, r=.52, d=.62, a=.72)[w]; y = (q.V - H * low) / s
        if w == 'a': k = sm(.10, .02, np.abs(np.hypot(x, y) - .27))
        else:
            X, Y = dict(l=(-x, y), r=(x, y), d=(y, x))[w]; tip = (X < .40) & (X > -.02) & (np.abs(Y) < (.40 - X) * .82); k = np.where(tip | ((X <= 0) & (X > -.38) & (np.abs(Y) < .11)), 1., 0.)
        m = np.maximum(m, k)
    b = np.minimum(np.minimum(q.U, W - q.U), np.minimum(q.V, H - q.V)); line = sm(1.6, .8, np.abs(b - 2.2)); for_ = sm(.7, .2, np.abs(q.V - H * .82)) * (b > 4); m = np.maximum(m, np.maximum(line, for_) * .8); gold = sm(-.7, .5, q.n(5, 2, 951)); g = mix(hexc('#1c1914') + 0 * c, hexc('#a8863c') * (.8 + .25 * q.n(3, 2, 952))[..., None], .25 + .7 * gold); return mix(c, g, m), h - 3 * m
@skin
def sealed(q, **_):
    """lead run into the gap round a door, and the king's seal in the middle of it"""
    c, h = SKIN['slabs'](q, pal='keep'); W, H = q.W, q.H; x, y = q.U - W / 2, q.V - H * .46; r = np.hypot(x, y); mid = sm(1.6, .4, np.abs(x)); c = c * (1 - .85 * mid)[..., None]; R = 21.; wax = sm(R + 1.2, R - .6, r + 1.2 * q.n(8, 2, 961)); crown = ((np.abs(x) < 10) & (y > 2) & (y < 7)) | ((y <= 2) & (y > -9 + 7 * np.abs(np.abs((x + 10) % 6.667 - 3.333) / 3.333)) & (np.abs(x) < 10)); red = hexc('#5a1812') * (1 + .10 * q.n(4, 2, 962) - .4 * crown + .35 * sm(2.2, .3, np.abs(r - R + 4)))[..., None]; tape = np.maximum(sm(7.4, 6.4, np.abs(y - x * .30)), sm(7.4, 6.4, np.abs(y + x * .30))) * (np.abs(x) < W); c = mix(c, hexc('#6c6450') * (.85 + .10 * q.n(3, 2, 963))[..., None], tape * .9); return mix(c, red, wax), h + 2.4 * wax + 1. * tape
# ---------------------------------------------------------------- how it's built
def cap(b, a, c, y, spring, rise, skin='coursed', n=10, **k):
    """what closes the round top of a way over a square hole: from y up, over where the arch begins (spring). a to c from left to right, as one looks at it"""
    L = float(np.hypot(c[0] - a[0], c[1] - a[1])); T = spring + rise; t = np.pi * np.arange(n + 1) / n; q = [(L / 2 - L / 2 * np.cos(x), rise - rise * np.sin(x)) for x in t]; q += [(L, T - y), (0, T - y)] if spring > y + .1 else []; return b.flat((a[0], T, a[1]), (c[0] - a[0], 0, c[1] - a[1]), (0, y - T, 0), skin, [q], solid='wall_nograb', **k)
def corners(b, a, c, top, rise, skin='coursed', n=8):
    """the wall left over on either side of a round top in a square hole; a and c its left and right side"""
    L = float(np.hypot(c[0] - a[0], c[2] - a[2])); t = np.pi / 2 * np.arange(n + 1) / n; q = [(L / 2 - L / 2 * np.cos(x), rise - rise * np.sin(x)) for x in t]; return b.flat((a[0], top, a[2]), (c[0] - a[0], 0, c[2] - a[2]), (0, -rise, 0), skin, [q + [(0, 0)], [(L, 0)] + [(L - x, y) for x, y in q[::-1]]], solid='wall_nograb', **DIM)
def vault(b, x0, x1, z0, z1, y0, y1, rise, skin='slabs', n=10, m=1, **k):
    """round, along z, seen from below. Its sides stand at y0 where it begins and at y1 where it ends"""
    b.add(Chart(lambda u, v: np.stack([x0 + (x1 - x0) * (1 - np.cos(np.pi * u)) / 2, y1 + (y0 - y1) * v + rise * np.sin(np.pi * u), z1 + (z0 - z1) * v], -1), (np.pi * ((x1 - x0) / 2 + rise) / 2, abs(z1 - z0)), skin, np.linspace(0, 1, n + 1), np.linspace(0, 1, m + 1), solid='wall_nograb', seed=b.r.uniform(0, 999), pal='field', **k)); return b
def rib(b, x0, x1, z, y, rise, w=12., d=9., n=10, feet=True):
    """an arch of cut stone that carries the roof, and what it stands on"""
    c, us, s, L = (x0 + x1) / 2, np.linspace(0, 1, n + 1), b.r.uniform(0, 999), np.pi * ((x1 - x0) / 2 + rise) / 2; R = (x1 - x0) / 2; at = lambda u, r, zz: np.stack([c - (R - r) * np.cos(np.pi * u), y + (rise - r) * np.sin(np.pi * u), zz], -1); g = lambda f, D: b.add(Chart(f, (L, D), SL[0], us, (0, 1), seed=s, **SL[1]))
    g(lambda u, v: at(u, 0 * u + d, z + w / 2 - w * v), w); g(lambda u, v: at(u, d * v, 0 * u + z - w / 2), d); g(lambda u, v: at(1 - u, d * v, 0 * u + z + w / 2), d)
    for x, e in ((x0, 1), (x1, -1)) if feet else (): b.beam((x + e * d / 2, y + 1, z), (x + e * d / 2, y - 15, z), w + 6, d + 4, (1, 0, 0), SL, end=SL, taper=.8)
def floor(b, x0, x1, z0, z1, y, skin='slabfloor', solid='stone', **k): return b.flat((x0, y, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), skin, solid=solid, **{**(dict(pal='field') if skin == 'slabfloor' else {}), **k})
def passage(b, x0, x1, z0, z1, y0, y1, steps=0, ends=(1, 1), rise=26.):
    """a way along z, from y0 at z0 to y1 at z1. ends: whether its round top is closed over the holes it joins"""
    q = dict(solid='wall_nograb', **DIM); up = TALL + (16 if steps else 0); f = lambda z: np.interp(z, [z0, z1], [y0, y1])
    if steps:
        zs = np.linspace(z0 + 36, z1 - 36, steps); Y = np.linspace(y0, y1, steps + 1); E = [z0, *zs, z1]
        for i in range(steps + 1):
            floor(b, x0, x1, E[i], E[i + 1], Y[i])
            if i: a, c = Y[i - 1], Y[i]; b.wall(*(((x1, E[i]), (x0, E[i])) if a < c else ((x0, E[i]), (x1, E[i]))), min(a, c), max(a, c), 'slabs', pal='field', solid='stone')
    else: floor(b, x0, x1, z0, z1, y0)
    low = min(y0, y1) - 1
    for x, za, zc in ((x1, z0, z1), (x0, z1, z0)): b.four((x, f(za) + up, za), (x, f(zc) + up, zc), (x, low, zc), (x, low, za), 'coursed', **q)
    vault(b, x0, x1, z0, z1, y0 + up, y1 + up, rise)
    if ends[0]: cap(b, (x0, z0), (x1, z0), y0 + TALL, y0 + up, rise, **DIM)
    if ends[1]: cap(b, (x1, z1), (x0, z1), y1 + TALL, y1 + up, rise, **DIM)
    return b
def frame_at(b, x, y, z, turn, w=WIDE, h=TALL): b.frame((x, y, z), turn); framed(b, w, h, thick=11, out=7, skin=SL); return b.frame()
OLDBONE = ('bone', dict(pal=('#241b10', '#5e4f36', '#97835f', '#c6b48c', '#e4d9ba')))
class within_:
    """for a while everything is about a spot of the frame there is"""
    def __init__(s, b, at, turn=0.): s.b, s.at, s.turn = b, at, turn
    def __enter__(s): b = s.b; s.M, s.o = b.M, b.at; b.at = b.w(s.at); b.M = b.M @ yaw(s.turn); return b
    def __exit__(s, *a): s.b.M, s.b.at = s.M, s.o
def skull1(b, x, y, z, turn, k=1.):
    """one head without its jaw, looking to +z before it's turned: one skin, as far from its middle everywhere as the bones there are"""
    C = vec(0, 7.0, 0); lumps = [((0, 8.0, -1.4), (5.3, 5.5, 6.7)), ((0, 9.2, 1.0), (4.6, 4.2, 5.0)), ((0, 3.9, 3.1), (2.9, 3.9, 3.4)), ((3.1, 5.3, 2.9), (2.0, 1.35, 2.3)), ((-3.1, 5.3, 2.9), (2.0, 1.35, 2.3)), ((2.0, 8.5, 4.3), (2.3, 1.0, 1.5)), ((-2.0, 8.5, 4.3), (2.3, 1.0, 1.5))]
    def f(u, v):
        a, t = front(u), np.pi * np.clip(v, 1e-3, 1 - 1e-3); d = np.stack([np.sin(a) * np.sin(t), np.cos(t), np.cos(a) * np.sin(t)], -1); R = []
        for c, e in lumps: D, o = d / vec(*e), (C - vec(*c)) / vec(*e); A, B, G = (D * D).sum(-1), (D * o).sum(-1), (o * o).sum() - 1; q = B * B - A * G; R.append(np.where(q > 0, (-B + np.sqrt(np.maximum(q, 0))) / A, .2))
        R = np.array(R); w = 5.; r = np.log(np.exp(w * R).sum(0)) / w; r = r - 2.5 * hollow(SOCK, a, v) - 1.3 * hollow(NOSE, a, v); r = np.minimum(r, 6.9 / np.maximum(-d[..., 1], 1e-3)); return (C + d * r[..., None]) * k
    s_ = np.linspace(-1, 1, 23); us = np.sort((np.sign(s_) * np.abs(s_) ** 1.15 + 1) / 2)
    with within_(b, (x, y, z), turn): b.add(Chart(f, (34 * k, 16 * k), 'head', us, np.linspace(0, 1, 16), seed=b.r.uniform(0, 999), dens=7.))
    return b
def shank(b, p, q, r=1.5): p, q = vec(*p), vec(*q); d = unit(q - p); b.tube([p, p + d * r * 1.6, p + d * r * 4, q - d * r * 4, q - d * r * 1.6, q], [r * .8, r * 1.7, r * .9, r * .9, r * 1.7, r * .8], OLDBONE, 6, up=(0, 1, 0) if abs(d[1]) < .9 else (0, 0, 1), caps=(1, 1), cap=OLDBONE, dens=1.2); return b
def litter(b, x, z, y, n=5, r=26., seed=1):
    g = np.random.default_rng(seed)
    for i in range(n): a = g.uniform(0, 6.28); p = vec(x + g.uniform(-r, r), y + 1.8 + .9 * (i % 3), z + g.uniform(-r, r)); shank(b, p, p + vec(np.cos(a), g.uniform(0, .06), np.sin(a)) * g.uniform(12, 20), g.uniform(1.1, 1.6))
    return b
def remains(b, x, y, z, turn, seed=1, bare=False):
    """somebody who's staying where they are. Their length lies along x before it's turned"""
    with within_(b, (x, y, z), turn):
        if bare:
            g = np.random.default_rng(seed); skull1(b, -36, 0, 0, g.uniform(40, 120), .95); [shank(b, (-22 + 6 * i, 1.6, -7), (-20 + 6 * i, 2.6, 7), .8) for i in range(4)]; [shank(b, p, q, r) for p, q, r in (((-24, 1.8, 10.5), (-2, 1.8, 12), 1.1), ((-24, 1.8, -10.5), (-4, 1.8, -12), 1.1), ((4, 2.4, 4), (24, 2.4, 5), 1.6), ((4, 2.4, -4), (24, 2.4, -5), 1.6), ((28, 2, 5), (43, 2, 4), 1.2), ((28, 2, -5), (43, 2, -7), 1.2))]
        else:
            k = .90 + .02 * (seed % 4); b.patch(lambda u, v: np.stack([(u - .5) * 88 * k, np.clip((12 + 3 * np.sin(u * 5 + .6) + 5 * np.exp(-((u - .1) / .06) ** 2) + 3 * np.exp(-((u - .95) / .04) ** 2)) * k * (1 - np.abs(2 * v - 1) ** 4) * (1 - np.abs(2 * u - 1) ** 14), .6, 99), (v - .5) * 27 * k], -1), (86 * k, 34 * k), ('drabcloth', dict(col=('#6e6656', '#675c4c', '#746c60')[seed % 3])), 14, 8); [b.tube([(e * 22 * k, .5, -12.8 * k), (e * 22 * k, 15.5 * k, -4 * k), (e * 22 * k, 15.5 * k, 4 * k), (e * 22 * k, .5, 12.8 * k)], .9, 'rope', 5, up=(1, 0, 0)) for e in (-1, 0, 1)]
    return b
def stub(b, x, y, z, k=1.):
    """a candle that somebody has lit on the floor, in what the last one left"""
    b.turned([(1.8 * k, y + 1.6), (3.4 * k, y + 1.2), (5.4 * k, y + .3)], 'bone', 9, (x, z)); candle(b, x, y + 1.2, z, k); return b
def tomb(b, x, z, turn, y, L=100., W=50., H=36., lid=0., who=None):
    """a chest of stone with a slab on it. lid: how far that has been pushed round"""
    K = ('slabs', dict(pal='keep'))
    with within_(b, (x, y, z), turn):
        b.beam((0, H - 7, 0), (0, 0, 0), W - 8, L - 8, (0, 0, 1), K, end=K, solid='stone', ends=(0, 0)); [b.beam((s * (W / 2 - 3.4), 5, -L / 2 + 1), (s * (W / 2 - 3.4), 5, L / 2 - 1), 6, 7, (0, 1, 0), K, end=K) for s in (-1, 1)]; [b.beam((-W / 2 + 6.6, 5, s * (L / 2 - 4)), (W / 2 - 6.6, 5, s * (L / 2 - 4)), 6, 7, (0, 1, 0), K, ends=(0, 0)) for s in (-1, 1)]
        [b.beam((s * (W / 2 - 3.2), H - 7.6, i * L * .30), (s * (W / 2 - 3.2), 8.6, i * L * .30), 6, 3, (1, 0, 0), K) for s in (-1, 1) for i in (-1, 0, 1)]
        with within_(b, (0, 0, 0), lid): b.beam((0, H, 0), (0, H - 7, 0), W, L, (0, 0, 1), K, end=K, solid='stone')
        if who is not None: skull1(b, 0, H + 1.8, -L / 2 + 17, who); shank(b, (-10, H + 1.8, -L / 2 + 28), (11, H + 1.8, -L / 2 + 22), 1.3); shank(b, (-9, H + 4.2, -L / 2 + 21), (10, H + 4.2, -L / 2 + 29), 1.3)
    return b
QUEEN = 16. + 38.          # how high her lid is
def queen(b, x, z, y):
    """the old queen, in stone, on her own tomb: her hands apart, as if something had been taken out of them"""
    K = ('slabs', dict(pal='keep'))
    for r, h0, h1 in ((116, 0, 8), (94, 8, 16)): b.lathe([(r, y + h1), (r, y + h0)], K, 12, (x, z), solid='stone'); b.disc((x, y + h1, z), (0, 1, 0), r, 'slabfloor', sides=12, solid='stone', pal='keep')
    tomb(b, x, z, 0, y + 16, 116., 60., 38.); b.frame((x, y + QUEEN, z), 0)
    b.patch(lambda u, v: np.stack([(u - .5) * (24 + 8 * v), np.clip((9 + 1.2 * np.sin(v * 4) + 1.0 * np.sin(u * 28) * v) * (1 - np.abs(2 * u - 1) ** 4), 0, 99) * (1 - (np.abs(2 * v - 1)) ** 18) + .3, -26 + 76 * v], -1), (40, 78), K, 14, 14)
    oval(b, [(0, 6, -46), (0, 7.4, -43), (0, 8, -37), (0, 6.4, -31), (0, 5, -25)], [2.6, 5.6, 6.6, 5.2, 4.4], K, 10, up=(0, 1, 0), caps=(1, 0), cap=K); b.beam((-13, 3.6, -40), (13, 3.6, -40), 20, 6.6, (0, 1, 0), K, end=K); oval(b, [(0, 13.6, -34.6), (0, 14.6, -37.0), (0, 13.6, -39.4)], [.8, 1.3, .7], K, 6, up=(1, 0, 0), caps=(1, 1), cap=K); [oval(b, [(s * 2.4 - 1.6, 13.4, -41), (s * 2.4 + 1.6, 13.4, -41)], [(.6, .6), (.6, .6)], K, 5, up=(0, 1, 0), caps=(1, 1), cap=K) for s in (-1, 1)]
    for i in range(7): t = np.radians(-90 + 30 * i); b.beam((np.sin(t) * 6.0, 8 + np.cos(t) * 6.0, -43.4), (np.sin(t) * 9.6, 8 + np.cos(t) * 9.6, -47), 3.2, 1.8, (0, 0, 1), K, end=K)
    for s in (-1, 1): oval(b, [(s * 12.6, 6, -23), (s * 15, 6.5, -8), (s * 10.6, 11, 2), (s * 6, 12.6, 5.4)], [3.4, 3.0, 2.4, 1.6], K, 8, up=(0, 1, 0), caps=(1, 1), cap=K)
    b.frame(); Z = z - 116 / 2 + 1.2; b.beam((x, y + 45, Z - 1.4), (x, y + 18, Z - 1.4), 54, 3.4, (0, 0, 1), K, end=K); b.wall((x + 25.5, Z - 3.4), (x - 25.5, Z - 3.4), y + 19, y + 44, 'notes', solid=None, dens=2.4); return b
RISERS = dict(riser_1=(-1, 1, 18.), riser_2=(1, 2, 18.), riser_3=(-1, 3, 18.))          # (which side, which niche, how high): they get up
NICHE = [GAL[0] + 80 + 126 * i for i in range(4)]
def grave(b):
    """the vault the grave fell into"""
    q = dict(solid='wall_nograb', **DIM); W, H = 100., 160.; w0 = 44.; BO_ = dict(pal='field', solid='wall_nograb'); b.wall((-W, -W), (W, -W), 0, H, 'boulders', **BO_); b.wall((W, -W), (W, W), 0, H, 'coursed', **q); b.wall((-W, W), (-W, -W), 0, H, 'coursed', **q); b.wall((W, W), (-W, W), 0, H, 'coursed', ((W - w0, 0, WIDE, TALL),), **q); floor(b, -W, W, -W, W, 0, 'earth', 'ground'); frame_at(b, 0, 0, W, 180)
    hx, z0, z1 = 24., -36., 38.; b.flat((-W, H, W), (2 * W, 0, 0), (0, 0, -2 * W), 'slabs', [[(0, 0), (W - hx, 0), (W - hx, 2 * W), (0, 2 * W)], [(W + hx, 0), (2 * W, 0), (2 * W, 2 * W), (W + hx, 2 * W)], [(W - hx, 0), (W + hx, 0), (W + hx, W - z1), (W - hx, W - z1)], [(W - hx, W - z0), (W + hx, W - z0), (W + hx, 2 * W), (W - hx, 2 * W)]], solid='wall_nograb', pal='field')
    T = H + 134; [b.wall(a, c, H, T, 'earth', solid='wall_nograb') for a, c in (((-hx, z0), (hx, z0)), ((hx, z0), (hx, z1)), ((hx, z1), (-hx, z1)), ((-hx, z1), (-hx, z0)))]; b.flat((-hx, T, z1), (2 * hx, 0, 0), (0, 0, z0 - z1), 'overcast', wear=0, solid='wall_nograb'); [b.lamp((0, y, 0), (.62, .68, .72), r, p, False) for y, r, p in ((T - 24, 150, 1.4), (H + 10, 190, 1.5), (70, 130, .8))]
    [b.beam((x, H - 7, -W), (x, H - 7, W), 14, 14, (0, 1, 0), SL, ends=(0, 0)) for x in (-62, 62)]; b.beam((-60, H - 6, -52), (-24, H - 26, -46), 14, 12, (0, 1, 0), SL, end=SL)          # one that broke
    b.turned([(.1, 30), (16, 28), (34, 19), (52, 7), (66, -2)], 'earth', 15, (4, 34), rough=lambda P: 3.2 * noise(P, 18, 2, 7) * (P[..., 1] > 3), solid='ground')
    for x, z, w, t in ((-46, 66, 40, 20), (66, 30, 30, -30), (-58, 14, 26, 60)): b.frame((x, 0, z), t); b.beam((0, 5, -w / 2), (0, 7, w / 2), 24, 9, (0, 1, .3), SL, end=SL, solid='stone'); b.frame()          # and what was the roof
    # the sexton's ladder. He'd let it down before he saw where to
    [b.beam((s * 15, T, z0 + 4), (s * 15, -1, z0 + 4), 5, pal='grey') for s in (-1, 1)]; [b.beam((-17, y, z0 + 4), (17, y + (1.4 if i % 3 else -1), z0 + 4), 3.6, pal='grey') for i, y in enumerate(np.arange(11, T - 6, 15.))]; b.flat((-14, T, z0 + 6.6), (28, 0, 0), (0, -T, 0), 'black', draw=False, solid='ladder')
    b.beam((62, 74, -92), (74, 0, -74), 3, pal='grey'); b.beam((72.4, 13, -76.5), (75, -1, -73), 14, 2.4, (1, 0, .4), 'iron', end='iron'); litter(b, -66, -56, 0, 4, 18, 4); skull1(b, -76, 0, -74, 30); return b
def gallery(b):
    """those who could afford a shelf"""
    q = dict(solid='wall_nograb', **DIM); z0, z1 = GAL; G, h1, h, R, N, D = 90., 62., 128., 48., 86., 38.; H_ = ((G - 44, 0, WIDE, TALL),)
    for a, c, z in (((-G, z0), (G, z0), z0), ((G, z1), (-G, z1), z1)): b.wall(a, c, LOW, LOW + h, 'coursed', H_, **q); cap(b, a, c, LOW + h, LOW + h, R, **DIM)
    frame_at(b, 0, LOW, z0, 0); frame_at(b, 0, LOW, z1, 180); floor(b, -G, G, z0, z1, LOW); vault(b, -G, G, z0, z1, LOW + h, LOW + h, R, m=2); [rib(b, -G, G, z, LOW + h, R) for z in (z0 + 17, z0 + 143, z0 + 269, z0 + 395, z0 + 521)]
    for s in (-1, 1):
        a, c = ((G, z0), (G, z1)) if s > 0 else ((-G, z1), (-G, z0)); al = lambda z: (z - N / 2 - z0) if s > 0 else (z1 - z - N / 2); [b.wall(a, c, LOW + lo, LOW + hi, 'coursed', [(al(z), up, N, tall) for z in NICHE], **q) for lo, hi, up, tall in ((0, h1, 18, 36), (h1, h, 14, 40))]
        for i, z in enumerate(NICHE):
            for y, tall in ((18., 36), (h1 + 14, 40)):
                Y = LOW + y; X = s * (G + D); x0, x1 = min(s * G, X), max(s * G, X); k = dict(solid='wall_nograb', pal='field', tone=.36); b.flat((x0, Y, z - N / 2), (D, 0, 0), (0, 0, N), 'slabs', pal='field', solid='stone'); b.flat((x0, Y + tall, z + N / 2), (D, 0, 0), (0, 0, -N), 'slabs', pal='field', solid='wall_nograb'); b.wall(*(((X, z - N / 2), (X, z + N / 2)) if s > 0 else ((X, z + N / 2), (X, z - N / 2))), Y, Y + tall, 'coursed', **k); b.wall((x0, z - N / 2), (x1, z - N / 2), Y, Y + tall, 'coursed', **k); b.wall((x1, z + N / 2), (x0, z + N / 2), Y, Y + tall, 'coursed', **k); b.beam((s * (G - 1), Y - 3.2, z - N / 2 - 4), (s * (G - 1), Y - 3.2, z + N / 2 + 4), 8, 6, (0, 1, 0), SL, end=SL)
                j = i * 4 + (s > 0) * 2 + (y > 20)
                if (s, i, y) not in RISERS.values() and j % 5 != 3: remains(b, s * (G + 20), Y, z, 90 * s, 4200 + j, j % 3 == 1)
    [stub(b, x, LOW, z, 1.1) for x, z in ((74, 352), (-76, 486), (77, 628), (-76, 784))]; litter(b, 52, 560, LOW, 4, 14, 5); litter(b, -56, 710, LOW, 5, 16, 6); skull1(b, 64, LOW, 590, 250); skull1(b, -72, LOW, 688, 60); return b
def kept(b, at, turn, W, D, tall, rise, how, seed):
    """a recess in a wall, round at the top, and who's in it: thigh bones stacked with their ends outwards, and on them the heads. It looks to +z
    before it's turned. how: (rows of bones, heads in each row from below, whether somebody left a light)"""
    g = np.random.default_rng(seed); w = W / 2; k = dict(solid='wall_nograb', pal='field', tone=.40); up, heads, lit = how
    with within_(b, at, turn):
        b.flat((-w, 0, -D), (W, 0, 0), (0, 0, D), 'slabs', pal='field', solid='wall_nograb'); vault(b, -w, w, -D, 0, tall, tall, rise); b.wall((-w, -D), (w, -D), 0, tall + rise, 'coursed', **k); b.wall((w, -D), (w, 0), 0, tall, 'coursed', **k); b.wall((-w, 0), (-w, -D), 0, tall, 'coursed', **k)
        b.beam((-w - 7, -3.4, 1), (w + 7, -3.4, 1), 9, 7, (0, 1, 0), SL, end=SL); rib(b, -w - 1.5, w + 1.5, .4, tall, rise + 1.5, w=6., d=5., feet=False); [b.beam((e * (w - 1), 0, .4), (e * (w - 1), tall, .4), 6, 5, (0, 0, 1), SL) for e in (-1, 1)]
        t, r_ = 5.0, 1.75
        for j in range(up):
            n = int((W - 7) / (t * 1.16)); x0 = -(n - 1) / 2 * t * 1.16 + (j % 2 - .5) * t * .5
            for i in range(n):
                if g.random() < .06: continue
                x = x0 + i * t * 1.16 + g.uniform(-.4, .4); y = 2.6 + j * t * .92; e = -4.6 + g.uniform(-1.4, 1.2); shank(b, (x + g.uniform(-.5, .5), y, e - 15), (x, y + g.uniform(-.2, .3), e), r_ * g.uniform(.86, 1.08))
        y = up * t * .92 + .7
        for j, n in enumerate(heads):
            for i in range(n):
                q = g.uniform(.93, 1.09); skull1(b, (i - (n - 1) / 2) * 12.4 + g.uniform(-.7, .7), y + j * 8.7 + g.uniform(-.2, .3), -10.5 - 2.6 * j + g.uniform(-1, .8), g.normal(0, 11), q)
        if lit: stub(b, lit * (w - 8), 0, -5.5, 1.1)
    return b
def bones(b):
    """and everybody else. When the churchyard was full they were taken up again, washed, and put here"""
    q = dict(solid='wall_nograb', **DIM); (z0, z1), S, H, base, K = BONES, HALF, 168., 104., 'coursed'; m, P = (z0 + z1) / 2, 84.; hole = lambda c: ((c - WIDE / 2, 0, WIDE, TALL),)
    # a recess on either side of each way in. Not all of them are full: the last ones came when nobody was left to stack them
    NW, ND, NT, NR, SILL = 84., 27., 36., 24., 24.; HOW = iter((((3, (6, 5, 3), 0), (3, (6, 5), 1)), ((3, (6, 5, 4), -1), (4, (6, 4), 0)), ((3, (6, 5), -1), (2, (5,), 0)), ((4, (6, 5), 0), (3, (6, 5, 3), 1)))); Q = {**q, 'solid': 'wall_nograb'}
    for a, c, o in (((-S, z0), (S, z0), S), ((S, z0), (S, z1), WELL[1] - z0), ((S, z1), (-S, z1), S), ((-S, z1), (-S, z0), z1 - STAIR[2])):
        d = unit(vec(c[0] - a[0], 0, c[1] - a[1])); n = vec(-d[2], 0, d[0]); L = float(np.hypot(c[0] - a[0], c[1] - a[1])); at = [(o - WIDE / 2 - 11) / 2, (o + WIDE / 2 + 11 + L) / 2]
        b.wall(a, c, LOW, LOW + base, K, ((at[0] - NW / 2, SILL, NW, NT + NR), *hole(o), (at[1] - NW / 2, SILL, NW, NT + NR)), **Q); b.wall(a, c, LOW + base, LOW + H, 'coursed', **q); b.beam(vec(a[0], LOW + base, a[1]) + n * 5, vec(c[0], LOW + base, c[1]) + n * 5, 10, 8, (0, 1, 0), SL, ends=(0, 0))
        for u, how in zip(at, next(HOW)):
            p = vec(a[0], LOW + SILL, a[1]) + d * u; l, e = p - d * NW / 2, p + d * NW / 2; corners(b, l, e, LOW + SILL + NT + NR, NR); kept(b, tuple(p), float(np.degrees(np.arctan2(n[0], n[2]))), NW, ND, NT, NR, how, int(u) + int(a[0] + 2 * a[1]))
    [frame_at(b, *p, t) for p, t in (((0, LOW, z0), 0), ((0, LOW, z1), 180), ((S, LOW, WELL[1]), -90), ((-S, LOW, STAIR[2]), 90))]; floor(b, -S, S, z0, z1, LOW); b.flat((-S, LOW + H, z1), (2 * S, 0, 0), (0, 0, z0 - z1), 'slabs', pal='field', solid='wall_nograb')
    for x in (-P, P):
        for z in (m - P, m + P): b.turned([(20, LOW + H - 18), (29, LOW + H - 20), (29, LOW + H - 28), (18, LOW + H - 42), (18, LOW + 22), (25, LOW + 14), (25, LOW)], K, 12, (x, z), **q)
    [b.beam((-S, LOW + H - 9, m + t), (S, LOW + H - 9, m + t), 20, 18, (0, 1, 0), SL, ends=(0, 0)) for t in (-P, P)]; [b.beam((t, LOW + H - 8.6, z0), (t, LOW + H - 8.6, z1), 19, 17, (0, 1, 0), SL, ends=(0, 0)) for t in (-P, P)]
    for i, (x, z, n) in enumerate(((-144, 986, 5), (144, 986, 4), (-144, 1274, 5), (150, 1276, 3))):
        g = np.random.default_rng(i + 60); b.turned([(.1, LOW + 20), (14, LOW + 18), (34, LOW + 7), (44, LOW - 1)], OLDBONE, 11, (x, z), solid='stone', rough=lambda P_: 2.4 * noise(P_, 7, 2, 3) * (P_[..., 1] > LOW + 1)); [(lambda a, r: skull1(b, x + r * np.cos(a), LOW + np.interp(r, [0, 14, 34, 44], [19, 17, 6, -1]), z + r * np.sin(a), g.uniform(0, 360), g.uniform(.95, 1.15)))(6.28 * k / n + i, g.uniform(6, 30)) for k in range(n)]; [(lambda a, r, t: shank(b, vec(x + r * np.cos(a), LOW + np.interp(r, [0, 14, 34, 44], [23, 21, 10, 2]), z + r * np.sin(a)), vec(x + r * np.cos(a + .5), LOW + np.interp(r, [0, 14, 34, 44], [23, 21, 10, 2]) + 1, z + r * np.sin(a + .5)), 1.5))(6.28 * k / 6 + i * .7, g.uniform(20, 38), 0) for k in range(6)]
    [stub(b, x, LOW, z, 1.2) for x, z in ((-P + 34, m - P), (P - 34, m + P), (-P + 34, m + P + 4), (P - 34, m - P - 4))]
    # over the gate: what its chain runs over, and beside it the weight
    y = LOW + 124; b.beam((-26, y, z1 - 13), (98, y, z1 - 13), 24, 24, (0, 1, 0), ('planks', dict(pal='tar', wide=12.)), end='timber', solid='wall_nograb'); [b.beam((x, y, z1 - 13), (x + 4, y, z1 - 13), 26, 26, (0, 1, 0), skin='iron', end='iron') for x in (-18, 34, 86)]; return b
def well(b):
    """where the town drinks. From below"""
    q = dict(solid='wall_nograb', **DIM); wx, wz = WELL; r = RW / np.cos(np.pi / 8); pt = lambda a: (wx + r * np.sin(np.radians(a)), wz + r * np.cos(np.radians(a))); top = LOW + 420; spring = LOW + 150; hole = 46.
    for i in range(8):
        a = 45. * i; p, c = pt(a + 22.5), pt(a - 22.5); L = float(np.hypot(c[0] - p[0], c[1] - p[1])); west = i == 6; b.wall(p, c, LOW, spring, 'coursed', ((L / 2 - WIDE / 2, 0, WIDE, TALL),) if west else (), **q)
    frame_at(b, wx - RW, LOW, wz, 90); b.disc((wx, LOW, wz), (0, 1, 0), lambda t: r, 'slabfloor', up=(np.sin(np.pi / 8), 0, np.cos(np.pi / 8)), sides=8, solid='stone', pal='field')
    b.tube([(wx, y, wz) for y in (top, spring + 46, spring + 40, spring + 24, spring)], [hole, hole, hole + 6, hole + 36, r], 'boulders', 8, turn=22.5, inward=True, solid='wall_nograb', pal='field'); b.disc((wx, top, wz), (0, -1, 0), hole + 1, 'overcast', sides=8, wear=0); [b.lamp((wx, y, wz), (.62, .68, .72), R, p, False) for y, R, p in ((top - 30, 150, 1.2), (spring + 60, 170, 1.5), (LOW + 90, 170, 1.3))]
    b.turned([(62, LOW + 7), (74, LOW + 8), (76, LOW)], 'boulders', 14, (wx, wz), rough=lambda P: 1.6 * noise(P, 12, 2, 3), pal='field', solid='stone'); b.disc((wx, LOW + 5, wz), (0, 1, 0), 64, 'murkwater', sides=14, solid='stone')          # a hand deep, and everybody drinks it
    b.tube([(wx + 10, top, wz - 6), (wx + 10, LOW + 98, wz - 6)], 1.3, 'rope', 5); b.beam((wx + 1, LOW + 96, wz - 6), (wx + 19, LOW + 96, wz - 6), 1.4, skin='iron'); [b.beam((wx + x, LOW + 96, wz - 6), (wx + x, LOW + 82, wz - 6), 1.4, skin='iron') for x in (1.4, 18.6)]; bucket(b, wx + 10, wz - 6, LOW + 66, 1.); skull1(b, wx - 40, LOW + 7, wz + 58, 20); shank(b, (wx - 24, LOW + 10, wz + 64), (wx - 4, LOW + 10, wz + 68), 1.5); return b
SPOTS = [(32., 200.), (90., 212.), (140., 200.), (-140., 200.), (-90., 212.), (-32., 200.)]          # the kings' tombs: which way from the queen's (0 south, 90 east) and how far
def crypt(b):
    q = dict(solid='wall_nograb', **DIM); cx, cz = CRYPT; r = RC / np.cos(np.pi / 12); pt = lambda a, R=None: (cx + (R or r) * np.sin(np.radians(a)), cz + (R or r) * np.cos(np.radians(a))); spring, rise = DEEP + 150, 130.
    for i in range(12):
        a = 30. * i; p, c = pt(a + 15), pt(a - 15); L = float(np.hypot(c[0] - p[0], c[1] - p[1])); b.wall(p, c, DEEP, spring, 'coursed', ((L / 2 - WIDE / 2, 0, WIDE, TALL),) if i == 6 else (), **{**q, 'pal': 'keep'}); x, z = pt(a + 15, r - 7); b.frame((x, 0, z), a + 15 + 180); b.beam((0, spring, 0), (0, DEEP, 0), 24, 18, (0, 0, 1), SL, end=SL, solid='wall_nograb'); b.beam((0, spring + 2, 3), (0, spring - 10, 3), 32, 28, (0, 0, 1), SL, end=SL); b.frame()
        t = np.linspace(0, np.pi / 2 - .07, 7); [b.beam((cx + (r * np.cos(u) - 5) * np.sin(np.radians(a + 15)), spring + rise * np.sin(u) - 2, cz + (r * np.cos(u) - 5) * np.cos(np.radians(a + 15))), (cx + (r * np.cos(w) - 5) * np.sin(np.radians(a + 15)), spring + rise * np.sin(w) - 2, cz + (r * np.cos(w) - 5) * np.cos(np.radians(a + 15))), 13, 11, (0, -1, 0), SL, ends=(0, 0)) for u, w in zip(t[:-1], t[1:])] if i % 2 else None
    t = np.linspace(np.pi / 2, 0, 8); b.tube([(cx, spring + rise * np.sin(u), cz) for u in t], [max(r * np.cos(u), .1) for u in t], 'slabs', 12, turn=15., inward=True, solid='wall_nograb', pal='keep'); b.disc((cx, spring + rise - 9, cz), (0, -1, 0), 34, 'slabs', sides=12, pal='keep'); b.turned([(34, spring + rise + 4), (34, spring + rise - 9)], 'slabs', 12, (cx, cz), pal='keep')
    b.disc((cx, DEEP, cz), (0, 1, 0), r, 'slabfloor', up=(np.sin(np.radians(15)), 0, np.cos(np.radians(15))), sides=12, solid='stone', pal='keep'); frame_at(b, cx, DEEP, cz - RC, 0); queen(b, cx, cz, DEEP)
    [tomb(b, *pt(a, R), a, DEEP, lid=l, who=w) for (a, R), l, w in zip(SPOTS, (0, 7, 0, -5, 0, 0), (170, None, 185, None, 176, None))]
    # the door at the far end
    z = cz + RC; b.wall((cx + 48, z - 3), (cx - 48, z - 3), DEEP, DEEP + 116, 'sealed', solid='wall_nograb', dens=1.6); b.frame((cx, DEEP, z), 180); framed(b, 96, 116, thick=15, out=11, skin=SL); [b.beam((-54, y, 6), (54, y, 6), 9, 5, (0, 1, 0), skin='iron', end='iron') for y in (26, 92)]; b.frame()
    for a in (60, 120, -60, -120): x, z = pt(a, RC - 3); b.frame((0, 0, 0)); banner(b, x, DEEP + 138, z, a + 180, 46, 104)
    for a, R, k in ((112, 86, 1.1), (150, 84, .9), (-152, 85, 1.), (0, 84, 1.1), (28, 86, .8), (-30, 85, .9)): x, z = pt(a, R); stub(b, x, DEEP + 16, z, k)
    [stub(b, *(lambda p: (p[0], DEEP, p[1]))(pt(a, RC - 26)), 1.3) for a in (60, 122, -60, -122)]; [b.lamp((cx + x, DEEP + 120, cz + z_), (.95, .66, .42), 330, .8, False) for x, z_ in ((120, 0), (-120, 0), (0, 150))]; return b
def catacombs():
    b = Build(4101); w = WIDE / 2; grave(b); passage(b, -w, w, 100, GAL[0], 0, LOW, 6); gallery(b); passage(b, -w, w, GAL[1], BONES[0], LOW, LOW); bones(b)
    b.frame((0, 0, 0), 90); passage(b, -WELL[1] - w, -WELL[1] + w, HALF, WELL[0] - RW, LOW, LOW); b.frame(); well(b); passage(b, -w, w, BONES[1], CRYPT[1] - RC, LOW, DEEP, 3); crypt(b)
    # up to the church
    b.frame((0, 0, 0), -90); X, Y, Z = -STAIR[0], STAIR[1], STAIR[2]; passage(b, Z - w, Z + w, HALF, X, LOW, Y, 12, (1, 0)); b.wall((Z + w, X), (Z - w, X), Y, Y + TALL + 16, 'coursed', ((w - 30, 0, 60, 100),), solid='wall_nograb', **DIM); cap(b, (Z + w, X), (Z - w, X), Y + TALL + 16, Y + TALL + 16, 26., **DIM); b.frame((0, 0, 0)); b.frame(STAIR, 90); framed(b, 60, 100, thick=11, out=8, skin=SL); b.frame(); b.doorway(STAIR, 90, 'stair', walks=False)
    # so that one sees where one puts one's feet, though nobody has a light there
    [b.lamp((x, y, z), (.58, .60, .62), R, p, False) for x, y, z, R, p in ((-590, LOW + 214, 1130, 120, .9), (0, 30, 200, 130, .5), (0, LOW + 70, 890, 120, .45), (0, LOW + 60, 1390, 120, .5), (260, LOW + 60, 1130, 120, .45), (-300, LOW + 90, 1130, 150, .5), (-520, LOW + 170, 1130, 150, .6), (0, LOW + 130, 570, 260, .4), (0, LOW + 120, 1130, 260, .5))]; return b
# ---------------------------------------------------------------- what moves in it
def bars():
    """the gate, about the middle of its sill, seen from the bone room; and the chain it hangs on"""
    b = Build(4103); w = WIDE / 2 - 2; [b.beam((x, TALL + 4, 0), (x, 6, 0), 4.6, skin='iron', end='iron') for x in np.linspace(-w + 4, w - 4, 7)]; [b.turned([(3.2, 7), (.2, 0)], 'iron', 4, (x, 0)) for x in np.linspace(-w + 4, w - 4, 7)]; [b.beam((-w, y, 0), (w, y, 0), 5.4, 6.4, (0, 1, 0), skin='iron', end='iron') for y in (18, 48, 78, TALL + 4)]; return b
def weight():
    """as heavy as the gate and a little over: about where its chain leaves the wheel"""
    b = Build(4104); links(b, 0, 0, 0, -56); b.beam((0, -56, 0), (0, -92, 0), 26, 20, (0, 0, 1), SL, end=SL); [b.beam((-14.4, y, 0), (14.4, y, 0), 22.6, 3.6, (0, 1, 0), skin='iron', end='iron') for y in (-64, -84)]; return b
def links(b, x, z, y0, y1, k=8.):
    n = max(1, int(abs(y1 - y0) / k)); [(lambda c, t: b.tube([(x + np.sin(a) * 2.6 * np.cos(t), c + np.cos(a) * k * .66, z + np.sin(a) * 2.6 * np.sin(t)) for a in np.linspace(0, 6.283, 9)], .95, 'iron', 5, up=(np.sin(t), 0, np.cos(t)) if t else (0, 0, 1)))(y0 - k * (i + .5), np.pi / 2 * (i % 2)) for i in range(n)]; return b
def bar():
    """across the door to the church, on this side"""
    b = Build(4105); b.beam((-40, 0, 0), (40, 0, 0), 9, 8, (0, 1, 0), pal='grey'); return b
PULLEY = (66., LOW + 112, BONES[1] - 13); BAR = (STAIR[0] + 13, STAIR[1] + 50, STAIR[2])
class Under(Site):
    def model(s, *a, **k): import town; return town.Town.model(s, *a, **k)
    def shape(s, path, start=(0, 0, 0)): import town; super().shape(path, start); town.models(s, os.path.dirname(os.path.dirname(os.path.dirname(path)))); return s
def make():
    s = Under('catacombs', inside=True, sun=None, amb=(.20, .20, .205), weather=dict(green=0, damp=.45, grime=.5)); s.mine = {}; b = both(catacombs()); b.lamps = [(p, (c * .72 + c.mean() * .28) * .9, R, t) for p, c, R, t in b.lamps]; s.put(b, name='church', to='church.door_stair'); g = [((-46, 0, -4, 46, TALL + 8, 4), 'wall_nograb')]; s.model('gate', bars(), GATE, 0, g); s.model('weight', weight(), PULLEY, 0); s.model('bar', bar(), BAR, 90); return s
# ---------------------------------------------------------------- who and what is in it
def spots():
    f = lambda x, y, z, face, **k: dict(at=[round(x, 1), round(y, 1), round(z, 1)], facing=face, **k); return dict(start=f(2, 150, 20, 180), grave=f(2, 150, 20, 180), gallery=f(0, LOW + 2, 320, 180), bones=f(0, LOW + 2, 960, 180), well=f(250, LOW + 2, 1130, 90), gate=f(0, LOW + 2, 1230, 180), crypt=f(0, DEEP + 2, CRYPT[1] - 262, 180), stone=f(0, DEEP + 18, CRYPT[1] - 88, 180))
def things():
    T = []; R1 = lambda p: [round(float(a), 1) for a in p]
    def put(id_, prefab, at, facing=0, when=None, **s): T.append(dict(id=id_, prefab=prefab, at=R1(at), facing=round(float(facing) % 360, 1), **({'when': when} if when else {}), settings=s))
    fig = lambda script, model=None, **k: dict(script=script, **({'model': 'own/' + model} if model else {}), **k); own = lambda n: dict(model='own/ringstead_' + n, scale=1.); dead = lambda n, script='dead', **k: {**fig(script, n, scale=.01, radius=16, height=56, shadow=18, health=3, hurts=.5, noticed_from=280, drops='mix_hearts'), **k}
    put('up', 'exits/box', (0, 214, -14), 0, to='ringstead.grave', size=[60, 90, 70])
    put('scratched', 'scripted/figure', (-98, 20, 40), 90, **fig('read', radius=0, height=60, stands=False, shadow=0, values=dict(says="Somebody has scratched this into\nthe wall:\n\nHe plays, and they get up.\n\nHe has to breathe, and they don't.\nSo count, and then run."))); put('plays', 'spots/navi_calls', (0, -40, 200), 0, says='Listen! Somebody is playing an ocarina down there!', within=60, height=90)
    put('first', 'scripted/enemy', (22, LOW + 4, 392), 0, **dead('bones', health=2, values=dict(wakes=230)))
    for n, (s, i, y) in RISERS.items(): put(n, 'scripted/enemy', (s * 110, LOW + y + 1, NICHE[i]), 0 if s > 0 else 180, **dead('watchman' if n == 'riser_3' else 'bones', stands=False, values=dict(laid=True, x=s * 52, y=LOW + 1, z=NICHE[i], wakes=150)))
    put('guard_1', 'scripted/enemy', (-108, LOW + 4, 1064), 120, **dead('watchman', values=dict(wakes=270))); put('guard_2', 'scripted/enemy', (60, LOW + 4, 1236), 330, **dead('watchman', values=dict(wakes=230))); put('guard_3', 'scripted/enemy', (112, LOW + 4, 1086), 240, **dead('bones', values=dict(wakes=230)))
    put('deaf_1', 'scripted/enemy', (WELL[0] - 34, LOW + 10, WELL[1]), 90, **dead('stopped', 'stopped', health=5, radius=20, height=64, shadow=26, hurts=1, values=dict(sees=170, leash=300))); put('deaf_2', 'scripted/enemy', (-150, LOW + 4, 1150), 90, **dead('stopped', 'stopped', health=5, radius=20, height=64, shadow=26, hurts=1, values=dict(sees=190, leash=330)))
    put('listens', 'spots/navi_calls', (WELL[0] - 130, LOW, WELL[1]), 0, says="This one doesn't lie down when\nthe music stops!\n\nHe's got a cloth over his ears.\nMaybe he can't hear it?", within=70, height=80)
    put('chest', 'chests/small', (WELL[0] + 70, LOW + 8, WELL[1]), 270, holds='heart_piece')
    put('gate', 'scripted/ground', GATE, 0, **own('gate'), shape='own/ringstead_gate', script='gate', values=dict(up=66)); put('weight', 'scripted/figure', PULLEY, 0, **own('weight'), script='weight', radius=0, shadow=0, stands=False); [put(f'holder_{i + 1}', 'scripted/figure', (x, LOW + 1, GATE[2] + 23), 0, **fig('holder', 'bones', scale=.01, radius=0, height=50, shadow=16, remembered=False, values=dict(inside=GATE[2] + 34, late=.25 * i))) for i, x in enumerate((-22, 21))]
    put('held', 'spots/navi_calls', (0, LOW, GATE[2] - 90), 0, 'holder_1.on and not piper.beaten', says="They're hanging on the gate!\n\nThe weight up there is trying to\nlift it, but they won't let go.\n\nNot while he's playing, anyway!", within=75, height=80)
    cx, cz = CRYPT; at = lambda a, R: (cx + R * np.sin(np.radians(a)), cz + R * np.cos(np.radians(a))); v = {f'{c}{i + 1}': round(float(p), 1) for i, (a, R) in enumerate(SPOTS) for c, p in zip('xz', at(a, R))}
    put('piper', 'scripted/enemy', (cx, DEEP + QUEEN + 10, cz), 0, **fig('piper', 'piper', scale=.01, radius=18, height=84, shadow=22, health=8, hurts=.5, steady=True, stands=False, remembered=True, noticed_from=700, drops='nothing', values=dict(cx=cx, cz=cz, floor=DEEP, tomb=DEEP + 36, top=DEEP + QUEEN + 10, health=8, wakes=205, **v)))
    for i, (a, R) in enumerate(((61, 232), (115, 232), (-165, 176), (165, 176), (-115, 232), (-61, 232))): x, z = at(a, R); put(f'ring_{i + 1}', 'scripted/enemy', (x, DEEP + 3, z), -a, **dead('watchman' if i in (1, 4) else 'bones', drops='nothing', remembered=False, health=99, values=dict(ring=i % 3 + 1, again=2, wakes=2000, late=.12 * i)))
    put('stone', 'scripted/figure', (cx, DEEP + 17, cz - 74), 180, **fig('stone', radius=0, height=60, stands=False, shadow=0, values=dict(song='lullaby', near=95))); put('seal', 'scripted/figure', (cx, DEEP + 2, cz + RC - 22), 180, **fig('read', radius=0, height=60, stands=False, shadow=0, values=dict(says="The King's own seal, and nobody\nhas broken it.\n\nWhoever set it was standing where\nyou are. It isn't there to keep\npeople out.\n\nA long way down, something knocks.")))
    put('hush', 'scripted/figure', (0, LOW, GATE[2]), 0, **fig('hush', radius=0, stands=False, shadow=0, values=dict(ex=-34, ey=DEEP + 58, ez=GATE[2] + 180, lx=0, ly=LOW + 36, lz=GATE[2])))
    put('bar', 'scripted/figure', BAR, 270, **own('bar'), script='bar', radius=26, height=60, shadow=0, stands=False); return T
def write(s, world):
    subprocess.run([sys.executable, os.path.join(HERE, 'dead.py'), world], check=True); s.write(world, 'royal_familys_tomb', light='links_house', spawn=spots()['start'], music='none', time_passes=False, things=things()); f = os.path.join(world, 'places', 'catacombs', 'place.json'); j = json.load(open(f)); j['spawns'].update(spots())
    d = next(t for t in j['things'] if t['id'] == 'church_stair_door'); d['settings'].update(opens_when='bar.on'); json.dump(j, open(f, 'w'), indent=1)
