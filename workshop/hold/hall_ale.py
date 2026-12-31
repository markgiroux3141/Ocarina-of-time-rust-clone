"""The second hall: where they drink what they take for beer. A bar as long as a street, casks as large as the drinkers, and one table for each argument."""
from halls import *
def cask(b, k):
    """on its side, its end to the drinkers. Whatever's in it has been in it for long"""
    p = ('planks', dict(pal='pitch', wide=17., along='v')); b.tube([(0, 74, 112), (0, 74, 84), (0, 74, 56), (0, 74, 28), (0, 74, 2)], [50, 57, 60, 57, 50], p, 14, up=(0, 1, 0), dens=.8); b.disc((0, 74, 106), (0, 0, 1), 47, ('planks', dict(pal='dark', wide=18.)), sides=14, up=(0, 1, 0), **K); b.tube([(0, 74, 113), (0, 74, 104)], [51, 46], OLD, 14, up=(0, 1, 0), dens=.8)
    [b.tube([(0, 74, z + 6), (0, 74, z + 5), (0, 74, z - 5), (0, 74, z - 6)], [r - 3, r, r, r - 3], OLD, 14, up=(0, 1, 0), dens=.8) for z, r in ((103, 54), (74, 61.5), (36, 61.5))]
    for z in (30, 88): [b.beam((e * 58, 0, z), (e * 30, 26, z), 20, 26, (0, 1, 0), PITCH['skin'], pal='pitch', dens=.8) for e in (-1, 1)]; b.beam((-60, 6, z), (60, 6, z), 18, 12, (0, 1, 0), PITCH['skin'], pal='pitch', dens=.8)
    b.tube([(0, 44, 104), (0, 44, 124)], 5, ('metal', dict(pal='brass')), 7, up=(0, 1, 0)); b.tube([(0, 45, 121), (0, 33, 122)], [4, 3], ('metal', dict(pal='brass')), 6); b.beam((-9, 53, 120), (9, 53, 120), 3.4, 3.4, (0, 1, 0), OLD); b.beam((0, 53, 120), (0, 46, 120), 3, 3, (0, 0, 1), OLD); b.box(-60, 0, -10, 60, 132, 116)
