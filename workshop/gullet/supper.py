"""What stands and moves at the table, and in what lies behind the host."""
from hold import *
import hold, diners as D, level
CX = {'bowed': 336, 'child': 312}; SX_ = 378
def spot(n):
    """-> where, which way it's turned"""
    if n == 'host': return np.array(HOST, float), 0.
    k, s, z = next(q for q in SEATS if q[0] == n); return np.array([s * CX.get(k, SX_), FL + (D.CHAIR if k == 'child' else 0), z], float), s * np.pi / 2
BELLY = np.array([0, FL + 178 * D.ZS['host'], HOST[2] - 146.])
def table_():
    """name -> clay, where it's lit, turn, gain"""
    o = {n: (n, *spot(n), 1.8) for n in D.ZS}
    for i, (s, z) in enumerate(SING): o[f'sing{i}'] = (f'sing{i}', np.array([s * (SX + 34), 124, z], float), s * np.pi / 2, 1.8)
    for s, z in SLAPS: o[f'slap_{z}'] = ('slap', np.array([s * (TW + 18), 26, z], float), np.pi if s > 0 else 0., 1.9)
    for i, (s, z, x) in enumerate(STABS): o[f'stab_{i}'] = ('stab', np.array([x, 70, z], float), np.pi if s > 0 else 0., 1.9)
    for i, n in ((-1, 'lidl'), (1, 'lidr')): o[n] = (n, BELLY + [0, 0, -14 - 5 * i], 0., 1.8)
    for i in range(3): o[f'weave{i}'] = (f'weave{i}', np.array([0, WH - 60, WZ0 + 430], float), 0., 2.3); o[f'crawl{i}'] = (f'crawl{i}', np.array([0, 0, DZ0 + 700], float), np.pi, 2.1)
    return o
def place():
    from concurrent.futures import ProcessPoolExecutor
    with ProcessPoolExecutor(8) as ex: list(ex.map(D.get, list(D.WHO_)))
    portraits(); occ = volumes(); f = os.path.join(KEEP, 'occ_supper.pkl'); new = pickle.dumps(occ)
    if not os.path.exists(f) or open(f, 'rb').read() != new: open(f, 'wb').write(new)
    return occ
def boxes_(c, p, a, size):
    """shade boxes of clay that may be turned a quarter"""
    if not a: return shadow_boxes(c, p, size)
    o = []
    for b in shadow_boxes(c, np.zeros(3), size): V = np.array([[b[0], b[1], b[2]], [b[3], b[4], b[5]]]) @ np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]).T + p; o.append(np.concatenate([V.min(0), V.max(0)]).astype(np.float32))
    return o
def turn_(v, a): return np.array([np.cos(a) * v[0] + np.sin(a) * v[2], v[1], -np.sin(a) * v[0] + np.cos(a) * v[2]])
def volumes():
    occ = []; clay.VOL.clear()
    for n, (k, p, a, _) in table_().items():
        if k in ('slap', 'stab', 'lidl', 'lidr') or k[:4] in ('weav', 'craw'): continue
        v = D.get(k); clay.VOL.append((Turned(v[0], a) if a else v[0], p)); occ += boxes_(v[0], p, a, 68.)
        if v[1] is not None: q = p + turn_(v[2], a); clay.VOL.append((Turned(v[1], a) if a else v[1], q)); occ += boxes_(v[1], q, a, 68.)
    return occ
def dress(n):
    """a body lit where it is and turned as it is there, about its own spot: body, head, jaw, where the head's neck is"""
    if not clay.VOL: volumes()
    k, p, a, g = table_()[n]; v = D.get(k); am = amb_at(p[2]); per = 150. * (1.4 if k in D.ZS or k[:4] == 'sing' else 1.); t = lambda ms, q: move(lit(ms, q, am, g, .74, a), (0, 0, 0), a); b = t(v[0].mesh(per=per) + v[3], p); h = j = []; q = np.zeros(3)
    if v[1] is not None: q = turn_(v[2], a); h = t(v[1].mesh(per=per, seed=3) + v[4], p + q)
    if len(v) > 5: j = t(v[5].mesh(per=per, seed=4) + v[6], p + q + D.hinge())
    return n, b, h, j, q
