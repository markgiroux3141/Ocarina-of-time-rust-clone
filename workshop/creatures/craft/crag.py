"""Stone that is alive: bodies broken into flat facets with cracks between them, boulders, basalt columns, crystals; and what is
forged onto them: plate, rivets, chain, hammers. On top of clay.py. A body made with Crag has to go through lighten() once it's all there."""
from clay import *
from folk import Pic, fill
from scipy.spatial import cKDTree, HalfspaceIntersection
# what they're quarried from: (light, tint). The last is the picture
BASALT, GRANITE, SANDSTONE, SLATE_, OBSIDIAN, IRONSTONE, LIMESTONE = (.37, .37, .42), (.66, .61, .58), (.80, .56, .36), (.44, .50, .56), (.20, .18, .25), (.60, .34, .24), (.82, .79, .70)
def stony(name, crease=38):
    """a body with the pictures of stone and of forged things"""
    b = clay(name); b.crease = crease; yy, xx = np.mgrid[0:64, 0:64]
    def rn(s, a, k, w=64, h=64): g = gaussian_filter(np.random.default_rng(s).normal(0, 1, (h, w)), (a, k), mode='wrap'); return (g - g.mean()) / g.std()
    line = lambda s, a, k, w: np.clip(1 - np.abs(rn(s, a, k)) / w, 0, 1); lit = lambda L: L[..., None] * np.array([1, .98, .95])
    chip = np.clip(rn(3, 1.1, 1.1) - 1.5, 0, 1); pit = np.clip(rn(4, 1., 1.) - 1.6, 0, 1); relief = rn(1, 5, 5); hi = np.roll(relief, (1, 1), (0, 1)) - relief
    L = .80 + .08 * relief + .05 * rn(2, .8, .8) + .30 * hi; T = lit(L); T *= (1 - .55 * line(5, 4, 4, .07))[..., None]; T += (chip * .30)[..., None]; T *= (1 - .55 * pit)[..., None]; b.pic('crag', np.clip(T, 0, 1))
    g1, g2 = rn(6, .75, .75), rn(7, .9, .9); T = lit(.78 + .06 * relief + .2 * hi); T *= (1 - .5 * (g1 > 1.2))[..., None]; T = np.where((g2 > 1.35)[..., None], T * .3 + .7 * np.array([1, .95, .9]), T); T *= (1 - .4 * line(5, 4, 4, .06))[..., None]; b.pic('speck', np.clip(T, 0, 1))
    s = np.sin(yy * 2 * np.pi / 64 * 5 + .9 * rn(8, 4, 9)) ; T = lit(.78 + .10 * s + .05 * rn(9, .7, 3) + .15 * hi); T *= np.where((s > .6)[..., None], [1.02, .90, .78], 1); T *= (1 - .5 * line(10, 1.6, 9, .10))[..., None]; b.pic('strata', np.clip(T, 0, 1))
    L = .72 + .05 * rn(11, 6, 6); sw = np.sin((xx + yy) * 2 * np.pi / 64 * 2 + 1.6 * rn(12, 8, 8)); T = L[..., None] * np.array([.95, .93, 1.05]); T += (np.clip(sw - .72, 0, 1) * 1.5)[..., None] * np.array([.9, .85, 1.1]); b.pic('gloss', np.clip(T, 0, 1))
    m = rn(13, 2.4, 2.4); T = np.ones((64, 64, 3)) * [1., .34, .04]; T += sm(.1, 1.3, m)[..., None] * np.array([.1, .52, .30]); T *= (1 - .45 * sm(.3, 1.4, -m))[..., None]; b.pic('magma', np.clip(T, 0, 1), lit=False); b.pic('ember_', np.clip(T * .9 + .1, 0, 1), lit=False)
    # hammered iron, one plate to a picture: a rolled edge, rivets in the corners, blows, a scratch or two
    def plate(nm, base, rust, seed, riv=True, trim=None, two=True):
        r = np.random.default_rng(seed); L = .66 + .05 * rn(seed, 6, 6) + .02 * rn(seed + 1, .7, .7)
        for _ in range(16): cx, cy, q = *r.uniform(4, 60, 2), r.uniform(4, 8); d = np.hypot(xx - cx, yy - cy) / q; L += .10 * np.exp(-((d - .95) / .16) ** 2) * ((yy - cy) > 0) - .06 * (d < .9)
        for _ in range(5): x0, y0, a = *r.uniform(6, 50, 2), r.uniform(-.5, .9); L += .22 * (np.abs((yy - y0) - np.tan(a) * (xx - x0)) < .6) * (np.abs(xx - x0) < r.uniform(4, 12))
        T = L[..., None] * np.array(base); w = (sm(.5, 1.6, rn(seed + 2, 4, 4)) * .8)[..., None]; T = T * (1 - w) + w * np.array(rust) * (.8 + .1 * rn(seed + 3, 1, 1))[..., None]; e = np.minimum.reduce([xx, yy, 63 - xx, 63 - yy]); T *= np.where(e == 5, .42, 1)[..., None]; T = np.where((e < 5)[..., None], (np.array(trim) if trim else T * 1.12) * (.86 + .10 * rn(seed + 4, 2, 2)[..., None] + .2 * (e == 3)[..., None]), T); T *= np.where(e == 0, .4, 1)[..., None]
        if riv:
            for cx in (11, 32, 53):
                for cy in (11, 53): d = np.hypot(xx - cx, yy - cy); T = np.where((d < 3.9)[..., None], T * .35, T); T = np.where((d < 2.8)[..., None], np.array(base) * (.86 - .13 * (xx - cx + yy - cy) / 2)[..., None], T)
        b.pic(nm, np.clip(T, 0, 1), 'repeat', two); return nm
    b.plate = plate; plate('plate', (.80, .82, .88), (.40, .20, .11), 20); plate('black', (.42, .42, .48), (.34, .17, .10), 30, trim=(.62, .44, .22)); plate('red', (.66, .20, .15), (.24, .10, .08), 40, trim=(.78, .58, .28)); plate('sheet', (.62, .62, .66), (.42, .22, .12), 50, False); plate('plate_', (.74, .76, .82), (.40, .20, .11), 60, False); plate('black_', (.44, .44, .50), (.34, .17, .10), 70, False); plate('red_', (.62, .20, .15), (.24, .10, .08), 80, False)
    b.has('hide_', '#4a3324', 'leather'); b.has('haft', '#5b4029', 'wood', 32, 64); b.has('rope', '#9a8458', 'fur', 16, 16); b.pics['hide_']['two'] = True; b.pics['fang']['two'] = False
    q = np.clip(1 - np.abs(rn(14, 4, 4)) * 5, 0, 1); T = (.62 + .16 * rn(15, 6, 3) + .25 * q)[..., None] * np.ones(3); T += (np.clip(np.sin((xx * 2 + yy) * 2 * np.pi / 64 * 2) - .8, 0, 1) * 1.6)[..., None]; b.pic('gem', np.clip(T, 0, 1), lit=False); return b
