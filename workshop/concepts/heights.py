"""What the mountain of the Tor is put together from (mountain.py has its scenes): a road with a height, slopes that change as one climbs, rock lit by what
burns under it, trees as cards for far off, and what the Tor build: holds in the wall, scaffolds, cranes, chains, furnaces, statues of themselves."""
import io, json, struct
from vale import *
import vale
vale.WORLD = os.path.join(ROOT, 'out', 'worlds', 'mountain'); os.makedirs(vale.WORLD, exist_ok=True)      # a world of its own
_p = os.path.join(vale.WORLD, 'project.json'); os.path.exists(_p) or json.dump(dict(format=1, name='The mountain of the Tor', start=dict(place='tor_shaft', spawn='start', link='child', time='11:00', hearts=3)), open(_p, 'w'), indent=1)
from scipy.spatial import cKDTree
from buildings.great import block, merlons, cone
from buildings.parts import lantern, ladder
R = lambda x, z, size, seed=1, o=3: noise(Pt(x, z), size, o, seed)
LAVA = ('#5a1004', '#b43008', '#f07010', '#ffb838', '#fff4a8')
BLACK = ('ashlar', dict(pal='coal', row=34., wide=60.)); SLAB = ('slabstone', dict(pal='dark')); OLD = ('iron', dict(rust=.9)); IRON = ('iron', dict(rust=.45))
class Build(vale.Build):
    def disc(s, c, n, r, skin, up=None, *a, **k):
        """one that looks north or south needs another way up than form.py's, or it comes out with no size at all"""
        return super().disc(c, n, r, skin, ((0, 1, 0) if abs(n[2]) > .9 else (0, 0, 1)) if up is None else up, *a, **k)
class Road:
    """a way with a height of its own. P: (x, y, z)"""
    def __init__(s, P, w=40., step=25.):
        P = np.array(P, float); t = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]); from scipy.interpolate import PchipInterpolator as I
        f = I(t, P); s.P = f(np.arange(0, t[-1], step)); s.w = w; s.fine = f(np.arange(0, t[-1], 1.5)); s.tree = cKDTree(s.fine[:, [0, 2]])      # finer than a texel, or the ground beside it comes out in steps
    def __call__(s, x, z):
        """how far from it, 0 at its edge, and how high it is there"""
        x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); d, i = s.tree.query(np.stack([x.ravel(), z.ravel()], 1)); return d.reshape(x.shape) - s.w, s.fine[i, 1].reshape(x.shape)
    def off(s, x, z): return s(x, z)[0]
@skins.skin
def heights(q, tree=1500., snow=3800., path=None, **_):
    """green below, bare rock above it, then snow"""
    G = skins.SKIN['vista']; y = q.P[..., 1] + 260 * q.n(900, 3, 791) + 90 * q.n(160, 2, 792); lo = G(q, base='lush', second='grass', stone='grey', way='dirt', path=path, much=.5); hi = G(q, base='gravel', second='dry', stone='cold', way='gravel', path=path, much=.3); N = land.normals(q.P)[..., 1]; o = land.over(lo, hi, sm(-300, 350, y - tree)); dp = 1e4 + 0 * y if path is None else path(q.P[..., 0], q.P[..., 2]) + 14 * q.n(90, 3, 776); on = np.maximum(sm(30, -10, dp), sm(105, 80, dp) * sm(500, 1100, y))      # from below one sees its bank, not its bed
    b, r = q.n((620, 300, 620), 4, 773), 1 - np.abs(q.n((900, 1700, 900), 4, 774)) * 1.6; f = sm(.86, .70, N) * sm(200, 1500, y) * .85 * (1 - on); o = (mix(o[0], ramp(.42 + .18 * b + .17 * r, *skins.STONE['cold']), f), o[1] * (1 - f) + 4 * b * f)
    m = sm(-260, 260, y - snow + 260 * b) * sm(.34, .58, N + .22 * b) * (1 - .8 * on); o = land.over(o, skins.snow_(q), m); w = ramp(.62 + .1 * q.n(60, 3, 775), '#4a3a26', '#8a7452', '#c4ad82', '#e8d8b0'); return mix(o[0], w, on * .72), o[1]
