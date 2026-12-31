"""The top hall: what they'd need for a war, if anybody came. A hood over the fire, racks along the wall, and cages for what's worth more than it is."""
from halls import *
from hall_shops import helm, shield, blade
def cage(b, open_=False):
    """bars before a niche. x -80 to 80, z 0 to 112"""
    xs = np.linspace(-80, 80, 9); [b.beam((x, 196, 110), (x, 0, 110), 8, 8, (0, 0, 1), OLD, **K) for x in xs if not (open_ and abs(x) < 34)]; [b.beam((e * 80, 196, z), (e * 80, 0, z), 8, 8, (0, 0, 1), OLD, **K) for e in (-1, 1) for z in (14, 46, 78)]
    for h in (4.6, 120, 192): [b.beam(p, q, 12, 10, (0, 1, 0), OLD, end=OLD, **K) for p, q in ([((-86, h, 110), (86, h, 110))] if h > 130 or not open_ else [((-86, h, 110), (-34, h, 110)), ((34, h, 110), (86, h, 110))])]; [b.beam((e * 80, h, 0), (e * 80, h, 110), 12, 10, (0, 1, 0), OLD, end=OLD, **K) for e in (-1, 1)]
    b.beam((-90, 202, 56), (90, 202, 56), 124, 12, (0, 1, 0), PLATE, end=OLD, **K); spikes(b, [(x, 207, 112) for x in (-80, -27, 27, 80)], 24, 5)
    [b.box(e * 80 - 6, 0, -10, e * 80 + 6, 204, 116) for e in (-1, 1)]
    if open_:          # its door stands wide
        b.frame(b.w((-38, 0, 112)), M=b.M @ yaw(-105)); [b.beam((x, 176, 0), (x, 10, 0), 6, 6, (0, 0, 1), OLD, **K) for x in (3, 25, 47, 68)]; [b.beam((0, h, 0), (72, h, 0), 9, 8, (0, 1, 0), OLD, end=OLD, **K) for h in (14, 94, 172)]; b.beam((62, 94, 5), (76, 94, 5), 8, 20, (0, 1, 0), IRON, end=IRON, **K); b.box(0, 0, -5, 74, 176, 6)
    else: b.box(-86, 0, 102, 86, 204, 116)
def racks(b, w=170., k=0):
    """spears, axes, and a row of shields over them"""
    b.beam((-w / 2, 12, 22), (w / 2, 12, 22), 34, 24, (0, 1, 0), CAP, end=CAP, **K); [b.beam((-w / 2, h, 10), (w / 2, h, 10), 12, 11, (0, 1, 0), **PITCH) for h in (70, 126)]; [b.beam((e * (w / 2 - 5), 150, 6), (e * (w / 2 - 5), 0, 6), 13, 13, (0, 0, 1), OLD, **K) for e in (-1, 1)]
    for j, x in enumerate(np.linspace(-w / 2 + 18, w / 2 - 18, int(w / 21))):
        L = 168 + 16 * ((j + k) % 3); b.beam((x, 22, 30), (x, L, 16), 5, skin='timber', pal='old', dens=.9)
        if (j + k) % 3 == 0: b.tube([(x, L + 32, 14), (x, L + 12, 15), (x, L - 4, 16)], [.4, 7, 3.4], ('metal', dict(pal='steel', rust=.35)), 5, up=(0, 0, 1), dens=1.2)
        elif (j + k) % 3 == 1: b.flat((x - 3, L + 6, 21), (30, 0, 0), (0, -44, 0), ('metal', dict(pal='steel', rust=.35)), [[(0, 12), (24, 0), (30, 22), (24, 44), (0, 32)]], two=True, dens=1.2)
        else: b.beam((x - 17, L - 6, 16), (x + 17, L - 6, 16), 20, 20, (0, 1, 0), IRON, end=IRON, dens=.9)
    b.box(-w / 2, 0, -10, w / 2, 150, 40)
def stand(b, k=0):
    """a suit of theirs with nobody in it. Probably"""
    b.beam((0, 9, 0), (0, 0, 0), 70, 56, (0, 0, 1), CAP, end=CAP, **K); b.beam((0, 104, 0), (0, 8, 0), 9, **PITCH); P = ('plate', dict(wide=30., high=30., rust=.5)); b.turned([(20, 100), (36, 96), (44, 78), (40, 48), (46, 34), (40, 30)], P, 11, dens=1.); [b.turned([(.1, 106), (13, 103), (19, 92), (17, 82)], OLD, 8, (e * 46, 0), dens=1.) for e in (-1, 1)]; [b.tube([(e * 52, 122, 0), (e * 48, 104, 0)], [.5, 5], IRON, 5, up=(0, 0, 1), dens=1.) for e in (-1, 1)]; helm(b, 0, 102, 0, 1.3, P, 1); b.box(-36, 0, -30, 36, 130, 30)