_D = {}
def dressed():
    f = os.path.join(KEEP, 'bodies_supper.pkl'); sg = hashlib.sha1(src('clay.py', 'mesh.py', 'bearers.py', 'diners.py', 'rooms_supper.py') + repr(sorted((n, k, p.tolist(), a, g) for n, (k, p, a, g) in table_().items())).encode()).hexdigest()
    if not _D and os.path.exists(f):
        a, v = pickle.load(open(f, 'rb')); a == sg and _D.update(v)
    if not _D:
        from concurrent.futures import ProcessPoolExecutor
        with ProcessPoolExecutor(8) as ex:
            for k, *r in ex.map(dress, sorted(table_(), key=lambda n: n != 'host')): _D[k] = r
        pickle.dump((sg, _D), open(f, 'wb'))
    return _D
# ---------------------------------------------------------------- portraits: painted from the very ones who sit there
def portraits():
    p = os.path.join(KEEP, 'pictures_supper.pkl'); sg = hashlib.sha1(src('diners.py', 'bearers.py')).hexdigest()
    if os.path.exists(p) and os.path.exists(p + '.sig') and open(p + '.sig').read() == sg: return
    o = {}; W, H = 160, 216
    for i, n in enumerate(('blind', 'eyes', 'sewn', 'child', 'split', None)):
        r = np.random.default_rng(i); y, x = np.mgrid[0:H, 0:W]; bg = np.array([.105, .075, .050]) * (1.5 - np.hypot((x - W / 2) / W, (y - H * .42) / H) * 1.7)[..., None]
        if n:
            v = D.get(n); im = np.asarray(look(v[0].mesh() + v[3] + move(v[1].mesh() + v[4], v[2]), None, (-6, (-24, 20, 26, -18, 12)[i]), (W, H), k=.40 if n != 'child' else .5, mid=v[2] + [0, -30, 0])).astype(float) / 255; m = np.abs(im - np.array([24, 26, 34]) / 255).sum(-1) > .03; m = gaussian_filter(m.astype(float), .8)[..., None]; a = im * np.array([.86, .66, .46]) + gaussian_filter(r.normal(0, 1, (H, W)), 1.2)[..., None] * .05; bg = bg * (1 - m) + a * m
            cl = np.clip((y - H * .70) / 20, 0, 1)[..., None] * m; bg = bg * (1 - .82 * cl)       # dressed in black
        cr = gaussian_filter(r.normal(0, 1, (H, W)), 2.6); cr = np.exp(-(cr / cr.std() / .05) ** 2); bg = bg * (1 - .45 * cr)[..., None]; e = np.minimum(np.minimum(x, W - x), np.minimum(y, H - y)); bg = bg * np.clip(e / 16, .25, 1)[..., None]; o[f'portrait{i}'] = np.concatenate([np.clip(bg, 0, 1), np.ones((H, W, 1))], -1), 'opaque'
    pickle.dump(o, open(p, 'wb')); open(p + '.sig', 'w').write(sg)
# ---------------------------------------------------------------- what's on the table
def disc(R, mat, y=0., rim=.12, sx=1., sz=1., tint=1., uv=(3, 40.)):
    o = tube([(0, y, 0), (0, y + R * .03, 0), (0, y + R * rim, 0), (0, y + R * rim + 1.4, 0), (0, y + R * .05, 0), (0, y + R * .04, 0)], [R * .55, R * .62, R, R * .99, R * .62, .5], 22, mat, uv, tint=tint); return [(V * np.array([sx, 1, sz]), N, F, V[F][..., [0, 2]] / 110 + .5, m, t) for V, N, F, U, m, t in o]
def goblet(h=66, full_=True):
    o = tube([(0, 0, 0), (0, 3, 0), (0, 7, 0), (0, h * .42, 0), (0, h * .50, 0), (0, h * .64, 0), (0, h * .85, 0), (0, h, 0), (0, h, 0), (0, h * .86, 0)], np.array([15, 14, 4, 3.4, 8, 16, 18, 17, 15.5, 15]) * h / 66, 11, 'iron', (3, 30.)); return o + ([(np.concatenate([[[0, h * .9, 0]], [[15.6 * h / 66 * np.cos(a), h * .9, 15.6 * h / 66 * np.sin(a)] for a in np.linspace(0, 2 * np.pi, 12)]]), np.tile([0, 1., 0], (13, 1)), np.array([[0, i + 1, i] for i in range(1, 12)]), np.zeros((11, 3, 2)) + .3, 'gum', .9)] if full_ else [])
