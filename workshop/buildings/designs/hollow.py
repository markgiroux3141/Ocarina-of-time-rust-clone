"""Houses for people at the bottom of a hole: thatch, turf, and a mill on a brook. Made for Underfield (workshop/underfield)."""
from buildings.parts import *
from buildings.rooms import *
from buildings.designs.village import frame_wall, gable_roof
from buildings.designs.forest import portal
from land import noise
STRAW = ('#1f160a', '#4c3a1a', '#80662f', '#ae9148', '#d8c07a')
def thatched(b, r, H, up, tilt=(0., 0.), bend=(0., 0.), pal=STRAW, sides=26, old=.4, mossy=0., wob=.02, seed=1):
    """a round roof of straw in three coats, on a wall of radius r whose top is H high. It may sit as crooked as it likes: tilt leans all of it, bend draws its tip aside, and
    under(angle, radius) says how high its underside is there, so that the wall can go up into it. Gives under"""
    X = np.array([.045, .10, .22, .42, .66, .90, 1.10, 1.25]); Y = np.array([1., .93, .77, .54, .30, .095, -.055, -.145]) * up; L = lambda x, z: tilt[0] * x + tilt[1] * z; top = lambda q: np.interp(q, X, Y)
    def at(a, q, y):
        """at that angle, q times r out, y over the wall's top"""
        k = np.clip(y / up, 0, 1.2) ** 1.7; w = 1 + wob * (np.sin(3 * a + seed) + .6 * np.sin(5 * a + 2 * seed)) * np.clip(q * 1.4 - .3, 0, 1); x, z = np.sin(a) * q * r * w, np.cos(a) * q * r * w; return np.stack([x + bend[0] * k, H + y + L(x, z) * np.clip(q * 1.5, 0, 1), z + bend[1] * k], -1)
    A = lambda u: np.radians(-180 + 360 * u); T = ('thatch', dict(pal=pal, old=old, row=46.)); lump = lambda a, q: 2.6 * np.sin(7 * a + 3 * q + seed) * q
    def coat(q0, q1, lift, n, thick=11.):
        """one coat, its cut end showing at the bottom"""
        f = lambda u, v: at(A(u), q0 + (q1 - q0) * v, top(q0 + (q1 - q0) * v) + lift + lump(A(u), q0 + (q1 - q0) * v) * (q1 - q0) ** .3); g = lambda u, v: at(A(u), q1 - .045 * v, top(q1) + lift + lump(A(u), q1) * (q1 - q0) ** .3 - thick * v); s = np.hypot((q1 - q0) * r, top(q0) - top(q1)); b.patch(f, (2 * np.pi * r * q1 * .85, s), T, sides, n, solid='wood'); b.patch(g, (2 * np.pi * r * q1, thick * 1.2), 'fringe2', sides, 1, solid='wall_nograb')
    coat(.62, 1.25, 0., 5, 13.); coat(.28, .72, 8., 4); coat(.045, .36, 15., 4, 10.)
    # its underside: from the cut end in to where the wall is, and on to where nobody sees
    low = lambda q: np.interp(q, [.55, .86, 1., 1.21], [Y[4] - 6, Y[5] - 19, top(1.) - 18, Y[7] - 12.5]); b.patch(lambda u, v: at(A(u), 1.21 - .5 * v, low(1.21 - .5 * v)), (2 * np.pi * r, r * .55), ('planks', dict(pal='dark', along='u', wide=9.)), sides, 3, solid='wall_nograb')
    for q, y in ((.655, 9.), (.305, 16.5)): b.tube([at(np.array(a), np.array(q), np.array(top(q) + y)) for a in np.linspace(-np.pi, np.pi, 19)], 2., 'rope', 5, up=(0, 1, 0))       # split hazel that holds the straw
    tip = at(np.array(0.), np.array(0.), np.array(up)); d = unit(vec(bend[0], up * .55, bend[1])); s = unit(vec(bend[0], 0, bend[1]) + vec(.01, 0, 0)); P = [tip + d * 46 + s * 13, tip + d * 34 + s * 5, tip + d * 22, tip + d * 12, tip - d * 14]; b.tube(P, [2, 6.5, 8, 5.2, 10.5], T, 9, up=(0, 0, 1), dens=1.3); b.tube([tip + d * 15, tip + d * 10], 6.6, 'rope', 9, up=(0, 0, 1)); [b.card(P[0] + vec(x, 9, z), 13, 17, t, ('tuft', dict(pal=pal)), wear=0) for x, z, t in ((0, 0, 20), (2, 1, 110))]
    for a in np.arange(sides) * 2 * np.pi / sides:      # straw that hangs, and rafters
        q = at(np.array(a), np.array(1.225), np.array(low(1.21) + 5)); b.card(q, 40, b.r.uniform(13, 26), np.degrees(a), ('fringe', dict(pal=pal)), wear=0)
    for a in np.arange(14) * 2 * np.pi / 14 + .22: p, q = [at(np.array(a), np.array(k), np.array(low(k) - 5.)) for k in (.9, 1.15)]; b.beam(p, q, 7, 7, pal='dark', ends=(0, 1))
    return lambda a, q=1.: at(np.asarray(a, float), np.asarray(q, float), np.asarray(low(q), float))[..., 1]
