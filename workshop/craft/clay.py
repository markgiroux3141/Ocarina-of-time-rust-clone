"""Bodies out of clay: soft shapes that melt into each other, skinned, with shade and lamps worked out on themselves. Nothing here is a box."""
from mesh import *
import hashlib, pickle, itertools
class Lit:      # a colour that's done already: export.put leaves it alone
    def __init__(s, c): s.c = c
VOL = []        # every body that throws a shadow: (clay, its place)
def rot(pitch=0., yaw=0., roll=0.):
    """degrees; pitch > 0 looks down, yaw > 0 to its left (+x when it looks to -z), roll > 0 its head to +x"""
    a, b, c = np.radians([-pitch, -yaw, -roll]); X = np.array([[1, 0, 0], [0, np.cos(a), -np.sin(a)], [0, np.sin(a), np.cos(a)]]); Y_ = np.array([[np.cos(b), 0, np.sin(b)], [0, 1, 0], [-np.sin(b), 0, np.cos(b)]]); Z = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]]); return Y_ @ X @ Z
class Clay:
    def __init__(s, lo, hi, h, seed=1):
        s.lo = np.array(lo, float); s.h = h; s.n = np.ceil((np.array(hi, float) - s.lo) / h).astype(int) + 1; s.d = np.full(s.n, 60., np.float32); s.r = np.random.default_rng(seed); s.O = np.zeros(3); s.M = np.eye(3); s.k_ = 1.; s.paint = []; s.extra = []
    def frame(s, at=(0, 0, 0), M=None, k=1.): s.O = np.array(at, float); s.M = np.eye(3) if M is None else M; s.k_ = k; return s
    def w(s, p): return s.O + s.k_ * (np.asarray(p, float) @ s.M.T)
    def _reg(s, lo, hi, pad):
        a = np.clip(np.floor((lo - pad - s.lo) / s.h).astype(int), 0, s.n); b = np.clip(np.ceil((hi + pad - s.lo) / s.h).astype(int) + 1, 0, s.n); sl = tuple(slice(*x) for x in zip(a, b)); g = np.meshgrid(*[s.lo[i] + s.h * np.arange(a[i], b[i]) for i in range(3)], indexing='ij'); return sl, np.stack(g, -1)
    def _mix(s, sl, d, k, cut):
        a = s.d[sl]; k = max(k, 1e-3)
        if cut: q = -d; h = np.maximum(k - np.abs(a - q), 0) / k; s.d[sl] = np.maximum(a, q) + h * h * k / 4
        else: h = np.maximum(k - np.abs(a - d), 0) / k; s.d[sl] = np.minimum(a, d) - h * h * k / 4
    def cone(s, a, b, ra, rb, k=8., cut=False, flat=None):
        a, b = s.w(a), s.w(b); ra, rb, k = ra * s.k_, rb * s.k_, k * s.k_; R = max(ra, rb); sl, P = s._reg(np.minimum(a, b) - R, np.maximum(a, b) + R, 26 + k)
        if 0 in P.shape: return s
        ab = b - a; t = np.clip(((P - a) @ ab) / max(ab @ ab, 1e-6), 0, 1); s._mix(sl, np.linalg.norm(P - a - t[..., None] * ab, axis=-1) - (ra + (rb - ra) * t), k, cut); return s
    def path(s, P, r, k=8., cut=False):
        r = np.broadcast_to(r, len(P))
        for i in range(len(P) - 1): s.cone(P[i], P[i + 1], r[i], r[i + 1], k, cut)
        return s
    def ell(s, c, r, k=8., cut=False, turn=None):
        c = s.w(c); r = np.array(r, float) * s.k_; k = k * s.k_; M = s.M if turn is None else s.M @ turn; R = np.abs(M) @ r; sl, P = s._reg(c - R, c + R, 26 + k)
        if 0 in P.shape: return s
        q = (P - c) @ M; k0 = np.linalg.norm(q / r, axis=-1); k1 = np.linalg.norm(q / r ** 2, axis=-1); s._mix(sl, k0 * (k0 - 1) / np.maximum(k1, 1e-6), k, cut); return s
    def rough(s, amp, size, seed=0):
        """lumps and dents over all of it"""
        r = np.random.default_rng(seed); g = gaussian_filter(r.normal(0, 1, tuple(np.maximum(s.n // max(1, int(size / s.h / 2)) + 3, 4))), 1.); g /= g.std(); c = np.meshgrid(*[np.linspace(1, m - 2, n) for m, n in zip(g.shape, s.n)], indexing='ij'); s.d += amp * map_coordinates(g, c, order=1).astype(np.float32); return s
    def tint(s, c, r, col, a=1., soft=.35, below=0.):
        """a stain in the shape of an egg; below: how far it runs down"""
        s.paint.append((s.w(c), np.array(r, float) * s.k_, s.M.copy(), np.array(col, float), a, soft, below * s.k_)); return s
    def at(s, P, order=1, far=40.): return map_coordinates(s.d, ((np.asarray(P, float) - s.lo) / s.h).T, order=order, mode='constant', cval=far)
    def front(s, p, d=(0, 0, -1), back=90.):
        """where one first meets it, coming from the front of the frame through p"""
        a, D = s.w(p), s.M @ np.array(d, float); t = np.arange(back * s.k_, -back * s.k_, -s.h * .4); v = s.at(a + t[:, None] * D); i = np.argmax(v < 0); return None if not (v < 0).any() else a + t[i] * D
    def skin(s):
        """triangles, a point for every cell the surface goes through"""
        d = s.d; n = s.n - 1; ins = d < 0; c = sum(ins[a:n[0] + a, b:n[1] + b, e:n[2] + e].astype(np.int8) for a, b, e in itertools.product((0, 1), repeat=3)); cell = (c > 0) & (c < 8); idx = np.argwhere(cell); no = np.full(cell.shape, -1); no[cell] = np.arange(len(idx)); S_ = np.zeros((len(idx), 3)); W_ = np.zeros(len(idx))
        for ax in range(3):
            for o in itertools.product((0, 1), repeat=2):
                a = idx.copy(); oo = [i for i in range(3) if i != ax]; a[:, oo[0]] += o[0]; a[:, oo[1]] += o[1]; b = a.copy(); b[:, ax] += 1; u, v = d[tuple(a.T)], d[tuple(b.T)]; m = (u < 0) != (v < 0); t = np.where(m, u / np.where(m, u - v, 1), 0); p = a.astype(float); p[:, ax] += t; S_[m] += p[m]; W_[m] += 1
        V = s.lo + s.h * (S_ / W_[:, None]); F = []
        for ax in range(3):
            u, v = [(1, 2), (2, 0), (0, 1)][ax]; A = ins[tuple(slice(0, -1) if i == ax else slice(1, -1) for i in range(3))]; B = ins[tuple(slice(1, None) if i == ax else slice(1, -1) for i in range(3))]; e = np.argwhere(A != B); up = A[tuple(e.T)]; e[:, u] += 1; e[:, v] += 1; q = []
            for du, dv in ((-1, -1), (0, -1), (0, 0), (-1, 0)): z = e.copy(); z[:, u] += du; z[:, v] += dv; q.append(no[tuple(z.T)])
            q = np.stack(q, 1); q = np.where(up[:, None], q, q[:, ::-1]); F += [q[:, [0, 1, 2]], q[:, [0, 2, 3]]]
        F = np.concatenate(F); F = F[(F >= 0).all(1)]; g = np.stack([s.at(V + np.eye(3)[i] * s.h * .8) - s.at(V - np.eye(3)[i] * s.h * .8) for i in range(3)], -1); return V, norm(g), F
    def mesh(s, mat='idol', per=110., col=(1., 1., 1.), seed=0):
        """what one sees, as a mesh about the clay's own origin, its tint holding the stains and the shade it gives itself"""
        V, N, F = s.skin(); ao = np.ones(len(V)); 
        for r_, k in ((s.h * 1.2, .9), (s.h * 2.6, .8), (s.h * 5.5, .7), (s.h * 11, .5)): ao -= k * np.clip((r_ - s.at(V + N * r_)) / r_, 0, 1.6) * .42
        ao = np.clip(ao, .10, 1); C = np.ones((len(V), 3)) * np.array(col); r = np.random.default_rng(seed); g = gaussian_filter(r.normal(0, 1, (24, 24, 24)), 1.5); g /= g.std(); nz = map_coordinates(g, ((V - s.lo) / (s.n * s.h) * 22).T, order=1); C *= (1 + .10 * nz)[:, None]; C *= np.where(nz[:, None] > .6, np.array([.92, .86, .74]), 1)
        for c, rr, M, col_, a, soft, below in s.paint:
            q = V - c; 
            if below: q = q.copy(); q[:, 1] += np.clip(-q[:, 1], 0, below); fade = np.clip(1 + (V - c)[:, 1] / max(below, 1) * .85, 0, 1); streak = .55 + .45 * np.sin(V[:, 0] * .9 + 2 * np.sin(V[:, 2] * .23)) 
            else: fade, streak = 1., 1.
            k = np.linalg.norm((q @ M) / rr, axis=1); m = sm(1 + soft, 1 - soft * .3, k) * a * fade * streak; C = C * (1 - m[:, None]) + C * col_ * m[:, None]
        ax = np.abs(N).argmax(1); fa_ = np.abs(N[F].sum(1)).argmax(1); P = V[F]; uv = np.where((fa_ == 0)[:, None, None], P[..., [2, 1]], np.where((fa_ == 1)[:, None, None], P[..., [0, 2]], P[..., [0, 1]])) / per; uv[..., 1] *= -1; return [(V, N, F, uv, mat, C * ao[:, None])]
def lamplight(P, N, amb, n=2, gain=1.):
    """light on bodies: the lamps, past the walls and past every other body"""
    P = np.asarray(P, np.float32); N = np.asarray(N, np.float32); O = P + N * 5; L = np.zeros((len(P), 3)); lo, hi = O.min(0), O.max(0)
    for Q, col, R, size in LAMP:
        if (np.maximum(np.maximum(lo - Q, Q - hi), 0) ** 2).sum() > (R * 3.4) ** 2: continue
        BX = near(np.minimum(lo, Q), np.maximum(hi, Q), 5, False); d = Q - O; l = np.linalg.norm(d, axis=1); q = d / np.maximum(l, 1e-3)[:, None]; nd = np.clip((q * N).sum(-1) * .85 + .15, 0, 1); see = (hit(O, q.astype(np.float32), BX) > l - size * 2.2).astype(float)
        for c, o in VOL:
            a, b = c.lo + o, c.lo + o + c.n * c.h
            if (np.maximum(hi, Q) < a).any() or (np.minimum(lo, Q) > b).any(): continue
            m = np.zeros(len(P))
            for t in np.linspace(.03, .97, 26) ** 1.4: X_ = O + d * t - o; m += c.at(X_) < -1.5
            see *= np.clip(1 - m / 1.6, 0, 1)
        L += (nd * see / (1 + (l / R) ** 2) * np.clip(1 - (l / (R * 3.4)) ** 2, 0, 1))[:, None] * col
    return L * gain + np.array(amb) * (.62 + .38 * N[:, 1:2])
def lit(ms, at, amb, gain=1.05, k=.62, turn=0.):
    """meshes, coloured as they'd be at that spot; still about their own middle"""
    o = []
    for V, N, F, U, m, t in ms: M = move([(V, N, F, U, m, t)], at, turn)[0]; L = expose(lamplight(M[0], M[1], amb) * k, dict(gain=gain)); o.append((V, N, F, U, m, Lit(np.clip(L * (t if np.ndim(t) else np.array(t)), 0, 1))))
    return o
def shadow_boxes(c, at, size=34.):
    """roughly where it is, for the walls' and floors' own shade"""
    k = max(1, int(size / c.h)); o = []; n = c.n // k
    m = np.stack([c.d[i::k, j::k, l::k][:n[0], :n[1], :n[2]] < -3 for i in (k // 2,) for j in (k // 2,) for l in (k // 2,)]).any(0)
    for i in range(n[0]):       # in runs up and down
        for l in range(n[2]):
            j = 0
            while j < n[1]:
                if m[i, j, l]:
                    e = j
                    while e < n[1] and m[i, e, l]: e += 1
                    a = c.lo + np.array([i, j, l]) * k * c.h; b = c.lo + np.array([i + 1, e, l + 1]) * k * c.h; o.append(np.concatenate([a + at, b + at]).astype(np.float32)); j = e
                j += 1
    return o
def look(ms, out, view=(0, 0), size=(520, 620), k=None, mid=None, tex=None):
    """a quick picture, no game: flat triangles from far to near"""
    R_ = rot(view[0], view[1]); P, C = [], []
    for V, N, F, U, m, t in ms:
        q = np.asarray(V) @ R_; l = np.clip(np.asarray(N) @ R_ @ norm(np.array([-.35, .5, -.75])), 0, 1) * .75 + .25; c = (t.c if isinstance(t, Lit) else l[:, None] * np.broadcast_to(np.array(t, float), (len(V), 3)) * dict(gum=np.array([.42, .10, .09]), fang=np.array([.85, .66, .28]), idol=np.array([.66, .62, .54])).get(m, .6)); P.append(q[F]); C.append(np.broadcast_to(c, (len(V), 3))[F].mean(1))
    P, C = np.concatenate(P), np.concatenate(C); fr = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])[:, 2] < 0; P, C = P[fr], C[fr]; o = np.argsort(-P[..., 2].mean(1)); lo, hi = P.reshape(-1, 3).min(0), P.reshape(-1, 3).max(0); mid = (lo + hi) / 2 if mid is None else np.array(mid) @ R_; k = k or min(size[0] / (hi - lo)[0], size[1] / (hi - lo)[1]) * .94; im = Image.new('RGB', size, (24, 26, 34)); d = ImageDraw.Draw(im); X_ = size[0] / 2 + (P[..., 0] - mid[0]) * k; Y_ = size[1] / 2 - (P[..., 1] - mid[1]) * k; C = (np.clip(C, 0, 1) ** .8 * 255).astype(int)
    for i in o: d.polygon([(X_[i, 0], Y_[i, 0]), (X_[i, 1], Y_[i, 1]), (X_[i, 2], Y_[i, 2])], fill=tuple(C[i]))
    if out: im.save(out)
    return im