def stick():
    o = tube([(0, 0, 0), (0, 4, 0), (0, 10, 0), (0, 40, 0), (0, 46, 0), (0, 52, 0), (0, 90, 0), (0, 95, 0), (0, 98, 0)], [17, 15, 4.5, 3.4, 7, 3.6, 3.2, 8, 9], 9, 'iron', (3, 30.))
    for s in (-1, 1): o += tube([(0, 50, 0), (s * 12, 46, 0), (s * 23, 56, 0), (s * 24, 74, 0), (s * 24, 77, 0), (s * 24, 80, 0)], [3, 3, 3, 3, 7, 8.5], 7, 'iron', (1, 30.))
    return o
def flat(ms, y=2.): return [(np.stack([V[:, 0], V[:, 2] + y, -V[:, 1]], -1), np.stack([N[:, 0], N[:, 2], -N[:, 1]], -1), F, U, m, t) for V, N, F, U, m, t in ms]
def knife(L=250):
    B_ = [(-20, 0), (20, 0), (23, L * .5), (21, L * .82), (10, L * .95), (-8, L), (-19, L * .9)]; return flat(plate([(x, -y) for x, y in B_][::-1], 4, 'blade'), 0) if False else [(np.stack([V[:, 0], V[:, 2], V[:, 1]], -1), np.stack([N[:, 0], N[:, 2], N[:, 1]], -1), F[:, ::-1], U[:, ::-1], m, t) for V, N, F, U, m, t in plate(B_, 5, 'silver')]
def roast(r):
    """ribs one walks through"""
    o = move(disc(120, 'silver', 0, .05, 1.02, .82), (0, 0, 0)); P = []
    for i in range(7):
        z = -72 + 24 * i; h = 146 - 1.6 * (i - 3) ** 2
        for s in (-1, 1): a = np.linspace(.0, 1, 9); x = s * (8 + 72 * np.sin(np.pi * .62 * a ** .8)); y = h - (h - 10) * a ** 1.7 + 4; q = np.stack([x, y, z + 7 * np.sin(a * 3) + r.normal(0, 1.5, 9)], -1); o += tube(q, np.array([[8, 5.5]] * 5 + [[7.4, 5], [6.8, 4.6], [6, 4], [4.5, 3]]), 8, 'fang', (1, 90.), tint=.92); o += tube(q[1:6] + [s * 3, 3, 0], np.array([5, 9, 11, 8, 3]) * r.uniform(.8, 1.15), 7, 'gum', (2, 40.), noise=r.normal(0, 1.2, (5, 8)), tint=.8)
        P.append((r.normal(0, 1), h + 8, z))
    for p in P: o += move(lump(r, 15, 8, 6, 'fang', .8, .1), p)
    o += tube(P, 11, 8, 'gum', (2, 40.), tint=.7)
    for i in range(20): a = r.uniform(0, 6.28); R_ = r.uniform(94, 114); x, z = R_ * np.cos(a), R_ * .82 * np.sin(a); (abs(x) > 50) and o.extend(move(lump(r, r.uniform(8, 15), 8, 6, 'skullheap', .75, .1), (x, 10, z), r.uniform(0, 6)))
    return o
def dome_(R):
    a = np.linspace(0, np.pi / 2 * .985, 12); P = np.stack([0 * a, R * .98 * np.sin(a), 0 * a], -1); rr = R * np.cos(a) ** .8; o = tube(P, rr, 24, 'silver', (3, 110.), caps=False); o += tube(P * np.array([1, .985, 1]), rr * .985, 24, 'silver', (3, 110.), inward=True, tint=.42); o += tube([(0, 3, 0), (0, -3, 0)], R * 1.03, 24, 'silver', (6, 20.), caps=False); o += tube([(0, R * .97, 0), (0, R * 1.03, 0), (0, R * 1.10, 0), (0, R * 1.2, 0), (0, R * 1.24, 0)], [5, 5, 12, 10, 3], 10, 'silver', (2, 20.)); return o
