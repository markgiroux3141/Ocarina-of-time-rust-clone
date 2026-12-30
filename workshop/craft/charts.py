"""Paints any mesh from what each spot of it is like, however it bends. It's cut into pieces that lie nearly flat, each gets its own part of a
large picture, and every texel knows the very spot of the very triangle it lies on. What's painted there comes from the place in the world,
so a layer of rock or a patch of moss goes on across the cuts.

    c = Charts(V, F, dens)         cut and laid out: c.uv for each triangle's corners, c.page which picture it's on
    c.paint(rule, light, ex)       rule(piece) gives (colour, height, how wet, glow); a list of pictures"""
import numpy as np
from numba import njit
from scipy.ndimage import distance_transform_edt, gaussian_filter
from land import noise, up, finish
PAD, SIDE = 4, 2048
def corner_normals(V, F, sharp=.60):
    """for each corner of each triangle, the mean of the faces round it that look much the same way"""
    a = V[F]; n = np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0]); l = np.linalg.norm(n, axis=1)[:, None]; u = n / np.maximum(l, 1e-9); o = np.empty(F.shape + (3,)); by = [[] for _ in range(len(V))]
    for t, f in enumerate(F.tolist()):
        for p in f: by[p].append(t)
    by = [np.array(b) for b in by]
    for t, f in enumerate(F.tolist()):
        for k, p in enumerate(f): b = by[p]; m = b[u[b] @ u[t] > sharp]; q = n[m].sum(0); o[t, k] = q / max(np.linalg.norm(q), 1e-9)
    return u, o
@njit(cache=True)
def _fill(T, order, buf, share):
    """which triangle each texel lies in. Those that lie over others are given back"""
    H, W = buf.shape; bad = np.zeros(len(T), np.bool_)
    for t in order:
        ax, ay, bx, by, cx, cy = T[t].ravel(); d = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
        if abs(d) < 1e-9: continue
        x0, x1, y0, y1 = max(0, int(min(ax, bx, cx) - .5)), min(W - 1, int(max(ax, bx, cx) + .5)), max(0, int(min(ay, by, cy) - .5)), min(H - 1, int(max(ay, by, cy) + .5)); n = k = 0
        for w in range(2):
            for y in range(y0, y1 + 1):
                for x in range(x0, x1 + 1):
                    u = ((by - cy) * (x + .5 - cx) + (cx - bx) * (y + .5 - cy)) / d; v = ((cy - ay) * (x + .5 - cx) + (ax - cx) * (y + .5 - cy)) / d
                    if u >= -1e-6 and v >= -1e-6 and u + v <= 1 + 1e-6:
                        if w: buf[y, x] = t
                        else: n += 1; k += buf[y, x] >= 0
            if k > share * n + 1: bad[t] = True; break
    return bad
SIDES = 8
def _axes(c):
    """the way right and the way down of a piece that looks this way"""
    if c == SIDES: return np.array([1., 0, 0]), np.array([0, 0, 1.])
    if c == SIDES + 1: return np.array([1., 0, 0]), np.array([0, 0, -1.])
    a = c / SIDES * 2 * np.pi; return np.array([np.cos(a), 0, -np.sin(a)]), np.array([0, -1., 0])
