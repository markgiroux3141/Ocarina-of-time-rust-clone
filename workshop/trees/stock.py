"""Trees as the game draws them: `models(world, kinds)` writes each kind's models into a world, and `Wood` says where they stand.

    w = Wood(world, dict(oak=3, spruce=3)); w.plant('oak', x, y, z, turn, size); w.into(level)          # before level.save(..., **w.k)

Three models each (levels.json's `copies`, crates/kit/kit_world/src/copies.rs): the whole tree; the same with a third of its triangles; and its
portrait on two crossed cards. Turn a tree by no more than some 40 degrees: the light on it is painted."""
import hashlib, json, os, shutil, sys
from concurrent.futures import ProcessPoolExecutor
import numpy as np
sys.path[:0] = [p for p in (os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'craft')) if p not in sys.path]
import grow, foliage, eye
from scipy.ndimage import gaussian_filter
from land import Level
FROM = (1700., 5000.); BARE = (1000., 3600.)          # how far off the second and the third begin, for a tree of size 1
def portrait(t, high=176, bare=False):
    """the tree from two sides, on one picture, and the two cards that carry it"""
    m = t.mesh(); V = m[0]; lo = -14.; H = V[:, 1].max() - lo + 6; R = float(np.abs(V[:, [0, 2]]).max()) + 4; k = high / H; w = int(np.ceil(2 * R * k)); P = []
    for a in (0, 90): o = eye.look(m, t.sheet.im, a, w, high, k, -lo, 0, 4); c = o[..., :3]; s = o[..., 3:]; g = lambda q: gaussian_filter(q, (1.6, 1.6, 0)); c = c + 1.1 * (c - g(c * s) / np.maximum(g(s), .05)) * (s > .5) * (not bare); P.append(foliage.finish(np.clip(c, 0, 1), o[..., 3] > (.56, .34)[bare], o[..., 3] > .2))
    pad = 3; im = np.concatenate([np.pad(p, ((pad, pad), (pad, pad), (0, 0)), 'edge') for p in P], 1); h_, w_ = im.shape[:2]; Q = grow.Tree(None, 0)
    for i, a in enumerate((0, 90)):
        a = np.radians(a); x = np.array([np.cos(a), 0, -np.sin(a)]); n = np.array([np.sin(a), 0, np.cos(a)]); r = w / 2 / k; u0, u1 = (i * (w + 2 * pad) + pad) / w_, (i * (w + 2 * pad) + pad + w) / w_; v0, v1 = pad / h_, (pad + high) / h_; C = np.array([-x * r + [0, lo + H, 0], x * r + [0, lo + H, 0], x * r + [0, lo, 0], -x * r + [0, lo, 0]]); U = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]; Q.add(C, [[0, 3, 2], [0, 2, 1]], U, 1.); Q.add(C, [[0, 2, 3], [0, 1, 2]], U, .94)
    return Q.mesh(), im
def write(world, name, mesh, im):
    q = os.path.join(world, 'models', name); os.makedirs(os.path.dirname(q), exist_ok=True); L = Level(q); L.mat('tree', im, 'cutout', 'clamp'); V, F, U, C = mesh; L.add(name, V, F, U, C, 'tree'); L.save('', (0, 0, 0), theme='kakariko', tinted=True); json.dump(dict(about='Written by workshop/trees. This file only gives its name.', theme='kakariko', parts=[dict(box=[4, 4, 4], material='kakariko:wall')]), open(q + '.json', 'w'), indent=1)
