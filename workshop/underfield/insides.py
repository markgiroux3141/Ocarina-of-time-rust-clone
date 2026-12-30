"""What's behind the doors of Underfield: a place for each, named NAME_inside, made by workshop/buildings and lived in by workshop/creatures."""
import hashlib, json, os, shutil, sys, time
import numpy as np
import land
from concurrent.futures import ProcessPoolExecutor
from where import KEEP, SHOP, WORLD, src
from buildings.site import Site
from buildings.sheet import make
from objects.designs.tables import counter
def rooms():
    from buildings.designs.hollow import hut_in, burrow_in, tree_in, shop_in
    m = lambda n: (lambda: make(n)); return dict(home=(tree_in, 'kokiri_forest'), stump=(m('stump_in'), 'kokiri_forest'), lamp=(shop_in, 'kokiri_shop'), smith=(lambda: hut_in(711, smith=True), 'kokiri_forest'), fisher=(m('boulder_in'), 'kokiri_forest'), baker=(m('toadstool_in'), 'kokiri_forest'), elder=(lambda: hut_in(717, ('#4a3a5c', '#c4b080'), 'dark'), 'kokiri_forest'), mole=(burrow_in, 'kokiri_forest'), mill=(m('windmill_in'), 'kokiri_forest'), treehut=(m('perch_in'), 'kokiri_forest'), farm=(m('cottage_in'), 'kakariko_village'), tower=(m('windmill_in'), 'kakariko_village'))
NAMES = ('home', 'stump', 'lamp', 'smith', 'fisher', 'baker', 'elder', 'mole', 'mill', 'treehut', 'farm', 'tower', 'manor', 'manor_awake')
# who is in: (who, where, facing, what they say)
PEOPLE = dict(
    fisher=[('orlo', (46, 1, 16), 300, 'Shut the door. You\'re letting the damp out.', 'Eleven years I\'ve had a line in that pond. Something down there unties the hook. Neatly.')])
