"""Rock and ground of any shape: hollows, arches, caves, ledges, all cut out of one mass and into each other.

A shape is a function of points that says how deep in the rock each lies: above 0 in the rock, below 0 in the air, about as many units as
it is to the surface. `put` and `cut` add to it and take from it, softly where they meet; `path` and `burrow` are what one walks on and
through. `mesh` finds the surface, with its edges sharp, and `thin` leaves only the corners it takes. x east, y up, z south."""
import numpy as np
from numba import njit, prange
from land import noise
def smax(a, b, k=0.):
    """the larger of the two; k: how far from where they meet it's rounded"""
    if not k: return np.maximum(a, b)
    h = np.clip(.5 + (a - b) / (2 * k), 0, 1); return b + (a - b) * h + k * h * (1 - h)
def put(s, q, k=0.): return smax(s, q, k)
def cut(s, air, k=0.): return -smax(-s, air, k)
@njit(parallel=True, fastmath=True, cache=True)
def _way(P, S, tall):
    """to the nearest piece of a line: how far beside it, and its height, width and how far along there"""
    n = len(P); o = np.empty((n, 4), np.float32)
    for r in prange(n):
        x, y, z = P[r]; best = 1e18
        for i in range(len(S)):
            ax, az, ay, aw, bx, bz, by, bw = S[i]; ex, ez = bx - ax, bz - az; u = ((x - ax) * ex + (z - az) * ez) / (ex * ex + ez * ez + 1e-9); u = min(max(u, 0.), 1.); d = np.hypot(x - ax - u * ex, z - az - u * ez); h = ay + u * (by - ay); q = d + tall * abs(y - h)
            if q < best: best = q; o[r, 0] = d; o[r, 1] = h; o[r, 2] = aw + u * (bw - aw); o[r, 3] = i + u
    return o
def way(P, line, tall=.35):
    L = np.asarray(line, float); return _way(np.ascontiguousarray(P, np.float64).reshape(-1, 3), np.concatenate([L[:-1, :4], L[1:, :4]], 1), tall).T.reshape((4,) + P.shape[:-1])
def near(P, line, pad):
    """which points could have anything to do with it"""
    L = np.asarray(line, float); lo = np.array([L[:, 0].min(), L[:, 2].min(), L[:, 1].min()]) - pad; hi = np.array([L[:, 0].max(), L[:, 2].max(), L[:, 1].max()]) + pad; return ((P > lo) & (P < hi)).all(-1)
def path(s, P, line, room=170., under=60., steep=.8, slope=.55, soft=0.):
    """a ledge along line [(x, z, y, half its width)]: rock under it that draws back to the wall, air over it. room: how high the air stands before it closes in"""
    k = near(P, line, 520); q = P[k]; d, h, w, _ = way(q, line); y = q[:, 1]; t = s[k]
    t = np.maximum(t, np.minimum(w - d - np.maximum(h - y - under, 0) * steep, h - y)); air = np.minimum(w - d - np.maximum(y - h - room, 0) * slope, y - h); s = s.copy(); s[k] = -smax(-t, air, soft); return s
def burrow(s, P, line, tall=None, rough=0., seed=0):
    """a tunnel along line [(x, z, y of its floor, half its width, how high)], round above"""
    L = np.asarray(line, float); k = near(P, line, 420); q = P[k]; d, h, w, u = way(q, L[:, :4], 1.); i = np.clip(u.astype(int), 0, len(L) - 2); H = L[i, 4] + (L[i + 1, 4] - L[i, 4]) * (u - i); y = q[:, 1] - h; n = rough * noise(q, 110, 2, seed) if rough else 0.
    r = np.hypot(d / w, np.maximum(y - H * .35, 0) / (H * .65)); air = np.minimum((1 - r) * np.minimum(w, H * .65) + n, y); s = s.copy(); s[k] = np.minimum(s[k], -air); return s
def cavern(s, P, c, r, tall, floor, rough=30., seed=0, k=0.):
    """a round chamber: c (x, z), its floor a height or one for each point"""
    d = np.hypot(P[..., 0] - c[0], P[..., 2] - c[1]); m = d < r + 200; q = P[m]; y = q[:, 1] - (floor[m] if np.ndim(floor) else floor); e = np.hypot(d[m] / r, np.maximum(y - tall * .3, 0) / (tall * .7)); air = np.minimum((1 - e) * min(r, tall * .7) + rough * noise(q, 170, 2, seed), y); s = s.copy(); s[m] = -smax(-s[m], air, k); return s
