"""Flesh: soft shapes that melt into each other, skinned, and hung on a Body's bones; faces, gums, hands; the dungeon's light; and how the wrong ones move.
Every shape carries the bone it belongs to; the skin takes the bone of the shape it lies nearest to. A head is about 24 high in its own frame and looks to +z."""
from beasts import *
from scipy.ndimage import gaussian_filter, map_coordinates
import itertools
sm = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
nrm = lambda a: np.asarray(a, float) / max(np.linalg.norm(a), 1e-9)
BLK, GORE, GUMC, DIRT, BILE = (.035, .02, .025), (.34, .07, .055), (.50, .17, .14), (.30, .26, .20), (.42, .40, .20)
ASH, DROWN, WAX, BRUISE, RAW, BONE = (.74, .66, .56), (.60, .68, .64), (.86, .76, .58), (.60, .48, .54), (.66, .22, .18), (.80, .72, .54)
class Flesh:
    def __init__(s, b, h=2., seed=1, bone='root'): s.b = b; s.h = h; s.seed = seed; s.bone = bone; s.ops = []; s.paint = []; s.lumps = []; s.r = np.random.default_rng(seed); s.frame()
    def frame(s, at=(0, 0, 0), turn=None, k=1.): s.O = np.array(at, float); s.M = np.eye(3) if turn is None else (rot(*turn) if np.ndim(turn) == 1 else turn); s.k = k; return s
    def w(s, p): return s.O + s.k * (np.asarray(p, float) @ s.M.T)
    def d(s, v): return s.M @ np.array(v, float)
    def cone(s, a, b, ra, rb=None, k=2., cut=False, bone=None): s.ops.append(('c', s.w(a), s.w(b), ra * s.k, (ra if rb is None else rb) * s.k, k * s.k, cut, bone or s.bone)); return s
    def path(s, P, r, k=2., cut=False, bone=None):
        r = np.broadcast_to(r, len(P)); bn = bone if isinstance(bone, (list, tuple)) else [bone] * (len(P) - 1)
        for i in range(len(P) - 1): s.cone(P[i], P[i + 1], r[i], r[i + 1], k, cut, bn[i])
        return s
    def ell(s, c, r, k=2., cut=False, bone=None, turn=None): s.ops.append(('e', s.w(c), np.broadcast_to(np.array(r, float), 3) * s.k, s.M if turn is None else s.M @ rot(*turn), k * s.k, cut, bone or s.bone)); return s
    def rough(s, amp, size): s.lumps.append((amp, size)); return s
    def tint(s, c, r, col, a=1., soft=.35, below=0.): s.paint.append((s.w(c), np.broadcast_to(np.array(r, float), 3) * s.k, s.M, np.array(col, float), a, soft, below * s.k)); return s
    @staticmethod
    def dist(o, P):
        if o[0] == 'c': _, a, b, ra, rb = o[:5]; ab = b - a; t = np.clip(((P - a) @ ab) / max(ab @ ab, 1e-6), 0, 1); return np.linalg.norm(P - a - t[..., None] * ab, axis=-1) - (ra + (rb - ra) * t)
        _, c, r, M = o[:4]; q = (P - c) @ M; k0 = np.linalg.norm(q / r, axis=-1); k1 = np.linalg.norm(q / r ** 2, axis=-1); return k0 * (k0 - 1) / np.maximum(k1, 1e-6)
    @staticmethod
    def box(o):
        if o[0] == 'c': R = max(o[3], o[4]); return np.minimum(o[1], o[2]) - R, np.maximum(o[1], o[2]) + R
        R = np.sqrt((o[3] ** 2 @ o[2] ** 2)); return o[1] - R, o[1] + R
    def at(s, P, far=40.): return map_coordinates(s.D, ((np.asarray(P, float) - s.lo) / s.h).T, order=1, mode='constant', cval=far)
    def fill(s):
        A = [s.box(o) for o in s.ops if not o[-2]]; pad = s.h * 3 + 1; s.lo = np.min([a[0] for a in A], 0) - pad; hi = np.max([a[1] for a in A], 0) + pad; s.n = np.ceil((hi - s.lo) / s.h).astype(int) + 1; s.D = np.full(s.n, 40., np.float32)
        assert s.n.prod() < 4e6, (s.b.name, s.n)
        for o in s.ops:
            k = max(o[-3], 1e-3); l, u = s.box(o); m = k + s.h * 9; a = np.clip(np.floor((l - m - s.lo) / s.h).astype(int), 0, s.n); e = np.clip(np.ceil((u + m - s.lo) / s.h).astype(int) + 1, 0, s.n)
            if (e <= a).any(): continue
            sl = tuple(slice(*x) for x in zip(a, e)); P = np.stack(np.meshgrid(*[s.lo[i] + s.h * np.arange(a[i], e[i]) for i in range(3)], indexing='ij'), -1); d = s.dist(o, P); c = s.D[sl]
            if o[-2]: q = -d; h = np.maximum(k - np.abs(c - q), 0) / k; s.D[sl] = np.maximum(c, q) + h * h * k / 4
            else: h = np.maximum(k - np.abs(c - d), 0) / k; s.D[sl] = np.minimum(c, d) - h * h * k / 4
        for i, (amp, size) in enumerate(s.lumps):
            r = np.random.default_rng(s.seed + 11 * i); g = gaussian_filter(r.normal(0, 1, tuple(np.maximum((s.n * s.h / size * 2).astype(int) + 3, 4))), 1.); g /= g.std(); c = np.meshgrid(*[np.linspace(1, m - 2, n) for m, n in zip(g.shape, s.n)], indexing='ij'); s.D += amp * map_coordinates(g, c, order=1).astype(np.float32)
    def skin(s):
        d = s.D; n = s.n - 1; ins = d < 0; c = sum(ins[a:n[0] + a, b:n[1] + b, e:n[2] + e].astype(np.int8) for a, b, e in itertools.product((0, 1), repeat=3)); cell = (c > 0) & (c < 8); idx = np.argwhere(cell); no = np.full(cell.shape, -1); no[cell] = np.arange(len(idx)); S = np.zeros((len(idx), 3)); W_ = np.zeros(len(idx))
        for ax in range(3):
            for o in itertools.product((0, 1), repeat=2):
                a = idx.copy(); oo = [i for i in range(3) if i != ax]; a[:, oo[0]] += o[0]; a[:, oo[1]] += o[1]; b = a.copy(); b[:, ax] += 1; u, v = d[tuple(a.T)], d[tuple(b.T)]; m = (u < 0) != (v < 0); t = np.where(m, u / np.where(m, u - v, 1), 0); p = a.astype(float); p[:, ax] += t; S[m] += p[m]; W_[m] += 1
        V_ = s.lo + s.h * (S / W_[:, None]); F = []
        for ax in range(3):
            u, v = [(1, 2), (2, 0), (0, 1)][ax]; A = ins[tuple(slice(0, -1) if i == ax else slice(1, -1) for i in range(3))]; B = ins[tuple(slice(1, None) if i == ax else slice(1, -1) for i in range(3))]; e = np.argwhere(A != B); up = A[tuple(e.T)]; e[:, u] += 1; e[:, v] += 1; q = []
            for du, dv in ((-1, -1), (0, -1), (0, 0), (-1, 0)): z = e.copy(); z[:, u] += du; z[:, v] += dv; q.append(no[tuple(z.T)])
            q = np.stack(q, 1); q = np.where(up[:, None], q, q[:, ::-1]); F += [q[:, [0, 1, 2]], q[:, [0, 2, 3]]]
        F = np.concatenate(F); return V_, F[(F >= 0).all(1)]
    def done(s, mat='flesh', col=ASH, per=22., shade_=1., inner=None):
        """into the body. per: how many units one picture covers"""
        s.fill(); P, F = s.skin(); g = np.stack([s.at(P + np.eye(3)[i] * s.h * .8) - s.at(P - np.eye(3)[i] * s.h * .8) for i in range(3)], -1); N = g / np.maximum(np.linalg.norm(g, axis=1), 1e-9)[:, None]
        ao = np.ones(len(P))
        for r_, k in ((s.h * 1.2, .5), (s.h * 2.6, .5), (s.h * 5., .45)): ao -= shade_ * k * np.clip((r_ - s.at(P + N * r_)) / r_, 0, 1.6) * .42
        C = np.ones((len(P), 3)) * np.array(col); r = np.random.default_rng(s.seed + 5); z = gaussian_filter(r.normal(0, 1, (24,) * 3), 1.4); z /= z.std(); nz = map_coordinates(z, ((P - s.lo) / (s.n * s.h) * 22).T, order=1); C *= (1 + .10 * nz)[:, None]; C = np.where(nz[:, None] > .7, C * [.92, .80, .72], np.where(nz[:, None] < -.9, C * [.86, .92, .92], C))
        for c, rr, M, k_, a, soft, below in s.paint:
            q = P - c; fade = streak = 1.
            if below: q = q.copy(); q[:, 1] += np.clip(-q[:, 1], 0, below); fade = np.clip(1 + (P - c)[:, 1] / max(below, 1e-3) * .85, 0, 1); streak = .55 + .45 * np.sin(P[:, 0] * 2.3 + 2 * np.sin(P[:, 2] * .9))
            m = sm(1 + soft, 1 - soft * .3, np.linalg.norm((q @ M) / rr, axis=1)) * a * fade * streak; C = C * (1 - m[:, None]) + C * 0 + k_ * m[:, None]
        C = np.clip(C * np.clip(ao, .16, 1)[:, None], 0, 1); O = [o for o in s.ops if not o[-2]]; dd = np.stack([s.dist(o, P) for o in O]); bn = np.array([o[-1] for o in O])[dd.argmin(0)]
        i0 = s.b.corners(P, list(bn), C)[0]; fn = np.abs(N[F].sum(1)).argmax(1); Q = P[F]; uv = np.where((fn == 0)[:, None, None], Q[..., [2, 1]], np.where((fn == 1)[:, None, None], Q[..., [0, 2]], Q[..., [0, 1]])) / per * [1, -1]; gr = len(s.b.F) + 1
        s.b.F += [tuple(f) for f in (F + i0)]; s.b.T += list(uv); s.b.M += [mat] * len(F); s.b.K += [gr] * len(F); s.ready = True; return s
    def front(s, p, d=(0, 0, 1), back=9.):
        """after fill: where one first meets it, coming along the frame's d"""
        a, D = s.w(p), s.d(d); t = np.arange(back * s.k, -back * s.k, -s.h * .25); v = s.at(a + t[:, None] * D); return a if not (v < 0).any() else a + t[np.argmax(v < 0)] * D
