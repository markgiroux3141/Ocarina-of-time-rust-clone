"""The road over the snow, painted: the last stretch before the Grin. climb.py says where everything is and stays what Link walks on; what's here is only seen, but for the rocks,
the trees and the hut. It's painted as the Grin is (front.py), and DRAFT=1 paints a quarter as fine."""
import os, sys
import numpy as np
os.environ.setdefault('WORKSHOP_WORLD', 'hold'); os.environ.setdefault('WORKSHOP_PLACE', 'snow')
HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path[:0] = [p for p in (HERE, os.path.join(SHOP, 'craft'), SHOP) if p not in sys.path]
import front as F
from front import Front, Site, Build, Chart, vec, yaw, noise, sm, tusk, block, form, skins, mix, ramp, land, paints, boulder, chain, lantern, COAL, BURNT, SLAG, CAP, CAP2, PLATE, OLD, IRON, K, PITCH, cloth, prop, heap, spikes, glow_
from dwell import entrance, moves, door_id, window
from buildings.designs import nature
from scipy.spatial import cKDTree
import climb as C
S = C.SNOW; HALF = 46.
# ---------------------------------------------------------------- what it's made of
def _line(ways):
    P = np.concatenate([np.stack([np.interp(np.arange(0, w.long, 9.), w.t, w.P[:, k]) for k in (0, 1)], 1) for w, _, _ in ways]); k = np.concatenate([np.linspace(a, b, len(np.arange(0, w.long, 9.))) for w, a, b in ways]); return cKDTree(P), k
ROAD, PATH = _line([(S, 0, 1), (C.SNOW_ON[0], 0, 0), (C.SNOW_ON[1], 1, 1)]), _line([(C.HUT, 0, 1)])
def off(line, x, z):
    """how far from a way's middle, and how far along it"""
    d, i = line[0].query(np.stack([x.ravel(), z.ravel()], 1)); return d.reshape(x.shape), line[1][i].reshape(x.shape)
DOWN = C.crack(); FIRES = cKDTree(np.array([[p[0], p[2]] for p in C.poles(lambda x, z: 0.)]))
@paints.skin(1)
def snowroad(q, **_):
    """snow, with rock where it's too steep for it; a track trodden by the heavy, the flags under it showing more the nearer the gate, and a bare patch round each fire"""
    x, y, z = q.P[..., 0], q.P[..., 1], q.P[..., 2]; n, f, g = q.n(170, 3, 1401), q.n(36, 3, 1402), q.n(7, 3, 1403); c, h = skins.snow_(q); c = c * (1 + .05 * n)[..., None]; N = land.normals(q.P)[..., 1]
    r = skins.SKIN['rock'](q, pal='dark'); steep = sm(1.10, 1.40, n + .55 * f + 3.2 * (1 - N)); ledge = sm(.10, .34, q.n((230, 15, 230), 3, 1511) + .25 * f) * sm(.16, .44, N); d, k = off(ROAD, x, z); p, _k = off(PATH, x, z); p = p + 14; X, Z = x - DOWN[0][0], z - DOWN[0][2]; a = X * DOWN[2][0] + Z * DOWN[2][2]; d = d + 400 * (np.abs(X * DOWN[1][0] + Z * DOWN[1][2] - C.bend(a)) < 136) * (np.abs(a) < C.CRACK + 60)          # nobody has laid a road down in the crack
   
    c, h = land.over((c, h), (r[0], np.broadcast_to(r[1], x.shape)), steep * (1 - ledge) * sm(HALF + 30, HALF + 110, np.minimum(d, p)))
    e = np.minimum(d, p + 6) - HALF + 15 * f + 5 * g; s = sm(16, -10, e); c = mix(c, c * np.array([.80, .80, .84]) * (1 + .10 * g + .10 * q.n((16, 5, 16), 2, 1512))[..., None], s * .9); h = h - 2. * s + 1.8 * sm(26, 6, e) * sm(-8, 6, e)          # what's trodden down, and what's thrown up beside it
    a = sm(9, 4, np.abs(np.minimum(d, p) + 4 * f - 19)); c = mix(c, c * np.array([.80, .81, .88]), a * .7); h = h - 1.6 * a          # where the sledges run
    much = np.interp(k, [0, .30, .585, .605, .67, .69, .85, 1], [-.35, -.2, -.05, .75, .75, .05, .25, .75]); D, i, _o = land.cells(np.stack([x, 0 * x, z], -1), (50, 1e6, 44), 1404, .8); fl = ramp(.50 + .22 * (i - .5) + .06 * g + .05 * f, *skins.STONE['cold']) * (.45 + .55 * sm(.02, .08, D))[..., None]; fh = 3. * sm(.01, .11, D) + .5 * g + 1.6 * (i - .5)
    w = np.maximum(sm(.10, .03, D), sm(-.15, .25, 1.1 * n + .8 * f + .9 * (i - .5) - 2. * much + .7)); fl, fh = land.over((fl, fh), (c, h), w); c, h = land.over((c, h), (fl, fh), sm(6, -12, d - HALF + 15 * f + 5 * g))
    t = FIRES.query(np.stack([x.ravel(), z.ravel()], 1))[0].reshape(x.shape) + 24 * f + 7 * g; b = skins.SKIN['rubble'](q, pal='dark', size=(20, 9, 20)); c = mix(c, c * np.array([.80, .76, .76]), sm(100, 56, t)); return land.over((c, h), (b[0] * .55, b[1] - 2.), sm(58, 42, t))