def one(world, kind, i):
    """grows one tree and writes its three models, unless they're there from the same code"""
    name = f'tree_{kind}_{i}'; h = os.path.dirname(os.path.abspath(__file__)); key = hashlib.md5(b''.join(open(os.path.join(h, f), 'rb').read() for f in ('grow.py', 'foliage.py', 'eye.py', 'stock.py'))).hexdigest(); q = os.path.join(world, 'models', name + '.key')
    if os.path.exists(q) and (d := json.load(open(q)))['key'] == key: return (kind, i), d['info']
    T = [grow.KINDS[kind](i, l) for l in (0, 1)]; M = [t.mesh() for t in T]; bare = 'thick0' in T[0].sheet.at; p, im = portrait(T[bare], bare=bare); [write(world, name + e, m, pic) for e, m, pic in zip(('', '_b', '_c'), (*M, p), (T[0].sheet.im, T[0].sheet.im, im))]; d = dict(name=name, high=float(np.linalg.norm(M[0][0], axis=1).max()), foot=T[0].foot, bare=bare, n=[len(M[0][1]), len(M[1][1]), 8]); json.dump(dict(key=key, info=d), open(q, 'w')); return (kind, i), d
def crown(world, name, lobes, per=60, size=130., look='oak', seed=1, bright=1., high=None):
    """leaves for a tree that's made by hand and has only this one crown: lobes, [(middle, radius, flatness)], in its own axes, its foot at 0. Two models, the second lighter; plant it with Wood.own"""
    h = os.path.dirname(os.path.abspath(__file__)); key = hashlib.md5(repr((lobes, per, size, look, seed, bright)).encode() + b''.join(open(os.path.join(h, f), 'rb').read() for f in ('grow.py', 'foliage.py'))).hexdigest(); q = os.path.join(world, 'models', name + '.key')
    if not (os.path.exists(q) and open(q).read() == key):
        for l, e in enumerate(('', '_b')): t = grow.Tree(grow.sheet(look, grow.LOOKS[look]), seed, l); t.lobes = [(np.asarray(c, float), float(R), f) for c, R, f in lobes]; t.crown(per * (1, .42)[l], size * (1, 1.5)[l], bright=bright); write(world, name + e, t.mesh(), t.sheet.im)
        open(q, 'w').write(key)
    return dict(name=name, high=high or max(float(np.linalg.norm(c)) + R for c, R, _ in lobes))
