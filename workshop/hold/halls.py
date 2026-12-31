"""The column's inside, painted: here its walls, floors, stairs, pillars and doors; what fills each hall is in a file of its own (hall_foot, hall_ale, hall_forge, hall_shops,
hall_arms). column.py says where everything is and stays what Link walks on, but for the furniture. Each hall is painted by itself and kept as long as its own file
and what all of them share don't change. DRAFT=1 paints a quarter as fine."""
import hashlib, os, pickle, subprocess, sys, time
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path[:0] = [p for p in (HERE, os.path.join(SHOP, 'craft'), SHOP) if p not in sys.path]; os.environ.setdefault('WORKSHOP_WORLD', 'hold'); os.environ.setdefault('WORKSHOP_PLACE', 'column')
import city, front
from city import ringframe
from concepts import heights
from concepts.heights import Site, Build, Chart, vec, yaw, noise, sm, tusk, block
from buildings import form, skins
import land, paints, dwell, within          # (within sets a fineness of its own: ours comes after)
import column as C
import winding as W
from dwell import chain, lantern, COAL, BURNT, ASH, SLAG, CAP, CAP2, PLATE, OLD, IRON, K, PITCH, T, cloth, brazier, fires, glow_, prop, heap, spikes
DRAFT = bool(os.environ.get('DRAFT')); form.DENS = .66 * (.5 if DRAFT else 1.)
at = W.at; HALLS = ('foot', 'ale', 'forge', 'shops', 'arms'); FIRE = (1., .46, .15); CHEST = (352., 332.)          # where the box on the top floor stands: r, bearing
WALLS = (BURNT, COAL, BURNT, SLAG, COAL); FLOORS = [('slabfloor', dict(pal=p)) for p in ('burnt', 'slag', 'burnt', 'slag', 'slag')]; OVER = [('crag', dict(pal='dark')), ('planks', dict(pal='pitch', wide=26., along='u')), ('crag', dict(pal='dark')), ('planks', dict(pal='pitch', wide=26., along='u')), ('crag', dict(pal='dark'))]
PIERS = [22.5 + 45 * k for k in range(8)]          # the bearings of the pillars, of the beams over them and of what carries those at the wall
BUSY = ([(4, 26), (54, 76), (99, 121), (144, 166), (188, 222)], [(16, 86), (94, 110), (270, 288)], [(16, 47), (99, 119), (253, 271), (290, 308), (316, 334)], [(264, 65)], [(-10, 70), (94, 146), (252, 268), (291, 344)])          # where something stands at the wall: no pier there
# ---------------------------------------------------------------- round pieces, all cut at the same bearings, so that nothing shows between them
def runs(a0, a1, more=(), n=4):
    g = [x for x in np.arange(np.ceil(a0 / 7.5) * 7.5, a1, 7.5) if min(abs(x - c) for c in (a0, a1, *more)) > 1.]; p = np.array(sorted([a0, a1, *g, *[m for m in more if a0 < m < a1]])); return [p[i:i + n + 1] for i in range(0, len(p) - 1, n)]
def flat(b, r0, r1, a0, a1, y, skin, under=False, more=(), **k):
    """a piece of a ring. y: a height, or one for each bearing; under: seen from below"""
    Y = y if callable(y) else lambda a: 0 * a + y
    for p in runs(a0, a1, more): b.add(Chart(lambda u, v, c=p[0], d=p[-1]: (lambda a: at((r0 + (r1 - r0) * v) if under else (r1 + (r0 - r1) * v), a, Y(a)))(c + (d - c) * u), (max(r0, r1) * np.radians(p[-1] - p[0]), r1 - r0), skin, (p - p[0]) / (p[-1] - p[0]), (0, .5, 1) if r1 - r0 > 150 else (0, 1), **k))
def curb(b, r, a0, a1, top, foot, skin, inward=True, more=(), vs=(0, 1), **k):
    """something upright. inward: it looks at the middle"""
    if (callable(top) or callable(foot)) and skin in (COAL, CAP): skin = ('courses', dict(pal=skin[1]['pal'], r=r))          # level, however it's cut
    f = lambda q: q if callable(q) else lambda a: 0 * a + q; Tp, Ft = f(top), f(foot)
    for p in runs(a0, a1, more):
        us = (p - p[0]) / (p[-1] - p[0]); h = float(np.max(Tp(p) - Ft(p)))
        if h > .5: b.add(Chart(lambda u, v, c=p[0], d=p[-1]: (lambda a: at(r, a, Tp(a) + (Ft(a) - Tp(a)) * v))(c + (d - c) * u if inward else d - (d - c) * u), (r * np.radians(p[-1] - p[0]), h), skin, us if inward else 1 - us[::-1], vs, **k))