def mug(b, x, y, z, k=1.): b.lathe([(8.4 * k, y + 17 * k), (9.4 * k, y)], ('metal', dict(pal='steel', rust=.5)), 8, (x, z), dens=1.1); b.disc((x, y + 14.5 * k, z), (0, 1, 0), 8.2 * k, 'bone', sides=8, wear=0, dens=1.); b.lathe([(7.4 * k, y + 13 * k), (8.4 * k, y + 17 * k)][::-1], OLD, 8, (x, z), two=True, dens=.9); b.tube([(x + 8 * k, y + 14 * k, z), (x + 14 * k, y + 12 * k, z), (x + 14 * k, y + 5 * k, z), (x + 8 * k, y + 3 * k, z)], 1.7 * k, OLD, 5, up=(0, 0, 1), dens=1.)
def bar(b, g, y):
    r0, r1, a0, a1, h = 396., 432., 24., 84., 37.; curb(b, r0 + 6, a0, a1, y + h - 6, y, ('ashlar', dict(pal='burnt', row=20., wide=44.)), dens=1.1); curb(b, r1 - 6, a0, a1, y + h - 6, y, COAL, False, dens=.8); flat(b, r0 - 6, r1, a0, a1, y + h, ('planks', dict(pal='dark', wide=14., along='u')), dens=1.2, wear=.4); curb(b, r0 - 6, a0, a1, y + h, y + h - 9, ('planks', dict(pal='pitch', along='u')), dens=1.); curb(b, r1, a0, a1, y + h, y + h - 9, ('planks', dict(pal='pitch', along='u')), False, dens=1.); flat(b, r0 - 6, r0 + 8, a0, a1, y + h - 9, 'black', True, dens=.4)
    for a, f in ((a0, False), (a1, True)): across(b, r0 - 6, r1, a, y, y + h, CAP, f, **K)
    curb(b, r0 - 4, a0, a1, y + 9, y, CAP, dens=.8); flat(b, r0 - 4, r0 + 8, a0, a1, y + 9, CAP, dens=.8)
    for a in np.linspace(a0 + 1, a1 - 1, 9): ringframe(b, r0 + 4, a, y); b.beam((0, h - 8, 3), (0, 0, 3), 12, 9, (0, 0, 1), OLD, **K); b.tube([(0, 22, 10), (0, 22, 7)], [1, 5], IRON, 6, up=(0, 1, 0), dens=1.); b.frame()
    g.wall(r0 - 6, a0, a1, y, y + h, 'planks', 'wall_nograb', True, n=16); g.wall(r1, a0, a1, y, y + h, 'planks', 'wall_nograb', False, n=16); g.floor(r0 - 6, r1, a0, a1, y + h, 'planks', 'wood', n=16); [g.quad(at(r0 - 6, a, y), at(r1, a, y), at(r1, a, y + h), at(r0 - 6, a, y + h), (at(1, a + 1) - at(1, a)) * f, 'planks', 'wall_nograb') for a, f in ((a0, -1), (a1, 1))]
    for a in (34, 54, 74):          # iron over the joints
        b.beam(tuple(at(r0 - 8, a, y + h + .8)), tuple(at(r1 + 2, a, y + h + .8)), 11, 2.4, (0, 1, 0), OLD, end=OLD, dens=1.); b.beam(tuple(at(r0 - 7.4, a, y + h + 2)), tuple(at(r0 - 7.4, a, y + h - 12)), 11, 2.4, tuple(-at(1, a, 0)), OLD, end=OLD, dens=1.); b.beam(tuple(at(r0 - 6, a, y + 9.8)), tuple(at(r0 + 6, a, y + 9.8)), 11, 2.4, (0, 1, 0), OLD, end=OLD, dens=1.); b.beam(tuple(at(r0 - 5.4, a, y + 11)), tuple(at(r0 - 5.4, a, y)), 11, 2.4, tuple(-at(1, a, 0)), OLD, end=OLD, dens=1.)
    u0, u1, k0, k1 = 436., 476., 44., 60.; flat(b, u0, u1, k0, k1, y + 14, ('planks', dict(pal='dark', wide=14., along='u')), dens=1., wear=.4); curb(b, u1, k0, k1, y + 14, y, PITCH['skin'], False, dens=.8); [across(b, u0, u1, a, y, y + 14, PITCH['skin'], f, dens=.8) for a, f in ((k0, False), (k1, True))]; g.floor(u0, u1, k0, k1, y + 14, 'planks', 'wood', n=6); g.wall(u1, k0, k1, y, y + 14, 'planks', 'wall_nograb', False, n=6)          # boards for who pours, to be seen over it
    r = np.random.default_rng(2)
    for a in (27, 37, 40, 47, 57, 66.5, 70, 77, 81):
        p = at(r0 + r.uniform(4, 22), a, 0); mug(b, p[0], y + h, p[2], r.uniform(.8, 1.05))
    p = at(414, 62.5, 0); b.turned([(20, y + h + 26), (23, y + h + 24), (20, y + h + 8), (10, y + h)], IRON, 11, (p[0], p[2]), dens=1.); b.disc((p[0], y + h + 21, p[2]), (0, 1, 0), 20, 'brew', wear=0, sides=11); p = at(412, 32, 0); b.beam((p[0] - 9, y + h + 6, p[2]), (p[0] + 9, y + h + 6, p[2]), 14, 12, (0, 1, 0), COAL, end=COAL, **K)
    for a in (33, 49, 72): ringframe(b, 352 - 44 * (a == 49), a, y); b.frame()
def seat(b, a, r, y, T_, tilt=0):
    """a table and stumps to sit on; T_: where they stand, by the clock"""
    ringframe(b, r, a, y); tablet(b, 50); [rnd(b, 20, 22, x=np.sin(np.radians(t)) * 82, z=np.cos(np.radians(t)) * 82, skin=CAP2, sides=8) for t in T_]
