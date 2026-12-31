"""The Takings, painted. takings.py says where everything is and stays what Link walks on; here is what all its parts share: rock that was cut and not built, tunnels and
what holds them up, boards, rails, crystals; and how it's painted. What fills each part is in a file of its own (mine_cavern, mine_west, mine_north, mine_east, mine_deep),
what moves in mine_moving. Each part is painted by itself and kept as long as its own file and what's shared don't change. DRAFT=1 paints a quarter as fine.

Every part has a light of its own, so that one knows where one is: the cavern lamps and violet crystal, the west cold day from a crack in the roof, the north fire,
the east next to nothing and what grows there, the deep only crystal."""
import collections, hashlib, os, pickle, subprocess, sys, time
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path[:0] = [p for p in (HERE, os.path.join(SHOP, 'craft'), SHOP) if p not in sys.path]; os.environ.setdefault('WORKSHOP_WORLD', 'hold'); os.environ.setdefault('WORKSHOP_PLACE', 'takings')
from halls import *
from lib import mix, ramp, hexc
import takings as G
form.DENS = .62 * (.5 if DRAFT else 1.)
PARTS = dict(cavern=4, west=2, north=1, east=2, deep=2, moving=1)          # and by how many it's painted
VIOLET, LAMP, COLD, GLOWCAP = (.62, .34, 1.), (1., .52, .20), (.55, .72, 1.), (.30, .95, .70); O_ = G.OVER
OLDW = dict(skin='timber', pal='mine', dens=.7); GREY_ = dict(skin='timber', pal='bleached', dens=.7); BOARDS = ('planks', dict(pal='dark', wide=19., along='u', nails=54.)); UNDER = ('planks', dict(pal='pitch', wide=22.))
v3 = lambda *a: np.array(a, float); skins.WOOD['mine'] = ('#0f0b08', '#2a2018', '#4c3b29', '#735c3f', '#a08a64')          # old wood nobody ever washed
# ---------------------------------------------------------------- what it's made of
@paints.skin(1)
def dug(q, pal='dark', tone=(1., 1., 1.), ore=0., gem=0., k=1., day=None, **_):
    """rock as the picks and the drills left it. ore: how much of the brown seam runs through it, gem: of the violet one; day: (x, z, half as long) where the roof has a crack"""
    c, h = skins.SKIN['rock'](q, pal=pal, layers=.6)[:2]; P = q.P; c = c * np.array(tone) * k; n, f = q.n(210, 3, 1801), q.n(34, 3, 1802); c = c * (1 + .20 * n)[..., None]; t = P[..., 0] * .77 + P[..., 2] * .64; y = P[..., 1]
    b = (y + 26 * q.n(240, 2, 1803)) / 128; j = np.floor(b); s = b - j; on = sm(-.15, .35, q.n(300, 2, 1804) + .5 * (skins.hsh(j, 7.) - .5)); x = np.abs(((t + 40 * skins.hsh(j, 3.)) / 25) % 1 - .5) * 2; groove = sm(.42, .12, x) * sm(.05, .12, s) * sm(.78, .60, s) * on; edge = sm(.06, .0, np.minimum(s, 1 - s)); c = c * (1 - .34 * groove - .38 * edge)[..., None]; h = h - 2.2 * groove - 2.0 * edge          # rows of holes they drilled, and the ledges those left
    g = 0 * P
    if ore: w = q.n((210, 120, 210), 3, 1701); a = np.abs((y - .09 * P[..., 0] + 70 * w) % 340 - 170); m = sm(38, 14, a + 18 * f) * sm(1.05 - ore, 1.35 - ore, q.n(330, 2, 1703) + 1.); D, i, o = land.cells(P, 7.5, 1704, .9); v = ramp(.35 + .4 * (i - .4) + .3 * o[..., 1], '#2a1408', '#6a3414', '#a8602a', '#d89a4c'); s_ = i > .91; v = np.where(s_[..., None], ramp(.55 + .45 * o[..., 1], '#5a3a08', '#c08c20', '#ffe070', '#fff8c8'), v); c = mix(c, v, m * .9); h = h + 2.2 * m * sm(0, .3, D); g = g + (m * s_ * sm(.02, .22, D))[..., None] * np.array([.30, .19, .05])
    if gem: w = np.abs(q.n((270, 420, 270), 3, 1811)); a = sm(.80 - .5 * gem, 1.05 - .5 * gem, q.n(460, 2, 1812) + .4); m = sm(1.15, .75, w / (.001 + .13 * sm(.0, .55, q.n(95, 2, 1814) + .12))) * a; D, i, o = land.cells(P, (6, 11, 6), 1813, .9); v = ramp(.42 + .5 * (i - .5) + .4 * o[..., 1], '#1c0838', '#5a2aa0', '#a070f0', '#e8d0ff'); c = mix(mix(c, c * .5, sm(.13, .04, w) * a * .8), v, m); h = h + 3 * m; g = g + m[..., None] * v * (.16 + .45 * (i > .75))[..., None]
    if day: d = np.abs(P[..., 0] - day[0] - 60 * q.n(260, 3, 1821) - 12 * f); e = np.abs(P[..., 2] - day[1]) / day[2]; m = sm(46, 20, d + 60 * e ** 3) * sm(1.05, .8, e); r = sm(210, 30, d) * sm(1.3, .4, e); c = c * (1 - m)[..., None]; g = g + m[..., None] * np.array([.80, .91, 1.]) + (r * (1 - m))[..., None] * c * 1.1 * np.array([.62, .82, 1.1])
    return c, h, dict(glow=g)
