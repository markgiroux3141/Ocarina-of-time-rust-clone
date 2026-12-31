"""python workshop/trees/try_.py [PLACE ...]: the trial's world, out/worlds/trees. Its places: `row` (every kind), `grove`
(spruces that stand in each other, a wood's edge), `fade` (where a tree's versions give way to each other, to try it), `gate` (dead trees and willows on poor ground), `field` (1100 trees on hills). With `measure`,
also field_near, the same with all of them whole, and dense and dense_near, with 6800 trees: to see what the lighter ones are worth"""
import json, os, sys
import numpy as np
H = os.path.dirname(os.path.abspath(__file__)); S = os.path.dirname(H); sys.path[:0] = [H, S, os.path.join(S, 'craft')]
from stock import *
from land import noise, swatches, lay
from foliage import Pad
ROOT = os.path.dirname(S); W = os.path.join(ROOT, 'out', 'worlds', 'trees'); os.makedirs(W, exist_ok=True); swatches(os.path.join(ROOT, 'out', 'workshop', 'buildings'))
ONLY = [a for a in sys.argv[1:] if a != 'measure']
def ground(L, h, half, cell, look, shade=(), tile=300.):
    """the ground, with the shade under the trees in its corners"""
    n = int(2 * half / cell) + 1; a = np.linspace(-half, half, n); X, Z = np.meshgrid(a, a); Y = h(X, Z); P = np.stack([X, Y, Z], -1); i = np.arange((n - 1) ** 2); i = i // (n - 1) * n + i % (n - 1); F = np.concatenate([np.stack([i, i + n, i + n + 1], 1), np.stack([i, i + n + 1, i + 1], 1)]); N = np.stack([-np.gradient(Y, cell, axis=1), 0 * Y + 1, -np.gradient(Y, cell, axis=0)], -1); C = grow.lit(N, .92 + .10 * noise(P, 500., 2, 5), .42)
    for x, z, r in shade: d = np.hypot(X - x + .30 * r, Z - z + .36 * r) / r; C = C * (1 - .42 * np.clip(1.25 - d, 0, 1))[..., None]
    y, x = np.mgrid[0:256, 0:256]; c, _h = lay(look, x + .0, y + .0, 0 * x + .0); L.mat(look, (np.clip(c, 0, 1) * 255).astype(np.uint8), 'opaque', 'mirror'); L.add('ground', P.reshape(-1, 3), F, np.stack([X, Z], -1).reshape(-1, 2) / tile, C.reshape(-1, 3), look, 'ground')
def trunk(L, x, y, z, r): a = np.radians([20, 140, 260]); V = np.array([[x + r * np.cos(q), y + v, z + r * np.sin(q)] for v in (-20, 240) for q in a]); L.add('trunks', V, [t for i in range(3) for t in ((i, 3 + i, 3 + (i + 1) % 3), (i, 3 + (i + 1) % 3, (i + 1) % 3))], solid='wall_nograb')
def place(name, w, h, half, cell, look, spawn, build=None, sees=12800, haze=None, shade=1.):
    if ONLY and name not in ONLY: return
    d = os.path.join(W, 'places', name); os.makedirs(d, exist_ok=True); L = Level(os.path.join(d, 'model')); R = dict(oak=250, ash=130, field=100, spruce=115, tall=130, snowy=115, autumn=250, dead=70, pollard=80); A = [(q, c[0], c[2], -c[1], c[4]) for q, a in w.at.items() for c in a]; ground(L, h, half, cell, look, [(x, z, R[q[0]] * s * shade) for q, x, y, z, s in A] if len(A) < 400 else [(x, z, R[q[0]] * s * shade) for q, x, y, z, s in A if np.hypot(x, z) < 99999]); [trunk(L, x, y, z, w.info[q]['foot'] * s) for q, x, y, z, s in A]; build and build(L); L.save(name, (spawn[0], float(h(*map(np.array, spawn[::2]))), spawn[2]), **w.k)
    json.dump(dict(like='hyrule_field', time_passes=False, sees=sees, **({'haze': haze} if haze else {}), spawns=dict(start=dict(at=[spawn[0], float(h(np.array(spawn[0]), np.array(spawn[2]))), spawn[2]], facing=spawn[1])), things=[]), open(os.path.join(d, 'place.json'), 'w'), indent=1); print(name, sum(map(len, w.at.values())), 'trees', flush=True)