@paints.skin(1)
def chasm(q, **_):
    """the crack's sides: black rock, blue ice that ran down it, and snow wherever it could lie"""
    v = q.V / q.H; r = skins.SKIN['rock'](q, pal='dark'); c, h = r[0] * (.62 + .38 * sm(.7, .1, v))[..., None], np.broadcast_to(r[1], v.shape); a, b = q.n((70, 520, 70), 3, 1521), q.n((13, 160, 13), 2, 1522); m = sm(.16, .30, a + .28 * b + .22 * v - .10); i = ramp(.30 + .22 * b + .16 * a + .10 * v, '#0c2c42', '#1c5674', '#4692b0', '#a4d6e4', '#eefaff'); c, h = land.over((c, h), (i, 2.4 * b + 3), m)
    N = land.normals(q.P)[..., 1]; return land.over((c, h), skins.snow_(q), sm(.30, .46, N + .10 * q.n(26, 3, 1523) + .5 * sm(.07, 0, v)))
@paints.skin(2)
def glaze(q, **_):
    """a pond right through: black where it's deep, white where it has cracked, and snow blown over it"""
    n, f, g = q.n(150, 3, 1531), q.n(40, 3, 1532), q.n(9, 2, 1533); P = np.stack([q.P[..., 0], 0 * q.U, q.P[..., 2]], -1); w = np.stack([26 * q.n(70, 2, 1534), 0 * q.U, 26 * q.n(70, 2, 1535)], -1); D, i, _o = land.cells(P + w, (210, 1e6, 210), 1536, .9); E, j, _o = land.cells(P + w * .6, (74, 1e6, 74), 1537, .9)
    c = ramp(.34 + .16 * n + .07 * f + .05 * (i - .5), '#0a2436', '#164a64', '#2f7c98', '#7ab8ca', '#dcf0f6'); c = c + (.42 * sm(.022, .004, D) * sm(-.5, .1, f) + .10 * sm(.10, .0, D) + .20 * sm(.022, .004, E) * sm(0, .4, n) + .10 * sm(.5, .7, g) * sm(.1, .4, f))[..., None] * np.array([.86, .97, 1.])
    s = sm(.16, .34, q.n((120, 60, 60), 3, 1538) + .30 * f + .25 * sm(.80, 1.02, np.hypot((q.P[..., 0] - C.POND[0]) / 1.25, q.P[..., 2] - C.POND[2]) / C.POND_R)); return land.over((c, 0 * n), skins.snow_(q), s * .92)
@paints.skin(2)
def icefall(q, **_):
    """water that was falling when it stopped"""
    a, b = q.n((22, 400, 22), 3, 1541), q.n((7, 170, 7), 2, 1542); v = q.V / q.H; c = ramp(.52 + .24 * a + .13 * b - .10 * v, '#164058', '#2f7694', '#6cb0c8', '#b8e0ec', '#f6fcff'); N = land.normals(q.P)[..., 1]; return land.over((c, 3 * a + 1.6 * b), skins.snow_(q), sm(.56, .74, N + .12 * a))