def cast(b, kind, i, size=1.):
    """into a Build (workshop/buildings): the same tree as shapes nobody sees, for the shadow it throws and for bumping into its trunk"""
    t = grow.KINDS[kind](i, 1); P, R = t.trunk; b.tube(P[::-1] * size, R[::-1] * size, 'bark', 7, draw=False, solid='wall_nograb')
    for q, r, *_ in t.wood: b.tube(np.asarray(q)[[-1, len(q) // 2, 0]] * size, np.asarray(r)[[-1, len(r) // 2, 0]] * size, 'bark', 4, up=(0, 1, .2), draw=False)
    for c, r, f in t.lobes: c = np.asarray(c) * size; r = r * size; a = np.linspace(.01, np.pi - .01, 6); b.turned([(np.sin(x) * r, c[1] + np.cos(x) * r * f) for x in a], 'bark', 9, (c[0], c[2]), leafy=True, draw=False)
    if kind in ('spruce', 'tall', 'snowy'): V = t.mesh()[0] * size; top = V[:, 1].max(); w = np.abs(V[:, [0, 2]]).max(); b.turned([(1, top), (w, top * (.27, .46)[kind == 'tall'])], 'bark', 9, leafy=True, draw=False)
    return b
class Wood:
    more = (); fade = None          # fade: seconds in which one model gives way to the next, 0: at once; None: as the game does, in half a second (copies.rs)
    def __init__(s, world, kinds, far=FROM, levels=3):
        s.at, s.info, s.far, s.levels, s.world, s.more = {}, {}, far, levels, world, []
        with ProcessPoolExecutor(6) as ex: s.info = dict(ex.map(one, *zip(*[(world, k, i) for k, n in kinds.items() for i in range(1, n + 1)]))); print(*(f"{q['name']} {q['n']}" for q in s.info.values()), sep='\n')
    def plant(s, kind, i, x, y, z, turn=0., size=1., tint=(1, 1, 1)): s.at.setdefault((kind, i), []).append([round(float(x), 1), round(float(-z), 1), round(float(y), 1), round(float(turn), 1), round(float(size), 3), *[int(np.clip(c, 0, 1) * 255) for c in tint]]); return s
    def own(s, d, x, y, z, turn=0., size=1., tint=(1, 1, 1), far=4200.):
        """a crown made with `crown`, on its tree"""
        s.more.append({'models': [d['name'], d['name'] + '_b'], 'from': [far], 'high': round(d['high'], 1), 'at': [[round(float(x), 1), round(float(-z), 1), round(float(y), 1), turn, size, *[int(np.clip(c, 0, 1) * 255) for c in tint]]]}); return s
    def bring(s, model, at=(0, 0, 0), out=lambda x, z: True):
        """the trees of another place, which is in this one as well: moved by `at`, their models copied. out(x, z): only those it's true for"""
        W = os.path.dirname(os.path.dirname(os.path.dirname(model)))
        for c in json.load(open(os.path.join(model, 'level.json'), encoding='utf8')).get('copies', []):
            if os.path.abspath(W) != os.path.abspath(s.world):
                for n in c['models']: shutil.copytree(os.path.join(W, 'models', n), os.path.join(s.world, 'models', n), dirs_exist_ok=True); shutil.copyfile(os.path.join(W, 'models', n + '.json'), os.path.join(s.world, 'models', n + '.json'))
            A = [[round(a[0] + at[0], 1), round(a[1] - at[2], 1), round(a[2] + at[1], 1), *a[3:]] for a in c['at']]; A = [a for a in A if out(a[0], -a[1])]; A and s.more.append({**c, 'at': A})
        return s
    def trunks(s, L, name='trunks', up=150., only=lambda x, z: True):
        """what one bumps into, unseen"""
        a = np.arange(3) * 2 * np.pi / 3; F = [t for i in range(3) for t in ((i, 3 + i, 3 + (i + 1) % 3), (i, 3 + (i + 1) % 3, (i + 1) % 3))]          # three sides: a place has only so many solid triangles
        for q, A in s.at.items():
            r = s.info[q]['foot'] * 1.25
            for x, y, z, _t, k, *_ in A:
                if only(x, -y): L.add(name, np.array([[x + r * k * np.cos(e), z + v * max(k, 1), -y + r * k * np.sin(e)] for v in (-20, up) for e in a]), F, solid='wall_nograb')
        return s
    def settle(s, L, most=130.):
        """lets every tree down to where all round its foot it's in the ground as the level has it; one with nothing under a side for further than `most` stays"""
        from rays import Rays
        T = []
        for n, o in L.objs.items():
            if o.get('render', True) and not any(k in n for k in ('grass', 'flower', 'tuft', 'fern')): V = np.concatenate(o['verts'])[np.concatenate(o['tris'])]; T.append(np.stack([V[..., 0], V[..., 2], -V[..., 1]], -1))
        R = Rays(np.concatenate(T)); a = np.arange(8) * np.pi / 4; foot = {q['name']: q['foot'] for q in s.info.values()}; down = 0
        for m, A in [(s.info[q]['name'], A) for q, A in s.at.items()] + [(c['models'][0], c['at']) for c in s.more if len(c['models']) == 3]:
            f = foot.get(m, 20.)
            for t in A: x, z, y, k = t[0], -t[1], t[2], t[4]; r = f * k; d = R.far(np.stack([x + r * np.cos(a), 0 * a + y + 60, z + r * np.sin(a)], 1), [0, -1., 0], 9000.) - 60; d = d[d < most] - 12 * k; e = float(d.max()) if len(d) else 0.; down += e > 0; t[2] = round(y - max(e, 0), 1)
        print(f'  {down} trees let down on to the ground'); return s
    @property
    def k(s): n = s.levels; return dict(copies=[*s.more, *[dict(models=[s.info[q]['name'] + e for e in ('', '_b', '_c')[:n]], **{'from': list((BARE if s.info[q]['bare'] and s.far == FROM else s.far)[:n - 1])}, high=round(s.info[q]['high'], 1), **({} if s.fade is None else {'fade': s.fade}), at=a) for q, a in s.at.items()]])
