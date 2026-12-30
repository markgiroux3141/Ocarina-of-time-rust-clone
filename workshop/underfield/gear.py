"""What people built and what grew in Underfield's hollows, each piece of it a chart of the building kit with a picture of its own (workshop/buildings).
Points are the world's. What one walks on or bumps into is props.py's: here is only what it looks like."""
from buildings.parts import *
from buildings.form import unit
from buildings.skins import STONE
from land import noise, sm
from buildings.designs.forest import small_toadstool
import zlib
GEAR = {}               # name: (Build, where it begins)
FUN = ('#3a1c0a', '#7a4318', '#b87430', '#dba660', '#f2dcae')
FUN2 = ('#2c1c14', '#6a4a34', '#a88058', '#d8b88c', '#f4e4c4')
UP_ = vec(0, 1, 0)
def gear(name, base):
    b = Build(zlib.crc32(name.encode()) % 9973); GEAR[name] = (b, vec(*base)); return b
def side(d): return vec(d[2], 0, -d[0])       # to the right of whoever looks at it from out there
def along_(L):
    """a function from 0 to 1 along a line of points"""
    L = np.asarray(L, float); s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(L, axis=0), axis=1))]); return (lambda t: np.array([np.interp(t * s[-1], s, L[:, i]) for i in range(3)])), s[-1]
def boards(b, A, B, wide=17., thick=6., pal='old', gap=1.6, ragged=2.5, loose=.5, solid=None):
    """boards laid across from the line A to the line B, each a piece of wood by itself; their tops are where the lines are"""
    f, l = along_(A); g, m = along_(B); n = max(1, round(max(l, m) / wide))
    for i in range(n):
        t = (i + .5) / n; p, q = f(t), g(t); x = unit(q - p); u = unit(np.cross(f(min(1, t + .02)) - f(max(0, t - .02)), x)); u = u if u[1] > 0 else -u; r = b.r.uniform; h = u * (thick / 2) + UP_ * r(0, loose)
        b.beam(p - x * r(0, ragged) - h, q + x * r(0, ragged) - h, max(l, m) / n - gap, thick * r(.85, 1.1), u, 'timber', pal=pal if r() < .8 else ('oak' if pal == 'old' else pal), solid=solid)
    return b
def post(b, foot, h, r=9., pal='oak', wraps=0, cap=True):
    """a trunk stood in the ground, its bark on, a rope round it"""
    p = vec(*foot); j = vec(b.r.uniform(-1.5, 1.5), 0, b.r.uniform(-1.5, 1.5)); b.tube([p + [0, h, 0] + j, p + [0, h * .5, 0], p - [0, 34, 0]], [r * .86, r * .94, r * 1.08], 'bark', 9, caps=(1, 0), size=8., pal=pal)
    for i in range(wraps): y = h - 12 - 4.4 * i; b.tube([p + j + [np.sin(a) * r * 1.02, y + a * .55, np.cos(a) * r * 1.02] for a in np.linspace(0, 6.283, 11)], 2.3, 'rope', 6, up=(0, 1, 0))
    return b
def rope(b, p, q, sag=8., r=1.9, n=9): s = np.linspace(0, 1, n)[:, None]; p, q = vec(*p), vec(*q); return b.tube(p + (q - p) * s - UP_ * (4 * sag * s * (1 - s)), r, 'rope', 6, up=(0, 1, 0) if abs(unit(q - p)[1]) < .9 else (0, 0, 1))
def bracket(b, c, d, w, deep, h=11., inn=40., pal=FUN, seed=1, kids=True):
    """a fungus that has grown out of a wall, closed all round. c: on the wall's face, at the height one stands; d: out of the wall. Gives the edge one can stand up to: (inner, outer)"""
    c = vec(*c); d = unit(vec(d[0], 0, d[2])); t = side(d); k = lambda p: 1 + .045 * np.sin(3 * p + seed) + .025 * np.sin(8 * p + 2.1 * seed); X = lambda p, f=1.: c + t * (np.sin(p) * w / 2 * k(p) * f)[..., None] + d * (np.cos(p) * deep * k(p) * f)[..., None]; I = lambda p: c + t * (np.sin(p) * w * .30)[..., None] - d * inn; A = lambda u: (u - .5) * 3.6; mixv = lambda a, z, v: a + (z - a) * v[..., None]; y = lambda v: v[..., None] * UP_
    rim = lambda p, s: X(p, np.interp(s, [0, .3, .7, 1], [1., 1.025, 1.015, .95])) - y(np.interp(s, [0, .3, .7, 1], [0, .28 * h, .72 * h, h]) * (1 + .12 * np.sin(5 * p + seed)))
    b.patch(lambda u, v: mixv(I(A(u)), X(A(u)), v ** .85) + y(2.2 * (1 - v * v) + .8 * np.sin(v * 17) * v), (w * 1.35, deep + inn), ('cap', dict(spots=0, pal=pal)), 12, 5); b.patch(lambda u, v: rim(A(u), v), (w * 1.6, h * 1.4), ('cap', dict(spots=0, pal=tuple(pal[1:]) + ('#fdf4dc',))), 12, 3, wear=.4)
    b.patch(lambda u, v: mixv(rim(A(u), np.ones_like(v)), I(A(u)) - y(0 * v + h + deep * .52), v) + y(deep * .10 * np.sin(np.pi * v)), (w * 1.35, deep + inn), ('gills', dict(n=int(w * .8), pal=('#2c1c10', '#6a4a2c', '#a07c50', '#cbaa7c', '#ead8b0'))), 12, 4, wear=.5)
    if kids:
        for s, f, dy in ((-1, .40, -h - deep * .22), (1, .32, -h - deep * .34)): p = c + t * s * w * .30 - d * 4 + UP_ * dy; bracket(b, p, unit(d + t * s * .5), w * f, deep * f * .9, h * .6, inn * .8, pal, seed + 3 + s, False)
    q = np.linspace(-1.5, 1.5, 9); return I(q) + [0, 1, 0], X(q, .97)