@paints.skin(2)
def hollow(q, **_): x, y = (q.U / q.W - .5) * 2, q.V / q.H; r = np.hypot(x, (y - .75) * 1.3); return 0 * q.P + .01, 0 * x, dict(glow=ramp(np.clip(.62 - .75 * r + .10 * q.n(18, 3, 1551), 0, 1), '#01060c', '#062236', '#1c5a7a', '#58a8c6'))
@paints.skin(1)
def snowy(q, **_): c, h = skins.snow_(q); return c, h
# ---------------------------------------------------------------- the ground
def ground(L):
    b = Build(1); w = C.PIECE * C.CELL
    for i, j in L.pieces():
        P, d, on, _b = L.piece(i, j); x0, z0 = P[0, 0, 0], P[0, 0, 2]; n = len(P); t = np.linspace(0, 1, n); long = lambda a: float(np.linalg.norm(np.diff(P, axis=a), axis=-1).sum(a).mean()); near = d.min()
        c = Chart(lambda u, v, x0=x0, z0=z0: (lambda x, z: np.stack([x, L.h(x, z), z], -1))(x0 + w * u, z0 + w * v), (long(1), long(0)), 'snowroad', t, t, wear=0, dens=1.12 if near < 20 else (.8 if near < 180 else .42)); b.add(c); e = np.arange((n - 1) ** 2)[on.ravel()]; a = e // (n - 1) * n + e % (n - 1); T = np.stack([np.stack([a, a + n, a + n + 1], 1), np.stack([a, a + n + 1, a + 1], 1)], 1).reshape(-1, 3); U, V_ = np.meshgrid(t, t); r = (P.reshape(-1, 3), T, np.stack([U.ravel(), V_.ravel()], -1)); b.charts[-1].mesh = lambda r=r: r
    return b
PEAKS = [(200, -8300, 4700, 4300), (-3900, -6300, 2500, 3000), (4300, -5600, 2700, 3000), (-6600, -900, 2700, 3200), (-5600, 3600, 2300, 2700), (6500, -300, 3000, 3300), (5600, 4300, 2200, 2600), (-2700, 8600, 2900, 2500), (900, 9300, 3500, 2700), (4000, 8400, 2700, 2300)]
def far(L):
    """the country round it, that nobody gets to: the Tor's own head to the north, and to the south what one has climbed out of"""
    b = Build(2)
    def out(x, z):
        P = np.stack([x, 0 * x, z], -1); y, d = L.v.h(x, z, True); r = 1 - 1.6 * np.abs(noise(P, 700, 4, 31)); H = np.max([h * np.clip(1 - np.hypot(x - cx, z - cz) / R, 0, 1) ** 1.12 for cx, cz, h, R in PEAKS], 0); base = np.interp(z, [-9000, -3500, 2600, 5200, 9500], [1500, 1150, 420, -1100, -2300]) + H * (.80 + .30 * r) + 150 * r; k = sm(640, 2300, d); return y - (75 * sm(640, 480, d) + 420 * sm(520, 200, d)) * (1 - k) + (base - y) * k
    G = np.linspace(-10200, 10200, 73); n = 12
    for i in range(6):
        for j in range(6):
            x, z = G[j * n:j * n + n + 1], G[i * n:i * n + n + 1]; X, Z = np.meshgrid(x, z); d = L.v.off(X, Z)[0]; skip = []
            for a in range(n):
                for e in range(n):
                    if d[a:a + 2, e:e + 2].max() < 470: skip.append((e / n, (e + 1) / n, a / n, (a + 1) / n))
            if len(skip) < n * n: b.add(Chart(lambda u, v, x=x, z=z: out(x[0] + (x[-1] - x[0]) * u, z[0] + (z[-1] - z[0]) * v), (3400, 3400), 'farland', np.linspace(0, 1, n + 1), np.linspace(0, 1, n + 1), skip=skip, wear=0, dens=.17)); P_ = b.charts[-1].P; b.charts[-1].P = lambda u, v, P_=P_, x=x, z=z: np.stack([x[0] + (x[-1] - x[0]) * u, P_(u, v), z[0] + (z[-1] - z[0]) * v], -1)
    return b
