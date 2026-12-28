"""What isn't boxes: bodies, chains, hands, teeth. A mesh is a list of (points, normals, triangles, uv per corner, material, tint)."""
from core import *
import mats
from mats import FLESH, BONE, IRON, RUST, BLOOD, expose
def norm(a): return a / np.maximum(np.linalg.norm(a, axis=-1, keepdims=True), 1e-9)
def tube(P, r, sides, mat, uv=(1, 60.), sq=None, caps=True, inward=False, noise=None, tint=1., up=None, phase=0.):
    """a skin round a path. r: one radius or one each, or (n, 2) across and up; uv: turns round it, units along it"""
    P = np.asarray(P, float); n = len(P); r = np.broadcast_to(np.asarray(r, float), (n,)) if np.ndim(r) < 2 else np.asarray(r, float); t = norm(np.gradient(P, axis=0)); up = np.array([0, 1, 0.] if up is None else up); up = up if abs((t @ up)).max() < .97 else np.array([1, 0, 0.]); u = norm(np.cross(up, t)); v = np.cross(t, u); th = np.linspace(0, 2 * np.pi, sides + 1) + phase; rx, ry = (r, r) if r.ndim == 1 else (r[:, 0], r[:, 1])
    N = np.cos(th)[None, :, None] * u[:, None] + np.sin(th)[None, :, None] * v[:, None]; Q = P[:, None] + np.cos(th)[None, :, None] * (u * rx[:, None])[:, None] + np.sin(th)[None, :, None] * (v * ry[:, None])[:, None]
    if noise is not None: Q = Q + N * noise[..., None]
    L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]); F, UV = [], []; id_ = lambda i, j: i * (sides + 1) + j; U = lambda i, j: (j / sides * uv[0], L[i] / uv[1])
    for i in range(n - 1):
        for j in range(sides):
            a, b, c, d = (i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)
            for tr in ((a, b, c), (a, c, d)): tr = tr[::-1] if inward else tr; F.append([id_(*x) for x in tr]); UV.append([U(*x) for x in tr])
    V = Q.reshape(-1, 3); NN = N.reshape(-1, 3) * (-1 if inward else 1)
    if caps and not inward:
        for i, s in ((0, -1), (n - 1, 1)):
            k = len(V); V = np.concatenate([V, P[i:i + 1]]); NN = np.concatenate([NN, s * t[i:i + 1]])
            for j in range(sides): a, b = id_(i, j), id_(i, j + 1); F.append([k, a, b] if s > 0 else [k, b, a]); UV.append([(.5, .5), (.5, .4), (.6, .5)])
    return [(V, NN, np.array(F), np.array(UV, float), mat, tint)]
def card(c, w, h, turn, mat, uv=(0, 0, 1, 1), tint=1., n=None):
    """an upright picture; c: the middle of its top"""
    c = np.asarray(c, float); d = np.array([np.cos(turn), 0, np.sin(turn)]) * w / 2; N = np.array([-np.sin(turn), 0, np.cos(turn)]) if n is None else np.array(n, float); V = np.array([c - d, c + d, c + d - [0, h, 0], c - d - [0, h, 0]]); u0, v0, u1, v1 = uv
    return [(V, np.broadcast_to(N, (4, 3)), np.array([[0, 1, 2], [0, 2, 3]]), np.array([[(u0, v0), (u1, v0), (u1, v1)], [(u0, v0), (u1, v1), (u0, v1)]], float), mat, tint)]
def quad(P, uv, mat, tint=1.):
    P = np.asarray(P, float); N = norm(np.cross(P[1] - P[0], P[2] - P[0])); uv = np.asarray(uv, float); return [(P, np.broadcast_to(N, (4, 3)), np.array([[0, 1, 2], [0, 2, 3]]), np.array([uv[[0, 1, 2]], uv[[0, 2, 3]]]), mat, tint)]
