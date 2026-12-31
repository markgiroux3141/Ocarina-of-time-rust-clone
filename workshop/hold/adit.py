"""Behind the third leg of the shelf: the seam they followed into the mountain. In by the lower door, out by the upper one, past the first gap. What's found here goes up to the city, all of it on somebody's back.
A way with a width and a height at every step, as the ice is (ice.py); its mouths are the Tor's own doors. python workshop/make.py hold adit"""
from within import *
from concepts.heights import sm
from concepts.mountain import rails
from buildings import skins
from lib import mix, ramp, hexc
import land
import climb as C
from ice import Chart_
from scipy.interpolate import PchipInterpolator
LOW, HIGH = (3, -1000), (3, 60); UP = float(C.tall(*HIGH) - C.tall(*LOW)); OVER = float(HIGH[1] - LOW[1])          # it comes out as far along, and as much higher, as its doors do
WAY = np.array([(0, 0, 0, 66, 142), (0, -150, 0, 66, 142), (6, -330, 4, 74, 148), (70, -540, 14, 210, 270), (240, -720, 22, 270, 320), (430, -760, 32, 230, 290), (600, -700, 56, 86, 158), (760, -620, 92, 70, 146), (900, -560, 120, 150, 210), (1010, -450, 140, 84, 152), (OVER, -300, UP, 66, 142), (OVER, -150, UP, 66, 142), (OVER, 0, UP, 66, 142)], float)
_t = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(WAY[:, :2], axis=0), axis=1))]); LONG = _t[-1]; _f = PchipInterpolator(_t / LONG, WAY)
def at(t):
    """there on the way: where, which way is right, how wide and how high"""
    t = np.asarray(t, float); p = _f(np.clip(t, 0, 1)); d = _f(np.clip(t + .01, 0, 1)) - _f(np.clip(t - .01, 0, 1)); d = np.where((t < .05)[..., None], np.array([0, -1., 0, 0, 0]), np.where((t > .95)[..., None], np.array([0, 1., 0, 0, 0]), d)); l = np.hypot(d[..., 0], d[..., 1]); return np.stack([p[..., 0], p[..., 2], p[..., 1]], -1), np.stack([-d[..., 1] / l, 0 * l, d[..., 0] / l], -1), p[..., 3], p[..., 4]
def spot(t, off=0., up=0.): o, r, w, h = at(t); return o + r * off + [0, up, 0]
@paints.skin(1)
def seam(q, **_):
    """rock with the picks' marks, and the ore that runs through it: brown where it's poor, and shining where it isn't"""
    c, h = skins.SKIN['crag'](q, pal='dark', veins=-2.)[:2]; P = q.P; c = c * .70; w = q.n((210, 120, 210), 3, 1701); b = np.abs(P[..., 1] - 86 - .10 * P[..., 0] * .4 - 60 * w); m = sm(46, 14, b + 16 * q.n(30, 3, 1702)) * sm(.10, .22, q.T) * sm(-.35, .05, q.n(330, 2, 1703) + .1); D, i, o = land.cells(P, 7., 1704, .9); v = ramp(.35 + .4 * (i - .4) + .3 * o[..., 1], '#2a1408', '#6a3414', '#a8602a', '#d89a4c'); g = i > .82
    v = np.where(g[..., None], ramp(.55 + .45 * o[..., 1], '#5a3a08', '#c08c20', '#ffe070', '#fff8c8'), v); c = mix(c, v, m * .9); return c, h + 2.2 * m * sm(0, .3, D), dict(glow=(m * g * sm(.02, .22, D))[..., None] * np.array([.34, .22, .06]) * np.clip(o[..., 1:2] + .2, 0, 1))
@paints.skin(1)
def spoil(q, **_):
    """what one walks on: broken rock trodden to grit, with ore dust in it, and planks' worth of puddles"""
    n, f = q.n(110, 3, 1711), q.n(24, 3, 1712); c, h = skins.SKIN['ground'](q, base='gravel', second='gravel', stone='dark', much=.4); c = c * (.50 + .10 * n)[..., None]; c = mix(c, c * np.array([1.35, .90, .55]), sm(.0, .5, n + .5 * f)); D, i, _o = land.cells(np.stack([q.P[..., 0], 0 * n, q.P[..., 2]], -1), (30, 1e6, 30), 1713, .9); s = (i > .74) * sm(.05, .12, D); return mix(c, ramp(.45 + .3 * f, *skins.STONE['dark']), s), h + 3 * s
