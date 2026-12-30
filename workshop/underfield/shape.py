"""Underfield's shape: five hollows deep under a plain, joined by arches, with caves in the rock between, and the Coil, the way up and out.

x east, y up, z south. A way round a hollow's wall is said in degrees from its south, on by the east: 90 is east, 180 north, 270 west."""
import numpy as np
from scipy.spatial import Delaunay, cKDTree
from land import noise, along, curve, sm
import carve
UP = 1700.                      # how high the plain lies over the village
WATER, RIVER = -12., UP - 16    # the brook and the pond; the river up on the plain
OUT = 5900.                     # how far the plain goes
BATTER = .10                    # how much the walls lean back
def at(p, r, y=0.): a = np.radians(p); return np.stack(np.broadcast_arrays(np.sin(a) * r, y, np.cos(a) * r), -1)
def turn(x, z): return np.degrees(np.arctan2(x, z)) % 360
# ---------------------------------------------------------------- the five hollows: where, how wide, and how uneven
LOBES = dict(green=(0., 0., 1250., ((2, .035, .75), (3, .022, 1.), (5, .014, .2))), falls=(0., -2260., 680., ((2, .03, 1.2), (3, .03, 0.), (5, .02, 2.))), deep=(-2280., 150., 700., ((2, .03, 2.), (3, .025, 1.), (4, .02, .5))), quarry=(2210., 250., 640., ((3, .03, 2.), (4, .035, 0.), (7, .012, 1.))),
    howe=(180., 3330., 1280., ((2, .025, .4), (3, .02, 2.2), (5, .014, 1.))))
WIDER = 185.                    # how much further out the green goes between its south and its east arch, where most of the houses are
def lobe_r(n, p): a = np.radians(p); d = np.asarray(p, float) % 360; return LOBES[n][2] * (1 + sum(k * np.cos(m * (a - q)) for m, k, q in LOBES[n][3])) + (WIDER * sm(13, 33, d) * sm(71, 55, d) if n == 'green' else 0)
def polar(n, x, z): c = LOBES[n]; return np.hypot(x - c[0], z - c[1]), turn(x - c[0], z - c[1])
def lobe_d(n, x, z):
    """how far inside the foot of its wall"""
    r, p = polar(n, x, z); return lobe_r(n, p) - r
def spot(n, p, y, off=0.):
    """against a hollow's wall, off further out"""
    c = LOBES[n]; return at(p, lobe_r(n, p) + BATTER * y + off, y) + [c[0], 0, c[1]]
ARCHES = dict(north=((20, -1080), (20, -1820), 185, 330), west=((-1080, 170), (-1800, 170), 195, 290), east=((1120, 225), (1700, 235), 125, 240), south=((60, 1120), (90, 2150), 170, 300))        # from, to, half as wide, how high
CHIMNEY = (-2280., 1340., 205., 1430.)      # x, z, how wide, its floor
def arch_d(x, z): return np.max([h - along(x, z, [[(*a, 0), (*b, 0)]]) for a, b, h, _ in ARCHES.values()], 0)
def inside(x, z): return np.maximum(np.max([lobe_d(n, x, z) for n in LOBES], 0), arch_d(x, z))
def over_falls(p): d = np.abs((p - 180 + 180) % 360 - 180); return sm(17, 9, d)
SPOUT = 300.                    # how far the rock hangs out where the river comes over
def rim_d(x, z):
    """how far from the edge, up on the plain; negative over the hollows"""
    o = []
    for n in LOBES: r, p = polar(n, x, z); o.append(r - lobe_r(n, p) - BATTER * UP + (SPOUT * over_falls(p) if n == 'falls' else 0))
    o.append(np.maximum(np.abs(x) - 700, np.abs(z + 1430) - 330)); o.append(np.maximum(np.abs(z - 150) - 640, np.abs(x + 1415) - 330)); o.append(np.maximum(np.abs(z - 235) - 510, np.abs(x - 1410) - 330)); o.append(np.hypot(x - CHIMNEY[0], z - CHIMNEY[1]) - CHIMNEY[2] - 10); return np.min(o, 0)
# ---------------------------------------------------------------- the Coil
def ring(n, *keys, step=5.):
    """a ledge along a hollow's wall. keys: (way round, height, half its width, how far into the wall)"""
    K = np.array(keys, float); q = np.unique(np.concatenate([np.arange(K[0, 0], K[-1, 0], step), K[:, 0]])); y, w, o = [np.interp(q, K[:, 0], K[:, i]) for i in (1, 2, 3)]; P = spot(n, q, y, o); return np.stack([P[:, 0], P[:, 2], y, w], 1)
