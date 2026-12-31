"""Wide country for one picture: a net that's fine in the middle and coarse far off, the buildings and objects that are there already, water, smoke and grass in masses.

    s = Vale('kettles', h=lambda x, z: 0 * x, half=9000, look=dict(base='snow'))
    s.at(make('hall'), 200, -300, turn=-20)
    s.done(cam=((0, 300, 900), (0, 200, 0)), link=(60, 500, 0), like='death_mountain_trail')"""
import json, os, sys, subprocess
import numpy as np
SHOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path[:0] = [p for p in (SHOP, os.path.join(SHOP, 'craft'), os.path.join(SHOP, 'underfield')) if p not in sys.path]
os.environ.setdefault('WORKSHOP_WORLD', 'concepts')
from buildings.site import Site, sm, mix, ramp, hexc, noise, land, skins, form
from buildings.form import Build, Chart, yaw, vec
from land import along, curve
ROOT = os.path.dirname(SHOP); WORLD = os.path.join(ROOT, 'out', 'worlds', 'concepts'); KEEP = os.path.join(ROOT, 'out', 'workshop', 'concepts'); [os.makedirs(d, exist_ok=True) for d in (KEEP, WORLD)]
DRAFT = bool(os.environ.get('DRAFT'))
form.DENS *= .5 if DRAFT else .74      # these are pictures, not places: four fifths the paint, half the time
Pt = lambda x, z: np.stack(np.broadcast_arrays(np.asarray(x, float), 0., np.asarray(z, float)), -1)
def peak(x, z, cx, cz, H, R, seed=3, sharp=1.3): d = np.hypot(x - cx, z - cz) + R * .13 * noise(Pt(x, z), R * .42, 4, seed); k = np.clip(1 - d / R, 0, None); r = 1 - np.abs(noise(Pt(x, z), R * .30, 4, seed + 9)); return H * (k ** sharp + .16 * r * np.minimum(k * 3, 1))
@skins.skin
def vista(q, snow=None, burnt=None, **k):
    """the ground, with snow above a height"""
    o = skins.SKIN['ground'](q, **k); y = q.P[..., 1]; N = land.normals(q.P)[..., 1]; n = q.n(180, 3, 771); f = q.n(30, 3, 772)
    g = np.linalg.norm(np.gradient(q.P, axis=0), axis=-1); far = sm(9, 34, g) * sm(.88, .74, N)      # where a texel is larger than a stone, stones are only noise: large shapes instead
    if far.max() > 0: p = k.get('stone', 'grey'); p = skins.STONE[p] if isinstance(p, str) else p; b = noise(q.P, (520, 300, 520), 4, 773); r = 1 - np.abs(noise(q.P, (900, 1500, 900), 3, 774)) * 1.6; o = (mix(o[0], ramp(.44 + .16 * b + .16 * r, *p), far), o[1] * (1 - far) + 3 * b * far)
    if snow is not None: m = sm(-160, 200, y - snow + 150 * n + 60 * f) * sm(.50, .70, N + .06 * f); w = skins.snow_(q); o = land.over(o, w, m)
    if burnt: c = o[0].mean(-1, keepdims=True); o = (mix(o[0], c * np.array(burnt), .75 * np.ones(c.shape[:2])), o[1])
    return o
skins.SKIN['vista'].fine = 1
@skins.skin
def frozen(q, **_):
    """a wave as it stopped: streaks up its face, white at its lip"""
    v = q.V / q.H; a = q.n((38, 260, 260), 3, 781); b = q.n((9, 90, 90), 2, 782); f = sm(.62, .98, v + .10 * a + .06 * b); c = ramp(.36 + .16 * a + .08 * b + .26 * v, '#12384e', '#1f6480', '#4a9cb4', '#9ad2dc', '#eefafc'); return mix(c, np.array([.93, .97, 1.]) * (.94 + .05 * b)[..., None], f), 2.2 * a + 2 * f
