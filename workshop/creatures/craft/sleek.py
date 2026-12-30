"""Wet skin and fins. A body of Sleek is smooth and has few triangles; what it looks like is worked out for every spot of one picture from
where that spot lies on the body: a pale belly, a dark back, scales, stripes, gills, shine. On top of clay.py; what's forged comes from crag.py."""
from clay import *
from folk import Pic, fill
from crag import lay, shell, strap, lames, cut, bar, rivet
from scipy.spatial import cKDTree
def sleeve(b, a, z, r0, r1, bone, mat='plate', n=9, rep=2, lip=.12, tint=1., rim=None, rimt=1.):
    """rolled round a limb from a to z; crag.py's, but in any colour"""
    a, z = V(*a), V(*z); d = nrm(z - a); t = np.ones(3) * tint; b.tube([a + d * .1, a, a + (z - a) * .5, z, z - d * .1], [r0 * .86, r0 * (1 + lip), (r0 + r1) / 2, r1 * (1 + lip), r1 * .86], bone, mat, n, up=(0, 0, 1) if abs(d[2]) < .8 else (1, 0, 0), uv=(rep, 1), vs=[0, .02, .5, .98, 1], tint=[tuple(t * k) for k in (.3, 1, 1, 1, .3)])
    if rim: hoop(b, z - d * .3, r1 * (1 + lip), .36, bone, rim, d, n, sides=4, tint=rimt)
def noise3(seed, size, soft=1.1):
    g = gaussian_filter(np.random.default_rng(seed).normal(0, 1, (26,) * 3), soft, mode='wrap'); g = (g - g.mean()) / g.std(); return lambda X: map_coordinates(g, ((np.asarray(X) + 300) / size % 26).T, order=1, mode='grid-wrap')