def hut(seed, r=112., H=146., up=168., tilt=(.10, .07), bend=(30., -12.), wall=dict(), wood='dark', pal=STRAW, windows=((-58, 0), (66, 0), (180, 0)), flowers=None, chimney_=128., stone='grey', braces=((94, 1), (266, -1), (150, 1), (210, -1)), posts=9):
    """a round house of daub between posts, its roof a hat that doesn't quite fit"""
    b = Build(seed); rr = lambda a, v=0.: r * (1 + .012 * np.sin(3 * a + seed) + .008 * np.sin(7 * a)); under = thatched(b, r, H, up, tilt, bend, pal, seed=seed); B = 116.; D = ('plaster', {**dict(bare=.16, under='wattle'), **wall}); g = np.degrees(np.arcsin(44 / r)) / 360; us = np.unique(np.concatenate([np.linspace(0, 1, 25), [.5 - g, .5 + g]])); us = us[(np.abs(us - .5) > g - 1e-6) | (np.abs(us - .5) < 1e-6)]; A = lambda u: np.radians(-180 + 360 * u); W = 2 * np.pi * r
    P = lambda y0, y1: (lambda u, v: np.stack([np.sin(A(u)) * rr(A(u)), (y1(A(u)) if callable(y1) else y1) * (1 - v) + y0 * v, np.cos(A(u)) * rr(A(u))], -1)); hole = ((.5 - g + 1e-4, .5 + g - 1e-4, -1, 2),); b.add(Chart(P(0., B), (W, B), D, us=us, vs=(0, .5, 1), skip=hole, solid='wall_nograb', seed=seed * 7.)); b.add(Chart(P(B, lambda a: under(a) + 9), (W, H - B + 20), D, us=np.linspace(0, 1, 25), solid='wall_nograb', seed=seed * 7. + 1))
    # the stones it stands on, but for the door; the ring of oak at the height of a door
    b.turned([(r - 3, 25), (r + 5, 24), (r + 8, 12), (r + 9, -14)], ('rubble', dict(pal=stone, size=(24, 15, 24))), 24, us=us, skip=hole, solid='wall_nograb', rough=lambda Q: 1.6 * noise(Q, 26, 2, seed)); b.tube([(np.sin(a) * (rr(a) + .5), B, np.cos(a) * (rr(a) + .5)) for a in np.linspace(-np.pi, np.pi, 25)], 5, 'timber', 6, up=(0, 1, 0), pal=wood)
    for a in np.linspace(34, 326, posts): q = np.radians(a); d = float(rr(q)) + 1; b.beam((np.sin(q) * d, float(under(q)) + 4, np.cos(q) * d), (np.sin(q) * (d + 1), 14, np.cos(q) * (d + 1)), 10, 8, (np.sin(q), 0, np.cos(q)), pal=wood, n=2)
    for a, s in braces: b.tube([(np.sin(q) * (rr(q) + 1), y, np.cos(q) * (rr(q) + 1)) for q, y in ((np.radians(a + s * 25 * k), 30 + 84 * k) for k in np.linspace(0, 1, 6))], 3.6, 'timber', 6, up=(0, 1, 0), pal=wood)
    portal(b, r + 1, deep=30, wood=wood); b.doorway((0, 0, r + 6), step=34); b.flat((-42, 3, r + 31), (84, 0, 0), (0, 0, 34), 'slabstone', pal=stone, solid='stone'); b.flat((-42, 3, r + 65), (84, 0, 0), (0, -5, 0), 'slabstone', pal=stone)
    for a, k in windows: q = np.radians(a); d = float(rr(q)) + 1.5; window(b, (np.sin(q) * d, 48, np.cos(q) * d), a, 34 - 4 * k, 40 - 4 * k, wood, box_=flowers if k == 0 else None)
    if chimney_ is not None: q = np.radians(chimney_); chimney(b, np.sin(q) * (r + 6), np.cos(q) * (r + 6), -8, H + up * .62, 44, 40, pal=stone, pots=1)
    lantern(b, (-34, 106, r + 25), 3, .8); a = np.radians(np.linspace(28, 332, 26)); tufts(b, np.stack([np.sin(a) * (r + 13), 0 * a, np.cos(a) * (r + 13)], -1), 46, spread=5); return b
