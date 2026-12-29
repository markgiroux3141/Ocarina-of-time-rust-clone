"""Houses for people who live among very old trees."""
from buildings.parts import *
from land import noise
def roots(b, R, n, seed, long=(60, 110), high=(46, 80), th=(17, 25), miss=(), **k):
    """roots from a trunk of that radius, going into the ground. miss: angles kept free"""
    r = np.random.default_rng(seed)
    for i in range(n):
        a = 360 * (i + r.uniform(-.22, .22)) / n
        if any(abs((a - m + 180) % 360 - 180) < w for m, w in miss): continue
        L, h, t = r.uniform(*long), r.uniform(*high), r.uniform(*th); q = np.radians(a); d = vec(np.sin(q), 0, np.cos(q)); s = vec(np.cos(q), 0, -np.sin(q)); w = r.uniform(-14, 14); f = np.array([(-.22, 1.15), (.02, .82), (.22, .46), (.48, .20), (.76, .02), (1.04, -.16)]); P = [d * (R + L * x) + vec(0, h * y, 0) + s * w * x * x for x, y in f]
        b.tube(P, np.array([1.05, 1., .82, .62, .44, .2]) * t, 'bark', 7, up=(0, 1, 0), solid='wall', **k)
    return b
def portal(b, R, w=60, h=100, deep=40, wood='dark', arch=True):
    """a doorway that stands out of a round wall: two posts, a lintel with a peak and a little roof of bark. The wall's face is at z = R"""
    z0, z1 = R - 26, R + deep; o = w / 2 + 9
    for s in (-1, 1):
        b.beam((s * o, h + 12, z1 - 7), (s * o * 1.05, -4, z1 - 5), 18, 18, (0, 0, 1), pal=wood, n=2); a = [(s * (w / 2), z1 - 8), (s * (w / 2), z0)]
        b.flat((s * (o + 6), h + 8, z1 - 12) if s > 0 else (s * (o + 6), h + 8, z0), (0, 0, z0 - z1 + 12) if s > 0 else (0, 0, z1 - z0 - 12), (0, -h - 8, 0), ('planks', dict(wide=12)), solid='wall_nograb')
        b.flat((s * w / 2, h, z0) if s > 0 else (s * w / 2, h, z1), (0, 0, z1 - z0) if s > 0 else (0, 0, z0 - z1), (0, -h, 0), 'gloom', solid='wall_nograb')
    b.flat((-w / 2, h, z1 - 4), (w, 0, 0), (0, 0, z0 - z1), 'gloom'); b.flat((-w / 2, .6, z0), (w, 0, 0), (0, 0, z1 - z0), 'planks', along='u', solid='wood')
    b.beam((-o - 14, h + 9, z1 - 6), (o + 14, h + 9, z1 - 6), 20, 18, (0, 1, 0), pal=wood, bend=-7, n=4); return b
