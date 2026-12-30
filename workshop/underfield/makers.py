"""What makes a house, a tree, a bridge, a mushroom: each a mesh, a list of (points, normals, corners, uv, picture, tint)."""
from build import *
from mesh import tube, quad, move, lump, norm
from shape import *
from terrain import *
from land import Light
import land, pictures
PICTURES = tuple(pictures.PIC)
def picture(n, L): return pictures.make(n)
r_ = lambda s: np.random.default_rng(s)
def yaw(ms, a, c=(0, 0, 0), s=1.): return move(ms, c, a, s)         # +z turns to (sin a, cos a)
def box_(x0, y0, z0, x1, y1, z1, mat, per=(64., 32.), tint=1.):
    """a box, its picture's length along its longest side"""
    o = []; lo, hi = np.array([x0, y0, z0], float), np.array([x1, y1, z1], float); size = hi - lo
    for ax in range(3):
        a, b = [i for i in range(3) if i != ax]; a, b = (a, b) if size[a] >= size[b] else (b, a)
        for s in (0, 1):
            P = np.zeros((4, 3)); P[:, ax] = (lo, hi)[s][ax]; P[:, a] = [lo[a], hi[a], hi[a], lo[a]]; P[:, b] = [lo[b], lo[b], hi[b], hi[b]]; uv = np.stack([(P[:, a] - lo[a]) / per[0], (P[:, b] - lo[b]) / per[1]], -1); N = np.zeros(3); N[ax] = 2 * s - 1
            if np.dot(np.cross(P[1] - P[0], P[2] - P[0]), N) < 0: P, uv = P[::-1], uv[::-1]
            o += quad(P, uv, mat, tint)
    return o
def beam_(a, b, w, mat='beam', h=None, up_=(0, 1, 0)):
    """a beam from a to b"""
    a, b = np.array(a, float), np.array(b, float); h = h or w; L = np.linalg.norm(b - a); d = (b - a) / L; u = np.cross(up_, d); u = u / np.linalg.norm(u) if np.linalg.norm(u) > .05 else np.array([1., 0, 0]); v = np.cross(d, u); M = np.stack([u, v, d], 1); return [(V @ M.T + a, N @ M.T, F, U, m, t) for V, N, F, U, m, t in box_(-w / 2, -h / 2, 0, w / 2, h / 2, L, mat, (64., 12. if mat == 'beam' else 32.))]
def ring_tube(R, y, sides, mat, uv, base=0.): return tube([(0, y_ + base, 0) for y_ in y], np.array(R, float), sides, mat, uv, caps=False)
def turned(ms, k=None):
    """v runs down a picture, a tube's runs up"""
    return [(V, N, F, np.stack([U[..., 0], (k if k is not None else 1.) - U[..., 1]], -1), m, t) for V, N, F, U, m, t in ms]
def corners(ms): return np.concatenate([V[F] for V, N, F, *_ in ms]) if ms else np.zeros((0, 3, 3))
def spin(ms, th): return ms
# ---------------------------------------------------------------- houses
def drum(x, z, r, h, y=-20., sides=10): a = np.linspace(0, 2 * np.pi, sides + 1)[:-1]; V = np.array([[x + r * np.cos(q), y_, z + r * np.sin(q)] for y_ in (y, h) for q in a]); s = sides; F = [t for i in range(s) for t in ((i, s + i, s + (i + 1) % s), (i, s + (i + 1) % s, (i + 1) % s))] + [(s, s + i + 1, s + i) for i in range(1, s - 1)]; return V, np.array(F)
def pole(x, z, r, h, y):
    """a trunk to bump into: three sides, no top"""
    a = np.array([.3, 2.394, 4.489]); return np.array([[x + r * np.cos(q), y_, z + r * np.sin(q)] for y_ in (y, h) for q in a]), np.array([t for i in range(3) for t in ((i, 3 + i, 3 + (i + 1) % 3), (i, 3 + (i + 1) % 3, (i + 1) % 3))])