def hue(c): return rgb(c) if isinstance(c, str) else np.array(c, float)
def wet(name, crease=80):
    """a body with the pictures of what grows in the water and what is made there"""
    b = clay(name); b.crease = crease; yy, xx = np.mgrid[0:64, 0:64]
    rn = lambda s, a, k: (lambda g: (g - g.mean()) / g.std())(gaussian_filter(np.random.default_rng(s).normal(0, 1, (64, 64)), (a, k), mode='wrap')); line = lambda s, a, k, w: np.clip(1 - np.abs(rn(s, a, k)) / w, 0, 1)
    q = 1.5 * rn(1, 7, 7) + .4 * rn(2, 3, 3); T = np.stack([.86 + .10 * np.sin(q * 2.1), .84 + .08 * np.sin(q * 2.1 + 2.2), .86 + .11 * np.sin(q * 2.1 + 4.2)], -1); T += (np.clip(np.sin((xx + 2 * yy) * 2 * np.pi / 64) - .75, 0, 1) * .7)[..., None]; T *= (1 - .18 * line(3, 3, 9, .10))[..., None]; b.pic('nacre', np.clip(T, 0, 1))
    r = np.abs(((xx / 64 * 6) % 1) - .5) * 2; T = (.95 - .38 * r ** 2.2)[..., None] * np.array([1, .95, .90]); T *= (1 - .16 * (np.sin(yy * 2 * np.pi / 64 * 4 + rn(4, 6, 6) * .5) > .62))[..., None]; b.pic('scallop', np.clip(T + .03 * rn(5, 1, 1)[..., None], 0, 1), two=True)
    L = .72 + .09 * rn(6, 1.6, 1.6) + .05 * rn(7, .7, .7); T = L[..., None] * np.ones(3); T += (np.clip(rn(8, 1., 1.) - 1.1, 0, 1) * .5)[..., None]; b.pic('coral', np.clip(T, 0, 1))
    L = .74 + .07 * rn(9, 5, 5) + .02 * rn(10, .7, .7); T = L[..., None] * np.array([1, .84, .46]); T += (np.clip(rn(11, 2.2, 1.4) - 1.1, 0, 1) * .5)[..., None] * np.array([1, .95, .7]); T *= (1 - .3 * line(12, 5, 2, .08))[..., None]; b.pic('gold', np.clip(T, 0, 1))
    L = .74 + .06 * rn(13, 5, 5) + .02 * rn(14, .7, .7); T = L[..., None] * np.array([.90, .97, 1.05]); T += (np.clip(rn(15, 1.2, 3) - 1.1, 0, 1) * .5)[..., None]; b.pic('silver', np.clip(T, 0, 1))
    w = sm(-.1, 1.1, rn(16, 4, 4))[..., None]; T = (.60 + .07 * rn(17, 4, 4))[..., None] * np.array([1, .74, .40]); T = T * (1 - w) + w * (.60 + .08 * rn(18, 1.4, 1.4))[..., None] * np.array([.46, .92, .78]); b.pic('verd', np.clip(T, 0, 1))
    T = (.80 + .10 * np.sin(xx * 2 * np.pi / 64 * 4 + rn(19, 9, 3)) + .05 * rn(20, 9, 1.4))[..., None] * np.ones(3); b.pic('silk', np.clip(T, 0, 1), two=True)
    for n, c in (('mail', (.86, .92, 1.0)), ('mailgold', (1., .84, .46))):
        g = 8.; v = np.floor(yy / g); X = (xx + (v % 2) * g / 2) % g - g / 2; d = np.hypot(X / (g * .56), (yy % g) / (g * .98)); h = np.sin(v * 12.9 + np.floor((xx + (v % 2) * g / 2) / g) % 8 * 78.2) * 43758.5; T = np.where(d < 1, .84 - .30 * (yy % g) / g + .22 * (np.abs(d - .80) < .11), .24) + .10 * (h - np.floor(h) - .5); b.pic(n, np.clip(T[..., None] * c, 0, 1), two=True)
    T = (.66 + .10 * rn(21, 2, 7) + .04 * rn(22, .7, .7) + .20 * np.exp(-((yy - 20) / 9.) ** 2) - .16 * sm(34, 60, yy))[..., None] * np.ones(3); T *= (1 - .22 * sm(.6, 1.6, rn(23, 5, 5)))[..., None]; w = sm(1.7, 1.9, rn(26, .8, .8))[..., None]; T = T * (1 - w) + w * [1.0, .90, .78]; e = np.minimum(yy, 63 - yy); T *= np.where(e < 2, .40, np.where(e < 6, 1.22, 1))[..., None]; b.pic('crab', np.clip(T, 0, 1))
    T = (.66 + .10 * np.sin(xx * 2 * np.pi / 64 * 8) * np.sin(yy * 2 * np.pi / 64 * 8) + .10 * rn(24, 3, 3))[..., None] * np.array([.95, .90, .72]); b.pic('weave', np.clip(T, 0, 1), two=True)
    b.has('hide_', '#4a3a30', 'leather'); b.has('haft', '#6b5238', 'wood', 32, 64); b.has('rope', '#a8966c', 'fur', 16, 16); b.pics['hide_']['two'] = True
    T = np.ones((32, 32, 3)) * [.62, .98, 1.]; b.pic('glow', np.clip(T * (.9 + .1 * rn(25, 3, 3)[:32, :32, None]), 0, 1), lit=False); b.sleeks = []; return b
def iris(b, kind, col, pupil=.36, white=None, slit=0., glow_=False):
    """a fish's eye: nearly all iris, wet"""
    y, x = (np.mgrid[0:48, 0:48] - 23.5) / 23.5; d = np.hypot(x, y); a = np.arctan2(y, x); c = hue(col); T = c * (.45 + .75 * sm(.92, .30, d) + .10 * np.sin(a * 17) * sm(.8, .5, d) + .25 * sm(-.3, .8, y))[..., None]; T = T * (1 - .75 * sm(.86, .99, d))[..., None]; T *= (.90 - .42 * sm(.02, -.42, y) )[..., None]
    if white is not None: T = np.where((d > .60)[..., None], hue(white) * (1 - .35 * sm(.7, 1.05, d))[..., None], T); T *= (1 - .6 * sm(.10, .0, np.abs(d - .60)))[..., None]
    p = np.hypot(x / (slit or 1), y); T = np.where((p < pupil)[..., None], [.02, .02, .05], T); T += (sm(.15, .08, np.hypot(x + .20, y + .20)) * .95 + .30 * sm(.12, .05, np.hypot(x - .24, y - .22)))[..., None]; b.pic('eye_' + kind, np.clip(T, 0, 1), 'clamp', False, not glow_); return kind