def across(b, r0, r1, a, y0, y1, skin, ahead=True, **k):
    """upright from r0 to r1 at one bearing. ahead: it looks the way the bearings go"""
    p, q = (r0, r1) if ahead else (r1, r0); b.four(at(p, a, y1), at(q, a, y1), at(q, a, y0), at(p, a, y0), skin, **k)
@paints.skin(2)
def courses(q, r=400., pal='coal', **_):
    """dressed blocks beside something that climbs: the courses lie level and end where it ends"""
    p = skins.Q(); p.__dict__.update(q.__dict__); a = np.unwrap(np.arctan2(q.P[..., 0], -q.P[..., 2]), axis=1); p.U = a * r + 9000.; p.V = 9000. - q.P[..., 1]; p.W = p.H = 18000.; return skins.SKIN['sootwall'](p, pal=pal)
@paints.skin(2)
def stairway(q, h=17., t=30., **_):
    """dressed steps, their edges worn bright by heavy feet, dirt in the corners"""
    c, a = skins.SKIN['slabstone'](q, pal='slag'); s = (q.V - h / 2) % (h + t); x = np.abs(q.U / q.W - .5) * 2; k = np.floor((q.V - h / 2) / (h + t)); n = q.n(26, 3, 1501); c = c * (.86 + .30 * skins.hsh(k, 5.))[..., None] * (1.12 - .25 * x ** 2)[..., None]; e = np.abs(s - t); w = np.minimum(s, h + t - s)
    return c * (1 + .75 * sm(5, 0, e + 2 * n) - .55 * sm(5, 0, w))[..., None], a - 2 * sm(4, 0, w) + 1. * sm(4, 0, e)