def shelf(name, c, d, w, deep, seed): b = gear(name, c); return bracket(b, c, d, w, deep, 15., 46., FUN2 if seed % 3 == 0 else FUN, seed)
# ---------------------------------------------------------------- wood on the rock
def stand(name, c, d, t, w):
    """six boards on two beams driven into the wall, struts under them, pegs and a rail to hold on to at the wall"""
    b = gear(name, c); boards(b, [c - t * w / 2 - d * 66, c - t * w / 2 + d * 62], [c + t * w / 2 - d * 66, c + t * w / 2 + d * 62], 21., 7., solid=None)
    for e in (-w * .34, w * .34):
        b.beam(c + t * e - d * 66 - [0, 12.5, 0], c + t * e + d * 95 - [0, 12.5, 0], 11, 11, pal='dark'); b.beam(c + t * e - d * 48 - [0, 14, 0], c + t * e + d * 66 - [0, 120, 0], 10, 10, pal='dark', n=2, bend=-3); p = c + t * e - d * 40 - [0, 20, 0]; b.tube([p + t * (np.cos(a) * 9) + UP_ * (np.sin(a) * 13 + 4) for a in np.linspace(0, 6.283, 11)], 2.1, 'rope', 6, up=d)
        [b.beam(c + t * e - d * r + [0, 1.2, 0], c + t * e - d * r - [0, 6, 0], 3.4, skin='iron') for r in (56, 14, -26)]
    b.beam(c - t * w * .43 - d * 58 - [0, 26, 0], c + t * w * .43 - d * 58 - [0, 26, 0], 8, 8, pal='dark'); return b
def lip(name, c, d, t, w, r0=-66., r1=12.):
    """old boards on a ledge's end, two bearers and struts under them. w: half as wide"""
    b = gear(name, c); boards(b, [c - t * w + d * r0, c - t * w + d * r1], [c + t * w + d * r0, c + t * w + d * r1], 16., 6.)
    for e in (-w + 8, w - 8): b.beam(c + t * e + d * (r0 + 4) - [0, 11, 0], c + t * e + d * (r1 + 5) - [0, 11, 0], 10, 10, pal='dark'); b.beam(c + t * e + d * (r1 - 6) - [0, 14, 0], c + t * e + d * (r1 - 46) - [0, 96, 0], 8.5, 8.5, pal='dark'); [b.beam(c + t * e + d * r + [0, 1., 0], c + t * e + d * r - [0, 6, 0], 3.2, skin='iron') for r in (r1 - 8, r1 - 40)]
    b.beam(c - t * (w + 3) + d * (r1 - 2) - [0, 10, 0], c + t * (w + 3) + d * (r1 - 2) - [0, 10, 0], 8, 9, pal='dark'); return b
def jut(name, c, d, t, back):
    """boards out over an edge, for a rope ladder to hang from"""
    b = gear(name, c); boards(b, [c - t * 42 - d * back, c - t * 42], [c + t * 42 - d * back, c + t * 42], 16., 6.)
    for e in (-34, 34): b.beam(c + t * e - d * (back + 12) - [0, 11, 0], c + t * e + d * 7 - [0, 11, 0], 9, 9, pal='dark'); post(b, c + t * e - d * 7 + [0, 0, 0], 38, 5., 'oak', 2)
    b.tube([c - t * 34 - d * 7 + [0, 24, 0], c - d * 7 + [0, 20, 0], c + t * 34 - d * 7 + [0, 24, 0]], 1.9, 'rope', 6, up=(0, 1, 0)) if 0 else None; b.beam(c - t * 44 - d * 1 - [0, 6, 0], c + t * 44 - d * 1 - [0, 6, 0], 9, 9, pal='dark'); return b
def footway(name, P, w, h=36., posts=4):
    """a bridge bent over water: P(e) gives its line e to the side"""
    b = gear(name, P(0.).mean(0) - [0, 24, 0]); boards(b, P(-w / 2), P(w / 2), 15., 6., 'old')
    for e in (-w / 2 + 6, w / 2 - 6): b.tube(P(e, -11), 6., 'timber', 7, up=(0, 1, 0), pal='dark')
    for e in (-w / 2 - 2, w / 2 + 2):
        L = P(e); n = len(L); at_ = np.linspace(0, n - 1, posts).round().astype(int)
        for j in at_: b.beam(L[j] + [0, h + 7, 0], L[j] - [0, 24, 0], 8, 8, (1, 0, 0), pal='oak'); b.turned([(1, h + 14), (4.4, h + 11), (4.8, h + 7), (3, h + 5)], 'timber', 8, (0, 0), pal='oak') if 0 else None
        b.tube(L + [0, h, 0], 3.4, 'timber', 7, up=(0, 1, 0), pal='oak'); b.tube(L + [0, h * .52, 0], 2.4, 'timber', 6, up=(0, 1, 0), pal='oak')
    return b