def stump():
    """what's left of an oak that was here before anyone, hollowed out"""
    b = Build(21); R = 118; H = 196; rr = lambda a, v: R * (1 + .30 * np.clip(v - .55, 0, 1) ** 1.5 * 1.9) * (1 + .055 * np.sin(3 * a + 1) + .035 * np.sin(5 * a)) * (1 + .05 * np.cos(np.pi * v)); rough = lambda P: 6.5 * noise(P, (62, 260, 62), 3, 5)
    us = np.unique(np.concatenate([np.linspace(0, 1, 21), [.5 - .048, .5 + .048]])); vs = np.array([0, .14, .3, .46, .54, .7, .85, 1.]); top = 1 - 108 / H; vs = np.unique(np.append(vs[np.abs(vs - top) > .03], top)); b.tube([(0, H, 0), (0, 0, 0)], rr, 'bark', 20, rough=rough, us=us, vs=vs, skip=((.5 - .05, .5 + .05, top - .01, 1),), solid='wall_nograb', deep=1.1)
    b.disc((0, H - 6, 0), (0, 1, 0), lambda a: rr(a, 0 * a) + 3, 'sawn', sides=20, solid='wood', pal='pale')
    roots(b, R * .98, 9, 3, long=(58, 105), miss=((0, 34),)); portal(b, R, deep=34); b.doorway((0, 0, R - 24), open_=True, step=66)
    # the hat of bark shingles, not quite straight
    tilt = vec(.10, 1, .05); hat = lambda P: 5 * noise(P, (80, 60, 80), 2, 9); b.turned([(3, H + 128), (12, H + 112), (30, H + 88), (62, H + 56), (102, H + 26), (146, H + 1), (164, H - 13)], ('shingles', dict(pal='bark', row=22., wide=17., ragged=1.6, round_=.55, uneven=.30)), 20, (0, 0), rough=hat, solid='wood', wob=lambda a, v: 1 + .04 * np.sin(3 * a + 2) * v)
    b.turned([(164, H - 13), (163, H - 21), (120, H - 4), (100, H + 2)], ('planks', dict(pal='dark', along='u', wide=9.)), 20, (0, 0), rough=hat, wob=lambda a, v: 1 + .04 * np.sin(3 * a + 2)); [b.beam((np.sin(a) * 104, H - 22, np.cos(a) * 104), (np.sin(a) * 152, H - 14, np.cos(a) * 152), 8, 8, pal='dark') for a in np.arange(14) * 2 * np.pi / 14 + .2]
    b.tube([(0, H + 118, 0), (4, H + 138, 2), (14, H + 158, 4), (30, H + 170, 4), (46, H + 172, 2)], [9, 7, 5.5, 3.6, 1.2], 'bark', 7, up=(0, 0, 1)); [b.card((x, y, 3), 26, 44, t, 'frond', lean=l) for x, y, t, l in ((46, 172, 30, 55), (44, 173, -60, 40), (30, 171, 100, 60), (22, 166, 200, 50))]
    # windows where knots were, a stovepipe, a lantern, what grows on it
    for a, y, r in ((-52, 104, 17), (48, 118, 15), (118, 100, 17), (-128, 120, 15)): q = np.radians(a); d = rr(q, np.array(1 - y / H)) + 10; round_window(b, (np.sin(q) * d, y, np.cos(q) * d), a, r)
    b.tube([(92, H - 70, -34), (140, H - 62, -50), (152, H - 44, -54), (152, H + 40, -54), (152, H + 62, -54)], [9, 9, 9, 9, 9], 'iron', 8, up=(0, 1, 0)); b.lathe([(2, H + 80), (17, H + 68)], 'iron', 8, (152, -54)); lantern(b, (0, 101, R + 40), 2, .8)
    for a, y, r in ((-24, 74, 21), (-30, 54, 26), (-19, 40, 15), (66, 60, 24), (74, 42, 17), (160, 84, 26), (171, 62, 20)):        # shelf fungus
        q = np.radians(a); d = rr(q, np.array(1 - y / H)) - 2; c = vec(np.sin(q) * d, y, np.cos(q) * d); b.turned([(1, y + r * .30), (r * .6, y + r * .24), (r, y + r * .04)], ('cap', dict(spots=0, pal=('#3a1c0a', '#7a4318', '#b87430', '#dba660', '#f2dcae'))), 10, (c[0], c[2])); b.turned([(r, y + r * .04), (r * .9, y - 2), (2, y - 5)], ('gills', dict(n=46)), 10, (c[0], c[2]))
    for a in np.arange(26) * 360 / 26: q = np.radians(a); b.card((np.sin(q) * 163, H - 15, np.cos(q) * 163), 44, b.r.uniform(20, 58), a, 'vines') if abs((a + 180) % 360 - 180) > 24 else None
    a = np.radians(np.linspace(24, 336, 24)); tufts(b, np.stack([np.sin(a) * (R + 38), 0 * a, np.cos(a) * (R + 38)], -1), 46, spread=16); return b
def small_toadstool(b, x, z, h, r, y=0., lean=(0, 0), pal=None, spots=1.):
    k = dict(spots=spots, **(dict(pal=pal) if pal else {})); X, Z = x + lean[0], z + lean[1]; b.tube([(X, y + h, Z), (x + lean[0] * .4, y + h * .5, z + lean[1] * .4), (x, y - 4, z)], [r * .20, r * .22, r * .32], 'stalk', 8); b.turned([(1, y + h + r * .62), (r * .5, y + h + r * .52), (r * .85, y + h + r * .22), (r, y + h - r * .05)], ('cap', k), 12, (X, Z)); b.turned([(r, y + h - r * .05), (r * .7, y + h - r * .02), (r * .18, y + h + r * .06)], ('gills', dict(n=40)), 12, (X, Z)); return b