def smithy():
    """grey, low and sooty, its hat pushed back"""
    b = hut(701, 114, 144, 164, (.11, .08), (26, -20), dict(pal=('#2e261c', '#5c4e3a', '#877659', '#ab9a78', '#cdbe9c'), bare=.24), 'dark', windows=((-60, 0), (180, 1)), chimney_=104., posts=10)
    woodpile(b, -166, -112, 48, 3, 6.5, 40); barrel(b, 62, 128); return b
def crooked():
    """taller, whitewashed once, with flowers. The roof has begun to go its own way"""
    b = hut(703, 110, 152, 214, (-.13, .05), (-58, 18), dict(bare=.09), 'oak', ('#231a0c', '#54421e', '#8c7236', '#bca052', '#e6d08c'), ((-60, 0), (62, 0), (180, 0)), '#d8506a', 214., 'warm'); crate(b, 66, 128, 0, 24, 18); pot(b, 92, 112, 0, .8); return b
def burrow():
    """a green hill with a front door"""
    b = Build(705); cut = 62.; RX, RZ, H = 196., 176., 178.; k = np.sqrt(1 - (cut / RZ) ** 2); wc, hc = RX * k, H * k; T = ('ground', dict(base='grass', second='lush', steep='grass')); g = lambda P: 5 * noise(P, (90, 60, 90), 2, 31)
    def hill(u, v):
        """from the front backwards, each cut through it half a round"""
        z = cut - (cut + RZ) * np.sin(v * np.pi / 2) ** 1.15; s = np.sqrt(np.maximum(1 - (z / RZ) ** 2, 0)); a = np.pi * u; P = np.stack([np.cos(a) * RX * s, np.sin(a) ** .9 * H * s - 9, z], -1); return P + (g(P) * np.clip(v * 8, 0, 1))[..., None] * vec(0, 1, 0)
    b.patch(lambda u, v: hill(1 - v, u), (330, 520), T, 9, 18, solid='wood', wear=.3)
    # its front: stones up to the turf, a hood of oak along the edge of them, grass that hangs over
    n = 18; X = np.unique(np.concatenate([np.linspace(-wc, wc, n + 1), [-30, 30]])); top = lambda x: hc * np.sqrt(np.maximum(1 - (np.asarray(x) / wc) ** 2, 0)) ** .9 - 6; TP = hc + 12; Q = []
    for x0, x1 in zip(X, X[1:]): f = 100. if abs(x0 + x1) < 60 else -10.; q = [(x0 + wc, TP - max(float(top(x0)), f)), (x1 + wc, TP - max(float(top(x1)), f)), (x1 + wc, TP - f), (x0 + wc, TP - f)]; q = [p for i, p in enumerate(q) if i == 0 or np.hypot(p[0] - q[i - 1][0], p[1] - q[i - 1][1]) > .05]; Q += [q] if len(q) > 2 else []
    b.flat((-wc, TP, cut + 3), (2 * wc, 0, 0), (0, -TP - 10, 0), ('rubble', dict(pal='warm', size=(30, 18, 30))), Q, solid='wall_nograb')
    a = np.linspace(.0, np.pi, 19); arc = [(np.cos(x) * (wc + 3), float(np.sin(x) ** .9) * hc - 7, cut + 5) for x in a]; b.tube(arc, 9, 'bark', 8, up=(0, 0, 1), size=9., solid='wall_nograb'); b.tube([(x * .985, y * .97 - 2, cut + 7) for x, y, z in arc], 4, 'timber', 6, up=(0, 0, 1), pal='oak')
    E = lambda x, up_=0.: vec(np.cos(x) * (wc + 7), np.sin(x) ** .9 * (hc + 4) - 3 + up_, cut + 15)
    for i in range(22):      # each hangs along the edge as it bends
        x0, x1 = [np.pi * np.clip((i + k) / 22, .004, .996) for k in (1.25, -.25)]; h0, h1 = b.r.uniform(13, 27, 2); o = vec(0, 0, b.r.uniform(-1, 2)); b.four(E(x0) + o, E(x1) + o, E(x1) + o - [0, h1, 0], E(x0) + o - [0, h0, 0], 'fringe', two=True, wear=0, pal=('#18240c', '#33481a', '#567030', '#7c9444', '#a8b868'))
    b.frame((0, 0, cut + 3)); framed(b, thick=12, out=13, deep=17, skin='timber', lintel=8, pal='oak'); b.beam((-46, 122, 10), (46, 122, 10), 11, 8, (0, 1, 0), pal='dark', bend=-8, n=5); b.frame(); b.doorway((0, 0, cut + 3), step=20); b.flat((-46, 3, cut + 3), (92, 0, 0), (0, 0, 46), 'slabstone', pal='warm', solid='stone'); b.flat((-46, 3, cut + 49), (92, 0, 0), (0, -6, 0), 'slabstone', pal='warm')
    for x, r in ((-88, 21), (88, 21)): b.tube([(x + np.sin(q) * (r + 5), 60 + np.cos(q) * (r + 5), cut + 6) for q in np.linspace(0, 2 * np.pi, 15)], 5, ('slabstone', dict(pal='warm')), 6, up=(0, 0, 1)); round_window(b, (x, 60, cut + 4), 0, r, 'oak')
    # what comes out of the top, a bench by the door, a bed of flowers
    chimney(b, 74, -44, 88, H + 54, 38, 36, pal='warm'); b.beam((-128, 20, cut + 24), (-62, 20, cut + 24), 20, 5, (0, 1, 0), 'planks', pal='pale', solid='wood'); [b.beam((x, 18, cut + 24), (x, -3, cut + 24), 6, 15, (0, 0, 1), pal='oak') for x in (-118, -72)]; pot(b, 60, cut + 26, 0, .8); pot(b, 132, cut + 22, 0, 1.); [b.card((x, 22 + b.r.uniform(-3, 5), cut + 24 + b.r.uniform(-6, 6)), 26, 22, b.r.uniform(-60, 60), ('posy', dict(col=c)), wear=0) for x, c in zip(np.linspace(76, 128, 9), ('#e8c040', '#d8506a', '#e8e0d0') * 3)]
    lantern(b, (52, 112, cut + 24), 4, .8); b.beam((52, 114, cut + 28), (52, 114, cut), 4, pal='dark'); a = np.radians(np.linspace(68, 292, 24)); tufts(b, np.stack([np.sin(a) * (RX + 2), 0 * a, np.cos(a) * (RZ + 2)], -1), 50, spread=9); r = b.r
    for _ in range(44): u, v = r.uniform(.1, .9), r.uniform(.03, .85); p = hill(np.array(u), np.array(v)); b.card(p + [0, 13, 0], 22, 16, r.uniform(-90, 90), 'tuft', wear=0)
    for _ in range(9): u, v = r.uniform(.2, .8), r.uniform(.05, .7); p = hill(np.array(u), np.array(v)); b.card(p + [0, 15, 0], 20, 17, r.uniform(-90, 90), ('posy', dict(col=str(r.choice(['#e8e0d0', '#e8c040', '#c890d8'])))), wear=0)
    return b
