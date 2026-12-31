"""The Hold, the mountain city of the Tor (BACKLOG.md). python workshop/make.py hold, then scripts\\run\\world.bat hold --spawn gate"""
from build import *
import build, time
from where import SHOP
from land import Level
sys.path[:0] = [os.path.join(SHOP, 'creatures', d) for d in ('craft', 'designs')]
PLACES = ('winding', 'mile', 'shelf', 'snow', 'grin', 'column', 'hearth', 'bunks', 'stores', 'boiler', 'mill', 'seer', 'shrine', 'shack', 'post', 'ice', 'adit', 'toll', 'grotto', 'takings')
import winding as W
def doors(s, of=''):
    """what turns in a painted place, as models of its own and as things: doors, and what the wind or a wheel moves"""
    import city; T = []
    for n, (at, turn, m) in s.movers.items(): n_ = of + n; D = own(n_); s.pack(D, [i for i, c in enumerate(s.charts) if c[3] == 'model:' + n], at, turn); D.save(n_, (0, 0, 0), rim=(0., 0.)); T += [dict(id=n if i is None else f'{n}_{i}', prefab='scripted/figure', at=p, facing=round(-turn % 360, 2), settings=dict(script=m['script'], model='own/' + n_, scale=1., radius=0, stands=False, shadow=0, remembered=False, values=v)) for i, p, v in ([(i, p, dict(size=k)) for i, (p, k) in enumerate(m['places'])] if 'places' in m else [(None, at.round(2).tolist(), m['values'])])]
    T += [dict(id=city.dwell.door_id(g['to']), prefab='scripted/figure', at=(g['at'] + g['out'] * 9 + [0, 1, 0]).round(1).tolist(), facing=round(float(np.degrees(np.arctan2(g['out'][0], -g['out'][2])) % 360), 1), settings=dict(script='doorway', radius=12, height=80, stands=False, shadow=0, remembered=False, values=dict(to=g['to'] if '.' in g['to'] else g['to'] + '.door'))) for g in s.goes]
    return T
def shape():
    """what's seen, from city.py, and what Link walks on and bumps into, from the sketch. GREY=1: only the sketch, in seconds"""
    t0 = time.time(); to = os.path.join(WORLD, 'places', PART, 'model')
    if os.environ.get('GREY'): o, start = W.save(to); o.save(PART, start, scene='spot00', theme='kokiri'); return
    import city
    s = city.whole(); s.paint(); o = Level(to); s.pack(o, [i for i, c in enumerate(s.charts) if not c[3].startswith('model:')]); s.flows(o); W.solids(o, s.grey)
    for P, f in s.boxes:
        for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): q = P[a]; n = np.cross(q[1] - q[0], q[2] - q[0]); q = q if n @ (q.mean(0) - P.mean(0)) > 0 else q[::-1]; o.add('boxes', q, [[0, 1, 2], [0, 2, 3]], solid=f)
    T = doors(s); json.dump(T, open(os.path.join(KEEP, 'turning.json'), 'w')); o.save(PART, (0, W.level(4) + 4, W.OUT + 420), scene='spot00', theme='kokiri')
    print('  solid points', len(o.points), 'solid triangles', sum(sum(len(x) for x in q['tris']) for q in o.objs.values() if q.get('render', True) is False), 'drawn', sum(len(x) for q in o.objs.values() if q.get('render', True) for x in q['tris']), round(time.time() - t0), 's')
def own(n):
    """a model of the world's own, still to be filled"""
    p = os.path.join(WORLD, 'models', n); os.makedirs(os.path.dirname(p), exist_ok=True); json.dump(dict(about='Written by workshop/hold. This file only gives its name: building it in the editor replaces the model by a box.', theme='shadow_temple', parts=[dict(box=[4, 4, 4], material='shadow_temple:wall')]), open(p + '.json', 'w'), indent=1); return Level(p)
def lift():
    """what Link rides: a plate of planks with its solid"""
    o = own('lift'); g = W.Grey(); h = W.LIFT_W / 2; f = lambda x, y, z: np.array([x, y, z], float); g.box(f, (-h, -16, -h), (h, 0, h), 'planks', 'wood', top='planks'); k = W.pics(); o.mat('planks', k['planks'])
    for P, uv, n, mat, solid, *_ in g.q: F = [(0, 1, 2), (0, 2, 3)]; o.add('lift', P, F, uv / 64, .85 if n[1] > .5 else .5, 'planks'); o.add('lift_solid', P, F, solid='wood')
    o.save('lift', (0, 0, 0), rim=(0., 0.))
