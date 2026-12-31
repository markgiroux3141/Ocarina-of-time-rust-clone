"""The Takings, the mines under the column of the Winding: what the city is for. H9 in BACKLOG.md. Here is where everything is, what Link walks on and bumps into, what moves
and who's there; mines.py paints it, with a file for each part. python workshop/make.py hold takings (GREY=1: only this, plain)

One comes out on a balcony over the great cavern. Down on its floor stands a truck on a turntable; the lever beside it picks one of three tracks, and the truck takes
whoever stands on it into the mountain: west to the ropeway over the spill, north to the crushers, east to the old workings. At the end of each is a wheel to be set going.
Once all three turn, the cage in the corner runs, down to the end of the mine, a hollow stone full of crystal. From the old workings a gallery leads round to the trestle over the cavern, and back to the balcony.

x east, y up, z south; nought is the middle of the turntable."""
from build import *
from where import SHOP
import winding as W, sketch
v3 = lambda *a: np.array(a, float); F = lambda x, y, z: v3(x, y, z)
S, S_ = 'wall', 'wall_nograb'
# ---------------------------------------------------------------- where everything is
CAVERN, HIGH = [(-1300, -600), (-900, -950), (900, -950), (1300, -600), (1300, 600), (900, 950), (-900, 950), (-1300, 600)], 1150.
OVER = 420.                                                    # the balcony, and the trestle across
LAMPS = (-300, 1150, 300, 1700)                                # the room one comes through
PIT, CAGE = (-760., -430.), 118.                               # the cage's shaft, and half its width
DEEP, DEEP_R, DEEP_TOP = -1000., 700., -480.; DEEP_AT = (PIT[0], PIT[1] + DEEP_R - 190)
SPILL, ROPE = [(-3300, -700), (-2900, -900), (-2300, -900), (-2000, -600), (-2000, 300), (-2400, 500), (-3000, 500), (-3300, 200)], (-380., 560.)
EAST, WEST = -60., 140.                                        # the ropeway's two ledges
CRUSH = (-450, -2750, 450, -1350); BELT = 40.; PRESS = (-1800., -2000., -2200.)
OLD = (2000, -500, 3300, 800); OLD_Y, OLD_H = 60., 190.
def _pillars(r=np.random.default_rng(6)):
    for i in range(4):
        for j in range(5):
            if (i, j) not in ((1, 2), (3, 0)): a, b = r.uniform(58, 78, 2); yield OLD[0] + 330 + 260 * i, OLD[1] + 130 + 260 * j, a, b
PILLARS = list(_pillars())                                     # x, z, and half as wide each way
FALLS = ((2400, 88, 2530, 212), (2660, -420, 2780, -330), (2920, 180, 3040, 260), (2550, 340, 2620, 470), (2810, -160, 2880, -60), (3170, 100, 3300, 200))          # where the roof has come down, so that one has to go round
OPEN, SHELL, ROUND_IT = 36., (262., 196.), (.9, 1.7, 2.5, -.9, -1.7, -2.5)          # the hollow stone in the deep: how far round its broken side is, its radius outside and in, and where six crystals stand about it
GREAT = [(-770 + 240 * i, 600., -925.) for i in range(3)]      # the wheels on the cavern's wall
HALF, HEAD = 85., 175.                                         # a track's tunnel: half its width, and its height
TRACKS = dict(north=[(0, 0, 0), (0, 0, -1150), (0, 40, -1350), (0, 40, -1490)], east=[(0, 0, 0), (1500, 0, 0), (1750, 30, 150), (2000, 60, 150), (2150, 60, 150)], west=[(0, 0, 0), (-1500, 0, 0), (-1750, -30, -150), (-2000, -60, -150), (-2150, -60, -150)])
ROUND = [(2150, 60, -500), (2150, 120, -800), (1900, 250, -1150), (700, 380, -1230), (200, 420, -1230), (0, 420, -1130), (0, 420, -950)]          # from the old workings to the trestle
ROPEWAY = [(-2310, EAST, 60), (-2310, EAST, -360), (-2970, WEST, -360), (-2970, WEST, 60)]; BUCKETS = 7
DRIVES = dict(west=(-3190, WEST, -100, 90), north=(0, BELT, -2640, 180), east=(3200, OLD_Y, -400, 270))
GAP = (60., 420.)                                              # what's missing of the trestle, until it's pushed across
def curve(P, r=120., n=7):
    """a line with its corners rounded off"""
    P = np.array(P, float); out = [P[0]]
    for a, b, c in zip(P, P[1:], P[2:]):
        u, w = a - b, c - b; k = min(r, np.linalg.norm(u) * .48, np.linalg.norm(w) * .48); p, q = b + u / np.linalg.norm(u) * k, b + w / np.linalg.norm(w) * k; t = np.linspace(0, 1, n)[:, None]; out += list(p * (1 - t) ** 2 + 2 * b * t * (1 - t) + q * t * t)
    return np.array(out + [P[-1]])
