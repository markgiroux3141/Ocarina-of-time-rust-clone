"""Under the first guards' hut: their cellar, and what lies behind it. Whoever falls into the crack gets out this way, and whoever looks behind the kegs finds the crack.
A way with a width and a height at every step; its walls are ice, more of it the further in. within.py puts it into the game: python workshop/make.py hold ice"""
from within import *
from concepts.heights import sm
from buildings import skins
from lib import mix, ramp
import land
from scipy.interpolate import PchipInterpolator
# x, z, height, half as wide, how high. From the cellar's stairs to the crack
WAY = np.array([(0, 0, 0, 122, 158), (0, -170, 0, 132, 164), (-4, -280, -2, 66, 118), (50, -430, -16, 56, 112), (190, -560, -34, 72, 140), (330, -720, -52, 190, 250), (400, -900, -56, 212, 290), (360, -1090, -50, 150, 220), (226, -1200, -38, 62, 128), (86, -1310, -26, 58, 124), (60, -1420, -17, 64, 130), (60, -1550, -10, 78, 150)], float)          # the last of it straight: who comes in walks a few steps by himself, through whatever's there
_t = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(WAY[:, :2], axis=0), axis=1))]); LONG = _t[-1]; _f = PchipInterpolator(_t / LONG, WAY)
def at(t):
    """there on the way: where, which way is right, how wide and how high"""
    t = np.asarray(t, float); p = _f(np.clip(t, 0, 1)); d = _f(np.clip(t + .01, 0, 1)) - _f(np.clip(t - .01, 0, 1)); d = np.where(((t < .02) | (t > .985))[..., None], np.array([0, -1., 0, 0, 0]), d); l = np.hypot(d[..., 0], d[..., 1]); return np.stack([p[..., 0], p[..., 2], p[..., 1]], -1), np.stack([-d[..., 1] / l, 0 * l, d[..., 0] / l], -1), p[..., 3], p[..., 4]
def spot(t, off=0., up=0.): o, r, w, h = at(t); return o + r * off + [0, up, 0]
COLD = ('#0a2438', '#17506e', '#3c8cac', '#92cede', '#ecfaff')
@paints.skin(1)
def grotto(q, **_):
    """a cellar's stones first, then rock with ice down it, then nothing but ice, and at the far end snow blown in"""
    t = q.T; dark = sm(1., .945, t)[..., None]; r = skins.SKIN['sootwall'](q, pal='ash', row=26., wide=52.); k = skins.SKIN['rock'](q, pal='dark'); n = q.n((90, 260, 90), 3, 1561); a, b = q.n((26, 260, 26), 3, 1562), q.n((8, 90, 8), 2, 1563); i = ramp(.42 + .24 * a + .12 * b, *COLD), 3. * a + 1.4 * b
    c, h = land.over((r[0], np.broadcast_to(r[1], t.shape)), (k[0], np.broadcast_to(k[1], t.shape)), sm(.10, .16, t + .05 * n)); m = sm(.05, .30, n + 1.5 * sm(.12, .34, t) - .55); c, h = land.over((c, h), i, m); s = sm(.35, .6, land.normals(q.P)[..., 1] + .25 * a) * sm(.3, .5, t); c, h = land.over((c, h), skins.snow_(q), s); return c * dark, h, dict(glow=dark * (ramp(.5 + .5 * a, '#000408', '#02101a', '#0a3044') * .5 * m[..., None] * (1 - s[..., None])))
@paints.skin(1)
def rink(q, **_):
    """its floor: flags, then what ran over them and froze"""
    t = q.T; f = skins.SKIN['slabfloor'](q, pal='slag'); n, g = q.n(80, 3, 1571), q.n(20, 3, 1572); P = np.stack([q.P[..., 0] + 14 * n, 0 * n, q.P[..., 2] + 14 * g], -1); D, i, _o = land.cells(P, (96, 1e6, 96), 1573, .9); c = ramp(.40 + .18 * n + .08 * g, *COLD) + (.34 * sm(.024, .004, D) * sm(-.4, .2, n))[..., None]
    c, h = land.over(f, (c, 0 * n + 2), sm(-.06, .10, n + 1.6 * sm(.12, .30, t) - .75)); c, h = land.over((c, h), skins.snow_(q), sm(.18, .34, q.n(110, 3, 1574) + .3 * g + .55 * sm(.86, 1., t) + .18 * sm(.3, .8, t))); return c * sm(1., .945, t)[..., None], h
