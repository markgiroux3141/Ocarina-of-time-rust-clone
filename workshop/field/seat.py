"""Ringstead where it stands in the field: real ground, that one walks on to from the road. The town is made by workshop/ringstead and taken from there as it's built;
here is what joins them: the land round it comes down to the town's own, the ground's picture goes over into the field's, and the grey and the rain come on by degrees."""
import json, os, shutil, sys
import numpy as np
from where import ROOT, SHOP
from land import along, sm, noise, mix
sys.path.append(os.path.join(SHOP, 'ringstead')); import town as T
FROM = os.path.join(ROOT, 'out', 'worlds', 'ringstead'); ME = 'ringstead'
WIDE, NORTH_ = 1100., 400.          # over how much ground the land evens out; less towards the step, or it would eat into the cliff
def out(x, z, at):
    """how far outside the town's own piece of ground, below 0 within"""
    x, z = np.asarray(x, float) - at[0], np.asarray(z, float) - at[2]; a, b = np.maximum(T.X0 - x, x - T.X1), np.maximum(T.Z0 - z, z - T.Z1); return np.where((a > 0) & (b > 0), np.hypot(np.maximum(a, 0), np.maximum(b, 0)), np.maximum(a, b))
def land_(x, z, y, at):
    """the field's heights y with the town's in them"""
    d = out(x, z, at); w = sm(1, 0, d / np.where(z < at[2] + T.Z0, NORTH_, WIDE)); k = w > 0; y = y.copy(); y[k] = y[k] * (1 - w[k]) + (T.height(x[k] - at[0], z[k] - at[2]) + at[1]) * w[k]; return y
def rim(at):
    """the edge of the town's ground, corner by corner of its triangles, going round"""
    x, z = np.arange(T.X0, T.X1 + 1, T.STEP), np.arange(T.Z0, T.Z1 + 1, T.STEP); P = np.concatenate([np.stack([x, 0 * x + T.Z0], 1)[:-1], np.stack([0 * z + T.X1, z], 1)[:-1], np.stack([x[::-1], 0 * x + T.Z1], 1)[:-1], np.stack([0 * z + T.X0, z[::-1]], 1)[:-1]]); return np.stack([P[:, 0], T.height(*P.T).round(2), P[:, 1]], 1) + at
def ways(at): return [np.array([(x + at[0], z + at[2], w) for x, z, w in l if x < T.X1 + 40 and z < T.Z1 + 40]) for l in T.ROAD]
_L = {}
def level():
    if not _L: _L.update(json.load(open(os.path.join(FROM, 'places', ME, 'model', 'level.json'), encoding='utf8')))
    return _L
def _obj(n):
    o = next(q for q in level()['objects'] if q['name'] == n); V = np.array(o['verts'], float).reshape(-1, 3); return np.stack([V[:, 0], V[:, 2], -V[:, 1]], 1), np.array(o['tris'], int).reshape(-1, 3), np.array(o['uvs'], float).reshape(-1, 3, 2), np.array(o['colors'], float).reshape(-1, 3), np.array(o['material'], int), np.array(o['surface'], int)
def ground():
    """its own ground, without the strips that stand for the country round it"""
    V, F, U, C, m, s = _obj('ground'); q = V[F]; k = ((q[..., 0] > T.X0 - .01) & (q[..., 0] < T.X1 + .01) & (q[..., 2] > T.Z0 - .01) & (q[..., 2] < T.Z1 + .01)).all(1); return V, F[k], U[k], C, m[k], s[k]
def firm(near=2., far=3.2, deep=40.):
    """what one walks on, of far fewer triangles than what one sees: larger squares wherever they'd differ by no more than this, inside the wall, outside the moat, and on the moat's bed. (points, corners), and the same for what's round the open grave"""
    nx, nz = round((T.X1 - T.X0) / T.STEP), round((T.Z1 - T.Z0) / T.STEP); gx, gz = np.meshgrid(np.arange(nx + 1), np.arange(nz + 1)); xx, zz = T.X0 + gx * T.STEP, T.Z0 + gz * T.STEP; Y = T.height(xx, zz).round(2); S = np.where(Y < T.WATER - 25, deep, np.where(T.outside(xx, zz) > 420, far, near)); S[np.abs(xx) < 90] = near; out = []
    pi, pj, pn = T.PIT['cells']
    def go(i, j, n):
        if i >= nx or j >= nz: return
        hole = i < pi + pn and i + n > pi and j < pj + pn and j + n > pj          # the open grave's squares
        if n == 1 and hole: return
        if not hole and i + n <= nx and j + n <= nz:
            y = Y[j:j + n + 1, i:i + n + 1]; u = np.arange(n + 1) / n; u, v = np.meshgrid(u, u); a, b, c, d = y[0, 0], y[0, -1], y[-1, 0], y[-1, -1]; flat = np.where(u + v <= 1, a + (b - a) * u + (c - a) * v, d + (c - d) * (1 - u) + (b - d) * (1 - v))
            if n == 1 or (np.abs(flat - y) < S[j:j + n + 1, i:i + n + 1]).all(): out.append((i, j, n)); return
        n //= 2; [go(i + a * n, j + b * n, n) for a in (0, 1) for b in (0, 1)]
    [go(i, j, 8) for i in range(0, nx, 8) for j in range(0, nz, 8)]; q = np.array(out); P = lambda a, b: np.stack([T.X0 + a * T.STEP, Y[b, a], T.Z0 + b * T.STEP], 1); i, j, n = q.T; A, B, C, D = P(i, j), P(i + n, j), P(i, j + n), P(i + n, j + n); V = np.concatenate([A, B, C, D]); k = np.arange(len(q)); m = len(q); F = np.concatenate([np.stack([k, k + 2 * m, k + m], 1), np.stack([k + m, k + 2 * m, k + 3 * m], 1)]); a, t, _ = T.pit(); a = np.stack([a[:, 0], T.height(*a.T).round(2), a[:, 1]], 1); c = np.cross(a[t[:, 1]] - a[t[:, 0]], a[t[:, 2]] - a[t[:, 0]])[:, 1]; t = np.where(c[:, None] > 0, t, t[:, ::-1]); return V, F, a, t