# ---------------------------------------------------------------- what a mine is made of
def flat(g, loops, y, mat, solid='stone', up=True):
    """level ground: the first loop's inside without the others', cut into strips"""
    E = [(a, b) for l in loops for a, b in zip(l, l[1:] + l[:1]) if a[1] != b[1]]; Z = sorted({p[1] for l in loops for p in l}); X = lambda e, z: e[0][0] + (e[1][0] - e[0][0]) * (z - e[0][1]) / (e[1][1] - e[0][1])
    for z0, z1 in zip(Z, Z[1:]):
        c = sorted((e for e in E if min(e[0][1], e[1][1]) <= z0 and max(e[0][1], e[1][1]) >= z1), key=lambda e: X(e, (z0 + z1) / 2))
        for a, b in zip(c[::2], c[1::2]): g.quad(F(X(a, z0), y, z0), F(X(b, z0), y, z0), F(X(b, z1), y, z1), F(X(a, z1), y, z1), (0, 1 if up else -1, 0), mat, solid)
def walls(g, loop, y0, y1, holes=(), mat='rock', solid=S_, inward=True):
    """round a loop. holes: (which edge, how far along it, half as wide, from what height, how high)"""
    m = np.mean(loop, 0)
    for i, (a, b) in enumerate(zip(loop, loop[1:] + loop[:1])):
        a, b = v3(*a), v3(*b); L = np.linalg.norm(b - a); H = [(s - w, s + w, y, y + h) for e, s, w, y, h in holes if e == i]; xs = sorted({0., L, *[x for h in H for x in h[:2]]}); ys = sorted({y0, y1, *[y for h in H for y in h[2:]]}); o = (m - (a + b) / 2) * (1 if inward else -1); p = lambda x, y: F(*(a + (b - a) * x / L)[[0]], y, (a + (b - a) * x / L)[1])
        for x0, x1 in zip(xs, xs[1:]):
            for h0, h1 in zip(ys, ys[1:]):
                if not any(h[0] <= (x0 + x1) / 2 <= h[1] and h[2] <= (h0 + h1) / 2 <= h[3] for h in H): g.quad(p(x0, h0), p(x1, h0), p(x1, h1), p(x0, h1), (o[0], 0, o[1]), mat, solid)
def rect(x0, z0, x1, z1): return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
def bore(g, P, w=HALF, h=HEAD, mat='rock', floor='floor'):
    """a tunnel along a line; its first and last piece run straight at the walls they open in"""
    P = np.array(P, float); d = np.diff(P[:, [0, 2]], axis=0); d /= np.linalg.norm(d, axis=1)[:, None]; r = np.stack([-d[:, 1], d[:, 0]], 1); q = np.concatenate([r[:1], r[:-1] + r[1:], r[-1:]]); q /= np.linalg.norm(q, axis=1)[:, None]; q[1:-1] /= (q[1:-1] * r[1:]).sum(1)[:, None]; R = np.stack([q[:, 0], 0 * q[:, 0], q[:, 1]], 1) * w; up = v3(0, h, 0)
    for i in range(len(P) - 1):
        a, b, u, t = P[i], P[i + 1], R[i], R[i + 1]; g.quad(a - u, a + u, b + t, b - t, (0, 1, 0), floor, 'stone'); g.quad(a - u + up, a + u + up, b + t + up, b - t + up, (0, -1, 0), mat, S_)
        for e in (-1, 1): g.quad(a + u * e, b + t * e, b + t * e + up, a + u * e + up, -u * e, mat, S_)
def rails(g, P, up=3.):
    P = curve(P); d = np.diff(P, axis=0); L = np.linalg.norm(d, axis=1)
    for a, b in zip(P, P[1:]):
        t = (b - a) / np.linalg.norm(b - a); r = np.cross(t, (0, 1, 0)); r /= np.linalg.norm(r)
        for e in (-1, 1): c = r * 30 * e + [0, up, 0]; g.quad(a + c - r * 4, a + c + r * 4, b + c + r * 4, b + c - r * 4, (0, 1, 0), 'iron')
    s = np.concatenate([[0], np.cumsum(L)])
    for k in np.arange(30, s[-1], 55): i = min(np.searchsorted(s, k) - 1, len(d) - 1); t = d[i] / L[i]; o = P[i] + t * (k - s[i]) + [0, up - 1.2, 0]; r = np.cross(t, (0, 1, 0)); r /= np.linalg.norm(r); g.quad(o - r * 46 - t * 8, o + r * 46 - t * 8, o + r * 46 + t * 8, o - r * 46 + t * 8, (0, 1, 0), 'wood')