def toadstool():
    """one toadstool, grown for a hundred years and then moved into"""
    b = Build(31); H = 150; rr = lambda a, v: np.interp(v, [0, .3, .62, .85, 1], [74, 82, 104, 116, 122]) * (1 + .03 * np.sin(2 * a + 1) + .02 * np.sin(5 * a)); top = 1 - 108 / H; us = np.unique(np.concatenate([np.linspace(0, 1, 21), [.5 - .052, .5 + .052]])); vs = np.unique(np.append(np.linspace(0, 1, 8), top)); vs = vs[(np.abs(vs - top) > .05) | (vs == top)]
    b.tube([(0, H, 0), (0, 0, 0)], rr, 'stalk', rough=lambda P: 3 * noise(P, (50, 200, 50), 2, 6), us=us, vs=vs, skip=((.5 - .054, .5 + .054, top - .01, 1),), solid='wall_nograb')
    R = 218; wob = lambda a, v: 1 + (.035 * np.sin(3 * a + .6) + .02 * np.sin(5 * a)) * v; rf = lambda P: 5 * noise(P, 90, 2, 8); b.turned([(2, H + 152), (46, H + 147), (92, H + 130), (138, H + 100), (178, H + 58), (204, H + 18), (218, H - 16), (212, H - 26)], 'cap', 24, rough=rf, solid='wood', wob=wob); b.turned([(212, H - 26), (190, H - 10), (130, H + 4), (74, H + 2)], ('gills', dict(n=130)), 24, rough=rf, wob=wob, solid='wall_nograb')
    b.turned([(80, H - 18), (100, H - 30), (118, H - 48), (124, H - 58)], ('stalk', dict(pal=('#6a5636', '#a48c60', '#d2bd90', '#eadcb6', '#faf3de'))), 20, wob=lambda a, v: 1 + .06 * np.sin(7 * a) * v); b.turned([(124, H - 58), (106, H - 46), (84, H - 34)], ('gills', dict(n=70)), 20, wob=lambda a, v: 1 + .06 * np.sin(7 * a) * (1 - v))        # its collar
    portal(b, 106, deep=46, wood='oak'); b.doorway((0, 0, 82), open_=True, step=72)
    for a, y in ((-58, 60), (62, 62), (140, 66), (-140, 58)): q = np.radians(a); d = rr(q, np.array(1 - y / H)) + 5; round_window(b, (np.sin(q) * d, y, np.cos(q) * d), a, 16, 'oak')
    # two windows look out of the cap, each under a lid
    for a in (-34, 36):
        q = np.radians(a); d = 160; c = vec(np.sin(q) * d, H + 62, np.cos(q) * d); M = yaw(a); b.tube([c + M @ vec(0, 2, 18), c + M @ vec(0, 4, -40)], [22, 26], 'timber', 10, up=(0, 1, 0), pal='oak'); round_window(b, c + M @ vec(0, 2, 19), a, 16, 'oak'); b.tube([c + M @ vec(0, 5, 31), c + M @ vec(0, 9, 16), c + M @ vec(0, 9, -8), c + M @ vec(0, -2, -70)], [27, 30, 30, 22], ('cap', dict(spots=0)), 9, up=(0, 1, 0), arc=(-105, 105)); b.tube([c + M @ vec(0, 4, 30), c + M @ vec(0, 9, -46)], [25, 28], 'timber', 9, up=(0, 1, 0), arc=(-105, 105), inward=True, pal='oak')
    b.tube([(-84, H + 200, -58), (-80, H + 168, -56), (-92, H + 140, -58), (-84, H + 96, -56)], [13, 12, 13, 15], ('rubble', dict(size=(15, 11, 15), pal='warm')), 9, solid='wall_nograb'); b.lathe([(16, H + 206), (16, H + 197)], ('rubble', dict(size=(15, 11, 15), pal='warm')), 9, (-84, -58)); b.disc((-84, H + 205.5, -58), (0, 1, 0), 15.5, 'black', sides=9)
    for x, z, h, r, l in ((166, 66, 62, 44, (12, 6)), (196, 26, 34, 27, (10, 0)), (150, 108, 24, 19, (4, 6)), (-172, 48, 46, 36, (-10, 4)), (-150, 92, 26, 20, (-3, 5)), (-60, -168, 54, 40, (0, -8))): small_toadstool(b, x, z, h, r, lean=l); b.box(x - 7, 0, z - 7, x + 7, h, z + 7)
    lantern(b, (0, 101, 146), 2, .8); lantern(b, (-118, H - 8, 132), 26, 1.); lantern(b, (124, H - 8, 128), 18, 1.); b.flat((-40, 2.5, 150), (80, 0, 0), (0, 0, 44), 'planks', along='u', solid='wood'); b.flat((-40, 2.5, 194), (80, 0, 0), (0, -3, 0), 'timber', along='u')
    a = np.radians(np.linspace(26, 334, 24)); tufts(b, np.stack([np.sin(a) * 134, 0 * a, np.cos(a) * 134], -1), 50, spread=12); return b
