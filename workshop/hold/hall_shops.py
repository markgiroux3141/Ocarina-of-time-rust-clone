"""The fourth hall: six booths round the fire. They sell to each other. They sell to Link too, if he's rude enough."""
from halls import *
COLS = ('#6a1c14', '#2e3038', '#5a4a24', '#23405c', '#7a5a1c', '#3c4a22')
WIDE = 25.; FIRST = 266.; hw = lambda z: (C.inner(3) - z) * np.tan(np.radians(WIDE / 2))          # the booths are wedges, or their fronts would stand in each other
def between(b):
    """the wall of plate between two of them"""
    b.beam((0, 210, 78), (0, 0, 78), 14, 160, (0, 0, 1), ('plate', dict(wide=52., high=60., rust=.7)), end=OLD, dens=.8); b.beam((0, 224, 156), (0, 0, 156), 22, 22, (0, 0, 1), **PITCH); b.beam((0, 250, -2), (0, 250, 46), 8, **PITCH); b.beam((0, 251, 40), (0, 178, 208), 6, **PITCH); b.box(-11, 0, -10, 11, 224, 168)
def booth(b, k):
    """a counter, and cloth over it"""
    w = hw(164); b.beam((-w, 218, 163), (w, 218, 163), 14, 18, (0, 1, 0), **PITCH); b.beam((-w, 16.5, 140), (w, 16.5, 140), 34, 33, (0, 1, 0), ('planks', dict(pal='dark', wide=16.)), end='sawn', dens=.9); b.beam((-w - 3, 36, 142), (w + 3, 36, 142), 46, 8, (0, 1, 0), 'planks', dens=1.1, pal='old'); [b.beam((x, 32, 158), (x, 0, 158), 10, 6, (0, 0, 1), OLD, **K) for x in (-44, 0, 44)]
    c = ('cloth', dict(cols=(COLS[k], '#8a7a5c'), wide=26., dirt=.8)); p, q = hw(40), hw(208); b.four((-p, 252, 40), (p, 252, 40), (q, 179, 208), (-q, 179, 208), c, two=True, bulge=-8, dens=1.); n = 6; b.flat((-q, 180, 208), (2 * q, 0, 0), (0, -22, 2), c, [[(2 * q * j / n, 0), (2 * q * (j + 1) / n, 0), (2 * q * (j + 1) / n, 12), (2 * q * (j + .5) / n, 22), (2 * q * j / n, 12)] for j in range(n)], two=True, dens=1.); b.beam((-p, 250, 40), (p, 250, 40), 8, **PITCH)
    b.box(-w - 4, 0, 118, w + 4, 40, 165); b.box(-w - 8, 0, 104, w + 8, 170, 118)          # nobody climbs over
    b.beam((-48, 7, 76), (48, 7, 76), 58, 14, (0, 1, 0), 'planks', end='planks', dens=.9, pal='dark'); b.box(-48, 0, 47, 48, 14, 105)          # what who sells there stands on, to be seen over it
    if k == 4: b.beam((-20, 21, 80), (20, 21, 80), 40, 14, (0, 1, 0), 'planks', end='planks', dens=1., pal='old'); b.box(-20, 14, 60, 20, 28, 100)          # and some are small
    lantern(b, (-46, 208, 163), 6, 1.6, 150, 1.5); lantern(b, (46, 208, 163), 10, 1.6, 150, 1.5); b.lamp((0, 168, 96), (1., .55, .22), 190, 1.4, False)
def board(b, y, w=172., d=30.): b.beam((-w / 2, y - 4, d / 2), (w / 2, y - 4, d / 2), d, 8, (0, 1, 0), 'planks', dens=.9, pal='pitch'); [b.beam((x, y - 34, 2), (x, y - 8, d - 5), 6, **PITCH) for x in (-w * .4, w * .4)]
def helm(b, x, y, z, k=1., skin=None, horn=0):
    s = skin or ('metal', dict(pal='steel', rust=.5)); b.turned([(.1, y + 27 * k), (9 * k, y + 25 * k), (15 * k, y + 16 * k), (16.5 * k, y + 6 * k), (16 * k, y)], s, 9, (x, z), dens=1.2); b.turned([(17 * k, y + 11 * k), (18.4 * k, y + 8 * k), (17 * k, y + 5 * k)], OLD, 9, (x, z), dens=1.); b.flat((x - 9 * k, y + 5 * k, z + 16.6 * k), (18 * k, 0, 0), (0, -5 * k, 0), 'black', wear=0, two=True)
    if horn: [b.tube([(x + e * 27 * k, y + 32 * k, z), (x + e * 25 * k, y + 20 * k, z), (x + e * 13 * k, y + 14 * k, z)], [.6, 3 * k, 4.6 * k], 'bone', 6, up=(0, 0, 1), dens=1.2) for e in (-1, 1)]
