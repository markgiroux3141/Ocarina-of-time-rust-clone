"""What objects are put together from. A Thing is a Build (buildings/form.py) for what's small: finer pictures, less dirt, and shapes furniture needs.
It stands on y = 0 about the middle of its foot, its front to +z. What hangs on a wall has its back at z = 0, what hangs from a ceiling starts at y = 0 and goes down."""
from buildings.great import *
from buildings.rooms import cupboard, cushion as cushion_
from objects import skins3
from land import noise
GOLD = ('#4a3410', '#8a6420', '#c49a3c', '#e8c868', '#fff0b0'); IRON = ('metal', dict(pal='black', shine=.6)); BRASS = ('metal', {}); WAX = ('candlewax', {}); FIRE = (1., .60, .28)
CHILD, ADULT = 44, 62        # how high Link is
class Thing(Build):
    fine, wear = 2.4, .35
    def __init__(s, seed=1, fine=None, wear=None): super().__init__(seed); s.fine = fine or s.fine; s.wear = s.wear if wear is None else wear
    def add(s, c):
        c = c.moved(s.M, s.at); c.dens = c.dens * s.fine * (1.8 if c.skin == 'carved' and min(c.size) < 9 or isinstance(c.skin, tuple) and c.skin[0] == 'carved' and min(c.size) < 9 else 1); c.wear = s.wear if c.wear == 1. else c.wear; s.charts.append(c); return s
    # ---- plain shapes. x, z: its middle, y: its foot
    def bx(s, x, y, z, w, h, d, skin='timber', end=None, solid=None, rot=0., **k):
        """a box, the grain along its longest side. rot: turned about its own middle"""
        M, o = s.M, s.at; s.frame(s.w((x, y, z)), 0, M @ yaw(rot)); m = np.argmax((w, h, d)); wood = (skin if isinstance(skin, str) else skin[0]) == 'timber'; a, b = ((h, d), (w, d), (w, h))[m]
        e = end or ('sawn' if wood and max(a, b) < 2.2 * min(a, b) else skin); q = (((-w / 2, h / 2, 0), (w / 2, h / 2, 0), d, h, (0, 1, 0)), ((0, h, 0), (0, 0, 0), w, d, (0, 0, 1)), ((0, h / 2, -d / 2), (0, h / 2, d / 2), w, h, (0, 1, 0)))[m]; s.beam(*q[:4], q[4], skin, end=e, **k); solid and s.box(-w / 2, 0, -d / 2, w / 2, h, d / 2, solid if isinstance(solid, str) else 'wood'); s.at, s.M = o, M; return s
    def rod(s, p, q, r=.8, skin='timber', sides=7, caps=(1, 1), cap=None, **k): r = r if np.ndim(r) else (r, r); return s.tube([p, q], r, skin, sides, up=(0, 0, 1) if abs(unit(vec(*q) - vec(*p))[2]) < .9 else (0, 1, 0), caps=caps, cap=cap or ('sawn' if skin == 'timber' else skin), **k)
    def pipe(s, P, r, skin='timber', sides=8, smooth=3, caps=(1, 1), cap=None, up=(0, 0, 1), **k):
        """through these points in a curve"""
        P = np.array(P, float); r = np.broadcast_to(np.asarray(r, float), (len(P),)); t = np.arange(len(P)); T = np.linspace(0, len(P) - 1, (len(P) - 1) * smooth + 1)
        if smooth > 1 and len(P) > 2: from scipy.interpolate import PchipInterpolator, CubicSpline; P, r = CubicSpline(t, P)(T), PchipInterpolator(t, r)(T)
        return s.tube(P, r, skin, sides, up=up, caps=caps, cap=cap or ('sawn' if skin == 'timber' else skin), **k)
    def cyl(s, x, y, z, r, h, skin='timber', top=None, sides=12, r1=None, under=False, **k):
        s.lathe([(r1 or r, y + h), (r, y)], skin, sides, (x, z), **k); top is not False and s.disc((x, y + h, z), (0, 1, 0), r1 or r, top or ('sawn' if skin == 'timber' else skin), sides=sides); under and s.disc((x, y, z), (0, -1, 0), r, top or skin, sides=sides); return s
    def turn(s, x, z, prof, skin='timber', sides=10, **k): return s.turned(prof, skin, sides, (x, z), **k)
    def leg(s, x, z, h, r=2.4, y=0., skin='timber', sides=8, **k):
        """turned on a lathe"""
        return s.turned([(a * r, y + b * h) for a, b in ((1, 1), (1, .86), (.6, .83), (1.15, .77), (.6, .71), (.75, .62), (1.05, .40), (.7, .20), (.55, .16), (1.1, .11), (1.1, .05), (.7, 0))], skin, sides, (x, z), **k)
    def ball(s, x, y, z, r, skin, squash=1., sides=12, n=7, **k): return blob(s, (x, y, z), r, skin, squash, sides, n, lo=np.pi - .03, **k)
    def hoop(s, c, r, t, skin=IRON, axis='y', sides=5, n=18, r2=None, **k):
        """a ring that thick, about that axis"""
        a = np.linspace(0, 2 * np.pi, n + 1); r2 = r2 or r; f = dict(y=lambda q: (np.sin(q) * r, 0, np.cos(q) * r2), z=lambda q: (np.sin(q) * r, np.cos(q) * r2, 0), x=lambda q: (0, np.cos(q) * r, np.sin(q) * r2))[axis]; return s.tube([vec(*c) + f(q) for q in a], t, skin, sides, up=dict(y=(0, 1, 0), z=(0, 0, 1), x=(1, 0, 0))[axis], **k)
    def puff(s, x, y, z, w, h, d, skin, p=3.2, q=2.2, nu=16, nv=8, rot=0., tip=0., **k):
        """a cushion: y is its foot"""
        f = lambda c, e: np.sign(c) * np.abs(c) ** (2 / e); R = yaw(rot); t = np.radians(tip); R = R @ np.array([[1, 0, 0], [0, np.cos(t), -np.sin(t)], [0, np.sin(t), np.cos(t)]])
        def P(u, v): a = np.radians(-180 + 360 * u); b = np.pi * (.0005 + .999 * v); r = f(np.sin(b), q); return np.stack([w / 2 * r * f(np.sin(a), p), h / 2 * f(np.cos(b), q), d / 2 * r * f(np.cos(a), p)], -1) @ R.T + vec(x, y + h / 2, z)
        return s.patch(P, (2 * (w + d) * .9, h + min(w, d) * .8), skin, nu, nv, **k)
    def sheet(s, f, w, d, skin, nu=8, nv=6, two=False, **k):
        """cloth laid over something: f(x, z) gives its height; w, d its size"""
        s.patch(lambda u, v: np.stack([(u - .5) * w, f((u - .5) * w, (v - .5) * d), (v - .5) * d], -1), (w, d), skin, nu, nv, **k); return s
    def oval(s, c, w, h, skin, turn=0., tip=0., n=16, **k):
        """a flat oval, upright, its face to +z"""
        M, o = s.M, s.at; t = np.radians(tip); s.frame(s.w(c), 0, M @ yaw(turn) @ np.array([[1, 0, 0], [0, np.cos(t), -np.sin(t)], [0, np.sin(t), np.cos(t)]])); a = np.linspace(0, 2 * np.pi, n + 1)[:-1]; s.flat((-w / 2, h / 2, 0), (w, 0, 0), (0, -h, 0), skin, [[(w / 2 * (1 + np.sin(q)), h / 2 * (1 - np.cos(q))) for q in a]], **k); return s.frame(o, 0, M)
    def at_(s, p, turn=0., tip=0., roll=0.):
        """from here on everything stands there. Give what it returns to back()"""
        keep = s.M, s.at; t, r = np.radians(tip), np.radians(roll); s.frame(s.w(p), 0, s.M @ yaw(turn) @ np.array([[1, 0, 0], [0, np.cos(t), -np.sin(t)], [0, np.sin(t), np.cos(t)]]) @ np.array([[np.cos(r), np.sin(r), 0], [-np.sin(r), np.cos(r), 0], [0, 0, 1]])); return keep
    def back(s, keep): s.M, s.at = keep; return s
    def part(s, id_, at, script, settings=None, **values):
        """a piece that moves, about the point at; gives the Thing to build it with"""
        t = Thing(s.seed + 7 + len(s.movers), s.fine, s.wear); s.mover(id_, t, at, script, **values); s.movers[-1]['settings'] = settings or {}; return t
    def flame(s, x, y, z, k=1., col=FIRE, reach=80., lamp=True, power=.7):
        [s.card((x, y + 8.5 * k, z), 5 * k, 8.5 * k, t, 'flame', wear=0, dens=1.3 if k < 2 else .8) for t in (20, 110)]; return s.lamp((x, y + 10 * k, z), col, reach, power, lamp) if reach else s
    def candle(s, x, y, z, h=8., r=1.5, lamp=True, lit=True, drips=True, **k):
        s.lathe([(r * .9, y + h), (r, y + h * .7), (r * 1.08, y)], WAX, 8, (x, z), wear=0); s.disc((x, y + h, z), (0, 1, 0), r * .9, WAX, sides=8, wear=0); drips and s.turned([(r * 1.1, y + 1.2), (r * 1.7, y + .5), (r * 1.9, y)], WAX, 8, (x, z), wear=0); return s.flame(x, y + h, z, max(.6, r * .55), lamp=lamp, **k) if lit else s
