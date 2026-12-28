"""What stands and moves behind the boarded door."""
from base import *
def cradle():
    o = block(-15, 9, -25, 15, 12, 25, 'boards_', 40)
    for a, b in (((-16.5, 9, -25), (-14, 25, 25)), ((14, 9, -25), (16.5, 25, 25)), ((-16.5, 9, -27), (16.5, 24, -25)), ((-16.5, 9, 25), (16.5, 36, 27))): o += block(*a, *b, 'boards_', 40)
    for z in (-19, 19): o += tube([(-19, 3.5, z), (-9, .8, z), (0, 0, z), (9, .8, z), (19, 3.5, z)], 1.7, 5, 'boards_', (1, 40.)); o += block(-13, 1, z - 1.5, -10, 10, z + 1.5, 'boards_', 40) + block(10, 1, z - 1.5, 13, 10, z + 1.5, 'boards_', 40)
    return o + bright(move(lump(np.random.default_rng(2), 13, 9, 6, 'sheet', .32, .06), (0, 13, 17)), 1.4) + bright(move(lump(np.random.default_rng(3), 13.5, 9, 6, 'sheet', .5, .12), (0, 12, -6)), 1.3)
def doll(r):
    y = np.array([0, 2, 6, 11, 14.5, 16.]); o = tube(np.stack([0 * y, y, 0 * y], -1), np.array([6.6, 6.4, 5., 3.2, 2.4, 1.6]), 8, 'cloth', (1, 26.)); o += move(ball(6.3, 'doll', 12), (0, 21, 0))
    for s in (-1, 1): o += tube([(s * 2.6, 13, 0), (s * 6.5, 9, -1.5), (s * 7.2, 4, -4)], [1.5, 1.2, 1.1], 5, 'cloth', (1, 30.)); o += tube([(s * 2.6, 1, -3), (s * 3., .6, -9), (s * 3.2, .5, -13)], [1.8, 1.4, 1.4], 5, 'cloth', (1, 30.))
    if r.uniform() < .3: o[1] = (*o[1][:4], 'eye', 1.)      # some have a single eye
    return o
def mobile():
    """rings with small bones on threads"""
    o = tube([(0, 0, 0), (0, -16, 0)], .4, 4, 'rope', (1, 9.)); r = np.random.default_rng(6); th = np.linspace(0, 2 * np.pi, 13); o += tube([(17 * np.cos(a), -16, 17 * np.sin(a)) for a in th], .8, 5, 'iron', (1, 20.), caps=False); o += tube([(-17, -16, 0), (17, -16, 0)], .6, 4, 'iron') + tube([(0, -16, -17), (0, -16, 17)], .6, 4, 'iron')
    for a in np.arange(7) * 2 * np.pi / 7: L = r.uniform(8, 17); x, z = 17 * np.cos(a), 17 * np.sin(a); o += tube([(x, -16, z), (x, -16 - L, z)], .3, 4, 'rope', (1, 9.)); y = -16 - L; o += tube([(x, y + 1, z), (x, y - 1, z), (x, y - 7, z), (x, y - 9, z)], [1.7, .8, .8, 1.6], 6, 'tooth', (1, 12.))
    return o
def static():
    r = np.random.default_rng(33); g = {}; a = lambda n, ms: g.setdefault(n, []).extend(ms)
    for x, y, z, s, lit in CANDLES: a('burning' if lit else 'candles', move(candle_(s), (x, y, z), r.uniform(0, 6)))
    for i, (z0, z1, hw, hh) in enumerate(SEG):
        for s in (-1, 1):
            if (i + (s > 0)) % 2 == 0: m = (z0 + z1) / 2; k = hh / 142; a('knobs', tube([(s * (hw - 2), hh * .36, m + hw * .27), (s * (hw - 5), hh * .36, m + hw * .27), (s * (hw - 7), hh * .36, m + hw * .27)], [1.4 * k, 3 * k, 2 * k], 7, 'iron'))
    q = lambda w: [(w * np.cos(t), 0, w * np.sin(t)) for t in ()]
    # round the eye: the lids' rim, wet folds up to the walls of the shaft
    cz = WL + SH / 2; n, m = 48, 14; th = np.linspace(0, 2 * np.pi, n + 1); u = np.linspace(0, 1, m); no = gaussian_filter(r.normal(0, 1, (m, n)), 1.2, mode=('nearest', 'wrap')) * 46; no = np.concatenate([no, no[:, :1]], 1); R0 = 205 + 250 * u[:, None]; ca, sa = np.cos(th)[None], np.sin(th)[None]; H = -905 + 95 * np.exp(-((u - .13) / .10) ** 2)[:, None] + 34 * np.exp(-((u - .42) / .10) ** 2)[:, None] + no * sm(0, .3, u)[:, None] + 85 * u[:, None] ** 2; V = np.stack([R0 * ca, H + 0 * ca, cz + R0 * sa], -1); N = np.cross(np.gradient(V, axis=1), np.gradient(V, axis=0)); N = norm(N); N *= np.sign(N[..., 1].mean()); F, U = [], []
    for i in range(m - 1):
        for j in range(n):
            p = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            for tr in ((0, 1, 2), (0, 2, 3)): t3 = [p[k] for k in tr]; P3_ = [V[x] for x in t3]; t3 = t3 if np.cross(P3_[1] - P3_[0], P3_[2] - P3_[0])[1] > 0 else t3[::-1]; F.append([x * (n + 1) + y for x, y in t3]); U.append([(y / n * 12, u[x] * 2.2) for x, y in t3])
    a('rim', [(V.reshape(-1, 3), N.reshape(-1, 3), np.array(F), np.array(U), 'lid', 1.15)])
    for i in range(34): an = r.uniform(0, 6.28); L = r.uniform(26, 60); x, z = 232 * np.cos(an), 232 * np.sin(an); a('lashes', tube([(x, -815, cz + z), (x * .97, -815 + L * .6, cz + z * .97), (x * .86, -815 + L, cz + z * .86)], [2.6, 1.7, .4], 5, 'black'))
    for i in range(7): an = r.uniform(0, 6.28); x, z = 200 * np.cos(an), 200 * np.sin(an); a('chains', chain(x, cz + z, r.uniform(-480, -120), 190, 12.))
    return g
