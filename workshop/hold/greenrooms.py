"""Two rooms off the green mile: the toll keeper's, who sorts what he's been paid, and the hollow under the rock, where moss and mushrooms have it to themselves.
within.py puts them into the game: python workshop/make.py hold toll (or grotto)"""
from within import *
from concepts.heights import sm
from buildings import skins
from buildings.designs import nature as N
from lib import mix, ramp
import land
from scipy.interpolate import PchipInterpolator
def toll():
    """one room for one toll keeper and four hundred rocks"""
    b = start(41); W_, D, H = 150, 118, 150; shell(b, W_, D, H, COAL, FLAG, door=20, size=(66, 100)); furnace(b, -W_, 30, 90, 96, H, 52, 1.7); r = np.random.default_rng(5)
    for y, k in ((44, 'small'), (84, 'rocks')): shelf(b, 20, y, -D, 0, 170, 28, 'rocks', 3 + y)
    for i in range(7): R = 7 + i * 3.4; x = -70 + sum(2.1 * (7 + j * 3.4) + 3 for j in range(i)); b.turned([(.1, R * 1.5), (R * .7, R * 1.35), (R, R * .7), (R * .85, -2)], CAP2, 9, (x, -D + R + 8), rough=lambda P, i=i: 2.2 * noise(P, 13, 2, 40 + i), dens=.9); b.box(x - R - 2, 0, -D, x + R + 2, R * 1.4, -D + 2 * R + 6)          # by size
    table(b, 104, 18, 90, 96, 50, 34); [b.turned([(.1, 34 + 2 * q), (q, 34 + q), (q * .8, 33)], CAP2, 7, (x, z), rough=lambda P: 1.2 * noise(P, 8, 2, 9), dens=1.) for x, z, q in ((100, -8, 8), (108, 12, 6), (98, 30, 9))]; b.beam((112, 35, 46), (92, 35, 52), 20, 2, (0, 1, 0), 'planks', dens=1.)
    bench(b, 62, 18, 90, 60, 28, 20); bed(b, -W_ + 46, -D + 72, 0, 62, 104, 18, 3); heap(b, 118, -78, 34, 26, ('rubble', dict(pal='grey', size=(11, 9, 11))), 6, 5); O(b, 'buckets', -120, 90, 30, 1.2, (16, 16, 16)); lantern(b, (62, H - 12, 40), 22, 1.5, 180, 1.8); lantern(b, (-30, H - 12, -50), 20, 1.4, 160, 1.3); return b
# x, z, height, half as wide, how high. From the hole to the far wall
WAY = np.array([(0, 0, 0, 48, 92), (0, -110, -4, 52, 98), (14, -230, -14, 92, 140), (30, -380, -22, 196, 236), (34, -520, -24, 226, 280), (30, -660, -20, 176, 220), (26, -760, -10, 84, 110)], float)
_t = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(WAY[:, :2], axis=0), axis=1))]); LONG = _t[-1]; _f = PchipInterpolator(_t / LONG, WAY); POOL = vec(62, -30, -540)
def at(t):
    t = np.asarray(t, float); p = _f(np.clip(t, 0, 1)); return np.stack([p[..., 0], p[..., 2], p[..., 1]], -1), p[..., 3], p[..., 4]