def fill(b, g, s):
    y, R, H = C.level(1), C.inner(1), C.HIGH[1]; bar(b, g, y); basket(b, 1, y - 14)
    for j, a in enumerate((24, 37.5, 51, 64.5, 78)): ringframe(b, R, a, y); cask(b, j); b.frame()
    for a0, a1 in ((18, 84),):          # a shelf over them, full of what's left of other evenings
        flat(b, R - 44, R + 2, a0, a1, y + 176, 'planks', dens=.8); curb(b, R - 44, a0, a1, y + 176, y + 167, PITCH['skin'], dens=.8); flat(b, R - 44, R + 2, a0, a1, y + 167, 'planks', True, dens=.6); [across(b, R - 44, R, a, y + 167, y + 176, PITCH['skin'], f) for a, f in ((a0, False), (a1, True))]; r = np.random.default_rng(5)
        for a in np.arange(a0 + 1.6, a1, 1.95):
            p = at(R - 22 + r.uniform(-6, 6), a, 0); k = r.uniform(.8, 1.4); q = r.random()
            if q < .4: b.turned([(4 * k, y + 176 + 26 * k), (5 * k, y + 176 + 25 * k), (4 * k, y + 176 + 18 * k), (9 * k, y + 176 + 12 * k), (8 * k, y + 176)], ('clay', dict(pal=skins.STONE['burnt'])) if q < .2 else IRON, 7, (p[0], p[2]), dens=1.)
            elif q < .72: mug(b, p[0], y + 176, p[2], k)
            elif q < .85: b.turned([(.1, y + 176 + 17 * k), (9 * k, y + 176 + 14 * k), (11 * k, y + 176 + 5 * k), (8 * k, y + 176)], 'bone', 7, (p[0], p[2]), dens=1.)
        for a in np.arange(a0 + 3, a1, 12): ringframe(b, R, a, y); b.beam((0, 126, 0), (0, 166, 38), 9, 11, (0, 1, 0), **{**PITCH}); b.frame()
    # the fire, and what turns over it
    ringframe(b, R, 102, y); import within; q = b.M, b.at; w = Build(3); w.furnace = None; within.furnace(w, 0, 0, 0, 124, 230, 78, 1.9); b.charts += [c.moved(q[0], q[1]) for c in w.charts]; b.lamps += [(q[0] @ p + q[1], *m) for p, *m in w.lamps]; b.boxes += [(P @ q[0].T + q[1], f) for P, f in w.boxes]; b.frame(q[1], M=q[0])
    [b.beam((e * 74, 62, 74), (e * 74, 0, 74), 7, skin=OLD, **K) for e in (-1, 1)]; b.beam((-86, 58, 74), (86, 58, 74), 5, skin=OLD, **K); b.tube([(-44, 58, 74), (-30, 58, 74), (4, 58, 74), (36, 58, 74), (50, 58, 74)], [4, 15, 20, 13, 3], ('hide', dict(s=1)), 9, up=(0, 1, 0), dens=.9); [b.tube([(e * 46, 56, 74), (e * 58, 66, 74)], [5, 3], 'bone', 6, up=(0, 0, 1)) for e in (-1, 1)]; b.box(-84, 0, 60, 84, 70, 88); b.frame()
    # tables. The way round stays free on both sides
    for a, r, T_, at_ in ((178, 312, (90, 270), 0), (222, 312, (90, 270), 1), (306, 340, (0, 90, 270), 0), (2, 320, (270, 0), 1), (270, 400, (0, 180, 90), 1)):
        seat(b, a, r, y, T_); [mug(b, np.sin(t) * 30, 40, np.cos(t) * 30, .95) for t in np.radians(T_)]
        if at_: b.disc((4, 41, -4), (0, 1, 0), 15, OLD, sides=9, wear=0); b.tube([(-8, 46, -8), (4, 47, -4), (15, 45, 3)], [3, 7, 2], ('hide', dict(s=2)), 7, dens=1.)
        else: [b.beam((x - 4, 44, z), (x + 4, 44, z), 8, 8, (0, 1, 0), 'bone', end='bone', dens=1.2) for x, z in ((-6, 6), (9, -3))]
        b.frame(); p = at(r, a, y); wheel(b, p[0], y + 238, p[2], y + H)
    for a in (40, 72): p = at(366, a, y); wheel(b, p[0], y + 252, p[2], y + H, 50.)
    # what they aim at, and what they've hit
    ringframe(b, R, 279, y); [b.beam((-60 + 24 * j, 214, 4), (-60 + 24 * j, 40, 4), 22, 8, (0, 0, 1), 'planks', dens=.8, pal='dark') for j in range(6)]; b.beam((-76, 206, 9), (76, 206, 9), 6, 12, (0, 1, 0), OLD, **K); b.beam((-76, 52, 9), (76, 52, 9), 6, 12, (0, 1, 0), OLD, **K); [b.disc((0, 128, 11 + .8 * j), (0, 0, 1), 58 - 19 * j, ('paint', dict(col=c)), sides=14, up=(0, 1, 0), wear=.3, dens=.9) for j, c in enumerate(('#7a6a50', '#6a1c14', '#7a6a50'))]
    for x, h, t in ((9, 134, 20), (-34, 160, -30), (62, 84, 50)): c, n = np.cos(np.radians(t)), np.sin(np.radians(t)); b.beam((x, h, 14), (x + 34 * n, h - 34 * c, 40), 4.4, **PITCH); b.beam((x - 5, h + 6, 10), (x + 6, h - 5, 20), 26, 5, (0, 0, 1), IRON, end=IRON, **K)
    glow_(b, (0, 170, 70), 130, 1.1); b.box(-74, 0, -10, 74, 210, 16); b.frame()
    for a, n, k in ((138, 'keg', 1.6), (8, 'winerack', 1.6), (90.5, 'keg', 1.6), (17, 'sacks', 1.5)): ringframe(b, R - (34 if n != 'winerack' else 28), a, y); prop(b, n, (0, 0, 0), 20 * (a == 139), k); b.box(-26 - 20 * (n == 'winerack'), 0, -24, 26 + 20 * (n == 'winerack'), 60, 24); b.frame()
    for a in (133, 352, 340): ringframe(b, R, a, y); torch(b, 160, 170, 1.5) if a != 340 else cloth(b, 0, 300, 6, 60, 150); b.frame()
    for a in (28, 44.5, 57.5, 71): ringframe(b, R, a, y); within.hang(b, 0, H, 128, 250, 'meat' if a in (28, 57.5) else 'pan'); b.frame()