def tight(a, spans): return any(p <= x <= q for p, q in spans for x in (a, a + 360, a - 360))
def stairs(b, i):
    b0, b1, r0, r1 = C.stair(i); y, up, R, n = C.level(i), C.rise(i), C.inner(i), C.STEPS; f = C.slope(i); bs = C.full(i); lid = C.level(i + 1) - C.SLAB; low = lambda g, m: lambda a: np.minimum(g(a), m); S = COAL
    h, t = up / n, np.radians(b1 - b0) * (r0 + r1) / 2 / n; pts = [(n, n)] + [p for j in range(n, 0, -1) for p in ((j, j - .5), (j - 1, j - .5))] + [(0, 0)]; q = np.array(pts, float); d = np.concatenate([[0], np.cumsum(np.abs(np.diff(q[:, 0])) * t + np.abs(np.diff(q[:, 1])) * h)]); L = d[-1]
    for lo, hi in ((0, n + 1), (n + 1, len(pts) - 1)): e = d[lo:hi + 1]; b.add(Chart(lambda u, v, e=e: (lambda s: at(r1 + 1 + (r0 - r1 - 1) * u, b0 + (b1 - b0) * np.interp(s, d, q[:, 0]) / n, y + up * np.interp(s, d, q[:, 1]) / n))(e[0] + (e[-1] - e[0]) * v), (W.STAIR, e[-1] - e[0]), ('stairway', dict(h=h, t=t)), (0, .5, 1), (e - e[0]) / (e[-1] - e[0]), wear=.3, dens=1.15))
    # on the drop's side a curb with a chain, by the wall a parapet as deep as the way to the wall
    k = dict(dens=.9); c = low(lambda a: f(a) + 14, lid); more = (bs,); curb(b, r0 - 2, b0, bs, c, y, S, **k); curb(b, r0 - 2, bs, b1, c, lambda a: f(a) - C.SLAB, S, **k); curb(b, r0 + 10, b0, b1, c, lambda a: np.minimum(f(a) - 12, lid - 1), CAP, False, more, **k); flat(b, r0 - 2, r0 + 10, b0, b1, c, CAP, more=more, wear=.3, **k); across(b, r0 - 2, r0 + 10, b0, y, y + 14, CAP, False)
    e = [b0 + 1 + j * 11.5 for j in range(40) if f(b0 + 1 + j * 11.5) + 74 < lid]; P = [at(r0 + 4, a, float(f(a))) for a in e]; [b.beam(p + [0, 62, 0], p + [0, 4, 0], 9, skin=OLD, **K) for p in P]; [chain(b, p + [0, 54, 0], z + [0, 54, 0], 9, 9) for p, z in zip(P, P[1:])]; [b.turned([(.1, p[1] + 72), (6, p[1] + 66), (7, p[1] + 60)], IRON, 6, (p[0], p[2]), dens=1.) for p in P]
    o = lambda a: f(a) + C.KERB; curb(b, r1, b0, b1, o, lambda a: f(a) - 12, S, more=more, **k); flat(b, r1, R + 2, b0, b1, o, CAP, more=more, wear=.4, **k); across(b, r1, R + 2, b0, y, y + C.KERB, S, False, **k)
    # what carries it: the lower part stands, the rest is borne by the wall
    u = lambda a: f(a) - C.SLAB; flat(b, r0 - 2, R + 2, bs, b1, u, S, True, dens=.7); across(b, r0 - 2, R + 2, bs, y, float(u(bs)), S, True, dens=.9)
    for a in np.arange(bs + 16, b1 - 14, 19.):
        if any(abs(a - g) < 16 for j, g in W.gates().values() if j == i): continue
        v = float(u(a)); w = (R - r0); ringframe(b, R, a, 0); b.beam((0, v - 10, -4), (0, v - 10, w * .92), 24, 26, (0, 1, 0), CAP, end=CAP, **K); b.beam((0, v - 104, 0), (0, v - 18, w * .60), 18, 22, (0, 1, 0), CAP2, end=CAP2, **K); b.frame()
    p = at(r1 + 29, b0 + np.degrees(25 / r1), 0); b.frame((p[0], y, p[2]), -b0); b.beam((0, C.KERB + 30, 0), (0, C.KERB - 6, 0), 50, 50, (0, 0, 1), CAP, end=CAP, **K); [tusk(b, (e_ * 14, C.KERB + 28, 0), 50, 8, e_ * .35, .1) for e_ in (-1, 1)]; b.frame()
    g = float(bs + 5); ringframe(b, r0 + 30, bs, y); b.frame()          # (what stands in its end is the halls' own)
def opening(b, i):
    """the hole the stairs from below come up through, and the rail round it"""
    b0, b1, r0 = C.hole(i); y, R = C.level(i), C.inner(i); S = CAP; k = dict(dens=.9); curb(b, r0, b0, b1, y, y - C.SLAB, COAL, False, **k); curb(b, R, b0, b1, y, y - C.SLAB - 2, COAL, **k); flat(b, R - 4, C.inner(i - 1) + 4, b0, b1, y - C.SLAB, COAL, True, dens=.6); across(b, r0, R, b0, y - C.SLAB, y, COAL, True, **k)
    curb(b, r0 - 10, b0 - 1, b1 - .8, y + 14, y, S, **k); curb(b, r0 + 2, b0 - 1, b1 - .8, y + 14, y - 2, S, False, **k); flat(b, r0 - 10, r0 + 2, b0 - 1, b1 - .8, y + 14, S, wear=.3, **k); across(b, r0 - 10, r0 + 2, b1 - .8, y, y + 14, S, True); across(b, r0 - 10, r0 + 2, b0 - 1, y, y + 14, S, False)
    b.frame(at(r0, b0 - .5, y), 90 - b0); L = R - r0; b.beam((0, 7, 0), (L, 7, 0), 12, 14, (0, 1, 0), S, end=S, **K); b.frame()
    E = [at(r0 - 4, a, y) for a in np.linspace(b0 - .5, b1 - 1.6, 6)]; X = [at(r0 + (R - r0) * w, b0 - .5, y) for w in (.55, .98)]; [b.beam(p + [0, 62, 0], p, 9, skin=OLD, **K) for p in E + X]; [b.turned([(.1, y + 72), (6, y + 66), (7, y + 60)], IRON, 6, (p[0], p[2]), dens=1.) for p in E + X]
    for h in (28, 54): [chain(b, p + [0, h, 0], q + [0, h, 0], 9, 7) for p, q in [*zip(E, E[1:]), (E[0], X[0]), (X[0], X[1])]]
