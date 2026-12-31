"""The houses of the Hold, and the places of work between them, painted over the plain blocks of winding.py: each fits its block, on whose sides Link bumps.
A house stands with its back in the rock at z 0 and looks to +z, over the road. v, 0 to 2: which of its three looks."""
from concepts.heights import Build, vec, yaw, block, ladder, OLD, IRON, noise, np, tusk
from objects import roster
import paints, demon
import winding as W
COAL, BURNT, ASH, SLAG = [('sootwall', dict(pal=p)) for p in ('coal', 'burnt', 'ash', 'slag')]; CAP = ('slabstone', dict(pal='dark')); CAP2 = ('slabstone', dict(pal='burnt')); PLATE = ('plate', {}); FIRE = (1., .46, .15); T = dict(skin='timber', dens=.7); PITCH = dict(skin='timber', pal='pitch', dens=.7); K = dict(dens=.7)
WALLS = (COAL, BURNT, SLAG)
def lantern(b, at, drop=14., s=1., reach=95., power=.9):
    """the Tor's own: coals in an iron basket, under a hood"""
    x, y, z = at; b.beam((x, y, z), (x, y - drop, z), 1.4 * s, skin='iron', ends=(0, 0)); y -= drop; b.lathe([(1, y + 2), (3 * s, y - 2 * s), (10 * s, y - 8 * s), (9.4 * s, y - 9.5 * s)], OLD, 6, (x, z), dens=.9); b.lathe([(6 * s, y - 8 * s), (7.6 * s, y - 20 * s)], 'coalbasket', 8, (x, z), wear=0, dens=1.4); b.lathe([(8.6 * s, y - 19.5 * s), (8.4 * s, y - 22.5 * s), (4 * s, y - 27 * s), (1, y - 31 * s)], OLD, 6, (x, z), dens=.9); return b.lamp((x, y - 26 * s, z), (1., .50, .18), reach, power)
def moves(b, w, p, turn, script, **values):
    """w stands at p, turned so far from the way b's frame looks, and a script moves it"""
    f = b.M @ vec(0, 0, 1); b.turns = getattr(b, 'turns', []) + [(w, b.w(p), turn + np.degrees(np.arctan2(f[0], f[2])), script, values)]
def chain(b, p, q, size=30., sag=0.):
    """links, each half a turn on from the last; a thin one is only a picture, on two strips across each other"""
    p, q = vec(*p), vec(*q); L = np.linalg.norm(q - p); c = lambda v: p + (q - p) * v - vec(0, sag * 4 * v * (1 - v), 0)
    if size > 14:
        n = max(2, int(L / (size * 1.55)))
        for i in range(n):
            a, z = c(i / n), c((i + 1) / n); m = (a + z) / 2; t = (z - a) / np.linalg.norm(z - a); u = np.cross(t, (0, 1, 0) if abs(t[1]) < .9 else (0, 0, 1)); u /= np.linalg.norm(u); u = u if i % 2 else np.cross(t, u); b.tube([m + t * np.cos(x) * size + u * np.sin(x) * size * .55 for x in np.linspace(0, 2 * np.pi, 7)], size * .19, OLD, 4, up=np.cross(t, u), dens=.5)
        return b
    t = (q - p) / L; u = np.cross(t, (0, 1, 0) if abs(t[1]) < .9 else (0, 0, 1)); u /= np.linalg.norm(u); w = np.cross(t, u); n = 5 if sag else 1
    for d in (u, w): b.patch(lambda x, y, d=d: np.stack([c(k) for k in np.ravel(y)]).reshape(np.shape(y) + (3,)) + d * ((x - .5) * size * 1.15)[..., None], (size * 1.15, L), 'links', 1, n, two=True, wear=0, dens=1.1)
    return b
_P = {}
def prop(b, name, at, turn=0., k=1.5, dens=.55):
    """one of the objects there are already, as large as the Tor need it"""
    if name == 'barrow': return orebarrow(b, at, turn, k)
    if name not in _P: _P[name] = roster.make(name)
    M = b.M @ yaw(turn) * k; o = b.w(at)
    for c in _P[name].charts + [c.moved(np.eye(3), m['at']) for m in _P[name].movers for c in m['build'].charts]: c = c.moved(M, o); c.solid = None; c.dens = c.dens * dens * k ** .3; b.charts.append(c)
    return b
def orebarrow(b, at, turn, k):
    """the ready-made one has flowers in it"""
    w = Build(9); A = [(-17, 34, 26), (17, 34, 26), (17, 34, -24), (-17, 34, -24)]; B = [(-11, 14, 16), (11, 14, 16), (11, 14, -18), (-11, 14, -18)]; [w.four(A[i], A[(i + 1) % 4], B[(i + 1) % 4], B[i], PLATE, two=True, wear=.4) for i in range(4)]; w.flat((-11, 14, -18), (22, 0, 0), (0, 0, 34), PLATE, two=True, wear=.4)
    heap(w, 0, 0, 15, 11, 'oregravel', 30, 3); [w.beam((s * 13, 24, -52), (s * 11, 13, 30), 4, **T) for s in (-1, 1)]; [w.beam((s * 12, 20, -16), (s * 14, 0, -20), 4, **T) for s in (-1, 1)]; w.tube([(-3, 9, 34), (3, 9, 34)], 9, IRON, 9, up=(0, 1, 0), caps=(1, 1), cap=IRON)
    M = b.M @ yaw(turn) * k; o = b.w(at)
    for c in w.charts: c = c.moved(M, o); c.solid = None; b.charts.append(c)
    return b
