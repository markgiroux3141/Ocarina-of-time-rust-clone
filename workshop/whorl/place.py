"""The Whorl: the first dungeon, blocked out. python workshop/make.py whorl, then scripts\\run\\world.bat whorl"""
import os
os.environ.setdefault('NUMBA_NUM_THREADS', '4')
from build import *
import build, time, subprocess, sys
from paint import *
from charts import Charts
import carve, props
from props import stand, compass, spots, column, floor_at, norm
PLACES = ('whorl',)
SMALL = 17500
_C = {}
def cut_up():
    if 'c' not in _C:
        f = os.path.join(KEEP, 'rock_' + hashlib.sha1(src('shape.py', 'carve.py') + repr(SMALL).encode()).hexdigest()[:14] + '.npz')
        if not os.path.exists(f): [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith('rock_')]; V, F = carve.thin(*carve.pieces(*carve.mesh(solid, LO, HI, 15.), 400), SMALL); np.savez(f, V=V, F=F)
        d = np.load(f); V, F = d['V'], d['F']; _C['c'] = V, F, Charts(V, F, DENS); _C['l'] = Light(V[F], None, **SKY)
    return _C['c']
def light(): cut_up(); return _C['l']
def some(a): i, n = a; swatches(KEEP); c = cut_up()[2]; L = light(); return [(j, inside(c.piece(j, L))) for j in range(i, len(c.parts), n)]
def shape():
    t0 = time.time(); V, F, c = cut_up(); print(len(V), 'points', len(F), 'triangles', len(c.parts), 'pieces on', c.sizes, round(time.time() - t0), 's', flush=True); f = os.path.join(KEEP, 'inside_' + hashlib.sha1(src('shape.py', 'paint.py', 'land.py', 'charts.py', 'carve.py', 'rays.py') + repr((SMALL, DENS)).encode()).hexdigest()[:14] + '.npz')
    if not os.path.exists(f):
        with ProcessPoolExecutor(4) as ex: swatches(KEEP, ex); n = 40; done = [None] * len(c.parts); [done.__setitem__(j, q) for r in ex.map(some, [(i, n) for i in range(n)]) for j, q in r]
        [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith('inside_')]; np.savez(f, *c.pictures(done)); print('painted', round(time.time() - t0), 's', flush=True)
    pages = list(np.load(f).values()); o = Level(os.path.join(WORLD, 'places', PART, 'model')); [o.mat(f'shell{i}', p, wrap='clamp') for i, p in enumerate(pages)]; m = V[F].mean(1); n = c.fn; t = turn(m + n * 9)[0]; k = np.where(n[:, 1] > .5, 'stone', 'wall_nograb').astype('U12'); k[(n[:, 1] > .5) & (t > 1.5) & (t < 4.7)] = 'dirt'; k[(n[:, 1] > .2) & (n[:, 1] <= .5) & (m[:, 1] < WATER + 40)] = 'stone'
    for i in range(len(pages)):
        for s in sorted(set(k)): q = (c.page == i) & (k == s); o.add('shell', V, F[q], c.uv[q], 1., f'shell{i}', s)
    props.build(o, light()); doorway(o, V[F]); s = spawn()['start']['at']; o.save(PART, s, scene='spot00', theme='kokiri'); print('solid points', len(o.points), 'triangles', sum(len(x) for q in o.objs.values() if q.get('render', True) for x in q['tris']), round(time.time() - t0), 's')
def gear_():
    """Underfield's gear.py, which has the ring of the round stone: both its ends are the same"""
    import importlib.util; p = os.path.join(os.path.dirname(HOME), 'underfield', 'gear.py'); s = importlib.util.spec_from_file_location('underfield_gear', p); m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m
def doorway(o, rock):
    """where one came in: the back of the ring behind the falls"""
    from buildings.site import Site
    from buildings.form import Build
    class Near:         # the rock round it, for its light only
        two = draw = False; solid = None; k = {}; skin = 'around'; size = (1, 1)
        def mesh(s): T = rock[(np.abs(rock.mean(1) - c) < 700).all(1)]; return T.reshape(-1, 3), np.arange(len(T) * 3).reshape(-1, 3), None
    c, d = way_in(); g = gear_(); b = Build(77); [o.add('bumps', V, F, solid=k) for V, F, k in g.round_way(b, c, d, rings=False)]; b.lamp(c + d * 130 + [0, 130, 0], (.62, .66, .52), 420, 1.3)
    S = Site(PART, inside=True, sun=None, amb=(.24, .25, .22), weather=dict(damp=.6, moss=.4)); S.add(b, np.eye(3), np.zeros(3), np.zeros(3), None, 'ring'); n = len(S.charts); S.charts.append((Near(), S.weather, None, 'around')); S.paint(); S.meshes, S.charts = S.meshes[:n], S.charts[:n]; S.pack(o, range(n))