class Crag(Flesh):
    """Flesh that broke: each patch of about `cell` is flat, with a crack round it. ember: f(points) -> 0..1, where the cracks glow"""
    def __init__(s, b, h=1.6, seed=1, bone='chest', cell=9., flat=.8, amp=1.5, cut=.8, wide=.9, ember=None, share=.42): super().__init__(b, h, seed, bone); s.share = share; s.seam = 'magma'; s.cell, s.flat, s.amp, s.cut, s.wide, s.ember = cell, flat, amp, cut, wide, ember
    def near(s, P):
        d, i = s.tree.query(P, k=2); Q = s.Q[i]; e = np.linalg.norm(Q[:, 1] - Q[:, 0], axis=1); lo, hi = i.min(1), i.max(1); z = np.sin(lo * 12.9898 + hi * 78.233 + s.seed) * 43758.5453; s.deep = np.where(z - np.floor(z) < s.share, 1., .16); return i[:, 0], (d[:, 1] ** 2 - d[:, 0] ** 2) / np.maximum(2 * e, 1e-6)      # whose patch, and how far from its edge; deep: which of the edges are cracks
    def fill(s):
        super().fill(); r = np.random.default_rng(s.seed + 99); n = np.ceil(s.n * s.h / s.cell).astype(int) + 1; G = np.stack(np.meshgrid(*[np.arange(k) for k in n], indexing='ij'), -1).reshape(-1, 3) + r.uniform(-.42, .42, (n.prod(), 3)) + .5; Q = s.lo + G * s.cell; D = s.at(Q); Q = Q[np.abs(D) < s.cell * .75]
        g = np.stack([s.at(Q + np.eye(3)[i] * s.h) - s.at(Q - np.eye(3)[i] * s.h) for i in range(3)], -1); N = g / np.maximum(np.linalg.norm(g, axis=1), 1e-9)[:, None]; N += r.normal(0, .10, N.shape); N /= np.linalg.norm(N, axis=1)[:, None]; s.Q = Q - s.at(Q)[:, None] * N; s.N = N; s.off = r.uniform(-.45, .45, len(Q)) * s.amp; s.tree = cKDTree(s.Q)
        w = np.abs(s.D) < s.amp + s.h * 3; P = s.lo + np.argwhere(w) * s.h; i, e = s.near(P); d = s.D[w]; pl = np.einsum('ij,ij->i', P - s.Q[i], s.N[i]); s.D[w] = d + np.clip((pl - d) * s.flat, -s.amp, s.amp) + s.off[i] + s.cut * s.deep * sm(s.wide * s.h, 0, e)
    def done(s, mat='crag', col=GRANITE, per=24., shade_=1., vary=.10, edge=.16, dark=.62):
        n0 = len(s.b.F); super().done(mat, col, per, shade_); b = s.b; a, z = s.made; P = np.array(b.P[a:z]); i, e = s.near(P); r = np.random.default_rng(s.seed + 7); v = 1 + r.normal(0, vary, len(s.Q)); warm = r.normal(0, vary * .35, len(s.Q)); g = sm(1.15 * s.h, .1 * s.h, e) * s.deep; dp = s.deep
        k = v[i] * (1 - dark * g) * (1 + edge * sm(1.0 * s.h, 1.5 * s.h, e) * sm(3.2 * s.h, 1.9 * s.h, e)); C = np.array(b.C[a:z]); c0 = np.array(col, float); C = .3 * C + .7 * (C.mean(1) / c0.mean())[:, None] * c0; C = C * k[:, None] * np.stack([1 + warm[i], np.ones(len(P)), 1 - warm[i]], -1); m = s.ember(P) * g if s.ember else np.zeros(len(P))
        halo = (s.seam == 'magma') * dp * sm(3.2 * s.h, 0, e) * (s.ember(P) if s.ember else 0); C = C * (1 - .55 * np.reshape(halo * np.ones(len(P)), (-1, 1))) + .55 * np.reshape(halo * np.ones(len(P)), (-1, 1)) * C.clip(.25) * np.array([2.2, .75, .3]); b.C[a:z] = list(np.clip(C, 0, 1))
        b.__dict__.setdefault('crags', []).append((s, mat, a, z, n0, len(b.F))); return s