def studs(b, P, r=.8, skin=BRASS, n=(0, 0, 1)):
    """nail heads"""
    n = unit(n); [b.tube([np.array(p) + n * r * .7, np.array(p) + n * r * .3, p], [r * .25, r * .8, r], skin, 6, up=(0, 1, 0) if abs(n[1]) < .9 else (0, 0, 1), wear=0) for p in P]; return b
BOOKS = ('#6a2420', '#24405a', '#2e4a2c', '#6a4a20', '#4a2c4e', '#7a6a4a', '#1c1c22', '#8a5a2a', '#3a5a58', '#8c2c3c')
def book(b, x, y, z, w, h, d, col=None, trim=None, solid=None):
    """standing, its back to +z; x: its middle"""
    col = col or BOOKS[int(b.r.integers(len(BOOKS)))]; k = ('spine', dict(col=col, trim=trim or ('#d8b050', '#c8c0a8', '#d8b050', '#8a7040')[int(b.r.integers(4))], bands=int(b.r.integers(2, 4)))); c = ('leather', dict(col=col, seam=False)); sd = b.r.uniform(0, 1000)
    b.flat((x - w / 2, y + h, z), (w, 0, 0), (0, -h, 0), k, seed=sd); [b.flat((x + e * w / 2, y + h, z if e > 0 else z - d), (0, 0, -d * e), (0, -h, 0), c, dens=.7) for e in (-1, 1)]; b.flat((x - w / 2 + .3, y + h - .5, z - d), (w - .6, 0, 0), (0, 0, d - .4), 'pages', dens=.8); return b
