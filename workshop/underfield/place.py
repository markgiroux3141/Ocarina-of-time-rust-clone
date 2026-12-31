"""Underfield: five hollows under a plain, and the way up out of them. python workshop/make.py underfield, then scripts\\run\\world.bat underfield"""
from build import *
import build, time, sys
os.environ.setdefault('NUMBA_NUM_THREADS', '4')         # some pictures at a time, each on a few threads
from paint import *
from charts import Charts
import paint
PLACES = ('hollow', 'scale_cave', 'boots_cave', 'insides', 'whorl', 'spall')
if PART == 'hollow' or not PART: import props; from terrain import *
def dense(V, F, y_of):
    """how high the net lies there; past its edge, how high the ground would"""
    R = Rays(V[F])
    def f(x, z):
        k = 2; X, Z = x[::k, ::k], z[::k, ::k]; O = np.stack([X.ravel(), np.full(X.size, 5000.), Z.ravel()], 1); t = R.far(O, [0, -1., 0], 9000.).reshape(X.shape); y = 5000 - t; m = t > 8999; y[m] = y_of(X[m], Z[m]); return up(y, x.shape)
    return f
SKY = dict(sun=(.42, .86, .46), sky_col=(.84, .92, .95), bounce=(.49, .50, .38))
def kept(name, f, im, t):
    [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.rsplit('_', 1)[0] == name and o.endswith('.npy')]; np.save(f, im); print(f'  {name} {im.shape} {time.time() - t:.0f} s', flush=True); return name, im
def one(a):
    """one picture, unless it's there already"""
    name, key = a; f = os.path.join(KEEP, f'{name}_{key}.npy')
    if os.path.exists(f): return name, np.load(f)
    t = time.time()
    if name in props.PICTURES: return kept(name, f, props.picture(name, None), t)
    V, F, high, c = cut_up(); swatches(KEEP); _, (V2, F2) = ground(); return kept(name, f, plain_top(light(), dense(np.concatenate([V2, V]), np.concatenate([F2, F[high] + len(V2)]), lambda x, z: field_y(x, z) * 0 + UP - 100)), t)
_C = {}
def cut_up():
    """the hollows' triangles, which of them belong to the plain on top, and the others cut into pieces to paint"""
    if 'c' not in _C: (V, F), _ = ground(); T3 = V[F]; n = np.cross(T3[:, 1] - T3[:, 0], T3[:, 2] - T3[:, 0]); n = n / np.linalg.norm(n, axis=1)[:, None]; m = T3.mean(1); high = (T3[..., 1].min(1) > UP - 74) & (n[:, 1] > .6) & (rim_d(m[:, 0], m[:, 2]) > -40); _C['c'] = (V, F, high, Charts(V, F[~high], DENS))
    return _C['c']
def light():
    if 'l' not in _C: (V, F), (V2, F2) = ground(); solid_, leaves = props.shade(); _C['l'] = Light(np.concatenate([V[F], V2[F2], solid_]), leaves, **SKY)
    return _C['l']
def some(a):
    """some of the pieces: every n-th, so that each helper has as much to do"""
    i, n = a; swatches(KEEP); c = cut_up()[3]; L = light(); return [(j, hollow(c.piece(j, L))) for j in range(i, len(c.parts), n)]