def lay(L, H, W):
    """triangles with the lengths of their sides side by side in a picture W wide: where each one's corners go, and how high it gets"""
    base = L.argmax(1); a, b, c = (np.take_along_axis(L, ((base + k) % 3)[:, None], 1)[:, 0] for k in (0, 1, 2)); x = np.clip((a * a + c * c - b * b) / np.maximum(2 * a, 1e-9), 0, a); h = np.sqrt(np.maximum(c * c - x * x, 0)); w, t = np.ceil(a) + 3, np.ceil(h) + 3; o = np.lexsort((-w, -t)); at = np.zeros((len(L), 2)); X = Y = 0; top = 0
    for k in o:
        if X + w[k] > W: X = 0; Y += top; top = 0
        top = max(top, t[k]); at[k] = X, Y; X += w[k]
    U = np.zeros((len(L), 3, 2)); r = np.arange(len(L)); U[r, base] = at + 1.5; U[r, (base + 1) % 3] = at + 1.5 + np.stack([a, a * 0], 1); U[r, (base + 2) % 3] = at + 1.5 + np.stack([x, h], 1); return U, int(Y + top), np.stack([w, t], 1).astype(int), at.astype(int)
def closest(P, A):
    """the spot of each triangle A (n, 3, 3) nearest to its point P (n, 3), as shares of its corners; and how far it is"""
    a, b, c = A[:, 0], A[:, 1], A[:, 2]; u, v, w = b - a, c - a, P - a; d00, d01, d11, d20, d21 = (np.einsum('ij,ij->i', x, y) for x, y in ((u, u), (u, v), (v, v), (w, u), (w, v))); q = np.maximum(d00 * d11 - d01 * d01, 1e-12); s_ = (d11 * d20 - d01 * d21) / q; t = (d00 * d21 - d01 * d20) / q; B = np.clip(np.stack([1 - s_ - t, s_, t], 1), 0, 1); B /= B.sum(1)[:, None]; return B, np.linalg.norm(np.einsum('ij,ijk->ik', B, A) - P, axis=1)