# ---------------------------------------------------------------- pictures
def wild(name):
    """a body with the pictures these are made of"""
    b = beast(name, 74); b.S['jaws'] = []; rn = lambda s, a, k, w=64, h=64: (lambda g: (g - g.mean()) / g.std())(gaussian_filter(np.random.default_rng(s).normal(0, 1, (h, w)), (a, k), mode='wrap')); mid = np.array([1., .97, .93])
    crack = lambda s, a, k, w: np.clip(1 - np.abs(rn(s, a, k)) / w, 0, 1)
    L = .84 + .07 * rn(1, 6, 2.2) + .05 * rn(2, .8, .8); c1, c2 = crack(3, 9, 2.0, .10), crack(4, 3, 3, .07); v = crack(5, 5, 5, .06); T = L[..., None] * mid; T = T * (1 - .62 * c1[..., None] * [.8, 1, 1]) * (1 - .40 * c2[..., None]) + np.roll(c1, 1, 1)[..., None] * .06; T = T * (1 - .30 * v[..., None] * [1.2, .7, .3]); b.pic('flesh', np.clip(T, 0, 1))
    L = .72 + .16 * rn(6, 1.6, 5) + .06 * rn(7, .7, .7); T = L[..., None] * np.array([1, .93, .9]); T *= (1 - .55 * crack(8, 1.8, 6, .16)[..., None]); T += (np.clip(rn(9, 1.0, 1.4) - 1.5, 0, 1) * .75)[..., None]; b.pic('wet', np.clip(T, 0, 1))
    yy, xx = np.mgrid[0:32, 0:32]; L = .80 + .10 * rn(10, 9, 1.2, 32, 32) + .06 * rn(11, 1, 1, 32, 32); T = L[..., None] * np.array([.95, .86, .60]); T *= (1 - .5 * np.clip(1 - np.abs(rn(12, 7, 1.5, 32, 32)) / .14, 0, 1))[..., None] ** np.array([.8, 1, 1.4]); b.pic('fang', np.clip(T, 0, 1))
    g = rn(13, 14, .8); a = (rn(14, 16, 1.0) + .9 - 1.9 * (np.mgrid[0:64, 0:64][0] / 63.) ** 2.2 > 0) * 1.; T = (.115 + .055 * g)[..., None] * np.array([1, .92, 1.0]); b.pic('strands', np.dstack([np.clip(T, .015, 1), a]), ('repeat', 'clamp'), True); b.pic('hair', np.clip(T * 1.15, .01, 1))
    ln = (np.mgrid[0:64, 0:64][0] + 1.5 * np.sin(np.mgrid[0:64, 0:64][1] * 2 * np.pi / 64)) % 10.667; T = (.80 + .06 * rn(15, .7, 3) - .45 * np.clip(1 - np.abs(ln - 1) / 1.3, 0, 1) + .10 * np.clip(1 - np.abs(ln - 3) / 1.2, 0, 1))[..., None] * np.array([1, .93, .78]); q = sm(.7, 1.7, rn(16, 4, 5))[..., None]; b.pic('wraps', np.clip(T * (1 - q * [.35, .72, .75]), 0, 1))
    T = (.62 + .14 * rn(17, 7, 1.3) + .07 * rn(18, .8, .8))[..., None] * np.array([1, .95, .9]); q = sm(.6, 1.6, rn(19, 3, 3))[..., None]; T = T * (1 - .5 * q); y = np.mgrid[0:64, 0:64][0] / 63.; al = (y < .80 + .11 * rn(20, 3, 2.0)) & ~((rn(21, 3, 2.2) > 1.55) & (y > .25)); b.pic('rag', np.dstack([np.clip(T, 0, 1), al * 1.]), ('repeat', 'clamp'), True); b.pic('sack', np.clip(T, 0, 1))
    T = (.55 + .10 * rn(22, 1.4, 1.4) + .06 * rn(23, .6, .6))[..., None] * np.array([.95, .97, 1.]); q = sm(.0, 1.2, rn(24, 3, 3))[..., None]; T = T * (1 - q) + q * (.42 + .09 * rn(25, 1, 1))[..., None] * np.array([1.0, .52, .28]); b.pic('iron', np.clip(T, 0, 1))
    y, x = np.mgrid[0:64, 0:64] / 63.; T = (.46 + .07 * rn(30, .7, 9) + .05 * rn(31, 3, 3))[..., None] * np.array([.96, .97, 1.]); T += .30 * sm(.80, .92, x)[..., None]; q = (sm(.30, .75, x * .55 + y * .6 + .07 * rn(32, 3, 3)) * sm(-.6, .9, rn(33, 5, 1.6)))[..., None]; T = T * (1 - q * [.40, .86, .86]); b.pic('blade', np.clip(T, 0, 1), 'clamp', True)
    b.pic('dark', np.full((8, 8, 3), .03)); return b