def glow_(b, p, reach=130., power=1.3, col=FIRE): b.lamp(p, col, reach, power, False)
def fires(b, x, y, z, k=1.): [b.card((x + dx * k, y + h * k, z + dz * k), h * k, h * k, t, 'flame', wear=0, dens=.8) for h, t, dx, dz in ((40, 10, 0, 0), (30, 70, 9, 5), (34, 130, -8, -4))]
def brazier(b, x, y, z, s=1.):
    b.turned([(30 * s, y + 92 * s), (37 * s, y + 88 * s), (20 * s, y + 62 * s), (8 * s, y + 52 * s), (8 * s, y + 10 * s), (26 * s, y)], IRON, 9, (x, z), dens=.7); b.disc((x, y + 86 * s, z), (0, 1, 0), 31 * s, 'ember', wear=0); fires(b, x, y + 86 * s, z, 1.1 * s); glow_(b, (x, y + 125 * s, z), 190 * s, 2.); return b
def leaf(L, h, e):
    """half a door: a slab of stone in iron, and on it half a face. Its hinge is its origin; e: which side that's on. Both halves shut are one face"""
    w = Build(5); X = lambda t: -e * L * t; S = ('slabstone', dict(pal='slag')); k = h / 104; B = lambda a, b, d, hh, s, up=(0, 1, 0): w.beam((X(a[0]), a[1] * h, a[2]), (X(b[0]), b[1] * h, b[2]), d, hh, up, s, end=s, dens=1.)
    w.beam((X(.5), h, -3.5), (X(.5), 0, -3.5), L, 7, (0, 0, 1), S, end=S, dens=1.)
    for y in (.07, .93): B((0, y, 1.), (1, y, 1.), 3, 9 * k, OLD); [w.tube([(X(t), y * h, 4.6), (X(t), y * h, 2.2)], [.9, 2.6], IRON, 6, up=(0, 1, 0), dens=1.4, caps=(1, 0), cap=IRON) for t in (.15, .5, .85)]
    w.beam((X(.05), h * .9, 1), (X(.05), h * .1, 1), 5, 3, (0, 0, 1), OLD, end=OLD, dens=1.)
    demon.mask(w, X(1), h * .56, .8, L * .95, h * .335, L * .42, half=e, few=True, horns=0, dens=2.8, slit=k > 1.1)
    w.tube([(X(.74) + 6.5 * np.sin(a), h * .165 + 6.5 * np.cos(a), 5.4) for a in np.linspace(0, 6.2832, 11)], 1.3, OLD, 5, up=(0, 0, 1), dens=1.2)
    return w
def door_id(to): return 'door_' + to.replace('.', '_')
def entrance(b, x, y, z, w, h, to, cap=CAP):
    """a way in: the two halves of the door, black behind them, a lantern each side. Its place is kept in b.ways, what's bumped into in b.shut; b.leaf(...) puts the halves where they go"""
    J = 14
    for s in (-1, 1): b.beam((x + s * (w / 2 + 8), y + h, z + 1), (x + s * (w / 2 + 8), y, z + 1), 17, J + 8, (0, 0, 1), cap, end=cap, **K); lantern(b, (x + s * (w / 2 + 17), y + h + 2, z + 15), 7, .95, reach=80, power=1.)
    b.beam((x - w / 2 - 24, y + h + 10, z + 3), (x + w / 2 + 24, y + h + 10, z + 3), J + 14, 21, (0, 1, 0), cap, end=cap, **K); b.flat((x - w / 2, y + h, z + 4.5), (w, 0, 0), (0, -h, 0), 'black', wear=0, dens=.3); glow_(b, (x, y + 24, z + 38), 70, .8)
    b.box(x - w / 2 - 34, y, 0 if z < 60 else z - 40, x + w / 2 + 34, y + h + 34, z + 30); b.shut = b.boxes[-1]          # as far as the lanterns reach, or the camera backs into the shut door
    b.ways = getattr(b, 'ways', []) + [dict(to=to, at=b.w((x, y, z)), out=b.M @ vec(0, 0, 1), w=w, h=h)]
    for e in (-1, 1): b.leaf(leaf(w / 2 - .4, h - 1, e), (x + e * w / 2, y, z + 13.), to, e)
    return b
