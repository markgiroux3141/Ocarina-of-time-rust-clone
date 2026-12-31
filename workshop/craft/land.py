"""Places under the sky: ground, cliffs and water of any shape, painted by what the ground is like at each spot.

Everything here is in the game's own axes: x east, y up, z south. A Sheet is a piece of ground with one picture on it: where each
texel of it lies, which way it faces, and what's measured there (sky, sun, water, wet, feet). The world's own module says what grows
where out of that; noise and cells are taken from the place itself, so a layer of rock goes on round a corner."""
import json, os, shutil, sys
import numpy as np
from PIL import Image
from numba import njit, prange
from scipy.ndimage import gaussian_filter, map_coordinates
import lib
from lib import T, hexc, sm, mix, ramp
from rays import Rays
# ---------------------------------------------------------------- noise in the world
@njit(cache=True, inline='always')
def _h(i, j, k, s):
    n = (i * 374761393 + j * 668265263 + k * 1274126177 + s * 974634777) & 0xFFFFFFFF; n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF; n = ((n ^ (n >> 16)) * 2246822519) & 0xFFFFFFFF; return ((n ^ (n >> 15)) & 0xFFFFFF) / 16777216.
@njit(parallel=True, fastmath=True, cache=True)
def _noise(P, octaves, gain, seed):
    out = np.empty(len(P), np.float32)
    for r in prange(len(P)):
        t = 0.; a = 1.; w = 0.; x, y, z = P[r]
        for o in range(octaves):
            i, j, k = int(np.floor(x)), int(np.floor(y)), int(np.floor(z)); u, v, q = x - i, y - j, z - k; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); q = q * q * (3 - 2 * q); s = seed + o * 17; e = 0.
            for c in range(8):
                a_, b_, c_ = c & 1, (c >> 1) & 1, c >> 2; e += _h(i + a_, j + b_, k + c_, s) * (u if a_ else 1 - u) * (v if b_ else 1 - v) * (q if c_ else 1 - q)
            t += a * (e * 2 - 1); w += a * a; a *= gain; x = x * 2.03 + 11.3; y = y * 2.03 + 5.7; z = z * 2.03 + 3.1
        out[r] = t / np.sqrt(w) * 1.75
    return out
def _pts(P, size): return np.ascontiguousarray((np.asarray(P, np.float64) / np.asarray(size, float)).reshape(-1, 3))
def noise(P, size=100., octaves=3, seed=0, gain=.5):
    """mean 0, deviation about .7; size: of its largest lumps, one or each way"""
    P = np.asarray(P); return _noise(_pts(P, size), octaves, gain, seed).reshape(P.shape[:-1])
@njit(parallel=True, fastmath=True, cache=True)
def _cells(P, seed, jit):
    n = len(P); d1, d2, id_ = np.empty(n, np.float32), np.empty(n, np.float32), np.empty(n, np.float32); off = np.empty((n, 3), np.float32)
    for r in prange(n):
        x, y, z = P[r]; i, j, k = int(np.floor(x)), int(np.floor(y)), int(np.floor(z)); a = b = 1e9; w = 0.; ox = oy = oz = 0.
        for di in range(-1, 2):
            for dj in range(-1, 2):
                for dk in range(-1, 2):
                    I, J, K = i + di, j + dj, k + dk; qx = I + .5 + jit * (_h(I, J, K, seed) - .5) - x; qy = J + .5 + jit * (_h(I, J, K, seed + 1) - .5) - y; qz = K + .5 + jit * (_h(I, J, K, seed + 2) - .5) - z; d = np.sqrt(qx * qx + qy * qy + qz * qz)
                    if d < a: b = a; a = d; w = _h(I, J, K, seed + 3); ox = qx; oy = qy; oz = qz
                    elif d < b: b = d
        d1[r] = a; d2[r] = b; id_[r] = w; off[r, 0] = ox; off[r, 1] = oy; off[r, 2] = oz
    return d1, d2, id_, off