# ---------------------------------------------------------------- trees and what hangs in them
def blob(c, R, mat, seed, flat=.78, per=3): g = r_(seed); V, N, F, U, m, t = lump(g, R, 9, 7, mat, flat, .10)[0]; U = U * [per / 2., R / 60.]; return [(V + np.array(c), norm(V / [1, flat, 1]), F, U, m, .82 + .18 * np.clip(V[:, 1:2] / R + .3, 0, 1) * np.ones(3))]
def boughs(c, R, mat, seed, n, size, flat=.78):
    """leafy edges round a crown"""
    g = r_(seed); o = []
    for i in range(n):
        a = i * 2.39996 + g.uniform(0, .6); y = g.uniform(-.62, .8); w = np.sqrt(1 - y * y); d = np.array([np.cos(a) * w, y * flat, np.sin(a) * w]); p = np.array(c) + d * R * .97; s = size * g.uniform(.8, 1.25); u = norm(np.cross(d, [0, 1, 0]) + 1e-6); v = norm(np.cross(u, d)); v = norm(v * .8 + d * .7); q = [p - u * s - v * s, p + u * s - v * s, p + u * s + v * s, p - u * s + v * s]; m = quad(q, [[0, 1], [1, 1], [1, 0], [0, 0]], mat)[0]; o.append((m[0], np.tile(norm(d + [0, .3, 0]), (4, 1)), *m[2:5], .95))
    return o
CROWN = [((0, 850, 0), 260), ((250, 760, 60), 215), ((-230, 770, 120), 220), ((60, 730, 270), 205), ((-60, 750, -260), 215), ((230, 840, -190), 190), ((-260, 860, -140), 180), ((150, 930, 150), 170), ((-90, 990, 40), 150), ((330, 650, -80), 130), ((-340, 660, 20), 135)]
DECK = 396.                     # how high the platform in the tree is
def old_tree():
    """its leaves; its wood is houses.treehouse, since somebody lives in it"""
    x, z = TREE
    lv = [m for i, (c, r) in enumerate(CROWN) for m in blob(c, r, 'crown', 20 + i)]; bo = [m for i, (c, r) in enumerate(CROWN) for m in boughs(c, r, 'bough', 40 + i, 15, 74)]; T = lambda ms: move(ms, (x, 24, z)); return [], T(lv), T(bo)
def small_tree(seed, kind=0):
    """about 200 high, at 0"""
    g = r_(seed); h = g.uniform(92, 130); b = g.normal(0, 9, 2); w = tube([(0, -14, 0), (0, 8, 0), (b[0] * .5, h * .5, b[1] * .5), (b[0], h + 26, b[1])], [19, 12, 9, 6], 7, 'twig', (2, 80.)); m = ('crown', 'crown2')[kind]; bm = ('bough', 'bough2')[kind]; lv, bo = [], []
    for i in range(3): a = i * 2.1 + g.uniform(0, 1); c = (b[0] + np.cos(a) * 30, h + 34 + i * 17, b[1] + np.sin(a) * 30); R = g.uniform(50, 66); lv += blob(c, R, m, seed * 7 + i, .8, 2); bo += boughs(c, R, bm, seed * 9 + i, 8, 26, .8)
    return w, lv, bo
def spots(n, seed, ok, lim, gap):
    g = r_(seed); o = []
    for _ in range(n * 60):
        q = g.uniform(-lim, lim, 2)
        if len(o) < n and ok(*q) and all(np.hypot(*(q - p)) > gap for p in o): o.append(q)
    return o
# ---------------------------------------------------------------- bridges, posts, stones
def bridge(a, b, w=66., rise=20.):
    """planks bent over the water; also what's walked on"""
    a, b = np.array(a), np.array(b); d = b - a; L = np.hypot(*d); d /= L; n = np.array([-d[1], d[0]]); ya, yb = float(floor_y(*a)) + 2, float(floor_y(*b)) + 2; k = 9; s = np.linspace(0, 1, k); C = a + (b - a) * s[:, None]; Y = ya + (yb - ya) * s + rise * np.sin(np.pi * s); P = lambda e, dy=0: np.stack([C[:, 0] + n[0] * e, Y + dy, C[:, 1] + n[1] * e], 1); return strip(P(-w / 2), P(w / 2), L), (P(-w / 2), P(w / 2)), P