def watermill(at_x=124., wheel_y=40., R=70.):
    """stone below, boards above, its wheel to the east. The wheel itself is its place's to turn: its axle is at (at_x, wheel_y, -14)"""
    b = Build(707); W, D, H, J, H2, G = 82, 104, 118, 9, 84, 86; S = dict(pal='grey', size=(30, 18, 30)); door = -14
    b.wall((-W, D), (W, D), -14, H, 'rubble', ((door + W - 30, 14, 60, 100),), **S); b.wall((W, D), (W, -D), -14, H, 'rubble', **S); b.wall((W, -D), (-W, -D), -14, H, 'rubble', **S); b.wall((-W, -D), (-W, D), -14, H, 'rubble', **S)
    for x in (-W, W):
        for z in (-D, D): b.beam((x, H, z), (x, -14, z), 21, 21, (0, 0, 1), 'ashlar', end='slabstone', pal='grey', row=20., wide=40.)
    b.frame((door, 0, D)); framed(b, thick=14, out=11, deep=17, lintel=7, pal='dark'); b.frame(); b.doorway((door, 0, D), step=16); b.flat((door - 48, 3, D), (96, 0, 0), (0, 0, 42), 'slabstone', pal='grey', solid='stone'); b.flat((door - 48, 3, D + 42), (96, 0, 0), (0, -8, 0), 'slabstone', pal='grey')
    w, d = W + J, D + J; b.flat((-w, H, d), (2 * w, 0, 0), (0, 0, -2 * d), 'planks', along='v', pal='dark'); [b.beam((x, H - 5, -d - 5), (x, H - 5, d + 5), 9, 10, pal='dark') for x in np.linspace(-w + 7, w - 7, 7)]; P = dict(skin=('planks', dict(pal='old', nails=60., wide=13.)), wood='dark'); y0, y1 = H, H + H2; X = 2 * w; Z = 2 * d
    frame_wall(b, (-w, d), (w, d), y0, y1, (5, X / 2, X - 5), gable=G, **P); frame_wall(b, (w, d), (w, -d), y0, y1, (5, Z / 3, 2 * Z / 3, Z - 5), **P); frame_wall(b, (w, -d), (-w, -d), y0, y1, (5, X / 2, X - 5), gable=G, **P); frame_wall(b, (-w, -d), (-w, d), y0, y1, (5, Z / 3, 2 * Z / 3, Z - 5), **P)
    window(b, (-w * .5, y0 + 24, d), 0, 32, 38, 'oak'); window(b, (w * .5, y0 + 24, d), 0, 32, 38, 'oak'); round_window(b, (0, y1 + 26, d + 1), 0, 14, 'oak'); window(b, (-w, y0 + 24, 20), -90, 34, 38, 'oak'); window(b, (-W, 48, -10), -90, 34, 38, 'oak'); window(b, (0, 44, -D), 180, 32, 38, 'oak')
    b.frame((0, 0, 0), 90); gable_roof(b, d, w, y1, G, ('shingles', dict(pal='bark', row=19., wide=14., ragged=1.5, uneven=.32)), over=(20, 22), sag=15., kick=8.); [b.beam((s * (d + 21), y1 + G + 5, 0), (s * (d + 21), y1 - 15, t * (w + 21)), 5, 13, (0, 1, 0), pal='dark', bend=5) for s in (-1, 1) for t in (-1, 1)]; b.frame()
    # a beam out of the gable to haul sacks up with, and one that hangs there
    b.beam((0, y1 + 58, d - 10), (0, y1 + 58, d + 62), 9, 10, pal='dark'); b.tube([(0, y1 + 53, d + 54), (0, 96, d + 54)], 1.6, 'rope', 5); b.tube([(0, 100, d + 54), (0, 90, d + 54), (0, 74, d + 54), (0, 58, d + 54)], [3, 6, 15, 13], ('cloth', dict(cols=('#b49a6c',), dirt=.9)), 9, caps=(0, 1), cap=('cloth', dict(cols=('#b49a6c',)))); lantern(b, (door + 44, 112, D + 20), 3, .8); b.beam((door + 44, 113, D + 24), (door + 44, 113, D - 2), 4, pal='dark')
    # where the axle goes in, and the trough that brings the water
    b.beam((W + 2, wheel_y + 16, -14), (W + 2, wheel_y - 16, -14), 34, 8, (1, 0, 0), pal='dark'); [b.beam((at_x + 34, wheel_y + 18, -14 + s * 4), (at_x + 34, -44, -14 + s * 26), 11, 11, (1, 0, 0), pal='dark') for s in (-1, 1)]; b.beam((at_x + 34, wheel_y - 8, -34), (at_x + 34, wheel_y - 8, 6), 9, 9, (0, 1, 0), pal='dark')
    ty = wheel_y + R + 13; z0, z1 = -20, -262; b.beam((at_x, ty, z0), (at_x, ty + 18, z1), 38, 4, (0, 1, 0), 'planks', pal='old'); [b.beam((at_x + s * 19, ty + 9, z0), (at_x + s * 19, ty + 27, z1), 4, 21, (0, 1, 0), 'planks', pal='old', along='v') for s in (-1, 1)]; b.flat((at_x - 17, ty + 27, z1), (34, 0, 0), (0, -18, z0 - z1), 'flow', flow=(0, -10), opacity=.8) if 0 else b.flat((at_x - 17, ty + 27, z1), (34, 0, 0), (0, -18, z0 - z1), 'water')
    for z in (-96, -196, -254): [b.beam((at_x + s * 14, ty + 4, z), (at_x + s * 25, -40, z), 8, 8, (0, 0, 1), pal='old') for s in (-1, 1)]; b.beam((at_x - 27, ty - 4, z), (at_x + 27, ty - 4, z), 8, 8, pal='old'); b.beam((at_x - 20, 30, z), (at_x + 17, ty - 12, z), 5, 5, pal='old')
    [b.tube([(x, 34, z), (x, 20, z), (x, 0, z)], [5, 15, 14], ('cloth', dict(cols=('#b49a6c',), dirt=.9)), 8, caps=(1, 0), cap='cloth', cols=('#b49a6c',)) for x, z in ((46, D + 22), (72, D + 18))]; b.box(32, 0, D, 88, 34, D + 36); barrel(b, -W + 6, D + 22); tufts(b, [(-W - 9, 0, D + 6), (-W - 9, 0, -D - 9), (W, 0, -D - 9)], 34); tufts(b, [(-W, 0, D + 9), (door - 50, 0, D + 9)], 5); return b