def lighten(b, keep=.17, dens=2.2, W=512, name='stone'):
    """the living stone with a sixth of its triangles: the flat of it stays flat, and what was in the corners' colours is painted into one
    picture. Where it glows (or was mended) a second one lies over it"""
    import fast_simplification as fs
    P, C, F, T = np.array(b.P), np.array(b.C), b.F, b.T; gone = np.zeros(len(P), bool); drop = np.zeros(len(F), bool); new = []; hi_bones = np.array(b.B, object)
    for g, mat, a, z, f0, f1 in b.crags:
        hf = np.array(F[f0:f1]) - a; hp, hc, ht = P[a:z], C[a:z], np.array(T[f0:f1]); p, f = fs.simplify(hp.astype(np.float32), hf.astype(np.int32), target_reduction=1 - keep, agg=7); p = p.astype(float); n = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]]); f = f[np.linalg.norm(n, axis=1) > 1e-3]; bn = hi_bones[a:z][cKDTree(hp).query(p)[1]]; new.append((g, mat, p, f, bn, hp, hf, hc, ht)); gone[a:z] = True; drop[f0:f1] = True
    m = np.cumsum(~gone) - 1; keepf = np.nonzero(~drop)[0]; b.F = [tuple(m[list(F[i])]) for i in keepf]; b.T, b.M, b.K = ([x[i] for i in keepf] for x in (b.T, b.M, b.K)); b.P, b.B, b.C = ([x[i] for i in np.nonzero(~gone)[0]] for x in (b.P, b.B, b.C)); b.n = len(b.P)
    L = np.concatenate([np.stack([np.linalg.norm(p[f[:, (k + 1) % 3]] - p[f[:, k]], axis=1) for k in range(3)], 1) for _, _, p, f, *_ in new]) * dens; U, H, size, at = lay(L, None, W); I = np.zeros((H, W, 3)); O = np.zeros((H, W)); seam = 'magma'; k0 = 0; over = []
    for g, mat, p, f, bn, hp, hf, hc, ht in new:
        n = len(f); u, s_, o = U[k0:k0 + n], size[k0:k0 + n], at[k0:k0 + n]; cnt = s_[:, 0] * s_[:, 1]; t = np.repeat(np.arange(n), cnt); q = np.arange(cnt.sum()) - np.repeat(np.cumsum(cnt) - cnt, cnt); ix, iy = o[t, 0] + q % s_[t, 0], o[t, 1] + q // s_[t, 0]; ok = (ix < W) & (iy < H); t, ix, iy = t[ok], ix[ok], iy[ok]; x, y = ix + .5, iy + .5
        A, B_, D = u[t, 0], u[t, 1], u[t, 2]; det = (B_[:, 0] - A[:, 0]) * (D[:, 1] - A[:, 1]) - (D[:, 0] - A[:, 0]) * (B_[:, 1] - A[:, 1]); det = np.where(np.abs(det) < 1e-6, 1e-6, det); l1 = ((x - A[:, 0]) * (D[:, 1] - A[:, 1]) - (D[:, 0] - A[:, 0]) * (y - A[:, 1])) / det; l2 = ((B_[:, 0] - A[:, 0]) * (y - A[:, 1]) - (x - A[:, 0]) * (B_[:, 1] - A[:, 1])) / det; S = np.stack([1 - l1 - l2, l1, l2], 1); near_ = S.min(1) > -1.2; S = np.clip(S, 0, 1); S /= S.sum(1)[:, None]; X = np.einsum('ij,ijk->ik', S, p[f[t]])
        tri = hp[hf]; _, c = cKDTree(tri.mean(1)).query(X, k=6); best = np.full(len(X), 1e9); col = np.zeros((len(X), 3)); uv = np.zeros((len(X), 2))
        for j in range(6): B, d = closest(X, tri[c[:, j]]); w = d < best; best[w] = d[w]; col[w] = np.einsum('ij,ijk->ik', B[w], hc[hf[c[w, j]]]); uv[w] = np.einsum('ij,ijk->ik', B[w], ht[c[w, j]])
        I[iy, ix] = np.clip(col * sample(b.pics[mat]['a'], uv[:, 0], uv[:, 1], 'repeat')[:, :3], 0, 1); glow_ = np.zeros(n, bool)
        if g.ember:
            seam = g.seam; _, e = g.near(X); v = np.clip(g.ember(X), 0, 1) * g.deep; lit = (v > .22) & (e < (.18 + .55 * v) * (g.h if g.h > 1.3 else 1.) * (.75 if seam == 'brass' else 1)); O[iy, ix] = lit; glow_[np.unique(t[lit])] = True; h = np.clip(v * sm(3.4, 0, e), 0, 1)[:, None] * .5
            if seam == 'magma': I[iy, ix] = I[iy, ix] * (1 - h) + h * np.clip(I[iy, ix].mean(1)[:, None] * [3.0, 1.0, .35], .0, 1)
        i0 = b.corners(p, list(bn), 1.)[0]; gr = len(b.F) + 1; sc = u / [W, H]; b.F += [tuple(q + i0) for q in f]; b.T += list(sc); b.M += [name] * n; b.K += [gr] * n
        if glow_.any(): N = np.zeros_like(p); fn = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]]); [np.add.at(N, f[:, k], fn) for k in range(3)]; N /= np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None]; used = np.unique(f[glow_]); mp = np.full(len(p), -1); mp[used] = np.arange(len(used)); j0 = b.corners(p[used] + N[used] * .22, list(bn[used]), 1.)[0]; b.F += [tuple(q) for q in mp[f[glow_]] + j0]; b.T += list(sc[glow_]); b.M += [name + '_over'] * int(glow_.sum()); b.K += [gr + 1] * int(glow_.sum())
        k0 += n
    b.pic(name, I, 'clamp')
    if O.any(): yy, xx = np.mgrid[0:H, 0:W]; b.pic(name + '_over', np.dstack([b.pics[seam]['a'][yy % 64, xx % 64, :3] if seam in b.pics else np.ones((H, W, 3)), O]), 'clamp', False, seam != 'magma')
    b.crags = []