def shield(b, x, y, z, r=24., col=None): b.disc((x, y, z), (0, 0, 1), r, ('paint', dict(col=col)) if col else 'plate', sides=8, up=(0, 1, 0), **K); b.tube([(x + r * np.sin(t), y + r * np.cos(t), z) for t in np.linspace(0, 6.2832, 9)], 2.6, OLD, 5, up=(0, 0, 1), dens=1.); b.tube([(x, y, z + 11), (x, y, z - 1)], [2, 9], OLD, 7, up=(0, 1, 0), dens=1.); b.tube([(x, y, z), (x, y, 0)], 3, OLD, 5, up=(0, 1, 0))
def blade(b, x, y, z, L, kind):
    """hung by its handle"""
    if kind == 0: b.beam((x, y, z), (x, y - 20, z), 5, skin='timber', pal='pitch', dens=1.); b.beam((x - 9, y - 21, z), (x + 9, y - 21, z), 6, 5, (0, 1, 0), OLD, end=OLD, **K); b.beam((x, y - 22, z), (x, y - L, z), 13, 3, (0, 0, 1), ('metal', dict(pal='steel', rust=.3)), end=IRON, taper=.5, dens=1.1)
    elif kind == 1: b.beam((x, y, z), (x, y - L, z), 5, skin='timber', pal='old', dens=1.); b.flat((x - 2, y - L + 30, z + 3), (30, 0, 0), (0, -34, 0), ('metal', dict(pal='steel', rust=.35)), [[(0, 8), (26, 0), (30, 17), (26, 34), (0, 24)]], two=True, dens=1.2)
    else: b.tube([(x, y, z), (x, y - L * .5, z), (x + 9, y - L * .75, z), (x, y - L, z), (x - 11, y - L * .85, z)], [3, 3, 3.4, 3, .6], OLD, 6, up=(0, 0, 1), dens=1.1)
def armour(b):
    board(b, 100); [helm(b, x, 100, 17, 1., horn=j % 2, skin=(None, 'plate', ('metal', dict(pal='brass', rust=.5)), None)[j]) for j, x in enumerate((-62, -20, 24, 64))]; [shield(b, x, 176, 8, 26, c) for x, c in ((-58, None), (4, '#5c120c'), (62, None))]; helm(b, -46, 49, 140, 1., 'plate', 1); helm(b, 8, 49, 142, .9); b.turned([(22, 57), (25, 55), (20, 49)], OLD, 10, (54, 140), dens=1.); prop(b, 'armourstand', (-74, 9, 30), 20, 1.1, .8)
def blades(b): b.beam((-86, 196, 10), (86, 196, 10), 10, 12, (0, 1, 0), **PITCH); b.beam((-86, 116, 10), (86, 116, 10), 10, 12, (0, 1, 0), **PITCH); [blade(b, x, 194, 18, 60 + 9 * (j % 3), j % 3) for j, x in enumerate(np.linspace(-74, 74, 7))]; [blade(b, x, 114, 18, 58 + 8 * (j % 2), (j + 1) % 3) for j, x in enumerate(np.linspace(-62, 66, 6))]; [b.beam((x, 52, 126), (x + 12, 52, 156), 10, 3, (0, 1, 0), ('metal', dict(pal='steel', rust=.3)), end=IRON, dens=1.2) for x in (-60, -36, 28)]; b.beam((52, 53, 126), (60, 53, 158), 5, skin='timber', pal='old', dens=1.); prop(b, 'choppingblock', (0, 49, 140), 0, .35, 1.)
def stones(b):
    """each of them looked at for longer than most people are"""
    r = np.random.default_rng(7); from hall_shops import rock_
    for y in (84, 126, 168): board(b, y); [rock_(b, x, y, 15, r.uniform(.7, 1.35), j + int(y), ('grey', 'slag', 'burnt', 'cold')[j % 4]) for j, x in enumerate(np.linspace(-72, 72, 7))]
    [b.turned([(.1, 49 + 9 * k), (5 * k, 49 + 8 * k), (6.5 * k, 49 + 4.4 * k), (4 * k, 49)], CAP2, 8, (x, z), dens=1.2) for x, z, k in zip(r.uniform(-60, 4, 9), r.uniform(126, 156, 9), r.uniform(.8, 1.1, 9))]; b.turned([(26, 62), (28, 60), (20, 49)], OLD, 10, (46, 140), dens=1.); b.turned([(.1, 72), (12, 68), (23, 60)], CAP2, 9, (46, 140), rough=lambda P: 2.5 * noise(P, 8, 2, 4), dens=1.)