def shell(b, i):
    """walls, floor and roof, and what holds them"""
    y, R, H = C.level(i), C.inner(i), C.HIGH[i]; top = y + H; Hl = C.hole(i) if i else None; St = C.stair(i) if i < 4 else None; Hu = C.hole(i + 1) if i < 4 else None; more = Hl[:2] if i else ()
    gone = ([(St[0] - 5, St[1] + 2)] if St else []) + ([(Hl[0] - 5, Hl[1] + 12)] if Hl else []); gates = [a for k, a in W.gates().values() if k == i]; near = [(a - np.degrees(104 / R), a + np.degrees(104 / R)) for a in gates]
    curb(b, R, 0, 360, top + 30 * (i == 4), y, WALLS[i], more=more, vs=(0, .5, 1), dens=.85)
    if i: a0, a1, r0 = Hl; flat(b, C.RIM - 4, r0, a1 - 360, a1, y, FLOORS[i], more=(a0,), wear=.5); flat(b, r0, R + 4, a1 - 360, a0, y, FLOORS[i], wear=.5); opening(b, i)
    else: flat(b, 200., R + 4, 0, 360, y, ('cinders', dict(rail=400.)), wear=.4)
    if i < 4:          # the floor above, from below, all but the hole in it
        a0, a1, r0 = Hu; flat(b, C.HOLE, r0, a1 - 360, a1, top, OVER[i], True, more=(a0,), wear=.2, dens=.75); flat(b, r0, R + 4, a1 - 360, a0, top, OVER[i], True, wear=.2, dens=.75); stairs(b, i)
    else: b.add(Chart(lambda u, v: at(150 + (R + 4 - 150) * v, 360 * u, top + 30 - 34 * v), (R * 6.28, R - 150), OVER[i], np.linspace(0, 1, 49), (0, 1), dens=.6, wear=.2))
    # a course at the foot of the wall and one under the roof
    for a0, a1 in spans(gone + [(a - np.degrees(74 / R), a + np.degrees(74 / R)) for a in gates]): curb(b, R - 14, a0, a1, y + 30, y, CAP, dens=.9, more=more); flat(b, R - 14, R + 2, a0, a1, y + 30, CAP, dens=.9, more=more); across(b, R - 14, R, a0, y, y + 30, CAP, False); across(b, R - 14, R, a1, y, y + 30, CAP, True)
    for a0, a1 in spans([(Hu[0] - 1, Hu[1] + 1)] if Hu else []): z = top + 4 * (i == 4); curb(b, R - 20, a0, a1, z, z - 34, CAP2, dens=.8); flat(b, R - 20, R + 2, a0, a1, z - 34, CAP2, True, dens=.8); across(b, R - 20, R, a0, z - 34, z, CAP2, False); across(b, R - 20, R, a1, z - 34, z, CAP2, True)
    if i:          # the parapet, its spikes, and the pillars that stand on it
        curb(b, C.RIM, 0, 360, y + C.KERB - 10, y, COAL, False, dens=.9); curb(b, C.HOLE, 0, 360, y + C.KERB, y - C.SLAB, COAL, dens=.8); flat(b, C.HOLE, C.RIM + 6, 0, 360, y + C.KERB, CAP, dens=.9, wear=.3); curb(b, C.RIM + 6, 0, 360, y + C.KERB, y + C.KERB - 12, CAP, False, dens=.9); flat(b, C.RIM - 2, C.RIM + 6, 0, 360, y + C.KERB - 12, CAP, True, dens=.9)
        [spikes(b, [at(C.RIM - 10, a + d, y + C.KERB - 1) for d in (-7.5, 0, 7.5)], 22, 5) for a in np.arange(0, 360, 45)]
    for a in PIERS:
        r = C.RIM - 11 if i else 218.; ringframe(b, r, a, y, True); hi = H + (26 if i == 4 else 0); w = (40, 44, 42, 34, 34)[i]
        b.beam((0, hi, 0), (0, 0, 0), w, w, (0, 0, 1), (SLAG, COAL, BURNT, COAL, SLAG)[i], dens=.9, solid=None, n=2); b.beam((0, C.KERB + 10 if i else 30, 0), (0, 0, 0), w + 14, w + 14, (0, 0, 1), CAP, end=CAP, **K); b.beam((0, hi, 0), (0, hi - 40, 0), w + 26, w + 26, (0, 0, 1), CAP2, end=CAP2, **K); b.beam((0, hi - 40, 0), (0, hi - 62, 0), w + 12, w + 12, (0, 0, 1), CAP, end=CAP, **K)
        for h in (170, 290): b.beam((0, h + 9, 0), (0, h - 9, 0), w + 7, w + 7, (0, 0, 1), OLD, end=OLD, **K)
        b.box(-w / 2 - 7, 0, -w / 2 - 7, w / 2 + 7, hi, w / 2 + 7); b.frame()
        # the beam over it, to the wall or to the edge of the hole
        cut = Hu and Hu[0] - 4 < a < Hu[1] + 4; r_ = (Hu[2] - 6) if cut else R; ringframe(b, r_, a, top); b.beam((0, -17, -4), (0, -17, r_ - r), 32, 34, (0, 1, 0), (CAP2 if i in (0, 2, 4) else PITCH['skin']), end=CAP2, **{**K, **({} if i in (0, 2, 4) else dict(pal='pitch'))})
        if not cut and not tight(a, gone): b.beam((0, -110, 2), (0, -30, 78), 24, 24, (0, 1, 0), CAP, end=CAP, **K)
        b.frame()
        if not tight(a, gone + near + [(p, q if q > p else q + 360) for p, q in BUSY[i]]): ringframe(b, R, a, y); b.beam((0, H - 30, 6), (0, 0, 6), 46, 40, (0, 0, 1), CAP2, end=CAP2, dens=.8, n=2); b.beam((0, 40, 8), (0, 0, 8), 60, 48, (0, 0, 1), CAP, end=CAP, **K); b.box(-30, 0, -10, 30, H, 32); b.frame()
    if i: b.lamp((0, y + 170, 0), FIRE, 300, 2.3, False); [b.lamp(at(255, a, y + 300), FIRE, 210, .8, False) for a in range(0, 360, 90)]
    for n, (k, a) in W.gates().items():
        if k == i: ringframe(b, R, a, y); b.beam((0, 176, -2), (0, 0, -2), 150, 16, (0, 0, 1), CAP, end=CAP, **K); dwell.entrance(b, 0, 0, 8, 84, 126, 'winding.column_' + n); b.beam((-86, 156, 12), (86, 156, 12), 40, 34, (0, 1, 0), CAP2, end=CAP, **K); [tusk(b, (e * 66, 172, 16), 62, 11, e * .5, .2) for e in (-1, 1)]; b.frame()
