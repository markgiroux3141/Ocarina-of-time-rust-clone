"""What stands in Underfield and grows there, and where."""
from makers import *
import hashlib, paint, gear, houses
from paint import glow_at, GLOWS
X_, Y_, Z_ = np.eye(3)
def flat_(ms): return [(V, F) for V, N, F, *_ in ms]
def basis(d): d = np.array([d[0], 0, d[2]], float); d /= np.linalg.norm(d); return d, np.array([-d[2], 0, d[0]])          # on, and to the right of that
def put_at(ms, c, d):
    """a thing made looking along +z, at c, looking along d"""
    return yaw(ms, np.arctan2(d[0], d[2]), c)
def plank_box(c, d, w, l, h, mat='old', y=0.): return put_at(box_(-w / 2, y - h, -l / 2, w / 2, y, l / 2, mat, (64, 40)), c, d)
# ---------------------------------------------------------------- the Coil's own
def gap(a, b, n):
    """n places evenly over the gap between two ledges that go on one after the other, on the wall: (hollow, way round, height)"""
    return [a + (b - a) * (i + 1) / (n + 1) for i in range(n)]
FUNGI = [('falls', 117., 752)]
WHEEL, DRUM = np.array([88., 88., -2650.]), np.array([166., 88., -2650.])          # the hoist under the falls: its wheel, that only the whole of them reaches, and the drum on the same axle
def lift_():
    """the walkway that hangs from the ledge behind the falls until that wheel hauls it up: its hinge, the way it goes, to its right, how long it is, the crane's foot, and where the rope runs over the crane: above the walkway's edge, and out over the drop"""
    if 'lift' in _S: return _S['lift']
    p, q = np.array([447., 0, -2785.]), np.array([636., 0, -2640.]); d, t = basis(q - p); p[1] = max(float(height(*(p + t * e - d * 24)[[0, 2]], 830)) for e in (-30, 0, 30)) + 2.5; foot = p - t * 62 - d * 26; foot[1] = float(height(foot[0], foot[2], 830)); top_ = foot + [0, 158, 0]; end = p + t * 72 + d * 34; end[1] = top_[1]
    _S['lift'] = dict(p=p, d=d, t=t, long=float(np.hypot(*(q - p)[[0, 2]])) - 26, foot=foot, over=top_ + (end - top_) * .80 - [0, 9, 0], out=end - (end - top_) * .03 - [0, 9, 0], end=end); return _S['lift']
TIMBER = [('deep', p, y, 98) for p, y in ((147.2, 988), (158.1, 1036), (169.1, 1084))] + [('deep', p, y, 84) for p, y in ((253.8, 1410), (263.2, 1412))]
Q0 = np.array([2210., 0, 250.])
PILLARS = [(*(Q0 + at(p, r))[[0, 2]], y, 50) for p, r, y in ((98, 520, 218), (117, 400, 260), (138, 408, 304))]
def shelf(name, n, p, y, w, d, seed):
    """a bracket fungus out of a hollow's wall: gives the edges one stands between"""
    R0 = float(face(n, p, y - 8)[0]); return gear.shelf(name, mid(n) + at(p, R0, y), -at(p, 1.), w, d, seed)
def skirt(A, B, deep=26):
    """the edge of something to stand on, so that Link can catch hold of it"""
    k = len(B); V = np.concatenate([B, B - [0, deep, 0]]); F = np.array([t for i in range(k - 1) for t in ((i, i + 1, k + i + 1), (i, k + i + 1, k + i))]); m = A.mean(0); c = V[F]; n = np.cross(c[:, 1] - c[:, 0], c[:, 2] - c[:, 0]); F[np.einsum('ij,ij->i', n, c.mean(1) - m) < 0] = F[np.einsum('ij,ij->i', n, c.mean(1) - m) < 0][:, ::-1]; return V, F
def timber(n, p, y, w):
    """where a stand on the wall is: (middle, inward, along)"""
    d = at(p, 1.); f = float(face(n, [p - 3, p, p + 3], [y - 20] * 3).min()); return mid(n) + d * (f - 42) + [0, y, 0], -d, np.array([d[2], 0, -d[0]])
LIP = [0]
def edge(add, name, end=None):
    """old planks over the end of a ledge, level and sharp, where one jumps off or catches hold"""
    if end is None: c, d = name; w, W_ = 0., 44.         # or anywhere: (the edge there, the way out)
    else: L = {**WAY, **TWIST}[name]; a, b = (L[-1], L[-2]) if end else (L[0], L[1]); d = np.array([a[0] - b[0], 0, a[1] - b[1]]); w = a[3]; W_ = min(44., w - 8); c = np.array([a[0], a[2], a[1]])
    d = d / np.linalg.norm(d); t = np.array([-d[2], 0, d[0]]); q = lambda r, e: c + d * (w + r) + t * e
    H = [float(height(*q(r, e)[[0, 2]], c[1] + 70)) for r in (-60, -40, -20) for e in (-W_ * .7, 0, W_ * .7)]; c = c + [0, np.clip(np.max(H), np.median(H), np.median(H) + 7) + 2.5 - c[1], 0]; r = np.array([-66., 12.]); A, B = np.array([q(x, -W_) for x in r]), np.array([q(x, W_) for x in r]); add(*deck_solid(A, B), 'planks'); add(*skirt(np.array([q(-60, -W_), q(-60, W_)]), np.array([q(12, -W_), q(12, W_)]), 60), 'wall'); LIP[0] += 1; gear.lip(f'lip{LIP[0]}', c, d, t, W_)
def landing(add, hang):
    """old planks out over the edge, from which a rope ladder hangs free of the rock"""
    c, d, back = hang['at'], hang['out'], hang['back']; t = np.array([-d[2], 0, d[0]]); q = lambda r, e: c - d * r + t * e + [0, 1.5, 0]; A, B = np.array([q(0, -42), q(back, -42)]), np.array([q(0, 42), q(back, 42)]); add(*deck_solid(A, B), 'planks'); LIP[0] += 1; gear.jut(f'jut{LIP[0]}', c + [0, 1.5, 0], d, t, back)
def hangs():
    """the rope ladders: where each hangs from, which way it looks, how long it is"""
    if 'h' in _S: return _S['h']
    n, p = 'deep', 204.; f = front(n, p, 1130, 1400) - 11; d = at(p, 1.); c = mid(n) + d * f + [0, 1400, 0]; lo = float(height(c[0] - d[0] * 14, c[2] - d[2] * 14, 1200)); a = dict(at=c, out=-d, back=float(lobe_r(n, p) + 140 - f) + 40, long=1400 - lo)
    # from the ridge down to the village: against the green's wall
    x = 176.; z = max(-float(_G_face(x + e, y)) for y in np.linspace(60, 850, 60) for e in (-30, 0, 30)) + 11; c = np.array([x, 861., z]); lo = float(height(x, z + 14, 700)); b = dict(at=c, out=np.array([0, 0, 1.]), back=float(z + 1440) + 20, long=861 - lo); _S['h'] = dict(ladder=a, homeward=b); return _S['h']