def bend(*P, step=70.): return curve(P, step)
W1, W2 = 80., 105.
WAY = dict(
    ramp=ring('quarry', (316, 4, 90, -40), (330, 34, 84, -8), (372, 140, 80, 0), (388, 176, 80, 0)), stop=ring('quarry', (424, 178, 80, -34), (440, 184, 82, -34)),        # a gap between them that a bridge falls over; then pillars
    foot=ring('quarry', (507, 346, 90, -34), (518, 352, 125, -50), (536, 352, 125, -50), (546, 352, 80, -10)), brow=ring('quarry', (517, 640, W1, 0), (560, 640, W1, 0), (583, 640, 100, 0)),        # ivy from one up to the other, and the cave's mouth
    sill=ring('quarry', (574, 884, 62, -12), (594, 884, 62, -12)),        # where the boulder lies
    damp=ring('falls', (44, 720, 85, 0), (70, 726, W1, 0), (101, 735, W1, -18)), behind=ring('falls', (146, 765, W1, -18), (160, 772, W2, -20), (200, 775, W2, -20), (225, 786, W1, 0), (270, 822, W1, 0), (316, 858, W1, 0)),        # fungus to jump on between them
    curtain=ring('falls', (124, 46, 62, -84), (138, 32, 60, -74), (154, 17, 58, -60), (184, 16, 72, -48)),        # behind the falls, at their foot
    ridge=bend((-535, -1700, 858, 80), (-420, -1545, 860, 78), (-250, -1440, 861, 74), (-60, -1418, 861, 70), (90, -1420, 861, 74), (190, -1440, 861, 62)),
    jut=bend((-250, -1440, 861, 70), (-262, -1395, 861, 62), (-276, -1345, 861, 62)), perch=ring('green', (249, 904, 88, 0), (263, 908, 82, 0)), gap_=bend((-1340, -160, 908, 82), (-1430, -120, 918, 80), (-1530, -100, 930, 80)), lookout=ring('deep', (106, 934, W1, 0), (118, 938, 95, -14), (133, 942, W1, -22)),
    shelf=ring('deep', (184, 1130, 90, -26), (196, 1130, 125, -50), (212, 1130, 125, -50), (217, 1130, 80, 0)), high=ring('deep', (196, 1400, W1, 0), (239.5, 1406, W1, -26)), last=ring('deep', (276, 1414, W1, -26), (300, 1424, W1, 0), (352, 1430, 90, 0)))
WAY.update(hallin=bend((1625, -988, 668, 72), (1585, -1050, 668, 72)), hallout=bend((1310, -1480, 690, 72), (1283, -1523, 690, 72)))      # in the cave
def _twist():
    x, z, r, y = CHIMNEY; o = {}
    for i, (a, b) in enumerate(((160, 262), (332, 420), (490, 566))): q = np.arange(a, b + 1, 12.); h = np.interp(q, [160, 566], [y + 4, UP]); P = at(q, r - 52, h); o[f'twist{i}'] = np.stack([P[:, 0] + x, P[:, 2] + z, h, 0 * q + 52], 1)
    return o
TWIST = _twist()
def on(n, k, off=0., up=0.):
    """on a ledge: k from 0 to 1 along it, off to the right of the way"""
    L = {**WAY, **TWIST}[n]; s = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(L[:, :2], axis=0).T))]); f = lambda q: np.array([np.interp(np.clip(q, 0, 1) * s[-1], s, L[:, i]) for i in range(4)]); a, b = f(k - .02), f(k + .02); d = (b - a)[:2] / np.hypot(*(b - a)[:2]); q = f(k); return np.array([q[0] - d[1] * off, q[2] + up, q[1] + d[0] * off])
