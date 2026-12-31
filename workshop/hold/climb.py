"""The road up to the Hold, in grey: H7 in BACKLOG.md. Three places, one after another, some three and a half minutes for whoever doesn't stop:

    mile    the green mile: a wooded valley with a brook, side ways, and people of stone by the road
    shelf   a road cut in a cliff, back and forth. Whoever falls off lands on the leg below. A hoist at its end is the short cut, once one has been up
    snow    the last of it, over the snow to where the Grin comes into view

python workshop/make.py hold mile (or shelf, snow). Every road is a list of points at the top of its place, to be bent as one likes."""
from build import *
from where import SHOP
from land import noise
import winding as W
import sketch
from tunnel import Mouth
sm = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((np.asarray(x, float) - a) / (b - a), 0, 1))
V = lambda *p: np.array(p, float)
def turned(x, y, z, facing, k=1.):
    """standing there and looking that way: a frame with x to the right, z ahead"""
    a = np.radians(facing); X, Z = V(np.cos(a), 0, np.sin(a)), V(np.sin(a), 0, -np.cos(a)); o = V(x, y, z); return lambda u, v, w: o + (X * u + V(0, v, 0) + Z * w) * k
class Way:
    """a road: points (x, z, height, half the width of the ground beside it that one can walk on)"""
    def __init__(s, P, step=40.):
        P = np.array(P, float); t = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P[:, :2], axis=0), axis=1))]); from scipy.interpolate import PchipInterpolator; f = PchipInterpolator(t, P); n = int(t[-1] / step) + 1; s.P = f(np.linspace(0, t[-1], n)); s.t = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(s.P[:, :2], axis=0), axis=1))]); s.long = s.t[-1]
    def at(s, k):
        """so far along it, 0 to 1: x, z, height, and which way it goes"""
        i = min(int(k * (len(s.P) - 1)), len(s.P) - 2); d = s.P[i + 1] - s.P[i]; return (*s.P[i][:3], float(np.degrees(np.arctan2(d[0], -d[1])) % 360))
    def beside(s, k, off):
        """a place next to it: to the right if off is above 0"""
        x, z, y, d = s.at(k); a = np.radians(d + 90); return x + np.sin(a) * off, z - np.cos(a) * off, d
