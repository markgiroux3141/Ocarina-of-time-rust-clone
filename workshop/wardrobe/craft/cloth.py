"""Things to put on a Figure. Each is measured on the body: so far out from it, from here to there. A corner of a sleeve is on the same bone as the arm
under it, so nothing comes through when she bends. Skirts and capes hang on bones of their own; hang() works out for every frame of every
movement how far the legs and arms push them out.

Places are the Figure's: `torso` by height, `arm` and `leg` 0 to 2, `foot` 0 to 1. A garment's picture goes once round, its middle in front, and once
from its top to its bottom."""
import numpy as np
from scipy import ndimage as nd
from figure import Q, rot
from paint import Pic, rgb
# ---- pictures
def cloth(c, w=64, h=64, seed=1, folds=.10, hem=None, top=None, wide=3., draw=None, two=1.):
    """dyed cloth with folds that run down; hem, top: a border's colour below and above, wide: how wide. draw: f(pic), what's on it: buttons, leaves, laces"""
    p = Pic(w, h, c, seed, 'x'); p.mul(1 + .06 * p.noise(6, 10) + .02 * p.noise(.5)); f = p.noise(2.4, 16); p.mul(1 - folds * np.clip(f - .3, 0, 1.4) + folds * .55 * np.clip(-f - .5, 0, 1)); p.mul(1.05 - .16 * p.y / h)
    if draw: draw(p)
    for k, y in ((top, p.y), (hem, h - p.y)):
        if k: m = np.clip((wide - y) / .5 + .5, 0, 1); p.on(rgb(k) * (1 + .05 * p.noise(1.5))[..., None], m); p.mul(1 - .35 * np.exp(-((y - wide) / .6) ** 2))
    return p.done()
def leather(c, w=32, h=32, seed=2, draw=None):
    p = Pic(w, h, c, seed); n = p.noise(2.5, warp=1); p.mul(1 + .09 * n + .04 * p.noise(.6)); p.relief(p.noise(1.6), .25)
    if draw: draw(p)
    return p.done()
def fur(c, w=64, h=16, seed=4): p = Pic(w, h, c, seed, 'x'); p.mul(1 + .16 * p.noise(.7, 2.4) + .07 * p.noise(3)); p.mul(1.08 - .3 * p.y / h); return p.done()
def straw(c='#d9b765', seed=6):
    p = Pic(64, 32, c, seed, 'x'); r = np.sin(p.y * 2 * np.pi / 4); p.mul(1 + .10 * r + .07 * p.noise(2, .5)); return p.done()
# ---- close to the body
def wrap(b, part, lo, hi, name, out=.3, flare=0., n=None, both=None, cover=True, start=0., extra=(), tint=1., cap=None):
    """round a part of the body from lo to hi. out: how far from it, flare: how much further at its far end (of the torso: the lower), or f(0..1) -> how far"""
    n = n or (12 if part == 'torso' else 8); both = part in ('arm', 'leg', 'foot') if both is None else both; us = b.places(part, lo, hi, extra); us = us[::-1] if part == 'torso' else us; e = lambda i: abs(us[i] - us[0]) / max(abs(us[-1] - us[0]), 1e-6); far = (lambda i: out(e(i))) if callable(out) else (lambda i: np.asarray(out, float) + flare * max(0, (e(i) - start) / (1 - start)))
    def f(b): r = [b.ring(part, u, far(i), n) for i, u in enumerate(us)]; b.loft([x[0] for x in r], [x[1] for x in r], name, tint=tint, vs=np.array([e(i) for i in range(len(us))]), caps=cap or (None, None))
    b.mirrored(f) if both else f(b)
    if cover: b.cover(part, us[-1] if part == 'torso' else us[0] if part != 'arm' or lo > .1 else -9, us[0] if part == 'torso' else us[-1])
def top(b, name, sleeve=None, to=1., down=-1.3, up=10.4, out=.35, flare=0., cuff=0., start=.4):
    """something with a body and sleeves, sewn together at the shoulder: down to `down`, the sleeves (picture `sleeve`) down to `to`; None: it has none"""
    wrap(b, 'torso', down, up, name, out, flare, start=.6)
    if sleeve: wrap(b, 'arm', .03, to, sleeve, out * .8, cuff, start=start, cap=(sleeve, None))