def mesh(f, lo, hi, h=36.):
    """the surface of f (points -> how deep in the rock) between lo and hi: (points, corners), seen from the air"""
    lo = np.array(lo, float); n = np.ceil((np.array(hi) - lo) / h).astype(int) + 1; ax = [lo[i] + h * np.arange(n[i]) for i in range(3)]; G = np.stack(np.meshgrid(*ax, indexing='ij'), -1); v = f(G.reshape(-1, 3)).reshape(n); v = np.where(v == 0, 1e-3, v); In = v > 0
    E = []        # crossed edges: which axis, the corner it starts from, where, which way the surface looks there
    for a in range(3):
        s0 = [slice(None)] * 3; s1 = list(s0); s0[a] = slice(0, -1); s1[a] = slice(1, None); i = np.argwhere(In[tuple(s0)] != In[tuple(s1)]); j = i.copy(); j[:, a] += 1; f0, f1 = v[tuple(i.T)], v[tuple(j.T)]; p = lo + i * h; t = f0 / (f0 - f1); p[:, a] += h * t; E.append((i, p, f0 > 0))
    X = np.concatenate([e[1] for e in E])
    for _ in range(2):      # nearer to where it really is than a straight line between two corners says
        g = np.stack([f(X + d) - f(X - d) for d in np.eye(3) * 2.], -1) / 4; l = np.maximum(np.linalg.norm(g, axis=1), 1e-6)
        if _ == 0: a_ = np.repeat([0, 1, 2], [len(e[0]) for e in E]); r = np.arange(len(X)); step = -f(X) * np.where(np.abs(g[r, a_]) > .2, 1 / np.where(np.abs(g[r, a_]) > .2, g[r, a_], 1), 0); X[r, a_] += np.clip(step, -h * .3, h * .3)
    N = -g / l[:, None]; cid = -np.ones(np.array(n) - 1, int); C, Q, D = [], [], []; at = 0
    for a, (i, p, up) in enumerate(E):
        b, c = (a + 1) % 3, (a + 2) % 3
        for db, dc in ((0, 0), (-1, 0), (-1, -1), (0, -1)): q = i.copy(); q[:, b] += db; q[:, c] += dc; C.append(q); Q.append(at + np.arange(len(i)))
        at += len(i)
    C, Q = np.concatenate(C), np.concatenate(Q); ok = ((C >= 0) & (C < np.array(n) - 1)).all(1); key = np.ravel_multi_index(np.where(ok[:, None], C, 0).T, np.array(n) - 1); u, inv = np.unique(key[ok], return_inverse=True); q = Q[ok]; m = len(u); cnt = np.bincount(inv, minlength=m)
    M = np.stack([np.bincount(inv, X[q, k], m) / cnt for k in range(3)], 1); A = np.zeros((m, 3, 3)); B = np.zeros((m, 3)); r = X[q] - M[inv]; dn = (N[q] * r).sum(1)
    for k in range(3):
        B[:, k] = np.bincount(inv, N[q, k] * dn, m)
        for l_ in range(3): A[:, k, l_] = np.bincount(inv, N[q, k] * N[q, l_], m)
    A += np.eye(3) * .06 * cnt[:, None, None]; V = M + np.linalg.solve(A, B[..., None])[..., 0]; c0 = lo + np.stack(np.unravel_index(u, np.array(n) - 1), 1) * h; V = np.clip(V, c0 - .05 * h, c0 + 1.05 * h); ids = -np.ones(int(np.prod(np.array(n) - 1)), int); ids[u] = np.arange(m); full = np.where(ok, ids[key], -1); F = []; at = 0
    for i, p, up in E:
        k = len(i); q = np.stack([full[at + j * k:at + (j + 1) * k] for j in range(4)], 1); at += 4 * k; g_ = (q >= 0).all(1); q, w = q[g_], up[g_]; q = np.where(w[:, None], q, q[:, ::-1]); d = np.linalg.norm(V[q[:, 0]] - V[q[:, 2]], axis=1) < np.linalg.norm(V[q[:, 1]] - V[q[:, 3]], axis=1); F += [np.where(d[:, None], q[:, [0, 1, 2]], q[:, [1, 2, 3]]), np.where(d[:, None], q[:, [0, 2, 3]], q[:, [1, 3, 0]])]
    return V, np.concatenate(F)