class Vale:
    """ground one walks on along some ways, and steep banks where it ends"""
    def __init__(s, ways, bank=420., seed=3, rough=14.): s.ways, s.bank, s.seed, s.rough = ways, bank, seed, rough; s.all = np.concatenate([w.P for w in ways]); s.cut = []
    def off(s, x, z):
        """how far beyond the ground's edge (below 0: inside), how far from the first way's middle, and how high the ways lie round there"""
        x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); q = np.stack([x.ravel(), z.ravel()], 1); d, c, y = [], [], []
        for p in np.array_split(q, max(1, len(q) // 4000 + 1)):
            r = np.linalg.norm(p[:, None] - s.all[None, :, :2], axis=2); d.append((r - s.all[:, 3]).min(1)); n = len(s.ways[0].P); c.append(r[:, :n].min(1)); w = 1 / (r + 12) ** 5; y.append((w * s.all[:, 2]).sum(1) / w.sum(1))
        return [np.concatenate(a).reshape(x.shape) for a in (d, c, y)]
    def h(s, x, z, more=False, bank=True):
        """how high it is. bank=False: as if the valley's ground went on under its sides"""
        d, c, y = s.off(x, z); P = np.stack([np.asarray(x, float) + 0 * d, 0 * d, np.asarray(z, float) + 0 * d], -1); n = noise(P, 700, 3, s.seed); o = sm(70, 240, c); y = y + o * s.rough * (noise(P, 260, 2, s.seed + 1) + .8 * n) + bank * (sm(0, 120, d) * s.bank * (.75 + .5 * n) + .32 * np.maximum(d - 60, 0)) + 60 * sm(100, 500, d) * noise(P, 330, 3, s.seed + 2)
        for f in s.cut: y = f(np.asarray(x, float), np.asarray(z, float), y)
        return (y, d) if more else y
    def ground(s, g, mat, bank, cell=74., wide=760., solid='dirt'):
        lo, hi = s.all[:, :2].min(0) - wide, s.all[:, :2].max(0) + wide; X, Z = np.arange(lo[0], hi[0], cell), np.arange(lo[1], hi[1], cell); x, z = np.meshgrid(X, Z); y, d = s.h(x, z, True); P = np.stack([x, y, z], -1)
        for i in range(len(Z) - 1):
            for j in range(len(X) - 1):
                e = d[i:i + 2, j:j + 2]
                if e.min() > wide * .8: continue
                w = e.max() > 46; g.quad(P[i, j], P[i, j + 1], P[i + 1, j + 1], P[i + 1, j], (0, 1, 0), bank if w else mat, 'wall_nograb' if w else solid)
    def road(s, g, w, mat='floor', half=52., lift=5.):
        for p, q in zip(range(len(w.P) - 1), range(1, len(w.P))):
            e = []
            for i in (p, q): t = w.P[min(i + 1, len(w.P) - 1), :2] - w.P[max(i - 1, 0), :2]; t /= np.linalg.norm(t); x, z = w.P[i, :2]; e.append([V(x - k * t[1] * half, 0, z + k * t[0] * half) for k in (-1, 1)])
            Q = [e[0][0], e[0][1], e[1][1], e[1][0]]
            for v in Q: v[1] = float(s.h(v[0], v[2])) + lift
            g.quad(*Q, (0, 1, 0), mat, None)
def tree(g, x, y, z, k=1., fir=True, solid=True):
    f = lambda a, b, c: V(x + a * k, y + b * k, z + c * k); g.drum(f, (0, -20, 0), 17, 13, 170 if fir else 150, 'wood', 'wall_nograb' if solid else None, n=6, cap=False)
    for y0, r, h in ((90, 104, 170), (190, 78, 150), (290, 50, 130)) if fir else ((130, 120, 130), (220, 96, 100)): g.drum(f, (0, y0, 0), r, 6 if fir else r * .5, h, 'leaf', None, n=7)
def rock(g, x, y, z, r, seed=1, solid='wall_nograb'): a = np.random.default_rng(seed); g.drum(lambda u, v, w: V(x + u, y + v, z + w), (0, -r * .3, 0), r, r * a.uniform(.45, .75), r * a.uniform(.8, 1.3), 'rock', solid, n=int(a.integers(5, 8)))
def fence(g, P, h=52.):
    for p, q in zip(P, P[1:]): p, q = V(*p), V(*q); g.quad(p + [0, h - 12, 0], q + [0, h - 12, 0], q + [0, h, 0], p + [0, h, 0], (0, 0, 1), 'iron'); g.quad(p + [0, h - 12, 0], q + [0, h - 12, 0], q + [0, h, 0], p + [0, h, 0], (0, 0, -1), 'iron')
    for p in P: g.box(lambda x, y, z, p=V(*p): p + [x, y, z], (-6, -14, -6), (6, h + 8, 6), 'iron', 'wall_nograb')
def pole(g, x, y, z, fire=True):
    """what shows the way at night"""
    f = lambda a, b, c: V(x + a, y + b, z + c); g.box(f, (-9, -20, -9), (9, 190, 9), 'wood', 'wall_nograb'); g.drum(f, (0, 186, 0), 14, 26, 24, 'iron', None, n=7); fire and g.fires.append((f(0, 204, 0), 62, 44))
def bridge(v, x, z, d, half):
    """a frame for one, that climbs as the road does from its one end to the other"""
    a = np.radians(d); e = [float(v.h(x + np.sin(a) * w, z - np.cos(a) * w)) for w in (-half, half)]; f = turned(x, sum(e) / 2, z, d); k = (e[1] - e[0]) / 2 / half; return lambda u, y, w: f(u, y + w * k, w)
def start(): g = W.Grey(); g.fires, g.bodies = [], []; return g
def statue(g, who, x, y, z, facing, k): g.bodies.append((who, V(x, y, z), k, facing)); r = 46 * k; g.box(lambda a, b, c: V(x + a, y + b, z + c), (-r, 0, -r), (r, 60 * k, r), 'black', 'wall_nograb'); q = g.q[-6:]; g.q[-6:] = [(*p[:5], False, p[6]) for p in q]
# ---------------------------------------------------------------- the green mile
MILE = Way([(0, 4300, 0, 250), (-420, 3600, 20, 230), (-160, 2950, 60, 260), (640, 2620, 130, 280), (1280, 2150, 210, 250), (1240, 1500, 290, 330), (460, 1180, 350, 230), (-560, 1120, 420, 230), (-1360, 700, 500, 260), (-1420, -20, 590, 300), (-760, -480, 670, 230), (160, -560, 760, 220), (900, -900, 860, 260), (1020, -1560, 960, 230), (520, -2140, 1060, 210), (420, -2700, 1120, 200)])
GROTTO = Way([(1240, 1500, 290, 170), (1720, 1220, 330, 120), (2050, 860, 350, 130), (2080, 520, 352, 230)])          # off to the right, behind trees: a hollow under rock
CAIRN = Way([(-1420, -20, 590, 200), (-1900, -420, 640, 120), (-2150, -900, 690, 300)])          # to the left: where Old Cairn sits
BROOK = np.array([(-2300, -1100), (-2000, -260), (-1700, 420), (-900, 760), (-260, 900), (140, 1340), (820, 1480), (980, 1960), (420, 2300), (-460, 2560), (-700, 3200), (-1200, 3700)], float)
def ends_(way, on=130., wide=200.):
    """a tunnel at each end of a road, and the road as far as that"""
    M = [(lambda x, z, y, d: Mouth(x + e * on * np.sin(np.radians(d)), y + 2, z - e * on * np.cos(np.radians(d)), d if e > 0 else d + 180))(*way.at(k)) for k, e in ((0., -1), (1., 1))]; return M, [Way([(*way.P[i, :3], wide), (m.o[0], m.o[2], m.o[1] - 2, wide)]) for i, m in zip((0, -1), M)]
MILE_ENDS, MILE_ON = ends_(MILE)
HOLLOW = Mouth(2085, 354, 345, 0, w=46., h=92., long=170., slope=(30., 70.))          # the hole under the rock
def brook_():
    from scipy.ndimage import gaussian_filter1d; w = Way([(*p, 0, 0) for p in BROOK]); v = Vale([MILE, GROTTO, CAIRN, *MILE_ON], 400., 5, 16.); P = w.P[:, :2].copy(); k = sm(.02, .06, np.linspace(0, 1, len(P))) * sm(.985, .93, np.linspace(0, 1, len(P)))
    for _ in range(6):          # down beside the road, not up on the valley's side; its last bit leaves through a cleft
        d = v.off(P[:, 0], P[:, 1])[0]; q = MILE.P[np.linalg.norm(P[:, None] - MILE.P[None, :, :2], axis=2).argmin(1), :2] - P; P += q / np.maximum(np.linalg.norm(q, axis=1), 1)[:, None] * gaussian_filter1d(np.maximum(d + 74, 0) * k, 3)[:, None]
    P = gaussian_filter1d(P, 2.5, axis=0, mode='nearest'); r = np.linalg.norm(P[:, None] - MILE.P[None, :, :2], axis=2); r[P[:, 1] < 900] = 1e9; i, j = np.unravel_index(r.argmin(), r.shape); X = MILE.P[j, :2]          # where the bridge is it runs square to the road
    t, b = MILE.P[j + 1, :2] - MILE.P[j - 1, :2], P[i + 2] - P[i - 2]; n = np.array([-t[1], t[0]]); n *= np.sign(n @ b); f = np.arctan2(b[0] * n[1] - b[1] * n[0], b @ n) * sm(460, 170, np.linalg.norm(P - X, axis=1)); q = P - X; P = gaussian_filter1d(X + np.stack([q[:, 0] * np.cos(f) - q[:, 1] * np.sin(f), q[:, 0] * np.sin(f) + q[:, 1] * np.cos(f)], 1), 1.2, axis=0, mode='nearest'); w.P = np.column_stack([P, w.P[:, 2:]]); return w
def _brook():
    """where its water lies: as low as the ground beside it, and never uphill"""
    from scipy.ndimage import gaussian_filter1d; v = Vale([MILE, GROTTO, CAIRN, *MILE_ON], 400., 5, 16.); P = brook_().P[:, :2]; return P, np.minimum.accumulate(gaussian_filter1d(np.minimum.accumulate(v.h(P[:, 0], P[:, 1])), 1.5)) - 17
BROOK_AT = _brook()
def brook_off(x, z):
    """how far from the brook's middle, and how high its water is there"""
    global _BT
    if '_BT' not in globals(): from scipy.spatial import cKDTree; t = np.arange(0, len(BROOK_AT[0]) - 1, .2); i = np.arange(len(BROOK_AT[0])); _BT = cKDTree(np.stack([np.interp(t, i, BROOK_AT[0][:, k]) for k in (0, 1)], 1)), np.interp(t, i, BROOK_AT[1])
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); d, i = _BT[0].query(np.stack([x.ravel(), z.ravel()], 1)); return d.reshape(x.shape), _BT[1][i].reshape(x.shape)
def mile_():
    v = Vale([MILE, GROTTO, CAIRN, *MILE_ON], 400., 5, 16.)
    def bed(x, z, y): d, w = brook_off(x, z); return y + (np.minimum(w - 27, y) - y) * sm(112, 40, d)
    v.cut.append(bed); M = [*MILE_ENDS, HOLLOW]; v.cut += [m.mound for m in M]; v.plain = list(v.cut); v.cut += [m.slot for m in M]; return v
def mile_near(x, z):
    """where the ground's points have to lie closer"""
    k = brook_off(x, z)[0] < 150
    for m in (*MILE_ENDS, HOLLOW): a, q = m.way(x, z); k = k | (a > -120) & (a < m.long + 170) & (np.abs(q) < m.w + 130)
    return k
def mile_poles(h):
    P = [(*MILE.beside(k, 92 * (-1) ** int(k * 20))[:2], MILE.at(k)[3]) for k in np.linspace(.06, .96, 9)]; return [(x, float(h(x, z)), z, d) for x, z, d in P if brook_off(np.array([x]), np.array([z]))[0][0] > 110]
def mile(grey=True):
    """grey: all of it, plainly. Otherwise only the ground, and where the rest belongs: greenmile.py brings that"""
    if not grey: s = mile_grey(False); g = start(); g.land = Valley(mile_(), mile_near); g.land.grey(g, 'dirt'); [setattr(g, k, getattr(s, k)) for k in ('bodies', 'crossings', 'over', 'toll', 'log')]; return g
    return mile_grey()
def mile_grey(trees=True):
    g = start(); g.over = []; v = mile_(); v.ground(g, 'grass', 'rock', 66.); v.road(g, MILE, half=46.); r = np.random.default_rng(8); b = brook_()
    near = lambda x, z: np.linalg.norm(b.P[:, :2] - [x, z], axis=1).min()
    for p, q in zip(b.P, b.P[1:]):          # the brook, too shallow to swim in
        d, _, _ = v.off(V(p[0], q[0]), V(p[1], q[1]))
        if d.max() > 330: continue
        t = (q - p)[:2] / np.linalg.norm((q - p)[:2]); n = V(-t[1], 0, t[0]) * 74; o = [V(e[0], float(v.h(e[0], e[1])) + 17, e[1]) for e in (p, q)]; g.quad(o[0] - n, o[0] + n, o[1] + n, o[1] - n, (0, 1, 0), 'water', None)
    # where the road crosses it: a bridge of slabs, and further up stones to step on
    cross = [i for i in range(1, len(MILE.P)) if near(*MILE.P[i, :2]) < 30]; runs = []; [runs.append([i]) if not runs or i - runs[-1][-1] > 6 else runs[-1].append(i) for i in cross]; g.crossings = []
    for n_, run in enumerate(runs):
        i = run[len(run) // 2]; x, z, y, d = MILE.at(i / (len(MILE.P) - 1)); f = turned(x, y, z, d); g.crossings.append((x, z)); g.over.append(('stones' if n_ % 2 else 'bridge', f if n_ % 2 else bridge(v, x, z, d, 124), x, z))
        if n_ % 2 == 0: f = bridge(v, x, z, d, 124); g.box(f, (-66, -14, -124), (66, 8, 124), 'step', 'stone'); [g.box(f, (e * 66 - 11, -14, -124), (e * 66 + 11, 44, 124), 'house') for e in (-1, 1)]; [g.box(f, (-60, -70, e * 84 - 14), (60, -14, e * 84 + 14), 'house') for e in (-1, 1)]
        else: [g.drum(f, (12 * (-1) ** k, -54, c), 40, 36, 56, 'step', 'stone', n=7) for k, c in enumerate((-92, 0, 92))]
    # the way in: two stones and one across, and the first two of the stone people beside it
    x, z, y, d = MILE.at(.035); f = turned(x, y, z, d); [g.box(f, (s * 150 - 38, -30, -36), (s * 150 + 38, 330, 36), 'house', taper=8) for s in (-1, 1)]; g.box(f, (-230, 330, -46), (230, 392, 46), 'house')
    for k, off, who, s, t in ((.075, 175, 'gateplate', 1.5, 200), (.115, 180, 'hobnail', 1.9, 215), (.30, 215, 'haul', 1.9, 250), (.56, -180, 'gateplate', 1.45, 100), (.80, 170, 'hobnail', 1.7, 260), (.965, 165, 'gateplate', 1.8, 215), (.965, -165, 'gateplate', 1.8, 145)): x, z, d = MILE.beside(k, off); statue(g, who, x, float(v.h(x, z)) - 14, z, (d + t) % 360, s)
    # Old Cairn, and the tree that grew out of him
    x, z = -2170, -1000; y = float(v.h(x, z)); statue(g, 'dunt', x, y - 60, z, 140, 3.4); tree(g, x - 30, y + 330, z - 40, 1.5, False, False)
    # the hollow at the end of the right-hand way: rocks round a hole
    x, z = 2085, 395; y = float(v.h(x, z)); f = turned(x, y, z, 180); W.door(g, f, 0, -4, 60, 70, 88); g.box(f, (-150, -30, -110), (150, 210, 56), 'rock', 'wall_nograb', taper=30); [rock(g, x + a, y - 10, z + c, q, i) for i, (a, c, q) in enumerate(((-170, 60, 80), (165, 90, 66), (-120, 190, 40)))]
    # a toll house where the brook's stones are, and what fell across the road above it
    x, z, d = MILE.beside(.655, 150); f = turned(x, float(v.h(x, z)) - 8, z, d - 90); g.box(f, (-74, 0, -60), (74, 128, 60), 'house', taper=6); g.box(f, (-92, 128, -78), (92, 150, 78), 'step'); W.door(g, lambda a, b_, c: f(-a, b_, c), 0, 0, 60, 58, 92); g.toll = (x, z, d)
    x, z, y, d = MILE.at(.735); f = turned(x, y, z, d + 72); g.log = (f, x, z); g.drum(f, (-330, 52, 0), 46, 40, 660, 'wood', 'stone', n=9, axis='x')          # a trunk: one climbs over it
    if not trees: return g
    for i in range(420):          # the wood
        k = r.random(); x, z, _ = MILE.beside(k, r.choice([-1, 1]) * r.uniform(120, 640)); d, c, _ = v.off(x, z)
        if c < 108 or near(x, z) < 96 or min(np.hypot(x - a, z - q) for a, q in g.crossings) < 200 or np.hypot(x - 2085, z - 520) < 200 or np.hypot(x + 2150, z + 900) < 330 or np.hypot(x - g.toll[0], z - g.toll[1]) < 210 or any(np.hypot(x - p[0], z - p[2]) < 150 for _, p, *_ in g.bodies) or any(np.hypot(x - a, z - q) < 105 for a, q in getattr(g, 'trees', [])): continue
        if min(np.linalg.norm(w.P[:, :2] - [x, z], axis=1).min() for w in (GROTTO, CAIRN)) < 70: continue
        g.trees = getattr(g, 'trees', []) + [(x, z)]; tree(g, x, float(v.h(x, z)), z, r.uniform(.85, 1.5), k > .55 or r.random() < .3, d < 60)
    for k in np.linspace(.06, .96, 9): x, z, _ = MILE.beside(k, 92 * (-1) ** int(k * 20)); near(x, z) > 80 and pole(g, x, float(v.h(x, z)), z)
    x, z, y, d = MILE.at(1.); f = turned(x, y, z, d); g.box(f, (-900, -60, 40), (900, 900, 60), 'black', 'wall_nograb'); q = g.q[-6:]; g.q[-6:] = [(*p[:5], False, p[6]) for p in q]; W.door(g, lambda a, b_, c: f(-a, b_, -c), 0, -10, 30, 230, 250)
    x, z, y, d = MILE.at(0.); f = turned(x, y, z, d); g.box(f, (-900, -60, -60), (900, 900, -40), 'black', 'wall_nograb'); q = g.q[-6:]; g.q[-6:] = [(*p[:5], False, p[6]) for p in q]
    return g
# ---------------------------------------------------------------- the shelf
DEEP = -1500.                                    # how far below the first leg the wood lies that one looks down on
LEGS, RISE, HALF, BACK, WIDE = 4, 430., 1450., 320., 210.          # how many times it goes across, how much it climbs each time, half as far as it goes, how far each leg lies behind the last, how wide it is
END = 420.                                       # the landings at both ends
GAPS = {2: [(-250., 90.)], 3: [(-620., -330.), (560., 800.)], 4: [(-200., 170.)]}          # leg: from x to x, where the shelf fell off
LIFT = V(-HALF - 200, 0, 82)                     # the hoist: in front of the cliff, off the first landing's edge
def tall(k, x): t = np.clip((np.asarray(x, float) + HALF) / (2 * HALF), 0, 1); return RISE * (k - 1 + (t if k % 2 else 1 - t))
def inner(k, x): return -BACK * (k - 1) - WIDE + 26 * noise(np.stack(np.broadcast_arrays(np.asarray(x, float), 0., k * 900.), -1), 300, 2, k)
def outer(k, x): return -BACK * (k - 1) + 22 * noise(np.stack(np.broadcast_arrays(np.asarray(x, float), 50., k * 900.), -1), 240, 2, k + 7) * sm(HALF, HALF - 300, np.abs(x))
def hung():
    """the planks they hung where the shelf fell off: from x to x, how high, how far back, and how long"""
    P = []
    for k, G in GAPS.items():
        for a, b in G:
            ya, yb = float(tall(k, a)), float(tall(k, b)); L = b - a; n = 1 if L < 320 else 2; free = 62.; w = (L - free * (n + 1)) / n
            for i in range(n): x0 = a + free + i * (w + free); P.append((x0, x0 + w, ya + (yb - ya) * (x0 + w / 2 - a) / L - 6, -BACK * (k - 1) - WIDE * .52, w))
    return P
PLANKS = hung()
def hoisting(g):
    """two posts before the cliff, and a jetty out to it from the last landing, on props that stand on the one between"""
    f0 = lambda x, y, z: V(x, y, z); top, mid, x, z0 = RISE * LEGS, RISE * 2, LIFT[0], -BACK * (LEGS - 1); [g.box(f0, (x - 9 + s * 86, -500, LIFT[2] - 9), (x + 9 + s * 86, top + 300, LIFT[2] + 9), 'wood', 'wall_nograb') for s in (-1, 1)]; [g.box(f0, (x - 104, y, LIFT[2] - 14), (x + 104, y + 24, LIFT[2] + 14), 'wood', None) for y in (top + 276, top + 190)]
    g.box(f0, (x - 66, top - 14, z0 - 10), (x + 66, top + 1, 6), 'planks', 'wood', top='planks')
    for s in (-1, 1): g.box(f0, (x - 6 + s * 56, top - 40, z0 - 10), (x + 6 + s * 56, top - 14, 6), 'wood', None); [(g.box(f0, (x - 8 + s * 56, mid - 20, z - 8), (x + 8 + s * 56, top - 40, z + 8), 'wood', 'wall_nograb')) for z in (z0 + 150, z0 + 380, z0 + 610)]
    for z in (z0 + 150, z0 + 380, z0 + 610): [g.box(f0, (x - 60, y, z - 6), (x + 60, y + 14, z + 6), 'wood', None) for y in (mid + 260, mid + 560)]
def shelf(grey=True):
    """grey: all of it, plainly. Otherwise only what hangs there and the hoist: cliffroad.py brings the rock, and what one bumps into with it"""
    if not grey:
        g = start(); f = lambda x, y, z: V(x, y, z); [g.box(f, (a, y - 12, z - 62), (b, y, z + 62), 'planks', 'wood', top='planks') for a, b, y, z, _w in PLANKS]; hoisting(g); return void(g)
    g = start(); X = np.unique(np.concatenate([np.linspace(-HALF - END, HALF + END, 66), *[np.array(q) for G in GAPS.values() for q in G]])); f0 = lambda x, y, z: V(x, y, z); inside = lambda k, x: any(a < x < b for a, b in GAPS.get(k, []))
    still = np.array([-HALF - END, HALF + END, *[q for G in GAPS.values() for q in np.ravel(G)]]); bulge = lambda x, y, z: V(x, y, z + 34 * noise(V(x, y, z)[None], (260, 200, 260), 3, 11)[0] * float(sm(0, 120, np.abs(still - x).min())))          # flat where a piece ends, so nothing gapes
    def cliff(x0, x1, lo, hi, mat='rock'):
        """from one edge up to another; lo, hi: x -> (y, z)"""
        a, b, c, d = lo(x0), lo(x1), hi(x1), hi(x0); n = 4
        if max(d[0] - a[0], c[0] - b[0]) < 46: g.quad(V(x0, *a), V(x1, *b), V(x1, *c), V(x0, *d), (0, 1, 0), 'floor', 'stone'); return          # a landing: both legs lie level here
        p = lambda x, l, h, t: (bulge if 0 < t < 1 else V)(x, l[0] + (h[0] - l[0]) * t, l[1] + (h[1] - l[1]) * t)
        for i in range(n): s, t = i / n, (i + 1) / n; g.quad(p(x0, a, d, s), p(x1, b, c, s), p(x1, b, c, t), p(x0, a, d, t), (0, .1, 1), mat, 'wall_nograb')
    e = lambda F, k: lambda x: (float(tall(k, x)), float(F(k, x)))
    for x0, x1 in zip(X, X[1:]):
        m = (x0 + x1) / 2
        cliff(x0, x1, lambda x: (DEEP - 300, 560.), lambda x: (float(tall(1, x)), float(outer(1, x))))          # what the first leg stands on
        for k in range(1, LEGS + 1):
            hole = inside(k, m); O, I = e(outer, k), e(inner, k)
            if hole:          # it fell off, down to the leg below: a bay in the rock beside that one, so whoever falls can walk on
                B = lambda x: (float(tall(k - 1, x)), float(inner(k - 1, x))); C = lambda x: (B(x)[0], I(x)[1]); g.quad(V(x0, *B(x0)), V(x1, *B(x1)), V(x1, *C(x1)), V(x0, *C(x0)), (0, 1, 0), 'floor', 'stone'); cliff(x0, x1, C, I)
            else: g.quad(V(x0, *O(x0)), V(x1, *O(x1)), V(x1, *I(x1)), V(x0, *I(x0)), (0, 1, 0), 'floor', 'stone')
            if k < LEGS: inside(k + 1, m) or cliff(x0, x1, I, e(outer, k + 1))
            else: cliff(x0, x1, I, lambda x: (I(x)[0] + 900, I(x)[1] - 160))
    for k, G in GAPS.items():          # the ends of what's left, and the planks they hung there
        for a, b in G:
            for x, o in ((a, 1), (b, -1)): y, zi, zo, w = float(tall(k, x)), float(inner(k, x)), float(outer(k, x)), float(tall(k - 1, x)); g.quad(V(x, y, zo), V(x, y, zi), V(x, w, zi), V(x, w, float(inner(k - 1, x))), (o, 0, 0), 'rock', 'wall_nograb')
    for x0, x1, y, z, w in PLANKS:
        g.box(f0, (x0, y - 12, z - 62), (x1, y, z + 62), 'planks', 'wood', top='planks')
        for u in (x0 + 8, x1 - 8): g.quad(V(u - 3, y, z - 58), V(u + 3, y, z - 58), V(u + 3, y + 420, z - WIDE * .5), V(u - 3, y + 420, z - WIDE * .5), (0, 0, 1), 'iron')
    for s in (-1, 1):          # what ends the landings to the side
        for k in range(0, LEGS + 1):
            x = s * (HALF + END); lo = tall(max(k, 1), x) - (900 if k == 0 else 0); hi = tall(min(k + 1, LEGS), x) + 0; z0, z1 = -BACK * max(k - 1, 0) + (420 if k == 0 else 0), -BACK * k - WIDE
        P = [(0., 420.)] + [(float(tall(k, s * HALF)), z) for k in range(1, LEGS + 1) for z in (-BACK * (k - 1), -BACK * (k - 1) - WIDE)]
        for (y0, z0), (y1, z1) in zip(P[1:], P[2:]): x = s * (HALF + END); g.quad(V(x, min(y0, y1) - 50, z0), V(x, min(y0, y1) - 50, z1), V(x, max(y0, y1) + 420, z1), V(x, max(y0, y1) + 420, z0), (-s, 0, 0), 'rock', 'wall_nograb')
    hoisting(g)
    # what's worked here: mine doors with rails, cranes over the drop, heaps, and a watchman's cage
    small = lambda f, k: lambda x, y, z: f(x * k, y * k, z * k)
    def by(k, x): y = float(tall(k, x)); return lambda a, b, c: V(x + a, y + b, float(inner(k, x)) + c)
    g.doors = []
    for k, x in ((1, 520), (2, 860), (3, -1000), (3, 60), (4, 900)): f = by(k, x); W.door(g, f, 0, -4, 12, 84, 110); [g.box(f, (s * 24 - 4, 0, 8), (s * 24 + 4, 7, 120), 'iron', None) for s in (-1, 1)]; g.fires.append((f(78, 118, 20), 44, 30)); g.box(f, (72, 0, 8), (84, 116, 20), 'wood', 'wall_nograb'); g.doors.append((k, x))
    for k, x in ((1, -500), (3, 1150), (4, -900)): W.KINDS['crane'][1](g, small(by(k, x), .52), 0)
    for k, x in ((1, 1100), (2, -900), (4, 420)): f = by(k, x); g.drum(f, (0, -4, 44), 46, 12, 50, 'iron', 'wall_nograb', n=8)
    for s in (-1, 1): [pole(g, s * (HALF + END - 60), RISE * k, -BACK * k + (40 if k == 0 else 0)) for k in range(LEGS + 1) if (k % 2 == 1) == (s > 0)]
    # far below, in the haze: the wood one came through
    G = np.linspace(-11000, 11000, 34); far = lambda x, z: V(x, DEEP + 260 * noise(V(x, 0, z)[None], 2600, 3, 5)[0] + .10 * max(np.hypot(x, z) - 3000, 0), z)
    for a, b in zip(G, G[1:]):
        for c, d in zip(G, G[1:]): (a + b) ** 2 + (c + d) ** 2 < 4 * 10800 ** 2 and d > -3000 and g.quad(far(a, c), far(b, c), far(b, d), far(a, d), (0, 1, 0), 'far', None)
    return void(g)
def void(g):
    [g.quad(V(a, -420, b), V(a + 1500, -420, b), V(a + 1500, -420, b + 1500), V(a, -420, b + 1500), (0, 1, 0), 'far', 'void', draw=False) for a in np.arange(-6000, 6000, 1500) for b in (-3000, -1500, 0, 1500)]          # nobody falls all the way down there
    return g
# ---------------------------------------------------------------- the snow
SNOW = Way([(0, 3100, 0, 260), (-300, 2500, 60, 240), (-900, 1950, 170, 260), (-1500, 1300, 300, 230), (-1300, 560, 420, 300), (-500, 120, 480, 420), (420, -60, 520, 330), (1100, -520, 620, 220), (1120, -1200, 760, 210), (520, -1700, 880, 230), (0, -2300, 960, 250), (0, -2900, 1000, 260)])
HUT = Way([(-1300, 560, 420, 200), (-1900, 160, 470, 130), (-2150, -260, 480, 220)])
ENDS = [(lambda x, z, y, d: Mouth(x + e * 130 * np.sin(np.radians(d)), y + 2, z - e * 130 * np.cos(np.radians(d)), d if e > 0 else d + 180))(*SNOW.at(k)) for k, e in ((0., -1), (1., 1))]          # a tunnel at each end
SNOW_ON = [Way([(*SNOW.P[i, :3], 200), (m.o[0], m.o[2], m.o[1] - 2, 200)]) for i, m in zip((0, -1), ENDS)]          # and the road goes on as far as that
POND, POND_R = V(-130, 0, 60), 330.              # ice, with the road round it or straight across
RAVINE, CRACK, DEEP_ = .635, 480., 372.          # so far along the road: a crack across it, half as long as it is, how deep it is, and a bridge
CELL, SUB, PIECE = 74., 3, 8                     # how far apart the ground's points lie, how much closer round the crack, and how many make a piece
def crack():
    """a frame at the crack's bottom: s along the road, q across it, to the left; and how high the road is there"""
    x, z, y, d = SNOW.at(RAVINE); a = np.radians(d); t, n = V(np.sin(a), 0, -np.cos(a)), V(-np.cos(a), 0, -np.sin(a)); return V(x, 0, z), t, n, y, d
def bend(q): return -34 * np.sin(np.asarray(q, float) / 170)
def snow_():
    v = Vale([SNOW, HUT, *SNOW_ON], 360., 9, 20.); o, t, n, yo, _ = crack(); pond = float(v.h(POND[0], POND[2])) - 26; v.floor = yo - DEEP_
    def cut(X, Z, Y):
        r = np.hypot((X - POND[0]) / 1.25, Z - POND[2]); Y = Y + (pond - Y) * sm(POND_R + 60, POND_R - 10, r); s = (X - o[0]) * t[0] + (Z - o[2]) * t[2]; q = (X - o[0]) * n[0] + (Z - o[2]) * n[2]; low = v.floor + 9 * noise(np.stack([X, 0 * X, Z], -1), 120, 2, 77)
        return Y + (np.minimum(low, Y) - Y) * sm(152, 118, np.abs(s - bend(q))) * sm(CRACK + 72, CRACK + 40, np.abs(q))          # its sides are cold.py's, and stand a little before this
    v.cut.append(cut); v.pond = pond; v.cut += [m.mound for m in ENDS]; v.plain = list(v.cut); v.cut += [m.slot for m in ENDS]; return v
class Snowland:
    """the snow's ground, in pieces of eight by eight, finer round the crack. The painted one (cold.py) has the same points"""
    def __init__(s, v=None, near=None):
        v = s.v = v or snow_(); wide = 760.; s.lo, hi = v.all[:, :2].min(0) - wide, v.all[:, :2].max(0) + wide; s.n = np.ceil((hi - s.lo) / CELL / PIECE).astype(int); m = s.n * PIECE * SUB + 1; k = CELL / SUB; x, z = np.meshgrid(s.lo[0] + k * np.arange(m[0]), s.lo[1] + k * np.arange(m[1])); s.y, s.d = v.h(x, z, True)
        from scipy.ndimage import spline_filter; s.soft = spline_filter(s.y, 3); given = near; o, t, n, *_ = crack(); a, q = (x - o[0]) * t[0] + (z - o[2]) * t[2], (x - o[0]) * n[0] + (z - o[2]) * n[2]; near = (np.abs(a - bend(q)) < 200) & (np.abs(q) < CRACK + 130)
        for m_ in ENDS: a, q = m_.way(x, z); near |= (a > -120) & (a < m_.long + 170) & (np.abs(q) < m_.w + 130)
        near = near if given is None else given(x, z); s.fine = np.zeros(s.n[::-1], bool); w = PIECE * SUB
        for i in range(s.n[1]):
            for j in range(s.n[0]): s.fine[i, j] = near[i * w:i * w + w + 1, j * w:j * w + w + 1].any()
    def h(s, x, z):
        """how high it is there, smoothly"""
        from scipy.ndimage import map_coordinates; k = CELL / SUB; x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); return map_coordinates(s.soft, [((z - s.lo[1]) / k).ravel(), ((x - s.lo[0]) / k).ravel()], order=3, mode='nearest', prefilter=False).reshape(x.shape)
    def piece(s, i, j):
        """its points, how far beyond where one can walk they are, and which of its squares there are"""
        w = PIECE * SUB; f = s.fine[i, j]; e = 1 if f else SUB; r, c = np.arange(i * w, i * w + w + 1, e), np.arange(j * w, j * w + w + 1, e); y = s.y[np.ix_(r, c)].copy(); d = s.d[np.ix_(r, c)]
        if f:          # along a coarser neighbour as straight as that one
            t = np.arange(w + 1); g = lambda y: np.interp(t, t[::SUB], y[::SUB])
            for di, dj, at in ((-1, 0, (0, slice(None))), (1, 0, (-1, slice(None))), (0, -1, (slice(None), 0)), (0, 1, (slice(None), -1))):
                a, b = i + di, j + dj
                if not (0 <= a < s.n[1] and 0 <= b < s.n[0]) or not s.fine[a, b]: y[at] = g(y[at])
        k = CELL / SUB; x, z = np.meshgrid(s.lo[0] + k * c, s.lo[1] + k * r); q = np.stack([d[:-1, :-1], d[1:, :-1], d[:-1, 1:], d[1:, 1:]]); return np.stack([x, y, z], -1), d, q.min(0) < 608, q.max(0) > 46
    def pieces(s): return [(i, j) for i in range(s.n[1]) for j in range(s.n[0]) if s.piece(i, j)[2].any()]
    def grey(s, g, flat='sand'):
        for i, j in s.pieces():
            P, d, on, bank = s.piece(i, j)
            for a, b in np.argwhere(on): q = P[a:a + 2, b:b + 2]; steep = bank[a, b] or np.ptp(q[..., 1]) > 1.3 * abs(q[0, 1, 0] - q[0, 0, 0]); g.quad(q[0, 0], q[0, 1], q[1, 1], q[1, 0], (0, 1, 0), 'rock' if steep else 'snow', 'wall_nograb' if steep else flat)
class Valley(Snowland):
    """the mile's ground: what one walks on, going on flat under its sides; what lies above them; and the sides themselves, which follow the valley's edge. As part of one net of
    squares a cliff would be a row of teeth"""
    LEVELS = (-16, 5, 23, 40, 56, 72, 90, 114, 152, 235)          # how far beyond the edge the sides' rows are
    def __init__(s, v, near):
        super().__init__(v, near); k = CELL / SUB; m = s.y.shape; x, z = np.meshgrid(s.lo[0] + k * np.arange(m[1]), s.lo[1] + k * np.arange(m[0])); s.low = v.h(x, z, bank=False); from scipy.ndimage import spline_filter; c, v.cut = v.cut, v.cut[:-1]; s.whole = spline_filter(v.h(x, z), 3); v.cut = c; s.walls = s.sides()
    def layer(s, i, j, low):
        """one piece of the ground (low), or of what's above the sides"""
        y = s.y; s.y = s.low if low else y; P, d, _on, _b = s.piece(i, j); s.y = y; e = np.stack([d[:-1, :-1], d[1:, :-1], d[:-1, 1:], d[1:, 1:]]).min(0); return P, d, e < 60 if low else (e >= 90) & (e < 608)
    def sides(s):
        """nets of points, from the foot up and all the way round, and which of their squares there are"""
        import contourpy; from scipy.ndimage import gaussian_filter, gaussian_filter1d, map_coordinates; k = CELL / SUB; D = gaussian_filter(s.d, 1.7); gz, gx = np.gradient(D, k); out = []
        at = lambda F, p: map_coordinates(F, [(p[:, 1] - s.lo[1]) / k, (p[:, 0] - s.lo[0]) / k], order=1, mode='nearest')
        for l in contourpy.contour_generator(s.lo[0] + k * np.arange(D.shape[1]), s.lo[1] + k * np.arange(D.shape[0]), D).lines(s.LEVELS[0]):
            t = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(l, axis=0), axis=1))])
            if t[-1] < 900: continue
            n = int(t[-1] / 46); q = np.linspace(0, t[-1], n + 1)[:-1]; p = np.stack([np.interp(q, t, l[:, a]) for a in (0, 1)], 1); R = [p]; g0 = np.stack([at(gx, p), at(gz, p)], 1); g0 /= np.maximum(np.linalg.norm(g0, axis=1), .2)[:, None]
            for L in s.LEVELS[1:]:
                p = p.copy()
                for _ in range(8): g = np.stack([at(gx, p), at(gz, p)], 1); st = g * ((L - at(D, p)) / np.maximum((g ** 2).sum(1), .25))[:, None]; p += st * np.minimum(1, 14 / np.maximum(np.linalg.norm(st, axis=1), 1e-6))[:, None]
                p = gaussian_filter1d(p, .7, axis=0, mode='wrap'); R.append(p)
            R = np.array(R); o, s.soft = s.soft, s.whole; Y = s.h(R[..., 0], R[..., 1]); s.soft = o          # over the hollow's hole the rock goes on
            Y[0] -= 22; Y[-1] -= 10; G = np.stack([R[..., 0], Y, R[..., 1]], -1); w = np.array([0, .35, 1, 1, 1, 1, 1, .8, .4, 0])[:, None]          # and rock isn't smooth
            r = w * (40 * noise(G, (190, 80, 190), 3, 311) + 16 * noise(G, (70, 44, 70), 2, 312)); r = np.clip(r, -22, 40); G[..., 0] += r * g0[:, 0]; G[..., 2] += r * g0[:, 1]; G = np.concatenate([G, G[:, :1]], 1)
            u, a = G[1:, :-1] - G[:-1, :-1], G[:-1, 1:] - G[:-1, :-1]; f = np.cross(u, a); G = G if (-f[..., 0] * g0[:, 0] - f[..., 2] * g0[:, 1]).mean() > 0 else G[:, ::-1]; c = (G[1:, 1:] + G[:-1, :-1]) / 2; on = np.ones(c.shape[:2], bool)
            for m in (*MILE_ENDS, HOLLOW): a, q = m.way(c[..., 0], c[..., 2]); on &= ~((a > -60) & (a < m.long + 95) & (np.abs(q) < m.w + m.slope[1] + 12) & ((m is not HOLLOW) | (c[..., 1] < m.o[1] + m.hi + 45)))          # the tunnels' own
            out.append((G, on))
        return out
    def pieces(s): return [(i, j) for i in range(s.n[1]) for j in range(s.n[0]) if s.piece(i, j)[1].min() < 608]
    def grey(s, g, flat='dirt'):
        for i, j in s.pieces():
            P, d, on = s.layer(i, j, True)
            for a, b in np.argwhere(on): q = P[a:a + 2, b:b + 2]; steep = d[a:a + 2, b:b + 2].max() > 60 or np.ptp(q[..., 1]) > 1.3 * abs(q[0, 1, 0] - q[0, 0, 0]); g.quad(q[0, 0], q[0, 1], q[1, 1], q[1, 0], (0, 1, 0), 'rock' if steep else 'snow', 'wall_nograb' if steep else flat)
        for G, on in s.walls:
            for a, b in np.argwhere(on[:-1]): p, q, r, t = G[a, b], G[a, b + 1], G[a + 1, b + 1], G[a + 1, b]; g.quad(p, q, r, t, np.cross(t - p, q - p), 'rock', 'wall_nograb')