def legs(b, name, to=1.65, out=.3, flare=0., waist=1.6, seat=None):
    """trousers, down to `to`. seat: the picture round the hips, if it isn't the legs'"""
    wrap(b, 'torso', -3.5, waist, seat or name, lambda t: out * (1 - .5 * t), cover=True); wrap(b, 'leg', -.28, to, name, lambda t: out * min(1, .3 + 3 * t) + flare * max(0, t - .5) * 2, cap=(name, None))
def boots(b, name, sole, up=1.5, out=.35, cuff=None, slack=.25, toe=0.):
    """boots as high as `up` on the leg. cuff: the picture of a turned-down top, toe: how much longer they are in front"""
    wrap(b, 'leg', up, 2.06, name, lambda t: out + slack * (1 - t)); wrap(b, 'last', 0., 1., name, (toe, out * .6, out * .4), cap=(name, name), both=True); b.cover('foot', 0, 1); foot_sole(b, sole, out * .4, part='last', long=toe)
    if cuff: band(b, 'leg', up, .75, cuff, out + slack + .25)
def foot_sole(b, name, out=.1, thick=.35, part='foot', long=0.):
    """what's under a foot"""
    def f(b):
        us = [0, .15, .38, .6, .82, .95, 1.]; r = [b.ring(part, u, (out + .15 + long, 0, out + .12), 8)[0] for u in us]; O = []
        for q in r: c = q.mean(0); w = np.linalg.norm((q.max(0) - q.min(0))[[0, 2]]) / 2; O.append((c * [1, 0, 1], w))
        S = b.stand['footL'][:, 2] * [1, 0, 1]; b.loft([[c - S * w + [0, 0, 0], c + S * w, c + S * w + [0, thick, 0], c - S * w + [0, thick, 0]] for c, w in O], 'footL', name, caps=(name, name))
    b.mirrored(f)
def straps(b, name, at=(.38, .72), up=(1.93,)):
    """sandals: bands over the foot at `at` and round the leg at `up`"""
    for u in at: wrap(b, 'foot', u - .04, u + .04, name, .12, cover=False)
    for u in up: band(b, 'leg', u - .02, .7, name, .14)
def band(b, part, u, high, name, out=.3, n=None, both=None, bulge=0., bone=None):
    """a belt, a cuff, a trim: a ring round one place, `high` units wide; bulge: how much rounder it is in its middle, as fur is"""
    n = n or (12 if part == 'torso' else 8); both = part in ('arm', 'leg') if both is None else both; L = np.array([-.5, -.5, 0, .5, .5]) if bulge else np.array([-.5, -.5, .5, .5]); O = np.array([-.35, 0, bulge, 0, -.35]) if bulge else np.array([-.25, 0, 0, -.25])
    def f(b):
        p, bn = b.ring(part, u, out, n); c = p.mean(0); q, _ = b.ring(part, u, out + 1, n); ax = np.array([0, 1., 0]) if part in ('torso', 'neck') else -b.stand[bn][:, 0]; b.loft([p + (q - p) * o + ax * l * high for l, o in zip(L, O)], bone or bn, name, vs=np.linspace(1, 0, len(L)))
    b.mirrored(f) if both else f(b)
def buckle(b, u, size, name, out=.4, part='torso', x=0.): p, bn = b.ring(part, u, out, 12); z = p[:, 2].max(); b.box((x, p[0, 1], z + .05), (*size, .3), bn, name)
def collar(b, name, high=1.5, out=.3, flare=.5, low=9.9):
    """stands up round the neck"""
    p, _ = b.ring('neck', low, out + .25, 10); q, _ = b.ring('neck', low, out + .25 + flare, 10); b.loft([p, (p + q) / 2 + [0, high * .5, 0], q + [0, high, 0]], 'chest', name)
