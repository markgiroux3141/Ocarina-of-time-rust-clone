"""Paints over rooms the editor built: the same shape, the same collision and doors, but each face with a picture of its own.
What's flat and square is painted; what's round or small keeps its picture and gets the room's light at its corners.

read(path, rooms) fills the lists of core.py; write(path) puts the painted rooms into the place's model."""
from mesh import *
import core, mats, json, hashlib, pickle, time
from concurrent.futures import ProcessPoolExecutor
GROUP = {}      # name of a face: its key, where it came from, its triangles (points, uv) and picture
REST = []       # (object, material, points, normals, uv): what isn't painted
LEVEL = {}
WATER = []      # a picture, how much it hides
FINE = set()    # what's painted as closely as furniture is
SMALL = 9       # faces narrower than this aren't painted
def C_(V): return np.stack([-V[..., 0], V[..., 2], -V[..., 1]], -1)      # the file's axes to ours: mirrored, so windings turn round
def picture(m):
    f = os.path.join(LEVEL['dir'], m['file'])
    if f not in _P: _P[f] = np.asarray(Image.open(f).convert('RGBA')).astype(np.float32) / 255
    return _P[f]
_P = {}
def parts(T3, ax, sg, at):
    """triangles in one plane, apart where they don't touch"""
    P = np.round(T3, 1); ids = {}; up = list(range(len(P)))
    def find(i):
        while up[i] != i: up[i] = up[up[i]]; i = up[i]
        return i
    for i, t in enumerate(P):
        for e in ((0, 1), (1, 2), (2, 0)): j = ids.setdefault(tuple(sorted(tuple(t[x]) for x in e)), i); up[find(i)] = find(j)      # a shared edge joins them, a corner doesn't
    g = {}; [g.setdefault(find(i), []).append(i) for i in range(len(P))]; return list(g.values())
def rects(T2):
    """2D triangles whose outline is square to the axes, as rectangles"""
    X, Y = (np.unique(np.round(T2[..., i], 1)) for i in (0, 1)); o = []
    for y0, y1 in zip(Y, Y[1:]):
        run = None
        for x0, x1 in zip(X, X[1:]):
            p = np.array([(x0 + x1) / 2, (y0 + y1) / 2]); a, b, c = T2[:, 0], T2[:, 1], T2[:, 2]; s = [(q[:, 0] - r[:, 0]) * (p[1] - r[:, 1]) - (q[:, 1] - r[:, 1]) * (p[0] - r[:, 0]) for r, q in ((a, b), (b, c), (c, a))]
            if ((np.minimum.reduce(s) >= -1e-6) | (np.maximum.reduce(s) <= 1e-6)).any(): run = (run[0], x1) if run else (x0, x1)
            elif run: o.append((*run, y0, y1)); run = None
        if run: o.append((*run, y0, y1))
    return o