def rock(b, at, size, bone, mat='crag', col=GRANITE, seed=1, turn=(0, 0, 0), n=14, box=True, per=20., low=.55, bevel=.80):
    """a boulder with flat sides and worn edges. size: half of how wide, high and deep. box: more of a block than a lump"""
    r = np.random.default_rng(seed); i = np.arange(n) + .5; y = 1 - 2 * i / n; q = np.sqrt(1 - y * y); a = np.pi * (1 + 5 ** .5) * i + r.uniform(0, 6); D = np.stack([np.cos(a) * q, y, np.sin(a) * q], -1) + r.normal(0, .16, (n, 3)); D /= np.linalg.norm(D, axis=1)[:, None]; o = r.uniform(.84, 1.0, n) * (1.14 if box else 1)
    if box: X = np.concatenate([np.eye(3), -np.eye(3)]) + r.normal(0, .09, (6, 3)); D = np.concatenate([D, X / np.linalg.norm(X, axis=1)[:, None]]); o = np.concatenate([o, r.uniform(.78, .95, 6)])
    hs = HalfspaceIntersection(np.c_[D, -o], np.zeros(3)); V_ = np.unique(hs.intersections.round(6), axis=0); R = rot(*turn) if np.ndim(turn) == 1 else turn; W_ = lambda p: V(*at) + (p * np.array(size, float)) @ R.T; col = np.array(col, float); hit = W_(V_); y0, y1 = hit[:, 1].min(), hit[:, 1].max()
    for k in range(len(D)):
        p = V_[np.abs(V_ @ D[k] - o[k]) < 1e-4]
        if len(p) < 3: continue
        c = p.mean(0); u = nrm(p[0] - c); v = np.cross(D[k], u); p = p[np.argsort(np.arctan2((p - c) @ v, (p - c) @ u))]; p = W_(p); c = p.mean(0); nn = np.cross(p[1] - p[0], p[2] - p[1]); 
        if nn @ (c - V(*at)) < 0: p = p[::-1]; nn = -nn
        nn = nrm(nn); m = len(p); t = col * r.uniform(.84, 1.10); sh = lambda q: (low + (1 - low) * np.clip((q[:, 1] - y0) / max(y1 - y0, 1e-6), 0, 1))[:, None]; x = nrm(np.cross((0, 1, 0) if abs(nn[1]) < .9 else (1, 0, 0), nn)); yv = np.cross(nn, x); of = r.uniform(0, 1, 2); uv = lambda q: (q @ x / per + of[0], -q @ yv / per + of[1]); I = c + (p - c) * bevel - nn * 0; g = len(b.F) + 1
        io = b.corners(p, bone, np.clip(t * 1.30 * sh(p), 0, 1)); ii = b.corners(I, bone, np.clip(t * sh(I), 0, 1)); ic = b.corners(c, bone, np.clip(t * .92 * sh(c[None])[0], 0, 1))[0]
        for j in range(m): l = (j + 1) % m; b.quad((io[j], io[l], ii[l], ii[j]), (uv(p[j]), uv(p[l]), uv(I[l]), uv(I[j])), mat, g); b.tri((ii[j], ii[l], ic), (uv(I[j]), uv(I[l]), uv(c)), mat, g)