def crack(L):
    """its sides, all the way round: they lie over the ground's own, which are too steep to be painted from above"""
    b = Build(3); o, t, n, y0, _d = C.crack(); long = C.CRACK + 6; R = 60.; w0, w1 = 84., 150.
    def ring(u, w, grow):
        """once round, from its near right corner, seen from inside from left to right. w: half as wide"""
        l = long + grow; r = min(R, w - 1); Q = np.array([(w, l - r), (w, -l + r), (w - r * .3, -l + r * .3), (w - r, -l), (-w + r, -l), (-w + r * .3, -l + r * .3), (-w, -l + r), (-w, l - r), (-w + r * .3, l - r * .3), (-w + r, l), (w - r, l), (w - r * .3, l - r * .3), (w, l - r)]); a = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]); a /= a[-1]; return np.interp(u, a, Q[:, 0]), np.interp(u, a, Q[:, 1])
    def P(u, v):
        k = v ** .75; s0, q0 = ring(u, w1, 66.); s1, q1 = ring(u, w0, 0.); s, q = s0 + (s1 - s0) * k, q0 + (q1 - q0) * k; s = s + C.bend(q); at = lambda s_, q_: (o[0] + t[0] * s_ + n[0] * q_, o[2] + t[2] * s_ + n[2] * q_); x, z = at(s, q); xt, zt = at(s0 * 1.05 + C.bend(q0), q0 * 1.015); top = L.h(xt, zt) + 1.5; low = L.v.floor - 14; y = top + (low - top) * v
        m = 16 * sm(0, .10, v) * sm(1.02, .9, v) * (.55 + 1.1 * noise(np.stack([x, y, z], -1), (110, 70, 110), 4, 1551)) + 7 * sm(0, .03, v) * sm(.12, .03, v); l = np.maximum(np.hypot(s1, q1 * w0 / long), 1); return np.stack([x - (t[0] * s1 + n[0] * q1 * w0 / long) / l * m, y, z - (t[2] * s1 + n[2] * q1 * w0 / long) / l * m], -1)
    m = 8; [b.add(Chart(lambda u, v, i=i: P((u + i) / m, v), (2 * (long * 2 + 2 * w1) / m, 470), 'chasm', np.linspace(0, 1, 12), np.linspace(0, 1, 10) ** 1.2, wear=0, dens=1., solid='wall_nograb')) for i in range(m)]; r = np.random.default_rng(5)
    for u in r.uniform(0, 1, 60):          # icicles from its lip
        p = P(np.array(u), np.array(.035)); q = P(np.array(u), np.array(.30)); c = vec(o[0], p[1], o[2]) + n * ((p - o) @ n); d = c - p; d = d / max(np.linalg.norm(d), 1); l = r.uniform(24, 80); p = p + d * 5; b.tube([p + [0, 8, 0], p + [0, -l * .4, 0] + d * 2, p + [0, -l, 0] + d * 2], [r.uniform(5, 9), 4.2, .4], 'ice', 5, dens=.8, wear=0)
    return b
def pond(L):
    b = Build(4); y = L.v.pond + 3; X, Z = (C.POND_R + 8) * 1.25, C.POND_R + 8; a = np.linspace(0, 2 * np.pi, 33)[:-1]; b.add(Chart(lambda u, v: np.stack([C.POND[0] + (2 * u - 1) * X, 0 * u + y, C.POND[2] + (2 * v - 1) * Z], -1), (2 * X, 2 * Z), 'glaze', polys=[[(.5 + .5 * np.sin(t), .5 + .5 * np.cos(t)) for t in a]], wear=0, dens=1.05))
    # what fed it: a fall, frozen as it came over the bank
    for turn, w, r0, r1 in ((338, 250., 300., 640.), (352, 120., 330., 560.)):
        k = np.radians(turn); d, s = vec(np.sin(k), 0, -np.cos(k)), vec(np.cos(k), 0, np.sin(k)); T = np.linspace(0, 1, 60); R = r0 + (r1 - r0) * T; mid = vec(*C.POND) + d * R[:, None]; H = L.h(mid[:, 0], mid[:, 2]); H = np.maximum(np.maximum.accumulate(H), y - 4)
        def P(u, v, w=w, d=d, s=s, H=H, r0=r0, r1=r1):
            t = 1 - v; q = (2 * u - 1) * (w / 2) * (1 + .30 * v) + 14 * np.sin(5 * v + 2 * u); o = vec(*C.POND) + d * (r0 + (r1 - r0) * t)[..., None] + s * q[..., None]; h = np.maximum(L.h(o[..., 0], o[..., 2]), y - 4); edge = sm(0, .12, u) * sm(1, .88, u); g = np.interp(t, T, H); a = noise(np.stack([q, 0 * q + w, 0 * q], -1), 26, 2, 9) + .5 * noise(np.stack([q, v * 60, 0 * q], -1), 11, 2, 10); h = np.maximum(h, g - 30) * edge + h * (1 - edge) + edge * (24 + 16 * a) * sm(0, .10, t) - 9 * (1 - edge) + 2; return np.stack([o[..., 0], h, o[..., 2]], -1) - d * (edge * (26 + 16 * a) * sm(.02, .2, t))[..., None]
        b.patch(P, (w * 1.3, 560), 'icefall', 22, 16, wear=0, dens=1.05)
    return b
# ---------------------------------------------------------------- what stands on it
def pitch(facing, k=0.):
    """x to the right of whoever looks that way, z behind them, and climbing k ahead"""
    a = np.radians(facing); R, B = vec(np.cos(a), 0, np.sin(a)), -vec(np.sin(a), k, -np.cos(a)); B /= np.linalg.norm(B); return np.stack([R, np.cross(B, R), B], 1)