def books(b, x0, x1, y, z, h=16., d=11., full=1., gone=.06, lean=.12):
    """a row of them from x0 to x1, some gone, some fallen against the next"""
    x = x0; r = b.r
    while x < x0 + (x1 - x0) * full:
        w = r.uniform(2.2, 5.2); hh = h * r.uniform(.66, .97)
        if x + w > x1: break
        q = r.uniform()
        if q < gone: x += w * 1.6; continue
        if q > 1 - lean and x + w + hh * .3 < x1: t = r.uniform(10, 17); k = b.at_((x + w * np.cos(np.radians(t)) + hh * np.sin(np.radians(t)), y, z), 0, 0, -t); b; b.back(k); k = b.at_((x, y, z), 0, 0, 0); book(b, w / 2, 0, -r.uniform(0, 1.5), w, hh, d * r.uniform(.8, .95)); b.back(k); x += w + .1; continue
        book(b, x + w / 2, y, z - r.uniform(0, 1.8), w, hh, d * r.uniform(.8, .95)); x += w + .08
    return b
def pile(b, x, y, z, n=4, w=14., d=10., turn=0.):
    """books lying on each other; gives how high it is"""
    for i in range(n):
        h = b.r.uniform(2., 4.); s = b.r.uniform(.8, 1.05); c = BOOKS[int(b.r.integers(len(BOOKS)))]; W, D = w * s, d * s; k = b.at_((x + b.r.uniform(-1, 1), y, z + b.r.uniform(-1, 1)), turn + b.r.uniform(-24, 24)); L = ('leather', dict(col=c)); b.flat((-W / 2, h, -D / 2), (W, 0, 0), (0, 0, D), L); b.flat((-W / 2, h, D / 2), (W, 0, 0), (0, -h, 0), ('leather', dict(col=c, seam=False)))
        [b.flat((e * (W / 2 - .3), h - .5, D / 2 if e > 0 else -D / 2), (0, 0, -D * e), (0, 1 - h, 0), 'pages') for e in (-1, 1)]; b.flat((W / 2, h - .5, -D / 2 + .3), (-W, 0, 0), (0, 1 - h, 0), 'pages'); [b.bx(0, q, 0, W, .5, D, ('leather', dict(col=c, seam=False))) for q in (0, h - .5)]; b.back(k); y += h
    return y
