"""The mountain of the Tor, scene by scene: python workshop/concepts/mountain.py [NAME...]. DRAFT=1: blurred and quick; ONLY_SHOT=1: only the picture again.
The pictures are in out/workshop/concepts, the page to choose from is written by mountain_page.py"""
import sys, time
from heights import *
from buildings.sheet import make
from buildings.designs import nature as N, yard as Y
def thing(n):
    from objects.roster import make as mk; return mk(n)
S = {}
def scene(f): S[f.__name__] = f; return f
NIGHT = dict(sun_col=(.0, .0, .0), sky_col=(.10, .10, .16))
def rails(b, P, gap=46):
    """a track along these points"""
    P = [vec(*p) for p in P]
    for p, q in zip(P, P[1:]):
        d = q - p; L = np.linalg.norm(d); t = d / L; s = np.cross(t, (0, 1, 0)); s /= np.linalg.norm(s); [b.beam(p + s * e * gap / 2 + [0, 9, 0], q + s * e * gap / 2 + [0, 9, 0], 6, 7, skin=OLD, ends=(0, 0), dens=.7) for e in (-1, 1)]; [b.beam(p + d * v - s * gap * .8 + [0, 3, 0], p + d * v + s * gap * .8 + [0, 3, 0], 13, 6, (0, 1, 0), dens=.6) for v in np.arange(.5, int(L / 48) + .5) / max(int(L / 48), 1)]
    return b
@scene
def tor_foot():
    """all of it, from where the field ends"""
    CX, CZ, H, RR = 0, -9900, 10800, 9600
    def hm(x, z): d = np.hypot(x - CX, z - CZ) + 420 * R(x, z, 2600, 3); k = np.clip(1 - d / RR, 0, None); r = 1 - np.abs(noise(Pt(x, z), 2300, 5, 12)); y = H * k ** 1.75 + 900 * (r - .55) * np.minimum(k * 3.2, 1); return np.minimum(y, 8300 + .16 * (y - 8300) + 260 * R(x, z, 500, 8))
    at = lambda a, r: (CX + np.sin(np.radians(a)) * r, CZ + np.cos(np.radians(a)) * r); W = [at(*q) for q in ((1, 9500), (-3, 8900), (6, 8300), (17, 7700), (13, 7150), (-4, 6750), (-22, 6300), (-24, 5800), (-4, 5350), (20, 4950), (27, 4500), (8, 4120), (-14, 3800), (-15, 3400), (-2, 3080))]; Y_ = np.maximum.accumulate([float(hm(np.array(x), np.array(z))) for x, z in W]) + np.arange(len(W)) * 6.
    road = Road([(x, y, z) for (x, z), y in zip(W, Y_)], 80); mx, my, mz = road.P[-1]; near = lambda x, z: 26 * R(x, z, 420, 4) + 9 * R(x, z, 120, 5)
    def h(x, z):
        y = np.maximum(hm(x, z), near(x, z)) ; y = y + near(x, z) * .6; d, py = road(x, z); y = y + (py - y) * sm(150, 10, d); e = np.hypot(x - mx, (z - mz) * 1.1) * 1.15 + 60 * R(x, z, 300, 9); return y + np.minimum(my - y, 0) * sm(760, 700, e)
    s = Tor('tor_foot', lambda x, z: h(x, z) - 1100 * sm(-750, -1500, z) * sm(6700, 6200, np.abs(x)), 12000, look=dict(base='lush', second='grass', way='dirt', stone='grey', much=.5), ways=[(44, *[(float(x), float(z)) for x, _y, z in road.P[::12] if z > -1500], )], sun=(-.55, .58, .60), light=dict(sun_col=(1.08, .94, .74), sky_col=(.60, .72, .92), bounce=(.34, .40, .30)), weather=dict(green=.5, moss=.3))
    b = Build(3); n = 4; X = np.linspace(-7000, 7000, n + 1); Z = np.linspace(-9700, -650, 3)
    for i in range(n):
        for j in range(2): x0, x1, z0, z1 = X[i], X[i + 1], Z[j], Z[j + 1]; b.patch(lambda u, v, x0=x0, x1=x1, z0=z0, z1=z1: (lambda x, z: np.stack([x, h(x, z), z], -1))(x0 + (x1 - x0) * u, z0 + (z1 - z0) * v), (2700, 4900) if j else (2200, 3300), 'heights', 62, 76, wear=0, path=road.off, tree=1500, snow=3000)
    s.at(b, 0, 0, y=0, sink=0)
    m = Build(5); m.disc((0, 330, 0), (0, 0, 1), 560, ('pane', dict(col='#ff7a1c', bright=1.0, lead=900.)), wear=0, sides=18); m.disc((0, 270, 14), (0, 0, 1), 400, ('pane', dict(col='#ffc060', bright=1.4, lead=900.)), wear=0, sides=18); m.tube([(np.cos(a) * 640, 300 + np.sin(a) * 600, 40 + 60 * np.sin(a)) for a in np.linspace(-.5, 3.64, 13)], 150, ('rock', dict(pal='coal')), 10, up=(0, 0, 1), rough=lambda P: 70 * noise(P, 170, 3, 4), dens=.5)
    for x, l in ((-330, 170), (-130, 120), (60, 190), (260, 140)): m.tube([(x, 860, 90), (x, 860 - l * .6, 100), (x, 860 - l * 1.4, 110)], [60, 36, 3], ('rock', dict(pal='coal')), 7, dens=.5)
    s.at(m, mx, mz - 130, y=my - 20, sink=0); s.mist([(mx, my + 330, mz - 200)], 640, (1., .5, .16), .55, .9); s.smoke((mx + 60, my + 700, mz - 380), 260, 10, (.30, .27, .27), (.45, 0), 1.1, .8); s.smoke((CX - 100, 8300, CZ), 900, 10, (.42, .39, .40), (.55, 0), .8, .85)
    r = np.random.default_rng(4); x, z = r.uniform(-6800, 6800, 9000), r.uniform(-7600, -500, 9000); y = h(x, z); d = road.off(x, z); keep = (d > 130) & (r.random(9000) < sm(2000, 700, y + 420 * R(x, z, 900, 6))) & (hm(x, z) > -40); x, z, y = x[keep][:2000], z[keep][:2000], y[keep][:2000]; fir = r.random(len(x)) < sm(200, 1500, y) * .9 + .12
    for q, pic, sz in ((fir, 'fir', (230, 400)), (~fir, 'broad', (420, 420))): c = (.80 + .1 * r.random()); s.cards(x[q], z[q], sz, pic, c=c, y=y[q], sink=14, seed=5)
    ok = lambda x, z: abs(x) > 210; s.many([lambda q: N.oak(q, 1.5), lambda q: N.pine(q, 1.3), lambda q: N.oak(q, 1.9)], 18, 3, lambda x, z: abs(x) > 420 + max(z, 0) * .5, 260, (1., 1.5), (-2100, -900), (2100, 700), clear=170); s.many([lambda q: N.bush(q, 1.2), lambda q: N.fern(q, 1.4), lambda q: N.rocks(q, 1.2)], 30, 6, ok, 110, (.8, 1.5), (-1200, -500), (1200, 1200), clear=70)
    [s.blaze(road.P[k] + [0, 110, 40], 62 + 5e-3 * -road.P[k][2], (1., .62, .22), 1.) for k in range(40, len(road.P), 17)]; s.at(make('signpost'), 170, -120, 200)
    s.done(((-40, 520, 1650), (0, 1330, -1500)), (40, -230, 0), 'death_mountain_trail', '10:30', 30000, '#a4bcd8')
