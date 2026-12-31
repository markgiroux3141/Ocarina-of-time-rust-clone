"""Everything in Underfield that somebody made or that grew by itself: houses from the pool (workshop/buildings, workshop/objects), what gear.py makes, and
what moves (movers.py). It's painted in groups, each in the light of the rock and of what stands round it, kept, and put into the level."""
import hashlib, os, pickle, re, sys, time
from concurrent.futures import ProcessPoolExecutor
from where import KEEP, WORLD, SHOP, src
from shape import *
from terrain import ground, height, top, stand, mid
from land import Light, Level
from buildings.site import Site
from buildings.form import yaw, Build
from buildings import form
import buildings, gear
SKY = dict(sun=(.42, .86, .46), light=dict(sky_col=(.84, .92, .95), bounce=(.49, .50, .38)))
WEATHER = dict(village=dict(moss=.20, damp=.5), falls=dict(moss=.38, damp=.75), deep=dict(moss=.22, damp=.6), quarry=dict(moss=0., damp=.3, grime=.7, green=.2), coil=dict(moss=.16, damp=.5), plain=dict(moss=0., damp=.4, green=.3), howe=dict(moss=.08, damp=.45, green=.3), manor=dict(moss=.20, damp=.85, grime=.9, green=.5))
class Rec:
    """what a Level would be told, kept to tell it later"""
    def __init__(s): s.mats, s.adds, s.flames = [], [], []
    def flame(s, at, high, wide=None, **k): s.flames.append((at, high, wide, k))
    def mat(s, n, im, alpha='opaque', wrap='repeat', opacity=1., two=False, scroll=None): s.mats.append((n, im, alpha, wrap, opacity, two, scroll))
    def add(s, obj, V, F, UV=None, C=1., mat=None, solid=None): s.adds.append((obj, np.asarray(V, np.float32), np.asarray(F), None if UV is None else np.asarray(UV, np.float32), C, mat, solid))
    def play(s, L, pre=''):
        for n, *k in s.mats: L.mat(pre + n, *k)
        for at, high, wide, k in getattr(s, 'flames', []): L.flame(at, high, wide, **k)
        for obj, V, F, UV, C, m, solid in s.adds: L.add(pre + obj, V, F, UV, C, pre + m if m else None, solid)
class Near:
    """what's round a group, only for its light"""
    def __init__(s, T, leafy=False): s.T = T; s.two = s.draw = False; s.solid = None; s.k = {'leafy': True} if leafy else {}; s.skin = 'around'; s.size = (1, 1)
    def mesh(s): return s.T.reshape(-1, 3), np.arange(len(s.T) * 3).reshape(-1, 3), None
_C = {}
def where_(p):
    x, y, z = p
    if y > UP - 150: return 'plain'
    if z > 1650 and y < 1000: return 'manor' if manor_r(x, z) < 620 else 'howe'
    return 'coil' if y > 560 else 'quarry' if x > 1450 else 'deep' if x < -1350 else 'falls' if z < -1350 else 'village_w' if x < 60 else 'village_e'
def layout():
    """[(group, build, at, turn, name, options)], what stands there for good"""
    if 'l' not in _C:
        import props, houses; props.standing(); o = houses.all_(); _C['l'] = o
    return _C['l']
def tris(b, M=np.eye(3), at=0.):
    """what of it throws a shadow, and what of that is leaves"""
    S, L = [], []
    for c in b.charts:
        if c.two and not c.k.get('leafy') or c.k.get('clear') or c.k.get('flow'): continue
        V, F, _ = c.mesh()
        if len(F): (L if c.k.get('leafy') else S).append(V[F] @ M.T + at)
    e = np.zeros((0, 3, 3)); return np.concatenate(S) if S else e, np.concatenate(L) if L else e
def solids():
    """all of that, group by group: {group: (solid, leafy)}"""
    if 's' not in _C:
        by = {}; [by.setdefault(g, []).append(tris(b, yaw(t), np.array(at, float))) for g, b, at, t, n, k in layout()]
        for n, (b, base) in gear.GEAR.items(): by.setdefault(where_(base), []).append(tris(b))
        _C['s'] = {g: tuple(np.concatenate([q[i] for q in L]) for i in (0, 1)) for g, L in by.items()}
    return _C['s']