def slope(g, a, b, w, thick=16., mat='planks', rail=(-1, 1)):
    """boards from a to b, w: half as wide"""
    a, b = v3(*a), v3(*b); t = b - a; r = np.cross(t, (0, 1, 0)); r *= w / np.linalg.norm(r); dn = v3(0, -thick, 0); g.quad(a - r, a + r, b + r, b - r, (0, 1, 0), mat, 'wood'); g.quad(a - r + dn, a + r + dn, b + r + dn, b - r + dn, (0, -1, 0), 'wood', S_); [g.quad(a + r * e + dn, b + r * e + dn, b + r * e, a + r * e, r * e, 'wood', S_) for e in (-1, 1)]
    for e in rail:
        for u in ((1, 0, 1),): c = r * e; g.quad(a + c, b + c, b + c + [0, 44, 0], a + c + [0, 44, 0], r * e, 'wood', S_, draw=False); g.quad(a + c, b + c, b + c + [0, 44, 0], a + c + [0, 44, 0], -r * e, 'wood', S_, draw=False)
        for h in (22, 42): c = r * e + [0, h, 0]; [g.quad(a + c, b + c, b + c + [0, 6, 0], a + c + [0, 6, 0], r * e * s, 'wood') for s in (-1, 1)]
def rail(g, a, b):
    """something to hold on to, and nobody falls through it"""
    a, b = v3(*a), v3(*b); n = np.cross(b - a, (0, 1, 0)); [g.quad(a, b, b + [0, 44, 0], a + [0, 44, 0], n * s, 'wood', S_, draw=False) for s in (-1, 1)]; [g.quad(a + [0, h, 0], b + [0, h, 0], b + [0, h + 6, 0], a + [0, h + 6, 0], n * s, 'wood') for h in (22, 42) for s in (-1, 1)]
def box(g, x0, y0, z0, x1, y1, z1, mat, solid=S, **k): g.box(F, (x0, y0, z0), (x1, y1, z1), mat, solid, **k)
def tower(g, x, z, w, storeys, y=0.):
    """scaffolding"""
    [box(g, x + a * w - 8, y, z + b * w - 8, x + a * w + 8, y + storeys * 150 + 40, z + b * w + 8, 'wood') for a in (-1, 1) for b in (-1, 1)]; [box(g, x - w - 14, y + 150 * k - 10, z - w - 14, x + w + 14, y + 150 * k, z + w + 14, 'planks', S) for k in range(1, storeys + 1)]
def stones(g, x, z, y, k, seed=0):
    """what Mother Lode talks to"""
    r = np.random.default_rng(seed)
    for i in range(5): a = 2 * np.pi * i / 5 + r.uniform(-.4, .4); q = r.uniform(.6, 1.2) * k; o = v3(x + np.cos(a) * 34 * k, y - 6, z + np.sin(a) * 34 * k); t = o + v3(np.cos(a) * 46 * q, 150 * q, np.sin(a) * 46 * q); c = [o + v3(np.cos(b), 0, np.sin(b)) * 24 * q for b in np.arange(4) * np.pi / 2]; [g.quad(c[j], c[(j + 1) % 4], t, t + 1e-4, (c[j] + c[(j + 1) % 4]) / 2 - o, 'violet') for j in range(4)]
    g.drum(F, (x, y, z), 58 * k, 40 * k, 90 * k, 'violet', S_, n=6)
