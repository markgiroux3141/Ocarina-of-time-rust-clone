"""What the Gullet's places share: the light by how far in one is, and some of what stands about."""
from level import *
from build import *
import level, core
from scipy.ndimage import minimum_filter1d
from throat import gullet, gullet_path
RD, GI, AN, DH = 'object_rd/gRedeadSkel', 'object_rd/gGibdoSkel', 'object_rd/gGibdoRedead', 'object_dh/object_dh_Skel_007E88'
def amb(z):
    return next((np.array(ROOM[r]['amb']) for r, a, b in (('land', -99, 214), ('stair', 214, 682), ('cells', 682, 1430), ('wash', 1430, 1898), ('oss', 1898, 2566), ('nave', 2566, 3310), ('nave', 3310, 4190), ('bed', 4190, 9999)) if a <= z < b))
def bars_mesh(x0, x1, z0, z1, y0, y1, n=9):
    o = []; A, B = np.array([x0, 0, z0], float), np.array([x1, 0, z1], float); r = np.random.default_rng(int(abs(z0) + abs(x0)))
    for i in range(n): p = A + (B - A) * (i + .5) / n; b = r.normal(0, .7, 2); o += tube([p + [0, y0, 0], p + [b[0], (y0 + y1) / 2, b[1]], p + [0, y1, 0]], 1.8, 5, 'iron', (1, 20.), caps=False)
    for y in (y0 + 8, (y0 + y1) / 2 + 6, y1 - 6): o += tube([A + [0, y, 0], B + [0, y, 0]], 2.3, 5, 'iron', (1, 20.), caps=True)
    return o
