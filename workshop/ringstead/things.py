"""What stands about in Ringstead: used, broken, or waiting for somebody."""
from stone import *
from buildings.designs.graveyard import stone as gravestone, crow
from buildings.designs.nature import dead
def aged(b, dim=.0):
    """somebody else's thing after thirty winters: its wood grey, its cloth without colour"""
    W = dict(pale='grey', oak='old', red='tar', dark='tar', bleached='grey', old='grey')
    for i, c in enumerate(b.charts):
        k = dict(c.k); sk = c.skin; nm, kw = sk if isinstance(sk, tuple) else (sk, {}); kw = dict(kw); pal = kw.get('pal', k.get('pal'))
        if nm in ('timber', 'planks', 'sawn', 'carved') : (kw if 'pal' in kw or 'pal' not in k else k).update(pal=W.get(pal, 'grey' if pal is None else pal) if isinstance(pal, str) or pal is None else pal)
        if nm in ('cloth', 'sacking'): kw.update(dirt=.9) if nm == 'cloth' else kw.update(col='#7d7258'); q = kw.get('cols', k.get('cols')); q and [d.update(cols=tuple(grey_(x) for x in q)) for d in (kw, k) if 'cols' in d]
        if nm == 'straw': nm = 'dung'
        c = c.moved(np.eye(3), np.zeros(3)); c.skin = (nm, kw) if kw else nm; c.k = k; b.charts[i] = c
    return b
def grey_(x): c = np.array([int(x[i:i + 2], 16) for i in (1, 3, 5)], float); m = c.mean(); c = (m + (c - m) * .45) * .82; return '#%02x%02x%02x' % tuple(int(v) for v in c)
def well():
    """a windlass and no roof. The bucket has been mended more than it's been used"""
    b = Build(3601); b.lathe([(50, 38), (54, -6)], 'boulders', 16, pal='field', size=(24, 16, 24), solid='wall_nograb'); b.tube([(0, 38, 0), (0, -30, 0)], 37, 'soot', 16, inward=True); b.turned([(37, 38), (39, 44), (53, 44), (54, 37)], 'slabs', 16); b.disc((0, 4, 0), (0, 1, 0), 38, 'murkwater', sides=16); b.box(-34, 0, -34, 34, 42, 34)
    for s in (-1, 1): b.beam((s * 50, 104, 0), (s * 52, -4, 0), 9, 11, (0, 0, 1), pal='tar'); b.beam((s * 50, 40, 0), (s * 72, -4, 0), 7, 8, (0, 0, 1), pal='tar')
    b.tube([(-56, 92, 0), (62, 92, 0)], 6, 'timber', 9, up=(0, 1, 0), pal='grey', caps=(1, 1)); [b.tube([(-14 + i * 5, 92 + np.cos(a) * 7.4, np.sin(a) * 7.4) for a in np.linspace(0, 6.283, 9)], 1.8, 'rope', 5, up=(1, 0, 0)) for i in range(6)]; b.beam((13, 90, 7), (13, 52, 7), 1.6, skin='rope', ends=(0, 0)); bucket(b, 13, 7, 34, .9); b.beam((66, 92, 0), (66, 72, 8), 3.4, skin='iron'); b.beam((64, 72, 8), (80, 72, 8), 3.4, pal='grey'); trough(b, -92, 34, 78, 74); return b
def cross():
    """where the market is. Steps to sit on, and at the top somebody whose head has worn away"""
    b = Build(3603); [(b.turned([(r, y + 13), (r, y - (6 if i == 0 else 0))], 'slabs', 8, solid='stone'), b.disc((0, y + 13, 0), (0, 1, 0), r, 'slabfloor', sides=8, solid='stone', pal='field')) for i, (r, y) in enumerate(((92, 0), (66, 13), (42, 26)))]; b.beam((0, 66, 0), (0, 39, 0), 38, 38, (0, 0, 1), 'slabs', end='slabs', solid='wall_nograb'); b.lathe([(8, 190), (9.5, 120), (12, 66)], 'slabs', 8, solid='wall_nograb'); b.lathe([(14, 197), (15, 190), (9, 182)], 'slabs', 8)
    b.beam((0, 252, 0), (0, 196, 0), 15, 11, (0, 0, 1), 'slabs', end='slabs'); b.beam((-27, 228, 0), (20, 230, 0), 11, 13, (0, 1, 0), 'slabs', end='slabs'); b.tube([(np.sin(a) * 19, 229 + np.cos(a) * 19, 0) for a in np.linspace(-.3, 4.4, 13)], 4, 'slabs', 6, up=(0, 0, 1)); crow(b, (0, 252, 0), 30, 1.1); weeds(b, [(np.sin(a) * 96, 0, np.cos(a) * 96) for a in np.linspace(0, 6, 12)], 16); return b