def spans(gone):
    """what's left of the round between these"""
    G = sorted((p % 360, p % 360 + q - p) for p, q in gone); out = []
    if not G: return [(0., 360.)]
    e = G[0][1]
    for p, q in G[1:] + [(G[0][0] + 360, 0)]:
        if p - e > 3: out.append((e, p))
        e = max(e, q)
    return out
@paints.skin(1)
def cinders(q, rail=400., **_):
    """the foot's floor: slabs under a hundred years of cinders, and sleepers where the carts run"""
    c, h = skins.SKIN['slabfloor'](q, pal='burnt'); P = q.P; r = np.hypot(P[..., 0], P[..., 2]); a = np.degrees(np.arctan2(P[..., 0], -P[..., 2])) % 360; n, f, g = q.n(150, 3, 1511), q.n(30, 3, 1512), q.n(6, 3, 1513); d = land.lay('gravel', P[..., 0] * .42, P[..., 2] * .42, n); m = np.maximum(sm(.0, .5, n + .5 * f), sm(70, 40, np.abs(r - rail)) * ((a < 248) | (a > 336))); c, h = land.over((c, h), (d[0] * np.array([.40, .34, .32]), d[1]), m)
    t = np.radians(a) * rail; y = t / 46; j = np.floor(y); x = np.abs(y - j - .5) * 46; z = np.abs(r - rail); s = (x < 9 + 1.5 * skins.hsh(j, 2.)) & (z < 40 + 5 * skins.hsh(j, 4.)) & ((a < 246) | (a > 338)); w, wh = skins.grain(q, x, z + 90 * j, j, skins.WOOD['pitch'], .50); c = np.where(s[..., None], w * 1.2, c); h = np.where(s, 2 + wh, h)
    sp = (land.cells(P * np.array([1., 0, 1.]), (17, 1e6, 17), 1515)[1] > .955) & (sm(420, 240, r) + .5 * n > .35); return c, h, dict(glow=(sp * (.5 + .5 * g))[..., None].clip(0, 1) * np.array([.88, .31, .05]) * .8)