def prism(b, p, d, r, L, bone, mat='crag', col=BASALT, n=6, tip=0., phase=0., per=14.):
    """a column of n sides from p along d: flat on top, or with a point (tip: how much of its length)"""
    p, d = V(*p), nrm(d); col = np.array(col, float); up = (0, 0, 1) if abs(d[2]) < .8 else (1, 0, 0); P = [p, p + d * L * (1 - tip) - d * (0 if tip else r * .25), p + d * L]; R = [r * .96, r, .04 if tip else r * .78]
    a = 2 * np.pi * (np.arange(n) + phase) / n; x = nrm(np.cross(up, d)); y = np.cross(d, x); T = [col * .5, col, np.clip(col * 1.35, 0, 1)]; O = [q + np.outer(np.cos(a) * w, x) + np.outer(np.sin(a) * w, y) for q, w in zip(P, R)]; g = len(b.F) + 10
    for k in range(n):
        l = (k + 1) % n; v = .88 + .24 * ((k * 7 + int(L * 3)) % 5) / 4; c = [b.corners([O[i][k], O[i][l]], bone, np.clip(T[i] * v, 0, 1)) for i in range(3)]
        for i in range(2): z0, z1 = (0, L * (1 - tip)) if i == 0 else (L * (1 - tip), L); q = (c[i][0], c[i][1], c[i + 1][1], c[i + 1][0]); w = ((0, -z0 / per), (r / per, -z0 / per), (r / per, -z1 / per), (0, -z1 / per)); (b.quad(q, w, mat, g + k * 2 + i) if i == 0 or not tip else b.tri(q[:3], w[:3], mat, g + k * 2 + i))
    if not tip: c = b.corners(O[2], bone, np.clip(col * 1.22, 0, 1)); m = b.corners(P[2], bone, np.clip(col * 1.05, 0, 1))[0]; [b.tri((c[k], c[(k + 1) % n], m), [(.5 + .4 * np.cos(z), .5 + .4 * np.sin(z)) for z in (a[k], a[(k + 1) % n])] + [(.5, .5)], mat, g + 90) for k in range(n)]
def columns(b, at, d, n, r, L, bone, col=BASALT, seed=1, mat='crag', peak=1., wide=1., round_=.35, lean=.10):
    """basalt, as at the seaside: standing six-sided pillars, tallest in the middle"""
    g = np.random.default_rng(seed); at, d = V(*at), nrm(d); x = nrm(np.cross((0, 0, 1) if abs(d[2]) < .8 else (1, 0, 0), d)); y = np.cross(d, x); C = sorted(((np.hypot(i + j / 2, j * .866), i + j / 2, j * .866) for i in range(-5, 6) for j in range(-5, 6)))[:n]; m = max(c[0] for c in C) + 1e-6
    for q, u, v in C: e = nrm(d + (x * u * wide + y * v) * lean / max(m, 1)); l = L * (1 - peak * .62 * (q / m) ** 1.3) * g.uniform(.80, 1.12); p = at + (x * u * wide + y * v) * r * 1.76 - d * round_ * r * q * q * .5; prism(b, p - e * r * 1.6, e, r * g.uniform(.93, 1.0), l + r * 1.6, bone, mat, np.array(col) * g.uniform(.82, 1.14), phase=.5 if wide == 1 else 0)