def read(path, rooms, named, dens=None):
    """rooms: {number: name of a room said with room()}; named(object, material) -> what a face is painted as, or None to keep its picture"""
    LEVEL.update(dir=path, rooms=rooms, d=json.load(open(os.path.join(path, 'level.json'), encoding='utf8'))); d = LEVEL['d']; M = d['materials']; n = {}      # counted room by room, so a room comes out the same whichever others are painted
    for name in rooms.values(): ROOM[name + '_'] = dict(ROOM[name], dens=dens or ROOM[name].get('close', 1.))       # the furniture's faces are looked at closer
    for o in d['objects']:
        r = rooms.get(o.get('room', 0))
        if r is None or not o.get('render', True) or o['name'] == 'water': continue
        V = C_(np.array(o['verts'], float).reshape(-1, 3)); T3 = V[np.array(o['tris'], int).reshape(-1, 3)]; UV = np.array(o['uvs'], float).reshape(-1, 3, 2); mt = np.array(o['material']); N = -np.cross(T3[:, 1] - T3[:, 0], T3[:, 2] - T3[:, 0]); a = np.linalg.norm(N, axis=1); N = N / np.maximum(a, 1e-9)[:, None]; g = {}
        for i in range(len(T3)):
            if a[i] < 1e-6: continue
            ax = int(np.abs(N[i]).argmax()); m = M[mt[i]]
            if abs(N[i, ax]) > .999 and m['alpha'] == 'opaque' and m['cull'] == 'back': g.setdefault((mt[i], ax, int(np.sign(N[i, ax])), round(float(T3[i, 0, ax]) * 2) / 2), []).append(i)
            else: REST.append((o['name'], mt[i], T3[i], N[i], UV[i], o.get('room', 0)))
        for (m, ax, sg, at), I in sorted(g.items()):
            I = np.array(I)
            for J in parts(T3[I], ax, sg, at):
                J = I[J]; A, B = AX[ax]; Q = T3[J][..., [A, B]]; lo, hi = Q.min((0, 1)), Q.max((0, 1)); kind = named(o['name'], M[m]['name'])
                if min(hi - lo) < SMALL or (hi - lo).prod() < 160: REST.extend((o['name'], m, T3[j], N[j], UV[j], o.get('room', 0)) for j in J); small = True
                else: small = False
                nm = f'{r}_{o["name"][:4]}{n.get(r, 0)}'; n[r] = n.get(r, 0) + 1; rm = r if kind and not small and kind not in FINE else r + '_'
                for x0, x1, y0, y1 in rects(Q):
                    f = float(round(at)); b = np.zeros(6); b[A], b[A + 3], b[B], b[B + 3] = x0, x1, y0, y1; b[ax], b[ax + 3] = (f - 3, f) if sg > 0 else (f, f + 3); box(rm, nm, kind or 'picture', *b)
                if not small: GROUP[nm] = dict(key=(rm, nm, ax, sg, int(round(at))), tris=T3[J], uv=UV[J], m=int(m), room=o.get('room', 0), obj=o['name'])
    hidden = [nm for nm, g in GROUP.items() if buried(g)]      # backs against walls, bottoms on floors: nobody sees them
    for nm in hidden: del GROUP[nm]
    LEVEL['hidden'] = len(hidden); ids = {}; up = []       # what's round throws a rough shade
    def find(i):
        while up[i] != i: i = up[i]
        return i
    solid_ = [x for x in REST if M[x[1]]['alpha'] == 'opaque' and M[x[1]]['cull'] == 'back' and np.abs(x[3]).max() < .999]
    for i, x in enumerate(solid_):
        up.append(i)
        for v in np.round(x[2], 1): j = ids.setdefault(tuple(v), i); up[find(i)] = find(j)
    g = {}; [g.setdefault(find(i), []).append(x[2]) for i, x in enumerate(solid_)]
    for t in g.values(): t = np.concatenate(t); lo, hi = t.min(0), t.max(0); c, h = (lo + hi) / 2, (hi - lo) / 2 * np.array([.62, .9, .62]); (h.max() > 5) and OCC.append(np.concatenate([c - h, c + h]).astype(np.float32))
def buried(g):
    t = g['tris']; w = np.array([[1, 1, 1], [4, 1, 1], [1, 4, 1], [1, 1, 4], [2, 2, 1], [1, 2, 2], [2, 1, 2]], float); w /= w.sum(1)[:, None]; N = np.zeros(3); N[g['key'][2]] = g['key'][3]; P = np.einsum('ij,njk->nik', w, t).reshape(-1, 3) + N * 1.2; return bool(solid(P.astype(np.float32), near(P.min(0), P.max(0), 3, False), .05).all())