def pillory():
    """on its own small stage, so that everyone can reach. It's empty today"""
    b = Build(3605); block(b, -58, 58, -44, 44, 0, 26, ('planks', dict(pal='tar', wide=14.)), solid='wall_nograb'); b.flat((-60, 26, -46), (120, 0, 0), (0, 0, 92), 'planks', pal='grey', along='u', wide=15., solid='wood'); [b.beam((s * 36, 98, 0), (s * 36, 20, 0), 9, 10, (0, 0, 1), pal='tar') for s in (-1, 1)]; [b.beam((-42, y, 0), (42, y, 0), 5.5, 15, (0, 1, 0), pal='grey') for y in (70, 86)]; [b.disc((x, 78, s * 3.2), (0, 0, s), r, 'black', sides=10, wear=0) for x, r in ((0, 9), (-24, 4.4), (24, 4.4)) for s in (-1, 1)]; b.beam((43, 86, 0), (47, 70, 0), 3, 5, (0, 0, 1), 'iron'); b.beam((-20, 13, 54), (20, 13, 54), 20, 26, (0, 1, 0), 'planks', pal='tar', solid='wood'); [blob(b, (x, 30, z), 4.5, ('clay', dict(pal=('#1a1608', '#3a3414', '#5e5626', '#7e7438', '#a09a58'))), .5, 7, 4) for x, z in ((-12, 26), (9, 32), (30, 20))]; b.box(-36, 26, -7, 36, 98, 7); return b
def gibbet():
    """by the road, where whoever comes will see it first"""
    b = Build(3607); b.beam((0, 262, 0), (0, -14, 0), 14, 14, (0, 0, 1), pal='tar', n=2, taper=1.15); b.beam((-16, 250, 0), (96, 256, 0), 11, 12, (0, 1, 0), pal='tar'); b.beam((0, 200, 0), (52, 250, 0), 8, 8, pal='tar'); heap_ = [blob(b, (x, 3, z), r, BO, .7, 8, 5) for x, z, r in ((14, 8, 15), (-13, 10, 13), (2, -16, 15))]; b.box(-10, 0, -10, 10, 200, 10); b.beam((82, 250, 0), (82, 216, 0), 2.2, skin='iron', ends=(0, 0)); c = lambda t, y, r: (82 + np.sin(t) * r, y, np.cos(t) * r); F = [(216, 2), (206, 13), (190, 17), (150, 18), (120, 15), (106, 8)]
    for t in np.arange(8) * np.pi / 4: b.tube([c(t, y, r) for y, r in F], 1.4, 'iron', 5, rust=.9)
    [b.tube([c(t, y, r) for t in np.linspace(0, 6.283, 15)], 1.6, 'iron', 5, up=(0, 1, 0), rust=.9) for y, r in ((190, 17.4), (160, 18.4), (128, 16.6), (107, 8.6))]
    k = ('bone', dict(pal=('#241e14', '#4e4636', '#7d745e', '#a59c84', '#cbc4ae'))); blob(b, (82 + 5, 178, 5), 8, k, 1.1, 9, 7); [b.disc((87 + s * 3, 179, 12.6), (0, 0, 1), 1.9, 'black', sides=6, wear=0) for s in (-1, 1)]; b.tube([(84, 171, 3), (81, 150, -3), (82, 134, 0)], 1.8, k, 5); [b.tube([(82 + np.sin(t) * 7, y, np.cos(t) * 6 - 1) for t in np.linspace(-2.6, 2.6, 9)], 1.1, k, 4, up=(0, 1, 0)) for y in (165, 160, 155, 150)]; [b.tube([(82 + s * 5, 134, 0), (82 + s * 9, 124, 10), (82 + s * 6, 109, 3)], 1.7, k, 5) for s in (-1, 1)]; b.tube([(90, 164, 0), (99, 152, 12), (103, 140, 15)], 1.4, k, 5)
    crow(b, (-10, 256, 0), 80, 1.1); crow(b, (52, 260, 0), -40, 1.); return b
