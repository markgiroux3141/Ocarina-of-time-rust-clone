"""Rooms of boxes, measured, painted and lit, each face with a picture of its own. Units: the game's. x here is minus the game's x."""
import sys, os
from where import *
import lib; lib.S = 3
from lib import *
S = 3; DENS = .5
AX = {0: (2, 1), 1: (0, 2), 2: (0, 1)}      # a face across this axis: which axes its picture runs along and up
MERGE = {'wall', 'floor', 'ceil'}            # boxes of these that share a plane share a picture
BOX = []; LAMP = []; MARK = {}; ROOM = {}
def box(room, n, mat, *b, part=None, solid=True, draw=True):
    """part: what it's called when it shares pictures with others (wall, floor, ceil), or its own name"""
    BOX.append(dict(room=room, n=n, mat=mat, part=part or n, b=np.array([min(b[0], b[3]), min(b[1], b[4]), min(b[2], b[5]), max(b[0], b[3]), max(b[1], b[4]), max(b[2], b[5])], np.float32), solid=solid, draw=draw))
def lamp(x, y, z, col, r, power=1., size=5.): LAMP.append((np.array([x, y, z], np.float32), np.array(col, float) * power, float(r), size))
def room(n, **mood): ROOM[n] = dict(dict(amb=(.10, .11, .13), damp=.4, grime=.6, mold=.4, blood=0., crack=.6, worn=.5, gone=.5, water=None, pool=None, walk=None, seed=1), **mood)
T_ = 24
def hollow(r, x0, x1, y0, y1, z0, z1, wall, floor, ceil, holes=(), hole_floor=None, no=()):
    """a room: walls 24 thick with openings. holes: (side, a0, a1, y0, y1), side one of -x x -z z"""
    fl = [(x0 - T_, x1 + T_, z0 - T_, z1 + T_)]
    if hole_floor:
        a, b, c, d = hole_floor; fl = [(x0 - T_, x1 + T_, z0 - T_, c), (x0 - T_, x1 + T_, d, z1 + T_), (x0 - T_, a, c, d), (b, x1 + T_, c, d)]
    if 'floor' not in no:
        for i, (a, b, c, d) in enumerate(fl): box(r, f'floor{i}', floor, a, y0 - 90, c, b, y0, d, part='floor')
    if 'ceil' not in no: box(r, 'ceil', ceil, x0 - T_, y1, z0 - T_, x1 + T_, y1 + 24, z1 + T_, part='ceil')
    for side in ('-x', 'x', '-z', 'z'):
        if side in no: continue
        lo, hi = (z0, z1) if 'x' in side else (x0 - T_, x1 + T_); hs = sorted([h[1:] for h in holes if h[0] == side]); segs = []; at = lo
        for a0, a1, h0, h1 in hs:
            segs += [(at, a0, y0, y1), (a0, a1, h1, y1)]; at = a1
            if h0 > y0: segs.append((a0, a1, y0, h0))
        segs.append((at, hi, y0, y1))
        for i, (a, b, c, d) in enumerate(segs):
            if b - a < .1 or d - c < .1: continue
            k = dict([('-x', (x0 - T_, c, a, x0, d, b)), ('x', (x1, c, a, x1 + T_, d, b)), ('-z', (a, c, z0 - T_, b, d, z0)), ('z', (a, c, z1, b, d, z1 + T_))])[side]; box(r, f'wall{side}{i}', wall, *k, part='wall')
OCC = []        # what stands about that isn't a box, roughly: it throws shade and is never drawn
_A = {}
def near(lo, hi, pad, occ=True):
    if _A.get('n') != len(BOX): _A.update(n=len(BOX), a=np.array([b['b'] for b in BOX], np.float32).reshape(-1, 6))
    a = _A['a']; return [a[i] for i in np.nonzero((a[:, :3] < hi + pad).all(1) & (a[:, 3:] > lo - pad).all(1))[0]] + ([b for b in OCC if (b[:3] < hi + pad).all() and (b[3:] > lo - pad).all()] if occ else [])
def hit(O, D, BX, far=5000.):
    t = np.full(len(O), far, np.float32); I = 1 / np.where(np.abs(D) < 1e-7, 1e-7, D)
    for b in BX:
        a, c = (b[:3] - O) * I, (b[3:] - O) * I; n = np.minimum(a, c).max(-1); f = np.maximum(a, c).min(-1); m = (n < f) & (f > 0) & (n > 0) & (n < t); t[m] = n[m]
    return t