def kept(t, q, k):
    """the picture the face had"""
    g = GROUP[k[1]]; m = LEVEL['d']['materials'][g['m']]; im = picture(m); H, W = t.h * S, t.w * S; A, B = AX[k[2]]; p0, p1, q0, q1 = q['ext']; U = np.zeros((H, W, 2)); best = np.full((H, W), -1e9)
    X, Y = np.meshgrid(p0 + (np.arange(W) + .5) / W * (p1 - p0), (q0 + (np.arange(H) + .5) / H * (q1 - q0)) if k[2] == 1 else (q1 - (np.arange(H) + .5) / H * (q1 - q0)))
    for P, uv in zip(g['tris'][..., [A, B]], g['uv']):
        E = np.array([P[1] - P[0], P[2] - P[0]]).T
        if abs(np.linalg.det(E)) < 1e-6: continue
        a, b = np.linalg.inv(E) @ np.stack([X - P[0, 0], Y - P[0, 1]]).reshape(2, -1); inn = np.minimum(np.minimum(a, b), 1 - a - b).reshape(H, W); s = inn > best; best[s] = inn[s]; w = (uv[0] + np.outer(a, uv[1] - uv[0]) + np.outer(b, uv[2] - uv[0])).reshape(H, W, 2); U[s] = w[s]
    u, v = U[..., 0], 1 - U[..., 1]; h, w = im.shape[:2]
    def wrap(x, how): return (1 - np.abs((x % 2) - 1)) if how == 'mirror' else np.clip(x, 0, 1) if how == 'clamp' else x % 1
    x, y = wrap(u, m['wrap_u']) * w - .5, wrap(v, m['wrap_v']) * h - .5; c = np.stack([map_coordinates(im[..., i], [y, x], order=1, mode='grid-wrap') for i in range(3)], -1)
    l = c.mean(-1); return c, 1.2 * (l - l.mean()), np.ones(l.shape)
def dusty(c, t, q, k, how, col='#8d8574'):
    """dust, where nobody wipes: on top of things, most of it far from their edges"""
    if k[2] == 1 and k[3] == 1: d = sm(-.6, 1.4, t.nz(14, p=2.6) + .5 * t.nz(3, p=1.8)) * sm(1, 9, q['dv']); c = mix(c, hexc(col) * np.ones_like(c), np.clip(d * how, 0, .8))
    return c
mats.MAT['picture'] = lambda t, q, k: (lambda r: (dusty(r[0], t, q, k, .38), r[1], r[2]))(kept(t, q, k))
mats.WHOLE.add('picture')
KEYS = lambda: [g['key'] for g in GROUP.values()]
def one(k):
    f = os.path.join(KEEP, 'over', hashlib.sha1(repr((SIG_, k, sorted(ROOM[k[0]].items(), key=str), LAMP, [v for kk, v in MARK.items() if kk == (k[0], *k[2:])])).encode()).hexdigest()[:20])
    if os.path.exists(f): return pickle.load(open(f, 'rb'))
    k, c, e = mats.paint(k); r = k, (np.clip(c, 0, 1) * 255 + .5).astype(np.uint8), e; pickle.dump(r, open(f, 'wb')); return r
SIG_ = ''
def relight(path, at, amb, gain=1.):
    """a model of the world's own, lit as at its place (ours, as everywhere here); its own shade stays"""
    p = os.path.join(path, 'level.json'); d = json.load(open(p, encoding='utf8'))
    for o in d['objects']:
        if not o.get('render', True) or not o['colors']: continue
        V = np.array(o['verts'], float).reshape(-1, 3); T3 = np.array(o['tris'], int).reshape(-1, 3); P = V[:, [0, 2, 1]] + np.array(at, float); C = np.array(o['colors'], float).reshape(-1, 3) / 255; N = np.zeros_like(P); f = np.cross(P[T3[:, 1]] - P[T3[:, 0]], P[T3[:, 2]] - P[T3[:, 0]]) * -1.
        for i in range(3): np.add.at(N, T3[:, i], f)
        L = mats.expose(light_at(P, norm(N), amb, 20) * .62, dict(gain=gain)); o['colors'] = np.clip(L * (.45 + .55 * C / max(np.percentile(C, 95), .01)) * 255, 0, 255).astype(int).ravel().tolist()
    json.dump(d, open(p, 'w'))