def bright(ms, k): return [(V, N, F, U, m, np.array(t) * k) for V, N, F, U, m, t in ms]
def static():
    r = np.random.default_rng(21); g = {}; a = lambda n, ms: g.setdefault(n, []).extend(ms)
    for x, y, z, s, lit in CANDLES: a('burning' if lit else 'candles', move(candle_(s), (x, y, z), r.uniform(0, 6)))
    for i in range(6):
        x, z0, z1 = barred(i)
        if i != 5: a('grates', bars_mesh(x, x, z0, z1, Y, Y + 104))
        else: a('grates', bars_mesh(x, x + 62, z0 + 4, z0 - 78 + 0, Y, Y + 100))
    for i in range(6):         # hanging hair and chains in the washroom and cells
        a('hang', chain(r.uniform(-60, 60), 760 + 105 * i, Y + r.uniform(60, 90), Y + 132, 6.))
    for x, z, y in ((-130, 1500, 70), (130, 1520, 58), (130, 1700, 84), (0, 1490, 96), (-130, 1840, 66), (0, 1850, 80), (-130, 1610, 90)): a('hang', chain(x, z, Y + y, Y + 172, 7.)); a('hang', tube([(x, Y + y + 2, z), (x, Y + y - 7, z), (x + 5, Y + y - 12, z), (x + 9, Y + y - 7, z), (x + 9, Y + y - 1, z)], [1.7, 1.7, 1.5, 1.2, .3], 5, 'iron', (1, 20.)))
    for x, z in ((20, 1600), (-52, 1640), (36, 1720)): a('hair', move(card((0, 0, 0), 46, 60, 0, 'hair'), (0, 0, 0)) and [])
    # bones heaped along the walls of the ossuary
    # cages over the black water, on long chains
    for i, (x, z, y) in enumerate(((-150, 2720, 120), (-90, 2900, 190), (-190, 3070, 90), (-60, 3200, 240), (110, 2800, 210), (210, 3010, 130), (150, 3190, 200), (230, 2690, 230))):
        a('cages', move(cage(24 + 3 * (i % 3), 78), (NX + x, Y + y, z), i)); a('cages', chain(NX + x, z, Y + y + 14, Y + 400, 11.)); a('cages', move(lump(np.random.default_rng(i), 15, mat='cloth', flat=.8), (NX + x + 3, Y + y - 66, z + 2)))
    for j in range(46):        # arms, standing in the water
        s_ = r.choice([-1, 1]); x, z = NX + s_ * r.uniform(105, 350), r.uniform(2680, 3300); a('arms', move(arm(r, r.uniform(26, 58), r.uniform(-14, 18), r.uniform(.1, 1.2)), (x, W, z), r.uniform(0, 6.28), r.uniform(.85, 1.35)))
    # teeth: two rows of them round the mouth
    rg = np.random.default_rng(31)
    for row, (e, zz, w_) in enumerate(((1.0, 3306, 7.6), (.90, 3338, 6.2))):
        an = -.12; rows_ = []
        while an < 3.3:
            wi = w_ * r.uniform(.86, 1.12) * (1.12 if abs(an - np.pi / 2) < .35 else 1); step = 1.94 * wi / np.hypot(65 * e * np.sin(an), 79 * e * np.cos(an)); an += step / 2; x, y = 66 * e * np.cos(an), 40 + 80 * e * np.sin(an); L = (27 if row == 0 else 17) * r.uniform(.8, 1.12) * (.72 + .36 * np.sin(max(an, 0) if an < 3.14 else 0))
            if r.uniform() > .10: q = ((NX + x, Y + y, zz + 5), (-np.cos(an) * .75 + r.normal(0, .07), -np.sin(an) - .05, r.normal(.10, .07)), L, wi); tn = r.normal(0, .10); a('teeth', [rotten(m, *q[:3], rg) for m in tooth(*q, .55, turn=tn)]); a('gums', collar(*q, rg, tn, .6)); rows_.append((*q, tn))
            an += step / 2
        P = np.array([np.array(q[0]) - norm(np.array(q[1])) * q[3] * .5 + [0, 0, 1] for q in rows_]); a('gums', tube(P, np.array([q[3] for q in rows_]) * rg.uniform(.8, 1.15, len(P)), 8, 'gum', (1, 34.), noise=rg.normal(0, .7, (len(P), 9)), tint=.8))
        for q in rows_:
            if q[1][1] < -.5 and rg.uniform() < .5: p = np.array(q[0]) + norm(np.array(q[1])) * q[2] * .9; l = rg.uniform(5, 26); a('gums', tube([p, p - [0, l * .6, 0], p - [0, l * .92, 0], p - [0, l, 0]], [1., .4, 1.1, .3], 5, 'gum', (1, 30.), tint=.55))
    for i in range(26):        # inside the throat: growths, strings of something from above to below
        s = r.uniform(.17, .88); _, p = gullet_path(400); q = p[int(s * 399)]; sd = r.choice([-1, 1]); a('growth', move(lump(r, r.uniform(8, 19)), (q[0] + sd * r.uniform(50, 60), q[1] + r.uniform(0, 70), q[2]), 0))
    for i in range(20): s = r.uniform(.17, .88); q = p[int(s * 399)]; x = r.uniform(-40, 40); L = r.uniform(18, 48); a('growth', tube([(q[0] + x, q[1] + 118, q[2]), (q[0] + x * .96, q[1] + 116 - L * .5, q[2] + 2), (q[0] + x * .95, q[1] + 112 - L, q[2])], [4.5, 1.6, 2.7], 6, 'flesh', (1, 40.)))
    # the bedroom
    bx0, bx1, bz0, bz1 = NX + 44, NX + 118, BZ + 92, BZ + 226; a('bed', block(bx0, BY + 10, bz0, bx1, BY + 20, bz1, 'boards_')); a('bed', bright(block(bx0 + 2, BY + 20, bz0 + 3, bx1 - 2, BY + 29, bz1 - 3, 'sheet', 60), 1.7)); a('bed', block(bx0 - 2, BY, bz1, bx1 + 2, BY + 58, bz1 + 5, 'boards_')); a('bed', block(bx0 - 2, BY, bz0 - 5, bx1 + 2, BY + 34, bz0, 'boards_')); a('bed', bright(move(lump(r, 21, 10, 7, 'sheet', .34, .05), ((bx0 + bx1) / 2, BY + 32, bz1 - 24)), 1.8))
    a('bed', block(NX - 34, BY, BZ + 253, NX + 34, BY + 99, BZ + 257, 'boards_', 40)); a('bed', tube([(NX + 24, BY + 46, BZ + 253), (NX + 24, BY + 46, BZ + 248)], 3.2, 7, 'iron')); a('bed', block(NX - 110, BY, BZ + 82, NX - 88, BY + 24, BZ + 104, 'boards_')); return g
def blanket(sleeper=True):
    """a cloth over someone lying on their side, about its own middle; flat if there's nobody"""
    n, m = 26, 16; z = np.linspace(-58, 40, n); x = np.linspace(-41, 41, m); X, Z = np.meshgrid(x, z); r = np.random.default_rng(3); no = gaussian_filter(r.normal(0, 1, (n, m)), 1.2) * 4; H = 3 + no
    if sleeper: ax = 7 * np.sin(Z / 30); w = np.interp(Z, [-58, -46, -20, 6, 22, 34, 40], [5, 9, 11, 15, 17, 15, 13]); h = np.interp(Z, [-58, -48, -20, 4, 20, 34, 40], [4, 12, 13, 21, 25, 24, 22]); H = H + h * np.exp(-np.abs((X - ax) / w) ** 2.4)
    dr = sm(33, 39, np.abs(X)); H = H * (1 - dr) - 15 * dr; H = H * sm(-60, -50, Z) - 4 * sm(-50, -58, Z); V = np.stack([X * (1 - .02 * dr), H, Z], -1); N = norm(np.cross(np.gradient(V, axis=0), np.gradient(V, axis=1))); N *= np.sign(N[..., 1:2].mean()); F, U = [], []
    for i in range(n - 1):
        for j in range(m - 1):
            q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            for tr in ((0, 2, 1), (0, 3, 2)):
                p = [q[k] for k in tr]; F.append([a * m + b for a, b in p]); U.append([(X[a, b] / 60, (Z[a, b]) / 60) for a, b in p])
    return [(V.reshape(-1, 3), N.reshape(-1, 3), np.array(F), np.array(U), 'sheet', (1.9, 1.45, 1.35))]
