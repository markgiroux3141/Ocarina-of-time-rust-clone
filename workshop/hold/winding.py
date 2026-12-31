"""The Winding in plain grey: four rings round a pit of fire, the column in its middle, and every way between them. H1 in BACKLOG.md.

The game's axes: x east, y up, z south. Bearings are degrees, 0 north, clockwise. Heights and widths are all here at the top, to be
turned while it's only grey; place.py puts Link and the lifts where these say."""
import os
import numpy as np
from land import Light, Level, noise
UP = 480.                                       # from one ring to the next
RING = {1: 1250., 2: 1630., 3: 2010., 4: 2390.}; WIDE = 380.; OUT = 2770.          # a ring's inner edge; how wide each is; the outermost wall
RC = {0: 700., 1: 640., 2: 580., 3: 520., 4: 460.}          # the column between two of its floors
GAL, STAIR = 230., 110.                         # how far a gallery stands out from the column under it; how wide the stairs are
CAP = 3000.; MOUTH = 3.2                        # where the outer wall ends; half the gate, in degrees
def level(k): return 360. + UP * (k - 1)        # rings 1 to 4, the column's galleries 1 to 4, and 5, its top
def edge(k): return RC[k - 1] + GAL             # a gallery's outer edge
BRIDGES = [(1, 70, 0), (1, 230, 0), (2, 0, 0), (2, 135, 0), (2, 250, 0), (3, 110, 0), (3, 290, 130), (4, 40, 0), (4, 200, 0)]          # ring, bearing, how wide the gap in it is
COLUMN = {1: 20., 2: 150., 3: 285., 4: 70.}     # where the stairs up from each gallery begin
WALL = [(1, 28., 1), (1, 215., -1), (2, 185., 1), (2, 325., -1), (3, 85., 1), (3, 320., 1)]          # ring, bearing of the stairs' foot, which way they climb
LADDERS = [(1, 130.), (2, 60.), (3, 145.)]; SCAFFOLD = (3, 250.)
LIFTS = {'lift_a': 172., 'lift_b': 188.}; LIFT_R, LIFT_W = 1010., 130.
FALLS = (14., 272.); CHUTE = 110.               # where fire falls from ring to ring, and how wide
RAILED = (1, 3); RAIL = 120.                    # rings with a track for carts, and how far in from the drop it runs
RUN = 830.                                      # how far any stairs go for one storey
def arc(k_r, run=RUN): return np.degrees(run / k_r)
def at(r, b, y=0.): a = np.radians(b); return np.stack(np.broadcast_arrays(r * np.sin(a), y, -r * np.cos(a)), -1).astype(float)
def stalls(i):
    """what's let into the column's wall on gallery i, clear of its stairs: bearings. (n + 2 i) % 8 says what the nth is: at 2 and 7 it's a gate (city.STALLS)"""
    s0 = COLUMN[i]; s1 = arc(RC[i] + 55); w = np.degrees(130 / RC[i]); free = 360 - s1 - 2 * w; m = int(free / (2.35 * w)); return [s0 + s1 + 1.6 * w + (free - 1.2 * w) * (j + .5) / m for j in range(m)]
def gates():
    """the ways into the column: {name: (gallery, bearing)}, d1a, d1b and d1c on the lowest"""
    return {f'd{i}{"abc"[n]}': (i, b % 360) for i in range(1, 5) for n, b in enumerate(b for j, b in enumerate(stalls(i)) if (j + 2 * i) % 8 in (2, 7))}