def bottle(b, x, y, z, s=1., col='#3a8a6a', kind=0, fill=.62, glow=.15, cork=True):
    P = (((1.3, 11), (1.3, 7.6), (3.2, 5.6), (3.4, .6), (2.9, 0)), ((1.1, 10), (1.2, 7), (4.2, 3.4), (3.6, .9), (2.2, 0)), ((2.6, 7.4), (2.4, 6.6), (3.4, 5.6), (3.6, .8), (3, 0)), ((1., 14), (1.1, 8), (2.2, 6), (2.3, .5), (2, 0)), ((1.2, 9), (1.2, 7), (4.0, 1.2), (3.6, 0)))[kind % 5]; b.turned([(a * s, y + h * s) for a, h in P], ('glass', dict(col=col, fill=fill, glow=glow)), 9, (x, z), wear=0, dens=1.5); r, h = P[0]
    b.turned([(r * s * 1.35, y + h * s), (r * s * 1.35, y + (h - .9) * s)], ('glass', dict(col=col, fill=0)), 8, (x, z), wear=0); cork and b.cyl(x, y + h * s, z, r * s * .85, 1.6 * s, ('sawn', {}), sides=7, wear=0); return b
def plate(b, x, y, z, r=5., skin='clay', **k): b.turned([(r * .6, y + .5), (r * .7, y + .6), (r, y + 1.5), (r * .96, y + 1.2), (r * .55, y)], skin, 12, (x, z), **k); return b.disc((x, y + .55, z), (0, 1, 0), r * .72, skin, sides=12, **k)
def cup(b, x, y, z, s=1., skin='clay', drink='#5a2410', handle=True, **k):
    b.turned([(1.5 * s, y + 4 * s), (1.9 * s, y + 4.4 * s), (2 * s, y + 3.6 * s), (1.8 * s, y + .8 * s), (1.5 * s, y)], skin, 9, (x, z), **k); b.disc((x, y + 3.7 * s, z), (0, 1, 0), 1.8 * s, ('fruit', dict(col=drink, to=drink)), sides=9); handle and b.hoop((x + 2.4 * s, y + 2.3 * s, z), 1.2 * s, .35 * s, skin, 'z', 4, 8, **k); return b