def door(b, x, y, z, w=64., h=104., v=0, cap=CAP, out=9.):
    """stone round it, iron in it, and light under it: nobody asks one in. Unless this is one of those one can go into (winding.INSIDE)"""
    if getattr(b, 'inside', None): to, b.inside = b.inside, None; return entrance(b, x, y, z, w, h, to, cap)
    for s in (-1, 1): b.beam((x + s * (w / 2 + 8), y + h, z + 1), (x + s * (w / 2 + 8), y, z + 1), 17, out + 8, (0, 0, 1), cap, end=cap, **K)
    b.beam((x - w / 2 - 24, y + h + 10, z + 3), (x + w / 2 + 24, y + h + 10, z + 3), out + 14, 21, (0, 1, 0), cap, end=cap, **K); b.flat((x - w / 2, y + h, z + 2.5), (w, 0, 0), (0, -h, 0), ('plate', dict(wide=w / 2, high=h / 3, hot_=.0, rust=.6 + .2 * v)), wear=.6)
    if v == 1: b.flat((x - w * .30, y + h * .82, z + 4), (w * .6, 0, 0), (0, -h * .24, 0), 'grille', wear=0)
    elif v == 2: b.beam((x - w / 2 + 3, y + h * .55, z + 6), (x + w / 2 - 3, y + h * .55, z + 6), 5, 11, (0, 1, 0), OLD, **K); b.flat((x - 9, y + h * .78, z + 4), (18, 0, 0), (0, -8, 0), 'grille', wear=0)
    else: b.tube([(x + 10 * np.sin(a) + w * .2, y + h * .46 + 10 * np.cos(a), z + 6) for a in np.linspace(0, 6.28, 9)], 1.8, OLD, 5, up=(0, 0, 1)); b.flat((x - w * .22, y + h * .84, z + 4), (w * .44, 0, 0), (0, -11, 0), 'grille', wear=0)
    b.flat((x - w / 2, y + 4, z + 4), (w, 0, 0), (0, -4, 0), 'bright', wear=0); glow_(b, (x, y + 20, z + 34), 70, .9)
def window(b, x, y, z, w=34., h=40., cap=CAP, kind=0):
    b.flat((x - w / 2, y + h, z + 2), (w, 0, 0), (0, -h, 0), ('grille', dict(gap=w / 4, bright=1.15)) if kind == 0 else ('grille', dict(gap=w / 3, bright=1.0)), wear=0); b.beam((x - w / 2 - 9, y - 5, z + 3), (x + w / 2 + 9, y - 5, z + 3), 14, 10, (0, 1, 0), cap, end=cap, **K); b.beam((x - w / 2 - 9, y + h + 6, z + 3), (x + w / 2 + 9, y + h + 6, z + 3), 17, 13, (0, 1, 0), cap, end=cap, **K); glow_(b, (x, y + h * .4, z + 30), 78, 1.)
def pipe(b, P, r): b.tube(P, r, OLD, 9, dens=.7, caps=(1, 0), cap='black'); [b.tube([vec(*p) + d * e for e in (-6, 6)], np.max(r) + 4, IRON, 9, dens=.6) for p, q in zip(P[1:], P) for d in [(vec(*q) - p) / np.linalg.norm(vec(*q) - p)]]; b.stacks = getattr(b, 'stacks', []) + [b.w(P[0])]
def spikes(b, P, h=26., r=5.): [b.tube([vec(*p) + [0, h, 0], p], [.6, r], IRON, 5, dens=.6) for p in P]
def cloth(b, x, y, z, w=52., h=120., col='#5c120c'): b.beam((x - w / 2 - 7, y, z), (x + w / 2 + 7, y, z), 5, **PITCH); b.flat((x - w / 2, y - 2, z + 1), (w, 0, 0), (0, -h, 5), ('warcloth', dict(col=col)), two=True, wear=.4)
def cut(b, v):
    """a face in the rock: the door is its mouth"""
    s = CAP; [b.wall((x0, 26), (x1, 26), 0, 250, WALLS[v], **K) for x0, x1 in ((-120, -86), (86, 120))]; [b.wall(p, q, 0, 250, WALLS[v], **K) for p, q in (((-86, 26), (-86, -30)), ((86, -30), (86, 26)), ((-120, -30), (-120, 26)), ((120, 26), (120, -30)))]
    b.wall((-86, 14), (86, 14), 0, 250, ('crag', dict(pal='dark')), **K); door(b, 0, 0, 14, 76, 118, v)
    demon.mask(b, 0, 153, 18, 110, 100, 56, of=s, rows=(0., .60), horns=0, fangs=(), k=.95, dens=1.3, back=22)
    for e in (-1, 1): glow_(b, (e * 50, 172, 74), 90, 1.3); tusk(b, (e * 50, 0, 30), 92 + 20 * v, 11, -e * .02, .10, 'bone'); tusk(b, (e * 88, 262, 36), 84 + 14 * v, 15, e * .5, .2, 'horn')
    b.beam((-134, 273, 5), (134, 273, 5), 70, 46, (0, 1, 0), s, end=s, **K); [b.beam((x - 16, 304, 5), (x + 16, 304, 5), 60, 18, (0, 1, 0), s, end=s, **K) for x in (-108, -36, 36, 108)]; v == 2 and [cloth(b, x, 246, 32, 26, 130) for x in (-104, 104)]
