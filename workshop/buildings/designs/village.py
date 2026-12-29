"""Houses for a village in green hills."""
from buildings.parts import *
def frame_wall(b, a, c, y0, y1, posts, skin='plaster', holes=(), gable=0., braces=(), wood='dark', th=9, mid=None, **k):
    """plaster between timbers, from a to c (x, z). posts: how far along they stand; braces: (from along, up, to along, up)"""
    b.wall(a, c, y0, y1, skin, holes, gable, **k); A, C = vec(a[0], 0, a[1]), vec(c[0], 0, c[1]); L = np.linalg.norm(C - A); t = (C - A) / L; n = np.cross(vec(0, 1, 0), t) * -1; n = np.cross(t, vec(0, 1, 0)); g = lambda x, y, o=1.5: tuple(A + t * x + vec(0, y, 0) + n * o); q = dict(pal=wood)
    for x in posts: b.beam(g(x, y1), g(x, y0), th, 7, n, bend=0, n=2, **q)
    for y in (y0 + th / 2, y1 - th / 2) + ((mid,) if mid else ()): b.beam(g(-2, y, 2), g(L + 2, y, 2), th, 7, (0, 1, 0), **q)
    for x0, u0, x1, u1 in braces: b.beam(g(x0, u0, 1), g(x1, u1, 1), th - 2, 6, n, ends=(0, 0), **q)
    if gable: b.beam(g(L / 2, y1 + gable - 6, 1.5), g(L / 2, y1, 1.5), th, 7, n, **q)
    return b
def gable_roof(b, W, D, y, rise, skin, over=(20, 24), thick=8, sag=6., kick=5., drop=None, **k):
    """its ridge along x: W half as long as the house, D half as deep, y where the walls end"""
    ox, oz = over; X = W + ox; Z = D + oz; y = y + kick + .3 * sag - thick * .3; e = y - rise * oz / D; R = y + rise + thick
    b.roof((-X, R, 0), (X, R, 0), (-X, e + thick, Z), (X, e + thick, Z), skin, thick, sag, kick, **k); b.roof((X, R, 0), (-X, R, 0), (X, e + thick, -Z), (-X, e + thick, -Z), skin, thick, sag, kick, **k); return b
