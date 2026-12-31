"""What one sees from afar and walks towards: put together quickly, to be the right size in the right place. The real ones come with their countries."""
import json, os, shutil, sys
import numpy as np
from mesh import tube, quad, move, lump, norm
from where import ROOT, SHOP, KEEP, WORLD
from lands import *
import land, carve
sys.path.insert(0, os.path.join(SHOP, 'trees')); import stock
r_ = np.random.default_rng
SUN = np.array([.42, .86, .46]) / np.linalg.norm([.42, .86, .46])
def lit(N, low=.52): return low + (1.06 - low) * np.clip(norm(np.asarray(N, float)) @ SUN, 0, 1)[:, None] * np.array([1., .97, .90])
def put(o, obj, ms, low=.52, solid=None):
    """meshes in plain daylight"""
    by = {}
    for V, N, F, U, m, t in ms: by.setdefault(m, []).append((V, F, U, np.clip(lit(N, low) * t, 0, 1)))
    for m, q in by.items(): k = np.cumsum([0] + [len(a[0]) for a in q]); o.add(obj, np.concatenate([a[0] for a in q]), np.concatenate([a[1] + j for a, j in zip(q, k)]), np.concatenate([a[2] for a in q]), np.concatenate([np.broadcast_to(a[3], (len(a[0]), 3)) for a in q]), m, solid)
def borrow(o, path, pre, names, at=(0, 0, 0), turn=0., size=1., mid=(0, 0, 0), solid=True):
    """what another place has already: its objects and their pictures. names(name) says which"""
    d = json.load(open(os.path.join(path, 'level.json'), encoding='utf8')); a = np.radians(turn); M = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]); mats, G = {}, d['materials']
    def mat(i):
        if i not in mats:
            g = dict(G[i]); n = pre + g['name']
            if n not in o.names: shutil.copyfile(os.path.join(path, g['file']), os.path.join(o.path, 'textures', n + '.png')); o.names[n] = len(o.mats); g.update(name=n, texture=n, file=f'textures/{n}.png'); o.mats.append(g)
            mats[i] = o.names[n]
        return mats[i]
    for q in d['objects']:
        if not names(q['name']) or not (solid or q.get('render', True)): continue
        V = np.array(q['verts'], float).reshape(-1, 3); V = np.stack([V[:, 0], V[:, 2], -V[:, 1]], 1); V = (V - mid) * size @ M.T + at; dr = q.get('render', True); mt = np.array(q['material'], int); sf = np.array(q['surface'], int); mt = np.array([mat(i) for i in range(len(G))])[mt] if dr else 0 * mt; sf = np.array([-1] + [o.surface(n) for n in d['surfaces']])[sf + 1] if solid else 0 * sf - 1
        o.objs[pre + q['name']] = dict(name=pre + q['name'], verts=[np.stack([V[:, 0], -V[:, 2], V[:, 1]], -1).round(2)], tris=[np.array(q['tris'], int).reshape(-1, 3)], uvs=[np.array(q['uvs'], float).reshape(-1, 3, 2)], colors=[np.array(q['colors'], int).reshape(-1, 3)], material=[mt], surface=[sf], n=len(V), **({} if dr else {'render': False}))
def pool(n): return os.path.join(ROOT, 'out', 'worlds', 'buildings', 'places', n, 'model')
def gy(x, z): return float(ground(x, z))
NET = []          # the ground's own points and triangles, once it's made
def on(x, z, r=0.):
    """how high the ground really is there, on its triangles, which lie beside what `ground` says by up to 30; r: the lowest that far round it, so that nothing's foot is in the air"""
    from rays import Rays
    x, z = np.asarray(x, float), np.asarray(z, float); y = ground(x, z)
    if not NET or not len(x): return y
    R = Rays(NET[0][NET[1]]); o = np.full(x.shape, np.inf)
    for a, b in ((0, 0), *([(1, 0), (-1, 0), (0, 1), (0, -1), (.7, .7), (-.7, .7), (.7, -.7), (-.7, -.7)] if r else [])): t = R.far(np.stack([x + a * r, 0 * x + 12000., z + b * r], 1), [0, -1., 0], 20000.); o = np.minimum(o, np.where(t < 19999, 12000 - t, y))
    return o
