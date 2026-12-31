"""The field as a net of triangles round the pit that's built, close where one walks and wide where one only looks."""
import json, os, shutil
import numpy as np
from scipy.spatial import Delaunay, cKDTree
from where import ROOT, KEEP
from lands import *
import carve
PIT = os.path.join(KEEP, 'pit')
def snapshot():
    """the pit as it was last built, copied once: Underfield can be made again meanwhile. Delete out/workshop/field/pit for a newer one"""
    if not os.path.exists(os.path.join(PIT, 'level.json')): shutil.copytree(os.path.join(ROOT, 'out', 'worlds', 'underfield', 'places', 'hollow', 'model'), PIT, dirs_exist_ok=True)
    return PIT
def rock():
    """its rock and the grass at its edge: points, corners, and which triangles are that grass"""
    o = {q['name']: q for q in json.load(open(os.path.join(snapshot(), 'level.json'), encoding='utf8'))['objects']}; P, F, n = [], [], 0
    for k in ('hollows', 'plain'): v = np.array(o[k]['verts'], float).reshape(-1, 3); P.append(np.stack([v[:, 0], v[:, 2], -v[:, 1]], 1)); F.append(np.array(o[k]['tris'], int).reshape(-1, 3) + n); n += len(v)
    P, k = np.concatenate(P), len(F[0]); F = np.concatenate(F); _, i, j = np.unique(P.round(1), axis=0, return_index=True, return_inverse=True); V = P[i]; F = j.reshape(-1)[F]; m = V[F].mean(1); up = np.arange(len(F)) >= k; keep = ~up | (rim_d(m[:, 0], m[:, 2]) < 215); return V, F[keep], up[keep]
def reach(x, z):
    """how far beyond the edge there's still land"""
    return 3600 + 5600 * kind(x, z, 'peaks') + 1500 * kind(x, z, 'desert') + 1200 * kind(x, z, 'wood') - 1900 * kind(x, z, 'sea') + 900 * kind(x, z, 'ridge')
def net(V, F):
    r = np.random.default_rng(5); rings = [V[l] for l in pit.rims(V, F)] + ([seat.rim(SEAT)] if SEAT is not None else []); ring = np.concatenate(rings); R2 = [q[:, [0, 2]] for q in rings]; t = cKDTree(ring[:, [0, 2]]); keep = [ring[:, [0, 2]]]
    def add(q, gap):
        q = np.asarray(q, float)[:, :2]; q = q[np.isfinite(q).all(1)]; q = q[~pit.within(q, R2) & (t.query(q)[0] > 70)]; q = q[cKDTree(np.concatenate(keep)).query(q)[0] > gap]; ok = np.ones(len(q), bool)
        for i, j in sorted(cKDTree(q).query_pairs(gap)):
            if ok[i]: ok[j] = False
        keep.append(q[ok])
    if NORTH_ is not None: add(NORTH_.points(), 30)
    for s in (STREAM, SPRING) if STEPS else (STREAM,): add(pit.beside(s, 4), 90); add(pit.beside(s, 80), 140); add(s, 62)
    add(np.concatenate([pit.beside(w, 6) for w in ROADS]), 260)
    if STEPS:
        x = np.arange(-12500, 12500, 130.); [add(np.stack([x, c + o], 1), 90) for c in cliffs(x) for o in (-88, 88)]
    for gap, ok in ((190, lambda x, z: rim_d(x, z) < 500), (260, lambda x, z: (np.abs(edge_d(x, z) + 150) < 520) & (kind(x, z, 'desert') > .4)), (350, lambda x, z: (edge_d(x, z) > -1500) | ((kind(x, z, 'peaks') > .3) & (edge_d(x, z) > -8300))), (560, lambda x, z: edge_d(x, z) > -reach(x, z))):
        g = np.arange(-26000, 26001, gap * .92); X, Z = np.meshgrid(g, g); q = np.stack([X.ravel(), Z.ravel()], 1) + r.uniform(-.34, .34, (X.size, 2)) * gap; add(q[ok(*q.T)], gap * .62)
    X = np.concatenate(keep); at_ = np.cumsum([0] + [len(q) for q in rings]); G = carve.force(X, Delaunay(X).simplices, [(b + i, b + (i + 1) % len(q)) for b, q in zip(at_, rings) for i in range(len(q))]); G = G[~pit.within(X[G].mean(1), R2)]; a, b, c = [X[G[:, i]] for i in range(3)]
    s = (b[:, 0] - a[:, 0]) * (c[:, 1] - a[:, 1]) - (b[:, 1] - a[:, 1]) * (c[:, 0] - a[:, 0]); long_ = np.max([np.hypot(*(p - q).T) for p, q in ((a, b), (b, c), (c, a))], 0); m = X[G].mean(1); G = np.where((s > 0)[:, None], G[:, ::-1], G)[(np.abs(s) > .5) & (long_ < 2300) & (edge_d(*m.T) > -reach(*m.T) - 300)]
    y = ground(X[:, 0], X[:, 1]); y[:len(ring)] = ring[:, 1]; return np.stack([X[:, 0], y, X[:, 1]], 1), G
