"""Faces that lie in the same place and flicker: python workshop/craft/flicker.py WORLD [PLACE ...] [--all] [--fix] [--near .2]

It reads what the game reads (level.json) and looks for two drawn faces that look the same way, lie within NEAR units of each other
and cover each other: which of the two is in front is then a matter of rounding, and changes as one walks. It says which things they
belong to, where, how far apart, and how large the shared part is, the largest first. What's inside something solid is seen by nobody,
and left out (--all keeps it). What moves is looked at by itself, not against the place.

fix(level) (--fix) mends it: the one in front keeps the spot, or, where they're level, the one that belongs to the smaller surface (the
timber, not the wall); the part of the other that's covered, and only that part, goes DEEP units back. What's walked on and bumped into
stays exactly as it was. land.Level does this to every place it saves."""
import glob, json, os, sys, time
import numpy as np
from numba import njit, prange
@njit(cache=True)
def _clip(S, n, C, m):
    """the area S and C share; both flat, both counter-clockwise; and its middle"""
    P = np.empty((24, 2)); Q = np.empty((24, 2)); P[:n] = S[:n]
    for e in range(m):
        ax, ay = C[e]; bx, by = C[(e + 1) % m]; k = 0
        for i in range(n):
            px, py = P[i]; qx, qy = P[(i + 1) % n]; d0 = (bx - ax) * (py - ay) - (by - ay) * (px - ax); d1 = (bx - ax) * (qy - ay) - (by - ay) * (qx - ax)
            if d0 >= 0: Q[k, 0] = px; Q[k, 1] = py; k += 1
            if (d0 >= 0) != (d1 >= 0): t = d0 / (d0 - d1); Q[k, 0] = px + t * (qx - px); Q[k, 1] = py + t * (qy - py); k += 1
        n = k; P[:n] = Q[:n]
        if n < 3: return 0., 0., 0.
    a = cx = cy = 0.
    for i in range(1, n - 1): t = .5 * ((P[i, 0] - P[0, 0]) * (P[i + 1, 1] - P[0, 1]) - (P[i, 1] - P[0, 1]) * (P[i + 1, 0] - P[0, 0])); a += t; cx += t * (P[0, 0] + P[i, 0] + P[i + 1, 0]) / 3; cy += t * (P[0, 1] + P[i, 1] + P[i + 1, 1]) / 3
    return (a, cx / a, cy / a) if a > 1e-9 else (0., 0., 0.)
@njit(cache=True)
def _pair(A, B, n, two, near):
    """how much of A and B lies within near of each other, where, and how far apart. n: which way A looks"""
    u = np.array([0., 0., 0.]); u[np.argmin(np.abs(n))] = 1.; u = np.cross(n, u); u /= np.sqrt((u * u).sum()); v = np.cross(n, u); S = np.empty((24, 2)); T = np.empty((3, 2)); h = np.empty(3)
    for i in range(3): a = A[i] - A[0]; S[i, 0] = (a * u).sum(); S[i, 1] = (a * v).sum(); b = B[i] - A[0]; T[i, 0] = (b * u).sum(); T[i, 1] = (b * v).sum(); h[i] = (b * n).sum()
    if (T[1, 0] - T[0, 0]) * (T[2, 1] - T[0, 1]) - (T[1, 1] - T[0, 1]) * (T[2, 0] - T[0, 0]) < 0: t0, t1 = T[1, 0], T[1, 1]; T[1, 0] = T[2, 0]; T[1, 1] = T[2, 1]; T[2, 0] = t0; T[2, 1] = t1; t0 = h[1]; h[1] = h[2]; h[2] = t0
    # only the strip of B that's within near of A's plane: cut B by both limits
    P = np.empty((24, 3)); Q = np.empty((24, 3)); m = 3
    for i in range(3): P[i, 0] = T[i, 0]; P[i, 1] = T[i, 1]; P[i, 2] = h[i]
    for s in (1., -1.):
        k = 0
        for i in range(m):
            p = P[i].copy(); q = P[(i + 1) % m].copy(); d0 = near - s * p[2]; d1 = near - s * q[2]
            if d0 >= 0: Q[k] = p; k += 1
            if (d0 >= 0) != (d1 >= 0): t = d0 / (d0 - d1); Q[k] = p + t * (q - p); k += 1
        m = k; P[:m] = Q[:m]
        if m < 3: return 0., 0., 0., 0., 0.
    g = 0.
    for i in range(m): g += P[i, 2] / m
    a, x, y = _clip(S, 3, P[:, :2], m); w = A[0] + u * x + v * y; return a, w[0], w[1], w[2], g
