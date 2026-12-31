"""East: the old workings. They took the ore from between the pillars, and then began on the pillars. Nobody has carried a lamp here for years; what grows here does without."""
from mines import *
STONE = ('dug', dict(tone=(.86, .96, .84), ore=.12, gem=.22)); GR = ('grit', dict(tone=(.86, .96, .82), damp=1., glints=.3))
def fill(b, s):
    x0, z0, x1, z1 = G.OLD; y, h = G.OLD_Y, G.OLD_H; R = G.rect(*G.OLD); walls(b, R, y, y + h, [(3, z1 - 150, G.HALF, y, G.HEAD), (0, 150, 70, y, G.HEAD)], (), STONE, low=15., high=15., step=85, seed=1961); lid(b, R, y + h, 0., 13., (), STONE, 90., seed=1962, dens=.8); ground(b, x0, z0, x1, z1, y, GR)
    for i, (x, z, a, d) in enumerate(G.PILLARS): stump(b, x, z, a, d, y - 4, y + h + 6, i, STONE)
    for i, (a, c, d, e) in enumerate(G.FALLS): rockpile(b, a, c, d, e, y, y + h, i)
    r = np.random.default_rng(9)
    for i, (x, z, w, t) in enumerate(((2150, 60, 90, 90), (2150, 250, 90, 90), (2460, -110, 60, 0), (2720, 130, 60, 90), (2460, 410, 60, 0), (2980, 390, 60, 90), (2720, 660, 60, 0), (2980, -240, 60, 90), (3215, 390, 66, 0), (2720, -430, 56, 90), (3110, -330, 84, 0), (2150, -330, 74, 0))): b.frame((x, y, z), t); timber(b, w, h - 2, r, i in (3, 6, 8), GREY_ if i % 2 else OLDW); b.frame()
    for i, (x, z, k) in enumerate(((2060, -80, 1.2), (2360, 480, 1.3), (2440, 230, 1.1), (2690, -90, 1.4), (2850, 300, 1.2), (3060, 560, 1.4), (3010, 130, 1.2), (3230, 40, 1.3), (2560, -440, 1.4), (2900, -450, 1.1), (2560, 700, 1.4), (2070, 700, 1.5), (2090, 420, 1.1), (2350, -240, 1.2))): fungi(b, x, y, z, k, i, 7, (185, 1.2))
    crystals(b, 3190, y, 690, .8, 11, 7, (210, 1.7)); post(b, 3100, -420, y, 150, 200, (330, 2.5)); post(b, 2085, 30, y, 150, 20, (300, 1.6)); post(b, 2232, -420, y, 150, 180, (260, 2.0))
    mouth(b, x0, 150, 90, y=y, stone=False, lit=(230, 1.3)); mouth(b, 2150, z0, 0, 70, y=y, stone=False, lit=(220, 1.7))
    # what was left behind
    b.frame((2860, y + 33, 600), 25); M = b.M; c, q = np.cos(1.75), np.sin(1.75); b.frame((2860, y + 33, 600), M=M @ np.array([[1, 0, 0], [0, c, -q], [0, q, c]])); city.prop_cart(b, 'rubble'); b.frame(); b.box(2806, y, 560, 2914, y + 60, 650); heap(b, 2850, 690, 60, 24, 'rubble', y - 1, 5)
    for x, z, a, n, k in ((2300, 760, 30, 'crate_', 1.6), (2060, -420, 0, 'keg', 1.6), (3250, 330, 70, 'barrow', 1.5), (2440, -470, 10, 'crate_', 1.5)): b.frame((x, y, z)); prop(b, n, (0, 0, 0), a, k); b.box(-15 * k, 0, -15 * k, 15 * k, 26 * k, 15 * k, 'wood'); b.frame()
    for x, z, a in ((2560, -20, 40), (2890, -360, 100), (2400, 640, 160), (3120, 250, 10)): d = v3(np.sin(a), 0, np.cos(a)); p = v3(x, y + 4, z); b.beam(p - d * 46, p + d * 46, 11, 8, (0, 1, 0), **GREY_); b.beam(p + d * 30 - [d[2] * 40, 0, 0], p + d * 60 + [d[2] * 30, 5, 0], 15, 6, (0, 1, 0), 'planks', pal='bleached', dens=.8)
    rails(b, [(2240, y, 150), (2330, y, 150), (2390, y, 60), (2460, y, -20), (2590, y, -40)], step=74.)
    tunnel(b, G.ROUND, 70, G.HEAD, ('dug', dict(tone=(.92, .95, .92), ore=.5, gem=.3)), ('grit', dict(damp=.5, glints=.6)), 165., 3, (270, 2.1), old=True, seed=6)
    for i, (x, yy, z, k) in enumerate(((2205, 118, -790, 1.), (2005, 212, -1092, 1.1), (1420, 303, -1125, 1.), (1000, 345, -1270, 1.2), (420, 401, -1290, 1.))): fungi(b, x, yy - 2, z, k, 30 + i, 5, (150, 1.4))
