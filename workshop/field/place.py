"""Sketches of the field above Underfield: three outlines to walk through. python workshop/make.py field, then scripts\\run\\world.bat field --place crook"""
from build import *
import build, time
from land import Light, Level, swatches
PLACES = ('wheel', 'crook', 'steps')
if PART: from lands import *
SKY = dict(sun=(.42, .86, .46), sky_col=(.84, .92, .95), bounce=(.49, .50, .38))
def square():
    """the part of it that gets the finer picture: its middle, half its width"""
    lo, hi = EDGE[:, :2].min(0) - 500, EDGE[:, :2].max(0) + 500; return (lo + hi) / 2, float((hi - lo).max() / 2)
def shape():
    import net, coat, marks, pictures as pics_; t0 = time.time(); say = lambda *a: print(f'  {PART}:', *a, round(time.time() - t0), 's', flush=True); swatches(KEEP); V, F, top = net.rock(); X, G = net.net(V, F); say(len(X), 'points')
    if NORTH_ is not None: q, t = NORTH_.cover(lambda x, z: ground(x, z, False)); G = np.concatenate([G, t + len(X)]); X = np.concatenate([X, q])          # over the tunnel
    A, B = np.concatenate([X, V]), np.concatenate([G, F[top] + len(X)]); (P_, Q_) = (A, B) if SEAT is None else (lambda v, f: (np.concatenate([A, v]), np.concatenate([B, f + len(A)])))(*seat.mesh(SEAT)); light = Light(P_[Q_], None, **SKY); mid, half = square(); n = 1024 if os.environ.get('DRAFT') else 4096; f = os.path.join(KEEP, f'{PART}_{hashlib.sha1(src("lands.py", "net.py", "coat.py", "land.py", *(["seat.py"] if SEAT is not None else [])) + repr(n).encode() + (b'' if NORTH_ is None else A[:, 1].round(1).tobytes())).hexdigest()[:12]}.npz')
    if not os.path.exists(f): near = coat.coat(light, P_, Q_, half, mid, n); say('the field painted'); wide = coat.coat(light, P_, Q_, FAR, (0, 0), n // 2); [os.remove(os.path.join(KEEP, q)) for q in os.listdir(KEEP) if q.startswith(PART + '_')]; np.savez(f, near=near, wide=wide)
    im = np.load(f); say('painted'); o = Level(os.path.join(WORLD, 'places', PART, 'model')); o.mat('field', im['near'], wrap='clamp'); o.mat('far', im['wide'], wrap='clamp'); marks.borrow(o, net.PIT, 'u_', lambda q: q not in ('plain', 'edge', 'river')); o.objs.pop('field', 0)
    if SEAT is not None: seat.plain(o, ('u_village', 'u_howe', 'u_manor', 'u_falls')); o.objs.pop('u_bumps', 0)          # the pit's houses are only to be seen from up here
    T = A[B]; m = T.mean(1); near = (np.abs(T[..., [0, 2]] - mid) < half - 8).all((1, 2)); s = np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]); s = s[:, 1] / np.linalg.norm(s, axis=1); d = edge_d(m[:, 0], m[:, 2]); w = np.full(len(B), 'ground', 'U12'); w[road_d(m[:, 0], m[:, 2]) < 0] = 'dirt'; w[(kind(m[:, 0], m[:, 2], 'desert') > .5) & (d < 900)] = 'sand'; w[(s < .72)] = 'wall_nograb'
    for pic, k, c, r in (('field', near, mid, half), ('far', ~near, np.zeros(2), FAR)):
        for q in sorted(set(w)): j = k & (w == q) & (d > -1600); o.add(pic, A, B[j], (A[:, [0, 2]] - c + r) / (2 * r), 1., pic, q)
        j = k & (d <= -1600); o.add(pic, A, B[j], (A[:, [0, 2]] - c + r) / (2 * r), 1., pic)
    e = np.array([p[:2] for p in EDGE[::6]]); nx = np.gradient(e, axis=0); nx = np.stack([nx[:, 1], -nx[:, 0]], 1) / np.linalg.norm(nx, axis=1)[:, None]; nx = nx * (-1 if edge_d(*(e[0] + nx[0] * 800)) > edge_d(*(e[0] - nx[0] * 800)) else 1); e = e + nx * 1300; k = len(e); W = np.concatenate([np.stack([e[:, 0], 0 * e[:, 0] + y, e[:, 1]], 1) for y in (-400., 5200.)]); q = [t for i in range(k) for t in ((i, (i + 1) % k, k + (i + 1) % k), (i, k + (i + 1) % k, k + i))]; o.add('field_fence', W, q + [t[::-1] for t in q], solid='wall_nograb')          # nobody gets out of a sketch
    o.mat('sea', pics_.make('pond')[..., :3], scroll=(1, 1)); M = L['marks']; marks.NET[:] = [A, B]; marks.settle(o, [n for n in o.objs if n in ('u_flowers', 'u_grass')]); marks.trees(o); marks.grass(o); marks.water(o); marks.tree(o, *M['tree']); marks.arch(o, *M['arch']); marks.light(o, *M['light']); marks.belfry(o, *M['belfry']); marks.town(o, *M['town']) if SEAT is None else seat.put(o, SEAT, im['near'], mid, half); marks.hall(o, X); marks.steam(o, X); NORTH_ is not None and north.face(o, A, B, L['peaks'][0]); say('things')
    o.save(PART, (EXIT[0], UP + 4, EXIT[1] + 90), scene='spot00', theme='kokiri'); json.dump(dict(mid=mid.tolist(), half=half), open(os.path.join(KEEP, PART + '.json'), 'w')); say('solid points', len(o.points), 'triangles', sum(len(x) for q in o.objs.values() if q.get('render', True) for x in q['tris']))