class Grey:
    """gathers faces; each is turned to look the way it's told"""
    def __init__(s): s.q, s.tags, s.tag = [], [], ''
    def quad(s, a, b, c, d, out, mat, solid=None, uv=None, draw=True, cut=170.):
        P = np.array([a, b, c, d], float); n = np.cross(P[1] - P[0], P[2] - P[0]) + np.cross(P[2] - P[0], P[3] - P[0]); l = np.linalg.norm(n)
        if l < 1e-6: return
        n /= l
        if uv is None:
            t = np.cross([0, 1., 0], n); t = np.array([1., 0, 0]) if np.linalg.norm(t) < .3 else t / np.linalg.norm(t); w = np.cross(n, t); uv = np.stack([P @ t, P @ w], 1)
        uv = np.array(uv, float)
        if n @ np.asarray(out, float) < 0: P, uv, n = P[::-1], uv[::-1], -n
        s.q.append((P, uv, n, mat, solid, draw, cut)); s.tags.append(s.tag)
    def box(s, f, lo, hi, mat, solid='wall', top=None, taper=0., bare=()):
        """f: a frame (x along the wall, y up, z out of it) as a function; taper: how much narrower its top is, each side"""
        (x0, y0, z0), (x1, y1, z1) = lo, hi; t = taper; B = [f(x, y0, z) for x, z in ((x0, z0), (x1, z0), (x1, z1), (x0, z1))]; T = [f(x, y1, z) for x, z in ((x0 + t, z0 + t), (x1 - t, z0 + t), (x1 - t, z1 - t), (x0 + t, z1 - t))]; m = np.mean(B + T, 0)
        for i, side in enumerate(('back', 'right', 'front', 'left')):
            j = (i + 1) % 4
            if side not in bare: s.quad(B[i], B[j], T[j], T[i], (B[i] + B[j]) / 2 - np.mean(B, 0), mat, solid)
        s.quad(*T, (0, 1, 0), top or mat, solid if solid in (None, 'wall_nograb') else 'stone'); 'bottom' in bare or s.quad(*B, (0, -1, 0), mat, solid)
    def drum(s, f, c, r0, r1, h, mat, solid='wall', n=12, cap=True, axis='y'):
        """a round piece standing at c, or lying along x or z"""
        c = np.array(c, float); a = np.linspace(0, 2 * np.pi, n + 1) + np.pi / n
        def p(r, t, y): u, v = r * np.cos(t), r * np.sin(t); q = c + dict(y=(u, y, v), x=(y, u, v), z=(u, v, y))[axis]; return f(*q)
        O, E = p(0, 0, 0), p(0, 0, h)
        for i in range(n):
            q = [p(r0, a[i], 0), p(r0, a[i + 1], 0), p(r1, a[i + 1], h), p(r1, a[i], h)]; s.quad(*q, np.mean(q, 0) - (O + E) / 2, mat, solid, uv=[(r0 * a[i], 0), (r0 * a[i + 1], 0), (r0 * a[i + 1], h), (r0 * a[i], h)])
            if cap and r1 > 1: s.quad(p(0, 0, h), p(r1, a[i], h), p(r1, a[i + 1], h), p(0, 0, h) + 1e-7, E - O, mat, solid)
            if cap and axis != 'y': s.quad(O, p(r0, a[i], 0), p(r0, a[i + 1], 0), O + 1e-7, O - E, mat, solid)
    # -------- round the middle
    def floor(s, r0, r1, b0, b1, y, mat, solid='stone', down=False, n=None, step=3.75, fall=0.):
        """a piece of a ring, from one bearing to another; fall: how much higher it is at its end"""
        b = np.linspace(b0, b1, n + 1 if n else max(2, int(np.ceil(abs(b1 - b0) / step)) + 1)); R = np.linspace(r0, r1, max(2, int(np.ceil(abs(r1 - r0) / 200)) + 1)); Y = y + fall * (b - b0) / (b1 - b0)
        for i in range(len(b) - 1):
            for p, q in zip(R, R[1:]): s.quad(at(p, b[i], Y[i]), at(q, b[i], Y[i]), at(q, b[i + 1], Y[i + 1]), at(p, b[i + 1], Y[i + 1]), (0, -1 if down else 1, 0), mat, solid)
    def wall(s, r, b0, b1, y0, y1, mat, solid='wall', inward=True, n=None, fall=0., foot=0., step=3.75, r1=None):
        """upright, r from the middle; inward: it looks at the column. fall, foot: how much higher its top and its bottom are at the end"""
        b = np.linspace(b0, b1, n + 1 if n else max(2, int(np.ceil(abs(b1 - b0) / step)) + 1)); t = (b - b0) / (b1 - b0); r1 = r if r1 is None else r1
        for i in range(len(b) - 1):
            m = at(1., (b[i] + b[i + 1]) / 2); lo = [y0 + foot * t[j] for j in (i, i + 1)]; hi = [y1 + fall * t[j] for j in (i, i + 1)]; k = max(1, round((max(hi) - min(lo)) / 240)); u = [r * np.radians(b[j]) for j in (i, i + 1)]
            for e in range(k):
                g = lambda j, w: lo[j] + (hi[j] - lo[j]) * w; w0, w1 = e / k, (e + 1) / k; R = lambda w: r + (r1 - r) * w; s.quad(at(R(w0), b[i], g(0, w0)), at(R(w0), b[i + 1], g(1, w0)), at(R(w1), b[i + 1], g(1, w1)), at(R(w1), b[i], g(0, w1)), -m if inward else m, mat, solid, uv=[(u[0], g(0, w0)), (u[1], g(1, w0)), (u[1], g(1, w1)), (u[0], g(0, w1))])
    def stairs(s, r0, r1, b0, b1, y, mat='step', under=None, rise=UP):
        """steps one sees, a slope one walks on. under: how thick; None: solid down to the floor"""
        n = 24; b = np.linspace(b0, b1, n + 1); h = rise / n; g = np.sign(b1 - b0); th = under
        s.floor(r0, r1, b0, b1, y, mat, 'stone', n=n, fall=rise); q = s.q[-n * max(1, int(np.ceil(abs(r1 - r0) / 200))):]; s.q[-len(q):] = [(*x[:5], False, x[6]) for x in q]
        for i in range(n):
            s.floor(r0, r1, b[i], b[i + 1], y + h * (i + 1), mat, None, n=1); a = at(r0, b[i], y + h * i), at(r1, b[i], y + h * i); s.quad(*a, a[1] + [0, h, 0], a[0] + [0, h, 0], at(1., b[i]) - at(1., b[i] + g), mat)
            for r, inw in ((r0, True), (r1, False)): s.wall(r, b[i], b[i + 1], y if th is None else y + h * i - th, y + h * (i + 1), 'house', None, inw, n=1, foot=0 if th is None else h)
        for r, inw in ((r0, True), (r1, False)): s.wall(r, b0, b1, y if th is None else y - th, y, 'house', 'wall_nograb', inw, n=n // 2, fall=rise, foot=0 if th is None else rise); k = len(range(n // 2)); s.q = [(*x[:5], False, x[6]) if x[4] == 'wall_nograb' and x[3] == 'house' else x for x in s.q]
        if th is not None: s.floor(r0, r1, b0, b1, y - th, 'house', 'stone', True, n=n // 2, fall=rise)
def frame(r, b, y):
    """standing at the foot of a wall, looking at the middle: x to the right as the bearings go, y up, z out"""
    a = np.radians(b); o = at(r, b, y); X, Z = np.array([np.cos(a), 0, np.sin(a)]), np.array([-np.sin(a), 0, np.cos(a)]); return lambda x, y_, z: o + X * x + [0, y_, 0] + Z * z
def flip(f): return lambda x, y, z: f(-x, y, -z)
def door(g, f, x, y, z, w=64., h=104.):
    """a frame of stone round the dark"""
    g.box(f, (x - w / 2 - 14, y, z - 10), (x - w / 2, y + h, z + 9), 'step', None); g.box(f, (x + w / 2, y, z - 10), (x + w / 2 + 14, y + h, z + 9), 'step', None); g.box(f, (x - w / 2 - 20, y + h, z - 10), (x + w / 2 + 20, y + h + 18, z + 12), 'step', None); g.quad(f(x - w / 2, y, z + 2), f(x + w / 2, y, z + 2), f(x + w / 2, y + h, z + 2), f(x - w / 2, y + h, z + 2), f(0, 0, 1) - f(0, 0, 0), 'black')
def window(g, f, x, y, z, w=34., h=40.): g.box(f, (x - w / 2 - 7, y - 9, z - 8), (x + w / 2 + 7, y, z + 8), 'step', None); g.quad(f(x - w / 2, y, z + 2), f(x + w / 2, y, z + 2), f(x + w / 2, y + h, z + 2), f(x - w / 2, y + h, z + 2), f(0, 0, 1) - f(0, 0, 0), 'glow')
SLAB_H = (150, 200, 260)
# ---------------------------------------------------------------- the ten kinds. Each: half its width in units, and what it is, built at the foot of its ring's wall
def cut(g, f, v=0):
    g.box(f, (-120, 0, -30), (-86, 250, 26), 'house'); g.box(f, (86, 0, -30), (120, 250, 26), 'house'); g.box(f, (-134, 250, -30), (134, 296, 40), 'house'); door(g, f, 0, 0, 14, 76, 124); [window(g, f, x, 170, 14) for x in (-44, 44)]
def slab(g, f, v=0): h = SLAB_H[v]; g.box(f, (-105, 0, -30), (105, h, 140), 'house', taper=8); g.box(f, (-126, h, -30), (126, h + 28, 162), 'step'); door(g, f, -30, 0, 138); window(g, f, 56, 70, 136)
def drums(g, f, v=0):
    g.drum(f, (0, 0, 78), 98, 94, 130, 'house', n=14); g.drum(f, (8, 130, 70), 82, 78, 110, 'house', n=14); v == 1 and g.drum(f, (0, 240, 66), 70, 66, 90, 'house', n=14); y = 330 if v == 1 else 240; g.drum(f, (8, y, 70), 92, 60, 26, 'step', n=14); door(g, f, 0, 0, 172); window(g, f, 8, 168, 148)
def stilts(g, f, v=0):
    """over the road, half of it out over the drop; Link walks under it, or up its ladder"""
    for x in (-95, 95):
        for z in (180, 368): g.box(f, (x - 9, 0, z - 9), (x + 9, 150, z + 9), 'wood', 'wood')
    g.box(f, (-120, 150, 160), (120, 164, 480), 'planks', 'wood', top='planks'); g.box(f, (-105, 164, 300), (105, 290, 470), 'wood', 'wood'); g.box(f, (-124, 290, 280), (124, 304, 492), 'planks', 'wood'); b = lambda x, y, z: f(-x, y, 300 - z); door(g, b, 0, 164, 0, 58, 92); ladder(g, lambda x, y, z: f(-x, y, 160 - z), 0, 164, 70)
    for x in (-100, 100): g.quad(f(x - 6, 0, 384), f(x + 6, 0, 384), f(x + 6, 150, 470), f(x - 6, 150, 470), (0, -1, 0), 'wood')
def cage(g, f, v=0):
    """on chains, out over the drop, with a plank to it"""
    z0, z1 = 460, 640; g.box(f, (-90, -14, z0), (90, 0, z1), 'iron', 'wood', top='planks'); g.box(f, (-34, -10, 372), (34, 0, z0 + 2), 'planks', 'wood', top='planks')
    for x in (-84, 84):
        for z in (z0 + 6, z1 - 6): g.box(f, (x - 5, 0, z - 5), (x + 5, 130, z + 5), 'iron')
    g.box(f, (-100, 130, z0 - 10), (100, 142, z1 + 10), 'iron'); g.box(f, (-84, 0, z1 - 12), (84, 60, z1 - 4), 'iron'); [g.box(f, (x - 3, 0, z0 + 8), (x + 3, 60, z1 - 8), 'iron') for x in (-84, 84)]; g.drum(f, (44, 0, z1 - 50), 24, 20, 62, 'house', n=8)
    g.box(f, (-13, 356, -40), (13, 384, 572), 'wood'); [g.box(f, (x - 4, 142, 546), (x + 4, 358, 554), 'iron', None) for x in (-8, 8)]
def boiler(g, f, v=0): g.drum(f, (-140, 96, 88), 92, 92, 280, 'iron', n=14, axis='x'); [g.box(f, (x - 14, 0, 10), (x + 14, 60, 166), 'house') for x in (-104, 104)]; g.drum(f, (86, 180, 88), 20, 20, 120, 'iron', n=8); door(g, f, 0, 0, 180, 60, 100); g.box(f, (-50, 0, 150), (50, 118, 178), 'iron')
def wheel(g, f, v=0):
    g.box(f, (-120, 0, -30), (40, 230, 140), 'house', taper=6); g.box(f, (-134, 230, -30), (54, 254, 158), 'step'); door(g, f, -44, 0, 138); window(g, f, -44, 160, 136); c = np.array([84, 196, 96.]); g.drum(f, (40, 196, 96), 14, 14, 76, 'iron', None, n=8, axis='x')
    for i in range(12):
        a, b = np.radians([30 * i, 30 * i + 30]); p = lambda t, r, x: f(x, c[1] + r * np.cos(t), c[2] + r * np.sin(t))
        for x, o in ((74, -1), (100, 1)): g.quad(p(a, 150, x), p(b, 150, x), p(b, 172, x), p(a, 172, x), f(o, 0, 0) - f(0, 0, 0), 'wood')
        for r, o in ((172, 1), (150, -1)): g.quad(p(a, r, 74), p(b, r, 74), p(b, r, 100), p(a, r, 100), (p((a + b) / 2, r, 87) - f(87, *c[1:])) * o, 'wood')
        if i % 2 == 0: [g.quad(p(a - .05, 10, x), p(a + .05, 10, x), p(a + .03, 152, x), p(a - .03, 152, x), f(o, 0, 0) - f(0, 0, 0), 'wood') for x, o in ((82, -1), (92, 1))]
def store(g, f, v=0):
    g.box(f, (-100, 0, -30), (100, 400, 150), 'house', taper=10); g.box(f, (-112, 400, -30), (112, 424, 160), 'step')
    for i in range(3): door(g, f, 0, 130 * i, 150 - 3.2 * i, 70, 92)
    for i in (1, 2): g.box(f, (-46, 130 * i - 10, 140), (46, 130 * i, 186), 'planks', 'wood'); g.box(f, (56, 130 * i + 104, 120), (66, 130 * i + 114, 216), 'wood', None); g.box(f, (59, 130 * i + 30, 206), (63, 130 * i + 104, 210), 'iron', None)
def barracks(g, f, v=0): g.box(f, (-205, 0, -40), (205, 124, 130), 'house', taper=6); g.box(f, (-220, 124, -40), (220, 146, 150), 'step'); [door(g, f, x, 0, 128, 60, 92) for x in (-130, 130)]; [g.drum(f, (x, 64, 126), 26, 18, 10, 'iron', None, n=8, axis='z') for x in (-60, 0, 60)]
def kiln(g, f, v=0):
    g.drum(f, (0, 0, 86), 104, 84, 120, 'house', n=14); g.drum(f, (0, 120, 86), 84, 40, 130, 'house', n=14); g.quad(f(-34, 14, 193), f(34, 14, 193), f(30, 74, 184), f(-30, 74, 184), f(0, 0, 1) - f(0, 0, 0), 'glow'); g.box(f, (-52, 0, 160), (52, 14, 200), 'step'); g.box(f, (-50, 74, 150), (50, 92, 196), 'step', None); [g.box(f, (s * 43 - 9, 14, 150), (s * 43 + 9, 74, 196), 'step', None) for s in (-1, 1)]
def scaf(g, f, v=0):
    """where the wall is still being cut: two floors of planks and the ladders up them"""
    for i, (z1, x) in enumerate(((116, 70), (64, -60))): y = 150 * (i + 1); g.box(f, (-130, y - 10, 4), (130, y, z1), 'planks', 'wood', top='planks'); q = (lambda z1: lambda a, b, c: f(a + x, b, c + z1))(z1); ladder(g, q, y - 150, y, 40)
    for x in (-124, 124): g.box(f, (x - 7, 0, 100), (x + 7, 300, 114), 'wood')
def yard(g, f, v=0):
    """a forge in the open: the hearth under its hood, the anvil before it"""
    g.box(f, (-116, 0, -10), (4, 62, 76), 'house'); g.box(f, (-124, 150, -10), (12, 270, 70), 'house', taper=14); g.box(f, (42, 0, 84), (92, 50, 118), 'iron'); g.box(f, (40, 0, 4), (124, 34, 44), 'iron')
def crane(g, f, v=0): g.box(f, (-20, 0, 96), (20, 340, 136), 'wood'); g.box(f, (-60, 0, 0), (60, 60, 60), 'house')
def pile(g, f, v=0): g.box(f, (-90, 0, -10), (90, 34, 96), 'house', taper=26)
KINDS = dict(scaf=(150, scaf), yard=(135, yard), crane=(75, crane), pile=(105, pile), cut=(140, cut), slab=(130, slab), drums=(105, drums), stilts=(130, stilts), cage=(105, cage), boiler=(150, boiler), wheel=(140, wheel), store=(115, store), barracks=(225, barracks), kiln=(110, kiln)); NAMES = dict(scaf='SCAFFOLD', yard='OPEN FORGE', crane='CRANE', pile='COAL HEAP', cut='CUT FRONT', slab='SLAB HOUSE', drums='DRUM HOUSE', stilts='STILT HOUSE', cage='HANGING HOUSE', boiler='BOILER HOUSE', wheel='WHEELHOUSE', store='STOREHOUSE', barracks='BARRACKS', kiln='KILN')
OVER = ('stilts', 'cage', 'crane')          # what stands on the drop's side as well
def ladder(g, f, y0, y1, w=48.):
    """f: at the foot of what it leans on. The second face is for going down"""
    h = w / 2; [g.box(f, (x - 3, y0, 1), (x + 3, y1 + 16, 9), 'wood', None) for x in (-h, h)]; [g.box(f, (-h, y, 3), (h, y + 5, 8), 'wood', None) for y in np.arange(y0 + 12, y1, 18.)]; o = f(0, 0, 1) - f(0, 0, 0)
    g.quad(f(-h, y0, 1.5), f(h, y0, 1.5), f(h, y1 + 15, 1.5), f(-h, y1 + 15, 1.5), o, 'black', 'ladder', draw=False, cut=9999); g.quad(f(-h, y1, -2.5), f(h, y1, -2.5), f(h, y1 + 20, -2.5), f(-h, y1 + 20, -2.5), -o, 'black', 'ladder_top', draw=False, cut=9999)
def scaffold(g, f):
    """two slopes of planks, one back over the other"""
    h, L, w = UP / 2, 420, 92
    for (z0, x0, x1, y) in ((104, -L / 2, L / 2, 0), (4, L / 2, -L / 2, h)):
        z1 = z0 + w; a = [f(x0, y, z0), f(x0, y, z1), f(x1, y + h, z1), f(x1, y + h, z0)]; g.quad(*a, (0, 1, 0), 'planks', 'planks'); g.quad(*[p - [0, 10, 0] for p in a], (0, -1, 0), 'planks', 'stone')
        for z, o in ((z0, -1), (z1, 1)): g.quad(f(x0, y - 10, z), f(x0, y, z), f(x1, y + h, z), f(x1, y + h - 10, z), f(0, 0, o) - f(0, 0, 0), 'wood')
    g.box(f, (L / 2, h - 10, 4), (L / 2 + 96, h, 196), 'planks', 'wood', top='planks'); g.box(f, (-L / 2 - 96, UP - 10, -30), (-L / 2, UP, 96), 'planks', 'wood', top='planks')
    for x in (-L / 2 - 90, 0, L / 2 + 90):
        for z in (200, ): g.box(f, (x - 7, 0, z), (x + 7, UP + 60 if x < 0 else h + 70 + (h if x == 0 else 0), z + 14), 'wood')
    g.box(f, (-L / 2 - 97, 0, 84), (-L / 2 - 83, UP, 96), 'wood')
def bridge(g, k, b, gap):
    y = level(k); r0, r1 = edge(k) - 3, RING[k] + 3; w = 60; f = frame(0, b, y); cuts = [(r0, r1)] if not gap else [(r0, (r0 + r1 - gap) / 2), ((r0 + r1 + gap) / 2, r1)]
    for a, c in cuts:
        g.box(f, (-w, -18, -c), (w, 0, -a), 'planks', 'wood', top='planks', bare=()); [g.box(f, (x - 5, -40, -c), (x + 5, -18, -a), 'wood', None) for x in (-w + 8, w - 8)]
        for r in (a + 14, c - 14): [g.box(f, (x - 7, -40, -r - 7), (x + 7, 56, -r + 7), 'wood') for x in (-w - 4, w + 4)]
# ---------------------------------------------------------------- where the houses go
def width(k, u): return np.degrees(u / (RING[k] + WIDE))
def taken(k):
    """[(bearing, half its width in degrees)]: stairs, ladders, the gate"""
    r = RING[k] + WIDE; T = [(b + d * (arc(r - 55) + width(k, 120)) / 2, (arc(r - 55) + width(k, 120)) / 2 + width(k, 60)) for q, b, d in WALL if q == k] + [(b, width(k, 90)) for q, b in LADDERS if q == k]
    T += [(b, width(k, CHUTE / 2 + 26)) for b in FALLS]
    if SCAFFOLD[0] == k: T.append((SCAFFOLD[1], width(k, 360)))
    if k == 4: T.append((180., width(k, 260)))
    if k > 1: T += [(b, width(k, 60)) for q, b in LADDERS if q == k - 1]          # where one steps off
    return T
def gap_(a, b): return abs((a - b + 180) % 360 - 180)
def houses():
    """every ring has every kind, no two alike side by side; those over the drop keep off bridges, stairs' ends and ladders"""
    out = []; order = ['slab', 'yard', 'cage', 'store', 'scaf', 'drums', 'pile', 'barracks', 'crane', 'cut', 'stilts', 'kiln', 'boiler', 'wheel']
    for k in RING:
        T = taken(k); r = RING[k]; drop = [(b, np.degrees(130 / r)) for q, b, _ in BRIDGES if q == k] + [(b, np.degrees(100 / r)) for b in FALLS]
        if k > 1: q_ = RING[k - 1] + WIDE; drop += [(b + d * arc(q_ - 55), np.degrees(230 / r)) for q, b, d in WALL if q == k - 1] + [(b, np.degrees(120 / r)) for q, b in LADDERS if q == k - 1] + ([(SCAFFOLD[1] - np.degrees(250 / r), np.degrees(200 / r))] if SCAFFOLD[0] == k - 1 else [])
        b = 0.; last = None; put = []; todo = list(np.roll(order, -4 * k)) * 2
        while b < 360:
            for n in todo:
                h = width(k, KINDS[n][0]); c = b + h
                if n == last or c + h > 360 or any(gap_(c, t) < h + w for t, w in T) or (n in OVER and any(gap_(c, t) < h + w for t, w in drop)): continue
                put.append((k, n, c)); todo.remove(n); last = n; b = c + h + width(k, 60 + 34 * (len(put) % 3)); break
            else: b += .5
            if not todo: todo = list(order)
        out += put
    return out
HOUSES = houses()
# whose doors open, and what's behind them (within.py): the ring, the kind, the how-manieth of its kind there. All the others are barred
INSIDE = {(4, 'slab', 1): 'hearth', (4, 'barracks', 1): 'bunks', (3, 'store', 1): 'stores', (3, 'boiler', 1): 'boiler', (4, 'wheel', 1): 'mill', (3, 'drums', 1): 'seer', (1, 'cut', 0): 'shrine', (2, 'stilts', 1): 'shack'}
# ---------------------------------------------------------------- all of it
def build():
    g = Grey(); n = 96; g.tag = 'rock'
    g.floor(0.01, 700, 0, 360, -30, 'lava', None, n=24); g.floor(640, 1300, 0, 360, -30, 'lava', 'void', n=n // 2)          # the fire
    for k, r in RING.items():
        y = level(k); g.wall(r, 0, 360, -60 if k == 1 else level(k - 1), y, 'rock', 'wall', n=n); g.floor(r, r + WIDE, 0, 360, y, 'floor', n=n)
    y = level(4); a = 180 - MOUTH, 180 + MOUTH; g.wall(OUT, a[1], a[0] + 360, y, CAP, 'rock', 'wall_nograb', n=n); g.wall(OUT, *a, y + 300, CAP, 'rock', 'wall_nograb', n=2); g.wall(OUT, 0, 360, CAP - 4, 3900, 'rock', None, n=n, r1=900); g.floor(0.01, 900, 0, 360, 3900, 'black', None, True, n=24)
    g.tag = 'gate'
    # the gate's passage; the Grin comes at its other end
    f = frame(OUT, 180, y); w = OUT * np.sin(np.radians(MOUTH)); q = [f(-w, 0, 5), f(w, 0, 5), f(w, 0, -620), f(-w, 0, -620)]; g.quad(*q, (0, 1, 0), 'floor', 'stone'); up = np.array([0, 300., 0]); g.quad(*[p + up for p in q], (0, -1, 0), 'rock', 'wall_nograb'); X = f(1, 0, 0) - f(0, 0, 0); g.quad(q[0], q[3], q[3] + up, q[0] + up, X, 'rock', 'wall_nograb'); g.quad(q[1], q[2], q[2] + up, q[1] + up, -X, 'rock', 'wall_nograb'); g.quad(q[2], q[3], q[3] + up, q[2] + up, f(0, 0, 1) - f(0, 0, 0), 'black', 'wall_nograb'); [g.box(f, (s * (w + 34) - 36, 0, -20), (s * (w + 34) + 36, 330, 46), 'house') for s in (-1, 1)]; g.box(f, (-w - 90, 300, -20), (w + 90, 366, 60), 'house')
    # the column
    g.tag = 'column'
    g.wall(RC[0], 0, 360, -60, level(1) - 30, 'house', 'wall', False, n=48)
    for i in range(1, 6):
        y = level(i); rb = RC[i - 1]; e = edge(i); ri = RC[i] if i < 5 else 0.01; y0 = y - 30
        g.tag = 'column'
        if i < 5: g.wall(RC[i], 0, 360, y, y + UP - 30, 'house', 'wall', False, n=48)
        if i == 1: g.floor(ri, e, 0, 360, y, 'floor', n=48); g.floor(rb, e, 0, 360, y0, 'house', 'stone', True, n=48)
        else:       # the hole over the stairs that come up here
            b1 = COLUMN[i - 1] + arc(rb + STAIR / 2); b0 = b1 - np.degrees(400 / (rb + STAIR / 2)); m = rb + STAIR
            g.floor(max(ri, 0.01), rb, b1 - 360, b1, y, 'floor', n=48) ; g.floor(m, e, b1 - 360, b1, y, 'floor', n=48); g.floor(m, e, b1 - 360, b1, y0, 'house', 'stone', True, n=48); g.floor(rb, m, b1 - 360, b0, y, 'floor', n=42); g.floor(rb, m, b1 - 360, b0, y0, 'house', 'stone', True, n=42); g.wall(m, b0, b1, y0, y, 'house', 'wall', True, n=8); g.wall(rb, b0, b1, y0, y, 'house', 'wall', False, n=8); h = [at(r, b0, v) for r, v in ((rb, y0), (m, y0), (m, y), (rb, y))]; g.quad(*h, at(1, b0 + 1) - at(1, b0), 'house', 'wall'); h = [at(r, b1, v) for r, v in ((rb, y0), (m, y0), (m, y - 1), (rb, y - 1))]; g.quad(*h, at(1, b1 + 1) - at(1, b1), 'house', 'wall')
        g.wall(e, 0, 360, y0, y, 'step', 'wall', False, n=48)
        for b in range(0, 360, 30): f = frame(rb, b + 11, y0); q = [f(-9, -90, 0), f(-9, 0, 0), f(-9, 0, -GAL + 20)]; [g.quad(p[0], p[1], p[2], p[2] + 1e-7, (at(1, b + 101) - at(1, b)) * o, 'house') for o, p in ((1, [v + (f(18, 0, 0) - f(0, 0, 0)) for v in q]), (-1, q))]; g.quad(f(-9, -90, 0), f(9, -90, 0), f(9, 0, -GAL + 20), f(-9, 0, -GAL + 20), (0, -1, 0), 'house')
        g.tag = 'winding'
        if i < 5: s0 = COLUMN[i]; g.stairs(RC[i], RC[i] + STAIR, s0, s0 + arc(RC[i] + STAIR / 2), y, under=26)
    g.tag = 'column'; g.drum(frame(0, 0, level(5)), (0, 0, 0), 250, 200, 560, 'house', 'wall_nograb', n=24); [g.box(frame(250, b, level(5)), (-26, 0, -60), (26, 190, 20), 'step') for b in range(0, 360, 45)]
    for i in range(1, 5):       # doors into it, clear of its stairs: what's inside is H4
        s0 = COLUMN[i]; s1 = s0 + arc(RC[i] + STAIR / 2)
        for b in range(0, 360, 15):
            t = (b + 7 * i - s0) % 360; free = 9 < t - (s1 - s0) and t < 351; f = flip(frame(RC[i], b + 7 * i, level(i)))
            if free and b % 45 == 0: door(g, f, 0, 0, 0, 84, 128)
            elif free and b % 45 == 30: window(g, f, 0, 150, 0, 40, 70)
            if b % 45 == 15 and (free or t < (s1 - s0) * .5): window(g, f, 0, 330, 0, 40, 60)
    # the ways
    g.tag = 'bridges'
    for k, b, gap in BRIDGES: bridge(g, k, b, gap)
    g.tag = 'stairs'
    for k, b, d in WALL:
        r = RING[k] + WIDE; e = b + d * arc(r - 55); g.stairs(r - STAIR, r, b, e, level(k)); l = e + d * width(k, 120); y = level(k + 1); g.floor(r - STAIR, r, e, l, y - .5, 'step', n=3); g.wall(r - STAIR, e, l, level(k), y - .5, 'house', 'wall', True, n=3); h = [at(q, l, v) for q, v in ((r - STAIR, level(k)), (r, level(k)), (r, y - .5), (r - STAIR, y - .5))]; g.quad(*h, at(1, l + d) - at(1, l), 'house', 'wall')
    g.tag = 'ladders'
    for k, b in LADDERS: ladder(g, frame((RING[k] + WIDE) - 2, b, level(k)), 0, UP)
    g.tag = 'scaffold'; scaffold(g, frame(RING[SCAFFOLD[0]] + WIDE, SCAFFOLD[1], level(SCAFFOLD[0])))
    g.tag = 'lifts'
    for b in LIFTS.values():
        f = flip(frame(0, b, 0)); [g.box(f, (x - 6, -60, LIFT_R - 8), (x + 6, level(5) + 260, LIFT_R + 8), 'iron', None) for x in (-LIFT_W / 2 - 14, LIFT_W / 2 + 14)]; g.box(f, (-LIFT_W / 2 - 26, level(5) + 260, LIFT_R - 14), (LIFT_W / 2 + 26, level(5) + 290, LIFT_R + 14), 'wood', None)
        for i in range(2, 6): g.box(f, (-58, level(i) - 18, edge(i) - 6), (58, level(i) - .5, LIFT_R - LIFT_W / 2 - 3), 'planks', 'wood', top='planks')
    g.tag = 'houses'
    for i, (k, n_, b) in enumerate(HOUSES): KINDS[n_][1](g, frame(RING[k] + WIDE, b, level(k)), i % 3)
    g.tag = 'falls'
    for k in (1, 2, 3, 4):
        for b in FALLS: g.box(frame(RING[k] + WIDE, b, level(k)), (-CHUTE / 2 - 14, 0, -20), (CHUTE / 2 + 14, 480, 34), 'house')          # nobody walks into it
    return g
def pics():
    """small pictures that repeat; every line in them is 32 units from the next, so sizes can be read off"""
    n = 64; r = np.random.default_rng(3); Y, X = np.mgrid[0:n, 0:n]
    def soft(k, s):
        a = np.random.default_rng(s).normal(size=(k, k)); i = np.arange(n) * k / n; j = i.astype(int); t = i - j; t = t * t * (3 - 2 * t); p = lambda u, v: a[np.ix_((j + u) % k, (j + v) % k)]; return (p(0, 0) * (1 - t)[:, None] + p(1, 0) * t[:, None]) * (1 - t) + (p(0, 1) * (1 - t)[:, None] + p(1, 1) * t[:, None]) * t
    grain = lambda s: .05 * soft(8, s) + .035 * soft(22, s + 1) + .02 * soft(64, s + 2); out = {}
    def put(k, col, v): out[k] = (np.clip(np.array(col)[None, None] * v[..., None], 0, 1) * 255).astype(np.uint8)
    line = lambda a, w=2: (a % 32 < w); put('rock', (.52, .50, .50), .95 + 2.0 * grain(1) - .14 * (np.abs((Y + 5 * soft(4, 9)) % 32) < 2)); put('floor', (.60, .58, .56), 1 + grain(5) - .16 * (line(X) | line(Y)))
    row = Y // 16; put('house', (.58, .60, .64), 1 + grain(8) + .05 * r.normal(size=(4, 2))[row, ((X + 16 * (row % 2)) // 32) % 2] - .18 * ((Y % 16 < 1) | ((X + 16 * (row % 2)) % 32 < 1))); put('step', (.72, .70, .66), 1 + grain(12)); w = X // 16
    put('planks', (.62, .46, .32), 1 + .8 * grain(15) + .06 * np.array([0, 1, -1, .4])[w] - .3 * (X % 16 < 1)); put('wood', (.50, .37, .26), 1 + 1.2 * np.repeat(grain(17)[:1], n, 0) + .3 * grain(18)); put('iron', (.40, .33, .31), 1 + 1.6 * grain(21)); put('black', (.05, .045, .05), 1 + grain(1)); put('glow', (1., .62, .22), 1 + grain(2)); v = np.clip(.55 + .30 * soft(5, 30) + .16 * soft(11, 31), 0, 1)[..., None]
    out['lava'] = (np.clip(np.where(v < .5, np.array([.35, .07, .03]) + v * 2 * np.array([.55, .16, .03]), np.array([.9, .23, .06]) + (v - .5) * 2 * np.array([.1, .55, .3])), 0, 1) * 255).astype(np.uint8); return out
def light(P, N, L):
    """what little day comes down from above, and the fire from below"""
    c = L.at(P, N, 20); r = np.maximum(np.hypot(P[:, 0], P[:, 2]), 1); i = -(P[:, [0, 2]] / r[:, None] * N[:, [0, 2]]).sum(1); f = np.clip(.42 - .5 * N[:, 1] + .28 * np.where(r < 950, -i, i), .06, 1) * np.exp(-np.clip(P[:, 1], 0, None) / 1500) * (.35 + .65 * np.clip(c.mean(1) * 1.6, 0, 1)); return np.clip(c * np.array([.92, .94, 1.]) + f[:, None] * np.array([1.0, .46, .17]) * .95, 0, 1)
def save(path):
    g = build(); T = []; P_, U_, N_, K_ = [], [], [], []
    for P, uv, n, mat, solid, draw, cut in g.q:
        flat = [(0, 1, 2), (0, 2, 3)]
        if draw and mat not in ('lava', 'black'): T += [P[list(t)] for t in flat]
    T = np.array(T); T = T[np.linalg.norm(np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]), axis=1) > .1]; L = Light(T, None, sun=(.1, 1., .05), sun_col=(0, 0, 0), sky_col=(.62, .66, .76), bounce=(.40, .38, .40)); o = Level(path); [o.mat(k, im, scroll=(1, 1) if k == 'lava' else None) for k, im in pics().items()]
    D = {}
    for P, uv, n, mat, solid, draw, cut in g.q:
        if not draw: continue
        a = max(1, int(np.ceil(max(np.linalg.norm(P[1] - P[0]), np.linalg.norm(P[2] - P[3])) / cut))); b = max(1, int(np.ceil(max(np.linalg.norm(P[3] - P[0]), np.linalg.norm(P[2] - P[1])) / cut))); s, t = np.meshgrid(np.linspace(0, 1, a + 1), np.linspace(0, 1, b + 1)); s, t = s.reshape(-1, 1), t.reshape(-1, 1); m = lambda Q: Q[0] * (1 - s) * (1 - t) + Q[1] * s * (1 - t) + Q[2] * s * t + Q[3] * (1 - s) * t; i = np.arange(a) + (a + 1) * np.arange(b)[:, None]; i = i.ravel(); F = np.concatenate([np.stack([i, i + 1, i + a + 2], 1), np.stack([i, i + a + 2, i + a + 1], 1)]); d = D.setdefault(mat, [[], [], [], [], 0]); V = m(P); d[0].append(V); d[1].append(m(uv) / 64); d[2].append(np.repeat(n[None], len(V), 0)); d[3].append(F + d[4]); d[4] += len(V)
    for mat, (V, U, N, F, _) in D.items():
        V, U, N, F = map(np.concatenate, (V, U, N, F)); q = V[F]; F = F[np.linalg.norm(np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]), axis=1) > .5]; C = np.ones((len(V), 3)) if mat in ('lava', 'glow') else light(V, N, L); o.add('grey_' + mat, V, F, U * (.25 if mat == 'lava' else 1), C, mat)
    solids(o, g)
    y = level(4); return o, (0, y + 4, OUT + 420)
def solids(o, g):
    """what Link walks on and bumps into"""
    H = {}; [H.setdefault(q[4], []).append(q[0]) for q in g.q if q[4]]
    for s, Q in H.items():
        V = np.concatenate(Q); i = np.arange(len(Q))[:, None] * 4; F = np.concatenate([i + [0, 1, 2], i + [0, 2, 3]]); q = V[F]; F = F[np.linalg.norm(np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]), axis=1) > .5]; o.add('solid_' + s, V, F, solid=s)