# ---------------------------------------------------------------- skin
class Skin:
    """back, side, belly: colours. more: functions (X, N, C, k) -> C that paint on it, in order; k: dict(f, local, belly). scale: how large a scale is"""
    def __init__(s, back, side, belly, scale=2.6, deep=.55, shine=.5, second=None, more=(), line=.0, mottle=.06, seed=1, face=None, pale=1.): s.back, s.side, s.belly = map(hue, (back, side, belly)); s.scale, s.deep, s.shine, s.second, s.more, s.line, s.mottle, s.seed, s.face, s.pale = scale, deep, shine, second, list(more), line, mottle, seed, face, pale; s.n1, s.n2 = noise3(seed, 9.), noise3(seed + 1, 3.)
    def __call__(s, X, N, f):
        x = np.sign(X[:, 0]) * sm(5.5, 9, np.abs(X[:, 0])); head = f.kind == 'head'; loc = ((X - f.O) @ f.M) / f.k if head else X; nl = N @ f.M if head else N
        d = (nl[:, 2] * .85 - .45 * nl[:, 1] - .15) if head else N[:, 2] * .80 - .62 * N[:, 0] * x - .12 * N[:, 1]; d = d + s.line * s.n1(X); u = sm(.12, .62, d)[:, None] if head else sm(.30, .84, d + (s.pale - 1) * .5)[:, None]; v = sm(-.55, .05, d)[:, None] if head else sm(-.42, .34, d)[:, None]; C = s.back * (1 - v) + s.side * v; C = C * (1 - u) + s.belly * u; k = dict(f=f, local=loc, normal=nl, head=head, belly=u[:, 0], side=v[:, 0] * (1 - u[:, 0]))
        for g in s.more: C = g(X, N, C, k)
        w = s.deep * (1 - .75 * u[:, 0]) * (.0 if f.bare else 1)
        if head: w = w * sm(3, -3, loc[:, 2])      # none on the face
        if s.scale and w.max() > .01: a, r = f.scales(X, s.scale); C = C * (1 + w * (a - .72) * 1.5 + w * .25 * (r - .5))[:, None]; C = C if s.second is None else C + (w * sm(.45, .95, r) * .55 * a)[:, None] * (hue(s.second) - C)
        C = C * (1 + s.mottle * s.n1(X) + s.mottle * .6 * s.n2(X))[:, None]; return np.clip(C, 0, 1)
def spots(col, size=3.2, amount=.9, where=lambda X, N, k: 1 - k['belly'], a=.85, halo=None, seed=5, soft=.25):
    g = noise3(seed, size, .85)
    def f(X, N, C, k):
        z = g(X); m = (sm(amount, amount + soft, z) * where(X, N, k) * a)[:, None]
        if halo is not None: h = (sm(amount - .55, amount - .25, z) * where(X, N, k) * a)[:, None]; C = C * (1 - h) + hue(halo) * h
        return C * (1 - m) + hue(col) * m
    return f
def bands(col, gap=9., share=.4, axis=(0, 1, 0), bend_=2.2, a=.8, where=lambda X, N, k: 1 - .8 * k['belly'], seed=6, soft=.12, start=0.):
    g = noise3(seed, 8.)
    def f(X, N, C, k): v = (X @ nrm(axis) + bend_ * g(X) + start) / gap; v = np.abs(v - np.floor(v) - .5) * 2; m = (sm(1 - share, 1 - share + soft * 2, v) * where(X, N, k) * a)[:, None]; return C * (1 - m) + hue(col) * m
    return f
def patch(col, seed=7, size=16., at=.35, a=.95, edge=.12, where=lambda X, N, k: 1.):
    g = noise3(seed, size)
    def f(X, N, C, k): m = (sm(at, at + edge, g(X)) * a * where(X, N, k))[:, None]; return C * (1 - m) + hue(col) * m
    return f
def stripe(col, where, a=.9): 
    def f(X, N, C, k): m = (np.clip(where(X, N, k), 0, 1) * a)[:, None]; return C * (1 - m) + hue(col) * m
    return f
def seg(p, P, w, soft=.35):
    """how much of a line through P (in whatever plane p is in), w thick, lies over p"""
    o = np.zeros(len(p)); P = np.array(P, float)
    for a, c in zip(P, P[1:]): e = c - a; t = np.clip((p - a) @ e / max(e @ e, 1e-9), 0, 1); o = np.maximum(o, sm(w + soft, w, np.linalg.norm(p - a - t[:, None] * e, axis=1)))
    return o
def on_face(col, P, w, a=.9, mirror=True, soft=.35, back=0.):
    """a line drawn on the front of the face, in the head's frame: P [(x, y), ...]"""
    def f(X, N, C, k):
        if not k['head']: return C
        q = k['local'][:, :2] * [1, 1]; q = np.stack([np.abs(q[:, 0]), q[:, 1]], 1) if mirror else q; m = (seg(q, P, w, soft) * sm(back - .5, back + 1.5, k['local'][:, 2]) * a)[:, None]; return C * (1 - m) + hue(col) * m
    return f