def settle(o, names):
    """what grew round the pit when it stood alone, let down on to the field's ground wherever it would hang over it"""
    from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
    for n in names:
        if n not in o.objs: continue
        q = o.objs[n]; V, F = np.concatenate(q['verts']), np.concatenate(q['tris']); c = connected_components(coo_matrix((np.ones(2 * len(F)), (np.r_[F[:, 0], F[:, 1]], np.r_[F[:, 1], F[:, 2]])), (len(V),) * 2), directed=False)[1]; m = c.max() + 1; k = np.bincount(c, minlength=m); low = np.full(m, np.inf); np.minimum.at(low, c, V[:, 2]); x, z = np.bincount(c, V[:, 0]) / k, -np.bincount(c, V[:, 1]) / k
        d = low - on(x, z, 24.); d = np.where((d > -1.5) & (d < 45), d + 1.5, 0); V[:, 2] -= d[c]; q['verts'] = [V.round(3)]; print('  let down:', n, int((d > 3).sum()))
# ---------------------------------------------------------------- trees
def tint(ms, c): return [(V, N, F, U, m, np.asarray(t) * np.array(c)) for V, N, F, U, m, t in ms]
def named(ms): return [(V, N, F, U, m if m.startswith('u_') else 'u_' + m, t) for V, N, F, U, m, t in ms]
def spots(n, seed, ok, gap, lo=-22000, hi=22000):
    from scipy.spatial import cKDTree
    q = r_(seed).uniform(lo, hi, (n * 400, 2)); q = q[ok(*q.T)][:n * 12]; o = []; cell = {}
    for x, z in q:
        i, j = int(x // gap), int(z // gap)
        if all(np.hypot(x - a, z - b) > gap for di in (-1, 0, 1) for dj in (-1, 0, 1) for a, b in cell.get((i + di, j + dj), ())): cell.setdefault((i, j), []).append((x, z)); o.append((x, z))
        if len(o) >= n: break
    return np.array(o).reshape(-1, 2)
def trees(o):
    """all that grow here (workshop/trees), and those that Underfield and Ringstead bring along"""
    free = lambda x, z, w=130: (road_d(x, z) > w) & (along(x, z, [STREAM] + ([SPRING] if STEPS else [])) > 150) & (np.hypot(x, z) > 5050) & (True if SEAT is None else seat.out(x, z, SEAT) > 800) & (True if NORTH_ is None else NORTH_.free(x, z))
    W = stock.Wood(WORLD, dict(field=6, oak=3, ash=2, deep=4, spruce=4, tall=2, dead=3, pollard=3)); kinds = {}
    def plant(P, K, lo, hi, seed, c=(1, 1, 1)):
        """K: the kinds, and how large each is for its number between lo and hi"""
        g = r_(seed); P = np.asarray(P).reshape(-1, 2); y = on(P[:, 0], P[:, 1], 70.) if len(P) else np.zeros(0)
        if len(P): k = on(P[:, 0], P[:, 1]) - y < 95; P, y = P[k], y[k]; print('  too steep for a tree:', int((~k).sum()))
        for (x, z), h in zip(P, y): n, by = K[g.integers(len(K))]; m = sum(q[0] == n for q in W.info); W.plant(n, int(g.integers(1, m + 1)), x, h - 8, z, g.uniform(-40, 40), by * g.uniform(lo, hi), np.array(c) * g.uniform(.86, 1.) * [g.uniform(.90, 1), 1, g.uniform(.86, 1)])
    clump = lambda x, z: noise(np.stack([x, 0 * x, z], -1), 1900, 2, 130); F, O, A, D = ('field', 1.), ('oak', .56), ('ash', .52), ('deep', .56)
    plant(spots(230, 1, lambda x, z: free(x, z) & (edge_d(x, z) > 250) & (clump(x, z) > .45) & (kind(x, z, 'desert') < .6), 270), [F, F, O, O, A], 1.6, 2.3, 2); plant(spots(620, 3, lambda x, z: free(x, z, 210) & (kind(x, z, 'wood') > .5) & (edge_d(x, z) < 450) & (edge_d(x, z) > -3900), 330), [O, D, O, A], 3.0, 4.6, 4, (.94, 1., .92))
    plant(spots(260, 5, lambda x, z: free(x, z, 160) & (kind(x, z, 'peaks') > .5) & (edge_d(x, z) < 900) & (edge_d(x, z) > -1500), 250), [('spruce', 1.), ('spruce', 1.), ('tall', .74)], 1.2, 2., 6); plant(spots(90, 7, lambda x, z: free(x, z, 160) & (kind(x, z, 'ridge') + kind(x, z, 'downs') > .6) & (edge_d(x, z) < 300) & (edge_d(x, z) > -1700), 300), [F, O, A], 1.8, 3., 8)
    plant(spots(70, 9, lambda x, z: free(x, z, 110) & (kind(x, z, 'marsh') > .5) & (edge_d(x, z) < 1300) & (edge_d(x, z) > -2300), 210), [('dead', 1.), ('dead', 1.), ('pollard', 1.25)], 1.3, 2.4, 10, (.84, .84, .82))
    W.trunks(o, only=lambda x, z: float(edge_d(np.array([x]), np.array([z]))[0]) > -200); W.seen = [(q[0], a[0], -a[1], a[4]) for q, L_ in W.at.items() for a in L_]
    W.bring(os.path.join(ROOT, 'out', 'worlds', 'underfield', 'places', 'hollow', 'model')); SEAT is None or W.bring(os.path.join(ROOT, 'out', 'worlds', 'ringstead', 'places', 'ringstead', 'model'), SEAT); return W
WIDE = dict(field=95, oak=230, deep=230, ash=125, spruce=110, tall=125, dead=60, pollard=70)
def shaded(im, mid, half, W):
    """a picture of the ground with the shade that these trees throw"""
    n = len(im); k = n / (2 * half); D = np.zeros((n, n), np.float32)
    for q, x, z, s in W.seen:
        r = WIDE[q] * s * k; bare = q in ('dead', 'pollard')
        for dx, dz, e, dark in ((-.30, -.33, 1., (.40, .16)[bare]), (-.03, -.03, .30, .30)):          # under the crown, and close about the trunk
            R_ = r * e * 1.25; u, v = (x - mid[0] + half) * k + dx * r, (z - mid[1] + half) * k + dz * r; i0, i1, j0, j1 = max(int(v - R_), 0), min(int(v + R_) + 2, n), max(int(u - R_), 0), min(int(u + R_) + 2, n)
            if i1 <= i0 or j1 <= j0: continue
            Y, X = np.mgrid[i0:i1, j0:j1]; d = np.hypot(X - u, Y - v) / (r * e); a = np.arctan2(Y - v, X - u); d = d * (1 + .10 * np.sin(5 * a + x) + .06 * np.sin(11 * a + z)); D[i0:i1, j0:j1] = 1 - (1 - D[i0:i1, j0:j1]) * (1 - dark * np.clip((1.12 - d) / .42, 0, 1))
    D = np.where(D > .30, .30 + (D - .30) * .30, D)          # where many stand together it doesn't get darker and darker
    return (im * (1 - D * .9)[..., None] * (1 - D[..., None] * [.10, .03, 0])).clip(0, 255).astype(np.uint8)
def grass(o):
    g = r_(21); w = np.concatenate(ROADS)[:, :2]; q = w[g.integers(0, len(w), 9000)] + g.normal(0, 420, (9000, 2)); x, z = q.T; k = (np.hypot(x, z) > 4900) & (road_d(x, z) > 14) & (edge_d(x, z) > -300) & (kind(x, z, 'desert') * sm(2600, 0, edge_d(x, z)) < .5) & (along(x, z, [STREAM]) > 60) & (True if SEAT is None else seat.out(x, z, SEAT) > 12) & (True if NORTH_ is None else NORTH_.free(x, z, -250)); x, z = x[k], z[k]; y = on(x, z, 26.); m = noise(np.stack([x, 0 * x, z], -1), 700, 2, 190)
    if SEAT is not None: m = np.where(seat.out(x, z, SEAT) + 300 * m < 1300, .5, m)          # no flowers near the town
    for name, ok, w_h in (('u_tall', m > .3, (56, 36)), ('u_tuft', (m <= .3) & (m > -.6), (46, 28)), ('u_poppy', m < -.95, (46, 30)), ('u_daisy', (m <= -.6) & (m >= -.95), (46, 30))):
        P = np.stack([x, y, z], 1)[ok]; a = g.uniform(0, np.pi, len(P)); V, F, U = [], [], []
        for t in (0, np.pi / 2): d = np.stack([np.cos(a + t), 0 * a, np.sin(a + t)], 1) * w_h[0] / 2; V.append(np.stack([P - d + [0, w_h[1], 0], P + d + [0, w_h[1], 0], P + d - [0, 3, 0], P - d - [0, 3, 0]], 1))
        V = np.concatenate(V).reshape(-1, 3); i = np.arange(0, len(V), 4)[:, None]; F = np.concatenate([i + [0, 1, 2], i + [0, 2, 3]]); o.add('field_grass', V, F, np.tile([[0, 0], [1, 0], [1, 1], [0, 1.]], (len(V) // 4, 1)), .92, name)
# ---------------------------------------------------------------- landmarks
def tree(o, x, z, wood):
    """one tree over all the others, thrice as high, its trunk bare and pale"""
    y = gy(x, z); g = r_(3); H = 2300.; P = [(0, -160, 0), (30, 300, 10), (-60, 800, 40), (40, 1300, -20), (0, H, 0)]; ms = tint(tube(P, [330, 215, 165, 140, 90], 12, 'bark', (6, 260.)), (1.25, 1.2, 1.1))
    for i in range(7): a = i * .9 + .2; d = np.array([np.cos(a), 0, np.sin(a)]); ms += tint(tube([d * 60 + [0, 330, 0], d * 330 + [0, 90, 0], d * 640 - [0, 120, 0]], [120, 90, 30], 7, 'bark', (2, 200.)), (1.2, 1.15, 1.05))
    for i in range(8): a = i * .785 + .3; d = np.array([np.cos(a), 0, np.sin(a)]); b = np.array([20., 1250 + 90 * (i % 3), 0]); ms += tint(tube([b, b + d * 420 + [0, 330, 0], b + d * 900 + [0, 560, 0]], [70, 48, 20], 6, 'bark', (2, 200.)), (1.2, 1.15, 1.05))
    lobes = []
    for i in range(17):
        a = i * 2.4; r = 1150 * np.sqrt((i + .3) / 17); c = (np.cos(a) * r, 2120 - .00030 * r * r + g.uniform(-70, 90), np.sin(a) * r); R = g.uniform(390, 520); lobes.append((c, R, .52))
    put(o, 'mark_tree', named(move(ms, (x, y, z)))); wood.own(stock.crown(WORLD, 'tree_giant', lobes, 70, 290., 'deep', 3, 1.1), x, y, z, far=9000.)
def arch(o, x, z, turn=0.):
    """two legs of red rock and what the wind has left between them. It's carved and painted like the pit's own rock"""
    from charts import Charts; from land import Light; import coat
    y = gy(x, z) - 160; L_ = np.array([(-1080, -100, 0, 430), (-960, 900, 40, 330), (-720, 1600, 30, 290), (-150, 2050, -10, 250), (460, 2020, -30, 270), (900, 1500, 0, 230), (1010, 800, 30, 210), (1060, -100, 0, 330)], float); fine = np.stack([np.interp(np.linspace(0, 7, 60), range(8), L_[:, i]) for i in range(4)], 1); fine[:, :3] = land.gaussian_filter(fine[:, :3], (2.2, 0), mode='nearest')
    def rule(P): d = np.min([np.linalg.norm(P - q[:3], axis=1) - q[3] for q in fine], 0); return -d + 60 * noise(P, (520, 260, 520), 3, 31) + 26 * noise(P, (900, 70, 900), 2, 32)
    V, F = carve.mesh(rule, (-1700, -200, -620), (1600, 2500, 620), 75.); V, F = carve.thin(*carve.pieces(V, F), 3200); a = np.radians(turn); M = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]); V = V @ M.T + [x, y, z]; c = Charts(V, F, .09, tile=2600.); Lt = Light(V[F]); done = []
    for i in range(len(c.parts)): s = c.piece(i, Lt); q, h = coat.rock(s.P, .95 + 0 * s.x); done.append(s.show(q, h))
    for i, im in enumerate(c.pictures(done)): o.mat(f'arch{i}', im, wrap='clamp'); k = c.page == i; o.add('mark_arch', V, F[k], c.uv[k], 1., f'arch{i}')          # nobody gets to it yet
def light(o, x, z):
    """a tower with a lamp, on a rock in the sea"""
    y = L['sea']; g = r_(8); V, N, F, U, m, t = lump(g, 520, 11, 9, 'stone', 1.25, .10)[0]; ms = [(V * [1, 1, 1] - [0, 160, 0], N, F, U * [6, 5], 'stone', (.80, .78, .74))]; b = 420.
    for i in range(6): r0, r1 = 150 - i * 11, 150 - (i + 1) * 11; ms += tint(tube([(0, b + i * 190, 0), (0, b + (i + 1) * 190, 0)], [r0, r1], 12, 'linen', (6, 90.), caps=False), (1.05, 1.02, .98) if i % 2 == 0 else (.95, .34, .26))
    y1 = b + 6 * 190; ms += tube([(0, y1, 0), (0, y1 + 24, 0)], [128, 128], 12, 'stone', (6, 40.)) + tube([(0, y1 + 24, 0), (0, y1 + 150, 0)], [62, 62], 10, 'pane', (5, 126.)) + tint(tube([(0, y1 + 150, 0), (0, y1 + 260, 0)], [104, 2], 12, 'stone', (6, 60.)), (.6, .3, .28)); put(o, 'mark_light', named(move(ms, (x, y, z)))); p = np.array([x, y + y1 + 90, z]); ms = []
    for a in (0, np.pi / 2): d = np.array([np.cos(a), 0, np.sin(a)]) * 330; v = np.array([0, 330., 0]); ms += quad([p - d + v, p + d + v, p + d - v, p - d - v], [[0, 0], [1, 0], [1, 1], [0, 1]], 'u_mist', (1., .93, .62))
    put(o, 'mark_shine', ms, 1.)
def belfry(o, x, z):
    """a bell tower that has sunk on one side, with a green light where the bell was"""
    y = gy(x, z); s = np.pi / 4; b = lambda P, r, m, uv=(4, 200.), c=(1, 1, 1): tint(tube(P, np.array(r, float) * 1.414, 4, m, uv, phase=s), c); G = (.62, .68, .64); ms = b([(0, -300, 0), (0, 1150, 0)], [175, 140], 'stone', (5, 130.), G) + b([(0, 1150, 0), (0, 1190, 0)], [172, 172], 'stone', (5, 90.), G)
    for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1)): ms += b([(i * 112, 1190, j * 112), (i * 112, 1440, j * 112)], [26, 26], 'stone', (1, 60.), G)
    ms += b([(0, 1440, 0), (0, 1480, 0)], [176, 176], 'stone', (5, 90.), G) + b([(0, 1480, 0), (30, 2060, 0)], [160, 2], 'roof_c', (4, 300.), (.42, .50, .52)); t = np.radians(9); M = np.array([[np.cos(t), -np.sin(t), 0], [np.sin(t), np.cos(t), 0], [0, 0, 1]]); put(o, 'mark_belfry', named([(V @ M.T + [x, y, z], N @ M.T, F, U, m, c) for V, N, F, U, m, c in ms])); p = np.array([0, 1310., 0]) @ M.T + [x, y, z]; ms = []
    for a in (0, np.pi / 2): d = np.array([np.cos(a), 0, np.sin(a)]) * 300; v = np.array([0, 300., 0]); ms += quad([p - d + v, p + d + v, p + d - v, p - d - v], [[0, 0], [1, 0], [1, 1], [0, 1]], 'u_mist', (.35, 1., .5))
    put(o, 'mark_shine', ms, 1.)
