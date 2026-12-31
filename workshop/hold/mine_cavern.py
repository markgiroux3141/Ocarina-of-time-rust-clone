"""The great cavern, the balcony over it, and the room one comes through, where everybody hangs his lamp."""
from mines import *
from mine_moving import socket
CALM = [(1, 370, 400, 440, 320), (0, 531.5, 30, 440, 320), (5, 900, 330, 380, 260), (0, 266, 110, 520, 130), (2, 266, 110, 660, 130), (3, 300, 110, 470, 130), (4, 266, 110, 400, 130), (6, 266, 110, 620, 130), (7, 880, 110, 760, 130), (7, 330, 110, 430, 130)]
def rock(b):
    walls(b, G.CAVERN, 0, G.HIGH, [(1, 900, G.HALF, 0, G.HEAD), (1, 900, G.HALF, O_, G.HEAD), (3, 600, G.HALF, 0, G.HEAD), (7, 600, G.HALF, 0, G.HEAD), (5, 900, 90, O_, 180)], CALM, ('dug', dict(ore=.42, gem=.42, tone=(.98, .94, 1.04))), low=14., high=130., roof=430., seed=1851, dens=.9)
    x, z = G.PIT; k = G.CAGE + 6; f = ('grit', dict(glints=1.)); xs = [-1300, x - k, x + k, 0, 700, 1300]; zs = [-950, z - k, z + k, 330, 950]
    for x0, x1 in zip(xs, xs[1:]):
        for z0, z1 in zip(zs, zs[1:]):
            if not (x0 == x - k and z0 == z - k): b.flat((x0, 0, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), f, wear=0)
    r = np.random.default_rng(7)          # what hangs from the roof
    for i in range(26):
        a, q = r.uniform(0, 6.28), np.sqrt(r.uniform(.02, .75)); px, pz = np.sin(a) * 1250 * q, np.cos(a) * 900 * q; L = r.uniform(120, 330); w = L * r.uniform(.14, .22); y = 1150 + 430 * np.sqrt(max(1 - q * q, 0)) + 40; b.turned([(w, y), (w * .62, y - L * .45), (w * .26, y - L * .85), (.5, y - L)], ('dug', dict(gem=.3)), 8, (px, pz), wob=lambda a, v, i=i: 1 + .16 * np.sin(2 * a + i) + .08 * np.sin(5 * a + 3 * v), wear=0, dens=.6)
def tracks(b):
    b.turned([(.1, 2.6), (30, 2.6)], OLD, 24, wear=.3, dens=.9); b.turned([(30, 2.6), (112, 2.6)], ('planks', dict(pal='pitch', wide=21.)), 24, wear=.5, dens=.9); b.turned([(112, 4.2), (126, 4.2), (128, -3)], OLD, 24, wear=.3, dens=.9); [b.beam((np.sin(a) * 104, 3, np.cos(a) * 104), (np.sin(a) * 117, 3, np.cos(a) * 117), 9, 6, (0, 1, 0), IRON, end=IRON, **K) for a in np.arange(12) * np.pi / 6 + .26]
    for n, P in G.TRACKS.items():
        d = dict(north=(0, -1), east=(1, 0), west=(-1, 0))[n]; Q = [(d[0] * 126, 0, d[1] * 126)] + list(P[1:]); rails(b, Q); e = P[-1]; a = dict(north=0, east=270, west=90)[n]; buffer_(b, e[0] + 82 * d[0], e[2] + 82 * d[1], a, e[1])
    mouth(b, 0, -950, 0, name='north'); mouth(b, 1300, 0, -90, name='east'); mouth(b, -1300, 0, 90, name='west'); mouth(b, 0, -950, 0, 72, 172, O_, lamps=True, lit=(220, 1.8), stone=False); mouth(b, 0, 950, 180, 90, 180, O_, lit=(300, .9))
    for n in ('north', 'east', 'west'): P = G.TRACKS[n]; q = dict(north=(0, 0, -950), east=(1300, 0, 0), west=(-1300, 0, 0))[n]; tunnel(b, [q] + list(P[1:-1]), seed=len(n), lamps=1 if n != 'east' else 2)