POLES = [(k, (-1) ** i) for i, k in enumerate(np.linspace(.03, .98, 17))]          # fires, close enough together to go from one to the next in a storm
FATHERS = ((.20, 170, 'hobnail', 1.6, 250), (.47, -190, 'haul', 1.7, 100), (.755, -178, 'hobnail', 1.8, 120))          # up to the knees in it. A fourth one is alive
HOME = dict(at=(-2170, -330), facing=160)          # the first guards' hut, off the road
def poles(h):
    P = [(*SNOW.beside(k, 105 * e)[:2], k) for k, e in POLES]; return [(x, float(h(x, z)), z, k) for x, z, k in P if abs(k - RAVINE) > .035 and np.hypot((x - POND[0]) / 1.25, z - POND[2]) > POND_R + 10]
def about(v, h):
    """what lies and grows there: (rock or tree, x, y, z, how large, a number)"""
    r = np.random.default_rng(12); T = []; P = poles(h)
    for i in range(110):
        k = r.random(); x, z, _ = SNOW.beside(k, r.choice([-1, 1]) * r.uniform(130, 440)); d, c, _ = v.off(x, z); R = r.uniform(26, 90); t = i % 3 == 0
        if c < 118 + (0 if t else R * .8) or abs(k - RAVINE) < .065 or np.hypot((x - POND[0]) / 1.25, z - POND[2]) < POND_R + 90 or np.hypot(x + 2170, z + 330) < 300 or any(np.hypot(x - a[1], z - a[3]) < 95 + R * .5 for a in T) or any(np.hypot(x - p[0], z - p[2]) < 60 + R for p in P): continue
        if any(np.hypot(x - q[0], z - q[1]) < 150 for q in (SNOW.beside(k_, off) for k_, off, *_ in FATHERS)): continue
        if t and .81 < k < .93 and c < 250: continue          # nothing grows among the ribs, or in front of them
        T.append(('tree' if t else 'rock', x, float(h(x, z)), z, r.uniform(.75, 1.15) if t else R, i, d))
    return [t for t in T if all(not ((-260 if t[0] == 'tree' else -60) < a < 480 and abs(q) < 330) for a, q in (m.way(t[1], t[3]) for m in ENDS))]          # none where the tunnels are