def orb(b, at, r, bone, kind='milk', look=(0, 0, 1), n=9, squash=1.):
    """an eye. kinds: milk, pin, dead, yolk, blood, black, ember, goat"""
    nm = 'eye_' + kind
    if nm not in b.pics:
        y, x = (np.mgrid[0:32, 0:32] - 15.5) / 15.5; d = np.hypot(x, y); a = np.arctan2(y, x); g = np.random.default_rng(3); vein = np.clip(sum(np.clip(1 - np.abs(((a - t + .3 * np.sin(d * 7 + t)) + np.pi) % (2 * np.pi) - np.pi) * d / .10, 0, 1) for t in g.uniform(-3, 3, 9)), 0, 1) * sm(.35, .95, d); W_ = dict(milk=(.86, .88, .84), pin=(.93, .89, .80), dead=(.84, .78, .58), yolk=(.90, .74, .28), blood=(.80, .22, .16), black=(.05, .04, .06), ember=(.10, .02, .02), goat=(.82, .66, .20))[kind]; T = np.ones((32, 32, 3)) * W_; T = T * (1 - vein[..., None] * [.12, .72, .72]); T *= (1 - .55 * sm(.72, 1.05, d))[..., None]
        P = lambda m, c, k=1.: T * (1 - (m * k)[..., None]) + np.array(c) * (m * k)[..., None]
        if kind == 'milk': T = P(sm(.46, .38, d), (.60, .68, .70), .8); T = P(sm(.18, .10, d), (.42, .48, .52), .8)
        if kind == 'pin': T = P(sm(.22, .16, d), (.03, .02, .02))
        if kind == 'dead': T = P(sm(.40, .30, np.hypot(x, y + .95)), (.12, .08, .05))
        if kind == 'yolk': T = P(sm(.50, .42, d), (.62, .30, .04)); T = P(sm(.26, .18, d), (.03, .01, .01))
        if kind == 'blood': T = P(sm(.34, .26, d), (.04, .0, .0))
        if kind == 'black': T = P(sm(.20, .10, np.hypot(x + .3, y + .35)), (.8, .8, .75))
        if kind == 'ember': T = P(sm(.46, .10, d), (1., .30, .05)); T = P(sm(.20, .10, d), (1., .85, .45))
        if kind == 'goat': T = P((np.abs(y) < .16) * (np.abs(x) < .52) * 1., (.03, .02, .02))
        if kind not in ('ember',): T = P(sm(.13, .07, np.hypot(x + .26, y + .30)), (1, 1, 1), .9)
        b.pic(nm, np.clip(T, 0, 1), 'clamp', False, kind != 'ember')
    f = nrm(look); u = nrm(np.cross((0, 1, 0), f)); v = np.cross(f, u); at = V(*at); R = []
    for t in np.linspace(0, 115, 6): R.append(at + f * r * np.cos(t * DEG) * squash + r * np.sin(t * DEG) * (np.outer(np.cos(2 * np.pi * np.arange(n) / n), u) + np.outer(np.sin(2 * np.pi * np.arange(n) / n), v)))
    b.loft(R, bone, nm, uv=lambda p, i, k, a_, b_: (.5 + (p - at) @ u / r / 2.05, .5 - (p - at) @ v / r / 2.05))