def balcony(b):
    deck(b, -270, 770, 270, 952, O_, ('planks', dict(pal='dark', wide=24., nails=60.)), 30.)
    for x in (-240, 0, 240): b.beam((x, O_ - 32, 798), (x, -6, 798), 30, 30, (0, 0, 1), **OLDW); b.beam((x, O_ - 150, 800), (x, O_ - 36, 930), 15, **OLDW); b.beam((x, 14, 798), (x, -4, 798), 54, 54, (0, 0, 1), CAP, end=CAP, **K)
    b.beam((-262, O_ - 40, 798), (262, O_ - 40, 798), 24, 24, (0, 1, 0), **PITCH); [b.beam((x, 40, 806), (x + e * 238, 350, 806), 13, **OLDW) for x, e in ((-240, 1), (240, -1))]
    fence(b, (-268, O_, 772), (-76, O_, 772)); fence(b, (76, O_, 772), (268, O_, 772)); fence(b, (-268, O_, 772), (-268, O_, 944)); fence(b, (268, O_, 772), (268, O_, 808))
    slope(b, (270, O_, 880), (720, 210, 880), 68, (-1,), ((.36, 0), (.74, 0))); deck(b, 720, 780, 880, 950, 210); fence(b, (878, 210, 782), (878, 210, 944)); slope(b, (802, 210, 782), (802, 0, 330), 68, props=((.30, 0), (.62, 0))); [b.beam((x, 194, z), (x, -6, z), 20, 20, (0, 0, 1), **OLDW) for x, z in ((736, 796), (864, 796), (736, 934), (866, 934))]; b.beam((736, 20, 790), (864, 180, 790), 9, **OLDW)
    for x, z in ((-252, 786), (252, 786)): b.frame((x, O_, z)); b.beam((0, 150, 0), (0, -10, 0), 12, 12, (0, 0, 1), **OLDW); lantern(b, (0, 152, 0), 3, 2.3, 330, 1.15); b.frame()
def trestle(b):
    r = np.random.default_rng(4)
    for z0, z1 in ((-952, G.GAP[0]), (G.GAP[1], 772)):
        deck(b, -74, z0, 74, z1, O_, BOARDS, 24., 90.); rails(b, [(0, O_ + .4, z0), (0, O_ + .4, z1)], smooth=False, sleepers=False)
        for e in (-1, 1): fence(b, (e * 72, O_, z0 + 4), (e * 72, O_, z1 - 4))
    for z in (-820, -580, -340, -170, 450, 660):
        [b.beam((e * 78, O_ - 42, z), (e * 116, -6, z), 25, 25, (0, 0, 1), **OLDW) for e in (-1, 1)]; b.beam((-130, O_ - 35, z), (130, O_ - 35, z), 26, 24, (0, 1, 0), **PITCH); [b.beam((-e * 112, 30, z + e * 14), (e * 84, 350, z + e * 14), 12, **OLDW) for e in (-1, 1)]; b.beam((-104, 196, z), (104, 196, z), 14, 16, (0, 1, 0), **OLDW); [b.turned([(26, 10), (28, 4), (28, -6)], CAP, 8, (e * 114, z), dens=.8) for e in (-1, 1)]
    for z0, z1 in ((-820, -580), (-340, -170), (450, 660)): [b.beam((e * 82, O_ - 60, z0), (e * 98, 200, z1), 11, **OLDW) for e in (-1, 1)]
    for z, s in ((G.GAP[0] + 3, 1), (G.GAP[1] - 3, -1)):          # broken off, the ends of what lay under the boards still sticking out
        for x in (-60, -22, 14, 52): L = r.uniform(12, 44); b.beam((x, O_ - 13, z), (x + r.uniform(-4, 4), O_ - 15 - r.uniform(0, 8), z + s * L), 12, 13, (0, 1, 0), end='sawn', taper=.6, **OLDW)
    for z in (-700, -300): b.frame((66, O_, z)); b.beam((0, 128, 0), (0, -10, 0), 10, 10, (0, 0, 1), **OLDW); b.beam((-3, 122, 0), (-30, 122, 0), 6, 7, (0, 1, 0), **OLDW); lantern(b, (-26, 120, 0), 4, 1.9, 270, 1.5); b.frame()
    r = np.random.default_rng(12)          # and what fell, on the floor under it
    for i in range(8): x, z, a = (-1) ** i * r.uniform(75, 125), 110 + 34 * i, r.uniform(-.5, .5) + (1.57 if i in (2, 5) else 0); L = r.uniform(24, 58); d = v3(np.sin(a), 0, np.cos(a)) * L; b.beam(v3(x, 1.6 + 2 * (i % 2), z) - d, v3(x, 1.6 + 2 * (i % 2), z) + d + [0, r.uniform(0, 4), 0], 13, 4, (0, 1, 0), 'planks', dens=.8, pal='mine')