def over(g):
    """the bridge: one wall whole, with two stones in it to stand behind, and most of the other in the crack"""
    b, deck = Build(5), Build(15); r = np.random.default_rng(9); x, z, _y, d = S.at(C.RAVINE); p = g.over; o = p(0, 0, 0); k = (p(0, 0, 100)[1] - p(0, 0, -100)[1]) / 200; [w.frame(o, M=pitch(d, k)) for w in (b, deck)]; k_ = dict(dens=.95)
    for i, q in enumerate(np.linspace(-172, 172, 8)): e = r.uniform(-1.2, 1.2); deck.beam((-67, -8 + e, q), (67 + r.uniform(-5, 6) * (abs(q) < 130), -8 + e, q), 47, 26, (0, 1, 0), CAP, end=CAP, **k_)
    for a in np.linspace(-176, 176, 9): b.beam((-75, 9, a - 21), (-75, 9, a + 21), 19 + r.uniform(-1, 2), 62 + r.uniform(-3, 3), (0, 1, 0), COAL, end=COAL, **k_)
    b.beam((-75, 44, -198), (-75, 44, 198), 27, 10, (0, 1, 0), CAP2, end=CAP2, n=4, **k_)
    for q in (-70, 70):
        b.beam((-70, 122, q), (-70, -40, q), 40, 68, (0, 0, 1), COAL, end=COAL, n=2, **k_); b.beam((-70, 134, q), (-70, 120, q), 54, 82, (0, 0, 1), CAP2, end=CAP2, **k_); b.beam((-70, 148, q), (-70, 134, q), 30, 54, (0, 0, 1), CAP, end=CAP, **k_); b.beam((-54, 104, q), (-32, 104, q), 4, skin=OLD, **k_); lantern(b, (-34, 104, q), 5, 1.4, 150, 1.9)
    for a, c in ((-196, -132), (138, 196)): b.beam((75, 9, a), (75, 9, c), 19, 62, (0, 1, 0), COAL, end=COAL, **k_); b.beam((75, 44, a), (75, 44, c - 14 if a < 0 else c), 27, 10, (0, 1, 0), CAP2, end=CAP2, **k_)
    for q, t in ((-112, 34), (-92, 70), (120, -40)): b.beam((70, 9 + 0 * t, q - 12), (76, 12, q + 12), 17, 20 - .1 * abs(t), (.2, 1, 0), COAL, end=COAL, **k_)
    A = [vec(0, -196 + 168 * np.sin(t), 146 * np.cos(t)) for t in np.linspace(.0, np.pi, 12)]; [b.beam(p_, q_, 112, 34, (p_ + q_) / 2 - vec(0, -196, 0), CAP2 if i % 2 else CAP, end=CAP, dens=.8) for i, (p_, q_) in enumerate(zip(A, A[1:]))]
    for s_ in (-1, 1):
        for q in r.uniform(-150, 150, 15): l = r.uniform(14, 58); b.tube([(s_ * 66, -16, q), (s_ * 66.5, -20 - l * .4, q), (s_ * 66, -20 - l, q)], [r.uniform(3, 6), 3, .3], 'ice', 5, dens=.9, wear=0)
    b.frame(); o_, t, n, *_ = C.crack()          # and there the rest of the wall lies
    q = C.CRACK - 24; c = o_ + t * C.bend(q) + n * q; b.frame((c[0], g.land.v.floor - 2, c[2]), M=np.stack([np.cross((0, 1., 0), -n), vec(0, 1, 0), -n], 1)); a = np.linspace(-.12, np.pi + .12, 17)[::-1]; b.tube([(66 * np.cos(x), 8 + 108 * np.sin(x), 6) for x in a], [40 + 7 * np.sin(5 * x) for x in a], 'icefall', 9, up=(0, 0, 1), dens=.9, wear=0, rough=lambda P: 7 * noise(P, 30, 3, 6)); b.flat((-64, 130, 2), (128, 0, 0), (0, -134, 0), 'black', wear=0, dens=.3); b.box(-90, -20, -30, 90, 200, 2)          # a way under the ice, to the hut's cellar
    for i in range(9): x = -44 + 11 * i; l = r.uniform(12, 40); h_ = 8 + 80 * np.sqrt(max(1 - (x / 60) ** 2, 0)); b.tube([(x, h_ + 12, 26), (x, h_ - l * .4, 27), (x, h_ - l, 26)], [5, 3.4, .3], 'ice', 6, dens=.9, wear=0)
    b.lamp((0, 60, 50), (.40, .74, 1.), 120, 1.3, False); b.frame()
    for s_, q, y, w, a in ((-30, -96, 12, 34, 20), (26, -70, 8, 26, 65), (-10, -150, 10, 30, 110), (48, -128, 14, 38, 150)): c = o_ + t * s_ + n * q; b.frame((c[0], g.land.v.floor + y - 6, c[2]), M=yaw(a) @ np.array([[1, 0, 0], [0, .94, -.34], [0, .34, .94]])); b.beam((-w, 0, 0), (w, 0, 0), 30, 28, (0, 1, 0), COAL, end=COAL, dens=.9); b.box(-w, -14, -15, w, 14, 15); b.frame()
    return b, deck
