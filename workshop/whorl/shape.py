"""The Whorl's shape: one tube wound into a spiral, with walls across it that make chambers, and the ways in that broke later.

x east, y up, z south. A place in the shell is said by its turn `t`, in radians from the mouth inwards (one time round is 6.28), and by
how far it is from the tube's middle, from -1 at the inner wall to 1 at the outer. Each time round is TIGHT times narrower."""
import numpy as np
from land import noise, sm
import carve
R0, TIGHT, WALL = 1700., 2.6, 44.
B = np.log(TIGHT) / (2 * np.pi); TAU = 2 * np.pi
CORE = 8.8                                                  # from here on it's the heart
ROOM = 50.                                                  # so much wider the heart is than the winding leaves it: there's rock to spare up there, and where there isn't the last chambers make way
# across the tube: (turn, half as wide as its hole, how high the hole is, how far the hole is off the middle, thickness)
SEPTA = dict(tenant=(1.50, 122, 236, 0., 20), first=(3.40, 74, 160, .10, 17), second=(4.70, 62, 146, -.05, 15), third=(5.90, 56, 136, .05, 14), fourth=(7.30, 48, 124, .0, 12), fifth=(8.80, 44, 116, .0, 12))
FLOOR = [(-1., 0.), (3.45, 0.), (4.60, 60.), (5.95, 60.), (7.25, 150.), (7.40, 150.), (8.75, 250.), (99., 250.)]
GUTTER, WIDE = 215., 124.                                   # the way above: what's left of the tube that ran through every wall; it hangs on the inner wall
RUNS = [(2.35, 3.62), (4.42, 5.05)]                          # where it hasn't fallen down
UPPER = ('first', 'second')                                 # the walls it goes through up there
LOW, DRAIN, MOUTH = -92., 5.30, 2.158                      # the drowned chamber's bottom; where it drains; where that comes out, across the shell
WATER = 36.                                                 # in the third chamber
CRACK, HOLE, WINDOW, PEEP = 2.20, 2.62, 3.00, 6.90          # where Link comes in; under the opening in the roof; the heart's window; where one looks down on the tenant
SUN = np.array([.20, .95, .16]) / np.linalg.norm([.20, .95, .16])
def R(t): return R0 * np.exp(-B * np.asarray(t, float))
def floor_(t): k = np.array(FLOOR); return np.interp(t, k[:, 0], k[:, 1])
def tube(t):
    """the tube there: its middle, half its width, half its height, the height of its middle"""
    k = sm(6.2, 7.2, np.asarray(t, float)) * (np.asarray(t) < CORE + 1); a, b = R(t) + 18 * k, R(np.asarray(t) + TAU) + ROOM * k; hw = (a - b - WALL) / 2; hh = hw * (1.12 - .10 * sm(3.2, 3.6, t)); return (a + b) / 2, hw, hh, floor_(t) + .30 * hh
def at(t, u=0., up=0.):
    """a point: its turn, how far across (-1 to 1), and how high over the floor there"""
    m, hw, _, _ = tube(t); r = m + np.asarray(u) * hw; return np.stack(np.broadcast_arrays(r * np.cos(t), floor_(t) + up, r * np.sin(t)), -1).astype(float)
def on(t): return np.array([np.sin(t) * -1, 0, np.cos(t)])          # the way inwards along the tube (nearly)
def out(t): return np.array([np.cos(t), 0, np.sin(t)])
def turn(P):
    """which turn of the shell each point lies in, and how far from the axis"""
    x, z = P[..., 0], P[..., 2]; r = np.maximum(np.hypot(x, z), 1.); p = np.arctan2(z, x) % TAU; k = np.floor((np.log(R0 / r) / B - p) / TAU); t = p + TAU * k; return np.where((P[..., 1] > 225) & (t < CORE) & (t + TAU >= CORE) & (r < heart_r(P) - 24), t + TAU, t), r
