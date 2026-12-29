"""For people who live in water: behind falls, under blue cliffs. Shell, pearl, coral, and water that never stands still."""
from buildings.great import *
from buildings.designs.city import stair
from land import noise
FISH = ('shingles', dict(pal='sea', row=15., wide=14., round_=1., ragged=0., uneven=.3)); ROSE = ('shingles', dict(pal='rose', row=15., wide=14., round_=1., ragged=0., uneven=.3)); ROCK = ('rock', dict(pal='sea', layers=.55)); CORAL = ('coral', {}); BLUEC = ('coral', dict(pal=('#0c2440', '#1e4c78', '#3c80a8', '#7cbccc', '#d0f0ec'))); GOLD = ('#4a3410', '#8a6420', '#c49a3c', '#e8c868', '#fff0b0'); AQ = '#7ce8e0'
def pearl_(b, x, y, z, r=9., glow=.55, lamp=True, reach=70.): blob(b, (x, y, z), r, ('pearl', dict(glow=glow)), sides=10, n=7, wear=0); return b.lamp((x, y + 1, z + r + 14), (.42, .72, .74), reach, 1., False) if lamp else b
def fan(b, at, R=120., turn=0., lean=0., spread=84., skin=('shell', {}), ribs=9, bulge=.22, nu=18, nv=6, back=True, solid=None, wave=.05, **k):
    """half a scallop, its hinge at at, standing up. lean: how far it leans back, in degrees"""
    M, o = b.M, b.at; c, s = np.cos(np.radians(lean)), np.sin(np.radians(lean)); T = np.array([[1, 0, 0], [0, c, s], [0, -s, c]]); b.frame(b.w(at), 0, M @ yaw(turn) @ T)
    f = lambda u, v, e=0.: (lambda a, r: np.stack([np.sin(a) * r, np.cos(a) * r, bulge * R * np.sin(np.pi * np.clip(v * .92 + .04, 0, 1)) * np.cos(a * .8) + 5 * np.cos(a * ribs * 2) * v + e], -1))(np.radians(-spread + 2 * spread * u), R * (.05 + .95 * v) * (1 + wave * np.cos(np.radians(-spread + 2 * spread * u) * ribs * 2)))
    b.patch(lambda u, v: f(u, 1 - v), (R * 2.2, R), (skin[0], {**skin[1], 'flip': True}), nu, nv, solid=solid, **k); back and b.patch(lambda u, v: f(1 - u, 1 - v, -5.), (R * 2.2, R), (skin[0], {**skin[1], 'flip': True}), nu, nv, solid=solid, **k); b.tube([f(np.array(u), np.array(1.)) - [0, 0, 2.5] for u in np.linspace(0, 1, nu * 2 + 1)], 3.4, 'pearl', 5, up=(0, 0, 1)); return b.frame(o, 0, M)
def branch(b, p, d, l, r, n=3, skin=CORAL, split=2, spread=34.):
    """coral: it grows, forks, and ends in round tips"""
    p, d = vec(*p), unit(d); q = p + d * l; m = (p + q) / 2 + b.r.normal(0, l * .05, 3); b.tube([q, m, p], [r * .74, r * .84, r], skin, 6 if r > 3 else 5, up=(0, 0, 1) if abs(d[2]) < .8 else (1, 0, 0), caps=(1, 0), cap=skin, dens=.9)
    if n: a0 = b.r.uniform(0, 360); [branch(b, q - d * r * .4, unit(d + .75 * (yaw(a0 + 360 * i / split) @ vec(np.sin(np.radians(spread)), 0, .45))) + vec(0, .22, 0), l * b.r.uniform(.68, .86), r * .72, n - 1, skin, split, spread) for i in range(split)]
    return b