def beacon(s, b, x, y, z, turn=0.):
    """a fire in an iron basket on a post, for whoever walks there in a storm"""
    b.frame((x, y, z), turn); b.beam((0, 16, 0), (0, -30, 0), 50, 50, (0, 0, 1), CAP, end=CAP, dens=.9); b.beam((0, 26, 0), (0, 14, 0), 34, 34, (0, 0, 1), CAP2, end=CAP2, dens=.9); b.beam((2, 192, 0), (0, 20, 0), 17, **PITCH); [b.turned([(12, h + 8), (15, h), (12, h - 8)], OLD, 8, dens=.8) for h in (44, 122, 178)]
    b.turned([(28, 226), (36, 222), (30, 206), (13, 190), (6, 184)], IRON, 10, dens=1.); b.turned([(28, 225), (24, 216), (.1, 213)], ('coal', dict(live=1.)), 10, dens=1., wear=0); [b.tube([(34 * np.sin(a), 222, 34 * np.cos(a)), (41 * np.sin(a), 234, 41 * np.cos(a)), (37 * np.sin(a), 250, 37 * np.cos(a))], [3., 2.5, .4], OLD, 5, dens=1.) for a in np.radians([45, 135, 225, 315])]
    b.lamp((0, 262, 0), (1., .50, .16), 210, 2.7, False); s.burns.append(((x, y + 211, z), 92, 54, dict(tongues=2))); b.box(-12, -10, -12, 12, 190, 12)
def beacons(s, L):
    b = Build(6); r = np.random.default_rng(4)
    for i, (x, y, z, k) in enumerate(C.poles(L.h)):
        t = S.at(k)[3]; beacon(s, b, x, y, z, 180 - t)
        if i % 4 == 1: b.beam((-40, 170, 0), (40, 170, 0), 6, **PITCH); cloth(b, 0, 166, 10, 50, 86)
        b.frame()
    return b