def plank(name, c, d, t, r0, r1):
    """one thick board over nothing, stones on its end"""
    b = gear(name, c); [b.beam(c + d * r0 + t * e - [0, 4, 0], c + d * (r1 + b.r.uniform(-3, 3)) + t * e - [0, 4, 0], 23, 7, (0, 1, 0), pal='pale', n=4, bend=0) for e in (-12, 12)]; [b.beam(c + d * r - t * 23 - [0, 10, 0], c + d * r + t * 23 - [0, 10, 0], 6, 5, pal='dark') for r in (r0 + 60, (r0 + r1) / 2 + 20, r1 - 12)]; b.beam(c + d * (r0 - 20) - [0, 13, 0], c + d * (r0 + 112) - [0, 13, 0], 12, 11, pal='dark'); [b.turned([(1, 24 * s), (14 * s, 20 * s), (19 * s, 9 * s), (17 * s, -4)], ('rock', dict(pal='grey')), 9, tuple((c + d * r + t * e)[[0, 2]]), rough=lambda P: 3 * noise(P, 22, 2, 4)) if 0 else rock(b, c + d * r + t * e, 17 * s) for r, e, s in ((r0 + 14, -9, 1.), (r0 + 8, 13, .8), (r0 + 34, 6, .7))]; return b
def closed(f, r):
    """that unevenness, less and less towards the middle: otherwise it pushes the crown of a round stone open, and one looks in"""
    return lambda P: f(P) * sm(0, r * .5, np.hypot(P[..., 0], P[..., 2]))
def rock(b, p, r, flat=.7, pal='grey', layers=.3, seed=None, solid=None):
    """one stone, bedded in what it lies on"""
    p = vec(*p); z = b.r.uniform(0, 99) if seed is None else seed; f = lambda Q: r * .34 * noise(Q + z, r * 1.2, 2, 7) + r * .10 * np.abs(noise(Q + z, r * .4, 2, 8)); M, o = b.M, b.at; b.frame(b.w(p)); b.turned([(0, r * flat * 1.2)] + [(np.sin(a) * r, r * flat * (.45 + .75 * np.cos(a))) for a in np.linspace(.06, 2.5, 7)], ('rock', dict(pal=pal, layers=layers)), 10, rough=closed(f, r), solid=solid); return b.frame(o, 0, M)
# ---------------------------------------------------------------- the old people's stone
OLDP = 'warm'
def pillar(b, x, z, top, r, y0, broken=0., pal=OLDP):
    """round, in drums, a moulding at its head. broken: how uneven its top is"""
    Y = [(1.06, 0), (1.10, -3), (1.10, -13), (1.0, -15), (.95, -26), (.90, -40)]; H = top - y0; prof = [(r * a, top + y) for a, y in Y] + [(r * .93, y0 + 34), (r * 1.10, y0 + 30), (r * 1.10, y0 + 16), (r * 1.24, y0 + 14), (r * 1.26, y0)]
    prof = prof[:6] + [(r * .915, top - 40 - (H - 74) * k) for k in (.33, .66)] * (H > 120) + prof[6:]; b.turned(prof, ('ashlar', dict(pal=pal, row=37., wide=1.35 * r, bevel=2.4, chips=1.6)), 14, (x, z), rough=lambda P: .8 * noise(P, 30, 2, 3)); b.disc((x, top, z), UP_, r * 1.06, ('slabstone', dict(pal=pal)), sides=14)
    if broken: [rock(b, (x + np.sin(a) * r * .6, top - 2, z + np.cos(a) * r * .6), r * s, .7, pal, .1) for a, s in ((.6, .5), (2.7, .4), (4.4, .55))]
    return b
def lying(name, c, d, l, r):
    """one that fell over"""
    b = gear(name, c - [0, r * .8, 0]); d = unit(d); b.tube([c - d * l * k for k in (.5, .44, .43, .1, -.2, -.5)], np.array([1.12, 1.12, .95, .93, .92, .90]) * r, ('ashlar', dict(pal=OLDP, row=30., wide=44., chips=2.)), 13, up=(0, 1, 0), caps=(1, 1), cap=('slabstone', dict(pal=OLDP))); return b
def cut(b, x0, y0, z0, x1, y1, z1, pal=OLDP, skin='ashlar', **k):
    """a dressed block, its edges a little worn"""
    c = ((x0 + x1) / 2, (z0 + z1) / 2); w, d = x1 - x0, z1 - z0; e = 3.; q = {**dict(row=26., wide=48.), **k} if skin == 'ashlar' else k
    for X, Z, W, a in ((c[0], z1, w, 0), (x1, c[1], d, 90), (c[0], z0, w, 180), (x0, c[1], d, 270)):
        R = yaw(a) @ vec(W, 0, 0); n = yaw(a) @ vec(0, 0, 1); o = vec(X, 0, Z); s = unit(R); P = lambda y, i: (o - R / 2 + s * i + UP_ * y - n * i, o + R / 2 - s * i + UP_ * y - n * i); A0, A1 = P(y1, e); B0, B1 = P(y1 - e, 0); C0, C1 = P(y0, 0); b.four(A0, A1, B1, B0, 'slabstone', pal=pal); b.four(B0, B1, C1, C0, skin, pal=pal, **q)
    b.flat((x0 + e, y1, z0 + e), (w - 2 * e, 0, 0), (0, 0, d - 2 * e), 'slabstone', pal=pal); return b
