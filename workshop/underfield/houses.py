"""Which house and which thing of the pool stands where in Underfield, and the few made only for it."""
from buildings.parts import *
from buildings.designs import hollow as H_, nature as N, yard as Y, graveyard as GY, forest as FO
from buildings.designs.forest import portal
from buildings.sheet import make as house
from objects.roster import make as thing
from shape import *
import copy
deg = lambda d: float(np.degrees(np.arctan2(d[0], d[-1])))
def scaled(b, k):
    """all of it k times as large, its pictures as fine as before"""
    for i, c in enumerate(b.charts):
        q = object.__new__(Chart); q.__dict__.update(c.__dict__); P, M, a = c.P, c.M, c.at; q.P = lambda u, v, P=P, M=M, a=a: (P(u, v) @ M.T + a) * k; q.M, q.at, q.size = np.eye(3), np.zeros(3), (c.size[0] * k, c.size[1] * k); b.charts[i] = q
    b.lamps = [(p * k, c, r * k, t) for p, c, r, t in b.lamps]; b.boxes = [(P * k, f) for P, f in b.boxes]
    for d in b.doorways:
        for n in ('at', 'front', 'exit'): d[n] = d[n] * k
        d['size'] = (d['size'][0] * k, d['size'][1] * k)
    return b
LIES = {'pumpkins', 'cabbages', 'haybale', 'haystack', 'rowboat', 'logseat', 'sacks', 'barrow', 'trough', 'buckets'}
def T(n):
    """a thing of the pool; some lie on the ground however it goes, the rest stand upright"""
    f = lambda: thing(n); f.lies = n in LIES; return f
def rooted(b, deep=6.):
    """a house whose walls end at 0 goes on down into the ground, so that it can stand a little over it, its floors clear of the grass"""
    for i, c in enumerate(b.charts):
        V = c.mesh()[0]
        if not len(V) or abs(V[:, 1].min()) > .8 or np.ptp(V[:, 1]) < 1.5: continue
        q = object.__new__(Chart); q.__dict__.update(c.__dict__); f = lambda u, v, P=c.P, M=c.M, a=c.at: (lambda W: W - np.where(W[..., 1:2] < .8, 1., 0.) * np.array([0, deep, 0]))(P(u, v) @ M.T + a); q.P, q.M, q.at = f, np.eye(3), np.zeros(3); b.charts[i] = q
    return b
def leaned(b, R):
    """all of it turned by R about its foot"""
    for i, c in enumerate(b.charts): b.charts[i] = c.moved(R, np.zeros(3))
    b.lamps = [(R @ p, c, r, t) for p, c, r, t in b.lamps]; b.boxes = [(P @ R.T, f) for P, f in b.boxes]; return b
def settled(b, x, z, t, lies=False, floor=None):
    """(b, how high it goes) so that nothing of its foot hangs over the ground. What lies is laid along the slope first"""
    from terrain import height
    from built import tris, yaw
    floor = floor or height; M = yaw(t); V = tris(b)[0].reshape(-1, 3); y0 = float(floor(x, z))
    if not len(V): return b, y0
    lo = V[:, 1].min(); V = V[np.lexsort((V[:, 1], *np.round(V[:, [0, 2]] / 5).T))]; _, i = np.unique(np.round(V[:, [0, 2]] / 5), axis=0, return_index=True); V = V[i]; V = V[V[:, 1] < max(lo, 0) + 4]
    ground_ = lambda V: (lambda W: np.asarray(floor(W[:, 0] + x, W[:, 2] + z), float))(V @ M.T)
    if lies:
        W = V @ M.T; h = ground_(V); a, c, _ = np.linalg.lstsq(np.stack([W[:, 0], W[:, 2], np.ones(len(W))], 1), h, rcond=None)[0]; g = np.hypot(a, c); k = min(1., .3 / g) if g > .001 else 1.; a, c = a * k, c * k
        n = np.array([-a, 1, -c]) / np.sqrt(1 + a * a + c * c); s_ = np.array([n[2], 0, -n[0]]); s2 = float(s_ @ s_); K = np.array([[0, -s_[2], s_[1]], [s_[2], 0, -s_[0]], [-s_[1], s_[0], 0]]); R = np.eye(3) + K + K @ K / (1 + n[1]); R = M.T @ R @ M; b = leaned(b, R); V = V @ R.T
    return b, max(y0 - 12, min(y0, float(np.percentile(ground_(V) - V[:, 1], 6)) - .4))