def on_side(col, P, w, a=.9, soft=.35, part='head', out=.15):
    """a line on both sides, seen from there: P [(z, y), ...]"""
    def f(X, N, C, k):
        if part == 'head' and not k['head']: return C
        if part != 'head' and k['head']: return C
        q = k['local'][:, [2, 1]]; m = (seg(q, P, w, soft) * sm(out, out + .3, np.abs(k['normal'][:, 0])) * a)[:, None]; return C * (1 - m) + hue(col) * m
    return f
def gills(y=74, z=.2, col=(.62, .16, .20), w=.24, gap=1.5, L=2.2, x=5.):
    """three slits on either side of the neck"""
    def f(X, N, C, k):
        if k['head']: return C
        for i in range(3):
            P = [(z + 1.9 - .25 * i, y - i * gap + L * .42), (z + .3, y - i * gap), (z - 2., y - i * gap + L * .30)]; o = (np.abs(X[:, 0]) < x) & (np.abs(N[:, 0]) > .25); m = (seg(X[:, [2, 1]], P, w, .3) * o)[:, None]; e = (seg(X[:, [2, 1]] + [0, .85], P, w * .7, .4) * o * .5)[:, None]; C = C * (1 - e) + np.minimum(C * 1.3 + .08, 1) * e; C = C * (1 - m) + hue(col) * m
        return C
    return f
class Sleek(Flesh):
    """Flesh that stays smooth. tris: how many triangles it's to have; dens: how many dots of the picture to a unit"""
    def __init__(s, b, h=1., seed=1, bone='chest', tris=900, dens=3., kind='body', bare=False): super().__init__(b, h, seed, bone); s.tris, s.dens, s.kind, s.bare = tris, dens, kind, bare; s.marks = []
    def mark(s, c, r, col, a=1., soft=.35): s.tint(c, r, hue(col), a, soft); return s
    def scales(s, X, size):
        """the scale each point is on: how light, and which (0..1)"""
        O = [o for o in s.ops if not o[-2]]; i = np.stack([s.dist(o, X) for o in O]).argmin(0); L = np.zeros(len(X)); R = np.zeros(len(X))
        for j in np.unique(i):
            o = O[j]; m = i == j
            if o[0] == 'c' and np.linalg.norm(o[2] - o[1]) > 1e-3: ax = nrm(o[2] - o[1]); c = o[1]; r = (o[3] + o[4]) / 2
            else: ax = nrm(o[3][:, 1]) if o[0] == 'e' else V(0, 1, 0); c = o[1]; r = (o[2][0] + o[2][2]) / 2 if o[0] == 'e' else o[3]
            if ax[1] > .15 or (abs(ax[1]) <= .15 and ax[2] > 0): ax = -ax      # they lie the way the water goes: down and back
            e = nrm(np.cross(ax, (0, 0, 1) if abs(ax[2]) < .9 else (1, 0, 0))); g = np.cross(ax, e); q = X[m] - c; n = max(6, round(2 * np.pi * r / size)); u = np.arctan2(q @ g, q @ e) / (2 * np.pi) * n; v = X[m] @ ax / size; row_ = np.floor(v); u = u + .5 * (row_ % 2); y = 1 - (v - row_); x = u - np.floor(u) - .5; d = np.hypot(x / .56, y / .98); L[m] = np.where(d < 1, .86 - .28 * y + .20 * (np.abs(d - .80) < .12), .40); z = np.sin(np.floor(u) * 12.9898 + row_ * 78.233) * 43758.5; R[m] = z - np.floor(z)
        return L, R
    def out(s, P): g = np.stack([s.at(P + np.eye(3)[i] * s.h * .8) - s.at(P - np.eye(3)[i] * s.h * .8) for i in range(3)], -1); return g / np.maximum(np.linalg.norm(g, axis=1), 1e-9)[:, None]
    def done(s, skin):
        import fast_simplification as fs
        s.fill(); P, F = s.skin(); p, f = fs.simplify(P.astype(np.float32), F.astype(np.int32), target_reduction=float(np.clip(1 - s.tris / len(F), 0, .98)), agg=5) if len(F) > s.tris * 1.1 else (P, F); p = p.astype(float)
        for _ in range(3): p = p - np.clip(s.at(p), -.4 * s.h, .4 * s.h)[:, None] * s.out(p)      # back onto what it was
        n = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]]); f = f[np.linalg.norm(n, axis=1) > 1e-4]; O = [o for o in s.ops if not o[-2]]; bn = np.array([o[-1] for o in O])[np.stack([s.dist(o, p) for o in O]).argmin(0)]; s.b.sleeks.append((s, skin, p, f, bn)); s.ready = True; return s