def hut_in(seed=711, cols=('#6e2a24', '#b39a68'), pal='dark', smith=False):
    b = Build(seed); R, H = 138, 126; round_(b, R, H, ('plaster', dict(bare=.10, under='wattle')), dome=([(5, H + 150), (30, H + 118), (66, H + 74), (106, H + 30), (R + 6, H - 4)], ('thatch', dict(row=60.))), wood=pal, open_=False)
    for a in np.arange(10) * np.pi / 5 + .31: q = lambda r, y: (np.sin(a) * r, y, np.cos(a) * r); b.tube([q(9, H + 134), q(62, H + 66), q(R - 3, H - 8)], [4, 6, 7], 'timber', 7, up=(0, 1, .1), pal=pal); b.beam(q(R - 2, H - 4), q(R - 2, 0), 12, 9, (np.sin(a), 0, np.cos(a)), pal=pal)
    b.tube([(np.sin(a) * 74, H + 52, np.cos(a) * 74) for a in np.linspace(-np.pi, np.pi, 25)], 5, 'timber', 6, up=(0, 1, 0), pal=pal); hearth(b, -96, -72, 53, 82, 150, 'rubble', 'grey'); bed(b, 86, -62, 34, cols); table(b, 6, -30, 8); stool(b, -28, 6); stool(b, 44, 4); cupboard(b, 14, -R + 13, 0, 58, 92, pal=pal); carpet(b, 0, 72, 62, 80, 4); daylight(b, (R - 4, 56, 22), -90, 32, 40, wood=pal, k=1.2); daylight(b, (-R + 4, 56, 22), 90, 32, 40, wood=pal, k=1.2); lantern(b, (24, H + 40, 40), 50, 1.1, reach=130); herbs(b, [(np.sin(a) * 100, H + 14, np.cos(a) * 100) for a in (2.5, 2.8, 3.2, 3.5)]); barrel(b, 112, 58) if smith else pot(b, 108, 62); return b