def plain(o, pre, least=300, up=1e9):
    """houses one can't go into here and that are far off, trees: one bumps into their outline, taken as far up as that"""
    from scipy.spatial import ConvexHull
    for n, q in list(o.objs.items()):
        if not n.startswith(pre): continue
        f = np.concatenate(q['surface']); k = f >= 0
        if k.sum() < least: continue
        V, F = np.concatenate(q['verts']), np.concatenate(q['tris'])[k]; P = V[np.unique(F)]; P = P[P[:, 2] < P[:, 2].min() + up]; h = P[ConvexHull(P[:, :2]).vertices][:, :2]; h = h[::max(1, len(h) // 14)]; z0, z1 = P[:, 2].min(), P[:, 2].max(); m = len(h); W = np.concatenate([np.concatenate([h, np.full((m, 1), z)], 1) for z in (z0, z1)]); W = np.stack([W[:, 0], W[:, 2], -W[:, 1]], 1); i = np.arange(m); j = (i + 1) % m
        G = np.concatenate([np.stack([i, j, j + m], 1), np.stack([i, j + m, i + m], 1), np.stack([0 * i[2:] + m, i[1:-1] + m, i[2:] + m], 1)]); c = np.cross(W[G[0, 1]] - W[G[0, 0]], W[G[0, 2]] - W[G[0, 0]]); G = G if c @ (W[G[0]].mean(0) - W.mean(0)) > 0 else G[:, ::-1]; q['surface'] = [np.full(len(f), -1)]; o.add(n + '_outline', W, G, solid='wall_nograb')
def mesh(at): V, F, *_ = ground(); return V + at, F
DENS, EVEN, SPLIT = .8, 640., (0., 440.)
from numba import njit
@njit(cache=True)
def _down(P, U, C, pic, dens, x0, z0, out):
    """a triangle's picture laid down as it's seen from straight above"""
    h, w = out.shape[:2]; H, W = pic.shape[:2]
    for t in range(len(P)):
        a, b, c = P[t]; ax, ay = (a[0] - x0) * dens, (a[2] - z0) * dens; bx, by = (b[0] - x0) * dens, (b[2] - z0) * dens; cx, cy = (c[0] - x0) * dens, (c[2] - z0) * dens; D = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
        if abs(D) < 1e-6: continue
        for i in range(max(0, int(min(ay, by, cy) - .5)), min(h, int(max(ay, by, cy) + 1.5))):
            for j in range(max(0, int(min(ax, bx, cx) - .5)), min(w, int(max(ax, bx, cx) + 1.5))):
                px, py = j + .5 - ax, i + .5 - ay; q = (px * (cy - ay) - py * (cx - ax)) / D; r = ((bx - ax) * py - (by - ay) * px) / D
                if q < -.03 or r < -.03 or q + r > 1.03: continue
                p = 1 - q - r; u = (p * U[t, 0, 0] + q * U[t, 1, 0] + r * U[t, 2, 0]) * W - .5; v = (p * U[t, 0, 1] + q * U[t, 1, 1] + r * U[t, 2, 1]) * H - .5; u = min(max(u, 0.), W - 1.001); v = min(max(v, 0.), H - 1.001); X, Y = int(u), int(v); f, g = u - X, v - Y
                for k in range(3): out[i, j, k] = ((1 - f) * (1 - g) * pic[Y, X, k] + f * (1 - g) * pic[Y, X + 1, k] + (1 - f) * g * pic[Y + 1, X, k] + f * g * pic[Y + 1, X + 1, k]) * (p * C[t, 0, k] + q * C[t, 1, k] + r * C[t, 2, k]) / 255.
def put(o, at, near, mid, half):
    """the town into the level o. near: the field's finer picture, half either way round mid"""
    from PIL import Image; import marks
    at = np.array(at, float); V, F, U, C, m, s = ground(); G = level(); w, h = int((T.X1 - T.X0) * DENS), int((T.Z1 - T.Z0) * DENS); im = np.zeros((h, w, 3), np.float32)
    for i in np.unique(m): p = np.asarray(Image.open(os.path.join(FROM, 'places', ME, 'model', G['materials'][i]['file'])).convert('RGB')).astype(np.float32); k = m == i; uv = U[k].copy(); uv[..., 1] = 1 - uv[..., 1]; _down(V[F[k]], uv, C[F[k]], p, DENS, T.X0, T.Z0, im)
    X, Z = np.meshgrid((np.arange(w) + .5) / DENS + T.X0 + at[0], (np.arange(h) + .5) / DENS + T.Z0 + at[2]); d = -out(X, Z, at); from scipy.ndimage import map_coordinates; n = len(near); q = [(Z - mid[1] + half) * n / (2 * half) - .5, (X - mid[0] + half) * n / (2 * half) - .5]
    f = np.stack([map_coordinates(near[..., k].astype(np.float32), q, order=1, mode='nearest') for k in range(3)], -1); P = np.stack([X, 0 * X, Z], -1); a, b = noise(P, 260, 3, 71), noise(P, 34, 2, 72); f = f * (1 + .07 * b + .05 * noise(P, 7, 2, 73))[..., None]; k = sm(-30, EVEN, d + (190 * a + 60 * b) * sm(0, 160, d)); im = np.clip(mix(f, im, k), 0, 255).astype(np.uint8)
    cut = [[T.X0, SPLIT[0], T.X1], [T.Z0, SPLIT[1], T.Z1]]; c = V[F].mean(1); names = G['surfaces']
    for i in range(2):
        for j in range(2):
            (x0, x1), (z0, z1) = cut[0][i:i + 2], cut[1][j:j + 2]; e = 8 / DENS; X0, X1, Z0, Z1 = x0 - e, x1 + e, z0 - e, z1 + e; u, v = [np.clip(((np.arange(round((B - A) * DENS)) + .5) / DENS + A - o_) * DENS, 0, n_ - 1).astype(int) for A, B, o_, n_ in ((X0, X1, T.X0, w), (Z0, Z1, T.Z0, h))]; N = f'r_ground{i}{j}'; o.mat(N, im[v][:, u], wrap='clamp'); K = (c[:, 0] > x0) & (c[:, 0] < x1) & (c[:, 2] > z0) & (c[:, 2] < z1); uv = np.stack([(V[:, 0] - X0) / (X1 - X0), (V[:, 2] - Z0) / (Z1 - Z0)], 1)
            o.add('r_ground', (V + at).round(2), F[K], uv, 1., N)
    def mine(n): return not n.startswith(('ground', 'edge'))
    marks.borrow(o, os.path.join(FROM, 'places', ME, 'model'), 'r_', mine, at)
    P, Q, A, T_ = firm(); o.add('r_ground_firm', P + at, Q, solid='ground'); o.add('r_brink', A + at, T_, solid='brink'); trees = tuple('r_' + q['name'] for q in G['objects'] if q['name'] == 'yew' or q['name'][0] == 't' and q['name'][1:].isdigit()); plain(o, trees, 200, 90.)
GREY = dict(reach=2600, fades=2600, rain=8, thunder=False, greys=.46, tint='#a2a6aa'); PALE = {**GREY, 'rain': 1, 'greys': .26}
def things(world, place, at):
    """who and what is in it, moved to where it stands; its insides, and all they need. (spawns, things)"""
    import people; j = json.load(open(os.path.join(FROM, 'places', ME, 'place.json'), encoding='utf8')); P = os.path.join(FROM, 'places')
    for n in os.listdir(P):
        if n == ME: continue
        q = os.path.join(world, 'places', n); shutil.rmtree(q, ignore_errors=True); shutil.copytree(os.path.join(P, n), q); f = os.path.join(q, 'place.json'); s = open(f, encoding='utf8').read(); open(f, 'w', encoding='utf8').write(s.replace(f'"{ME}.', f'"{place}.'))
    [shutil.copytree(os.path.join(FROM, d), os.path.join(world, d), dirs_exist_ok=True) for d in ('models', 'scripts', 'textures')]
    S = {(ME if k == 'start' else k): {**v, 'at': [round(a + b, 2) for a, b in zip(v['at'], at)]} for k, v in j['spawns'].items()}; Q = people.moved([t for t in j['things'] if t['id'] not in ('grey', 'pale')], at)
    return S, Q + [dict(id=n, prefab='air/storm', at=[at[0], at[1], at[2] + 250], when=w, settings=g) for n, w, g in (('grey', 'not keep.king.on', GREY), ('pale', 'keep.king.on', PALE))]
def project(world):
    """what the town's places need of the whole world: the tune"""
    import people; people.titled(world); return people.PROJECT
