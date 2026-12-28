"""What stands and moves in the place of the ones who hold it up."""
from base import *
from clay import *
import clay, bearers as B, core
from bearers import fang
import level; PL3 = getattr(level, 'P3', None)
def wh(k):
    """a bearer's spot and turn"""
    if k == 'T': return np.array([TX, HF + 45, TZ]), -np.pi / 2
    if k == 'K': return np.array(KG, float), 0.
    x, b = next((x, b) for n, x, b in WHO if n == k); return np.array([x, HF + 10, BEAMS[b]], float), 0.
SCALE = 470 / 480
class Turned:      # clay that has been turned, for the shade it throws
    def __init__(s, c, a): q, w = np.cos(a), np.sin(a); s.c, s.M = c, np.array([[q, 0, w], [0, 1, 0], [-w, 0, q]]); e = np.array(list(itertools.product(*zip(c.lo, c.lo + c.n * c.h)))) @ s.M.T; s.lo = e.min(0); s.h = 1.; s.n = np.ceil(e.max(0) - s.lo).astype(int); s.c_ = c
    def at(s, P): return s.c_.at(np.asarray(P) @ s.M)
def clays():
    o = {k: B.made(k, B.one, k) for k in 'ABCDEF'}; o['T'] = B.made('T', B.tired); o['K'] = B.made('K', B.great); return o
def place():
    """makes them all, and gives the boxes the rooms are shaded with"""
    from concurrent.futures import ProcessPoolExecutor
    with ProcessPoolExecutor(8) as ex: list(ex.map(B.preview_make, 'ABCDEFTK'))
    occ = volumes(); f = os.path.join(KEEP, 'occ_bearers.pkl'); new = pickle.dumps(occ)
    if not os.path.exists(f) or open(f, 'rb').read() != new: open(f, 'wb').write(new)
    return occ
def volumes():
    """fills in who throws shade on whom"""
    occ = []; clay.VOL.clear()
    for k, v in clays().items():
        p, a = wh(k); c = Turned(v[0], a) if a else v[0]; clay.VOL.append((c, p)); occ += [b for b in shadow_boxes(v[0], p, 34. if k != 'K' else 70.)] if not a else []
        if v[1] is not None: clay.VOL.append((v[1], p + v[2])); occ += shadow_boxes(v[1], p + v[2], 34. if k != 'K' else 70.)
    return occ
def gain_(k): return dict(gain=1.9, k=.80) if k == 'K' else dict(gain=1.75, k=.72)
def body(k):
    """a bearer lit where it is: body and teeth, about itself; head and jaw apart, about their necks"""
    if not clay.VOL: volumes()
    v = B.made(k, B.one, k) if k in 'ABCDEF' else B.made(k, B.tired if k == 'T' else B.great); p, a = wh(k); am = amb_at(p[2] - 1); ms = lit(v[0].mesh(per=150. if k != 'K' else 260.) + v[3], p, am, turn=a, **gain_(k)); hd = []; jw = []
    if v[1] is not None: hd = lit(v[1].mesh(per=110. if k != 'K' else 230., seed=3) + v[4], p + v[2], am, **gain_(k))
    if k == 'K': jw = lit(v[5].mesh(per=230., seed=4) + v[6], p + v[2] + JAW, am, **gain_(k))
    return k, ms, hd, jw, v[2]
JAW = B.HINGE + np.array([0, 0, -40]) * B.KK * B.KH
_B = {}
def bodies():
    f = os.path.join(KEEP, 'bodies.pkl'); sg = hashlib.sha1(src('clay.py', 'bearers.py', 'rooms_bearers.py') + repr([gain_('A'), gain_('K')]).encode()).hexdigest()
    if not _B and os.path.exists(f):
        a, v = pickle.load(open(f, 'rb')); a == sg and _B.update(v)
    if not _B:
        from concurrent.futures import ProcessPoolExecutor
        with ProcessPoolExecutor(8) as ex:
            for k, *r in ex.map(body, 'KABCDEFT'): _B[k] = r
        pickle.dump((sg, _B), open(f, 'wb'))
    return _B