def deadcart():
    """one wheel is off, and that was the end of it"""
    b = Build(3609); t = -10; b.frame((0, 0, 0), 0, np.array([[np.cos(np.radians(t)), np.sin(np.radians(t)), 0], [-np.sin(np.radians(t)), np.cos(np.radians(t)), 0], [0, 0, 1]])); y = 30; b.beam((0, y, -52), (0, y, 52), 62, 5, (0, 1, 0), 'planks', pal='grey', solid='wood'); [b.beam((s * 32, y + 20, -54), (s * 34, y + 18, 54), 4, 9, (0, 1, 0), pal='grey') for s in (-1, 1)]; [b.beam((s * 32, y + 9, -54), (s * 32, y + 9, 54 - 20 * (s > 0)), 4, 7, (0, 1, 0), pal='tar') for s in (-1, 1)]; [b.beam((s * 32, y + 28, z), (s * 32, y - 2, z), 5, pal='tar') for s in (-1, 1) for z in (-52, -18, 18, 52)]; [b.beam((s * 22, y - 3, 50), (s * 15, y - 20, 134), 6, pal='grey') for s in (-1, 1)]; b.beam((-46, y - 7, -4), (44, y - 7, -4), 7, pal='tar'); b.frame()
    cart_wheel(b, (-44, 33, -4), 34, 3, 90); cart_wheel(b, (74, 4, 40), 34, -87, 0, 2); b.turned([(.1, 50), (16, 46), (26, 38), (28, 30)], 'dung', 10, (2, -20), rough=lambda P: 3 * noise(P, 14, 2, 3)); b.box(-34, 0, -52, 34, 48, 52, 'wood'); weeds(b, [(-50, 0, -60), (-50, 0, 60), (50, 0, 70), (60, 0, -50)], 24); return b
def rick(seed=3611):
    b = Build(seed); b.turned([(.1, 176), (14, 168), (52, 122), (72, 92), (70, 84), (60, 78), (54, 34), (50, 0)], 'oldthatch', 18, rough=lambda P: 4 * noise(P, 40, 3, 5), mossy=.3, patch=.5, solid='wall_nograb'); b.beam((0, 204, 0), (0, 160, 0), 5, pal='grey'); [b.tube([(np.sin(a) * 8, 170, np.cos(a) * 8), (np.sin(a) * 50, 128, np.cos(a) * 50), (np.sin(a) * 78, 86, np.cos(a) * 78), (np.sin(a) * 78, 66, np.cos(a) * 78)], 1.6, 'rope', 5, up=(0, 1, .1)) for a in np.arange(7) * .9]; b.turned([(.1, 9), (46, 6), (86, -2)], 'dung', 14, (12, 14)); return b
def sty():
    """two rooms, one with a pig in it"""
    b = Build(3613); W = 60; b.frame((0, 0, -50)); BO_ = ('boulders', dict(pal='cot', size=(22, 14, 22))); block(b, -W, W, -34, 34, 0, 48, BO_, dict(f=((14, 0, 32, 36), (74, 0, 32, 36)))); [b.flat((x, 36, 32), (32, 0, 0), (0, -36, 0), 'black', wear=0, solid='wall_nograb') for x in (-46, 14)]; b.roof((-W - 10, 82, -44), (W + 10, 82, -44), (-W - 10, 46, 48), (W + 10, 46, 48), 'turf', 10, 5, -3, edge='turf', nu=6); b.wall((W, -36), (-W, -36), 46, 80, BO_, solid=None); b.frame(); hurdle(b, (W + 2, -18), (W + 30, 78), 34, 1.); hurdle(b, (W + 30, 78), (-W - 14, 92), 34, 2.); hurdle(b, (-W - 14, 92), (-W - 2, -18), 34, 0.); trough(b, -20, 66, 4, 60); b.turned([(.1, 3), (50, 2), (84, -2)], 'dung', 14, (4, 30), wear=0); pig(b, 28, 26, 130); return b