def solid(P, BX, e=.1):
    r = np.zeros(len(P), bool)
    for b in BX: r |= ((P > b[:3] - e) & (P < b[3:] + e)).all(1)
    return r
def key(b, ax, sg): return (b['room'], b['part'] if b['part'] in MERGE else b['n'], ax, sg, int(round(float(b['b'][ax + 3] if sg > 0 else b['b'][ax]))))
_K = {}
def members():
    if not _K:
        for b in BOX:
            for ax in range(3):
                for sg in (-1, 1): _K.setdefault(key(b, ax, sg), []).append(b)
    return _K
def plane(k):
    b = np.stack([m['b'] for m in members()[k]]); a, c = AX[k[2]]; return float(b[:, a].min()), float(b[:, a + 3].max()), float(b[:, c].min()), float(b[:, c + 3].max())
def cells(k):
    """the parts of a face that show"""
    ax, (a, c) = k[2], AX[k[2]]; own = members()[k]; p0, p1, q0, q1 = plane(k); C0 = k[4]; tch = [b['b'] for b in BOX if b['b'][ax] <= C0 + .6 and b['b'][ax + 3] >= C0 - .6 and b['b'][a] < p1 + 1 and b['b'][a + 3] > p0 - 1 and b['b'][c] < q1 + 1 and b['b'][c + 3] > q0 - 1]
    L = [sorted({float(lo), float(hi)} | {float(b[j]) for b in tch for j in (i, i + 3) if lo < b[j] < hi}) for i, lo, hi in ((a, p0, p1), (c, q0, q1))]; out = []
    for x0, x1 in zip(L[0], L[0][1:]):
        for y0, y1 in zip(L[1], L[1][1:]):
            p = np.zeros((1, 3), np.float32); p[0, a] = (x0 + x1) / 2; p[0, c] = (y0 + y1) / 2; i, o = p.copy(), p.copy(); i[0, ax] = C0 - k[3] * .5; o[0, ax] = C0 + k[3] * .5
            if solid(i, [b['b'] for b in own], 0)[0] and not solid(o, tch, 0)[0]: out.append((x0, x1, y0, y1))
    return out
def dome(N, n):
    """n directions over a surface, more of them straight out of it"""
    N = np.asarray(N, float); a = np.array([0, 1, 0.]) if abs(N[1]) < .9 else np.array([1., 0, 0]); u = np.cross(a, N); u /= np.linalg.norm(u); v = np.cross(N, u); i = np.arange(n) + .5; ph = i * 2.399963; z = np.sqrt(1 - i / n); s = np.sqrt(i / n)
    return (np.outer(s * np.cos(ph), u) + np.outer(s * np.sin(ph), v) + np.outer(z, N)).astype(np.float32)
def lamps_on(O, N, BX_, soft=4):
    """what the lamps give a set of points; N one normal or one each"""
    lo, hi = O.min(0), O.max(0); L = np.zeros((len(O), 3)); r = np.random.default_rng(3)
    for P, col, R, size in LAMP:
        if (np.maximum(np.maximum(lo - P, P - hi), 0) ** 2).sum() > (R * 3.4) ** 2: continue
        BX = near(np.minimum(lo, P), np.maximum(hi, P), 5)
        soft_ = 14 if size > 50 and soft > 1 else soft      # a window rather than a flame
        for j in range(soft_):
            d = P + (r.normal(0, size, 3) if soft > 1 else 0) - O; d = d.astype(np.float32); l = np.linalg.norm(d, axis=1); q = d / np.maximum(l, 1e-3)[:, None]; nd = np.clip((q * N).sum(-1) * .85 + .15, 0, 1); L += (nd * (hit(O, q, BX) > l - size * 2.2) / (1 + (l / R) ** 2) * np.clip(1 - (l / (R * 3.4)) ** 2, 0, 1) / soft_)[:, None] * col
    return L
def light_at(P, N, amb, n=20):
    """light at points of a thing that isn't a box"""
    P = np.asarray(P, np.float32); N = np.asarray(N, np.float32); O = P + N * 1.5; BX = near(O.min(0), O.max(0), 170); ao = np.zeros(len(P)); r = np.random.default_rng(1)
    D = r.normal(size=(n, 3)); D /= np.linalg.norm(D, axis=1)[:, None]
    for d in D:
        q = N + d * .95; q /= np.linalg.norm(q, axis=1)[:, None] + 1e-6; ao += np.minimum(hit(O, q.astype(np.float32), BX) / 150, 1) ** .6
    return lamps_on(O, N, None, 2) + (ao / n)[:, None] * np.array(amb) * (.75 + .25 * N[:, 1:2])