def snow(grey=True):
    """grey: all of it, plainly. Otherwise only what Link walks on and bumps into, where cold.py doesn't bring its own"""
    g = start(); L = g.land = Snowland(); v = L.v; L.grey(g); h = L.h
    a = np.linspace(0, 2 * np.pi, 25); E = lambda t: V(POND[0] + np.sin(t) * (POND_R + 8) * 1.25, v.pond + 3, POND[2] + np.cos(t) * (POND_R + 8)); [g.quad(V(POND[0], v.pond + 3, POND[2]), E(p), E(q), V(POND[0], v.pond + 3, POND[2] + .01), (0, 1, 0), 'ice', 'stone') for p, q in zip(a, a[1:])]
    x, z, y, d = SNOW.at(RAVINE); f = g.over = bridge(v, x, z, d, 196); g.box(f, (-66, -22, -196), (66, 5, 196), 'step', 'stone', top='floor')          # along its left side a wall, with two stones to stand behind when it blows; most of the other fell in
    [g.box(f, (-66 - 18, -22, a), (-66, 40, b), 'house') for a, b in ((-196, 196),)]; [g.box(f, (-66 - 20, -22, a - 34), (-66 + 16, 128, a + 34), 'house', 'wall_nograb') for a in (-70, 70)]; [g.box(f, (66, -22, a), (84, 40, b), 'house') for a, b in ((-196, -132), (138, 196))]
    if not grey: return g
    [pole(g, x, y, z) for x, y, z, _ in poles(h)]; x, z = HOME['at']; f = turned(x, float(h(x, z)) - 8, z, HOME['facing']); g.box(f, (-120, 0, -90), (120, 150, 90), 'house', taper=8); g.box(f, (-146, 150, -114), (146, 180, 114), 'step', top='snow'); W.door(g, lambda a, b, c: f(-a, b, c), 0, 0, 90, 70, 104); g.drum(f, (76, 180, -40), 20, 16, 60, 'house', None, n=7)
    for k, off, who, s, t in FATHERS: x, z, d = SNOW.beside(k, off); statue(g, who, x, float(h(x, z)) - 40, z, (d + t) % 360, s)
    [rock(g, x, y, z, R, i) if what == 'rock' else tree(g, x, y, z, R, True, d < 60) for what, x, y, z, R, i, d in about(v, h)]; return g