def lamphouse():
    """who lives here is afraid of the dark"""
    b = H_.hut(731, 116, 150, 186, (.07, -.10), (22, 44), dict(pal=('#2a2a1c', '#565838', '#828458', '#aaaa7c', '#d2cfa6'), bare=.12), 'oak', ('#1c1a0c', '#46461c', '#767434', '#a49f50', '#cfc684'), ((-62, 0), (58, 0), (180, 0)), '#d8a03c', 236., 'warm')
    for a in (-46, -24, 24, 46, 92, -96): q = np.radians(a); lantern(b, (np.sin(q) * 150, 118 + 4 * (a % 3), np.cos(q) * 150), 12, .8)
    # a shield hangs out over the path: it's the shop
    e = (66, 128, 126); b.beam((56, 134, 104), (74, 134, 196), 7, 8, pal='dark'); b.beam((57, 96, 112), (69, 131, 166), 5, 5, pal='dark'); M, o = b.M, b.at; b.frame((70, 0, 172), 78); [b.beam((s * 13, 131, 0), (s * 13, 112, 0), 1.5, skin='iron') for s in (-1, 1)]
    for s in (1, -1): b.disc((0, 90, s * 2.6), (0, 0, s), 23, ('planks', dict(pal='pale', wide=9.)), up=(0, 1, 0), sides=16, dens=1.4); b.disc((0, 90, s * 3.6), (0, 0, s), 15, ('cloth', dict(cols=('#8a2e24',), wide=40.)), up=(0, 1, 0), sides=16, dens=1.4); b.disc((0, 90, s * 6.5), (0, 0, s), 5, 'iron', up=(0, 1, 0), sides=10); b.tube([(0, 90, s * 2), (0, 90, s * 6.5)], [6.5, 5], 'iron', 10, up=(0, 1, 0))
    b.tube([(np.sin(q) * 23, 90 + np.cos(q) * 23, 0) for q in np.linspace(0, 2 * np.pi, 21)], 3.4, 'iron', 6, up=(0, 0, 1)); b.frame(o, 0, M); return b
def shed():
    """where the smith works: four posts, a roof of straw and a wall to lean things on"""
    b = Build(733); W, D = 112, 74; S = ('thatch', dict(pal=H_.STRAW, old=.6, row=40.))
    for x in (-W + 8, 0, W - 8): b.beam((x, 150, -D + 8), (x, -10, -D + 8), 11, 11, pal='dark', n=2); b.beam((x, 112, D - 8), (x, -10, D - 8), 11, 11, pal='dark', n=2); b.beam((x, 158, -D - 12), (x, 110, D + 14), 8, 9, pal='dark')
    for x in (-W + 8, 0, W - 8): [b.beam((x + s * 26, 112 - 5, D - 8), (x, 78, D - 8), 6, 6, (0, 0, 1), pal='dark') for s in (-1, 1) if abs(x + s * 26) < W]
    b.beam((-W - 6, 112, D - 8), (W + 6, 112, D - 8), 10, 10, pal='dark'); b.beam((-W - 6, 150, -D + 8), (W + 6, 150, -D + 8), 10, 10, pal='dark')
    b.roof((-W - 20, 178, -D - 18), (W + 20, 178, -D - 18), (-W - 20, 122, D + 26), (W + 20, 122, D + 26), S, 17, 6, -5, 'thatch', 'planks', nu=8, nv=4, solid='wood'); b.wall((-W + 4, -D + 4), (W - 4, -D + 4), 0, 146, ('planks', dict(pal='old', wide=15.))); b.wall((W - 4, -D - 1), (-W + 4, -D - 1), 0, 146, ('planks', dict(pal='old', wide=15.)))
    for i in range(27): b.card((-W - 14 + i * (2 * W + 28) / 26, 121, D + 24), 26, b.r.uniform(12, 24), b.r.uniform(-14, 14), ('fringe', dict(pal=H_.STRAW)), wear=0)
    lantern(b, (56, 108, D - 14), 8, .9); return b