def steam(o, V):
    """over the highest mountain, and thinly over its neighbour"""
    ms = []; g = r_(17)
    for (px, pz, h, r), k in zip(L['peaks'][:2], (1., .5)):
        d = np.hypot(V[:, 0] - px, V[:, 2] - pz); p = np.array([px, V[d < 900][:, 1].max() - 250, pz], float)
        for i in range(10):
            s = (430 + 230 * i) * k; p = p + [170 * k * (.3 + .22 * i), 330 * k, 40 * k]
            for a in (.3, .3 + np.pi / 2): a += g.uniform(-.3, .3); u = np.array([np.cos(a), 0, np.sin(a)]) * s; v = np.array([0, s * .72, 0]); ms += quad([p - u + v, p + u + v, p + u - v, p - u - v], [[0, 0], [1, 0], [1, 1], [0, 1]], 'u_mist', (1., .99, .97))
    put(o, 'mark_steam', ms, 1.)
def town(o, x, z, turn):
    """in the outlines where it isn't built: any town, on a hill"""
    y = gy(x, z); borrow(o, pool('city'), 'c_', lambda n: n.startswith(('castle', 'manor', 'temple', 'townhall', 'wall')) and 'solid' not in n, (x, y - 14, z), turn, 2.1, (0, 0, 0), False)