def shop_in():
    """the lamp house from inside: he sells what people bring back up out of the mud, and burns a light over all of it"""
    b = Build(723); W, D, H = 188, 160, 146; square(b, W, D, H, ('plaster', dict(bare=.07, under='wattle')), fk=dict(pal='old'), wood='oak', joists=4)
    b.beam((-W, 98, -D + 2), (W, 98, -D + 2), 4, 8, (0, 1, 0), pal='oak', ends=(0, 0)); [b.beam((x, H - 6, -D + 4), (x, 0, -D + 4), 9, 8, (0, 0, 1), pal='oak') for x in (-112, 112)]; carpet(b, 0, 40, 150, 104, 2, ('#5a2a1e', '#a8864a', '#2f4230', '#c4b088')); daylight(b, (-W + 1, 62, 40), 90, 36, 44, wood='oak', k=1.1); daylight(b, (W - 1, 62, 40), -90, 36, 44, wood='oak', k=1.1)
    for x, z, d, s in ((-74, 46, 22, 1.2), (78, 58, 26, 1.2), (-150, -96, 20, .9), (156, -92, 16, .8), (-146, 30, 14, .7), (150, 14, 20, .7), (-40, 128, 12, .7), (104, 126, 18, .8)): lantern(b, (x, H - 12, z), d, s, reach=140 if s > 1 else 80, power=.9 if s > 1 else .5)
    return b