skins.SKIN['heights'].fine = 1
def warm_(q, lava, reach, power, col=(1., .34, .07)):
    """what burning rock below throws on this"""
    N = land.normals(q.P); y = np.maximum(q.P[..., 1] - lava, 0); return (1.7 * power * np.exp(-y / reach) * (.75 - .55 * N[..., 1]) * (.8 + .25 * q.n(420, 2, 793)))[..., None] * np.array(col)
@skins.skin
def deep(q, lava=0., reach=700., power=.8, pal='coal', flat='soil', veins=0., vein='#ff7a18', **_):
    """rock underground, over fire; veins: how much of it runs with something that shines"""
    c, h = skins.SKIN['rock'](q, pal=pal, layers=.35); N = land.normals(q.P); f = land.lay(flat, q.P[..., 0] * .3, q.P[..., 2] * .3, q.n(230, 3, 391)); f = (f[0] * .62, f[1]); c, h = land.over((c, np.broadcast_to(h, q.U.shape)), f, sm(.72, .88, N[..., 1])); g = c * warm_(q, lava, reach, power) * 2.2
    if veins: v = sm(.10, .02, np.abs(q.n(210, 4, 794))) * sm(.15, .6, q.n(520, 2, 795) + veins - .5); g = g + v[..., None] * hexc(vein) * .9
    return c, h, dict(glow=g)
skins.SKIN['deep'].fine = 1
@skins.skin
def amethyst(q, **_): c, h, x = skins.SKIN['crystal'](q); t = lambda a: a[..., [1, 0, 2]] * [1.15, .62, 1.12]; return t(c), h, dict(glow=t(x['glow']) * 1.3)
@skins.skin
def gullet(q, long=2600., z0=-600., **_):
    """the way in: cold and dark at the lip, lit from further down"""
    c, h = skins.SKIN['rock'](q, pal='coal', layers=.7); t = np.clip((z0 - q.P[..., 2]) / long, 0, 1); N = land.normals(q.P); g = (.06 + 1.5 * sm(.10, .75, t) ** 1.4) * (.75 + .35 * q.n(300, 3, 796)) * (.8 + .3 * N[..., 2]); c = c * (.22 + .78 * sm(.16, .0, t))[..., None]; return c, h, dict(glow=c * 3 * g[..., None] * np.array([2.6, .95, .22]))
skins.SKIN['gullet'].fine = 1
def card_(kind, w=128, h=192, seed=1):
    """a tree for far off, as a picture with holes"""
    y, x = np.mgrid[0:h, 0:w]; r = np.random.default_rng(seed); P = np.stack([x, y, 0 * x], -1).astype(float); n = noise(P, 13, 3, seed); n2 = noise(P, 26, 2, seed + 1); u, v = (x + .5) / w - .5, (y + .5) / h
    if kind == 'fir': t = v * 7; f = t - np.floor(t); half = (.05 + .40 * v) * (.55 + .55 * f) + .035 * n; a = (np.abs(u) < half) & (v < .93) | (np.abs(u) < .035) & (v > .9); c = ramp(.62 - .40 * f + .10 * n + .08 * n2 - .25 * u, '#07140c', '#143022', '#25502c', '#437434', '#7fa04c')
    else: d = np.hypot(u / .47, (v - .38) / .37); a = (d + .13 * n + .16 * n2 < .95) | (np.abs(u) < .045) & (v > .6); c = ramp(.60 - .32 * (v - .1) - .25 * u + .13 * n + .16 * n2, '#0e1c0c', '#21401a', '#3a6226', '#5a8438', '#90ac58')
    trunk = (v > (.93 if kind == 'fir' else .74)); c = np.where(trunk[..., None], np.array([.24, .16, .09]) * (1 + .2 * n[..., None]), c); return np.dstack([(np.clip(c, 0, 1) * 255).astype(np.uint8), np.where(a, 255, 0).astype(np.uint8)])