# ---------------------------------------------------------------- iron
def bowl_(s=1.):
    o = tube([(0, 0, 0), (0, 3, 0), (0, 6, 0), (0, 30, 0), (0, 34, 0)], np.array([15, 13, 4, 3.4, 7]) * s, 9, 'iron', (3, 30.)); o += tube([(0, 33 * s, 0), (0, 37 * s, 0), (0, 44 * s, 0), (0, 46 * s, 0), (0, 40 * s, 0)], np.array([5, 13, 19, 18, 10]) * s, 10, 'iron', (3, 30.)); r = np.random.default_rng(3)
    for i in range(7): a = r.uniform(0, 6.28); o += move(lump(r, 5 * s, 6, 5, 'black'), (8 * s * np.cos(a), 43 * s, 8 * s * np.sin(a)))
    return [(V * np.array([1, 1 if i else s, 1]), N, F, U, m, t) for i, (V, N, F, U, m, t) in enumerate(o)]
def plate(P, th, mat='blade', uv=None, tint=1.):
    """a flat thing cut out of sheet: P its outline (x, y), seen from both sides"""
    P = np.asarray(P, float); n = len(P); lo, hi = P.min(0), P.max(0); c = P.mean(0); uv = uv or (lambda p: np.stack([(p[:, 0] - lo[0]) / (hi[0] - lo[0]), 1 - (p[:, 1] - lo[1]) / (hi[1] - lo[1])], -1)); o = []; Q = np.concatenate([P, c[None]]); U = uv(Q)
    for s in (-1, 1):
        V = np.concatenate([Q, np.full((n + 1, 1), s * th / 2)], 1); F = [[i, (i + 1) % n, n] for i in range(n)]; F = [f if np.cross(V[f[1]] - V[f[0]], V[f[2]] - V[f[0]])[2] * s > 0 else f[::-1] for f in F]; o.append((V, np.tile([0, 0, float(s)], (n + 1, 1)), np.array(F), U[np.array(F)], mat, tint))
    for i in range(n):
        a, b = P[i], P[(i + 1) % n]; q = [(*a, -th / 2), (*b, -th / 2), (*b, th / 2), (*a, th / 2)]; m = quad(q, [(0, 0), (1, 0), (1, .1), (0, .1)], 'iron'); N = m[0][1][0]; out = (a + b) / 2 - c; o += m if N[:2] @ out > 0 else quad(q[::-1], [(0, 0), (1, 0), (1, .1), (0, .1)], 'iron')
    return o
def guillotine():
    """its edge at 0, slanted; hung from two chains"""
    W_ = 150; xs = np.linspace(-W_, W_, 13); r = np.random.default_rng(2); edge = [(x, (x + W_) * .16 + r.uniform(0, 3) * (i % 2)) for i, x in enumerate(xs)]; return plate(edge + [(W_, 150), (-W_, 150)], 5) + block(-W_ - 4, 150, -11, W_ + 4, 176, 11, 'iron', 40) + [m for x in (-95, 95) for m in move(chain(0, 0, 0, 420, 13.), (x, 176, 0))] + [m for x in (-W_ + 14, W_ - 14, 0) for m in tube([(x, 163, -13), (x, 163, 13)], 6, 7, 'iron')]