def tooth(b, at, d, L, w, bone, r, out=(0, 0, 1), rot_=.7):
    """long and yellow, black and bloody where it leaves the gum"""
    at, d = V(*at), nrm(d); bend = r.normal(0, .10, 3) * L; k = r.uniform(.85, 1.1); q = rot_ * r.uniform(.6, 1.2)
    b.tube([at - d * L * .22, at + d * L * .16, at + d * L * .55 + bend * .3, at + d * L + bend], [(w * .8, w * .62), (w, w * .72), (w * .86, w * .6), (w * .28, w * .22)], bone, 'fang', 5, up=nrm(np.cross(d, np.cross(out, d)) + 1e-3), uv=(1, 1), caps=(None, 'fang'), tint=[tuple(np.array(c) * k) for c in ((.20, .06, .05), (1 - .62 * q, 1 - .82 * q, 1 - .85 * q), (.95, .90, .85), (1, .97, .92))])
def row(f, P, D, L, w, bone=None, out=(0, 0, 1), gum=True, miss=.08, rot_=.7):
    """teeth at P (the head's frame) pointing along D, and the raw ridge they stand in, one with the skin"""
    b, r = f.b, f.r; bone = bone or f.bone; Q = []; n = len(P); L = np.broadcast_to(L, n); w = np.broadcast_to(w, n)
    if gum:
        for i in range(n):
            d = nrm(D[i] if np.ndim(D) == 2 else D); p = np.array(P[i], float); Q.append(p - d * w[i] * .55)
        for i in range(n - 1): f.cone(Q[i], Q[i + 1], w[i] * r.uniform(1.0, 1.35), w[i + 1] * 1.1, w[i] * 1.3, bone=bone)
        for i in range(n): d = nrm(D[i] if np.ndim(D) == 2 else D); p = np.array(P[i], float); f.tint(p - d * w[i] * 1.0, w[i] * 2.0, GUMC, .6, .7); f.tint(p + d * w[i] * .1, w[i] * 1.2, (.16, .04, .04), .9, .6)
    for i in range(n):
        if r.uniform() < miss: continue
        d = nrm(D[i] if np.ndim(D) == 2 else D) + r.normal(0, .09, 3); tooth(b, f.w(P[i]), f.d(d), L[i] * f.k * r.uniform(.70, 1.18), w[i] * f.k * r.uniform(.85, 1.15), bone, r, f.d(out), rot_)
# ---------------------------------------------------------------- faces
def skull_(f, long=1., wide=1., skew=0., lump=1., brow=1., back=1.):
    f.ell((0, 3.6, -1.5), (8.3 * wide, 8.8 * long, 9.4 * back), 3); f.ell((skew * 2.4, 7. * long, -3), (6.8 * wide, 6.2 * long, 7.2 * back), 3); f.ell((0, -4.5, 3.4), (6.0 * wide, 6.2, 6.0), 4)
    for s in (-1, 1): f.ell((s * 6. * wide, -1.4 - .5 * s * skew, 4.4), (2.3, 1.9, 3.3), 2); f.cone((s * 1.2, 4.6, 7.6), (s * 7. * wide, 3.6 - 1.2 * s * skew, 4.6), 1.5 * brow, 1.6 * brow, 2)
    if lump: f.ell((-5 * np.sign(skew or 1), 9.6 * long, 0), (3.6 * lump, 3.4 * lump, 4 * lump), 2.6)
    for s in (-1, 1): f.ell((s * 8.4 * wide, 4, 2.5), (1.6, 3, 3), 2, cut=True)       # sunk temples
def jaw_(f, drop=3., wide=1., skew=0., bone='jaw', chin=1., cords=True):
    f.ell((skew * 1.8, -9.6 - drop, 3.2), (5.0 * wide, 3.0, 5.2), 2.4, bone=bone); f.ell((skew * 1.8, -10.6 - drop, 6.8), (2.7, 2.3 * chin, 2.2), 2, bone=bone)
    if cords:
        for s in (-1, 1): f.path([(s * 6.6 * wide, -1, 1.6), (s * 6.5 * wide, -6 - drop * .5, 1.8), (s * 4.7 * wide + skew * 1.8, -9.4 - drop, 2.4)], (2., 1.45, 1.8), 1.8, bone=[None, bone])
def mouth(f, drop=3., wide=1., skew=0., teeth=9, L=1., w=1., bone='jaw', deep=1., upper=True, lower=True, grin=0., rot_=.7, raw=.28, backing=True):
    """the hole and its two rows. grin: how far the corners go up"""
    my, mh = -7 - drop * .5, 1.9 + drop * .55; mw = 4.6 * wide; f.ell((skew * 1.2, my, 9), (mw, mh, 6.5), 1, cut=True); f.ell((skew, my + .3, 4), (mw * .8, mh * .8, 5 * deep), 1, cut=True); f.tint((skew, my, 4.4), (mw * 1.03, mh * 1.03, 5.2), BLK, 1, .2); f.tint((skew, my, 8.5), (mw * 1.35, mh * 1.4, 5), GUMC, raw, .5); f.tint((skew * 1.5, my - mh, 8), (mw * .8, 1.6, 4), GORE, .85 * min(1, raw * 1.6), .5, below=9)
    if backing: ball(f.b, f.w((skew * .8, my, 1.6)), f.k, f.bone, 'dark', 8, 5, (mw * .92, mh * .98, 3.6))
    for up in (1, -1):
        if not (upper if up > 0 else lower): continue
        q = np.linspace(-1.12, 1.12, teeth - (up < 0)); P = [(skew * 1.2 + mw * .95 * np.sin(a), my + up * mh * .92 * np.cos(a * .92) + grin * (1 - np.cos(a)) * 2, 8.6 - 3.4 * (1 - np.cos(a))) for a in q]; D = np.array([(-.15 * np.sin(a), -up, .22) for a in q]); row(f, P, D, (1.1 + mh * .62) * L * (1 - .25 * np.abs(q)), .82 * w * wide * 9 / teeth, None if up > 0 else bone, rot_=rot_)