vale._P.update(fir=card_('fir'), broad=card_('broad', 160, 160, 5))
class Tor(Vale):
    """a scene with fire in it"""
    def raw(s, V, F, uv, c, pic, scroll=None, alpha='opaque', opacity=1.): s.extra.append((f'raw{len(s.extra)}', np.asarray(V, float), np.asarray(F), np.asarray(uv, float), c, pic, alpha, scroll, opacity)); return s
    def pour(s, top, bottom, w, side=(1, 0, 0), tile=330., speed=5, pal=LAVA, out=60., c=1.):
        """burning rock that falls from top to bottom, w wide. speed: 256ths of its picture an update, down"""
        a, b, d = vec(*top), vec(*bottom), vec(*side); n = 9; v = np.linspace(0, 1, n); L = np.linalg.norm(b - a); o = np.cross(d, (0, 1, 0)) * out; V, uv = [], []
        for t in v:
            m = a + (b - a) * vec(t ** .5 if 0 else t, t ** 1.4, t); g = 1 + .22 * t
            for k in np.linspace(-1, 1, 5): V.append(m + d * k * w / 2 * g + o * (1 - k * k) * .6); uv.append(((k + 1) / 2 * max(w / tile, .4), t * L / tile))
        F = [q for i in range(n - 1) for j in range(4) for q in ((i * 5 + j, i * 5 + j + 5, i * 5 + j + 6), (i * 5 + j, i * 5 + j + 6, i * 5 + j + 1))]; F = np.array(F); F = np.concatenate([F, F[:, ::-1]]); return s.raw(V, F, uv, c, picture('pond', pal)[..., :3], (0, speed))
    def sparks(s, n, lo, hi, size=(5, 13), seed=3, c=(1., .60, .20)): r = np.random.default_rng(seed); return s.mist(r.uniform(lo, hi, (n, 3)), r.uniform(*size, n), c, 1., 1.)
    def blaze(s, p, size, c=(1., .45, .15), opacity=.8): return s.mist([p], size, c, opacity, .8)
    def statue(s, who, at, k, turn=0., col=(1., 1., 1.), sun=(.4, .7, .6), amb=.45, tile=150., pal=None, glow=None, bright=1.):
        """one of the Tor in living rock: their own shape, k times as large. glow: (height it comes from, reach, colour)"""
        V, N, F, C = shape_(who); M = yaw(turn); V = V * k; W = V @ M.T + np.array(at, float); Nw = N @ M.T; d = np.array(sun, float); d /= np.linalg.norm(d); L = (amb * (.75 + .25 * Nw[:, 1:2]) + np.clip(Nw @ d, 0, 1)[:, None] * (1 - amb)) * np.clip(C, .5, 1) ** .5 * bright * np.array(col)
        if glow: y0, r, g = glow; L = L + (np.exp(-np.maximum(W[:, 1:2] - y0, 0) / r) * (.6 - .4 * Nw[:, 1:2])) * np.array(g)
        T = V[F]; fn = np.abs(np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0])); ax = fn.argmax(1); uv = np.stack([np.where((ax == 0)[:, None], T[..., 2], T[..., 0]), np.where((ax == 1)[:, None], T[..., 2], -T[..., 1])], -1) / tile
        return s.raw(W, F, uv, L, stone_(pal or ('#2c2e2e', '#565a5a', '#7e8280', '#a4a8a2', '#cacec6')), None if 0 else (0, 0))
    def flows(s, L):
        Site.flows(s, L)
        for n, V, F, uv, c, im, alpha, scroll, op in s.extra: L.mat(n, im, alpha, 'repeat' if scroll else 'clamp', opacity=op, two=alpha != 'opaque', scroll=scroll if scroll and any(scroll) else None); L.add(n, V, F, uv, np.asarray(c) * (s.dim if alpha == 'cutout' else 1.), n)