def turned_at(b, c, d): return b.frame(c, np.degrees(np.arctan2(d[0], d[2])))
def gateway(name, c, d, w, h, k=15., pal=OLDP, runes=True):
    """two posts and a lintel. w: half as wide as its opening"""
    b = gear(name, c); turned_at(b, c, d); [cut(b, s * (w + k * .4) - k, -34, -k, s * (w + k * .4) + k, h, k, pal, row=h / 3.6) for s in (-1, 1)]; W = w + 2.2 * k; b.beam((-W, h + k * .95 - 2, 0), (W, h + k * .95 - 2, 0), 2.3 * k, 1.9 * k, (0, 1, 0), 'slabstone', end='slabstone', pal=pal)
    if runes: b.flat((-w * .7, h + k * 1.6, 1.15 * k + .5), (1.4 * w, 0, 0), (0, -k * 1.3, 0), 'runes', pal=pal, dens=1.6)
    return b.frame()
PEARL_ = ('#4a3a40', '#8a7078', '#c0a4a4', '#e6d2ca', '#fdf4ea')
ROUND, ROUND_UP, SILL, DEEP = 84., 90., 16., 230.          # the round stone's radius, how high its middle is, its sill, how far one sees in behind it
TIES = [(np.array([-57. * s, 171, 25 + 4 * (s > 0)]), np.array([81. * s, 33, 25 + 4 * (s > 0)])) for s in (1, -1)]        # the two ropes across it, from the iron ring above to the one below
TIE_AT = .80                    # how far down each its knot is, where one cuts
def round_way(b, c, d, deep=DEEP, rings=True):
    """the ring of old blocks round the Whorl's lid and the lined passage behind it, the same at both its ends. c: the ground before it, d: out of it. Gives what one bumps into: [(points, corners, kind)]"""
    R, y0, n = ROUND, ROUND_UP, 15; turned_at(b, c, d)
    for i in range(n):
        a = (i + .5) * 2 * np.pi / n; q = lambda r, a: (np.sin(a) * r, y0 + np.cos(a) * r, 0)
        if np.cos(a) > -.93: h = np.pi / n * .94; b.beam(vec(*q(R + 15, a - h)), vec(*q(R + 15, a + h)), 42, 30, (np.sin(a), np.cos(a), 0), 'slabstone', end='slabstone', pal=OLDP)
    for s in (-1, 1): cut(b, min(s * 50, s * 118), -24, -26, max(s * 50, s * 118), 27, 23, OLDP, 'slabstone')
    z = np.linspace(-4, -deep, 11); dim = lambda p, i: tuple('#%02x%02x%02x' % tuple(int(int(c[j:j + 2], 16) * (1 - i / 9.) ** 1.5) for j in (1, 3, 5)) for c in p)          # darker and darker, course after course
    cut(b, -50, -24, -4, 50, SILL, 44, OLDP, 'ashlar', row=40., wide=58.); [cut(b, -50, -24, z[i + 1], 50, SILL, z[i], dim(STONE[OLDP], i), 'slabstone', wear=max(0., 1 - i / 4)) for i in range(10)]; cut(b, -58, -24, 40, 58, SILL / 2, 76, OLDP, 'ashlar', row=40., wide=58.)
    [b.tube([(0, y0, z[i]), (0, y0, z[i + 1])], R + 1.5 + 2.2 * (i % 2), 'slabstone', 28, up=(0, 1, 0), inward=True, pal=dim(PEARL_[:1] + PEARL_[:4], i), dens=.8, wear=max(0., 1 - i / 4)) for i in range(10)]; b.flat((-R - 6, y0 + R + 6, -deep + 2), (2 * R + 12, 0, 0), (0, -2 * R - 12, 0), 'black')
    if rings:
        for p, q in TIES:
            for o in (p, q): b.tube([o + [np.sin(a) * 8, -6 + np.cos(a) * 8, 0] for a in np.linspace(0, 6.2832, 15)], 1.7, 'iron', 7, up=(0, 0, 1)); b.tube([o + [-4, 1, -8], o + [-4, 2, 1], o + [4, 2, 1], o + [4, 1, -8]], 1.8, 'iron', 7, up=(0, 1, 0))
    M, at = b.M, b.at; b.frame(); S = []
    for x0, y1, z0, x1, y2, z1, k in ((-124, -24, -deep, -50, 206, 23, 'wall_nograb'), (50, -24, -deep, 124, 206, 23, 'wall_nograb'), (-124, 176, -deep, 124, 206, 23, 'wall_nograb'), (-52, -24, -deep, 52, SILL, 44, 'stone'), (-58, -24, 40, 58, SILL / 2, 76, 'stone'), (-90, -20, -deep - 20, 90, 200, -deep + 4, 'wall_nograb')):
        V = np.array([[x, y, z] for x in (x0, x1) for y in (y1, y2) for z in (z0, z1)], float); F = np.array([(0, 1, 3), (0, 3, 2), (4, 6, 7), (4, 7, 5), (0, 4, 5), (0, 5, 1), (2, 3, 7), (2, 7, 6), (0, 2, 6), (0, 6, 4), (1, 5, 7), (1, 7, 3)]); S.append((V @ M.T + at, F, k))
    return S