def rock_(b, x, y, z, k=1., sd=1, pal='slag'): b.turned([(.1, y + 17 * k), (7 * k, y + 15.5 * k), (12 * k, y + 9 * k), (11 * k, y + 3 * k), (8 * k, y)], ('rock', dict(pal=pal)), 8, (x, z), rough=lambda P: 2.6 * k * noise(P + sd * 9, 10, 2, sd), dens=1.2)
def lost(b):
    """how so many people lost so much here isn't written on it"""
    board(b, 96); board(b, 150); S = '#7a5a34'
    for x, y in ((-58, 122), (62, 176)): b.flat((x - 15, y + 24, 22), (30, 0, 0), (0, -46, 0), ('paint', dict(col=S)), [[(0, 6), (15, 0), (30, 6), (28, 30), (15, 46), (2, 30)]], two=True, dens=1.2); b.tube([(x + 7 * np.cos(t), y + 3 + 7 * np.sin(t), 23) for t in np.linspace(.4, 5.6, 9)], 1.6, ('paint', dict(col='#8a2014')), 5, up=(0, 0, 1), dens=1.2)          # wooden shields, soft people's
    [b.turned([(6, y + 20), (7, y + 19), (5, y + 14), (10, y + 7), (7, y)], ('clay', {}), 8, (x, 15), dens=1.2) for x, y in ((-20, 96), (4, 96), (-50, 150))]; b.tube([(30, 98, 18), (44, 99, 16), (52, 104, 12)], [5, 6, 5], ('leather', dict(col='#6a4a2a')), 7, dens=1.2); b.tube([(66, 98, 18), (76, 99, 16), (82, 104, 12)], [5, 6, 5], ('leather', dict(col='#6a4a2a')), 7, dens=1.2)          # two boots, not a pair
    b.tube([(-6, 168, 14), (2, 158, 16), (20, 152, 18)], [2, 8, 11], ('cloth', dict(cols=('#2f6a34',), dirt=.6)), 8, dens=1.2); b.lathe([(.5, 190), (10, 170), (14, 154), (17, 150)], ('cloth', dict(cols=('#a89464',), dirt=.7)), 9, (34, 16), dens=1.2)          # hats
    b.flat((-32, 78, 124), (36, 0, 0), (0, -30, 24), ('paint', dict(col=S)), [[(0, 5), (18, 0), (36, 5), (33, 25), (18, 38), (3, 25)]], two=True, dens=1.2); b.beam((-14, 74, 122), (-14, 49, 124), 5, skin='timber', pal='old', dens=1.); b.turned([(9, 63), (10, 62), (6, 49)], ('clay', {}), 9, (36, 138), dens=1.2); b.beam((-60, 52, 128), (-44, 52, 150), 5, skin=('metal', dict(pal='brass')), dens=1.2); b.turned([(6, 51.5), (6.4, 50), (6, 49)], ('metal', dict(pal='brass')), 9, (56, 144), dens=1.4)
def small(b):
    """a shop by somebody who has seen a shop"""
    r = np.random.default_rng(9); board(b, 66, 150); [rock_(b, x, 66, 15, .9 + .3 * (j == 2), j + 3, ('burnt', 'ash')[j % 2]) for j, x in enumerate(np.linspace(-56, 56, 5))]
    b.flat((-70, 176, 6), (140, 0, 0), (0, -76, 0), ('planks', dict(pal='old', wide=19., along='u')), dens=1.); w = ('paint', dict(col='#d8ccb0', wornoff=.2)); C_ = lambda x, y, k: b.tube([(x + k * np.cos(t), y + k * np.sin(t), 8) for t in np.linspace(0, 6.2832, 11)], 1.7, w, 4, up=(0, 0, 1), dens=1.2)
    C_(-34, 136, 21); [b.beam((x, y, 8), (x + 1, y - 6, 8), 5, 2, (0, 0, 1), w) for x, y in ((-41, 144), (-28, 144))]; b.tube([(-44, 131, 8), (-34, 124, 8), (-24, 131, 8)], 1.6, w, 4, up=(0, 0, 1)); [b.beam(p, q, 3.4, 2, (0, 0, 1), w) for p, q in (((8, 154, 8), (8, 118, 8)), ((8, 154, 8), (26, 144, 8)), ((26, 144, 8), (8, 136, 8)), ((8, 136, 8), (28, 118, 8)), ((42, 152, 8), (42, 128, 8)), ((42, 122, 8), (42, 118, 8)))]          # Bernard's picture, and an R
    rock_(b, 40, 49, 140, 1.5, 4, 'grey'); [b.disc((40 + e * 6, 63, 158), (0, .1, 1), 3.4, 'bone', sides=8, up=(0, 1, 0), wear=0, dens=2.) for e in (-1, 1)]; [b.disc((40 + e * 5.6, 62.6, 158.7), (0, .1, 1), 1.6, 'black', sides=6, up=(0, 1, 0), wear=0, dens=2.) for e in (-1, 1)]; b.turned([(9, 56), (10, 55), (8, 49)], OLD, 9, (-52, 142), dens=1.2)