def treehouse():
    """Link's: the old tree itself, from its roots to where its limbs go off, and up where the stair ends a swelling somebody hollowed out, with a door. Drawn about the foot of the tree, its deck 372 up; the door looks along +z"""
    b = Build(737); D = 372.; R = 112.; Y = np.array([720., 640, 566, 520, D + 100, D + 48, D, 340, 300, 230, 130, 60, 14, -30]); W = np.array([36., 54, 74, 102, 113, 114, 108, 92, 70, 66, 74, 88, 118, 168]); A = np.array([0., 3, 4, 3, 1.5, 1.5, 2, 4, 5, 6, 9, 18, 34, 44]); v_ = (Y[0] - Y) / (Y[0] - Y[-1])
    rr = lambda a, v: np.interp(v, v_, W) + np.interp(v, v_, A) * np.maximum(np.sin(5 * a + 2.2), -.45); lean = lambda y: np.clip((y - 520) / 200, 0, 1) ** 2; path = np.stack([26 * lean(Y) - 7 * np.sin(np.clip(Y, 0, 300) / 300 * np.pi), Y, 14 * lean(Y) + 6 * np.sin(np.clip(Y, 0, 300) / 300 * np.pi)], 1)
    g = .045; us = np.unique(np.concatenate([np.linspace(0, 1, 27), [.5 - g, .5 + g]])); us = us[(np.abs(us - .5) >= g - 1e-9)]; gap = (.5 - g - .001, .5 + g + .001, v_[4] - .001, v_[6] + .001); b.tube(path, rr, 'bark', 26, us=us, vs=v_, skip=(gap,), rough=lambda P: 5 * noise(P, (60, 240, 60), 3, 15) * (np.abs(P[..., 1] - D - 50) > 54), deep=1.1); k = v_[2:8]; b.tube(path[2:8], lambda a, v: 114 + 0 * a, 'bark', 14, us=np.unique(np.concatenate([np.linspace(0, 1, 13)[[0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 12]], [.5 - g, .5 + g]])), skip=((.5 - g - .001, .5 + g + .001, (k[2] - k[0]) / (k[-1] - k[0]) - .01, (k[4] - k[0]) / (k[-1] - k[0]) + .01),), draw=False, solid='wall_nograb')
    f = np.radians(tree_turn()); path_d = lambda t, d: float(along(np.array(TREE[0] + d * (np.cos(t) * np.cos(f) + np.sin(t) * np.sin(f))), np.array(TREE[1] + d * (np.sin(t) * np.cos(f) - np.cos(t) * np.sin(f))), WAYS))
    for i in range(8):      # roots that lie about, and end well before any path
        q = i * .79 + .35; L = b.r.uniform(190, 330); far = np.arange(100., 59 + L, 6); near = [d for d in far if path_d(q + .5 * np.sin((d - 58) / L * 3 + i), d) < 46]; L0 = L; L = min(L, near[0] - 58) if near else L; s = np.linspace(0, 1, 10); d = 58 + L * s; t = q + .5 * np.sin(s * L / L0 * 3 + i); b.tube(np.stack([np.cos(t) * d, 26 * (1 - s) + 9 * np.sin(s * 9) * (s < .95) - 6 + 30 * (1 - s) ** 2, np.sin(t) * d], 1), 30 * (1 - s) ** .8 + 3, 'bark', 9, up=(0, 1, 0))
    from makers import CROWN
    for i, ((cx, cy, cz), r) in enumerate(CROWN[1:]): e = np.array([cx, cy - r * .25, cz]); a0 = np.array([14., b.r.uniform(560, 640), 6]); m = (a0 + e) / 2 + [0, -26, 0]; b.tube([e, (e + m) / 2 + [0, 6, 0], m, (m + a0) / 2, a0], [10, 14, 19, 23, 27], 'bark', 7, up=(0, 1, .2))
    b.frame((0, D, 0)); portal(b, R, deep=36); b.doorway((0, 0, R + 6), open_=False, step=34, walks=False)
    # a skirt of shingles, where the rain runs down the trunk
    hat = lambda P: 4 * noise(P, (80, 60, 80), 2, 9); wob = lambda a, v: 1 + .035 * np.sin(3 * a + 2) * v; b.turned([(80, 184), (94, 174), (128, 146), (166, 121), (178, 109)], ('shingles', dict(pal='bark', row=21., wide=17., ragged=1.6, round_=.55, uneven=.3)), 24, rough=hat, wob=wob, solid='wood'); b.turned([(178, 109), (177, 101), (128, 119), (106, 124)], ('planks', dict(pal='dark', along='u', wide=9.)), 24, rough=hat, wob=wob, solid='wall_nograb')
    for a in np.arange(12) * 30 + 15: q = np.radians(a); b.beam((np.sin(q) * 104, 74, np.cos(q) * 104), (np.sin(q) * 156, 110, np.cos(q) * 156), 7, 8, pal='dark')
    for a, y, r in ((-62, 58, 17), (66, 62, 19), (142, 56, 17), (-140, 66, 15)): q = np.radians(a); round_window(b, (np.sin(q) * 121, y, np.cos(q) * 121), a, r)
    q = np.radians(104); p = lambda d, y: (np.sin(q) * d, y, np.cos(q) * d); b.tube([p(100, 64), p(138, 70), p(152, 84), p(152, 168), p(152, 214)], [9] * 5, 'iron', 8, up=(0, 1, 0)); b.lathe([(2, 234), (17, 221)], 'iron', 8, (p(152, 0)[0], p(152, 0)[2])); lantern(b, (44, 96, R + 24), 8, .85)
    for i in range(3): x = -46 - 15 * i; b.tube([(x, 98 - i * 2, R + 6 - i * 9), (x, 74 + 5 * i, R + 6 - i * 9)], .9, 'rope', 4); b.turned([(1, 76 + 5 * i), (5, 73 + 5 * i), (6.5, 64 + 5 * i), (8, 60 + 5 * i), (1, 61 + 5 * i)], 'iron', 8, (x, R + 6 - i * 9), pal=('#2a1a08', '#5e4014', '#9c7428', '#d0a848', '#f4dc90'), rust=0.)          # bells, small to large
    for a in np.arange(20) * 18.: b.card((np.sin(np.radians(a)) * 177, 109, np.cos(np.radians(a)) * 177), 42, b.r.uniform(16, 42), a, 'vines') if 34 < a < 326 else None
    pot(b, np.sin(-.62) * 142, np.cos(-.62) * 142, 0, .9); pot(b, np.sin(-.80) * 146, np.cos(-.80) * 146, 0, .65); return b.frame()