def heap(g, x, z, r, h, y=0.): g.drum(F, (x, y - 2, z), r, r * .3, h, 'step', S, n=9)
# ---------------------------------------------------------------- the five parts of it
def cavern(g):
    flat(g, [CAVERN, rect(PIT[0] - CAGE - 6, PIT[1] - CAGE - 6, PIT[0] + CAGE + 6, PIT[1] + CAGE + 6)], 0, 'floor'); flat(g, [CAVERN], HIGH, 'rock', S_, False)
    walls(g, CAVERN, 0, HIGH, [(1, 900, HALF, 0, HEAD), (1, 900, HALF, OVER, HEAD), (3, 600, HALF, 0, HEAD), (7, 600, HALF, 0, HEAD), (5, 900, 90, OVER, 180)])
    g.drum(F, (0, 0, 0), 124, 124, 2.4, 'iron', 'stone', n=24)
    for (x, y, z), a in ((TRACKS['north'][-1], 0), (TRACKS['east'][-1], 1), (TRACKS['west'][-1], -1)): x, z = x + 82 * a, z - 82 * (a == 0); box(g, x - (8 if a else 46), y, z - (46 if a else 8), x + (8 if a else 46), y + 42, z + (46 if a else 8), 'wood', S_)          # what stops it
    for k, P in TRACKS.items(): rails(g, P); bore(g, [dict(north=(0, 0, -950), east=(1300, 0, 0), west=(-1300, 0, 0))[k]] + P[1:-1])
    # the balcony, and down from it
    box(g, -270, OVER - 34, 770, 270, OVER, 952, 'planks', 'wood', top='planks'); [box(g, x - 14, 0, 784, x + 14, OVER - 34, 812, 'wood') for x in (-240, 0, 240)]; rail(g, (-270, OVER, 772), (-74, OVER, 772)); rail(g, (74, OVER, 772), (270, OVER, 772)); rail(g, (-268, OVER, 770), (-268, OVER, 950)); rail(g, (268, OVER, 770), (268, OVER, 812))
    slope(g, (270, OVER, 880), (720, 210, 880), 68, rail=(-1,)); box(g, 720, 190, 780, 880, 210, 950, 'planks', 'wood', top='planks'); rail(g, (720, 210, 782), (732, 210, 782)); rail(g, (878, 210, 782), (878, 210, 950)); slope(g, (802, 210, 782), (802, 0, 330), 68); [box(g, x - 10, 0, z - 10, x + 10, 190, z + 10, 'wood') for x, z in ((736, 796), (864, 796), (736, 934))]
    # the trestle, and what's missing of it
    for z0, z1 in ((-952, GAP[0]), (GAP[1], 772)):
        box(g, -74, OVER - 24, z0, 74, OVER, z1, 'planks', 'wood', top='planks'); [rail(g, (e * 72, OVER, z0), (e * 72, OVER, z1)) for e in (-1, 1)]; rails(g, [(0, OVER, z0), (0, OVER, z1)], 2.)
    for z in (-820, -580, -340, -170, 450, 660):
        [box(g, e * 112 - 13, 0, z - 13, e * 112 + 13, OVER - 24, z + 13, 'wood') for e in (-1, 1)]; box(g, -125, OVER - 48, z - 14, 125, OVER - 24, z + 14, 'wood')
    # the cage's shaft, the frame over it, and the three wheels that would move it
    x, z = PIT; k = CAGE + 6; [box(g, x + a * (k + 16) - 16, 0, z + b * (k + 16) - 16, x + a * (k + 16) + 16, 700, z + b * (k + 16) + 16, 'iron') for a in (-1, 1) for b in (-1, 1)]; box(g, x - k - 40, 700, z - k - 40, x + k + 40, 730, z + k + 40, 'iron'); [box(g, x + a * (k + 8) - 5, 0, z - k, x + a * (k + 8) + 5, 50, z + k, 'iron') for a in (-1, 1)]; box(g, x - k, 0, z - k - 13, x + k, 50, z - k - 3, 'iron')
    walls(g, rect(x - k, z - k, x + k, z + k), DEEP_TOP, 0)
    for a in (-1, 1): box(g, x + a * (k + 18) - 6, 0, z + k + 20, x + a * (k + 18) + 6, 60, z + k + 120, 'iron')
    for x, z, n in ((-560, 420, 4), (640, -640, 5), (1060, 260, 3)): tower(g, x, z, 90, n)
    for x, z, q, s in ((-1090, 430, 1.5, 1), (-260, -850, 1.1, 2), (960, -600, 1.7, 3), (420, 780, 1.2, 4), (-420, 850, 1.3, 5), (1180, -330, 1.1, 6)): stones(g, x, z, 0, q, s)
    for x, z, r, h in ((430, 330, 130, 90), (560, 180, 90, 60), (-330, 560, 120, 80), (330, -380, 110, 74), (-1020, 200, 120, 90)): heap(g, x, z, r, h)
def lamps(g):
    x0, z0, x1, z1 = LAMPS; R = rect(x0, z0, x1, z1); flat(g, [R], OVER, 'floor'); flat(g, [R], OVER + 300, 'rock', S_, False); walls(g, R, OVER, OVER + 300, [(0, -x0, 90, OVER, 180), (2, x1, 90, OVER, 180)]); bore(g, [(0, OVER, z0), (0, OVER, 950)], 90, 180); bore(g, [(0, OVER, z1), (0, OVER, z1 + 330)], 90, 180, 'house'); g.quad(F(-90, OVER, z1 + 330), F(90, OVER, z1 + 330), F(90, OVER + 180, z1 + 330), F(-90, OVER + 180, z1 + 330), (0, 0, -1), 'black', S_)
    box(g, -300, OVER, 1300, -200, OVER + 46, 1560, 'house', top='planks'); box(g, 230, OVER, 1240, 300, OVER + 150, 1600, 'wood')