def lights(P, s): return [(V, N, F, U, m, Lit(np.ones((len(V), 3)))) for p in P for V, N, F, U, m, t in move(ring_glow(), p, 0, s)]
def growth(r, n, box):
    o = []
    for _ in range(n): o += move(lump(r, r.uniform(16, 46), 10, 8, 'flesh', r.uniform(.6, 1.1), .12), [r.uniform(*b) if len(b) == 2 else r.choice(b) for b in box], r.uniform(0, 6))
    return o
def static():
    r = np.random.default_rng(78); g = {}; a = lambda n, ms: g.setdefault(n, []).extend(ms); b = dressed()
    for x, y, z, s, l in CANDLES: a('burning' if l else 'candles', move(candle_(s), (x, y, z), r.uniform(0, 6)))
    for n in D.ZS: a('at_table', move(b[n][0], spot(n)[0]))
    for n in ('sing%d' % i for i in range(5)): a('singers', move(b[n][0], table_()[n][1]))
    # chairs, plates, cups, and what's on them
    for k, s, z in SEATS:
        X_ = CX.get(k, SX_); top = 190 if k != 'child' else 260; w = 104 if k != 'child' else 70; x0 = s * (X_ + (78 if k != 'child' else 56)); a('chairs', block(*sorted((x0, x0 + s * 14))[:1], FL, z - w, *sorted((x0, x0 + s * 14))[1:], top, z + w, 'boards_', 90)); [a('chairs', move(lump(r, 17, 9, 7, 'skullheap', 1.1, .08), (x0 + s * 7, top + 12, z + q * (w - 10)))) for q in (-1, 1)]
        if k == 'child': a('chairs', block(*sorted((s * (X_ - 40), s * (X_ + 60)))[:1], FL, z - 62, *sorted((s * (X_ - 40), s * (X_ + 60)))[1:], FL + D.CHAIR - 8, z + 62, 'boards_', 90))
        if k != 'bowed': a('table', move(disc(44, 'china', 0, .13, tint=.85), (s * 160, 0, z)))
        else: a('table', move(disc(58, 'china', 0, .10, tint=.85), (s * 166, 0, z))); a('table', move([m for m in tube([(0, 0, 0), (6, 60, 0), (16, 130, 0), (20, 150, 0)], np.array([[13, 5], [4, 3], [5, 3], [9, 4]]), 8, 'silver', (1, 60.))], (s * 206, 58, z), 1.2))
        if k in ('eyes', 'blind'): [a('eyes', move(ball(R_, 'eye', 10), (s * 160 + x, 6 + R_ * .8, z + zz), t_)) for R_, x, zz, t_ in ((13, -8, -10, .4), (12, 14, 4, 2.6), (11, -10, 14, 5.), (10, 2, 2, 1.2))]
        elif k == 'child': a('table', move(lump(r, 22, 9, 7, 'doll', .9, .05), (s * 160, 18, z)))
        elif k != 'bowed': a('table', move(lump(r, 27, 11, 8, 'gum' if k == 'belly' else 'skullheap', .62, .14), (s * 160, 12, z)))
        if k != 'bowed': a('table', move(goblet(r.uniform(56, 74)), (s * 204, 0, z - 74))); f = flat(D.fork_(190)); a('table', move(f, (s * 112, 1, z + 62), s * -np.pi / 2 + r.normal(0, .15), .62))
    for x, z in STICKS: a('table', move(stick(), (x, 0, z)))
    a('table', disc(128, 'silver', 0, .05) and move(disc(128, 'silver', 0, .05), (0, 0, 90))); a('roast', move(roast(np.random.default_rng(7)), (0, 0, sum(ROAST) / 2)))
    L = GAP[1] - GAP[0]; a('table', move(knife(L + 66), (0, 1, GAP[0] - 20))); a('table', move(tube([(0, 0, 0), (0, 0, -30), (0, 0, -60), (0, 0, -92)], np.array([[17, 5], [15, 6], [18, 6], [12, 5]]), 9, 'boards_', (2, 50.)), (0, 5, GAP[0] - 18)))
    for i in range(16): x = r.choice([-1, 1]) * r.uniform(80, 215); z = r.uniform(230, 1830); (min(abs(z - q[2]) for q in SEATS) > 90 and not GAP[0] - 40 < z < GAP[1] + 40 and not ROAST[0] - 40 < z < ROAST[1] + 40) and a('table', move(lump(r, r.uniform(9, 19), 9, 7, r.choice(['skullheap', 'gum', 'wax']), r.uniform(.6, .9), .12), (x, 7, z), r.uniform(0, 6)))
    for z in (350, 985, 1610):     # overhead
        th_ = np.linspace(0, 2 * np.pi, 17); q = [(96 * np.cos(t), 440, z + 96 * np.sin(t)) for t in th_]; a('over', tube(q, 5, 6, 'iron', (1, 30.), caps=False)); a('over', chain(0, z, 440, 590, 14.)); [a('over', tube([q[i], (0, 520, z)], 2, 5, 'iron', (1, 30.))) for i in (0, 4, 8, 12)]; c = [q[i] for i in range(0, 16, 2)]; [a('over', move(candle_(1.5), p)) for p in c]; a('over', lights([(p[0], p[1] + 19, p[2]) for p in c], 1.6)); [a('over', move(bundle(r, 62, 11), (q[i][0], 436, q[i][2]), i)) for i in (1, 7, 11)]
    for s, z, i in FRAMES:
        x = s * (DX - 9); p = [(x, 196, z - s * 78), (x, 196, z + s * 78), (x, 410, z + s * 78), (x, 410, z - s * 78)]; uv = [(1, 1), (0, 1), (0, 0), (1, 0)]; m = quad(p, uv, f'portrait{i}', 1.); a('frames', m if m[0][1][0][0] * s < 0 else quad(p[::-1], uv[::-1], f'portrait{i}', 1.))
        for y0, y1, z0, z1 in ((186, 200, -90, 90), (406, 420, -90, 90), (186, 420, -90, -76), (186, 420, 76, 90)): a('frames', block(min(x, x - s * 12), y0, z + z0, max(x, x - s * 12), y1, z + z1, 'iron', 40, 1.5))
    for _ in range(46): x = r.choice([-1, 1]) * r.uniform(470, 700); a('heaps', move(lump(r, r.uniform(20, 46), 9, 6, 'skullheap', .5, .12), (x, FL + 2, r.uniform(-100, 2150)), r.uniform(0, 6)))
    # her hair
    for _ in range(64):
        x, z = r.uniform(-WX + 20, WX - 20), r.uniform(WZ0 + 40, WZ1 - 40); L_ = r.uniform(110, 300) if abs(x) < 150 else r.uniform(200, 440); w = r.uniform(40, 110); a('hair', card((x, WH, z), w, L_, r.uniform(0, 3.1), 'hair', (0, 0, w / 48, 1)))
    for _ in range(34): s = r.choice([-1, 1]); z = r.uniform(WZ0 + 30, WZ1 - 30); y0 = r.uniform(20, 300); p = np.array([s * WX, y0, z]); q = np.array([r.uniform(-WX, WX), WH, z + r.uniform(-160, 160)]); t = np.linspace(0, 1, 8)[:, None]; a('strands', tube(p + (q - p) * t - [0, 1, 0] * np.sin(np.pi * t) * r.uniform(20, 90), r.uniform(1.2, 3.4), 5, 'rope', (1, 40.), tint=.30))
    for i in range(16):
        s = r.choice([-1, 1]); x, z = s * r.uniform(190, 320), WZ0 + 60 + 48 * i; y = r.uniform(180, 360); a('cocoons', move(bundle(r, r.uniform(96, 150), r.uniform(17, 27)), (x, y, z), i)); a('strands', tube([(x, y - 4, z), (x + r.uniform(-8, 8), WH, z)], 2.6, 5, 'rope', (1, 40.), tint=.30))
    for _ in range(26): s = r.choice([-1, 1]); a('cocoons', move(lump(r, r.uniform(14, 40), 9, 6, 'skullheap', .45, .12), (s * r.uniform(170, 330), 2, r.uniform(WZ0 + 40, WZ1 - 40)), r.uniform(0, 6)))
    # the way to the heart and what it hangs from
    H_ = np.array(HB, float)
    for i in range(18):
        a_ = r.uniform(0, 6.28); e = np.array([[HX * np.cos(a_) * 1.05, r.uniform(200, 440), HB[2] + 350 * np.sin(a_)], [r.uniform(-280, 280), 442, HB[2] + r.uniform(-280, 280)]][i % 2]); d = norm(e - H_); p0 = H_ + d * 58 + [0, 24, 0]; t = np.linspace(0, 1, 9)[:, None]; w = r.uniform(6, 17); a('vessels', tube(p0 + (e - p0) * t + r.normal(0, 14, 3) * np.sin(np.pi * t) + [0, -1, 0] * np.sin(np.pi * t) * r.uniform(0, 46), w * (1 + .6 * np.abs(t[:, 0] - .5)), 8, 'flesh', (2, 60.), noise=r.normal(0, w * .08, (9, 9)), tint=r.uniform(.7, 1.1)))
    a('vessels', growth(r, 40, ((-HX, HX, -HX + 10, HX - 10), (4, 330), (HZ0 + 30, HZ1 - 30)))); a('vessels', growth(r, 26, ((-300, 300), (436, 442), (HZ0 + 30, HZ1 - 30)))); return g