@paints.skin(1)
def grit(q, tone=(1., 1., 1.), k=.74, glints=0., damp=0., soot=0., **_):
    """what one walks on: broken rock trodden to grit, flat slabs of the bed showing through, ore dust"""
    P = q.P; n, f, u = q.n(170, 3, 1831), q.n(30, 3, 1832), q.n(6, 2, 1833); F = P * np.array([1., 0, 1.]); d = land.lay('gravel', P[..., 0] * .40, P[..., 2] * .40, n); e = land.lay('soil', P[..., 0] * .40, P[..., 2] * .40, f); c, h = land.over((d[0] * np.array([.66, .60, .60]), d[1]), (e[0] * np.array([.95, .82, .78]), e[1]), sm(-.3, .5, n + .5 * f))
    D, i, _o = land.cells(F + 9 * np.stack([f, 0 * f, u], -1), (96, 1e6, 78), 1834, .9); s = sm(.05, .45, q.n(120, 2, 1835) + (i - .5) * .8 - .1); b = ramp(.40 + .16 * (i - .5) + .07 * f + .05 * u, *skins.STONE['dark']) * (.45 + .55 * sm(.01, .06, D))[..., None]; c, h = land.over((c, h), (b, 2.2 * sm(.0, .08, D) + .4 * u), s)
    D, i, _o = land.cells(F, (24, 1e6, 24), 1836, .9); r = (i > .86) * sm(.06, .16, D); c = mix(c, ramp(.50 + .3 * u, *skins.STONE['dark']), r * .8); h = h + 3 * r; c = c * np.array(tone) * k * (1 + .16 * n)[..., None]; g = 0 * P
    if soot: c = mix(c, c * .34, sm(.0, .8, n + .6 * f) * soot)
    if damp: m = sm(.35, .5, q.n(190, 3, 1837) + .1 * f) * damp; c = mix(c, c * np.array([.40, .46, .50]), m); h = h * (1 - .8 * m)
    if glints: D, i, o = land.cells(F, (11, 1e6, 11), 1838); a = (i > 1 - .035 * glints) * sm(.10, .30, D) * sm(-.5, .5, n + f); v = ramp(.6 + .5 * o[..., 0], '#5a2aa0', '#a070f0', '#f0e0ff'); c = mix(c, v, a); g = a[..., None] * v * .55
    return c, h, dict(glow=g)
@paints.skin(2)
def fungus(q, **_):
    """what grows where nobody has carried a lamp for years"""
    y = q.V / q.H; n = q.n(5, 3, 1841); r = np.abs(((q.U / 3.2) % 1) - .5) * 2; c = ramp(.38 + .34 * (1 - y) + .10 * n, '#0a2a26', '#1c5a4c', '#4aa886', '#a8f0cc', '#f0fff4'); return c, .4 * r, dict(glow=c * (.30 + .45 * y)[..., None])
ROCK = ('dug', dict(ore=.35, gem=.45)); GRIT = ('grit', dict(glints=1.))
# ---------------------------------------------------------------- rock
def cut_(p, y, seed, low, high, foot):
    """how far rock stands out into the room at a place on its wall: little where Link brushes past, more above him"""
    q = np.stack([p[..., 0], y, p[..., 1]], -1); up = y - foot; return (low + (high - low) * sm(170, 520, up)) * np.clip(.42 + .75 * noise(q, (300, 230, 300), 4, seed) - .75 * sm(.20, 0, np.abs(noise(q, (380, 520, 380), 3, seed + 1))), 0, 1.35)
def lines(L, step, at_):
    """where a net has its lines: these for sure, others in between"""
    a = sorted({0., float(L), *[float(np.clip(x, 0, L)) for x in at_]}); out = []
    for p, q in zip(a, a[1:]): n = max(1, round((q - p) / step)); out += list(np.linspace(p, q, n + 1)[:-1])
    return np.array(out + [float(L)])
def walls(b, loop, y0, y1, holes=(), calm=(), skin=ROCK, low=13., high=90., step=95., seed=1851, roof=None, dens=1., skip=()):
    """rock round a loop, as takings.walls has it: holes (which edge, how far along, half as wide, from what height, how high). calm: the same, where it stays flat.
    roof: how much higher its middle is; None: it has a lid of its own. skip: edges somebody else makes"""
    m = np.mean(loop, 0); W = len(loop); ys = lines(y1 - y0, step, [x - y0 for h in holes for x in (h[3], h[3] + h[4])] + [150] * (y1 - y0 > 300)); vs = 1 - ys[::-1] / (y1 - y0)          # the same for every wall, or light comes through where two meet
    for i, (a, c) in enumerate(zip(loop, loop[1:] + loop[:1])):
        if i in skip: continue
        a, c = np.array(a, float), np.array(c, float); L = np.linalg.norm(c - a); H = [h for h in holes if h[0] == i]; Q = H + [h for h in calm if h[0] == i]
        def D(p, s, y, Q=Q):
            d = cut_(p, y, seed, low, high, y0)
            for _e, at_, w, lo, hi in Q: d = d * sm(4, 90, np.hypot(np.maximum(np.abs(s - at_) - w, 0), np.maximum(np.maximum(lo - y, y - lo - hi), 0)))
            r = m - p; return p + r / np.linalg.norm(r, axis=-1, keepdims=True) * d[..., None]
        us = lines(L, step, [x for h in H for x in (h[1] - h[2], h[1] + h[2])]) / L
        def P(u, v, D=D, a=a, c=c, L=L): p = a + (c - a) * u[..., None]; y = y1 + (y0 - y1) * v; p = D(p, u * L, y); return np.stack([p[..., 0], y, p[..., 1]], -1)
        cuts = [0, *[k for k in range(4, len(us) - 3, 7) if L > 900], len(us) - 1]
        for k0, k1 in zip(cuts, cuts[1:]):          # a long wall in pieces, or its picture would be too wide
            u0, u1 = us[k0], us[k1]; b.add(Chart(lambda u, v, P=P, u0=u0, u1=u1: P(u0 + (u1 - u0) * u, v), (L * (u1 - u0), y1 - y0), skin, (us[k0:k1 + 1] - u0) / (u1 - u0), vs, skip=[(((h[1] - h[2]) / L - u0) / (u1 - u0), ((h[1] + h[2]) / L - u0) / (u1 - u0), 1 - (h[3] + h[4] - y0) / (y1 - y0), 1 - (h[3] - y0) / (y1 - y0) + 1e-6) for h in H], wear=0, dens=dens))
        if roof is not None:
            far = np.linalg.norm((a + c) / 2 - m)
            def V(u, v, D=D, a=a, c=c, L=L): p = D(a + (c - a) * u[..., None], u * L, 0 * u + y1); w = v[..., None]; p = m + (p - m) * w; q = np.stack([p[..., 0], 0 * v, p[..., 1]], -1); y = y1 + roof * np.sqrt(np.maximum(1 - v ** 2, 0)) - high * 1.5 * sm(1, .75, v) * np.clip(.2 + .8 * noise(q, 330, 3, seed + 2) + .5 * np.maximum(noise(q, 120, 2, seed + 3), 0), -.2, 1.6); return np.stack([p[..., 0], y, p[..., 1]], -1)
            b.add(Chart(V, (L, far + roof), skin, us, np.linspace(0, 1, 10) ** .8, wear=0, dens=dens * .6))
    return b