def full(a, w, h, order=1):
    y, x = np.mgrid[0:h, 0:w]; H, W = a.shape[:2]; c = [(y + .5) * H / h - .5, (x + .5) * W / w - .5]
    return map_coordinates(a.astype(np.float32), c, order=order, mode='nearest') if a.ndim == 2 else np.stack([map_coordinates(a[..., i].astype(np.float32), c, order=order, mode='nearest') for i in range(a.shape[2])], -1)
def measure(k):
    DENS = ROOM[k[0]].get('dens', globals()['DENS']); p0, p1, q0, q1 = plane(k); ax, (a, c) = k[2], AX[k[2]]; N = np.zeros(3, np.float32); N[ax] = k[3]; w, h = max(4, round((p1 - p0) * DENS)), max(4, round((q1 - q0) * DENS))
    def pts(w, h):
        u, v = np.meshgrid((np.arange(w) + .5) / w, (np.arange(h) + .5) / h); P = np.zeros((h * w, 3), np.float32); P[:, ax] = k[4]; P[:, a] = (p0 + u * (p1 - p0)).ravel(); P[:, c] = (q0 + v * (q1 - q0)).ravel() if ax == 1 else (q1 - v * (q1 - q0)).ravel(); return P
    W2, H2 = max(4, (w + 1) // 2), max(4, (h + 1) // 2); P = pts(W2, H2); O = P + N * .7; BX = near(P.min(0), P.max(0), 160); bad = solid(O, near(P.min(0), P.max(0), 3), 0); n = 64; ao, nr = np.zeros(len(P)), np.zeros(len(P))
    for d in dome(N, n): t = hit(O, np.broadcast_to(d, O.shape), BX); ao += np.minimum(t / 150, 1) ** .6; nr += np.minimum(t / 34, 1)
    L = lamps_on(O, N, None); R = lambda x: x.reshape((H2, W2) + x.shape[1:]); up1 = lambda x: full(R(x), w, h)
    # what's buried in another box would bleed its darkness: it takes its nearest neighbour's
    from scipy.ndimage import distance_transform_edt as edt
    if bad.any() and not bad.all(): i = edt(R(bad), return_distances=False, return_indices=True); fix = lambda x: R(x)[i[0], i[1]].reshape(x.shape)
    else: fix = lambda x: x
    ao, nr, L = fix(ao / n), fix(nr / n), fix(L); down = fix(hit(O, np.broadcast_to(np.array([0, -1, 0], np.float32), O.shape), BX, 400.)); top = fix(hit(O, np.broadcast_to(np.array([0, 1, 0], np.float32), O.shape), BX, 400.))
    P1 = pts(w, h); O1 = P1 + N * .7; BX = near(P1.min(0), P1.max(0), 45); T1 = np.zeros(3); T1[a] = 1; T2 = np.zeros(3); T2[c] = 1; pl = [(np.cos(x) * T1 + np.sin(x) * T2).astype(np.float32) for x in np.arange(8) * np.pi / 4]
    con = np.stack([hit(O1, np.broadcast_to(d, O1.shape), BX, 60.) for d in pl]); In = P1 - N * 1.5; vex = np.full((8, len(P1)), 40.)
    for j, d in enumerate(pl):
        for s_ in (24, 17, 11, 7, 4, 2): vex[j] = np.where(~solid(In + d * s_, BX), s_ - 1, vex[j])
    F = lambda x: x.reshape(h, w); m = dict(X=F(P1[:, 0]), Y=F(P1[:, 1]), Z=F(P1[:, 2]), ao=up1(ao), near=up1(nr), foot=up1(down), up=up1(top), dc=F(con.min(0)), dv=F(vex.min(0)), cax=F((np.stack([con[0], con[4], con[2], con[6]]).argmin(0) // 2)), vax=F((np.stack([vex[0], vex[4], vex[2], vex[6]]).argmin(0) // 2)))
    q = {n_: full(v, w * S, h * S, 0 if n_ in ('cax', 'vax') else 1) for n_, v in m.items()}; q.update(w=w, h=h, ext=(p0, p1, q0, q1), L=up1(L)); q['aol'] = m['ao']; return q
# ---------------------------------------------------------------- words to describe a place with
CAND = (1.0, .60, .24); COLD = (.42, .62, .60); SICK = (.55, .72, .38); RED = (1.0, .20, .12); WARM = (1.0, .74, .42)
SOLID = []      # what Link bumps into that's drawn otherwise: x0 y0 z0 x1 y1 z1
AIR_OF = []     # whose each of them is
AIR = []        # the hollow of each room, doorways and all: a face that doesn't look into one isn't drawn
CANDLES = []    # x, y, z, size, whether it burns
def solidbox(*b): SOLID.append(b)
def candle(x, y, z, s=1., lit=True, power=.62, r=62):
    CANDLES.append((x, y, z, s, lit))
    if lit: lamp(x, y + 13 * s + 4, z, CAND, r * s ** .5, power, 2.5)
def air(x0, y0, z0, x1, y1, z1): AIR_OF.append(list(ROOM)[-1]); AIR.append((x0, y0, z0, x1, y1, z1))
def hall(r, x0, x1, y0, y1, z0, z1, *a, holes=(), **k):
    hollow(r, x0, x1, y0, y1, z0, z1, *a, holes=holes, **k); air(x0, y0 - (60 if k.get('hole_floor') else 0), z0, x1, y1, z1)
    for s, a0, a1, h0, h1 in holes: air(*{'-x': (x0 - T_, h0, a0, x0, h1, a1), 'x': (x1, h0, a0, x1 + T_, h1, a1), '-z': (a0, h0, z0 - T_, a1, h1, z0), 'z': (a0, h0, z1, a1, h1, z1 + T_)}[s])
def wmark(r, side, at, *m): MARK.setdefault((r, 0 if 'x' in side else 2, 1 if side[0] == '-' else -1, at), []).extend(m)
def fmark(r, y, *m): MARK.setdefault((r, 1, 1, y), []).extend(m)
PRESS = {}      # what leans on a wall from behind, by face: (kind, along, up, size, how far out)
def press_(kind, a, b, s, d, A, B):
    """how far the wall is pushed out at (A, B)"""
    x, v = (A - a) / s, (B - b) / s; out = (np.abs(x) > .95) | (np.abs(v) > .95)
    if kind == 'face':
        X, V = x * 235, v * 262 + 160; g = lambda p, q, sa, sb: np.exp(-((X - p) / sa) ** 2 - ((V - q) / sb) ** 2); G = lambda p, q, sa, sb: g(p, q, sa, sb) + g(-p, q, sa, sb); w = np.interp(V, [-100, -40, 20, 90, 170, 250, 320, 370, 410], [60, 92, 116, 138, 156, 158, 140, 100, 30]); h = np.sqrt(np.maximum(1 - np.clip(np.abs(X) / w, 0, 1) ** 2.4, 0)) * np.interp(V, [-100, -60, 330, 410], [.2, .85, .95, .3]) * (V > -100) * (V < 410); m = np.hypot(X / 50, (V - 36) / 66); e = np.minimum(np.hypot((X - 68) / 40, (V - 226) / 32), np.hypot((X + 68) / 40, (V - 226) / 32)); h = h - .74 * sm(1.12, .62, m) + .13 * np.exp(-((m - 1.25) / .16) ** 2) - .60 * sm(1.15, .55, e) + .13 * G(68, 276, 50, 15) + .15 * G(106, 176, 32, 22) - .16 * G(112, 92, 24, 50) + .30 * np.exp(-(X / 21) ** 2) * sm(250, 165, V) * sm(122, 146, V); h = np.maximum(h, 0)
    else:
        X, V = x * 13, v * 15; cap = lambda ax, ay, bx, by, r: np.sqrt(np.maximum(1 - (np.hypot(X - ax - (bx - ax) * (u_ := np.clip(((X - ax) * (bx - ax) + (V - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2), 0, 1)), V - ay - (by - ay) * u_) / r) ** 2, 0)) * r / 4.6; h = np.maximum.reduce([cap(0, -5, 0, -1, 5.2)] + [cap(p * .85, 1, p * 1.45, q, 1.75) * 1.9 for p, q in ((-3.6, 9.5), (-1.25, 12.2), (1.2, 12.), (3.5, 9.2))] + [cap(3.5, -4, 8.6, 2.6, 1.9) * 1.8])
    e = sm(.95, .55, np.maximum(np.abs(x), np.abs(v))); return h * e * d
