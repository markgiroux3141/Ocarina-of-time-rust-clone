"""Three outlines for the field above Underfield, and the ground each makes. The pit in the middle, its gate, its river and its ring of stones are the ones
that are built (underfield/shape.py); what lies further out than about 5,000 is new. x east, y up, z south."""
import os, sys
import numpy as np
from where import SHOP, PART
sys.path.append(os.path.join(SHOP, 'underfield'))
import shape as pit
from shape import UP, RIVER, EXIT, CROSS, RING, DOCK, rim_d
from land import noise, along, curve, sm
def polar(*P): return [(np.sin(np.radians(a)) * r, -np.cos(np.radians(a)) * r) for a, r in P]
# the ways that are there already, as far as they go
GATE = [(-2400, 1230), EXIT, (-2610, 1530), (-2380, 1690), (-2090, 1900), CROSS]
SOUTH, WEST = [CROSS, (-1950, 3200), (-1560, 4250), (-760, 5050)], [CROSS, (-2700, 2330), (-3500, 1900)]
EAST, NORTH = [CROSS, (-1450, 1880), (-800, 1690), (0, 1700), (900, 1690), (2200, 1600), (3300, 900)], [(3300, 900), (3400, -500), (3300, -1700), (2800, -3000)]
ROUND = [(-3500, 1900), (-4250, 300), (-4250, -1800), (-3500, -4000), (-2750, -6000)]         # new: from the gate round the west of the pit, to the north
FALLS = [(-760, -5300, 120), (-1150, -4750, 125), (-560, -4200, 120), (-300, -3800, 112), (0, -3450, 96), (0, -3150, 76), (0, -2790, 74)]
SHELF = 900.                    # how high a step of the Steps is
LANDS = dict(
    wheel=dict(
        title='The Wheel', edge=polar((0, 10800), (30, 11600), (60, 12000), (90, 11200), (120, 10600), (150, 10800), (180, 11500), (210, 10800), (240, 10600), (270, 11300), (300, 11800), (330, 11200)), sea=UP - 330,
        river=[(-1900, -12600, 130), (-900, -10500, 130), (-1700, -8600, 130), (-700, -7300, 125), *FALLS],
        roads=dict(mountains=[*ROUND, (-3000, -8200), (-2500, -10400), (-3000, -12600)], sea=[*SOUTH, (500, 7300), (-300, 9300), (100, 11300)], desert=[*WEST, (-4600, 1250), (-7500, 1400), (-9500, 600), (-12300, 900)], wood=[*EAST, (4300, 600), (7500, 1000), (9300, 200), (11900, 700)], town=[*NORTH, (3300, -4600), (5600, -5400), (7800, -6500), (10000, -7900)], marsh=[(-1560, 4250), (-3800, 5600), (-5800, 6500), (-8300, 7700)]),
        round=[(*polar((-62, 14500))[0], 'ridge'), *[(*polar((a, 15500))[0], 'peaks') for a in (-42, -22, -2, 18)], (*polar((52, 13500))[0], 'town'), *[(*polar((a, 14000))[0], 'wood') for a in (84, 106, 126)], *[(*polar((a, 15000))[0], 'sea') for a in (152, 176, 198)], (*polar((228, 13500))[0], 'marsh'), *[(*polar((a, 14500))[0], 'desert') for a in (256, 280)]],
        peaks=[(-1500, -17800, 6900, 4900), (-7200, -16200, 4300, 3700), (4300, -17600, 4900, 3900), (-11200, -13800, 3300, 3300), (8300, -15600, 3300, 2900)],
        marks=dict(town=(10900, -8700, -128), tree=(14300, -900), light=(1500, 15600), belfry=(-10300, 9000), arch=(-14600, 100, 90))),
    crook=dict(
        title='The Crook', edge=[(-6600, 6600), (-8800, 3200), (-9000, -1500), (-7600, -6000), (-6200, -10600), (-2000, -14300), (4000, -15900), (10500, -16000), (13600, -13600), (13000, -10800), (8600, -10200), (5600, -8600), (5900, -5800), (9000, -4400), (13400, -3600), (15000, -600), (13600, 3200), (9000, 5200), (5200, 7600), (400, 8700), (-3600, 8300)], sea=UP - 330,
        river=[(8800, -17600, 130), (7700, -15200, 130), (4600, -13200, 130), (1400, -11800, 130), (-1300, -9900, 130), (-600, -7700, 125), *FALLS],
        roads=dict(mountains=[*ROUND, (-3000, -8600), (-2300, -11300), (1200, -13500), (5000, -14600), (9700, -13700), (11700, -15000), (12300, -17600)], sea=[*SOUTH, (900, 6700), (1500, 9200)], desert=[*WEST, (-4600, 1250), (-6900, 2500), (-9900, 3900)], town=[*EAST, (4300, 600), (7000, 900), (10000, -200), (12800, -900), (15400, -700)], wood=[(-4250, -1800), (-6200, -2600), (-9400, -3400)], marsh=[(-2300, -11300), (-4600, -11600), (-6900, -12300)], ring=NORTH),
        round=[*[(x, z, 'peaks') for x, z in ((3000, -19500), (8000, -20000), (13000, -19000), (17500, -15000))], (-7600, -14600, 'marsh'), (-2600, -18200, 'ridge'), (11200, -7300, 'ridge'), (8000, -7300, 'ridge'), (17500, -9000, 'ridge'), (18600, -1200, 'town'), (17000, 5200, 'downs'), (9800, 9200, 'downs'), (3500, 12800, 'sea'), (-1500, 12800, 'sea'), (-6400, 10800, 'downs'), (-12600, 4500, 'desert'), (-12800, 700, 'desert'), (-12600, -4500, 'wood'), (-10800, -8800, 'wood')],
        peaks=[(14200, -20400, 6900, 4700), (8000, -21300, 4700, 3900), (18600, -16300, 4100, 3500), (2300, -20300, 3300, 3300)],
        marks=dict(town=(16700, -800, -90), tree=(-12700, -5200), light=(3600, 13400), belfry=(-8200, -14600), arch=(-13200, 2900, 60))),
    steps=dict(
        title='The Steps', edge=[(-8700, -2000), (-9500, 3000), (-8800, 8000), (-8400, 12300), (-4000, 14300), (1500, 14700), (6500, 13900), (9500, 11200), (9800, 6000), (9000, 1000), (9500, -4000), (8300, -9000), (8800, -13300), (4000, -16000), (-2000, -16600), (-7000, -14900), (-8200, -10500), (-7600, -6000)], sea=UP - SHELF - 170,
        river=[(-900, -18300, 130), (-600, -15500, 130), (-1900, -12500, 130), (-300, -9900, 130), (-900, -7900, 125), (-900, -6100, 120), *FALLS], spring=[(-500, 7350, 70), (-900, 8600, 90), (100, 10300, 100), (-900, 12300, 120), (-500, 15300, 170)],
        roads=dict(mountains=[*ROUND, (-3500, -7700), (-3900, -9600), (-2700, -12500), (-2850, -14500), (-2900, -15500), (-2900, -16430)], town=[*SOUTH, (1500, 5900), (2400, 6950), (2200, 8600), (2300, 10700), (2850, 12350), (3900, 13150), (4800, 13180), (5080, 12600)], sea=[(2850, 12350), (2350, 13400), (2500, 14900)], east=[(7240, 12110), (8300, 12150), (10600, 11900)], desert=[*WEST, (-4600, 1250), (-7000, 1800), (-10200, 1700)], wood=[*EAST, (4300, 600), (6500, 200), (9900, 700)], marsh=[(2200, 8600), (1200, 9300), (-900, 9400), (-4500, 10300), (-9300, 10400)], ring=NORTH),
        round=[*[(x, z, 'peaks') for x, z in ((-6500, -19500), (0, -20000), (6500, -19300))], (-11500, -10500, 'ridge'), (12000, -11000, 'ridge'), (-11500, -5500, 'ridge'), (12800, -5500, 'wood'), (12900, 1300, 'wood'), (-12800, 1800, 'desert'), (-12500, 6200, 'desert'), (-12000, 11200, 'marsh'), (13000, 7300, 'downs'), (12700, 12200, 'downs'), (6300, 18000, 'sea'), (0, 18300, 'sea'), (-6500, 17500, 'sea')],
        seat=(5200., 850., 9600.),          # Ringstead itself stands here
        north=(-2900., 2404., -16430., 0.),          # where its north road goes into the Tor, and which way
        peaks=[(600, -22200, 6700, 4800), (-5200, -20800, 4500, 3900), (6300, -21000, 4900, 3900), (-10500, -17000, 3300, 3400), (11200, -16800, 3100, 3000)],
        marks=dict(town=(5200, 9600, 0), tree=(13000, -200), light=(3700, 18400), belfry=(-11400, 11200), arch=(-13300, 2700, 90))))
