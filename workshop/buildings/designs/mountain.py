"""Houses for the heights, where the snow lies."""
from buildings.parts import *
from land import noise
def icicles(b, a, c, n, long=(8, 26)):
    a, c = vec(*a), vec(*c)
    for t in np.sort(b.r.uniform(0, 1, n)): p = a + (c - a) * t; L = b.r.uniform(*long) * (.6 + .5 * np.sin(t * 9) ** 2); b.tube([p + [0, 2, 0], p - [0, L * .5, 0], p - [0, L, 0]], [2.6, 1.6, .2], 'ice', 5, wear=0, dens=1.3)
    return b
def beast(b, p, turn, s=1.):
    """a carved head at the end of a ridge, its mouth open"""
    M, o = b.M, b.at; b.frame(b.w(p), 0, M @ yaw(turn)); k = dict(pal='red'); P = [(0, -6, -26), (0, 8, 4), (0, 26, 20), (0, 40, 26), (0, 46, 40), (0, 42, 62)]; b.tube(np.array(P) * s, np.array([11, 11, 10, 11, 9, 4.5]) * s, 'timber', 8, up=(0, 1, 0), caps=(0, 1), cap='timber', **k); b.tube(np.array([(0, 32, 28), (0, 30, 44), (0, 27, 56)]) * s, np.array([8, 5.5, 3]) * s, 'timber', 7, up=(0, 1, 0), caps=(0, 1), cap='timber', **k)
    for q in (-1, 1): b.disc(np.array((q * 9.4, 48, 36)) * s, (q, .3, .5), 3.4 * s, ('pane', dict(lead=99., col='#ffcf60')), wear=0, dens=2); b.tube(np.array([(q * 5, 50, 26), (q * 13, 62, 16), (q * 11, 74, 4)]) * s, np.array([4, 3, .6]) * s, 'bone', 6); [b.tube(np.array([(q * 4, 37 - .1 * z, z), (q * 4, 30 - .1 * z, z + 1)]) * s, np.array([1.6, .2]) * s, 'bone', 4) for z in (44, 50, 56)]
    return b.frame(o, 0, M)