def spill(g):
    y0, y1 = ROPE; flat(g, [SPILL], y0, 'floor'); flat(g, [SPILL], y1, 'rock', S_, False); walls(g, SPILL, y0, y1, [(3, 450, HALF, EAST, HEAD)])
    box(g, -2250, y0, -460, -1999, EAST, 160, 'rock', top='floor', bare=('bottom',)); box(g, -3301, y0, -460, -3030, WEST, 160, 'rock', top='floor', bare=('bottom',)); box(g, -2210, y0, 160, -1980, EAST, 380, 'rock', top='floor', bare=('bottom',)); slope(g, (-2950, y0, 310), (-2210, EAST, 310), 62, 20)
    for x in (-2310, -2970):          # the two frames the rope runs round
        for z in (-470, 170): box(g, x - 14, y0, z - 14, x + 14, 420, z + 14, 'wood')
        box(g, x - 18, 420, -500, x + 18, 446, 200, 'wood')
    P = curve(ROPEWAY + ROPEWAY[:1], 150); P = P + [0, 262, 0]; [g.quad(a, b, b + [0, 5, 0], a + [0, 5, 0], np.cross(b - a, (0, 1, 0)) * e, 'iron') for a, b in zip(P, P[1:]) if np.linalg.norm(b - a) > 1 for e in (-1, 1)]
    for x, z, r, h in ((-2600, -700, 170, 120), (-2500, 60, 130, 90), (-2850, -150, 150, 110)): heap(g, x, z, r, h, y0)
    stones(g, -3110, 40, WEST, .9, 7); stones(g, -2450, -760, y0, 1.6, 8); stones(g, -3130, -620, y0, 1.8, 9)
def crushers(g):
    x0, z0, x1, z1 = CRUSH; R = rect(x0, z0, x1, z1); a, b = -2380., -1640.; low = -140.; walls(g, R, low, BELT + 460, [(2, x1, HALF, BELT, HEAD)]); flat(g, [R], BELT + 460, 'rock', S_, False)
    flat(g, [rect(x0, b, x1, z1)], BELT, 'floor'); flat(g, [rect(x0, z0, x1, a)], BELT, 'floor'); flat(g, [rect(x0, a, x1, b)], low, 'floor'); [g.quad(F(x0, low, z), F(x1, low, z), F(x1, BELT, z), F(x0, BELT, z), (0, 0, e), 'rock', S_) for z, e in ((a, 1), (b, -1))]
    box(g, -84, BELT - 30, a - 2, 84, BELT, b + 2, 'iron', 'stone', top='planks'); [box(g, e * 60 - 12, low, z - 12, e * 60 + 12, BELT - 30, z + 12, 'iron') for e in (-1, 1) for z in (-2290, -2100, -1900, -1700)]
    slope(g, (370, low, -2300), (370, BELT, b), 62, 14)
    for z in PRESS: [box(g, e * 150 - 22, low, z - 26, e * 150 + 22, BELT + 460, z + 26, 'iron') for e in (-1, 1)]; box(g, -172, BELT + 400, z - 40, 172, BELT + 460, z + 40, 'iron')
    for x, z, r, h in ((-300, -1950, 110, 100), (-280, -2230, 90, 70)): heap(g, x, z, r, h, low)
    heap(g, -300, -2600, 110, 80, BELT); stones(g, 330, -2620, BELT, 1.1, 10)
def workings(g):
    """they took the ore from between the pillars, and then began on the pillars"""
    x0, z0, x1, z1 = OLD; R = rect(x0, z0, x1, z1); y, h = OLD_Y, OLD_H; flat(g, [R], y, 'floor'); flat(g, [R], y + h, 'rock', S_, False); walls(g, R, y, y + h, [(3, z1 - 150, HALF, y, HEAD), (0, 150, 70, y, HEAD)])
    for x, z, a, b in PILLARS: box(g, x - a, y, z - b, x + a, y + h, z + b, 'rock', S_)
    for a, b, c, d in FALLS: box(g, a, y, b, c, y + h, d, 'step', S_)
    stones(g, 3190, 690, y, .8, 11); bore(g, ROUND, 70, HEAD)