def pig(b, x, z, turn=0., s=1.):
    M, o = b.M, b.at; b.frame(b.w((x, 0, z)), 0, M @ yaw(turn)); K = ('clay', dict(pal=('#2c1c16', '#5a4238', '#8c6d5e', '#b4937f', '#d4b8a4'))); b.tube([(0, 17, -26), (0, 19, -20), (0, 20, 0), (0, 19, 17), (0, 17, 26), (0, 14, 34)], [3, 11, 14.5, 12.5, 9, 4.6], K, 10, up=(0, 1, 0), caps=(1, 1), cap=K); b.tube([(0, 13.6, 34), (0, 13, 37)], 4.8, K, 8, up=(0, 1, 0), caps=(0, 1), cap=K); [b.tube([(e * 7, 14, y), (e * 7.4, 0, y + 1)], [4, 2.4], K, 6) for e in (-1, 1) for y in (-15, 15)]; [b.four((e * 3, 27, 23), (e * 9, 26, 23), (e * 9, 16, 31), (e * 7, 16, 31), K, two=True) for e in (-1, 1)]; [b.disc((e * 5.4, 19.5, 28.6), (e * .7, .2, .7), 1.1, 'black', sides=6, wear=0) for e in (-1, 1)]; b.box(-12, 0, -26, 12, 32, 34); return b.frame(o, 0, M)
def stallwreck():
    """a stall, and what's on it is all there is"""
    b = Build(3615); W, D = 74, 32
    for x in (-W, W): b.beam((x, 112, -D), (x + R_(b, -4, 4), -4, -D), 6.5, pal='tar'); b.beam((x, 92, D), (x + R_(b, -4, 4), -4, D), 6.5, pal='tar')
    b.patch(lambda u, v: np.stack([(u - .5) * 2 * (W + 10), 117 - 27 * v - 11 * np.sin(np.pi * v) * (.5 + .5 * np.cos(u * 6.28 * 2)) - 7 * (u > .6) * v, -D - 8 + (2 * D + 30) * v], -1), (2 * W + 20, 106), 'rags', 12, 4, two=True, col='#5d5644', wear=.3); b.beam((-W, 37, 0), (W, 36, 0), 2 * D, 5, (0, 1, 0), 'planks', pal='grey', solid='wood'); b.flat((-W, 35, D - 3), (2 * W, 0, 0), (0, -35, 0), 'planks', pal='tar'); b.box(-W, 0, -D, W, 40, D, 'wood'); b.turned([(20, 52), (23, 50), (17, 39)], ('wicker', {}) if 'wicker' in SKIN else 'wattle', 11, (-40, 2)); [blob(b, (-40 + x, 52, z + 2), 5.5, ('clay', dict(pal=('#1c1a10', '#4a4630', '#7d7858', '#a8a384', '#cfcab0'))), .9, 7, 5) for x, z in ((-7, -4), (6, -6), (0, 7), (9, 5))]; [pot(b, x, z, 39, s) for x, z, s in ((8, -8, .7), (27, 6, .5))]; b.beam((46, 42, -10), (62, 42, 12), 12, 5, (0, 1, 0), 'planks', pal='grey'); return b
def noticepost():
    b = Build(3617); [b.beam((s * 30, 92 - 4 * s, 0), (s * 31, -6, 0), 7, 8, (0, 0, 1), pal='tar') for s in (-1, 1)]; b.beam((-38, 66, 4), (38, 62, 4), 4, 40, (0, 1, 0), 'planks', pal='grey', along='u'); b.roof((-44, 100, -2), (44, 96, -2), (-46, 86, 18), (46, 82, 18), ('shingles', dict(pal='shake', row=9., wide=9.)), 3, 1, 0, nu=3, nv=2, solid=None); [b.flat((x, y, 6.6), (w * np.cos(t), w * np.sin(t), 0), (h * np.sin(t), -h * np.cos(t), 0), ('cloth', dict(cols=(c,), dirt=.7, fold=.4))) for x, y, w, h, t, c in ((-30, 80, 17, 22, .06, '#c2b696'), (-8, 78, 15, 17, -.08, '#b0a484'), (12, 81, 18, 26, .03, '#cabf9e'))]; b.box(-34, 0, -6, 34, 90, 10); return b