# ---------------------------------------------------------------- writing them
SUN = dict(mile=(-.5, .7, .5), shelf=(-.45, .6, .66), snow=(-.55, .5, .6))
def colour(P, N, L): c = L.at(P, N, 20); return np.where(P[:, 1:2] < DEEP + 1200, .82 + 0 * c, c) if PART == 'shelf' else c
def painted():
    """what's seen, from cold.py or cliffroad.py, and what Link walks on, from here"""
    import place; from land import Level
    if PART == 'shelf': import cliffroad as painter
    elif PART == 'mile': import greenmile as painter
    else: import cold as painter
    s = painter.whole(); s.paint(); o = Level(os.path.join(WORLD, 'places', PART, 'model')); s.pack(o, [i for i, c in enumerate(s.charts) if not c[3].startswith('model:')]); s.flows(o); W.solids(o, s.grey)
    for P, f in s.boxes:
        for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): q = P[a]; n = np.cross(q[1] - q[0], q[2] - q[0]); q = q if n @ (q.mean(0) - P.mean(0)) > 0 else q[::-1]; o.add('boxes', q, [[0, 1, 2], [0, 2, 3]], solid=f)
    if 'hoist' in s.movers: at, *_ = s.movers.pop('hoist'); D = place.own('hoist'); s.pack(D, [i for i, c in enumerate(s.charts) if c[3] == 'model:hoist'], at, 0.); W.solids(D, lift()); D.save('hoist', (0, 0, 0), rim=(0., 0.))
    T = place.doors(s, f'{PART}_'); json.dump(T, open(os.path.join(KEEP, f'turning_{PART}.json'), 'w')); o.save(PART, tuple(spawns()['start']['at']), scene='spot00', theme='kokiri'); print('  solid points', len(o.points), 'drawn triangles', sum(len(x) for q in o.objs.values() if q.get('render', True) for x in q['tris']), flush=True)