def cells(P, size, seed=0, jit=.9):
    """pieces of rock, stones: how far from the edge of its piece (in pieces), a number of its own from 0 to 1, where it lies from the piece's middle"""
    P = np.asarray(P); a, b, i, o = _cells(_pts(P, size), seed, jit); s = P.shape[:-1]; return ((b - a) * .5).reshape(s), i.reshape(s), o.reshape(s + (3,))
@njit(parallel=True, fastmath=True, cache=True)
def _seg(X, Z, S):
    n = len(X); d, at = np.empty(n, np.float32), np.empty(n, np.float32)
    for r in prange(n):
        b = 1e18; w = 0.
        for i in range(len(S)):
            ax, az, bx, bz, w0, w1 = S[i]; ex, ez = bx - ax, bz - az; u = ((X[r] - ax) * ex + (Z[r] - az) * ez) / (ex * ex + ez * ez + 1e-9); u = min(max(u, 0.), 1.); q = np.hypot(X[r] - ax - u * ex, Z[r] - az - u * ez) - (w0 + u * (w1 - w0))
            if q < b: b = q; w = i + u
        d[r] = b; at[r] = w
    return d, at
def along(X, Z, lines, where=False):
    """how far from the edge of the nearest of these ways, negative on it. lines: [(x, z, half its width), ...] each"""
    S = np.array([(*a[:2], *b[:2], a[2], b[2]) for l in lines for a, b in zip(l, l[1:])], float); X, Z = np.broadcast_arrays(X, Z); d, w = _seg(np.ascontiguousarray(X, np.float64).ravel(), np.ascontiguousarray(Z, np.float64).ravel(), S); return (d.reshape(X.shape), w.reshape(X.shape)) if where else d.reshape(X.shape)
def curve(P, step=40.):
    """a line that bends through these points; whatever else they have is carried along"""
    P = np.array(P, float); Q = np.concatenate([2 * P[:1] - P[1:2], P, 2 * P[-1:] - P[-2:-1]]); out = []
    for a, b, c, d in zip(Q, Q[1:], Q[2:], Q[3:]):
        for t in np.arange(0, 1, 1 / max(1, round(np.hypot(*(c - b)[:2]) / step))): out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    return np.array(out + [P[-1]])
def lerp_keys(x, keys, period=None):
    """keys: [(x, value)], eased between them"""
    k = np.array(keys, float); x = np.asarray(x, float)
    if period: x = (x - k[0, 0]) % period + k[0, 0]; k = np.concatenate([k, [[k[0, 0] + period, k[0, 1]]]])
    i = np.clip(np.searchsorted(k[:, 0], x, 'right') - 1, 0, len(k) - 2); t = np.clip((x - k[i, 0]) / np.maximum(k[i + 1, 0] - k[i, 0], 1e-9), 0, 1); return k[i, 1] + (k[i + 1, 1] - k[i, 1]) * t * t * (3 - 2 * t)
# ---------------------------------------------------------------- what the ground is made of: pictures that repeat, with their height
def _soil(t, pal, stones=1000, big=.72):
    n, f = t.nz(12, p=2.2), t.nz(2.4, p=1.4); D, I, U, V = t.stones(stones, wob=.4); peb = (t.per(I) > big) * sm(.35, 1.0, D); h = .5 * n + .22 * f + 1.1 * peb; return mix(ramp(.46 + .09 * n + .05 * f, *pal), ramp(.55 + .22 * t.per(I) + .05 * f, '#3c342a', '#6e6250', '#a0927a', '#cabfa4'), peb * .85), h