def whorl(c, d): """in the cave behind the falls"""; return round_way(gear('whorl_door', c), c, d)
def round_stone(b):
    """the lid by itself, about its middle, cut like that of a shell; it looks the way the frame does"""
    R = ROUND; b.disc((0, 0, 2), (0, 0, 1), R, 'slabstone', up=(0, 1, 0), sides=30, pal=PEARL_[:1] + PEARL_[:4], dens=1.4); b.disc((0, 0, -12), (0, 0, -1), R, 'slabstone', up=(0, 1, 0), sides=30, pal=PEARL_[:1] + PEARL_[:4]); b.tube([(0, 0, 2), (0, 0, -12)], R, 'slabstone', 30, up=(0, 1, 0), pal=PEARL_[:4]); a = np.linspace(0, 2 * np.pi * 3.4, 90); r = (R - 9) * np.exp(-.125 * a); m = lambda a: (R - 9) * np.exp(-.125 * a)
    b.tube(np.stack([np.sin(a) * r, np.cos(a) * r, 2 + r * .05], -1), np.maximum(r * .20 * np.sqrt(np.clip(a / .9, .01, 1)), 1.6), 'slabstone', 9, up=(0, 0, 1), pal=PEARL_, dens=1.3, along='u'); b.tube([(0, 0, 11), (0, 0, 0)], [2.5, 6], 'slabstone', 9, up=(0, 1, 0), caps=(1, 0), cap='slabstone', pal=PEARL_)
    for t in np.arange(.95, 2 * np.pi * 2.1, .40): z = 2 + m(t) * .05 + m(t) * .20; b.beam((np.sin(t) * m(t) * 1.17, np.cos(t) * m(t) * 1.17, z - m(t) * .09), (np.sin(t + .05) * m(t) * .84, np.cos(t + .05) * m(t) * .84, z - m(t) * .09), m(t) * .045, m(t) * .16, (0, 0, 1), 'slabstone', end='slabstone', pal=PEARL_, taper=.8)          # ribs over the coil
    return b
def ropes_and_gallows(name, foot, h, half=74., dirn=(0, 0, 1)):
    """two trunks and a beam between them, with wheels for the ropes"""
    b = gear(name, foot); f = vec(*foot)
    for s in (-1, 1): p = f + [s * half, 0, 0]; b.beam(p + [0, h + 6, 0], p - [0, 60, 0], 15, 15, (0, 0, 1), pal='oak', n=3); b.beam(p + [0, h * .30, -46], p + [0, h - 40, 0], 9, 9, (1, 0, 0), pal='dark') if 0 else b.beam(p + [0, -6, s * 0 + 54], p + [0, min(h - 26, 130), 4], 9, 9, (1, 0, 0), pal='dark'); b.beam(p + [0, h - 44, 0], p + [-s * 36, h - 8, 0], 8, 8, (0, 0, 1), pal='dark')
    b.beam(f + [-half - 20, h - 8, 0], f + [half + 20, h - 8, 0], 16, 16, (0, 1, 0), pal='oak', n=3)
    for k in (-40, 40): c = f + [k, h + 4, 0]; b.tube([c + [3.5, 0, 0], c + [-3.5, 0, 0]], 12, 'timber', 14, up=(0, 1, 0), caps=(1, 1), pal='dark', along='u'); b.tube([c + [6, 0, 0], c - [6, 0, 0]], 3, 'iron', 8, up=(0, 1, 0), caps=(1, 1), cap='iron')
    return b
# ---------------------------------------------------------------- under the falls: a wheel that hauls up a walkway on the wall
def fall_hoist(w, d, ground):
    """three frames in the pool that carry the axle of a water wheel and of a drum. The two themselves turn: movers.py"""
    b = gear('fall_hoist', (w[0], w[1] - 60, w[2])); X = (w[0] - 40, w[0] + 38, d[0] + 38); y = w[1]
    for i, x in enumerate(X):
        for s in (-1, 1):
            z = w[2] + s * 40; f = vec(x, min(ground(x, z), -10) - 20, z); b.beam(vec(x, y + 16, w[2] + s * 3), f, 13, 13, (1, 0, 0), pal='dark', n=3)
        b.beam(vec(x, 14, w[2] - 34), vec(x, 14, w[2] + 34), 9, 9, (1, 0, 0), pal='dark'); b.beam(vec(x, y - 12, w[2] - 13), vec(x, y - 12, w[2] + 13), 11, 12, (1, 0, 0), pal='oak'); b.tube([vec(x - 7.5, y, w[2]), vec(x + 7.5, y, w[2])], 14, 'iron', 12, up=(0, 1, 0), caps=(1, 1), cap='iron')
    for s in (-1, 1): b.beam(vec(X[1] - 6, 14, w[2] + s * 34), vec(X[2] + 6, 14, w[2] + s * 34), 9, 9, (0, 1, 0), pal='dark')
    b.beam(vec(X[1], 14, w[2] + 30), vec(X[2], y - 14, w[2] + 9), 7, 7, (0, 0, 1), pal='dark'); return b