def socket(f, x, y=1.2, r=2.7, tall=1.1, orb_=None, look=(0, 0, 1), sag=0., drip=8., k=.62, z=6.8, bags=True, bone=None):
    """an eye hole, sunk and black, with an eye in it or none"""
    s = np.sign(x) or 1; f.ell((x, y, z + 1.2), (r, r * tall, 3.8), 1, cut=True); f.ell((x, y, z - 1.8), (r * 1.1, r * tall * 1.05, 3), .8, cut=True); f.tint((x, y, z - 1.6), (r * 1.05, r * tall * 1.08, 4.2), BLK, 1, .22); f.tint((x, y, z), (r * 1.7, r * tall * 1.7, 5), (.26, .13, .13), .8, .5)
    if drip: f.tint((x, y - r * tall * .8, z + 1), (r * .42, 1.2, 4), (.10, .03, .03), .9, .5, below=drip)
    if bags: f.path([(x - r * 1.1, y - r * tall * .9 + .2, z + .6), (x, y - r * tall * 1.35 - sag, z + 1.2), (x + r * 1.1, y - r * tall * .9 + .2, z + .2)], .62, .8)
    if orb_: orb(f.b, f.w((x, y, z - r * .12)), r * k * 1.25 * f.k, bone or f.bone, orb_, f.d(look))
def nose(f, how='gone', L=1.):
    if how == 'gone': f.ell((0, -2.4, 9.6), (1.5, 2.1, 3), .6, cut=True); f.tint((0, -2.4, 8.6), (1.7, 2.3, 3), BLK, .95, .3); f.cone((0, 3, 8.4), (0, .2, 9.4), .9, 1, 1)
    if how == 'long': f.path([(0, 3, 8.2), (0, -.5, 9.6 + L), (.4, -3.6 * L, 10 + 1.4 * L)], (1.1, 1.3, 1.5), 1)
    if how == 'flat': f.ell((0, -1.8, 9.0), (1.7, 1.2, 1.2), 1.2); [f.ell((s * .8, -2.4, 10.2), (.5, .7, .8), .3, cut=True) for s in (-1, 1)]
def ear(f, s, y=.5, k=1., wide=1.):
    x = s * 8.2 * wide; f.ell((x + s * .8 * k, y, -1), (1.0 * k, 3.2 * k, 2.2 * k), 1); f.ell((x + s * 1.8 * k, y + .2, -.2), (.8 * k, 2.0 * k, 1.3 * k), .5, cut=True); f.tint((x + s * 1.2 * k, y, 0), (1 * k, 1.8 * k, 1.2 * k), BLK, .7, .4)
def folds(f, y, n=3, w=6.5, z=8.0, r=.75, up=1.):
    for i in range(n): f.path([(-w, y + i * 1.7 * up - .6, z - 2.6 - i * .5), (0, y + i * 1.7 * up, z - .5 * i), (w, y + i * 1.7 * up - .4, z - 2.8 - i * .5)], r, .7)
def necks(f, a, b, r=3., bone='neck', cords=True, k=3.):
    a, b = V(*a), V(*b); f.cone(a, b, r * 1.35, r, k, bone=bone)
    if cords: [f.path([a + V(t * 3.6, -.6, 3), (a + b) / 2 + V(t * 2.4, -1, 2.2), b + V(t * 1.8, -2, 1.2)], (.8, .6, .7), .8, bone=bone) for t in (-1, -.35, .4, 1)]
def face(b, parent, at, turn=(0, 0, 0), k=.6, seed=1, col=ASH, sk={}, jw={}, mo={}, eyes=(), ns='gone', ears=1., fold=3, pre='', pivot=(0, -6, -3), h=1.0, more=None, rough=.25, mat='flesh', drop=3.):
    """a whole head. eyes: (x, y, r, kind or None[, look]); mo=None: no mouth. more(f): what else the clay does"""
    f = Flesh(b, h * k, seed, pre + 'head'); f.frame(at, turn, k); b.bone(pre + 'head', parent, f.w(pivot)); b.bone(pre + 'jaw', pre + 'head', f.w((0, -2, 0))); J = pre + 'jaw'; skull_(f, **sk); wd = (mo or {}).get('wide', 1.) ** .6; sq = sk.get('skew', 0.)
    if mo is not None: jaw_(f, drop, **{'wide': wd, 'skew': sq, 'bone': J, **jw}); mouth(f, drop, **{'skew': sq, 'bone': J, **mo})
    else: f.ell((sq * 1.8, -9, 3.4), (4.8, 4.2, 5.4), 3)
    for e in eyes: socket(f, e[0], e[1], e[2], orb_=e[3], look=e[4] if len(e) > 4 else (0, 0, 1), **(e[5] if len(e) > 5 else {}))
    if ns: nose(f, ns)
    if ears: [ear(f, s, k=ears, wide=sk.get('wide', 1.)) for s in (-1, 1)]
    if fold: folds(f, 6.4, fold)
    if more: more(f)
    if rough: f.rough(rough * k, 5 * k)
    return f.done(mat, col, per=22 * k ** .6)