def door_shell(b, at, w=60, h=100, name='door', step=10., turn=0., open_=True, col=AQ):
    """a round-headed way in, with a rim of pearl and a light over it"""
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); arch(b, w, h, 'pearl', stones='pearl', thick=13, point=0., out=9); b.doorway((0, 0, 0), name=name, open_=open_, w=w, h=h, step=step, dark='gloom'); pearl_(b, 0, h + 14, 9, 8., .8); return b.frame(o, 0, M)
def basin(b, x, z, r, h, skin='marble', pal='sea', col=None): b.turned([(r, h), (r + 5, h - 3), (r + 2, h - 9), (r * .8, h - 18), (r * .8, 0)], skin, 16, (x, z), pal=pal, solid='wall_nograb'); b.turned([(r - 7, h - 8), (r - 5, h), (r, h)], skin, 16, (x, z), pal=pal); return b.disc((x, h - 5, z), (0, 1, 0), r - 5, ('water', dict(pal=('#0c3a4c', '#1c6078', '#3c90a4', '#7cc8cc', '#d8f8f4'))), sides=16, wear=0, solid='wall_nograb')
def spiral(b, c, r0, q, turns, k, skin, n=13, sides=14, start=-90., first=(), **kw):
    """a coil in the upright plane from front to back: its mouth low down, looking to +z. r0: how far its middle line is from c at the mouth; q: how much smaller after a turn; k: how thick, of that"""
    t = np.linspace(0, turns, int(n * turns) + 1); s = q ** t; a = np.radians(start) - 2 * np.pi * t; P = np.stack([0 * t + 26 * (1 - s) * 0, c[1] + r0 * s * np.sin(a), c[2] + r0 * s * np.cos(a)], -1); r = r0 * k * s; P, r = np.concatenate([np.array([f[:3] for f in first]).reshape(-1, 3), P]), np.concatenate([[f[3] for f in first], r]); return b.tube(P[::-1] + [c[0], 0, 0], r[::-1], skin, sides, up=(1, 0, 0), solid='wall_nograb', **kw)
def shell():
    """a great coiled shell, washed up once and lived in ever since"""
    b = Build(301); R = 108; cy = R - 14
    spiral(b, (0, cy + 160, -70), 160, .24, 1.9, .64, ('nautilus', {}), n=16, sides=18, first=((0, cy + 5, 78, R * 1.13), (0, cy, 40, R * 1.0)), dens=.9); [blob(b, (s * 4, cy + 160, -74), 30, ('nautilus', {}), 1., 10) for s in (-1, 1)]; q = np.linspace(-np.pi * .82, np.pi * .82, 21); b.tube([(np.sin(x) * R * 1.13, max(cy + 5 + np.cos(x) * R * 1.13, -3), 80) for x in q], 8, 'pearl', 7, up=(0, 0, 1))
    b.tube([(0, cy + 5, 78), (0, cy, 30)], [R * 1.12, R * .97], ('pearl', {}), 18, up=(1, 0, 0), inward=True, solid='wall_nograb'); b.frame((0, 0, 34)); mouth(b, R * .97, cy, 60, 100, 'pearl', n=14); door_shell(b, (0, 0, 0), step=16)
    for s in (-1, 1): b.disc((s * 62, 82, 1), (0, 0, 1), 15, ('pane', dict(col=AQ)), sides=12, wear=0, dens=1.6, up=(0, 1, 0)); b.tube([(s * 62 + np.sin(x) * 16, 82 + np.cos(x) * 16, 2) for x in np.linspace(0, 6.283, 13)], 3.4, 'pearl', 6, up=(0, 0, 1)); b.lamp((s * 62, 82, 24), (.2, .5, .5), 40, 1., False)
    b.disc((0, 152, 1), (0, 0, 1), 17, ('pane', dict(col=AQ)), sides=12, wear=0, dens=1.6, up=(0, 1, 0)); b.tube([(np.sin(x) * 18, 152 + np.cos(x) * 18, 2) for x in np.linspace(0, 6.283, 13)], 3.6, 'pearl', 6, up=(0, 0, 1)); b.frame()
    # its windows, round, along the coil
    for a, k in ((62, 1.), (98, .9), (136, .8), (176, .7)):
        t = a / 360; s = .24 ** t; g = np.radians(-90 - a); c = vec(0, cy + 160 + 160 * s * np.sin(g), -70 + 160 * s * np.cos(g)); [round_window(b, c + vec(e * 102 * s * .985, 0, 0), e * 90, 15 * k, col=AQ, wood='drift') for e in (-1, 1)]
    b.flat((-84, 3, 78), (168, 0, 0), (0, 0, 60), 'slabfloor', pal='sand', solid='stone') if 0 else None
    fan(b, (-124, -6, 92), 58, 24, 12, skin=('shell', dict(pal=('#2c3450', '#5c6c9c', '#98acd0', '#ccd8ec', '#ffffff')))); [branch(b, (x, -4, z), (dx, 1, .2), l, r, 3, c) for x, z, dx, l, r, c in ((142, 62, .2, 34, 8, CORAL), (118, 96, -.3, 24, 6, BLUEC), (-146, 40, -.2, 30, 7, CORAL), (-150, -70, 0, 28, 7, BLUEC), (150, -60, .1, 26, 7, CORAL))]; pearl_(b, -112, 12, 124, 12); [blob(b, (x, 4, z), r, ROCK, .8, 8, 5, wear=.6) for x, z, r in ((-168, 74, 22), (166, 30, 26), (168, 88, 14), (-130, 128, 13))]
    b.box(120, 0, 40, 164, 60, 110); b.box(-170, 0, 20, -100, 60, 100); return b