@njit(cache=True)
def _run(V, N, two, start, items, cell, lo, dims, near, cos, least, cap):
    out = np.empty((cap, 7)); k = 0; seen = np.full(len(V), -1)
    L, H = np.empty((len(V), 3)), np.empty((len(V), 3))
    for i in range(len(V)):
        for d in range(3): L[i, d] = V[i, :, d].min() - near; H[i, d] = V[i, :, d].max() + near
    for i in range(len(V)):
        a = np.floor((L[i] - lo) / cell).astype(np.int64); b = np.floor((H[i] - lo) / cell).astype(np.int64)
        for X in range(a[0], b[0] + 1):
            for Y in range(a[1], b[1] + 1):
                for Z in range(a[2], b[2] + 1):
                    c = hash3(X, Y, Z) % dims
                    for q in range(start[c], start[c + 1]):
                        j = items[q]
                        if j <= i or seen[j] == i: continue
                        seen[j] = i; d = N[i, 0] * N[j, 0] + N[i, 1] * N[j, 1] + N[i, 2] * N[j, 2]
                        if not (d > cos or (d < -cos and (two[i] or two[j]))): continue
                        if L[i, 0] > H[j, 0] or L[j, 0] > H[i, 0] or L[i, 1] > H[j, 1] or L[j, 1] > H[i, 1] or L[i, 2] > H[j, 2] or L[j, 2] > H[i, 2]: continue
                        r = _pair(V[i], V[j], N[i], two, near)
                        if r[0] > least and k < cap: out[k, 0] = i; out[k, 1] = j; out[k, 2] = r[0]; out[k, 3] = r[1]; out[k, 4] = r[2]; out[k, 5] = r[3]; out[k, 6] = r[4]; k += 1
    return out[:k]
@njit(cache=True)
def hash3(x, y, z): return ((x * 73856093) ^ (y * 19349663) ^ (z * 83492791)) & 0x7FFFFFFF
@njit(cache=True)
def _grid(V, cell, lo, dims, near):
    n = np.zeros(dims + 1, np.int64); items = np.empty(0, np.int64); at = start = n
    for turn in range(2):
        for i in range(len(V)):
            a = [int(np.floor((V[i, :, d].min() - near - lo[d]) / cell)) for d in range(3)]; b = [int(np.floor((V[i, :, d].max() + near - lo[d]) / cell)) for d in range(3)]
            for X in range(a[0], b[0] + 1):
                for Y in range(a[1], b[1] + 1):
                    for Z in range(a[2], b[2] + 1):
                        c = hash3(X, Y, Z) % dims
                        if turn: items[at[c]] = i; at[c] += 1
                        else: n[c + 1] += 1
        if not turn: start = np.cumsum(n); at = start.copy(); items = np.empty(start[-1], np.int64)
    return start, items
DEEP, NEAR = 1., .2
def read(path):
    """what's drawn: the corners (x east, y up, z south), which way they look, whether both sides show, whose they are"""
    j = path if isinstance(path, dict) else json.load(open(path)); V, two, who, thin = [], [], [], []; M = j['materials']
    for i, o in enumerate(j['objects']):
        v = np.array(o['verts'], float).reshape(-1, 3); v = np.stack([v[:, 0], v[:, 2], -v[:, 1]], -1); t = np.array(o['tris'], int).reshape(-1, 3); m = np.array(o['material'], int)
        if o.get('render', True) is False: continue
        k = m >= 0; V.append(v[t[k]]); two.append(np.array([M[q]['cull'] == 'none' for q in m[k]], bool)); thin.append(np.array([M[q]['alpha'] != 'opaque' for q in m[k]], bool)); who.append(np.full(k.sum(), i))
    if not V: return np.zeros((0, 3, 3)), np.zeros((0, 3)), np.zeros(0, bool), np.zeros(0, bool), np.zeros(0, int), []          # nothing but flames
    V, two, thin, who = map(np.concatenate, (V, two, thin, who)); N = np.cross(V[:, 1] - V[:, 0], V[:, 2] - V[:, 0]); a = np.linalg.norm(N, axis=1); k = a > 1e-3; return V[k], N[k] / a[k, None], two[k], thin[k], who[k], [o['name'] for o in j['objects']]