R1 = lambda p: [round(float(x), 1) for x in p]
def spawn():
    """where one can start: the first is where one comes in, the others are for looking at a part of it by itself"""
    st = lambda t, u=0., way=1: dict(at=R1(stand(t, u, 4)), facing=round(compass(on(t) * way), 1)); up = lambda t, way=1: dict(at=R1(props.high(t) + [0, 4, 0]), facing=round(compass(on(t) * way), 1)); c_, d_ = way_in(); d = c_ - d_ * 52 + [0, 18, 0]; b = footing(at(5.18, -.45, 0)) + [0, 4, 0]
    return dict(start=dict(at=R1(d), facing=round(compass(-out(CRACK)), 1), walks_in=True), hall=dict(at=R1(stand(CRACK, .72, 4)), facing=round(compass(-out(CRACK)), 1)), second=st(3.52, .1), third=st(4.79), fourth=st(6.02, .05), nursery=st(7.40), heart=dict(at=R1(floor_at(out(8.95) * 300) + [0, 4, 0]), facing=round(compass(on(8.95)), 1)), balcony=dict(at=R1(props.high(WINDOW) + [0, 4, 0]), facing=round(compass(out(WINDOW)), 1)), gutter=up(3.50), brink=up(4.90), basin=dict(at=R1(b), facing=round(compass(on(5.18)), 1)), tunnel=dict(at=R1(out(DRAIN) * 150 + [0, LOW + 12, 0]), facing=round(compass(-out(DRAIN)), 1)), door=st(1.86, 0., -1), tenant=st(1.40, 0., -1))