def block(x0, y0, z0, x1, y1, z1, mat, per=48., tint=1.):
    o = []; b = np.array([x0, y0, z0, x1, y1, z1], float)
    for ax in range(3):
        a, c = AX[ax]
        for s in (-1, 1):
            P = np.zeros((4, 3)); P[:, ax] = b[ax + 3] if s > 0 else b[ax]; P[:, a] = [b[a], b[a + 3], b[a + 3], b[a]]; P[:, c] = [b[c], b[c], b[c + 3], b[c + 3]]; uv = np.stack([P[:, a] / per, -P[:, c] / per], -1); N = np.zeros(3); N[ax] = s
            if np.dot(np.cross(P[1] - P[0], P[2] - P[0]), N) < 0: P = P[::-1]; uv = uv[::-1]
            o += quad(P, uv, mat, tint)
    return o
def chain(x, z, y0, y1, w=7.): return [m for a in (.6, .6 + np.pi / 2) for m in card((x, y1, z), w, y1 - y0, a, 'chain', (0, 0, 1, (y1 - y0) / (w * 4)))]
def move(ms, at=(0, 0, 0), turn=0., s=1.):
    c, q = np.cos(turn), np.sin(turn); M = np.array([[c, 0, q], [0, 1, 0], [-q, 0, c]]); return [(np.asarray(V) * s @ M.T + np.array(at), np.asarray(N) @ M.T, F, U, m, t) for V, N, F, U, m, t in ms]
def bundle(r, L=92., w=15.):
    """something the size of a person, wrapped and tied; hangs from 0 down"""
    y = np.array([0, 3, 7, 13, 19, 24, 30, 38, 50, 62, 74, 84, 90, L]); k = np.array([.12, .30, .52, .58, .46, .62, .98, 1.02, .92, .84, .62, .52, .50, .22]) * w; x = 1.5 * np.sin(y / 16 + r.uniform(0, 6)); P = np.stack([x, -y, .8 * np.cos(y / 13)], -1); s = 10; n = r.normal(0, .6, (len(y), s + 1)); n[:, -1] = n[:, 0]
    o = tube(P, np.stack([k, k * .78], -1), s, 'cloth', (2, 48.), noise=n)
    for d in (22, 44, 64, 86): i = np.interp(d, y, k); o += tube([(np.interp(d, y, x), -d + 1.6, 0), (np.interp(d, y, x), -d - 1.6, 0)], np.array([[i + 1.3, i * .8 + 1.3]] * 2), 8, 'rope', (3, 10.), caps=False)
    return o
def arm(r, L=46., reach=0., curl=.5):
    """an arm out of the ground, its hand open; stands on 0"""
    y = np.linspace(-26, L, 7); P = np.stack([4 * np.sin(y / 26), y, reach * np.clip(y / L, 0, 1) ** 2], -1); o = tube(P, np.interp(y, [-26, 0, L * .45, L * .8, L], [5.2, 5., 4., 2.7, 3.]), 7, 'skin', (1, 40.)); w = P[-1]
    o += tube([w, w + [0, 4, .5], w + [0, 9, 1], w + [0, 11, 1.4]], np.array([[2.8, 2.2], [4.6, 2.1], [4.7, 1.9], [3.6, 1.5]]), 7, 'skin', (1, 40.))
    for i, (x, l, a) in enumerate(((-3.6, 11, -.32), (-1.3, 14, -.09), (1.2, 13.4, .12), (3.5, 10.5, .36), (4.4, 9, 1.05))):
        b = w + [x, 10 if i < 4 else 3.5, 1.2]; d = np.array([np.sin(a), np.cos(a), .1]); c = curl * r.uniform(.6, 1.3); p1 = b + d * l * .45; d2 = norm(d + [0, 0, c * .8]); p2 = p1 + d2 * l * .33; d3 = norm(d2 + [0, -c * .5, c]); p3 = p2 + d3 * l * .32; o += tube([b - d * 2, p1, p2, p3], [1.35, 1.2, 1., .45], 5, 'skin', (1, 40.))
    return o