def stones(s, L):
    b = Build(7); r = np.random.default_rng(8); trees = [nature.pine(k, 1., snow=.9) for k in (3, 5, 8, 11)]
    for what, x, y, z, R, i, d in C.about(L.v, L.h):
        if what == 'rock': a = np.linspace(0, 2 * np.pi, 9)[:-1]; low = float(np.min(L.h(x + .62 * R * np.sin(a), z + .62 * R * np.cos(a)))); b.frame((x, min(y - R * .1, low + R * .10), z), r.uniform(0, 360)); boulder(b, R, int(r.integers(99))); b.frame(); continue
        w = trees[i % 4]; M = yaw(r.uniform(0, 360)) * R; o = vec(x, y - 5, z)
        for c in w.charts: c = c.moved(M, o); c.dens = c.dens * .75; c.solid = None; b.charts.append(c)
        if d < 60: b.boxes += [(P @ M.T + o, f) for P, f in w.boxes]
    for k, e, who, q, t in C.FATHERS:
        x, z, d = S.beside(k, e); a = np.radians(180 - (d + t)); y = float(L.h(x, z)); s.father(who, vec(x, y - 40, z), q, np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])); b.frame((x, y, z), 0); drift(b, L, 0, 0, 74 * q, 24 * q, 3); w = 46 * q; b.box(-w * 1.05, -20, -w * 1.05, w * 1.05, 100 * q, w * 1.05); b.frame()
    # a sledge that got no further, and who pulled it
    x, z, d = S.beside(.265, -96); b.frame((x, float(L.h(x, z)) + 3, z), M=yaw(150 - d) @ np.array([[.97, -.24, 0], [.24, .97, 0], [0, 0, 1.]])); [b.beam((e * 34, 6, -86), (e * 34, 6, 80), 8, 14, (0, 1, 0), 'timber', pal='pitch', dens=.9) for e in (-1, 1)]; [b.beam((-42, 17, q), (42, 17, q), 18, 6, (0, 1, 0), 'planks', dens=.9) for q in range(-70, 71, 20)]; [prop(b, n, p, t, k) for n, p, t, k in (('keg', (-14, 20, -44), 20, 1.6), ('crate_', (12, 20, 6), 12, 1.5))]; b.box(-40, 0, -84, 40, 50, 60, 'wood'); drift(b, L, -40, 34, 58, 30, 4); b.frame()
    x, z, d = S.beside(.285, -84); b.frame((x, float(L.h(x, z)) - 8, z), 200 - d); rib(b, 7, 46, 60, 13); b.frame()
    # something that was larger than anything here is now, lying where it fell: the road goes through it
    for i, k in enumerate(np.linspace(.862, .915, 7)):
        x, z, _y, d = S.at(k); t = np.sin(np.pi * (i + 1.2) / 8.4); W_, H = 118 + 74 * t, 150 + 150 * t; b.frame((x, float(L.h(x, z)), z), 180 - d)
        for e in (-1, 1):
            if (i, e) in ((2, 1), (5, -1)): b.tube([(e * W_, H * .36, 5), (e * W_ * 1.02, H * .2, 2), (e * W_ * .98, -30, 0)], [9, 15, 19], 'bone', 9, up=(0, 0, 1), dens=.8, wear=.6, caps=(1, 0), cap='bone'); continue          # broken off
            b.tube([(e * W_ * .12, H * 1.02, 16), (e * W_ * .52, H * .97, 12), (e * W_ * .88, H * .72, 8), (e * W_ * 1.02, H * .36, 3), (e * W_ * .98, -30, 0)], [2.5, 9, 14, 17, 21], 'bone', 9, up=(0, 0, 1), dens=.8, wear=.6); b.box(min(e * W_ * .86, e * W_ * 1.1), -20, -16, max(e * W_ * .86, e * W_ * 1.1), H * .6, 16)
        b.frame()
    # whose road it is
    for k, e in ((.045, -1), (.045, 1), (.955, -1), (.955, 1)):
        x, z, d = S.beside(k, e * 118); b.frame((x, float(L.h(x, z)), z), 180 - d); b.beam((0, 330, 0), (0, -40, 0), 17, **PITCH); [b.turned([(12, h + 7), (15, h), (12, h - 7)], OLD, 8, dens=.8) for h in (60, 190, 306)]; cloth(b, 0, 292, 12, 84, 190); [tusk(b, (c * 9, 322, 0), 74, 10, c * .75, .0) for c in (-1, 1)]; lantern(b, (0, 150, 16), 4, 1.7, 120, 1.4); b.box(-14, 0, -14, 14, 200, 14); drift(b, L, 0, 0, 44, 18, 5); b.frame()
    return b
def rib(b, n, w, h, step):
    """what's left of somebody"""
    for i in range(n):
        for e in (-1, 1): k = 1 - .05 * i; b.tube([(e * w * .2 * k, h * k, i * step), (e * w * .75 * k, h * .8 * k, i * step), (e * w * k, h * .3 * k, i * step), (e * w * .8 * k, -10, i * step)], [1.2, 3.2, 4, 4], 'bone', 6, up=(0, 0, 1), dens=1., wear=.6)
def drift(b, L, x, z, r, h, sd):
    """snow blown up against something. It lies on the ground however that falls away, and where the ground climbs it stays below it"""
    M, o = b.M, np.asarray(b.at, float); c = b.w((x, 0, z)); low = float(L.h(c[0], c[2])); r_ = r * float(np.linalg.norm(M[:, 0]))
    def at(u, v):
        a, q = np.broadcast_arrays(2 * np.pi * np.asarray(u, float), np.asarray(v, float)); X, Z = np.sin(a) * r_ * q, np.cos(a) * r_ * q; g = np.minimum(L.h(c[0] + X, c[2] + Z), low + h * .3)
        P = np.stack([c[0] + X, g + h * (1 - q ** 1.7) - 7 * q + 3 * noise(np.stack([X, 0 * a, Z], -1), r * .5, 2, sd), c[2] + Z], -1); return (P - o) @ np.linalg.inv(M).T
    b.patch(at, (4 * r, r * 1.2), 'snowy', 20, 7, wear=0, dens=.8)