TREE_A = 205.           # which way round the tree its door is: 0 is east, 90 south. The stair comes up at 156
def tree_turn(): return deg((np.cos(np.radians(TREE_A)), np.sin(np.radians(TREE_A))))
SPOTS = {}
def by(n, a, d):
    """beside a house: a degrees round from its front, d from its middle"""
    if n == 'stump': x, z, f = hx, hz, np.arctan2(-hx, -hz)
    elif n == 'shed': x, z, f = *SHED, SHED_A
    else: x, z, _ = HOUSES[n]; f = facing(n)
    q = f + np.radians(a); return x + np.sin(q) * d, z + np.cos(q) * d, float(np.degrees(f))
SHED_A = np.arctan2(SQUARE[0] - SHED[0], SQUARE[1] - SHED[1]) - .2
def small():
    """(what, x, z, turned, how much room it takes), down in the hollows"""
    if 'v' in SPOTS: return SPOTS['v']
    o = []; put = lambda f, p, t=0., r=40.: o.append((f, float(p[0]), float(p[1]), float((p[2] if len(p) > 2 else 0) + t), r))
    sx, sz = SQUARE; put(Y.well, (sx - 140, sz + 102), 20, 70); put(T('noticeboard'), (sx + 118, sz - 92), -50, 46); put(T('logseat'), (sx - 140, sz - 10), 80); put(T('logseat'), (sx - 100, sz - 92), 40)
    put(lambda: Y.stall(('#a8382a', '#e2cfa0'), 'fruit'), (452, 384), 6, 92); put(T('oven'), (162, 486), 62, 60); put(T('sacks'), by('baker', 86, 238), 10, 34); put(T('streetlantern'), by('baker', -30, 262), 0, 24)
    put(T('forge'), by('shed', 180, 26), 0, 0); o[-1] = (o[-1][0], *by('shed', -122, 58)[:2], o[-1][3], 0); put(T('anvil'), by('shed', -20, 26), 12, 0); put(T('grindstone'), by('shed', 74, 66), 80, 0); put(T('buckets'), by('shed', 128, 84), 0, 0); put(T('choppingblock'), by('smith', 80, 226), 30, 50); put(T('barrow'), by('shed', 60, 178), 130, 36)
    put(T('beehives'), by('elder', 66, 236), 30, 50); put(T('cabbages'), by('elder', -72, 240), 0, 56); put(T('logseat'), by('elder', -34, 214), 70, 36)
    put(T('dryingrack'), (-870, -28), 6, 52); put(T('buckets'), by('fisher', 34, 258), 10, 24); put(T('harbour'), (-1800, 470), 60, 50); put(T('rowboat'), (-1968, 548), 128, 66); put(T('dryingrack'), (-1700, 420), 75, 52)
    put(T('barrow'), (862, 356), 60, 36); put(T('pumpkins'), (800, 1010), -30, 48); put(T('logseat'), by('stump', -42, 246), 60, 36); put(T('streetlantern'), by('lamp', 34, 226), 0, 22); put(T('streetlantern'), by('lamp', -36, 232), 0, 22)
    put(T('washing'), (-205, 122), 48, 62); put(T('washing'), (-300, 205), 34, 62); put(T('buckets'), (-262, 40), 0, 22); put(T('swing'), (792, -66), 90, 60)
    put(T('trough'), (1790, 640), 30, 40); put(T('barrow'), (2100, 330), 200, 36); SPOTS['v'] = o; return o
