"""The third hall: the great forge. Four hearths at the shaft, an anvil before each, hammers that fall by themselves, and iron that runs over the floor under a grating."""
from halls import *
def hearth(b, k, H):
    """it takes its fire from the shaft. The hood goes to the roof"""
    b.beam((0, 32, 26), (0, 0, 26), 150, 84, (0, 0, 1), BURNT, end=BURNT, **K); b.beam((-84, 58, 26), (84, 58, 26), 96, 14, (0, 1, 0), CAP, end=CAP, **K); b.beam((0, 52, 26), (0, 30, 26), 138, 74, (0, 0, 1), COAL, **K); b.flat((-62, 65.8, -14), (124, 0, 0), (0, 0, 74), 'ember', wear=0, dens=1.); [fires(b, x, 65, z, q) for x, z, q in ((-34, 14, 1.1), (2, 24, 1.4), (38, 16, 1.))]; b.lamp((0, 128, 30), FIRE, 300, 2.6, False); b.lamp((0, 60, 140), FIRE, 160, 1.1, False)
    a = [(-88, 190, 82), (88, 190, 82), (88, 190, -20), (-88, 190, -20)]; t = [(-34, 330, 34), (34, 330, 34), (34, 330, -20), (-34, 330, -20)]; [b.four(t[i], t[(i + 1) % 4], a[(i + 1) % 4], a[i], PLATE, two=True, **K) for i in (0, 1, 3)]; b.beam((-94, 184, 84), (94, 184, 84), 10, 18, (0, 1, 0), OLD, end=OLD, **K); [b.beam((e * 90, 184, -20), (e * 90, 184, 86), 10, 18, (0, 1, 0), OLD, end=OLD, **K) for e in (-1, 1)]; b.beam((0, H, 7), (0, 322, 7), 62, 50, (0, 0, 1), PLATE, end=OLD, **K); [b.beam((e * 88, 190, 78), (e * 84, 60, 72), 11, skin=OLD, **K) for e in (-1, 1)]
    [b.tube([(e * 30 + 8, 176, 88), (e * 30 + 8, 100, 88), (e * 30 + 14, 92, 90)], 2.2, OLD, 5, dens=.9) for e in (-1, 1)]; spikes(b, [(x, 193, 86) for x in (-80, 0, 80)], 24, 5); b.box(-86, 0, -20, 86, 74, 76)
def anvil(b, z=0., hot=True): b.beam((0, 16, z), (0, 0, z), 66, 44, (0, 0, 1), CAP, end=CAP, **K); prop(b, 'anvil', (7, 14, z), 0, 1.5, .9); hot and (b.beam((-18, 69, z), (20, 69, z), 8, 5, (0, 1, 0), 'bright', end='bright', wear=0, dens=1.2), glow_(b, (0, 92, z), 80, 1.3)); b.box(-34, 0, z - 24, 34, 64, z + 24)
def bellows(b, h=66.):
    """as long as a cart. Whoever sits on it is at work"""
    n = 5; b.beam((0, 8, -70), (0, 8, 70), 104, 16, (0, 1, 0), **PITCH)
    for j in range(n): t = j / n; b.beam((0, 16 + (h - 24) * (t + .5 / n), -62 + 6 * (j % 2)), (0, 16 + (h - 24) * (t + .5 / n), 60 - 6 * (j % 2)), 92 - 12 * (j % 2), (h - 24) / n + 1, (0, 1, 0), ('leather', dict(col='#4a2416')), end=('leather', dict(col='#4a2416')), dens=.9)
    b.beam((0, h - 2, -72), (0, h - 2, 72), 106, 13, (0, 1, 0), **PITCH); [b.beam((-54, h + 6, z), (54, h + 6, z), 9, 5, (0, 1, 0), OLD, end=OLD, **K) for z in (-48, 0, 48)]; b.tube([(0, 26, -64), (0, 26, -96), (0, 34, -140)], [20, 13, 9], OLD, 9, dens=.8, up=(0, 1, 0)); b.box(-54, 0, -72, 54, h + 4, 72, 'wood')