def shape():
    t0 = time.time(); os.makedirs(KEEP, exist_ok=True); g = ground(); print('rock', len(g[0][0]), 'points, plain', len(g[1][0]), round(time.time() - t0), 's', flush=True)
    with ProcessPoolExecutor(8) as ex: swatches(KEEP, ex)
    base = src('land.py', 'lib.py', 'rays.py', 'charts.py', 'carve.py', 'shape.py', 'terrain.py', 'paint.py') + props.key() + repr((SKY, DENS, SMALL)).encode(); drawn = src('pictures.py', 'lib.py', 'first.py'); h = lambda b: hashlib.sha1(b).hexdigest()[:14]; todo = [(n, h(drawn if n in props.PICTURES else base)) for n in ('plain', *props.PICTURES)]; f = os.path.join(KEEP, f'hollow_{h(base)}.npz'); old = [n for n in os.listdir(KEEP) if n.startswith(('hollow_', 'plain_'))]
    if os.environ.get('LOOSE') and len(old) == 2: f = os.path.join(KEEP, max(old, key=lambda n: n[0] == 'h')); todo[0] = ('plain', next(n for n in old if n[0] == 'p')[6:-4]); print('the ground as it was painted before')         # to see something small quickly: LOOSE=1
    V, F, high, c = cut_up(); 
    print(len(c.parts), 'pieces on', c.sizes, round(time.time() - t0), 's', flush=True)
    with ProcessPoolExecutor(5) as ex:
        im = ex.map(one, todo)
        if not os.path.exists(f):
            n = 60; done = [None] * len(c.parts); [done.__setitem__(j, q) for r in ex.map(some, [(i, n) for i in range(n)]) for j, q in r]; pages = c.pictures(done); [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith('hollow_')]; np.savez(f, *pages); print('  hollows painted', round(time.time() - t0), 's', flush=True)
        im = dict(im)
    pages = list(np.load(f).values()); o = Level(os.path.join(WORLD, 'places', PART, 'model')); o.mat('plain', im['plain'], wrap='clamp'); [o.mat(f'rock{i}', p, wrap='clamp') for i, p in enumerate(pages)]
    P_ = lambda V: (V[:, [0, 2]] + plain_half()) / (2 * plain_half())
    def over_ground(V, F):
        m = V[F].mean(1); w = np.full(len(F), 'ground', 'U12'); w[along(m[:, 0], m[:, 2], ROADS) < 0] = 'dirt'; w[sandy(m[:, 0], m[:, 2]) > .5] = 'sand'; n = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]]); n = n[:, 1] / np.linalg.norm(n, axis=1); w[(n < .8) & (np.hypot(m[:, 0], m[:, 2]) > OUT - 1000)] = 'wall_nograb'; return w
    for V_, F_ in ((g[1][0], g[1][1]), (V, F[high])):
        w = over_ground(V_, F_); [o.add('plain', V_, F_[w == k], P_(V_), 1., 'plain', k) for k in sorted(set(w))]
    k = footing(V, c.F, c.fn); q = (V[c.F].mean(1) - GATE) @ GATE_R; k[(np.abs(q[:, 0]) < 200) & (q[:, 2] < -8) & (q[:, 2] > -80) & (q[:, 1] > -30) & (q[:, 1] < 352)] = 'none'          # the niche's own back lies behind the stone people's front, and across the way in
    for i in range(len(pages)):
        for s in sorted(set(k) - {'none'}): m = (c.page == i) & (k == s); o.add('hollows', V, c.F[m], c.uv[m], 1., f'rock{i}', s)
    swatches(KEEP); props.build(o, light(), im); import gate; gate.build(o); q = np.linspace(0, 2 * np.pi, 33); e = np.stack([np.sin(q), 0 * q, np.cos(q)], 1) * (OUT - 330); V_ = np.concatenate([e + [0, UP - 200, 0], e + [0, UP + 1400, 0]]); o.add('edge', V_, [t for i in range(32) for t in ((i, i + 34, i + 1), (i, i + 33, i + 34))], solid='wall_nograb')
    o.trees.settle(o); o.save(PART, START, scene='spot00', theme='kokiri', **o.trees.k); print('solid points', len(o.points), 'triangles', sum(len(x) for q in o.objs.values() if q.get('render', True) for x in q['tris']), round(time.time() - t0), 's')
def footing(V, F, n):
    """what each triangle sounds like and whether Link can take hold of its edge"""
    m = V[F].mean(1); x, y, z = m.T; w = np.where(n[:, 1] > .5, 'ground', 'wall_nograb').astype('U12'); fl = n[:, 1] > .5; yl = y - np.where(z > 1650, hill_y(x, z), 0); low = yl < 130; w[fl & low & (along(x, z, WAYS) < 0)] = 'dirt'; w[fl & low & (water_d(x, z) < 45)] = 'sand'; w[fl & low & (np.hypot(x - SQUARE[0], z - SQUARE[1]) < 140)] = 'stone'; w[fl & (y > 600) & (y < 760) & (x > 700) & (z < -300)] = 'stone'; w[fl & (y < -60)] = 'stone'
    for L in (*WAY.values(), *TWIST.values()): q, h, w_h, _ = carve.way(m, L, 1.); on_ = q < w_h + 6; w[on_ & fl & (np.abs(y - h) < 26)] = 'dirt'; w[(q < w_h + 40) & ~fl & (y < h) & (y > h - 110)] = 'wall'
    return w