def column(b, x, z, y0, y1, r=15., skin=CORAL, sides=9): b.lathe([(r * 1.8, y1), (r * 1.2, y1 - 14), (r * .82, y1 - 34), (r * .74, (y0 + y1) / 2), (r * .95, y0 + 20), (r * 1.7, y0)], skin, sides, (x, z), solid='wall_nograb', rough=lambda P: 1.6 * noise(P, 13, 2, 5)); return b
def turret(b, x, z, r, y0, y1, h, roof=FISH, wins=(), body='pearl', twist=True):
    """a round tower with a hat like a sea snail"""
    b.lathe([(r, y1), (r * .93, y1 - (y1 - y0) * .25), (r * 1.0, y1 - (y1 - y0) * .6), (r * 1.18, y0)], body, 14, (x, z), solid='wall_nograb'); n = 5; P = []
    for i in range(n): k = i / n; m = (i + 1) / n; f = lambda q: r * 1.28 * (1 - q) ** 1.0; P += [(f(k) + .5, y1 + h * k), (f(k) * .80 + .3, y1 + h * (k + .75 * (m - k)))]
    P = [(.6, y1 + h)] + P[::-1] + [(r * .9, y1 - 3)]; b.turned(P, roof, 14, (x, z), wob=lambda a, v: 1 + .045 * np.sin(5 * a + v * 30)); b.tube([(x + np.sin(t) * r * 1.27, y1 + 1, z + np.cos(t) * r * 1.27) for t in np.linspace(0, 6.283, 17)], 4, 'pearl', 6, up=(0, 1, 0)); pearl_(b, x, y1 + h + 4, z, 6.5, .8, False)
    for t, y in wins: q = np.radians(t); lancet(b, (x + np.sin(q) * r * .97, y, z + np.cos(q) * r * .97), t, 18, 42, AQ, point=0., skin='pearl', tube=3.4)
    return b