EDGES = [('stop', 1), ('hallin', 1), ('hallout', 0), ('damp', 1), ('lookout', 1), ('shelf', 0), ('high', 1), ('last', 0), ('twist0', 1), ('twist1', 0), ('twist1', 1), ('twist2', 0)]       # where one jumps: old planks lie there
def heading(n, k): a, b = on(n, k - .02), on(n, k + .02); return b - a
# caves: (x, z, floor, half as wide, how high)
CAVES = dict(
    through=[(1770, -250, 640, 85, 190), (1722, -400, 642, 70, 165), (1700, -640, 652, 66, 160), (1630, -880, 662, 72, 170), (1585, -1050, 668, 90, 190)], out=[(1300, -1490, 690, 90, 190), (1130, -1590, 700, 68, 165), (900, -1660, 711, 66, 160), (700, -1725, 718, 74, 170), (550, -1745, 720, 90, 190)],
    burrow=[(995, 900, 12, 64, 118), (1050, 955, 11, 58, 114), (1085, 1010, 9, 54, 112), (1095, 1170, 8, 58, 118), (1050, 1320, 8, 70, 130)], grotto=[(-1905, 690, 8, 66, 120), (-1830, 790, 6, 56, 112), (-1770, 880, 4, 60, 118)], chimney=[(-2395, 965, 1430, 84, 180), (-2350, 1090, 1430, 66, 165), (-2300, 1190, 1430, 80, 180)],
    shell=[(-6, -2915, 16, 76, 140), (24, -3005, 15, 66, 130), (105, -3080, 12, 64, 128), (225, -3125, 10, 72, 138)])
HALL = (1455., -1275., 300., 330.)          # the cave in the middle of the way through: pillars over a hollow
HALL_IN, HALL_OUT = np.array([1585., -1050.]), np.array([1310., -1480.])
def hall_floor(x, z):
    """a terrace at either end, a pit between them, and along its east side a way back up"""
    d = HALL_OUT - HALL_IN; L = np.hypot(*d); d = d / L; u = (x - HALL_IN[0]) * d[0] + (z - HALL_IN[1]) * d[1]; v = -(x - HALL_IN[0]) * d[1] + (z - HALL_IN[1]) * d[0]; return np.where(u < 62, 668., np.where(u > L - 62, 690., 560 + np.where(v > 0, 1, 0) * sm(95, 130, v) * 108 * sm(L - 90, 62, u)))
STUMPS = [(*(HALL_IN + (HALL_OUT - HALL_IN) * k), y, r) for k, y, r in ((.36, 673, 40), (.64, 683, 40))]        # two pillars stand in it
WHORL = np.array([456.3, 10.8, -3130.]); WHORL_OUT = np.array([-1., 0, 0])          # the ground before the Whorl's round stone, and the way it looks
SHELL = (345., -3130., 150., 200.)         # the chamber before the Whorl's door
DEN, NOOK = (1035., 1450., 190., 230.), (-1725., 975., 135., 190.)       # where the sword is; behind the beach
# under the deep pond: what takes the silver scale, and below it what takes the iron boots
SCALE = [(-2400, -330, WATER - 238, 92, 96), (-2400, -640, WATER - 238, 86, 92)]; BOOTS = [(-2560, 90, WATER - 628, 92, 170), (-2960, 90, WATER - 628, 84, 160)]
# the stone people's door (workshop/spall/gate.py), in a niche behind the ledge where the drawbridge comes down
GATE_AT = 71.; GATE = spot('quarry', GATE_AT, 0., 152.) + [0, 179., 0]; GATE_OUT = -at(GATE_AT, 1.)
GATE_R = np.stack([np.cross([0, 1., 0], GATE_OUT), [0, 1., 0], GATE_OUT], 1)
def gate_at(x, y, z): return GATE + GATE_R @ np.array([x, y, z], float)
# ---------------------------------------------------------------- the ground at the bottom
BROOK = curve([(0, -2700, 70), (45, -2430, 48), (-45, -2150, 42), (-20, -1800, 44), (-75, -1450, 46), (-60, -1150, 46), (40, -900, 42), (10, -650, 44), (-100, -430, 44), (-215, -250, 56), (-360, -95, 82), (-560, 40, 54), (-800, 95, 48), (-1100, 105, 50), (-1450, 105, 54), (-1700, 110, 62), (-1960, 110, 100)])
POND, POND_R = (-2385., 95.), 490.
POOL = (0., -2750.)
WAY_OUT = (165., -2580.)         # beside the hoist the pool has a bank one can walk up: whoever falls in behind it gets out there
def pond_d(x, z): a = np.arctan2(z - POND[1], x - POND[0]); return np.hypot(x - POND[0], z - POND[1]) - (POND_R + 26 * np.sin(2 * a + .6) + 16 * np.sin(3 * a + 2) + 8 * np.sin(5 * a))
def pool_d(x, z): return np.hypot((x - POOL[0]) / 1.35, z - POOL[1]) - 180
def water_d(x, z):
    """how far from the water's edge, negative in it"""
    return np.minimum.reduce([along(x, z, [BROOK]), pond_d(x, z), pool_d(x, z)])