def deep_loop(n=20): x, z = DEEP_AT; return [(float(x + DEEP_R * np.cos(a)), float(z + DEEP_R * np.sin(a))) for a in np.arange(n) * 2 * np.pi / n + np.pi / n]
def deep(g):
    x, z = DEEP_AT; L = deep_loop(); flat(g, [L], DEEP, 'floor'); k = CAGE + 6; flat(g, [L, rect(PIT[0] - k, PIT[1] - k, PIT[0] + k, PIT[1] + k)], DEEP_TOP, 'rock', S_, False); walls(g, L, DEEP, DEEP_TOP)
    # the hollow stone, open to the north, and the place in its middle
    A = np.radians(np.linspace(OPEN, 360 - OPEN, 19)); o, i = SHELL; H = 200.; p = lambda a, q, y: F(x + np.sin(a) * q, DEEP + y, z + 60 - np.cos(a) * q)
    for a, b in zip(A, A[1:]): m = p((a + b) / 2, 1, 0) - p(0, 0, 0); g.quad(p(a, o, 0), p(b, o, 0), p(b, o * .8, H), p(a, o * .8, H), m, 'house', S_); g.quad(p(a, i, 0), p(b, i, 0), p(b, i * .8, H), p(a, i * .8, H), -m, 'violet', S_); g.quad(p(a, i * .8, H), p(b, i * .8, H), p(b, o * .8, H), p(a, o * .8, H), (0, 1, 0), 'house', S_)
    for a, s in ((A[0], -1), (A[-1], 1)): g.quad(p(a, i, 0), p(a, o, 0), p(a, o * .8, H), p(a, i * .8, H), F(np.cos(a), 0, np.sin(a)) * s, 'house', S_)
    g.drum(F, (x, DEEP, z + 60), 46, 38, 26, 'violet', S, n=9); [g.drum(F, (x + 420 * np.sin(a), DEEP, z + 60 - 420 * np.cos(a)), 50, 30, 210, 'violet', S_, n=8) for a in ROUND_IT]
def build(): g = W.Grey(); [f(g) for f in (cavern, lamps, spill, crushers, workings, deep)]; return g
# ---------------------------------------------------------------- what moves, what's seen, who's there
def tint(P):
    """each part has a colour of its own, faintly, so that one knows where one is"""
    c = np.tile(v3(.86, .82, .86), (len(P), 1)); x, y, z = P.T; c[x < -1310] = (.74, .86, .94); c[z < -1345] = (.98, .80, .68); c[x > 1310] = (.82, .92, .74); c[(z > 955)] = (1., .90, .66); c[y < -420] = (.90, .66, .72); return c
def light(P, N, L): return tint(P) * np.clip(.62 + .30 * N[:, 1] + .16 * N[:, 0] - .10 * N[:, 2], .18, 1)[:, None]
def moving():
    """the models of what moves: name, and a function that builds it round nought"""
    def truck(g): box(g, -48, 0, -68, 48, 16, 68, 'iron', 'wood', top='planks'); [box(g, e * 48 - 3, 16, -68, e * 48 + 3, 22, 68, 'iron', None) for e in (-1, 1)]
    def bucket(g): box(g, -56, -20, -56, 56, 0, 56, 'iron', 'wood', top='planks'); [box(g, a * 50 - 3, 0, b * 50 - 3, a * 50 + 3, 130, b * 50 + 3, 'iron', None) for a in (-1, 1) for b in (-1, 1)]; box(g, -56, 130, -56, 56, 138, 56, 'iron', None); box(g, -3, 138, -3, 3, 262, 3, 'iron', None)
    def press(g): box(g, -108, 0, -62, 108, 210, 62, 'step', S_); box(g, -30, 210, -30, 30, 420, 30, 'iron', None)
    def cage(g): k = CAGE; box(g, -k, -18, -k, k, 0, k, 'iron', 'wood', top='planks'); [box(g, a * (k - 6) - 5, 0, b * (k - 6) - 5, a * (k - 6) + 5, 170, b * (k - 6) + 5, 'iron', S_) for a in (-1, 1) for b in (-1, 1)]; box(g, -k, 170, -k, k, 180, k, 'iron', None)
    def bridge(g): L = (GAP[1] - GAP[0]) / 2 + 14; box(g, -58, -10, -L, 58, 5, L, 'planks', 'wood', top='planks')
    def lever(g): g.drum(F, (0, 0, 0), 22, 18, 14, 'iron', None, n=8); box(g, -5, 10, -5, 5, 74, 5, 'wood', None); g.drum(F, (0, 72, 0), 11, 11, 18, 'glow', None, n=8)
    def drive(g): box(g, -14, 0, -36, 14, 80, -12, 'wood', None)
    def wheel(g): g.drum(F, (0, 0, -12), 66, 66, 24, 'iron', None, n=14, axis='z'); [box(g, -5 + 40 * np.cos(a), -5 + 40 * np.sin(a), 10, 5 + 40 * np.cos(a), 5 + 40 * np.sin(a), 20, 'glow', None) for a in np.arange(4) * np.pi / 2]
    def great(g): g.drum(F, (0, 0, -14), 108, 108, 28, 'iron', None, n=18, axis='z'); [box(g, 70 * np.cos(a) - 14, 70 * np.sin(a) - 14, 14, 70 * np.cos(a) + 14, 70 * np.sin(a) + 14, 26, 'glow', None) for a in np.arange(3) * 2 * np.pi / 3]
    return dict(truck=truck, bucket=bucket, press=press, cage=cage, bridge=bridge, lever=lever, drive=drive, wheel=wheel, great=great)