def _blades(t, pal, n, l, w=.8, lean=.2, flowers=()):
    p = lib.Pen(t); patch = t.un(18, p=3); c0 = [hexc(x) for x in pal]; X, Y = t.r.uniform(0, t.w, n), t.r.uniform(0, t.h, n)
    for i, (x, y) in enumerate(zip(X, Y)):
        q = patch[int(y * lib.S) % t.H, int(x * lib.S) % t.W]; z = np.clip(.5 + (q - .5) * .5 + t.r.normal(0, .15) + .25 * (i / n - .5), 0, 1); tip = ramp(np.array([z]), *pal[2:])[0]; root = ramp(np.array([z * .7]), *pal[:3])[0]; L = t.r.uniform(*l); ang = t.r.normal(lean, .6)
        p.blade(x, y, L, ang, w * t.r.uniform(.7, 1.3), root, tip, t.r.normal(0, .5)); p.hd.ellipse([(x - 1) * lib.S, (y - L) * lib.S, (x + 1) * lib.S, y * lib.S], fill=float(.3 + 1.4 * i / n))
    for col, m, r in flowers:
        for _ in range(m):
            x, y = t.r.uniform(0, t.w), t.r.uniform(0, t.h)
            for k in range(5): a = k * 1.257 + .3; p.poly([(x + r * np.cos(a) + r * .62 * np.cos(b), y + r * np.sin(a) + r * .62 * np.sin(b)) for b in np.linspace(0, 6.28, 7)], hexc(col) * t.r.uniform(.85, 1.1))
            p.poly([(x + r * .5 * np.cos(b), y + r * .5 * np.sin(b)) for b in np.linspace(0, 6.28, 7)], hexc('#e8b830'))
    c, a, h = p.arr(); bg = ramp(.35 + .1 * t.nz(6), *pal[:3]); return np.where(a[..., None] > .5, c, bg), t.blur(h, .3)
def _ivy(t, pal):
    p = lib.Pen(t); c = [hexc(x) for x in pal]
    for i in range(16):
        x = t.r.uniform(0, t.w); y = 0.; w = t.r.uniform(.8, 1.5)
        while y < t.h: X = x + t.r.normal(0, 1.6); p.poly([(x - w, y), (x + w, y), (X + w, y + 8.5), (X - w, y + 8.5)], hexc('#4a3820') * t.r.uniform(.7, 1.1), .8); x, y = X, y + 8
    for i in range(1500): k = i / 1500; p.leaf(t.r.uniform(0, t.w), t.r.uniform(0, t.h), t.r.uniform(6, 9.5), t.r.normal(3.1, .7), t.r.uniform(5, 7.5), c[t.r.integers(len(c))] * (.45 + .6 * k) * t.r.uniform(.85, 1.1), .09, 1)
    q, a, _ = p.arr(); return np.where(a[..., None] > .5, q, hexc('#0c1408')), t.blur(np.where(a > .5, 1. + (q @ np.array([.3, .6, .1])) * 4, 0), .25)
def _moss(t, pal):
    D, I, U, V = t.stones(46, wob=1.1); D2, I2, *_ = t.stones(520, wob=.3); n = t.nz(3, p=1.7); h = 2.4 * np.sqrt(np.clip(D / 7, 0, 1)) + .8 * np.sqrt(np.clip(D2 / 2, 0, 1)) + .2 * n; return ramp(.24 + .20 * h / 2.4 + .10 * t.per(I) + .07 * t.per(I2) + .05 * n, *pal), h
def _litter(t, pal):
    c0, h0 = _soil(t, ('#1c130b', '#32230f', '#4c3719', '#6a5028'), 1000, .9); p = lib.Pen(t); c = [hexc(x) for x in pal]
    for i in range(520): col = c[t.r.integers(len(c))] * t.r.uniform(.7, 1.12); p.leaf(t.r.uniform(0, t.w), t.r.uniform(0, t.h), t.r.uniform(4.5, 8.5), t.r.uniform(0, 6.28), t.r.uniform(2.4, 4.2), col, .10)
    q, a, _ = p.arr(); return np.where(a[..., None] > .5, q, c0), np.where(a > .5, 1. + .5 * t.nz(5), h0 * .5)
def _sand(t, pal, amp=.8):
    ph = (t.y / t.h * 11 + .26 * t.nz(40, 22, p=4)) * 2 * np.pi; f = t.nz(1.6, p=1.2); h = amp * (np.sin(ph) + .25 * np.sin(2 * ph + .9)) * sm(-1.2, .8, t.nz(40, p=3.4)) + .10 * f; return ramp(.55 + .05 * t.nz(16) + .05 * f + .05 * h, *pal), h