def slab(b, v):
    H, wl = W.SLAB_H[v], WALLS[(v + 1) % 3]; k = 8; A = [vec(-105, 0, 140), vec(105, 0, 140), vec(105, 0, -30), vec(-105, 0, -30)]; t = [vec(p[0] - np.sign(p[0]) * k, H, p[2] - (k if p[2] > 0 else -k)) for p in A]
    for i in range(4): b.four(t[i], t[(i + 1) % 4], A[(i + 1) % 4], A[i], wl, **K)
    b.beam((-126, H + 14, 66), (126, H + 14, 66), 192, 28, (0, 1, 0), CAP, end=CAP, **K); b.beam((-92, H + 40, 50), (92, H + 40, 50), 130, 24, (0, 1, 0), CAP2 if v == 1 else CAP, end=CAP, **K); z = lambda y: 140 - k * y / H
    door(b, -30, 0, z(50) - 1, 66, 108, v); window(b, 56, 62, z(80), 36, 44, kind=v % 2)
    if H > 180: window(b, -48, 142 if H < 240 else 152, z(160), 30, 36); window(b, 36, 142 if H < 240 else 152, z(160), 30, 36)
    [b.beam((e * 96, H + 6, 143), (e * 96, H - 40, 137), 16, 18, (0, 0, 1), OLD, **K) for e in (-1, 1)]; pipe(b, [(64, H + 150, 40), (64, H + 20, 40)], [15, 18])
    v == 0 and spikes(b, [(x, H + 28, 150) for x in np.linspace(-110, 110, 7)]); prop(b, ('keg', 'sacks', 'trough')[v], (-94 if v else 96, 0, 166), 20 * v, 1.3)
def drums(b, v):
    w2 = WALLS[(v + 2) % 3]; S = 14; b.lathe([(94, 130), (98, 0)], WALLS[v], S, (0, 78), **K); b.turned([(80, 134), (104, 132), (106, 118), (96, 114)], CAP, S, (0, 78), **K); b.lathe([(78, 240), (82, 130)], w2, S, (8, 70), **K); y = 240
    if v == 1: b.lathe([(66, 330), (70, 240)], WALLS[v], S, (0, 66), **K); b.turned([(60, 246), (88, 244), (88, 230), (78, 226)], CAP, S, (8, 70), **K); y = 330; window(b, 0, 262, 132, 28, 34)
    b.turned([(4, y + 34), (60, y + 26), (92, y), (92, y - 8), (74, y - 10)], ('plate', dict(wide=38.)), S, (8, 70), **K); [b.tube([(8 + np.sin(a) * 84, h, 70 + np.cos(a) * 84) for a in np.linspace(0, 6.2832, S + 1)], 4, OLD, 5, up=(0, 1, 0), dens=.6) for h in (166, 214)]
    door(b, 0, 0, 171, 62, 104, v); window(b, 8, 170, 148, 34, 36); q = b.M, b.at
    for a in (-52, 52): b.frame(b.w((np.sin(np.radians(a)) * 96, 0, 78 + np.cos(np.radians(a)) * 96)), 0, q[0] @ yaw(a)); window(b, 0, 58, 0, 28, 34, kind=1); b.frame(q[1], 0, q[0])
    pipe(b, [(-28, y + 120, 60), (-28, y + 10, 60)], [12, 14]); v == 2 and prop(b, 'weaponrack', (116, 0, 120), 60, 1.2)
def stilts(b, v):
    for x in (-95, 95):
        for z in (180, 368): b.beam((x, 160, z), (x, 0, z), 18, **PITCH); b.beam((x, 14, z), (x, 0, z), 30, 30, (1, 0, 0), CAP, end=CAP, **K)
        b.beam((x, 92, 180), (x, 150, 250), 10, **PITCH); b.beam((x, 20, 376), (x, 148, 470), 12, **PITCH); b.beam((x, 146, 162), (x, 146, 480), 14, 16, **PITCH)
    n = 12; [b.beam((-120 + b.r.uniform(-8, 2), 160, z), (120 + b.r.uniform(-2, 8), 160, z), 320 / n - 2.5, 8, (0, 1, 0), 'planks', dens=.7, pal='dark') for z in 160 + (np.arange(n) + .5) * 320 / n]
    p = ('planks', dict(pal='pitch' if v else 'dark', wide=17., nails=60.)); [b.wall(a, c, 164, 290, p, **K) for a, c in (((-105, 470), (105, 470)), ((105, 470), (105, 300)), ((105, 300), (-105, 300)), ((-105, 300), (-105, 470)))]; [b.beam((x, 292, z), (x, 164, z), 13, **PITCH) for x in (-105, 105) for z in (300, 470)]
    b.four((-128, 330, 392), (128, 330, 392), (128, 288, 500), (-128, 288, 500), ('plate', dict(wide=52., high=60.)), two=True, **K); b.four((128, 330, 392), (-128, 330, 392), (-128, 288, 272), (128, 288, 272), ('plate', dict(wide=52., high=60.)), two=True, **K); [b.flat((e * 104, 326, 392 + 90), (0, 0, -180), (0, -36, 0), p, [[(90, 0), (180, 36), (0, 36)]], two=True, **K) for e in (-1, 1)]
    q = b.M, b.at; b.frame(b.w((0, 164, 300)), 0, q[0] @ yaw(180)); door(b, 0, 0, 0, 58, 92, v); b.frame(q[0] @ vec(0, 164, 470) + q[1], 0, q[0]); window(b, -40, 40, 0, 40, 44, kind=1); window(b, 44, 40, 0, 40, 44, kind=1); b.frame(q[1], 0, q[0])
    b.frame(q[0] @ vec(0, 0, 160) + q[1], 0, q[0] @ yaw(180)); ladder(b, 0, 3, 0, 164, 40); b.frame(q[1], 0, q[0]); lantern(b, (84, 150, 240), 16, 2.2, reach=150, power=1.4); pipe(b, [(70, 400, 400), (70, 310, 400)], [10, 11]); [chain(b, (x, 288, 480), (x, 176, 480), 8) for x in (-114, 114)]