def hall(o, V):
    """the first house of the mountains, where the road leaves the field; in the Steps the Tor's gate stands there instead"""
    if NORTH_ is not None: return north.put(o, NORTH_)
    a, b = ROADS[1][-1][:2], ROADS[1][-9][:2]; d = (b - a) / np.hypot(*(b - a)); n = np.array([-d[1], d[0]]); p = b + n * 430; borrow(o, pool('mountain'), 'm_', lambda q: q.startswith('hall') and 'solid' not in q, (p[0], gy(*p) - 6, p[1]), np.degrees(np.arctan2(-n[0], -n[1])), 1.25, (0, 0, -540), False)
def water(o):
    """the river, what it does at a step, the spring under the lower one, the sea"""
    def ribbon(line, y, name='field_river', wide=30):
        A = np.asarray(line)[:, :3]; d = np.gradient(A[:, :2], axis=0); d /= np.linalg.norm(d, axis=1)[:, None]; n = np.stack([-d[:, 1], d[:, 0]], 1); s = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(A[:, :2], axis=0).T))]); P, Q = [A[:, :2] + n * k * (A[:, 2:] + wide) for k in (-1, 1)]; V = np.concatenate([np.stack([q[:, 0], 0 * s + y, q[:, 1]], 1) for q in (P, Q)]); m = len(s); uv = np.concatenate([np.stack([0 * s + u, -s / 260], 1) for u in (0, 1.4)]); F = np.array([t for i in range(m - 1) for t in ((i, i + 1, m + i + 1), (i, m + i + 1, m + i))]); c = np.cross(V[F][:, 1] - V[F][:, 0], V[F][:, 2] - V[F][:, 0])[:, 1]; F[c < 0] = F[c < 0][:, ::-1]; o.add(name, V, F, uv, .95, 'u_flow')
        for a, b in zip(A[::3], A[3::3]): x0, x1, z0, z1 = min(a[0], b[0]) - 120, max(a[0], b[0]) + 120, min(a[1], b[1]), max(a[1], b[1]); z1 - z0 > 5 and o.add('field_wet', [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]], [[0, 2, 1], [0, 3, 2]], solid='water')
    def fall(x, z0, z1, y0, y1, w): V = np.array([[x + k * w, y, z] for y, z in ((y0, z0 - 40), (y0 + 1, z0), (y0 - 60, z0 + 50), (y1 - 8, z1)) for k in (-1, 1)]); s = [0, 40, 120, 120 + y0 - y1]; F = np.array([t for i in range(3) for t in ((2 * i, 2 * i + 2, 2 * i + 3), (2 * i, 2 * i + 3, 2 * i + 1))]); o.add('field_fall', V, F, [[k * 1.6, q / 250] for q in s for k in (0, 1)], .98, 'u_fall')
    lip = max(z for z in np.arange(-3300., -2600, 4) if rim_d(0., z) > 0); S = STREAM[STREAM[:, 1] < lip]
    if not STEPS: ribbon(S, RIVER)
    else: i = np.argmin(np.abs(S[:, 1] - cliffs(S[:, 0])[0])); x, z = S[i, :2]; ribbon(S[:i + 1], RIVER + SHELF); ribbon(S[i:], RIVER); fall(x, z - 40, z + 170, RIVER + SHELF, RIVER, 150); x, z = SPRING[0, :2]; k = float(cliffs(np.array([x]))[1][0]); ribbon(np.concatenate([[[x, k + 100, 70]], SPRING]), SPRING_Y); fall(x, k + 60, k + 230, SPRING_Y + 330, SPRING_Y, 80)
    y = L['sea']; z0 = min(z for x, z, k in L['round'] if k == 'sea') - 6500; g = np.linspace(-26000, 26000, 14); h = np.linspace(z0, 27000, 8); X, Z = np.meshgrid(g, h); V = np.stack([X.ravel(), 0 * X.ravel() + y, Z.ravel()], 1); keep = lambda c: np.hypot(c[0], c[2]) > 6000; F = np.array([t for i in range(7) for j in range(13) for t in ((i * 14 + j, i * 14 + j + 14, i * 14 + j + 15), (i * 14 + j, i * 14 + j + 15, i * 14 + j + 1))]); F = F[[keep(V[f].mean(0)) for f in F]]; o.add('field_sea', V, F, V[:, [0, 2]] / 900, .95, 'sea')
    for x0 in range(-15000, 15000, 6000): o.add('field_wet', [[x0, y, max(z0, 8200)], [x0 + 6000, y, max(z0, 8200)], [x0 + 6000, y, 22000], [x0, y, 22000]], [[0, 2, 1], [0, 3, 2]], solid='water')