def _gravel(t, pal, n=230, r=2.2):
    D, I, U, V = t.stones(n, 1.15, wob=.35); e = np.clip(D / r, 0, 1); h = 2.2 * np.sqrt(e) + .5 * t.per(I); hue = t.per(I); c = ramp(.45 + .28 * t.per(I) + .05 * t.nz(3), *pal) * (1 + np.stack([hue * .08, hue * .02, -hue * .08], -1)); return c * (.25 + .75 * sm(0, .5, e))[..., None], h
SW = dict(
    grass=lambda t: _blades(t, ('#17260b', '#2b4512', '#45691c', '#668a2a', '#92ad42'), 11000, (3, 6.5)),
    lush=lambda t: _blades(t, ('#0e2212', '#1c401c', '#2f6428', '#4c8634', '#7cab4c'), 11000, (3.5, 7.5), .95),
    dry=lambda t: _blades(t, ('#2c2a10', '#544c1c', '#80742c', '#a99a40', '#d2c266'), 10000, (3.5, 7.5), .75, .45),
    meadow=lambda t: _blades(t, ('#17260b', '#2f4a14', '#4e721f', '#74942f', '#a4b84c'), 10500, (3, 6.5), .8, .2, (('#f4efe0', 34, 1.0), ('#e4c33c', 22, .85), ('#b06ac0', 14, .95))),
    ivy=lambda t: _ivy(t, ('#2c5a26', '#3a6e2c', '#4c8234', '#659440', '#2f6634')),
    moss=lambda t: _moss(t, ('#0b1a10', '#173320', '#2a5230', '#467440', '#749a54')),
    litter=lambda t: _litter(t, ('#6e4a1e', '#8c5a22', '#a4742c', '#b98f3e', '#5c4a24', '#7a6a30', '#7c3e1c')),
    dirt=lambda t: _soil(t, ('#33220f', '#5b4122', '#83633a', '#a98a5a', '#cdb487')),
    soil=lambda t: _soil(t, ('#150e07', '#2b1d0f', '#46311b', '#64492a', '#86683f'), 900, .85),
    sand=lambda t: _sand(t, ('#8a6c3e', '#b4935a', '#d2b67a', '#e8d29c', '#f8ebc4')),
    red_sand=lambda t: _sand(t, ('#7c5228', '#a87640', '#cb9c5c', '#e2bd82', '#f4dcae'), 1.1),
    gravel=lambda t: _gravel(t, ('#2a2a26', '#54534a', '#7e7a6a', '#aaa38c', '#d0c8ae')),
    cobble=lambda t: _gravel(t, ('#2c2a26', '#58544a', '#827b6a', '#aca28a', '#cfc5aa'), 62, 3.),
)
_SW = {}
def _swatch(n):
    lib.S = 6; q = T(128, 128, sum(map(ord, n)) + 5); c, h = SW[n](q); return lib.box(np.clip(c, 0, 1), 6).astype(np.float32), lib.box(h, 6)[..., 0].astype(np.float32)
def swatches(keep, ex=None):
    """all of SW, made once"""
    import hashlib, pickle
    f = os.path.join(keep, 'swatches_' + hashlib.sha1(open(__file__, 'rb').read()).hexdigest()[:12] + '.pkl')
    if not os.path.exists(f):
        for o in os.listdir(keep): o.startswith('swatches_') and os.remove(os.path.join(keep, o))
        n = list(SW); pickle.dump(dict(zip(n, (ex.map if ex else map)(_swatch, n))), open(f, 'wb'))
    _SW.update(pickle.load(open(f, 'rb'))); return _SW
@njit(parallel=True, fastmath=True, cache=True)
def _lay(c, h, U, V, K, out, oh):
    H, W = h.shape
    for r in prange(len(U)):
        i0 = int(np.floor(K[r])); f = K[r] - i0; f = min(max((f - .5) * 4 + .5, 0.), 1.); a = np.zeros(4)
        for s in range(2):
            w = f if s else 1 - f
            if w <= 0: continue
            q = i0 + s; u = U[r] + 47.3 * q; v = V[r] + 31.7 * q; x = int(np.floor(u)); y = int(np.floor(v)); p, g = u - x, v - y
            for d in range(4):
                X, Y = (x + (d & 1)) % W, (y + (d >> 1)) % H; k = w * (p if d & 1 else 1 - p) * (g if d >> 1 else 1 - g); a[0] += k * c[Y, X, 0]; a[1] += k * c[Y, X, 1]; a[2] += k * c[Y, X, 2]; a[3] += k * h[Y, X]
        out[r, 0], out[r, 1], out[r, 2] = a[0], a[1], a[2]; oh[r] = a[3]