def rack(b, w=150.):
    """tongs, hammers, and things that were tongs"""
    b.beam((-w / 2, 138, 10), (w / 2, 138, 10), 12, 12, (0, 1, 0), OLD, end=OLD, **K); [b.beam((e * (w / 2 - 6), 138, 4), (e * (w / 2 - 6), 0, 4), 14, 14, (0, 0, 1), **PITCH) for e in (-1, 1)]
    for j, x in enumerate(np.linspace(-w / 2 + 20, w / 2 - 20, 6)):
        L = 74 + 12 * (j % 3)
        if j % 3 == 0: b.beam((x, 134, 20), (x, 134 - L, 20), 5, skin='timber', pal='old', dens=.8); b.beam((x - 16, 134 - L, 20), (x + 16, 134 - L, 20), 17, 17, (0, 1, 0), IRON, end=IRON, **K)
        elif j % 3 == 1: [b.tube([(x + e * 5, 136, 20), (x - e * 2, 90, 20), (x + e * 8, 70, 20), (x, 134 - L, 20)], 2.4, OLD, 5, up=(0, 0, 1), dens=.9) for e in (-1, 1)]
        else: b.beam((x, 136, 20), (x, 134 - L, 20), 4, skin='bright' if j == 2 else OLD, wear=0, dens=.8); b.beam((x, 140 - L, 20), (x, 124 - L, 20), 16, 4, (0, 0, 1), IRON, end=IRON, **K)
def ingots(b, n=4, hot=0):
    k = 0
    for h in range(n - 1):
        for j in range(n - h): e = (j - (n - h - 1) / 2) * 24; t = hot and h == n - 2; b.beam(*(((-34, 7 + 13 * h, e), (34, 7 + 13 * h, e)) if h % 2 == 0 else ((e, 7 + 13 * h, -34), (e, 7 + 13 * h, 34))), 21, 13, (0, 1, 0), 'bright' if t else ('metal', dict(pal='steel', rust=.6)), end='bright' if t else OLD, dens=.9, wear=0 if t else 1)
    b.box(-44, 0, -44, 44, 13 * (n - 1), 44, 'stone')