def patch(i, s, z, y, kind, size, d, painted):
    """a piece of the wall's own paper with a shape in it, flat until it's pushed"""
    k = ('hall', f'{"l" if s < 0 else "r"}{i}', 0, -s, int(round(s * SEG[i][2]))); im, (p0, p1, q0, q1) = painted[k]; n = 44; A, B = np.meshgrid(np.linspace(z - size, z + size, n), np.linspace(y - size, y + size, n)); B = np.clip(B, 1, SEG[i][3] - 1); h = press_(kind, z, y, size, d, A, B); gy, gx = np.gradient(h, B[1, 0] - B[0, 0], A[0, 1] - A[0, 0]); sh = np.clip(.88 + gy * -.40 - gx * .15, .22, 1.) * np.clip(1 + .13 * (h - gaussian_filter(h, 3)), .4, 1.1); V = np.stack([-s * (h + .25), B - y, A - z], -1); F = []
    for a_ in range(n - 1):
        for b_ in range(n - 1): q = [a_ * n + b_, a_ * n + b_ + 1, (a_ + 1) * n + b_ + 1, (a_ + 1) * n + b_]; F += [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
    F = np.array(F); V = V.reshape(-1, 3); f = V[F[0]]; F = F if np.cross(f[1] - f[0], f[2] - f[0])[0] * -s > 0 else F[:, ::-1]; uv = np.stack([(A - p0) / (p1 - p0), 1 - (B - q0) / (q1 - q0)], -1).reshape(-1, 2); return V, F, uv[F], np.clip(sh, 0, 1).reshape(-1, 1).repeat(3, 1), im
def write():
    begin(); T_h = []; th, fig = maker(T_h); r = np.random.default_rng(9); cz = WL + SH / 2
    model('flame', ring_glow(), (0, 0, 100), lightless=True)
    for i, (x, y, z, s, lit) in enumerate(CANDLES):
        if lit: fig(f'flame_{i}', 'flame', (x, y + 12.5 * s, z), 0, 'own/flame', scale=1, values=dict(size=float(s)))
    # the nursery
    for i, (x, z, f) in enumerate(((-120, 80, 100), (-140, 170, 85), (-116, 268, 95), (120, 118, 260), (138, 214, 275), (112, 306, 268))): model(f'cradle_{i}', bright(cradle(), 1.5), (x, 0, z), 1.8); fig(f'cradle_{i}', 'rocking', (x, 0, z), f, f'own/cradle_{i}', scale=1, values=dict(alone=1. if i in (1, 4) else 0., slow=float(r.uniform(.8, 1.2))))
    n = 0
    for x, z0, z1, f in ((-190, 52, 240, 90), (191, 182, 380, 270)):
        for z in np.arange(z0, z1, 26): q = (x, 66, z + r.uniform(-4, 4)); model(f'doll_{n}', bright(doll(np.random.default_rng(n)), 1.9), q, 2.); fig(f'doll_{n}', 'doll', q, f + r.uniform(-30, 30), f'own/doll_{n}', scale=1, values=dict(late=float(r.uniform(0, 1.5)))); n += 1
    for i, (x, z) in enumerate(((40, 26), (-36, 402), (0, 210))): q = (x, 0, z); model(f'doll_{n}', bright(doll(np.random.default_rng(n)), 1.9), q, 2.); fig(f'doll_{n}', 'doll', q, 180, f'own/doll_{n}', scale=1, values=dict(late=float(i * .3))); n += 1
    for i, (x, z) in enumerate(((-128, 170), (124, 214))): q = (x, 134, z); model(f'mobile_{i}', mobile(), q, 1.35); fig(f'mobile_{i}', 'mobile', q, 0, f'own/mobile_{i}', scale=1)
    fig('mother', 'mother', (-92, 0, 372), 40, RD, AN + 'SobbingAnim', stands=True); th('lullaby', 'sounds/music_nearby', (0, 0, 200), plays='great_fairy')
    # the hall
    painted = pickle.load(open(os.path.join(KEEP, 'painted_below.pkl'), 'rb'))
    for j, (i, s, z, y, kind, size, d) in enumerate(REACH):
        V, F, uv, C, im = patch(i, s, z, y, kind, size, d, painted); name = f'pushing_{j}'; p = os.path.join(WORLD, 'models', name); o = Out(p); m = o.mat('paper', Image.fromarray(im), 'opaque', 'clamp'); o.add('model', V, F, uv, C, m); v = o.objs['model']['verts']; o.objs['model']['verts'] = [round(a * b, 3) for a, b in zip(v, [-1, -1, 1] * (len(v) // 3))]; o.save('', surfaces=['stone'], rim=[0., 0.]); json.dump(dict(about='Written by workshop/gullet/below.py.', theme='shadow_temple', parts=[dict(box=[4, 4, 4], material='shadow_temple:wall')]), open(p + '.json', 'w')); MODELS[name] = o.tris
        fig(name, 'pushing', (s * SEG[i][2], y, z), 0, f'own/{name}', scale=1)
    fig('hall_end', 'hall_end', (0, 30, 1360))
    # the shaft and what's at its bottom
    q = (0, -1010, cz); model('great_eye', ball(212, 'greateye', 40), q, lightless=True); fig('great_eye', 'great_eye', q, 0, 'own/great_eye', scale=1)
    half = np.linspace(0, np.pi, 19); sh = []
    a = np.linspace(.0005, np.pi / 2, 10); th_ = np.linspace(0, 2 * np.pi, 33); V = np.array([[(np.sin(p) * np.cos(t) * 217, np.cos(p) * 217, np.sin(p) * np.sin(t) * 217) for t in th_] for p in a]); w = 33; F = []; U = []
    for i in range(9):
        for j in range(32):
            for tr in (((i, j), (i, j + 1), (i + 1, j + 1)), ((i, j), (i + 1, j + 1), (i + 1, j))):
                P_3 = [V[x] for x in tr]; tr = tr if np.dot(np.cross(P_3[1] - P_3[0], P_3[2] - P_3[0]), P_3[0] + P_3[1] + P_3[2]) > 0 else tr[::-1]; F.append([x * w + y for x, y in tr]); U.append([(V[x][0] / 150, V[x][2] / 150) for x in tr])
    F, U = np.array(F), np.array(U); mid = V.reshape(-1, 3)[F][..., 2].mean(1)
    for nm, sg in (('near', -1), ('far', 1)): k = mid * sg > 0; model(f'lid_{nm}', [(V.reshape(-1, 3), V.reshape(-1, 3) / 217, F[k], U[k], 'lid', 1.)], q, 1.4); fig(f'lid_{nm}', 'lid', q, 0, f'own/lid_{nm}', scale=1, values=dict(side=float(sg)))
    th('hum', 'sounds/everywhere', (0, 0, 0), what='deep_hum'); th('drip', 'sounds/here', (0, -300, cz), what='dripping')
    th('swallowed', 'exits/box', (0, -905, cz), to='gullet.woken', size=[640, 150, 640]); fig('falling', 'falling', (0, -600, cz))
    sp = lambda x, y, z, f=180, **k: dict(at=P3(x, y, z), facing=fa(f), **k)
    st = STEP[len(STEP) // 2]; en = STEP[-1]; mid_ = lambda b: ((b[0] + b[3]) / 2, b[4] + 1, (b[2] + b[5]) / 2)
    d = dict(like='shadow_temple', light='inside_ganons_castle', music='none', spawns=dict(start=sp(0, 0, 60), hall=sp(0, 0, 480), narrow=sp(0, 0, 1130), shaft=sp(0, 0, WL + 46), halfway=sp(*mid_(st), 180), end=sp(*mid_(en), 90)), things=T_h)
    json.dump(d, open(os.path.join(WORLD, 'places', 'below', 'place.json'), 'w'), indent=1); print(len(T_h), 'things', len(MODELS), 'models', sum(MODELS.values()), 'triangles in them')