@njit(parallel=True, cache=True)
def _inside(O, D, V, order, nlo, nhi, left, right, first, count, both):
    """of these ways out of each spot, how many first meet the back of something, or nothing but what's right there"""
    out = np.zeros(len(O))
    for r in prange(len(O)):
        stack = np.empty(64, np.int64)
        for w in range(D.shape[1]):
            best = 1e9; back = False; stack[0] = 0; sp = 1; o = O[r]; d = D[r, w]
            while sp:
                sp -= 1; i = stack[sp]; n = -1e30; f = 1e30
                for k in range(3): q = 1 / d[k] if abs(d[k]) > 1e-9 else 1e9; a = (nlo[i, k] - o[k]) * q; b = (nhi[i, k] - o[k]) * q; n = max(n, min(a, b)); f = min(f, max(a, b))
                if n > f or f < 0 or n > best: continue
                if count[i] == 0: stack[sp] = left[i]; stack[sp + 1] = right[i]; sp += 2; continue
                for q in range(first[i], first[i] + count[i]):
                    t = order[q]; e1 = V[t, 1] - V[t, 0]; e2 = V[t, 2] - V[t, 0]; p = np.cross(d, e2); det = (e1 * p).sum()
                    if abs(det) < 1e-9: continue
                    g = o - V[t, 0]; u = (g * p).sum() / det
                    if u < 0 or u > 1: continue
                    c = np.cross(g, e1); v = (d * c).sum() / det
                    if v < 0 or u + v > 1: continue
                    x = (e2 * c).sum() / det
                    if x > 1e-3 and x < best: best = x; back = det < 0 and not both[t]
            out[r] += (back or best < 6) / D.shape[1]
    return out
def hidden(V, two, thin, P, n, reach=1.):
    """nobody sees these spots: from there, on the side they look to, nearly every way ends at the back of something: they're inside it, or under it"""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from rays import Rays; T = V[~thin]; R = Rays(T); d = np.random.default_rng(1).normal(size=(len(P), 32, 3)); d /= np.linalg.norm(d, axis=2)[..., None]; d *= np.where((d * n[:, None]).sum(2) < 0, -1, 1)[..., None]
    return _inside(P + n * reach, d, T, R.order.astype(np.int64), R.lo.astype(float), R.hi.astype(float), R.left.astype(np.int64), R.right.astype(np.int64), R.first.astype(np.int64), R.count.astype(np.int64), two[~thin]) > .9
def pairs(V, N, two, thin, near, least, angle):
    """every two that share a spot: [i, j, area, where (3), how far j is before i as i looks]"""
    e = np.linalg.norm(V - np.roll(V, 1, 1), axis=2).max(1); cell = max(24., float(np.percentile(e, 80))); lo = V.min((0, 1)) - 1; big = e > cell * 24; S, B = np.flatnonzero(~big), np.flatnonzero(big); dims = 1 << 20; c = np.cos(np.radians(angle))
    start, items = _grid(V[S], cell, lo, dims, near); r = _run(V[S], N[S], two[S], start, items, cell, lo, dims, near, c, least, 400000); r[:, 0] = S[r[:, 0].astype(int)]; r[:, 1] = S[r[:, 1].astype(int)]
    if len(B): r = np.concatenate([r, _large(V, N, two, B, big, near, c, least)])       # the largest would fill the grid: each against all
    i, j = r[:, 0].astype(int), r[:, 1].astype(int); return r[~(thin[i] & thin[j])]       # smoke and leaves over each other are meant
