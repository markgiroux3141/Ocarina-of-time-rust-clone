"""Things that hover, and walkers without room: python workshop/craft/stands.py WORLD [PLACE ...]

It reads what the game reads (level.json, place.json) and says two things.

What hovers: the feet of something that ought to stand on the ground, and don't reach it. On sloping ground that's easily done:
two of a barrel's feet touch and the other two are in the air. A foot is the lowest point of a part, where nothing else of the same thing
goes lower close by. In the air means MORE than 2 and less than 40 units above the ground; what's higher hangs there on purpose.

Who hasn't got room: whoever walks along a path, as wide and as high as he looks, not as his collision says. What stands in his way, or
where the ground is missing under him, is where he gets stuck, or walks through a post."""
import glob, json, os, struct, sys
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
MORE, MOST, CLOSE = 2., 40., 45.          # hovering from there, to there; how near a lower foot must be
def tris(j):
    """every triangle there is: its corners (x east, y up, z south), whether it's seen, whether it's walked on or bumped into, whose it is"""
    V, seen, solid, who = [], [], [], []
    for i, o in enumerate(j['objects']):
        v = np.array(o['verts'], float).reshape(-1, 3); v = np.stack([v[:, 0], v[:, 2], -v[:, 1]], -1); t = np.array(o['tris'], int).reshape(-1, 3)
        if len(t): V.append(v[t]); m = np.array(o['material'], int); seen.append((m >= 0) & (o.get('render', True) is not False)); solid.append(np.array(o['surface'], int) >= 0 if 'surface' in o else np.zeros(len(t), bool)); who.append(np.full(len(t), i))
    return [np.concatenate(a) for a in (V, seen, solid, who)] + [[o['name'] for o in j['objects']]]
def parts(V):
    """which connected surface each triangle belongs to"""
    q = np.round(V.reshape(-1, 3) * 20).astype(np.int64); _, k = np.unique(q, axis=0, return_inverse=True); k = k.reshape(-1, 3); n = k.max() + 1; a = np.concatenate([k[:, 0], k[:, 1]]); b = np.concatenate([k[:, 1], k[:, 2]]); return connected_components(coo_matrix((np.ones(len(a)), (a, b)), (n, n)), directed=False)[1][k[:, 0]]
class Ground:
    """how high it is somewhere, next below a point"""
    def __init__(s, V, cell=80.):
        N = np.cross(V[:, 1] - V[:, 0], V[:, 2] - V[:, 0]); up = N[:, 1] / np.maximum(np.linalg.norm(N, axis=1), 1e-9) > .5; V, N = V[up], N[up]; p = parts(V) if len(V) else np.zeros(0, int); a = np.bincount(p, np.linalg.norm(N, axis=1) / 2) if len(V) else np.zeros(1); k = a[p] > 15000 if len(V) else p.astype(bool); s.V, s.cell, s.at = V[k], cell, {}
        lo, hi = np.floor(s.V[:, :, [0, 2]].min(1) / cell).astype(int), np.floor(s.V[:, :, [0, 2]].max(1) / cell).astype(int)
        for i in range(len(s.V)):
            for x in range(lo[i, 0], hi[i, 0] + 1):
                for z in range(lo[i, 1], hi[i, 1] + 1): s.at.setdefault((x, z), []).append(i)
        s.at = {k: np.array(v) for k, v in s.at.items()}
    def under(s, P, over=12.):
        """over: how far the point may be sunk into it"""
        out = np.full(len(P), -np.inf); c = np.floor(P[:, [0, 2]] / s.cell).astype(int)
        for key in {tuple(k) for k in c}:
            if key not in s.at: continue
            me = np.flatnonzero((c == key).all(1)); T = s.V[s.at[key]]; A, B, C = T[:, 0], T[:, 1], T[:, 2]; d = (B[:, 2] - C[:, 2]) * (A[:, 0] - C[:, 0]) + (C[:, 0] - B[:, 0]) * (A[:, 2] - C[:, 2])
            for part in np.array_split(me, len(me) // 2000 + 1):
                p = P[part]; x, z = p[:, 0:1] - C[:, 0], p[:, 2:3] - C[:, 2]; u = ((B[:, 2] - C[:, 2]) * x + (C[:, 0] - B[:, 0]) * z) / d; v = ((C[:, 2] - A[:, 2]) * x + (A[:, 0] - C[:, 0]) * z) / d; y = u * A[:, 1] + v * B[:, 1] + (1 - u - v) * C[:, 1]; ok = (u > -.002) & (v > -.002) & (u + v < 1.002) & (y < p[:, 1:2] + over); out[part] = np.where(ok, y, -np.inf).max(1)
        return out
def split(j):
    V, seen, solid, who, names = tris(j); k = solid & ~np.isin(who, [i for i, n in enumerate(names) if n == 'boxes']); g = Ground(V[k]); T = V[seen]; W = who[seen]; p = parts(T); lo = np.full((p.max() + 1, 3), np.inf); hi = -lo; np.minimum.at(lo, p, T.min(1)); np.maximum.at(hi, p, T.max(1)); land = np.zeros(len(lo), bool)
    size = np.bincount(p, np.linalg.norm(np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]), axis=1) / 2); land = (size > 250000) | ((hi - lo)[:, [0, 2]].max(1) > 700); keep = ~land[p]; return g, T[keep], p[keep], W[keep], names, lo, hi, land