TREE = (560., -60.)             # the old tree
STUMP = (27., 1120.)            # Saria's house, a hollow stump: which way round, and how far out. Link lives up in the old tree
HOUSES = dict(lamp=(-560., -600., 165.), smith=(360., -690., 146.), fisher=(-810., -300., 185.), baker=(375., 590., 185.), elder=(-330., 800., 150.), mole=(930., 595., 190.))     # x, z, how wide
SQUARE = (90., 130.)
MILL = (-122., -800., 128.)
PERCH = (395., -2225.)          # the hut in a tree, under the falls
SHED = (560., -545.)            # where the smith works
def w_(*P, w=30.): return curve([(*p[:2], p[2] if len(p) > 2 else w) for p in P])
def facing(n): x, z, r = HOUSES[n]; return np.arctan2(SQUARE[0] - x, SQUARE[1] - z) + dict(lamp=.35, smith=-.3, fisher=.45, baker=.1, elder=.25, mole=.3)[n]
def door(n, out=1.55):
    """in front of a house's door: they all look at the square, more or less"""
    x, z, r = HOUSES[n]; a = facing(n); return x + np.sin(a) * r * out, z + np.cos(a) * r * out
hx, _, hz = at(*STUMP)
RAMP_FOOT = WAY['ramp'][0][:2]
BRIDGES = [((-215., -395.), (75., -430.)), ((-668., -52.), (-640., 190.))]       # planks over the brook
WAYS = [w_((40, 430), SQUARE, w=40), w_(SQUARE, (90, -120), (150, -330), (70, -430), w=38), w_((-215, -395), (-330, -430), door('lamp'), w=32), w_((150, -330), (176, -520), door('smith'), w=26), w_((176, -520), (124, -770), (112, -1050), (105, -1400), (125, -1800), (215, -2120), (190, -2420), w=30), w_(SQUARE, (112, 215), door('baker'), w=30), w_((40, 430), (-110, 462), (-235, 520), door('elder'), w=28), w_((40, 430), (60, 760), (hx * .82, hz * .82), w=30),
    w_((40, 430), (-250, 330), (-640, 190), (-900, 235), (-1150, 245), (-1450, 240), (-1700, 262), (-1850, 400), (-1900, 560), w=30), w_((-668, -52), (-592, -170), door('fisher'), w=26), w_(SQUARE, (330, 208), (600, 272), (860, 250), (1120, 225), (1420, 232), (1660, 262), (1700, 480), RAMP_FOOT, w=36), w_((330, 208), (372, 110), (352, 0), w=26), w_((700, 264), (690, 380), door('mole'), w=26), w_(door('mole'), (690, 660), (770, 800), (880, 880), (1000, 905), w=24), w_((190, -2420), (330, -2560), (430, -2680), (400, -2745), w=26)]
# ---------------------------------------------------------------- the howe: a farm and a windmill where the sun gets in, and a hill with a house on it that it doesn't
FARM, TOWER = (-430., 2680.), (760., 2660.)
MANOR, HIGH = np.array([230., 3720.]), 330.; MFRONT = np.array([-.10, -.995]); HILL = 910.          # its front looks at whoever comes through the arch
def _drive():
    b = np.arctan2(*MFRONT); o = []
    for a, r, h in ((-3, 1330, 0.), (-12, 1130, .0), (10, 960, .02), (30, 830, .16), (6, 745, .34), (-26, 685, .52), (-6, 605, .72), (14, 530, .88), (0, 440, 1.), (0, 250, 1.)): q = b + np.radians(a); o.append((MANOR[0] + np.sin(q) * r, MANOR[1] + np.cos(q) * r, 42 if h else 40, h))
    return curve(o, 60)
DRIVE = _drive()
def _lanes():
    """the drive from one turn to the next: where two run side by side the slope between them belongs to both"""
    a = np.unwrap(np.arctan2(DRIVE[:, 0] - MANOR[0], DRIVE[:, 1] - MANOR[1])); s = np.sign(np.diff(a)); k = [0, *[i + 1 for i in range(len(s) - 1) if s[i] != s[i + 1]], len(DRIVE) - 1]; return [np.stack([L[:, 0], L[:, 1], L[:, 3], L[:, 2]], 1) for L in (DRIVE[i:j + 1] for i, j in zip(k, k[1:])) if len(L) > 1]