def headframe(b):
    """over the cage's shaft"""
    x, z = G.PIT; k = G.CAGE + 6; b.frame((x, 0, z)); L = k + 16
    for a in (-1, 1):
        for c in (-1, 1): b.beam((a * (L - 26), 712, c * (L - 26)), (a * L, -6, c * L), 30, 30, (0, 0, 1), OLD, end=OLD, n=2, **K); b.beam((a * L, 26, c * L), (a * L, -4, c * L), 58, 58, (0, 0, 1), CAP, end=CAP, **K)
    for y0, y1 in ((190, 440), (440, 690)):
        q = lambda y: L - 26 * y / 712
        for a in (-1, 1): [b.beam((-e * q(y0), y0, a * q(y0)), (e * q(y1), y1, a * q(y1)), 9, 11, (0, 0, 1), IRON, end=IRON, **K) for e in (-1, 1)]; [b.beam((a * q(y0), y0, -e * q(y0)), (a * q(y1), y1, e * q(y1)), 9, 11, (1, 0, 0), IRON, end=IRON, **K) for e in (-1, 1)]; b.beam((-q(y0), y0, a * q(y0)), (q(y0), y0, a * q(y0)), 14, 18, (0, 1, 0), OLD, end=OLD, **K); b.beam((a * q(y0), y0, -q(y0)), (a * q(y0), y0, q(y0)), 14, 18, (0, 1, 0), OLD, end=OLD, **K)
    [b.beam((-k - 30, 716, c * 60), (k + 30, 716, c * 60), 28, 34, (0, 1, 0), CAP2, end=CAP2, **K) for c in (-1, 1)]; b.beam((-k - 10, 700, -k + 20), (-k - 10, 700, k - 20), 26, 30, (0, 1, 0), OLD, end=OLD, **K); b.beam((k + 10, 700, -k + 20), (k + 10, 700, k - 20), 26, 30, (0, 1, 0), OLD, end=OLD, **K); b.tube([(0, 760, -14), (0, 760, 14)], 64, ('plate', dict(wide=30.)), 14, up=(0, 1, 0), caps=(1, 1), cap=OLD, dens=.8); b.tube([(0, 760, -86), (0, 760, 86)], 11, IRON, 8, up=(0, 1, 0), caps=(1, 1), cap=IRON, dens=.8); [b.beam((0, 770, c * 72), (0, 730, c * 72), 30, 20, (0, 0, 1), OLD, end=OLD, **K) for c in (-1, 1)]; [tusk(b, (e * (k + 20), 730, 60), 90, 14, e * .5, .1) for e in (-1, 1)]
    # the curb round the hole: low iron walls, open to the south, where one gets on
    for a in (-1, 1): b.beam((a * (k + 8), 25, -k), (a * (k + 8), 25, k), 12, 50, (0, 1, 0), ('plate', dict(wide=50., high=50.)), end=OLD, **K); b.beam((a * (k + 8), 53, -k), (a * (k + 8), 53, k), 18, 8, (0, 1, 0), OLD, end=OLD, **K); b.beam((a * (k + 18), 30, k + 20), (a * (k + 18), 30, k + 120), 12, 60, (0, 1, 0), ('plate', dict(wide=50., high=60.)), end=OLD, **K); b.beam((a * (k + 18), 63, k + 16), (a * (k + 18), 63, k + 124), 18, 8, (0, 1, 0), OLD, end=OLD, **K)
    b.beam((-k, 25, -k - 8), (k, 25, -k - 8), 11, 50, (0, 1, 0), ('plate', dict(wide=50., high=50.)), end=OLD, **K); b.beam((-k - 6, 53, -k - 8), (k + 6, 53, -k - 8), 18, 8, (0, 1, 0), OLD, end=OLD, **K); [b.beam((-k - 6, -2.4, s * (k + 5)), (k + 6, -2.4, s * (k + 5)), 16, 8, (0, 1, 0), OLD, end=OLD, **K) for s in (1,)]
    plate(b, 0, 216, k + 12, 'deep', 104, 62); lantern(b, (-k + 8, 184, k + 8), 14, 2.4, 330, 2.7); lantern(b, (k - 8, 184, k + 8), 14, 2.4, 330, 2.7); b.frame()
    for c in range(4):          # its shaft
        q = [(x - k, z - k), (x + k, z - k), (x + k, z + k), (x - k, z + k)]; p, e = q[c], q[(c + 1) % 4]; b.wall(p, e, G.DEEP_TOP, 0, ('dug', dict(gem=.6, ore=.4)), solid=None, wear=0, dens=.8)
    for y in (-120, -260, -400): [b.beam((x + a * (k - 5), y, z - k), (x + a * (k - 5), y, z + k), 12, 15, (0, 1, 0), **OLDW) for a in (-1, 1)]; [b.beam((x - k, y, z + a * (k - 5)), (x + k, y, z + a * (k - 5)), 12, 15, (0, 1, 0), **OLDW) for a in (-1, 1)]; b.lamp((x, y + 50, z), VIOLET if y < -300 else LAMP, 200, 1.5, False)