# ---------------------------------------------------------------- who's there
# a blow's sound, what flies, how far ahead of him, how high and how large; for a figure of its own size
WORK = dict(sledge=('NA_SE_IT_HAMMER_HIT', 'sparks', 74, 54, .8), tamp=('NA_SE_EV_STONE_BOUND', 'dust', 44, 4, .22), rove=('NA_SE_IT_WALL_HIT_HARD', 'sparks', 76, 82, .5), slice=('NA_SE_EV_FLAME_IGNITION', 'fire', 104, 52, .5), puff=(None, 'sparks', 156, 16, .5), chip=('NA_SE_IT_REFLECTION_WOOD', None, 0, 0, 0),
    goad=('NA_SE_IT_ROLLING_CUT', 'dust', 110, 4, .2), bedrock=('NA_SE_EV_WALL_BROKEN', 'sparks', 336, 226, 3.), windlass=(None,) * 5, tong=(None,) * 5, snuff=(None,) * 5, gantry=(None,) * 5)
FIXED = ('sledge', 'tamp', 'slice', 'windlass', 'puff', 'tong', 'bedrock', 'gantry', 'rove', 'chip')          # they don't turn to whoever speaks to them: their hands are full
# round a house of each kind: who, where he stands by it (x along the wall, z out from it), what he looks at, and how high he stands
CREWS = dict(yard=[('sledge', (67, 176), (67, 0)), ('tong', (-14, 106), (67, 101), 0, 1.4), ('puff', (-66, 236), (-66, 0))], kiln=[('slice', (0, 286), (0, 0))], boiler=[('rove', (-104, 254), (-104, 0))], cut=[('tamp', (40, 150), (0, 60)), ('rove', (-103, 100), (-103, 0))], scaf=[('chip', (-6, 31), (-6, 0), 150), ('chip', (50, 31), (50, 0), 300), ('rove', (-104, 188), (-104, 0))],
    drums=[('snuff', (150, 236), (60, 300))], store=[('windlass', None, None)], wheel=[('tamp', (128, 216), (128, 0))], barracks=[('hobnail', (0, 214), (0, 400))], pile=[('haul', (150, 196), (0, 60))], slab=[('snuff', (96, 236), (0, 330))])
LINES = dict(clinker=("That coal's been burning since before your people had names.\n\nIt has better manners, too.", "You're dripping. What is that? Water?\n\nDisgusting."), haul=("Down is where you go when you're no use up there.\n\nWhat did you do?", "You're standing where I walk.\n\nI don't go round."), quarry=("Forty more and I get a helmet.",), dunt=("Mind the sparks.\n\nNo. Don't mind them. You'll learn faster.", "Do I come to your house and stand in your light?"), scarp=("Closer. Go on.\n\nEverybody likes it warm, right up until they don't.",),
    hobnail=("Is that a sword? Give it back to whoever's toothpick it is.", "I'm told to throw you out.\n\nI'm also told lunch is now."), lamellar=("The last soft one we had in here cried on the floor.\n\nIt rusted.",), pebble=("I'm not allowed up there.\n\nYou go up there. Then tell me what happened to you.",), lode=("I read the ground. It says you walk like somebody who's lost.",))
IDLE = dict(drums=(1, 3), slab=(2, 4), wheel=(1, 3), cut=(2,), boiler=(1,), store=(2,), pile=(2, 3), barracks=(1, 2))          # rings where nobody's at work at a house of that kind; and only the first of its kind on a ring has anybody
def arc_(r, b0, b1, y, n=None):
    """a way round the pit, there and back: from the last point they go straight to the first, so the way back is in it too, or they'd cut the corner through the railing"""
    n = n or max(3, int(abs(b1 - b0) / 5) + 1); P = [[round(float(v), 1) for v in W.at(r, b, y)] for b in np.linspace(b0, b1, n)]; return P + P[-2:0:-1]