def write():
    begin(); T = []; s = spots(); put = lambda i, fab, at_, facing=0, when=None, **k: T.append(dict(id=i, prefab=fab, at=R1(at_), facing=round(float(facing) % 360, 1), **({'when': when} if when else {}), **({'settings': k} if k else {})))
    fig = lambda n, script, **k: dict(model='own/' + n, script=script, scale=1., **k); beast = lambda n, script=None, **k: dict(model='own/' + n, script=script or n, scale=.01, **k); C3 = lambda p, *n: dict(zip(n, R1(p))); w = lambda **k: k
    subprocess.run([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), 'beasts.py'), WORLD], check=True)
    # ---- eyes, and the lids they hold shut
    peer = dict(one=w(shy=150, over=150), two=w(shy=120, over=130, peeks=4, rests=1.6), three=w(shy=95, needs='plug.on', late=4.6, **C3(at(5.05, .70, 0) * [1, 0, 1] + [0, 150, 0], 'fx', 'fy', 'fz')), heart=w(shy=60, needs='borer.beaten and has slingshot', late=.3, moves=70, **C3(out(5.0) * 130 + [0, 400, 0], 'fx', 'fy', 'fz')))
    for n in props.COLUMNS: put('eye_' + n, 'scripted/figure', *s['eye_' + n], **fig('eyestalk', 'eyestalk', radius=24, height=96, shadow=0, stands=False, values=peer[n]))
    lid = lambda n, script='lid', name=None, look=None, own_=None, **k: put(name or n, 'scripted/ground', *s[n], **fig(own_ or n, script, shape='own/' + (own_ or n), values=dict(down=round(sum(props.LIDS[n][1:3]) + 16), **k, **(C3(look, 'fx', 'fy', 'fz') if look is not None else {}))))
    e = props.SEPTA['tenant'][0]; lid('lid', tells=1, locks='eye_one.on,eye_two.on,eye_three.on', opens='on', turns=-260, look=stand(e + .42, .05, 190)); [put(f'mark_{n}{k}', 'scripted/figure', s['lid'][0], s['lid'][1], **fig('mark_' + w_, 'mark', radius=0, shadow=0, stands=False, values=dict(eye=f'eye_{n}.on', round=q, out=112, before=12, **({'open': 1} if w_ == 'open' else {})))) for n, q in (('one', -52), ('two', 0), ('three', 52)) for k, w_ in (('', 'open'), ('_shut', 'shut'))]
    put('door', 'spots/navi_calls', stand(e + .34, 0.), 0, 'not eye_one.on and not eye_two.on and not eye_three.on', says='Three eyes on the door, and all of them open!\n\nThere must be three more like them somewhere in here. If those shut, maybe these will too...', within=150, height=80); lid('hatch', opens='eye_heart.on', turns=240, look=out(WINDOW + 2.4) * 120 + [0, 370, 0])
    lid('second', opens='spit_a.on and spit_b.on', turns=220, look=stand(4.36, .1, 130)); lid('fourth', opens='lodger_a.beaten and lodger_b.beaten', turns=220, look=stand(6.98, .0, 110)); lid('mouth', opens='plug.on', after=4, turns=200); lid('bung', 'bung', opens='plug.on', after=.3)
    lid('fifth', 'shutter', 'arena', shuts='borer.on and not borer.beaten'); lid('lid', 'shutter', 'behind', own_='lid', shuts='tenant.on and not tenant.beaten')
    # ---- spitters, and what they spit
    def spitter(n, p, look, also=None, **k): put(n, 'scripted/enemy', p, compass(look - p), **beast('spitter', radius=20, height=52, shadow=26, steady=True, health=9, noticed_from=350, values=dict(gob='gob_' + n[-1], **k))); gob_('gob_' + n[-1], n, **({'also': also} if also else {}))
    def gob_(n, whose, **k): put(n, 'scripted/enemy', [0, -700, 0], 0, **fig('gob', 'gob', radius=0, height=26, shadow=.1, stands=False, values={'from': whose, **k}))
    spitter('spit_a', stand(4.36, .62), stand(3.6), also='spit_b'); spitter('spit_b', stand(4.24, -.42), stand(3.6), also='spit_a'); spitter('spit_c', stand(5.86, -.52), stand(5.1), sees=520)
    p = footing(props.high(4.55, .34) + [0, 20, 0]) + [0, 3, 0]; d = -on(4.55); spitter('spit_d', p, props.high(3.7), level=70, sees=460, ax=round(float(d[0]), 2), az=round(float(d[2]), 2))      # on the gutter, beyond the steps; it only minds who's up there with it
    # the shield (nothing else is any use against a spitter before the slingshot): there may be none on one's arm yet
    for n, w_, t in (('none', 'not has deku_shield', 'Stop! Those two spit, and a sword won\'t even scratch them.\n\nWhat they spit would bounce right off a shield. But you haven\'t got one! Didn\'t the shop under all the lamps have one hanging outside? Let\'s go back and see.'), ('bag', 'has deku_shield and not wears deku_shield', 'Those two spit! What they spit would bounce right off your shield...\n\nif it were on your arm. Put it on!'), ('worn', 'wears deku_shield and not spit_a.beaten and not spit_b.beaten', 'Those two spit! A sword won\'t scratch them.\n\nFace one, and hold your shield up. Let it have its own back!')): put('shield_' + n, 'spots/navi_calls', stand(3.60), 0, f'not second.on and {w_}', says=t, within=120, height=90)
    # ---- shells that somebody lives in
    lodger = lambda n, p, look, **k: put(n, 'scripted/enemy', p, compass(look - p), **beast('lodger', radius=24, height=40, shadow=30, health=3, noticed_from=280, drops=k.pop('drops', 'mix_hearts'), values=dict(wakes=88, **k)))
    lodger('lodger_hall', stand(3.24, -.30), stand(2.9), drops='recovery_heart'); lodger('lodger_a', stand(6.52, .42), stand(6.1)); lodger('lodger_b', stand(6.80, -.40), stand(6.3), **{'with': 'lodger_a.on'}); c = lambda d, r, a=0: out(d) * r + on(d) * a + [0, LOW + 10, 0]; lodger('lodger_c', c(DRAIN, 20, 74), out(DRAIN) * 200); lodger('lodger_d', c(MOUTH, 36, 70), out(DRAIN) * 200, **{'with': 'lodger_c.on'})
    # ---- the nursery
    for i, (t, u, r) in enumerate(props.EGGS): p = stand(t, u); m = stand(t, 0); d = norm(m - p); [put(f'young{i}{j}', 'scripted/enemy', p + d * 26 + on(t) * (j * 30 - 15) + [0, 6, 0], compass(d), **beast('hatchling', radius=11, height=20, shadow=12, health=1, noticed_from=170, drops='mix_hearts' if i % 3 == 0 else 'nothing', values=dict(hears=128, late=round(.3 * j, 1)))) for j in range(2 if i in (2, 5) else 1)]
    put('softly', 'spots/navi_calls', stand(7.42), 0, says='Eggs... and something is turning over inside them.\n\nTread softly here, and don\'t run!', within=60, height=60)
    # ---- the heart
    c = floor_at((0, 0, 0)); q = {f'p{i + 1}{x}': v for i, a in enumerate([*(out(a) * d for a, d in props.PILLARS), props.column('heart')[0]]) for x, v in zip('xz', R1(a[[0, 2]]))}; v = on(8.95) * -200; put('borer', 'scripted/enemy', c, compass(-on(8.95)), **beast('borer', radius=30, height=44, shadow=40, health=6, hurts=.5, steady=True, remembered=True, noticed_from=700, drops='recovery_heart', values=dict(wakes=265, **C3(out(3.7) * 165, 'wx', 'wy', 'wz'), cx=R1(v)[0], cz=R1(v)[2], **q)))
    put('sling_chest', 'chests/big', c, compass(out(CORE + .5)), holds='slingshot', appears_when='borer.beaten')
    # ---- the way above
    for i, (t, k) in enumerate(props.PLUGS): p = props.high(t, k); p[1] = props.SEAT + 62; put(f'hanger{i}', 'scripted/figure', [p[0], 330, p[2]], compass(-on(t)), **fig('hanger', 'hanger', radius=46, height=88, shadow=0, stands=False, values=dict(seat=R1(p)[1]))); put(f'stone{i}', 'scripted/ground', p, compass(-on(t)), **fig('stopper', 'stone', shape='own/stopper', values=dict(falls=f'hanger{i}.on')))
    t, r, y = props.STUB; b = props.ROCK; o_ = out(t); p = o_ * (r - 6) + [0, y + b * .93, 0]; c = out(props.COVER[0]) * props.COVER[1] + [0, LOW + props.COVER[2], 0]; e = footing(out(DRAIN) * -62 + on(DRAIN) * 78 + [0, LOW + 40, 0]) + [0, b * .8, 0]
    put('plug', 'scripted/figure', p, compass(o_), **fig('boulder', 'plug', radius=b + 4, height=2 * b, shadow=0, stands=False, values=dict(size=b, tip=round(r + b + 3, 1), bottom=LOW + b, water=WATER, drain=300, **C3(o_, 'ox', 'oy', 'oz'), **C3(at(5.06, .30, 0) * [1, 0, 1] + [0, 235, 0], 'fx', 'fy', 'fz'), **C3(c + [0, 70, 0], 'tx', 'ty', 'tz'), **C3(e, 'ex', 'ey', 'ez'))))
    put('cover', 'scripted/ground', c, compass(out(props.COVER[0])), **fig('cover', 'bung', shape='own/cover', values=dict(opens='plug.on', lean=props.COVER[3], down=260, bubbles=WATER)))
    put('leaks', 'spots/navi_calls', props.high(4.93), 0, 'not plug.on', says='Look down there! Air\'s coming up around that lid. It\'s cracked already...\n\nIf only something heavy fell on it!', within=95, height=60)
    put('sheet', 'water/sinking', [*at(5.31)[[0]], WATER, at(5.31)[2]], 0, sinks_when='plug.on', by=146)
    p, f = props.ladder_at(); put('ladder', 'scripted/ground', p, f, **fig('ladder', 'ladder', shape='own/ladder', values=dict(falls='knot.on'))); d = props.high(props.LADDER[0], 1.) - props.high(props.LADDER[0], 0.); d = d / np.linalg.norm(d); k = props.high(props.LADDER[0] + .05, .92); put('knot', 'scripted/figure', k + [0, 2, 0], compass(d), **fig('percher', 'knot', radius=22, height=40, shadow=0, stands=False, values=dict(px=round(float(d[0]) * 5, 1), pz=round(float(d[2]) * 5, 1))))
    put('above', 'spots/navi_calls', props.high(3.02), 0, says='Look, more eyes! One of them only looks at what\'s as high up as it is...\n\nAll three hold that great lid shut, I think.', within=90, height=60)
    for i, (p, what) in enumerate(((stand(3.05, .30), 'deku_seeds_5'), (props.high(3.26, .3), 'deku_seeds_5'), (props.high(4.62, .25), 'deku_seeds_5'), (stand(3.72, .5), 'recovery_heart'), (footing(at(5.42, -.35)), 'deku_seeds_5'), (out(DRAIN) * 60 + on(DRAIN) * -84 + [0, LOW + 6, 0], 'recovery_heart'), (stand(1.30, .72), 'deku_seeds_5'), (stand(1.22, -.74), 'recovery_heart'), (stand(.42, .70), 'deku_seeds_5'), (stand(.44, -.70), 'recovery_heart'), (floor_at(out(1.5) * 262), 'recovery_heart'))): put(f'puff{i}', 'scripted/figure', p, i * 50, **fig('puff', 'puff', radius=15, height=46, shadow=.16, values=dict(holds=what)))
    # ---- who lives here
    p, f = s['tenant']      # its eyes stand before it here, so that each moment they come after it
    for n, e, o in (('eye_l', -1, 'eye_r'), ('eye_r', 1, 'eye_l')): put(n, 'scripted/enemy', p, f, **fig('eyeshort', 'tenant_eye', radius=30, height=104, shadow=0, stands=False, steady=True, health=250, noticed_from=700, values=dict(side=e, other=o)))
    put('bulk', 'scripted/figure', p, f, script='tenant_body', radius=112, height=130, shadow=0, stands=False, values=dict(back=0)); put('rump', 'scripted/figure', p, f, script='tenant_body', radius=104, height=120, shadow=0, stands=False, values=dict(back=232)); put('lids', 'scripted/figure', p, f, **fig('tenant_lids', 'tenant_body', radius=0, shadow=0, stands=False, values=dict(lids=1))); put('shade', 'scripted/figure', p, f, **fig('shade', 'shade', radius=0, shadow=0, stands=False))
    put('tenant', 'scripted/enemy', p, f, **dict(beast('tenant_awake', 'tenant'), scale=.02), **dict(radius=126, height=150, shadow=0, steady=True, remembered=True, health=14, hurts=1, noticed_from=700, drops='nothing', values=dict(wakes=430, health=14, roof=470)))
    for i, a in enumerate((-9, 0, 9)): gob_(f'gob_t{i + 1}', 'tenant', spread=a, high=52, out=120, speed=300, hurts=.5)
    m = stand(.80, 0); put('heart_container', 'bosses/heart_container', m + on(.8) * 60, 0, 'tenant.beaten'); put('after', 'scripted/figure', m, 0, script='after', radius=0, shadow=0, stands=False, values=dict(far=900)); put('home', 'exits/blue_warp', m - on(.8) * 90, 0, 'tenant.beaten', leads_to='whorl.start')
    # ---- the rest
    c, d = way_in(); put('way_out', 'spots/to_read', c - d * 132 + [0, 46, 0], compass(d), says='The way back to the falls. In this copy of the Whorl it leads nowhere: workshop/underfield/dungeon.py joins the two.')
    p = out(PEEP) * (float(R(PEEP)) - 40); put('peep', 'spots/to_read', [p[0], floor_(PEEP) + 30, p[2]], compass(-out(PEEP)), says='Something very large is asleep down there.\n\nIt has been carrying the small shells on its back so long that it has grown over them.')
    glow = [g for g in GLOWS if g[2] >= 380 or -200 < g[0][1] < 0][:24]; [put(f'glow{i}', 'lights/lamp', p, color='#%02x%02x%02x' % tuple(int(min(1, c * 1.1) * 255) for c in col), reach=int(r), flickers=False) for i, (p, col, r) in enumerate(glow)]; c = at(HOLE, -.05); put('day', 'lights/lamp', c + [0, 200, 0], color='#ffeec0', reach=620, flickers=False)
    put('fall_sound', 'sounds/here', c + [0, 20, 0], what='dripping'); put('drip', 'sounds/here', at(5.3, 0, 40), what='dripping'); put('motes', 'air/fairies', c + [0, 60, 0])
    for i, (t, u) in enumerate(((4.0, .0), (4.14, .12), (4.28, .0))): put(f'rupee{i}', 'pickups/one', stand(t, u, 4), **{'is': 'green_rupee'})
    has = ['kokiri_sword', 'deku_shield'] + (['slingshot'] if os.environ.get('WHORL_ARMED') else [])
    json.dump(dict(like='kokiri_forest', music='deku_tree', time_passes=False, spawns=spawn(), things=T), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1); json.dump(dict(format=1, name='The Whorl', start=dict(place='whorl', link='child', time='11:00', hearts=3, has=has)), open(os.path.join(WORLD, 'project.json'), 'w'), indent=1)
build.PLACE = Place(write=write, start=(0, 0, 0), make=shape)