def lift_crane(l, drum):
    """a mast on the ledge with an arm out over its edge. The rope comes up from the drum, runs along the arm, and down to the walkway: that last part moves (movers.py)"""
    b = gear('lift_crane', l['foot']); m, e, d, t = l['foot'], l['end'], l['d'], l['t']; T = m + [0, 158, 0]; u = unit(e - T); b.beam(T + [0, 16, 0], m - [0, 46, 0], 19, 19, (d[0], 0, d[2]), pal='dark', n=4)
    b.beam(T - u * 34, T + u * (np.linalg.norm(e - T) + 8), 14, 15, (0, 1, 0), pal='oak', n=4); b.beam(m + [0, 74, 0], T + u * 72 - [0, 6, 0], 10, 10, pal='dark'); b.beam(m + [0, 92, 0], T - u * 26 - [0, 6, 0], 8, 8, pal='dark')
    for a in range(3): q = a * 2 * np.pi / 3 + .5; f = vec(np.sin(q), 0, np.cos(q)); b.beam(m + f * 40 + [0, 1, 0], m + f * 4 + [0, 40, 0], 9, 9, pal='dark')
    w = side(u)
    for k in ('over', 'out'): c = l[k]; b.tube([c + w * 4, c - w * 4], 11, 'timber', 14, up=(0, 1, 0), caps=(1, 1), pal='dark', along='u'); b.tube([c + w * 10, c - w * 10], 2.4, 'iron', 8, up=(0, 1, 0), caps=(1, 1), cap='iron'); [b.beam(c + w * s * 8 + [0, 14, 0], c + w * s * 8 - [0, 5, 0], 2, 6, (u[0], 0, u[2]), skin='iron') for s in (-1, 1)]
    b.tube([l['over'] + [0, 11, 0] - u * 2, l['out'] + [0, 11, 0] + u * 2], 2.2, 'rope', 6, up=(0, 1, 0)); q = l['out'] + u * 11; f = vec(drum[0], drum[1] + 11, drum[2]); b.tube([q + (f - q) * k for k in np.linspace(0, 1, 9)], 2.2, 'rope', 6, up=(0, 0, 1)); return b
# ---------------------------------------------------------------- the stair round the old tree and what it goes up to
def stair(x, z, y0, deck, st0, step, n, broken):
    """a bracket fungus for each step. Gives [(inner, outer)]"""
    out = []
    for i in range(n):
        if i in broken: continue
        q = st0 + step * i; y = y0 + 12 + (deck - 18 - y0) * (i + 1) / n; d = vec(np.cos(q), 0, np.sin(q)); r0 = float(np.interp(y, [14, 60, 130, 230, 340, 470], [110, 88, 74, 66, 62, 58])) - 4; b = gear(f'step{i}', (x + d[0] * 120, y - 60, z + d[2] * 120)); out.append(bracket(b, (x + d[0] * r0, y, z + d[2] * r0), d, 74, 194 - r0, 12., r0 * .8, FUN2 if i % 5 == 2 else FUN, i + 1))
    return out