def grow(b, k, fine=None):
    """the same, k times as large"""
    o = Build(b.seed); o.charts = [c.moved(np.eye(3) * k, np.zeros(3)) for c in b.charts]
    for c in o.charts: c.dens = c.dens * (fine or max(k, .3) ** .6); c.solid = c.solid if .7 < k < 1.6 else None
    o.lamps = [(p * k, c, r * k, False) for p, c, r, t in b.lamps]; o.boxes = [(P * k, f) for P, f in b.boxes]; o.movers = []
    for m in b.movers: o.charts += [c.moved(np.eye(3), np.zeros(3)) for c in grow_(m['build'], k, m['at'])]
    return o
def grow_(b, k, at): return [c.moved(np.eye(3) * k, np.asarray(at) * k) for c in b.charts]
_P = {}
def picture(n, pal=None):
    """grass, mist and the like, as Underfield has them; pal: other colours, from dark to light"""
    import pictures
    if n not in _P: _P[n] = pictures.make(n)
    a = _P[n]
    if pal: c = a[..., :3].astype(float) / 255; g = c @ [.3, .59, .11]; lo, hi = np.percentile(g[a[..., 3] > 99] if a.shape[-1] == 4 else g, (3, 97)); a = np.dstack([(np.clip(ramp(np.clip((g - lo) / max(hi - lo, .01), 0, 1), *pal), 0, 1) * 255).astype(np.uint8), a[..., 3:]])
    return a