# ---------------------------------------------------------------- what more than one hall has
def rnd(b, r, h, y0=0., z=0., x=0., skin=CAP, sides=10, solid=True, lip=6.):
    """a round block"""
    b.turned([(.1, y0 + h), (r - lip * .5, y0 + h), (r, y0 + h - lip), (r * .92, y0)], skin, sides, (x, z), **K); solid and b.box(x - r * .8, y0, z - r * .8, x + r * .8, y0 + h, z + r * .8, 'stone')
def basket(b, i, y, r=92.):
    """an iron basket as wide as a cart, full of fire, hung in the shaft"""
    top = C.level(i) + C.HIGH[i]; b.turned([(r + 6, y + 34), (r + 6, y + 22), (r, y + 20), (r * .92, y - 14), (r * .60, y - 44), (r * .2, y - 58), (.1, y - 60)], ('plate', dict(wide=40., high=34., hot_=.35)), 16, dens=.9); b.turned([(r - 4, y + 22), (r + 6, y + 34)], OLD, 16, two=True, dens=.8); b.disc((0, y + 24, 0), (0, 1, 0), r - 2, 'melt', sides=16, wear=0); [fires(b, r * .42 * np.sin(t), y + 22, r * .42 * np.cos(t), k) for t, k in ((0., 2.1), (2.1, 1.7), (4.2, 1.9))]; [b.beam((r * .97 * np.sin(t), y + 78, r * .97 * np.cos(t)), (r * .97 * np.sin(t), y + 10, r * .97 * np.cos(t)), 8, skin=OLD, **K) for t in np.arange(16) * np.pi / 8]; b.turned([(r + 5, y + 84), (r + 5, y + 74), (r - 5, y + 74), (r - 5, y + 84), (r + 5, y + 84)], OLD, 16, dens=.8)
    for a in range(0, 360, 90): p = at(r, a + 22.5, y + 80); chain(b, p, at(C.HOLE + 6, a + 22.5, top - 40), 15)
def tablet(b, w=54., h=40.):
    """a table of theirs: a slab on a drum. Stools: stumps"""
    b.turned([(.1, h), (w - 3, h), (w, h - 4), (w - 3, h - 11), (w * .5, h - 12)], CAP, 8, **K); b.lathe([(24, h - 9), (30, 0)], COAL, 8, **K); b.box(-w * .84, 0, -w * .84, w * .84, h, w * .84, 'stone')
def wheel(b, x, y, z, roof, r=62.):
    """a cart's wheel, hung flat, with coals round it"""
    b.turned([(r, y + 5), (r + 6, y), (r, y - 6), (r - 7, y), (r, y + 5)], OLD, 14, (x, z), dens=.9); [b.beam((x - np.cos(t) * r, y, z - np.sin(t) * r), (x + np.cos(t) * r, y, z + np.sin(t) * r), 7, **PITCH) for t in np.arange(3) * np.pi / 3]; b.turned([(4, y + 12), (11, y + 8), (11, y - 8), (3, y - 14)], IRON, 8, (x, z), dens=.9)
    for t in np.arange(6) * np.pi / 3 + .5: p = x + np.sin(t) * r, z + np.cos(t) * r; b.turned([(9, y + 18), (10, y + 15), (5, y + 4)], IRON, 7, p, dens=1.); b.disc((p[0], y + 15, p[1]), (0, 1, 0), 8.5, 'ember', sides=7, wear=0); fires(b, p[0], y + 14, p[1], .32)
    [chain(b, (x + np.sin(t) * r, y + 4, z + np.cos(t) * r), (x, y + min(roof - y, 120), z), 8) for t in np.arange(3) * 2 * np.pi / 3]; roof - y > 122 and chain(b, (x, y + 116, z), (x, roof, z), 11); return b.lamp((x, y + 24, z), FIRE, 240, 2.1, False)