def cage(R=22., H=74., s=10):
    o = []; th = np.linspace(0, 2 * np.pi, s + 1); p = lambda j, y: (R * np.cos(th[j]), y, R * np.sin(th[j]))
    for j in range(s): o += quad([p(j, 0), p(j + 1, 0), p(j + 1, -H), p(j, -H)], [(j / s * 4, 0), ((j + 1) / s * 4, 0), ((j + 1) / s * 4, 1), (j / s * 4, 1)], 'bars')
    for y, k in ((0, 1.03), (-H * .5, 1.03), (-H, 1.05)): o += tube([(0, y + 2, 0), (0, y - 2, 0)], R * k, s, 'iron', (3, 20.), caps=False)
    o += tube([(0, 16, 0), (0, 2, 0)], [2, R], s, 'iron', (3, 30.)); o += tube([(0, -H, 0), (0, -H - 3, 0)], R, s, 'iron', (3, 30.)); return o
def lump(r, R, sides=9, rings=7, mat='flesh', flat=.7, rough=.16):
    a = np.linspace(.02, np.pi - .02, rings); n = r.normal(0, R * rough, (rings, sides + 1)); n[:, -1] = n[:, 0]; n[0] = n[-1] = 0; return tube(np.stack([0 * a, np.cos(a) * R * flat, 0 * a], -1)[::-1], (np.sin(a) * R)[::-1], sides, mat, (2, 40.), noise=n, caps=False)
def ball(R, mat='eye', n=14):
    """the iris looks to -z (north): u, v are a flat picture seen from there, the back is only white"""
    a = np.linspace(.001, np.pi - .001, n); th = np.linspace(0, 2 * np.pi, n + 1); V = np.array([[(np.sin(p) * np.cos(t) * R, np.sin(p) * np.sin(t) * R, -np.cos(p) * R) for t in th] for p in a]); N = V / R; uv = lambda i, j: (.5 + .5 * a[i] / np.pi * np.cos(th[j]), .5 - .5 * a[i] / np.pi * np.sin(th[j])); F, U = [], []
    for i in range(n - 1):
        for j in range(n):
            for tr in (((i, j), (i + 1, j + 1), (i, j + 1)), ((i, j), (i + 1, j), (i + 1, j + 1))):
                q = [V[x] for x in tr]
                if np.dot(np.cross(q[1] - q[0], q[2] - q[0]), N[tr[1]]) < 0: tr = tr[::-1]
                F.append([x[0] * (n + 1) + x[1] for x in tr]); U.append([uv(*x) for x in tr])
    return [(V.reshape(-1, 3), N.reshape(-1, 3), np.array(F), np.array(U), mat, 1.)]
def tooth(at, d, L, w, th=.6, mat='tooth', turn=0.):
    """broad and blunt, as a person's: at: where it leaves the gum"""
    at, d = np.array(at, float), norm(np.array(d, float)); h = np.array([-.25, .0, .35, .7, .9, 1.0]); k = np.array([.62, .70, .92, 1., .86, .42]); f = np.array([1., 1., .95, .75, .5, .2]); return tube([at + d * L * x for x in h], np.stack([w * k, w * th * f], -1), 8, mat, (1, L * 1.25), up=(np.cos(turn), 0, np.sin(turn)) if abs(d[1]) > .5 else (0, 1, 0))
def rotten(m, at, d, L, r, how=1.):
    """a tooth, black and bloody where it leaves the gum, in streaks"""
    V, N, F, U, mat, t = m; at, d = np.array(at, float), norm(np.array(d, float)); h = (V - at) @ d / L; e = np.cross(d, [.31, .77, .55]); e = norm(e); an = np.arctan2((V - at) @ np.cross(d, e), (V - at) @ e); st = .13 * np.sin(an * 2 + r.uniform(0, 6)) + .09 * np.sin(an * 5 + r.uniform(0, 6)); a = sm(.52, .10, h + st) * how; b = sm(.86, .30, h + 1.6 * st) * how * r.uniform(.4, 1.); C = np.ones((len(V), 3)) * np.broadcast_to(np.array(t, float), (3,)) if np.ndim(t) else np.full((len(V), 3), float(t)); C = C * (1 - b[:, None] * np.array([.38, .62, .70])); C = C * (1 - a[:, None] * np.array([.86, .93, .93])); return V, N, F, U, mat, C