def burrow_in():
    """round corners everywhere, and roots that have come through the ceiling"""
    b = Build(713); R, H = 146, 104; S = ('plaster', dict(bare=.05, under='wattle', pal=('#4a3a22', '#87714a', '#bfa87a', '#dfcda4', '#f4ead0'))); round_(b, R, H, S, ('planks', dict(pal='pale')), dome=([(4, H + 50), (54, H + 44), (104, H + 24), (R + 6, H - 3)], S), wood='oak', rough=lambda P: 3 * noise(P, 70, 2, 4), open_=False)
    for a in np.arange(8) * np.pi / 4 + .39: q = lambda r, y: (np.sin(a) * r, y, np.cos(a) * r); b.tube([q(8, H + 46), q(56, H + 39), q(104, H + 20), q(R - 4, H - 12), q(R - 2, 40), q(R - 1, 0)], [6, 7, 8, 9, 9, 11], 'timber', 7, up=(np.cos(a), 0, -np.sin(a)), pal='oak')
    for a, l in ((.9, 22), (2.2, 30), (3.6, 20), (5.1, 26)): x, z = np.sin(a) * 82, np.cos(a) * 82; b.tube([(x, H + 36, z), (x + 5, H + 34 - l * .5, z - 3), (x - 2, H + 34 - l, z + 6)], [3, 1.8, .4], 'bark', 5, size=5.)
    hearth(b, 8, -R + 14, 0, 84, 128, 'rubble', 'warm', size=(20, 13, 20)); bed(b, 96, -34, 14, ('#3f5a30', '#a09058'), 'pale'); table(b, -42, -10, 62); stool(b, -78, 26); stool(b, -8, 16); cupboard(b, -R + 15, -26, 78, 54, 84, pal='oak'); carpet(b, 6, 66, 66, 84, -3, ('#3a4c26', '#a88c48', '#6a3420', '#c8b484')); daylight(b, (-108, 58, 90), 130, r=18, wood='oak', k=1.3); daylight(b, (108, 58, 90), -130, r=18, wood='oak', k=1.3); lantern(b, (10, H + 40, 24), 26, 1.1, reach=130); pot(b, 118, 40); pot(b, 104, 58, 0, .7); return b