def _G_face(x, y): ground(); from terrain import _G; return _G['rays'].far(np.array([[x, y, -600.]]), [0, 0, -1.], 2000.)[0] + 600
IVY = ('quarry', 523., 533., 350., 640.)
paint.IVY.append(('quarry', 163., 173., 350., 640.))
def ivy(add):
    """the wall leans and Link only climbs what stands upright: ivy as thick as that takes, with a top to step off on"""
    n, a, b, lo, hi = IVY; q = np.linspace(a, b, 7); M = mid(n); f = min(front(n, p, lo, hi) for p in q) - 10; A, B = [M + at(q, f + 0 * q, h + 0 * q) for h in (lo - 16, hi + 1)]; C = M + at(q, lobe_r(n, q) + BATTER * hi - 48, hi + 1 + 0 * q); D = C - [0, 300, 0]; o = []; s = np.linspace(0, (b - a) / 57.3 * f, 7)
    def sheet(X, Y, m, look, per=64., tint=1.):
        h = np.linalg.norm(X - Y, axis=1); k = len(X); V = np.concatenate([X, Y]); U = np.concatenate([np.stack([s[:k] / per, h / per], 1), np.stack([s[:k] / per, 0 * h], 1)]); F = np.array([t for i in range(k - 1) for t in ((i, i + 1, k + i + 1), (i, k + i + 1, k + i))]); return fix([(V, np.tile(look, (2 * k, 1)) if np.ndim(look) == 1 else np.concatenate([look, look]), F, U[F], m, tint)])
    o += sheet(A, B, 'crown', -at(q, 1.), 70., .8) + sheet(B, B * .72 + C * .28, 'crown', np.array([0, 1., 0]), 70.); [o.extend(sheet(np.array([A[i], D[i]]), np.array([B[i], C[i]]), 'crown', at(q[i] + (90 if i else -90), 1.), 70., .8)) for i in (0, -1)]
    F = np.array([t for i in range(6) for t in ((i, 7 + i + 1, i + 1), (i, 7 + i, 7 + i + 1))]); up_ = lambda X, Y, w: (lambda V: (V, F if np.einsum('ij,ij->', np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]]), np.tile(w, (12, 1))) > 0 else F[:, ::-1]))(np.concatenate([X, Y])); add(*up_(A, B, -at((a + b) / 2, 1.)), 'vines'); add(*up_(B, C, np.array([0, 1., 0])), 'tall_grass'); return o
# ---------------------------------------------------------------- what moves stands or hangs here
def spots_():
    """where the things of movers.py are"""
    if 'm' in _S: return _S['m']
    a = stand('ramp', 1.); b = stand('stop', 0.); d, t = basis(b - a); hinge = a + d * 62; hinge[1] = a[1] + 2; far_ = b - d * 40; h = hangs(); o = dict(draw=(hinge, d, float(np.hypot(*(far_ - hinge)[[0, 2]])), float(b[1] - a[1])), draw_post=a + t * 58 + d * 20)
    s = on('sill', .5); inn = basis(mid('quarry') - s)[0]; s[1] = float(height(s[0], s[2], 960)); r = 62.; q = CAVES['through']; m = np.array([q[0][0] * .5 + q[1][0] * .5, 640., q[0][1] * .5 + q[1][1] * .5]); m[1] = float(height(m[0], m[2], 700)); e = basis(np.array([q[0][0] - q[1][0], 0, q[0][1] - q[1][1]]))[0]; out_ = np.array([q[0][0], 640, q[0][1]]) + e * 40; edge_ = on('brow', .97) + inn * 105; bot = edge_ + inn * 150; bot[1] = float(height(bot[0], bot[2])) + r - 8
    o.update(boulder=s + inn * 14 + [0, r - 4, 0], wedge=s + inn * 72, rubble=m, rubble_way=e, roll=[out_ + [0, r, 0], edge_ + [0, r, 0], bot], r=r)
    a = stand('jut', 1.); b = mid('green') + at(250.5, 1262.); b[1] = stand('perch', .1)[1]; d, t = basis(b - a); a = a + d * 18; o.update(span=(a + [0, 2, 0], b + [0, 1, 0]), span_post=a - d * 34 - t * 52, mast=stand('ridge', .62, -46)); _S['m'] = o; return o