def folk():
    """workers, those who run about for them, and guards, none of whom is pleased. Gives back the things and the paths"""
    from creatures import creatures
    sys.path[:0] = [os.path.join(SHOP, 'creatures', d) for d in ('craft', 'designs')]          # a folk.py lies in other folders too
    from hold_folk import HITS, FRAMES
    crew = {f[0] for v in CREWS.values() for f in v}; walkers = {'grit', 'lintel', 'hobnail', 'lamellar'}; other = {'goad', 'gantry', 'bedrock', 'gateplate', 'dunt', 'clinker', 'pebble', 'lode', 'scarp', 'quarry'}
    c = creatures(*sorted(crew | walkers | other)); T = []; n = {}; paths = {}; late = np.random.default_rng(6)
    def put(who, p, facing, scale=1., says=None, name=None, **values):
        i = n[who] = n.get(who, 0) + 1; v = dict(says=list(says or LINES.get(who) or c.known[who].get('friend', c.known[who])['settings']['values']['says']), **values); s = {}
        if who in WORK:
            snd, does, ahead, high, size = WORK[who]; v.update(watches=None, hits=list(HITS.get(who, ())), long=FRAMES[who], sound=snd, late=round(float(late.uniform(0, 3)), 2), fixed=who in FIXED or None); s['script'] = 'work'
            if does: v.update(does=does, ahead=round(ahead * scale), high=round(high * scale), size=size)
        c(T, who, (0, 0, 0), facing, scale=scale, name=name or f'{who}_{i}', friend='friend' in c.known[who], values=v, **s); T[-1]['at'] = [round(float(x), 1) for x in p]; return T[-1]
    seen = {}
    for k, kind, b in W.HOUSES:
        i = seen[kind, k] = seen.get((kind, k), -1) + 1
        if i or k in IDLE.get(kind, ()): continue
        f = W.frame(W.RING[k] + W.WIDE, b, W.level(k))
        for who, at, look, *more in CREWS.get(kind, ()):
            y, scale = (more + [0, 1.][len(more):])
            if who == 'chip' and y == 150 and k % 2 == 0: continue
            if at is None: d = b; left, on = (np.array([-np.cos(np.radians(d)), 0, -np.sin(np.radians(d))]), np.array([np.sin(np.radians(d)), 0, -np.cos(np.radians(d))])); put(who, f(61, 1, 211) - left * 52 - on * 57, d); continue          # under the hoist: his rope hangs from its arm
            p = f(at[0], y + 1, at[1]); d = f(look[0], 0, look[1]) - p; put(who, p, np.degrees(np.arctan2(d[0], -d[2])) % 360, scale)
    near = lambda k, kind, i=0: [h[2] for h in W.HOUSES if h[0] == k and h[1] == kind][i]
    # those with one place of their own
    for kind, k, who, (x, z, turn) in (('yard', 2, 'dunt', (250, 190, 200)), ('kiln', 4, 'clinker', (-110, 236, 330)), ('kiln', 2, 'scarp', (120, 230, 60)), ('pile', 3, 'quarry', (0, 176, 0)), ('barracks', 2, 'lamellar', (130, 214, 180)), ('scaf', 2, 'pebble', (170, 200, 230)), ('cut', 3, 'lode', (150, 170, 180))): b = near(k, kind); put(who, W.frame(W.RING[k] + W.WIDE, b, W.level(k))(x, 1, z), (b + turn) % 360)
    for k, b, turn in ((4, 215, 250), (2, 285, 180), (1, 150, 90)): put('goad', W.at(W.RING[k] + 190, b, W.level(k) + 1), b + turn)
    t = put('bedrock', W.at(1050, 320, -130), 320 + 90, shakes=3, shaken=1100, heard=2600); t['settings'].update(stands=False, radius=150, height=420, shadow=0)
    put('gantry', W.at(W.RING[2] + 70, 45, W.level(2) + 1), 45)['settings'].update(radius=62)
    # those who go up and down
    def goes(who, k, r, b0, b1, speed, says=None):
        i = n.get(who, 0) + 1; paths[f'{who}_{i}'] = arc_(W.RING[k] + r, b0, b1, W.level(k) + 1); t = put(who, W.at(W.RING[k] + r, b0, W.level(k) + 1), b0 + 90, says=says, walks=speed, watches=None); t['settings']['path'] = f'{who}_{i}'
    # (the lanes keep clear of what stands on the rings: python workshop/craft/stands.py hold winding)
    goes('lintel', 3, 93, 320, 339, 46); goes('lintel', 2, 93, 302, 321, 46)
    for k, r, b0, b1 in ((4, 110, 150, 172), (4, 70, 188, 212), (4, 100, 300, 330), (3, 30, 200, 236), (3, 30, 30, 64), (2, 30, 262, 300), (2, 80, 100, 132), (1, 30, 195, 222), (1, 50, 75, 110), (1, 30, 246, 284)): goes('grit', k, r, b0, b1, 88)
    def watches(who, r, b0, b1, says):
        goes(who, 3, r, b0, b1, 44, says); t = T[-1]; t['settings'].update(script='watch'); t['settings']['values'].update(pace=40, runs=122, sees=460, trial='gateplate_1.on', post='winding.ring3', shout='NA_SE_EN_MORIBLIN_VOICE', out="Got you!\n\nOut. OUT. And wipe that look off.")
    watches('hobnail', 85, 70, 106, ("Walk. Don't run. If you run, I have to.",)); watches('hobnail', 95, 262, 300, ("Third ring. Third watch. Third time today I've been asked.\n\nMove.",)); goes('lamellar', 1, 40, 288, 320, 44, ("Nobody goes in the pit without a ticket.\n\nNobody has a ticket.",))
    f = W.frame(W.OUT, 180, W.level(4)); [put('gateplate', f(s * 122, 1, -60), 180 - s * 30, says=says)['settings'].update(**({'script': 'gateman'} if s < 0 else {})) for s, says in ((-1, ("The gate's open.\n\nThat isn't the same as welcome.", "Still here? You must be very bored, or very small.")), (1, ("What he said.",)))]
    print(' ', len(T), 'people:', ', '.join(f'{v} {k}' for k, v in sorted(n.items()))); return T, paths