def scatter(r, n, ok, gap, lo, hi):
    o = np.zeros((0, 2))
    for q in r.uniform(lo, hi, (n * 60, 2)):
        if len(o) == n: break
        if ok(*q) and (not len(o) or np.hypot(*(o - q).T).min() > gap): o = np.vstack([o, q])
    return o
if __name__ == '__main__':
    r = np.random.default_rng(5); w = Wood(W, dict(oak=3, ash=2, field=4, spruce=4, tall=2, snowy=2, autumn=1, dead=3, pollard=3)); info = w.info
    def new(levels=3, far=FROM): q = object.__new__(Wood); q.at, q.info, q.far, q.levels = {}, info, far, levels; return q
    flat = lambda x, z: 0 * (x + z) + 0.; tint = lambda k=.14: np.array([1., 1., 1.]) * (1 - k * r.random()) * [1 - .12 * r.random(), 1, 1 - .15 * r.random()]
    w = new(); x = -2300
    for kind, i, gap in (('oak', 1, 560), ('oak', 2, 480), ('ash', 1, 330), ('field', 1, 300), ('field', 2, 330), ('spruce', 1, 320), ('tall', 1, 330), ('snowy', 1, 420), ('autumn', 1, 480), ('dead', 1, 420), ('pollard', 1, 400)): x += gap / 2; w.plant(kind, i, x, -3, -500, 0); x += gap / 2
    place('row', w, flat, 3200, 100, 'lush', (0, 0, 420))
    w = new(); road = lambda z: 190 * np.sin(z / 620); hill = lambda x, z: 26 * noise(np.stack([x, 0 * x, z], -1), 420., 2, 3) + .10 * np.maximum(np.abs(x - road(z)) - 160, 0)
    for q, z in scatter(r, 118, lambda x, z: 175 < abs(x - road(z)) < 1150, 88, -1500, 1500): k = 'tall' if r.random() < .3 else 'spruce'; w.plant(k, int(r.integers(1, 3 if k == 'tall' else 5)), q, float(hill(np.array(q), np.array(z))) - 8, z, r.uniform(-40, 40), r.uniform(.75, 1.25), tint(.25))
    for q, z in scatter(r, 11, lambda x, z: 215 < abs(x - road(z)) < 420, 420, -1500, 1500): w.plant('oak', int(r.integers(1, 4)), q, float(hill(np.array(q), np.array(z))) - 8, z, r.uniform(-40, 40), r.uniform(.9, 1.2), tint())
    place('grove', w, hill, 1900, 76, 'lush', (float(road(1100)), 0, 1100))
    w = new(); [w.plant(k, i, x, -4, z, t, s) for k, i, x, z, t, s in (('pollard', 1, 330, -260, 0, 1.), ('pollard', 2, 560, -330, 30, 1.05), ('pollard', 3, -300, -250, -20, 1.), ('pollard', 1, -560, -330, 40, 1.1), ('dead', 2, 430, 160, 10, 1.2), ('dead', 1, -420, 240, -30, 1.1), ('dead', 3, 60, -700, 0, 1.25), ('pollard', 2, -820, -500, -35, .95), ('pollard', 3, 840, -520, 25, 1.))]; place('gate', w, flat, 1700, 85, 'grass', (0, 0, 760), shade=.8)
    L_ = [new(1), new(3, (0., 1e6)), new(3, (0., 0.))]          # `swaps`: where one takes over from the other, both side by side; at 1700 off the first and the second, at 4300 the second and the third
    for z, pair in ((-1700, (0, 1)), (-4300, (1, 2))):
        for i, k in enumerate(('oak', 'spruce', 'dead')):
            for j, l in enumerate(pair): L_[l].plant(k, 1, (-1050 + i * 840 + j * 400) * (1, 1.0)[z < -4000] + (0, 0)[z < -4000], -3 + (0, 620)[z < -4000], z, 0)
    m = new(); m.at = {(q, l): a for l, g in enumerate(L_) for q, a in g.at.items()}
    class Both(Wood):
        k = property(lambda s: dict(copies=[c for g in L_ for c in g.k['copies']]))
    b = object.__new__(Both); b.at, b.info = {}, info; place('swaps', b, lambda x, z: 620. * (z < -3000) + 0 * x, 5000, 200, 'lush', (0, 0, 0))
    down = lambda x, z: 520 * noise(np.stack([x, 0 * x, z], -1), 3600., 3, 11) + 60 * noise(np.stack([x, 0 * x, z], -1), 700., 2, 12); clump = lambda x, z: noise(np.array([[x, 0., z]]), 1900., 2, 13)[0]; Q = scatter(r, 1100, lambda x, z: np.hypot(x, z) > 420 and clump(x, z) > .10, 190, -9000, 9000); P = [(('oak', int(r.integers(1, 4)), r.uniform(.9, 1.35)) if (q := r.random()) < .30 else ('field', int(r.integers(1, 5)), r.uniform(1.4, 2.1)) if q < .62 else ('spruce', int(r.integers(1, 5)), r.uniform(.9, 1.5)), x, z, r.uniform(-40, 40), tint(.22)) for x, z in Q]
    def country(names, P):
        for name, lv in names: w = new(lv); [w.plant(k, i, x, float(down(np.array(x), np.array(z))) - 14, z, t, s, c) for (k, i, s), x, z, t, c in P]; place(name, w, down, 9400, 200, 'lush', (0, 0, 0), sees=26000, haze='#93a9c4')
    country([('field', 3)], P)
    # `fade`: where one model gives way to the next. North, a row at the distances the places have; south (spawn `near`), one that changes at 1000, to see it from closer by. Each is an arc, so that all of it is as far off.
    # Between the two pale strips Link walks from where the fuller one comes back to where the lighter one comes: the eye is some EYE behind him
    EYE = 185.; rows = ((-3000, 1, (1700., 4999.)), (3000, -1, (1000., 1700.))); F = []
    for z, s, far in rows:
        g = new(3, far); F.append(g); [g.plant(k, 1, far[0] * np.sin(a), -3, z + s * far[0] * (1 - np.cos(a)), 0) for a, k in zip(np.radians([-31, -14, 0, 14, 31]), ('oak', 'spruce', 'field', 'tall', 'dead'))]
    def strips(L):
        L.mat('strip', np.full((8, 8, 3), (226, 214, 170), np.uint8), 'opaque', 'wrap')
        for z, s, far in rows:
            for f in far:
                for g in (.92, 1.08): a = z + s * (f * g - EYE); V = np.array([[x, y, a + e] for y in (0., 3.) for x in (-900., 900.) for e in (-7., 7.)]); L.add('strips', V, [t for a_, b_, c_, d_ in ((4, 5, 7, 6), (1, 3, 7, 5), (0, 4, 6, 2)) for t in ((a_, b_, c_), (a_, c_, d_))], np.zeros((8, 2)), np.full((8, 3), .9), 'strip')
    class Rows(Wood):
        k = property(lambda s: dict(copies=[c for g in F for c in g.k['copies']]))
    b = object.__new__(Rows); b.info, b.at = info, {(k, i): F[0].at[k, i] + F[1].at[k, i] for k, i in F[0].at}; place('fade', b, flat, 4200, 200, 'lush', (0, 0, -900), strips)
    if not ONLY or 'fade' in ONLY: p = os.path.join(W, 'places', 'fade', 'place.json'); d = json.load(open(p)); d['spawns']['near'] = dict(at=[0, 0, 1800], facing=180); d['spawns']['far'] = dict(at=[0, 0, 1000], facing=0); json.dump(d, open(p, 'w'), indent=1)
    if 'measure' in sys.argv:          # what the lighter ones are worth: the same with all of them whole, and both once more with six times as many
        country([('field_near', 1)], P); g = np.stack(np.meshgrid(np.arange(-8950, 9000, 218), np.arange(-8950, 9000, 218)), -1).reshape(-1, 2) + r.uniform(-60, 60, (83 * 83, 2)); g = g[np.hypot(*g.T) > 300]; country([('dense', 3), ('dense_near', 1)], [(P[i % len(P)][0], x, z, P[i % len(P)][3], P[i % len(P)][4]) for i, (x, z) in enumerate(g)])
    json.dump(dict(format=1, name='trees', start=dict(place='grove', link='child')), open(os.path.join(W, 'project.json'), 'w'))