class Charts:
    def __init__(s, V, F, dens=.5, tile=900.):
        s.V, s.F, s.dens = V, F, dens; s.fn, s.cn = corner_normals(V, F); n = s.fn; a = np.round(np.arctan2(n[:, 0], n[:, 2]) / (2 * np.pi) * SIDES).astype(int) % SIDES; c = np.where(n[:, 1] > .72, SIDES, np.where(n[:, 1] < -.72, SIDES + 1, a)); X = [_axes(k) for k in range(SIDES + 2)]; s.X = X; m = V[F].mean(1); e = {}; W = np.array([np.cross(d, r) for r, d in X]); by = [[] for _ in F]
        for t, f in enumerate(F.tolist()):
            for i in range(3): g = (min(f[i], f[i - 1]), max(f[i], f[i - 1])); o = e.setdefault(g, t); o != t and (by[o].append(t), by[t].append(o))
        for _ in range(6):      # like its neighbours where it looks nearly that way, so that the pieces come out large
            v = n @ W.T; [v.__setitem__((t, c[o]), v[t, c[o]] + .22) for t, q in enumerate(by) for o in q]; v[np.arange(len(F)), c] += .05; c = np.argmax(v, 1)
        s.c = c
        q = np.stack([[m[t] @ X[k][0], m[t] @ X[k][1]] for t, k in enumerate(c)]) // tile; key = c * 10 ** 8 + (q[:, 0] + 5000).astype(int) * 10 ** 4 + (q[:, 1] + 5000).astype(int); par = np.arange(len(F))
        def root(i):
            while par[i] != i: par[i] = par[par[i]]; i = par[i]
            return i
        e = {}
        for t, f in enumerate(F.tolist()):
            for i in range(3):
                g = (min(f[i], f[i - 1]), max(f[i], f[i - 1])); o = e.setdefault(g, t)
                if o != t and key[o] == key[t]: par[root(o)] = root(t)
        g = {}; [g.setdefault(root(t), []).append(t) for t in range(len(F))]; todo = list(g.values()); s.parts = []
        while todo:
            ts = np.array(todo.pop()); r, d = X[c[ts[0]]]; P = V[F[ts]]; U = np.stack([P @ r, P @ d], -1) * dens; lo = np.floor(U.reshape(-1, 2).min(0)) - PAD; w, h = (np.ceil(U.reshape(-1, 2).max(0)) - lo + PAD).astype(int); U = U - lo; buf = np.full((h, w), -1, np.int32); bad = _fill(U, np.argsort(-np.abs(np.cross(U[:, 1] - U[:, 0], U[:, 2] - U[:, 0]))), buf, .12)
            if bad.any() and not bad.all(): todo.append(ts[bad].tolist()); k = np.cumsum(~bad) - 1; ts, U = ts[~bad], U[~bad]; buf[buf >= 0] = k[buf[buf >= 0]]
            s.parts.append(dict(t=ts, uv=U, buf=buf, size=(w, h)))
        s.parts.sort(key=lambda p: -p['size'][1]); x = y = row = 0; page = 0; s.sizes = []; s.uv = np.zeros(F.shape + (2,)); s.page = np.zeros(len(F), int)
        for p in s.parts:
            w, h = p['size']
            if x + w > SIDE: x, y, row = 0, y + row, 0
            if y + h > SIDE: page += 1; x = y = row = 0
            p['at'] = (page, x, y); row = max(row, h); x += w
            while len(s.sizes) <= page: s.sizes.append(0)
            s.sizes[page] = max(s.sizes[page], y + h); s.page[p['t']] = page; s.uv[p['t']] = p['uv'] + [x - w, y]
        s.sizes = [min(SIDE, -(-h // 32) * 32) for h in s.sizes]; s.uv = s.uv / np.stack([np.full(len(F), SIDE), np.array(s.sizes)[s.page]], -1)[:, None]
    def pictures(s, done):
        im = [np.zeros((h, SIDE, 3), np.uint8) for h in s.sizes]
        for p, q in zip(s.parts, done): i, x, y = p['at']; w, h = p['size']; im[i][y:y + h, x:x + w] = q
        return im
    def piece(s, i, light, **k): return Piece(s, s.parts[i], light, **k)
class Piece:
    """one of them, texel for texel: P where it lies, N which way it looks, sun and sky and how free it is, U and D its own right and down"""
    def __init__(s, c, p, light, step=3, raised=1.):
        ts, buf = p['t'], p['buf']; h, w = s.shape = buf.shape; s.dens, s.L, s.raised = c.dens, light, raised; out = buf < 0; i = distance_transform_edt(out, return_distances=False, return_indices=True); t = buf[i[0], i[1]]; T = p['uv'][t]; y, x = np.mgrid[0:h, 0:w] + .5; ax, ay, bx, by, cx, cy = T.reshape(h, w, 6).transpose(2, 0, 1); d = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy); d = np.where(np.abs(d) < 1e-9, 1e-9, d)
        a = ((by - cy) * (x - cx) + (cx - bx) * (y - cy)) / d; b = ((cy - ay) * (x - cx) + (ax - cx) * (y - cy)) / d; B = np.stack([a, b, 1 - a - b], -1); Q = np.clip(B, 0, 1); Q /= Q.sum(-1, keepdims=True); tr = ts[t]; s.P = np.einsum('hwk,hwkj->hwj', B, c.V[c.F[tr]]).astype(np.float32); near = np.einsum('hwk,hwkj->hwj', Q, c.V[c.F[tr]]); s.P = near + np.clip(s.P - near, -60, 60); s.E = near          # past its edge the pattern goes on, but the light is the edge's
        s.F = c.fn[tr]; N = np.einsum('hwk,hwkj->hwj', Q, c.cn[tr]); s.N = N / np.maximum(np.linalg.norm(N, axis=-1, keepdims=True), 1e-9); s.R, s.D = c.X[c.c[ts[0]]]; s.kind = 'up' if c.c[ts[0]] == SIDES else 'down' if c.c[ts[0]] == SIDES + 1 else 'side'
        s.x, s.y, s.z = s.P[..., 0], s.P[..., 1], s.P[..., 2]; g = lambda A, k: A[min(k // 2, A.shape[0] - 1)::k, min(k // 2, A.shape[1] - 1)::k]; s.g = g; s.step = step; q, f = g(s.E, step), g(s.F, step); s.shape_ = q.shape[:2]; sk, nr = light.sky(q.reshape(-1, 3), f.reshape(-1, 3)); s.sky, s.near = s.fine(sk), s.fine(nr); q, f = g(s.E, 2), g(s.F, 2); s.sun = up(light.sunny(q.reshape(-1, 3), f.reshape(-1, 3)).reshape(q.shape[:2]), s.shape)
    def fine(s, a): return up(np.asarray(a).reshape(s.shape_), s.shape)
    def far(s, way, off, back=0., limit=4000.):
        """how far it is that way to whatever is there, from off in front of the surface (or behind it)"""
        q, f = s.g(s.E, s.step).reshape(-1, 3), s.g(s.F, s.step).reshape(-1, 3); return s.fine(s.L.solid.far(q + f * off + np.array([0, back, 0]), way, limit))
    def nz(s, size, octaves=3, seed=0): return noise(s.P, size, octaves, seed)
    def show(s, c, h, wet=None, glow=0., dim=None):
        """the picture: colour c with height h (in texels), under the light. wet: darker, and shines. glow: light of its own; dim: how much of the day gets there"""
        gy, gx = np.gradient(h) if min(h.shape) > 1 else (0 * h, 0 * h); T, B = [a - (s.N @ a)[..., None] * s.N for a in (s.R, s.D)]; N = s.N - s.raised * (gx[..., None] * T + gy[..., None] * B); N /= np.linalg.norm(N, axis=-1, keepdims=True); hb = h - gaussian_filter(h, 2.2); cav = np.clip(1 + .16 * hb, .55, 1.12)
        if wet is not None: c = c * (1 - .42 * wet)[..., None]
        L = s.L.mix(N, s.sun, s.sky, s.near * cav); L = L if dim is None else L * dim[..., None]; o = c * (L + glow) * 1.16
        if wet is not None: r = 2 * (N @ s.L.sun)[..., None] * N - s.L.sun; o = o + (np.clip(r[..., 1], 0, 1) ** 9 * wet * (.10 * s.sky + .16 * s.sun))[..., None] * np.array([.9, 1., 1.])
        return finish(o)