def food(b):
    board(b, 90); board(b, 142); from within import hang; r = np.random.default_rng(4)
    for y in (90, 142): [b.turned([(9 * k, y + 25 * k), (10 * k, y + 24 * k), (9 * k, y + 20 * k), (12.5 * k, y + 13 * k), (11 * k, y)], ('clay', dict(pal=skins.STONE['burnt'])) if j % 2 else IRON, 8, (x, 15), dens=1.1) for j, (x, k) in enumerate(zip(np.linspace(-72, 72, 6), r.uniform(.8, 1.1, 6)))]
    b.beam((-hw(118), 224, 118), (hw(118), 224, 118), 9, **PITCH); [hang(b, x, 220, 118, 136, w) for x, w in ((-60, 'meat'), (-24, 'meat'), (44, 'pan'))]; b.turned([(27, 66), (30, 63), (22, 49)], OLD, 11, (-44, 140), dens=1.); [b.turned([(.1, y + 9), (4.4, y + 7), (5, y + 3.4), (3, y)], ('timber', dict(pal='oak')), 7, (-44 + x, 140 + z), dens=1.4) for x, z, y in ((-13, 0, 58), (-2, 10, 58), (11, 2, 58), (0, -8, 59), (-3, 1, 64), (7, 9, 62), (-10, 9, 60))]; b.turned([(16, 60), (18, 59), (13, 49)], IRON, 10, (36, 140), dens=1.1); b.disc((36, 57, 140), (0, 1, 0), 15, 'coal', sides=10, wear=0)
def fill(b, g, s):
    y, R, H = C.level(3), C.inner(3), C.HIGH[3]; basket(b, 3, y - 26)
    for k, f in enumerate((armour, blades, stones, lost, small, food)): ringframe(b, R, FIRST + WIDE * (k + .5), y); booth(b, k); b.frame(); ringframe(b, R, FIRST + WIDE * (k + .5), y - 9); f(b); b.frame()
    for k in range(7): ringframe(b, R, FIRST + WIDE * k, y); between(b); b.frame()
    for a in (291, 341, 31): p = at(268, a, y); wheel(b, p[0], y + 262, p[2], y + H, 52.)
    for a, n, k, r in ((61, 'crate_', 1.8, 448), (94, 'keg', 1.6, 450), (62, 'sacks', 1.4, 384)):
        ringframe(b, r, a, y); prop(b, n, (0, 0, 0), a, k) if n != 'crate_' else (b.beam((0, 26, -26), (0, 26, 26), 52, 52, (0, 1, 0), 'planks', end='planks', dens=.9, pal='dark'), [b.beam((e * 26, 0, 27), (e * 26, 52, 27), 7, 4, (0, 0, 1), **PITCH) for e in (-1, 1)], b.beam((0, 68, -18), (4, 68, 18), 36, 32, (0, 1, 0), 'planks', end='planks', dens=.9, pal='old')); b.box(-26, 0, -26, 26, 52, 26); b.frame()
    for a, r in ((120, 262), (208, 262), (60, 262), (250, 262)): p = at(r, a, y); wheel(b, p[0], y + 262, p[2], y + H, 46.)
    for a in (95, 168, 192): ringframe(b, R, a, y); torch(b, 150, 170, 1.6); b.frame()
    ringframe(b, R, 256.5, y); cloth(b, 0, 300, 6, 60, 170); b.frame()
    ringframe(b, C.RIM + 8, 157, y, True); b.beam((-64, 17, 22), (64, 17, 22), 40, 10, (0, 1, 0), CAP, end=CAP, **K); [b.beam((e * 46, 13, 22), (e * 46, 0, 22), 20, 32, (0, 0, 1), COAL, **K) for e in (-1, 1)]; b.box(-64, 0, 0, 64, 22, 42, 'stone'); b.frame()          # a bench for those who can't make up their minds