def collar(at, d, L, w, r, turn=0., th=.62):
    """the gum that has crept up one tooth, higher here, lower there"""
    at, d = np.array(at, float), norm(np.array(d, float)); H = L * r.uniform(.16, .26); q = np.array([-.30, .05, .40, .75, 1.0]); k = np.array([1.30, 1.42, 1.36, 1.18, .98]) * r.uniform(.94, 1.12); n = r.normal(0, w * .09, (5, 10)); n[:, -1] = n[:, 0]
    m = tube([at + d * H * x for x in q], np.stack([w * k, w * th * k * 1.12], -1), 9, 'gum', (1, 26.), up=(np.cos(turn), .01, np.sin(turn)), noise=n, caps=False)[0]; V = m[0].copy(); lift = np.interp(np.arange(10), np.arange(0, 10, 1.8), r.uniform(-.55, .85, 6)); lift[-1] = lift[0]
    for i, g in ((3, .6), (4, 1.)): V[i * 10:(i + 1) * 10] += np.outer(lift * H * g, d)
    C = np.repeat(np.array([[.50, .40, .38], [.62, .50, .48], [.62, .46, .44], [.34, .20, .19], [.09, .04, .04]]), 10, 0); return [(V, *m[1:5], C)]
def gumline(R, r, band=True):
    """R: teeth of one row in order, (at, d, L, w, turn): the ridge they stand in, and what's grown up round each"""
    o = [];
    if len(R) > 2 and band:
        P = []
        for i, (at, d, L, w, _) in enumerate(R):
            at, d = np.array(at, float), norm(np.array(d, float)); P.append(at - d * w * .95)
            if i < len(R) - 1: b, e = np.array(R[i + 1][0], float), norm(np.array(R[i + 1][1], float)); P.append((at + b) / 2 - (d + e) * w * .10)      # between two teeth it reaches lower
        P = np.array(P); w = np.mean([x[3] for x in R]); rad = np.where(np.arange(len(P)) % 2, .95, 1.28) * w * r.uniform(.9, 1.15, len(P)); n = r.normal(0, w * .13, (len(P), 9)); n[:, -1] = n[:, 0]; m = tube(P, rad, 8, 'gum', (1, 30.), noise=n)[0]; C = np.ones((len(m[0]), 3)) * r.uniform(.55, 1.1, (len(m[0]), 1)); o.append((*m[:5], C))
    for at, d, L, w, turn in R: o += collar(at, d, L, w, r, turn)
    return o
def strings(U_, D_, r, n=4, k=1.):
    """what still hangs between an upper row and a lower one"""
    o = []
    for _ in range(n):
        a, b = U_[r.integers(len(U_))], D_[r.integers(len(D_))]; p = np.array(a[0]) + norm(np.array(a[1])) * a[2] * r.uniform(.3, .95); q = np.array(b[0]) + norm(np.array(b[1])) * b[2] * r.uniform(.3, .95); s = np.linspace(0, 1, 6)[:, None]; w = r.uniform(.5, 1.) * k; o += tube(p + (q - p) * s + r.normal(0, 1.2 * k, 3) * np.sin(np.pi * s), w * np.array([1.8, .8, .6, .5, .7, 1.6]), 5, 'gum', (1, 30.), tint=.5)
    for a in U_:        # and what drips
        if r.uniform() < .35: p = np.array(a[0]) + norm(np.array(a[1])) * a[2] * .96; L = r.uniform(6, 22) * k; o += tube([p, p - [0, L * .6, 0], p - [0, L * .92, 0], p - [0, L, 0]], np.array([.8, .4, .9, .3]) * k, 5, 'gum', (1, 30.), tint=.55)
    return o
def candle_(s=1.):
    r = np.random.default_rng(4); n = r.normal(0, .3, (5, 8)); n[:, -1] = n[:, 0]; return tube([(0, 0, 0), (0, 1.5 * s, 0), (0, 3 * s, 0), (0, 11 * s, 0), (0, 13 * s, 0)], np.array([6, 4.6, 3., 2.7, 2.2]) * s, 7, 'wax', (1, 20.), noise=n * s)