def adit():
    b = start(41); m = 6; e = np.linspace(0, 1, 55); U = np.linspace(0, 1, 19); r = np.random.default_rng(5); K9 = dict(skin='timber', pal='pitch', dens=.8)
    def bow(u, t):
        o, rt, w, h = at(t); a = (1 - u) * np.pi; c, s = np.cos(a), np.sin(a); x, y = np.sign(c) * np.abs(c) ** .55 * w, np.clip(s, 0, 1) ** .65 * h; p = o + rt * x[..., None] + np.stack([0 * y, y, 0 * y], -1); n = rt * (x / w)[..., None] + np.stack([0 * y, y / h, 0 * y], -1); n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-6)
        k = sm(.03, .09, t) * sm(.97, .91, t) * (.25 + .75 * sm(0, 26, y)); d = k * (.17 * w) * (noise(p, (120, 90, 120), 3, 1721) + .4 * np.abs(noise(p, (46, 40, 46), 2, 1722)) - .1); return p + n * np.clip(d, -.24 * w, .3 * w)[..., None]
    for i in range(m):
        t = e[i * 9:i * 9 + 10]; t0, t1 = t[0], t[-1]; vs = (t - t0) / (t1 - t0); w = float(at(np.array((t0 + t1) / 2))[2]); b.add(Chart_(lambda u, v, t0=t0, t1=t1: bow(u, t0 + (t1 - t0) * v), (max(3.2 * w, 420), LONG * (t1 - t0)), 'seam', U, vs, t0, t1, solid='wall_nograb', dens=.66))
        b.add(Chart_(lambda u, v, t0=t0, t1=t1: (lambda t: (lambda o, rt, w, h: o + rt * ((2 * u - 1) * w * 1.34)[..., None] + np.stack([0 * w, 2.5 * noise(o + rt * (u * w)[..., None], 60, 2, 1723) * sm(.03, .08, t) * sm(.97, .92, t), 0 * w], -1))(*at(t)))(t0 + (t1 - t0) * (1 - v)), (2.7 * w, LONG * (t1 - t0)), 'spoil', np.linspace(0, 1, 11), 1 - vs[::-1], t0, t1, solid='stone', dens=.66, down=True))
    # its two doors, each in a wall of blocks
    b.outs = []
    for name, x, y in (('low', 0., 0.), ('high', OVER, UP)):
        b.frame((x, y, 0), 180); b.flat((-110, 176, 0), (220, 0, 0), (0, -190, 0), COAL, wear=0, dens=.9, solid='wall_nograb'); b.leaf = lambda w, p, to, e_, name=name: (w.__dict__.update(charts=[c.moved(b.M, vec(0, 0, 0)) for c in w.charts]), b.mover(f'leaf_{name}{"_ab"[e_]}', w, p, 'leaf', **{'side': e_, 'with': dwell.door_id(to), 'shuts': 150}))
        entrance(b, 0, 0, 0, 74, 108, 'shelf.' + name); b.outs.append((name, b.w((0, 0, 0)), b.M @ vec(0, 0, 1))); b.frame()
    # what holds it up: they put one wherever it creaked
    for t in [.035, .085, .135, .185, .225] + [.605, .645, .69, .735] + [.835, .875, .915, .965]:
        o, rt, w, h = at(np.array(t)); f = vec(-rt[2], 0, rt[0]); M = np.stack([rt, vec(0, 1, 0), np.cross(rt, (0, 1, 0))], 1); b.frame(o, M=M); s = w * .80; H = h * .88; j = r.uniform(-5, 5)
        for q in (-1, 1): b.beam((q * s, H - 6, 0), (q * (s + 6), -10, 0), 17, 17, (0, 0, 1), **K9); b.box(min(q * (s - 9), q * (s + 20)), -4, -10, max(q * (s - 9), q * (s + 20)), H, 10, 'wood'); b.beam((q * s, H - 44, 0), (q * (s - 34), H - 6, 0), 10, **K9)
        b.beam((-s - 16, H + 2 + j, 0), (s + 16, H + 2 - j, 0), 20, 18, (0, 1, 0), **K9); b.frame()
        if int(t * 1000) % 2: lantern(b, o + rt * s * .55 + [0, H - 8, 0], 9, 1.5, 170, 1.25)
    # the seam's heart: two pillars they left standing, and everybody who isn't somewhere else
    for t, off, k in ((.375, -110, 40), (.45, 96, 46)):
        p = spot(t, off); h = float(at(np.array(t))[3]); b.turned([(k * (1.0 + 1.7 * abs(v - .5) ** 1.7), p[1] + h * 1.03 - (h * 1.08) * v) for v in np.linspace(0, 1, 9)], 'vein', 14, (p[0], p[2]), wear=0, dens=.9, solid='wall_nograb', wob=lambda a, v, k=k: 1 + .12 * np.sin(3 * a + k) + .07 * np.sin(7 * a + 2 * k + 3 * v))
    for t, off, k in ((.33, 40, .9), (.41, -20, 1.), (.49, -60, .9)): p = spot(t, off); h = float(at(np.array(t))[3]) * .92; chain(b, (p[0], p[1] + h, p[2]), (p[0], p[1] + h * .62, p[2]), 13); lantern(b, (p[0], p[1] + h * .63, p[2]), 6, 2.6, 330, 2.5 * k)
    for t, off, rr, h in ((.285, 170, 62, 46), (.47, -170, 74, 56), (.70, -84, 40, 30)): p = spot(t, off); heap(b, p[0], p[2], rr, h, 'oregravel', p[1] - 2, int(rr) % 7); b.box(p[0] - rr * .6, p[1] - 4, p[2] - rr * .6, p[0] + rr * .6, p[1] + h * .6, p[2] + rr * .6)
    for n, t, off, a, k in (('barrow', .32, 120, 30, 1.6), ('crate_', .475, 160, 20, 1.7), ('crate_', .495, 132, 50, 1.5), ('keg', .245, 140, 70, 1.7), ('sacks', .222, 104, 10, 1.7), ('barrow', .76, -90, 100, 1.5), ('buckets', .35, -200, 0, 1.6)): p = spot(t, off); O(b, n, p[0], p[2], a, k, None, p[1]); b.box(p[0] - 14 * k, p[1], p[2] - 14 * k, p[0] + 14 * k, p[1] + 26 * k, p[2] + 14 * k, 'wood')
    # where it goes down: everybody says it goes a long way
    p = spot(.40, 160); b.frame(p, 20); [b.beam(a, c, 22, 20, (0, 1, 0), CAP, end=CAP, **K) for a, c in (((-62, 0, -52), (62, 0, -52)), ((-62, 0, 52), (62, 0, 52)), ((-52, 0, -62), (-52, 0, 62)), ((52, 0, -62), (52, 0, 62)))]; b.flat((-44, 5, -44), (88, 0, 0), (0, 0, 88), 'downhole', wear=0, dens=1.); b.box(-64, -10, -64, 64, 60, 64)
    for s in (-1, 1): b.beam((s * 58, 128, 0), (s * 58, 0, 0), 13, **K9); [b.beam((s * 58, 88, 0), (s * 58, 6, q * 48), 9, **K9) for q in (-1, 1)]
    b.tube([(-70, 122, 0), (70, 122, 0)], 10, 'timber', 8, up=(0, 1, 0), caps=(1, 1), cap='timber'); chain(b, (0, 118, 0), (0, 4, 0), 10); b.lamp((0, 40, 0), (1., .40, .12), 190, 1.9, False); glow_(b, (0, 30, 0), 110, .9); b.frame()
    # the track, from the lower door to the hole, and from there up and out
    rails(b, [spot(t, off, -4) for t, off in ((.05, 0), (.12, 0), (.20, 0), (.26, 10), (.31, 60), (.355, 110))], 34); rails(b, [spot(t, off, -4) for t, off in ((.49, 40), (.54, 6), (.60, 0), (.68, 0), (.76, 0), (.83, 0), (.90, 0), (.95, 0))], 34)
    b.lamp(spot(.795, 0, 130), (1., .5, .18), 280, 1.4, False); b.box_at = spot(.722, 96, 2); b.out = b.outs[0][1:]; return b
@paints.skin(2)
def vein(q, **_): q.T = np.full(q.U.shape, .4); return skins.SKIN['seam'](q)
@paints.skin(2)
def downhole(q, **_): x, y = (q.U / q.W - .5) * 2, (q.V / q.H - .5) * 2; d = np.maximum(np.abs(x), np.abs(y)); n = q.n(14, 3, 1731); return 0 * q.P + .01, 0 * x, dict(glow=ramp(np.clip(.92 - 1.05 * d + .16 * n, 0, 1), '#040100', '#2a0a02', '#8a2c06', '#e07018', '#ffd070'))