def fill(b, g, s):
    y, R, H = C.level(2), C.inner(2), C.HIGH[2]; basket(b, 2, y - 40)
    for a in (45, 315, 270, 180): ringframe(b, C.RIM, a, y, True); hearth(b, a, H); b.frame()
    for a, r in ((45, 346), (315, 326), (270, 350)): ringframe(b, r, a, y); anvil(b); b.frame()
    for a in (299, 24):          # hammers with nobody at them
        ringframe(b, R, a, y); dwell.hammer(b, 0, 58, 38); b.box(-60, 0, 20, 60, 300, 92); [b.beam((e * 62, 292, 58), (e * 62, 292, -4), 18, 20, (0, 1, 0), CAP2, end=CAP2, **K) for e in (-1, 1)]; b.frame(); ringframe(b, R - 140, a + 4, y); prop(b, 'sacks', (0, 0, 0), a, 1.2) if a == 24 and 0 else None; b.frame()
    ringframe(b, 366, 335, y); b.frame(b.at, M=b.M @ yaw(-52)); bellows(b); b.frame()
    # iron on its way: a channel from the hearth, bars over it, and moulds at its end
    ringframe(b, 262, 62, y, True); L = 178.; [b.beam((e * 24, 4, -14), (e * 24, 4, L), 14, 10, (0, 1, 0), CAP, end=CAP, n=2, **K) for e in (-1, 1)]; b.flat((-18, 2.2, -14), (36, 0, 0), (0, 0, L + 14), 'melt', wear=0, dens=.9); [b.beam((-26, 8, z), (26, 8, z), 6, 5, (0, 1, 0), OLD, **K) for z in np.arange(2, L, 15)]; [b.lamp((0, 26, z), FIRE, 110, 1.4, False) for z in (30, 120)]
    b.beam((0, 9, L + 40), (0, 9, L + 41), 190, 18, (0, 1, 0), CAP, end=CAP, **K); b.beam((-96, 9, L + 40), (96, 9, L + 40), 84, 18, (0, 1, 0), CAP, end=CAP, **K); [(b.beam((x - 13, 19, L + 40), (x + 13, 19, L + 40), 60, 3, (0, 1, 0), OLD, **K), b.flat((x - 10, 21, L + 14), (20, 0, 0), (0, 0, 52), 'bright', wear=0, k=(1., .95, .8, .62, .45)[j])) for j, x in enumerate(np.linspace(-72, 72, 5))]; glow_(b, (-30, 60, L + 40), 130, 1.6); b.box(-98, 0, L - 2, 98, 20, L + 82, 'stone'); b.box(-30, 0, -14, 30, 11, L, 'stone'); b.frame()
    # water, which nobody drinks
    ringframe(b, 440, 285, y); b.beam((-56, 20, 0), (56, 20, 0), 56, 40, (0, 1, 0), COAL, end=COAL, **K); [b.beam((-60, 40, e * 25), (60, 40, e * 25), 12, 10, (0, 1, 0), CAP, end=CAP, **K) for e in (-1, 1)]; [b.beam((e * 56, 40, -30), (e * 56, 40, 30), 12, 10, (0, 1, 0), CAP, end=CAP, **K) for e in (-1, 1)]; b.flat((-50, 41, -19), (100, 0, 0), (0, 0, 38), 'water', pal=('#0c0c0e', '#1c1f24', '#3a3c40', '#6c5c4c', '#c49060'), wear=0); b.beam((-20, 52, 0), (-34, 30, 8), 9, 4, (0, 1, 0), 'bright', end='bright', wear=0); s.burns.append((b.w((-26, 44, 0)), 150, 30, dict(kind='smoke', inner='#c4c0ba', thick=60, drift=(0, 70)))); b.box(-62, 0, -30, 62, 45, 30); b.frame()
    for a, w in ((325, 150), (38, 130), (109, 170), (262, 130)): ringframe(b, R, a, y); rack(b, w); b.box(-w / 2, 0, -10, w / 2, 140, 30); b.frame()
    for a, r, h in ((97, 480, 1), (8, 486, 0), (118, 490, 0)): ringframe(b, r, a, y); ingots(b, 4, h); h and glow_(b, (0, 60, 0), 110, 1.5); b.frame()
    for a, r, n, k in ((106, 372, 'grindstone', 1.7), (72, 500, 'keg', 1.6), (15, 380, 'barrow', 1.5)): ringframe(b, r, a, y); prop(b, n, (0, 0, 0), 30, k); b.box(-28, 0, -26, 28, 50, 26); b.frame()
    for a in (98, 311, 74, 341): ringframe(b, R, a, y); torch(b, 200, 180, 1.6); b.frame()
    for a, r, L in ((62, 460, 150), (285, 440, 170), (100, 420, 120), (330, 460, 200)): p = at(r, a, y); chain(b, p + [0, H, 0], p + [0, H - L, 0], 13); q = p + [0, H - L, 0]; b.tube([q, q - [0, 20, 0], q + [17, -39, 0], q + [0, -56, 0], q + [-18, -42, 0]], [5, 6, 7, 6, 1.5], OLD, 7, dens=.8)
    p = at(400, 100, y + H - 26); q = at(400, 60, y + H - 26); b.beam(at(R - 20, 100, y + H - 48), at(C.RIM, 100, y + H - 48), 20, 26, (0, 1, 0), OLD, end=OLD, **K)
    for a in (198, 230): ringframe(b, R, a, y); lantern(b, (0, 150, 26), 6, 2., 200, 1.8); b.beam((0, 150, -4), (0, 150, 30), 8, skin=OLD, **K); b.frame()          # under the stairs up, where one comes out of the stairs from below