def plain_half(): return int(2 * (OUT + 60) * FAR_DENS) / FAR_DENS / 2
START = (40, 14, 460)
def write(): props.write()
# ---------------------------------------------------------------- what's under the pond: two empty caves for now
AWAY = np.array([20000., 3000., 20000.])         # painted out here, where none of the village's rules hold
def small(name, col, seed, says):
    """a cave with one way in, from the south, and something shut at its far end"""
    import props as pr, movers, pictures
    def rock_of(P):
        Q = P - AWAY; s = np.full(len(P), 400.); f = 6 * noise(P, 160, 2, seed) - 8 * sm(150, 260, Q[:, 2]) * 0; s = carve.cavern(s, Q, (0., -60.), 330., 290., f, 34, seed); return carve.burrow(s, Q, [(0, 200, 0, 84, 150), (10, 340, 0, 76, 140), (-20, 520, 0, 74, 135), (-20, 760, 0, 74, 135)], rough=10, seed=seed)
    V, F = carve.mesh(rock_of, AWAY + [-460, -90, -480], AWAY + [460, 420, 640], 30.); V, F = carve.thin(*carve.pieces(V, F), 1500); g = [((-190, 40, -210), col, 300), ((200, 40, -150), col, 300), ((60, 30, 180), col, 220), ((-40, 40, 420), col, 220)]; paint.GLOWS[:] = [(tuple(np.array(p) + AWAY), c, r) for p, c, r in g]; swatches(KEEP); L = Light(V[F], None, **SKY); c = Charts(V, F, max(DENS, .25)); pages = c.pictures([hollow(c.piece(i, L)) for i in range(len(c.parts))]); o = Level(os.path.join(WORLD, 'places', PART, 'model')); [o.mat(f'rock{i}', p, wrap='clamp') for i, p in enumerate(pages)]; im = {n: pictures.make(n) for n in ('glowcap', 'gills')}; [o.mat(n, im[n]) for n in im]
    w = np.where(c.fn[:, 1] > .5, 'stone', 'wall_nograb'); V0 = V - AWAY; [o.add('rock', V0, F[(c.page == i) & (w == k)], c.uv[(c.page == i) & (w == k)], 1., f'rock{i}', k) for i in range(len(pages)) for k in ('stone', 'wall_nograb')]
    # the old people's stone: a door with no handle between two posts, and what's left of four pillars
    import gear, built; from buildings.site import Site
    R = Rays(V0[F]); fl = lambda x, z: 200 - float(R.far(np.array([[x, 200., z]]), [0, -1., 0], 900.)[0]); b = gear.gateway('door', np.array([0., 0, -336]), np.array([0., 0, 1]), 58, 146, 20.); gear.cut(b, -60, -10, -366, 60, 150, -340, gear.OLDP, 'slabstone'); b.flat((-40, 122, -339.4), (80, 0, 0), (0, -90, 0), 'runes', pal=gear.OLDP, dens=1.6); V_, F_ = pr.drum(0, -400, 118, 200, -20, 8); o.add('bumps', V_, F_, solid='wall_nograb')
    for x, z, h, r in ((-170, -90, 190, 32), (170, -90, 120, 32), (-190, 80, 64, 30), (180, 90, 230, 32)): gear.pillar(b, x, z, h, r, -20, 1.); o.add('bumps', *pr.drum(x, z, r * 1.1, h, -20, 7), solid='wall_nograb')
    for p, cl, r in g: b.lamp(np.array(p, float) + [0, 40, 0], np.array(cl) * .9 + .1, r * .55, 1.1)
    S_ = Site(PART, inside=True, sun=None, amb=(.20, .23, .25), weather=dict(damp=.7, moss=.3)); S_.add(b, np.eye(3), np.zeros(3), np.zeros(3), None, 'old'); n_ = len(S_.charts); S_.charts.append((built.Near(V0[F]), S_.weather, None, 'around')); S_.paint(); S_.meshes, S_.charts = S_.meshes[:n_], S_.charts[:n_]; S_.pack(o, range(n_))
    for (x, y, z), cl, r in g:
        q = []; [q.extend([(V, N, F, U, 'glowcap' if m == 'cap' else 'gills', t) for V, N, F, U, m, t in pr.shroom(x + a, fl(x + a, z + b_), z + b_, h, h * .6, j)]) for j, (a, b_, h) in enumerate(((0, 0, 44), (34, 16, 24), (-26, 30, 18)))]; pr.put(o, 'glow', q, None, 1., np.array(cl) / max(cl) * .72 + .28)
    o.save(PART, (0, 4, 330), scene='spot00', theme='kokiri'); print(PART, len(F), 'triangles')
    return g
KIND = dict(scale_cave=(TEAL, 71, 'from_scale', 'Water runs behind the stone.\n\nWhat this leads to has not been dug yet.'), boots_cave=(BLUE, 72, 'from_boots', 'The stone is warm. Something behind it turns over, slowly, and lies still.\n\nWhat this leads to has not been dug yet.'))
def small_shape(): KIND_ = KIND[PART]; small(PART, KIND_[0], KIND_[1], KIND_[3])
def small_write():
    col, seed, back, says = KIND[PART]; os.makedirs(os.path.join(WORLD, 'places', PART), exist_ok=True); T = [dict(id='out', prefab='exits/box', at=[-20, -20, 540], settings=dict(to='hollow.' + back, size=[220, 200, 120])), dict(id='door', prefab='spots/to_read', at=[0, 40, -318], settings=dict(says=says)), dict(id='drip', prefab='sounds/here', at=[0, 60, 0], settings=dict(what='dripping'))]
    for i, (x, z, r) in enumerate(((-190, -210, 420), (200, -150, 420), (60, 180, 320))): T.append(dict(id=f'light{i}', prefab='lights/lamp', at=[x, 90, z], settings=dict(color='#%02x%02x%02x' % tuple(int(min(1, c * 1.2) * 255) for c in col), reach=r)))
    json.dump(dict(like='kokiri_forest', music='none', time_passes=False, spawns=dict(start=dict(at=[0, 6, 330], facing=0)), things=T), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1)
if PART in ('whorl', 'spall'): import dungeon; build.PLACE = Place(write=lambda: dungeon.write(PART), make=lambda: None)
elif PART == 'insides': import insides; build.PLACE = Place(write=insides.write, start=(0, 4, 0), make=insides.shape)
else: build.PLACE = Place(write=write, start=START, make=shape) if PART == 'hollow' else Place(write=small_write, start=(0, 4, 330), make=small_shape)