def scarf(b, name, tail=5., out=.75):
    """a thick one round the neck, its end over her left shoulder in front"""
    a = 2 * np.pi * np.arange(10) / 10; t = 2 * np.pi * np.arange(7) / 7; y = b.root[1] + 10.5; r = []
    for i in a: c = np.array([np.sin(i) * 2.1, y - .35 * np.cos(i), np.cos(i) * 1.95 + .15]); d = np.array([np.sin(i), 0, np.cos(i)]); r.append(c + np.outer(np.cos(t) * out, d) + np.outer(np.sin(t) * 1.0, (0, 1, 0)))
    b.loft(r + r[:1], 'chest', name, uv=(1, 4), vs=np.linspace(0, 1, 11)); z = b.ring('torso', 8, .55, 12)[0][:, 2].max()
    b.loft([[(x + s * w, y - d, z + f + e) for s, e in ((-1, 0), (1, 0), (1, .45), (-1, .45))] for x, w, d, f in ((1.0, .7, .2, .2), (1.3, 1.0, 1.6, .15), (1.5, 1.05, tail * .7, .2), (1.6, 1.15, tail, .15))], 'chest', name, uv=(2, 2), caps=(name, name))
# ---- what hangs
def _round(b, m, base, parts):
    """the limbs as rows of balls, in the bone `base`'s own room: (how many frames, how many balls, 3), and how thick each is"""
    C, r = [], []
    for part, side in parts:
        for bn, nx, u0 in ((('thigh', 'shin', 0), ('shin', 'foot', 1)) if part == 'leg' else (('arm', 'fore', 0), ('fore', 'hand', 1))):
            A, B = bn + side, nx + side; L = np.linalg.norm(b.at[B] - b.at[A]); ax = b.stand[A][:, 0]
            for t in np.linspace(.08, 1, 7): C.append(m['P'][A] + np.einsum('nij,j->ni', m['T'][A], ax * L * t)); r.append(max(b.row(part, min(u0 + t, 1.93 if part == 'leg' else 2))[2][1:]))
        E = ('foot' if part == 'leg' else 'hand') + side; ax = b.stand[E][:, 0]
        for t in ((-1.2, 1.5, 4.) if part == 'leg' else (1., 3.)): C.append(m['P'][E] + np.einsum('nij,j->ni', m['T'][E], ax * t)); r.append(1.4)
    
    if base == 'chest': C += m.get('balls', []); r += [.35] * len(m.get('balls', []))      # a cape lies over the skirt
    C = np.array(C).transpose(1, 0, 2); return np.einsum('nji,nkj->nki', m['T'][base], C - m['P'][base][:, None]) + b.at[base], np.array(r)
def _needs(C, r, p, o, t, L, wide, room):
    """how far, in degrees from straight down, something from p of length L has to swing out along o so that no ball touches it"""
    D = C - p; d, u, s = -D[..., 1], D @ o, np.abs(D @ t); R = np.sqrt(np.maximum((r + room) ** 2 - np.maximum(s - wide, 0) ** 2, 0)); q = np.hypot(d, u); a = np.degrees(np.arctan2(u, d) + np.arcsin(np.clip(R / np.maximum(q, 1e-6), 0, 1)))
    return np.where((R > 0) & (q - R < L) & (np.arctan2(u, d) > -.9) & (np.arctan2(u, d) < 2.6), a, -90).max(1)