def nest(x, z, y, keep, a, r0, rm, r1):
    """the floor in the tree: boards towards the trunk, beams under them, and a rail of rope. It goes all the way round; keep: where it also reaches in to the trunk, and where the stair comes up instead"""
    from makers import CROWN
    b = gear('nest', (x, y - 120, z)); n = len(keep); P = lambda q, r, dy=0.: vec(x + r * np.cos(q), y + dy, z + r * np.sin(q)); pl = ('planks', dict(pal='old', wide=15.)); un = ('planks', dict(pal='dark', wide=15.)); E = dict(pal='old', along='u'); ends = []; m_ = lambda i: .5 * (a[i % n] + a[i % n + 1])
    for i, k in enumerate(keep):
        q0, q1 = a[i], a[i + 1]; R = r1 + b.r.uniform(-5, 5)
        for r, s in ([(r0, rm)] if k else []) + [(rm, R)]: b.four(P(q1, r), P(q0, r), P(q0, s), P(q1, s), pl); b.four(P(q0, r, -8), P(q1, r, -8), P(q1, s, -8), P(q0, s, -8), un)
        b.four(P(q1, R), P(q0, R), P(q0, R, -8), P(q1, R, -8), 'timber', **E)
        if not k: b.four(P(q0, rm), P(q1, rm), P(q1, rm, -8), P(q0, rm, -8), 'timber', **E)
        for j, e, w in ((i - 1, q0, 1), (i + 1, q1, -1)):       # where it stops for the stair
            if k and not keep[j % n]: A, B = (P(e, r0), P(e, rm)) if w > 0 else (P(e, rm), P(e, r0)); b.four(A, B, B - [0, 8, 0], A - [0, 8, 0], 'timber', **E); b.four(B, A, A - [0, 8, 0], B - [0, 8, 0], 'timber', **E); b.beam(P(e, r0 + 6, -12), P(e, r1 - 6, -12), 10, 9, pal='dark'); ends.append((e, w))
        if i % 2 == 0: b.beam(P(q0, r1 - 6, -14), P(q0, 60 if k and keep[i - 1] else rm - 8, -14), 12, 11, pal='dark', n=2)
    for r in (rm - 6, r1 - 26): b.tube([P(q, r, -20) for q in np.linspace(0, 2 * np.pi, 2 * n + 1)], 6, 'timber', 7, up=(0, 1, 0), pal='dark')
    # held from below where nobody walks underneath, and hung from the limbs where the stair does
    for i in range(0, n, 2):
        q = a[i]; g = np.degrees(q) % 360
        if 165 < g < 290: b.beam(P(q, r1 - 40, -20), P(q, 62, -196), 14, 14, pal='dark', n=3, bend=-9)
        else: c = min((vec(x, 24, z) + vec(*c) for c, r in CROWN[1:]), key=lambda c: abs((np.arctan2(c[2] - z, c[0] - x) - q + np.pi) % (2 * np.pi) - np.pi)); t = P(q, r1 - 9); b.tube([t + [0, 44, 0], t * .5 + c * .5 + [0, 40, 0], c - [0, 30, 0]], 2.6, 'rope', 6, up=(0, 0, 1)); b.lathe([(4.6, y + 45), (5.4, y + 41), (4.6, y + 37)], 'rope', 8, (t[0], t[2]))
    def rail(Q):
        for q in Q: b.beam(q + [0, 47, 0], q - [0, 12, 0], 8, 8, (q[0] - x, 0, q[2] - z), pal='oak')
        for h, r in ((39, 2.5), (21, 2.)): [rope(b, p + [0, h, 0], q + [0, h, 0], 3.5, r, 6) for p, q in zip(Q, Q[1:])]
        return np.array(Q)
    out = [P(q, r1 - 9) for q in a]; rail(out[:-1]); [rope(b, out[-2] + [0, h, 0], out[0] + [0, h, 0], 3.5, r, 6) for h, r in ((39, 2.5), (21, 2.))]; e0 = next(e for e, w in ends if w < 0); e1 = next(e for e, w in ends if w > 0); e1 += 2 * np.pi * (e1 < e0); s = (e1 - e0) / max(1, round((e1 - e0) / (a[1] - a[0]) / 1.5)); hole = rail([P(e0, 122), P(e0, rm + 5)] + [P(q, rm + 5) for q in np.arange(e0 + s, e1 + s / 2, s)])          # the last stands where the stair comes up
    p = P(m_(15), r1 - 9) * 0 + out[14]; b.beam(p + [0, 98, 0], p, 7, 7, (1, 0, 0), pal='oak'); lantern(b, p + [0, 96, 0] - vec(np.cos(a[14]), 0, np.sin(a[14])) * 10, 4, .9); return np.array(out), hole
# ---------------------------------------------------------------- the quarry's
def crane(c):
    """what lifted the blocks, and hasn't for a long time"""
    c = vec(*c); b = gear('crane', c); m = c + [0, 262, 0]; e = c + [-146, 286, -117]; d = unit(vec(-146, 0, -117)); t = side(d); b.beam(m, c - [0, 40, 0], 22, 22, (d[0], 0, d[2]), pal='dark', n=4, solid=None)
    [b.beam(c + [0, 118, 0] + t * s * 13 - d * 34, e + t * s * 10 + d * 6, 12, 14, (0, 1, 0), pal='oak', n=4) for s in (-1, 1)]; [b.beam(c + [0, 44, 0] + d * 8 + t * s * 11, c + [0, 208, 0] + d * 100 + t * s * 11, 10, 10, pal='dark') for s in (-1, 1)]; [b.beam(c + [0, 118 + 168 * k, 0] + d * (187 * k - 5) - t * 18, c + [0, 118 + 168 * k, 0] + d * (187 * k - 5) + t * 18, 6, 6, pal='dark') for k in (.3, .55, .8)]
    for q in np.arange(4) * np.pi / 2 + .5: f = vec(np.sin(q), 0, np.cos(q)); b.beam(c - f * 4 + [0, 5, 0], c + f * 92 + [0, 1, 0], 14, 13, pal='dark'); b.beam(c + f * 80 + [0, 6, 0], c + f * 6 + [0, 92, 0], 10, 10, pal='dark')
    w = e - [0, 2, 0]; b.tube([w + t * 5, w - t * 5], 13, 'timber', 14, up=(0, 1, 0), caps=(1, 1), pal='dark', along='u'); b.tube([w + t * 17, w - t * 17], 2.6, 'iron', 8, up=(0, 1, 0)); b.tube([w + [0, 12, 0], m - [0, 6, 0] - d * 10], 2.2, 'rope', 6, up=(0, 1, 0)); f = w + d * 12; b.tube([f, f - [0, 158, 0]], 2.2, 'rope', 6)
    # the drum the rope is on, with its spokes
    k = c - d * 26 + [0, 62, 0]; b.tube([k + t * 24, k - t * 24], 11, 'rope', 12, up=(0, 1, 0)); [b.tube([k + t * (s * 24 + 2), k + t * (s * 24 - 2)], 20, 'timber', 12, up=(0, 1, 0), caps=(1, 1), pal='dark', along='u') for s in (-1, 1)]; [b.beam(k + t * 32 + (d * np.cos(a) + UP_ * np.sin(a)) * 30, k + t * 32 - (d * np.cos(a) + UP_ * np.sin(a)) * 30, 4, 4, t, pal='oak') for a in (.3, 1.87)]; [b.beam(k + t * s * 30 + [0, 6, 0], c + t * s * 30 - d * 26 - [0, 8, 0], 9, 9, d, pal='dark') for s in (-1, 1)]
    g = f - [0, 204, 0]; turned_at(b, g, (1, 0, .4)); cut(b, -34, -22, -23, 34, 24, 23, OLDP, 'slabstone'); [b.tube([(x, 25, 0), (x, 24, 25), (x, -23, 25), (x, -24, 0), (x, -23, -25), (x, 24, -25), (x, 25, 0)], 2., 'rope', 6, up=(1, 0, 0)) for x in (-16, 16)]; [b.tube([(x, 25, 0), (0, 46, 0)], 2., 'rope', 6, up=(0, 0, 1)) for x in (-16, 16)]; b.frame(); return b