JO = dict(hips=(0, 30, 0), chest=(0, 38, 0), neck=(0, 53, 1), shL=(7.5, 52, 0), elL=(10, 41, -1), wrL=(11, 30, 2), hipL=(3.4, 29, 0), knL=(4.2, 16, 1.5), anL=(4.4, 3, -1))
UP = dict(hips='root', chest='hips', neck='chest', armL='chest', foreL='armL', handL='foreL', legL='hips', shinL='legL')
def joints(b, **k):
    """the bones of anything with two arms and two legs; the right is the left's mirror unless given"""
    J = {**JO, **k}; J = {n: V(*p) for n, p in J.items() if p is not None}
    for n in ('sh', 'el', 'wr', 'hip', 'kn', 'an'):
        if n + 'L' in J: J.setdefault(n + 'R', J[n + 'L'] * [-1, 1, 1])
    for n, q in dict(hips='hips', chest='chest', neck='neck', armL='shL', foreL='elL', handL='wrL', armR='shR', foreR='elR', handR='wrR', legL='hipL', shinL='knL', legR='hipR', shinR='knR').items():
        if q in J: u = UP.get(n) or UP[n[:-1] + 'L'].replace('L', 'R') if n[-1] == 'R' else UP[n]; b.bone(n, u, J[q])
    return J
def limbs(f, J, r=1., lr=1., h=1., curl=.35, long=1., foot=1., out=8, arms='LR', legs='LR', palm=(0, 0, -1), nails=True, rs={}):
    for q in arms: s = 1 if q == 'L' else -1; fw = J['wr' + q] - J['el' + q]; arm(f, J['sh' + q], J['el' + q], J['wr' + q], r * rs.get(q, 1), ('arm' + q, 'fore' + q, 'hand' + q)); hand(f, J['wr' + q], fw, V(-s * .8, 0, -.3) if palm == 'in' else palm, s, .62 * h, curl=curl, long=long, bone='hand' + q, nails=nails)
    for q in legs: leg_(f, J['hip' + q], J['kn' + q], J['an' + q], lr * rs.get('leg' + q, 1), ('leg' + q, 'shin' + q), foot * .62, out * (1 if q == 'L' else -1))
# ---------------------------------------------------------------- limbs
def hand(f, p, fwd=(0, -1, 0), palm=(0, 0, -1), side=1, k=1., n=4, curl=.35, long=1., bone=None, nails=True, spread=1., thumb=True):
    """p: the wrist. fwd: where the fingers go; palm: which way it faces; side: where the thumb is along fwd x palm"""
    F, Pn = nrm(fwd), nrm(palm); S = np.cross(F, Pn); g = lambda a, b, h: V(*p) + (S * a + F * b + Pn * h) * k; bone = bone or f.bone; f.ell(g(0, 2.2, 0), np.array([2.2, 2.2, 2.2]) * k * [1, 1, 1], 1.6 * k, bone=bone); f.ell(g(1.0, 3.4, 0), 1.3 * k, 1.2 * k, bone=bone); f.ell(g(-1.0, 3.4, 0), 1.3 * k, 1.2 * k, bone=bone)
    for i in range(n + thumb):
        th = i == n; a = (i - (n - 1) / 2) * 1.35 * spread if not th else side * 1.9; L = (1 - .11 * abs(i - (n - 1) / 2)) * long * f.r.uniform(.9, 1.15) * (1 if not th else .72); s_ = a * .30 * spread if not th else side * 1.3; b0 = 4. if not th else 2.; q = [g(a, b0, 0), g(a + s_, b0 + 2.7 * L, .7 * curl), g(a + s_ * 1.5, b0 + (4.9 - curl) * L, 2.8 * curl * L), g(a + s_ * 1.7, b0 + (6.6 - 2.6 * curl) * L, 5.4 * curl * L)]
        f.path(q, np.maximum(np.array([.92, .78, .70, .42]) * k, f.h * np.array([.80, .80, .78, .68]) / f.k), .5 * k, bone=bone); f.ell(q[1], .98 * k, .5 * k, bone=bone); f.tint(q[3], 1.3 * k, (.22, .15, .12), .8, .5)
        if nails: f.b.tube([f.w(q[3]), f.w(q[3] + nrm(q[3] - q[2]) * 1.5 * k * min(long, 1.5))], [(.42 * k * f.k, .26 * k * f.k), (.10, .08)], bone, 'fang', 4, tint=(.55, .42, .32))
def arm(f, sh, el, wr, r=1., bones=('armL', 'foreL', None), k=1.8, knots=True):
    r = max(r, .74 * f.h / f.k / 1.15); sh, el, wr = V(*sh), V(*el), V(*wr); f.cone(sh, el, 2.5 * r, 1.6 * r, k, bone=bones[0]); f.ell(sh + (el - sh) * .42, np.array([2.3, 2.5, 2.3]) * r, 1.6, bone=bones[0]); f.path([el, el + (wr - el) * .3, wr], np.array([1.7, 1.9, 1.15]) * r, 1.4, bone=bones[1])
    if knots: f.ell(el, 2.05 * r, .8, bone=bones[1]); f.ell(wr, 1.45 * r, .7, bone=bones[2] if len(bones) > 2 and bones[2] else bones[1])
def leg_(f, hip, kn, an, r=1., bones=('legL', 'shinL'), foot=1., out=0., toes=4, fwd=None):
    hip, kn, an = V(*hip), V(*kn), V(*an); f.cone(hip, kn, 3.3 * r, 2.1 * r, 2., bone=bones[0]); f.path([kn, kn * .6 + an * .4 - V(0, 0, .9), an], np.array([2.1, 2.2, 1.3]) * r, 1.5, bone=bones[1]); f.ell(kn + V(0, 0, .5), 2.3 * r, .8, bone=bones[1])
    if foot:
        q = rot(0, out, 0) if fwd is None else fwd; T = lambda *a: an + q @ (np.array(a) * foot); f.path([T(0, -.4, -1.2), T(0, -1.0, 2.4), T(0, -1.7, 5)], np.array([1.5, 1.4, 1.1]) * foot, 1., bone=bones[1])
        for i in range(toes): a = i - (toes - 1) / 2; f.cone(T(a * .8, -1.7, 4.6), T(a * 1.25, -2.0, 7. - .5 * abs(a)), .72 * foot, .5 * foot, .5, bone=bones[1])
        f.tint(an - V(0, 2, -2), (4 * foot, 2.4 * foot, 6 * foot), DIRT, .5, .6)