def strip(A, B, L, mat='planks', thick=7.):
    """a deck between two lines of points, planks across it"""
    k = len(A); o = []; s = np.linspace(0, L, k)
    for i in range(k - 1):
        for dy, f in ((0, 1), (-thick, .6)):
            q = np.array([A[i], B[i], B[i + 1], A[i + 1]]) + [0, dy, 0]; uv = [[0, s[i] / 80], [1, s[i] / 80], [1, s[i + 1] / 80], [0, s[i + 1] / 80]]; N = np.cross(q[1] - q[0], q[2] - q[0])
            if (N[1] > 0) != (dy == 0): q, uv = q[::-1], uv[::-1]
            o += quad(q, uv, mat, f)
        for E, sg in ((A, -1), (B, 1)):
            q = np.array([E[i], E[i + 1], E[i + 1] - [0, thick, 0], E[i] - [0, thick, 0]]); out = (A[i] - B[i]) * -sg; uv = [[0, 0], [1, 0], [1, .2], [0, .2]]
            if np.dot(np.cross(q[1] - q[0], q[2] - q[0]), out) < 0: q, uv = q[::-1], uv[::-1]
            o += quad(q, uv, 'beam', .85)
    return o
def deck_solid(A, B): k = len(A); V = np.concatenate([A, B]); F = []; [F.extend([(i, i + 1, k + i + 1), (i, k + i + 1, k + i)]) for i in range(k - 1)]; F = np.array(F); n = np.cross(V[F[0][1]] - V[F[0][0]], V[F[0][2]] - V[F[0][0]]); return V, F if n[1] > 0 else F[:, ::-1]
def rails(P, w, posts, sag=8, h=34):
    o = []
    for e in (-w / 2 + 3, w / 2 - 3):
        L = P(e); i = np.linspace(0, len(L) - 1, posts).astype(int)
        for j in i: o += beam_(L[j] - [0, 16, 0], L[j] + [0, h + 6, 0], 6)
        for a, b in zip(i, i[1:]): p, q = L[a] + [0, h, 0], L[b] + [0, h, 0]; s = np.linspace(0, 1, 5)[:, None]; o += tube(p + (q - p) * s - np.array([0, 1, 0]) * sag * 4 * s * (1 - s), 1.8, 5, 'rope', (1, 16.), caps=False)
    return o
def rock_(x, y, z, r, seed, mat='stone', flat=.62): g = r_(seed); V, N, F, U, m, t = lump(g, r, 7, 5, mat, flat, .13)[0]; return yaw([(V, norm(V / [1, flat, 1]), F, U * [1, r / 26.], m, 1.)], seed * 1.3, (x, y + r * flat * .35, z))
def shroom(x, y, z, h, r, seed, mat='cap'):
    g = r_(seed); b = g.normal(0, h * .07, 2); s = tube([(0, -8, 0), (b[0] * .3, h * .4, b[1] * .3), (b[0], h, b[1])], [r * .24, r * .16, r * .19], 7, 'gills', (2, 60.)); a = np.array([0, .12, .3, .55, .8, 1.]); R = np.array([1.0, .98, .86, .62, .32, .03]) * r; Y = h - r * .16 + np.array([0, .10, .26, .42, .53, .57]) * r; c = tube([(b[0], y_, b[1]) for y_ in Y], R, 11, mat, (2, (Y[-1] - Y[0]) * 1.0), caps=False); c = turned(c, 1.); u = tube([(b[0], h - r * .16, b[1]), (b[0], h - r * .02, b[1])], [r, r * .15], 11, 'gills', (3, r * .8), caps=False); V, N, F, U, m, t = u[0]; return move(s + c + [(V, np.tile([0, -1., 0], (len(V), 1)), F[:, ::-1], U[:, ::-1], m, .8)], (x, y, z), seed)
def fix(ms):
    """corners the right way round for the normals they have"""
    o = []
    for V, N, F, U, m, t in ms: c = V[F]; bad = np.einsum('ij,ij->i', np.cross(c[:, 1] - c[:, 0], c[:, 2] - c[:, 0]), N[F].mean(1)) < 0; F, U = F.copy(), np.array(U, float); F[bad] = F[bad][:, ::-1]; U[bad] = U[bad][:, ::-1]; o.append((V, N, F, U, m, t))
    return o