def pendulum(L):
    """hangs from 0"""
    th = np.linspace(np.pi * 1.08, np.pi * 1.92, 15); R_ = 112; a = [(R_ * np.cos(t), -L + R_ + R_ * np.sin(t)) for t in th]; b = [(R_ * 1.02 * np.cos(t), -L + R_ + 22 + R_ * .62 * np.sin(t)) for t in th[::-1]]; o = []
    for i in range(14):       # a crescent, a slice at a time: the edge at the picture's bottom
        q = [a[i], a[i + 1], b[13 - i], b[14 - i]]
        for s in (-1, 1): P = [(*p, s * (0.6 if j < 2 else 5)) for j, p in enumerate(q)]; u = [(i / 14, 1), ((i + 1) / 14, 1), ((i + 1) / 14, .1), (i / 14, .1)]; m = quad(P, u, 'blade'); o += m if m[0][1][0][2] * s > 0 else quad(P[::-1], u[::-1], 'blade')
        P = [(*b[14 - i], -5), (*b[13 - i], -5), (*b[13 - i], 5), (*b[14 - i], 5)]; m = quad(P, [(0, 0), (.3, 0), (.3, .3), (0, .3)], 'iron'); o += m if m[0][1][0][1] > 0 else quad(P[::-1], [(0, 0), (.3, 0), (.3, .3), (0, .3)], 'iron')
    o += tube([(0, 8, 0), (0, -L + 62, 0)], np.array([[7, 5], [7, 5]]), 6, 'iron', (2, 40.)); [o.extend(tube([(0, y + 5, 0), (0, y - 5, 0)], 11, 7, 'iron', (2, 20.))) for y in (-60, -L * .5, -L + 84)]; o += tube([(0, 0, -16), (0, 0, 16)], 15, 9, 'iron', (3, 20.)); return o
def platform(L, seed=0, top='chain', w=62):
    """its top at 0; hung from one great chain so many units long"""
    r = np.random.default_rng(seed); o = block(-w, -13, -w, w, 0, w, 'boards_', 62) + [m for s in (-1, 1) for m in block(s * w - 4, -16, -w - 3, s * w + 4, 3, w + 3, 'iron', 40) + block(-w - 3, -16, s * w - 4, w + 3, 3, s * w + 4, 'iron', 40)]; o += block(-w, -17, -7, w, -13, 7, 'iron', 40) + block(-7, -17, -w, 7, -13, w, 'iron', 40)
    H = 150
    for a in (-1, 1):
        for b in (-1, 1): p, q = np.array([a * (w - 3), 2, b * (w - 3)], float), np.array([a * 5, H, b * 5], float); d = norm(q - p); e = np.cross(d, [0, 1, 0]); e = norm(e) * 4.2; e2 = np.cross(d, norm(e)) * 4.2; l = np.linalg.norm(q - p); o += [m for v in (e, e2) for m in quad([p - v, p + v, q + v, q - v], [(0, 0), (1, 0), (1, l / 34), (0, l / 34)], 'chain')]
    th = np.linspace(0, 2 * np.pi, 13); o += tube([(11 * np.cos(t), H + 6 + 11 * np.sin(t), 0) for t in th], 3.2, 6, 'iron', (1, 20.), caps=False)
    if top == 'chain': o += chain(0, 0, H + 14, L, 15.)
    for i in range(4): x, z = r.uniform(-w, w), (-w - 3) * r.choice([-1, 1]); o += tube([(x, -14, z), (x + r.normal(0, 2), -30 - r.uniform(0, 30), z)], [1.6, .5], 4, 'rope', (1, 9.))
    return o
def fist(L, seed):
    """what holds the chains of the two that aren't on wheels: a hand, and far too much arm"""
    r = np.random.default_rng(seed); c = Clay((-120, 95, -120), (120, L, 120), 7., seed); y = 172
    c.ell((0, y + 14, 4), (31, 27, 26), 12)
    for i in range(4): x = (i - 1.5) * 15; c.path([(x, y + 22, -22), (x * 1.05, y + 2, -36), (x * 1.0, y - 20, -26), (x * .9, y - 22, -4)], (9.5, 9, 8, 6), 5); c.ell((x * 1.05, y + 2, -37), (10, 10, 10), 4)
    c.path([(26, y + 14, 14), (38, y - 6, -8), (18, y - 16, -34)], (10, 9, 6.5), 7); P = [np.array([0, y + 26, 6.])]; k = 0
    while P[-1][1] < L - 10: k += 1; P.append(np.array([(34 if k % 2 else -22) * r.uniform(.7, 1.2), P[-1][1] + r.uniform(170, 230), r.uniform(-24, 24)]))
    for a, b in zip(P, P[1:]):       # joint after joint
        f = b - a; c.path([a, a + f * .3, a + f * .7, b], (17, 25, 21, 18), 12); c.ell(b, (24, 23, 24), 10)
        for j in (-1, 0, 1): c.path([a + f * .1 + [j * 11, 0, -14], a + f * .5 + [j * 9, 0, -21], a + f * .92 + [j * 9, 0, -16]], (4, 4.5, 4), 5)
    c.tint((0, y, 0), (60, 46, 60), GORE_, .55, .9); return c.rough(1.6, 26, seed).rough(.8, 11, seed + 1)