def cottage():
    b = Build(11); W, D, H, G = 146, 104, 134, 92
    plinth = lambda a, c, holes=(): b.wall(a, c, 0, 24, 'rubble', holes, size=(26, 15, 26), pal='grey')
    P = dict(bare=.13, under='wattle'); door = -44
    # the stone it stands on, a little further out than the walls
    o = 5; plinth((-W - o, D + o), (door - 30, D + o)); plinth((door + 30, D + o), (W + o, D + o)); plinth((W + o, D + o), (W + o, -D - o)); plinth((W + o, -D - o), (-W - o, -D - o)); plinth((-W - o, -D - o), (-W - o, D + o))
    for x0, x1, z0, z1 in ((-W - o, door - 30, D - 1, D + o), (door + 30, W + o, D - 1, D + o), (-W - o, W + o, -D - o, -D + 1), (-W - o, -W + 1, -D, D), (W - 1, W + o, -D, D)): b.flat((x0, 24, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), 'rubble', pal='grey')
    dx = door + W; frame_wall(b, (-W, D), (W, D), 0, H, (4, dx - 36, dx + 36, 2 * W - 72, 2 * W - 4), holes=((dx - 30, 0, 60, 100),), braces=((2 * W - 72, 90, 2 * W - 100, H - 8), (dx + 38, 92, dx + 62, H - 8)), **P)
    frame_wall(b, (W, D), (W, -D), 0, H, (4, D, 2 * D - 4), gable=G, braces=((8, 84, 40, H - 6), (2 * D - 8, 84, 2 * D - 40, H - 6)), **P); frame_wall(b, (-W, -D), (-W, D), 0, H, (4, D, 2 * D - 4), gable=G, braces=((8, 84, 40, H - 6), (2 * D - 8, 84, 2 * D - 40, H - 6)), **P); frame_wall(b, (W, -D), (-W, -D), 0, H, (4, 2 * W / 3, 4 * W / 3, 2 * W - 4), **P)
    b.frame((door, 0, D)); framed(b, thick=8, sill=0); b.frame(); b.doorway((door, 0, D)); b.flat((door - 44, 3, D + 34), (88, 0, 0), (0, -3, 0), 'ashlar', solid='stone'); b.flat((door - 44, 3, D), (88, 0, 0), (0, 0, 34), 'ashlar', solid='stone')
    window(b, (44, 44, D), 0, 44, 42, shutters=('paint', dict(col='#4c7468')), box_='#d8506a'); window(b, (W, 46, 44), 90, 32, 38, shutters=('paint', dict(col='#4c7468'))); window(b, (-W, 46, 40), -90, 32, 38, shutters=('paint', dict(col='#4c7468'))); round_window(b, (W, H + 30, 22), 90, 12); window(b, (30, 50, -D), 180, 32, 34)
    gable_roof(b, W, D, H, G, 'shingles', pal='clay', row=17., wide=12., round_=.3, sag=9.)
    for s in (-1, 1):        # rafters under the eaves
        for x in np.linspace(-W - 8, W + 8, 9): b.beam((x, H - 5, s * (D - 4)), (x, H - 27, s * (D + 20)), 6, 6, ends=(0, 1), pal='dark')
        for z in (-1, 1): b.beam((s * (W + 21), H + G + 5, 0), (s * (W + 21), H - 17, z * (D + 23)), 5, 12, (0, 1, 0), pal='dark', bend=4)
    # a dormer, a porch over the door, the chimney
    b.frame((52, 0, 0)); zf = 62; b.wall((-24, zf), (24, zf), H + 22, H + 58, 'plaster', gable=24, solid=None, bare=.1); window(b, (0, H + 27, zf), 0, 24, 26)
    for s in (-1, 1): b.wall((24, zf) if s > 0 else (-24, 0), (24, 0) if s > 0 else (-24, zf), H + 10, H + 58, 'plaster', solid=None, bare=.1); b.beam((s * 23, H + 58, zf + 1), (s * 23, H + 20, zf + 1), 6, 5, (0, 0, 1), pal='dark')
    b.roof((0, H + 84, -10), (0, H + 84, zf + 12), (-34, H + 52, -10), (-34, H + 52, zf + 12), 'shingles', 5, pal='clay', row=15., wide=11., round_=.3, nu=2, nv=2); b.roof((0, H + 84, zf + 12), (0, H + 84, -10), (34, H + 52, zf + 12), (34, H + 52, -10), 'shingles', 5, pal='clay', row=15., wide=11., round_=.3, nu=2, nv=2); b.frame()
    b.roof((door - 50, 146, D + 2), (door + 50, 146, D + 2), (door - 54, 118, D + 44), (door + 54, 116, D + 44), 'shingles', 5, pal='clay', row=15., wide=12., round_=.3, nu=3, nv=2, solid=None)
    for s in (-1, 1): b.beam((door + s * 46, 114, D + 38), (door + s * 46, 74, D + 4), 6, 6, (0, 0, 1), pal='dark')
    lantern(b, (door + 41, 112, D + 26), 8, .8); chimney(b, -78, -34, H + 20, H + G + 44, 42, 36, pots=2)
    woodpile(b, 72, W - 2, D + 24, 4); barrel(b, -W + 18, D + 22); pot(b, -W + 44, D + 18, 0, .8); tufts(b, [(-W - 9, 0, D + 9), (door - 48, 0, D + 9)], 9); tufts(b, [(door + 50, 0, D + 9), (W + 9, 0, D + 10), (W + 9, 0, -D - 9), (-W - 9, 0, -D - 9), (-W - 9, 0, D + 9)], 60)
    return b
