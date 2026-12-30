"""Paints a place's rooms, puts what stands in them, and writes it all as `kit play` reads it."""
from mesh import *
import core, mats, pics, json, shutil, pickle, hashlib, time, re, show
from concurrent.futures import ProcessPoolExecutor
CACHE = os.path.join(KEEP, 'painted_' + PART)
class Place:
    """What a place says about itself, beside its rooms. In its world's place.py: build.PLACE = Place(...)"""
    amb = staticmethod(lambda z: np.array(next(iter(ROOM.values()))['amb']))      # the light that's everywhere, by how far in
    static = staticmethod(dict)       # what stands there for good: {name: meshes}. `burning` shines by itself
    write = None        # writes place.json, the scripts and the models of what moves
    start = (0, 0, 0)   # where Link comes in
    far = False         # large: what's lit together is kept to what's near each other
    bodies = None       # makes the soft bodies and gives the boxes they shade the rooms with
    wood = ()           # what's only bumped into and sounds of wood
    unseen = ()         # (room, part): walked on, not drawn
    water = ()          # x0, x1, z0, z1, y, picture, how far one repeat goes, room
    mirror = None       # (y, names): what the water shows upside down
    mirror_in = 'blackwater'
    shade = {}          # name: a light of its own for what's called so
    aside = None        # something slow to make beside the painting; extra gets it
    make = None         # makes its shape all by itself, in place of rooms (underfield)
    extra = None        # (out, what aside made): what's drawn that isn't rooms or meshes
    def __init__(s, **k):
        for a in k: assert hasattr(Place, a), a
        s.__dict__.update(k)