GORE_ = (.55, .30, .25)
def swaddle(r):
    """what it cradles: wrapped, tied, about as long as Link"""
    z = np.linspace(-72, 72, 13); k = np.array([.2, .55, .7, .85, .95, 1., 1., .9, .7, .62, .78, .7, .2]) * 25; n = r.normal(0, .9, (13, 13)); n[:, -1] = n[:, 0]; o = tube(np.stack([z, 5 * np.cos(z / 40), 0 * z], -1), np.stack([k, k * .9], -1), 12, 'cloth', (3, 48.), noise=n)
    for d in (-46, -20, 6, 30): i = np.interp(d, z, k); o += tube([(d - 2, 5 * np.cos(d / 40), 0), (d + 2, 5 * np.cos(d / 40), 0)], np.array([[i + 1.5, i * .9 + 1.5]] * 2), 10, 'rope', (4, 10.), caps=False)
    return o
def spikes(r, n):
    o = []
    for _ in range(n):
        x = r.uniform(70, 325) * r.choice([-1, 1]); z = r.uniform(PZ0 + 20, PZ1 - 20); h = r.uniform(80, 150); o += tube([(x, PIT - 4, z), (x + r.normal(0, 5), PIT + h * .5, z), (x + r.normal(0, 9), PIT + h, z + r.normal(0, 6))], [6.5, 4.6, .4], 6, 'iron', (1, 30.))
        if r.uniform() < .22: o += move([(V @ np.array([[1, 0, 0], [0, .25, .97], [0, -.97, .25]]).T, N, F, U, m, t) for V, N, F, U, m, t in bundle(r, 92, 16)], (x, PIT + h * .55, z - 40), r.uniform(0, 6))
    return o