def wheels(b):
    """what the three drives turn, and how it gets to the cage"""
    for x, y, z in G.GREAT: b.frame((x, y, z)); b.tube([(0, 0, -26), (0, 0, 40)], 17, IRON, 10, up=(0, 1, 0), caps=(1, 1), cap=OLD, dens=.8); b.beam((0, 0, -24), (0, 0, -10), 74, 74, (0, 1, 0), CAP, end=CAP, **K); [b.beam((e * 126, -128, -8), (e * 126, 128, -8), 14, 20, (0, 0, 1), CAP2, end=CAP2, **K) for e in (-1, 1)]; b.frame()
    x, y, z = G.GREAT[1]; b.beam((G.GREAT[0][0] - 134, y - 140, z + 2), (G.GREAT[2][0] + 134, y - 140, z + 2), 46, 26, (0, 1, 0), CAP2, end=CAP2, **K, n=3); b.beam((G.GREAT[0][0] - 134, y + 138, z - 4), (G.GREAT[2][0] + 134, y + 138, z - 4), 34, 24, (0, 1, 0), CAP2, end=CAP2, **K, n=3)
    p = v3(G.PIT[0], 806, G.PIT[1] - 30); q = v3(G.GREAT[0][0], y + 44, z + 34); chain(b, q, p, 14, 26); chain(b, q - [0, 60, 0], p - [0, 84, 0], 14, 40); lantern(b, (x - 120, y + 190, z + 24), 26, 2.6, 330, 2.6); lantern(b, (x + 120, y + 190, z + 24), 26, 2.6, 330, 2.6); [b.beam((x + e * 120, y + 190, z - 20), (x + e * 120, y + 190, z + 30), 9, 11, (0, 1, 0), OLD, end=OLD, **K) for e in (-1, 1)]