def stone_cart(c, d):
    """it was on its way out"""
    from objects.designs.yard import Yard, wheel
    b = Yard(1899, fine=1.3); GEAR['stone_cart'] = (b, vec(*c) - [0, 24, 0]); c = vec(*c) - [0, 24, 0]; turned_at(b, c, d); y = 24; O = dict(pal='old'); boards(b, [(-30, y + 5, -46), (-30, y + 5, 46)], [(30, y + 5, -46), (30, y + 5, 46)], 13., 5.); [b.beam((s * 24, y - 4, -50), (s * 20, y - 4, 60), 6, 8, pal='dark') for s in (-1, 1)]
    for s in (-1, 1): [b.beam((s * 31, y + h, -46), (s * 32, y + h, 46), 3, 9, (0, 1, 0), **O) for h in (12, 23)]; [b.beam((s * 34, y + 30, z), (s * 33, y - 4, z), 4, 5, (0, 0, 1), pal='dark') for z in (-42, 0, 42)]; wheel(b, (s * 40, 21, -4), 23, w=4.5, spokes=8, pal='old'); b.beam((s * 20, y - 4, 56), (s * 16, 4, 128), 5, 5, pal='dark')
    [b.beam((-30, y + h, -45), (30, y + h, -45), 3, 9, (0, 1, 0), **O) for h in (12, 23)]; b.beam((-22, 4, 120), (22, 4, 120), 5, 5, pal='dark'); b.tube([(-44, 21, -4), (44, 21, -4)], 3, 'timber', 8, up=(0, 1, 0), pal='dark')
    [rock(b, (x, y + 4 + h, z), r, .8, OLDP) for x, z, r, h in ((-13, -24, 17, 0), (13, -14, 16, 0), (-8, 12, 17, 0), (14, 28, 14, 0), (1, -4, 16, 17))]; return b.frame()
def block(name, c, a, s): b = gear(name, c); b.frame(c, np.degrees(a)); cut(b, -46 * s, -20, -30 * s, 46 * s, 52 * s, 30 * s, OLDP, 'slabstone'); return b.frame()
# ---------------------------------------------------------------- by the water
def flagstone(b, p, r, turn=0.): M, o = b.M, b.at; b.frame(p, turn); b.turned([(1, 7), (r * .86, 6.6), (r, 3), (r * .96, -14)], ('slabstone', dict(pal='grey')), 9, wob=lambda a, v: 1 + .09 * np.sin(2 * a + r) + .05 * np.sin(3 * a)); return b.frame(o, 0, M)
def jetty(a, d, L, w=62.):
    """a, on the bank, to L along d"""
    b = gear('jetty', a - [0, 30, 0]); t = side(d); boards(b, [a - t * w / 2, a - t * w / 2 + d * L], [a + t * w / 2, a + t * w / 2 + d * L], 15., 6.); [b.beam(a + t * e - [0, 11, 0], a + t * e + d * L - [0, 11, 0], 9, 9, pal='dark', n=3) for e in (-w * .36, w * .36)]
    for k in (.28, .62, .98):
        for s in (-1, 1): post(b, a + d * L * k + t * s * (w / 2 + 5) - [0, 90, 0], 90 + (24 if k < .9 else 44), 6.5, 'grey', 2 if k > .9 else 0)
    for k in (.28, .62, .98): b.beam(a + d * L * k - t * (w / 2 + 8) - [0, 18, 0], a + d * L * k + t * (w / 2 + 8) - [0, 18, 0], 7, 8, pal='dark')
    return b
def fence(name, P, h=38.):
    """posts and rails over uneven ground. P: points on it"""
    b = gear(name, P[0]); P = [vec(*p) for p in P]
    for p in P: j = b.r.uniform(-2, 2, 2); b.beam(p + [j[0], h + b.r.uniform(-3, 5), j[1]], p - [0, 12, 0], 6.5, 6.5, (0, 0, 1), pal='old')
    for p, q in zip(P, P[1:]): d = unit(q - p); [b.beam(p - d * 5 + [0, y + b.r.uniform(-2, 2), 0], q + d * 5 + [0, y + b.r.uniform(-2, 2), 0], 3.4, 6, (0, 1, 0), pal='old', n=2, bend=b.r.uniform(-1, 2)) for y in (h * .42, h * .82)]
    return b