L = LANDS[PART or 'wheel']
KINDS = ('downs', 'ridge', 'peaks', 'wood', 'desert', 'marsh', 'sea', 'town')
def w_(P, w=46.): return curve([(*p[:2], w) for p in P], 90)
def loop(P, step=160): P = np.array(P, float); n = len(P); return curve(np.concatenate([P[-2:], P, P[:3]]), step)
_e = loop(L['edge']); _k = np.hypot(*(_e - np.array(L['edge'][0])).T); EDGE = _e[np.argsort(_k)[:2].min():]; _c = np.hypot(*(EDGE[20:] - EDGE[0]).T).argmin() + 20; EDGE = EDGE[:_c]
SEAT = np.array(L['seat']) if 'seat' in L else None
if SEAT is not None: import seat
import north; NORTH_ = north.Way(*L['north']) if 'north' in L else None
ROADS = [w_(GATE)] + [w_(p) for p in L['roads'].values()] + (seat.ways(SEAT) if SEAT is not None else [])
STREAM = curve(L['river'], 90); SPRING = curve(L['spring'], 90) if 'spring' in L else None
STEPS = 'spring' in L
def inside(x, z):
    o = np.zeros(np.shape(x), bool)
    for (ax, az), (bx, bz) in zip(EDGE, np.roll(EDGE, -1, 0)):
        if az != bz: o ^= ((az > z) != (bz > z)) & (x < (bx - ax) * (z - az) / (bz - az) + ax)
    return o