def lay(n, U, V, K):
    """a swatch over texels U, V; K: a slow noise that picks another part of it here and there, so nobody sees it repeat"""
    c, h = _SW[n]; s = U.shape; o, oh = np.empty((U.size, 3), np.float32), np.empty(U.size, np.float32); f = lambda x: np.ascontiguousarray(x, np.float64).ravel(); _lay(c, h, f(U), f(V), f(K) * 2.2 + 8, o, oh); return o.reshape(s + (3,)), oh.reshape(s)
def over(a, b, m, edge=.35):
    """b laid over a where m (0 to 1) says, the higher of the two showing first along the edge: grass comes through sand in tufts. a, b: (colour, height)"""
    d = m * 3.4 - 1.7 + .55 * (b[1] - a[1]) * np.clip(4 * m * (1 - m) + .15, 0, 1); k = sm(-edge, edge, d); return mix(a[0], b[0], k), a[1] * (1 - k) + b[1] * k
# ---------------------------------------------------------------- light
class Light:
    """the sun, the sky, and all that stands in their way. leaves: what only half shades"""
    def __init__(s, solid, leaves=None, sun=(.45, .80, .55), sun_col=(1.0, .93, .76), sky_col=(.62, .72, .80), bounce=(.36, .36, .25)):
        s.solid = Rays(solid); s.leaves = Rays(leaves) if leaves is not None and len(leaves) else None; s.sun = np.array(sun, float) / np.linalg.norm(sun); s.sc, s.kc, s.bc = map(np.array, (sun_col, sky_col, bounce))
    def sunny(s, P, N, n=5, soft=.022):
        """how much of the sun gets to these points"""
        r = np.random.default_rng(2); O = P + N * 3; o = np.zeros(len(P))
        for i in range(n):
            d = s.sun + r.normal(0, soft, 3) * (i > 0); d /= np.linalg.norm(d); v = s.solid.far(O, d, 9000., True) >= 8999
            if s.leaves:
                l = s.leaves.far(O, d, 9000., True) < 8999; H = O + d * ((900 - O[:, 1:2]) / d[1]); f = sm(.05, .55, noise(H, 34., 2, 5) - .25); v = v * np.where(l, .10 + .80 * f, 1)
            o += v / n
        return o
    def sky(s, P, N, n=40):
        """how much sky they see, and how free they are close by"""
        r = np.random.default_rng(1); O = P + N * 3; sky, near = np.zeros(len(P)), np.zeros(len(P)); i = np.arange(n) + .5; ph = i * 2.399963; z = np.sqrt(1 - i / n); q = np.sqrt(i / n); a = np.where(np.abs(N[:, 1:2]) < .9, [[0, 1., 0]], [[1., 0, 0]]); u = np.cross(a, N); u /= np.linalg.norm(u, axis=1)[:, None]; v = np.cross(N, u)
        for x, y, h in zip(q * np.cos(ph), q * np.sin(ph), z):
            d = u * x + v * y + N * h; t = s.solid.far(O, d, 5000.); c = (t >= 4999) * 1.
            if s.leaves: l = s.leaves.far(O, d, 5000.); c = np.where(l < 4999, .35 * c, c); t = np.minimum(t, l * 1.6)
            sky += c * np.clip(.35 + d[:, 1], .15, 1) / n; near += np.minimum(t / 130, 1) ** .6 / n
        return np.clip(sky * 1.15, 0, 1), near
    def mix(s, N, sun, sky, near):
        """the light, as a colour: 1 is a white wall in the sun"""
        nd = np.clip(N @ s.sun, 0, 1) * 1.12; return ((nd * sun)[..., None] * s.sc * .70 + (sky * (.62 + .38 * N[..., 1]))[..., None] * s.kc + ((1 - .5 * sky))[..., None] * s.bc) * (.42 + .58 * near)[..., None]
    def at(s, P, N, n=14):
        """for the corners of a thing"""
        P, N = np.asarray(P, float), np.asarray(N, float); l = np.linalg.norm(N, axis=1)[:, None]; N = np.where(l > 1e-6, N / np.maximum(l, 1e-6), [0, 1., 0]); return lift(s.mix(N, s.sunny(P, N, 3), *s.sky(P, N, n)))