@njit(cache=True)
def _large(V, N, two, B, big, near, cos, least):
    o = [np.zeros(7) for _ in range(0)]
    for i in B:
        for j in range(len(V)):
            if j == i or (big[j] and j < i): continue
            d = N[i, 0] * N[j, 0] + N[i, 1] * N[j, 1] + N[i, 2] * N[j, 2]
            if not (d > cos or (d < -cos and (two[i] or two[j]))): continue
            h = N[i, 0] * (V[j, :, 0] - V[i, 0, 0]) + N[i, 1] * (V[j, :, 1] - V[i, 0, 1]) + N[i, 2] * (V[j, :, 2] - V[i, 0, 2])
            if h.min() > near or h.max() < -near: continue
            r = _pair(V[i], V[j], N[i], two, near)
            if r[0] > least: o.append(np.array([float(i), float(j), r[0], r[1], r[2], r[3], r[4]]))
    q = np.empty((len(o), 7))
    for k in range(len(o)): q[k] = o[k]
    return q
def look(path, near=NEAR, every=False, least=12., angle=1.5):
    """[(area, whose, whose, where, how far apart, how many)], the largest first"""
    V, N, two, thin, who, names = read(path)
    if not len(V): return []
    r = pairs(V, N, two, thin, near, least, angle)
    if len(r) and not every: r = r[~hidden(V, two, thin, r[:, 3:6], N[r[:, 0].astype(int)])]
    g = {}
    for q, (i, j) in enumerate(r[:, :2].astype(int)): g.setdefault(tuple(sorted((names[who[i]], names[who[j]]))), []).append(q)
    return sorted(((float(r[q, 2].sum()), a, b, r[q][np.argmax(r[q, 2]), 3:6].round(0), float(np.abs(r[q, 6]).mean()), len(q)) for (a, b), q in ((k, np.array(v)) for k, v in g.items())), key=lambda x: -x[0])
def _cut(P, a, b, inner):
    """the part of the polygon P (rows: 2 of place, then its corners' shares) on one side of a line"""
    d = (b[0] - a[0]) * (P[:, 1] - a[1]) - (b[1] - a[1]) * (P[:, 0] - a[0]); d = d if inner else -d; o = []
    for k in range(len(P)):
        q = (k + 1) % len(P)
        if d[k] >= 0: o.append(P[k])
        if (d[k] > 0 and d[q] < 0) or (d[k] < 0 and d[q] > 0): o.append(P[k] + d[k] / (d[k] - d[q]) * (P[q] - P[k]))
    return np.array(o)