LANES = _lanes()
HOWE_WAYS = [w_((60, 760), (70, 1120), (90, 1700), (100, 2200), (110, 2330), DRIVE[0][:2], w=38), w_((110, 2330), (-90, 2460), (-250, 2500), (FARM[0] + 90, FARM[1] - 190), w=28), w_((110, 2330), (330, 2430), (560, 2470), (TOWER[0] - 60, TOWER[1] - 170), w=28)]
WAYS += HOWE_WAYS + [DRIVE[:, :3]]
def manor_r(x, z): return np.hypot(x - MANOR[0], z - MANOR[1])
def hill_y(x, z):
    """how much higher the manor's hill makes the ground: level on top, its sides uneven, a ledge up it where the drive goes"""
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); o = np.zeros(x.shape); k = manor_r(x, z) < HILL + 330
    if not k.any(): return o
    x, z = x[k], z[k]; P = np.stack([x, 0 * x, z], -1); r = manor_r(x, z); q = r + 60 * noise(P, 280, 3, 27) * sm(430, 640, r); h = HIGH * np.interp(q, [430, 510, 640, 780, HILL], [1., .95, .64, .26, 0.]) + 13 * noise(P, 90, 2, 28) * sm(440, 600, r) * sm(HILL + 60, 760, r); h = h + (HIGH - h) * sm(520, 430, r)
    m, near, full = 0., 0., 0.
    for L in LANES: d, t, w, _ = carve.way(P, L, 0.); q = sm(w + 100, w + 6, d); a = 1 / (np.maximum(d, 0) + 12) ** 3; m, near, full = m + a * HIGH * t, near + a, np.maximum(full, q)          # nearest lane first, with no step between them
    o[k] = h + (m / near - h) * full; return o
FLAT = [(*RAMP_FOOT, 4., 90, 260), (1000, 905, 12., 60, 170), (hx, hz, 34., 205, 330), (*PERCH, 16., 110, 260), (*SHED, 12., 120, 260), (*SQUARE, 8., 120, 300), (-1880, 660, 8., 50, 160), (*FARM, 20., 235, 400), (*TOWER, 30., 170, 420)]        # x, z, how high, how far it's level, how far it reaches
def quarry_(x, z=0): return sm(1480, 1720, x)
def floor_y(x, z):
    """the ground at the bottom"""
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); P = np.stack([x, 0 * x, z], -1); d = inside(x, z); wd = water_d(x, z) + 9 * noise(P, 60, 2, 9)
    y = 13 + 15 * noise(P, 520, 3, 1) + 4 * noise(P, 110, 2, 2); y = y + 62 * sm(240, 0, d) ** 1.6 * (1 + .5 * noise(P, 150, 2, 3)) * (1 - .7 * sm(200, 90, arch_d(x, z) * 0 + np.where(arch_d(x, z) > 0, 90, 300))); w = along(x, z, WAYS); y = y - 5 * sm(14, -20, w)
    for a, b, h, r0, r1 in FLAT: y = y + (h - y) * sm(r1, r0, np.hypot(x - a, z - b))
    for a, b, r in [*HOUSES.values(), MILL]: y = y + (12 - y) * sm(r * 1.9, r * 1.05, np.hypot(x - a, z - b))
    y = y + 34 * sm(330, 60, np.hypot(x - TREE[0], z - TREE[1])); y = np.maximum(y, 2.) + hill_y(x, z); pd = pond_d(x, z); gentle = beach(x, z); bank = 26 + 80 * gentle + 90 * sm(120, 40, np.hypot(x - WAY_OUT[0], z - WAY_OUT[1])); y = np.where(wd < bank, np.minimum(y, WATER + 1 + (y - WATER - 1) * sm(0, 1, wd / bank)), y)
    e = -pd; steep = 40 * sm(0, 26, e) + 300 * sm(6, 74, e) + 300 * sm(POND_R - 292, POND_R - 252, e) + 8 * noise(P, 90, 2, 6); shoal = 34 + 330 * sm(60, 330, e) + 276 * sm(POND_R - 292, POND_R - 252, e); deep = steep + (shoal - steep) * gentle; deep = np.where(pd < 0, np.clip(deep, 0, 630), np.where(pool_d(x, z) < 45, 34 + 70 * sm(0, -120, pool_d(x, z)), 27)); return np.where(wd < 0, WATER + 1 - deep * np.where(pd < 0, 1, sm(0, -30, wd)), y)