def goblet(b, x, y, z, s=1., skin=('metal', dict(pal='gold')), drink='#5c0e1c'): b.turned([(1.8 * s, y + 7 * s), (2.1 * s, y + 7.4 * s), (2.2 * s, y + 5.6 * s), (1.2 * s, y + 4 * s), (.45 * s, y + 3.4 * s), (.45 * s, y + 1.2 * s), (1.7 * s, y + .3 * s), (1.7 * s, y)], skin, 10, (x, z)); return b.disc((x, y + 6.8 * s, z), (0, 1, 0), 2 * s, ('fruit', dict(col=drink, to=drink)), sides=10)
def loaf(b, x, y, z, s=1., turn=0.): return b.puff(x, y, z, 11 * s, 5 * s, 6 * s, 'crust', 2.6, 2.4, 12, 6, rot=turn)
def apple(b, x, y, z, r=2.2, col='#b8281c', to='#d8a030'): b.ball(x, y + r * .9, z, r, ('fruit', dict(col=col, to=to, seed=b.r.uniform(0, 99))), .92, 9, 6, wear=0); return b.rod((x + .5, y + r * 2.3, z), (x, y + r * 1.6, z), .22, 'bark', 4, (0, 0))
def scroll(b, x, y, z, L=12., r=1.2, turn=0., seal=True): k = b.at_((x, y + r, z), turn); b.rod((-L / 2, 0, 0), (L / 2, 0, 0), r, ('page', dict(what='none')), 8, cap='pages'); seal and b.hoop((0, 0, 0), r + .15, .4, ('velvet', dict(col='#8c1c1c')), 'x', 4, 8); return b.back(k)
def quill(b, x, y, z, s=1.): b.turned([(1.1 * s, y + 3 * s), (1.5 * s, y + 3 * s), (2.2 * s, y + 1.5 * s), (2.2 * s, y)], ('glass', dict(col='#14141c', fill=.8)), 8, (x, z), wear=0); return b.card((x + 1.6 * s, y + 13 * s, z), 3.6 * s, 11 * s, 20, ('leaf', dict(pal=('#6c6458', '#a89c8c', '#d8d0c0', '#f0ece0', '#ffffff'))), wear=0)
def lidded(b, x, y, z, W, D, r, skin, turn=0.):
    """a half round lid, open below: about its back edge at the origin of what it's put on"""
    b.patch(lambda u, v: np.stack([x + (u - .5) * W, y + r * np.sin(np.pi * v), z - np.cos(np.pi * v) * D / 2], -1), (W, D * 1.4), skin, 1, 8); [b.flat((x + e * W / 2 - e * 0, y + r, z + e * D / 2), (0, 0, -e * D), (0, -r, 0), skin, [[(D / 2 * (1 - np.cos(a)), r * (1 - np.sin(a))) for a in np.linspace(0, np.pi, 9)]]) for e in (-1, 1)]; return b
def bow(b, x, y, z, D, r, w, t, skin, W0=1.):
    """a band over such a lid"""
    a = np.linspace(0, np.pi, 9); R = lambda q, e: (y + (r + e) * np.sin(q), z - np.cos(q) * (D / 2 + e)); b.patch(lambda u, v: np.stack([x + (u - .5) * w, *R(np.pi * v, t)], -1), (w, D * 1.4), skin, 1, 8)
    for e in (-1, 1): b.patch(lambda u, v, e=e: np.stack([x + e * w / 2 + 0 * u, *R(np.pi * v, t * (u if e < 0 else 1 - u))], -1), (t, D * 1.4), skin, 1, 8, dens=.6)
    return b
def skull(b, p, s=1., turn=0., horns=False, skin='bone'):
    """as the buildings have it, with teeth that lie on the jaw"""
    M, o = b.M, b.at; b.frame(b.w(p), 0, M @ yaw(turn)); g = lambda L: [tuple(np.array(q) * s) for q in L]; b.tube(g([(0, 13, 0), (0, 11, 0), (0, 3, 1), (0, -5, 2), (0, -14, 3)]), lambda a, v: np.interp(v, [0, .1, .4, .7, 1], [2, 8, 12, 9, 6]) * s * (1 + .12 * np.cos(2 * a)), skin, 12, caps=(0, 1), cap=skin); k = dict(sides=8, wear=0)
    for q in (-1, 1): b.disc(np.array((q * 5, 2, 12.6)) * s, (q * .25, 0, 1), 3.4 * s, 'black', **k); horns and b.tube(g([(q * 8, 7, 0), (q * 24, 12, 2), (q * 34, 26, 6), (q * 32, 40, 10)]), np.array([4.4, 4, 2.8, .5]) * s, ('bone', dict(pal=('#171310', '#3a3128', '#665a48', '#978a70', '#c8bc9c'))), 7, up=(0, 0, 1))
    b.disc(np.array((0, -4, 13.2)) * s, (0, 0, 1), 1.7 * s, 'black', **k); b.patch(lambda u, v: np.stack([np.sin((u - .5) * 1.5) * (8.9 - 2.0 * v), -8.4 - 4.4 * v, 2.6 + .5 * v + np.cos((u - .5) * 1.5) * (9.9 - 2.2 * v)], -1) * s, (13 * s, 4.6 * s), 'teeth', 6, 1, wear=0, dens=2); return b.frame(o, 0, M)