_ST = {}
def stone_(pal):
    if pal not in _ST:
        n = 256; y, x = np.mgrid[0:n, 0:n]; a = x * 2 * np.pi / n; b = y * 2 * np.pi / n; P = np.stack([np.cos(a), np.sin(a), np.cos(b)], -1) * 60 + np.stack([np.sin(b), 0 * a, np.sin(b)], -1) * 47; v = .5 + .15 * noise(P, 34, 4, 5) + .08 * noise(P, 7, 3, 6) - .26 * sm(.07, 0, np.abs(noise(P, 40, 3, 7))); _ST[pal] = (np.clip(ramp(v, *pal), 0, 1) * 255).astype(np.uint8)
    return _ST[pal]
_SH = {}
def shape_(who):
    """the points, ways they look, triangles and light of a creature as it was made (python workshop/creatures/make.py makes them)"""
    if who not in _SH:
        b = open(os.path.join(ROOT, 'out', 'workshop', 'creatures', 'made', who + '.glb'), 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; j = json.loads(b[20:20 + n]); B = b[28 + n:]
        def acc(i): a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]; t = {5120: 'i1', 5121: 'u1', 5122: 'i2', 5123: 'u2', 5125: 'u4', 5126: 'f4'}[a['componentType']]; k = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4}[a['type']]; o = v.get('byteOffset', 0) + a.get('byteOffset', 0); q = v.get('byteStride') or k * np.dtype(t).itemsize; r = np.lib.stride_tricks.as_strided(np.frombuffer(B, t, offset=o, count=(q * (a['count'] - 1)) // np.dtype(t).itemsize + k), (a['count'], k), (q, np.dtype(t).itemsize)).astype(float); return r / np.iinfo(t).max if a.get('normalized') else r
        V, N, F, C, z = [], [], [], [], 0
        for p in j['meshes'][0]['primitives']: A = p['attributes']; v = acc(A['POSITION']); V.append(v); N.append(acc(A['NORMAL'])); C.append(acc(A['COLOR_0'])[:, :3] if 'COLOR_0' in A else 0 * v + 1); F.append(acc(p['indices']).astype(int).reshape(-1, 3) + z); z += len(v)
        _SH[who] = [np.concatenate(x) for x in (V, N, F, C)]
    return _SH[who]
# ---------------------------------------------------------------- what the Tor build. Everything's a head and a half too large for Link
def hold(seed, w=300, h=260, d=170, rows=1, smoke=True, wins='#ff9838'):
    """a house of the Tor: walls that lean in, a slab for a roof, iron round the door"""
    b = Build(seed); r = np.random.default_rng(seed); k = .86; W, D = w / 2, d / 2; H = h
    a = [vec(-W, 0, D), vec(W, 0, D), vec(W, 0, -D), vec(-W, 0, -D)]; t = [p * [k, 1, k] + [0, H, 0] for p in a]
    for i in range(4): b.four(t[i], t[(i + 1) % 4], a[(i + 1) % 4], a[i], BLACK, solid='wall_nograb', dens=.8)
    b.beam((-W * k - 24, H + 12, 0), (W * k + 24, H + 12, 0), d * k + 56, 30, (0, 1, 0), SLAB, end=SLAB, dens=.7); b.beam((-W * k * .7, H + 38, 0), (W * k * .7, H + 38, 0), d * k * .72, 24, (0, 1, 0), SLAB, end=SLAB, dens=.7)
    z = lambda y: D * (1 - (1 - k) * y / H) + 1.5; dw, dh = 92, 146
    b.flat((-dw / 2, dh, z(dh)), (dw, 0, 0), (0, -dh, z(0) - z(dh)), ('pane', dict(col='#e0641a', bright=.75, lead=60.)), wear=0); [b.beam((s * dw / 2, dh + 8, z(dh) + 3), (s * dw / 2, 0, z(0) + 3), 18, 16, skin=OLD, dens=.8) for s in (-1, 1)]; b.beam((-dw / 2 - 22, dh + 14, z(dh) + 4), (dw / 2 + 22, dh + 14, z(dh) + 4), 22, 34, (0, 1, 0), SLAB, end=SLAB, dens=.8); b.lamp((0, dh * .6, z(0) + 70), (1., .45, .14), 150, 1.4, False)
    for q in range(rows):
        for s in (-1, 1): y = 96 + 130 * q; x = s * (W * .64); b.flat((x - 19, y + 58, z(y + 58)), (38, 0, 0), (0, -58, z(y) - z(y + 58)), ('pane', dict(col=wins, bright=1.1, lead=15.)), wear=0); b.beam((x - 28, y + 66, z(y + 60) + 2), (x + 28, y + 66, z(y + 60) + 2), 12, 14, (0, 1, 0), SLAB, end=SLAB)
    if smoke: x = W * .5 * r.choice([-1, 1]); b.tube([(x, H + 190, -D * .2), (x, H, -D * .2)], [24, 28], OLD, 9); b.turned([(32, H + 200), (34, H + 190), (32, H + 178)], IRON, 9, (x, -D * .2)); b.top = vec(x, H + 200, -D * .2)
    return b
def scaffold(seed, w=260, d=150, storeys=3, high=210):
    """timber and planks, with ladders, up against something"""
    b = Build(seed); r = np.random.default_rng(seed); T = dict(skin='timber', dens=.7); H = storeys * high
    X = np.linspace(-w / 2, w / 2, 3)
    for x in X: [b.beam((x + r.uniform(-7, 7), H + r.uniform(20, 90), z), (x, 0, z), 15, **T) for z in (-d / 2, d / 2)]
    for i in range(1, storeys + 1):
        y = i * high; [b.beam((-w / 2 - 22, y - 9, z), (w / 2 + 22, y - 9, z), 12, **T) for z in (-d / 2, d / 2)]; n = 6; [b.beam((-w / 2 - 30 + r.uniform(-14, 14), y, z), (w / 2 + 30 + r.uniform(-14, 14), y, z), d / n - 3, 6, (0, 1, 0), 'planks', dens=.6) for z in (np.arange(n) + .5) * d / n - d / 2 if r.random() > .10]; s = 1 if i % 2 else -1; b.beam((-s * w / 2, y - high + 8, d / 2 + 5), (s * 0, y - 14, d / 2 + 5), 9, **T); ladder(b, s * w * .28, d / 2 + 14, y - high, y + 20, 44)
        b.lamp((s * w * .3, y + 60, d * .4), (1., .55, .2), 95, 1.1, False); lantern(b, (s * w * .3, y + high * .55, d / 2), 20, 2.4)
    return b
def crane(seed, h=420, arm=330, load='slab'):
    b = Build(seed); T = dict(skin='timber', dens=.7); b.beam((0, h, 0), (0, 0, 0), 30, **T); [b.beam((x, 0, z), (0, h * .42, 0), 15, **T) for x, z in ((90, 60), (-90, 60), (0, -110))]; e = vec(arm, h + 90, 0); b.beam((-arm * .35, h - 30, 0), e, 22, 26, **T); b.tube([(-arm * .35, h - 30, 0), (0, h + 130, 0), e], 3, 'rope', 5); b.beam((0, h + 130, 0), (0, h, 0), 16, **T); b.beam((-arm * .35, h - 30, -34), (-arm * .35, h - 30, 34), 60, 60, (0, 1, 0), SLAB, end=SLAB); chain(b, e, e - [0, h * .62, 0], 15)
    y = e[1] - h * .62
    if load == 'slab': b.beam((arm - 60, y - 34, 0), (arm + 60, y - 34, 0), 80, 60, (0, 1, 0), BLACK, end=BLACK)
    else: b.lathe([(46, y - 10), (54, y - 30), (44, y - 96), (20, y - 112)], OLD, 12, (arm, 0)); b.disc((arm, y - 14, 0), (0, 1, 0), 44, 'ember', wear=0); b.lamp((arm, y + 30, 0), (1., .5, .15), 160, 1.6, False)
    return b
def chain(b, p, q, size=30., sag=0., skin=OLD):
    """links, each half a turn on from the last"""
    p, q = vec(*p), vec(*q); L = np.linalg.norm(q - p); n = max(2, int(L / (size * 1.55))); c = lambda v: p + (q - p) * v - vec(0, sag * 4 * v * (1 - v), 0)
    for i in range(n):
        a, z = c(i / n), c((i + 1) / n); m = (a + z) / 2; t = (z - a) / np.linalg.norm(z - a); u = np.cross(t, (0, 1, 0) if abs(t[1]) < .9 else (0, 0, 1)); u /= np.linalg.norm(u); u = u if i % 2 else np.cross(t, u); w = np.linspace(0, 2 * np.pi, 9); b.tube([m + t * np.cos(x) * size + u * np.sin(x) * size * .55 for x in w], size * .19, skin, 5, up=np.cross(t, u), dens=.5)
    return b
def furnace(seed, H, r, mouths=5, turn=0., bands=(.14, .36, .62, .84), pal='coal', first=.42):
    """a chimney as large as a church, with fires round its foot"""
    b = Build(seed); f = lambda y: np.interp(y, [0, .10, .30, .55, .80, 1], [1.08, 1., .82, .58, .50, .56]); S = ('ashlar', dict(pal=pal, row=30., wide=58.)); Y = np.array([1, .80, .55, .30, .10, 0]); b.lathe([(r * .40, H * .97), *[(r * f(y), H * y) for y in Y]], S, 20, solid='wall_nograb', dens=.6)
    for y in bands: q = r * f(y); b.turned([(q + 4, H * y + 20), (q + 16, H * y + 14), (q + 16, H * y - 14), (q + 4, H * y - 20)], OLD, 20, dens=.6)
    for i in range(mouths):
        a = turn + i * 360 / mouths; t = np.radians(a); w = r * first; b.frame((np.sin(t) * r * 1.03, 0, np.cos(t) * r * 1.03), a); b.tube([(np.cos(q) * w * .62, w * .7 + np.sin(q) * w * .62, 4) for q in np.linspace(-.6, 3.74, 11)], w * .17, SLAB, 6, up=(0, 0, 1)); b.disc((0, w * .70, 7), (0, 0, 1), w * .56, ('pane', dict(col='#ff8a20', bright=1.5, lead=w * .3)), wear=0); b.lamp((0, w * .7, w * 1.3), (1., .42, .12), w * 2.4, 2., False)
    for i in range(6): a = i * 60 + 24; t = np.radians(a); y = H * (.40 if i % 2 else .52); q = r * f(y / H); b.frame((np.sin(t) * q, y, np.cos(t) * q), a); b.flat((-20, 34, 5), (40, 0, 0), (0, -68, 0), ('pane', dict(col='#ff9838', bright=1.2, lead=16.)), wear=0)
    return b.frame()
def wheel(seed, r=300, w=90, n=16):
    """a great wheel to walk in, of timber and iron"""
    b = Build(seed); a = np.linspace(0, 2 * np.pi, n + 1); p = lambda t, q, z: vec(np.cos(t) * q, np.sin(t) * q, z)
    for z in (-w / 2, w / 2): b.tube([p(t, r, z) for t in a], 13, OLD, 6, up=(0, 0, 1), dens=.6); b.tube([p(t, r * .82, z) for t in a], 8, 'timber', 6, up=(0, 0, 1), dens=.6); [b.beam(p(t, r * .10, z), p(t, r, z), 17, dens=.6) for t in a[:-1:2]]
    [b.beam(p(t, r * .91, -w / 2 - 6), p(t, r * .91, w / 2 + 6), 34, 8, p(t, 1, 0), 'planks', dens=.6) for t in a[:-1]]; b.tube([(0, 0, -w), (0, 0, w)], 30, IRON, 10, caps=(1, 1), cap=IRON); return b
def bridge(b, p, q, w=90, rail=True, stone=False, sag=.0, gap=.0, seed=2):
    """from p to q. stone: one arch of it; else planks on beams and chains"""
    p, q = vec(*p), vec(*q); d = q - p; L = np.linalg.norm(d); t = d / L; s = np.cross(t, (0, 1, 0)); s /= np.linalg.norm(s); r = np.random.default_rng(seed); c = lambda v: p + d * v - vec(0, L * sag * 4 * v * (1 - v), 0)
    if stone:
        n = 12; b.patch(lambda u, v: p + d * v[..., None] + s * ((.5 - u) * w)[..., None], (w, L), ('slabfloor', dict(pal='dark')), 1, n, solid='stone', dens=.8); under = lambda v: 30 + L * .16 * (2 * v - 1) ** 2 * 1.
        for e in (1, -1): b.patch(lambda u, v, e=e: p + d * (u if e > 0 else 1 - u)[..., None] + s * e * w / 2 + vec(0, 1, 0) * (26 * (1 - v) - under(u) * v)[..., None], (L, 60 + L * .1), BLACK, n, 2, dens=.7); b.patch(lambda u, v, e=e: p + d * (1 - u if e > 0 else u)[..., None] + s * e * (w / 2 - 14) + vec(0, 1, 0) * (26 * (1 - v))[..., None], (L, 26), BLACK, n, 1, dens=.7); b.patch(lambda u, v, e=e: p + d * u[..., None] + s * e * (w / 2 - 14 * v)[..., None] * 1. + vec(0, 26, 0), (L, 14), BLACK, n, 1, dens=.7, two=True)
        b.patch(lambda u, v: p + d * u[..., None] + s * ((v - .5) * -w)[..., None] - vec(0, 1, 0) * under(u)[..., None], (L, w), BLACK, n, 1, dens=.5, two=True)
    else:
        n = int(L / 30)
        for k in range(n):
            if r.random() < gap: continue
            m = c((k + .5) / n); j = r.uniform(-7, 7); b.beam(m - s * (w / 2 + j), m + s * (w / 2 - j), 25, 7, (0, 1, 0), 'planks', solid='planks', dens=.6)
        for e in (-1, 1): b.beam(c(0) + s * e * w * .36 - [0, 12, 0], c(1) + s * e * w * .36 - [0, 12, 0], 16, 18, bend=L * sag, n=8, dens=.6)
        if rail:
            for e in (-1, 1): chain(b, c(0) + s * e * w / 2 + [0, 62, 0], c(1) + s * e * w / 2 + [0, 62, 0], 13, L * (sag + .02)); [b.beam(o + s * e * w / 2 + [0, 84, 0], o + s * e * w / 2 - [0, 16, 0], 14, dens=.6) for o in (c(0.), c(1.))]
    return b
def brazier(b, x, y, z, s=1.): b.turned([(34 * s, y + 96 * s), (40 * s, y + 92 * s), (22 * s, y + 62 * s), (8 * s, y + 52 * s), (8 * s, y + 10 * s), (28 * s, y)], IRON, 9, (x, z)); b.disc((x, y + 90 * s, z), (0, 1, 0), 33 * s, 'ember', wear=0); b.lamp((x, y + 130 * s, z), (1., .52, .18), 170 * s, 1.7, False); return b
def fire(s, x, y, z, k=1.): s.mist([(x, y + 120 * k, z), (x, y + 165 * k, z), (x + 6 * k, y + 205 * k, z)], [58 * k, 40 * k, 22 * k], (1., .55, .16), 1., 1.1); return s
def tusk(b, p, h, r, lean=0., out=0., skin='bone'): p = vec(*p); return b.tube([p + [lean * h, h, out * h * .3], p + [lean * h * .45, h * .62, out * h], p + [0, h * .25, out * h * .8], p], [r * .06, r * .5, r * .85, r], skin, 9, dens=.6)