def torch(b, y=140., reach=150., power=1.4): b.beam((0, y - 6, -6), (0, y - 2, 26), 8, 10, (0, 1, 0), OLD, end=OLD, **K); return lantern(b, (0, y, 24), 5, 1.9, reach, power)
# ---------------------------------------------------------------- painting
class Halls(front.Front):
    ME, NAME = 'halls.py', 'column'
    def __init__(s): Site.__init__(s, s.NAME, sun=None, inside=True, amb=(.215, .180, .165), weather=dict(grime=.65, green=0, moss=0, damp=.3)); s.h = lambda x, z: 0 * np.asarray(x, float); s.extra, s.who, s.n_, s.dim, s.ways = [], [], 0, 1., []; s.stacks, s.goes, s.burns, s.stand, s.of = [], [], [], [], []
    def fill(s, b, i, name): n = len(s.charts); city.Hold.set(s, b, f'h{i}_{name}'); s.of += [i] * (len(s.charts) - n)
    def key(s, i): return hashlib.sha1(b''.join(open(os.path.join(HERE, f), 'rb').read() for f in ('halls.py', 'paints.py', 'dwell.py', 'demon.py', f'hall_{HALLS[i]}.py')) + repr((form.DENS, [getattr(C, n) for n in ('HOLE', 'RIM', 'WALL', 'SLAB', 'KERB', 'FOOT', 'STEPS', 'FULL', 'HIGH', 'STAIRS')])).encode()).hexdigest()[:12]
    def light_(s, me=None): return land.Light(np.concatenate([V[F] for o, (c, *_, n), (V, F, _u) in zip(s.of, s.charts, s.meshes) if (me is None or abs(o - me) < 2) and len(F) and c.draw and not (c.two or c.k.get('clear') or n.startswith('model:'))]))
    def paint(s):
        t = time.time(); s.shapes(); d = os.path.join(heights.ROOT, 'out', 'workshop', 'hold'); os.makedirs(d, exist_ok=True); F = [os.path.join(d, f'{s.NAME}_{i}_{s.key(i)}.pkl') for i in range(5)]
        for f in os.listdir(d):
            f = os.path.join(d, f)
            if os.path.basename(f).startswith(s.NAME + '_') and f.endswith('.pkl') and f not in F and time.time() - os.path.getmtime(f) > 7200: os.remove(f)
        J = [subprocess.Popen([sys.executable, os.path.join(HERE, s.ME), str(i), f], env={**os.environ, 'NUMBA_NUM_THREADS': '3'}) for i, f in enumerate(F) if not os.path.exists(f)]
        if any([j.wait() for j in J]): sys.exit('a part went wrong')
        s.pics = {}
        for i, f in enumerate(F): m = [j for j, o in enumerate(s.of) if o == i]; p = pickle.load(open(f, 'rb')); s.pics.update({m[j]: v for j, v in p.items()})
        print(f'  {len(s.pics)} charts, {sum(p[0].shape[0] * p[0].shape[1] for p in s.pics.values())} texels, {sum(len(j[1]) for j in s.meshes)} triangles, {time.time() - t:.0f} s', flush=True)
    def over(s, todo, G, step):
        """as the houses' own, but no lamp is asked for what looks away from it"""
        A, B, sa, sb = [], [], [], []
        for i in todo:
            _P, N, w, h, P = G[i]; off = 1.5 if w > 8 else .6; a = slice(min(step // 2, h // 2), None, step), slice(min(step // 2, w // 2), None, step); A.append(((P + N * off)[a].reshape(-1, 3), N[a].reshape(-1, 3))); sa.append(P[a].shape[:2]); B.append(((P + N * off).reshape(-1, 3), N.reshape(-1, 3))); sb.append((h, w))
        cat = lambda L, k: np.concatenate([x[k] for x in L]); pa, na, pb, nb = cat(A, 0), cat(A, 1), cat(B, 0).astype(np.float32), cat(B, 1).astype(np.float32); ca, cb = np.cumsum([len(x[0]) for x in A])[:-1], np.cumsum([len(x[0]) for x in B])[:-1]; _sky, near = s.rays.sky(pa, na, 24 if DRAFT else 40); L = np.zeros((len(pb), 3)); r = np.random.default_rng(4); n = 1 if DRAFT else 3
        for p, col, R, _t in s.lamps:
            d = p.astype(np.float32) - pb; l2 = (d * d).sum(1); m = np.nonzero(l2 < (R * 3.) ** 2)[0]; m = m[(d[m] * nb[m]).sum(1) > -.17 * np.sqrt(l2[m])]
            for k in range(n if len(m) else 0): q = d[m] + r.normal(0, 3.5, 3) * (n > 1); ll = np.linalg.norm(q, axis=1); q = q / ll[:, None]; e = np.maximum(ll - 7, 1); see = s.rays.solid.far(pb[m], q, e) >= e - .01; nd = np.clip((q * nb[m]).sum(-1) * .85 + .15, 0, 1); L[m] += (nd * see / (1 + (ll / R) ** 2) * np.clip(1 - (ll / (R * 3.)) ** 2, 0, 1) / n)[:, None] * col
        f = lambda x, c, sh: [y.reshape(z + x.shape[1:]) for y, z in zip(np.split(x, c), sh)]; nr, ll = f(near, ca, sa), f(L, cb, sb); return None, {i: land.up(a, G[i][0].shape[:2]) for i, a in zip(todo, nr)}, {i: (np.zeros(a.shape[:2]), a) for i, a in zip(todo, ll)}
    def part(s, me, file):
        t = time.time(); s.shapes(); s.rays = s.light_(me); size = lambda c: [int(np.clip(np.ceil(x * form.DENS * c.dens), 3, 2040)) for x in c.size]; all_ = [i for i, o in enumerate(s.of) if o == me]; mine = [i for i in all_ if s.charts[i][0].draw and len(s.meshes[i][1])]; G_ = {}; y = C.level(me)
        s.lamps = [l for l in s.lamps if y - 45 < l[0][1] < y + C.HIGH[me] + 30]          # the floors keep the other halls' out
        for i in mine:
            c = s.charts[i][0]; w, h = size(c); u, v = np.meshgrid((np.arange(w) + .5) / w, (np.arange(h) + .5) / h); P = c.pts(u, v).astype(np.float32)
            if c.polys is not None or c.flat is not None or (len(c.us) == 2 and len(c.vs) == 2): N = np.cross(P[-1, 0] - P[0, 0], P[0, -1] - P[0, 0]); N = np.broadcast_to(N / max(np.linalg.norm(N), 1e-9), P.shape)
            else: N = land.normals(land.gaussian_filter(P, (1.2, 1.2, 0), mode='nearest'))
            bad = ~(np.linalg.norm(N, axis=-1) > .5); N = np.where(bad[..., None], [0, 1., 0], N) if bad.any() else N; R = P
            if c.polys is None and (len(c.us) > 2 or len(c.vs) > 2): R = s.net(c, u, v).astype(np.float32); R = R + N * np.where(np.abs(R - P).max() > .3, 1.5, 0.)
            G_[i] = (P, N, w, h, R)
        sk, nr, sn = s.over(mine, G_, 3); at_ = {i: j for j, i in enumerate(all_)}; out = {at_[i]: s.one(i, *s.charts[i][:3], *G_[i][:4], None, nr[i], sn[i]) for i in mine}
        pickle.dump(out, open(file + '.new', 'wb'), 4); os.replace(file + '.new', file); print(f'  {HALLS[me]}: {len(mine)} charts, {sum(np.prod(p[0].shape[:2]) for p in out.values())} texels, {len(s.lamps)} lamps, {time.time() - t:.0f} s', flush=True)
def whole():
    g = C.build(); s = Halls()
    for i, n in enumerate(HALLS):
        b = city.leaves(Build(20 + i)); b.leaf = lambda w, p, to, e, b=b: dwell.moves(b, w, p, 0, 'leaf', **{'side': e, 'with': 'door_' + to.split('column_')[-1], 'shuts': 130}); shell(b, i); s.fill(b, i, 'shell')
        b = city.leaves(Build(40 + i)); m = __import__('hall_' + n); m.fill(b, g, s); s.fill(b, i, 'things')
    s.grey = g; return s
if __name__ == '__main__': sys.modules['halls'] = sys.modules['__main__']; whole().part(int(sys.argv[1]), sys.argv[2])