@scene
def tor_wood():
    """the lowest part of the road: as green as anything in the game, but the banks have started to look at one"""
    road = Road([(120, -60, 1900), (60, 0, 1300), (-60, 60, 820), (90, 150, 380), (240, 250, -60), (90, 370, -520), (-190, 500, -960), (-120, 640, -1500), (200, 800, -2100), (600, 1000, -2800)], 58); brook = Road([(-900, 620, -2100), (-640, 380, -1250), (-560, 200, -560), (-470, 60, 60), (-330, -20, 620), (-420, -90, 1300), (-500, -110, 2000)], 46)
    def base(x, z): return -.36 * z + 60 + 160 * sm(300, 1200, np.abs(x)) + 90 * R(x, z, 520, 3) + 16 * R(x, z, 130, 4) + 620 * sm(900, 2600, np.abs(x)) * (1 + .5 * R(x, z, 700, 8))
    def h(x, z):
        y = base(x, z); d, py = road(x, z); y = y + (py - y) * sm(190, 0, d); e, by = brook(x, z); y = y + (by - y) * sm(170, 10, e) - 46 * sm(20, -40, e); return np.maximum(y, np.maximum(peak(x, z, 350, -9800, 8200, 7000, 3), peak(x, z, -5200, -9000, 4300, 4300, 7)) - 300 * (z > -2500))
    s = Tor('tor_wood', h, 13000, look=dict(base='lush', second='moss', way='litter', stone='grey', much=.55, snow=3300), ways=[(46, *[(float(x), float(z)) for x, _y, z in road.P[::10]])], sun=(-.62, .66, .30), light=dict(sun_col=(1.14, 1.0, .66), sky_col=(.48, .66, .62), bounce=(.26, .36, .20)), weather=dict(moss=.75, green=.6), fine=1700.)
    P = brook.P; V, uv = [], []
    for i, p in enumerate(P):
        q = P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)]; o = np.array([q[2], 0, -q[0]]) / np.hypot(q[0], q[2]); V += [p + o * 70 - [0, 14, 0], p - o * 70 - [0, 14, 0]]; uv += [(0, -i * 25 / 300), (.5, -i * 25 / 300)]
    F = np.array([t for i in range(len(P) - 1) for t in ((2 * i, 2 * i + 2, 2 * i + 3), (2 * i, 2 * i + 3, 2 * i + 1))]); s.raw(V, np.concatenate([F, F[:, ::-1]]), uv, .95, picture('pond')[..., :3], (0, 5))
    ok = lambda x, z: brook.off(x, z) > 90 and road.off(x, z) > 130; s.many([lambda q: N.oak(q, 1.5), lambda q: N.oak(q, 1.9), lambda q: N.pine(q, 1.7), lambda q: N.pine(q, 1.3)], 40, 3, lambda x, z: ok(x, z) and road.off(x, z) > (170 if z < -400 else 330) and np.hypot(x - 240, z + 60) > 470 and not (x > 0 and z > 150 and x < 900), 210, (1., 1.6), (-1900, -2100), (1900, 700), clear=0); s.many([lambda q: N.fern(q, 1.6), lambda q: N.bush(q, 1.1), lambda q: N.rocks(q, 1.3), lambda q: N.fern(q, 1.2), lambda q: N.shrooms(q, 1.6)], 60, 6, lambda x, z: brook.off(x, z) > 25 and road.off(x, z) > 40, 80, (.8, 1.6), (-900, -900), (900, 1300), clear=0)
    r = np.random.default_rng(4); x, z = r.uniform(-4200, 4200, 2600), r.uniform(-5200, -1500, 2600); k = (s.h(x, z) < 2700) & (road.off(x, z) > 120); s.cards(x[k], z[k], (240, 420), 'fir', c=.8, sink=14)
    MO = ('#20241c', '#474c40', '#7c8070', '#aeae9a', '#dcdac6'); [s.statue(w, (x, s.y(x, z) - 12, z), 3.3, t, (1.04, 1.04, .94), (-.62, .66, .5), .55, 190, MO, bright=1.5) for w, x, z, t in (('gateplate', 20, -120, 12), ('gateplate', 455, -90, -18))]
    c = Build(4); c.beam((0, 0, 0), (0, 150, 0), 70, 44, (0, 0, 1), ('slabstone', dict(pal='grey'))); lantern(c, (0, 170, 10), 14, 2.4); s.at(c, 215, 640, -20); s.mist(r.uniform((-900, 150, -900), (900, 700, 700), (20, 3)), r.uniform(160, 320, 20), (.95, 1., .80), .13); s.folk('cairn', 210, 250, 200); s.done(((40, 330, 1430), (90, 520, -300)), (20, 560, 0), 'death_mountain_trail', '10:00', 26000, '#a8c4c0')