_S = {}
def standing():
    """what's bumped into for good, as (points, corners, surface); what it looks like goes to gear.GEAR on the way. The houses bring their own (built.py)"""
    if 's' in _S: return _S['s']
    S = []; add = lambda V, F, s='wall_nograb': S.append((np.asarray(V, float), np.asarray(F), s)); g = gear.gear
    def blk(ms, s='wall_nograb'): [add(V, F, s) for V, F in flat_(ms)]
    def round_(V, F, y): top_ = V[F][:, :, 1].min(1) > y - 1; add(V, F[top_], 'stone'); add(V, F[~top_], 'wall')
    for i, (a, b) in enumerate(BRIDGES): _, (A, B), P = bridge(a, b); gear.footway(f'bridge{i}', P, 66); add(*deck_solid(A, B), 'planks'); [add(*wall_of(P(e), 40)) for e in (-34, 34)]
    tree(add); w = spots_()
    for i, (n, p, y) in enumerate(FUNGI): A, B = shelf(f'step_up{i}', n, p, y, 112, 122, i + 1); add(*deck_solid(A[1:-1], B[1:-1]), 'wood'); add(*skirt(A, B, 50), 'wall')
    for i, q in enumerate((('falls', 60, 420, 120, 70), ('falls', 68, 520, 90, 60), ('falls', 300, 470, 130, 80), ('falls', 292, 380, 100, 60), ('falls', 235, 300, 110, 70), ('green', 330, 300, 100, 60), ('green', 322, 390, 90, 56), ('green', 150, 260, 120, 70), ('deep', 60, 260, 110, 66), ('green', 214, 620, 100, 60), ('falls', 96, 1100, 120, 70), ('falls', 250, 1180, 110, 64))): shelf(f'shelf{i}', *q, i + 9)
    for i, (n, p, y, w_h) in enumerate(TIMBER): c, d, t = timber(n, p, y, w_h); gear.stand(f'stand{i}', c, d, t, w_h); blk(put_at(box_(-w_h / 2, -56, -70, w_h / 2, 0, 60, 'old'), c, d), 'wood')
    for e in EDGES: edge(add, *e)
    l = lift_(); edge(add, (l['p'] - l['d'] * 12 - [0, 2.5, 0], l['d'])); gear.lift_crane(l, DRUM); blk(put_at(box_(-12, -10, -12, 12, 158, 12, 'old'), l['foot'], l['d']), 'wall_nograb'); gear.fall_hoist(WHEEL, DRUM, lambda x, z: float(height(x, z, 60)))
    for x0, x1, h, k in ((WHEEL[0] - 20, WHEEL[0] + 20, 80, 62), (WHEEL[0] - 44, WHEEL[0] - 36, 92, 30), (WHEEL[0] + 31, WHEEL[0] + 45, 102, 16), (DRUM[0] + 31, DRUM[0] + 45, 102, 16)): blk(box_(x0, -90, WHEEL[2] - k, x1, h, WHEEL[2] + k, 'old'), 'wall_nograb')
    blk(box_(WHEEL[0] + 45, 58, WHEEL[2] - 16, DRUM[0] + 31, 102, WHEEL[2] + 16, 'old'), 'wall_nograb')          # the drum hangs over the water: one can swim under it
    x, z, y, r = PILLARS[-1]; a = np.array([x, 0, z]); b = stand('foot', .22); d, _ = basis(b - a); k = next(k for k in range(60, 300, 4) if float(height(*(a + d * k)[[0, 2]], 420)) > b[1] - 9); c = a + d * (k - 14); c[1] = b[1]; edge(add, (c, -d))         # from the last pillar up to the ivy
    for i, (x, z, y, r) in enumerate(STUMPS): gear.pillar(g(f'stump{i}', (x, 545, z)), x, z, y, r, 545.); round_(*drum(x, z, r * 1.06, y, 545, 10), y)
    # the quarry: what the old ones left
    for i, (x, z, y, r) in enumerate(PILLARS): y0 = float(height(x, z)); gear.pillar(g(f'pillar{i}', (x, y0, z)), x, z, y, r, y0 - 12); round_(*drum(x, z, r * 1.06, y, y0 - 20, 12), y)
    for i, (x, z, y, r) in enumerate(((2110, 460, 96, 44), (2330, 520, 60, 44), (2560, 330, 150, 46), (2020, 60, 42, 44))): y0 = float(height(x, z)); gear.pillar(g(f'broken{i}', (x, y0, z)), x, z, y, r, y0 - 12, 1.); add(*drum(x, z, r * 1.06, y + 8, -20, 8))
    for i, (x, z, a, l, r) in enumerate(((2260, 640, 1.2, 230, 40), (2420, 160, .3, 170, 38), (1960, -120, 2.4, 190, 40))): d = np.array([np.sin(a), 0, np.cos(a)]); c = np.array([x, float(height(x, z)) + r * .72, z]); gear.lying(f'lying{i}', c, d, l, r); blk(put_at(box_(-r * .8, -r, -l / 2, r * .8, r * .8, l / 2, 'carved'), c, d))
    for i, (x, z, a, s) in enumerate(((2700, 420, .4, 1.), (2640, 520, 1.1, .8), (2030, 640, .2, .9), (1890, 60, .9, .8), (2480, -20, .5, 1.1), (2590, -90, 1.4, .7))): c = (x, float(height(x, z)), z); gear.block(f'block{i}', c, a, s); blk(put_at(box_(-46 * s, -20, -30 * s, 46 * s, 52 * s, 30 * s, 'stone'), c, (np.sin(a), 0, np.cos(a))), 'wall')
    c = np.array([2520., float(height(2520, 640)), 640.]); gear.crane(c); add(*drum(c[0], c[2], 34, c[1] + 250, c[1] - 20, 6)); c = np.array([1960., float(height(1960, 420)) + 24, 420.]); gear.stone_cart(c, (.8, 0, .5)); V, F = drum(0, 0, 44, 60, -30, 6); add(V + c, F)
    # posts at the bridge that a rope holds up, and at the long one
    a, d, l, up_ = w['draw']; t = np.array([-d[2], 0, d[0]]); b = g('draw_posts', a); p = w['draw_post']; gear.post(b, p, 78, 9.5, 'oak'); add(*drum(p[0], p[2], 10, p[1] + 78, p[1] - 20, 6))
    for e in (-58, 58): q = a + t * e; gear.post(b, q - [0, 30, 0], 52, 10, 'grey'); add(*drum(q[0], q[2], 11, q[1] + 22, q[1] - 30, 5))
    b.tube([a - t * 66 - [0, 5, 0], a + t * 66 - [0, 5, 0]], 6, 'timber', 9, up=(0, 1, 0), caps=(1, 1), pal='dark'); a, c = w['span']; d, t = basis(c - a); b = g('span_posts', a)
    for q0, s_, h in ((a, -1, 141), (c, 1, 92)):
        for e in (-46, 46): q = q0 + d * s_ * 10 + t * e; gear.post(b, q - [0, 20, 0], h + 20, 10, 'oak', 2); add(*drum(q[0], q[2], 11, q[1] + h, q[1] - 30, 6))
        b.beam(q0 + d * s_ * 6 - t * 58 - [0, 6, 0], q0 + d * s_ * 6 + t * 58 - [0, 6, 0], 12, 12, pal='dark')
    from movers import SHEAVE, BEAM
    k = lambda x, y, z=0.: a + t * x + d * z + [0, y, 0]; b.beam(k(66, BEAM + 2, -8), k(-SHEAVE - 16, BEAM + 2, -8), 14, 15, pal='dark'); b.beam(k(-46, 84, -10), k(-SHEAVE + 26, BEAM - 4, -9), 9, 9, pal='dark'); b.beam(k(46, 100, -10), k(8, BEAM - 4, -9), 8, 8, pal='dark')          # over it run the ropes that haul the bridge up
    for x in (36, -36, -SHEAVE): b.tube([k(x + 3.5, BEAM + 8, 3), k(x - 3.5, BEAM + 8, 3)], 9.5, 'timber', 12, up=(0, 1, 0), caps=(1, 1), pal='pale'); [b.beam(k(x + f, BEAM + 18, 2), k(x + f, BEAM - 4, 2), 2.4, 8, tuple(d), skin='iron') for f in (-6, 6)]
    for i, x in enumerate((36, -36)): b.tube([k(x, BEAM + 17 + 2 * i, 2), k(-SHEAVE, BEAM + 17 + 2 * i, 3 - 5 * i)], 2.4, 'rope', 6, up=(0, 1, 0))
    p = w['span_post']; gear.post(b, p, 74, 9.5, 'oak'); add(*drum(p[0], p[2], 10, p[1] + 74, p[1] - 20, 6)); p = w['mast']; gear.post(b, p, 240, 12, 'oak', 3); add(*drum(p[0], p[2], 12, p[1] + 240, p[1] - 30, 6)); b.beam(p + [10, 214, 0], p + [-66, 214, 0], 9, 9, pal='dark'); b.beam(p + [-2, 172, 0], p + [-40, 210, 0], 7, 7, pal='dark')
    for i, h in enumerate(hangs().values()): landing(add, h)
    # the plank over the deep
    c = stand('lookout', .5); d, t = basis(mid('deep') - c); gear.plank('lookout', c + [0, 3, 0], d, t, 20, 238); blk(put_at(box_(-24, -7, 20, 24, 1, 238, 'planks'), c + [0, 2, 0], d), 'planks')
    # up on the plain: the gate over the chimney's lip, and the basket's gallows
    c = on('twist2', 1.); d, t = basis(heading('twist2', .97)); c = c + d * 215; ys = [float(height(*(c + t * k)[[0, 2]], UP + 300)) for k in (-74, 74)]; c[1] = max(ys); gear.gateway('gate', c, d, 59, 136, 21.)
    for s in (-1, 1): blk(put_at(box_(-21, -70, -21, 21, 140, 21, 'carved'), c + t * s * 67.4, d))
    c = np.array([RING[0], float(field_y(*RING)), RING[1]]); b = g('altar', c); b.frame(c, 23); gear.cut(b, -70, -20, -36, 70, 34, 36, gear.OLDP, 'slabstone'); b.flat((-60, 34.6, -28), (120, 0, 0), (0, 0, 56), 'runes', pal=gear.OLDP, dens=1.4); b.frame(); blk(yaw(box_(-70, -20, -36, 70, 34, 36, 'carved'), .4, c), 'stone')
    t = X_; dk = DOCK; a = np.array([dk[0], UP + 3, dk[2] + 52]); b = g('dock', a); gear.boards(b, [a - t * 60, a - t * 60 + [0, 0, 150]], [a + t * 60, a + t * 60 + [0, 0, 150]], 16., 7.); [b.beam(a + t * k - [0, 12, -2], a + t * k + [0, -12, 154], 11, 11, pal='dark') for k in (-48, 0, 48)]; add(*deck_solid(np.array([a - t * 60, a - t * 60 + [0, 0, 150]]), np.array([a + t * 60, a + t * 60 + [0, 0, 150]])), 'planks')
    a0, a1 = np.array([dk[0], UP + 300, dk[2] + 104]), np.array([STATION[0], 136, STATION[1] - 62.])
    for n, base_, h in (('gallows_up', a0 - [0, 300, 0], 308), ('gallows_down', a1 - [0, 126, 0], 136)):
        gear.ropes_and_gallows(n, base_, h); [add(*drum(q[0], q[2], 11, q[1] + h, q[1] - 40, 5)) for q in (base_ - t * 74, base_ + t * 74)]
    b = g('cable', a1); s = np.linspace(0, 1, 9)[:, None]; [b.tube(a0 + t * k + [0, 4, 0] + (a1 - a0) * s, 2.4, 'rope', 6, up=(0, 1, 0), dens=.35) for k in (-40, 40)]
    shell_door(add); jetty(add); steps(add); yard(add); wash(add); sunken(add); boulders(add); mushrooms(add); _S['ivy'] = ivy(add); _S['s'] = S; return S
def wall_of(P, h, s='wall'):
    """a rail to bump into, from both sides"""
    k = len(P); V = np.concatenate([P, P + [0, h, 0]]); F = np.array([t for i in range(k - 1) for t in ((i, i + 1, k + i + 1), (i, k + i + 1, k + i))]); return V, np.concatenate([F, F[:, ::-1]]), s
