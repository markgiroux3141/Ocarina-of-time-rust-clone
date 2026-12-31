"""West: the spill, where everything goes that isn't ore. Far up the roof has split, and the mountain's own cold day falls in, and some of its snow."""
from mines import *
import paints
@paints.skin(1)
def snowed(q, **_): N = land.normals(q.P)[..., 1]; return land.over(skins.SKIN['rubble'](q, pal='dark')[:2], skins.snow_(q), sm(.50, .86, N + .16 * q.n(40, 3, 1921)))
CRACK = (-2590., -210., 400.); STONE = ('dug', dict(tone=(.86, .98, 1.12), ore=.1, gem=.15)); GR = ('grit', dict(tone=(.88, 1., 1.14), damp=.8, glints=.4))
def fill(b, s):
    (y0, y1), E, W_ = G.ROPE, G.EAST, G.WEST; L = G.SPILL; walls(b, L, y0, y1, [(3, 450, G.HALF, E, G.HEAD)], [(3, 450, 330, E - 40, 230), (7, 450, 330, W_ - 30, 240)], STONE, low=20., high=110., seed=1931, step=100)
    lid(b, L, y1, 300., 70., (), ('dug', dict(tone=(.86, .98, 1.12), gem=.1, day=CRACK)), seed=1932, dens=.75)
    ground(b, -3300, -900, -2000, 500, y0, GR, .9)
    # the two ledges
    for x0, z0, x1, z1, y in ((-2250, -460, -1999, 160, E), (-3301, -460, -3030, 160, W_), (-2210, 160, -1980, 380, E)): b.flat((x0, y, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), GR, wear=0)
    for p, q, y, o in (((-2250, -460), (-2250, 160), E, 3.), ((-1999, -460), (-2250, -460), E, 24.), ((-2250, 160), (-2210, 160), E, 6.), ((-2210, 160), (-2210, 380), E, 20.), ((-2210, 380), (-1980, 380), E, 26.), ((-3030, 160), (-3030, -460), W_, 3.), ((-3030, -460), (-3301, -460), W_, 24.), ((-3301, 160), (-3030, 160), W_, 24.)): cliff(b, p, q, y, y0, STONE, o)
    slope(b, (-2950, y0, 310), (-2210, E, 310), 62, (-1, 1), ((.30, y0), (.55, y0), (.80, y0)))
    # what the rope runs round
    P = G.curve(G.ROPEWAY + G.ROPEWAY[:1], 150) + [0, 262, 0]
    for i in range(0, len(P) - 1, 8): Q = [p for j, p in enumerate(P[i:i + 9]) if j == 0 or np.linalg.norm(p - P[i + j - 1]) > .5]; len(Q) > 1 and b.tube(Q, 3.4, 'rope', 6, up=(0, 1, 0), dens=.8)
    for x, y in ((-2310, E), (-2970, W_)):
        for z in (-470, 170): b.beam((x, 424, z), (x, y0 - 6, z), 30, 30, (0, 0, 1), **OLDW); b.beam((x, y0 + 40, z), (x, y0 - 6, z), 62, 62, (0, 0, 1), CAP, end=CAP, **K); [b.beam((x + e * 150, y0 - 4, z), (x, y0 + 330, z), 17, **OLDW) for e in ((-1, 1) if y == E and z < 0 else (1 if x < -2600 else -1,))]; [b.turned([(17, h + 9), (22, h + 6), (22, h - 6), (17, h - 9)], OLD, 8, (x, z), dens=.8) for h in (-240, 40, 330)]
        b.beam((x, 433, -520), (x, 433, 220), 36, 28, (0, 1, 0), **PITCH); [b.beam((x, 300, z), (x, 420, z + e * 110), 15, **OLDW) for z, e in ((-470, 1), (170, -1))]
        for z in (-300, 0):          # a wheel for the rope, on an arm
            h = y + 262; b.beam((x + (34 if x > -2600 else -34), 424, z), (x + (34 if x > -2600 else -34), h + 6, z), 10, 13, (0, 0, 1), OLD, end=OLD, **K); d = 1 if x > -2600 else -1; b.tube([(x + d * 28, h + 14, z), (x + d * 4, h + 14, z)], 11, OLD, 10, up=(0, 1, 0), caps=(1, 1), cap=IRON, dens=.9); b.tube([(x - d * 6, h + 20, z), (x + d * 7, h + 20, z)], 17, ('plate', dict(wide=20.)), 12, up=(0, 1, 0), caps=(1, 1), cap=OLD, dens=.9)
    for x, z, r, h, n in ((-2600, -700, 170, 120, 1), (-2500, 60, 130, 90, 2), (-2850, -150, 150, 110, 3)): heap(b, x, z, r * 1.06, h * 1.04, 'snowed', y0 - 1, n)
    for x, z, r, h, n in ((-2590, -240, 120, 30, 5), (-2660, -40, 70, 20, 6)): b.patch(lambda u, v, x=x, z=z, r=r, h=h: (lambda a, q: np.stack([x + np.sin(a) * r * q * (1 + .2 * np.sin(3 * a)), y0 + h * (1 - q ** 2) - 3 * q, z + np.cos(a) * 1.5 * r * q], -1))(-np.pi + 2 * np.pi * u, .001 + .999 * v), (4.4 * r, r * 1.2), 'snowed', 14, 4, wear=0)
    r = np.random.default_rng(3)
    for i in range(24): x, z = r.uniform(-3150, -2280), r.uniform(-780, 380); k = r.uniform(9, 26); a = r.uniform(0, 6); b.turned([(.1, y0 + k * .9), (k * .6, y0 + k * .72), (k, y0 + k * .2), (k * .9, y0 - 5)], STONE, 7, (x, z), wob=lambda t, v, a=a: 1 + .22 * np.sin(2 * t + a) + .1 * np.sin(5 * t), wear=0, dens=.9)
    for i in range(17):          # ice along the crack's lips
        z = CRACK[1] + r.uniform(-1, 1) * 330; e = 1 if i % 2 else -1; q = r.uniform(60, 170); x = CRACK[0] + e * r.uniform(50, 120); b.tube([(x, 850 - q, z), (x, 850 - q * .4, z), (x, 880, z)], [.5, q * .05, q * .10], 'ice', 6, up=(0, 0, 1), wear=0, dens=.8)
    for z in (-480, -210, 60): b.lamp((CRACK[0], 640, z), COLD, 820, 1.45, False); b.lamp((CRACK[0], 160, z), COLD, 420, .30, False)
    crystals(b, -3110, W_, 40, .9, 7, 7, (230, 2.)); crystals(b, -2450, y0, -760, 1.6, 8, 9, (320, 2.2)); crystals(b, -3130, y0, -620, 1.8, 9, 9, (340, 2.3))
    mouth(b, -2000, -150, -90, y=E); post(b, -2050, 60, E, 165, 180, (330, 2.5)); post(b, -2060, -330, E, 165, 150, (300, 2.2)); post(b, -3260, 110, W_, 165, 0, (300, 2.4)); post(b, -3250, -400, W_, 165, -30, (300, 2.4)); post(b, -2230, 440, y0, 165, 160, (300, 2.1))
    for x, y, z, a, n, k in ((-2060, E, 330, 20, 'crate_', 1.6), (-2040, E, -400, 60, 'keg', 1.6), (-3240, W_, 30, 60, 'crate_', 1.5)): b.frame((x, y, z)); prop(b, n, (0, 0, 0), a, k); b.box(-15 * k, 0, -15 * k, 15 * k, 26 * k, 15 * k, 'wood'); b.frame()
    for e, a, y, k, i in ((1, 200, 60, 2.0, 1), (7, 700, -120, 1.9, 2), (5, 250, 10, 1.8, 3), (0, 200, 260, 1.8, 4)): ledgeframe(b, L, e, a, y); p, n = b.w((0, 0, 10)), b.M @ v3(0, 0, 1); growth(b, p, n, k, i, (220, 1.7))
    s.mist([(-2590, y, z) for y, z in ((560, -300), (420, -160), (260, -260), (80, -180), (-120, -240), (-260, -200))], [230, 250, 270, 290, 310, 330], (.55, .72, 1.), .20, 1.)