def palace():
    """the house of whoever rules the water: domes of pearl on legs of coral, and a stair with the river on both sides of it"""
    b = Build(303); Y = 60; W = 190; S = ('marble', dict(pal='sea', row=20., wide=46.)); cs = ('slabfloor', dict(pal='sea')); R = 132
    # what it all stands on
    b.turned([(236, Y), (242, Y - 6), (232, Y - 14), (238, 0)], S, 24, (0, -70), solid='wall_nograb'); b.disc((0, Y, -70), (0, 1, 0), 236, cs, sides=24, solid='stone'); block(b, -92, 92, 120, 196, 0, Y, S, top=cs, sides='flr'); stair(b, 132, 6, 10, 24, 196, skin=('marble', dict(pal='marble', row=30., wide=60.)))
    # the middle: a drum with a dome like half a pearl
    b.lathe([(R, Y + 150), (R * .995, Y + 138), (R * .97, Y + 80), (R * 1.03, Y)], S, 20, (0, -70), solid='wall_nograb', us=np.unique(np.concatenate([np.linspace(0, 1, 21), [.442, .558]])), skip=((.442, .558, .07, 1),)); b.turned([(3, Y + 332), (30, Y + 325), (56, Y + 311), (82, Y + 288), (108, Y + 258), (127, Y + 227), (139, Y + 194), (142, Y + 168), (138, Y + 150), (R - 4, Y + 146)], 'pearl', 22, (0, -70), wear=.25); [b.tube([(np.sin(a) * 141, h, -70 + np.cos(a) * 141) for a in np.linspace(0, 6.283, 25)], 7, CORAL, 6, up=(0, 1, 0)) for h in (Y + 150,)]
    b.lathe([(20, Y + 352), (18, Y + 338), (28, Y + 318)], CORAL, 10, (0, -70)); P = []; [P.extend([(26 * (1 - i / 6) + .5, Y + 352 + 100 * i / 6), (20 * (1 - i / 6) + .3, Y + 352 + 100 * (i + .7) / 6)]) for i in range(6)]; b.turned([(.5, Y + 452)] + P[::-1], ROSE, 10, (0, -70)); pearl_(b, 0, Y + 460, -70, 10, .9, False)
    for a in range(36, 330, 36): q = np.radians(a); lancet(b, (np.sin(q) * R * .985, Y + 46, -70 + np.cos(q) * R * .985), a, 30, 74, AQ, point=0., skin='pearl', tube=4.5)
    # the front: a shell to walk in under
    zf = 74; b.wall((-78, zf), (78, zf), Y, Y + 150, 'pearl', ((78 - 46, 0, 92, 136),)); [b.wall(*(((78, zf), (78, 20)) if s > 0 else ((-78, 20), (-78, zf))), Y, Y + 150, 'pearl') for s in (-1, 1)]; door_shell(b, (0, Y, zf), 92, 136, step=10); fan(b, (0, Y + 118, zf + 10), 128, 0, -8, 88, ribs=11, nu=26); fan(b, (0, Y + 118, zf + 16), 66, 0, -12, 80, ('shell', dict(pal=('#2c3450', '#5c6c9c', '#98acd0', '#ccd8ec', '#ffffff'))), ribs=7, back=False); pearl_(b, 0, Y + 168, zf + 34, 19, 1., reach=120)
    for x in (-76, 76): column(b, x, 104, Y, Y + 140, 13); b.beam((x, Y + 146, 104), (x, Y + 146, 60), 26, 14, (0, 1, 0), 'pearl'); pearl_(b, x, Y + 162, 104, 11, .8)
    # smaller houses round it
    for s in (-1, 1):
        turret(b, s * 186, -6, 46, Y - 14, Y + 128, 120, FISH, ((s * 20, Y + 60), (s * 70, Y + 60)), 'pearl'); turret(b, s * 162, -196, 54, Y - 14, Y + 196, 150, ROSE, ((s * 50, Y + 120), (s * 110, Y + 60), (s * 170, Y + 120)), 'pearl'); turret(b, s * 100, 34, 26, Y, Y + 178, 84, FISH, ((s * 10, Y + 118),))
        x = s * 228; b.lathe([(38, 88), (34, 80), (40, 0)], S, 14, (x, 92), solid='wall_nograb'); basin(b, x, 92, 44, 100); branch(b, (x + s * 6, 88, 74), (.1 * s, 1, -.2), 34, 7, 3, CORAL if s > 0 else BLUEC)
        # the river comes out under the terrace and goes down beside the stair
        falls(b, (s * 162 - 28, 126), (s * 162 + 28, 126), Y + 26, 2, (0, 0, 26)); b.beam((s * 162 - 34, Y + 24, 118), (s * 162 + 34, Y + 24, 118), 20, 14, (0, 1, 0), 'pearl'); blob(b, (s * 162, Y + 44, 116), 20, S, 1.1, 12); [b.disc((s * 162 + e * 8, Y + 50, 134), (e * .3, .1, 1), 5, ('eye', dict(col='#e0a030', slit=.4)), sides=9, wear=0, dens=2., up=(0, 1, 0)) for e in (-1, 1)]; fan(b, (s * 162, Y + 50, 106), 40, 0, 10, 70, ('shell', dict(pal=('#0c2440', '#1e4c78', '#3c80a8', '#7cbccc', '#d0f0ec'))), ribs=5, nu=10, nv=3)
        b.turned([(56, 10), (64, 12), (66, 0)], S, 16, (s * 162, 176), solid='wall_nograb'); b.disc((s * 162, 7, 176), (0, 1, 0), 57, ('water', dict(pal=('#0c3a4c', '#1c6078', '#3c90a4', '#7cc8cc', '#d8f8f4'))), sides=16, wear=0, solid='stone')
        for z, h in ((206, 66), (262, 44), (318, 22)): b.lathe([(7, h + 26), (5, h + 20), (5, h), (8, 0)], CORAL, 8, (s * 92, z + 10)); pearl_(b, s * 92, h + 34, z + 10, 9, .9)
        branch(b, (s * 208, Y - 6, -110), (s * .5, 1, 0), 38, 9, 3, BLUEC if s > 0 else CORAL)
    return b