def hall():
    """logs, a roof that the snow slides off, and heads to frighten what comes down the mountain"""
    b = Build(61); W, D, H, G = 118, 158, 92, 176; st = dict(pal='cold', size=(30, 19, 30)); door = 0
    b.wall((-W - 6, D + 6), (-30, D + 6), 0, 26, 'rubble', **st); b.wall((30, D + 6), (W + 6, D + 6), 0, 26, 'rubble', **st); b.wall((W + 6, D + 6), (W + 6, -D - 6), 0, 26, 'rubble', **st); b.wall((W + 6, -D - 6), (-W - 6, -D - 6), 0, 26, 'rubble', **st); b.wall((-W - 6, -D - 6), (-W - 6, D + 6), 0, 26, 'rubble', **st)
    for x0, x1, z0, z1 in ((-W - 6, -30, D - 1, D + 6), (30, W + 6, D - 1, D + 6), (-W - 6, W + 6, -D - 6, -D + 1), (-W - 6, -W + 1, -D, D), (W - 1, W + 6, -D, D)): b.flat((x0, 26, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), 'rubble', **st)
    k = dict(size=23.); b.wall((-W, D), (W, D), 0, H, 'logs', ((W - 30, 0, 60, H),), **k); b.wall((W, D), (W, -D), 0, H, 'logs', **k); b.wall((W, -D), (-W, -D), 0, H, 'logs', **k); b.wall((-W, -D), (-W, D), 0, H, 'logs', **k)
    q = lambda y: W * (1 - (y - H) / G); T = 100; g = dict(pal='red', nails=40., wide=15.)      # the gables, boarded upright
    for s in (1, -1): b.flat((-W * s, H + G, s * D), (2 * W * s, 0, 0), (0, -G, 0), ('planks', g), [[(0, G), (W - 30, G * (30 / W)), (W - 30, G)], [(W + 30, G * 30 / W), (2 * W, G), (W + 30, G)], [(W - 30, G * 30 / W), (W, 0), (W + 30, G * 30 / W), (W + 30, G - 8), (W - 30, G - 8)]] if s > 0 else [[(0, G), (W, 0), (2 * W, G)]], solid='wall_nograb')
    for s in (-1, 1):
        for x in (-W, W): b.tube([(x, H + 4, s * D), (x, 0, s * D)], 12, 'timber', 9, pal='dark')
        for i in range(4): b.tube([(-W * 1.0 - 20 * (1 if i % 2 else .6), 11.5 + 23 * i, s * D), (-W, 11.5 + 23 * i, s * D)], 10, 'bark', 7, up=(0, 1, 0), caps=(1, 0)); b.tube([(W + 20 * (1 if i % 2 else .6), 11.5 + 23 * i, s * D), (W, 11.5 + 23 * i, s * D)], 10, 'bark', 7, up=(0, 1, 0), caps=(1, 0))
    b.frame((0, 0, D)); framed(b, thick=14, out=11, deep=20, pal='red', lintel=10); b.beam((-34, 124, 9), (0, 146, 9), 8, 9, pal='red'); b.beam((34, 124, 9), (0, 146, 9), 8, 9, pal='red'); round_window(b, (0, 176, 1.5), 0, 19, 'red'); b.disc((0, 123, 5), (0, 0, 1), 11, 'bone', sides=10); b.frame(); b.doorway((0, 0, D + 1), step=26); b.frame((0, 0, D + 8)); steps(b, 104, 2, 5, 24, pal='cold', row=16.); b.frame()
    b.frame(turn=90); X = D + 44; Z = W + 58; k_, lift = 16, 14; e = H - G * 58 / W; R = H + G + 9 + lift
    for s in (1, -1): b.roof((-s * X, R, 0), (s * X, R, 0), (-s * X * .95, e + 9 + lift + 12, s * Z), (s * X * .95, e + 9 + lift + 12, s * Z), 'shingles', 9, 12, k_, pal='grey', row=20., wide=15., round_=.5, nu=8, nv=7, solid='wall_nograb')
    b.frame()
    for s in (-1, 1):        # crossed boards at the ends, and the heads
        z = s * (D + 46)
        for t in (-1, 1): b.beam((-t * 16, R + 22, z), (t * (Z + 2), e + 14 + lift, z * .955), 6, 17, (0, 1, 0), pal='red', bend=k_ * .72, n=8)
        beast(b, (0, R - 2, s * (D + 40)), 0 if s > 0 else 180, .95); icicles(b, (s * Z, e + 22, D * .95), (s * Z, e + 22, -D * .95), 34)
    b.beam((0, R + 4, D + 44), (0, R + 4, -D - 44), 11, 9, (0, 1, 0), pal='dark', bend=12, n=6); chimney(b, 44, -66, H + 60, R + 34, 44, 40, 'rubble', 'cold', 1, size=(22, 14, 22))
    for s in (-1, 1): window(b, (s * (W + 1), 40, 60), s * 90, 30, 34, 'red'); window(b, (s * (W + 1), 40, -50), s * 90, 30, 34, 'red')
    for s in (-1, 1): b.patch(lambda u, v, s=s: np.stack([s * 72 + (u - .5) * (38 + 12 * np.cos(v * 9)), 88 - 58 * v + 3 * np.cos(u * 6), D + 4 + 2 * np.sin(u * 5 + v * 3)], -1), (44, 58), ('hide', dict(s=s)), 5, 5)
    lantern(b, (44, 104, D + 26), 4, 1.); lantern(b, (-44, 104, D + 26), 4, 1.); [b.beam((s * 44, 106, D + 28), (s * 44, 106, D + 4), 5, pal='red') for s in (-1, 1)]; woodpile(b, -W - 8, -46, D + 30, 3); barrel(b, 98, D + 28); return b