def about(b, s):
    """what stands, lies and hangs about"""
    for x, z, n, a, t, i in ((-560, 420, 4, 0, 0, 1), (640, -640, 5, 260, 200, 2), (1060, 260, 3, 200, 140, 3)): tower(b, x, z, 90, n, 0, a, t, i)
    for x, z, q, i in ((-1090, 430, 1.5, 1), (-260, -850, 1.1, 2), (960, -600, 1.7, 3), (420, 780, 1.2, 4), (-420, 850, 1.3, 5), (1180, -330, 1.1, 6)): crystals(b, x, 0, z, q, i, 8, (250 * q ** .5, 2.4))
    for i, (x, z, r, h, w) in enumerate(((430, 330, 130, 90, 'oregravel'), (560, 180, 90, 60, 'oregravel'), (-330, 560, 120, 80, 'rubble'), (330, -380, 110, 74, 'oregravel'), (-1020, 200, 120, 90, 'rubble'))): heap(b, x, z, r * 1.06, h * 1.04, w, -1, i)
    for x, z, t in ((170, 330, 200), (-190, 190, -20), (330, -150, 30), (-190, -480, 0), (720, 110, 180), (-700, 120, 0), (700, -160, 0), (-1090, -180, 20), (-900, 700, 60), (230, -780, 200)): post(b, x, z, 0, 170, t)
    for x, z in ((-150, -905), (150, -905)): brazier(b, x, 0, z, .95); b.box(x - 20, 0, z - 20, x + 20, 80, z + 20)
    for i, (e, a, y, d, m) in enumerate(((0, 266, 560, 150, False), (2, 266, 700, 0, True), (3, 300, 510, 170, False), (4, 266, 440, 0, True), (6, 266, 660, 160, True), (7, 880, 800, 0, True), (7, 330, 470, 150, False))): ledgeframe(b, G.CAVERN, e, a, y); hole(b, 44 + 4 * (i % 3), 92, i, d, (300, 2.5), m); b.frame()
    for e, a, y, k, i in ((0, 120, 300, 1.7, 1), (2, 400, 360, 2., 2), (4, 130, 700, 1.8, 3), (1, 1450, 640, 2.2, 4), (6, 420, 330, 1.6, 5), (3, 950, 800, 2.2, 6), (7, 150, 900, 2., 7), (5, 1500, 620, 1.8, 8), (5, 300, 760, 2., 9)): ledgeframe(b, G.CAVERN, e, a, y); p, n = b.w((0, 0, 10)), b.M @ v3(0, 0, 1); growth(b, p, n, k, i, (220, 1.9))
    for x, z, y, r in ((560, 470, 640, 70), (-620, -60, 700, 64), (520, -330, 760, 70)): wheel(b, x, y, z, 1470, r); b.lamp((x, y + 40, z), LAMP, 430, 2.2, False)
    # a cable high across, and what goes along it
    p, q = v3(-1235, 905, -280), v3(1235, 822, -300); b.tube([p, (p + q) / 2 - [0, 34, 0], q], 3.6, 'rope', 5, dens=.6); d = q - p
    for i, (u, v) in enumerate(((.05, .90), (.96, .14))): w = Build(20 + i); w.tube([(0, 0, -5), (0, 0, 5)], 10, IRON, 8, up=(0, 1, 0), caps=(1, 1), cap=IRON, dens=.8); w.beam((0, -2, 0), (0, -54, 0), 5, skin=OLD, **K); tub(w, 0, -84, 0, 34, ('oregravel', 'coal')[i]); c = lambda t: p + d * t - [0, 34 * 4 * t * (1 - t) * .5, 0]; f = c(v); dwell.moves(b, w, c(u), 0, 'shuttle', ex=float(f[0]), ey=float(f[1]), ez=float(f[2]), pace=100 + 14 * i)
    for x, z, a, w in ((250, 210, 80, 'oregravel'), (-880, 300, 20, 'oregravel')): b.frame((x, 6, z), a); city.prop_cart(b, w); b.box(-46, -6, -32, 46, 68, 32); b.frame()
    for x, z, a, n, k in ((-700, 520, 30, 'crate_', 1.7), (-740, 470, 10, 'crate_', 1.5), (-690, 330, 0, 'keg', 1.6), (950, 420, 80, 'crate_', 1.7), (1180, 400, 0, 'keg', 1.7), (620, 740, 20, 'sacks', 1.6), (700, 700, 130, 'barrow', 1.6), (-120, 700, 100, 'barrow', 1.5), (-560, 760, 0, 'keg', 1.6), (-600, 800, 0, 'keg', 1.6), (820, -760, 40, 'crate_', 1.8), (520, -820, 0, 'sacks', 1.6), (190, 120, 45, 'buckets', 1.4)): b.frame((x, 0, z)); prop(b, n, (0, 0, 0), a, k); b.box(-15 * k, 0, -15 * k, 15 * k, 26 * k, 15 * k, 'wood'); b.frame()
    b.frame((-905, 0, -760), 50); r = np.random.default_rng(3)          # timber, for more of all this
    for j, n in enumerate((5, 4, 3)): [b.beam((-130 + r.uniform(-8, 8), 12 + 21 * j, (i - (n - 1) / 2) * 24), (130 + r.uniform(-8, 8), 12 + 21 * j, (i - (n - 1) / 2) * 24), 21, 21, (0, 1, 0), dens=.6, skin='timber', pal=('mine', 'pitch', 'dark')[(i + j) % 3]) for i in range(n)]
    b.box(-134, 0, -60, 134, 66, 60, 'wood'); b.frame()
    s.mist([(x, y, z) for x, y, z in ((-500, 260, 100), (450, 200, -500), (700, 300, 500), (-800, 420, -600), (0, 700, 0), (400, 820, 300), (-500, 880, 200))], [420] * 7, (.62, .50, .66), .13, .5)