def duckboards(L=150., w=52., seed=3619):
    b = Build(seed); [b.beam((-w / 2 + R_(b, -4, 3), 4.5 + R_(b, -.6, .6), z), (w / 2 + R_(b, -3, 4), 4.5 + R_(b, -.8, .8), z + R_(b, -2, 2)), 11.5, 3, (0, 1, 0), 'planks', pal='grey', along='v') for z in np.arange(-L / 2, L / 2, 13.)]; [b.beam((x, 1.5, -L / 2 - 4), (x, 1.5, L / 2 - 4), 6, 4, (0, 1, 0), pal='tar') for x in (-w * .32, w * .32)]; b.flat((-w / 2, 5.4, -L / 2 - 6), (w, 0, 0), (0, 0, L), 'black', draw=False, two=True, solid='planks'); return b
def firebasket(lit=True):
    b = Build(3621); [b.tube([(np.sin(a) * 19, 50, np.cos(a) * 19), (np.sin(a) * 15, 34, np.cos(a) * 15), (np.sin(a) * 17, 0, np.cos(a) * 17)], 1.8, 'iron', 5) for a in np.arange(3) * 2.094 + .3]; [b.tube([(np.sin(a) * r, y, np.cos(a) * r) for a in np.linspace(0, 6.283, 13)], 1.7, 'iron', 5, up=(0, 1, 0)) for y, r in ((50, 19), (36, 15.5))]; [b.tube([(np.sin(a) * 19, 50, np.cos(a) * 19), (np.sin(a) * 15, 36, np.cos(a) * 15), (0, 33, 0)], 1.2, 'iron', 4) for a in np.arange(8) * np.pi / 4]; b.turned([(.1, 49), (13, 45), (15, 37)], 'ember' if lit else 'coal', 9, wear=0); lit and [b.card((x, 58 + h, z), 26, h + 16, t, 'flame', wear=0) for x, z, h, t in ((-3, 2, 14, 10), (4, -3, 8, 70), (0, 0, 11, 130))]; lit and b.lamp((0, 74, 0), (1., .50, .18), 150, 1.3); b.box(-14, 0, -14, 14, 50, 14); return b
def graves_(rows=((-70, 0), (-24, 6), (26, -4), (72, 3), (-52, 92), (0, 86), (50, 96)), seed=3623):
    b = Build(seed)
    for i, (x, z) in enumerate(rows):
        t = R_(b, -9, 9)
        if i % 3 == 1: b.beam((x, 42, z), (x + 3, -6, z), 5, 5, (0, 0, 1), pal='grey'); b.beam((x - 14, 29, z), (x + 14, 31 + R_(b, -4, 4), z), 5, 4, (0, 1, 0), pal='grey')
        else: gravestone(b, x, z, t, R_(b, 22, 29), R_(b, 28, 42), R_(b, -13, 9), R_(b, -8, 8), i % 2, 'tomb')
        b.frame((x, 0, z + 34), t); b.patch(lambda u, v: np.stack([(u - .5) * 34, 8 * np.sin(np.pi * u) * np.sin(np.pi * v) ** .5 - 1.5, (v - .5) * 60], -1), (34, 60), 'turf' if i % 4 else 'earth', 4, 5, wear=.2); b.frame()
    weeds(b, [(-90, 0, -10), (90, 0, -8), (80, 0, 100), (-80, 0, 100)], 40, 1.2); return b