def write():
    if not clay.VOL: place()
    core.OCC.clear(); begin(); T_h = []; th, fig = maker(T_h); b = dressed(); W_ = table_(); val = lambda **k: {a: float(v) for a, v in k.items()}
    def ground(id_, script, at, m, facing=0, values=None, shape=None): th(id_, 'scripted/ground', at, facing, script=script, model=f'own/{m}', shape=f'own/{shape or m}', scale=1, remembered=False, **({'values': values} if values else {}))
    model('flame', ring_glow(), (0, 0, 100), lightless=True)
    for i, (x, y, z, s, l) in enumerate(CANDLES):
        if l: fig(f'flame_{i}', 'flame', (x, y + 12.5 * s, z), 0, 'own/flame', scale=1, values=val(size=s))
    # the lid, and those who turn round
    model('cloche', dome_(120), (0, 6, 90), 2.2); fig('cloche', 'cloche', (0, 7, 90), 0, 'own/cloche', scale=1)
    for n, most, fast in (('sewn', 62, 1.6), ('blind', 70, 2.4), ('belly', 58, 5.), ('split', 48, 1.1), ('long', 76, 1.5), ('eyes', 62, 2.2), ('child', 55, 9.)):
        p, a = spot(n); q = p + b[n][3]; model(f'head_{n}', b[n][1], q); fig(f'head_{n}', 'diner', q, 0, f'own/head_{n}', scale=1, values=val(base=90 if a > 0 else -90, most=most, fast=fast, late='sewn blind belly split long eyes child'.split().index(n) * .23))
    for s, z in SLAPS: q = W_[f'slap_{z}'][1]; model(f'slap_{z}', b[f'slap_{z}'][0], q); fig(f'slap_{z}', 'slap', (s * (TW + 18), 0, z), 0, f'own/slap_{z}', scale=1, values=val(side=s, late={556: 0, 985: 1.3}[z], rests={556: 1.9, 985: 2.6}[z]))
    for i, (s, z, x) in enumerate(STABS): model(f'stab_{i}', b[f'stab_{i}'][0], W_[f'stab_{i}'][1]); fig(f'stab_{i}', 'stab', (x, 0, z), 0, f'own/stab_{i}', scale=1, values=val(up=170, late=1.1 * i, rests=1.2))
    q = spot('host')[0] + b['host'][3]; model('host_head', b['host'][1], q); model('host_jaw', b['host'][2], q + D.hinge()); fig('host_head', 'host_head', q, 0, 'own/host_head', scale=1, values=val(at=TL - 250), radius=0); fig('host_jaw', 'host_jaw', q + D.hinge(), 0, 'own/host_jaw', scale=1)
    for n, s in (('lidl', -1), ('lidr', 1)): solid_model(n, b[n][0], W_[n][1], [(-60, -70, -14, 60, 90, 14)]); p = os.path.join(WORLD, 'models', n, 'level.json'); ground(n, 'host_hand', W_[n][1], n, values=val(by=-s * 178))
    mid = (GAP[0] + GAP[1]) / 2; th('fell_1', 'exits/box', (0, FL - 10, (mid - 150) / 2), to='supper.table', size=[1450, 150, mid + 150]); th('fell_2', 'exits/box', (0, FL - 10, (mid + DE) / 2), to='supper.knife', size=[1450, 150, DE - mid]); th('hum', 'sounds/everywhere', (0, 0, 0), when='not last_heart.on', what='deep_hum'); fig('at_dinner', 'at_dinner', (0, 60, 900))
    # tongues
    for i, (s, z) in enumerate(SING): t = move(D.tongue(400, 62), (0, 0, 0), np.pi if s > 0 else 0.); solid_model(f'tongue_{i}', t, (s * SX, 0, z), [tuple(np.array([0, -16, -56, 388, -2, 56]) if s < 0 else np.array([-388, -16, -56, 0, -2, 56]))], 2.); ground(f'tongue_{i}', 'tongue', (s * SX, 0, z), f'tongue_{i}', values=val(by=-s * 330, late=1.1 * i, out=3.3, inside=1.7))
    th('fell_3', 'exits/box', (0, TP - 10, (TZ0 + TZ1) / 2), to='supper.singing', size=[SX * 2, 190, TZ1 - TZ0]); fig('reveal_sing', 'reveal', (0, 0, TZ0 + 16), values=val(fx=0, fy=190, fz=TZ0 + 70, tx=0, ty=-60, tz=TZ0 + 640, long=2.6, low=0))
    # the weaver
    p = W_['weave0'][1]
    for i in range(3): model(f'weaver_{i}', b[f'weave{i}'][0], p)
    fig('weaver', 'weaver', (0, WH - 2, WZ1 - 170), 0, 'own/weaver_0', scale=1, values=val(low=WZ0 + 60, high=WZ1 - 60, wide=WX - 90, drop=246)); [fig(f'weaver_arms_{i}', 'weaver_arms', (0, WH - 2, WZ1 - 170), 0, f'own/weaver_{i}', scale=1, values=val(way=1 if i == 1 else -1, up=WH - 2)) for i in (1, 2)]
    r = np.random.default_rng(12)
    for i, k in enumerate(KNOTS):
        q = np.array(k, float); e = np.array([(-40, 0, 40)[i], 206, WZ1 - 6]) - q; t = np.linspace(0, 1, 9)[:, None]; w = np.array([(np.sign(q[0]) * WX), q[1] + 60, q[2] + 20]) - q; ms = lump(r, 24, 12, 9, 'rope', 1.2, .16) + lump(r, 27, 10, 8, 'hair', 1.2, .10) + tube(e * t - [0, 1, 0] * np.sin(np.pi * t) * 36, 5, 6, 'rope', (2, 30.)) + tube(w * t, 6, 6, 'rope', (2, 30.)) + [m for _ in range(5) for m in card((r.uniform(-14, 14), 6, r.uniform(-14, 14)), 26, 68, r.uniform(0, 3), 'hair')]; model(f'knot_{i}', [(*m[:5], np.array([.62, .46, .40]) if m[4] == 'rope' else 1.) for m in ms], q, 1.8); fig(f'knot_{i}', 'knot', q - [0, 30, 0], 0, None, radius=30, height=80, values=val(of=i)); fig(f'knot_{i}_seen', 'knot_seen', q, 0, f'own/knot_{i}', scale=1, values=val(of=i))
    ms = [m for i in range(26) for m in card((r.uniform(-62, 62), r.uniform(126, 210), r.uniform(-7, 7)), r.uniform(28, 46), 220, r.normal(0, .25), 'hair')] + [m for i in range(15) for m in tube([(-56 + 8 * i, 212, r.uniform(-4, 4)), (-56 + 8 * i + r.normal(0, 4), 110, r.uniform(-8, 4)), (-56 + 8 * i + r.normal(0, 5), 0, r.uniform(-4, 4))], r.uniform(3, 6.5), 6, 'rope', (2, 30.), tint=.36)]; solid_model('curtain', ms, (0, 0, WZ1 - 16), [(-64, 0, -8, 64, 150, 8)]); ground('curtain', 'curtain', (0, 0, WZ1 - 16), 'curtain')
    model('talker', bundle(np.random.default_rng(3), 108, 20), (-150, 176, WZ0 + 120), 1.7); fig('talker', 'talker', (-150, 176, WZ0 + 120), 0, 'own/talker', scale=1); fig('whisper', 'whisper', (-150, 0, WZ0 + 120), radius=26, height=60)
    # what comes after you
    p = W_['crawl0'][1]
    for i in range(3): model(f'crawler_{i}', b[f'crawl{i}'][0], p)
    fig('crawler', 'crawler', (0, 0, DZ0 - 170), 0, 'own/crawler_0', scale=1, values=val(when=DZ0 + 330, first=DZ0 - 10, last=DZ1 - 152, low=DZ0)); [fig(f'crawler_arm_{i}', 'crawler_arm', (0, 0, DZ0 - 170), 0, f'own/crawler_{i}', scale=1, values=val(way=1 if i == 1 else -1)) for i in (1, 2)]
    for i, (a, c) in enumerate(HOLES): th(f'fell_{4 + i}', 'exits/box', (0, -330, (a + c) / 2), to='supper.chased', size=[DW * 2, 190, c - a])
    # the heart
    r = np.random.default_rng(66); hm = D.get('heart')[0].mesh('flesh', per=150.); _ = lump(r, 74, 22, 16, 'flesh', 1.12, .07) + [m for x, y, z, s in ((-30, 52, 10, 34), (34, 58, -8, 30), (6, 40, -40, 32)) for m in move(lump(r, s, 12, 9, 'flesh', 1., .08), (x, y, z))] + [m for x, z, w in ((-26, 8, 15), (22, -4, 18), (2, 30, 12)) for m in tube([(x, 50, z), (x * 1.5, 96, z), (x * 2.6, 134, z * 1.4)], [w, w * .9, w * 1.1], 9, 'flesh', (2, 40.))]
    model('heart_live', hm, HB, shade=(1.5, 1.05, .95)); model('heart_dead', hm, HB, shade=(.42, .38, .44)); fig('last_heart', 'last_heart', (HB[0], 0, HB[2]), radius=62, height=230, values=val(ends=3)); fig('heart_live', 'heart_live', HB, 0, 'own/heart_live', scale=1); fig('heart_dead', 'heart_dead', HB, 0, 'own/heart_dead', scale=1)
    for s in (-1, 1): m = [q for j in range(5) for q in move(lump(np.random.default_rng(80 + j + 9 * s), 34, 11, 8, 'flesh', .8, .12), (s * (14 + 22 * (j % 2)), 14 + 26 * j, 0))]; solid_model(f'plug_{"l" if s < 0 else "r"}', m, (s * 4, 0, HZ1 + 8), [(min(0, s * 56), 0, -12, max(0, s * 56), 130, 12)]); ground(f'plug_{"l" if s < 0 else "r"}', 'plug', (s * 2, 0, HZ1 + 8), f'plug_{"l" if s < 0 else "r"}', values=val(by=-s * 66))
    th('out', 'exits/box', (0, 0, HZ1 + 190), to='gullet.woken', size=[98, 112, 40]); fig('your_turn', 'your_turn', (0, 0, HZ1 + 130)); th('drip', 'sounds/here', (0, 0, HZ0 + 300), what='dripping')
    sp = lambda x, y, z, f=180, **k: dict(at=P3(x, y, z), facing=fa(f), **k)
    d = dict(like='shadow_temple', light='inside_ganons_castle', music='bottom_of_the_well', spawns=dict(start=sp(0, 8, 90), table=sp(0, 0, 240), roast=sp(0, 0, 630), knife=sp(0, 0, 1112), host=sp(0, 0, 1560), belly=sp(0, 0, TL + 60), singing=sp(0, 0, TZ0 + 30), weaver=sp(0, 0, WZ0 + 40), hair=sp(-150, 0, WZ1 - 160), chased=sp(0, 0, DZ0 + 60), corridor=sp(0, 0, DZ1 - 300), heart=sp(0, 0, HZ0 + 30), home=sp(0, 0, HZ1 + 60)), things=T_h)
    json.dump(d, open(os.path.join(WORLD, 'places', 'supper', 'place.json'), 'w'), indent=1); print(len(T_h), 'things', len(MODELS), 'models', sum(MODELS.values()), 'triangles in them')