def tree_in():
    """the hollow of a tree that's still growing: bark round it, a bed up against it, what a boy has carried up four hundred steps"""
    b = Build(719); R, H = 150, 134; B = ('bark', dict(size=26.)); round_(b, R, H, B, 'planks', dome=([(26, H + 118), (52, H + 84), (96, H + 40), (R + 6, H - 3)], B), wood='oak', rough=lambda P: 6 * noise(P, (50, 170, 50), 2, 5), open_=False); b.disc((0, H + 117, 0), (0, -1, 0), 28, 'black', sides=12)
    for a in np.arange(9) * 2 * np.pi / 9 + .36: q = lambda r, y: (np.sin(a) * r, y, np.cos(a) * r); b.tube([q(30, H + 108), q(88, H + 40), q(134, H - 12), q(R - 6, 62), q(R - 5, 0)], [5, 8, 10, 11, 17], ('bark', dict(size=12.)), 7, up=(0, 1, .1))
    bed(b, 100, -44, 24, ('#2f5a34', '#b8a468')); hearth(b, -98, -78, 52, 74, 140, 'rubble', 'warm', size=(18, 12, 18)); table(b, -44, 20, 24); stool(b, -78, 44); stool(b, -8, 34); cupboard(b, 12, -R + 15, 0, 56, 90, what='books', pal='oak'); carpet(b, 34, 24, 96, 82, 14, ('#2f5a34', '#b08c44', '#7a3422', '#d0bc88')); daylight(b, (R - 7, 66, 30), -98, r=20, wood='oak', k=1.3); daylight(b, (-R + 7, 66, 4), 90, r=20, wood='oak', k=1.3); daylight(b, (86, 74, 118), -146, r=17, wood='oak', k=1.2); lantern(b, (16, H + 40, 10), 58, 1.1, reach=140); herbs(b, [(np.sin(a) * 100, H + 18, np.cos(a) * 100) for a in (-1.5, -1.2, -.9)])
    pot(b, 112, 74); pot(b, 92, 92, 0, .7); crate(b, -112, 56, 0, 30, 24); barrel(b, 62, -118, 0, .85); return b