def heart_r(P): p = np.arctan2(P[..., 2], P[..., 0]); return R(CORE + (p - CORE) % TAU) + ROOM
def ground(P, t):
    """the floor: what has sifted in and settled"""
    n = noise(P * [1, 0, 1], 260, 2, 5); n2 = noise(P * [1, 0, 1], 70, 2, 6); y = floor_(t) + (7 * n + 2.5 * n2) * sm(8.6, 3., t) ; m, hw, _, _ = tube(np.clip(t, 0, CORE)); r = np.hypot(P[..., 0], P[..., 2]); u = np.clip((r - m) / hw, -1, 1)
    y = y + np.where(t < CORE, 34 * np.abs(u) ** 3 * sm(8.8, 2., t) * (1 - sm(4.72, 4.80, t) * sm(5.90, 5.82, t)) * np.where(u > 0, sm(.10, .24, np.abs(t - CRACK)), 1), 0)                       # banked up at the walls
    y = y - 52 * sm(4.80, 5.00, t) * sm(5.82, 5.62, t) - 140 * sm(5.00, 5.12, t) * sm(5.62, 5.50, t)      # the drowned chamber, with a beach at either end
    p = at(HOLE, -.05); d = np.hypot(P[..., 0] - p[0], P[..., 2] - p[2]); y = y - 26 * sm(215, 120, d + 26 * n)      # a pool under the opening
    y = y - 34 * sm(1.35, .9, t) * (t > -.5); return y
def hole(P, t, r, n):
    """how far inside a wall's hole; the hole's middle leans with the wall"""
    ts, w, h, off, _ = SEPTA[n]; m, hw, _, _ = tube(ts); a = r - m - off * hw; y = P[..., 1] - floor_(ts); return (1 - np.hypot(a / w, np.maximum(y - h * .42, 0) / (h * .58))) * w
def upper(P, r, n):
    """how far inside the hole for the gutter"""
    m, hw, _, _ = tube(SEPTA[n][0]); a = r - m + hw - WIDE * .5; y = P[..., 1] - GUTTER; return np.minimum((1 - np.hypot(a / 47, np.maximum(y - 42, 0) / 58)) * 47, y + 2)
def gutter(P, t, r):
    """how deep in what's left of the tube"""
    m, hw, _, _ = tube(np.clip(t, 0, CORE)); a = r - m + hw; y = P[..., 1]; n = noise(P, 60, 2, 61); s = np.full(t.shape, -99.)
    for t0, t1 in RUNS: s = np.maximum(s, np.minimum.reduce([GUTTER + 1.5 * n - y, WIDE + 6 * n - a, y - (GUTTER - 26 - 78 * np.clip(1 - a / WIDE, 0, 1) ** 1.4 - 6 * n), (t - t0) * r + 14 * n, (t1 - t) * r + 14 * n]))
    return s
def tunnel(P):
    """the way the water went, under the heart"""
    a, b = out(DRAIN), out(MOUTH); L = [(*(d * q)[[0, 2]], y, w, h) for d, q, y, w, h in ((a, 380, LOW, 60, 120), (a, 230, LOW + 5, 54, 112), (a, 90, LOW + 8, 120, 150), (b, 60, LOW + 8, 120, 150), (b, 210, LOW + 16, 54, 112), (b, 400, -52, 54, 112), (b, 530, -3, 58, 116), (b, 620, 0, 62, 116))]; return carve.burrow(np.full(P.shape[:-1], 400.), P, L, rough=5, seed=9)
WAY_IN = 60 * np.sin((float(R(CRACK)) + 640) / 160.)          # how far aside the crack comes out at the round stone
def way_in():
    """the ground before the round stone, from inside, and the way it looks"""
    return out(CRACK) * (float(R(CRACK)) + 712) + on(CRACK) * WAY_IN + [0, 32., 0], -out(CRACK)