def cage(b, v):
    z0, z1 = 460, 640; b.beam((0, -7, z0), (0, -7, z1), 180, 14, (0, 1, 0), ('planks', dict(pal='pitch')), end=OLD, **K); b.beam((0, -5, 372), (0, -5, z0 + 2), 68, 10, (0, 1, 0), 'planks', dens=.7)
    for x in (-86, 86):
        for z in (z0 + 4, z1 - 4): b.beam((x, 140, z), (x, -16, z), 11, skin=OLD, **K)
        [b.beam((x, y, z0 + 4), (x, y, z1 - 4), 7, skin=OLD, **K) for y in (4, 58, 126)]; [b.beam((x, 126, z), (x, 0, z), 4, skin=IRON, **K) for z in np.arange(z0 + 26, z1 - 8, 22)]
    [b.beam((-86, y, z1 - 4), (86, y, z1 - 4), 7, skin=OLD, **K) for y in (4, 58, 126)]; [b.beam((x, 126, z1 - 4), (x, 0, z1 - 4), 4, skin=IRON, **K) for x in np.arange(-66, 76, 22)]
    b.four((-104, 146, 550), (104, 146, 550), (104, 128, z1 + 14), (-104, 128, z1 + 14), 'plate', two=True, **K); b.four((104, 146, 550), (-104, 146, 550), (-104, 128, z0 - 14), (104, 128, z0 - 14), 'plate', two=True, **K); b.turned([(18, 62), (24, 60), (26, 20), (22, 0)], ('plate', dict(wide=30., high=40., hot_=.5)), 9, (44, z1 - 50), **K); pipe(b, [(44, 214, z1 - 50), (44, 62, z1 - 50)], [7, 8]); glow_(b, (30, 50, z1 - 90), 120, 1.6); b.disc((44, 62, z1 - 50), (0, 1, 0), 17, 'ember', wear=0)
    b.beam((-60, 14, 596), (-60, 14, 500), 50, 16, (0, 1, 0), ('cloth', dict(cols=('#4a3a2c', '#5c4434'), dirt=.9)), **K); b.beam((0, 370, -40), (0, 370, 576), 30, 32, **PITCH); b.beam((0, 250, 4), (0, 358, 190), 20, **PITCH)
    for x in (-84, 84): chain(b, (0, 356, 550), (x, 146, z0 + 8), 13); chain(b, (0, 356, 550), (x, 146, z1 - 8), 13)
    b.tube([(-24, 370, 550), (24, 370, 550)], 26, OLD, 10, caps=(1, 1), cap=OLD, dens=.6); v and cloth(b, 0, 126, z1 + 4, 60, 100)
def boiler(b, v):
    b.tube([(-140, 96, 88), (140, 96, 88)], 92, ('plate', dict(wide=54., high=70., rust=.8, hot_=.25 * (v == 1))), 14, up=(0, 1, 0), caps=(0, 0), dens=.8)
    for e in (-1, 1): b.tube([(e * (140 + d), 96, 88) for d, _ in ((0, 0), (14, 0), (26, 0))][:: 1], [92, 78, 30], 'plate', 14, up=(0, 1, 0), dens=.7) if e > 0 else b.tube([(-166, 96, 88), (-154, 96, 88), (-140, 96, 88)], [30, 78, 92], 'plate', 14, up=(0, 1, 0), dens=.7); b.disc((e * 166, 96, 88), (e, 0, 0), 30, 'grille', up=(0, 1, 0), wear=0); glow_(b, (e * 190, 96, 88), 90, 1.)
    for x in (-104, -40, 40, 104): b.tube([(x, 96 + 95 * np.cos(a), 88 + 95 * np.sin(a)) for a in np.linspace(0, 6.2832, 15)], 5, OLD, 5, up=(1, 0, 0), dens=.6)
    for x in (-104, 104): block(b, x - 16, x + 16, 6, 170, 0, 62, COAL, top=CAP, solid=None)
    b.beam((0, 118, 164), (0, 0, 164), 104, 32, (0, 0, 1), PLATE, end=OLD, **K); door(b, 0, 0, 179, 60, 100, v, OLD); pipe(b, [(86, 340, 88), (86, 180, 88)], [18, 20]); b.tube([(-70, 290, 30), (-70, 215, 60), (-70, 180, 88)], [10, 10, 12], OLD, 8, dens=.6); [b.disc((x, 136, 176), (0, .4, 1), 15, 'grille', up=(0, 1, 0), wear=0) for x in (-78, 78)]; glow_(b, (0, 130, 210), 110, .9)