def _calm(a, loop, k=1.1): m = 'wrap' if loop else 'nearest'; return a if len(a) < 4 else np.maximum(nd.gaussian_filter1d(nd.maximum_filter1d(a, 3, axis=0, mode=m), k, axis=0, mode=m), a * .97)
def skirt(b, name, long=6., flare=16., at=.2, n=12, out=.45, two=2, room=.45, lift=0.):
    """hangs from `at` on the torso, `long` units down. two: in how many lengths each strip can bend. flare: degrees out from straight down"""
    P, _ = b.ring('torso', at, out, n); c = P.mean(0); bones = []; R = [P + [0, .3, 0], P]; B = [['waist'] * n] * 2; L = long / two; O = [np.array([q[0] * .8, 0, q[2] * 1.15]) / np.hypot(q[0] * .8, q[2] * 1.15) for q in P - c]; ang = np.radians(flare)
    for j in range(two):
        for k in range(n):
            p = P[k] + (O[k] * np.sin(ang) - [0, np.cos(ang), 0]) * L * j; b.bone(f'{name}{j}_{k}', f'{name}{j - 1}_{k}' if j else 'waist', p)
        for h in ((.5, 1.) if two < 3 else (1.,)): R.append(np.array([P[k] + (O[k] * np.sin(ang) - [0, np.cos(ang), 0]) * L * (j + h) for k in range(n)])); B.append([f'{name}{j}_{k}' for k in range(n)])
    _sheet(b, np.array(R), B, name, flip=True); wide = np.linalg.norm(P[0] - P[1]) * .75
    def swing(m):
        balls = m.setdefault('balls', []); C, r = _round(b, m, 'waist', (('leg', 'L'), ('leg', 'R'))); N = m['n']; out = {}; A = np.zeros((two, N, n)); at = np.repeat(P[None], N, 0)
        for j in range(two):
            for k in range(n): o = O[k]; t = np.cross(o, (0, 1, 0)); A[j, :, k] = np.maximum(flare * (1 if j == 0 else .8), [_needs(C[i:i + 1], r, at[i, k], o, t, L, wide, room)[0] for i in range(N)])
            A[j] = np.maximum(A[j], nd.gaussian_filter1d(A[j], .8, axis=1, mode='wrap')); A[j] = _calm(np.minimum(A[j], 118), m['loop'])
            for k in range(n): balls.append(m['P']['waist'] + np.einsum('nij,nj->ni', m['T']['waist'], at[:, k] + .5 * L * (O[k] * np.sin(np.radians(A[j, :, k]))[:, None] - np.cos(np.radians(A[j, :, k]))[:, None] * np.array([0, 1., 0])) - b.at['waist']))
            for k in range(n): at[:, k] += L * (O[k] * np.sin(np.radians(A[j, :, k]))[:, None] - np.cos(np.radians(A[j, :, k]))[:, None] * np.array([0, 1., 0]))
            for k in range(n): balls.append(m['P']['waist'] + np.einsum('nij,nj->ni', m['T']['waist'], at[:, k] - b.at['waist']))
            for k in range(n): ax = np.cross((0, -1., 0), O[k]); out[f'{name}{j}_{k}'] = Q.from_rotvec(np.outer(np.radians(A[j, :, k] - (A[j - 1, :, k] if j else flare)), ax)).as_matrix()
        return out
    b.hung.append(swing)
def _sheet(b, R, B, name, closed=True, flip=False):
    """rows of corners, each corner on its own bone"""
    n = R.shape[1]; L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(R, axis=0), axis=2).mean(1))]); v = L / L[-1]; ids = [b.corners(R[i], B[i]) for i in range(len(R))]; g = len(b.F) + 1; m = n if closed else n - 1
    for i in range(len(R) - 1):
        for k in range(m): j = (k + 1) % n; q = [(ids[i][k], (k / m, v[i])), (ids[i + 1][k], (k / m, v[i + 1])), (ids[i + 1][j], ((k + 1) / m, v[i + 1])), (ids[i][j], ((k + 1) / m, v[i]))][::-1 if flip else 1]; b.quad([x[0] for x in q], [x[1] for x in q], name, g)