def things(lo, hi, land):
    """parts that touch are one thing"""
    ids = np.flatnonzero(~land); o = ids[np.argsort(lo[ids, 0])]; L, H = lo[o] - .6, hi[o] + .6; a, b = [], []; end = np.searchsorted(L[:, 0], H[:, 0], 'right')
    for i in range(len(o)):
        s = slice(i + 1, end[i]); t = i + 1 + np.flatnonzero((L[s, 1] < H[i, 1]) & (H[s, 1] > L[i, 1]) & (L[s, 2] < H[i, 2]) & (H[s, 2] > L[i, 2])); a.append(np.full(len(t), i)); b.append(t)
    a, b = np.concatenate(a), np.concatenate(b); c = connected_components(coo_matrix((np.ones(len(a)), (a, b)), (len(o),) * 2), directed=False)[1]; out = np.full(len(lo), -1); out[o] = c; return out
def hovering(j):
    """where a foot is in the air: (x, y, z), how far, how large the part is, whose"""
    g, T, p, W, names, lo, hi, land = split(j)
    if not len(T): return [], g, T
    th = things(lo, hi, land); P = T.reshape(-1, 3); part = np.repeat(p, 3); q, first = np.unique(np.round(np.c_[P, part], 1), axis=0, return_index=True); P, part, who = P[first], part[first], np.repeat(W, 3)[first]; low = P[:, 1] < lo[part, 1] + 1.; near = P[:, 1] < lo[part, 1] + 60
    F, fp, fw = P[low], part[low], who[low]; gap = F[:, 1] - g.under(F); k = (gap > MORE) & (gap < MOST); F, fp, fw, gap = F[k], fp[k], fw[k], gap[k]; from scipy.spatial import cKDTree; A, B_, C = T[:, 0], T[:, 1], T[:, 2]; d3 = (B_[:, 2] - C[:, 2]) * (A[:, 0] - C[:, 0]) + (C[:, 0] - B_[:, 0]) * (A[:, 2] - C[:, 2]); flat = np.abs(d3) > 1e-3; t = cKDTree(P[:, [0, 2]]); bad = {}
    for f, i, w, d in zip(F, fp, fw, gap):
        n = np.array(t.query_ball_point(f[[0, 2]], CLOSE)); n = n[th[part[n]] == th[i]]
        if (P[n, 1] < f[1] - 1.).any(): continue
        if (hi[i] - lo[i])[[0, 2]].min() > 40:          # a pine's branches, a platform: it's held up from inside, or from below
            a = np.array(t.query_ball_point((lo[i] + hi[i])[[0, 2]] / 2, float(np.linalg.norm((hi[i] - lo[i])[[0, 2]])) / 2)); a = a[(th[part[a]] == th[i]) & (part[a] != i)]
            if ((P[a, 1] < f[1] - 6.) & (P[a][:, [0, 2]] > lo[i][[0, 2]]).all(1) & (P[a][:, [0, 2]] < hi[i][[0, 2]]).all(1)).any(): continue
        x, z = f[0] - C[flat, 0], f[2] - C[flat, 2]; q = flat; u = ((B_[q, 2] - C[q, 2]) * x + (C[q, 0] - B_[q, 0]) * z) / d3[q]; v = ((C[q, 2] - A[q, 2]) * x + (A[q, 0] - C[q, 0]) * z) / d3[q]; y = u * A[q, 1] + v * B_[q, 1] + (1 - u - v) * C[q, 1]
        if ((u >= 0) & (v >= 0) & (u + v <= 1) & (np.abs(y - f[1] - .5) < 3.) & (p[q] != i)).any(): continue          # it stands on something else
        if i not in bad or d > bad[i][1]: bad[i] = (f, d, float((hi[i] - lo[i]).max()), names[w])
    return sorted(bad.values(), key=lambda b: -b[1]), g, T