def solid(P):
    """how deep in the rock or the shell; below 0 in the air"""
    P = np.asarray(P, float); t, r = turn(P); y = P[..., 1]; q = np.clip(t, -.5, CORE); m, hw, hh, yc = tube(q); u, v = (r - m) / hw, (y - yc) / hh; e = np.hypot(u, v)
    air = (1 - e) * np.minimum(hw, hh) + 5 * np.cos(q * 34.) * sm(-.2, .5, v) * sm(8., 3., q)                                    # ribs over one's head
    air = np.where(t < CORE, air, -90.); air = np.minimum(air, (t - .02) * r)
    H = heart_r(P) - 24; hy = np.maximum(y - 250 - 70, 0) / 190.; core = (1 - np.hypot(r / H, hy)) * np.minimum(H, 190.); inside = np.where(t >= CORE, core, -90.); s = -np.maximum(air, inside)
    for n, (ts, w, h, off, th) in SEPTA.items():
        dome = np.clip(1 - np.minimum(e, 1.2) ** 2, 0, 1); d = (q - ts) * r + .34 * hw * dome * (1 if n != 'tenant' else .7); near = (np.abs(q - ts) < .5) & (t < CORE + .4) & (e < 1.35); o = hole(P, t, r, n); wall = np.minimum(th * .5 + 9 - np.abs(d), -o); neck = np.minimum(8 - np.abs(o + 8), th * 1.7 - np.abs(d)); 
        if n in UPPER: k = upper(P, r, n); wall = np.minimum(wall, -k); neck = np.maximum(neck, np.minimum(7 - np.abs(k + 7), th * 1.5 - np.abs(d))); neck = np.where(k > 0, -9., neck)
        s = np.where(near, carve.smax(s, np.maximum(wall, neck), 6.), s)
    s = np.where((t > 2.2) & (t < 5.2), carve.smax(s, gutter(P, t, r), 5.), s)
    # what broke in from outside: a passage, and the roof
    a = CRACK; rn = lambda r_, y_: (*(out(a) * r_ + on(a) * 60 * np.sin(r_ / 160.))[[0, 2]], y_); rr = float(R(a)); rag = 16 * noise(P, 90, 2, 11)
    s2 = carve.burrow(np.full(s.shape, 400.), P, [(*rn(rr - 150, 0.), 96, 200), (*rn(rr + 60, 0.), 84, 175), (*rn(rr + 260, 14.), 70, 145), (*rn(rr + 470, 26.), 74, 150), *[(*(out(a) * (rr + q_) + on(a) * WAY_IN)[[0, 2]], y_, w_, h_) for q_, y_, w_, h_ in ((640, 26., 80, 160), (706, 22., 104, 192), (736, 18., 126, 216), (960, 18., 126, 216))]], rough=9, seed=3); s = np.minimum(s, s2 + rag * sm(rr + 120, rr, r))
    c = at(HOLE, -.05); k = (y - c[1]) / SUN[1]; d = np.sqrt((P[..., 0] - c[0] - k * SUN[0]) ** 2 + (P[..., 2] - c[2] - k * SUN[2]) ** 2); w = 128 + 24 * noise(P, 150, 2, 12) + 40 * sm(700, 1000, y); s = np.minimum(s, np.where(y > 300, d - w, 400.))
    # from the heart one sees the first chamber; from the fourth, the tenant's
    a = WINDOW; ri = float(R(a + TAU)) + ROOM; L = [(*(out(a) * q_)[[0, 2]], 250., 52, 128) for q_ in (ri - 90, ri + 30, ri + 190)]; s = np.minimum(s, carve.burrow(np.full(s.shape, 400.), P, L))
    c = out(PEEP) * R(PEEP) + [0, floor_(PEEP) + 74, 0]; w = P - c; al = w @ out(PEEP); ac = w @ on(PEEP); s = np.minimum(s, np.maximum((np.hypot(ac / 92, w[..., 1] / 50) - 1) * 50 + 7 * noise(P, 60, 2, 13), np.abs(al) - 120))
    return np.minimum(np.maximum(s, np.where(r > R0 + 900, -999., ground(P, t) - y)), np.where((r < 700) & (y < 160), tunnel(P), 400.))
def footing(p, top=None):
    """where something let go at p comes to rest: under a roof, in the tunnel, or on the gutter"""
    p = np.asarray(p, float); y = np.arange(0, 420, 2.); a = solid(np.stack([0 * y + p[0], p[1] - y, 0 * y + p[2]], 1)) > 0; return np.array([p[0], p[1] - y[np.argmax(a)] if a.any() else p[1], p[2]])
def far_floor(P): return ground(np.asarray(P, float), turn(np.asarray(P, float))[0])
LO, HI = (-1760, -190, -1200), (1760, 1160, 2050)