def fields():
    """the same at the farm and the windmill, in the howe"""
    o = []; put = lambda f, x, z, t=0., r=40.: o.append((f, float(x), float(z), float(t), r)); (fx, fz), (tx, tz) = FARM, TOWER
    put(T('haystack'), fx - 250, fz - 60, 10, 60); put(T('haystack'), fx - 330, fz + 40, 80, 60); put(T('scarecrow'), fx + 250, fz - 150, 200, 30); [put(T('pumpkins'), fx + 190 + 84 * i, fz - 210 + 70 * j, 30 * i + 50 * j, 40) for i in range(3) for j in range(2) if (i, j) != (1, 1)]; put(T('coop'), fx + 236, fz + 40, -60, 56); put(T('trough'), fx - 214, fz + 116, 0, 40); put(T('barrow'), fx + 180, fz + 150, 130, 36)
    put(T('haybale'), tx - 190, tz + 70, 20, 34); put(T('haybale'), tx - 230, tz + 20, 75, 34); put(T('sacks'), tx + 116, tz - 104, 0, 34); return o
def roadside():
    """and at the crossing, up on the plain"""
    return [(lambda: thing('milestone'), CROSS[0] - 90, CROSS[1] + 96, 160., 20), (lambda: Y.signpost(((60, 1), (-150, 1), (170, -1))), CROSS[0] + 110, CROSS[1] - 90, 0., 24)]
