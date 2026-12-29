"""A creature: bones, corners each on one bone (as the original's: a joint is skin stretched between two bones), pictures, and how it moves.
y up, it looks towards +z, its left is +x. Units are the game's: adult Link is 60 tall."""
import numpy as np
from view import *
def V(*a): return np.array(a, float)
def rot(rx=0, ry=0, rz=0):
    x, y, z = np.radians([rx, ry, rz]); cx, sx, cy, sy, cz, sz = np.cos(x), np.sin(x), np.cos(y), np.sin(y), np.cos(z), np.sin(z)
    return np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]]) @ np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]]) @ np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
class Body:
    def __init__(s, name): s.name = name; s.bones = []; s.at = {}; s.up = {}; s.P, s.B, s.C, s.F, s.T, s.M, s.K = [], [], [], [], [], [], []; s.pics = {}; s.anims = {}; s.n = 0; s.crease = 62
    def bone(s, name, parent, at): assert name not in s.up, f'two bones called {name}'; s.bones.append(name); s.up[name] = parent; s.at[name] = V(*at)
    def pic(s, name, a, wrap='repeat', two=False, lit=True): s.pics[name] = dict(a=np.dstack([a, np.ones(a.shape[:2])]) if a.shape[2] == 3 else a, wrap=wrap, two=two, lit=lit)
    def corners(s, P, bone, tint=1.):
        P = np.atleast_2d(np.asarray(P, float)); i = s.n; s.n += len(P); s.P += list(P); s.B += [bone] * len(P) if isinstance(bone, str) else list(bone); t = np.asarray(tint, float); s.C += list(np.broadcast_to(t if t.ndim == 2 else np.broadcast_to(t, 3), (len(P), 3))); return np.arange(i, i + len(P))
    def tri(s, a, uv, mat, group=0): s.F.append(tuple(a)); s.T.append(np.array(uv, float)); s.M.append(mat); s.K.append(group)
    def quad(s, a, uv, mat, group=0): s.tri((a[0], a[1], a[2]), (uv[0], uv[1], uv[2]), mat, group); s.tri((a[0], a[2], a[3]), (uv[0], uv[2], uv[3]), mat, group)
    def loft(s, rings, bones, mat, uv=(1, 1), caps=(None, None), tint=1., closed=True, vs=None, group=None, u0=0., flip=False):
        """rings (r, n, 3) joined one to the next, seen from outside. mat: a name, or f(ring, side). uv: repeats round and along, or f(point, ring, side, u, v)"""
        R = np.asarray(rings, float); r, n = R.shape[:2]; bones = [bones] * r if isinstance(bones, str) else list(bones); g = group if group is not None else len(s.F) + 1; mid = R.mean(1); m = n if closed else n - 1
        t = np.asarray(tint, float); t = np.broadcast_to(t[:, None] if t.ndim == 1 and len(t) == r and (r != 3 or isinstance(tint, list)) else t, (r, 3)) if t.ndim < 2 else t
        ids = [s.corners(R[i], bones[i], t[i]) for i in range(r)]
        if vs is None: L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(mid, axis=0), axis=1) + np.abs(np.diff(np.linalg.norm(R - mid[:, None], axis=2).mean(1))) * .6)]); vs = L / max(L[-1], 1e-9)
        # which way is out
        vol = 0
        for i in range(r - 1):
            for k in range(m): a, b, c, d = R[i, k], R[i, (k + 1) % n], R[i + 1, (k + 1) % n], R[i + 1, k]; vol += np.dot(np.cross(c - a, d - b), (a + b + c + d) / 4 - (mid[i] + mid[i + 1]) / 2)
        out = (vol > 0) != flip
        def tx(i, k): u, v = u0 + k / m, vs[i]; return uv(R[i, k % n], i, k, u, v) if callable(uv) else (u * uv[0], v * uv[1])
        for i in range(r - 1):
            for k in range(m):
                q = [(i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k)]; M = mat(i, k) if callable(mat) else mat
                if M is None: continue
                if not out: q = q[::-1]
                a = [ids[x][y % n] for x, y in q]; w = [tx(x, y) for x, y in q]
                if np.linalg.norm(R[i, k] - R[i, (k + 1) % n]) < 1e-6 or np.linalg.norm(R[i + 1, k] - R[i + 1, (k + 1) % n]) < 1e-6:   # a point: one triangle
                    j = [z for z in range(4)]; top = np.linalg.norm(R[i, k] - R[i, (k + 1) % n]) < 1e-6; drop = [z for z in j if q[z] == ((i, k + 1) if top else (i + 1, k + 1))][0]; j.remove(drop); s.tri([a[z] for z in j], [w[z] for z in j], M, g)
                else: s.quad(a, w, M, g)
        for e, c in zip((0, r - 1), caps):
            if c is None: continue
            name, push = c if isinstance(c, tuple) else (c, 0); d = mid[e] - mid[1 if e == 0 else r - 2]; d = d / (np.linalg.norm(d) + 1e-9); p = s.corners(mid[e] + d * push, bones[e], t[e])[0]; ax = R[e] - mid[e]; big = np.linalg.norm(ax, axis=1).max() + 1e-9; X = ax[0] / (np.linalg.norm(ax[0]) + 1e-9); Y = np.cross(d, X)
            for k in range(m):
                a = [ids[e][k], ids[e][(k + 1) % n], p]; w = [(.5 + ax[z] @ X / big / 2, .5 + ax[z] @ Y / big / 2) for z in (k, (k + 1) % n)] + [(.5, .5)]; nn = np.cross(R[e, (k + 1) % n] - R[e, k], mid[e] + d * push - R[e, k])
                if nn @ d < 0: a = a[::-1]; w = w[::-1]
                s.tri(a, w, name, g if push else g + 100000)
        return ids
    def tube(s, path, radii, bones, mat, n=6, up=(0, 0, 1), shape=None, phase=0., **k):
        """along a path; radii: one, (side, up) or one of these for each point. shape: how far out at each of the n corners"""
        p = np.asarray(path, float); r = len(p); t = np.gradient(p, axis=0); t /= np.linalg.norm(t, axis=1)[:, None] + 1e-9; out = []; rr = [np.broadcast_to(np.asarray(q, float), 2) for q in (radii if isinstance(radii, (list, tuple, np.ndarray)) and len(radii) == r and not (r == 2 and np.isscalar(radii[0]) and False) else [radii] * r)]
        a = 2 * np.pi * (np.arange(n) + phase) / n; sh = np.ones(n) if shape is None else np.asarray(shape, float)
        for i in range(r):
            x = np.cross(np.array(up, float), t[i]); x /= np.linalg.norm(x) + 1e-9; y = np.cross(t[i], x); out.append(p[i] + np.outer(np.cos(a) * rr[i][0] * sh, x) + np.outer(np.sin(a) * rr[i][1] * sh, y))
        return s.loft(out, bones, mat, **k)
    def box(s, at, size, bone, mat, turn=(0, 0, 0), uv=None, taper=(1, 1), tint=1., faces=None):
        """at: its middle. taper: how much narrower and shallower the top is. faces: other pictures for 'front back left right top bottom'"""
        w, h, d = np.array(size) / 2; tx, tz = taper; Q = np.array([[-w, -h, d], [w, -h, d], [w * tx, h, d * tz], [-w * tx, h, d * tz], [-w, -h, -d], [w, -h, -d], [w * tx, h, -d * tz], [-w * tx, h, -d * tz]]) @ rot(*turn).T + np.array(at, float)
        for nm, q in dict(front=(0, 1, 2, 3), back=(5, 4, 7, 6), left=(1, 5, 6, 2), right=(4, 0, 3, 7), top=(3, 2, 6, 7), bottom=(4, 5, 1, 0)).items():
            m = (faces or {}).get(nm, mat)
            if m: s.quad(s.corners(Q[list(q)], bone, tint), uv or ((0, 1), (1, 1), (1, 0), (0, 0)), m, len(s.F) + 1)
    def card(s, at, ax, ay, bone, mat, uv=((0, 1), (1, 1), (1, 0), (0, 0)), tint=1.): at, ax, ay = V(*at), V(*ax) / 2, V(*ay); s.quad(s.corners([at - ax, at + ax, at + ax + ay, at - ax + ay], bone, tint), uv, mat, len(s.F) + 1)
    def mirrored(s, f, mark='L', other='R'):
        """what f(body) makes on the left (+x), and the same on the right"""
        a, b = s.n, len(s.F); f(s); n = s.n; m = len(s.F); 
        for i in range(a, n): p = s.P[i].copy(); p[0] *= -1; s.P.append(p); s.B.append(s.B[i][:-1] + other if s.B[i].endswith(mark) else s.B[i]); s.C.append(s.C[i])
        s.n = len(s.P)
        for i in range(b, m): F = s.F[i]; s.F.append(tuple(z - a + n for z in F[::-1])); s.T.append(s.T[i][::-1]); s.M.append(s.M[i]); s.K.append(s.K[i] + 1000000)
    # ---- done
    def finish(s):
        P, F = np.array(s.P), np.array(s.F); s.P, s.F, s.C, s.T = P, F, np.array(s.C), np.array(s.T); nf = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]]); un = nf / (np.linalg.norm(nf, axis=1)[:, None] + 1e-12); key = {}; s.N = np.zeros((len(F), 3, 3)); c = np.cos(np.radians(s.crease))
        for f in range(len(F)):
            for k in range(3): key.setdefault((s.K[f],) + tuple(np.round(P[F[f, k]], 2)), []).append(f)
        for f in range(len(F)):
            for k in range(3): o = np.array(key[(s.K[f],) + tuple(np.round(P[F[f, k]], 2))]); w = o[un[o] @ un[f] > c]; q = nf[w].sum(0) if len(w) else un[f]; s.N[f, k] = q / (np.linalg.norm(q) + 1e-12)
        s.ix = {b: i for i, b in enumerate(s.bones)}; s.b = np.array([s.ix[b] for b in s.B]); s.M = np.array(s.M); return s
    def grime(s, f):
        """f(P) -> how light each corner is: the painted shade"""
        s.C = [np.clip(c * np.asarray(f(p)), 0, 1.0) for p, c in zip(s.P, s.C)]
    def matrices(s, turns=None, shift=(0, 0, 0)):
        o = {}
        for b in s.bones:
            u = s.up[b]; R = rot(*(turns or {}).get(b, (0, 0, 0)))
            if u is None: o[b] = (R, s.at[b] + np.array(shift, float))
            else: Ru, tu = o[u]; o[b] = (Ru @ R, tu + Ru @ (s.at[b] - s.at[u]))
        return o
    def parts(s, turns=None, shift=(0, 0, 0)):
        m = s.matrices(turns, shift); R = np.array([m[b][0] for b in s.bones]); t = np.array([m[b][1] for b in s.bones]); a = np.array([s.at[b] for b in s.bones]); P = np.einsum('nij,nj->ni', R[s.b], s.P - a[s.b]) + t[s.b]; out = []
        for M in s.pics:
            f = np.nonzero(s.M == M)[0]
            if not len(f): continue
            i = s.F[f].ravel(); p = s.pics[M]; N = np.einsum('nij,nj->ni', R[s.b[i]], s.N[f].reshape(-1, 3)); out.append(dict(P=P[i], N=N, C=s.C[i], U=s.T[f].reshape(-1, 2), F=np.arange(len(i)).reshape(-1, 3), tex=p['a'], wrap=p['wrap'], two=p['two'], lit=p['lit']))
        return out
    def move(s, name, t): f = s.anims[name][1](t); return s.parts(*f) if isinstance(f, tuple) else s.parts(f)
    def about(s): return f"{s.name}: {len(s.F)} triangles, {len(s.bones)} bones, {len(s.pics)} pictures"
def outline(half, y, z0=0.):
    """a level ring from half an outline, front to back: [(x, z), ...] on the left side; its first and last lie on the middle"""
    h = np.array(half, float); o = np.concatenate([h, h[-2:0:-1] * [-1, 1]]); return np.stack([o[:, 0], np.full(len(o), y), o[:, 1] + z0], -1)
