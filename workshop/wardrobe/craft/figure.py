"""A person of the original's to put other clothes on: the head and hands as they were, and a new body between them, in a plain undershirt and
shorts that are its surface: there's nothing modelled under them. Everything that's put on is measured on this body, so it fits and bends with it.

A place on the body is a part and a number: `torso` by height over the hips (-3 to 10.4), `arm` and `leg` from 0 (shoulder, hip) over 1 (elbow,
knee) to 2 (wrist, ankle), `foot` from 0 (heel) to 1 (tip); `last` is the foot as a shoe has it."""
import numpy as np
from where import *
from body import Body, rot
from paint import Pic, rgb
from source import Q
KEPT = 5_000_000      # face groups from here on have their own normals, the original's
class Figure(Body):
    def __init__(s, name, src, names, aim, root, shape, keep):
        """names: {bone in the source: name here}. shape: {part: [(number, bone, back to front, front, back, side), ...]}. keep: f(figure), puts the head and hands on"""
        super().__init__(name); s.src = src; s.names = names; s.shape = shape; s.crease = 75; s.normals = {}; s.under = []; s.hidden = []; s.hung = []; s.moves = {}
        R = src.rest(aim, root); s.stand = {names[b]: R[b][0] for b in src.bones}
        for b in src.bones: s.bone(names[b], names[src.up[b]] if src.up[b] else None, R[b][1])
        s.root = np.array(root, float); s.span = {'arm': [s.length('armL', 'foreL'), s.length('foreL', 'handL')], 'leg': [s.length('thighL', 'shinL'), s.length('shinL', 'footL')]}; keep(s)
    def length(s, a, b): return np.linalg.norm(s.at[b] - s.at[a])
    # ---- the original's own pieces
    def piece(s, prim, name=None, a=None, where=None, push=0., bone=None, move=None):
        """Triangles of the original's as they are. a: another picture. where: f(corners on their bone (3, 3)) -> whether this one"""
        q = s.src.prims[prim]; name = name or f'own{prim}'
        if name not in s.pics: s.pic(name, q['tex'] if a is None else a, q['wrap'])
        for i in range(0, len(q['P']), 3):
            j = slice(i, i + 3)
            if where and not where(q['P'][j]): continue
            bs = [s.names[b] for b in q['B'][j]]; N = np.array([s.stand[b] @ n for b, n in zip(bs, q['N'][j])]); P = np.array([s.at[b] + s.stand[b] @ p for b, p in zip(bs, q['P'][j])]) + N * push
            if move: P, N = move(P), move(N, True)
            g = KEPT + len(s.normals); s.normals[g] = N; s.tri(s.corners(P, [bone] * 3 if bone else bs), q['U'][j], name, g)
    # ---- the new body
    def row(s, part, u):
        """the body at one place: bone, and how far it is to the front, to the back and to the side; between two known places, what lies between"""
        T = s.shape[part]; k = np.array([t[0] for t in T]); i = int(np.clip(np.searchsorted(k, u) - 1, 0, len(T) - 2)); a, b = T[i], T[i + 1]; f = np.clip((u - a[0]) / (b[0] - a[0]), 0, 1); near = a if f < .5 else b
        if a[1] != b[1]: return near[0], near[1], np.array(near[2:], float)      # across a joint there's nothing between: a corner is on one bone
        return u, a[1], np.array(a[2:], float) * (1 - f) + np.array(b[2:], float) * f
    def places(s, part, lo, hi, extra=()):
        """where a garment from lo to hi needs corners: its ends, and wherever the body has some"""
        o = []
        for u in sorted({lo, hi, *extra, *[t[0] for t in s.shape[part] if min(lo, hi) < t[0] < max(lo, hi)]}):
            u = s.row(part, u)[0]
            if not o or u - o[-1] > 1e-6: o.append(u)
        return o
    def ring(s, part, u, out=0., n=8, bone=None):
        """a ring round the body, `out` away from it (or front, back, side), from the back over the left. Gives the points and their bone. Of arm and leg: the left's"""
        out = np.broadcast_to(np.asarray(out, float), 3) if np.ndim(out) else np.repeat(out, 3)
        if part in ('foot', 'last'): return s.foot(u, out, n, part)
        _, b, (mid, front, back, side) = s.row(part, u); t = np.pi + 2 * np.pi * np.arange(n) / n; c, d = np.cos(t), np.sin(t) * -1
        f = mid + np.where(c > 0, c * (front + out[0]), c * (back + out[1])); w = d * (side + out[2])
        if part in ('torso', 'neck'): return np.stack([w, np.full(n, s.root[1] + u), s.root[2] + f], -1), b
        first = b in ('armL', 'thighL'); ax = s.stand[b][:, 0]; L = s.span[part][0 if first else 1]; at = s.at[b] + ax * L * (u if first else u - 1); F = -s.stand[b][:, 1]; return at + np.outer(f, F) + np.outer(w, s.stand[b][:, 2]), b
    def foot(s, u, out, n, part='foot'):
        T = np.array([t[2:] for t in s.shape[part]], float); k = [t[0] for t in s.shape[part]]; z, w, h = [np.interp(u, k, T[:, i]) for i in range(3)]; ends = (u > .5) * 2 - 1.; z += out[0] * ends * abs(u - .5) * 2; b = 'footL'; ax, S = s.stand[b][:, 0], s.stand[b][:, 2]; t = 2 * np.pi * (np.arange(n) + .5) / n
        x, y = np.sin(t) * -(w + out[2]), np.cos(t); y = np.where(y > 0, np.maximum(y, 0) ** .8 * (h + out[1] - .8) + .8, 0.) if h > .8 else np.where(y > 0, y * (h + out[1]), 0.); y = np.where(np.cos(t) < -.8, 0, np.where(np.cos(t) < 0, .25, y)); return s.at[b] * [1, 0, 1] + np.outer(x, S) + ax * z + np.outer(y, (0, 1, 0)), b
    def flesh(s, part, us, mat, n, both=False, caps=(None, None), tint=1., top=False, out=0.):
        """a part of the body itself; the faces that something put on hides are left out later. top: its picture hangs from the other end. out: how much looser it is at its end"""
        if len(us) < 2: return
        A = []
        def f(b): r = [b.ring(part, u, out * max(0, (i - 1) / (len(us) - 2)) if len(us) > 2 else out * i, n) for i, u in enumerate(us)]; A.append(len(b.F)); b.loft([x[0] for x in r], [x[1] for x in r], mat, caps=caps, tint=tint, uv=(lambda p, i, k, u, v: (u, 1 - v)) if top else (1, 1))
        s.mirrored(f) if both else f(s); A.append(len(s.F))
        for a in ([A[0], (A[0] + A[1]) // 2] if both else [A[0]]):
            for i in range(len(us) - 1): s.under += [(part, min(us[i:i + 2]), max(us[i:i + 2]), a + i * 2 * n + j) for j in range(2 * n)]
            if caps[0]: s.under += [(part, us[0], us[0], a + (len(us) - 1) * 2 * n + j) for j in range(n)]
    def cover(s, part, lo, hi):
        """this much of the body can't be seen any more: it's left out, so that nothing of it can come through"""
        s.hidden.append((part, lo - 1e-3, hi + 1e-3))
    # ---- how it moves
    def move_as(s, name, W, at, loop):
        """W: how each bone of the source stands, frame by frame. On this figure's even pose that's a turn from it"""
        T = {s.names[b]: r @ s.stand[s.names[b]].T for b, r in W.items()}; n = len(at); P = {}
        for b in s.up_first(): u = s.up[b]; P[b] = at if u is None else P[u] + np.einsum('nij,j->ni', T[u], s.at[b] - s.at[u])
        s.moves[name] = dict(T=T, P=P, n=n, at=at, loop=loop)
    def up_first(s): return [b for b in s.bones if b in s.names.values()]
    def finish(s):
        gone = {f for p, a, b, f in s.under if any(p == q and a >= lo and b <= hi for q, lo, hi in s.hidden)}; k = [i for i in range(len(s.F)) if i not in gone]
        s.F, s.T, s.M, s.K = [[x[i] for i in k] for x in (s.F, s.T, s.M, s.K)]; K = np.array(s.K); super().finish()
        for i in np.nonzero((K >= KEPT) & (K < KEPT + len(s.normals)))[0]: s.N[i] = s.normals[int(K[i])]
        for name, m in s.moves.items():
            D = {b: (t if s.up[b] is None else np.einsum('nji,njk->nik', m['T'][s.up[b]], t)) for b, t in m['T'].items()}
            for h in s.hung: D.update(h(m))      # what hangs on them: skirts, capes
            E = {b: Q.from_matrix(d).as_euler('xyz', degrees=True) for b, d in D.items()}; n = m['n']; shift = m['at'] - s.root
            s.anims[name] = (n - 1, lambda t, E=E, shift=shift, n=n: (lambda i: ({b: tuple(e[i]) for b, e in E.items()}, tuple(shift[i])))(int(round(t * (n - 1)))))
        return s