def beach(x, z):
    """where the pond has a shore to walk down, not an edge: its south east"""
    a = np.arctan2(z - POND[1], x - POND[0]); return sm(1.15, .75, np.abs((a - .62 + np.pi) % (2 * np.pi) - np.pi)) * (pond_d(x, z) < 200)
# ---------------------------------------------------------------- the plain
STREAM = curve([(-900, -6100, 120), (-760, -5300, 120), (-1150, -4750, 125), (-560, -4200, 120), (-300, -3800, 112), (0, -3450, 96), (0, -3150, 76), (0, -2790, 74)])
EXIT = (-2590., 1330.)          # out of the gate over the chimney, and round it to the crossing
CROSS = (-1900., 2350.)
ROADS = [curve([(-2400, 1230, 40), (*EXIT, 50), (-2610, 1530, 50), (-2380, 1690, 50), (-2090, 1900, 50), (*CROSS, 52)], 80), curve([(*CROSS, 50), (-1950, 3200, 46), (-1560, 4250, 46), (-760, 5050, 46), (100, 5700, 46)], 80), curve([(*CROSS, 48), (-2700, 2330, 46), (-3500, 1900, 44), (-4600, 1250, 42), (-5700, 900, 42)], 80), curve([(*CROSS, 48), (-1450, 1880, 44), (-800, 1690, 42), (0, 1700, 42), (900, 1690, 42), (2200, 1600, 42), (3300, 900, 42), (4300, 600, 42), (5700, 300, 42)], 80), curve([(3300, 900, 38), (3400, -500, 34), (3300, -1700, 34), (2800, -3000, 34)], 80)]
RING = (2700., -3250.)          # the standing stones
def stream_d(x, z): return along(x, z, [STREAM])
def sandy(x, z):
    """the west is desert"""
    P = np.stack(np.broadcast_arrays(x, 0. * x, z), -1); return sm(-3300, -4500, x + 420 * noise(P, 900, 3, 40) + .22 * z)
def _open(x, z):
    """the plain before anything was built on it"""
    P = np.stack([x, 0 * x, z], -1); d = rim_d(x, z); far = sm(60, 1100, d); return UP + far * (120 * noise(P, 1700, 2, 21) + 42 * noise(P, 620, 2, 22) + 30) + 10 * noise(P, 260, 2, 23) * sm(0, 200, d)
def field_y(x, z):
    """the plain's ground"""
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); shp = x.shape; x, z = np.atleast_1d(x), np.atleast_1d(z); P = np.stack([x, 0 * x, z], -1); r = np.hypot(x, z); d = rim_d(x, z)
    y = _open(x, z); y = y + 26 * sandy(x, z) * (np.abs(noise(P, (900, 1, 420), 2, 41)) - .4) + 70 * sm(520, 60, np.hypot(x - RING[0], z - RING[1])); w = along(x, z, ROADS); y = y - 9 * sm(20, -30, w)
    for a, b, q, s, h in ((*EXIT, 160, 340, UP), (DOCK[0], DOCK[2] + 80, 150, 320, UP)): y = y + (h - y) * sm(s, q, np.hypot(x - a, z - b))
    y = y + (760 + 260 * noise(P, 900, 3, 24)) * sm(OUT - 900, OUT - 60, r + 150 * noise(P, 700, 2, 25)) * sm(60, 420, w)
    q = stream_d(x, z) + 14 * noise(P, 120, 2, 26); y = np.where(q < 330, np.minimum(y, RIVER + 3 + np.maximum(y - RIVER - 3, 0) * sm(0, 330, q)), y); y = np.where((q >= 0) & (q < 330), np.maximum(y, RIVER + 3), y); y = np.maximum(y, RIVER + 2.5 - 1000. * (q < 0)); return np.where(q < 0, RIVER + 1 - (46 - 38 * sm(440, 330, d)) * sm(0, -45, q), y).reshape(shp)
DOCK = np.array([-120., UP + 2, 1366.])         # where the basket hangs at the rim
STATION = (-110., 640.)                         # and where it comes down
# ---------------------------------------------------------------- all of it as one piece of rock
def rough(P):
    """how uneven a wall is. What sticks out of it runs up it like a buttress: nothing hangs over far enough to throw a shadow that looks like a stain"""
    return 40 * noise(P, (330, 1500, 330), 2, 50) + 13 * noise(P, (120, 620, 120), 2, 51) + 4 * noise(P, (1100, 62, 1100), 2, 53)