def wheel_(b, v):
    wl = WALLS[v]; block(b, -120, 40, -30, 140, 0, 230, wl, solid=None); b.beam((-134, 242, 64), (54, 242, 64), 188, 24, (0, 1, 0), CAP, end=CAP, **K); door(b, -44, 0, 140, 64, 104, v); window(b, -44, 156, 140, 40, 40); b.tube([(30, 196, 96), (116, 196, 96)], 15, OLD, 9, up=(0, 1, 0), caps=(1, 1), cap=OLD, dens=.6); b.beam((40, 170, 96), (76, 170, 96), 50, 30, (0, 1, 0), CAP, end=CAP, **K)
    w = Build(8); a = np.linspace(0, 2 * np.pi, 13); p = lambda t, r, z: vec(np.cos(t) * r, np.sin(t) * r, z)
    for z in (-13, 13): w.tube([p(t, 160, z) for t in a], 11, OLD, 5, up=(0, 0, 1), dens=.6); [w.beam(p(t, 12, z), p(t, 158, z), 13, **PITCH) for t in a[:-1:2]]
    [w.beam(p(t + .26, 164, -26), p(t + .26, 164, 26), 30, 8, p(t + .26, 1, 0), 'planks', dens=.6) for t in a[:-1]]; w.disc((0, 0, 20), (0, 0, 1), 26, IRON, dens=.7); w.disc((0, 0, -20), (0, 0, -1), 26, IRON, dens=.7); w.tube([(0, 0, -20), (0, 0, 20)], 26, OLD, 10, dens=.6); moves(b, w, (92, 196, 96), 90, 'spin', speed=9 - 5 * v); pipe(b, [(-90, 330, 30), (-90, 250, 30)], [16, 18])
def store(b, v):
    wl = WALLS[(v + 1) % 3]; k = 10; H = 400; A = [vec(-100, 0, 150), vec(100, 0, 150), vec(100, 0, -30), vec(-100, 0, -30)]; t = [vec(p[0] - np.sign(p[0]) * k, H, p[2] - (k if p[2] > 0 else -k)) for p in A]
    for i in range(4): b.four(t[i], t[(i + 1) % 4], A[(i + 1) % 4], A[i], wl, **K)
    b.beam((-114, 412, 66), (114, 412, 66), 192, 24, (0, 1, 0), CAP, end=CAP, **K); spikes(b, [(x, 424, 152) for x in np.linspace(-100, 100, 6)]); z = lambda y: 150 - k * y / H
    for i in range(3): door(b, 0, 130 * i, z(130 * i + 50) - 1, 68, 90, (v + i) % 3); [window(b, e * 68, 130 * i + 36, z(130 * i + 50), 20, 42) for e in (-1, 1)]
    for i in (1, 2):
        y = 130 * i; b.beam((-50, y - 5, 166), (50, y - 5, 166), 44, 10, (0, 1, 0), 'planks', dens=.7); [b.beam((x, y - 46, 144), (x, y - 10, 182), 8, **PITCH) for x in (-40, 40)]; b.beam((61, y + 109, 120), (61, y + 109, 222), 11, 12, **PITCH); chain(b, (61, y + 104, 214), (61, y + 40, 214), 7)
        i == 1 and b.beam((61, y + 34, 194), (61, y + 34, 234), 40, 30, (0, 1, 0), COAL, end=COAL, **K)
    prop(b, ('sacks', 'keg', 'barrow')[v], (-82, 0, 186), 30, 1.3)
def barracks(b, v):
    wl = WALLS[v]; block(b, -205, 205, -40, 130, 0, 124, wl, solid=None); b.beam((-220, 135, 55), (220, 135, 55), 190, 22, (0, 1, 0), CAP, end=CAP, **K); [b.beam((x - 14, 156, 138), (x + 14, 156, 138), 24, 22, (0, 1, 0), CAP, end=CAP, **K) for x in np.linspace(-196, 196, 8)]; [door(b, x, 0, 130, 60, 92, v) for x in (-130, 130)]
    for x in (-60, 0, 60): b.disc((x, 66, 134), (0, 0, 1), 26, 'plate', sides=8, up=(0, 1, 0), **K); b.tube([(x, 66, 146), (x, 66, 133)], [2, 9], OLD, 7, up=(0, 1, 0), dens=.7); [b.beam((x - 28 * e, 98, 136), (x + 28 * e, 34, 136), 4, 3, (0, 0, 1), IRON, **K) for e in (-1, 1)]
    [cloth(b, x, 122, 136, 34, 104) for x in (-186, 186)]; prop(b, 'weaponrack', (-42, 0, 168), 0, 1.3); prop(b, 'grindstone', (60, 0, 164), 0, 1.25, .35) if v else prop(b, 'grindstone', (56, 0, 172), 30, 1.8)