NEST = (200., 318.)         # the walk round the old tree: past the stair's hole, and out to the rail
ST0, STN = np.pi * .95, 17         # the fungus stair round the old tree: where it begins, how many
def tree(add):
    """the platform in the old tree and the fungi that go up to it"""
    x, z = TREE; V, F = drum(x, z, 92, DECK - 14, sides=9); add(V, F); n = 24; a = np.linspace(0, 2 * np.pi, n + 1); y0 = float(height(x + 150, z)); st = 2 * np.pi * 1.02 / STN; last = ST0 + st * (STN - 1); open_ = [((q + np.pi / n - last + st * 1.9 + np.pi) % (2 * np.pi)) - np.pi for q in a[:-1]]; keep = [not -1.05 < v < .62 for v in open_]; P = lambda q, r, dy=0.: np.array([x + r * np.cos(q), DECK + dy, z + r * np.sin(q)])
    for i, k in enumerate(keep):
        for r, s in ([(58, NEST[0])] if k else []) + [NEST]: A, B = np.array([P(a[i], r), P(a[i + 1], r)]), np.array([P(a[i], s), P(a[i + 1], s)]); add(*deck_solid(A, B), 'planks')
        add(*skirt(A, B, 12), 'wall'); k or add(*skirt(B, A, 12), 'wall')
    for R in gear.nest(x, z, DECK, keep, a, 58., *NEST): add(*wall_of(R, 42))
    # as on the original's stairs one walks up a slope, not from edge to edge: it lies through the middle of what shows of each step
    T_ = gear.stair(x, z, y0, DECK, ST0, st, STN, ()); y1 = float(T_[0][0][0, 1]); rise = float(T_[1][0][0, 1]) - y1; k = np.arange(-2.5, STN - .2, .25); q = ST0 + st * k; y_ = np.minimum(y1 + rise * (k + .65), DECK); L = lambda r: np.stack([x + r * np.cos(q), y_, z + r * np.sin(q)], 1); add(*deck_solid(L(74), L(186)), 'wood'); add(*skirt(L(74), L(186), 34), 'wall')
def jetty(add):
    """where Nobb sits, over the deep"""
    a = np.array([-1905., 5, 400.]); b = np.array([-2110., 5, 262.]); L = float(np.hypot(*(b - a)[[0, 2]])); d, t = basis(b - a); gear.jetty(a, d, L); add(*deck_solid(np.array([a - t * 31, b - t * 31]), np.array([a + t * 31, b + t * 31])), 'planks')
def steps(add):
    """stones to cross the brook on, under the falls"""
    b = gear.gear('stepping', (-30, -14, -2158))
    for x, z in ((30, -2150), (-16, -2158), (-62, -2166), (-108, -2160)): gear.flagstone(b, (x, -9, z), 26, x); b.turned([(24, -6), (28, -30), (20, -60)], ('rock', dict(pal='grey')), 9, (x, z)); add(*drum(x, z, 23, -2, -50, 8), 'stone')
def wash(add):
    """Mother Mott's washing place: flat stones at the water"""
    b = gear.gear('wash', (-300, float(height(-300, 10)), 10))
    for i, (x, z) in enumerate(((-300, 10), (-352, 24), (-245, -20))): y = float(height(x, z)); gear.flagstone(b, (x, y, z), 27, 40 * i); add(*drum(x, z, 24, y + 7, y - 20, 7), 'stone')
def sunken(add):
    """the two ways under the pond, each with its stones, and the door behind the falls"""
    gear.gateway('scale_gate', np.array([SCALE[0][0], SCALE[0][2], pond_edge(0, -1) + 16]), (0, 0, 1), 84, 88); b = BOOTS[0][2]; gear.gateway('boots_gate', np.array([POND[0] - 240, b, BOOTS[0][1]]), np.array([1., 0, 0]), 86, 156, 19)
    for s in (-1, 1): x, z = POND[0] - 190, BOOTS[0][1] + s * 150; gear.pillar(gear.gear(f'drowned{s}', (x, b, z)), x, z, b + 210 - 60 * (s > 0), 26, b - 20, 1. * (s > 0))
    p = 181.; q = np.array([LOBES['falls'][0], 0, LOBES['falls'][1]]); y = float(height(*(q + at(p, float(face('falls', p, 800)[0]) - 30))[[0, 2]], 860)); r = float(face('falls', p, y + 50)[0]); d = at(p, 1.); c = q + d * (r - 4) + [0, y, 0]; b = gear.gateway('old_gate', c + d * 2, -d, 48, 118, 13.); gear.turned_at(b, c, -d); gear.cut(b, -46, -4, -14, 46, 118, 6, gear.OLDP, 'slabstone'); b.flat((-34, 96, 6.6), (68, 0, 0), (0, -68, 0), 'runes', pal=gear.OLDP, dens=1.6); b.frame(); add(*drum(c[0] + d[0] * 16, c[2] + d[2] * 16, 52, y + 120, y - 10, 4)); _S['door'] = c - d * 16
def shell_door(add):
    """what shuts the way into the Whorl, at the end of the cave behind the falls"""
    [add(V, F, k) for V, F, k in gear.whorl(WHORL, WHORL_OUT)]; _S['whorl'] = WHORL
def pond_edge(axis, s):
    """where the steep side of the pond stands, that way from its middle"""
    c = np.array([SCALE[0][0], -120., POND[1]]) if axis == 0 else np.array([POND[0], -300., BOOTS[0][1]]); ground(); from terrain import _G; d = np.array([0, 0, float(s)]); return float(c[2] + s * _G['rays'].far(c[None], d, 2000.)[0])
def yard(add):
    """fences round what's grown"""
    fences = [((-740, -800), (-900, -700), (-900, -520)), ((-190, 940), (-280, 1030), (-460, 990), (-560, 880)), ((716, 950), (738, 1070), (850, 1106)), (houses.by('shed', -84, 190)[:2], houses.by('shed', -130, 210)[:2], houses.by('shed', 180, 150)[:2], houses.by('shed', 130, 200)[:2])]
    for j, P in enumerate(fences):
        for k, ((ax, az), (bx, bz)) in enumerate(zip(P, P[1:])):
            n = max(1, round(np.hypot(bx - ax, bz - az) / 58)); q = [np.array([ax + (bx - ax) * i / n, 0, az + (bz - az) * i / n]) for i in range(n + 1)]; q = [p + [0, float(height(p[0], p[2])), 0] for p in q]; gear.fence(f'fence{j}_{k}', q); add(*wall_of(np.array(q), 44))
# ---------------------------------------------------------------- light
def shade():
    import built; q = built.solids().values(); w, lv, bo = old_tree(); w2, lv2, _ = planted(); return np.concatenate([corners(w + w2), *[a for a, _ in q]]), np.concatenate([corners(lv + lv2), *[b for _, b in q]])
def key():
    """a name for the shadows that fall on the ground: it's painted again when they change"""
    h = hashlib.sha1(); [h.update(np.round(np.sort(T.mean(1), 0) / 3).astype(np.int32).tobytes()) for T in shade()]; return h.digest()
def lit_at(L, P, N, n=14):
    """the light at the corners of things, caves dark but for what glows there"""
    N = np.asarray(N, float); l = np.linalg.norm(N, axis=1)[:, None]; N = np.where(l > 1e-6, N / np.maximum(l, 1e-6), [0, 1., 0]); sun, (sky, near) = L.sunny(P, N, 3), L.sky(P, N, max(n, 16)); return land.lift(L.mix(N, sun, sky, near) * (1 - .66 * (1 - sm(.015, .13, sky)))[:, None] + glow_at(P, N))
# ---------------------------------------------------------------- what grows
def free(x, z, wide=60.):
    """whether something may grow here, down in the hollows"""
    a, b = np.array(float(x)), np.array(float(z)); return float(inside(a, b)) > wide * .7 and float(arch_d(a, b)) < -wide * .6 and water_d(a, b) > wide * .5 and float(along(a, b, WAYS)) > wide * .45 and all(np.hypot(x - i, z - j) > c * 1.22 + wide * .5 for i, j, c in [*HOUSES.values(), MILL]) and np.hypot(x - hx, z - hz) > 215 + wide * .5 and np.hypot(x - TREE[0], z - TREE[1]) > (205 if wide < 60 else 330) + wide and np.hypot(x - SQUARE[0], z - SQUARE[1]) > 170 and np.hypot(x - STATION[0], z - STATION[1]) > 130 + wide * .3 and all(np.hypot(x - i, z - j) > c * 1.3 + wide for i, j, _, c in PILLARS) and off_way(x, z) > wide * .5 and all(np.hypot(x - i, z - j) > c + wide * .6 for i, j, c in houses.AVOID()) and np.hypot(x - PERCH[0], z - PERCH[1]) > 235 + wide * .4 and np.hypot(x - SHED[0], z - SHED[1]) > 150 + wide * .5 and manor_r(x, z) > (HILL - 40 if wide > 60 else 560)