def static():
    r = np.random.default_rng(77); g = {}; a = lambda n, ms: g.setdefault(n, []).extend(ms); b = bodies()
    for x, y, z, s, l in CANDLES: a('burning' if l else 'candles', move(candle_(s), (x, y, z), r.uniform(0, 6)))
    for x, y, z, s in FIRES: a('bowls', move(bowl_(s), (x, y, z)))
    for k in 'ABCDEFK': a('bearer_' + k, move(b[k][0], wh(k)[0]))
    # the hall: what hangs, and what has been thrown down at their feet
    for i in range(22): x = r.choice([-1, 1]) * r.uniform(140, 440); z = r.uniform(420, 2060); z += 110 if min(abs(z - q) for q in BEAMS) < 80 else 0; y = r.uniform(120, 330); a('hangs', chain(x, z, y, 420, 11.)); (i % 3 == 0) and a('hangs', move(cage(26, 84), (x, y - 14, z), i)); (i % 3 == 1) and a('hangs', move(bundle(r, 100, 17), (x, y, z), i))
    for k, x, bb in WHO:
        for _ in range(7): a('heaps', move(lump(r, r.uniform(16, 40), 9, 6, 'skullheap', .5, .12), (x + r.choice([-1, 1]) * r.uniform(110, 190), HF + 2, BEAMS[bb] + r.uniform(-120, 90)), r.uniform(0, 6)))
    a('spikes', spikes(r, 84))
    for z in GU: a('ropes', [m for s in (-1, 1) for m in chain(s * 95, z, 200, 330, 13.)]) if False else None
    # the maw: what stands up out of the floor
    for i in range(6): q = ((-50 + 20 * i, HF - 4, MZ + 2 + 5 * abs(i - 2.5)), (r.normal(0, .06), 1, r.normal(0, .06)), r.uniform(24, 34), 9.5); a('gums', B.tooth_(*q, r) + collar(*q, r)) if i not in (2, 3) else None
    for s in (-1, 1): a('gums', move(lump(r, 34, 10, 8, 'flesh', 1.6, .12), (s * 66, HF + 60, MZ)))
    # out of the black water: hands, and much too large
    for i in range(15):
        while True:
            x, z = r.uniform(-390, 390), r.uniform(CZ0 + 150, CZ1 - 150)
            if not (ISL[0] - 120 < z < ISL[1] + 120 and abs(x) < 210): break
        a('reachers', move(arm(r, r.uniform(30, 62), r.uniform(-14, 18), r.uniform(.2, 1.)), (x, WS, z), r.uniform(0, 6.28), r.uniform(2.6, 4.6)))
    for i in range(10): x, z = r.uniform(-400, 400), r.uniform(CZ0 + 60, CZ1 - 60); (abs(x) > 230) and a('chains', chain(x, z, r.uniform(-300, 200), 420, 15.))
    for i in range(12): x, z = r.choice([-1, 1]) * r.uniform(330, 560), r.uniform(KZ0 + 60, KZ1 - 60); y = r.uniform(KY + 160, KTOP - 120); a('dangling', chain(x, z, y, KTOP, 15.)); a('dangling', move(bundle(r, 104, 18), (x, y, z), i))
    for _ in range(40): x, z = r.uniform(-560, 560), r.uniform(KZ0 + 130, KZ1 - 30); (abs(x) > 180) and a('mounds', move(lump(r, r.uniform(20, 58), 9, 6, 'skullheap', .45, .12), (x, KY + 2, z), r.uniform(0, 6)))
    return g