def crystals(b, at, d, n, r, L, bone, col=(.62, .36, .86), seed=1, fan=.55, spread=1.):
    g = np.random.default_rng(seed); d = nrm(d)
    for i in range(n): q = g.normal(0, 1, 3); q = nrm(q - d * (q @ d)); f = np.sqrt((i + .3) / n); prism(b, V(*at) + q * r * 2 * f * spread - d * r * .6, nrm(d + q * fan * f), r * g.uniform(.6, 1.1) * (1 - .4 * f), L * g.uniform(.7, 1.15) * (1 - .45 * f), bone, 'gem', np.array(col) * g.uniform(.8, 1.15), tip=.34, per=9)
# ---------------------------------------------------------------- the smithy
def bar(b, p, q, a, c, bone, mat='sheet', up=(0, 1, 0), uv=(1, 1), tint=1., end=1., caps=True):
    """a block along p-q, a wide and c deep; end: how much wider its far end is"""
    k = 2 ** .5 / 2; p, q = V(*p), V(*q); b.tube([p, q], [(a * k, c * k), (a * k * end, c * k * end)], bone, mat, 4, up=up, phase=.5, uv=uv, tint=tint, caps=(mat, mat) if caps else (None, None))
def cut(b, P, at, X, Y, thick, bone, mat='sheet', rim=None, bev=0., uvk=None, tint=1.):
    """a flat piece sawn out of plate: its outline P [(x, y)], laid along X and Y at `at`. bev: how far in the edge has been ground"""
    P = np.array(P, float); X, Y = nrm(X), nrm(Y); Z = nrm(np.cross(X, Y)); at = V(*at); lo, hi = P.min(0), P.max(0); c = P.mean(0); uv = lambda q: tuple((np.array([q[0] - lo[0], hi[1] - q[1]]) / (hi - lo)) if uvk is None else np.array([q[0], -q[1]]) / uvk); n = len(P); A = (np.roll(P[:, 0], -1) * P[:, 1] - np.roll(P[:, 1], -1) * P[:, 0]).sum(); P = P if A < 0 else P[::-1]; w = lambda q, z: at + X * q[0] + Y * q[1] + Z * z; I = c + (P - c) * (1 - bev) if bev else P; t = np.array(tint) * np.ones(3)
    for s in (1, -1):
        g = len(b.F) + 1; i = b.corners([w(q, s * thick / 2) for q in I], bone, t); m = b.corners(w(c, s * thick / 2), bone, t)[0]
        for k in range(n): l = (k + 1) % n; f = (i[k], i[l], m) if s > 0 else (i[l], i[k], m); b.tri(f, [uv(b_) for b_ in ((I[k], I[l], c) if s > 0 else (I[l], I[k], c))], mat, g)
        if bev:
            o = b.corners([w(q, 0) for q in P], bone, np.clip(t * 1.4, 0, 1)); j = b.corners([w(q, s * thick / 2) for q in I], bone, np.clip(t * 1.15, 0, 1)); g += 5000
            for k in range(n): l = (k + 1) % n; b.quad((o[k], o[l], j[l], j[k]) if s > 0 else (o[l], o[k], j[k], j[l]), [uv(z) for z in ((P[k], P[l], I[l], I[k]) if s > 0 else (P[l], P[k], I[k], I[l]))], rim or mat, g)
    if not bev: [b.quad(b.corners([w(P[k], -thick / 2), w(P[(k + 1) % n], -thick / 2), w(P[(k + 1) % n], thick / 2), w(P[k], thick / 2)], bone, t * .8), ((0, 0), (.3, 0), (.3, .08), (0, .08)), rim or mat, len(b.F) + 1) for k in range(n)]