def inn():
    """two storeys and a half; the upper one reaches out over the street"""
    b = Build(13); W, D, H, J, H2, G = 176, 112, 128, 18, 112, 122; door = 0; P = dict(bare=.10, under='wattle'); k = dict(pal='warm', row=22., wide=42.)
    b.wall((-W, D), (W, D), 0, H, 'ashlar', ((W - 30, 0, 60, 100),), **k); b.wall((W, D), (W, -D), 0, H, 'ashlar', **k); b.wall((W, -D), (-W, -D), 0, H, 'ashlar', **k); b.wall((-W, -D), (-W, D), 0, H, 'ashlar', **k)
    b.frame((0, 0, D)); framed(b, thick=13, out=8, deep=14, lintel=8); b.frame(); b.doorway((0, 0, D), step=16); b.frame((0, 0, D)); steps(b, 100, 1, 6, 40, pal='warm'); b.frame()
    for x in (-112, 112): window(b, (x, 40, D), 0, 58, 48)
    window(b, (W, 42, 30), 90, 40, 44); window(b, (-W, 42, 30), -90, 40, 44)
    # the jetty: joists, then the timbered floor on them
    w, d = W + J, D + J; b.flat((-w, H, d), (2 * w, 0, 0), (0, 0, -2 * d), 'planks', along='v', pal='dark')
    for x in np.linspace(-w + 8, w - 8, 15): b.beam((x, H - 5, D - 8), (x, H - 5, d + 5), 9, 10, ends=(0, 1), pal='dark')
    for x in (-W + 6, -62, 62, W - 6): b.beam((x, H - 8, d - 2), (x, H - 44, D + 3), 9, 9, (0, 0, 1), pal='dark')
    y0, y1 = H, H + H2; f = lambda *a, **q: frame_wall(b, *a, **{**P, **q}); X = 2 * w; ps = [5, X * .2, X * .4, X * .6, X * .8, X - 5]; br = lambda *i: [(ps[a] + 4, y0 + 8, ps[a + 1] - 4, y1 - 8) if s else (ps[a] + 4, y1 - 8, ps[a + 1] - 4, y0 + 8) for a, s in i]
    f((-w, d), (w, d), y0, y1, ps, braces=br((0, 0), (4, 1), (2, 1), (2, 0))); f((w, -d), (-w, -d), y0, y1, ps, braces=br((0, 0), (4, 1))); X = 2 * d; ps = [5, X * .33, X * .66, X - 5]; f((w, d), (w, -d), y0, y1, ps, gable=G, braces=br((0, 0), (2, 1))); f((-w, -d), (-w, d), y0, y1, ps, gable=G, braces=br((0, 0), (2, 1)))
    for x in (-w * .4, w * .4): window(b, (x, y0 + 30, d), 0, 40, 50, shutters=('paint', dict(col='#8a3a2c')), box_='#e0b040')
    for s in (-1, 1): window(b, (s * w, y0 + 30, 0), s * 90, 40, 48, shutters=('paint', dict(col='#8a3a2c'))); window(b, (s * w, y1 + 26, 0), s * 90, 30, 38)
    gable_roof(b, w, d, y1, G, 'shingles', pal='slate', row=16., wide=13., over=(22, 22), sag=11., kick=9.)
    for s in (-1, 1):
        for z in (-1, 1): b.beam((s * (w + 23), y1 + G + 5, 0), (s * (w + 23), y1 - 14, z * (d + 21)), 5, 14, (0, 1, 0), pal='dark', bend=8)
    for x in (-96, 96):        # dormers
        b.frame((x, 0, 0)); zf = 84; b.wall((-27, zf), (27, zf), y1 + 30, y1 + 74, 'plaster', gable=26, solid=None, bare=.05); window(b, (0, y1 + 40, zf), 0, 27, 32)
        for s in (-1, 1): b.wall(*(((27, zf), (27, -4)) if s > 0 else ((-27, -4), (-27, zf))), y1 + 16, y1 + 74, 'plaster', solid=None, bare=.05); b.beam((s * 26, y1 + 74, zf + 1), (s * 26, y1 + 28, zf + 1), 6, 5, (0, 0, 1), pal='dark'); p = [(0, y1 + 106, -12), (0, y1 + 106, zf + 12), (-38 * -s, y1 + 66, -12), (-38 * -s, y1 + 66, zf + 12)]; p = p if s < 0 else [p[1], p[0], p[3], p[2]]; b.roof(*p, 'shingles', 5, pal='slate', row=15., wide=12., nu=2, nv=2)
        b.frame()
    chimney(b, -128, -46, y1 + 20, y1 + G + 58, 46, 40, 'ashlar', 'warm', 3, row=13., wide=26.); chimney(b, W + 20, -70, 0, y1 + G + 40, 40, 52, 'rubble', 'warm', 1)
    # the sign: a pot of something hot
    b.beam((-52, H + 8, d), (-52, H + 8, d + 58), 6, 7, pal='dark'); b.beam((-52, H - 14, d + 2), (-52, H + 6, d + 36), 4, 4, pal='dark'); [b.beam((-52, H + 5, d + z), (-52, H - 6, d + z), 1.4, skin='iron') for z in (16, 50)]; b.beam((-52, H - 6, d + 33), (-52, H - 46, d + 33), 5, 44, (0, 0, 1), ('sign', dict(what='mug')), dens=1.6)
    lantern(b, (46, H - 10, D + 14), 6); lantern(b, (-46, H - 10, D + 14), 6); [barrel(b, x, D + 26, 0, s) for x, s in ((-150, 1.), (-120, .9))]; barrel(b, -136, D + 27, 34, .75); crate(b, 142, D + 30, 0, 28, 14); crate(b, 112, D + 26, 0, 22, -9); b.beam((62, 17, D + 26), (92, 17, D + 26), 18, 5, pal='oak', solid='wood'); [b.beam((x, 15, D + 26), (x, 0, D + 26), 5, 14, (0, 0, 1), pal='oak') for x in (66, 88)]
    tufts(b, [(W + 4, 0, D), (W + 4, 0, -D - 4), (-W - 4, 0, -D - 4), (-W - 4, 0, D)], 40); return b