def bake(b, W=512, name='skin'):
    """paints every Sleek of the body into one picture and puts them into it"""
    L = np.concatenate([np.stack([np.linalg.norm(p[f[:, (k + 1) % 3]] - p[f[:, k]], axis=1) for k in range(3)], 1) * s.dens * (s.fine(p[f].mean(1))[:, None] if hasattr(s, 'fine') else 1) for s, _, p, f, _ in b.sleeks]); U, H, size, at = lay(L, None, W); I = np.ones((H, W, 3)) * .5; k0 = 0; light = nrm((.45, .75, .55)); half = nrm(light + V(0, .12, 1))
    for s, skin, p, f, bn in b.sleeks:
        n = len(f); u, sz, o = U[k0:k0 + n], size[k0:k0 + n], at[k0:k0 + n]; k0 += n; cnt = sz[:, 0] * sz[:, 1]; t = np.repeat(np.arange(n), cnt); q = np.arange(cnt.sum()) - np.repeat(np.cumsum(cnt) - cnt, cnt); ix, iy = o[t, 0] + q % sz[t, 0], o[t, 1] + q // sz[t, 0]; ok = (ix < W) & (iy < H); t, ix, iy = t[ok], ix[ok], iy[ok]; x, y = ix + .5, iy + .5
        A, B, D = u[t, 0], u[t, 1], u[t, 2]; det = (B[:, 0] - A[:, 0]) * (D[:, 1] - A[:, 1]) - (D[:, 0] - A[:, 0]) * (B[:, 1] - A[:, 1]); det = np.where(np.abs(det) < 1e-6, 1e-6, det); l1 = ((x - A[:, 0]) * (D[:, 1] - A[:, 1]) - (D[:, 0] - A[:, 0]) * (y - A[:, 1])) / det; l2 = ((B[:, 0] - A[:, 0]) * (y - A[:, 1]) - (x - A[:, 0]) * (B[:, 1] - A[:, 1])) / det; S = np.clip(np.stack([1 - l1 - l2, l1, l2], 1), -.15, 1.15); S /= S.sum(1)[:, None]; X = np.einsum('ij,ijk->ik', S, p[f[t]]); X = X - np.clip(s.at(X), -.5 * s.h, .5 * s.h)[:, None] * s.out(X); N = s.out(X)
        C = skin(X, N, s)
        for c, rr, M, k_, a, soft, below in s.paint: m = sm(1 + soft, 1 - soft * .3, np.linalg.norm(((X - c) @ M) / rr, axis=1)) * a; C = C * (1 - m[:, None]) + k_ * m[:, None]
        ao = np.ones(len(X))
        for r_, k in ((s.h * 1.2, .5), (s.h * 2.6, .5), (s.h * 5., .45)): ao -= k * np.clip((r_ - s.at(X + N * r_)) / r_, 0, 1.6) * .42
        sh = np.clip(N @ half, 0, 1); C = C * np.clip(ao, .2, 1)[:, None] * (.93 + .07 * N[:, 1:2]); C = C + (skin.shine * (.42 * sh ** 26 + .16 * sh ** 6 * (1 - C.mean(1))) * np.clip(ao, 0, 1))[:, None] * [.92, .98, 1.]; rim = np.clip(1 - np.abs(N[:, 2]), 0, 1) ** 4 * np.clip(N[:, 1] * .5 + .5, 0, 1) * skin.shine * .16; C = C + rim[:, None] * [.5, .8, 1.]
        I[iy, ix] = np.clip(C, 0, 1); i0 = b.corners(p, list(bn), 1.)[0]; g = len(b.F) + 1; b.F += [tuple(q + i0) for q in f]; b.T += list(u / [W, H]); b.M += [name] * n; b.K += [g] * n
    b.pic(name, I, 'clamp'); b.sleeks = []