def section(b, O, Zs, off, rise, skin, seed=3, amp=60., n=70, flat=(), side=1, dens=.75, parts=4, **k):
    """a cross-cut O [(out, up)], from its top to its foot, drawn along z: off(z) moves it sideways, rise(z) up. side: 1 looks east, -1 is its mirror and looks west. flat: pieces that stay as smooth as they are"""
    O = np.array(O, float); q = []; f = []
    for i, (a, c) in enumerate(zip(O, O[1:])): m = max(1, int(np.linalg.norm(c - a) / 130)); q += [a + (c - a) * j / m for j in range(m)]; f += [0. if i in flat or (i - 1 in flat and j == 0) else 1. for j in range(m)]
    q = np.array(q + [O[-1]]); f = np.array(f + [1.]); t = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]); L = t[-1]; t /= L; g = np.gradient(q, axis=0); no = np.stack([-g[:, 1], g[:, 0]], 1); no /= np.linalg.norm(no, axis=1)[:, None] + 1e-9
    E = np.linspace(*Zs, parts + 1)
    for z0, z1 in zip(E, E[1:]):
        def P(u, v, z0=z0, z1=z1):
            z = z1 + (z0 - z1) * u if side > 0 else z0 + (z1 - z0) * u; ip = lambda A: np.interp(v, t, A); o, y, w = ip(q[:, 0]), ip(q[:, 1]), ip(f); B = np.stack([o * side, y, z], -1); r = amp * noise(B, (260, 170, 260), 4, seed) + amp * .9 * (np.abs(noise(B, (520, 900, 520), 3, seed + 1)) - .3); return np.stack([side * (o + r * w * ip(no[:, 0])) + off(z), y + r * w * ip(no[:, 1]) + rise(z), z], -1)
        b.add(Chart(P, (abs(z1 - z0), L), skin, np.linspace(0, 1, n // parts + 1), t, seed=5., wear=0, dens=dens, **k))
    return b
@scene
def tor_crags():
    """the trees have given up. The road is a shelf in a wall, and where the shelf has fallen it's planks and chain"""
    off = lambda z: 210 * np.sin(np.asarray(z) / 640 + .5) + .10 * np.asarray(z); rise = lambda z: -.20 * np.asarray(z, float)
    s = Tor('tor_crags', lambda x, z: -3300 + 260 * R(x, z, 1500, 3) + np.maximum.reduce([peak(x, z, 5600, -7800, 6400, 4700, 5), peak(x, z, 9500, -3500, 4700, 4300, 9), peak(x, z, 1500, -12500, 8800, 6500, 11), 0 * x]), 16000, look=dict(base='grass', second='lush', way='gravel', stone='cold', much=.4, snow=1150), sun=(.62, .56, .42), light=dict(sun_col=(1.10, .94, .76), sky_col=(.56, .68, .88), bounce=(.38, .38, .38)), weather=dict(green=.2, moss=.1), n=150, fine=2600., power=2.4)
    b = Build(3); K = dict(base='gravel', second='dry', stone='cold', much=.3, snow=1500); GAP = (-420, -1010)
    A = [(-1500, 3000), (-900, 1900), (-560, 1050), (-330, 520), (-190, 180), (-150, 0), (150, 0), (185, -70), (250, -500), (420, -1100), (900, -2100), (1900, -3200)]; Bq = [(-1500, 3000), (-900, 1900), (-560, 1050), (-330, 520), (-190, 180), (-150, 0), (-118, 0), (-95, -70), (60, -500), (330, -1100), (860, -2100), (1900, -3200)]
    kw = dict(flat=(5,), **K)
    # looked at from the open side, so down the cut and towards the camera
    section(b, A, (GAP[0], 1700), off, rise, 'vista', n=80, side=1, solid='stone', **kw); section(b, Bq, (GAP[1], GAP[0]), off, rise, 'vista', n=24, parts=1, **kw); section(b, A, (-4300, GAP[1]), off, rise, 'vista', n=120, **kw)
    for z in GAP:      # where the shelf broke off
        e = 1 if z == GAP[0] else -1; pts = [(-150, 0), (150, 0), (185, -70), (250, -500), (420, -1100)]; c = [vec(off(z) + x, rise(z) + y, z) for x, y in pts]; d = [vec(off(z) + x, rise(z) + y, z) for x, y in [(-118, 0), (-95, -70), (60, -500), (330, -1100)]]; b.four(c[0], c[1], c[3], d[2], ('rock', dict(pal='cold')), wear=0, two=True); b.four(d[2], c[3], c[4], d[3], ('rock', dict(pal='cold')), wear=0, two=True)
    s.at(b, 0, 0, y=0, sink=0); p = Build(6); z0, z1 = GAP[0] + 40, GAP[1] - 40; a, c = vec(off(z0) + 40, rise(z0) + 6, z0), vec(off(z1) + 40, rise(z1) + 6, z1); bridge(p, a, c, 190, sag=.02, gap=.12)
    for v in np.linspace(.08, .92, 6): m = a + (c - a) * v; w = off(m[2]) - 150; p.beam((w - 60, m[1] - 16, m[2]), (m[0] + 110, m[1] - 16, m[2]), 24, dens=.6); p.beam((w + 40, m[1] - 230, m[2]), (m[0] + 90, m[1] - 24, m[2]), 20, dens=.6); chain(p, (w - 60, m[1] + 330, m[2]), (m[0] + 95, m[1], m[2]), 13)
    s.at(p, 0, 0, y=0, sink=0)
    # a hole they once took something out of, and the crane that let it down
    q = Build(8); M = -1900; q.frame((off(M) - 175, rise(M), M), 68); q.disc((0, 130, 0), (0, 0, 1), 150, 'black', wear=0); [q.beam((e * 128, 285, 24), (e * 142, -10, 24), 34, dens=.7) for e in (-1, 1)]; q.beam((-190, 300, 24), (190, 300, 24), 40, dens=.7); q.lamp((0, 130, 90), (1., .5, .18), 190, 1.5, False); lantern(q, (0, 280, 60), 20, 3.); q.frame(); s.at(q, 0, 0, y=0, sink=0)
    s.at(crane(5, 360, 330), off(-1500) + 70, -1500, 0, y=rise(-1500) - 6, k=1.15); s.at(crane(7, 360, 330, 'pot'), off(-250) + 85, -250, -14, y=rise(-250) - 6, k=.8); s.at(scaffold(4, 260, 130, 3), off(-2350) - 60, -2350, 80, y=rise(-2350) - 10); T = Build(9); rails(T, [(off(z), rise(z) + 2, z) for z in np.arange(-1080, -3000, -110)]); s.at(T, 0, 0, y=0, sink=0); s.at(thing('cart'), off(-1330) - 40, -1330, 20, y=rise(-1330), k=1.7)
    W = lambda z, o: (off(z) + o, rise(z)); [s.at(N.rocks(i + 3, k, 'cold'), W(z, o)[0], z, i * 50, y=W(z, o)[1] - 5) for i, (z, o, k) in enumerate(((700, -100, 1.4), (150, -110, 1.1), (560, 120, .8), (-250, -95, 1.5), (960, 125, 1.2), (-1250, 110, 1.1)))]; [s.at(N.pine(i, k, snow=.1), off(z) + o, z, i * 70, y=rise(z) + y) for i, (z, o, y, k) in enumerate(((260, -215, 200, .8), (-1500, -420, 640, 1.)))]
    r = np.random.default_rng(2); s.mist([(r.uniform(900, 7000), -1900 + r.uniform(-200, 250), r.uniform(-9000, -600)) for _ in range(46)], r.uniform(500, 1200, 46), (.96, .98, 1.), .35, .35); s.folk('haul', off(-330) - 60, -330, 195, 1.1, y=rise(-330) + 3); s.done(((560, 430, 900), (20, 60, -900)), (off(170) + 30, 170, 0, rise(170) + 4), 'death_mountain_trail', '14:00', 26000, '#a9bdd6')
def cave_front(b, outline, relief, W=3400, HH=3000, skin=('vista', {}), rings=16, a_n=64, lava=None, dens=.8, cy=300.):
    """a cliff with a hole in it. outline(angle): how far its edge is from the middle, cy high; relief(x, y): how far a point stands out"""
    def P(u, v):
        a = -2 * np.pi * u + np.pi / 2 + np.pi; r0 = outline(a); cx, sy = np.cos(a), np.sin(a); m = np.maximum(np.abs(cx) / W, np.abs(sy) / np.where(sy > 0, HH, 900.)); r1 = 1 / np.maximum(m, 1e-6); t = v ** 1.5; r = r1 + (r0 - r1) * t; x, y = cx * r, cy + sy * r; return np.stack([x, y, relief(x, y)], -1)
    for i in range(4): b.add(Chart(lambda u, v, i=i: P((u + i) / 4, v), (3200, 2600), skin[0], np.linspace(0, 1, a_n // 4 + 1), np.linspace(0, 1, rings + 1), wear=0, dens=dens, seed=4., **skin[1]))
    return b
def throat(b, outline, rel, cy=300., long=2600):
    """the way down behind it"""
    def P(u, v):
        a = -2 * np.pi * u + np.pi / 2 + np.pi; t = v; r = outline(a) * (1 + .25 * np.sin(np.pi * np.minimum(t * 1.3, 1))) * (1 - .25 * t); q = np.stack([np.cos(a) * r + 260 * t * t, cy + np.sin(a) * r - 900 * t ** 1.6, rel(np.cos(a) * outline(a), cy + np.sin(a) * outline(a)) * (1 - t) + (-650.) * t - long * t], -1); j = 60 * noise(q, 260, 4, 6) * sm(0, .1, t); return q + np.stack([np.cos(a) * j, np.sin(a) * j, 0 * j], -1)
    return b.add(Chart(P, (3000, long), 'gullet', np.linspace(0, 1, 65), np.linspace(0, 1, 17), wear=0, dens=.9, seed=3., long=long))
def snowland(name, relief, road, **k):
    def h(x, z):
        y = 40 * R(x, z, 500, 3) + 12 * R(x, z, 130, 4) + 240 * sm(500, 1500, np.abs(x)) - .16 * z; d, py = road(x, z); y = y + (py - y) * sm(420, 10, d); return y + 700 * sm(1900, 3600, np.abs(x)) - 500 * sm(-900, -1300, z)
    return Tor(name, h, 7000, look=dict(base='snow', second='snow', way='gravel', stone='cold', much=.2), ways=[(road.w, *[(float(x), float(z)) for x, _y, z in road.P[::10]])], light=k.pop('light'), sun=k.pop('sun'), weather=dict(snow=.85, green=0, moss=0, damp=.2), **k)
def snowfall(s, n=260, seed=5): r = np.random.default_rng(seed); return s.mist(r.uniform((-900, 0, -900), (900, 1100, 1300), (n, 3)), r.uniform(3, 7, n), (1., 1., 1.), 1., 1.)
@scene
def tor_mouth():
    """the first way in: nobody made it. It's only the largest hole there is, and warm air comes out"""
    o = lambda a: (lambda c, q: 1 / np.sqrt((c / 640) ** 2 + (q / 620) ** 2))(np.cos(a), np.sin(a)) * (1 + .10 * np.sin(3 * a + 1) + .05 * np.sin(7 * a) + .03 * np.sin(13 * a + 2)); road = Road([(250, -230, 1900), (150, -170, 1200), (-60, -90, 600), (40, 10, 0), (0, 60, -600), (0, 50, -1300)], 80)
    rel = lambda x, y: -880 - .34 * np.maximum(y - 200, 0) - .00016 * x * x + (lambda P: 210 * noise(P, (900, 700, 900), 4, 3) + 260 * (.5 - np.abs(noise(P, (640, 1300, 640), 4, 7))))(np.stack([x, y, 0 * x], -1)) * sm(200, 1000, np.hypot(x, y - 300)) + 260 * np.exp(-((np.hypot(x, (y - 300) * 1.05) - 780) / 200) ** 2)
    s = snowland('tor_mouth', rel, road, sun=(-.60, .55, .42), light=dict(sun_col=(1.0, .90, .80), sky_col=(.52, .66, .94), bounce=(.42, .48, .60))); b = Build(4); cave_front(b, o, rel, skin=('vista', dict(base='snow', second='snow', stone='cold', snow=-900.)))
    throat(b, o, rel); r = np.random.default_rng(3)
    for i in range(26):
        a = np.pi * (i + .5 + r.uniform(-.4, .4)) / 26; e = o(a); x, y = np.cos(a) * e * 1.02, 300 + np.sin(a) * e * 1.02; l = r.uniform(80, 360) * (.4 + .8 * np.sin(a)); z = float(rel(np.array(x), np.array(y))) - r.uniform(-10, 60); w = l * .16 + 8; b.tube([(x, y + 50, z), (x, y - l * .4, z), (x, y - l, z)], [w, w * .6, 1], 'ice', 7, up=(0, 0, 1), wear=0)
    s.at(b, 0, 0, y=0, sink=0); fires = Build(6); [brazier(fires, x, y, z, 1.7) for x, y, z in ((-330, s.y(-330, -560), -560), (350, s.y(350, -560), -560))]; s.at(fires, 0, 0, y=0, sink=0); [fire(s, x, s.y(x, -560), -560, 1.7) for x in (-330, 350)]
    s.mist([(0, 120, -1900), (260, -100, -2700), (-160, 330, -2300)], [520, 700, 520], (1., .46, .14), .55, .8); s.smoke((0, 820, -800), 230, 9, (.66, .62, .62), (.4, .5), 1., .45)
    for i, (x, z, k) in enumerate(((-560, 200, 2.2), (520, 330, 1.7), (-420, 720, 1.2), (700, -330, 2.6), (-820, -420, 3.))): s.at(N.rocks(i + 4, k, 'cold'), x, z, i * 60)
    s.many([lambda q: N.pine(q, .8, snow=.9), lambda q: N.dead(q, 1., 'grey')], 9, 4, lambda x, z: abs(x) > 480, 260, (.8, 1.2), (-1500, -200), (1500, 1000), clear=150); s.folk('hobnail', -190, -480, 170).folk('hobnail', 210, -480, 190).folk('haul', 60, -180, 180); snowfall(s); s.done(((70, 60, 1420), (0, 330, -700)), (60, 850, 0), 'death_mountain_trail', '16:00', 17000, '#b4c6dc')
@scene
def tor_gate():
    """the second way in: the same hole, once they'd finished with it"""
    g = lambda x, y, a, c, w, h: np.exp(-((x - a) / w) ** 2 - ((y - c) / h) ** 2); o = lambda a: (np.abs(np.cos(a) / 520) ** 2.6 + np.abs(np.sin(a) / 390) ** 2.6) ** (-1 / 2.6)
    def rel(x, y):
        X = np.abs(x); f = -900 - .10 * np.maximum(y - 200, 0); head = 420 * sm(1080, 800, np.hypot(X, (y - 900) * .72)); f = f + head; f = f + 260 * sm(110, 60, np.abs(y - (1190 + .22 * (X - 330)))) * sm(760, 640, X)          # the brow, one long ledge
        f = f + 330 * sm(170, 110, X + .10 * np.maximum(y - 800, 0)) * sm(760, 800, y) * sm(1240, 1080, y); f = f + 190 * sm(330, 250, np.hypot((X - 640) * 1.1, y - 760)); f = f - 240 * sm(1, .72, np.hypot((X - 340) / 200, (y - 1010) / 95)); f = f + 150 * sm(130, 60, np.abs(np.hypot(x / 1.30, (y - 270)) - 440)); f = f + 200 * sm(640, 560, X) * sm(1420, 1460, y) * sm(1900, 1700, y); P = np.stack([x, y, 0 * x], -1); w = sm(900, 1500, np.hypot(X, (y - 900) * .8)); return f + 26 * noise(P, 120, 3, 4) + w * (200 * noise(P, (900, 700, 900), 4, 3) + 260 * (.5 - np.abs(noise(P, (640, 1300, 640), 4, 7))) - .2 * np.maximum(y - 1200, 0))
    road = Road([(0, -210, 1900), (0, -150, 1200), (0, -90, 700), (0, 10, 100), (0, 60, -500), (0, 50, -1500)], 150); s = snowland('tor_gate', rel, road, sun=(-.66, .42, .50), light=dict(sun_col=(.98, .74, .58), sky_col=(.44, .54, .84), bounce=(.36, .36, .46))); b = Build(4); cave_front(b, o, rel, W=3200, HH=2900, skin=('vista', dict(base='snow', second='snow', stone='dark', snow=-900.)), rings=34, a_n=128, dens=1., cy=270.); throat(b, o, rel, 270.)
    for x in (-1, 1): z = float(rel(np.array(x * 340.), np.array(1010.))); b.disc((x * 340, 1000, z + 26), (0, 0, 1), 118, ('pane', dict(col='#ff8a20', bright=1.6, lead=400.)), wear=0, up=(1, 0, 0)); b.lamp((x * 340, 1000, z + 260), (1., .45, .12), 220, 2.2, False)
    zt = -560; [tusk(b, (x * 400, 10, zt + 60), 620, 82, -x * .10, .20) for x in (-1, 1)]
    for i, x in enumerate(np.linspace(-330, 330, 7)): y = 640 - 60 * (abs(x) / 330) ** 2; b.tube([(x, y + 40, zt), (x, y - 70, zt + 12), (x, y - 150 - 30 * (i % 2), zt + 16)], [50, 44, 9], 'bone', 6, dens=.6)
    for x in (-1, 1): b.tube([(x * 1240, 2150, -500), (x * 1190, 1800, -560), (x * 960, 1540, -640), (x * 640, 1470, -760)], [6, 60, 120, 165], 'bone', 12, up=(0, 0, 1), dens=.6)
    [b.turned([(150, -30), (150, 30)], BLACK, 10, (0, 0)) if 0 else None]; [b.beam((-150 - 46 * 0, 50 - 24 * i - 12, -470 + i * 62), (150 + 0, 50 - 24 * i - 12, -470 + i * 62), 64, 26, (0, 1, 0), SLAB, end=SLAB, dens=.8) for i in range(0)]
    s.at(b, 0, 0, y=0, sink=0); G = dict(sun=(-.66, .42, .5), amb=.5, tile=230, pal=('#1c2024', '#3c444a', '#666e74', '#929a9e', '#c0c6c8'), glow=(0, 420, (.6, .22, .05)))
    for x in (-1, 1):
        s.statue('gateplate', (x * 760, 90, -170), 7.6, -x * 20, **G); pl = Build(7); block(pl, -270, 270, -240, 240, -300, 100, BLACK, top=SLAB); s.at(pl, x * 760, -170, -x * 20, y=0, sink=0)
        for z in (60, 560, 1000): f = Build(9); y = s.y(x * 250, z); f.beam((0, 0, 0), (0, 130, 0), 90, 90, (0, 0, 1), BLACK, dens=.8); f.beam((0, 118, 0), (0, 146, 0), 116, 116, (0, 0, 1), SLAB, end=SLAB); brazier(f, 0, 146, 0, 1.3); s.at(f, x * 250, z, 0, y=y - 8, sink=0); fire(s, x * 250, y + 138, z, 1.3)
    s.mist([(0, 120, -1900), (260, -100, -2700), (-160, 330, -2300)], [520, 700, 520], (1., .46, .14), .55, .8); [s.smoke((x * 60, 760, -500), 130, 8, (.40, .36, .36), (x * .3, .4), 1.1, .5) for x in (-1, 1)]
    s.folk('portcullis', -150, -330, 172).folk('gateplate', 130, -330, 190).folk('hobnail', -150, 430, 100); snowfall(s); s.done(((-60, 130, 1640), (0, 600, -700)), (20, 860, 0), 'death_mountain_trail', '16:40', 17000, '#a4b0cc')
# ---------------------------------------------------------------- the city: three ways it could lie
def dome(b, cx, cz, r, y0, top, hole=0., sides=36, **k):
    """rock overhead, seen from below"""
    def P(u, v): a = 2 * np.pi * u; t = v; q = r * np.cos(t * np.pi / 2) * (1 - hole) + r * hole; p = np.stack([cx + np.sin(a) * q, y0 + (top - y0) * np.sin(t * np.pi / 2), cz + np.cos(a) * q], -1); return p + np.stack([0 * a, 330 * noise(p, 800, 4, 9) * sm(0, .2, t) - 260 * np.abs(noise(p, 420, 3, 10)) * sm(0, .2, t), 0 * a], -1)
    return b.add(Chart(P, (5000, 3000), 'deep', np.linspace(0, 1, sides + 1), np.linspace(0, 1, 13), wear=0, dens=.7, seed=2., **k))
def cave(name, h=lambda x, z: 0 * x - 900, lava=0., bounce=(.62, .50, .47), size=7000, pic=430, **k): s = Tor(name, h, size, look=dict(base='soil', second='gravel', stone='coal', tone=(.62, .54, .52, .7)), sun=(.1, .95, .2), light=dict(sun_col=(.0, .0, .0), sky_col=(.0, .0, .0), bounce=bounce), weather=dict(grime=.9, green=0, moss=0, damp=.4), **k); lava is not None and s.water(lava, -size, size, -size, size, pic, LAVA, c=1., n=20); return s
DEEP = dict(like='death_mountain_trail', time='00:00')
@scene
def tor_shaft():
    """one: a shaft. The road winds round it down to the fire, and the city is whatever would stay on the road"""
    LAVA_Y, R0, W, PI, K = 0., 1050., 250., 430., 9; n_ = lambda k, a: PI * (k + 1 + a / (2 * np.pi)); s = cave('tor_shaft', lava=LAVA_Y); b = Build(3)
    wall = lambda a, k: R0 + W * k; at = lambda a, r, y: vec(np.sin(a) * r, y, np.cos(a) * r)
    def P(u, v, a0, a1):
        a = a0 + (a1 - a0) * u; t = v * K; k = np.floor(np.minimum(t, K - 1e-6)); f = t - k; up_ = np.minimum(f / .55, 1); out = np.maximum((f - .55) / .45, 0); y = PI * (k + up_ + a / (2 * np.pi)); r = R0 + W * (k + out); q = at(0, 0, 0) + np.stack([np.sin(a) * r, y, np.cos(a) * r], -1); e = (110 * noise(q, (420, 300, 420), 4, 4) + 60 * (.4 - np.abs(noise(q, (300, 600, 300), 3, 5)))) * sm(0, .12, up_) * sm(1, .86, up_) * (out <= 0); e = e + (k == 0) * 0; return q + np.stack([np.sin(a) * e, 0. * a, np.cos(a) * e], -1)
    vs = np.unique(np.concatenate([(k + np.array([0, .08, .2, .33, .46, .55, .78])) / K for k in range(K)] + [[1.]])); m = 12
    for i in range(m): a0, a1 = 2 * np.pi * i / m, 2 * np.pi * (i + 1) / m; b.add(Chart(lambda u, v, a0=a0, a1=a1: P(1 - u, 1 - v, a0, a1), (1150, K * 690), 'deep', np.linspace(0, 1, 9), 1 - vs[::-1], wear=0, dens=.74, seed=2., lava=LAVA_Y, reach=900, power=1.5, veins=.22))
    for i in range(m): a0, a1 = 2 * np.pi * i / m, 2 * np.pi * (i + 1) / m; b.patch(lambda u, v, a0=a0, a1=a1: (lambda a: np.stack([np.sin(a) * (R0 - 40 * v), (PI * a / (2 * np.pi) + 4) * (1 - v) - 80 * v, np.cos(a) * (R0 - 40 * v)], -1))(a1 + (a0 - a1) * u), (560, 420), 'deep', 8, 3, wear=0, dens=.8, lava=LAVA_Y, reach=900, power=1.5)
    dome(b, 0, 0, wall(0, K) + 60, PI * (K + .4), PI * K + 2300, .18, lava=LAVA_Y, reach=1700, power=.8); s.at(b, 0, 0, y=0, sink=0)
    H = 2900; F_ = furnace(5, H, 400, 5, 18)
    for y, n, w_, t_ in ((.30, 9, 60, 150), (.47, 8, 44, 110), (.70, 7, 44, 120)):
        q = 400 * np.interp(y, [0, .10, .30, .55, .80, 1], [1.08, 1., .82, .58, .50, .56]); F_.turned([(q - 10, H * y - 60), (q + 74, H * y - 66), (q + 74, H * y - 92), (q - 10, H * y - 170)], BLACK, 20, dens=.6); F_.turned([(q + 66, H * y + 4), (q + 78, H * y), (q + 66, H * y - 6)], OLD, 20, dens=.6)
        for i in range(n): e = i * 360 / n + 9; d_ = np.radians(e); F_.beam((np.sin(d_ + .2) * (q + 70), H * y, np.cos(d_ + .2) * (q + 70)), (np.sin(d_ + .2) * (q + 70), H * y - 70, np.cos(d_ + .2) * (q + 70)), 12, skin=OLD, dens=.6); F_.frame((np.sin(d_) * (q + 9), H * y, np.cos(d_) * (q + 9)), e); F_.flat((-w_ / 2, t_, 0), (w_, 0, 0), (0, -t_ - 40, 0), ('pane', dict(col='#ff8a28', bright=1.4, lead=22.)), wear=0); F_.beam((-w_ / 2 - 14, t_ + 10, 4), (w_ / 2 + 14, t_ + 10, 4), 20, 22, (0, 1, 0), SLAB, end=SLAB); F_.frame()
    s.at(F_, 0, 0, y=-60, sink=0); [s.blaze((0, H - 40, 0), 420, (1., .42, .12))]; s.smoke((0, H, 0), 330, 9, (.30, .16, .13), (.10, 0), 1., .75); on = lambda a, k, back=0.: (lambda r: (np.sin(a) * r, np.cos(a) * r, n_(k, a)))(wall(a, k + 1) - back)
    r = np.random.default_rng(8); D = np.pi / 180
    for k, A in ((0, range(92, 262, 24)), (1, range(90, 266, 20)), (2, range(82, 276, 18)), (3, range(78, 280, 17)), (4, range(92, 268, 17)), (5, range(100, 262, 18)), (6, range(116, 246, 18)), (7, range(130, 236, 20))):
        for a_ in A: a = (a_ + r.uniform(-5, 5)) * D; h = r.choice([210, 250, 330, 390]); x, z, y = on(a, k, 96); w = r.uniform(230, 340); q = hold(int(r.integers(1e6)), w, h, 160, 2 if h > 300 else 1, r.random() < .5); s.at(q, x, z, a_ + 180, y=y - 26, sink=0)
    lit = Build(77)
    for i in range(150): k = int(r.integers(0, 7)); a = r.uniform(80, 280) * D; q = at(a, wall(a, k + 1) - 26, n_(k + 1, a) - r.uniform(70, 170)); lit.frame(q, np.degrees(a) + 180); lit.flat((-20, 34, 34), (40, 0, 0), (0, -68, 0), ('pane', dict(col='#ff9838', bright=1.15, lead=16.)), wear=0); lit.beam((-32, 40, 10), (32, 40, 10), 62, 14, (0, 1, 0), SLAB, end=SLAB); lit.beam((-32, -40, 10), (32, -40, 10), 62, 14, (0, 1, 0), SLAB, end=SLAB)
    lit.frame(); s.at(lit, 0, 0, y=0, sink=0)
    for k, a_, st in ((0, 172, 2), (1, 152, 2), (2, 204, 2), (3, 132, 2), (4, 192, 2), (1, 226, 2), (5, 168, 2), (3, 250, 2)): a = a_ * D; x, z, y = on(a, k, W + 60); s.at(scaffold(20 + k, 250, 140, st, 200), x, z, a_ + 180, y=y - 400, sink=0)
    for k, a_, l in ((2, 160, 'pot'), (3, 214, 'slab'), (4, 118, 'pot'), (1, 184, 'slab'), (5, 206, 'pot')): a = a_ * D; x, z, y = on(a, k, W - 50); s.at(crane(40 + k, 330, 330, l), x, z, a_ + 90, y=y - 4, sink=0)
    p = Build(9)
    for k, a_, st in ((1, 140, True), (2, 262, True), (3, 176, False), (4, 100, False)):
        a = a_ * D; y = n_(k, a) + 4; f = 400 * np.interp((y + 60) / H, [0, .10, .30, .55, .80, 1], [1.08, 1., .82, .58, .50, .56]); bridge(p, at(a, wall(a, k) + 30, y), at(a, f - 6, y + (0 if st else 30)), 130 if st else 100, stone=st, sag=.03, gap=.05, seed=k)
    for k, a0, a1 in ((4, 128, 238), (6, 140, 205), (5, 100, 172)): q = [at(a * D, wall(0, k) + 40, n_(k, a * D) + 210) for a in (a0, a1)]; chain(p, q[0], q[1], 34, 260)
    for a_ in (120, 165, 205, 240): a = a_ * D; chain(p, at(a, 210, H * .84), at(a, wall(a, 6), n_(6, a) + 190), 34, 140)
    s.at(p, 0, 0, y=0, sink=0); w = wheel(3, 300, 100); a = 128 * D; s.at(w, *(at(a, wall(a, 0) + 30, 0)[[0, 2]]), 128 + 90 - 90, y=n_(0, a) + 160, sink=0); a = 226 * D; s.at(wheel(4, 230, 90), *(at(a, wall(a, 3) - 60, 0)[[0, 2]]), 226, y=n_(3, a) + 240, sink=0)
    for a_, k in ((146, 2), (212, 1)): a = a_ * D; s.pour(at(a, wall(a, k) + 40, n_(k, a) - 40), at(a, wall(a, 0) - 80, 0), 120, (np.cos(a), 0, -np.sin(a)))
    for i in range(10): a = i * 36 * D; s.lamps.append((at(a, 760, 240), np.array([1., .36, .08]) * 1.5, 430, False))
    a = .10; k = 3; y = n_(k, a); L = at(a, wall(a, k) - 210, y); f = Build(12); [f.beam((x, y - 6, wall(a, k) + 120), (x + 6, y - 6, wall(a, k) - 520), 48, 10, (0, 1, 0), 'planks', solid='planks', dens=.8) for x in np.arange(0, 250, 51)]; [f.beam((x, y - 22, wall(a, k) + 60), (x, y - 22, wall(a, k) - 510), 22, dens=.7) for x in (10, 220)]; [f.beam((x, y - 380, wall(a, k) + 30), (x, y - 30, wall(a, k) - 280), 22, dens=.7) for x in (10, 220)]; [brazier(f, *(at(q, wall(q, k) + 60, 0)[[0]]), n_(k, q) - 4, at(q, wall(q, k) + 60, 0)[2], 1.5) for q in (-.02 + 2 * np.pi * 0 + .02, .24)]; s.at(f, 0, 0, y=0, sink=0); [fire(s, at(q, wall(q, k) + 60, 0)[0], n_(k, q), at(q, wall(q, k) + 60, 0)[2], 1.5) for q in (.0, .24)]
    s.sparks(260, (-1500, 60, -2200), (1500, 2700, 1500)); s.mist(r.uniform((-900, 40, -900), (900, 260, 900), (26, 3)), r.uniform(260, 520, 26), (1., .38, .10), .30); q = at(.17, wall(.17, k) + 150, 0); s.folk('hobnail', q[0], q[2], 160, y=n_(k, .17) + 2)
    for a_, k_, w_ in ((158, 1, 'haul'), (180, 1, 'dunt'), (172, 2, 'clinker'), (196, 3, 'haul'), (118, 2, 'hobnail')): q = at(a_ * D, wall(0, k_) + 60, n_(k_, a_ * D)); s.folk(w_, q[0], q[2], a_, 1.3, y=q[1])
    s.done(((300, y + 430, wall(0, k) + 60), (-20, y - 470, -1100)), (120, wall(a, k) - 440, 0, y + 2), sees=19000, haze='#35130a', **DEEP)
@scene
def tor_hung():
    """two: over a lake of fire, a city that hangs from the roof. The roof was the only part that kept still"""
    s = cave('tor_hung', lava=0., bounce=(.58, .47, .46), pic=620); b = Build(3); r = np.random.default_rng(5); C = (0, -1500)
    b.add(Chart(lambda u, v: (lambda a, y: (lambda q: q + (330 * noise(q, 900, 4, 4) + 260 * (.4 - np.abs(noise(q, (500, 1400, 500), 4, 5))))[..., None] * np.stack([np.sin(a), 0 * a, np.cos(a)], -1))(np.stack([np.sin(a) * (4300 - 500 * v), y, C[1] + np.cos(a) * (4300 - 500 * v)], -1)))(-2 * np.pi * u, -300 + 4000 * (1 - v)), (9000, 4000), 'deep', np.linspace(0, 1, 61), np.linspace(0, 1, 13), wear=0, dens=.55, seed=2., lava=0., reach=1500, power=1.1)); dome(b, C[0], C[1], 4500, 3500, 4600, 0., lava=0., reach=2600, power=.9); s.at(b, 0, 0, y=0, sink=0)
    def spike(seed, x, z, top, tip, r0, houses=(), rings=(), n=22):
        """rock that hangs, with a city round it"""
        q = Build(seed); H = top - tip; f = lambda t: np.interp(t, [0, .12, .30, .55, .80, .95, 1], [1.9, 1.25, 1., .78, .46, .16, .02]) * r0; T = np.linspace(0, 1, 14); q.tube([(0, top - H * t, 0) for t in T], [f(t) for t in T], 'deep', n, rough=lambda P: r0 * .16 * noise(P, (r0 * .8, r0 * 1.6, r0 * .8), 4, seed), wear=0, dens=.7, lava=0., reach=1500, power=1.6, veins=.15)
        for t, wide in rings:
            y = top - H * t; a = f(t); q.turned([(a * .8, y + 6), (a + wide, y + 6), (a + wide, y - 30), (a * .7, y - 150)], BLACK, n, dens=.6); q.turned([(a + wide - 6, y + 62), (a + wide + 6, y + 58), (a + wide - 6, y + 52)], OLD, n, dens=.6); [q.beam((np.sin(e) * (a + wide), y + 62, np.cos(e) * (a + wide)), (np.sin(e) * (a + wide), y, np.cos(e) * (a + wide)), 12, skin=OLD, dens=.6) for e in np.arange(n) * 2 * np.pi / n]
            m = max(4, int(2 * np.pi * a / 400))
            for i in range(m):
                e = i * 360 / m + seed * 37 % 50; h = float(r.choice([210, 270, 350])); g = hold(int(r.integers(1e6)), min(300, a * .9), h, 150, 2 if h > 300 else 1, r.random() < .35); d = np.radians(e); g = g; M = yaw(e); q.charts += [c.moved(M, vec(np.sin(d) * (a + wide - 150), y + 4, np.cos(d) * (a + wide - 150))) for c in g.charts]; q.lamps += [(M @ p + vec(np.sin(d) * (a + wide - 150), y + 4, np.cos(d) * (a + wide - 150)), c, R_, False) for p, c, R_, _ in g.lamps]
        for i in range(int(H / 90)):
            t = r.uniform(.14, .78); e = r.uniform(0, 360); a = f(t) * 1.04; d = np.radians(e); y = top - H * t; q.frame((np.sin(d) * a, y, np.cos(d) * a), e); q.flat((-22, 38, 22), (44, 0, 0), (0, -76, -6), ('pane', dict(col='#ff9838', bright=1.2, lead=17.)), wear=0); q.beam((-32, 46, 16), (32, 46, 16), 40, 14, (0, 1, 0), SLAB, end=SLAB); q.frame()
        s.at(q, x, z, y=0, sink=0); return q
    spike(11, 0, -1500, 3900, 620, 720, rings=((.34, 230), (.55, 210), (.74, 170)))
    for i, (x, z, top, tip, r0, R_) in enumerate(((-1750, -1250, 3900, 1250, 330, ((.42, 170), (.68, 140))), (1700, -900, 3900, 1100, 360, ((.38, 180), (.64, 150))), (-1150, -3100, 3900, 900, 420, ((.45, 180),)), (1350, -3000, 3900, 1300, 400, ((.45, 180),)), (-2900, -2500, 3900, 1500, 380, ()), (2900, -2300, 3900, 1700, 380, ()), (-850, 60, 3900, 2350, 170, ()), (900, 300, 3900, 2450, 190, ()))): spike(20 + i, x, z, top, tip, r0, rings=R_)
    y1 = 3900 - 3280 * .55; y2 = 3900 - 3280 * .74; p = Build(7); lx, lz = -40, 640
    led = Build(8); led.turned([(260, 6), (330, 4), (350, -20), (320, -200), (260, -520), (330, -1100), (470, -1700)], 'deep', 26, wob=lambda a, v: 1 + .10 * np.sin(3 * a) + .05 * np.sin(7 * a), rough=lambda P: 46 * noise(P, (200, 300, 200), 4, 3) * sm(-20, -90, P[..., 1] - 0), wear=0, dens=.8, lava=-y2 + 60, reach=900, power=1.8); led.disc((0, 6, 0), (0, 1, 0), 300, ('slabfloor', dict(pal='dark')), sides=20, wear=0, solid='stone'); s.at(led, lx, lz + 60, y=y2 - 20, sink=0)
    c = vec(0, 0, -1500); rr = lambda t: np.interp(t, [.30, .55, .80], [1., .78, .46]) * 720; bridge(p, (lx, y2 - 6, lz - 230), (0, y2 + 6, -1500 + rr(.74) + 172), 150, sag=.05, gap=.04)
    for (x, z, top, tip, r0, R_), t in zip(((-1750, -1250, 3900, 1250, 330, 170), (1700, -900, 3900, 1100, 360, 180), (-1150, -3100, 3900, 900, 420, 180), (1350, -3000, 3900, 1300, 400, 180)), (.42, .38, .45, .45)): ya = top - (top - tip) * t; d = vec(x, 0, z + 1500); L = np.linalg.norm(d); d /= L; bridge(p, d * (rr(.34) + 226) + vec(0, 3900 - 3280 * .34 + 6, -1500), vec(x, ya + 6, z) - d * (r0 * .92 + R_ - 4), 110, sag=.05, seed=4)
    for x, z in ((-150, 560), (150, 560)): chain(p, (lx + x, y2 + 190, lz + z - 700 + 60), (x * 1.6, 3900 - 3280 * .30, -1500 + 700), 32, 120); p.beam((lx + x, y2 + 240, lz + z - 640), (lx + x, y2 - 30, lz + z - 640), 40, dens=.7)
    s.at(p, 0, 0, y=0, sink=0); f = Build(12); [brazier(f, x, y2 - 14, z, 1.4) for x, z in ((lx - 190, lz - 90), (lx + 190, lz - 60))]; s.at(f, 0, 0, y=0, sink=0); [fire(s, x, y2 - 14, z, 1.4) for x, z in ((lx - 190, lz - 90), (lx + 190, lz - 60))]
    for a_, w, y in ((160, 330, 2300), (205, 260, 2700), (228, 200, 1700), (128, 240, 2000)): a = np.radians(a_); q = lambda d, y: (np.sin(a) * d, y, C[1] + np.cos(a) * d); s.pour(q(3900, y), q(3560, -20), w, (np.cos(a), 0, -np.sin(a)), 420)
    for x, z, h, k in ((-620, -500, 420, 1.), (760, -620, 560, 1.2), (-2100, -2000, 700, 1.6), (2100, -1900, 620, 1.5), (300, -2700, 500, 1.4), (-900, 500, 300, .9)): g = Build(int(h)); g.turned([(10, h), (60 * k, h * .8), (120 * k, h * .4), (240 * k, -40)], 'deep', 14, rough=lambda P: 26 * noise(P, 160, 3, 4), wear=0, dens=.6, lava=0, reach=500, power=2.); s.at(g, x, z, y=0, sink=0)
    for x, z in ((0, -1500), (-900, -800), (900, -800), (-900, -2400), (900, -2400), (0, 200)): s.lamps.append((vec(x, 380, z), np.array([1., .36, .08]) * 1.7, 640, False))
    s.sparks(300, (-1900, 60, -2600), (1900, 2700, 900), (6, 15)); s.mist(r.uniform((-3000, 40, -3600), (3000, 420, 400), (46, 3)), r.uniform(420, 900, 46), (1., .38, .10), .28); s.folk('portcullis', -120, 520, 200, y=y2 - 10).folk('haul', 10, 60, 180, y=y2 - 34); s.done(((190, y2 + 330, 1420), (0, y2 + 300, -1200)), (60, 590, 0, y2 - 8), sees=19000, haze='#43190c', **DEEP)
@scene
def tor_street():
    """three: a canyon with a river of fire in it, a street on each side, and at the end of it the king, who has had himself made large"""
    rise = lambda z: .13 * np.maximum(900 - np.asarray(z, float), 0) * 1.; off = lambda z: 90 * np.sin(np.asarray(z) / 900); s = cave('tor_street', lava=None, bounce=(.62, .51, .48)); lv = lambda z: float(rise(z)) - 60; b = Build(3); Zs = (-4300, 1900)
    O = [(150, -160), (165, -10), (185, 0), (560, 0), (600, 40), (640, 330), (665, 340), (960, 340), (1000, 380), (1040, 690), (1060, 700), (1330, 700), (1370, 760), (1500, 1500), (1420, 2300), (1050, 2900), (520, 3250), (-60, 3380)]; flat = (1, 2, 5, 6, 7, 10, 11)
    for e in (1, -1): section(b, [(-o, y) for o, y in O[::-1]], Zs, off, rise, 'deep', seed=3 if e > 0 else 8, amp=70, n=100, flat=tuple(len(O) - 2 - i for i in flat), side=e, dens=.75, parts=5, lava=60., reach=900, power=1.2, veins=.2)
    s.at(b, 0, 0, y=0, sink=0); V, uv = [], []; Z = np.linspace(1900, -4300, 40)
    for z in Z: V += [(float(off(z)) - 230, lv(z), z), (float(off(z)) + 230, lv(z), z)]; uv += [(0, z / 430), (1.07, z / 430)]
    F = np.array([t for i in range(39) for t in ((2 * i, 2 * i + 1, 2 * i + 3), (2 * i, 2 * i + 3, 2 * i + 2))]); s.raw(V, np.concatenate([F, F[:, ::-1]]), uv, 1., picture('pond', LAVA)[..., :3], (0, -3))
    r = np.random.default_rng(6)
    for y, o, step, w0 in ((0, 500, 400, 330), (340, 895, 370, 300), (700, 1265, 420, 320)):
        for e in (-1, 1):
            z = 900. + r.uniform(-200, 100)
            while z > -2900:
                h = float(r.choice([220, 270, 340, 400])); w = r.uniform(.8, 1.05) * w0; s.at(hold(int(r.integers(1e6)), w, h, 150, 2 if h > 300 else 1, r.random() < .4), float(off(z)) + e * o, z, -90 * e, y=float(rise(z)) + y - 24, sink=0); z -= step * r.uniform(.9, 1.35)
    p = Build(9)
    for z, y, o, st in ((260, 0, 175, True), (-900, 0, 175, True), (-2100, 0, 175, True), (-420, 340, 660, False), (-1500, 340, 660, False)): Y = float(rise(z)) + y + 6; c = float(off(z)); bridge(p, (c - o, Y, z), (c + o, Y, z), 150 if st else 110, stone=st, sag=.05, gap=.05, seed=int(-z) % 7 + 1)
    for z in (-200, -1300): Y = float(rise(z)); chain(p, (float(off(z)) - 1350, Y + 1500, z), (float(off(z)) + 1350, Y + 1500, z), 40, 420)
    s.at(p, 0, 0, y=0, sink=0); [s.at(scaffold(30 + i, 250, 150, 2, 185), float(off(z)) + e * 590, z, -90 * e, y=float(rise(z)) - 8, sink=0) for i, (z, e) in enumerate(((-60, 1), (-1330, -1), (-2300, 1), (-640, -1)))]; [s.at(crane(50 + i, 340, 300, l), float(off(z)) + e * 710, z, 90 + 90 * e, y=float(rise(z)) + 340, sink=0) for i, (z, e, l) in enumerate(((-760, 1, 'pot'), (-150, -1, 'slab'), (-1900, -1, 'pot')))]
    e_ = Build(4); e_.patch(lambda u, v: (lambda x, y: np.stack([x, y, -4150 + 260 * noise(np.stack([x, y, 0 * x], -1), (700, 900, 700), 4, 6)], -1))(-1900 + 3800 * u, 4300 - 4300 * v), (3800, 4300), 'deep', 20, 22, wear=0, dens=.6, lava=500., reach=900, power=1.4, veins=.35); s.at(e_, 0, 0, y=0, sink=0); z = -3000; Y = float(rise(z)); s.pour((float(off(z)), 4300, z - 700), (float(off(z)), Y, z - 640), 1500, tile=620, speed=-3, out=90); G = dict(sun=(.1, .5, .9), amb=.55, tile=700, pal=('#0c0b0c', '#1e1c1d', '#343031', '#4e4847', '#726a66'), glow=(Y, 700, (1.6, .60, .16)), bright=1.9); s.statue('overburden', (float(off(z)), Y + 330, z), 9.5, 0, **G); d = Build(15); block(d, -520, 520, -330, 420, -400, 330, BLACK, top=SLAB); d.disc((0, 130, 424), (0, 0, 1), 130, ('pane', dict(col='#ff9a30', bright=1.6, lead=300.)), wear=0); d.tube([(np.cos(q) * 150, 130 + np.sin(q) * 150, 426) for q in np.linspace(0, 2 * np.pi, 15)], 34, SLAB, 7, up=(0, 0, 1)); s.at(d, float(off(z)), z, y=Y, sink=0); s.pour((float(off(z)), Y + 100, z + 470), (float(off(z)), Y - 50, z + 640), 200, tile=300)
    for e in (-1, 1): s.at(furnace(60 + e, 1500, 260, 5, 0), float(off(-3050)) + e * 860, -3050, y=float(rise(-3050)) + 330, sink=0); s.smoke((float(off(-3050)) + e * 780, float(rise(-3050)) + 1830, -3050), 260, 7, (.32, .17, .13), (0, 0), 1., .7); s.blaze((float(off(-3050)) + e * 780, float(rise(-3050)) + 1810, -3050), 260)
    for z in np.arange(700, -3600, -600): s.lamps.append((vec(float(off(z)), lv(z) + 150, z), np.array([1., .36, .08]) * 1.6, 420, False))
    f = Build(12); Q = [(e * 215, z) for z in (560, -180, -1200, -2400) for e in (-1, 1)]; [brazier(f, float(off(z)) + x, float(rise(z)), z, 1.2) for x, z in Q]; s.at(f, 0, 0, y=0, sink=0); [fire(s, float(off(z)) + x, float(rise(z)), z, 1.2) for x, z in Q]
    s.sparks(260, (-900, 0, -3300), (900, 1900, 1200)); s.mist([(float(off(z)) + r.uniform(-160, 160), lv(z) + 70, z) for z in r.uniform(-3600, 1000, 34)], r.uniform(200, 420, 34), (1., .38, .10), .30); [s.folk(w, float(off(z)) + x, z, t, k, y=float(rise(z)) + y + 2) for w, x, z, t, k, y in (('haul', 330, 330, 0, 1., 0), ('clinker', -340, 250, 80, 1.1, 0), ('dunt', 380, -350, 260, 1.1, 0), ('hobnail', -250, -60, 120, 1., 0), ('pebble', -260, 520, 160, 1., 0), ('lode', -360, -520, 100, 1.1, 0))]
    s.done(((float(off(900)) + 60, 480, 1560), (-40, 560, -1500)), (float(off(260)) - 20, 265, 0, float(rise(260)) + 40), sees=20000, haze='#3e170b', **DEEP)
@scene
def tor_mines():
    """behind the city: what the city is for"""
    road = Road([(60, 0, 1700), (0, 0, 900), (-120, 10, 300), (60, 30, -300), (260, 60, -900), (120, 90, -1700)], 95)
    def h(x, z): d, py = road(x, z); y = 60 * R(x, z, 420, 3) + 16 * R(x, z, 110, 4) + 320 * sm(420, 1100, np.abs(x)) * (1 + .4 * R(x, z, 500, 6)); pit = np.hypot((x + 760) / 1.1, z + 620) + 50 * R(x, z, 260, 7); y = y - 900 * sm(520, 380, pit); return y + (py - y) * sm(220, 10, d)
    s = cave('tor_mines', h, lava=-360., bounce=(.56, .51, .62), size=5200); b = Build(3); A, D_ = 1900, 2500
    def W(u, v): a = 2 * np.pi * u; t = v; q = np.cos(t * np.pi / 2) ** .7; p = np.stack([np.sin(a) * A * q, -200 + 2700 * np.sin(t * np.pi / 2), -600 + np.cos(a) * D_ * q], -1); e = 300 * noise(p, 700, 4, 4) + 240 * (.4 - np.abs(noise(p, (420, 900, 420), 4, 5))); return p + e[..., None] * np.stack([np.sin(a), -.5 + 0 * a, np.cos(a)], -1)
    b.add(Chart(W, (6500, 3300), 'deep', np.linspace(0, 1, 65), np.linspace(0, 1, 21), wear=0, dens=.75, seed=2., lava=-300., reach=600, power=.7, veins=.30, vein='#9a5cff', pal='dark')); s.at(b, 0, 0, y=0, sink=0)
    def crystals(seed, n, k):
        c = Build(seed); r = np.random.default_rng(seed)
        for i in range(n): l = r.uniform(90, 260) * k; d = vec(r.normal(0, .5), 1, r.normal(0, .5)); d /= np.linalg.norm(d); p = vec(r.normal(0, 40), -12, r.normal(0, 30)) * k; w = l * r.uniform(.10, .17); c.tube([p + d * l, p + d * l * .82, p], [.5, w, w * .8], 'amethyst', 6, wear=0, dens=1.1)
        c.lamp((0, 120 * k, 60), (.62, .34, 1.), 190 * k, 1.8, False); return c
    r = np.random.default_rng(4); [s.at(crystals(i + 3, 7, k), x, z, i * 50, sink=10) for i, (x, z, k) in enumerate(((560, 420, 1.1), (-520, 560, .9), (900, -300, 1.8), (640, -1150, 1.5), (-300, -1500, 1.6), (-1250, 260, 1.7), (1200, 500, 1.6), (-1300, -1400, 2.1), (330, -2100, 2.2)))]
    s.at(scaffold(5, 330, 170, 5, 215), 760, -760, -50, sink=20); s.at(scaffold(6, 330, 170, 4, 215), -1180, -900, 60, y=30, sink=20); s.at(scaffold(7, 300, 160, 5, 215), 250, -1500, 10, sink=20); s.at(crane(8, 520, 420, 'pot'), -230, -700, 180, k=1.15); s.at(crane(9, 420, 330, 'slab'), 640, 40, 200); w = wheel(3, 330, 110); s.at(w, -640, -1330, 20, y=430, sink=0); g = Build(6); [g.beam((x, 440, z), (x * 1.5, -60, z), 40, dens=.7) for x in (-130, 130) for z in (-120, 120)]; s.at(g, -640, -1330, 20, y=0, sink=0)
    T = Build(9); P = [(x + 24, y + 3, z) for x, y, z in road.P[8:-4:6]]; rails(T, P); q = [vec(700, s.y(700, 300) + 4, 330), vec(420, s.y(420, 180) + 4, 190), vec(80, 34, 60)]; rails(T, q); s.at(T, 0, 0, y=0, sink=0)
    for x, z, t, k in ((40, 380, 10, 2.), (130, -560, -20, 2.), (560, 250, 60, 1.8)): s.at(thing('cart'), x, z, t, k=k)
    m = Build(8)
    for x, z, t in ((1230, -900, -65), (-60, -2300, 0)): y = s.y(x, z); m.frame((x, y, z), t); m.disc((0, 150, -20), (0, 0, 1), 190, 'black', wear=0); [m.beam((e * 160, 330, 10), (e * 180, -30, 10), 44, dens=.7) for e in (-1, 1)]; m.beam((-240, 345, 10), (240, 345, 10), 52, dens=.7); m.lamp((0, 170, 100), (1., .5, .18), 200, 1.5, False); m.frame()
    s.at(m, 0, 0, y=0, sink=0); f = Build(12); Q = [(-240, 520, 1.1), (250, 120, 1.1), (-150, -330, 1.1), (430, -1100, 1.3), (-420, -1500, 1.3)]; [brazier(f, x, s.y(x, z), z, k) for x, z, k in Q]; s.at(f, 0, 0, y=0, sink=0); [fire(s, x, s.y(x, z), z, k) for x, z, k in Q]; s.lamps.append((vec(-760, -200, -620), np.array([1., .36, .08]) * 2.4, 520, False)); s.sparks(120, (-1100, -200, -1000), (-400, 900, -300)); s.sparks(90, (-1200, 100, -2000), (1200, 1500, 700), (4, 10), 7, (.78, .55, 1.)); s.mist(r.uniform((-1100, -330, -950), (-420, -100, -300), (10, 3)), r.uniform(260, 420, 10), (1., .38, .10), .4)
    s.folk('haul', -110, 140, 170, 1.1).folk('lode', 330, 480, 230, 1.1).folk('quarry', 420, -60, 200, 1.1).folk('quarry', -330, 250, 120, 1.1).folk('dunt', 220, -760, 190, 1.2); s.done(((-60, 330, 1330), (0, 330, -700)), (-70, 640, 0), sees=17000, haze='#1d1322', **DEEP)
if __name__ == '__main__':
    # one scene in a call, and several calls side by side, is quickest: `mountain.py tor_shaft`. NO_SHOT=1: build it only, `ONLY_SHOT=1` afterwards for the pictures of all of them
    for a in [a for a in sys.argv[1:] if a in S] or list(S):
        t = time.time(); os.environ.get('ONLY_SHOT') or S[a](); os.environ.get('NO_SHOT') or print(shot(a)); print(a, round(time.time() - t), 's', flush=True)