def _area(P): return 0. if len(P) < 3 else .5 * abs(float(np.dot(P[:, 0], np.roll(P[:, 1], -1)) - np.dot(P[:, 1], np.roll(P[:, 0], -1))))
def fix(j, near=NEAR, least=2., angle=1.5):
    """mends a level (as read from level.json), in place. How many faces were cut"""
    from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
    M = j['materials']; V, two, thin, own, comp, area = [], [], [], [], [], []; base = 0
    for oi, o in enumerate(j['objects']):
        if o.get('render', True) is False or not o['tris']: continue
        v = np.array(o['verts'], float).reshape(-1, 3); v = np.stack([v[:, 0], v[:, 2], -v[:, 1]], -1); t = np.array(o['tris'], int).reshape(-1, 3); m = np.array(o['material'], int); k = np.flatnonzero((m >= 0) & np.array([not M[q].get('decal') for q in m]))
        if not len(k): continue
        n = len(v); e = np.concatenate([t[:, :2], t[:, 1:]]); c = connected_components(coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), (n, n)), False)[1]
        V.append(v[t[k]]); two.append(np.array([M[q]['cull'] == 'none' for q in m[k]], bool)); thin.append(np.array([M[q]['alpha'] != 'opaque' for q in m[k]], bool)); own.append(np.stack([np.full(len(k), oi), k], -1)); comp.append(c[t[k, 0]] + base); base += n
    if not V: return 0
    V, two, thin, own, comp = map(np.concatenate, (V, two, thin, own, comp)); N = np.cross(V[:, 1] - V[:, 0], V[:, 2] - V[:, 0]); a = np.linalg.norm(N, axis=1); k = a > 1e-3; V, two, thin, own, comp, a = V[k], two[k], thin[k], own[k], comp[k], a[k] / 2; N = N[k] / a[:, None] / 2; whole = np.bincount(comp, a)
    r = pairs(V, N, two, thin, near, least, angle)
    if not len(r): return 0
    I, J = r[:, 0].astype(int), r[:, 1].astype(int); side = np.where(two[I] & ~two[J] & ((N[I] * N[J]).sum(1) < 0), -1, 1); g = r[:, 6] * side       # above 0: J is in front
    lo, hi = np.minimum(comp[I], comp[J]), np.maximum(comp[I], comp[J]); key = lo * (base + 1) + hi; _, inv = np.unique(key, return_inverse=True); s = np.where(comp[I] == lo, 1, -1); mean = (np.bincount(inv, g * s * r[:, 2]) / np.bincount(inv, r[:, 2]))[inv] * s
    size = np.where(comp[I] == comp[J], a[J] - a[I], whole[comp[J]] - whole[comp[I]]); J_wins = np.where(thin[I] != thin[J], thin[J], np.where(np.abs(mean) > .05, mean > 0, np.where(np.abs(size) > 1e-6, size < 0, J > I)))
    win, lose = np.where(J_wins, J, I), np.where(J_wins, I, J); todo = {}
    for w, l in zip(win, lose): todo.setdefault(int(l), []).append(int(w))
    new = {}
    for l, ws in todo.items():
        A = V[l]; n = N[l]; u = (A[1] - A[0]) / np.linalg.norm(A[1] - A[0]); v = np.cross(n, u); T = np.stack([(A - A[0]) @ u, (A - A[0]) @ v], -1); free, back = [np.concatenate([T, np.eye(3)], 1)], []
        for w in ws:
            B = V[w] - A[0]; C = np.stack([B @ u, B @ v, B @ n], -1)
            for z in (1, -1):       # only as much of it as lies near
                q = []
                for k in range(len(C)):
                    p, x = C[k], C[(k + 1) % len(C)]; d0, d1 = near - z * p[2], near - z * x[2]
                    if d0 >= 0: q.append(p)
                    if (d0 >= 0) != (d1 >= 0): q.append(p + d0 / (d0 - d1) * (x - p))
                C = np.array(q)
                if len(C) < 3: break
            if len(C) < 3 or _area(C) < .5: continue
            if np.dot(C[:, 0], np.roll(C[:, 1], -1)) < np.dot(C[:, 1], np.roll(C[:, 0], -1)): C = C[::-1]
            dirn = -N[w] if two[l] else -n; rest = []
            for P in free:
                Q, out = P, []
                for k in range(len(C)):
                    x, y = C[k], C[(k + 1) % len(C)]
                    if np.hypot(*(y - x)[:2]) < 1e-4: continue
                    out.append(_cut(Q, x, y, False)); Q = _cut(Q, x, y, True)
                    if len(Q) < 3: break
                if len(Q) < 3 or _area(Q) < .3: rest.append(P); continue
                back.append((Q, dirn)); rest += [o for o in out if _area(o) > .02]
            free = rest
        if back: new[tuple(own[l])] = [(P, None) for P in free] + back
    by = {}
    for (oi, t), P in new.items(): by.setdefault(int(oi), {})[int(t)] = P
    for oi, cut in by.items():
        o = j['objects'][oi]; v = np.array(o['verts'], float).reshape(-1, 3); t = np.array(o['tris'], int).reshape(-1, 3); uv = np.array(o['uvs'], float).reshape(-1, 3, 2); c = np.array(o.get('colors') or [], float).reshape(-1, 3); al = np.array(o.get('alpha') or [], float); m = np.array(o['material'], int); sf = np.array(o['surface'], int) if o.get('surface') else np.full(len(t), -1); keep = np.ones(len(t), bool); keep[list(cut)] = False; nv, nc, na, nt, nu, nm = [], [], [], [], [], []; at = len(v)
        hard = [k for k in cut if sf[k] >= 0]
        for k, P in cut.items():
            for Q, d in P:
                b = Q[:, 2:]; x = b @ v[t[k]]
                if d is not None: x = x + np.array([d[0], -d[2], d[1]]) * DEEP
                nv.append(x.round(3)); q = b @ uv[k]; [nc.append((b @ c[t[k]]).round().astype(int)) if len(c) else 0]; [na.append((b @ al[t[k]]).round().astype(int)) if len(al) else 0]
                for e in range(1, len(Q) - 1): nt.append((at, at + e, at + e + 1)); nu.append((q[0], q[e], q[e + 1])); nm.append(m[k])
                at += len(Q)
        if hard:       # what it was to feet and shoulders stays, unseen
            h = t[hard]; w, inv = np.unique(h, return_inverse=True); j['objects'].append(dict(name=o['name'] + '_firm', render=False, verts=v[w].ravel().tolist(), tris=inv.ravel().tolist(), uvs=[0.] * (6 * len(h)), colors=[255] * (3 * len(w)), material=[0] * len(h), surface=sf[hard].tolist(), **({'room': o['room']} if 'room' in o else {})))
        o['verts'] = np.concatenate([v] + nv).ravel().tolist(); o['tris'] = np.concatenate([t[keep], np.array(nt, int).reshape(-1, 3)]).ravel().tolist(); o['uvs'] = np.concatenate([uv[keep], np.array(nu, float).reshape(-1, 3, 2)]).ravel().round(5).tolist(); o['material'] = np.concatenate([m[keep], np.array(nm, int)]).tolist(); o['surface'] = np.concatenate([sf[keep], np.full(len(nt), -1)]).tolist()
        if len(c): o['colors'] = np.concatenate([c] + nc).astype(int).ravel().tolist()
        if len(al): o['alpha'] = np.concatenate([al] + na).astype(int).tolist()
    return len(new)
