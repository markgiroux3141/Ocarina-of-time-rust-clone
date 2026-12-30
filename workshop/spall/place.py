"""Spall, the village of the stone people under the quarry: python workshop/make.py spall, then scripts\\run\\world.bat spall. PLAN.md says what's where and why.

DRAFT=1 paints it coarsely; QUICK=1 keeps the rock's old pictures although something that stands before it has changed."""
import os
os.environ.setdefault('NUMBA_NUM_THREADS', '3')
import hashlib, importlib.util, json, shutil, sys, time
from concurrent.futures import ProcessPoolExecutor
from where import *
import build
from build import Place, begin
from paint import *
import props
from props import footing, unit, vec
from buildings import form
from buildings.site import Site, bearing
from buildings.form import yaw
PLACES = ('spall',)
SMALL, SHARES, QUICK = 36000, 6, bool(os.environ.get('QUICK'))
def beside(*p):
    """a module of another world's"""
    f = os.path.join(SHOP, *p); s = importlib.util.spec_from_file_location('_'.join(p)[:-3], f); m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m
_C = {}
def kept(n, sig, make):
    """what was made before under that name, unless what it's made of has changed"""
    f = os.path.join(KEEP, f'{n}__{hashlib.sha1(sig).hexdigest()[:14]}.npz')
    if not os.path.exists(f): t = time.time(); d = make(); [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith(n + '__')]; np.savez(f, **d); print(f'  {n}', round(time.time() - t), 's', flush=True)
    return dict(np.load(f))
def _cut(n):
    f, h, lo, hi, s, k, _ = HOUSES[n] if n != 'cave' else (solid, None, LO, HI, 11.5, SMALL, 0); sig = src('shape.py', 'carve.py')
    if h: t = open(os.path.join(HOME, 'shape.py'), encoding='utf8').read(); sig = (t.split('def ' + f.__name__ + '(')[1].split('\ndef ')[0].split('\nHALF')[0] + repr((h, lo, hi, s, k))).encode()
    sig += b'whole'; from gate import whole
    def make(): V, F = whole(*whole(*carve.mesh(f, lo, hi, s)), k); return dict(V=V if h is None else V @ turned(h[3]).T + np.array(h[:3]), F=F)
    kept('cut_' + n, sig, make); return n
def rock():
    """{the cave, and each house: (points, corners)}"""
    if 'r' not in _C:
        N = ['cave', *HOUSES]
        if __name__ != '__mp_main__' and len(_missing(N)) > 1:
            with ProcessPoolExecutor(4) as ex: list(ex.map(_cut, N))
        else: [_cut(n) for n in N]
        _C['r'] = {n: tuple(np.load(next(os.path.join(KEEP, o) for o in os.listdir(KEEP) if o.startswith(f'cut_{n}__')))[k] for k in 'VF') for n in N}
    return _C['r']