def round_ring():
    """the standing stones"""
    g = np.random.default_rng(5); o = []
    for i in range(9):
        q = i / 9 * 2 * np.pi; x, z = RING[0] + 260 * np.cos(q), RING[1] + 260 * np.sin(q); h = g.uniform(170, 235); o.append((i, x, z, float(np.degrees(np.arctan2(RING[0] - x, RING[1] - z))) + g.normal(0, 6), h))
    return o
def yard_of_manor():
    """[(build, x, z, turned)] round it: a wall of iron, graves, trees nobody mourned. Along: how far round from its front"""
    f = float(np.degrees(np.arctan2(*MFRONT))); P = lambda a, r: (MANOR[0] + np.sin(np.radians(f + a)) * r, MANOR[1] + np.cos(np.radians(f + a)) * r); o = [(lambda: scaled(GY.irongate(130), 1.12), *P(0, 398), f, 0)]; put = lambda b, a, r, t=0., room=40: o.append((b, *P(a, r), f + t, room))
    for s in (-1, 1): put(lambda s=s: GY.dead(8 + s, 1.25, 'grey') if 0 else N.dead(8 + s, 1.25), s * 64, 372, 0, 50); put(lambda s=s: N.dead(14 + s, 1.05), s * 118, 360, 90, 50); put(lambda s=s: GY.angel(3 + s), s * 27, 300, -s * 20, 36)
    for i, (a, r, t) in enumerate(((-66, 296, 60), (-84, 330, 70), (-100, 280, 90), (66, 318, -60), (152, 330, 170), (176, 350, 180))): put(lambda i=i: GY.graves(21 + i, 3), a, r, t, 60)
    put(lambda: GY.digger() if 0 else GY.coffins(7), 88, 330, -80, 70)
    F = np.array(MFRONT); q = MANOR + F * 330 + np.array([F[1], -F[0]]) * 130 + F * 46 + np.array([F[1], -F[0]]) * 40; o.append((gravelight, *q, f + 90, 30)); return o
def gravelight():
    """an iron stake with a lantern on it, stuck in beside whoever digs"""
    b = Build(743); b.tube([(0, -12, 0), (1, 40, 0), (0, 72, 0), (4, 82, 0), (13, 85, 0), (20, 79, 0)], [1.7, 1.6, 1.5, 1.4, 1.3, 1.2], 'iron', 6, up=(0, 0, 1), caps=(1, 1), cap='iron'); lantern(b, (20, 79, 0), 5, .95, '#ffc27a', reach=170, power=1.7); return b
def fence_round():
    """points for the railing: all round the top but for the gate"""
    f = np.arctan2(*MFRONT); q = f + np.radians(np.linspace(13.5, 346.5, 38)); return np.stack([MANOR[0] + np.sin(q) * 408, MANOR[1] + np.cos(q) * 408], 1)