@paints.skin(2)
def growth(q, **_): a, b = q.n((14, 200, 14), 3, 1581), q.n((5, 60, 5), 2, 1582); v = q.V / q.H; return ramp(.60 + .22 * a + .12 * b - .14 * v, *COLD), 2 * a + b, dict(glow=ramp(.5 + a, '#000408', '#031420', '#0c3a50') * .6)
def ice():
    b = start(31); m = 5; e = np.linspace(0, 1, 46); U = np.linspace(0, 1, 19)
    def bow(u, t):
        o, r, w, h = at(t); a = (1 - u) * np.pi; c, s = np.cos(a), np.sin(a); x, y = np.sign(c) * np.abs(c) ** .62 * w, np.clip(s, 0, 1) ** .75 * h; p = o + r * x[..., None] + np.stack([0 * y, y, 0 * y], -1); n = r * (x / w)[..., None] + np.stack([0 * y, y / h, 0 * y], -1); n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-6)
        k = sm(.09, .16, t) * sm(1., .97, t) * (.25 + .75 * sm(0, 26, y)); d = k * (.16 * w) * (noise(p, (70, 170, 70), 3, 1591) + .5 * np.abs(noise(p, (26, 200, 26), 2, 1592)) - .1); return p + n * np.clip(d, -.28 * w, .3 * w)[..., None]
    for i in range(m):
        t = e[i * 9:i * 9 + 10]; t0, t1 = t[0], t[-1]; vs = (t - t0) / (t1 - t0); w = float(at(np.array((t0 + t1) / 2))[2]); c = Chart_(lambda u, v, t0=t0, t1=t1: bow(u, t0 + (t1 - t0) * v), (max(3.2 * w, 420), LONG * (t1 - t0)), 'grotto', U, vs, t0, t1, solid='wall_nograb', dens=.62); b.add(c)
        b.add(Chart_(lambda u, v, t0=t0, t1=t1: (lambda t: (lambda o, r, w, h: o + r * ((2 * u - 1) * w * 1.36)[..., None] + np.stack([0 * w, 1.5 * noise(o + r * (u * w)[..., None], 60, 2, 1593), 0 * w], -1))(*at(t)))(t0 + (t1 - t0) * (1 - v)), (2.7 * w, LONG * (t1 - t0)), 'rink', np.linspace(0, 1, 11), 1 - vs[::-1], t0, t1, solid='stone', dens=.62, down=True))
    # the cellar's end, with the stairs up to the warm
    b.wall((130, -1), (-130, -1), -8, 176, ('sootwall', dict(pal='ash', row=26., wide=52.)), solid='wall_nograb', dens=.9); arch(b, 0, 0, 180, 'black', 'cellar', 'post.cellar'); r = np.random.default_rng(6)
    for t, off, k in ((.045, -96, 1.7), (.075, -100, 1.6), (.062, -64, 1.35), (.10, 104, 1.6)): p = spot(t, off); O(b, 'keg', p[0], p[2], r.uniform(0, 360), k, (17 * k, 17 * k, 42 * k))
    O(b, 'sacks', 92, -56, 30, 1.6, (30, 24, 32)); O(b, 'crate_', 98, -104, 14, 1.5, (18, 18, 36)); [hang(b, x, 158, z, y, w) for x, z, y, w in ((-40, -110, 84, 'meat'), (0, -150, 92, 'meat'), (42, -96, 80, 'meat'), (-20, -60, 104, 'hook'), (52, -170, 98, 'hook'))]; lantern(b, (58, 160, -44), 26, 1.6, 190, 2.2); lantern(b, (-70, 160, -150), 26, 1.6, 180, 2.)
    # ice that grew from above and from below
    for t in np.concatenate([r.uniform(.20, .97, 52), r.uniform(.42, .72, 30)]):
        o, rt, w, h = at(np.array(t)); q = r.uniform(-.75, .75); u = float(np.arccos(np.clip(-np.sign(q) * abs(q) ** (1 / .62), -1, 1)) / np.pi); p = bow(np.array(u), np.array(t)); l = r.uniform(.12, .42) * h * (.5 + .5 * (abs(q) > .3)); k = r.uniform(4, 11); b.tube([p + [0, 12, 0], p + [0, -l * .45, 0], p + [0, -l, 0]], [k, k * .55, .4], 'growth', 6, dens=.8, wear=0)
        if r.random() < .55 and abs(q) > .5: g = o + rt * q * w * .94; b.tube([g + [0, l * .8, 0], g + [0, l * .3, 0], g - [0, 4, 0]], [.4, k * .8, k * 1.7], 'growth', 7, dens=.8, wear=0)
    for t, off, k in ((.475, -120, 27), (.50, 116, 22), (.60, -150, 34), (.635, 138, 28)):          # as thick as trees
        p = spot(t, off); h = float(at(np.array(t))[3]); f = np.random.default_rng(int(k)).uniform(0, 6); b.turned([(k * (1.0 + 1.5 * abs(v - .52) ** 1.6), p[1] + h * 1.02 - (h * 1.05) * v) for v in np.linspace(0, 1, 9)], 'growth', 14, (p[0], p[2]), wear=0, dens=.8, solid='wall_nograb', wob=lambda a, v, f=f: 1 + .10 * np.sin(5 * a + f) + .05 * np.sin(11 * a + 2 * f))
    # who went to look what was behind the kegs
    p = spot(.555, 84); b.turned([(.1, p[1] + 168), (44, p[1] + 158), (62, p[1] + 110), (66, p[1] + 50), (74, p[1] - 6)], ('clearice', {}), 13, (p[0], p[2]), wear=0, dens=.8, clear=True, wob=lambda a, v: 1 + .06 * np.sin(4 * a + 1) + .04 * np.sin(9 * a)); b.box(p[0] - 52, p[1] - 10, p[2] - 52, p[0] + 52, p[1] + 150, p[2] + 52); b.who = p
    q = spot(.60, -30); b.patch(lambda u, v: (lambda a, k: np.stack([q[0] + np.sin(a) * 92 * k, q[1] + 15 * (1 - k ** 2.2) - 2, q[2] + np.cos(a) * 92 * k], -1))(2 * np.pi * u, v), (360, 92), 'lying', 18, 5, wear=0, dens=.7, solid='stone'); b.box_at = q + [0, 14, 0]
    for t, off, up, reach, k in ((.30, 0, 80, 170, .9), (.42, 0, 100, 200, 1.1), (.52, 60, 210, 330, 2.6), (.60, -60, 230, 330, 2.6), (.70, 0, 120, 220, 1.2), (.80, 0, 80, 170, 1.), (.93, 0, 100, 250, 3.4)): b.lamp(spot(t, off, up), (.46, .80, 1.), reach, k * .72, False)
    # out to the crack, through the dark
    o, rt, w, h = at(np.array(1.)); b.flat(o + [-w * 1.4, h * 1.1, 6], (w * 2.8, 0, 0), (0, -h * 1.15, 0), 'black', wear=0, dens=.2); b.gaps.append(('mouth', o + [0, 0, 26], vec(0, 0, 1), (150, 150), 'snow.crack')); b.out = o + [0, 0, 26], vec(0, 0, 1); return b
@paints.skin(1)
def lying(q, **_): return skins.snow_(q)
@paints.skin(2)
def clearice(q, **_): a, b = q.n((18, 110, 18), 3, 1595), q.n((5, 40, 5), 2, 1596); return ramp(.62 + .24 * a + .14 * b, '#2c6c88', '#5ea8c4', '#a4dcec', '#f0fcff'), 0 * a
def Chart_(P, dim, skin, us, vs, t0, t1, down=False, **k):
    """a piece of the way that knows how far along it is: its skin goes by that"""
    from buildings.form import Chart
    c = Chart(P, dim, skin, us, vs, wear=0, **k); f = skins.SKIN[skin]
    def along(q, f=f, t0=t0, t1=t1, H=dim[1], **kw): v = q.V / H; t = (t1 - (t1 - t0) * v) if down else (t0 + (t1 - t0) * v); q.T = t; return f(q, **kw)
    along.fine = getattr(f, 'fine', 3); n = f'{skin}_{t0:.3f}'; skins.SKIN[n] = along; c.skin = n; return c