def lid(b, loop, y1, rise=0., amp=20., holes=(), skin=ROCK, step=100., seed=1861, dens=.7):
    """a roof over a loop without corners inwards. holes: (x0, z0, x1, z1), where it's exactly as high as the sketch says"""
    l = np.array(loop, float); (x0, z0), (x1, z1) = l.min(0) - 60, l.max(0) + 60; X = lines(x1 - x0, step, [v - x0 for h in holes for v in (h[0], h[2])]) / (x1 - x0); Z = lines(z1 - z0, step, [z1 - v for h in holes for v in (h[1], h[3])]) / (z1 - z0); e = np.roll(l, -1, 0) - l; n = np.stack([-e[:, 1], e[:, 0]], 1); n /= np.linalg.norm(n, axis=1)[:, None]
    def P(u, v):
        x, z = x0 + (x1 - x0) * u, z1 - (z1 - z0) * v; d = np.min([(x - a[0]) * k[0] + (z - a[1]) * k[1] for a, k in zip(l, n)], 0); q = np.stack([x, 0 * x, z], -1); y = rise * sm(10, 320, d) - amp * np.clip(.35 + .8 * noise(q, 260, 3, seed), 0, 1.5) * sm(-60, 40, d)
        for h in holes: y = y * sm(0, 120, np.hypot(np.maximum(np.maximum(h[0] - x, x - h[2]), 0), np.maximum(np.maximum(h[1] - z, z - h[3]), 0)))
        return np.stack([x, y1 + y, z], -1)
    return b.add(Chart(P, (x1 - x0, z1 - z0), skin, X, Z, skip=[((h[0] - x0) / (x1 - x0), (h[2] - x0) / (x1 - x0), (z1 - h[3]) / (z1 - z0), (z1 - h[1]) / (z1 - z0)) for h in holes], wear=0, dens=dens))
def ground(b, x0, z0, x1, z1, y, skin=GRIT, dens=1., parts=1):
    """level ground, in as many pieces as its picture needs"""
    n = max(1, int(np.ceil((x1 - x0) / 1300))); m = max(1, int(np.ceil((z1 - z0) / 1300))); w, d = (x1 - x0) / n, (z1 - z0) / m; [b.flat((x0 + w * i, y, z0 + d * j), (w, 0, 0), (0, 0, d), skin, wear=0, dens=dens) for i in range(n) for j in range(m)]; return b
def cliff(b, a, c, y1, y0, skin=ROCK, out=22., step=80., seed=1871, dens=.9, cap=True):
    """the front of a ledge, from a to c (x, z) as one looks at it, leaning back; along its edge a course of what they had"""
    a, c = np.array(a, float), np.array(c, float); L = np.linalg.norm(c - a); r = (c - a) / L; n = np.array([-r[1], r[0]])
    def P(u, v): p = a + (c - a) * u[..., None]; y = y1 + (y0 - y1) * v; q = np.stack([p[..., 0], y, p[..., 1]], -1); d = out * (.45 * v + 1.0 * np.clip(.2 + .7 * noise(q, (150, 110, 150), 3, seed), 0, 1.3)) * sm(0, .10, v); p = p + n * d[..., None]; return np.stack([p[..., 0], y, p[..., 1]], -1)
    b.add(Chart(P, (L, y1 - y0), skin, np.linspace(0, 1, max(3, int(L / step) + 1)), np.unique(np.concatenate([[0, .1], np.linspace(.1, 1, max(3, int((y1 - y0) / step) + 1))])), wear=0, dens=dens))
    if cap: p, q = a - n * 8, c - n * 8; b.beam((p[0], y1 - 7.5, p[1]), (q[0], y1 - 7.5, q[1]), 20, 21, (0, 1, 0), 'timber', pal='mine', dens=.8)
    return b
def stump(b, x, z, w, d, y0, y1, seed=1, skin=ROCK, wear=0):
    """what they left standing so that the roof stays where it is: w, d half as wide, thinnest where one could reach"""
    H = y1 - y0; f = lambda a, v: 1 / np.maximum(np.abs(np.sin(a)) ** 4 + np.abs(np.cos(a)) ** 4, 1e-6) ** .25
    def P(u, v): a = -np.pi + 2 * np.pi * u; k = f(a, v) * (.90 + .75 * np.abs(v - .52) ** 1.9 * 2.6) ; p = np.stack([x + np.sin(a) * w * k, y1 + (y0 - y1) * v, z + np.cos(a) * d * k], -1); e = 9 * noise(p, (70, 60, 70), 3, 1880 + seed); return p + e[..., None] * np.stack([np.sin(a), 0 * a, np.cos(a)], -1)
    return b.add(Chart(P, (4 * (w + d), H), skin, np.linspace(0, 1, 17), np.linspace(0, 1, 7), wear=wear, dens=.9))
def rockpile(b, x0, z0, x1, z1, y0, y1, seed=1):
    """where the roof came down: a wall of what it was"""
    r = np.random.default_rng(seed); w, d = x1 - x0, z1 - z0
    def lump(x, y, z, k, s): b.add(Chart(lambda u, v: (lambda a, t: (lambda p: p * (1 + .30 * noise(p * 1. + s * 7, .9, 3, 1890))[..., None] * k * [1, .82, 1] + [x, y, z])(np.stack([np.sin(a) * np.sin(t), np.cos(t), np.cos(a) * np.sin(t)], -1)))(-np.pi + 2 * np.pi * u, np.pi * np.clip(v, .001, .999)), (6 * k, 3 * k), ('dug', dict(ore=.2, k=1.7)), np.linspace(0, 1, 9), np.linspace(0, 1, 6), wear=0, dens=.9))
    y = y0 + 10; j = 0
    while y < y1 + 10:
        k = r.uniform(34, 46) * (1 - .25 * (y - y0) / (y1 - y0)); nx, nz = max(1, round(w / (k * 1.35))), max(1, round(d / (k * 1.35)))
        for ix in range(nx):
            for iz in range(nz): lump(x0 + (ix + .5) * w / nx + r.uniform(-6, 6), y, z0 + (iz + .5) * d / nz + r.uniform(-6, 6), k * r.uniform(.85, 1.15), j); j += 1
        y += k * .95
    for _ in range(5): a = r.uniform(0, 6.28); k = r.uniform(7, 15); lump((x0 + x1) / 2 + np.sin(a) * (w / 2 + 16), y0 + k * .4, (z0 + z1) / 2 + np.cos(a) * (d / 2 + 16), k, 50 + _)
    return b