def boulder():
    """a rock that rolled down once, with somebody in it now"""
    b = Build(63); R = 158; H = 232; rr = lambda a, v: np.interp(v, [0, .08, .22, .42, .65, .85, 1], [18, 66, 112, 146, 160, 160, 150]) * (1 + .05 * np.sin(2 * a + .8) + .03 * np.sin(5 * a)); f = lambda P: 9 * noise(P, (90, 70, 90), 2, 7) + 5 * np.abs(noise(P, (44, 40, 44), 2, 8)); g = .5 - np.arctan2(42, R) / (2 * np.pi); top = 1 - 118 / H; us = np.unique(np.concatenate([np.linspace(0, g, 13), np.linspace(1 - g, 1, 13), [.5]])); vs = np.unique(np.concatenate([[0, .03, .08, .16, .27, .38], [top], [.64, .8, 1]]))
    b.tube([(0, H, 0), (0, 0, 0)], rr, ('rock', dict(pal='warm', layers=.8)), rough=f, us=us, vs=vs, skip=((g, 1 - g, top - .01, 1),), solid='wall_nograb'); b.disc((0, H - 4, 0), (0, 1, 0), 24, ('rock', dict(pal='warm')))
    # a ring of dressed stones for a door
    z = R + 8; b.frame((0, 0, z)); r0, r1 = 44, 66; n = 11; c = vec(0, 58, 0)
    for i in range(n):
        a0, a1 = [np.radians(-128 + 256 * (i + j) / n) for j in (.02, .98)]; P = lambda a, r: c + vec(np.sin(a) * r, np.cos(a) * r, 0); o = 11 + (i % 2) * 3; q = dict(pal='warm', row=99., wide=99., grainseed=i, solid='wall_nograb'); x = r1 + (i % 2) * 5; A, B, C, D_ = P(a0, x), P(a1, x), P(a1, r0), P(a0, r0); zf, zb = vec(0, 0, o), vec(0, 0, -44); b.four(A + zf, B + zf, C + zf, D_ + zf, 'slabstone', **q); b.four(A + zb, B + zb, B + zf, A + zf, 'slabstone', **q); b.four(D_ + zf, C + zf, C + zb, D_ + zb, 'slabstone', **q); b.four(B + zf, B + zb, C + zb, C + zf, 'slabstone', **q); b.four(A + zb, A + zf, D_ + zf, D_ + zb, 'slabstone', **q)
    b.flat((-r1, 118, -2), (2 * r1, 0, 0), (0, -118, 0), ('slabstone', dict(pal='dark')), [[(0, 0), (r1 - 30, 0), (r1 - 30, 118), (0, 118)], [(r1 + 30, 0), (2 * r1, 0), (2 * r1, 118), (r1 + 30, 118)], [(r1 - 30, 0), (r1 + 30, 0), (r1 + 30, 18), (r1 - 30, 18)]], solid='wall_nograb'); b.frame(); b.doorway((0, 0, z - 2), step=42); b.frame((0, 0, z + 8)); steps(b, 108, 2, 5, 24, pal='warm', row=16.); b.frame()
    for a, y, r in ((-46, 96, 17), (44, 104, 19), (-20, 172, 13), (96, 90, 18), (-104, 104, 16)): q = np.radians(a); d = rr(q, np.array(1 - y / H)); p = vec(np.sin(q) * d, y, np.cos(q) * d); d += float(f(p[None])[0]) + 3; p = vec(np.sin(q) * d, y, np.cos(q) * d); b.tube([p + yaw(a) @ vec(0, 0, 8), p + yaw(a) @ vec(0, 0, -20)], [r + 9, r + 11], ('slabstone', dict(pal='warm')), 10, up=(0, 1, 0), caps=(1, 0), cap=('slabstone', dict(pal='warm'))); round_window(b, p + yaw(a) @ vec(0, 0, 9), a, r, 'dark')
    b.tube([(-70, H + 34, -34), (-72, H - 20, -34), (-76, H - 74, -36)], [17, 21, 28], ('rubble', dict(pal='warm', size=(20, 13, 20))), 9, solid='wall_nograb'); b.disc((-70, H + 33.5, -34), (0, 1, 0), 16, 'black', sides=9); [b.beam((-70 + x, H + 48, -34 + w), (-70 + x, H + 32, -34 + w), 5, skin='iron') for x, w in ((-12, 0), (12, 0), (0, 12), (0, -12))]; b.lathe([(4, H + 56), (26, H + 47)], ('slabstone', dict(pal='dark')), 8, (-70, -34))
    for x, z_, r, h in ((168, 84, 44, 52), (-176, 66, 38, 40), (-128, 138, 24, 26), (150, 142, 20, 20), (120, -160, 50, 60)): b.turned([(r * .2, h), (r * .7, h * .86), (r, h * .4), (r * .96, -4)], ('rock', dict(pal='warm')), 9, (x, z_), rough=lambda P: 5 * noise(P, 40, 2, 9), solid='wall')
    b.patch(lambda u, v: np.stack([108 + 34 * u + 3 * np.sin(v * 5), 176 - 74 * v, 122 - 24 * u + 3 * np.sin(v * 6 + u * 3)], -1), (42, 74), ('cloth', dict(cols=('#8a3a22', '#d8b45c', '#8a3a22'), wide=14.)), 4, 6, two=True); b.beam((104, 180, 126), (146, 180, 96), 5, pal='dark'); lantern(b, (-58, 126, z + 26), 4, 1.); b.beam((-58, 128, z + 30), (-58, 128, z - 30), 6, pal='dark'); barrel(b, -92, z + 14); crate(b, 100, z + 14, 0, 28, 20); return b