def ribs(f, c, w, h, d, n=5, bone='chest', r=.62, hollow=True):
    """a chest one can count: c its middle"""
    c = V(*c); f.ell(c, (w, h, d), 3, bone=bone); f.ell(c + V(0, h * .75, -.5), (w * 1.18, h * .4, d * .95), 3, bone=bone)
    if hollow: f.ell(c - V(0, h * 1.05, -d * .8), (w * .62, h * .55, d * .7), 2.6, cut=True)
    for i in range(n):
        y = c[1] + h * (.55 - 1.25 * i / n); q = w * (1.02 - .05 * abs(i - 1.5))
        for s in (-1, 1): f.path([c * [1, 0, 1] + V(s * q, y + 1, -.5), c * [1, 0, 1] + V(s * q * .82, y, d * .72), c * [1, 0, 1] + V(s * q * .42, y - .9, d * 1.02), c * [1, 0, 1] + V(s * .9, y - .1 - (i > 2) * 1.2, d * 1.05)], (r, r * 1.1, r, r * .8), .5, bone=bone)
        f.tint(c * [1, 0, 1] + V(0, y - 1.3, d * .6), (w * .9, .55, d), (.24, .16, .14), .55, .6)
    f.cone(c + V(0, h * .5, d * 1.0), c - V(0, h * .6, -d * 1.0), .9, .7, 1, bone=bone); [f.path([c + V(s * w * 1.2, h * .85, 0), c + V(s * w * .5, h * .78, d * .8), c + V(s * 1, h * .62, d * .95)], (1.1, .8, .8), .9, bone=bone) for s in (-1, 1)]
def skirt(b, c, y0, y1, r0, r1, bones, mat='rag', n=11, folds_=.12, seed=1, tint=(.6, .5, .45), rep=3, open_=None, mid=3):
    """a ragged cloth that hangs from a ring. r: (x, z)"""
    r = np.random.default_rng(seed); r0, r1 = np.broadcast_to(r0, 2), np.broadcast_to(r1, 2); a = 2 * np.pi * np.arange(n) / n; R = []; Bn = []; ph = r.uniform(0, 6)
    for i in range(mid + 1): t = i / mid; w = 1 + folds_ * t * np.sin(a * (n // 2) + ph) + r.normal(0, folds_ * .25 * t, n); R.append(np.stack([c[0] + np.cos(a) * (r0[0] + (r1[0] - r0[0]) * t ** .8) * w, y0 + (y1 - y0) * t + r.normal(0, .5 * t, n), c[1] + np.sin(a) * (r0[1] + (r1[1] - r0[1]) * t ** .8) * w], -1)); Bn.append(bones if isinstance(bones, str) else bones[min(i, len(bones) - 1)])
    b.loft(R, Bn, mat, uv=(rep, 1), tint=[tuple(np.array(tint) * (1.05 - .45 * i / mid)) for i in range(mid + 1)])
def lock(b, P, w, bone, mat='strands', tint=1., wave=.0, seed=0, face=(0, 0, 1), uv=1.):
    """hair: a ribbon along P. bone: one, or one for each point"""
    P = np.array(P, float); n = len(P); r = np.random.default_rng(seed); u0 = r.uniform(); bn = [bone] * n if isinstance(bone, str) else bone; w = np.broadcast_to(w, n); t = np.gradient(P, axis=0); I = []; g = len(b.F) + 1
    for i in range(n): x = nrm(np.cross(t[i], face)) * w[i] / 2; I.append(b.corners([P[i] - x, P[i] + x], bn[i], tint))
    L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]); v = L / L[-1] * .98 + .01; ww = w.max() / 14 * uv
    for i in range(n - 1): b.quad((I[i][0], I[i][1], I[i + 1][1], I[i + 1][0]), ((u0, v[i]), (u0 + ww, v[i]), (u0 + ww, v[i + 1]), (u0, v[i + 1])), mat, g)
def mane(b, c, r, L, bone, n=18, a0=95, a1=265, w=4.5, tip=None, seed=2, drop=.0, top=.75, tint=1., mid=.5, low=None, out=1.1):
    """long wet hair from the crown, hanging: c the head's middle, r its size, L how long; a0..a1 round from the front"""
    g = np.random.default_rng(seed); r = np.broadcast_to(np.asarray(r, float), 3); c = V(*c)
    for i, a in enumerate(np.linspace(a0, a1, n)):
        t = np.radians(a + g.normal(0, 3)); d = V(np.sin(t), 0, np.cos(t)); l = L * g.uniform(.75, 1.1); q = c + d * r * out; k = [c + d * r * .25 + V(0, r[1] * 1.08, 0), c + d * r * .80 + V(0, r[1] * top, 0), q + V(0, r[1] * .1, 0), q + d * g.uniform(-.6, .4) - V(0, l * .5, 0), q + d * g.uniform(-1.5, .8) - V(0, l, 0)]; lw = low or bone; lock(b, k, (w * .7, w, w, w * .9, w * .6), [bone, bone, bone, lw, tip or lw], seed=seed * 50 + i, face=d, tint=tint)
def chainl(b, a, z, bone, r=.9, bone2=None):
    """iron links from a to z"""
    a, z = V(*a), V(*z); L = np.linalg.norm(z - a); n = max(2, int(L / (r * 2.3))); d = (z - a) / L; u = nrm(np.cross(d, (.3, .2, .9))); v = np.cross(d, u)
    for i in range(n):
        m = a + d * L * (i + .5) / n; x = u if i % 2 else v; q = [m + d * r * 1.5 * np.cos(t) + x * r * .85 * np.sin(t) for t in np.linspace(0, 2 * np.pi, 7)]; b.tube(q, r * .26, bone2 if bone2 and i > n * .5 else bone, 'iron', 3)
# ---------------------------------------------------------------- how the wrong ones move
def snap(t, K, w=.025, shake=0.):
    """held, then all at once: K [(from when, value), ...]. shake: a shudder just after each"""
    K = [(a, np.atleast_1d(np.array(v, float))) for a, v in K]; o = K[0][1] * 1.
    for (a, v), (z, u) in zip(K, K[1:]):
        o = o + (u - v) * sm(z, z + w, t)
        if shake and z < t < z + .09: o = o + (u - v) * shake * np.sin((t - z) * 420) * (1 - (t - z) / .09)
    a, u = K[0]; v = K[-1][1]; o = o + (u - v) * sm(.985, 1., t) if K[-1][0] < .98 else o; return tuple(o) if len(o) > 1 else float(o[0])