AVOID = lambda: [(x, z, r) for _, x, z, _, r in [*small(), *fields()] if r] + [(*FARM, 215.), (*TOWER, 180.)]
AVOID_UP = lambda: [(x, z, r) for _, x, z, _, r in roadside() if r]
def all_():
    from terrain import height, top
    o = []; put = lambda g, b, x, z, t, n, y=None, **k: o.append((g, b, (x, (float(height(x, z, 150.)) if y is None else y), z), t, n, k)); sill = lambda x, z, a, r: float(np.median([height(x + np.sin(a) * q, z + np.cos(a) * q, 150.) for q in (r + 10, r + 30, r + 50, r + 75)]) + 3.5)
    for n, b in dict(lamp=lamphouse, smith=H_.smithy, fisher=lambda: house('boulder'), baker=lambda: house('toadstool'), elder=H_.crooked, mole=H_.burrow).items(): x, z, r = HOUSES[n]; a = facing(n); put(None, rooted(b()), x, z, np.degrees(a), n, sill(x, z, a, r * .75))
    a = np.arctan2(-hx, -hz); put(None, rooted(house('stump')), hx, hz, np.degrees(a), 'stump', sill(hx, hz, a, 110)); put(None, treehouse(), *TREE, tree_turn(), 'home', 24.); x, z, r = MILL; put(None, H_.watermill(), x, z, 0., 'mill', sill(x - 14, z, 0., 110)); put(None, shed(), *SHED, np.degrees(SHED_A), 'shed')
    x, z = PERCH; put('falls', house('perch'), x, z, -96., 'treehut', float(height(x - 60, z)))
    from built import where_
    for i, (f, x, z, t, r) in enumerate(small()): b, y = settled(f(), x, z, t, getattr(f, 'lies', False)); put(where_((x, y, z)), b, x, z, t, f'yard{i}', y)
    for i, (f, x, z, t, r) in enumerate(fields()): b, y = settled(f(), x, z, t, getattr(f, 'lies', False)); put('howe', b, x, z, t, f'field{i}', y)
    for i, (f, x, z, t, r) in enumerate(roadside()): b, y = settled(f(), x, z, t, floor=top); put('plain', b, x, z, t, f'road{i}', y)
    put('howe', house('cottage'), *FARM, deg((90, -190)), 'farm', float(height(*FARM))); put('howe', house('windmill'), *TOWER, deg((-60, -170)), 'tower', float(height(*TOWER)))
    for i, x, z, t, h in round_ring():
        if i != 3: put('plain', N.stones(i + 2, h, 'grey'), x, z, t, f'ring{i}', float(top(x, z)))
    m = MANOR - MFRONT * 50; side = np.array([MFRONT[1], -MFRONT[0]]); foot = [m + np.array(MFRONT) * q + side * s for q in (120, 160, 210, 255, 297) for s in np.linspace(-125, 125, 9)]      # as low as the lowest ground under its porch and stair: its black foot is deep enough for the rest
    put('manor', scaled(house('mansion'), 1.25), *m, deg(MFRONT), 'manor', min(float(height(*q)) for q in foot) - 1.5)
    for i, (f, x, z, t, r) in enumerate(yard_of_manor()): b, y = settled(f(), x, z, t); put('manor', b, x, z, t, f'grave{i}', y)
    from built import where_
    o = [(g or where_(at), b, at, t, n, k) for g, b, at, t, n, k in o]; b = Build(741); P = fence_round(); F = [vec(x, float(height(x, z)), z) for x, z in P]; [b.frame() or iron(b, p, q) for p, q in zip(F, F[1:])]; o.append(('manor', b, (0, 0, 0), 0., 'railing', {})); return o
def iron(b, p, q, h=62.):
    """a length of railing from p to q, however the ground goes"""
    d = q - p; L = np.linalg.norm(d); u = d / L; b.beam(p + [0, h + 10, 0], p - [0, 10, 0], 6, 6, (0, 0, 1), skin='iron'); b.turned([(1, h + 22), (4, h + 15), (1.5, h + 9)], 'iron', 7, (p[0], p[2])) if 0 else b.beam(p + [0, h + 20, 0], p + [0, h + 10, 0], 3, 3, (0, 0, 1), skin='iron')
    for y in (h - 6, 12): b.beam(p + [0, y, 0], q + [0, y, 0], 2.6, 3.4, skin='iron')
    n = int(L / 13); [b.beam(p + d * k / n + [0, h + 6, 0], p + d * k / n + [0, 4, 0], 2.2, 2.2, (u[0], 0, u[2]), skin='iron', ends=(1, 0), taper=1.) for k in range(1, n)]; a, c = p - [0, 8, 0], q - [0, 8, 0]; [b.flat(X + [0, h + 8, 0], Z - X, (0, -h - 16, 0), 'iron', draw=False, solid='wall_nograb') for X, Z in ((a, c), (c, a))]