PLACE = Place()
def amb_at(z): return PLACE.amb(z)
def img(a, mode='RGB'): return Image.fromarray((np.clip(a, 0, 1) * 255 + .5).astype(np.uint8))
class Out:
    """a level.json and its textures"""
    def __init__(s, path):
        s.path = path; shutil.rmtree(path, ignore_errors=True); os.makedirs(os.path.join(path, 'textures')); s.mats, s.names, s.objs, s.surf = [], {}, {}, ['stone', 'water', 'wood', 'wall_nograb', 'dirt']
    def mat(s, n, im=None, alpha='opaque', wrap='repeat', opacity=1., cull='back'):
        if n not in s.names: im.save(os.path.join(s.path, 'textures', n + '.png')); s.names[n] = len(s.mats); s.mats.append(dict(name=n, texture=n, file=f'textures/{n}.png', alpha=alpha, opacity=opacity, cull=cull, wrap_u=wrap, wrap_v=wrap))
        return s.names[n]
    def add(s, obj, V, F, UV, C, m, surf=-1, flip=True, **k):
        """V in the level's axes; triangles counter-clockwise from the front there"""
        o = s.objs.setdefault(obj, dict(name=obj, verts=[], tris=[], uvs=[], colors=[], material=[], surface=[], **k)); n = len(o['verts']) // 3; V = np.asarray(V, float); F = np.asarray(F, int); UV = np.asarray(UV, float); used, inv = np.unique(F, return_inverse=True); F = inv.reshape(F.shape); V = V[used]; C = np.broadcast_to(np.asarray(C, float), (used.max() + 1 if np.ndim(C) == 1 else len(C), 3))[used]
        o['verts'] += np.round(np.stack([-V[:, 0], -V[:, 2], V[:, 1]], -1), 3).ravel().tolist(); o['colors'] += np.clip(C * 255, 0, 255).astype(int).ravel().tolist(); F = F[:, ::-1]; UV = UV[:, ::-1]; o['tris'] += (F + n).ravel().tolist(); UV = np.stack([UV[..., 0], 1 - UV[..., 1]], -1); o['uvs'] += np.round(UV, 5).ravel().tolist(); o['material'] += [m] * len(F); o['surface'] += [surf] * len(F)
    def save(s, name, start=(0, 0, 0), **k):
        for q in s.objs.values():      # what's only bumped into: each point once
            if q.get('render', True): continue
            V, i = np.unique(np.array(q['verts']).reshape(-1, 3).round(1), axis=0, return_inverse=True); q['verts'] = V.ravel().tolist(); q['colors'] = [0] * V.size; q['tris'] = i.reshape(-1)[np.array(q['tris'])].tolist()
        for a, b in s.mirror.items() if hasattr(s, 'mirror') else ():      # what the water shows of it: the same, upside down below it, darker the further from it
            q = s.objs[a]; V = np.array(q['verts']).reshape(-1, 3); T3 = np.array(q['tris']).reshape(-1, 3); ok = (V[T3][..., 2].max(1) > b + .5); V[:, 2] = 2 * b - V[:, 2]; m = {**q, 'name': a + '_below', 'verts': V.round(3).ravel().tolist(), 'tris': T3[ok][:, ::-1].ravel().tolist(), 'uvs': np.array(q['uvs']).reshape(-1, 3, 2)[ok][:, ::-1].ravel().tolist(), 'material': np.array(q['material'])[ok].tolist(), 'surface': [-1] * int(ok.sum())}; s.objs[a + '_below'] = m
        d = dict(name=name, axes='x east, y north, z up', cameras=[], materials=s.mats, objects=list(s.objs.values()), surfaces=s.surf, start=[-start[0], -start[2], start[1]], problems=[], theme='shadow_temple', scene='HAKAdan', rim=[640., 640.]); d.update(k); import flicker; flicker.mend(d); open(os.path.join(s.path, 'level.json'), 'w').write(json.dumps(d)); s.tris = sum(len(o['tris']) // 3 for o in s.objs.values() if o.get('render', True)); s.solid = sum(len(o['verts']) // 3 for o in s.objs.values() if not o.get('render', True)); return s
P_ = {}
def pic(n): P_.update(P_ or pics.pics()); return P_[n]
TWO = {'chain', 'bars', 'hair', 'flame', 'glow'}
def wear(out, m, opacity=1.):
    if m not in out.names: a, k = pic(m); out.mat(m, img(a if k != 'opaque' else a[..., :3]), k, 'repeat', .82 if m == 'redwater' else opacity, 'none' if m in TWO else 'back')
    return out.names[m]
def put(out, obj, ms, amb=None, gain=1.05, lightless=False, shade=None):
    """meshes, lit where they stand"""
    if PLACE.far and not shade and not lightless and len(ms) > 6 and np.ptp([m[0][:, 2].mean() for m in ms]) > 300:      # near ones together: fewer walls to ask
        g = {}; [g.setdefault((int(m[0][:, 2].mean() // 200), int(m[0][:, 0].mean() // 400)), []).append(m) for m in ms]; [put(out, obj, q, amb, gain) for q in g.values()]; return
    if shade: L = [np.array(shade) * (.62 + .38 * m[1][:, 1:2]) for m in ms]
    elif lightless: L = [np.ones(np.shape(m[0])) for m in ms]
    else: L = np.split(expose(light_at(np.concatenate([m[0] for m in ms]), np.concatenate([m[1] for m in ms]), amb, 14) * .62, dict(gain=gain)), np.cumsum([len(m[0]) for m in ms])[:-1])
    for (V, N, F, U, m, t), l in zip(ms, L):
        if hasattr(t, 'c'): l, t = t.c, 1.
        out.add(obj, V, F, U, np.clip(l * t, 0, 1), wear(out, m))
MODELS = {}
def model(n, ms, at, gain=1.05, **k):
    """a model of the world's own, lit as at its place; half a turn round, since a figure's model is drawn so"""
    if n in MODELS: return
    p = os.path.join(WORLD, 'models', n); o = Out(p); put(o, 'model', move(ms, at), amb_at(at[2]), gain, **k)
    v = o.objs['model']['verts']; o.objs['model']['verts'] = [round((x - d) * f, 3) for x, d, f in zip(v, [-at[0], -at[2], at[1]] * (len(v) // 3), [-1, -1, 1] * (len(v) // 3))]; o.save('', surfaces=['stone'], rim=[0., 0.]); json.dump(dict(about='Written by workshop/craft/build.py. This file only gives its name: building it in the editor replaces the model by a box.', theme='shadow_temple', parts=[dict(box=[4, 4, 4], material='shadow_temple:wall')]), open(p + '.json', 'w'), indent=1); MODELS[n] = o.tris
def solid_model(n, ms, at, shape, gain=1.75, **k):
    """a model of the world's own that Link stands on or bumps into: boxes, about its own middle."""
    model(n, ms, at, gain, **k); p = os.path.join(WORLD, 'models', n, 'level.json'); d = json.load(open(p)); o = Out.__new__(Out); o.objs, o.path = {}, None; i = len(d['surfaces']); d['surfaces'].append('wood')
    for b in shape:
        for V, N, F, U, *_ in block(*b, 'x'): o.add('collision', V, F, U, (0, 0, 0), 0, i, render=False)
    q = o.objs['collision']; q['verts'] = [v * f for v, f in zip(q['verts'], [-1, -1, 1] * (len(q['verts']) // 3))]; d['objects'].append(q); json.dump(d, open(p, 'w'))
_R = {}
def round_(lo, hi):
    if not _R: L = BOX + [dict(b=x, mat='', room='') for x in core.OCC]; _R.update(l=L, a=np.array([b['b'] for b in L]))
    a = _R['a']; return [_R['l'][i] for i in np.nonzero((a[:, :3] < hi).all(1) & (a[:, 3:] > lo).all(1))[0]]
_G = {}
def sig(k):
    if k not in _G: _G[k] = sig_(k)
    return _G[k]
def sig_(k):
    """all that a face's picture comes from: itself, what's round it, the lamps that reach it and what may stand in their way"""
    p0, p1, q0, q1 = plane(k); ax, (a, c) = k[2], AX[k[2]]; lo, hi = np.zeros(3), np.zeros(3); lo[a], hi[a], lo[c], hi[c], lo[ax], hi[ax] = p0, p1, q0, q1, k[4], k[4]; L = [l for l in LAMP if (np.maximum(np.maximum(lo - l[0], l[0] - hi), 0) ** 2).sum() <= (l[2] * 3.4) ** 2]; l2, h2 = np.minimum.reduce([lo - 170] + [l[0] - 5 for l in L]), np.maximum.reduce([hi + 170] + [l[0] + 5 for l in L]); m = [v for kk, v in MARK.items() if kk == (k[0], k[2], k[3], k[4])]
    return hashlib.sha1(repr((SIG, k, sorted(ROOM[k[0]].items(), key=str), m, [(b['b'].tolist(), b['mat'], b['room'] == k[0]) for b in round_(l2, h2)], [(l[0].tolist(), l[1].tolist(), l[2], l[3]) for l in L])).encode()).hexdigest()[:20] + '.pkl'
def paint_(k):
    f = os.path.join(CACHE, sig(k))
    if os.path.exists(f): return pickle.load(open(f, 'rb'))
    r = mats.paint(k); r = (r[0], (np.clip(r[1], 0, 1) * 255 + .5).astype(np.uint8), r[2]); pickle.dump(r, open(f, 'wb')); return r
SIG = hashlib.sha1(b''.join(open(os.path.join(CRAFT, n), 'rb').read() for n in ('core.py', 'mats.py'))).hexdigest()
def shape():
    """the place's rooms: each face painted, and what stands in them for good"""
    if PLACE.bodies: core.OCC[:] = PLACE.bodies()
    t = time.time(); os.makedirs(CACHE, exist_ok=True); ks = show.keys(); area = lambda k: -(lambda p: (p[1] - p[0]) * (p[3] - p[2]))(plane(k)); ks.sort(key=area)
    with ProcessPoolExecutor(12) as ex: fs = ex.submit(PLACE.aside) if PLACE.aside else None; gr = list(ex.map(paint_, ks)); aside = fs.result() if fs else None
    print(len(ks), 'faces painted', round(time.time() - t, 1), 's'); keep = {sig(k) for k in ks}; [os.remove(os.path.join(CACHE, f)) for f in os.listdir(CACHE) if f not in keep]; pickle.dump({r_[0]: r_[1:] for r_ in gr}, open(os.path.join(KEEP, f'painted_{PART}.pkl'), 'wb'))
    o = Out(os.path.join(WORLD, 'places', PART, 'model')); tex = 0
    for i, (k, c, (p0, p1, q0, q1)) in enumerate(gr):
        m = o.mat('f%03d_%s_%s' % (i, k[0], re.sub('[^a-z0-9]', '', k[1])), Image.fromarray(c), 'opaque', 'clamp'); tex += c.shape[0] * c.shape[1]; ax, (a, b) = k[2], AX[k[2]]; N = np.zeros(3); N[ax] = k[3]; su = 2 if members()[k][0]['mat'] == 'boards' else (4 if members()[k][0]['mat'] in ('earth', 'bonefloor') else 0)
        def quad_(x0, x1, y0, y1):
            P = np.zeros((4, 3)); P[:, ax] = k[4]; P[:, a] = [x0, x1, x1, x0]; P[:, b] = [y0, y0, y1, y1]; u = (P[:, a] - p0) / (p1 - p0); v = (P[:, b] - q0) / (q1 - q0); v = v if ax == 1 else 1 - v; I = [0, 1, 2, 3]
            if np.dot(np.cross(P[1] - P[0], P[2] - P[0]), N) < 0: I = [0, 3, 2, 1]
            return P, [[I[0], I[1], I[2]], [I[0], I[2], I[3]]], np.stack([u, v], -1)
        for x0, x1, y0, y1 in show.inside(k):
            P, F, uv = quad_(x0, x1, y0, y1); o.add('solid', P, F, uv[np.array(F)], (0, 0, 0), m, su, render=False);
            if (k[0], k[1]) in PLACE.unseen: continue      # the water shows the room upside down instead
            if k in PRESS:      # paper with something behind it: as fine a net as that takes
                for c0, c1 in ((x0, x1),):
                    n_, m_ = max(2, int((x1 - x0) / 2.6)), max(2, int((y1 - y0) / 2.6)); X, Q = np.meshgrid(np.linspace(x0, x1, n_), np.linspace(y0, y1, m_)); d_ = np.maximum.reduce([press_(*p, X, Q) for p in PRESS[k]]); V = np.zeros((m_, n_, 3)); V[..., ax] = k[4] + k[3] * d_; V[..., a] = X; V[..., b] = Q; F = []
                    for i_ in range(m_ - 1):
                        for j_ in range(n_ - 1): q_ = [i_ * n_ + j_, i_ * n_ + j_ + 1, (i_ + 1) * n_ + j_ + 1, (i_ + 1) * n_ + j_]; F += [[q_[0], q_[1], q_[2]], [q_[0], q_[2], q_[3]]]
                    V = V.reshape(-1, 3); F = np.array(F); F = F if np.dot(np.cross(V[F[0][1]] - V[F[0][0]], V[F[0][2]] - V[F[0][0]]) * 0 + np.cross(np.eye(3)[a], np.eye(3)[b]), N) > 0 else F[:, ::-1]; uv = np.stack([(V[:, a] - p0) / (p1 - p0), 1 - (V[:, b] - q0) / (q1 - q0)], -1); o.add('room_' + k[0], V, F, uv[F], np.ones((len(V), 3)), m)
                continue
            nx, ny = int(np.ceil((x1 - x0) / 90)), int(np.ceil((y1 - y0) / 90)); X, Q = np.linspace(x0, x1, nx + 1), np.linspace(y0, y1, ny + 1)
            for c0, c1 in zip(X, X[1:]):
                for d0, d1 in zip(Q, Q[1:]): P, F, uv = quad_(c0, c1, d0, d1); o.add('room_' + k[0], P, F, uv[np.array(F)], np.ones((4, 3)), m)
    for b in SOLID:
        for V, N, F, U, *_ in block(*b, 'x'): o.add('solid', V, F, U, (0, 0, 0), 0, 3)
    for b in PLACE.wood:
        for V, N, F, U, *_ in block(*b, 'x'): o.add('solid', V, F, U, (0, 0, 0), 0, 2)
    def sheet(x0, x1, z0, z1, y, m, per, f):
        xs, zs = np.linspace(x0, x1, max(2, int((x1 - x0) / 40) + 1)), np.linspace(z0, z1, max(2, int((z1 - z0) / 40) + 1)); X, Z = np.meshgrid(xs, zs); V = np.stack([X, 0 * X + y, Z], -1).reshape(-1, 3); w = len(xs); F = np.array([t_ for i in range(len(zs) - 1) for j in range(w - 1) for t_ in ((i * w + j, (i + 1) * w + j + 1, i * w + j + 1), (i * w + j, (i + 1) * w + j, (i + 1) * w + j + 1))]); C = np.clip(expose(light_at(V, np.tile([0, 1., 0], (len(V), 1)), f, 10) * 1.0, {}) + .06, 0, 1); o.add('water', V, F, (V[:, [0, 2]] / per)[F], C, wear(o, m), -1)
        V = np.array([[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]]); o.add('watersolid', V, [[0, 2, 1], [0, 3, 2]], np.zeros((2, 3, 2)), (0, 0, 0), 0, 1, render=False)
    for *b, r_ in PLACE.water: sheet(*b, ROOM[r_]['amb'])
    n = 0; core.OCC.clear()      # small things are lit past the walls only
    for name, ms in PLACE.static().items():
        if not ms: continue
        if name == 'burning':
            for V, N, F, U, m, t_ in ms: h = (V[:, 1] - V[:, 1].min()) / np.ptp(V[:, 1]); o.add(name, V, F, U, np.clip((.30 + .75 * h ** 1.5)[:, None] * np.array([1., .82, .62]), 0, 1), wear(o, m))
            continue
        if name in PLACE.shade:
            for m in ms: put(o, name, [m], shade=PLACE.shade[name](m))
            continue
        z = np.array([m[0][:, 2].mean() for m in ms])
        for r0 in sorted({tuple(amb_at(v)) for v in z}): put(o, name, [m for m, v in zip(ms, z) if tuple(amb_at(v)) == r0], np.array(r0))
    if PLACE.extra: PLACE.extra(o, aside)
    if PLACE.mirror: y, names = PLACE.mirror; o.mirror = {k: float(y) for k in names}; wm = next(m for m in o.mats if m['name'] == PLACE.mirror_in); wm['alpha'] = 'blend'; wm['opacity'] = .74
    o.save(PART, PLACE.start); print('triangles', o.tris, 'solid points', o.solid, 'texels', tex, round(time.time() - t, 1), 's')
# ---------------------------------------------------------------- what moves
def P3(x, y, z): return [round(float(-x), 2), round(float(y), 2), round(float(z), 2)]
def fa(d): return float(d) % 360          # 0 looks towards -z, back the way Link came; 180 on, with him
def maker(T_h):
    def th(id_, prefab, at, facing=0, when=None, **s): T_h.append(dict(id=id_, prefab=prefab, at=P3(*at), facing=fa(facing), **({'when': when} if when else {}), settings=s))
    def fig(id_, script, at, facing=0, model=None, anim=None, scale=.01, when=None, values=None, radius=0, stands=False, shadow=0, **s): th(id_, 'scripted/figure', at, facing, when, script=script, scale=scale, radius=radius, stands=stands, shadow=shadow, remembered=False, **({'model': model} if model else {}), **({'animation': anim} if anim else {}), **({'values': values} if values else {}), **s)
    return th, fig
def begin(place=None):
    """for write(): the scripts copied, the place's folder made"""
    shutil.copytree(os.path.join(HOME, 'scripts'), os.path.join(WORLD, 'scripts'), dirs_exist_ok=True); os.makedirs(os.path.join(WORLD, 'places', place or PART), exist_ok=True)