# ---------------------------------------------------------------- what's slow and smooth is worked out once, on a net 100 wide
FAR, CELL = 27000., 100.
_g = np.arange(-FAR, FAR + 1, CELL)
def _slow():
    X, Z = np.meshgrid(_g, _g); P = np.stack([X, 0 * X, Z], -1); line = np.concatenate([EDGE, EDGE[:1]]); line = np.concatenate([line, 0 * line[:, :1]], 1); d = along(X, Z, [line]) * np.where(inside(X, Z), 1, -1) + 230 * noise(P, 1500, 2, 201)
    dx, dz = X + 700 * noise(P, 2600, 2, 202), Z + 700 * noise(P, 2600, 2, 203); S = L['round']; q = np.stack([-((dx - x) ** 2 + (dz - z) ** 2) / 5.2e6 for x, z, _ in S]); q = np.exp(q - q.max(0)); W = np.zeros((len(KINDS),) + X.shape); [W.__setitem__(KINDS.index(k), W[KINDS.index(k)] + q[i]) for i, (_, _, k) in enumerate(S)]; W = W ** 1.6; return np.concatenate([d[None], W / W.sum(0)]).astype(np.float32)
SLOW = _slow()
def slow(x, z, i):
    """i: 0 how far inside the field's edge, else 1 + the kind of country"""
    from scipy.ndimage import map_coordinates
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); return map_coordinates(SLOW[i], [(np.atleast_1d(z) + FAR) / CELL, (np.atleast_1d(x) + FAR) / CELL], order=1, mode='nearest').reshape(x.shape)
def edge_d(x, z): return slow(x, z, 0)
def kind(x, z, k): return slow(x, z, 1 + KINDS.index(k))
def road_d(x, z): return along(x, z, ROADS)
def cliffs(x):
    """where the two steps are, by how far east"""
    P = np.stack([np.asarray(x, float), 0 * np.asarray(x, float), 0 * np.asarray(x, float)], -1); return -7000 + 520 * noise(P, 3200, 3, 204), 6750 + 420 * noise(P, 2900, 3, 205)
def shelf(x, z, way):
    """how much higher the ground is for the steps; gentle where a road goes up them"""
    if not STEPS: return 0. * x
    a, b = cliffs(x); w = 85 + 760 * sm(620, 90, way) * (np.abs(x + 900) > 900); return SHELF * (sm(w, -w, z - a) - sm(-w, w, z - b))
def level(x, z):
    """how high the river stands"""
    return RIVER + (SHELF * (z < cliffs(x)[0]) if STEPS else 0)