def fill(b, g, s):
    y, R, H = C.level(4), C.inner(4), C.HIGH[4]
    # the hood: all the smoke of the tower goes in here
    b.lathe([(150, y + H + 30), (156, y + 372), (206, y + 262)], ('plate', dict(wide=50., high=56., rust=.8, hot_=.25)), 24, dens=.85); b.turned([(206, y + 264), (214, y + 262), (214, y + 236), (204, y + 234)], OLD, 24, dens=.8); b.lathe([(204, y + 236), (150, y + 366), (120, y + H + 28)][::-1], 'plate', 24, two=True, dens=.4, wear=0); b.disc((0, y + H - 20, 0), (0, -1, 0), 150, 'black', sides=24, wear=0, dens=.3); [chain(b, at(200, a, y + 238), at(200, a, y + 180), 9) for a in np.arange(0, 360, 45)]; [b.tube([p, p + [0, -8, 0], p + [9, -18, 0], p + [0, -27, 0], p + [-9, -20, 0]], [2, 3, 3.4, 3, .6], OLD, 6, up=(0, 0, 1), dens=.9) for p in [at(200, a, y + 178) for a in np.arange(0, 360, 45)]]
    b.turned([(98, y + 26), (98, y + 14), (92, y + 12), (84, y - 22), (54, y - 52), (18, y - 66), (.1, y - 68)], ('plate', dict(wide=40., high=34., hot_=.35)), 16, dens=.9); b.turned([(88, y + 14), (98, y + 26)], OLD, 16, two=True, dens=.8); b.disc((0, y + 16, 0), (0, 1, 0), 90, 'melt', sides=16, wear=0); [b.beam(at(92, a, y + 18), at(C.HOLE + 4, a, y + 18), 16, 14, (0, 1, 0), OLD, end=OLD, **K) for a in np.arange(0, 360, 45)]; s.burns.append((vec(0, y + 16, 0), 190, 130, dict(tongues=4)))
    for j, (a, w) in enumerate(((303, 150), (32, 160), (57, 160), (107, 170), (134, 150), (260, 100))): ringframe(b, R, a, y); racks(b, w, j); [shield(b, x, 262, 10, 27, c) for x, c in zip((-54, 0, 54) if w > 140 else (0,), ('#5c120c', None, '#3a3020'))]; b.frame()
    for j, a in enumerate((332, 354)): ringframe(b, R, a, y); cage(b, j == 0); b.frame()
    ringframe(b, R, 354, y); [shield(b, x, 130 + 18 * (x == 0), 9, 30, c) for x, c in ((-44, None), (44, None))]; helm(b, 0, 62, 46, 1.7, ('metal', dict(pal='brass', rust=.25)), 1); b.beam((0, 62, 46), (0, 0, 46), 50, 50, (0, 0, 1), CAP, end=CAP, **K); b.lamp((0, 150, 80), (1., .6, .28), 130, 1.8, False); b.frame()          # his, whoever he was
    ringframe(b, R, 332, y); b.lamp((0, 160, 70), (1., .6, .28), 130, 1.8, False); b.frame()
    for a in (83, 151): ringframe(b, R - 44, a, y); stand(b); b.frame()
    ringframe(b, 318, 76, y); tablet(b, 56, 40); helm(b, -22, 40, 8, 1.05); b.beam((14, 42, -30), (30, 42, 26), 13, 3, (0, 1, 0), ('metal', dict(pal='steel', rust=.3)), end=IRON, dens=1.2); b.beam((8, 43, -40), (12, 43, -34), 22, 5, (0, 1, 0), OLD, **K); [rnd(b, 20, 22, x=np.sin(t) * 84, z=np.cos(t) * 84, skin=CAP2, sides=8) for t in np.radians((90, 270))]; b.frame(); p = at(318, 76, y); wheel(b, p[0], y + 236, p[2], y + H - 4, 54.)
    ringframe(b, 330, 4, y); b.frame(); ringframe(b, 336, 144, y); prop(b, 'grindstone', (0, 0, 0), 60, 1.8); b.box(-30, 0, -26, 30, 46, 26); b.frame(); ringframe(b, 330, 48, y); prop(b, 'strongbox', (0, 0, 40), 0, 1.5); b.box(-26, 0, 20, 26, 44, 62); b.frame()
    for a in (294, 319, 18, 94, 121, 240): ringframe(b, R, a, y); torch(b, 206, 180, 1.7); b.frame()
    for a in (343, 45, 82.5, 146): ringframe(b, R, a, y); cloth(b, 0, 330, 6, 56, 120 if a != 343 else 150); b.frame()
    for a in (130, 200, 20, 320): p = at(290, a, y); wheel(b, p[0], y + 250, p[2], y + H - 6, 50.)