def kiln(b, v):
    wl = (BURNT, COAL, BURNT)[v]; b.lathe([(84, 120), (104, 0)], wl, 14, (0, 86), **K); b.lathe([(40, 250), (62, 190), (84, 120)], ('plate', dict(hot_=.45)) if v == 1 else wl, 14, (0, 86), **K); b.turned([(30, 262), (48, 258), (48, 244), (40, 240)], CAP, 14, (0, 86), **K); b.disc((0, 256, 86), (0, 1, 0), 32, 'melt', sides=12, wear=0); fires(b, 0, 250, 86, 1.8); glow_(b, (0, 300, 90), 260, 2.2)
    b.flat((-36, 76, 194), (72, 0, 0), (0, -62, 4), 'hearth', wear=0); fires(b, 0, 16, 196, .9); b.beam((-54, 7, 180), (54, 7, 180), 44, 14, (0, 1, 0), CAP, end=CAP, **K); b.beam((-56, 84, 176), (56, 84, 176), 46, 20, (0, 1, 0), CAP, end=CAP, **K); [b.beam((e * 46, 76, 178), (e * 46, 14, 178), 20, 42, (0, 0, 1), CAP, end=CAP, **K) for e in (-1, 1)]; glow_(b, (0, 40, 232), 190, 2.3); [b.tube([(np.sin(a) * r, y, 86 + np.cos(a) * r) for a in np.linspace(0, 6.2832, 15)], 5, OLD, 5, up=(0, 1, 0), dens=.6) for y, r in ((118, 87), (180, 68))]
    heap(b, 104 if v else -104, 150, 34, 26, 'coal')
def heap(b, x, z, r, h, skin='coal', y=0., seed=3): b.patch(lambda u, v: (lambda a, q: np.stack([x + np.sin(a) * r * q, y + h * (1 - q ** 1.5) + 4 * noise(np.stack([np.sin(a) * q * 3, np.cos(a) * q * 3, 0 * q + seed + x], -1), 1., 2, 3) - 3 * (q > .98), z + np.cos(a) * r * q], -1))(-np.pi + 2 * np.pi * u, .001 + .999 * v), (4.4 * r, r * 1.2), skin, 14, 5, wear=0)
def scaf(b, v):
    for i, z1 in enumerate((116, 64)):
        y = 150 * (i + 1); m = max(2, int((z1 - 4) / 20)); [b.beam((-134 + b.r.uniform(-14, 6), y - 5, z), (134 + b.r.uniform(-6, 14), y - 5, z), (z1 - 4) / m - 2, 9, (0, 1, 0), 'planks', dens=.7, pal=('dark', 'old', 'oak')[(j + i) % 3]) for j, z in enumerate(4 + (np.arange(m) + .5) * (z1 - 4) / m)]; [b.beam((-140, y - 14, z), (140, y - 14, z), 9, **T) for z in (12, z1 - 6)]
    for x in (-124, 0, 124): b.beam((x + b.r.uniform(-5, 5), 330 + b.r.uniform(0, 60), 107), (x, 0, 107), 14, **T); b.beam((x + b.r.uniform(-5, 5), 330, 14), (x, 0, 14), 11, **T); [b.tube([(x, y, 98), (x, y + 9, 116)], 4, 'rope', 5) for y in (134, 284)]
    b.beam((-124, 12, 112), (0, 140, 112), 8, **T); b.beam((124, 162, 112), (0, 290, 112), 8, **T); ladder(b, 70, 116, 0, 150, 40); ladder(b, -60, 64, 150, 300, 40); lantern(b, (-96, 290, 60), 18, 2.4, reach=170, power=1.5); lantern(b, (110, 140, 90), 14, 2.2, reach=160, power=1.5)
    heap(b, -70, 60, 44, 26, 'rubble', 0, v); b.beam((40, 158, 30), (84, 158, 44), 30, 26, (0, 1, 0), COAL, end=COAL, **K); v and cloth(b, 60, 286, 118, 60, 110, '#4a1c10')