def mend(j, times=3):
    """fix until there's nothing left to fix: what went back can meet a third"""
    n = 0
    for _ in range(times):
        k = fix(j); n += k
        if not k: break
    return n
def files(world, places=()):
    for p in sorted(glob.glob(os.path.join(world, 'places', '*', 'model', 'level.json')) + glob.glob(os.path.join(world, 'models', '*', 'level.json'))):
        n = os.path.basename(os.path.dirname(os.path.dirname(p) if os.path.basename(os.path.dirname(p)) == 'model' else p))
        if not places or n in places: yield n, p
if __name__ == '__main__':
    A = sys.argv[1:]; near = NEAR
    if '--near' in A: k = A.index('--near'); near = float(A[k + 1]); del A[k:k + 2]
    W = [a for a in A if not a.startswith('--')]; R = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); w = W[0] if os.path.isdir(W[0]) else os.path.join(R, 'out', 'worlds', W[0]); bad = 0; count = lambda j: sum(len(o['tris']) // 3 for o in j['objects'] if o.get('render', True) is not False)
    for n, p in files(w, W[1:]):
        t = time.time(); j = json.load(open(p))
        if '--fix' in A:
            a = count(j); k = mend(j)
            if k: json.dump(j, open(p + '.new', 'w')); os.replace(p + '.new', p); print(f'{n}: {k} faces cut, {a} triangles are now {count(j)}, {time.time() - t:.0f} s', flush=True)
        if not count(j): continue
        o = look(j, near, '--all' in A); bad += len(o)
        if o: print(f'{n}: {len(o)} pairs of things, {sum(x[0] for x in o):.0f} square units')
        for a, x, y, c, g, k in o[:40]: print(f'   {a:9.0f}  {x} / {y}  at {c[0]:.0f},{c[1]:.0f},{c[2]:.0f}  {g:.2f} apart, {k} faces')
    print('Nothing flickers.' if not bad else ''); sys.exit(bad > 0)