def solid_(o, g):
    """what of a moving thing is stood on or bumped into"""
    for P, uv, m, mat, solid, draw, _ in g.q: solid and o.add('solid_' + solid, P, [(0, 1, 2), (0, 2, 3)], solid=solid)
def models():
    import place; k = {**W.pics(), **violet()}
    for n, f in moving().items():
        o = place.own('takings_' + n); g = W.Grey(); f(g); D = {}
        for P, uv, m, mat, solid, draw, _ in g.q:
            if mat not in D: o.mat(mat, k[mat]); D[mat] = 1
            T = [(0, 1, 2), (0, 2, 3)]; o.add('seen_' + mat, P, T, uv / 64, 1. if mat == 'glow' else float(.62 + .30 * m[1] + .12 * m[0]), mat)
        solid_(o, g); o.save('takings_' + n, (0, 0, 0), rim=(0., 0.))
def violet(): return dict(violet=(np.clip(np.array([.62, .34, .86]) * (W.pics()['step'] / 255.)[..., :1] * 1.35, 0, 1) * 255).astype(np.uint8))
TURNING = os.path.join(KEEP, 'takings_turning.json')
def shape():
    """what's seen, from mines.py, and what Link walks on, from here"""
    to = os.path.join(WORLD, 'places', PART, 'model')
    if os.environ.get('GREY'): json.dump([], open(TURNING, 'w')); models(); return grey()
    import mines, place; from land import Level
    s = mines.whole(); s.paint(); o = Level(to); s.pack(o, [i for i, c in enumerate(s.charts) if not c[3].startswith('model:')]); s.flows(o); W.solids(o, s.grey)
    for P, f in s.boxes:
        for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): q = P[a]; n = np.cross(q[1] - q[0], q[2] - q[0]); q = q if n @ (q.mean(0) - P.mean(0)) > 0 else q[::-1]; o.add('boxes', q, [[0, 1, 2], [0, 2, 3]], solid=f)
    json.dump(place.doors(s, of='takings_'), open(TURNING, 'w')); o.save(PART, (0, OVER + 4, 1640), scene='spot00', theme='kokiri')
    for n, f in moving().items(): D = place.own('takings_' + n); at, turn = s.moving['takings_' + n]; s.pack(D, [i for i, c in enumerate(s.charts) if c[3] == 'model:takings_' + n], at, -turn); g = W.Grey(); f(g); solid_(D, g); D.save('takings_' + n, (0, 0, 0), rim=(0., 0.))
    print('  solid points', len(o.points), 'drawn triangles', sum(len(x) for q in o.objs.values() if q.get('render', True) for x in q['tris']), flush=True)
def grey(): sketch.save(os.path.join(WORLD, 'places', PART, 'model'), PART, build(), (0, OVER + 4, 1640), light, more=violet())
FOLK = [('lode', (-960, 0, 300), 60, ("Hush. This one's nearly talking.",)), ('haul', (250, 0, 420), 200, ("Up it goes. Down I go.\n\nUp it goes.",)), ('grit', (560, 0, -160), 300, ("I dig there. He digs here.\n\nWe've never met in the middle.",)), ('hobnail', (150, OVER, 1420), 200, ("In? Fine. Everybody goes in.\n\nOut is the hard one.",)), ('quarry', (-1110, 0, -230), 90, ("The cage? It doesn't run.\n\nThree wheels turn it. None of\nthem do. So.",)),
    ('sledge', (884, 0, -524), 45, ("Big one, small ones.\n\nThat's the work.",)), ('rove', (-1000, 0, 380), 241, ("She sings when you hit her right.\n\nThat wasn't it.",)), ('grit', (-300, 0, -560), 180, ("Empty that way. Full this way.\n\nOr was it.",), [(-300, 0, -120)]), ('grit', (860, 0, -120), 90, ("Mind the truck. It doesn't mind\nyou.",), [(1140, 0, -120)]),
    ('slice', (-312, -140, -1750), 270, ("It has to be dry before it's\ncrushed. Don't ask me why.\n\nI asked. They hit me.",)), ('scarp', (-3230, WEST, -340), 90, ("It snows in here. Only there.\n\nWe throw rocks at it.",)), ('pebble', (3050, OLD_Y, 610), 280, ("I'm not lost.\n\nI've been here since breakfast.\nThat's not lost, that's living\nhere.",)), ('lode', (-590, DEEP, -140), 215, ("Shh.\n\nWe hit her once, and she opened.\nNobody's hit her since.",))]