def low(x, z):
    """its floor: down to the pool, up to the walls"""
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); t = np.clip(-z / 760, 0, 1); o, w, _h = at(t); P = np.stack([x, 0 * x, z], -1); return o[..., 1] + 14 * sm(.62, 1.02, np.abs(x - o[..., 0]) / w) * sm(.18, .32, t) + 2.5 * noise(P, 60, 2, 7) * sm(.1, .25, t) - 24 * sm(1.08, .55, np.hypot((x - POOL[0]) / 112, (z - POOL[2]) / 86))
def lie(c, h, name, q, m): g = land.lay(name, q.P[..., 0] * .4 + q.P[..., 1] * .3, q.P[..., 2] * .4 + q.P[..., 1] * .3, q.n(120, 2, 1901)); return land.over((c, np.broadcast_to(h, m.shape) * 1.), g, m)
@paints.skin(1)
def grotwall(q, **_):
    """rock, wet where the water comes down it, with moss wherever that gets hold"""
    c, h = skins.SKIN['rock'](q, pal='grey')[:2]; z = q.P[..., 2]; up = land.normals(q.P)[..., 1]; n = q.n((60, 34, 60), 3, 1903); c, h = lie(c, h, 'moss', q, sm(.0, .5, n + .5 * up + .35 * sm(150, 0, q.P[..., 1]) - .25)); drip = sm(.12, .4, q.n((22, 300, 22), 3, 1904)); return c * (1 - .35 * drip)[..., None] * sm(-6, -190, z)[..., None], h
@paints.skin(1)
def grotfloor(q, **_):
    """earth, moss, and round the water a rim of small stones"""
    x, z = q.P[..., 0], q.P[..., 2]; n, g = q.n(70, 3, 1905), q.n(16, 3, 1906); c, h = land.lay('dirt', x * .4, z * .4, n); d = np.hypot((x - POOL[0]) / 112, (z - POOL[2]) / 86); c, h = lie(c, h, 'moss', q, sm(-.12, .3, n + .4 * g + .25)); s = skins.SKIN['rubble'](q, pal='grey', size=(15, 9, 15)); c, h = land.over((c, h), s[:2], sm(1.28, 1.02, d + .12 * n)); return c * (.35 + .65 * sm(.45, .95, d))[..., None] * sm(-6, -190, z)[..., None], h