def off_way(x, z): return min(float(np.min(np.hypot(L[:, 0] - x, L[:, 1] - z) - L[:, 3])) for n, L in WAY.items() if L[:, 2].min() < 130)
def on_plain(x, z, wide=60.): a, b = np.array(float(x)), np.array(float(z)); return float(rim_d(a, b)) > wide * 1.6 and np.hypot(x, z) < OUT - 900 and float(stream_d(a, b)) > wide and float(along(a, b, ROADS)) > wide and np.hypot(x - RING[0], z - RING[1]) > 420 and np.hypot(x - DOCK[0], z - DOCK[2]) > 330 and all(np.hypot(x - i, z - j) > c + wide for i, j, c in houses.AVOID_UP())
def trees():
    if 't' not in _S:
        A = spots(20, 3, lambda x, z: np.hypot(x, z) > 560 and free(x, z, 95), 1500, 200); C = spots(5, 13, lambda x, z: free(x * .55, z * .5 - 2250, 90) and np.hypot(x * .55, z * .5 + 510) > 330, 1400, 300); C = [(x * .55, z * .5 - 2250) for x, z in C]; near = lambda x, z: float(noise(np.array([x, 0., z]), 1300, 2, 130)) + .25 * float(noise(np.array([x, 0., z]), 300, 1, 131)); B = spots(56, 4, lambda x, z: on_plain(x, z, 110) and near(x, z) > .42 and float(sandy(np.array(x), np.array(z))) < .15, 4900, 210)
        c = LOBES['howe']; D = [(x + c[0], z + c[1]) for x, z in spots(16, 23, lambda x, z: free(x + c[0], z + c[1], 100) and z < 300 and abs(x + c[0] - 130) > 340, 1250, 230)]
        _S['t'] = [(x, float(height(x, z)), z, 1.15, i) for i, (x, z) in enumerate(A)] + [(x, float(height(x, z)), z, 1.3, 60 + i) for i, (x, z) in enumerate(C)] + [(x, float(height(x, z)), z, 1.45, 90 + i) for i, (x, z) in enumerate(D)] + [(x, float(field_y(x, z)), z, 1.7, 30 + i) for i, (x, z) in enumerate(B)]
    return _S['t']
def leaves(L):
    """the trees as they're seen: grown by workshop/trees, each as light as its place. The shapes in `planted` and `old_tree` are there for their shadows, and stand where these do"""
    sys.path.insert(0, os.path.join(SHOP, 'trees')); import stock; from makers import CROWN; from where import WORLD
    A = trees(); w = stock.Wood(WORLD, dict(field=6)); P = np.array([[x, y + 330 * s, z] for x, y, z, s, i in A]); up = np.tile([.42, .86, .46], (len(A), 1)); T = np.clip(lit_at(L, P, up, 24).mean(1), 0, 1); T = np.clip(.5 + .5 * T / np.percentile(T, 90), .70, 1.)          # looked at above its own crown
    g = r_(77)
    for (x, y, z, s, i), t in zip(A, T): w.plant('field', i % 6 + 1, x, y - 4, z, g.uniform(-40, 40), s * (1 + .16 * np.sin(i * 5.)), t * np.array([g.uniform(.88, 1.), 1., g.uniform(.85, 1.)]))
    x, z = TREE; w.own(stock.crown(WORLD, 'tree_treehut', [(c, r, .78) for c, r in CROWN], 62, 132., bright=1.04), x, 24, z); return w
def planted():
    w, lv, bo = [], [], []; kinds = [small_tree(i + 1, int(i % 4 == 3)) for i in range(8)]
    for x, y, z, s, i in trees():
        for q, k in zip((w, lv, bo), kinds[i % 8]): q += yaw(k, i * 1.7, (x, y - 4, z), s * (1 + .16 * np.sin(i * 5.)))
    return w, lv, bo
def put(o, obj, ms, L, gain=1.12, shade_=None, n=14):
    """meshes in the light where they stand"""
    if not ms: return
    P, N = np.concatenate([m[0] for m in ms]), np.concatenate([m[1] for m in ms]); C = np.clip((lit_at(L, P, N, n) if shade_ is None else np.ones(P.shape) * shade_) * gain, 0, 1); at_ = 0; by = {}
    for V, N, F, U, m, t in ms: c = C[at_:at_ + len(V)]; at_ += len(V); by.setdefault(m, []).append((V, F, np.asarray(U, float), np.clip(c * t, 0, 1)))
    for m, q in by.items(): k = np.cumsum([0] + [len(a[0]) for a in q]); o.add(obj, np.concatenate([a[0] for a in q]), np.concatenate([a[1] + j for a, j in zip(q, k)]), np.concatenate([a[2] for a in q]), np.concatenate([a[3] for a in q]), m)
def lips():
    """the edges where level ground breaks off: (points, outward, how long each stands for), all over the hollows"""
    (V, F), _ = ground(); a = V[F]; n = norm(np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0])); by = {}; o = []
    for t, f in enumerate(F.tolist()):
        for i in range(3): by.setdefault((min(f[i], f[i - 1]), max(f[i], f[i - 1])), []).append(t)
    for (i, j), ts in by.items():
        if len(ts) == 2:
            u, s = sorted(ts, key=lambda t: -n[t, 1])
            if n[u, 1] > .72 and abs(n[s, 1]) < .45 and (V[F[s]].mean(0) - V[F[u]].mean(0))[1] < 0: d = basis(n[s])[0]; o.append((V[i], V[j], d))
    return o