def solid(P):
    """how deep in the rock each point lies"""
    P = np.asarray(P, float); x, y, z = P.T; s = field_y(x, z) - y; f = floor_y(x, z); n = rough(P); lo = y - f
    for m in LOBES:
        r, p = polar(m, x, z); d = lobe_r(m, p) + BATTER * np.maximum(y, 0) - r + n * np.where(n < 0, 1, sm(0, 60, lo)) * (1.1 if m == 'quarry' else 1.)
        if m == 'falls': d = d - SPOUT * over_falls(p) * sm(1080, 1400, y)
        s = carve.cut(s, -carve.smax(-d, -lo, 14))
    for a, b, h, tall in ARCHES.values():
        k = (np.abs(x - (a[0] + b[0]) / 2) < abs(a[0] - b[0]) / 2 + h + 90) & (np.abs(z - (a[1] + b[1]) / 2) < abs(a[1] - b[1]) / 2 + h + 90) & (y < tall + 150); q = along(x[k], z[k], [[(*a, 0), (*b, 0)]]); air = np.minimum((1 - np.hypot(q / h, np.maximum(y[k] - tall * .35, 0) / (tall * .65))) * h + 24 * noise(P[k], 190, 2, 54), lo[k]); s[k] = np.minimum(s[k], -air)
    # the rock between them is low enough to see over, and to walk on
    for d, e, h, w in ((np.abs(x), np.abs(z + 1430), 860, 400), (np.abs(z - 150), np.abs(x + 1415), 932, 330), (np.abs(z - 235), np.abs(x - 1410), 1090, 260)): s = carve.cut(s, np.minimum(np.minimum(w + .38 * (y - h) - d + .8 * n, y - h - np.maximum(d - w * .55, 0) * .25 - .35 * n), 420 - e), 26)
    c = CHIMNEY; s = carve.cut(s, np.minimum(c[2] + .5 * n + 30 * sm(UP - 120, UP, y) - np.hypot(x - c[0], z - c[1]), y - c[3]))
    s = carve.cavern(s, P, HALL[:2], HALL[2], HALL[3], hall_floor(x, z), 26, 55); s = carve.cavern(s, P, DEN[:2], DEN[2], DEN[3], 8., 18, 56); s = carve.cavern(s, P, SHELL[:2], SHELL[2], SHELL[3], 10., 10, 60); s = carve.cavern(s, P, NOOK[:2], NOOK[2], NOOK[3], 4., 12, 57)
    for n_, l in CAVES.items(): s = carve.burrow(s, P, l, rough=12, seed=58)
    for l in (SCALE, BOOTS): s = carve.burrow(s, P, l, rough=6, seed=59)
    s = carve.burrow(s, P, [(WHORL[0] + k, WHORL[2], 6. - 4 * (k > 0), w_, h_) for k, w_, h_ in ((-20, 100, 188), (8, 102, 192), (34, 122, 214), (250, 122, 214))])          # behind the round stone: gear.round_way lines it
    q = (P - GATE) @ GATE_R; s = np.minimum(s, -np.minimum.reduce([188 - np.abs(q[:, 0]), q[:, 1] - 2, 345 - q[:, 1], q[:, 2] + 30, 150 - q[:, 2]]))
    for n_, l in WAY.items(): s = carve.path(s, P, l, soft=0.)
    for l in TWIST.values(): s = carve.path(s, P, l, room=150, under=22, steep=1.5)
    return s
LO, HI, STEP = (-3420, -720, -3480), (3260, 1840, 5080), 38.
def make(small):
    """the rock and the ground of the hollows in about `small` triangles, up to a ring round them on the plain: (points, corners)"""
    V, F = carve.mesh(solid, LO, HI, STEP); V, F = carve.pieces(V, F); c = V[F].mean(1); F = F[(rim_d(c[:, 0], c[:, 2]) < 215) | (c[:, 1] < field_y(c[:, 0], c[:, 2]) - 70)]; V, F = carve.pieces(*carve.tidy(V, F)); return carve.thin(V, F, small)