def tidy(V, F):
    """without points nobody uses, or triangles that are lines"""
    a = V[F]; F = F[np.linalg.norm(np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0]), axis=1) > 1.]; u, i = np.unique(F, return_inverse=True); return V[u], i.reshape(-1, 3)
def pieces(V, F, least=60):
    """without what floats about on its own"""
    from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
    e = np.concatenate([F[:, :2], F[:, 1:]]); _, l = connected_components(coo_matrix((np.ones(len(e)), e.T), (len(V),) * 2), False); c = np.bincount(l[F[:, 0]], minlength=l.max() + 1); return tidy(V, F[c[l[F[:, 0]]] >= least])
def thin(V, F, n):
    """the same surface in about n triangles"""
    import fast_simplification as fs
    V, F = fs.simplify(V.astype(np.float32), F.astype(np.int32), target_count=int(n), agg=7); return tidy(np.asarray(V, float), np.asarray(F, int))
def rim(V, F):
    """the open edge of a surface, the longest: which points, in order"""
    e = np.concatenate([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 0]]]); s = {tuple(x) for x in e.tolist()}; nx = {b: a for a, b in s if (b, a) not in s}; best = []
    while nx:
        a = next(iter(nx)); o = [a]
        while o[-1] in nx: o.append(nx.pop(o[-1]))
        if len(o) > len(best): best = o
    return best[:-1] if best and best[0] == best[-1] else best
def force(X, F, E):
    """a net of triangles over points (n, 2) in which every line of E is an edge: where one runs across triangles, they're laid again on either side of it"""
    cr = lambda a, b, c: (b[..., 0] - a[..., 0]) * (c[..., 1] - a[..., 1]) - (b[..., 1] - a[..., 1]) * (c[..., 0] - a[..., 0]); F = np.array(F); key = lambda G: {tuple(sorted(e)) for t in G for e in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0]))}; have = key(F.tolist())
    def fill(a, b, P):
        """the space between the line a, b and the points along one side of it"""
        if not P: return []
        c = 0
        for i in range(1, len(P)):          # the one whose circle through a and b holds none of the others: where a and b look widest
            u, v, w, z = X[a] - X[P[i]], X[b] - X[P[i]], X[a] - X[P[c]], X[b] - X[P[c]]; k = lambda u, v: np.arccos(np.clip(u @ v / (np.linalg.norm(u) * np.linalg.norm(v)), -1, 1)); c = i if k(u, v) > k(w, z) else c
        return [*fill(a, P[c], P[:c]), *fill(P[c], b, P[c + 1:]), (a, b, P[c])]
    for a, b in E:
        if tuple(sorted((a, b))) in have: continue
        A, B = X[a], X[b]; hit = np.zeros(len(F), bool)
        for i, j in ((0, 1), (1, 2), (2, 0)): p, q = X[F[:, i]], X[F[:, j]]; own = (F[:, i] == a) | (F[:, i] == b) | (F[:, j] == a) | (F[:, j] == b); hit |= ~own & (cr(A, B, p) * cr(A, B, q) < 0) & (cr(p, q, A) * cr(p, q, B) < 0)
        T = F[hit].tolist(); one = {}; [one.__setitem__(tuple(sorted(e)), one.get(tuple(sorted(e)), 0) + 1) for t in T for e in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0]))]; near = {}
        for (i, j), n in one.items():
            if n == 1: near.setdefault(i, []).append(j); near.setdefault(j, []).append(i)
        new = []
        for first in near.get(a, []):
            P, last, now = [], a, first
            while now != b and len(P) < 999: P.append(now); last, now = now, next(k for k in near[now] if k != last)
            new += fill(a, b, P)
        if new: F = np.concatenate([F[~hit], np.array(new)]); have = key(F.tolist())
    return F