def growth(o, L):
    """plants where the ground has what they like"""
    g = r_(21); G = {}
    def card(obj, kind, P, w, h, col=1., n=2):
        q = G.setdefault((obj, kind), [[], [], [], []])
        for (x, y, z), w_, h_, c in zip(P, np.broadcast_to(w, len(P)), np.broadcast_to(h, len(P)), np.broadcast_to(col, (len(P), 3))):
            a0 = g.uniform(0, np.pi)
            for j in range(n):
                a = a0 + j * np.pi / n; d = np.array([np.cos(a), 0, np.sin(a)]) * w_ / 2; b = np.array([x, y - 2, z]); k = sum(len(v) for v in q[0]); q[0].append(np.array([b - d, b + d, b + d + [0, h_, 0], b - d + [0, h_, 0]])); q[1].append(np.array([[0, 1, 2], [0, 2, 3]]) + k); q[2].append(np.array([[(0, 1), (1, 1), (1, 0)], [(0, 1), (1, 0), (0, 0)]], float)); q[3].append(np.stack([c * .74, c * .74, c, c]))
    def lit(P): P = np.asarray(P, float).reshape(-1, 3); return np.clip(lit_at(L, P + [0, 12, 0], np.tile([0, 1., 0], (len(P), 1)), 10) * 1.12, .25, 1)
    some = lambda m, k: m & (g.uniform(0, 1, len(m)) < k); r = r_(31); x, z = np.concatenate([np.stack([r.uniform(-1300, 1300, 22000), r.uniform(-1300, 1300, 22000)]), np.stack([r.uniform(-800, 800, 9000), r.uniform(-3000, -1300, 9000)]), np.stack([r.uniform(-3000, -1300, 9000), r.uniform(-600, 900, 9000)]), np.stack([r.uniform(1500, 2900, 7000), r.uniform(-450, 950, 7000)]), np.stack([r.uniform(-1150, 1500, 21000), r.uniform(2050, 4650, 21000)])], 1); d = inside(x, z); k = (d > 16) & (arch_d(x, z) < -20); x, z, d = x[k], z[k], d[k]
    y = height(x, z); wd = water_d(x, z); way = along(x, z, WAYS); hs = np.min([np.hypot(x - a, z - b) - c for a, b, c in [*HOUSES.values(), *[(*door(n, 1.12), 66.) for n in HOUSES], MILL, (hx, hz, 185), (*MANOR, 430.), (*TREE, 205), (*STATION, 90), (*PERCH, 90), (*SHED, 118), *houses.AVOID(), *[(a, b, c) for a, b, _, c in PILLARS]]], 0); offw = np.min([np.min(np.hypot(L_[:, None, 0] - x, L_[:, None, 1] - z) - L_[:, None, 3], 0) for L_ in WAY.values() if L_[:, 2].min() < 130], 0); ok = (way > 14) & (hs > 12) & (offw > 0) & (np.hypot(x - SQUARE[0], z - SQUARE[1]) > 165); P = np.stack([x, y, z], 1); C = lit(P); sun = C.mean(1); n1 = noise(P, 170, 2, 140); land_ = ok & (wd > 6)
    fa, qu, de = z < -1350, x > 1450, (x < -1350) & (z < 1500); qu = qu & (z < 1500); sour = manor_r(x, z) + 80 * n1 < 860; gr = land_ & ~fa & ~qu & ~de & ~sour; hill = land_ & sour; land_ = land_ & ~sour          # nothing flowers on the manor's hill
    m = some(gr, .055) & (n1 > -.6) | some(gr & (n1 > .5), .09); card('grass', 'tuft', P[m], g.uniform(24, 40, m.sum()), g.uniform(14, 25, m.sum()), C[m] * [.95, 1., .85]); m = some(land_ & de & (wd > 60), .10); card('grass', 'tuft', P[m], g.uniform(24, 38, m.sum()), g.uniform(14, 24, m.sum()), C[m]); m = some(land_ & qu & (n1 > -.2), .13) | some(hill & (n1 > -.4), .075); card('grass', 'tall', P[m], g.uniform(26, 42, m.sum()), g.uniform(18, 30, m.sum()), C[m])
    m = some(land_ & ~qu & (d < 170) & (sun < .8), .14) | some(land_ & fa, .20); card('ferns', 'fern', P[m], g.uniform(44, 80, m.sum()), g.uniform(30, 54, m.sum()), C[m] * 1.1)
    for i, k in enumerate(('daisy', 'poppy', 'bell')): m = some((gr if k != 'bell' else land_ & ~qu) & (noise(P, 260, 2, 150 + i) > .55) & ((sun > .72) if k != 'bell' else (sun < .75)), .10); card('flowers', k, P[m], g.uniform(26, 36, m.sum()), g.uniform(17, 24, m.sum()), C[m])
    m = some((wd > -26) & (wd < 7) & (beach(x, z) < .3) & (way > 20) & (noise(P, 130, 2, 160) > .05) & (np.hypot(x, z - POOL[1]) > 230) & ((np.hypot(x + 350, z + 20) > 150)), .30); card('reeds', 'reeds', P[m], g.uniform(26, 40, m.sum()), g.uniform(48, 80, m.sum()), C[m])
    m = some((pond_d(x, z) < -20) & (pond_d(x, z) > -210) & (noise(P, 170, 2, 170) > .35) & (z > POND[1] - 260), .16); pads = []
    for a, b in zip(x[m], z[m]): s = g.uniform(12, 24); q = g.uniform(0, 6.28); c, e = np.cos(q) * s, np.sin(q) * s; pads += quad([[a - c, WATER + 1.2, b - e], [a - e, WATER + 1.2, b + c], [a + c, WATER + 1.2, b + e], [a + e, WATER + 1.2, b - c]], [[0, 0], [0, 1], [1, 1], [1, 0]], 'pads')
    put(o, 'pads', fix(pads), L)
    # the ledges: rough grass along the lip, ferns against the wall
    for n, L_ in WAY.items():
        if n in ('ramp', 'sill'): continue
        m = max(6, int(np.hypot(*np.diff(L_[:, :2], axis=0).T).sum() / 9)); k = g.uniform(.02, .98, m); w = float(L_[:, 3].mean()); e = np.where(g.uniform(0, 1, m) < .55, -1, 1) * (w - g.uniform(5, 26, m)); Q = np.array([on(n, a, b) for a, b in zip(k, e)]); h = height(Q[:, 0], Q[:, 2], Q[:, 1] + 50); ok = np.abs(h - Q[:, 1]) < 24; Q[:, 1] = h; ok &= np.min([np.hypot(Q[:, 0] - p[0], Q[:, 2] - p[2]) + 3 * np.abs(Q[:, 1] - p[1]) for p in crowded()], 0) > 62; q_ = (Q - GATE) @ GATE_R; ok &= (np.abs(q_[:, 0]) > 74) | (q_[:, 2] > 176) | (n != 'stop'); Q = Q[ok]
        if not len(Q): continue
        c = lit(Q); f = c.mean(1) < .78; hot = n in ('stop', 'foot', 'brow') or Q[0, 1] > 1000; k = ~f; card('grass', 'tall' if hot else 'tuft', Q[k], g.uniform(24, 38, k.sum()), g.uniform(14, 24, k.sum()), c[k]); card('ferns' if not hot else 'grass', 'fern' if not hot else 'tall', Q[f], g.uniform(34, 56, f.sum()), g.uniform(20, 36, f.sum()), c[f] * 1.1)
    # and what hangs over every edge
    H = []; no = crowded()
    for a, b, d in lips():
        l = float(np.linalg.norm(b - a)); m = g.poisson(l / 62 * (.95 if a[1] > UP - 90 else .8))
        for _ in range(m):
            p = a + (b - a) * g.uniform(0, 1); w = g.uniform(50, 92); h = g.uniform(50, 130); wet = np.hypot(p[0], p[2] + 2800) < 190
            if wet or p[1] < 90 or min(np.hypot(p[0] - q[0], p[2] - q[2]) + .4 * abs(p[1] - q[1]) for q in no) < 78: continue
            clear = p[1] - float(height(p[0] + d[0] * 9, p[2] + d[2] * 9, p[1] - 2)); h = min(h, clear * .85); t = np.array([d[2], 0, -d[0]]); p0 = p + d * g.uniform(3, 9) + [0, 3, 0]
            if h > 26: H.extend([(m_[0], np.tile(d, (4, 1)), *m_[2:]) for m_ in quad([p0 - t * w / 2 - [0, h, 0], p0 + t * w / 2 - [0, h, 0], p0 + t * w / 2, p0 - t * w / 2], [[0, 1], [1, 1], [1, 0], [0, 0]], 'roots' if (p[1] > UP - 90 or p[0] > 1450) and g.uniform() < .55 else 'vines')])
    n, a, b, lo, hi = IVY; f = min(front(n, p, lo, hi) for p in np.linspace(a, b, 7)) - 10; M = mid(n)
    for _ in range(34): q, y0 = g.uniform(a + 1.2, b - 1.2), g.uniform(lo + 90, hi - 3); d = -at(q, 1.); t = np.array([d[2], 0, -d[0]]); p0 = M + at(q, f - g.uniform(2, 7), y0); H.extend([(m_[0], np.tile(d, (4, 1)), *m_[2:]) for m_ in quad([p0 - t * 31 - [0, 92, 0], p0 + t * 31 - [0, 92, 0], p0 + t * 31, p0 - t * 31], [[0, 1], [1, 1], [1, 0], [0, 0]], 'vines')])
    put(o, 'hanging', fix(H), L)
    # the plain
    x, z = r_(32).uniform(-4900, 4900, (64000, 2)).T; r = np.hypot(x, z); d = rim_d(x, z); q = stream_d(x, z); way = along(x, z, ROADS); ok = (d > 24) & (r < OUT - 900) & (way > 20) & (q > 24) & (np.min([np.hypot(x - a, z - b) - c * .8 for a, b, c in houses.AVOID_UP()], 0) > 0); x, z, d, q = x[ok], z[ok], d[ok], q[ok]; P = np.stack([x, top(x, z), z], 1); s = sandy(x, z); n1 = noise(P, 520, 2, 180); near = np.clip(np.exp(-d / 900) + .10, 0, 1); u = g.uniform(0, 1, len(x)); m = u < .030 * near * 3 * (1 + 1.2 * n1).clip(.1, 3) * (1 - .8 * s); C = np.ones((len(x), 3)); C[m] = lit(P[m]); k = m & (n1 + .5 * s > .35); card('grass', 'tall', P[k], 52, 34, C[k]); k = m & (n1 + .5 * s <= .35); card('grass', 'tuft', P[k], 46, 28, C[k])
    for i, kind in enumerate(('daisy', 'poppy')): k = (noise(P, 700, 2, 190 + i) > .75) & (s < .1) & (u > .4) & (u < .4 + .11 * near); card('flowers', kind, P[k], 44, 28, lit(P[k]) if k.any() else 1.)
    k = (q < 60) & (u > .6) & (u < .85); card('reeds', 'reeds', P[k], 44, 84, lit(P[k]))
    for (obj, kind), (V, F, U, c) in G.items():
        if V: o.add(obj, np.concatenate(V), np.concatenate(F), np.concatenate(U), np.concatenate(c), kind)