def code(): return b''.join(open(os.path.join(SHOP, *p.split('/')), 'rb').read() for p in ('buildings/skins.py', 'buildings/skins2.py', 'objects/skins3.py', 'buildings/site.py', 'buildings/form.py', 'craft/land.py', 'craft/lib.py'))
def key_of(q):
    """a name for how it all looks, made of its shape, its pictures and what's round it"""
    h = hashlib.sha1(code())
    def eat(a): h.update(np.asarray(a, np.float32).round(1).tobytes())
    for b, M, o, base, w, n in q['parts']:
        for c in b.charts: V, F, uv = c.mesh(); eat(V @ M.T + o); h.update(re.sub(r' at 0x\w+', '', repr((c.skin, c.size, c.solid, c.dens, c.two, c.wear, c.draw, c.k, n))).encode())
        [eat(P) for P, _ in b.boxes]; h.update(repr([(np.round(p, 1).tolist(), r) for p, col, r, t in b.lamps]).encode()); eat(o)
    h.update(repr(sorted(q['weather'].items())).encode()); [eat(np.sort(T.mean(1).round(0), 0)) for T in q['near']]; return h.hexdigest()[:14]
def jobs():
    """what's to paint: a group at a time, and every moving thing by itself"""
    if 'j' in _C: return _C['j']
    import props, movers
    (V, F), (V2, F2) = ground(); w, lv, _ = props.old_tree(); rock = np.concatenate([V[F], V2[F2], props.corners(w)]); leaf = props.corners(lv); S = solids(); G = {}; o = []
    for g, b, at, t, n, k in layout(): G.setdefault(g, []).append((b, yaw(t), np.array(at, float), np.array(at, float), k.get('weather'), n))
    for n, (b, base) in gear.GEAR.items(): G.setdefault(where_(base), []).append((b, np.eye(3), np.zeros(3), base, None, n))
    def near(lo, hi, me=None, far=700.):
        k = lambda T: T[((T.max(1) > lo - far) & (T.min(1) < hi + far))[:, [0, 2]].all(1)]; return [rock, *[k(T) for g, (T, _) in S.items() if g != me], leaf, *[k(T) for g, (_, T) in S.items() if g != me]], 1 + sum(g != me for g in S)
    for g, parts in G.items():
        P = np.array([p[3] for p in parts]); T, n_solid = near(P.min(0) - 200, P.max(0) + 200, g); o.append(dict(name=g, parts=parts, weather=WEATHER[g.split('_')[0]], near=T, n=n_solid, models={}))
    for n, (b, at, t, sol) in movers.models().items():
        at = np.array(at, float); T, n_solid = near(at - 200, at + 200); o.append(dict(name='m_' + n, parts=[(b, yaw(t), at, at, None, 'model:' + n)], weather=WEATHER[where_(at).split('_')[0]], near=T, n=n_solid, models={n: (at, t)}))
    _C['j'] = o; return o
def paint_(q):
    """one job done: the level's part of it, and the models"""
    t = time.time(); s = Site(q['name'], weather=q['weather'], **SKY)
    for b, M, o, base, w, n in q['parts']: s.add(b, M, o, base, w, n)
    own = {}; s.movers.update({n: (a, t_, dict(script='')) for n, (a, t_) in q['models'].items()})
    for b, M, o, base, w, n in q['parts']:      # what moves on a house of the pool: a model of its own, where it hangs
        for m in b.movers: at = M @ m['at'] + o; i = f"{n}_{m['id']}"; own[i] = (at, float(np.degrees(np.arctan2(M[0, 2], M[0, 0]))), m); s.movers[i] = own[i]; s.add(m['build'], M, at, base, w, 'model:' + i)
    names = [c[3] for c in s.charts]; s.charts += [(Near(T, i >= q['n']), s.weather, None, 'around') for i, T in enumerate(q['near']) if len(T)]; s.paint(); s.meshes, s.charts = s.meshes[:len(names)], s.charts[:len(names)]; R = Rec(); s.pack(R, [i for i, n in enumerate(names) if not n.startswith('model:')]); s.flows(R)
    for i, (c, _, _, n) in enumerate(s.charts):
        if not c.draw and c.solid and not n.startswith('model:'): V, F, _ = s.meshes[i]; R.add(n + '_solid', V, F, solid=c.solid)
    for P, f in s.boxes:
        for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): c = P[a]; nrm = np.cross(c[1] - c[0], c[2] - c[0]); c = c if nrm @ (c.mean(0) - P.mean(0)) > 0 else c[::-1]; R.add('boxes', c, [[0, 1, 2], [0, 2, 3]], solid=f)
    M = {}
    for n, (at, turn_) in {**q['models'], **{n: (a, t_) for n, (a, t_, _) in own.items()}}.items(): D = Rec(); s.pack(D, [i for i, c in enumerate(names) if c == 'model:' + n], at, turn_); M[n] = D
    return dict(rec=R, models=M, own={n: (a.tolist(), t_, dict(script=m['script'], values=m['values'], settings=m.get('settings', {}))) for n, (a, t_, m) in own.items()}, lamps=[(p, c, r) for p, c, r, th in s.lamps if th], took=time.time() - t)