# what stands in a room besides what it's built with: (what, where, turned)
FURNISH = dict(lamp=[(lambda: counter(True), (0, 0, -66), 0), ('weaponrack', (-168, 0, -52), 90), ('barrel_', (-164, 0, 104), 20), ('crate_', (-128, 0, 134), 12), ('sacks', (150, 0, 118), -130), ('basket', (160, 0, 66), -70), ('lowcase', (171, 0, -20), -90), ('scrollrack', (150, 0, -146), 0), ('urn', (-156, 0, -134), 30), ('hooks', (-187, 84, 60), 90)])
SHOP_ = dict(lamp=lambda: dict(id='grubb', prefab='people/bazaar_shopkeeper', at=[0, 0, -104], facing=180, settings=dict(welcome="Shut the door. The dark gets in.\nTouch it, you've bought it.", talks='grubb', sells=['deku_shield', 'deku_nuts_5', 'deku_stick', 'recovery_heart', dict(item='deku_seeds_30', price=20, when='has slingshot'), None, None, dict(item='heart_piece', price=90, left=1)])))
class Large(Site):
    """a place of many rooms: a lamp is reckoned on every STEP-th spot and only where it's in sight at all, or it would take a quarter of an hour"""
    STEP = 4 if os.environ.get('DRAFT') else 2
    def over(s, todo, G, step):
        lamps, s.lamps = s.lamps, []; sky, near, out = super().over(todo, G, step); s.lamps = lamps; q = s.STEP; r = np.random.default_rng(4); at, N, S = [], [], []
        for i in todo:
            _P, n, w, h, *P = G[i]; P = P[0] if P else _P; a = slice(min(q // 2, h // 2), None, q), slice(min(q // 2, w // 2), None, q); at.append((P + n * (1.5 if w > 8 else .6))[a].reshape(-1, 3)); N.append(n[a].reshape(-1, 3)); S.append(P[a].shape[:2])
        c = np.cumsum([len(x) for x in at])[:-1]; at, N = np.concatenate(at), np.concatenate(N); L = np.zeros((len(at), 3))
        for p, col, R, _t in lamps:
            d = p - at; l = np.linalg.norm(d, axis=1); nd = np.clip((d * N).sum(-1) / np.maximum(l, 1e-6) * .85 + .15, 0, 1); f = nd / (1 + (l / R) ** 2) * np.clip(1 - (l / (R * 3.4)) ** 2, 0, 1) * float(np.max(col)); m = np.nonzero((l < R * 3.4) & (f > .012))[0]
            if not len(m): continue
            see = np.zeros(len(m))
            for k in range(4): e = d[m] + r.normal(0, 3.5, 3); ll = np.linalg.norm(e, axis=1); e = e / ll[:, None]; see += (s.rays.solid.far(at[m], e, np.maximum(ll - 7, 1)) >= np.maximum(ll - 7, 1) - .01) / 4
            L[m] += (f[m] * see / float(np.max(col)))[:, None] * col
        lit = {i: land.up(x.reshape(*z, 3), G[i][0].shape[:2]) for i, x, z in zip(todo, np.split(L, c), S)}; return sky, near, {i: (out[i][0], lit[i]) for i in todo}
    def paint(s):
        """in shares, each by a helper that builds it all again and paints every n-th piece"""
        t = time.time(); s.see_through(); s.meshes = [c[0].mesh() for c in s.charts]; s.pics = {}
        with ProcessPoolExecutor(s.SHARES) as ex: [s.pics.update(q) for q in ex.map(share, [(s.of, i, s.SHARES) for i in range(s.SHARES)])]
        print(f'{s.name}: {len(s.pics)} charts, {sum(len(j[1]) for j in s.meshes)} triangles, {time.time() - t:.0f} s', flush=True)
    SHARES = 4
    def see_through(s):
        for c, *_ in s.charts:
            if not c.draw: c.k = {**c.k, 'clear': True}          # what's only bumped into throws no shadow
def share(a):
    n, i, of = a; s = filled(n); s.see_through()
    for j, (c, *_) in enumerate(s.charts):
        if j % of != i: c.draw = False
    Site.paint(s); return s.pics
def filled(n):
    """the manor with all that stands in it"""
    import manor
    from objects.roster import make as thing_
    awake = n == 'manor_awake'; s = Large('manor_awake' if awake else 'manor_inside', inside=True, sun=None, amb=(.15, .13, .11) if awake else (.085, .10, .115), weather=dict(green=0, damp=.3 if awake else .8, grime=.5 if awake else .9)); s.of = n; s.put(manor.house(awake), name='door', to='hollow.manor'); k = len(s.lamps); made = {}
    for o, at, turn in manor.furniture(awake): lit = awake or manor.lit(*at); q = made[o, lit] = made.get((o, lit)) or (thing_(o) if lit else manor.snuffed(thing_(o))); s.put(q, at, turn, 'things')
    s.put(manor.moving(awake), name='moves'); s.lamps[k:] = [(p, c, r, False) for p, c, r, _ in s.lamps[k:]]; return s
def sable(n):
    """the manor: twice, as it has been and as it is once the clock has struck"""
    import manor
    t = time.time(); awake = n == 'manor_awake'; s = filled(n)
    s.write(WORLD, 'links_house', music='kakariko_village' if awake else 'graveyard'); shutil.copy(os.path.join(WORLD, 'places', s.name, 'place.json'), os.path.join(KEEP, f'base_{s.name}.json')); return n, time.time() - t          # who's in it: quest.py
def job(n):
    if n.startswith('manor'): return sable(n)
    t = time.time(); f, music = rooms()[n]; s = Site(n + '_inside', inside=True, sun=None, weather=dict(green=0, damp=.25)); b = f(); s.put(b, name='door', to='hollow.' + n); T = []
    if n == 'home': s.spawns['bed'] = dict(at=[46, 2, -30], facing=250)          # where the game begins
    if n in PEOPLE:
        from creatures import creatures
        c = creatures(*[p[0] for p in PEOPLE[n]])
        for who, (x, y, z), facing, *says in PEOPLE[n]: c(T, who, (-x, y, z), facing=facing, values=dict(says=list(says)))
    if n in FURNISH:
        from objects.roster import make as thing_
        for i, (o, at, t) in enumerate(FURNISH[n]): s.put(o() if callable(o) else thing_(o), at, t, f"{'it' if callable(o) else o}{i}")
    if n in SHOP_: T.append(SHOP_[n]())
    s.write(WORLD, 'links_house', things=T, music=music); return n, time.time() - t
def key(): d = lambda p: b''.join(open(os.path.join(SHOP, p, f), 'rb').read() for f in sorted(os.listdir(os.path.join(SHOP, p))) if f.endswith('.py')); return hashlib.sha1(b''.join(d(p) for p in ('buildings', 'buildings/designs', 'objects')) + src('insides.py', 'land.py', 'lib.py')).hexdigest()
def sable_key(): return hashlib.sha1(src('manor.py', 'gifts.py')).hexdigest()
def shape():
    ONLY = os.environ.get('ONLY', '').split(); k = key(); mark = lambda n: os.path.join(WORLD, 'places', n if n == 'manor_awake' else n + '_inside', 'made'); todo = [n for n in NAMES if (not ONLY or n in ONLY) and (not os.path.exists(mark(n)) or open(mark(n)).read() != k + (sable_key() if n.startswith('manor') else ''))]; print(len(todo), 'insides to paint', flush=True)
    with ProcessPoolExecutor(4) as ex:
        for n, s in ex.map(job, todo): open(mark(n), 'w').write(k + (sable_key() if n.startswith('manor') else '')); print('  ', n, round(s), 's', flush=True)
def write():
    import gifts, quest
    gifts.write(); quest.write()