def write():
    if not clay.VOL: place()
    core.OCC.clear()
    begin(); T_h = []; th, fig = maker(T_h); r = np.random.default_rng(9); b = bodies(); val = lambda **k: {a: float(v) for a, v in k.items()}
    def ground(id_, script, at, m, facing=0, values=None, shape=None): th(id_, 'scripted/ground', at, facing, script=script, model=f'own/{m}', shape=f'own/{shape or m}', scale=1, remembered=False, **({'values': values} if values else {}))
    model('flame', ring_glow(), (0, 0, 100), lightless=True)
    for i, (x, y, z, s, l) in enumerate(CANDLES):
        if l: fig(f'flame_{i}', 'flame', (x, y + 12.5 * s, z), 0, 'own/flame', scale=1, values=val(size=s))
    for i, (x, y, z, s) in enumerate(FIRES):
        for j, (dx, dz, k) in enumerate(((0, 0, 3.4), (7, 4, 2.3), (-6, -5, 2.5))): fig(f'fire_{i}_{j}', 'flame', (x + dx * s, y + 43 * s, z + dz * s), 60 * j, 'own/flame', scale=1, values=val(size=k * s))
    # the hall
    for k in 'AF': p = wh(k)[0] + b[k][3]; model(f'head_{k.lower()}', b[k][1], p); fig(f'head_{k.lower()}', 'bearer_head', p, 0, f'own/head_{k.lower()}', scale=1, values=val(most=52, z=p[2]))
    for k, x, bb in WHO: fig(f'groans_{k.lower()}', 'groaning', (x, HF + 420, BEAMS[bb]), values=val(late=2 + 2.3 * 'ACEBDF'.index(k)))
    th('hum', 'sounds/everywhere', (0, 0, 0), what='deep_hum')
    # he's tired: he and what he holds go down together
    p, a_ = wh('T'); x0, z0, x1, z1 = SLAB_; q = ((x0 + x1) / 2, HF + TB, TZ); w, d = (x1 - x0) / 2, (z1 - z0) / 2; r2 = np.random.default_rng(6); bl = []
    for i in range(3):
        for j in range(3): bl += block(-w + 2 * w / 3 * i + .8, r2.uniform(0, 5), -d + 2 * d / 3 * j + .8, -w + 2 * w / 3 * (i + 1) - .8, 90, -d + 2 * d / 3 * (j + 1) - .8, 'idol', 120, r2.uniform(.55, .8))
    solid_model('slab', bl + block(-w + 3, 8, -d + 3, w - 3, 330, d - 3, 'idol', 120, .5), (q[0], q[1] - 6, q[2]), [(-w, 0, -d, w, 200, d)]); ground('slab', 'tired_slab', q, 'slab', values=val(sinks=80, low=TB - 6)); model('tired', move(b['T'][0], (0, 0, 0), a_), p); fig('tired', 'tired', p, 0, 'own/tired', scale=1)
    # blades that fall
    solid_model('guillotine', guillotine(), (0, HF + 200, GU[0] - 14), [(-150, 24, -5, 150, 176, 5)], 3.6)
    for i, z in enumerate(GU): ground(f'blade_{i}', 'guillotine', (0, HF + UP - 24, z), 'guillotine', values=val(late=1.1 * i, falls=UP - 26, rests=(2.6, 2.1, 1.7)[i], half=150))
    # blades that swing
    model('pendulum', pendulum(PL_), (0, HF + 460, PD[0] - 20), 3.6)
    for i, z in enumerate(PD): fig(f'swing_{i}', 'pendulum', (0, 315, z), 0, 'own/pendulum', scale=1, values=val(long=PL_ + 6, wide=46, every=(3.4, 2.9, 2.5)[i], late=.9 * i))
    r3 = np.random.default_rng(15); tq = [((-50 + 20 * i, 6, 5 * abs(i - 2.5)), (r3.normal(0, .07), -1, r3.normal(0, .05)), r3.uniform(66, 98) * (1.1 - .07 * abs(i - 2.5)), 11.5) for i in range(6)]; ts = [m for q in tq for m in B.tooth_(*q, r3)] + gumline([(*q, 0.) for q in tq], r3); model('bite', ts + tube([(-60, 8, 6), (0, 14, -4), (60, 8, 6)], (16, 19, 16), 9, 'flesh', (1, 60.)) + block(-62, 10, -9, 62, 90, 9, 'flesh', 60), (0, HF + 60, MZ - 20), 1.9); fig('bite', 'bite', (0, HF + 142, MZ), 0, 'own/bite', scale=1, values=val(falls=66))
    th('fell_1', 'exits/box', (-200, PIT - 10, (PZ0 + PZ1) / 2), to='bearers.swinging', size=[270, 170, PZ1 - PZ0]); th('fell_2', 'exits/box', (200, PIT - 10, (PZ0 + PZ1) / 2), to='bearers.swinging', size=[270, 170, PZ1 - PZ0])
    # chains
    sh = [(-PS - 3, -16, -PS - 3, PS + 3, 0, PS + 3)]; amb = ROOM['shaft']['amb']
    solid_model('platform', platform(1000, 1), (0, HF, P1[2]), sh); GH = 760
    for n, sd in (('hauled', 21), ('sinking', 22)): q = P4 if n == 'hauled' else PL3; c = B.made('fist_' + n, fist, GH, sd); solid_model(n, platform(0, sd, 'hand') + lit(c.mesh(per=150.), q, amb, 1.8, .8), q, sh)
    ground('platform_1', 'bobbing', P1, 'platform', values=val(up=60, every=6.5, late=0)); ground('platform_2', 'bobbing', P2, 'platform', values=val(up=60, every=6.5, late=3.25)); ground('platform_3', 'sinking', PL3, 'sinking', values=val(down=250, fast=34)); ground('platform_4', 'hauled', P4, 'hauled', values=val(up=EY - HF, fast=62))
    th_ = np.linspace(0, 2 * np.pi, 17); wl = tube([(0, 44 * np.cos(t), 44 * np.sin(t)) for t in th_], 7, 6, 'iron', (1, 30.), caps=False) + tube([(-14, 0, 0), (14, 0, 0)], 9, 8, 'iron') + [m for t in th_[:-1:4] for m in tube([(0, 0, 0), (0, 44 * np.cos(t), 44 * np.sin(t))], 4, 5, 'iron')]; model('wheel', wl, (0, 340, P1[2]), 1.9)
    for i, q in ((1, P1), (2, P2)): fig(f'wheel_{i}', 'wheel', (q[0], 352, q[2] + 46), 0, 'own/wheel', scale=1, values=val(of=i))
    th('fell_3', 'exits/box', (0, WS + 40, (CZ0 + CZ1) / 2), to='bearers.chains', size=[880, 130, CZ1 - CZ0]); th('drip', 'sounds/here', (0, -400, CZ0 + 500), what='dripping'); fig('below_you', 'below_you', (0, WS, CZ0 + 600))
    # the great one
    q = (0, KY + 7, LZ); solid_model('lift', platform(KTOP - KY + 260, 5), (0, KY + 330, LZ), sh); ground('lift', 'great_lift', q, 'lift', values=val(face=GAL - KY - 257, top=GAL - KY - 7, tx=0, ty=KY + 690, tz=KZ0 + 440)); p = wh('K')[0]; hp = p + b['K'][3]; model('great_head', b['K'][1], hp); model('great_jaw', b['K'][2], hp + JAW); v_ = val(jx=-JAW[0], jy=JAW[1], jz=JAW[2], face=GAL - 250, y=hp[1]); fig('great_head', 'great_head', hp, 0, 'own/great_head', scale=1, values=v_); fig('great_jaw', 'great_jaw', hp + JAW, 0, 'own/great_jaw', scale=1, values=v_)
    q = p + np.array([0, 196, -158]) * B.KK * np.array([1, 1, 1]); model('swaddled', move(swaddle(np.random.default_rng(3)), (0, 0, 0), .15, 1.5), q, 2.); fig('swaddled', 'swaddled', q, 0, 'own/swaddled', scale=1); q = p + np.array([0, 240, -26]) * B.KK; model('great_heart', lump(np.random.default_rng(61), 40, 16, 12, 'flesh', 1.05, .10), q, shade=(.70, .30, .27)); fig('great_heart', 'beating', q, 0, 'own/great_heart', scale=1, values=val(late=0))
    for n, z, f, t, s_ in (('hall', HZ + 20, (0, 250, 400), (0, 40, 1300), 3.5), ('great', KZ0 + 24, (150, KY + 60, KZ0 + 30), (-20, KY + 640, KZ0 + 520), 4.)): fig(f'reveal_{n}', 'reveal', (0, 0, z), values=val(fx=-f[0], fy=f[1], fz=f[2], tx=-t[0], ty=t[1], tz=t[2], long=s_, low=0. if n == 'hall' else KY))
    th('out', 'exits/box', (0, GAL, KZ0 - 44), to='supper.start', size=[98, 112, 50])
    sp = lambda x, y, z, f=180, **k: dict(at=P3(x, y, z), facing=fa(f), **k)
    d = dict(like='shadow_temple', light='inside_ganons_castle', music='bottom_of_the_well', spawns=dict(start=sp(0, 0, 50), hall=sp(0, 0, 300), aisle=sp(0, HF, 660), tired=sp(90, HF, SZ0 + 30), blades=sp(90, HF, GZ0 + 30), swinging=sp(0, HF, PZ0 + 14), maw=sp(0, HF, PZ1 - 40), chains=sp(0, HF, CZ0 + 34), isle=sp(30, HF + 10, ISL[0] + 60), ending=sp(0, EY, END + 40), great=sp(0, KY, KZ0 + 40), gallery=sp(0, GAL, KZ0 + 30)), things=T_h)
    json.dump(d, open(os.path.join(WORLD, 'places', 'bearers', 'place.json'), 'w'), indent=1); print(len(T_h), 'things', len(MODELS), 'models', sum(MODELS.values()), 'triangles in them')