def perch():
    """a hut among the branches, with a ladder up to it"""
    b = Build(41); Y = 176; path = [(16, 470, -34), (10, 400, -30), (2, 300, -28), (-2, 200, -30), (0, 100, -30), (0, 0, -30)]; rr = lambda a, v: np.interp(v, [0, .2, .45, .7, .88, 1], [24, 36, 43, 50, 60, 80]) * (1 + .07 * np.sin(3 * a) + .04 * np.sin(5 * a + 1)); b.tube(path, rr, 'bark', 14, vs=np.linspace(0, 1, 12), rough=lambda P: 4 * noise(P, (40, 160, 40), 2, 5), solid='wall_nograb', deep=1.1); b.frame((0, 0, -30)); roots(b, 66, 8, 8, long=(50, 90), high=(38, 62), th=(14, 21)); b.frame()
    # the deck: boards round the trunk, on beams with struts
    W, D0, D1 = 158, -142, 122; b.flat((-W, Y, D0), (2 * W, 0, 0), (0, 0, D1 - D0), 'planks', [[(0, 0), (2 * W, 0), (2 * W, D1 - D0), (0, D1 - D0)]], along='v', solid='planks', pal='old', wide=15.); b.flat((-W, Y - 7, D1), (2 * W, 0, 0), (0, 0, D0 - D1), 'planks', along='v', solid='wall_nograb', pal='dark')
    for p, q in (((-W, D1), (W, D1)), ((W, D1), (W, D0)), ((W, D0), (-W, D0)), ((-W, D0), (-W, D1))): b.beam((p[0], Y - 7, p[1]), (q[0], Y - 7, q[1]), 10, 16, (0, 1, 0), pal='dark', solid='wall_nograb')
    for x in (-90, 0, 90): b.beam((x, Y - 16, D0 + 6), (x, Y - 16, D1 - 6), 11, 14, (0, 1, 0), pal='dark')
    for x, z in ((-130, 92), (130, 92), (-130, -122), (130, -122), (-140, -20), (140, -20)): b.beam((x, Y - 18, z), (x * .22, Y - 118, -30 + (z + 30) * .22), 11, 11, pal='oak')
    # the rail, but for the ladder's place
    lx = -104; R = [((-W + 4, D1 - 4), (lx - 24, D1 - 4)), ((lx + 24, D1 - 4), (W - 4, D1 - 4)), ((W - 4, D1 - 4), (W - 4, D0 + 4)), ((W - 4, D0 + 4), (-W + 4, D0 + 4)), ((-W + 4, D0 + 4), (-W + 4, D1 - 4))]
    for (x0, z0), (x1, z1) in R:
        L = np.hypot(x1 - x0, z1 - z0); n = max(1, round(L / 48))
        for i in range(n + 1): x, z = x0 + (x1 - x0) * i / n, z0 + (z1 - z0) * i / n; b.beam((x + b.r.uniform(-2, 2), Y + 41 + b.r.uniform(-2, 5), z), (x, Y, z), 6, 6, (0, 0, 1), pal='oak')
        for h in (17, 34): b.beam((x0, Y + h, z0), (x1, Y + h, z1), 4, 5, pal='oak', n=3, bend=b.r.uniform(-1, 3))
        b.box(min(x0, x1) - 3, Y, min(z0, z1) - 3, max(x0, x1) + 3, Y + 40, max(z0, z1) + 3)
    ladder(b, lx, D1 + 5, 0, Y, 34, pal='oak'); b.beam((lx - 18, Y + 52, D1 + 1), (lx - 18, Y, D1 + 1), 7, pal='oak'); b.beam((lx + 18, Y + 52, D1 + 1), (lx + 18, Y, D1 + 1), 7, pal='oak')
    # the hut, against the trunk's front, its door to the right of it
    hw, z0, z1, hh = 94, -100, 62, 118; b.frame((22, Y, 0)); door = 30
    b.wall((-hw, z1), (hw, z1), 0, hh, ('planks', dict(pal='oak', nails=52)), ((door + hw - 30, 0, 60, 100),), gable=0); b.wall((hw, z1), (hw, z0), 0, hh, ('planks', dict(pal='oak', nails=52)), gable=64); b.wall((hw, z0), (-hw, z0), 0, hh, ('planks', dict(pal='oak', nails=52))); b.wall((-hw, z0), (-hw, z1), 0, hh, ('planks', dict(pal='oak', nails=52)), gable=64)
    for x in (-hw, hw):
        for z in (z0, z1): b.beam((x, hh, z), (x, 0, z), 11, 11, (0, 0, 1), pal='dark')
    b.frame((22 + door, Y, z1)); framed(b, thick=8); b.frame((22, Y, 0)); b.doorway((door, 0, z1), step=0, walks=False); window(b, (-46, 40, z1), 0, 36, 38, shutters=('paint', dict(col='#8a5a34'))); window(b, (hw, 42, -20), 90, 36, 38)
    mz = (z0 + z1) / 2; dz = (z1 - z0) / 2; b.frame((22, Y, mz)); X, Z, top, e = hw + 20, dz + 24, hh + 92, hh - 13
    for s in (1, -1): b.roof((-s * X, top, 0), (s * X, top, 0), (-s * X, e, s * Z), (s * X, e, s * Z), 'thatch', 15, 10, 8, edge=('thatch', dict(row=300)), under='planks', wavy=3.)
    b.tube([(-X - 3, top + 1, 0), (0, top - 9, 0), (X + 3, top + 1, 0)], 11, ('thatch', dict(row=20)), 8, up=(0, 1, 0), caps=(1, 1), cap=('thatch', dict(row=300))); [b.beam((x, top + 4, -26), (x, top - 6, 0), 4, 4) or b.beam((x, top - 4 - 9 * (1 - (x / X) ** 2) + 13, 0), (x, top - 26, 28), 4, 4) for x in (-80, -28, 28, 80)]; b.frame()
    for s in (-1, 1): [b.card((22 + x, Y + e - 1, mz + s * (Z - 1)), 40, 22, 0, 'fringe') for x in np.arange(-X + 18, X, 36)]
    # boughs and leaves over all of it, a bucket on a rope, lanterns
    for P, r in (([(0, 330, -30), (-60, 372, -10), (-130, 402, 10)], [22, 15, 7]), ([(4, 350, -30), (80, 398, -50), (150, 432, -44)], [20, 13, 6]), ([(4, 372, -30), (10, 420, 40), (0, 452, 92)], [18, 12, 6]), ([(6, 340, -30), (-20, 392, -100), (-30, 440, -160)], [20, 13, 6]), ([(-2, 236, -40), (-70, 262, -30), (-140, 262, 30), (-168, 268, 92)], [18, 13, 9, 5])): b.tube(P, r, 'bark', 8, up=(0, 1, 0))
    for c, R_ in (((-128, 428, 4), 84), ((150, 456, -48), 86), ((4, 474, 88), 88), ((-26, 470, -146), 92), ((20, 532, -34), 118), ((92, 512, 40), 76), ((-84, 506, 60), 78)): crown(b, c, R_, seed=int(c[0]) + 9)
    b.beam((-160, 264, 80), (-160, 58, 80), 2.4, skin='rope'); b.turned([(13, 58), (12, 46), (9, 34)], ('planks', dict(wide=6)), 9, (-160, 80)); b.disc((-160, 34, 80), (0, -1, 0), 9, 'planks', sides=9); lantern(b, (52, Y + 106, 92), 4, .8); lantern(b, (-146, 262, 40), 22); lantern(b, (112, Y + 92, 116), 0, .8); b.beam((112, Y + 94, 116), (112, Y, 116), 6, pal='oak'); barrel(b, -132, -60, Y, .8); pot(b, 130, 88, Y, .8)
    b.frame((0, 0, -30)); a = np.radians(np.linspace(0, 360, 24)); tufts(b, np.stack([np.sin(a) * 104, 0 * a, np.cos(a) * 104], -1), 30, spread=14); b.frame(); return b