@paints.skin(2)
def daylight(q, **_): n = q.n(40, 3, 1907); return ramp(.74 + .3 * n, '#7ea860', '#c4dc94', '#f4ffd8'), 0 * n, dict(glow=ramp(.7 + .3 * n, '#5c8440', '#b4d488', '#f0ffd0') * .95)
@paints.skin(1)
def pooltop(q, **_): n = q.n((44, 44, 26), 3, 1908); v = sm(.05, .0, np.abs(n)); return ramp(.40 + .2 * n + .34 * v, '#123c40', '#2a7470', '#74bca8', '#e0fff0'), 0 * n
@paints.skin(2)
def glowcap(q, **_): n = q.n(9, 3, 1909); return ramp(.6 + .3 * n, '#1c6a5c', '#4cc49c', '#c8ffe0'), n, dict(glow=ramp(.6 + .3 * n, '#0c3a30', '#2a9070', '#90f0c4') * .8)
def grotto():
    b = start(43); b.leaf = None; V_ = np.linspace(0, 1, 31); r = np.random.default_rng(12)
    def bow(u, t):
        o, w, h = at(t); a = (1 - u) * np.pi; c, s = np.cos(a), np.sin(a); x, y = np.sign(c) * np.abs(c) ** .7 * w, np.clip(s, 0, 1) ** .8 * h; p = o + np.stack([x, y - 14, 0 * x], -1); n = np.stack([x / w, y / h, 0 * x], -1); n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-6); d = sm(.12, .3, t) * (.13 * w) * (noise(p, 110, 3, 1911) + .4 * np.abs(noise(p, 40, 2, 1912)) - .1); return p + n * np.clip(d, -.25 * w, .3 * w)[..., None]
    for i in range(3): t0, t1 = V_[i * 10], V_[i * 10 + 10]; b.patch(lambda u, v, t0=t0, t1=t1: bow(u, t0 + (t1 - t0) * v), (620, LONG / 3), 'grotwall', 22, 10, wear=0, dens=.8, solid='wall_nograb')
    b.patch(lambda u, v: (lambda t: (lambda o, w, h: (lambda x, z: np.stack([x, low(x, z), z], -1))(o[..., 0] + (2 * u - 1) * w * 1.32, o[..., 2]))(*at(t)))(1 - v), (560, LONG), 'grotfloor', 18, 26, wear=0, dens=.8, solid='dirt'); o, w, h = at(np.array(1.)); b.wall((-w * 1.5, -752), (w * 1.6, -752), -30, h + 30, 'grotwall', dens=.8, solid='wall_nograb'); o, w, h = at(np.array(0.)); b.flat((w * 1.4, h * 1.1, 220), (-w * 2.8, 0, 0), (0, -h * 1.3, 0), 'black', wear=0, dens=.2); b.patch(lambda u, v: bow(u, 0 * u) + np.stack([0 * u, 0 * u, 220 * (1 - v)], -1), (300, 220), 'black', 22, 1, wear=0, dens=.2); b.flat((-w * 1.4, -4, -4), (w * 2.8, 0, 0), (0, 0, 224), 'black', wear=0, dens=.2, solid='dirt')
    b.patch(lambda u, v: (lambda a: np.stack([POOL[0] + np.sin(a) * 122 * v, 0 * u + POOL[1], POOL[2] + np.cos(a) * 95 * v], -1))(2 * np.pi * u), (240, 200), 'pooltop', 20, 3, wear=0, dens=1., clear=True)
    b.disc((44, 252, -500), (0, -1, 0), 46, 'daylight', sides=11, wear=0, dens=.8); b.lamp((50, 190, -500), (.86, 1., .62), 420, .85, False); b.lamp((50, 60, -510), (.70, .95, .66), 260, .3, False)          # a hole in the roof, and grass beyond it
    for i in range(12): a = i * .52 + r.uniform(-.2, .2); p = vec(44 + 48 * np.sin(a), 256, -500 + 48 * np.cos(a)); l = r.uniform(30, 96); b.tube([p + [0, 14, 0], p + [r.uniform(-8, 8), -l * .5, r.uniform(-8, 8)], p + [r.uniform(-14, 14), -l, r.uniform(-14, 14)]], [5, 3, .6], 'bark', 5, wear=0, dens=.9)
    for x, z, k in ((-128, -470, 1.5), (190, -420, 1.1), (-100, -610, 1.2), (160, -650, 1.6), (-52, -300, .8), (-150, -560, .9)):          # they make their own light
        y = float(low(x, z))
        for j in range(5): px, pz, hh, R = x + r.normal(0, 17 * k), z + r.normal(0, 17 * k), r.uniform(12, 40) * k, r.uniform(8, 17) * k; b.tube([(px, y + hh, pz), (px + 2, y + hh * .4, pz), (px, y - 4, pz)], [2.2 * k, 2.6 * k, 3.6 * k], 'tallow' if 'tallow' in skins.SKIN else CAP2, 6, wear=0, dens=.9); b.turned([(.1, y + hh + R * .62), (R * .6, y + hh + R * .46), (R, y + hh), (R * .4, y + hh - 1)], 'glowcap', 10, (px, pz), wear=0, dens=1.)
        b.lamp((x, y + 40, z), (.36, 1., .74), 150 * k, .26, False)
    for x, z, R in ((-160, -400, 40), (206, -520, 48), (-60, -690, 36), (120, -300, 26), (-170, -640, 50)): y = float(low(x, z)); b.turned([(.1, y + R), (R * .7, y + R * .86), (R, y + R * .3), (R * .9, y - 12)], 'grotwall', 10, (x, z), rough=lambda P: 7 * noise(P, 34, 2, 77), wear=0, dens=.9); b.box(x - R * .8, y - 5, z - R * .8, x + R * .8, y + R * .9, z + R * .8)
    b.box_at = vec(-30, float(low(-30, -630)) + 1, -630); b.gaps.append(('mouth', vec(0, 0, -26), vec(0, 0, -1), (96, 100), 'mile.hollow')); b.out = vec(0, 0, -26), vec(0, 0, -1); return b