def lift():
    g = W.Grey(); h = 72.; g.box(lambda x, y, z: V(x, y, z), (-h, -14, -h), (h, 0, h), 'planks', 'wood', top='planks'); return g
def shape():
    if not os.environ.get('GREY'): return painted()
    import city; from concepts.heights import shape_
    g = globals()[PART](); w = W.pics(); base = w['floor'].astype(float); tint = lambda k, c: np.clip(w[k].astype(float) / w[k].mean() * np.array(c, float), 0, 255).astype(np.uint8)
    def bodies(o, L):
        for who, p, k, turn in g.bodies:
            v, _, F, _ = shape_(who); v, F = city.whole_skin(v, F, 1500); a = np.radians(180 - turn); q = v[F]; fn = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]); nn = np.zeros_like(v); [np.add.at(nn, F[:, j], fn) for j in range(3)]; nn /= np.maximum(np.linalg.norm(nn, axis=1), 1e-9)[:, None]; M = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]); X = v * k @ M.T + p; o.add('fathers', X, F, np.stack([X[F][..., 0], -X[F][..., 1]], -1) / 64, np.clip(colour(X, nn @ M.T, L), 0, 1), 'house')
    p = g.q[0][0].mean(0); sketch.save(os.path.join(WORLD, 'places', PART, 'model'), PART, g, tuple(spawns()['start']['at']), colour, sun=SUN[PART], more=dict(snow=tint('step', (214, 222, 236)), grass=tint('step', (118, 142, 92)), leaf=tint('step', (72, 98, 64)), far=np.clip(tint('step', (150, 164, 158)).astype(float) * .5 + 80, 0, 255).astype(np.uint8), water=tint('step', (96, 140, 168)), ice=tint('floor', (170, 200, 224))), also=(lambda o: [o.flame(p, h, w_, tongues=1 + (w_ > 80)) for p, h, w_ in g.fires], bodies))