def clam():
    """two halves of one shell, and a light between them that never goes out"""
    b = Build(305); PC = ('shell', dict(ribs=10, pal=('#3a2c50', '#74589a', '#b494c8', '#e0ccd8', '#fff8ee'))); IN = ('shell', dict(ribs=10, inner=True)); R = 150
    # the lower half lies there, the upper one stands open over it; what lives in it is round and shines
    def half(s, y0, H, inner):
        def P(u, v):
            a = np.radians(-180 + 360 * u) * (-1 if inner else 1); m = np.cos(a); r = R * (1 + .04 * np.cos(a * 10)) * (1 + .10 * np.abs(np.sin(a))); q = np.clip(v, .02, 1) ** .8; return np.stack([np.sin(a) * r * q * 1.08, y0 + H * (1 - .95 * np.exp(-(a / .42) ** 2)) * (q ** 2.2) + (4 * np.cos(a * 10) * q - (5 if not inner else 0)), m * r * q * .92 - 14], -1)
        return P
    b.patch(lambda u, v: half(0, 0, 30, False)(u, 1 - v)[..., [0, 1, 2]], (R * 6, R), PC, 36, 4, solid=None); b.patch(lambda u, v: half(0, 5, 30, True)(u, 1 - v), (R * 6, R), IN, 36, 4)
    M = b.M; t = np.radians(-68); T = np.array([[1, 0, 0], [0, np.cos(t), -np.sin(t)], [0, np.sin(t), np.cos(t)]])
    b.frame((0, 34, -140), 0, T); f = lambda u, v, e: (lambda a, q, r: np.stack([np.sin(a) * r * q * 1.08, 52 * np.sin(np.pi * np.clip(q * .86, 0, 1)) * 1. + 5 * np.cos(a * 10) * q + e, R * .95 + np.cos(a) * r * q * .95], -1))(np.radians(-180 + 360 * u), np.clip(v, .02, 1) ** .8, R * (1 + .04 * np.cos(np.radians(-180 + 360 * u) * 10)))
    b.patch(lambda u, v: f(1 - u, 1 - v, 0), (R * 6, R), PC, 40, 6); b.patch(lambda u, v: f(u, 1 - v, -12.), (R * 6, R), IN, 40, 6); b.tube([f(np.array(u), np.array(1.), -3.) for u in np.linspace(0, 1, 73)], 4, 'pearl', 5, up=(0, 1, 0)); b.frame()
    b.turned([(2, 178), (30, 174), (56, 162), (78, 143), (91, 118), (97, 88), (96, 56), (90, 26), (82, 0)], ('pearl', dict(glow=.16)), 24, (0, -24), wear=.2, solid='wall_nograb', us=np.unique(np.concatenate([np.linspace(0, 1, 25), [.426, .574]])), skip=((.426, .574, .60, 1),)); b.box(-60, 0, -90, 60, 120, 40) if 0 else None
    b.wall((-44, 78), (44, 78), 0, 116, 'pearl', ((14, 0, 60, 100),)); [b.wall(*(((44, 78), (44, 30)) if s > 0 else ((-44, 30), (-44, 78))), 0, 116, 'pearl') for s in (-1, 1)]; b.flat((-44, 116, 20), (88, 0, 0), (0, 0, 58), 'pearl'); door_shell(b, (0, 0, 78), step=60); fan(b, (0, 104, 82), 50, 0, -10, 84, ('shell', {}), ribs=7, nu=14, nv=3)
    for a in (62, -62, 104, -104): q = np.radians(a); round_window(b, (np.sin(q) * 96, 84, -24 + np.cos(q) * 96), a, 16, 'drift', AQ)
    b.lamp((0, 150, 60), (.35, .55, .60), 130, 1.4, False); [b.box(np.sin(a) * 142 - 22, 0, np.cos(a) * 124 - 32, np.sin(a) * 142 + 22, 40, np.cos(a) * 124 + 12) for a in np.arange(.45, 5.9, .42)]; [branch(b, (x, -4, z), (dx, 1, 0), l, r, 3, c) for x, z, dx, l, r, c in ((172, 60, .2, 26, 7, CORAL), (-178, 30, -.1, 30, 7, BLUEC), (-160, 92, -.3, 18, 5, CORAL))]; [pearl_(b, x, r - 2, z, r) for x, z, r in ((62, 150, 11), (-64, 156, 8), (-80, 146, 5))]; return b