def crowded():
    """where nothing should grow or hang in the way"""
    w = spots_(); h = hangs(); a, b = w['span']; n, p, q, lo, hi = IVY; return [w['draw'][0], w['draw'][0] + w['draw'][1] * w['draw'][2], w['draw_post'], w['wedge'], w['boulder'], w['rubble'], a, b, w['span_post'], w['mast'], movers.stone_at(), h['ladder']['at'], h['homeward']['at'], stand('lookout', .5), *[mid(n) + at((p + q) / 2, front(n, (p + q) / 2, lo, hi), y) for y in (lo, hi)]]
def boulders(add):
    g = r_(41); B = {}
    def lay(k, x, y, z, R, flat=.72, bump=False, deep=20):
        k_ = f'{k}{len(B)}' if k == 'plain' else k; b = B.get(k_) or B.setdefault(k_, gear.gear('rocks_' + k_, (x, y, z))); gear.rock(b, (x, y - R * .12, z), R, flat, 'warm' if k == 'quarry' else 'grey'); bump and add(*drum(x, z, R * .92, y + R * flat, y - deep, 8), 'stone')
    for lo, m, lobe in ((14, 26, 'green'), (14, 40, 'falls'), (20, 12, 'deep'), (12, 40, 'quarry'), (14, 34, 'howe')):
        for _ in range(m):
            q = g.uniform(0, 360); d = g.uniform(lo, 130); p = spot(lobe, q, 0, -d); x, z = p[0], p[2]
            if free(x, z, 40): lay(lobe, x, float(height(x, z)), z, g.uniform(14, 42) * (1.3 - d / 180), g.uniform(.6, 1.))
    for x, z in spots(26, 43, lambda x, z: on_plain(x, z, 70), 4700, 260): lay('plain', x, float(top(x, z)), z, g.uniform(26, 85), g.uniform(.55, .95), True, 30)
    for x, z, R in ((-330, -2560, 62), (330, -2500, 74), (260, -2640, 46), (-250, -2640, 40), (-430, -2300, 54), (-450, -2060, 58)): lay('falls', x, float(height(x, z)), z, R, .8, True)
def mushrooms(add):
    g = r_(51); PAL = [dict(), dict(pal=('#2c1804', '#7a4c10', '#c08a28', '#e4be5c', '#fbeab0')), dict(pal=('#1c1030', '#4c3470', '#8464a8', '#b89cd0', '#ece0f4'))]
    for i, (n, q, d, h, r) in enumerate((('green', 100, 150, 92, 52), ('green', 107, 95, 60, 36), ('green', 112, 130, 44, 28), ('falls', 60, 130, 120, 66), ('falls', 70, 90, 74, 42), ('falls', 78, 170, 56, 34), ('falls', 285, 120, 104, 58), ('falls', 296, 85, 62, 36), ('green', 316, 150, 70, 40), ('green', 322, 95, 48, 30), ('deep', 62, 60, 80, 44))):
        x, _, z = spot(n, q, 0, -d)
        if not free(x, z, r * .5): continue
        y = float(height(x, z)); gear.small_toadstool(gear.gear(f'toadstool{i}', (x, y, z)), x, z, h, r, y, tuple(g.normal(0, h * .07, 2)), **PAL[i % 3]); add(*drum(x, z, r * .26, y + h, y - 10, 5))
    small = {}; put = lambda k, x, y, z, h, i: gear.small_toadstool(small.get(k) or small.setdefault(k, gear.gear('caps_' + k, (x, y, z))), x, z, h, h * .62, y, tuple(g.normal(0, h * .08, 2)), **PAL[i % 3])
    for i in range(60):
        n = ('green', 'falls', 'falls')[i % 3]; q = g.uniform(0, 360); w = g.uniform(10, 60); x, _, z = spot(n, q, 0, -w)
        if free(x, z, 10) and (n == 'falls' or z > 300): put(n, x, float(height(x, z)), z, g.uniform(8, 20), i)
    for i, (n, k, off) in enumerate((('damp', .2, 66), ('damp', .5, 60), ('behind', .75, 64), ('behind', .85, 60))): p = stand(n, k, off); put('ledge', *p, 26, 1)
def glowing(o):
    """what shines in the caves: caps, and lumps under water. Their own light, so nothing shades them"""
    g = r_(52)
    for i, ((x, y, z), col, r) in enumerate(GLOWS):
        ms = []; c = np.array(col) / max(col) * .72 + .28
        for j in range(6):
            a = j * 2.4 + i; d = (0 if j == 0 else g.uniform(18, 60)); X, Z = x + np.cos(a) * d, z + np.sin(a) * d; Y = float(height(X, Z, y + 40))
            if y - 130 < Y < y + 30:
                h = g.uniform(12, 30) * (1.7 if j == 0 else 1); ms += [(V, N, F, U, 'glowcap' if m == 'cap' else 'gills', t) for V, N, F, U, m, t in shroom(X, Y, Z, h, h * .6, j + i, 'cap')] if y > 0 else rock_(X, Y, Z, h * .8, j + i, 'glowcap', 1.5)
        put(o, 'glow', ms, None, 1., c)