# ---------------------------------------------------------------- the plain as a net of points
def rims(V, F):
    """the hollows' edges up on the plain: one round those that hang together, one round the howe. Which points, in order"""
    e = np.concatenate([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 0]]]); s = {tuple(x) for x in e.tolist()}; nx = {b: a for a, b in s if (b, a) not in s}; o = []
    while nx:
        a = next(iter(nx)); l = [a]
        while l[-1] in nx: l.append(nx.pop(l[-1]))
        l = l[:-1] if l[0] == l[-1] else l
        if len(l) > 24 and np.ptp(V[l][:, 0]) > 900: o.append(l)
    return sorted(o, key=len, reverse=True)
def within(q, rings):
    """whether points lie in one of the rings"""
    return np.any([_in(q, r) for r in rings], 0)
def _in(q, ring):
    o = np.zeros(len(q), bool)
    for (ax, az), (bx, bz) in zip(ring, np.roll(ring, -1, 0)):
        if az != bz: o ^= ((az > q[:, 1]) != (bz > q[:, 1])) & (q[:, 0] < (bx - ax) * (q[:, 1] - az) / (bz - az) + ax)
    return o
def beside(line, off):
    """points along both sides of a way, so far from its edge"""
    L = np.asarray(line)[:, :3]; d = np.gradient(L[:, :2], axis=0); d /= np.linalg.norm(d, axis=1)[:, None]; n = np.stack([-d[:, 1], d[:, 0]], 1); return np.concatenate([L[:, :2] + n * s * (L[:, 2:3] + off) for s in (-1, 1)])
def round_(c, r, n, k=1.): a = np.linspace(0, 6.2832, n, False); return np.stack([c[0] + r * k * np.cos(a), c[1] + r * np.sin(a)], 1)
def shore(level, n=60):
    """points on the pond's edge, so far out"""
    o = []
    for a in np.linspace(0, 6.2832, n, False): r = np.linspace(100, 720, 311); x, z = POND[0] + np.cos(a) * r, POND[1] + np.sin(a) * r; i = np.argmin(np.abs(pond_d(x, z) - level)); o.append((x[i], z[i]))
    return np.array(o)
def plain(rings):
    """a net over all that lies outside the rings, each (n, 3)"""
    r = np.random.default_rng(5); ring = np.concatenate(rings); R2 = [q[:, [0, 2]] for q in rings]; t = cKDTree(ring[:, [0, 2]]); keep = [ring[:, [0, 2]]]; hug = 70.
    def add(q, gap):
        q = np.asarray(q, float); k = ~within(q, R2) & (t.query(q)[0] > hug); q, gap = q[k], np.broadcast_to(gap, len(k))[k]; k = cKDTree(np.concatenate(keep)).query(q)[0] > gap; q, gap = q[k], gap[k]; ok = np.ones(len(q), bool)
        for i, j in sorted(cKDTree(q).query_pairs(gap.max() if len(gap) else 1)):
            if ok[i] and ok[j] and np.hypot(*(q[i] - q[j])) < min(gap[i], gap[j]): ok[j] = False
        keep.append(q[ok])
    add(beside(STREAM, 4), 80); add(beside(STREAM, 70), 120); add(STREAM[:, :2], 130); add(np.concatenate([beside(w, 6) for w in ROADS]), 260); add(round_((0, 0), OUT - 30, 90), 60); add(round_((0, 0), OUT - 420, 70), 90); add(round_((0, 0), OUT - 850, 64), 120);
    q = r.uniform(-OUT, OUT, (90000, 2)); q = q[np.hypot(*q.T) < OUT]; add(q, np.interp(rim_d(*q.T), [200, 600, 1800, 3600], [165, 250, 360, 420]))
    X = np.concatenate(keep); at_ = np.cumsum([0] + [len(q) for q in rings]); F = carve.force(X, Delaunay(X).simplices, [(b + i, b + (i + 1) % len(q)) for b, q in zip(at_, rings) for i in range(len(q))]); F = F[~within(X[F].mean(1), R2)]; a, b, c = [X[F[:, i]] for i in range(3)]; s = (b[:, 0] - a[:, 0]) * (c[:, 1] - a[:, 1]) - (b[:, 1] - a[:, 1]) * (c[:, 0] - a[:, 0]); F = np.where((s > 0)[:, None], F[:, ::-1], F)[np.abs(s) > .5]; y = field_y(X[:, 0], X[:, 1]); y[:len(ring)] = ring[:, 1]; return np.stack([X[:, 0], y, X[:, 1]], 1), F