# ---------------------------------------------------------------- pieces of ground with one picture
def up(a, shape, order=1):
    h, w = shape; H, W = a.shape[:2]; y, x = np.mgrid[0:h, 0:w]; c = [(y + .5) * H / h - .5, (x + .5) * W / w - .5]; return map_coordinates(a.astype(np.float32), c, order=order, mode='nearest') if a.ndim == 2 else np.stack([map_coordinates(a[..., i].astype(np.float32), c, order=order, mode='nearest') for i in range(a.shape[2])], -1)
def normals(P):
    a = np.gradient(P, axis=1); b = np.gradient(P, axis=0); n = np.cross(b, a); return n / np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
class Sheet:
    """P: (h, w, 3), where the middle of each texel lies, so that (down x right) looks out of the ground. raised: how much a unit of height in its materials stands out"""
    def __init__(s, P, light, step=3, raised=1., N=None):
        s.P = np.asarray(P, np.float32); s.N = normals(gaussian_filter(s.P, (3, 3, 0), mode='nearest')) if N is None else N; s.L = light; s.raised = raised; h, w = s.shape = s.P.shape[:2]; a = s.P[step // 2::step, step // 2::step]; n = s.N[step // 2::step, step // 2::step]; f = a.shape[:2]; a_, n_ = a.reshape(-1, 3), n.reshape(-1, 3); sk, nr = light.sky(a_, n_)
        s.sky, s.near = [up(x.reshape(f), s.shape) for x in (sk, nr)]; b, m = s.P[::2, ::2], s.N[::2, ::2]; s.sun = up(light.sunny(b.reshape(-1, 3), m.reshape(-1, 3)).reshape(b.shape[:2]), s.shape); s.x, s.y, s.z = s.P[..., 0], s.P[..., 1], s.P[..., 2]
    def nz(s, size, octaves=3, seed=0): return noise(s.P, size, octaves, seed)
    def show(s, c, h, wet=None, glow=0.):
        """the picture: colour c with height h (in texels), under the light. wet: shines, darker"""
        u = np.linalg.norm(np.gradient(s.P, axis=1), axis=-1, keepdims=True); N = normals(s.P + s.N * (h[..., None] * u * s.raised)); hb = h - gaussian_filter(h, 2.2); cav = np.clip(1 + .16 * hb, .55, 1.12)
        if wet is not None: c = c * (1 - .42 * wet)[..., None]
        L = s.L.mix(N, s.sun, s.sky, s.near * cav); o = c * L * 1.16
        if wet is not None: r = 2 * (N @ s.L.sun)[..., None] * N - s.L.sun; o = o + (np.clip(r[..., 1], 0, 1) ** 9 * wet * (.10 * s.sky + .16 * s.sun))[..., None] * np.array([.9, 1., 1.])
        return finish(o + glow)
def lift(o):
    """the dark parts lighter, the light ones as they were"""
    return np.clip(o, 0, None) ** .80 * np.where(o < 1, 1, np.clip(o, 1, None) ** .20)
def finish(o):
    o = lift(o); o = np.where(o > .72, .72 + .28 * (1 - np.exp(-(o - .72) / .28)), o); l = (o @ np.array([.3, .59, .11]))[..., None]; o = l + (o - l) * .94; b = gaussian_filter(o, (.7, .7, 0)); o = np.clip(o + .35 * (o - b), 0, 1); c = np.round(o * 31).astype(np.uint8); return (c << 3) | (c >> 2)
# ---------------------------------------------------------------- the file the game reads
class Level:
    def __init__(s, path): s.path = path; shutil.rmtree(path, ignore_errors=True); os.makedirs(os.path.join(path, 'textures')); s.mats, s.names, s.objs, s.surf, s.flames = [], {}, {}, [], []
    def flame(s, at, high, wide=None, **k):
        """a fire that burns, its foot at this place, as the game's torches do. tongues: how many beside each other; inner, outer: its colours; kind='smoke', with thick and drift: what rises off something"""
        s.flames.append(dict(at=[round(float(v), 2) for v in (at[0], -at[2], at[1])], high=round(float(high), 2), **({} if wide is None else {'wide': round(float(wide), 2)}), **({**k, 'drift': [round(float(v), 1) for v in k['drift']]} if 'drift' in k else k)))
    def mat(s, n, im, alpha='opaque', wrap='repeat', opacity=1., two=False, scroll=None):
        """a picture (an array). scroll: how it flows, 256ths of it an update, right and down"""
        if n not in s.names:
            Image.fromarray(im).save(os.path.join(s.path, 'textures', n + '.png'), compress_level=3); s.names[n] = len(s.mats); s.mats.append(dict(name=n, texture=n, file=f'textures/{n}.png', alpha=alpha, opacity=opacity, cull='none' if two else 'back', wrap_u=wrap, wrap_v=wrap, **({'scroll': list(scroll)} if scroll else {})))
        return n
    def surface(s, n):
        if n is None: return -1
        if n not in s.surf: s.surf.append(n)
        return s.surf.index(n)
    def add(s, obj, V, F, UV=None, C=1., mat=None, solid=None):
        """V points; F triangles, counter-clockwise from the front; UV one per point or one per corner; C the light at each point; solid: the surface it is, to walk on or bump into. Without a mat it's only bumped into"""
        V = np.asarray(V, float); F = np.asarray(F, int).reshape(-1, 3)
        if not len(F): return
        o = s.objs.setdefault(obj, dict(name=obj, verts=[], tris=[], uvs=[], colors=[], material=[], surface=[], n=0, **({} if mat else {'render': False}))); UV = np.zeros((len(V), 2)) if UV is None else np.asarray(UV, float); UV = UV[F] if UV.ndim == 2 else UV; C = np.broadcast_to(np.asarray(C, float), (len(V), 3)); used, inv = np.unique(F, return_inverse=True); V, C, F = V[used], C[used], inv.reshape(F.shape)
        o['verts'].append(np.stack([V[:, 0], -V[:, 2], V[:, 1]], -1).round(3)); o['colors'].append((np.clip(C, 0, 1) * 255).astype(int)); o['tris'].append(F + o['n']); o['uvs'].append(np.stack([UV[..., 0], 1 - UV[..., 1]], -1).round(5)); o['material'].append(np.full(len(F), s.names[mat] if mat else 0)); o['surface'].append(np.full(len(F), s.surface(solid))); o['n'] += len(V)
    def save(s, name, start, rim=(640., 640.), **k):
        objs = []; s.points = set()
        for o in s.objs.values():
            q = {a: b for a, b in o.items() if a != 'n'}
            for a in ('verts', 'colors', 'tris', 'uvs', 'material', 'surface'): q[a] = np.concatenate(o[a]).ravel().tolist()
            on = np.concatenate(o['surface']) >= 0; V = np.concatenate(o['verts']); [s.points.add(tuple(p)) for p in V[np.unique(np.concatenate(o['tris'])[on])].round().astype(int)] if on.any() else 0; objs.append(q)
        import flicker
        d = dict(name=name, axes='x east, y north, z up', cameras=[], materials=s.mats, objects=objs, surfaces=s.surf, start=[start[0], -start[2], start[1]], problems=[], rim=list(rim), **({'flames': s.flames} if s.flames else {}), **k); n = flicker.mend(d); n and print(f'  {name or os.path.basename(s.path)}: {n} faces lay in one place with others, and give way now', flush=True)
        json.dump(d, open(os.path.join(s.path, 'level.json'), 'w')); return s