NAMES = dict(mountains=('THE KETTLES', 'Mountains. Something up there is always on the boil.'), town=('THE TOWN', 'Walls, a castle, and a great many chimneys.'), sea=('THE SEA', 'A lamp on a rock. Nobody rows out to it.'), desert=('THE RED COUNTRY', 'Through the arch, if the wind lets you.'), wood=('THE WOOD', 'One of the trees is much too large.'), marsh=('THE MARSH', 'The bell tower has been sinking since supper.'))
def bearing(a, b): return round(float(np.degrees(np.arctan2(b[0] - a[0], -(b[1] - a[1]))) % 360), 1)
def write():
    """where Link can start, and a board at the end of each road"""
    import seat; os.makedirs(os.path.join(WORLD, 'places', PART), exist_ok=True); at = lambda p, up=6: [round(float(p[0]), 1), round(float(ground(p[0], p[1])) + up, 1), round(float(p[1]), 1)]; pk = L['peaks'][0][:2]; g = (EXIT[0], EXIT[1] + 90); sp = dict(gate=dict(at=at(g), facing=175), turn=dict(at=at((-3500, 1900)), facing=bearing((-3500, 1900), pk)), ring=dict(at=at((2200, -2750)), facing=45)); T = []
    for n, (title, says) in NAMES.items():
        if SEAT is not None and n == 'town' or NORTH_ is not None and n == 'mountains': continue
        w = curve([(*p[:2], 0) for p in L['roads'][n]], 90); i = max(j for j in range(len(w)) if edge_d(w[j, 0], w[j, 1]) > 150 and ground(*w[max(j - 6, 0):j + 1, :2].T).min() > L['sea'] + 40); a, b = w[i, :2], w[min(i + 8, len(w) - 1), :2]; d = (b - a) / np.hypot(*(b - a)); s = a - d * 420 if n != 'mountains' else w[max(i - 26, 0), :2]; sp[n] = dict(at=at(s), facing=bearing(s, L['marks'].get({'wood': 'tree', 'sea': 'light', 'marsh': 'belfry', 'desert': 'arch'}.get(n, n), pk)[:2])); q = a + np.array([-d[1], d[0]]) * 90; T.append(dict(id='sign_' + n, prefab='signs/square', at=at(q, 0), facing=bearing((0, 0), -d), settings=dict(says=f'{title}\n{says}\n\n(Not built yet.)')))
    if SEAT is not None:          # Ringstead itself, its people, its doors, its weather
        more, Q = seat.things(WORLD, PART, SEAT.tolist()); sp.update(more); T += Q; a = (1450, 5750); sp['above'] = dict(at=at(a), facing=bearing(a, SEAT[[0, 2]])); a = (2850, 12350); T.append(dict(id='sign_town', prefab='signs/square', at=at((2960, 12210), 0), facing=250, settings=dict(says='RINGSTEAD\n\nThe rest has been scratched out.')))
    if NORTH_ is not None: more, Q = north.things(NORTH_, ground); sp.update(more); T += Q; north.bring(WORLD, PART)          # the Tor, and all that's up there
    json.dump(dict(like='hyrule_field', time_passes=False, sees=32000, haze='#93a9c4', spawns=sp, things=T), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1); json.dump(dict(format=1, name='The field above', **seat.project(WORLD), start=dict(place='steps', spawn='above', link='child', time='10:30', hearts=4, has=['kokiri_sword', 'deku_shield', 'slingshot'])), open(os.path.join(WORLD, 'project.json'), 'w'), indent=1)
build.PLACE = Place(write=write, make=shape)