def lamproom(b):
    """nobody goes down without a lamp, and nobody counts who comes back"""
    x0, z0, x1, z1 = G.LAMPS; y, h = O_, 300.; k = dict(solid=None, dens=.95)
    b.wall((x0, z0), (x1, z0), y, y + h, COAL, holes=[(-x0 - 90, 0, 180, 180)], **k); b.wall((x1, z1), (x0, z1), y, y + h, COAL, holes=[(x1 - 90, 0, 180, 180)], **k); b.wall((x1, z0), (x1, z1), y, y + h, COAL, **k); b.wall((x0, z1), (x0, z0), y, y + h, COAL, **k)
    b.flat((x0, y, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), ('slabfloor', dict(pal='slag')), wear=.5); b.flat((x0, y + h, z1), (x1 - x0, 0, 0), (0, 0, z0 - z1), UNDER, wear=0, dens=.7)
    for z in np.linspace(z0 + 40, z1 - 40, 4): b.beam((x0, y + h - 14, z), (x1, y + h - 14, z), 30, 28, (0, 1, 0), **PITCH); [b.beam((e * (x1 - 12), y + h - 28, z), (e * (x1 - 12), y - 4, z), 26, 28, (0, 0, 1), CAP, end=CAP, **K) for e in (-1, 1)]; [b.beam((e * (x1 - 20), y + h - 84, z), (e * (x1 - 80), y + h - 26, z), 15, **PITCH) for e in (-1, 1)]
    for p, q in (((x0, z0 + 6), (-96, z0 + 6)), ((96, z0 + 6), (x1, z0 + 6)), ((x0, z1 - 6), (-96, z1 - 6)), ((96, z1 - 6), (x1, z1 - 6))): b.beam((p[0], y + 12, p[1]), (q[0], y + 12, q[1]), 16, 26, (0, 1, 0), CAP, end=CAP, **K)
    r = np.random.default_rng(2)          # the wall of lamps: hooks in rows, most of them empty
    for j, yy in enumerate((206, 262)): b.beam((x0 + 8, y + yy + 12, z0 + 60), (x0 + 8, y + yy + 12, z1 - 60), 9, 11, (0, 1, 0), OLD, end=OLD, **K)
    for j in range(2):
        for i, z in enumerate(np.linspace(z0 + 90, z1 - 90, 8)):
            b.beam((x0 + 4, y + 216 + 56 * j, z), (x0 + 26, y + 216 + 56 * j, z), 4, 5, (0, 1, 0), IRON, **K)
            if r.random() < .5: lantern(b, (x0 + 23, y + 215 + 56 * j, z), 3, 1.35, 150, .85)
    for yy, w in ((62, 'pots'), (112, 'ingots')): within.shelf(b, x0 + 3, y + yy, (z0 + z1) / 2, 90, 300, 34, w, 4)
    b.box(x0 - 2, y, 1290, x0 + 40, y + 130, 1560)
    b.frame((262, y, 1420), -90)          # helmets, as far as they fit, and picks
    for i, x in enumerate(np.linspace(-150, 150, 5)): b.turned([(.1, 128), (13, 124), (19, 112), (19, 104), (24, 102), (24, 99)], ('plate', dict(wide=16., high=14.)) if i != 3 else CAP2, 10, (x, 0), dens=1.); [tusk(b, (x + e * 17, 112, 0), 22, 4, e * .7, 0.) for e in (-1, 1) if i != 3]
    b.beam((-180, 92, 0), (180, 92, 0), 58, 12, (0, 1, 0), 'planks', pal='mine', dens=.8); [b.beam((x, 86, 0), (x, -3, 0), 18, 46, (0, 0, 1), **PITCH) for x in (-165, 0, 165)]; b.beam((-180, 38, 0), (180, 38, 0), 54, 8, (0, 1, 0), 'planks', pal='mine', dens=.8); [prop(b, n, (x, 42, 0), 0, 1.2) for n, x in (('sacks', -110), ('buckets', -40), ('sacks', 70))]
    for x in (-60, 20, 100): b.beam((x, 78, 30), (x + 22, 0, 52), 5, skin='timber', pal='mine', dens=.8); b.beam((x - 20, 74, 28), (x + 20, 84, 30), 7, 9, (0, 1, 0), IRON, end=IRON, **K)
    b.frame(); lantern(b, (-110, y + h - 28, 1330), 60, 2.5, 300, 2.7); lantern(b, (110, y + h - 28, 1520), 60, 2.5, 300, 2.7)
    mouth(b, 0, z0, 0, 90, 180, y, lamps=False); mouth(b, 0, z1, 180, 90, 180, y, lamps=False)
    tunnel(b, [(0, O_, z0), (0, O_, 950)], 90, 180, COAL, ('slabfloor', dict(pal='slag')), 90., 9, ends=(1, 1), seed=3)
    # out: into the dark, and up to the city
    L = 330.; g = lambda of, pal: ('gloom', dict(at=(0, y, z1), way=(0, 0, 1), long=L, of=of, pal=pal)); k = dict(wear=0)
    b.flat((90, y + 180, z1), (0, 0, L), (0, -186, 0), g('sootwall', 'coal'), **k); b.flat((-90, y + 180, z1 + L), (0, 0, -L), (0, -186, 0), g('sootwall', 'coal'), **k); b.flat((-90, y + 180, z1 + L), (180, 0, 0), (0, 0, -L), g('sootwall', 'coal'), **k); b.flat((-90, y, z1), (180, 0, 0), (0, 0, L), g('slabfloor', 'slag'), **k); b.flat((90, y + 180, z1 + L - 1), (-180, 0, 0), (0, -186, 0), 'black', wear=0, dens=.2)
def fill(b, s): socket(b, 170, 0, 170, 45); socket(b, 52, O_, G.GAP[0] - 30, 0); rock(b); tracks(b); balcony(b); trestle(b); headframe(b); wheels(b); about(b, s); lamproom(b)