def grotto():
    """there's a house behind the water. The fish holds its breath"""
    b = Build(307); W, H = 250, 300; ro = lambda P: 15 * noise(P, (90, 54, 90), 3, 4) + 5 * noise(P, 26, 2, 5); D0 = 62
    # the cliff: rock, bent round, a hollow in its middle where the house is
    def P(u, v): a = (u - .5) * 2; x = a * W; top = H * (1 - .72 * np.abs(a) ** 2.4) + 16 * np.sin(a * 5 + 1); y = top * (1 - v); c = np.stack([x, y, D0 * (1 - a ** 2 * 1.25) - 46 * (y / H) ** 1.5 + 20 * v ** 6], -1); o = ro(c); q = sm_(64, 118, np.abs(x)) + sm_(150, 200, y) * (np.abs(x) < 118); return c + np.stack([0 * o, .35 * o, o * np.clip(q, 0, 1)], -1)
    us = np.unique(np.concatenate([np.linspace(0, 1, 23), [.5 - 62 / 500, .5 + 62 / 500]])); vs = np.unique(np.concatenate([np.linspace(0, 1, 13), [.5]])); b.add(Chart(P, (2 * W, H), ROCK, us, vs, skip=((.5 - 62.5 / 500, .5 + 62.5 / 500, .5, 1),), solid='wall_nograb', seed=3)); b.patch(lambda u, v: (lambda e: np.stack([e[..., 0], e[..., 1] - 30 * v, e[..., 2] - 130 * v], -1))(P(1 - u, 0 * u)), (2 * W, 130), ROCK, 22, 3); [b.patch(lambda u, v, s=s: (lambda e: np.stack([e[..., 0] - s * 20 * (u if s < 0 else 1 - u), e[..., 1], e[..., 2] - 130 * (1 - u if s < 0 else u)], -1))(P(np.full_like(u, 1. if s > 0 else 0.), v)), (130, H * .28), ROCK, 3, 5, solid='wall_nograb') for s in (-1, 1)]
    b.patch(lambda u, v: (lambda e: np.stack([e[..., 0], e[..., 1], e[..., 2] - 150 - 30 * v], -1))(P(1 - u, v) * [1, 1, 0] + [0, 0, D0 - 60]), (2 * W, H), ROCK, 14, 6, solid='wall_nograb')
    zf = 22; b.wall((-64, zf), (64, zf), 0, 190, ('marble', dict(pal='sea', row=20., wide=40.)), ((34, 0, 60, 100),)); [b.wall(*(((-64, 100), (-64, zf)) if s < 0 else ((64, zf), (64, 100))), 0, 190, ROCK) for s in (-1, 1)]; door_shell(b, (0, 0, zf), step=16); [b.disc((s * 46, 70, zf + 1), (0, 0, 1), 11, ('pane', dict(col=AQ)), sides=10, wear=0, dens=1.6, up=(0, 1, 0)) for s in (-1, 1)]; [b.lamp((s * 46, 70, zf + 26), (.3, .7, .7), 50, 1., False) for s in (-1, 1)]
    # the great fish over the door: the river goes in behind it and out of its mouth
    y = 196; F = ('marble', dict(pal='sea')); b.turned([(3, y + 78), (44, y + 66), (72, y + 34), (80, y), (74, y - 12)], FISH, 18, (0, 46)); b.turned([(74, y - 20), (66, y - 34), (30, y - 44), (2, y - 46)], F, 18, (0, 46)); b.tube([(-76, y - 10, 60), (-56, y - 14, 102), (0, y - 15, 126), (56, y - 14, 102), (76, y - 10, 60)], [7, 9, 10, 9, 7], CORAL, 8, up=(0, 1, 0)); b.turned([(73, y - 12), (73, y - 20)], 'black', 18, (0, 46), wear=0)
    for s in (-1, 1): d = unit(vec(s * .82, .25, .58)); c = vec(0, y + 28, 46) + d * [72, 40, 72]; blob(b, c, 19, F, 1., 12); b.disc(c + d * 17.5, d, 14, ('eye', dict(col='#e8b040', slit=.5)), sides=14, wear=0, dens=2., up=(0, 1, 0)); fan(b, (s * 74, y - 4, 40), 62, s * 64, -26, 60, ('shell', dict(pal=('#0c2440', '#1e4c78', '#3c80a8', '#7cbccc', '#d0f0ec'))), ribs=6, nu=12, nv=3)
    fan(b, (0, y + 60, 34), 66, 90, 0, 62, ('shell', dict(pal=('#4c2a30', '#9c4a50', '#d88470', '#f0b494', '#fff6e4'))), ribs=6, nu=12, nv=3)
    falls(b, (-44, 112), (44, 112), y - 14, 2, (0, 0, 14)); falls(b, (-40, 104), (40, 104), y - 14, 2, (0, 0, 6), speed=-13)
    for s in (-1, 1): e = s * 164; falls(b, (e - 26, 64), (e + 26, 58 if 0 else 64), 214, 2, (0, 0, 34)); falls(b, (e - 13, 80), (e + 13, 80), 206, 2, (0, 0, 28), speed=-14); [branch(b, (s * x, -4, z), (dx * s, 1, .1), l, r, 3, c) for x, z, dx, l, r, c in ((112, 128, .1, 24, 6, CORAL), (224, 104, .3, 28, 7, BLUEC))]; pearl_(b, s * 84, 11, 150, 12); [blob(b, (s * x, 4, z), r, ROCK, .8, 8, 5) for x, z, r in ((104, 112, 20), (206, 124, 24), (128, 150, 13))]; b.box(min(s * 92, s * 130), 0, 92, max(s * 92, s * 130), 40, 134)
    # pools at the foot; one walks in dry between them, more or less
    b.patch(lambda u, v: np.stack([(u - .5) * 420, 1.6 + 0 * u, 84 + 92 * v * (1 - .5 * (2 * u - 1) ** 2)], -1), (420, 92), ('water', dict(pal=('#0c3a4c', '#1c6078', '#3c90a4', '#7cc8cc', '#d8f8f4'))), 14, 2, wear=0, clear=True); return b