def yard(b, v):
    block(b, -116, 4, -10, 76, 0, 62, WALLS[v], solid=None); b.flat((-106, 62.5, 0), (100, 0, 0), (0, 0, 66), 'ember', wear=0); fires(b, -72, 62, 34, 1.3); fires(b, -38, 62, 30, 1.); glow_(b, (-56, 100, 70), 330, 3.2)
    a = [(-124, 150, 70), (12, 150, 70), (12, 150, -10), (-124, 150, -10)]; t = [(-100, 270, 46), (-12, 270, 46), (-12, 270, 10), (-100, 270, 10)]; [b.four(t[i], t[(i + 1) % 4], a[(i + 1) % 4], a[i], PLATE, two=True, **K) for i in range(3)]; [b.beam((x, 150, 68), (x, 62, 72), 12, skin=OLD, **K) for x in (-118, 6)]; pipe(b, [(-56, 400, 26), (-56, 262, 26)], [20, 26])
    prop(b, 'anvil', (67, 0, 100), 90 if v else 60, 1.55, .8); b.beam((52, 55, 100), (86, 55, 100), 7, 5, (0, 1, 0), 'bright', end='bright', wear=0); glow_(b, (68, 76, 104), 70, 1.1)
    if v == 2: hammer(b, 82, 24, 34)
    else: block(b, 40, 124, 4, 44, 0, 34, COAL, solid=None); b.flat((46, 30, 9), (72, 0, 0), (0, 0, 30), 'water', pal=('#0c0c0e', '#1c1f24', '#3a3c40', '#6c5c4c', '#c49060'), wear=0); b.beam((100, 200, 6), (30, 200, 6), 8, **PITCH)
    for i, x in enumerate((36, 52, 70, 90) if v < 2 else ()): b.tube([(x, 196, 10), (x, 146 - 8 * (i % 2), 10)], 2.2, 'timber' if i % 2 else IRON, 5); i % 2 and b.beam((x - 13, 140, 11), (x + 13, 140, 11), 14, 15, (0, 1, 0), IRON, **K)
    heap(b, -100, 116, 30, 20, 'coal', 0, v)
def hammer(b, x, z, h, late=0.):
    """as heavy as a house, let fall on something hot"""
    block(b, x - 42, x + 42, z - 20, z + 20, 0, h, CAP, top=CAP, solid=None); [b.beam((x + e * 40, 290, z), (x + e * 40, 0, z), 18, 24, (0, 0, 1), **PITCH) for e in (-1, 1)]; b.beam((x - 62, 296, z), (x + 62, 296, z), 34, 26, (0, 1, 0), CAP, end=CAP, **K); b.beam((x - 20, h + 5, z), (x + 20, h + 5, z), 13, 9, (0, 1, 0), 'bright', end='bright', wear=0); glow_(b, (x, h + 30, z + 34), 120, 1.7)
    w = Build(4); w.beam((-27, 36, 0), (27, 36, 0), 36, 54, (0, 1, 0), PLATE, end=PLATE, **K); w.beam((-31, 14, 0), (31, 14, 0), 40, 9, (0, 1, 0), OLD, end=OLD, **K); w.beam((0, 130, 0), (0, 60, 0), 13, skin=OLD, **K); moves(b, w, (x, h + 1, z), 0, 'pound', lift=118, rests=.7 + .17 * (b.r.integers(9)), late=float(b.r.uniform(0, 2)))
def crane_(b, v):
    block(b, -60, 60, 0, 60, 0, 60, WALLS[v], top=CAP, solid=None); b.beam((0, 340, 116), (0, 0, 116), 34, **PITCH); [b.beam((x, 0, z), (0, 160, 116), 14, **PITCH) for x, z in ((74, 80), (-74, 80), (0, 8))]; e = vec(0, 440, 560); b.beam((0, 300, -10), e, 26, 30, **PITCH); b.tube([(0, 300, -8), (0, 452, 116), e], 3.4, 'rope', 5); b.beam((0, 456, 116), (0, 336, 116), 18, **PITCH); b.beam((-44, 292, 2), (44, 292, 2), 60, 60, (0, 1, 0), COAL, end=COAL, **K); [b.tube([(0, 150 + d, 116), (0, 170 + d, 116)], 23, OLD, 9, dens=.6) for d in (0, 130)]
    y = 440 - (300, 210, 380)[v]; chain(b, e, (0, y + 46, 560), 13)
    if v == 0: b.beam((-52, y + 8, 560), (52, y + 8, 560), 74, 56, (0, 1, 0), COAL, end=COAL, **K); chain(b, (0, y + 50, 560), (-50, y + 34, 560), 9); chain(b, (0, y + 50, 560), (50, y + 34, 560), 9)
    else: b.turned([(40, y + 4), (50, y), (46, y - 50), (22, y - 76), (1, y - 80)], PLATE, 11, (0, 560), **K); b.disc((0, y - 4, 560), (0, 1, 0), 44, 'melt' if v == 1 else 'coal', sides=11, wear=0); [chain(b, (0, y + 50, 560), (x, y + 2, 560), 8) for x in (-42, 42)]; v == 1 and glow_(b, (0, y + 60, 560), 260, 2.2)
def pile(b, v):
    heap(b, 0, 44, 92, 60, ('coal', 'oregravel', 'coal')[v], 0, v); heap(b, 44, 70, 50, 34, ('coal', 'oregravel', ('coal', dict(live=.6)))[v], 0, v + 5); prop(b, 'barrow', (-66, 0, 120), 150, 1.5); b.tube([(20, 92, 66), (34, 34, 58)], 2.4, 'timber', 5); b.flat((8, 118, 70), (24, 0, 0), (4, -28, -2), 'plate', two=True, **K); v == 2 and glow_(b, (44, 60, 80), 150, 1.5)
    prop(b, 'keg', (84, 0, 112), 0, 1.4)
KINDS = dict(cut=cut, slab=slab, drums=drums, stilts=stilts, cage=cage, boiler=boiler, wheel=wheel_, store=store, barracks=barracks, kiln=kiln, scaf=scaf, yard=yard, crane=crane_, pile=pile)