def spawns():
    r1 = lambda *p: [round(float(v), 1) for v in p]
    if PART == 'shelf':
        import cliffroad as R; s = {'start': R.ENDS[0].arrive(), 'top': R.ENDS[1].arrive()}
        for k in range(1, LEGS + 1): x = (-HALF + 60) * (1 if k % 2 else -1); s[f'leg{k}'] = dict(at=r1(x, float(tall(k, x)) + 6, -BACK * (k - 1) - 100), facing=90 if k % 2 else 270)
        f = os.path.join(KEEP, 'turning_shelf.json')
        for d in json.load(open(f)) if os.path.exists(f) else []:          # whoever comes out of the mine
            if d['id'].startswith('door_adit_'): a = np.radians(d['facing']); s[d['id'][10:]] = dict(at=r1(*(np.array(d['at']) + np.array([np.sin(a), 0, -np.cos(a)]) * 46 + [0, 3, 0])), facing=d['facing'], walks_in=True)
        return s
    way, v = (MILE, mile_()) if PART == 'mile' else (SNOW, snow_()); at = lambda k, back=False: (lambda x, z, y, d: dict(at=r1(x, float(v.h(x, z)) + 14, z), facing=round((d + 180 * back) % 360, 1)))(*way.at(k)); s = dict(start=at(.012), half=at(.5), top=at(.985, True))
    if PART == 'mile':
        s.update(start=MILE_ENDS[0].arrive(), top=MILE_ENDS[1].arrive(), hollow=HOLLOW.arrive(), grotto=at(.43), cairn=at(.60), toll=at(.63)); f = os.path.join(KEEP, 'turning_mile.json')
        for d in json.load(open(f)) if os.path.exists(f) else []:          # whoever comes out of the toll house
            if d['id'] == 'door_toll': a = np.radians(d['facing']); s['tollhouse'] = dict(at=r1(*(np.array(d['at']) + np.array([np.sin(a), 0, -np.cos(a)]) * 46 + [0, 3, 0])), facing=d['facing'], walks_in=True)
    else: 
        s.update(start=ENDS[0].arrive(), top=ENDS[1].arrive(), pond=at(.40), bridge=at(RAVINE - .05), ribs=at(.845)); o, t, n, y, d = crack(); p = o + n * (CRACK - 190) + t * bend(CRACK - 190); s['crack'] = dict(at=r1(p[0], v.floor + 14, p[2]), facing=round((d + 90) % 360, 1), walks_in=True); f = os.path.join(KEEP, 'turning_snow.json')
        for d in json.load(open(f)) if os.path.exists(f) else []:          # whoever comes out of the hut
            if d['id'] == 'door_post': a = np.radians(d['facing']); s['hut'] = dict(at=r1(*(np.array(d['at']) + np.array([np.sin(a), 0, -np.cos(a)]) * 46 + [0, 3, 0])), facing=d['facing'], walks_in=True)
    return s