SPRING_Y = UP - SHELF - 45
def mix_(P, e):
    """how much each kind of country rises beyond the field's edge. e: how far beyond"""
    n1, n2 = noise(P, 1400, 3, 210), noise(P, 480, 2, 211); r1 = 1 - np.abs(noise(P, 3600, 5, 212)).clip(0, 1); r2 = 1 - np.abs(noise(P, 1300, 3, 213)).clip(0, 1); m = noise(P, 2300, 3, 214); x, z = P[..., 0], P[..., 2]
    big = 0.
    for px, pz, h, r in L['peaks']: q = np.hypot(x - px, z - pz) / r * (1 + .16 * n1) - .14 * (r2 - .5); big = np.maximum(big, h * np.clip(1 - q, 0, 1) ** 1.35)
    px, pz = L['peaks'][0][:2]; big = np.minimum(big, 5650 + 900 * (r2 - .5) + 700 * sm(-200, 700, x - px) - 1200 * sm(520, 0, np.hypot(x - px, z - pz)))          # the highest has lost its head, and smokes
    t = L['marks']['town']; hill = 0 if SEAT is not None else 420 * sm(2300, 1250, np.hypot(x - t[0], z - t[1]))
    return dict(downs=sm(0, 950, e) * (560 + 210 * n1) + 60 * n2 * sm(0, 500, e), ridge=sm(-250, 1700, e) * (1250 + 420 * n1 + 520 * (r2 - .5)), peaks=sm(-300, 900, e) * (330 + 120 * n1) + sm(300, 4200, e) * 2300 * r1 ** 2 + big * sm(0, 1300, e) + 170 * (r2 - .5) * sm(200, 1500, e), wood=sm(0, 800, e) * (210 + 90 * n1) + 280 * sm(900, 4000, e),
        desert=sm(60, 330, e + 90 * n2) * 210 + sm(700, 1900, e) * (620 * sm(.12, .22, m) + 520 * sm(.50, .58, m) + 40 * n2), marsh=-55 * sm(-1700, 0, e) + 26 * n2 + 420 * sm(3300, 5200, e), sea=-(UP - L['sea'] + 480 - (SHELF if STEPS else 0)) * sm(-650, 700, e + 200 * n2), town=60 * sm(0, 1500, e) + hill)
def ground(x, z, cut=True):
    """how high it is there. cut: with what's cut out of the hill for the tunnel"""
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); shp = x.shape; x, z = x.ravel(), z.ravel(); P = np.stack([x, 0 * x, z], -1); r = np.hypot(x, z); d = rim_d(x, z); way = road_d(x, z); e = -edge_d(x, z)
    y = pit._open(x, z) + 70 * sm(520, 60, np.hypot(x - RING[0], z - RING[1])); out = sm(4600, 6200, r); roll = 190 * noise(P, 3600, 2, 220) + 90 * noise(P, 1250, 2, 221) if not STEPS else 120 * noise(P, 3000, 2, 220) + 50 * noise(P, 1100, 2, 221); y = y + out * roll * sm(-1500, 900, -e) + shelf(x, z, way)
    M = mix_(P, e); gap = .10 + .90 * np.maximum(sm(90, 760, way), sm(1500, 3200, e)); y = y + out * sum(kind(x, z, k) * v * np.where(v > 0, gap if k != 'town' else 1, 1) for k, v in M.items()); y = y - 9 * sm(20, -30, way)
    for a, b, q, s, h in ((*EXIT, 160, 340, UP), (DOCK[0], DOCK[2] + 80, 150, 320, UP)): y = y + (h - y) * sm(s, q, np.hypot(x - a, z - b))
    y = np.maximum(y, L['sea'] + 60 + 25 * noise(P, 700, 2, 222) - 400 * sm(900, 0, -e))          # no pools where nobody wants them
    def bed(y, line, lv, wide=330):
        q = along(x, z, [line]) + 14 * noise(P, 120, 2, 26); y = np.where(q < wide, np.minimum(y, lv + 3 + np.maximum(y - lv - 3, 0) * sm(0, wide, q)), y); y = np.where((q >= 0) & (q < wide), np.maximum(y, lv + 3), y); return np.where(q < 0, lv + 1 - (46 - 38 * sm(440, 330, d)) * sm(0, -45, q), y)
    y = bed(y, STREAM, level(x, z)); y = bed(y, SPRING, SPRING_Y) if STEPS else y; y = y if SEAT is None else seat.land_(x, z, y, SEAT)
    if NORTH_ is not None: y = NORTH_.hill(x, z, y); y = NORTH_.cut(x, z, y) if cut else y
    return y.reshape(shp)