def write():
    begin(); lift(); r1 = lambda p: [round(float(v), 1) for v in p]; T = []; mid = W.WIDE * .32
    sp = dict(gate=dict(at=[0, W.level(4) + 4, W.OUT + 420], facing=0))
    for k, b in ((1, 60), (2, 200), (3, 210), (4, 160)): sp[f'ring{k}'] = dict(at=r1(W.at(W.RING[k] + mid - 45 * (k == 1), b, W.level(k) + 4)), facing=(b + 180) % 360)
    for i, b in ((1, 70), (2, 0), (3, 110), (4, 200)): sp[f'column{i}'] = dict(at=r1(W.at(W.edge(i) - 50, b, W.level(i) + 4)), facing=b)
    sp['top'] = dict(at=r1(W.at(500, 180, W.level(5) + 4)), facing=180); sp['lift'] = dict(at=r1(W.at(W.edge(1) - 80, 172, W.level(1) + 4)), facing=172)
    for n, b in W.LIFTS.items(): i = 1 if n == 'lift_a' else 5; T.append(dict(id=n, prefab='scripted/ground', at=r1(W.at(W.LIFT_R, b, W.level(i) - .5)), facing=b, settings=dict(script='lift', model='own/lift', shape='own/lift', scale=1., remembered=False, values=dict(first=i, low=W.level(1) - .5, storey=W.UP, rests=2.5, pace=160))))
    T.append(dict(id='out', prefab='exits/box', at=[0, W.level(4), W.OUT + 590], facing=180, settings=dict(to='grin.city', size=[300, 260, 50])))
    f = os.path.join(KEEP, 'turning.json'); turning = json.load(open(f)) if os.path.exists(f) else []; T += turning
    for d in turning:          # before each door that opens, whoever comes out of it
        if d['id'].startswith('door_'): a = np.radians(d['facing']); sp[d['id'][5:]] = dict(at=r1(np.array(d['at']) + np.array([np.sin(a), 0, -np.cos(a)]) * 46 + [0, 3, 0]), facing=d['facing'], walks_in=d['id'] != 'door_shack')
    shutil.copy(os.path.join(SHOP, 'buildings', 'scripts', 'spin.luau'), os.path.join(WORLD, 'scripts'))
    people, paths = folk(); T += people + [dict(id=f'fire_sound_{a}', prefab='sounds/here', at=r1(W.at(1000, a, 0)), settings=dict(what='lava_large')) for a in (0, 90, 180, 270)] + [dict(id='hum', prefab='sounds/everywhere', at=[0, 0, 0], settings=dict(what='deep_hum')), dict(id='embers', prefab='air/embers', at=[0, W.level(1), 0], settings=dict(count=300))]
    import pets; pets.models(own); T += pets.things()
    json.dump(dict(like='death_mountain_trail', music='fire_temple', time_passes=False, sees=16000, haze='#35130a', spawns=sp, paths=paths, things=T), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1)
    json.dump(dict(format=1, name='The Hold', start=dict(place='winding', spawn='gate', link='child', time='11:00', hearts=4, has=['kokiri_sword', 'deku_shield', 'slingshot'])), open(os.path.join(WORLD, 'project.json'), 'w'), indent=1)
if PART == 'winding': build.PLACE = Place(write=write, make=shape)
elif PART in ('grin', 'column', 'takings', 'mile', 'shelf', 'snow'): sk = __import__(PART if PART in ('grin', 'column', 'takings') else 'climb'); build.PLACE = Place(write=sk.write, make=sk.shape)
else: import within; build.PLACE = Place(write=within.write, make=within.shape)