def rivet(b, at, d, r, bone, mat='sheet', tint=1.): lathe(b, at, [(r, -r * .3), (r * .95, r * .25), (r * .55, r * .6), (.02, r * .72)], bone, mat, 6, axis=nrm(d), tint=tint, uv=(.4, .2))
def shell(b, at, d, R, bone, mat='plate', a0=8, a1=80, tiers=3, sq=(1, 1, 1), n=10, flare=.10, roll=0., rep=2, studs=0, tint=1.):
    """lames over a shoulder or a knee: domes one under the other, facing d, each a little wider than the one above"""
    at, d = V(*at), nrm(d); x = nrm(np.cross((0, 0, 1) if abs(d[2]) < .8 else (0, 1, 0), d)); y = np.cross(d, x); a = 2 * np.pi * np.arange(n) / n + roll; sq = np.array(sq, float); T = np.linspace(a0, a1, tiers + 1) * DEG
    ring = lambda th, k: at + (np.outer(np.cos(th) * np.ones(n), d) + np.sin(th) * (np.outer(np.cos(a), x) + np.outer(np.sin(a), y))) * R * k * sq
    for i in range(tiers):
        th = np.linspace(T[i] - (.10 if i else 0), T[i + 1], 3); k = 1 + .035 * (tiers - i); b.loft([ring(th[0], k * .97), ring(th[1], k), ring(th[2], k * (1 + flare)), ring(th[2] + .02, k * (1 + flare) * .93)], bone, mat, (rep, 1), caps=(mat if i == 0 else None, None), tint=[tuple(np.ones(3) * tint * z) for z in (.7, 1, 1, .35)], vs=[.02, .5, .97, 1.], group=len(b.F) + 1)
        for j in range(studs if i == tiers - 1 else 0): p = ring(th[1], k * 1.02)[(j * n // studs) % n]; rivet(b, p, p - at, R * .10, bone, 'brass')
def sleeve(b, a, z, r0, r1, bone, mat='plate', n=9, rep=2, bands=0, lip=.12, tint=1., sq=(1, 1), rim='sheet'):
    """a plate rolled round a limb from a to z"""
    a, z = V(*a), V(*z); d = nrm(z - a); up = (0, 0, 1) if abs(d[2]) < .8 else (1, 0, 0); q = lambda r: (r * sq[0], r * sq[1]); b.tube([a + d * .1, a, a + (z - a) * .5, z, z - d * .1], [q(r0 * .86), q(r0 * (1 + lip)), q((r0 + r1) / 2), q(r1 * (1 + lip)), q(r1 * .86)], bone, mat, n, up=up, uv=(rep, 1), vs=[0, .02, .5, .98, 1], tint=[(.3,) * 3] + [(tint,) * 3] * 3 + [(.3,) * 3])
    for i in range(bands): t = (i + .5) / bands; hoop(b, a + (z - a) * t, (r0 + (r1 - r0) * t) * 1.04, r0 * .07, bone, rim, d, n, sq, 4)
def strap(b, P, w, bone, mat='hide_', t=.6, n=16, tint=1.):
    """a belt through P: wide across the way it goes"""
    P = bend(P, n); c = P.mean(0); T = np.gradient(P, axis=0); I = []; g = len(b.F) + 1; bn = [bone] * n if isinstance(bone, str) else near(P, bone)
    for i in range(n): o = P[i] - c; o = nrm(o - nrm(T[i]) * (o @ nrm(T[i]))); s_ = nrm(np.cross(T[i], o)) * w / 2; I.append(b.corners([P[i] - s_, P[i] + o * t - s_, P[i] + o * t + s_, P[i] + s_], bn[i], np.array([.5, 1, 1, .5])[:, None] * np.ones(3) * tint))
    L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]) / max(w * 3, 1)
    for i in range(n - 1):
        for k in range(3): b.quad((I[i][k], I[i + 1][k], I[i + 1][k + 1], I[i][k + 1]), ((k / 3, L[i]), (k / 3, L[i + 1]), (k / 3 + .33, L[i + 1]), (k / 3 + .33, L[i])), mat, g + k)
def lames(b, P0, P1, h, bone, mat='plate', n=6, rows_=3, lap=.25, out=.9, tint=1.):
    """rows of small plates hanging from a line that goes through P0 to P1 (each a list of points)"""
    A, B = bend(P0, n + 1), bend(P1, n + 1); c = (A.mean(0) + B.mean(0)) / 2; r = np.random.default_rng(4)
    for j in range(rows_):
        for i in range(n):
            u, w = j / rows_, min((j + 1) / rows_ + lap / rows_, 1.08); q = lambda k, t: A[k] + (B[k] - A[k]) * t; o = nrm((q(i, u) + q(i + 1, u)) / 2 - c); o[1] = 0; o = nrm(o); e = out * (rows_ - j) * .6; f = r.normal(0, .25); p = [q(i, u) + o * e, q(i + 1, u) + o * e, q(i + 1, w) + o * (e + out + f), q(i, w) + o * (e + out + f)]; b.quad(b.corners(p[::-1], bone, np.array([.62, .62, 1, 1])[:, None] * np.ones(3) * tint * r.uniform(.8, 1.05)), ((0, 1), (1, 1), (1, 0), (0, 0)), mat, len(b.F) + 1)
    if mat in b.pics: b.pics[mat]['two'] = True