def newgrave():
    """dug this morning, and it's still going down. The hole itself is the town's ground (town.PIT)"""
    b = Build(3625); b.turned([(.1, 26), (18, 19), (40, -3)], 'earth', 11, (76, 4), rough=lambda P: 4 * noise(P, 14, 2, 3)); [b.beam((s * 28, 3.2, -46), (s * 28, 3.2, 48), 7, 5, (0, 1, 0), pal='grey') for s in (-1, 1)]; b.beam((68, 22, -6), (84, 76, -26), 3, pal='grey'); b.beam((65, 13, -2), (69, 28, -9), 14, 2.4, (0, .3, 1), 'iron', end='iron')
    [b.beam((s * 15, 25, -31), (s * 15, -122, -31), 5, pal='grey') for s in (-1, 1)]; [b.beam((-17, y, -31), (17, y + (1.4 if i % 3 else -1), -31), 3.6, pal='grey') for i, y in enumerate(np.arange(-115, 20, 15.))]; return b          # the ladder that's seen from below too
def line_():
    """washing. It's been out for days, there's no point in taking it in"""
    b = Build(3627); [b.beam((s * 92, 96, 0), (s * 94, -5, 0), 6, pal='grey', n=2) for s in (-1, 1)]; y = lambda x: 88 - 11 * (1 - (x / 92) ** 2); b.tube([(x, y(x), 0) for x in np.linspace(-92, 92, 9)], 1.2, 'rope', 5, up=(0, 0, 1)); [b.patch(lambda u, v, x=x, w=w, h=h: np.stack([x + (u - .5) * w * (1 - .06 * v), y(x) - h * v - 1, 4 * np.sin(4 * u + x) * v], -1), (w, h), ('drabcloth', dict(col=c)), 4, 4, two=True, wear=0) for x, w, h, c in ((-66, 34, 48, '#8a8270'), (-28, 26, 34, '#5c5346'), (4, 22, 52, '#8f8877'), (48, 44, 40, '#6a6352'))]; [b.box(s * 92 - 4, 0, -4, s * 92 + 4, 90, 4) for s in (-1, 1)]; return b
def scaffold():
    """poles lashed together against the wall, a hoist, and a heap of stone. The mason was paid until Michaelmas"""
    b = Build(3629)
    for x in (-110, -10, 96):
        for z in (4, 62): b.tube([(x + R_(b, -4, 4), 226, z), (x, 110, z + R_(b, -2, 2)), (x, -6, z)], 4.6, 'timber', 7, pal='grey', caps=(1, 0), solid='wall_nograb')
        for y in (78, 150, 208): b.tube([(x + 5, y, -2), (x + 5, y + R_(b, -3, 3), 76)], 3.8, 'timber', 6, pal='grey', caps=(1, 1), up=(0, 1, 0))
    for z in (8, 66): [b.tube([(-128, y + R_(b, -4, 4), z), (116, y + R_(b, -4, 4), z)], 3.8, 'timber', 6, pal='grey', caps=(1, 1), up=(0, 1, 0)) for y in (74, 146, 204)]
    b.tube([(-110, 8, 68), (92, 146, 68)], 3.6, 'timber', 6, pal='grey', caps=(1, 1), up=(0, 1, 0)); [b.beam((x, 154 + R_(b, -1, 1), z), (x2, 154 + R_(b, -1, 1), z), 12, 4, (0, 1, 0), 'planks', pal='grey', along='u') for x, x2, z in ((-124, 40, 14), (-120, 108, 28), (-60, 112, 42), (-126, 30, 56))]; b.beam((104, 210, 34), (104, 244, 116), 7, pal='tar'); b.beam((104, 242, 112), (104, 40, 112), 1.6, skin='rope', ends=(0, 0)); b.beam((92, 34, 112), (116, 34, 112), 20, 16, (0, 1, 0), SL, end=SL); heap(b, 30, 116, 1., 9); blob(b, (-60, 0, 108), 34, ('limed', dict(foot=1., bare=0)), .5, 10, 5); return b