def weather(T, c, v, y, side, way):
    """the snow's own: what falls and blows, what burns, the doors, one statue that isn't, and somebody with a load"""
    from frost import coat
    r1 = lambda *p: [round(float(a), 1) for a in p]; o, t, n, yo, d = crack(); f = os.path.join(KEEP, 'turning_snow.json'); T += json.load(open(f)) if os.path.exists(f) else []
    T += [dict(id='snowing', prefab='air/snow', at=[-400, -900, 400], facing=round((d + 90) % 360), settings=dict(count=420, size=[9000, 6000, 11000], wind=6.)), dict(id='wind', prefab='sounds/everywhere', at=[0, 0, 0], settings=dict(what='sandstorm')), dict(id='gusts', prefab='air/gusts', at=r1(o[0], yo - 40, o[2]), facing=round((d + 90) % 360, 1), settings=dict(size=[400, 260, 420], push=3.4, lasts=1.8, rests=3.6))]
    q = o + n * (CRACK - 62) + t * bend(CRACK - 62); T.append(dict(id='cave', prefab='exits/box', at=r1(q[0], v.floor - 10, q[2]), facing=round((d + 90) % 360, 1), settings=dict(to='ice.mouth', size=[150, 140, 40])))
    T += [dict(id=f'crackle_{i}', prefab='sounds/here', at=r1(x, y_ + 200, z), settings=dict(what='torch')) for i, (x, y_, z, _k) in enumerate(poles(v.h)) if i % 3 == 0]
    x, yy, z = side(.80, 150); c(T, 'gateplate', (0, 0, 0), (way.at(.80)[3] + 240) % 360, scale=1.35, name='not_a_statue', friend=True, values=dict(says=["...\n\nI've stood here nine years. Nobody\never looks at the fourth one.", "Tell the others I didn't move.\n\nI didn't move."], wakes=210, minds=520, high=150)); T[-1]['at'] = r1(x, yy - 20, z); T[-1]['settings'].update(model='own/' + coat(WORLD, 'gateplate'), script='sentry')
def write():
    begin(); from creatures import creatures
    r1 = lambda *p: [round(float(v), 1) for v in p]; T = []; paths = {}; say = {}; way = None
    who = dict(mile=('grit', 'pebble', 'gateplate'), shelf=('haul', 'rove', 'windlass', 'tamp', 'goad'), snow=('hobnail', 'lamellar', 'snuff', 'gateplate', 'haul'))[PART]; c = creatures(*who)
    def put(w, x, y, z, d, says, scale=1., path=None, **v):
        c(T, w, (0, 0, 0), d % 360, scale=scale, name=f'{w}_{len(T)}', friend='friend' in c.known[w], values=dict(says=list(says), **v)); t = T[-1]; t['at'] = r1(x, y, z)
        if path: paths[t['id']] = path; t['settings']['path'] = t['id']
    def out(id, x, y, z, facing, to, size=(520, 320, 60)): T.append(dict(id=id, prefab='exits/box', at=r1(x, y - 40, z), facing=round(facing % 360, 1), settings=dict(to=to, size=list(size))))
    if PART == 'shelf':
        import cliffroad as R; T += [R.ENDS[0].leave('down', 'mile.top'), R.ENDS[1].leave('up', 'snow.start')]
        on = lambda k, x, dz=-105.: (x, float(tall(k, x)) + 1, -BACK * (k - 1) + dz); side_ = lambda k, x: (x, float(tall(k, x)) + 1, float(outer(k, x)) - 62)          # they walk along the edge: doors and lanterns are on the other side
        for k, x0, x1, says in ((1, 1200, -1100, ("Down. Coming DOWN.\n\nDown doesn't stop.",)), (2, 1250, 200, ("Mind the edge.\n\nI don't.",))): put('haul', *side_(k, x0), 270, says, walks=52, watches=None, path=[r1(*side_(k, x)) for x in np.linspace(x0, x1, 16)])
        put('rove', *on(3, -900, -150), 0, ("There's a door behind you with a hole in it. The hole goes a long way.\n\nThat's called a mine.",)); put('goad', *on(4, 700, -90), 200, ("Nobody's to use the hoist.\n\nNobody TOLD you about the hoist, did they?",)); put('tamp', 1420, float(tall(1, 1420)) + 1, float(inner(1, 1420)) + 40, 270, ("If the shelf falls off, stand on the bit that didn't.",))
        if os.environ.get('GREY'):
            import place; o = place.own('hoist'); o.mat('planks', W.pics()['planks'])
            for P, uv, n, *_ in lift().q: F = [(0, 1, 2), (0, 2, 3)]; o.add('hoist', P, F, uv / 64, .85 if n[1] > .5 else .5, 'planks'); o.add('hoist_solid', P, F, solid='wood')
            o.save('hoist', (0, 0, 0), rim=(0., 0.))
        f = os.path.join(KEEP, 'turning_shelf.json'); T += json.load(open(f)) if os.path.exists(f) else []; T.append(dict(id='hoist', prefab='scripted/ground', at=r1(LIFT[0], RISE * LEGS - .5, LIFT[2]), facing=0, settings=dict(script='hoist', model='own/hoist', shape='own/hoist', scale=1., values=dict(low=.5, high=RISE * LEGS - .5, pace=230))))
    else:
        way, v = (MILE, mile_()) if PART == 'mile' else (SNOW, snow_()); y = lambda x, z: float(v.h(x, z)) + 6
        x, z, y_, d = way.at(1.); a = np.radians(d); f = os.path.join(KEEP, 'turning_mile.json')
        if PART == 'mile':          # its lower end comes out again where one went in, until the field is there
            T += [MILE_ENDS[1].leave('up', 'shelf.start'), MILE_ENDS[0].leave('down', 'mile.start'), HOLLOW.leave('into_the_hollow', 'grotto.mouth'), *(json.load(open(f)) if os.path.exists(f) else [])]; P, Y = BROOK_AT; k = [i for i in range(0, len(P), 3) if v.off(*P[i])[0] < 200]; paths['brook'] = [r1(P[i, 0], Y[i], P[i, 1]) for i in k]; T.append(dict(id='brook', prefab='sounds/river', at=paths['brook'][0], settings=dict(along='brook')))
        if PART == 'snow': T += [ENDS[0].leave('down', 'shelf.top'), ENDS[1].leave('up', 'grin.road')]
        side = lambda k, off: (lambda q: (q[0], y(q[0], q[1]), q[1]))(way.beside(k, off))
        if PART == 'mile':
            put('grit', *side(.648, 62), way.at(.648)[3] + 200, ("Toll!\n\nIt's a rock. Any rock. No, not THAT one, that one's mine.", "I've been here since spring. You're the first.\n\nIt's going really well.")); put('pebble', *side(.22, 110), way.at(.22)[3] + 230, ("That one's a statue. And that one.\n\nThat one's my uncle.",))
            from frost import coat; x, yy, z = side(.88, -150); c(T, 'gateplate', (0, 0, 0), (way.at(.88)[3] + 100) % 360, scale=1.5, name='not_a_statue', friend=True, values=dict(says=["...\n\n...\n\nI'm a statue. Walk on.", "The moss is real. I grew that.\n\nForty years."], wakes=230, minds=560, high=160)); T[-1]['at'] = r1(x, yy - 12, z); T[-1]['settings'].update(model='own/' + coat(WORLD, 'gateplate', .46, (.47, .50, .40), (.34, .50, .16), '_moss'), script='sentry')
        else:
            weather(T, c, v, y, side, way)
            put('hobnail', *side(.33, 90), way.at(.33)[3] + 200, ("Cold?\n\nGood.",)); put('lamellar', *side(.70, 80), way.at(.70)[3] + 180, ("Next one up is the gate.\n\nThis isn't the gate. This is only cold.",)); put('snuff', -1950, y(-1950, -200), -200, 200, ("I sweep the snow off the road.\n\nThen there's more snow.",)); put('haul', *side(.80, 8), way.at(.80)[3], ("Coal for the hut. The hut's for the guard.\n\nThe guard's for the coal. Mind out.", "Those bones were here first.\n\nWe went THROUGH."), walks=46, watches=None, path=[r1(*side(k, 8)) for k in [*np.linspace(.80, .925, 13), *np.linspace(.925, .80, 13)[1:-1]]])
    json.dump(dict(like='death_mountain_trail', time_passes=False, sees=14000, haze=dict(mile='#b8c8b8', shelf='#b4b8c4', snow='#c0cad8')[PART], spawns=spawns(), paths=paths, things=T), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1)