def write(out, code=()):
    """the place's model again, with these rooms painted. code: the files the pictures depend on, beside craft's own"""
    import shutil; t = time.time(); d = LEVEL['d']; M = d['materials']; os.makedirs(os.path.join(KEEP, 'over'), exist_ok=True); ks = sorted(KEYS(), key=lambda k: -(lambda p: (p[1] - p[0]) * (p[3] - p[2]) * ROOM[k[0]].get('dens', DENS) ** 2)(plane(k)))
    with ProcessPoolExecutor(10) as ex: P = {r[0]: r[1:] for r in ex.map(one, ks)}
    print(len(ks), 'faces painted', round(time.time() - t, 1), 's')
    if os.path.abspath(out) != os.path.abspath(LEVEL['dir']): shutil.rmtree(out, ignore_errors=True); shutil.copytree(LEVEL['dir'], out)
    O = {}
    def add(room, obj, V, N_, UV, C, m):
        o = O.setdefault((room, obj), dict(name=obj + '_painted', **({'room': room} if room else {}), verts=[], tris=[], uvs=[], colors=[], material=[], surface=[])); n = len(o['verts']) // 3; F = np.stack([-V[:, 0], -V[:, 2], V[:, 1]], -1)
        o['verts'] += F.round(3).ravel().tolist(); o['tris'] += list(range(n, n + len(V))); o['uvs'] += np.round(UV, 5).ravel().tolist(); o['colors'] += np.clip(C * 255, 0, 255).astype(int).ravel().tolist(); o['material'] += [m] * (len(V) // 3); o['surface'] += [-1] * (len(V) // 3)
    for n, g in GROUP.items():
        im, (p0, p1, q0, q1) = P[g['key']]; f = f'textures/painted-{n}.png'; Image.fromarray(im).save(os.path.join(out, f)); M.append(dict(name=f'painted-{n}', texture=f'painted-{n}', file=f, alpha='opaque', opacity=1., cull='back', wrap_u='clamp', wrap_v='clamp')); V = g['tris'].reshape(-1, 3); ax = g['key'][2]; A, B = AX[ax]; v = (V[:, B] - q0) / (q1 - q0)
        add(g['room'], g['obj'], V, None, np.stack([(V[:, A] - p0) / (p1 - p0), 1 - v if ax == 1 else v], -1), np.ones((len(V), 3)), len(M) - 1)
    for o in d['objects']:      # water: a picture of its own, and the room's light on it
        if o['name'] == 'water' and o.get('room', 0) in LEVEL['rooms'] and WATER:
            V = C_(np.array(o['verts'], float).reshape(-1, 3)); mood = ROOM[LEVEL['rooms'][o.get('room', 0)]]; o['colors'] = np.clip(mats.expose(light_at(V, np.tile([0, 1., 0], (len(V), 1)), mood['amb'], 24), mood) * 255, 0, 255).astype(int).ravel().tolist()
            for m in set(o['material']): Image.fromarray((np.clip(WATER[0], 0, 1) * 255).astype(np.uint8)).save(os.path.join(out, 'textures', 'painted-water.png')); M[m].update(file='textures/painted-water.png', texture='painted-water', opacity=WATER[1])
    by = {}
    for x in REST: by.setdefault((x[5], x[0], int(x[1]), *(np.floor(x[2].mean(0) / 160).astype(int))), []).append(x)
    for (room, obj, m, *_), X in by.items():
        V = np.concatenate([x[2] for x in X]); N = np.repeat(np.array([x[3] for x in X]), 3, 0); mood = ROOM[LEVEL['rooms'][room]]; keep = core.OCC[:]; core.OCC.clear(); L = light_at(V, N, mood['amb'], 24); core.OCC.extend(keep); add(room, obj, V, N, np.concatenate([x[4] for x in X]), mats.expose(L * .62, mood), m)
    new = []
    for o in d['objects']:
        if o.get('room', 0) not in LEVEL['rooms'] or not o.get('render', True) or o['name'] == 'water': new.append(o); continue
        s = np.array(o['surface']); I = np.nonzero(s >= 0)[0]
        if len(I): T3 = np.array(o['tris']).reshape(-1, 3)[I]; new.append({**{a: b for a, b in o.items() if a != 'alpha'}, 'render': False, 'tris': T3.ravel().tolist(), 'uvs': np.array(o['uvs']).reshape(-1, 6)[I].ravel().tolist(), 'material': np.array(o['material'])[I].tolist(), 'surface': s[I].tolist()})
    d['objects'] = new + list(O.values()); import flicker; flicker.mend(d); json.dump(d, open(os.path.join(out, 'level.json'), 'w')); print(sum(len(o['tris']) // 3 for o in O.values()), 'triangles,', len(REST), 'of them only lit;', sum(p[0].shape[0] * p[0].shape[1] for p in P.values()), 'texels;', round(time.time() - t, 1), 's')