def deadtree(seed=1, s=1.): return aged(dead(seed, s, 'grey'))
def willow(seed=3631):
    """cut back every other year for the hurdles"""
    b = Build(seed); H = 86 + R_(b, -10, 14); b.tube([(6, H, 0), (3, H * .6, 2), (0, -10, 0)], [30, 20, 29], ('bark', dict(pal='grey')), 11, rough=lambda P: 4 * noise(P, (22, 50, 22), 3, 5), solid='wall_nograb'); b.disc((6, H - 1, 0), (0, 1, 0), 28, ('bark', dict(pal='grey')), sides=11)
    for i in range(17): a, r = R_(b, 0, 6.28), R_(b, 6, 24); L = R_(b, 60, 110); d = vec(np.sin(a), 0, np.cos(a)); p = vec(6, H - 4, 0) + d * r; b.tube([p, p + d * L * .22 + [0, L * .5, 0], p + d * L * .34 + [0, L, 0]], [3.2, 2.2, .7], ('bark', dict(pal='grey', size=6.)), 5)
    return b
def ladder_(h=170.): b = Build(3633); [b.beam((s * 14, h, -h * .26), (s * 16, 0, 0), 4.6, pal='grey') for s in (-1, 1)]; [b.beam((-18, y, -y * .26), (18, y + R_(b, -1, 1), -y * .26), 3.6, pal='grey') for y in np.arange(14, h, 15.)]; return b
def sacks_(n=3, seed=3635): b = Build(seed); [(b.tube([(x + 2, 31 * k, z), (x + 1, 24 * k, z), (x, 0, z)], [4, 13 * k, 15 * k], ('drabcloth', dict(col='#7a6f56')), 9, caps=(1, 0), cap='drabcloth')) for x, z, k in ((0, 0, 1.), (24, 10, .85), (-20, 14, .9), (6, 26, .7))[:n]]; b.box(-30, 0, -14, 36, 28, 30, 'wood'); return b
def smoulder():
    """leaves and rubbish, burning for a week without ever catching"""
    b = Build(3637); b.turned([(.1, 26), (20, 21), (44, 8), (58, -3)], 'coal', 12, rough=lambda P: 4 * noise(P, 16, 3, 3)); [b.flat((x - 6, 23 - abs(x) * .4, z), (12, 0, 0), (0, 0, 9), 'ember', wear=0) for x, z in ((-6, 0), (12, 6), (4, -14))]; return b
def withers(seed=3639, s=1.):
    """a cabbage bed that didn't come to much"""
    b = Build(seed); [b.patch(lambda u, v, z=z: np.stack([(u - .5) * 146, 12 * np.sin(np.pi * v) * np.sin(np.pi * u) ** .15 - 2, z + (v - .5) * 28], -1), (146, 34), 'earth', 8, 4, wear=.3) for z in (-34, 0, 34)]; [b.turned([(1, 9 + 13 * k), (7 * k, 9 + 11 * k), (11 * k, 10 * k), (5, 7)], ('cabbage', dict(pal=('#1c2214', '#3a4426', '#5e6a3e', '#86905e', '#b0b68a'))) if 'cabbage' in SKIN else 'turf', 8, (x + R_(b, -4, 4), z + R_(b, -3, 3))) for z in (-34, 0, 34) for x in np.arange(-58, 60, 24.) if b.r.uniform() > .38 for k in (R_(b, .6, 1.),)]; return b
def bench_(): b = Build(3641); b.beam((-34, 17, 0), (34, 17, 0), 16, 5, pal='grey', solid='wood'); [b.beam((x, 15, 0), (x, 0, 0), 5, 13, (0, 0, 1), pal='grey') for x in (-26, 26)]; b.box(-34, 0, -8, 34, 18, 8, 'wood'); return b
KNOTTED = {'wattle', 'drabcloth', 'cloth', 'planks', 'clay', 'shingles', 'timber', 'thatch', 'oldthatch'}
def both(b):
    """what's seen from both sides and has no holes in it needs a back of its own"""
    for c in list(b.charts):
        nm = c.skin[0] if isinstance(c.skin, tuple) else c.skin
        if c.two and c.draw and nm in KNOTTED: o = object.__new__(Chart); o.__dict__.update(c.__dict__); q = c.P; o.P = lambda u, v, q=q: q(1 - u, v); o.us, o.vs = (1 - np.asarray(c.us))[::-1], c.vs; o.polys = c.polys and [[(1 - x, y) for x, y in p] for p in c.polys]; o.solid = None; b.charts.append(o)
    return b
def deadtree_(): return deadtree(3)