def ring_glow(): return [m for a in (0, np.pi / 2) for m in card((0, 11, 0), 7, 13, a, 'flame')]
def burning():
    """the candles' flame, a model that is nothing but a fire: the game draws it, and it burns by itself"""
    if 'flame' in MODELS: return
    p = os.path.join(WORLD, 'models', 'flame'); os.makedirs(os.path.join(p, 'textures'), exist_ok=True); MODELS['flame'] = 1
    json.dump(dict(name='', axes='x east, y north, z up', cameras=[], materials=[], objects=[], surfaces=['stone'], start=[0, 0, 0], problems=[], rim=[0., 0.], theme='shadow_temple', flames=[dict(at=[0, 0, -2], high=15, wide=7.5)]), open(os.path.join(p, 'level.json'), 'w')); json.dump(dict(about='Written by workshop/gullet. This file only gives its name: building it in the editor replaces the model by a box.', theme='shadow_temple', parts=[dict(box=[4, 4, 4], material='shadow_temple:wall')]), open(p + '.json', 'w'), indent=1)
def extra(o, aside):
    """the first place's face and throat"""
    fm, fi = aside
    V, N, F, U, m, t_ = fm; o.add('face', V, F, U, np.ones((len(V), 3)), o.mat('face', img(fi), 'opaque', 'clamp'))
    (V, N, F, U, m, dark), s, P = gullet(); L = lamps_on((V + N * 2).reshape(-1, 3).astype(np.float32), N.reshape(-1, 3), None, 1) * 1.0; z = V[..., 2].reshape(-1, 1); base = np.array([.225, .150, .140]) + .055 * np.sin(z / 90) * np.array([1., .7, .9]); near_bed = np.array([1., .62, .34]) * np.exp(-(4192 - z) / 95) * 1.1; mouth = np.array([.75, .30, .22]) * np.exp(-(z - 3302) / 90) * .65; C = np.clip((base + near_bed + mouth) * dark.reshape(-1, 3) * 1.25 + np.clip(L, 0, 1) * .16, 0, 1); o.add('throat', V.reshape(-1, 3), F, U, C, wear(o, 'flesh'))
    I, J = np.arange(0, 74, 3), np.arange(0, 27, 2); I = np.unique(np.append(I, 73)); cen = (P + [0, 45, 0])[:, None]; dist = np.linalg.norm(V - cen, axis=-1, keepdims=True); from_ = np.minimum(minimum_filter1d(dist, 7, axis=0) - 5, dist); W_ = (cen + (V - cen) / dist * from_)[np.ix_(I, J)].copy(); q = []; w = len(J)      # what's bumped into, coarser, with a plain floor
    for i in range(len(I) - 1):
        for j in range(w - 1): a = i * w + j; q += [[a, a + w + 1, a + 1], [a, a + w, a + w + 1]]
    W_[..., 1] = np.maximum(W_[..., 1], P[I][:, None, 1]); W_ = W_.reshape(-1, 3); T3 = W_[np.array(q)]; ar = np.linalg.norm(np.cross(T3[:, 1] - T3[:, 0], T3[:, 2] - T3[:, 0]), axis=1); q = np.array(q)[(ar > 1) & (T3[..., 2].min(1) >= 3301)]; o.add('solid', W_, q, np.zeros((len(q), 3, 2)), (0, 0, 0), 0, 3)
    fl = [[a, b] for a, b in zip(I, I[1:]) if P[a, 2] >= 3300]; 
    for a, b in fl: V4 = np.array([[P[a, 0] - 75, P[a, 1], P[a, 2]], [P[a, 0] + 75, P[a, 1], P[a, 2]], [P[b, 0] + 75, P[b, 1], P[b, 2]], [P[b, 0] - 75, P[b, 1], P[b, 2]]]); a_ = P[a, 2] < 3410; o.add('solid', V4, [[0, 2, 1], [0, 3, 2]], np.zeros((2, 3, 2)), (0, 0, 0), 0, 4) if not a_ else None
    V, N, F, U, *_ = tube([(NX - 48, Y - 60, 3300), (NX - 48, Y + 150, 3300)], 8, 4, 'x')[0]