def _job(a):
    i, f = a; r = paint_(jobs()[i]); [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith(f"built_{jobs()[i]['name']}__")]; pickle.dump(r, open(f, 'wb'), 4); return i, r['took']
def all_done():
    """every job's outcome, painted now if it isn't there"""
    if 'd' in _C: return _C['d']
    t = time.time(); J = jobs(); fs = [os.path.join(KEEP, f"built_{q['name']}__{key_of(q)}.pkl") for q in J]; todo = [(i, f) for i, f in enumerate(fs) if not os.path.exists(f)]; todo.sort(key=lambda a: -sum(len(p[0].charts) for p in J[a[0]]['parts'])); print(f'{len(J)} groups, {len(todo)} to paint', round(time.time() - t), 's', flush=True)
    if len(todo) > 1:
        with ProcessPoolExecutor(min(6, len(todo))) as ex: [print('  painted', J[i]['name'], round(s), 's', flush=True) for i, s in ex.map(_job, todo)]
    elif todo: _job(todo[0])
    _C['d'] = [pickle.load(open(f, 'rb')) for f in fs]; print('built', round(time.time() - t), 's', flush=True); return _C['d']
def build(o):
    """into the level, and the models beside it"""
    import json, props, movers
    for q, r in zip(jobs(), all_done()):
        r['rec'].play(o, q['name'] + '_')
        for n, D in r['models'].items():
            p = os.path.join(WORLD, 'models', n); L = Level(p); D.play(L)
            if n in movers.models():
                for V, F, s in movers.models()[n][3]: L.add('collision', np.asarray(V, float) * [-1., 1, -1], F, solid=s)
            L.save(n, (0, 0, 0), rim=(0., 0.)); json.dump(dict(about='Written by workshop/underfield. This file only gives its name: building it in the editor replaces the model by a box.', theme='kokiri', parts=[dict(box=[4, 4, 4], material='kokiri:wall')]), open(p + '.json', 'w'), indent=1)
def things():
    """what the houses bring with them: (things, spawns)"""
    import houses; s = Site('hollow', **SKY); T = []
    for g, b, at, t, n, k in layout():
        if b.doorways: s.put(b_ := _doors(b), at, t, n, prefab='doors/field', gone=k.get('gone', False), to=k.get('to'), inside=k.get('inside'))
        elif b.things: s.put(_doors(b), at, t, n)
    for r in all_done():
        for n, (at, t, m) in r['own'].items():
            f = next(p for p in (os.path.join(SHOP, d, 'scripts', m['script'] + '.luau') for d in ('buildings', 'objects')) if os.path.exists(p)); open(os.path.join(WORLD, 'scripts', m['script'] + '.luau'), 'w', newline='\n').write(open(f).read()); own = n[:n.rindex('_') + 1]
            T.append(dict(id=n, prefab='scripted/figure', at=np.round(at, 2).tolist(), facing=-t % 360, settings=dict(script=m['script'], model='own/' + n, scale=1, radius=0, stands=False, shadow=0, remembered=False, values={a: own + v[1:] if isinstance(v, str) and v[:1] == '~' else v for a, v in m['values'].items()}) | m['settings']))
    lamps = [];        # it's always day out here, and a place has room for 32 lights: the caves need them
    lamps += [(np.array([*houses.by('shed', -122, 58)[:2][:1], 60., houses.by('shed', -122, 58)[1]]), np.array([1., .55, .25]), 80.)]; T += [dict(id=f'light{i}', prefab='lights/lamp', at=np.round(p, 1).tolist(), settings=dict(color='#%02x%02x%02x' % tuple(int(np.clip(x, 0, 1) * 255) for x in c / max(c.max(), 1)), reach=int(r * 2.6))) for i, (p, c, r) in enumerate(lamps)]; return s.things + T, s.spawns
def _doors(b): q = Build(1); q.doorways, q.things = b.doorways, b.things; return q