def write():
    begin(); r1 = lambda p: [round(float(v), 1) for v in p]; import creatures, place; T = json.load(open(TURNING)) if os.path.exists(TURNING) else []; sys.path[:0] = [os.path.join(SHOP, 'creatures', d) for d in ('craft', 'designs')]; c = creatures.creatures(*sorted({f[0] for f in FOLK})); from hold_folk import HITS, FRAMES; late = np.random.default_rng(4); paths = {}
    for n, (who, p, d, says, *walk) in enumerate(FOLK):
        v, st = dict(says=list(says)), {}
        if who in place.WORK: snd, does, ahead, high, size = place.WORK[who]; v.update(watches=None, hits=list(HITS.get(who, ())), long=FRAMES[who], sound=snd, late=round(float(late.uniform(0, 3)), 2), fixed=who in place.FIXED or None, heard=520); st['script'] = 'work'; does and v.update(does=does, ahead=ahead, high=high, size=size)
        if walk: v.update(walks=88, watches=None)
        c(T, who, (0, 0, 0), d, scale=1., name=f'{who}_{n}', friend='friend' in c.known[who], values=v, **st); T[-1]['at'] = r1(p + v3(0, 1, 0))
        if walk: q = [r1(v3(*w) + [0, 1, 0]) for w in (p, *walk[0])]; paths[f'{who}_{n}'] = q + q[-2:0:-1]; T[-1]['settings']['path'] = f'{who}_{n}'
    G = lambda id, model, at, f=0., script=None, **v: T.append(dict(id=id, prefab='scripted/ground', at=r1(at), facing=f, settings=dict(script=script or model, model='own/takings_' + model, shape='own/takings_' + model, scale=1., remembered=False, values=v)))
    M = lambda id, model, at, f=0., script=None, radius=0, height=0, **v: T.append(dict(id=id, prefab='scripted/figure', at=r1(at), facing=f, settings=dict(script=script or model, model='own/takings_' + model, scale=1., radius=radius, height=height, stands=False, shadow=0, remembered=False, values=v)))
    G('truck', 'truck', (0, 3, 0), lever='lever.count', pace=330, tracks=[[r1(p + [0, 3, 0]) for p in curve(TRACKS[k])] for k in ('north', 'east', 'west')]); M('lever', 'lever', (170, 0, 170), 45, radius=22, height=90)
    L = [r1(p) for p in curve(ROPEWAY + ROPEWAY[:1], 150)]; [G(f'bucket_{i}', 'bucket', L[0], track=L, first=i / BUCKETS, pace=95) for i in range(BUCKETS)]
    for i, z in enumerate(PRESS): G(f'press_{i}', 'press', (0, BELT, z), lift=175, long=3.0, late=i, wide=[108, 62])
    for k, (x, y, z, f) in DRIVES.items(): M('drive_' + k, 'drive', (x, y, z), f, radius=46, height=140); M('wheel_' + k, 'wheel', (x, y + 74, z), f, script='great', of=f'drive_{k}.on', most=5)
    for i, k in enumerate(DRIVES): M('great_' + k, 'great', GREAT[i], 180, of=f'drive_{k}.on')
    G('cage', 'cage', (*PIT[:1], 0, PIT[1]), script='hoist', high=0, low=DEEP, pace=230, needs=' and '.join(f'drive_{k}.on' for k in DRIVES)); G('bridge', 'bridge', (0, OVER + 6, (GAP[0] + GAP[1]) / 2 + 360), of='pusher.on', to=(GAP[0] + GAP[1]) / 2); M('pusher', 'lever', (52, OVER, GAP[0] - 30), 0, script='switch_', radius=20, height=90)
    T += [dict(id='out', prefab='exits/box', at=[0, OVER, LAMPS[3] + 250], facing=180, settings=dict(to='column.takings', size=[180, 300, 60])), dict(id='hum', prefab='sounds/everywhere', at=[0, 0, 0], settings=dict(what='deep_hum'))]
    sp = {n: dict(at=r1(v3(x, y + 4, z)), facing=f) for n, (x, y, z, f) in dict(gate=(0, OVER, LAMPS[3] - 60, 0), balcony=(0, OVER, 860, 0), floor=(0, 0, 330, 0), ropeway=(-2130, EAST, 60, 270), west=(-3110, WEST, -240, 90), crushers=(150, BELT, -1420, 0), north=(120, BELT, -2560, 180), workings=(2100, OLD_Y, 270, 90), east=(3090, OLD_Y, -440, 180), trestle=(0, OVER, -880, 180), deep=(PIT[0], DEEP, PIT[1] + 170, 180)).items()}; sp['gate']['walks_in'] = True; sp['gate']['at'][2] = LAMPS[3] + 120.
    json.dump(dict(like='death_mountain_trail', music='fire_temple', time_passes=False, haze='#0e0a14', spawns=sp, paths=paths, things=T), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1)