def size(path):
    """how wide, how high and how long somebody is, from his model's file"""
    b = open(path, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; j = json.loads(b[20:20 + n]); A = [j['accessors'][p['attributes']['POSITION']] for m in j['meshes'] for p in m['primitives']]; lo, hi = np.min([a['min'] for a in A], 0), np.max([a['max'] for a in A], 0); return lo, hi
def walkers(world, place, g, T):
    d = json.load(open(os.path.join(world, 'places', place, 'place.json'))); out = []; M = T.reshape(-1, 3, 3); others = [(t, t['settings']['radius']) for t in d['things'] if t.get('settings', {}).get('radius', 0) > 8 and not t['settings'].get('path')]
    for t in d['things']:
        s = t.get('settings', {}); way = d.get('paths', {}).get(s.get('path')); f = os.path.join(world, 'models', str(s.get('model', '')).split('/')[-1] + '.glb')
        if not way or not os.path.exists(f): continue
        k = s.get('scale', .01) * 100; lo, hi = [a * k for a in size(f)]; wide = max(-lo[0], hi[0]) - 2; high = hi[1]; way = np.array(way, float); L = []; met = set()
        for a, b in zip(way, np.roll(way, -1, 0)): n = max(1, int(np.linalg.norm(b - a) / 12)); L += [(a + (b - a) * i / n, (b - a) / max(np.linalg.norm(b - a), 1e-6)) for i in range(n)]
        near = M[((M.max(1) > way.min(0) - 200) & (M.min(1) < way.max(0) + [200, high + 50, 200])).all(1)]; hits = []; e = np.concatenate([near.mean(1), *[near[:, i] for i in range(3)], *[(near[:, i] + near[:, (i + 1) % 3]) / 2 for i in range(3)]]) if len(near) else np.zeros((0, 3))
        # a long post is a few points only: put more along its edges
        E = [near[:, i] + (near[:, (i + 1) % 3] - near[:, i]) * v for i in range(3) for v in np.linspace(.05, .95, 13)] if len(near) else []; e = np.concatenate([e, *E]) if E else e
        for c, u in L:
            side = np.array([-u[2], 0, u[0]]); side /= max(np.linalg.norm(side), 1e-6); r = e - c; m = (np.abs(r @ side) < wide) & (np.abs(r[:, 0] * side[2] - r[:, 2] * side[0]) < 14) & (r[:, 1] > 20) & (r[:, 1] < high)
            if m.any(): i = np.flatnonzero(m)[np.abs(r[m] @ side).argmin()]; hits.append((c, e[i], abs(float(r[i] @ side))))
            for q, r_ in others:
                if q is not t and np.hypot(q['at'][0] - c[0], q['at'][2] - c[2]) < wide + r_ and abs(q['at'][1] - c[1]) < 90 and q['id'] not in met: met.add(q['id']); hits.append((c, np.array(q['at'], float), float(np.hypot(q['at'][0] - c[0], q['at'][2] - c[2])))); print(f"{place}: {t['id']} walks into {q['id']}")
            y = g.under(np.array([c + side * w * wide * .7 + [0, 20, 0] for w in (-1, 1)]))
            if (y < c[1] - 45).any(): hits.append((c, None, 0.))
        out.append((t['id'], wide, high, hits))
    return out
if __name__ == '__main__':
    a = [x for x in sys.argv[1:] if x[:2] != '--']; W = a[0] if os.path.isdir(a[0]) else os.path.join('out', 'worlds', a[0]); n = 0
    for f in sorted(glob.glob(os.path.join(W, 'places', '*', 'model', 'level.json'))):
        place = f.replace('\\', '/').split('/')[-3]
        if len(a) > 1 and place not in a[1:]: continue
        bad, g, T = hovering(json.load(open(f))); n += len(bad)
        if bad: print(f'{place}: {len(bad)} feet in the air')
        for at, d, l, who in bad[:60 if '--all' not in sys.argv else None]: print(f'   {d:5.1f} above the ground at {at[0]:.0f}, {at[1]:.0f}, {at[2]:.0f}: a part {l:.0f} long, of {who}')
        for id, wide, high, hits in walkers(W, place, g, T):
            if hits:
                n += 1; print(f'{place}: {id}, {2 * wide:.0f} wide and {high:.0f} high, has no room:'); last = None
                for c, e, d in hits:
                    if last is None or np.linalg.norm(c - last) > 70: print(f'   at {c[0]:.0f}, {c[1]:.0f}, {c[2]:.0f}: ' + (f'something {d:.0f} from his middle, at {e[0]:.0f}, {e[1]:.0f}, {e[2]:.0f}' if e is not None else 'no ground beside him'))
                    last = c
    print('Everything stands, and everybody has room.' if not n else f'{n} to look at.')