# ---------------------------------------------------------------- tunnels
def tunnel(b, P, w=G.HALF, h=G.HEAD, skin=ROCK, floor=GRIT, sets=150., lamps=2, lit=(230, 2.0), col=LAMP, ends=(1, 1), old=False, seed=1):
    """the way takings.bore has it, with rock round it and timber every so often. sets: how far apart; lamps: one at every how manyth; ends: whether what it opens into is flat there"""
    P = np.array(P, float); d = np.diff(P[:, [0, 2]], axis=0); d /= np.linalg.norm(d, axis=1)[:, None]; r = np.stack([-d[:, 1], d[:, 0]], 1); q = np.concatenate([r[:1], r[:-1] + r[1:], r[-1:]]); q /= np.linalg.norm(q, axis=1)[:, None]; q[1:-1] /= (q[1:-1] * r[1:]).sum(1)[:, None]; R = np.stack([q[:, 0], 0 * q[:, 0], q[:, 1]], 1); l = np.linalg.norm(np.diff(P, axis=0), axis=1); T_ = np.concatenate([[0], np.cumsum(l)]); U = np.linspace(0, 1, 15); rr = np.random.default_rng(seed)
    for i in range(len(P) - 1):
        o, u_ = lambda t, i=i: P[i] + (P[i + 1] - P[i]) * t[..., None], lambda t, i=i: R[i] + (R[i + 1] - R[i]) * t[..., None]; n = max(2, round(l[i] / 75)); vs = np.linspace(0, 1, n + 1)
        def arch(u, v, i=i, o=o, u_=u_):
            a = (1 - u) * np.pi; c, s = np.cos(a), np.sin(a); x, y = np.sign(c) * np.abs(c) ** .30 * w, np.clip(s, 0, 1) ** .30 * h; p = o(v) + u_(v) * x[..., None]; p[..., 1] += y; m = u_(v) * (x / w)[..., None]; m[..., 1] += (y / h) ** 3; m /= np.maximum(np.linalg.norm(m, axis=-1, keepdims=True), 1e-6)
            t = T_[i] + l[i] * v; e = (sm(0, 70, t) if ends[0] else 1) * (sm(0, 70, T_[-1] - t) if ends[1] else 1) * sm(0, 26, y); return p + m * (e * 26 * np.clip(.35 + .75 * noise(p, (110, 80, 110), 3, 1900 + seed), 0, 1.4))[..., None]
        b.add(Chart(arch, (2 * h + 2 * w, l[i]), skin, U, vs, wear=0, dens=.95)); b.add(Chart(lambda u, v, o=o, u_=u_: o(1 - v) + u_(1 - v) * ((2 * u - 1) * w * 1.25)[..., None], (2.5 * w, l[i]), floor, (0, .1, .9, 1), 1 - vs[::-1], wear=0, dens=1.))
    k = 0
    for t in np.arange(sets * .55, T_[-1] - 40, sets):
        i = min(int(np.searchsorted(T_, t)) - 1, len(l) - 1); s = (t - T_[i]) / l[i]
        if min(s, 1 - s) * l[i] < 34: continue
        p = P[i] + (P[i + 1] - P[i]) * s; rt = v3(r[i][0], 0, r[i][1]); b.frame(p, M=np.stack([rt, v3(0, 1, 0), np.cross(rt, (0, 1, 0))], 1)); timber(b, w, h, rr, old and rr.random() < .35)
        if lamps and k % lamps == 0: lantern(b, (w * .52 * (1 if k // lamps % 2 else -1), h - 16, 0), 8, 1.5, *lit)
        k += 1
    b.frame(); return b
def timber(b, w, h, r, broken=False, W_=OLDW):
    """two props and a cap"""
    j = r.uniform(-4, 4); [b.beam((e * (w - 8), h - 8, 0), (e * (w - 4), -10, 0), 15, 15, (0, 0, 1), **W_) for e in (-1, 1)]; [b.beam((e * (w - 8), h - 46, 0), (e * (w - 42), h - 14, 0), 9, **W_) for e in (-1, 1)]
    if broken: b.beam((-w - 6, h - 4, 0), (4, h - 30, 3), 17, 16, (0, 1, 0), **W_); b.beam((w + 6, h - 4, 0), (-2, h - 24, -4), 17, 16, (0, 1, 0), **W_)
    else: b.beam((-w - 6, h - 5 + j * .5, 0), (w + 6, h - 5 - j * .5, 0), 18, 17, (0, 1, 0), **W_); [b.beam((x, h + 8, -30), (x, h + 5, 30), 26, 5, (0, 1, 0), 'planks', pal='mine', dens=.7) for x in (-w * .5, w * .45)]
def mouth(b, x, z, turn, w=G.HALF, h=G.HEAD, y=0., lamps=True, name=None, lit=(300, 2.4), stone=True):
    """what holds a tunnel's mouth open. It looks to +z before it's turned"""
    b.frame((x, y, z), turn); S = CAP if stone else None
    for e in (-1, 1):
        if stone: b.beam((e * (w + 11), h + 4, 6), (e * (w + 15), -4, 10), 34, 44, (0, 0, 1), CAP, end=CAP, **K); b.beam((e * (w + 15), 26, 12), (e * (w + 15), -4, 12), 46, 54, (0, 0, 1), CAP2, end=CAP2, **K); b.box(min(e * (w - 2), e * (w + 36)), -4, -10, max(e * (w - 2), e * (w + 36)), h, 36)
        else: b.beam((e * (w + 4), h + 6, 4), (e * (w + 9), -4, 7), 24, 26, (0, 0, 1), **OLDW)
        lamps and (b.beam((e * (w + 14), h - 22, 20), (e * (w + 14), h - 22, 52), 7, 8, (0, 1, 0), OLD, end=OLD, **K), lantern(b, (e * (w + 14), h - 24, 48), 5, 1.9, *lit))
    if stone: b.beam((-w - 44, h + 22, 10), (w + 44, h + 22, 10), 54, 44, (0, 1, 0), CAP2, end=CAP, **K); [tusk(b, (e * (w + 22), h + 38, 14), 74, 12, e * .45, .15) for e in (-1, 1)]
    else: b.beam((-w - 26, h + 12, 6), (w + 26, h + 12, 6), 30, 28, (0, 1, 0), **OLDW)
    name and plate(b, 0, h + 24, 34, name); return b.frame()
@paints.skin(3)
def mark(q, what='west', **_):
    """an iron plate with what's down there cut into it, for people who don't read"""
    c, h = skins.SKIN['iron'](q, rust=.55)[:2]; x, y = (q.U / q.W - .5) * 2, (q.V / q.H - .5) * 2; a = q.W / q.H; X = x * a; n = .04 * q.n(7, 2, 1911)
    if what == 'west': m = (np.abs(y + .55 - .25 * X * .3) < .09) | (np.abs(X - .0) < .05) & (y > -.5) & (y < .0) | (np.abs(X) < .52 - .22 * y) & (y > .0) & (y < .62) & ~((np.abs(X) < .36 - .2 * y) & (y > .12) & (y < .48))          # a bucket on a rope
    elif what == 'north': m = (np.abs(X) < .55) & (y > -.75) & (y < -.05) | (np.abs(X) < .12) & (y < -.7) | (np.abs(y - .62) < .11) & (np.abs(X) < 1.0) | (np.abs(np.abs(X) - .3) < .07 + .1 * (y - .1)) & (y > .12) & (y < .38)          # what comes down, and on what
    elif what == 'east': m = (np.abs(np.abs(X) - .72) < .11) & (y > -.6) & (y < .75) | (np.abs(y + .62) < .12) & (np.abs(X) < .95) | (np.hypot(X, y - .35) < .22) & ~(np.hypot(X, y - .35) < .10)          # props, and somebody's lamp gone out
    else: m = (np.abs(X) + np.abs(y) * .62 < .52) & ~((np.abs(X) + np.abs(y) * .62 < .34)) | (np.abs(X) < .04) & (np.abs(y) < .6)          # a stone
    m = sm(-.02, .02, m * 1. - .5 + n); return mix(c, ramp(.6 + .2 * n, '#6a3414', '#c08030', '#ffd890') * np.ones_like(c), m * .85), h - 1.5 * m, dict(glow=(m * .10)[..., None] * np.array([1., .6, .25]))
def plate(b, x, y, z, what, w=92., h=54.): b.beam((x - w / 2 - 4, y, z), (x + w / 2 + 4, y, z), 6, h + 8, (0, 1, 0), OLD, end=OLD, **K); b.flat((x - w / 2, y + h / 2, z + 3.6), (w, 0, 0), (0, -h, 0), ('mark', dict(what=what)), wear=.3, dens=1.5); [chain(b, (x + e * w * .4, y + h / 2 + 22, z), (x + e * w * .4, y + h / 2, z), 6) for e in (-1, 1)]
# ---------------------------------------------------------------- boards and iron
def fence(b, a, c, step=95.):
    """two rails, and posts that go down past the boards"""
    a, c = v3(*a), v3(*c); L = np.linalg.norm(c - a); n = max(1, round(L / step)); b.frame(); [b.beam(p + [0, 52, 0], p - [0, 16, 0], 8, 8, (0, 0, 1) if abs((c - a)[0]) > abs((c - a)[2]) else (1, 0, 0), **OLDW) for p in np.linspace(a, c, n + 1)]; [b.beam(a + [0, y, 0], c + [0, y, 0], 5, 9, (0, 1, 0), dens=.7, skin='timber', pal='mine') for y in (24, 44)]; return b
def deck(b, x0, z0, x1, z1, y, skin=BOARDS, thick=20., joists=110.):
    """boards on beams, level"""
    b.frame(); w, d = x1 - x0, z1 - z0; b.flat((x0, y, z0), (w, 0, 0), (0, 0, d), skin, wear=.4); b.flat((x0, y - 6, z1), (w, 0, 0), (0, 0, -d), UNDER, wear=0, dens=.6); m = y - thick / 2 - 1.
    [b.beam((x0 - 5, m, z), (x1 + 5, m, z), 11, thick, (0, 1, 0), **PITCH) for z in (z0 + 2, z1 - 2)]; [b.beam((x, m, z0 - 4), (x, m, z1 + 4), 11, thick, (0, 1, 0), **PITCH) for x in (x0 - 4, x1 + 4)]
    if w > d: [b.beam((x, y - 14, z0), (x, y - 14, z1), 11, 14, (0, 1, 0), **PITCH) for x in np.arange(x0 + joists, x1 - 30, joists)]
    else: [b.beam((x0, y - 14, z), (x1, y - 14, z), 11, 14, (0, 1, 0), **PITCH) for z in np.arange(z0 + joists, z1 - 30, joists)]
    return b
def slope(b, a, c, w, rail=(-1, 1), props=()):
    """boards laid across, up or down from a to c. props: how far along it stands on something, and on what height"""
    b.frame(); a, c = v3(*a), v3(*c); t = c - a; L = np.linalg.norm(t); r = np.cross(t, (0, 1, 0)); r *= w / np.linalg.norm(r); n = np.cross(r, t); n /= np.linalg.norm(n); up = v3(0, 1, 0)
    b.four(c - r, c + r, a + r, a - r, ('planks', dict(pal='mine', wide=19., along='u', nails=60.)), wear=.4); b.four(a - r - n * 7, a + r - n * 7, c + r - n * 7, c - r - n * 7, UNDER, wear=0, dens=.6); u = r / np.linalg.norm(r)
    [b.beam(a + e * (r + u * 4) - up * 11, c + e * (r + u * 4) - up * 11, 11, 21, (0, 1, 0), **PITCH) for e in (-1, 1)]; [b.beam(a + t * k - r * .92 + n * 1., a + t * k + r * .92 + n * 1., 6, 5, n, **OLDW) for k in np.arange(34, L - 20, 46) / L]; [fence(b, a + r * e, c + r * e) for e in rail]
    for k, y in props:
        p = a + t * k; [b.beam(p + e * r * .85 - up * 14, v3(*(p + e * r * 1.05)[[0]], y, (p + e * r * 1.05)[2]), 17, 17, r, **OLDW) for e in (-1, 1)]; b.beam(p - r - up * 24, p + r - up * 24, 16, 18, (0, 1, 0), **PITCH)
        if p[1] - y > 120: h = p[1] - y; b.beam(p - r * .95 - up * h * .25, p + r * .95 - up * h * .8, 8, **OLDW)
    return b
def rails(b, P, gap=60., step=56., smooth=True, sleepers=True):
    """iron on timber, as takings.rails has it"""
    b.frame(); P = G.curve(P) if smooth else np.array(P, float); d = np.diff(P, axis=0); L = np.linalg.norm(d, axis=1); s = np.concatenate([[0], np.cumsum(L)]); at_ = lambda k: np.array([np.interp(k, s, P[:, j]) for j in range(3)]); rt = lambda k: (lambda t: np.cross(t, (0, 1, 0)) / np.linalg.norm(np.cross(t, (0, 1, 0))))(at_(min(k + 3, s[-1])) - at_(max(k - 3, 0))); q = sorted({0., s[-1], *[float(x) for x in s[1:-1]]}); n = 8
    for e in (-1, 1): X = [at_(k) + rt(k) * e * gap / 2 + [0, 4.4, 0] for k in q]; [b.tube(X[i:i + n], 3., IRON, 4, up=(0, 1, 0), turn=45, dens=.9) for i in range(0, len(X) - 1, n - 1) if len(X[i:i + n]) > 1]
    for i, k in enumerate(np.arange(20, s[-1] - 8, step) if sleepers else ()): p, r = at_(k), rt(k); j = 3 * (skins.hsh(np.array(float(i)), 2.) - .5); t = np.cross((0, 1, 0), r); b.beam(p - r * (gap * .78 + j) + [0, .2, 0], p + r * (gap * .78 - j) + [0, .2, 0], 17, 4.6, (0, 1, 0), dens=.7, skin='timber', pal=('mine', 'pitch')[i % 3 == 0])
    return b
def buffer_(b, x, z, turn, y=0.):
    """where the track ends"""
    b.frame((x, y, z), turn); [b.beam((e * 34, 46, 0), (e * 34, -10, 0), 15, 15, (0, 0, 1), **PITCH) for e in (-1, 1)]; [b.beam((e * 34, 40, -2), (e * 34, 0, -44), 11, 12, (0, 1, 0), **PITCH) for e in (-1, 1)]; b.beam((-50, 32, 6), (50, 32, 6), 16, 20, (0, 1, 0), 'timber', pal='red', dens=.8); [b.turned([(.1, 38), (9, 37), (9, 26), (.1, 25)], OLD, 8, (e * 30, 14), dens=.9) for e in (-1, 1)]; return b.frame()
def post(b, x, z, y=0., h=170., turn=0., lit=(330, 2.5), s=2.3, box=True):
    """a lamp for people twice as heavy as they're tall"""
    b.frame((x, y, z), turn); b.beam((0, h + 26, 0), (0, -6, 0), 14, 14, (0, 0, 1), **OLDW); b.beam((-8, h + 10, 0), (44, h + 10, 0), 10, 11, (0, 1, 0), **OLDW); b.beam((0, h - 26, 0), (28, h + 6, 0), 7, **OLDW); lantern(b, (36, h + 6, 0), 8, s, *lit); [b.beam((e * 16, 7, 0), (0, 34, 0), 9, **OLDW) for e in (-1, 1)]; box and b.box(-9, 0, -9, 9, h, 9); return b.frame()
def ladder_(b, x, z, y0, y1, w=34.): [b.beam((x + e * w / 2, y1 + 12, z), (x + e * w / 2, y0, z), 5.5, 6, (0, 0, 1), **OLDW) for e in (-1, 1)]; [b.beam((x - w / 2 - 3, y, z + 1), (x + w / 2 + 3, y, z + 1), 4.5, 4.5, **OLDW) for y in np.arange(y0 + 12, y1, 16.)]
def tower(b, x, z, w, n, y=0., arm=0, turn=0., seed=1):
    """scaffolding, takings.tower's legs and floors, with what makes one: braces, ladders that begin where nobody can reach, a hoist"""
    r = np.random.default_rng(seed); b.frame((x, y, z)); H = n * 150
    for a in (-1, 1):
        for c in (-1, 1): b.beam((a * w + r.uniform(-4, 4), H + r.uniform(30, 90), c * w), (a * w, -5, c * w), 17, 17, (0, 0, 1), **OLDW)
    for i in range(1, n + 1):
        h = 150 * i; m = 7; [b.beam((-w - 14 - r.uniform(0, 14), h - 4, (j + .5) / m * 2 * (w + 14) - w - 14), (w + 14 + r.uniform(0, 14), h - 4, (j + .5) / m * 2 * (w + 14) - w - 14), 2 * (w + 14) / m - 2, 7, (0, 1, 0), 'planks', dens=.7, pal=('mine', 'dark', 'pitch')[int(r.integers(3))]) for j in range(m) if i == 1 or r.random() > .12]; [b.beam((-w - 18, h - 13, c * w), (w + 18, h - 13, c * w), 10, 12, (0, 1, 0), **PITCH) for c in (-1, 1)]; e = 1 if i % 2 else -1
        for c in (-1, 1): b.beam((-e * w, h - 140, c * (w + 10)), (e * w, h - 20, c * (w + 10)), 7, **OLDW)
        if i < n: ladder_(b, e * w * .3, w + 12, h, h + 150)
        if i in (1, n): lantern(b, (-e * w * .5, h + 130 if i < n else h + 60, w * .8), 10, 2.2, 260, 2.); i == n and b.beam((-e * w * .5, h + 62, w), (-e * w * .5, h + 62, w * .7), 6, **OLDW)
    for a in (-1, 1): b.beam((a * (w + 10), 10, -w), (a * (w + 10), 130, w), 7, **OLDW)
    if arm: b.frame((x, y, z), turn); b.beam((-w * .8, H + 70, 0), (arm, H + 108, 0), 15, 18, (0, 1, 0), **OLDW); b.beam((0, H - 6, 0), (0, H + 92, 0), 18, **OLDW); L = H * .55; chain(b, (arm - 8, H + 104, 0), (arm - 8, H + 104 - L, 0), 9); tub(b, arm - 8, H + 74 - L, 0, 26)
    return b.frame()
def tub(b, x, y, z, r=30., load='oregravel', ropes=30.):
    """an iron bucket on three chains"""
    b.turned([(r, y), (r * 1.12, y - 4), (r * 1.02, y - r * .9), (r * .66, y - r * 1.55), (.5, y - r * 1.6)], ('plate', dict(wide=30., high=26.)), 11, (x, z), **K); b.disc((x, y - 3, z), (0, 1, 0), r * .98, load, sides=11, wear=0); [chain(b, (x + np.sin(t) * r, y, z + np.cos(t) * r), (x, y + ropes, z), 5) for t in (0, 2.1, 4.2)]
# ---------------------------------------------------------------- what they're after
def gem(b, p, l, w, d=(0, 1, 0)):
    """one crystal: it stands at p and points along d"""
    p, d = v3(*p), v3(*d); d /= np.linalg.norm(d); b.tube([p + d * l, p + d * l * .80, p], [.5, w, w * .82], 'amethyst', 6, wear=0, dens=1.2)
def crystals(b, x, y, z, k=1., seed=0, n=8, lit=(250, 2.3), box=True, rock=True):
    """a cluster as they stand in the floor, as large as takings.stones"""
    r = np.random.default_rng(seed); b.frame((x, y, z)); gem(b, (0, -8, 0), 200 * k, 24 * k, (r.normal(0, .10), 1, r.normal(0, .10)))
    for i in range(n): a = 6.283 * i / n + r.uniform(-.3, .3); q = r.uniform(.55, 1.25); gem(b, (np.sin(a) * 26 * k, -6, np.cos(a) * 26 * k), 105 * k * q, 15 * k * (.7 + .4 * q), (np.sin(a) * r.uniform(.3, .75), 1, np.cos(a) * r.uniform(.3, .75)))
    rock and b.turned([(.1, 20 * k), (34 * k, 17 * k), (58 * k, 7 * k), (70 * k, -6)], ('dug', dict(gem=.7)), 11, wob=lambda a, v: 1 + .10 * np.sin(3 * a + seed) + .06 * np.sin(5 * a), wear=0, dens=.9); b.lamp((0, 120 * k, 0), VIOLET, *lit, False); [b.lamp((np.sin(a) * 74 * k, 40, np.cos(a) * 74 * k), VIOLET, lit[0] * .5, lit[1] * .42, False) for a in (0, 2.1, 4.2)]; return b.frame()
def growth(b, p, n, k=1., seed=0, lit=(150, 1.5)):
    """some that stick out of a wall. n: which way it looks"""
    r = np.random.default_rng(seed); p, n = v3(*p), v3(*n); u = np.cross(n, (0, 1, .01)); u /= np.linalg.norm(u); w = np.cross(u, n); b.frame()
    for i in range(6): a = r.uniform(0, 6.28); q = r.uniform(0, 30) * k; d = n + (u * np.cos(a) + w * np.sin(a)) * r.uniform(.1, .7); gem(b, p + (u * np.cos(a) + w * np.sin(a)) * q - n * 14, r.uniform(50, 120) * k, r.uniform(8, 15) * k, d)
    b.lamp(p + n * 60 * k, VIOLET, *lit, False); return b
def fungi(b, x, y, z, k=1., seed=0, n=6, lit=(150, 1.25)):
    """caps that give a light of their own, on the floor, or on a wall if one likes"""
    r = np.random.default_rng(seed); b.frame((x, y, z))
    for i in range(n): a, q = r.uniform(0, 6.28), r.uniform(4, 30) * k; s = r.uniform(.5, 1.25) * k; c = (np.sin(a) * q, np.cos(a) * q); b.lathe([(2.6 * s, 26 * s), (3.6 * s, -3)], 'stalk', 6, c, dens=1.); b.turned([(.1, 37 * s), (7 * s, 35 * s), (15 * s, 28 * s), (16 * s, 24 * s), (3 * s, 26 * s)], 'fungus', 9, c, wear=0, dens=1.3)
    b.lamp((0, 46 * k, 0), GLOWCAP, *lit, False); return b.frame()
def ledgeframe(b, loop, e, s, y):
    """stand at a wall of a loop: x to the right as one looks at it, z out of it"""
    a, c = np.array(loop[e], float), np.array(loop[(e + 1) % len(loop)], float); t = (c - a) / np.linalg.norm(c - a); p = a + t * s; r = v3(t[0], 0, t[1]); return b.frame((p[0], y, p[1]), M=np.stack([r, v3(0, 1, 0), np.cross(r, (0, 1, 0))], 1))
def hole(b, w=46., h=92., seed=1, down=0., lit=(210, 1.9), arm=False):
    """a gallery high in a wall, with a floor before it for whoever works there; stand there first (ledgeframe). down: how far its ladder goes"""
    r = np.random.default_rng(seed); b.flat((-w, h, 4), (2 * w, 0, 0), (0, -h, 0), 'black', wear=0, dens=.3); [b.beam((e * (w + 5), h + 6, 8), (e * (w + 7), -6, 8), 17, 18, (0, 0, 1), **OLDW) for e in (-1, 1)]; b.beam((-w - 22, h + 10, 9), (w + 22, h + 10, 9), 22, 19, (0, 1, 0), **OLDW)
    W_ = w + 44; [b.beam((-W_ - r.uniform(0, 16), -4, z), (W_ + r.uniform(0, 16), -4, z), 21, 7, (0, 1, 0), 'planks', dens=.7, pal=('mine', 'dark')[j % 2]) for j, z in enumerate((14, 37, 60, 83))]; [(b.beam((x, -13, 0), (x, -13, 96), 11, 13, (0, 1, 0), **PITCH), b.beam((x, -88, 3), (x, -18, 84), 10, **PITCH)) for x in (-W_ + 12, W_ - 12)]; [b.beam((x, 46, 90), (x, -8, 90), 7, **OLDW) for x in (-W_ + 6, W_ - 6)]; b.beam((-W_, 42, 90), (W_, 42, 90), 6, 8, (0, 1, 0), **OLDW)
    lantern(b, (w * .6 * (1 if seed % 2 else -1), h + 4, 30), 6, 2.1, *lit); down and ladder_(b, (W_ - 34) * (1 if seed % 2 else -1), 98, -down, 4)
    if arm: b.beam((0, h + 26, -4), (0, h + 34, 150), 13, 15, (0, 1, 0), **OLDW); chain(b, (0, h + 28, 142), (0, h - 190, 142), 8); tub(b, 0, h - 220, 142, 24)
    return b
# ---------------------------------------------------------------- painting
class Mine(Halls):
    ME, NAME = 'mines.py', 'takings'
    def __init__(s): super().__init__(); s.amb = np.array((.20, .185, .225)); s.part_ = {}
    def fill(s, b, name): n = len(s.charts); city.Hold.set(s, b, name); s.of += [name] * (len(s.charts) - n)
    def put(s, name, w, at_, facing):
        """something that moves (mine_moving), painted where it stands; packed again round its own middle"""
        n = 'takings_' + name; M = yaw(180 - facing); s.moving[n] = (v3(*at_), facing); k = len(s.charts); s.charts += [(c.moved(M, v3(*at_)), s.weather, v3(0, -9999, 0), 'model:' + n) for c in w.charts]; s.of += ['moving'] * (len(s.charts) - k)
    moving = {}
    def key(s, name): return hashlib.sha1(b''.join(open(os.path.join(HERE, f), 'rb').read() for f in ('mines.py', 'paints.py', 'dwell.py', 'demon.py', 'idol.py', f'mine_{name}.py')) + repr((form.DENS, [[round(float(v), 1) for v in q[0].ravel()] for q in s.grey.q])).encode()).hexdigest()[:12]
    def light_(s): return land.Light(np.concatenate([V[F] for (c, *_, n), (V, F, _u) in zip(s.charts, s.meshes) if len(F) and c.draw and not (c.two or c.k.get('clear') or n.startswith('model:'))]))
    def paint(s):
        t = time.time(); s.shapes(); d = os.path.join(heights.ROOT, 'out', 'workshop', 'hold'); os.makedirs(d, exist_ok=True); F = {(n, i): os.path.join(d, f'{s.NAME}_{n}_{i}_{s.key(n)}.pkl') for n, k in PARTS.items() for i in range(k)}
        for f in os.listdir(d):
            f = os.path.join(d, f)
            if os.path.basename(f).startswith(s.NAME + '_') and f.endswith('.pkl') and f not in F.values() and time.time() - os.path.getmtime(f) > 3600: os.remove(f)
        J = [subprocess.Popen([sys.executable, os.path.join(HERE, s.ME), n, str(i), f], env={**os.environ, 'NUMBA_NUM_THREADS': '2'}) for (n, i), f in F.items() if not os.path.exists(f)]
        if any([j.wait() for j in J]): sys.exit('a part went wrong')
        s.pics = {}
        for (n, _i), f in F.items(): m = [j for j, o in enumerate(s.of) if o == n]; s.pics.update({m[j]: v for j, v in pickle.load(open(f, 'rb')).items()})
        print(f'  {len(s.pics)} charts, {sum(p[0].shape[0] * p[0].shape[1] for p in s.pics.values())} texels, {sum(len(j[1]) for j in s.meshes)} triangles, {time.time() - t:.0f} s', flush=True)
    def part(s, name, k, file):
        t = time.time(); s.shapes(); s.rays = s.light_(); size = lambda c: [int(np.clip(np.ceil(x * form.DENS * c.dens), 3, 2040)) for x in c.size]; all_ = [i for i, o in enumerate(s.of) if o == name]; load = np.zeros(PARTS[name]); mine = []; G_ = {}
        for i in sorted((i for i in all_ if s.charts[i][0].draw and len(s.meshes[i][1])), key=lambda i: -np.prod(size(s.charts[i][0]))): j = int(load.argmin()); load[j] += np.prod(size(s.charts[i][0])) + 2500; j == k and mine.append(i)
        for i in mine:
            c = s.charts[i][0]; w, h = size(c); u, v = np.meshgrid((np.arange(w) + .5) / w, (np.arange(h) + .5) / h); P = c.pts(u, v).astype(np.float32)
            if c.polys is not None or c.flat is not None or (len(c.us) == 2 and len(c.vs) == 2): N = np.cross(P[-1, 0] - P[0, 0], P[0, -1] - P[0, 0]); N = np.broadcast_to(N / max(np.linalg.norm(N), 1e-9), P.shape)
            else: N = land.normals(land.gaussian_filter(P, (1.2, 1.2, 0), mode='nearest'))
            bad = ~(np.linalg.norm(N, axis=-1) > .5); N = np.where(bad[..., None], [0, 1., 0], N) if bad.any() else N; R = P
            if c.polys is None and (len(c.us) > 2 or len(c.vs) > 2): R = s.net(c, u, v).astype(np.float32); R = R + N * np.where(np.abs(R - P).max() > .3, 1.5, 0.)
            G_[i] = (P, N, w, h, R)
        lo, hi = (f([f(g[0].reshape(-1, 3), 0) for g in G_.values()], 0) for f in (np.min, np.max)); s.lamps = [l for l in s.lamps if np.linalg.norm(np.maximum(np.maximum(lo - l[0], l[0] - hi), 0)) < l[2] * 3]
        _sk, nr, sn = s.over(mine, G_, 3); at_ = {i: j for j, i in enumerate(all_)}; out = {at_[i]: s.one(i, *s.charts[i][:3], *G_[i][:4], None, nr[i], sn[i]) for i in mine}
        pickle.dump(out, open(file + '.new', 'wb'), 4); os.replace(file + '.new', file); print(f'  {name} {k}: {len(mine)} charts, {sum(np.prod(p[0].shape[:2]) for p in out.values())} texels, {len(s.lamps)} lamps, {time.time() - t:.0f} s', flush=True)
def whole():
    s = Mine(); s.grey = G.build(); s.moving = {}
    for i, n in enumerate(PARTS):
        m = __import__('mine_' + n)
        if n == 'moving': m.fill(s); continue
        b = city.leaves(Build(60 + i)); m.fill(b, s); s.fill(b, n)
    return s
if __name__ == '__main__': sys.modules['mines'] = sys.modules['__main__']; whole().part(sys.argv[1], int(sys.argv[2]), sys.argv[3])