# ---------------------------------------------------------------- fins
def finned(b, name, base, edge, ray=None, rays=4, notch=.16, band=None, dots=None, torn=0., lit=True, w=64, h=64, seed=3, rim=None):
    """a fin's picture: its root at the top, rays running down it, the skin drawn in between their tips. band: [(where, how wide, colour)]"""
    p = Pic(w, h, seed=seed, wrap='x'); base, edge = hue(base), hue(edge); ray = np.clip(base * .55, 0, 1) if ray is None else hue(ray); v = p.y / h; u = p.x / w * rays; fr = np.abs(u - np.round(u)); q = v[..., None] ** 1.2; p.c = base * (1 - q) + edge * q; n1 = p.noise(1.2, 9); p.mul(1 + .06 * n1 + .05 * p.noise(5))
    for at, wd, c in band or (): p.on(hue(c), sm(wd, wd * .6, np.abs(v - at + .02 * p.noise(6))))
    if dots: g = p.noise(dots[1]); p.on(hue(dots[0]), sm(.9, 1.1, g) * .9)
    split = sm(.35, .8, v) * .16; d = np.minimum(np.abs(fr - split), fr + .0 * v + (v > .6) * 1.); wd = .085 * (1 - .55 * v); p.on(ray, sm(wd, wd * .5, d) * .85); p.on(np.minimum(p.c * 1.25 + .06, 1), sm(.05, .02, np.abs(d - wd * 1.5)) * .5); s_ = 1 - notch * np.sin(np.pi * np.clip(fr * 2, 0, 1) / 2 + 0) ** 1.4 - torn * np.clip(p.noise(3, 9) - .4, 0, 1)
    if rim is not None: p.on(hue(rim), sm(.10, .05, s_ - v) * .95)
    p.mul(1 - .35 * sm(.16, 0, v)); p.a = (v < s_ - .02) * 1.; b.pic(name, p.done(sharp=.35), ('repeat', 'clamp'), True, lit); return name
def fin(b, root, tips, mat, bones, seg_=4, bow=(0, 0, 0), wave=0., rep=None, tint=1., waves=1.5, ph=0., low=.62, prof=1.):
    """a fin from the line `root` to the line `tips` (each as many points). bones: one, or seg_ + 1 of them from root to tip. bow: how far its middle leans"""
    A, Z = np.array(root, float), np.array(tips, float); n = len(A); bn = [bones] * (seg_ + 1) if isinstance(bones, str) else [bones[min(round(j * (len(bones) - 1) / seg_), len(bones) - 1)] for j in range(seg_ + 1)]; I = []; g = len(b.F) + 1; t = np.array(tint) * np.ones(3); rep = (n - 1) / 4 if rep is None else rep; bow = V(*bow); L = np.linalg.norm(Z - A, axis=1); tang = np.gradient((A + Z) / 2, axis=0); no = np.cross(tang, Z - A); no /= np.maximum(np.linalg.norm(no, axis=1), 1e-9)[:, None]
    for j in range(seg_ + 1): v = j / seg_; I.append(b.corners(A + (Z - A) * [v ** prof, v, v ** prof] + bow * np.sin(np.pi * v) + no * (wave * v ** 1.3 * np.sin(np.arange(n) * waves + 2.2 * v + ph))[:, None], bn[j], np.clip(t * (low + (1 - low) * min(1, v * 2.2)), 0, 1.2)))
    for j in range(seg_):
        for i in range(n - 1): b.quad((I[j][i], I[j][i + 1], I[j + 1][i + 1], I[j + 1][i]), [(k / (n - 1) * rep, .005 + .985 * w_ / seg_) for k, w_ in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))], mat, g)
    b.pics[mat]['two'] = True
def strand(b, name, parent, P, sway=(5, 0, 6), ph=0., lag=.10, speed=1):
    """bones along P for something that trails; gives their names"""
    nm = [f'{name}{i}' for i in range(len(P) - 1)]; [b.bone(q, parent if i == 0 else nm[i - 1], P[i]) for i, q in enumerate(nm)]; b.S['chains'].append((nm, sway, ph, lag, speed)); return nm
def tail(f, name, parent, P, R, sway=(6, 5, 0), ph=0., lag=.12, k=2., n=11, speed=1):
    """a part of the body that trails: Sleek along P, on bones of its own"""
    P = [V(*p) for p in P]; nm = strand(f.b, name, parent, P, sway, ph, lag, speed); m = len(P) - 1; Q = bend(P, n); r = np.interp(np.linspace(0, m, n), np.arange(m + 1), R); bn = [nm[min(int(i * m / (n - 1)), m - 1)] for i in range(n - 1)]; O, M, K = f.O, f.M, f.k; f.frame(); f.path(Q, r, k, bone=bn); f.O, f.M, f.k = O, M, K; return nm, Q