def hut(s, L):
    """the first guards' house: half in the snow, all smoke, and a door as anywhere in the Hold"""
    b = Build(8); b.turns, b.ways, b.shut = [], [], None; b.leaf = lambda w, p, to, e: moves(b, w, p, 0, 'leaf', **{'side': e, 'with': door_id(to), 'shuts': 130}); x, z = C.HOME['at']; y = float(L.h(x, z)) - 8; b.frame((x, y, z), 180 - C.HOME['facing']); k = dict(dens=.9)
    block(b, -136, 136, -110, 84, -40, 152, COAL, solid=None)
    for sx in (-1, 1):
        for q in (-104, 78): b.beam((sx * 128, 156, q), (sx * 136, -30, q), 46, 46, (0, 0, 1), CAP, end=CAP, **k)
        b.beam((sx * 128, 132, -100), (sx * 128, 132, 74), 26, 20, (0, 1, 0), CAP2, end=CAP2, **k)
    b.beam((-140, 14, 88), (-62, 14, 88), 22, 44, (0, 1, 0), CAP, end=CAP, **k); b.beam((62, 14, 88), (140, 14, 88), 22, 44, (0, 1, 0), CAP, end=CAP, **k)
    b.beam((-176, 168, -10), (176, 168, -10), 262, 32, (0, 1, 0), CAP2, end=CAP, n=3, dens=.8); b.beam((-120, 194, -14), (120, 194, -14), 180, 24, (0, 1, 0), CAP, end=CAP, n=2, dens=.7)
    b.patch(lambda u, v: (lambda X, Z: np.stack([X * 182, 182 + 44 * (1 - X ** 6) * (1 - Z ** 6) + 7 * noise(np.stack([X * 180, 0 * X, Z * 130], -1), 70, 2, 4) - 9 * np.maximum(np.abs(X), np.abs(Z)) ** 16, -10 + Z * 138], -1))(2 * u - 1, 2 * v - 1), (364, 276), 'snowy', 14, 10, wear=0, dens=.9)
    entrance(b, 0, 8, 84, 70, 104, 'post'); [window(b, e * 98, 58, 84, 36, 44) for e in (-1, 1)]; [tusk(b, (e * 64, 138, 96), 60, 11, e * .5, .3) for e in (-1, 1)]; cloth(b, -168, 150, 60, 44, 104)
    b.tube([(70, 292, -50), (72, 160, -50)], [22, 30], ('rubble', dict(pal='dark', size=(20, 14, 20))), 9, dens=.9, caps=(1, 0), cap='black'); o = b.w((70, 292, -50)); s.burns += [(tuple(o), 330, 34, dict(kind='smoke', inner='#8c8a8e', thick=70, drift=(120, 60)))]
    for i, (q, l) in enumerate(zip(np.linspace(-168, 168, 23), np.random.default_rng(3).uniform(12, 46, 23))):          # what melts up there and gets no further than the edge
        if abs(q) > 60: b.tube([(q, 156, 120), (q, 152 - l * .4, 120.5), (q, 152 - l, 120)], [4.5, 3, .3], 'ice', 5, dens=.9, wear=0)
    heap(b, 176, 30, 52, 42, 'coal', 6, 5); b.box(140, 0, -4, 206, 34, 66); b.frame(b.w((-172, 8, 10)), M=yaw(180 - C.HOME['facing'] - 90)); prop(b, 'weaponrack', (0, 0, 0), 0, 1.5); b.box(-50, 0, -14, 50, 84, 20); b.frame((x, y, z), 180 - C.HOME['facing']); drift(b, L, -150, -110, 120, 92, 6); drift(b, L, 120, -130, 130, 70, 7); b.box(-150, -30, -120, 150, 200, 86); return b.frame()
def ends(L):
    """the tunnels the road comes out of and goes into"""
    b = Build(16); v = L.v; cut, v.cut = v.cut, v.plain
    for m in C.ENDS: m.cover(b, lambda x, z: v.h(x, z), 'snowroad', .6)
    v.cut = cut; [(m.bore(b), m.house(b)) for m in C.ENDS]; return b
class Road(Front):
    ME, NAME, OF = 'cold.py', 'snow', ('climb.py', 'paints.py', 'dwell.py', 'demon.py', 'front.py', 'tunnel.py', 'cold.py')
    def within(s, P, name): return None
def whole():
    g = C.snow(False); L = g.land; s = Road(); s.put_(ground(L), 'land'); s.put_(far(L), 'far'); s.put_(crack(L), 'crack'); s.put_(pond(L), 'pond'); walls, deck = over(g); s.put_(walls, 'bridge', .45); s.put_(deck, 'bridge', -.10); s.put_(beacons(s, L), 'road', .7); s.put_(stones(s, L), 'road', .85); s.put_(hut(s, L), 'hut', .8); s.put_(ends(L), 'road', .6)
    s.burns += [((200, 5650, -8250), 2600, 700, dict(kind='smoke', inner='#6c6064', thick=70, drift=(1500, 300)))]; s.grey = g; return s
if __name__ == '__main__': whole().part(int(sys.argv[1]), sys.argv[2])