def _missing(N): return N if not all(any(o.startswith(f'cut_{n}__') for o in os.listdir(KEEP)) for n in N) or os.path.getmtime(os.path.join(HOME, 'shape.py')) > min(os.path.getmtime(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith('cut_')) else []
Large = beside('underfield', 'insides.py').Large
class Near:
    """the rock round what stands in it, for its shadow only"""
    two = draw = False; solid = None; skin = 'around'; size = (1, 1)
    def __init__(s, T): s.T, s.k = T, {}
    def mesh(s): return s.T.reshape(-1, 3), np.arange(len(s.T) * 3).reshape(-1, 3), None
def site():
    s = Large('spall', inside=True, sun=tuple(SUN), amb=tuple(AMB), weather=dict(damp=.25, green=.08, grime=.75)); s.shine = .92
    for n, f, h in props.PARTS: s.add(f(), np.eye(3), np.zeros(3), np.array([0., h[1] if h else 0., 0.]), None, n); _movers(s, n, f)
    return s
def _movers(s, n, f):
    b = f()
    for m in b.movers: i = f"{n}_{m['id']}"; s.movers[i] = (m['at'], 0., m); s.add(m['build'], np.eye(3), m['at'], m['at'], None, 'model:' + i)
def corners(s):
    """what of the furniture throws a shadow"""
    T = [np.zeros((0, 3, 3))]
    for c, *_ in s.charts:
        if c.two or c.k.get('clear') or not c.draw: continue
        V, F, _ = c.mesh(); T.append(V[F]) if len(F) else 0
    return np.concatenate(T)
def around(s): V, F, *_ = props.crystals(); return np.concatenate([*(v[f] for v, f in rock().values())]), np.concatenate([corners(s), V[F]])
def lamps_of(s): return [(np.array(p, float), np.array(c, float), r) for p, c, r, _ in s.lamps]
def _all():
    """for the helpers: the furniture, the light, and what lies where on the pictures"""
    if 'a' not in _C: land.swatches(KEEP); s = site(); a, b = around(s); _C['a'] = s, Light(np.concatenate([a, b]), None, sun=tuple(SUN))
    return _C['a']
def charts(n):
    if ('c', n) not in _C: V, F = rock()[n]; _C['c', n] = Charts(V, F, DENS * (HOUSES[n][6] / .52 if n in HOUSES else 1))
    return _C['c', n]
def some(a):
    n, i, of = a; s, L = _all(); c = charts(n); l = lamps_of(s); return n, [(j, painted(c.piece(j, L), n, l)) for j in range(i, len(c.parts), of)]
def share(a):
    i, of = a; s = site(); s.see_through(); s.charts.append((Near(around(s)[0]), s.weather, None, 'around'))
    for j, (c, *_) in enumerate(s.charts):
        if j % of != i: c.draw = False
    Site.paint(s); return s.pics
def shape():
    t0 = time.time(); R = rock(); print('cut', {n: len(f) for n, (v, f) in R.items()}, round(time.time() - t0), 's', flush=True); s = site(); s.see_through(); a, b = around(s); look = b.round(1).tobytes() + repr([(p.round(1).tolist(), c.tolist(), r) for p, c, r in lamps_of(s)]).encode(); land.swatches(KEEP); P = {}
    with ProcessPoolExecutor(SHARES) as ex:
        sig = {n: src('paint.py', 'land.py', 'charts.py', 'rays.py') + V_.tobytes() + repr(DENS).encode() + (b'' if QUICK else look) for n, (V_, F_) in R.items()}; file = {n: os.path.join(KEEP, f'rock_{n}__{hashlib.sha1(g).hexdigest()[:14]}.npz') for n, g in sig.items()}; todo = [n for n, f in file.items() if not os.path.exists(f)]
        if QUICK: todo = [n for n in todo if not any(o.startswith(f'rock_{n}__') for o in os.listdir(KEEP))]; file = {n: f if os.path.exists(f) or n in todo else next(os.path.join(KEEP, o) for o in os.listdir(KEEP) if o.startswith(f'rock_{n}__')) for n, f in file.items()}
        J = [(n, i, k) for n in todo for k in [48 if n == 'cave' else 10] for i in range(k)]; done = {n: [None] * len(charts(n).parts) for n in todo}
        code = hashlib.sha1(look + b''.join(v.tobytes() for v, f in R.values()) + src('props.py', 'skins.py', 'land.py') + open(os.path.join(SHOP, 'buildings', 'skins.py'), 'rb').read() + repr(form.DENS).encode()).hexdigest()[:14]; pics = os.path.join(KEEP, f'made__{code}.pkl'); import pickle; mine_ = [] if os.path.exists(pics) else [ex.submit(share, (i, SHARES)) for i in range(SHARES)]
        for n, q in ex.map(some, J): [done[n].__setitem__(j, p) for j, p in q]
        for n in todo: [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith(f'rock_{n}__')]; np.savez(file[n], *charts(n).pictures(done[n]))
        print('rock painted', todo, round(time.time() - t0), 's', flush=True)
        if mine_: s.pics = {}; [s.pics.update(q.result()) for q in mine_]; [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith('made__')]; pickle.dump(s.pics, open(pics, 'wb'), 4)
        s.pics = pickle.load(open(pics, 'rb'))
    s.meshes = [c[0].mesh() for c in s.charts]; print('furniture', len(s.pics), 'pieces', round(time.time() - t0), 's', flush=True); o = Level(os.path.join(WORLD, 'places', PART, 'model'))
    for n, (V, F) in R.items():
        c = charts(n); pages = list(np.load(file[n]).values()); [o.mat(f'{n}{i}', p, wrap='clamp') for i, p in enumerate(pages)]; k, m, U = c.fn, V[F].mean(1), c.uv; walk = np.where(k[:, 1] > .5, 'stone', 'wall_nograb').astype('U12'); walk[(k[:, 1] > .5) & (m[:, 0] > 640) & (n == 'cave')] = 'dirt'; low = m[:, 1] < (330 if n == 'cave' else 300)       # nobody gets any higher
        for i in range(len(pages)):
            for q in sorted(set(walk)): w_ = (c.page == i) & (walk == q); o.add(n, V, F[w_ & low], U[w_ & low], 1., f'{n}{i}', q)
            o.add(n, V, F[(c.page == i) & ~low], U[(c.page == i) & ~low], 1., f'{n}{i}')
    names = [c[3] for c in s.charts]; s.pack(o, [i for i, n in enumerate(names) if not n.startswith('model:')])
    for i, (c, _, _, n) in enumerate(s.charts):
        if not c.draw and c.solid and not n.startswith('model:'): V, F, _ = c.mesh(); o.add(n + '_solid', V, F, solid=c.solid)
    for P, f in s.boxes:
        for q in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): c = P[q]; r = np.cross(c[1] - c[0], c[2] - c[0]); c = c if r @ (c.mean(0) - P.mean(0)) > 0 else c[::-1]; o.add('boxes', c, [[0, 1, 2], [0, 2, 3]], solid=f)
    V, F, U, T, big = props.crystals(); L = Light(np.concatenate([a, b]), None, sun=tuple(SUN)); N = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]]); N /= np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None]; C = lamplight(L, V[F].mean(1) * .98 + V[F][:, 2] * .02, N, lamps_of(s)); W = np.zeros((len(V), 3)); [W.__setitem__(F[:, j], np.maximum(W[F[:, j]], C)) for j in range(3)]; W = np.clip((.40 + .30 * T)[:, None] + 1.0 * W, 0, 1) ** .85
    o.mat('crystal', props.crystal_sheet(), wrap='clamp'); o.add('crystals', V, F[~big], U, W, 'crystal'); o.add('crystals', V, F[big], U, W, 'crystal', 'wall_nograb')
    for n, (at, turn, m) in s.movers.items():
        q = os.path.join(WORLD, 'models', n); os.makedirs(os.path.dirname(q), exist_ok=True); D = Level(q); s.pack(D, [i for i, k in enumerate(names) if k == 'model:' + n], at, turn); D.save(n, (0, 0, 0), rim=(0., 0.)); json.dump(dict(about='Written by workshop/spall. This file only gives its name: building it in the editor replaces the model by a box.', theme='kokiri', parts=[dict(box=[4, 4, 4], material='kokiri:wall')]), open(q + '.json', 'w'), indent=1)
    o.save(PART, spawns()['start']['at'], scene='spot00', theme='kokiri'); print('solid points', len(o.points), 'triangles', sum(len(x) for q in o.objs.values() if q.get('render', True) for x in q['tris']), round(time.time() - t0), 's')
R1 = lambda p: [round(float(x), 1) for x in p]
def spawns():
    at = lambda x, z, f, y=200., by=260: dict(at=R1(footing((x, y, z), by) + [0, 3, 0]), facing=float(f))
    e = 90.         # which way is in
    return dict(start={**at(-905, 0, e), 'walks_in': True}, balcony=at(-590, 0, e), square=at(-190, 20, e, 100), forge=at(-40, 330, 160, 100), king=at(-30, -330, 29, 150), drums=at(-240, 256, 232, 100), lintel=at(468, -226, 0, 100), geode=at(430, 230, 158, 100), mine=at(600, 0, e, 100), deep=at(900, 0, e, 60))
def write():
    import folk
    folk.write(spawns())
build.PLACE = Place(write=write, start=(0, 0, 0), make=shape)