def waters(o, L):
    """the pond, the brook, the river, the fall"""
    cloudy = []
    def sheet(obj, V, F, uv, mat, tint):
        V = np.asarray(V, float); F = np.asarray(F); c = V[F]; bad = np.cross(c[:, 1] - c[:, 0], c[:, 2] - c[:, 0])[:, 1] < 0; F = F.copy(); F[bad] = F[bad][:, ::-1]; C = np.clip(L.at(V + [0, 6, 0], np.tile([0, 1., 0], (len(V), 1)), 12) * tint, .3, 1); o.add(obj, V, F, uv, C, mat)
        if obj == 'water': cloudy.append((V + [0, 1.4, 0], F, V[:, [0, 2]] / 330, C))
    for c, E in ((POND, shore(30, 48)), (POOL, round_(POOL, 205, 26, 1.33))):
        n = len(E); V = np.concatenate([[[c[0], WATER, c[1]]]] + [np.stack([c[0] + (E[:, 0] - c[0]) * k, 0 * E[:, 0] + WATER, c[1] + (E[:, 1] - c[1]) * k], 1) for k in (.35, .7, 1)]); F = [(0, 1 + i, 1 + (i + 1) % n) for i in range(n)] + [t for r in (0, 1) for i in range(n) for t in ((1 + r * n + i, 1 + r * n + n + i, 1 + r * n + n + (i + 1) % n), (1 + r * n + i, 1 + r * n + n + (i + 1) % n, 1 + r * n + (i + 1) % n))]; sheet('water', V, F, V[:, [0, 2]] / 210, 'pond', 1.15)
    def ribbon(line, y, keep, obj='water', wide=26):
        L_ = line[:, :3]; d = np.gradient(L_[:, :2], axis=0); d /= np.linalg.norm(d, axis=1)[:, None]; n = np.stack([-d[:, 1], d[:, 0]], 1); s = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(L_[:, :2], axis=0).T))]); A, B = [L_[:, :2] + n * k * (L_[:, 2:] + wide) for k in (-1, 1)]; V = np.concatenate([np.stack([A[:, 0], 0 * s + y, A[:, 1]], 1), np.stack([B[:, 0], 0 * s + y, B[:, 1]], 1)]); m = len(s); uv = np.concatenate([np.stack([0 * s, -s / 260], 1), np.stack([0 * s + 1.4, -s / 260], 1)]); F = np.array([t for i in range(m - 1) if keep(*L_[i:i + 2, :2].mean(0)) for t in ((i, i + 1, m + i + 1), (i, m + i + 1, m + i))]); sheet(obj, V, F, uv, 'flow', 1.15)
    ribbon(BROOK, WATER + .2, lambda x, z: pond_d(x, z) > -14 and pool_d(x, z) > 11); lipz = float(max(z for z in np.arange(-3300., -2600, 4) if rim_d(0., z) > 0)); ribbon(STREAM, RIVER, lambda x, z: z < lipz, 'river', 30)
    for x0, z0, x1, z1 in ((-3050, -480, -1500, 700), (-1500, -480, 420, 420), (-420, -3040, 420, -480)): o.add('wet', [[x0, WATER, z0], [x1, WATER, z0], [x1, WATER, z1], [x0, WATER, z1]], [[0, 2, 1], [0, 3, 2]], solid='water')
    g = curve(STREAM, 200)
    for a, b in zip(g, g[1:]):
        x0, x1 = min(a[0] - a[2], b[0] - b[2]) - 30, max(a[0] + a[2], b[0] + b[2]) + 30; z0, z1 = a[1] + .2, min(b[1], lipz + 20)
        z1 = min(z1, -3190.)          # not over the falls or what's behind them: whatever lies below water is in it, as far down as it goes
        if z1 - z0 > 5: o.add('wet', [[x0, RIVER, z0], [x1, RIVER, z0], [x1, RIVER, z1], [x0, RIVER, z1]], [[0, 2, 1], [0, 3, 2]], solid='water')
    R = lipz; Z = np.array([[RIVER, R - 34], [RIVER + .5, R + 2], [RIVER - 10, R + 24], [RIVER - 60, R + 46], [RIVER - 260, R + 62], [1000, R + 70], [560, R + 76], [240, R + 82], [WATER - 6, R + 88]]); W = np.array([72, 72, 72, 72, 74, 80, 86, 94, 102.])
    # what comes down of it at first (THIN), and beside it, as a thing of its own, all of it (scripts/swell.luau)
    full = own_water('falls_full', FALLS_AT)
    for off, k, m, per, bow, to in ((0, THIN, 'fall', 250., 8, o), (12, THIN * .7, 'fall2', 330., 12, o), (4, 1., 'fall', 250., 16, full), (20, .74, 'fall2', 330., 26, full)):
        s = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(Z, axis=0).T))]); X = np.linspace(-1, 1, 7); V = np.array([[x * w * k, y, z + off * (y < RIVER) + bow * (1 - x * x) * min(1, (RIVER - y) / 60)] for (y, z), w in zip(Z, W) for x in X]); F = np.array([t for i in range(len(Z) - 1) for j in range(6) for t in ((i * 7 + j, (i + 1) * 7 + j, (i + 1) * 7 + j + 1), (i * 7 + j, (i + 1) * 7 + j + 1, i * 7 + j + 1))]); uv = np.array([[(x + 1) / 2 * 1.6, s_ / per] for s_ in s for x in X]); to.add('falls', V, F, uv, np.clip(L.at(V + [0, 0, 30], np.tile([0, .2, 1.], (len(V), 1)), 10) * 1.3, .55, 1), m)
    ms = []; g = r_(61); c = np.array([0, WATER, R + 100])
    for i in range(36):
        if i == 9: put(o, 'mist', ms, L, shade_=1.); ms = []
        q = g.uniform(0, np.pi); r = g.uniform(10, 140) * (.45 if i < 9 else 1); p = c + [np.cos(q) * r * 1.2, g.uniform(8, 80), np.sin(q) * r * .7]; s = g.uniform(38, 84); a = g.uniform(-.8, .8); u = np.array([np.cos(a), 0, np.sin(a)]) * s; v = np.array([0, s * .8, 0]); ms += quad([p - u - v, p + u - v, p + u + v, p - u + v], [[0, 1], [1, 1], [1, 0], [0, 0]], 'mist')
    put(full, 'mist', ms, L, shade_=1.); full.done(); ms = []; d = L.sun      # beams of light where the sun comes over the rim
    for x, y, z, w in ((-520, 0, -260, 210), (-120, 0, -640, 170), (-700, 0, 420, 190), (160, 0, 40, 150), (-330, 0, 620, 160), (-160, 0, -2350, 170), (-2500, 0, 0, 220), (2050, 0, 150, 160), (CHIMNEY[0] - 60, 1430, CHIMNEY[1] - 60, 90)): b = np.array([x, y, z]); t = b + d * ((UP + 50 - y) / d[1]); u = norm(np.cross(d, [0, 1, 0])) * w; ms += quad([b - u, b + u, t + u * .8, t - u * .8], [[0, 1], [1, 1], [1, 0], [0, 0]], 'shaft')
    put(o, 'beams', ms, L, shade_=1.)
    # and what clouds the brook and the pond until then, in four parts, each a thing that fades (scripts/murk.luau)
    for n, c in MURK.items():
        w = own_water('murk_' + n, np.array(c, float))
        for V, F, uv, C in cloudy: m = V[F].mean(1); near = np.argmin([np.hypot(m[:, 0] - a, m[:, 2] - b) - e for (a, _, b), e in zip(MURK.values(), (260, 0, 0, 0))], 0) == list(MURK).index(n); w.add('murk', V, F[near], uv, C * .9, 'murk')
        w.done()
FALLS_AT = np.array([0., 0, -2700.]); THIN = .40          # how much of the falls comes down while something drinks the rest
MURK = dict(pond=(-2385., WATER, 95.), west=(-1000., WATER, 100.), east=(-60., WATER, -700.), north=(0., WATER, -2250.))
def own_water(n, at_):
    """a model of its own that flows, drawn about `at_`: a thing at that point, facing 0, stands where it was drawn"""
    from where import WORLD
    q = land.Level(os.path.join(WORLD, 'models', n)); add = q.add; q.add = lambda obj, V, *a, **k: add(obj, (np.asarray(V, float) - at_) * [-1., 1, -1], *a, **k); [q.mat(m, pictures.make(m), pictures.PIC[m][1], 'repeat', pictures.OPACITY.get(m, 1.), True, pictures.SCROLL.get(m)) for m in (('murk',) if n[0] == 'm' else ('fall', 'fall2', 'mist'))]
    def done(): q.save(n, (0, 0, 0), rim=(0., 0.)); json.dump(dict(about='Written by workshop/underfield. This file only gives its name: building it in the editor replaces the model by a box.', theme='kokiri', parts=[dict(box=[4, 4, 4], material='kokiri:wall')]), open(q.path + '.json', 'w'), indent=1)
    q.done = done; return q
def build(o, L, im):
    for n in PICTURES: o.mat(n, im[n], pictures.PIC[n][1], 'repeat', pictures.OPACITY.get(n, 1.), n in pictures.TWO, pictures.SCROLL.get(n))
    S = standing(); [o.add('bumps', V, F, solid=s) for V, F, s in S]; put(o, 'ivy', _S['ivy'], L); import built; built.build(o); w, lv, bo = old_tree(); put(o, 'tree', w, L, 1.2); o.trees = leaves(L)
    for x, y, z, s, i in trees(): o.add('bumps', *pole(x, z, 17 * s, y + 110, y - 20), solid='wall_nograb')
    growth(o, L); waters(o, L); glowing(o)
import movers
from folk import write