WIND = dict(run=34, walk=8)
def cape(b, name, long=15., wide=(3.6, 6.2), three=3, up=9.5, room=.6, close=True):
    """hangs down her back from the shoulders, blows out when she runs, and lies over whatever her arms and legs do behind her"""
    n = 7; x = np.linspace(-1, 1, n); y0 = b.root[1] + up; back = b.root[2] - b.row('torso', 8.2)[2][2] - room - .3; L = long / three; o = np.array([0, 0, -1.]); rest = 5.; s, c = np.sin(np.radians(rest)), np.cos(np.radians(rest))
    row = lambda y, z, w, bow: np.stack([x * w, np.full(n, y), z + bow * x ** 2 + .18 * np.cos(x * 9)], 1); R = [row(y0 + .75, b.root[2] - .3, 2.2, 1.0), row(y0, back + .3, wide[0], 1.9)]; B = [['chest'] * n, ['chest'] * n]
    for j in range(three):
        b.bone(f'{name}{j}', f'{name}{j - 1}' if j else 'chest', (0, y0 - L * j * c, back - L * j * s))
        for h in (.5, 1.): d = L * (j + h); f = d / long; R.append(row(y0 - d * c, back - d * s, wide[0] + (wide[1] - wide[0]) * f, 1.9 * (1 - f) + .5)); B.append([f'{name}{j}'] * n)
    _sheet(b, np.array(R)[:, ::-1], B, name, False)
    if close:       # the bow of cloth over each shoulder to the clasp in front
        def f(b): z = b.root[2]; b.loft([[(2.0, y0 + 1.0, z - .3), (4.2, y0 + .15, z - .6)], [(2.2, y0 + 1.1, z + 1.3), (4.0, y0 - .1, z + 1.9)], [(1.2, y0 + .5, z + 2.7), (2.2, y0 - 1.1, z + 3.1)], [(0, y0 - .3, z + 3.0), (0, y0 - 1.7, z + 3.3)]], 'chest', name, closed=False, uv=(.3, .2))
        b.mirrored(f)
    def swing(m, blow=dict(WIND)):
        name_ = next((k for k, v in b.moves.items() if v is m), ''); N = m['n']; C, r = _round(b, m, 'chest', (('leg', 'L'), ('leg', 'R'), ('arm', 'L'), ('arm', 'R'))); T = m['T']['chest']; lean = np.degrees(np.arctan2(T[:, 1, 2], T[:, 1, 1])); out = {}; at = np.repeat(np.array([[0, y0, back]]), N, 0); before = np.full(N, rest); w = blow.get(name_, 0); beat = np.arange(N) / max(N - 1, 1) * 2 * np.pi * 2
        hip = b.at['chest'] + [[0, k, b.root[2] - q] for k, q in ((-2, .2), (0, .2), (2, .2), (5, .2), (8, .2))] - [0, 0, b.root[2]]; C = np.concatenate([C, np.repeat(hip[None], N, 0)], 1); r = np.concatenate([r, [2.4, 2.3, 2., 2.1, 2.1]])
        for j in range(three):
            free = -lean + 4 + w * (.8 + .35 * j) + (w * .16 + .6) * np.sin(beat - 1.1 * j) * (N > 12); a = np.maximum(free, [_needs(C[i:i + 1], r, at[i], o, np.array([1., 0, 0]), L, wide[0] * .8, room)[0] for i in range(N)]); a = _calm(np.clip(a, -20, 125), m['loop'])
            at = at + L * (np.outer(np.sin(np.radians(a)), o) - np.outer(np.cos(np.radians(a)), (0, 1., 0))); out[f'{name}{j}'] = Q.from_rotvec(np.outer(np.radians(a - before), np.cross((0, -1., 0), o))).as_matrix(); before = a
        return out
    b.hung.append(swing)
def hood(b, name):
    """down, on her back and shoulders"""
    a = np.linspace(-2.35, 2.35, 11); y = b.root[1]; z = b.root[2]; o = lambda r, h, q, k=1.: np.array([(np.sin(i) * r, y + h + q * abs(i) / 2.35, z - np.cos(i) * r * k + .2) for i in a]); R = [o(1.7, 10.6, .2), o(2.3, 11.1, .1), o(2.95, 10.5, .1, 1.1), o(3.1, 9.6, .4, 1.15), o(2.6, 8.7, 1.2, 1.1)]; b.loft(R, 'chest', name, closed=False, uv=(1, 1))
# ---- on her head
def headband(b, name, push=.12):
    """her own, off the original: the faces it had, a little out from the hair that's there now"""
    b.piece(10, name, b.pics[name]['a'], where=lambda P: P[:, 0].mean() > 3, push=push)
def press(b, at, T, r=5.0):
    """her hair under a hat: what would stand up through it lies flat"""
    for i in {i for f, m in zip(b.F, b.M) if m == 'hair' for i in f}:
        q = T.T @ (b.P[i] - at); k = np.hypot(q[0], q[2])
        if q[1] > -.8: q[1] = -.8 + .1 * (q[1] + .8) if k > r else min(q[1], 1.5); q[[0, 2]] *= min(1, (r + 1.6) / max(k, 1e-6)); b.P[i] = at + T @ q
def straw_hat(b, name, ribbon, brim=9.5, tilt=-10):
    at = b.at['head']; T = rot(tilt); press(b, at + [0, 8.9, -.4], T); a = 2 * np.pi * np.arange(14) / 14; o = lambda r, h, w=0.: np.array([at + [0, 8.9, -.4] + T @ np.array([np.sin(i) * r, h + w * np.cos(2 * i), np.cos(i) * r]) for i in a]); b.loft([o(brim, -.5, .5), o(brim * .8, -.1, .3), o(5.4, .2), o(5.1, 2.0), o(4.3, 3.6), o(1.8, 4.2)], 'head', name, uv=(3, 1), caps=(None, name)); b.loft([o(5.55, .15), o(5.35, 1.3)], 'head', ribbon)