def fit(t, a, z, n=6): return np.sin((t - a) * 2 * np.pi * n / (z - a)) * np.sin(np.pi * (t - a) / (z - a)) if a < t < z else 0.
def jerk(t, n=6, w=.45): k = np.floor(t * n); return (k + sm(1 - w, 1, t * n - k)) / n
def add(*Q):
    o = {}
    for q in Q:
        for k, v in (q or {}).items(): o[k] = tuple(np.array(o.get(k, (0, 0, 0)), float) + np.array(v, float))
    return o
def creep(b, idle, walk, last, talk=False, frames=(96, 30, 40)):
    """each f(t) -> turns, or (turns, shift); the chains of the body sway along"""
    def wrap(f, k):
        def g(t):
            q = f(t); q, sh = q if isinstance(q, tuple) else (q, (0, 0, 0)); o = {}
            for nm, sw, ph, lag, sp in b.S['chains']:
                for i, n in enumerate(nm): o[n] = tuple(k * s_ * W(t, sp, ph - lag * i + (.25 if j == 0 else 0)) for j, s_ in enumerate(sw))
            return add(o, q), sh
        return g
    o = []
    while len(o) < len(b.bones): o += [n for n in b.bones if n not in o and (b.up[n] is None or b.up[n] in o)]
    b.bones = o; b.anims.update({'idle': (frames[0], wrap(idle, 1.)), 'walk': (frames[1], wrap(walk, 1.4)), 'talk' if talk else 'strike': (frames[2], wrap(last, 1.6))}); return b.finish()
blow = lambda t, a=.40, z=.52, e=.70: (sm(0, a, t) * (1 - sm(a, z, t)), sm(a, z, t) * (1 - sm(e, 1, t)))
def step(t, stride=22, ph=0., drag=0., knee=1.1, names=('legL', 'shinL', 'legR', 'shinR')):
    """two legs; drag: how lame the second is"""
    o = {}
    for i in (0, 1): u = W(t, 1, ph + .5 * i); up = max(0, W(t, 1, ph + .5 * i + .25)); k = 1 - drag * i; o[names[2 * i]] = (-stride * u * k - 8 * up * k, 0, 0); o[names[2 * i + 1]] = (stride * knee * up * k, 0, 0)
    return o
# ---------------------------------------------------------------- the dungeon's light
DARK = dict(amb=(.20, .22, .28), a=((.50, .12, .80), (1.02, .74, .46)), b=((-.75, .55, -.45), (.36, .48, .68)))
NIGHT = ((.018, .020, .034), (.045, .045, .062))
def slabs(p):
    x, z = p[..., 0], p[..., 2]; r = np.floor(z / 34); u = (x + 17 * (r % 2)) / 34; j = np.minimum(np.abs(u - np.round(u)), np.abs(z / 34 - np.round(z / 34))); h = np.sin(np.floor(u) * 12.99 + r * 78.23) * 43758.5; g = (.80 + .20 * (h - np.floor(h))) * np.where(j < .035, .45, 1); lit_ = .55 + .75 / (1 + ((x - 30) ** 2 + (z - 45) ** 2) / 5200); c = np.array([.205, .185, .180]) * (g * lit_)[..., None]
    w = 11 + 5 * np.sin(z * .06) + 4 * np.sin(z * .17 + 1); m = sm(1, .55, np.abs(x + 5 * np.sin(z * .03) + 16) / w) * (.55 + .35 * np.sin(z * .23 + np.sin(x * .3) * 2)); return c * (1 - m[..., None] * np.array([.35, .86, .86]))
def dframed(parts, turn=25, W=200, H=240, k=2, high=.14, close=1.0):
    import fast
    lo, hi = bounds(parts); parts = place(parts, (-(lo[0] + hi[0]) / 2, 0, -(lo[2] + hi[2]) / 2), 0); parts = place(parts, turn=turn); lo, hi = bounds(parts); h, w = hi[1], max(hi[0], -lo[0]) * 2; d = max(h * 1.12, w * 1.08 * H / W) / (2 * np.tan(np.radians(15))) * close + (hi[2] - lo[2]) / 2
    return image(fast.draw(parts, (0, h * .5 + d * high, d), (0, h * .5, 0), W, H, 30, NIGHT, DARK, [(0, 0, max((hi[2] - lo[2]) / 2, w / 4))], slabs), k)
if __name__ == '__main__':
    import time; t = time.time(); I = []
    for i, (kw, ey, sk) in enumerate([(dict(drop=5), None, ASH), (dict(drop=1, grin=1., wide=1.25), 'pin', WAX), (dict(drop=11, teeth=11), 'milk', DROWN), (dict(drop=0, wide=1.35, teeth=13, L=1.2), 'yolk', BRUISE)]):
        b = wild('head'); b.bone('head', 'root', (0, 12, 0)); b.bone('jaw', 'head', (0, 12, 0)); f = Flesh(b, .95, i + 1, 'head'); f.frame((0, 20 + kw['drop'], 0)); sq = (.3, -.5, .15, -.8)[i]; skull_(f, skew=sq, long=(1, 1.1, 1, .9)[i]); jaw_(f, kw['drop'], skew=sq, wide=kw.get('wide', 1)); mouth(f, skew=sq, **kw); [socket(f, s * 3.9, 1.2 + .6 * s * sq, 2.7 + .5 * s * sq, orb_=ey) for s in (-1, 1)]; nose(f, 'flat' if i == 1 else 'gone'); [ear(f, s) for s in (-1, 1)]; folds(f, 6); f.rough(.25, 5); f.done(col=sk); b.finish(); print(b.about(), round(time.time() - t, 1)); I += [dframed(b.parts({}), a, 200, 230, 2) for a in (15, 60)]
    sheet(I, 4).save('../_look/heads.png')