def sm_(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def lotus():
    """it opens in the morning. So does the door"""
    b = Build(309); LV = ('petal', dict(pal=('#0c3024', '#1e5c40', '#3c8a58', '#70b478', '#b8e0a0')))
    b.turned([(170, 6), (186, 12), (190, 9), (184, -2), (150, -6)], ('petal', dict(pal=('#0c3024', '#1e5c40', '#3c8a58', '#70b478', '#b8e0a0'))), 30, wob=lambda a, v: 1 + .02 * np.sin(7 * a)); b.turned([(1, 8), (60, 7), (120, 6.5), (172, 6)], ('petal', dict(pal=('#1c4a2c', '#2e6a3c', '#478a4c', '#6cae68', '#a4d490'))), 30, solid='ground', wear=.4)
    def petal(a, L, w, y0, lift, curl, skin=('petal', {}), n=(6, 10), r0=40):
        """from r0 out and up, its tip bent in or out"""
        def f(u, v, e=0.): x = (u - .5) * 2; q = v; o = r0 + L * (q * (1 - curl * q * .5)); h = y0 + lift * q ** 1.6 + e; wd = w * np.sin(np.pi * np.clip(.12 + .88 * q, 0, 1)) ** .7 * np.clip(1.02 - q ** 5, .03, 1); return (np.stack([x * wd, h + 26 * x ** 2 * (1 - q * .4), o - 12 * x ** 2 * q], -1)) @ yaw(a).T
        b.patch(lambda u, v: f(u, 1 - v), (2 * w, L * 1.25), skin, *n, wear=.3); b.patch(lambda u, v: f(1 - u, 1 - v, -3.), (2 * w, L * 1.25), skin, *n, wear=.3)
    for i in range(8): i in (0,) or petal(i * 45, 124, 56, 6, 74, .25)
    for i in range(8): i in (0, 7) or petal(i * 45 + 22.5, 104, 54, 10, 148, .7, r0=52)
    # the bud in the middle is the house
    b.turned([(2, 232), (7, 214), (26, 190), (60, 156), (82, 112), (86, 66), (74, 20), (68, 4)], ('petal', dict(pal=('#8a3a60', '#cc708c', '#eca8b0', '#fcdcd0', '#fffaf0'))), 24, solid='wall_nograb', us=np.unique(np.concatenate([np.linspace(0, 1, 25), [.415, .585]])), skip=((.415, .585, .53, 1),)); [b.tube([(np.sin(a) * r, y, np.cos(a) * r) for r, y in ((7, 216), (29, 190), (64, 156), (87, 112), (91, 66), (79, 20))], [1.5, 3, 4, 4, 4, 4], ('petal', dict(pal=('#7a2c54', '#b05074', '#d8849c', '#f0b8b8', '#ffe8e0'))), 6, up=(np.cos(a), 0, -np.sin(a))) for a in np.arange(6) * np.pi / 3 + np.pi / 6]
    b.wall((-42, 98), (42, 98), 6, 116, ('petal', {}), ((12, 0, 60, 100),)); [b.wall(*(((42, 98), (42, 40)) if s > 0 else ((-42, 40), (-42, 98))), 6, 116, ('petal', {})) for s in (-1, 1)]; b.flat((-42, 116, 30), (84, 0, 0), (0, 0, 68), ('petal', {})); door_shell(b, (0, 6, 98), step=10); petal(0, 60, 58, 118, 26, .1, r0=62)
    for a in (72, -72, 128, -128): q = np.radians(a); round_window(b, (np.sin(q) * 87, 86, np.cos(q) * 87), a, 14, 'drift', '#ffd070')
    for i in range(9): a = i * 2.4; r = 14 + i * 2; b.tube([(np.sin(a) * r * 1.5, 262 - i * 3, np.cos(a) * r * 1.5), (np.sin(a) * r * .8, 236 - i * 2, np.cos(a) * r * .8), (0, 200, 0)], [1.6, 1.4, 1.6], ('petal', dict(pal=GOLD)), 5, up=(0, 0, 1)); blob(b, (np.sin(a) * r * 1.5, 264 - i * 3, np.cos(a) * r * 1.5), 4.4, ('glowcap', {}), sides=7, n=5, wear=0)
    b.lamp((0, 268, 60), (.35, .6, .5), 90, 1., False); [b.lamp((np.sin(a) * 120, 40, np.cos(a) * 120), (.42, .30, .26), 70, .8, False) for a in (1.2, -1.2)]; [pearl_(b, x, 14, z, 8) for x, z in ((52, 140), (-52, 140))]; b.box(-80, 0, -70, 80, 120, 40) if 0 else None; return b
def corals(seed=1, s=1., n=4):
    b = Build(seed); C = [CORAL, BLUEC, ('coral', dict(pal=('#4a3410', '#a0702c', '#dca850', '#f4d88c', '#fff8d8')))]
    for i in range(n): a = i * 2.4 + seed; r = 0 if not i else 26 * s; branch(b, (np.sin(a) * r, -5, np.cos(a) * r), (np.sin(a) * .35 * (i > 0), 1, np.cos(a) * .35 * (i > 0)), s * (34 if not i else b.r.uniform(17, 27)), s * (8.5 if not i else 5.5), 3 if not i else 2, C[(seed + i) % 3])
    b.box(-16 * s, 0, -16 * s, 16 * s, 60 * s, 16 * s); return b
def shells(seed=1, s=1.):
    """what the water leaves behind"""
    b = Build(seed); fan(b, (0, -4, 0), 62 * s, 0, 14, skin=('shell', dict(pal=[('#4c2a30', '#9c6460', '#d8a48c', '#f0d4b4', '#fff6e4'), ('#2c3450', '#5c6c9c', '#98acd0', '#ccd8ec', '#ffffff')][seed % 2])), nu=16, nv=4); P = []; [P.extend([(20 * s * (1 - i / 6) + .5, 70 * s * i / 6), (15 * s * (1 - i / 6) + .3, 70 * s * (i + .75) / 6)]) for i in range(6)]; c = Build(seed); c.turned([(.5, 72 * s)] + P[::-1], ('nautilus', {}), 11, wob=lambda a, v: 1 + .05 * np.sin(4 * a + v * 30)); t = np.radians(68); T = np.array([[1, 0, 0], [0, np.cos(t), -np.sin(t)], [0, np.sin(t), np.cos(t)]]); [b.charts.append(x.moved(yaw(70) @ T, vec(-38 * s, 14 * s, 24 * s))) for x in c.charts]; pearl_(b, 26 * s, 9 * s, 20 * s, 10 * s); b.box(-46 * s, 0, -14 * s, 46 * s, 50 * s, 14 * s); return b
def pearllamp(high=74):
    b = Build(315); b.tube([(0, high, 0), (5, high * .6, 0), (-3, high * .3, 0), (0, -4, 0)], [5, 4.6, 6, 12], CORAL, 8, solid='wall_nograb'); [b.tube([(np.sin(a) * 17, high + 14, np.cos(a) * 17), (np.sin(a) * 14, high + 1, np.cos(a) * 14), (0, high - 8, 0)], [1.5, 3, 4], CORAL, 6, up=(0, 0, 1)) for a in np.arange(5) * 1.2566]; pearl_(b, 0, high + 13, 0, 14, 1.); return b.lamp((0, high + 10, 30), (.42, .86, .86), 100, 1.1)
def waterfall(seed=1, w=90, h=330):
    """a stretch of cliff with a river coming over it"""
    b = Build(seed); W = w * 1.35; ro = lambda P: 13 * noise(P, (80, 46, 80), 3, seed) + 4 * noise(P, 24, 2, seed + 1); D = 90
    for a in (0,): P = lambda u, v: (lambda c, o: c + np.stack([o * .3 * np.sign(c[..., 0]), .3 * o, o], -1))(*(lambda c: (c, ro(c)))(np.stack([(u - .5) * 2 * W, h * (1 - v) + 26 * np.abs(2 * u - 1) ** 2 * (1 - v), 20 - 34 * (1 - v) + 26 * np.clip(np.abs(2 * u - 1) - .62, 0, 1) * 2 - 90 * np.clip(np.abs(2 * u - 1) - .86, 0, 1) * 4], -1))); b.patch(P, (2 * W, h), ROCK, 16, 9, solid='wall_nograb'); b.patch(lambda u, v: P(1 - u, 0 * u) - v[..., None] * vec(0, 26, D), (2 * W, D), ROCK, 16, 2)
    falls(b, (-w / 2, 8), (w / 2, 8), h - 4, 0, (0, 0, 40)); falls(b, (-w * .3, 20), (w * .26, 20), h - 10, 0, (0, 0, 40), speed=-14); [blob(b, (x, 4, z), r, ROCK, .8, 8, 5) for x, z, r in ((-w * .6, 62, 22), (w * .55, 66, 18), (w * .1, 74, 11), (-w * .2, 78, 9))]; return b