class Vale(Site):
    def __init__(s, name, h, half=9000., mid=(0, 0), look={}, sun=(.45, .80, .55), light={}, weather={}, ways=(), n=112, fine=1400., power=4.):
        super().__init__(name, sun=sun, ground=None, weather=weather, light=light); s.h = lambda x, z: np.asarray(h(np.asarray(x, float), np.asarray(z, float)), float) + 0. * np.asarray(x, float); s.ground = s.h; s.extra = []; s.who = []; s.ways = [[(x, z, w) for x, z in curve(P)] for w, *P in ways]; s.n_ = 0; s.dim = 1.
        t = np.linspace(-1, 1, n + 1); g = np.sign(t) * (fine * np.abs(t) + (half - fine) * np.abs(t) ** power); X, Z = mid[0] + g, mid[1] + g; b = Build(5); u = np.linspace(0, 1, n + 1)
        P = lambda a, c: (lambda x, z: np.stack([x, s.h(x, z), z], -1))(np.interp(a, u, X), np.interp(c, u, Z)); size = 2040 / form.DENS / (2 if DRAFT else 1)
        k = dict(look); b.add(Chart(P, (size, size), 'vista', u, u, solid='ground', wear=0, dens=1., path=(lambda x, z: along(x, z, s.ways)) if s.ways else None, **k)); s.add(b, np.eye(3), vec(0, 0, 0), vec(0, 0, 0), dict(moss=0, sand=0, snow=0, green=0), 'ground')
    def y(s, x, z): return float(s.h(np.array(float(x)), np.array(float(z))))
    def off(s, x, z): return along(np.asarray(x, float), np.asarray(z, float), s.ways) if s.ways else 0 * np.asarray(x, float) + 1e4
    def at(s, b, x, z, turn=0., y=None, k=1., sink=3., weather=None, fine=None):
        """a building or a thing on the ground there"""
        b = grow(b, k, fine) if k != 1 else b; s.n_ += 1; b.doorways and [d.update(name='door' if i == 0 else f'd{i}') for i, d in enumerate(b.doorways)]; return s.put(b, (x, (s.y(x, z) if y is None else y) - sink * k, z), turn, f't{s.n_}', weather, gone=True)
    def many(s, kinds, n, seed, where, gap=120, k=(1, 1), lo=(-3000, -3000), hi=(3000, 1500), sink=4, clear=50, weather=None):
        """n of them where there's room. kinds: functions of a seed; where(x, z): may it stand there"""
        r = np.random.default_rng(seed); done = []; made = [q(seed * 7 + i) for i, q in enumerate(kinds)]
        for _ in range(n * 60):
            x, z = r.uniform(lo[0], hi[0]), r.uniform(lo[1], hi[1])
            if not where(x, z) or s.off(x, z) < clear or any(np.hypot(x - a, z - c) < gap for a, c in done): continue
            done.append((x, z)); s.at(made[len(done) % len(made)], x, z, r.uniform(0, 360), k=r.uniform(*k), sink=sink, weather=weather)
            if len(done) == n: break
        return done
    def cards(s, x, z, size, pic, pal=None, c=1., y=None, sink=3, seed=1):
        """grass and the like: two pictures across each other at each of these places"""
        r = np.random.default_rng(seed); x, z = np.asarray(x, float), np.asarray(z, float); m = len(x); y = s.h(x, z) if y is None else y; P = np.stack([x, y + 0 * x, z], 1); a = r.uniform(0, np.pi, m); k = r.uniform(.8, 1.2, m)[:, None]; V = []
        for t in (0, np.pi / 2): d = np.stack([np.cos(a + t), 0 * a, np.sin(a + t)], 1) * size[0] / 2 * k; V.append(np.stack([P - d + k * [0, size[1], 0], P + d + k * [0, size[1], 0], P + d - [0, sink, 0], P - d - [0, sink, 0]], 1))
        V = np.concatenate(V).reshape(-1, 3); i = np.arange(0, len(V), 4)[:, None]; F = np.concatenate([i + [0, 1, 2], i + [0, 2, 3]]); C = np.repeat(np.tile(r.uniform(.82, 1., m), 2), 4)[:, None] * np.ones(3) * c; s.extra.append((pic + str(len(s.extra)), V, F, np.tile([[0, 0], [1, 0], [1, 1], [0, 1.]], (len(V) // 4, 1)), C, picture(pic, pal), 'cutout', None, 1.)); return s
    def mist(s, P, size, c=(1, 1, 1), opacity=1., flat=.6, pic='mist'):
        """soft puffs at these places. c: their colour; what shines is one of these too"""
        V, r = [], np.random.default_rng(len(s.extra)); sz = np.broadcast_to(size, (len(P),))
        for p, q in zip(P, sz):
            for t in (0, np.pi / 2): a = t + r.uniform(-.3, .3); d = vec(np.cos(a), 0, np.sin(a)) * q; v = vec(0, q * flat, 0); p = np.asarray(p, float); V += [p - d + v, p + d + v, p + d - v, p - d - v]
        i = np.arange(0, len(V), 4)[:, None]; s.extra.append((f'{pic}{len(s.extra)}', np.array(V), np.concatenate([i + [0, 1, 2], i + [0, 2, 3]]), np.tile([[0, 0], [1, 0], [1, 1], [0, 1.]], (len(V) // 4, 1)), np.array(c, float), picture(pic), 'blend', None, opacity)); return s
    def smoke(s, p, size, n=8, c=(1, 1, 1), lean=(.5, 0), up=1., opacity=1.):
        p = np.array(p, float); P, S = [], []
        for i in range(n): q = size * (.35 + .20 * i); P.append(p.copy()); S.append(q); p = p + [q * lean[0], q * .75 * up, q * lean[1]]
        return s.mist(P, S, c, opacity, .72)
    def water(s, y, x0, x1, z0, z1, tile=520., pal=None, hole=None, scroll=(1, 1), c=.95, n=14, opaque=True):
        X, Z = np.meshgrid(np.linspace(x0, x1, n), np.linspace(z0, z1, n)); V = np.stack([X.ravel(), 0 * X.ravel() + y, Z.ravel()], 1); F = np.array([t for i in range(n - 1) for j in range(n - 1) for t in ((i * n + j, i * n + j + n, i * n + j + n + 1), (i * n + j, i * n + j + n + 1, i * n + j + 1))]); a = picture('pond', pal); s.extra.append((f'water{len(s.extra)}', V, F, V[:, [0, 2]] / tile, c, a[..., :3], 'opaque', scroll, 1.)); return s
    def flows(s, L):
        super().flows(L)
        for n, V, F, uv, c, im, alpha, scroll, op in s.extra: L.mat(n, im, alpha, 'repeat' if scroll else 'clamp', opacity=op, two=alpha != 'opaque', scroll=scroll); L.add(n, V, F, uv, np.asarray(c) * (s.dim if alpha == 'cutout' else 1.), n)
    def folk(s, who, x, z, facing=180, k=1., y=None, **v): s.who.append((who, x, s.y(x, z) if y is None else y, z, facing, k, v)); return s
    def done(s, cam, link, like='hyrule_field', time='11:00', sees=20000, haze='#93a9c4', about='', name='', **k):
        """write the place and remember where its picture is taken from"""
        T = []
        if s.who:
            ids = sorted({w[0] for w in s.who}); r = subprocess.run([sys.executable, os.path.join(SHOP, 'creatures', 'make.py'), 'into', WORLD, *ids, '--json'], capture_output=True, text=True, encoding='utf8'); r.returncode and sys.exit(r.stderr + r.stdout); known = json.loads(r.stdout)
            for i, (w, x, y, z, f, q, v) in enumerate(s.who): t = (lambda q: q.pop('friend', None) or q)(json.loads(json.dumps(known[w]))); d = t['settings']; [d.update({a: round(d[a] * q, 3)}) for a in ('scale', 'radius', 'height', 'shadow') if a in d]; d['values'] = {**d.get('values', {}), **({'sees': 0, 'roams': 0} if d['script'] in ('hunt', 'boss') else {}), **v}; t.update(id=f'{w}_{i}', at=[round(x, 1), round(y, 1), round(z, 1)], facing=f % 360); T.append(t)
        x, z, f = link[:3]; y = link[3] if len(link) > 3 else s.y(x, z) + 2; json.dump(dict(cam=cam, time=time), open(os.path.join(KEEP, s.name + '.json'), 'w')); s.spawns = {}
        s.write(WORLD, like, spawn=dict(at=[x, y, z], facing=f), things=T, lights=False, time_passes=False, sees=sees, haze=haze, **k); p = os.path.join(WORLD, 'project.json'); os.path.exists(p) or json.dump(dict(format=1, name='Places to come', start=dict(place='ringstead', spawn='start', link='child', time='11:00', hearts=3)), open(p, 'w'), indent=1)
def still(name, cam):
    """a script that looks from there and nowhere else, or the hearts and buttons would be in the picture"""
    p = os.path.join(WORLD, 'places', name, 'place.json'); d = json.load(open(p)); f = lambda a: 'vector.create(%s)' % ', '.join(f'{x:.0f}' for x in a); os.makedirs(os.path.join(WORLD, 'scripts'), exist_ok=True); open(os.path.join(WORLD, 'scripts', f'look_{name}.luau'), 'w').write(f'function on_start(me)\n\tworld.watch({f(cam[0])}, {f(cam[1])}, 6)\nend\n')
    d['things'] = [t for t in d['things'] if t['id'] != 'look'] + [dict(id='look', prefab='scripted/figure', at=d['spawns']['start']['at'], facing=0, settings=dict(script='look_' + name, radius=0, shadow=0, stands=False))]; json.dump(d, open(p, 'w'), indent=1)
def shot(name, cam=None, time=None, to=None, after=30):
    """the picture of it, from the game itself"""
    sys.path.insert(0, os.path.join(SHOP, 'buildings')); from buildings.photo import KIT, env; q = json.load(open(os.path.join(KEEP, name + '.json'))); q.update(cam=cam or q['cam']); still(name, q['cam']); cam = cam or q['cam']; to = to or os.path.join(KEEP, name + '.png'); d = os.path.join(KEEP, '_' + os.path.basename(to)[:-4]); os.makedirs(d, exist_ok=True); os.path.exists(to) and os.remove(to); f = lambda p: ','.join(f'{x:.0f}' for x in p)
    r = subprocess.run([KIT, 'play', WORLD, '--place', name, '--time', time or q['time'], '--after', str(after), '--picture', to], cwd=ROOT, capture_output=True, text=True, timeout=120, env={**os.environ, 'OOT_DATA_DIR': os.path.join(ROOT, 'out', env['DATA_NAME']), 'OOT_SAVE_DIR': d}); return to if os.path.exists(to) else print(name, r.stdout[-500:], r.stderr[-1500:])
