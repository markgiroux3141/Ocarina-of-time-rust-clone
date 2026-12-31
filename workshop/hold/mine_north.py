"""North: the crushers. Ore goes in as large as houses and comes out as sand; the fires under the belt dry it. The hottest place down here, and the loudest."""
from mines import *
import hall_foot, within
STONE = ('dug', dict(pal='burnt', tone=(.80, .74, .72), ore=.7)); GR = ('grit', dict(tone=(1.05, .84, .76), soot=.8))
def fill(b, s):
    x0, z0, x1, z1 = G.CRUSH; R = G.rect(*G.CRUSH); a, c = -2380., -1640.; low, B = -140., G.BELT; top = B + 460
    walls(b, R, low, top, [(2, x1, G.HALF, B, G.HEAD)], [(3, z1 + 1750, 100, low, 260), (3, z1 + 2110, 100, low, 260), (3, z1 + 2560, 110, B, 260)], STONE, low=13., high=60., seed=1941); lid(b, R, top, 0., 46., (), STONE, seed=1942)
    b.flat((x0, B, c), (x1 - x0, 0, 0), (0, 0, z1 - c), GR, wear=0); b.flat((x0, B, z0), (x1 - x0, 0, 0), (0, 0, a - z0), GR, wear=0); b.flat((x0, low, a), (x1 - x0, 0, 0), (0, 0, c - a), GR, wear=0); cliff(b, (x0, a), (x1, a), B, low, STONE, 14.); cliff(b, (x1, c), (x0, c), B, low, STONE, 14.)
    # the belt: iron slats on a chain, on rollers
    m, L = (a + c) / 2, c - a + 4; b.flat((-84, B, a - 2), (168, 0, 0), (0, 0, L), 'slats', wear=.2, dens=1.1); b.flat((-84, B - 28, c + 2), (168, 0, 0), (0, 0, -L), 'slats', wear=0, dens=.6)
    for e in (-1, 1): b.beam((e * 88, B - 15, a - 6), (e * 88, B - 15, c + 6), 12, 27, (0, 1, 0), ('plate', dict(wide=26., high=60.)), end=OLD, n=2, **K)
    for z in np.arange(a + 30, c - 10, 62): b.tube([(-104, B - 15, z), (-94, B - 15, z)], 9, IRON, 8, up=(0, 1, 0), caps=(1, 0), cap=OLD, dens=.8); b.tube([(94, B - 15, z), (104, B - 15, z)], 9, IRON, 8, up=(0, 1, 0), caps=(0, 1), cap=OLD, dens=.8)
    for z in (-2290, -2100, -1900, -1700): [b.beam((e * 60, B - 28, z), (e * 60, low - 4, z), 24, 24, (0, 0, 1), OLD, end=OLD, **K) for e in (-1, 1)]; b.beam((-86, B - 38, z), (86, B - 38, z), 24, 20, (0, 1, 0), CAP2, end=CAP2, **K); [b.beam((-e * 56, low + 16, z), (e * 56, B - 52, z), 8, 10, (0, 0, 1), IRON, **K) for e in (-1, 1)]
    slope(b, (370, low, -2300), (370, B, c), 62, (-1,), ((.35, low), (.70, low)))
    [within.glowfloor(b, -46, z - 60, 46, z + 60, low + .8) for z in (-2195, -2000, -1800)]; [b.lamp((0, low + 40, z), FIRE, 190, 2.1, False) for z in (-2195, -2000, -1800)]
    # the three frames the crushers fall in
    for z in G.PRESS:
        for e in (-1, 1): b.beam((e * 150, top + 30, z), (e * 150, low - 4, z), 44, 52, (0, 0, 1), ('plate', dict(wide=44., high=70., rust=.7)), n=3, **K); b.beam((e * 150, low + 44, z), (e * 150, low - 4, z), 74, 82, (0, 0, 1), CAP, end=CAP, **K); b.beam((e * 126, B + 396, z), (e * 126, B + 4, z), 9, 26, (0, 0, 1), 'shiny', wear=0, dens=.7)
        b.beam((-180, B + 432, z), (180, B + 432, z), 84, 62, (0, 1, 0), CAP2, end=CAP2, **K); b.beam((-84, B + 394, z), (84, B + 394, z), 60, 18, (0, 1, 0), OLD, end=OLD, **K); [tusk(b, (e * 150, B + 300, z + 28), -96, 15, 0., -.12) for e in (-1, 1)]
        b.lamp((0, B + 430, z + 80), FIRE, 190, 1.2, False)
    for z in (-1750, -2110): b.frame((x0, low, z), 90); hall_foot.mouth(b, True); b.frame()
    b.frame((x0, B, -2560), 90); hall_foot.mouth(b, True); b.frame()
    for x, z, r, h, y, n, w in ((-300, -1950, 110, 100, low, 1, 'oregravel'), (-280, -2230, 90, 70, low, 2, 'oregravel'), (-300, -2600, 110, 80, B, 3, 'oregravel')): heap(b, x, z, r * 1.06, h * 1.04, w, y - 1, n)
    crystals(b, 330, B, -2620, 1.1, 10, 8, (240, 1.8)); r = np.random.default_rng(5)
    for i in range(16): x, z = r.choice([-1, 1]) * r.uniform(110, 260), r.uniform(-2330, -1700); k = r.uniform(6, 14); b.turned([(.1, low + k * .9), (k * .7, low + k * .7), (k, low + k * .2), (k * .9, low - 4)], ('dug', dict(ore=.9)), 6, (x if x < 0 else x * .9, z), wear=0, dens=1.) if abs(x) > 90 and not (x > 280) else None
    # what brings it, and what takes it away
    for q in ([(-450, 330, -1500), (-250, 330, -1500), (-240, 330, -2300), (-430, 330, -2360)], [(450, 390, -1420), (300, 400, -1500), (290, 400, -2300), (450, 392, -2420)]): b.tube(q, 20, OLD, 10, up=(0, 1, 0), dens=.7); [b.beam((q[1][0], top, z), (q[1][0], q[1][1], z), 7, skin=OLD, **K) for z in (-1560, -1900, -2240)]
    for x, z, t in ((250, -1420, 180), (-330, -1430, 0), (200, -2690, 200)): post(b, x, z, B, 165, t, (270, 2.2))
    for x, z, a_, n, k in ((-380, -1540, 30, 'crate_', 1.7), (-300, -1400, 0, 'keg', 1.6), (380, -1400, 20, 'sacks', 1.6), (-400, -2700, 40, 'barrow', 1.6)): b.frame((x, B, z)); prop(b, n, (0, 0, 0), a_, k); b.box(-15 * k, 0, -15 * k, 15 * k, 26 * k, 15 * k, 'wood'); b.frame()
    mouth(b, 0, -1350, 180, y=B, lit=(240, 1.8)); s.mist([(0, 120, z) for z in (-2300, -2000, -1700)] + [(-250, 0, -2000)], [320] * 4, (1., .42, .14), .20, .6)
@paints.skin(2)
def slats(q, **_):
    """the belt: iron plates in a row, polished by what lies on them, and a hinge between each and the next"""
    c, h = skins.SKIN['iron'](q, rust=.55)[:2]; y = (q.V / 24.) % 1; j = np.floor(q.V / 24.); d = np.minimum(y, 1 - y) * 24; x = np.abs(q.U / q.W - .5) * 2; w = sm(.95, .35, x) * sm(-.6, .7, q.n((30, 30, 30), 3, 1951)); c = mix(c * (.8 + .3 * skins.hsh(j, 3.))[..., None], c * 1.9 + .05, w * .7) * (.30 + .70 * sm(.4, 2.6, d))[..., None]; r = np.hypot(d - 6, ((q.U % 28) - 14)); m = sm(3., 2., r); return mix(c, c * 1.5 + .02, m), h + 2.4 * sm(.3, 2.4, d) + 1.4 * m
@paints.skin(2)
def shiny(q, **_): return ramp(.56 + .12 * q.m(2.5, 70, 3, 1952), '#14161a', '#3c4046', '#767c82', '#b4b8ba', '#eceae2'), 0 * q.U