def windmill():
    """a stone tower with a wooden head; its sails go round"""
    b = Build(17); H = 300; rr = lambda a, v: np.interp(v, [0, 1], [74, 118]) * (1 + .012 * np.sin(4 * a)); us = np.unique(np.concatenate([np.linspace(0, 1, 21), [.5 - .047, .5 + .047]])); top = 1 - 100 / H; vs = np.unique(np.append([0, .2, .4, .8, 1], top)); b.tube([(0, H, 0), (0, 0, 0)], rr, 'rubble', rough=lambda P: 1.6 * noise_(P, 40, 6), us=us, vs=vs, skip=((.5 - .05, .5 + .05, top - .01, 1),), solid='wall_nograb', size=(34, 21, 34), pal='grey')
    z = 104; b.frame((0, 0, z)); framed(b, thick=15, out=12, deep=20, skin=('ashlar', dict(pal='warm', row=19.)), lintel=2); b.frame(); b.doorway((0, 0, z + 2), step=22); b.frame((0, 0, z + 10)); steps(b, 96, 2, 5, 22, pal='warm'); b.frame()
    for a, y in ((0, 148), (-90, 90), (90, 200), (180, 120), (-60, 214)): q = np.radians(a); d = rr(q, np.array(1 - y / H)) - .5; window(b, (np.sin(q) * d, y, np.cos(q) * d), a, 28, 36)
    b.turned([(76, H + 2), (112, H - 4), (113, H - 12), (76, H - 12)], ('planks', dict(along='u', pal='dark')), 20, solid='wood'); [b.beam((np.sin(a) * 108, H - 14, np.cos(a) * 108), (np.sin(a) * 80, H - 44, np.cos(a) * 80), 7, pal='dark') for a in np.arange(12) * np.pi / 6]        # the gallery
    for a in np.arange(12) * np.pi / 6: b.beam((np.sin(a) * 106, H + 30, np.cos(a) * 106), (np.sin(a) * 106, H, np.cos(a) * 106), 5, pal='oak'); c = a + np.pi / 6; b.beam((np.sin(a) * 106, H + 28, np.cos(a) * 106), (np.sin(c) * 106, H + 28, np.cos(c) * 106), 4, 5, pal='oak')
    b.turned([(3, H + 128), (26, H + 118), (52, H + 92), (72, H + 58), (80, H + 26), (76, H)], ('shingles', dict(pal='wood', row=17., wide=13., round_=.4)), 18, solid='wood'); b.beam((0, H + 126, 0), (0, H + 158, 0), 3, skin='iron'); b.beam((-16, H + 146, 0), (20, H + 146, 0), 2, 9, skin='iron')
    b.beam((0, H + 58, 30), (0, H + 58, 104), 20, pal='dark'); s = Build(18)        # its axle, and what turns on it
    s.tube([(0, 0, 12), (0, 0, -8)], 15, 'timber', 8, up=(0, 1, 0), caps=(1, 1), pal='dark')
    for i in range(4):
        t = i * np.pi / 2 + .5; u = vec(np.sin(t), np.cos(t), 0); v = vec(u[1], -u[0], 0); q = lambda a, c, z=0.: u * a + v * c + vec(0, 0, z); s.beam(q(206, 0, 2), q(4, 0, 2), 8, 8, (0, 0, 1), pal='oak', taper=1.4)
        for a in np.arange(46, 206, 20.): s.beam(q(a, -3, 2), q(a, 46, 2 + (206 - a) * .05), 3, 3, (0, 0, 1), pal='oak')
        for c in (23, 45): s.beam(q(204, c, 2), q(46, c, 4 + c * .1), 3, 3, (0, 0, 1), pal='oak')
        for f in (1, -1): A, B, C, E_ = q(200, 2, 5), q(200, 45, 6), q(58, 45, 12), q(58, 2, 6); (s.four(A, B, C, E_, ('cloth', dict(cols=('#d8c8a4',), dirt=.8)), wear=0) if f > 0 else s.four(B, A, E_, C, ('cloth', dict(cols=('#d8c8a4',), dirt=.8)), wear=0))
    b.mover('sails', s, (0, H + 58, 108), 'spin', speed=26); lantern(b, (0, 122, z + 24), 6, .8); [b.tube([(x, 34, zz), (x, 20, zz), (x, 0, zz)], [5, 15, 14], ('cloth', dict(cols=('#b49a6c',), dirt=.9)), 8, caps=(1, 0), cap='cloth', cols=('#b49a6c',)) for x, zz in ((74, 104), (98, 92), (86, 122))]; b.box(60, 0, 84, 110, 34, 132)
    a = np.radians(np.linspace(34, 326, 24)); tufts(b, np.stack([np.sin(a) * 126, 0 * a, np.cos(a) * 126], -1), 44, spread=7); return b
