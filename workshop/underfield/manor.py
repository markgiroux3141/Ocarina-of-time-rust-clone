"""Sable House, inside: three storeys round one stairwell, and a cellar. Twice: as it has been for forty years, and as it is once the clock has struck.

One place, so that one can look down the well from the top. y 0 is the hall's floor, z + is south, where the front door is."""
import numpy as np
from buildings.rooms import *
from buildings.designs.halls import blob, chandelier
from buildings import skins
from lib import mix, ramp, hexc, sm
UP1, UP2, DOWN = 220., 440., -200.
@skins.skin
def likeness(q, seed=0., **_):
    """somebody of the family, in brown oils. None of them was glad to sit for it"""
    g = np.random.default_rng(int(seed) + 7); x, y = (q.U / q.W - .5) * 2, (q.V / q.H - .5) * 2; n = q.n(3.5, 3, 811); fine = q.n(1.2, 2, 812); R = lambda v, *c: ramp(v + .05 * n, *c); one = lambda c: np.broadcast_to(hexc(c), x.shape + (3,)); on = lambda c, k, m: mix(c, one(k), np.clip(m, 0, 1))
    w, l, side, old = g.uniform(.27, .36), g.uniform(.40, .50), g.choice((-1, 1)), g.uniform(0, 1); cy = -.18; c = R(.62 - .42 * np.hypot(x + .3 * side, y + .3), '#070605', '#1c140c', '#3c2c1a', '#5a452a'); coat = g.choice(('#12141c', '#1c1016', '#141a14', '#1a1510')); body = sm(.05, -.04, (np.abs(x) / g.uniform(.72, .92)) ** 2.2 + (y - 1.12) / .62 * 1. * (y < 1.12)); body = sm(1.03, .95, (x / g.uniform(.72, .9)) ** 2 + ((y - 1.15) / .74) ** 2); c = mix(c, hexc(coat) * (1.1 - .7 * x * side + .25 * n)[..., None], body)
    c = on(c, '#5c4a34', sm(.13, .10, np.abs(x)) * sm(.1, .2, y) * sm(.44, .38, y)); c = on(c, '#6e6850', sm(.02, -.02, np.abs(x) - (.66 - y) * .42) * sm(.40, .43, y) * sm(.64, .56, y) * .9); hat = g.uniform() < .35; k = g.choice(('#141009', '#2c2218', '#5c5850', '#7c786c')); hr = sm(1.04, .94, (x / (w * 1.24)) ** 2 + ((y - cy + .07) / (l * 1.12)) ** 2) * (y < cy + .28); c = mix(c, hexc(k) * (.9 + .5 * n)[..., None], hr)
    e = (x / (w * (1 - .34 * np.clip((y - cy) / l, 0, 1) ** 2))) ** 2 + ((y - cy) / l) ** 2; face = sm(1.03, .94, e); tone = .66 - .30 * x * side / w * .8 - .22 * e; fc = R(tone, '#241810', '#5a4630', '#8c7654', '#b49c74', '#ccb890'); c = mix(c, fc, face); brow = cy - .06 + .02 * old
    for s in (-1, 1):
        ex = s * w * .44; c = on(c, '#2a1a12', np.exp(-((x - ex) / (w * .30)) ** 2 - ((y - brow - .05) / .062) ** 2) * .85 * face); c = on(c, '#a89c80', sm(1.1, .8, ((x - ex) / (w * .19)) ** 2 + ((y - brow - .065) / .020) ** 2)); c = on(c, '#0a0806', sm(1.15, .8, ((x - ex + .012 * side) / (w * .085)) ** 2 + ((y - brow - .062) / .024) ** 2)); b = np.abs(y - brow + .012 - (np.abs(x) - abs(ex)) * -.18 * (1 + old)) < .015 + .012 * old; c = on(c, k, b * (np.abs(x - ex) < w * .30) * .95); c = on(c, '#4a3524', np.exp(-((x - ex * 1.1) / (w * .25)) ** 2 - ((y - brow - .125) / .012) ** 2) * .6)
    nl = .16 + .05 * old; c = on(c, '#3a2818', np.exp(-((x + side * .032) / .020) ** 2) * sm(brow, brow + .04, y) * sm(brow + nl + .03, brow + nl, y) * .75); c = on(c, '#d4c09a', np.exp(-((x - side * .012) / .012) ** 2) * sm(brow, brow + .05, y) * sm(brow + nl, brow + nl - .03, y) * .5); c = on(c, '#2c1c12', np.exp(-(x / .055) ** 2 - ((y - brow - nl - .012) / .014) ** 2) * .7); my = brow + nl + .095
    c = on(c, '#3c1c16', (np.abs(y - my - (np.abs(x) / w) ** 2 * .055) < .011) * (np.abs(x) < w * .42)); c = on(c, '#5a4430', np.exp(-(x / (w * .3)) ** 2 - ((y - my - .05) / .016) ** 2) * .5); [c := on(c, '#4e3a28', np.exp(-((x - s * (w * .40 + .25 * (y - brow - nl))) / .012) ** 2) * sm(brow + nl - .03, brow + nl + .02, y) * sm(my + .07, my, y) * .6) for s in (-1, 1)]
    d = g.integers(0, 4)
    if d == 0: c = mix(c, hexc(k) * (1 + .7 * n)[..., None], sm(1.04, .9, (x / (w * .92)) ** 2 + ((y - my - .20) / .24) ** 2) * (y > my + .012 + .05 * np.abs(x) / w))
    if d == 1: c = mix(c, hexc(k) * (1 + .7 * n)[..., None], sm(.03, .015, np.abs(y - my + .035 - np.abs(x) * .22)) * (np.abs(x) < w * .72))
    if d == 2: c = mix(c, hexc(k) * (1 + .7 * n)[..., None], sm(.03, .0, np.abs(np.abs(x) - w * .92) - .03) * sm(brow, brow + .05, y) * sm(my + .08, my, y))
    if hat: c = mix(c, hexc('#0c0a0a') * (1 + .4 * n)[..., None], np.maximum(sm(.03, .01, np.abs(y - brow + .115)) * (np.abs(x) < w * 1.7), (np.abs(x) < w * .98) * (y < brow - .11) * (y > brow - .52)) * 1.)
    crack = sm(.022, .004, np.abs(q.n(9, 2, 813))) * .25; return np.clip(c * (.84 + .10 * fine - crack - .35 * sm(.16, 0, np.minimum(1 - np.abs(x), 1 - np.abs(y))))[..., None], 0, 1), .25 * n
SLAB = 16.
PAPER = dict(hall=('brocade', dict(cols=('#2c3a34', '#3c4c42', '#6a6a4a'), size=17.)), dining=('brocade', dict(cols=('#4a1f24', '#5e2a2c', '#8a6a44'), size=15.)), parlour=('brocade', dict(cols=('#33425a', '#41526a', '#7c8484'), size=16.)), library=('brocade', dict(cols=('#3c3222', '#4c402a', '#7c6a40'), size=15.)), guest=('brocade', dict(cols=('#3a4a66', '#4a5c78', '#98a0a4'), size=12.)), madam=('brocade', dict(cols=('#4c2444', '#5e3054', '#a07c88'), size=13.)), nursery=('brocade', dict(cols=('#6a6a4c', '#7a7a58', '#a88c60'), size=12.)), bare=('plaster', dict(bare=.34, pal=('#1c1e18', '#3c4236', '#646a56', '#888a70', '#aca88a'))), kitchen=('plaster', dict(bare=.2)), stone=('rubble', dict(pal='tomb', size=(30, 18, 30))))
WOOD, OLD = 'pitch', 'rot'
BOARDS = ('planks', dict(pal='rot', wide=15.)); PANEL = ('planks', dict(pal='pitch', wide=22.)); FLAGS = ('slabfloor', dict(pal='tomb'))
# name: x0, x1, z0, z1, how high its floor is, how high it is, its walls, its floor
ROOMS = dict(hall=(-200, 200, -200, 220, 0, 600, 'hall', BOARDS), dining=(212, 660, -200, 220, 0, 204, 'dining', BOARDS), kitchen=(0, 360, -460, -212, 0, 178, 'kitchen', FLAGS), parlour=(-560, -212, -200, 220, 0, 204, 'parlour', BOARDS), steps=(-360, -12, -460, -212, DOWN, 378, 'stone', FLAGS),
    ruin=(-560, -212, -200, -72, 204, 220, 'bare', None), library=(212, 560, -200, 220, UP1, 204, 'library', BOARDS), passage=(-560, -212, 136, 220, UP1, 204, 'hall', BOARDS), guest=(-380, -212, -60, 124, UP1, 204, 'guest', BOARDS), madam=(-560, -392, -60, 124, UP1, 204, 'madam', BOARDS),
    nursery=(212, 560, -10, 220, UP2, 160, 'nursery', BOARDS), tower=(212, 460, -200, -22, UP2, 200, 'bare', BOARDS), attic=(-560, -212, -200, 220, UP2, 160, 'bare', None), cellar=(-560, -212, -200, 220, DOWN, 178, 'stone', FLAGS), cell=(-200, 260, -130, 200, DOWN, 178, 'stone', FLAGS))
# the ways between them: x, z, which way one goes, floor, wide, high
WAYS = dict(dine=(206, 60, 'x', 0, 64, 112), cook=(90, -206, 'z', 0, 60, 104), sit=(-206, 186, 'x', 0, 56, 106), serve=(300, -206, 'z', 0, 60, 104), down=(-6, -425, 'x', 0, 56, 100), read=(206, 60, 'x', UP1, 64, 112), pass_=(-206, 184, 'x', UP1, 60, 106), bed=(-296, 130, 'z', UP1, 58, 104), lady=(-476, 130, 'z', UP1, 58, 104), play=(206, 110, 'x', UP2, 60, 104), stars=(206, -150, 'x', UP2, 56, 104), loft=(-206, 184, 'x', UP2, 56, 104), wine=(-328, -206, 'z', DOWN, 58, 104), old=(-206, 60, 'x', DOWN, 60, 104))
HOLE = (-520., -340., -186., -88.)          # where the attic has no floor: x0, x1, z0, z1
LEDGE = -446.                               # what's left of the floor under it, out to here
DINE = 436.                                 # the middle of the dining table
CAGE = 84.                                  # the bars, east of the old man
CLOCK = (0., -104.)
CHAIR = (-96., -78., 48.)                    # where the old man sits
def holes_of(n):
    """[side, how far along from its left end as one stands in the room, how high, wide, high]"""
    x0, x1, z0, z1, y, h, *_ = ROOMS[n]; o = []
    for x, z, ax, wy, w, wh in WAYS.values():
        if not y - 1 <= wy < y + h - 40: continue
        if ax == 'x' and z0 < z < z1: o += [('E', z - z0)] if abs(x - x1) < 8 else [('W', z1 - z)] if abs(x - x0) < 8 else []
        elif ax == 'z' and x0 < x < x1: o += [('S', x1 - x)] if abs(z - z1) < 8 else [('N', x - x0)] if abs(z - z0) < 8 else []
        else: continue
        if o and len(o[-1]) == 2: o[-1] = (*o[-1], wy - y, w, wh)
    if n == 'hall': o.append(('S', 200., 0, 66, 110))
    return o
def room(b, n):
    x0, x1, z0, z1, y, h, paper, floor = ROOMS[n]; sk = PAPER[paper]; H = holes_of(n); stone = paper in ('stone',); ends = dict(N=((x0, z0), (x1, z0)), E=((x1, z0), (x1, z1)), S=((x1, z1), (x0, z1)), W=((x0, z1), (x0, z0))); inn = dict(N=(0, 1), E=(-1, 0), S=(0, -1), W=(1, 0))
    storeys = [(y, h)] if n != 'hall' else [(0, UP1), (UP1, UP1), (UP2, 160)]
    for sd, (p, q) in ends.items():
        for yy, hh in storeys:
            W = [(a - w / 2, u - (yy - y), w, wh) for s_, a, u, w, wh in H if s_ == sd and 0 <= u - (yy - y) < hh]; b.wall(p, q, yy, yy + hh, sk[0], W, solid='wall_nograb', **sk[1]); L = np.hypot(q[0] - p[0], q[1] - p[1]); d = (np.array(q, float) - p) / L; i = np.array(inn[sd], float); at = lambda s, o_: np.array(p, float) + d * s + i * o_
            cuts = [0] + [c for a, u, w, _ in sorted(W) if u < 60 for c in (a - 5, a + w + 5)] + [L]
            for s0, s1 in zip(cuts[::2], cuts[1::2]):
                if s1 - s0 < 4 or stone or n in ('ruin', 'attic'): continue
                a, c = at(s0, 1.2), at(s1, 1.2); under = n == 'hall' and sd in 'NW' and yy < UP2
                if not under: b.wall(tuple(a), tuple(c), yy, yy + 58, PANEL[0], solid=None, **PANEL[1]); a, c = at(s0, 3), at(s1, 3); b.beam((a[0], yy + 60, a[1]), (c[0], yy + 60, c[1]), 5, 6, pal=WOOD, ends=(1, 1)); b.beam((a[0], yy + 5, a[1]), (c[0], yy + 5, c[1]), 4, 10, pal=WOOD, ends=(1, 1))
            if not stone and n != 'attic': a, c = at(0, 4), at(L, 4); b.beam((a[0], yy + hh - (SLAB if n == 'hall' and yy < UP2 else 0) - 5, a[1]), (c[0], yy + hh - (SLAB if n == 'hall' and yy < UP2 else 0) - 5, c[1]), 8, 9, pal=WOOD, ends=(0, 0))
    if floor: b.flat((x0, y, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), floor[0], solid='stone' if floor is FLAGS else 'wood', **{**({} if floor is FLAGS else dict(along='u')), **floor[1]})
    if n in ('ruin', 'attic', 'parlour'): return
    b.flat((x0, y + h, z1), (x1 - x0, 0, 0), (0, 0, z0 - z1), 'planks', solid='wall_nograb', along='v', wide=17., pal=OLD if not stone else WOOD)
    if n != 'hall': [b.beam((x, y + h - 6, z0), (x, y + h - 6, z1), 11, 13, ends=(0, 0), pal=WOOD) for x in np.linspace(x0, x1, max(2, round((x1 - x0) / 78)) + 1)[1:-1]]
def way(b, k, stone=False):
    x, z, ax, y, w, h = WAYS[k]; b.frame((x, y, z), 90 if ax == 'x' else 0); q = dict(solid='wall_nograb', pal=WOOD); b.flat((-w / 2, h, 6), (0, 0, -12), (0, -h, 0), 'planks', **q); b.flat((w / 2, h, -6), (0, 0, 12), (0, -h, 0), 'planks', **q); b.flat((-w / 2, h, 6), (w, 0, 0), (0, 0, -12), 'planks', **q); b.flat((-w / 2, 0, -6), (w, 0, 0), (0, 0, 12), 'planks', solid='wood', pal=OLD); b.beam((-w / 2, .6, 0), (w / 2, .6, 0), 14, 2.4, (0, 1, 0), pal=WOOD, ends=(0, 0)); b.frame()
    for s in (1, -1): b.frame((x + (6 * s if ax == 'x' else 0), y, z + (6 * s if ax == 'z' else 0)), (90 if ax == 'x' else 0) + (0 if s > 0 else 180)); framed(b, w, h, thick=9, pal=WOOD, out=5, deep=8); b.frame()
def leaf(b, x, y, z, turn, w=56, h=100, pal=WOOD):
    """a door that stands open: its hinge there, and which way it goes from it"""
    b.frame((x, y, z), turn); b.beam((w / 2, h, 0), (w / 2, 1, 0), w, 4.5, (0, 0, 1), ('planks', dict(pal=pal, wide=12.)), end='timber', solid='wall_nograb'); [b.beam((3, yy, e * 3), (w - 3, yy, e * 3), 8, 2, (0, 0, 1), pal=pal) for yy in (h * .2, h * .5, h * .82) for e in (-1, 1)]; [b.beam((1, yy, e * 4), (w * .5, yy, e * 4), 3, 1.4, (0, 0, 1), skin='iron') for yy in (h * .26, h * .76) for e in (-1, 1)]; [b.disc((w - 7, h * .46, e * 5.4), (0, 0, e), 3, 'iron', sides=8, up=(0, 1, 0)) for e in (-1, 1)]; return b.frame()
# ---------------------------------------------------------------- the stair
def flight(b, at, turn, L, rise, w, n=11, gone=()):
    """up along +z before it's turned, its open side at -x"""
    b.frame(at, turn); r, d = rise / n, L / n; red = ('cloth', dict(cols=('#4a1822',), dirt=.7))
    for i in range(n):
        b.flat((-w / 2, (i + 1) * r, i * d), (w, 0, 0), (0, 0, d + 2), 'planks', pal='rot', along='u', wide=15.); b.flat((w / 2, (i + 1) * r, i * d), (-w, 0, 0), (0, -r - 1, 0), 'planks', pal=WOOD, along='u')
        if i not in gone: b.flat((-17, (i + 1) * r + .8, i * d - .8), (34, 0, 0), (0, 0, d + .8), red[0], **red[1]); b.flat((17, (i + 1) * r + .8, i * d - .8), (-34, 0, 0), (0, -r, 0), red[0], **red[1])
        [b.beam((-w / 2 + 3, (i + 1) * r + 36 + (k - .5) * r, (i + k) * d), (-w / 2 + 3, (i + 1) * r, (i + k) * d), 3, pal=WOOD, ends=(0, 0)) for k in (.25, .75)]
    b.flat((-w / 2, 0, -d / 2), (w, 0, 0), (0, rise, L), 'planks', draw=False, solid='wood'); b.flat((-w / 2, rise, L - d / 2), (w, 0, 0), (0, 0, d / 2), 'planks', draw=False, solid='wood'); b.flat((-w / 2, rise - 14, L), (w, 0, 0), (0, -rise, -L), 'planks', pal=WOOD, solid='wall_nograb', along='v')
    b.beam((-w / 2, -2, 0), (-w / 2, rise - 2, L), 5, 24, (0, 1, 0), pal=WOOD); b.beam((-w / 2 + 3, 40, 0), (-w / 2 + 3, 40 + rise, L), 6, 5, (0, 1, 0), pal=WOOD)
    for s in (0, 1): b.four(*[(-w / 2 + s * 5, y_, z_) for y_, z_ in ((((rise + 48, L), (48, 0), (-14, 0), (rise - 14, L)), ((48, 0), (rise + 48, L), (rise - 14, L), (-14, 0)))[s])], 'planks', draw=False, solid='wall_nograb')
    return b.frame()
def newel(b, x, y, z, h=54, low=0): b.beam((x, y + h, z), (x, y - low, z), 11, pal=WOOD); blob(b, (x, y + h + 5, z), 7, ('timber', dict(pal=WOOD)), wear=.6); return b
def rail(b, p, q, y):
    """a balustrade, and what one bumps into there"""
    p, q = np.array(p, float), np.array(q, float); L = np.linalg.norm(q - p); n = max(1, round(L / 13)); b.beam((p[0], y + 41, p[1]), (q[0], y + 41, q[1]), 6, 5, (0, 1, 0), pal=WOOD); b.beam((p[0], y + 3, p[1]), (q[0], y + 3, q[1]), 5, 5, (0, 1, 0), pal=WOOD)
    for i in range(1, n): c = p + (q - p) * i / n; b.beam((c[0], y + 40, c[1]), (c[0], y + 4, c[1]), 3, pal=WOOD, ends=(0, 0)) if b.r.uniform() > .05 else None
    for a, c in ((p, q), (q, p)): b.wall(tuple(a), tuple(c), y - 4, y + 50, 'planks', draw=False)
def slab(b, x0, x1, z0, z1, y, under=True, t=SLAB): b.flat((x0, y, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), *BOARDS[:1], solid='wood', along='u', **BOARDS[1]); under and b.flat((x0, y - t, z1), (x1 - x0, 0, 0), (0, 0, z0 - z1), 'planks', solid='wall_nograb', along='v', wide=17., pal=WOOD)
def edge(b, p, q, y, t=SLAB): b.wall(p, q, y - t - 1, y + .5, 'planks', pal=WOOD, along='u', wide=9.)
def stairs(b):
    for k, y in enumerate((0., UP1)):
        flight(b, (-168, y, 156), 180, 292, 110, 64, gone=((4, 5) if k else (7,))); flight(b, (-136, y + 110, -168), 90, 272, 110, 64, gone=(() if k else (2,))); slab(b, -200, -136, -200, -136, y + 110, t=14); newel(b, -136, y + 110, -136, 56, 20); newel(b, -136, y, 156, 56)
        Y = y + 220; slab(b, 136, 200, -200, 220, Y); slab(b, -200, 136, 156, 220, Y); rail(b, (136, -136), (136, 156), Y); rail(b, (-136 if k == 0 else -200, 156), (136, 156), Y); newel(b, 136, Y, -136, 56, 20); newel(b, 136, Y, 156, 56, 20); newel(b, -136, Y, 156, 56, 20); edge(b, (136, -200), (136, 156), Y); edge(b, (136, 156), (-200, 156), Y)
        b.flat((151, Y + .9, -190), (34, 0, 0), (0, 0, 400), 'cloth', cols=('#4a1822',), dirt=.8); b.flat((-190, Y + 1.1, 171), (340, 0, 0), (0, 0, 34), 'cloth', cols=('#4a1822',), dirt=.8)
    b.flat((-137, 110, 156), (0, 0, -356), (0, -110, 0), PANEL[0], [[(0, 110), (292, 0), (356, 0), (356, 110)]], solid='wall_nograb', **PANEL[1])      # the lowest flight is shut in below
    b.frame((-136, 0, -120), 90); framed(b, 40, 62, thick=6, pal=WOOD, out=4, deep=5); b.flat((-20, 62, 1), (40, 0, 0), (0, -62, 0), 'planks', pal=OLD, wide=9.); b.disc((13, 32, 2), (0, 0, 1), 2.4, 'iron', sides=8, up=(0, 1, 0)); b.frame()
# ---------------------------------------------------------------- what's only built for this house
def clock(b, awake):
    """as tall as the stair: a case with a door, a long glass, a face. What it lacks isn't here but moves, each a thing of its own"""
    x, z = CLOCK; b.frame((x, 0, z)); P = dict(pal=WOOD); W, D = 40, 24
    b.beam((0, 112, 0), (0, 0, 0), 2 * W, 2 * D, (0, 0, 1), solid='wall_nograb', **P); b.beam((0, 10, 0), (0, 0, 0), 2 * W + 12, 2 * D + 10, (0, 0, 1), **P); b.beam((0, 118, 0), (0, 110, 0), 2 * W + 10, 2 * D + 8, (0, 0, 1), **P)
    # the long case: a back, two sides, a front with a window in it
    b.wall((-34, -8), (34, -8), 118, 292, 'planks', solid=None, pal='dark', wide=9.); [b.beam((s * 35, 292, 0), (s * 35, 118, 0), 9, 2 * D - 6, (0, 0, 1), **P) for s in (-1, 1)]; b.wall((36, -21), (-36, -21), 118, 292, 'planks', solid=None, pal=WOOD)
    b.beam((0, 126, 18), (0, 118, 18), 62, 6, (0, 0, 1), **P); b.beam((0, 292, 18), (0, 282, 18), 62, 6, (0, 0, 1), **P)
    # the head
    b.beam((0, 392, 0), (0, 290, 0), 96, 2 * D + 8, (0, 0, 1), **P); b.beam((0, 298, 0), (0, 288, 0), 108, 2 * D + 18, (0, 0, 1), **P); b.beam((0, 398, 0), (0, 388, 0), 108, 2 * D + 18, (0, 0, 1), **P); b.disc((0, 342, 28.8), (0, 0, 1), 41, ('clock', dict(col='#d6c99c' if awake else '#b4aa84')), sides=28, wear=.2, dens=2.6, up=(0, 1, 0)); GOLD = ('#2a1a08', '#5e4014', '#9c7428', '#d0a848', '#f4dc90'); b.tube([(np.sin(a) * 42, 342 + np.cos(a) * 42, 29) for a in np.linspace(0, 2 * np.pi, 29)], 3.2, 'clay', 7, up=(0, 0, 1), pal=GOLD)
    [b.beam((e * 58, 398, 2), (e * 6, 432, 2), 2 * D + 14, 9, (0, 1, 0), **P) for e in (-1, 1)]; b.flat((-54, 434, 24), (108, 0, 0), (0, -38, 0), 'planks', [[(6, 38), (54, 2), (102, 38)]], pal='dark', wide=8.)
    b.lathe([(1, 462), (5, 452), (8, 444), (4, 436), (9, 428)], 'clay', 10, pal=GOLD); [b.lathe([(1, 418), (4, 412), (6, 406), (3, 402), (7, 398)], 'clay', 9, (e * 48, 14), pal=GOLD) for e in (-1, 1)]
    # the little door in its foot, where the key goes
    b.beam((-20, 86, 25), (20, 86, 25), 4, 3, (0, 1, 0), pal='dark'); b.beam((-20, 34, 25), (20, 34, 25), 4, 3, (0, 1, 0), pal='dark'); [b.beam((e * 20, 88, 25), (e * 20, 32, 25), 4, 3, (0, 0, 1), pal='dark') for e in (-1, 1)]; b.disc((0, 60, 24.6), (0, 0, 1), 11, 'clay', sides=14, up=(0, 1, 0), pal=GOLD); b.disc((0, 60, 25), (0, 0, 1), 3.4, 'black', sides=8, up=(0, 1, 0)); b.beam((0, 59, 25), (0, 50, 25), 2.6, .8, (0, 0, 1), 'black')
    b.box(-W, 0, -D, W, 420, D); return b.frame()
def sheeted(b, x, z, w, d, h, y=0.): b.turned([(2, y + h), (w * .35, y + h - 1), (w * .48, y + h - 8), (w * .54, y + h * .5), (w * .66, y)], ('cloth', dict(cols=('#8c8a78',), dirt=.8, fold=1.6)), 16, (x, z), wob=lambda a, v: 1 + .09 * np.sin(7 * a) * v + (d / w - 1) * np.cos(a) ** 2); b.box(x - w * .5, y, z - d * .5, x + w * .5, y + h, z + d * .5, 'wood'); return b
def pale(b, at, turn, w, h): """where a picture hung"""; b.frame(at, turn); b.flat((-w / 2, h, 1.3), (w, 0, 0), (0, -h, 0), ('brocade', dict(cols=('#46584e', '#5a6c5e', '#8a8a62'), size=17.)), wear=.3); b.beam((0, h + 9, 1), (0, h + 9, 4), 2, skin='iron'); return b.frame()
def picture(b, at, turn, w, h, what='', seed=0, gold=True, tilt=0.):
    b.frame(at, turn); P = dict(pal=('#2a1a08', '#5e4014', '#9c7428', '#d0a848', '#f4dc90')); c, s = np.cos(np.radians(tilt)), np.sin(np.radians(tilt)); r = lambda x, y, z: (x * c - y * s, h / 2 + x * s + y * c, z)
    if what is not None: b.four(r(-w / 2, h / 2, 2), r(w / 2, h / 2, 2), r(w / 2, -h / 2, 2), r(-w / 2, -h / 2, 2), ('picture', dict(what=what, seed=float(seed))) if what else ('likeness', dict(seed=float(seed))), dens=2.2, wear=.4)
    for p, q in (((-1, 1), (1, 1)), ((-1, -1), (1, -1)), ((-1, 1), (-1, -1)), ((1, 1), (1, -1))): k = 3 if p[1] == q[1] else 0; b.beam(r(p[0] * (w / 2 + k), p[1] * (h / 2 + (0 if k else 3)), 3), r(q[0] * (w / 2 + k), q[1] * (h / 2 + (0 if k else 3)), 3), 6, 5, (0, 0, 1), 'clay' if gold else 'timber', **(P if gold else dict(pal=WOOD)))
    return b.frame()
def web(b, x, y, z, s, turn): b.card((x, y, z), s, s, turn, 'web', wear=0)
def glow(b, p, col, reach, k=1.): b.lamp(p, col, reach, k, False)
def wick(b, x, y, z, s, awake):
    if awake: candle(b, x, y, z, s)
    else: b.tube([(x, y + 5 * s, z), (x, y, z)], [1.7 * s, 2.6 * s], 'bone', 6, caps=(1, 0), cap='bone', wear=.4); b.beam((x, y + 6.4 * s, z), (x, y + 5 * s, z), .5, skin='black')
MOON, WARM = (.40, .50, .62), (1., .64, .32)
def rainy(b, at, turn, w=40, h=70, k=1.):
    """a window with the storm behind it"""
    window(b, at, turn, w, h, WOOD, col='#7c94a8', bright=.75); b.lamp(yaw(turn) @ vec(0, h * .4, 40) + vec(*at), MOON, 95, .8 * k, False)
def bars_(b, x, z0, z1, y, h, gap=(0, 0)):
    """iron, floor to ceiling, but for a gate's width"""
    for a, c in ((z0, gap[0]), (gap[1], z1)):
        n = max(1, round((c - a) / 15)); [b.tube([(x, y + h, a + (c - a) * i / n), (x, y, a + (c - a) * i / n)], 2.4, 'iron', 6) for i in range(n + 1)]; [b.beam((x, y + q, a), (x, y + q, c), 5, 6, (0, 1, 0), skin='iron') for q in (6, 64, 128, h - 5)]
        for p, q in (((x + 3, a), (x + 3, c)), ((x - 3, c), (x - 3, a))): b.wall(p, q, y, y + h, 'iron', draw=False)
    b.beam((x, y + 112, gap[0]), (x, y + 112, gap[1]), 6, 7, (0, 1, 0), skin='iron'); n = 4; [b.tube([(x, y + h, gap[0] + (gap[1] - gap[0]) * i / n), (x, y + 112, gap[0] + (gap[1] - gap[0]) * i / n)], 2.4, 'iron', 6) for i in range(1, n)]
    for p, q in (((x + 3, gap[0]), (x + 3, gap[1])), ((x - 3, gap[1]), (x - 3, gap[0]))): b.wall(p, q, y + 112, y + h, 'iron', draw=False)
GATE = (CAGE, DOWN, 8., 72.)        # x, floor, from z to z; its hinge at the first
def leftover(b):
    """the end of a beard, still round the arm of the chair"""
    b.frame((CHAIR[0], DOWN, CHAIR[1]), CHAIR[2]); H = ('cloth', dict(cols=('#a8a298', '#8c867c'), wide=1.2, along='v')); T = np.linspace(.2, 4.6, 26) * np.pi; b.tube([(-10.5 + np.cos(a) * 3.6, 32.4 + np.sin(a) * 3.0, 8.4 - i * .28) for i, a in enumerate(T)], [.5, 1.3] + [1.7] * 23 + [1.2], H, 6, up=(0, 0, 1)); b.tube([(-14.1, 31, 1.6), (-14, 24, 1.4), (-13.8, 14, 1.8), (-14, 5, 2.2), (-15, 1.6, 5.4), (-12.4, 1.2, 10.5)], [1.3, 2.0, 2.1, 1.9, 1.5, .1], H, 6, up=(0, 0, 1)); return b.frame()
def gate():
    """the cage's gate, about its hinge; it lies along -z, where the model looks"""
    b = Build(911); w = GATE[3] - GATE[2] - 3; [b.tube([(0, 110, -z), (0, 3, -z)], 2.4, 'iron', 6) for z in np.linspace(3, w, 6)]; [b.beam((0, y, -1), (0, y, -w - 2), 5, 6, (0, 1, 0), skin='iron') for y in (6, 56, 106)]; b.beam((-5, 64, -w + 6), (5, 64, -w + 6), 13, 18, (0, 1, 0), skin='iron'); [b.disc((e * 5.6, 66, -w + 6), (e, 0, 0), 2.2, 'black', sides=8, up=(0, 1, 0)) for e in (-1, 1)]; return b
def lady():
    """her door, about its hinge; it lies along -z like the gate"""
    b = Build(912); w, h = WAYS['lady'][4] - 2, WAYS['lady'][5] - 2; b.beam((0, h, -1 - w / 2), (0, 1, -1 - w / 2), w, 4, (1, 0, 0), 'planks', end='planks', pal=WOOD, wide=11.); [b.beam((e * 2.6, y, -3), (e * 2.6, y, -w + 1), 2.4, 9, (0, 1, 0), pal=WOOD) for e in (-1, 1) for y in (16, 52, 90)]
    [b.tube([(e * 3, 48, -w + 7), (e * 8, 48, -w + 7)], 1.3, 'iron', 6) for e in (-1, 1)]; [b.lathe([(.1, 51.6), (2.6, 50.4), (3.4, 48), (2.6, 45.6), (.1, 44.4)], 'clay', 9, (e * 9, -w + 7), pal=('#2a1a08', '#5e4014', '#9c7428', '#d0a848', '#f4dc90')) for e in (-1, 1)]; [b.disc((e * 2.3, 40, -w + 7), (e, 0, 0), 1.5, 'black', sides=7, up=(0, 1, 0)) for e in (-1, 1)]; return b
def moving(awake):
    """what the clock lacks, and what opens: a Build of nothing but parts that move, each called what quest.py calls it"""
    import gifts
    b = Build(913); x, z = CLOCK; f = z + 28.8; b.mover('key', gifts.key(flat=True), (x, 60, z + 24.4), 'turn'); b.mover('pendulum', gifts.pendulum(), (x, 286, z + 4), 'turn'); b.mover('hour', gifts.hour(24.), (x, 342, f + 1.4), 'turn'); b.mover('minute', gifts.minute(35.), (x, 342, f + 3.0), 'turn')
    b.mover('gate', gate(), (GATE[0], GATE[1], GATE[2]), 'door'); w = WAYS['lady']; b.mover('lady', lady(), (w[0] - w[4] / 2 + 1, UP1, w[1] - 4), 'door'); return b
def house(awake=False):
    b = Build(907); [room(b, n) for n in ROOMS]; [way(b, k) for k in WAYS]; stairs(b); clock(b, awake); g = b.r
    b.frame((0, 0, 220), 180); framed(b, 66, 110, thick=10, pal=WOOD); b.frame(); b.doorway((0, 0, 220), 180, open_=True, w=66, h=110)
    fire = lambda f: f() if awake else cold(b, f)
    w = WAYS['lady']; [glow(b, (w[0] - w[4] / 2 + e, UP1 + h, 100), WARM if awake else MOON, 70, .8) for e in (-14, 14) for h in (34, 80)]      # her door is painted as it hangs open, beside the armchair, where it would be black
    # ---- the hall
    [b.beam((-200, 594, z), (200, 594, z), 13, 14, (0, 1, 0), pal=WOOD, ends=(0, 0)) for z in (-130, -40, 50, 140)]; carpet(b, 0, 60, 120, 150, 2, ('#3c1822', '#6c5c38', '#28303c', '#7c7258'))
    if awake: chandelier(b, 0, 598, 20, 58, 130, '#ffc070', k=2.2); glow(b, (0, 400, 20), WARM, 300, 1.4); glow(b, (0, 120, 60), WARM, 240, 1.1); glow(b, (0, 500, 60), WARM, 260, 1.1)
    else: chandelier(b, 0, 598, 20, 58, 130, '#5c7486', k=.5); glow(b, (0, 470, 40), MOON, 300, 1.0); glow(b, (0, 120, 80), MOON, 220, .62); glow(b, (0, 300, 40), MOON, 260, .72)
    for y in (UP1, UP2): [rainy(b, (x, y + 56, 219), 180, 40, 84, 1.1) for x in (-84, 84)]
    [rainy(b, (x, 60, 219), 180, 34, 78, .9) for x in (-104, 104)]
    # the six husbands go up with the stair; one Sable after another on the gallery, and a frame with nobody in it
    for i, z in enumerate((96, 0, -96)): picture(b, (-199, 78 + 36 * i, z), 90, 40, 52, seed=11 + i, tilt=(3, -4, 2)[i]); picture(b, (-199, UP1 + 78 + 36 * i, z), 90, 40, 52, seed=21 + i, tilt=(-2, 5, 0)[i])
    for i, z in enumerate((-60, -4)): picture(b, (199, UP1 + 76, z), -90, 42, 58, seed=31 + i)
    picture(b, (199, UP1 + 76, 146), -90, 46, 62, what=None); pale(b, (199, UP1 + 70, 194), -90, 30, 42); pale(b, (199, UP2 + 70, 20), -90, 44, 60); pale(b, (199, 78, -60), -90, 60, 48); pale(b, (199, UP2 + 70, -60), -90, 36, 48)
    sheeted(b, 158, -40, 54, 44, 44); sheeted(b, 104, 182, 58, 40, 36); [web(b, *q) for q in ((-170, 196, 214, 64, 180), (170, 196, 214, 64, 180), (194, UP2 + 140, 190, 70, -90), (60, 580, 20, 60, 30), (-100, UP1 - 20, 154, 50, 0))]
    for x, z, s in ((-60, 150, 1), (30, 196, 2), (90, 130, 3), (-20, 110, 4), (60, 90, 5)): b.flat((x, 1.6, z), (22, 0, 6), (-6, 0, 18), 'litter_', [[(4, 2), (18, 5), (20, 13), (9, 16), (1, 10)]], wear=0)       # leaves, blown in
    [wick(b, *q, awake) for q in ((136, UP1 + 61, 156, .9), (-136, 61, 156, .9), (136, UP2 + 61, 156, .9), (-136, 171, -136, .9), (136, UP1 + 61, -136, .9), (136, UP2 + 61, -136, .9))]
    # ---- the dining room: ten places, and room to walk round them
    T = dict(cols=('#a8a08c',), dirt=.8 if not awake else .3); b.frame((DINE, 0, 10)); b.beam((0, 30, -106), (0, 30, 106), 76, 6, (0, 1, 0), pal=WOOD, solid='wood'); [b.beam((s * 29, 28, t), (s * 29, 0, t), 9, pal=WOOD) for s in (-1, 1) for t in (-92, 0, 92)]; b.box(-36, 0, -104, 36, 31, 104, 'wood'); b.flat((-41, 33.6, -110), (82, 0, 0), (0, 0, 220), 'cloth', **T)
    [b.flat((s * 41, 33.6, 110 * s), (0, 0, -220 * s), (s * 3, -13, 0), 'cloth', **T) for s in (-1, 1)]; [b.flat((-41 * s, 33.6, 110 * s), (82 * s, 0, 0), (0, -13, 3 * s), 'cloth', **T) for s in (-1, 1)]
    for i in range(8):
        s, zz = (-1, 1)[i % 2], -75 + 50 * (i // 2); clean = i == 6; b.disc((s * 28, 34.6, zz), (0, 1, 0), 9, ('bone', {}) if clean or awake else ('bone', dict(pal=('#2c2a22', '#4a463a', '#686250', '#847c66', '#a09880'))), sides=14, dens=1.6); b.disc((s * 28, 35, zz), (0, 1, 0), 6, ('bone', {}) if clean or awake else ('bone', dict(pal=('#24221c', '#3c382e', '#565040', '#706854', '#8c846c'))), sides=12, dens=1.6); [b.beam((s * 28 - 5, 34.8, zz + e * 12.5), (s * 28 + 6, 34.8, zz + e * 12.5), 1.4, .7, skin='iron') for e in (-1, 1)]; b.lathe([(3.4, 46), (3.8, 41), (1, 38), (.8, 35.4), (3, 34.4)], ('pane', dict(col='#90a0a0', bright=.5)), 8, (s * 14, zz + 8), wear=0)
    for zz in (-50, 50): b.lathe([(2, 50), (3, 48), (1.5, 44), (1.6, 38), (6, 34)], 'iron', 8, (0, zz)); [b.beam((-12, 46, zz), (12, 46, zz), 1.8, skin='iron')]; [wick(b, x, 47 if x else 50, zz, .9, awake) for x in (-12, 0, 12)]
    b.frame(); fire(lambda: hearth(b, 659, 10, -90, 120, 204, 'ashlar', 'coal', mantel=WOOD, pot_=False, fire=awake, row=14., wide=26.)); picture(b, (DINE, 74, -199), 0, 96, 66, what='castle', seed=5); [rainy(b, (x, 58, 219), 180, 44, 92) for x in (330, 542)]; [rainy(b, (659, 58, z), -90, 40, 92) for z in (-130, 150)]; carpet(b, DINE, 10, 200, 290, 0, ('#32161c', '#5c5034', '#262c38', '#6c6450'))
    glow(b, (DINE, 150, 10), WARM if awake else MOON, 270, 1.5 if awake else .55); [web(b, *q) for q in ((240, 196, -194, 70, 0), (640, 196, 214, 80, 180), (DINE, 60, 40, 40, 80))]
    # ---- the kitchen, the only fire there is
    hearth(b, 180, -459, 0, 130, 178, 'rubble', 'warm', mantel=WOOD, size=(24, 14, 24)); herbs(b, [(x, 165, -300 + 9 * np.sin(x)) for x in (60, 84, 110, 210, 236, 262)]); rainy(b, (359, 62, -330), -90, 42, 50); lantern(b, (90, 172, -270), 22, 1.1, '#ffb860', 190); glow(b, (180, 100, -360), WARM, 200, .8); carpet(b, 180, -350, 110, 70, 4, ('#4c3a28', '#7a6848', '#3a4034', '#8c8060'))
    # ---- the parlour, under two broken floors
    b.flat((-560, 204, 220), (348, 0, 0), (0, 0, -292), 'planks', solid='wall_nograb', along='v', wide=17., pal=OLD); [b.beam((x, 198, -72), (x, 198, 220), 11, 13, ends=(1, 0), pal=WOOD) for x in np.linspace(-560, -212, 6)[1:-1]]; b.wall((-212, -72), (-560, -72), 204, 224, 'planks', pal=WOOD, along='u', wide=9.)
    slab(b, -560, LEDGE, -200, -72, UP1); b.flat((LEDGE, UP1, -72), (0, 0, -128), (0, -SLAB, 0), 'planks', solid='wall_nograb', pal=WOOD, along='u', wide=9.); [b.beam((LEDGE - 6, UP1 - 6, z), (LEDGE + g.uniform(10, 44), UP1 - 8 - g.uniform(0, 7), z + g.uniform(-3, 3)), 13, 5, (0, 1, 0), pal=OLD) for z in np.arange(-190, -80, 19)]; [b.beam((-212, UP1 - 7, z), (-212 - g.uniform(20, 60), UP1 - 9, z), 10, 12, (0, 1, 0), pal=WOOD) for z in (-160, -110)]
    b.beam((-292, 4, -150), (-222, 128, -120), 15, 6, (0, 1, 0), pal=OLD); b.beam((-330, 5, -176), (-250, 8, -120), 15, 5, (0, 1, 0), pal=OLD, solid=None); b.beam((-270, 5, -186), (-318, 9, -110), 13, 5, (0, 1, 0), pal=OLD)
    for x, z, s in ((-372, -140, 26), (-420, -120, 18), (-330, -120, 14)): b.disc((x, .9, z), (0, 1, 0), lambda a, s=s: s * (1 + .18 * np.sin(3 * a) + .1 * np.sin(5 * a + 1)), ('water', {}), sides=16, wear=0)
    fire(lambda: hearth(b, -559, 60, 90, 116, 204, 'ashlar', 'coal', mantel=WOOD, pot_=False, fire=awake, row=14., wide=26.)); [rainy(b, (x, 58, 219), 180, 44, 92) for x in (-470, -340)]; rainy(b, (-386, 70, -199), 0, 60, 96, 1.2); carpet(b, -400, 70, 170, 180, 5, ('#1e2838', '#5a5c4c', '#3a2430', '#74725c')); sheeted(b, -300, 60, 58, 50, 46); sheeted(b, -470, 176, 74, 40, 40); picture(b, (-213, 80, -20), -90, 62, 44, what='sea', seed=3, tilt=9); glow(b, (-386, 160, 60), WARM if awake else MOON, 220, 1.4 if awake else .5); glow(b, (-430, 330, -140), MOON, 230, .9); [web(b, *q) for q in ((-240, 196, 214, 70, 180), (-556, 190, 200, 70, 90), (-216, 380, -140, 80, -90))]
    # ---- the library
    [rainy(b, (559, UP1 + 60, z), -90, 40, 92) for z in (-60, 90)]; rainy(b, (330, UP1 + 60, 219), 180, 44, 92);
    b.flat((300, UP1 + 1, -70), (190, 0, 0), (0, 0, 190), 'rug', dens=1.2, wear=.4, cols=('#24382c', '#7a6a3c', '#4a2028', '#8c805c')); glow(b, (400, UP1 + 150, 20), WARM, 240, 1.5 if awake else .75); [web(b, *q) for q in ((240, UP1 + 196, 214, 70, 180), (540, UP1 + 196, -194, 80, 0))]
    # ---- the passage, the blue bed, the lady
    [rainy(b, (x, UP1 + 56, 219), 180, 34, 84, .9) for x in (-476, -330)]; b.flat((-552, UP1 + .9, 160), (336, 0, 0), (0, 0, 36), 'cloth', cols=('#4a1822',), dirt=.8); glow(b, (-386, UP1 + 140, 180), WARM if awake else MOON, 170, 1.2 if awake else .6); [picture(b, (x, UP1 + 80, 137), 0, 34, 44, seed=41 + i) for i, x in enumerate((-250, -386, -524))]; pale(b, (-559, UP1 + 72, 178), 90, 34, 46)
    upstairs(b, UP1, lambda: bed(b, -272, -6, 0, ('#1c3a94', '#3a60b4'), WOOD)); b.flat((-366, UP1 + 1, 40), (90, 0, 0), (0, 0, 70), 'rug', dens=1.4, wear=.4, cols=('#28405c', '#8890a0', '#5a3038', '#a8a088')); glow(b, (-320, UP1 + 130, 40), WARM if awake else MOON, 170, 1.3 if awake else .6)
    b.flat((-530, UP1 + 1, -20), (110, 0, 0), (0, 0, 110), 'rug', dens=1.4, wear=.2, cols=('#5c1c40', '#c09858', '#2c2034', '#d8b8a8')); rainy(b, (-559, UP1 + 60, 30), 90, 36, 84); lantern(b, (-476, UP1 + 200, 34), 40, 1.1, '#ffb0a0', 170); glow(b, (-476, UP1 + 120, 30), (1., .62, .50), 170, 1.)
    # ---- the nursery, and the tower
    [rainy(b, (x, UP2 + 50, 219), 180, 40, 70, 1.1) for x in (300, 460)]; b.flat((300, UP2 + 1, 40), (170, 0, 0), (0, 0, 120), 'rug', dens=1.2, wear=.4, cols=('#6a3a30', '#c0a860', '#3a5a58', '#d0c098')); dollhouse(b, 500, UP2, 20, -50, awake); glow(b, (386, UP2 + 120, 100), WARM if awake else MOON, 230, 1.3 if awake else .8); [web(b, *q) for q in ((540, UP2 + 152, 214, 60, 180), (240, UP2 + 152, -4, 60, 0))]
    b.disc((330, UP2 + 14, -116), (0, 1, 0), 62, 'planks', solid='wood', sides=16, pal='rot', along='u', wide=15.); b.turned([(62, UP2 + 14), (62, UP2)], 'planks', 16, (330, -116), pal=WOOD, solid='wall'); big(b, (459, UP2 + 40, -111), -90, 120, 130); glow(b, (400, UP2 + 130, -110), MOON, 230, 1.5)
    # ---- the attic: a floor with a piece out of it, and the roof
    x0, x1, z0, z1 = HOLE; X0, X1, Z0, Z1 = -560, -212, -200, 220; R = [[(0, 0), (X1 - X0, 0), (X1 - X0, z0 - Z0), (0, z0 - Z0)], [(0, z0 - Z0), (x0 - X0, z0 - Z0), (x0 - X0, z1 - Z0), (0, z1 - Z0)], [(x1 - X0, z0 - Z0), (X1 - X0, z0 - Z0), (X1 - X0, z1 - Z0), (x1 - X0, z1 - Z0)], [(0, z1 - Z0), (X1 - X0, z1 - Z0), (X1 - X0, Z1 - Z0), (0, Z1 - Z0)]]
    b.flat((X0, UP2, Z0), (X1 - X0, 0, 0), (0, 0, Z1 - Z0), 'planks', R, solid='wood', along='u', wide=18., pal='rot', gap=2.2); b.flat((X0, UP2 - SLAB, -72), (X1 - X0, 0, 0), (0, 0, -128), 'planks', [[(a, -72 - Z0 - c) for a, c in reversed(q)] for q in ([(0, 0), (X1 - X0, 0), (X1 - X0, z0 - Z0), (0, z0 - Z0)], R[1], R[2], [(0, z1 - Z0), (X1 - X0, z1 - Z0), (X1 - X0, 128), (0, 128)])], solid='wall_nograb', along='v', pal=WOOD, wide=17.)
    for p, q in (((x0, z1), (x0, z0)), ((x0, z0), (x1, z0)), ((x1, z0), (x1, z1)), ((x1, z1), (x0, z1))): b.wall(p, q, UP2 - SLAB, UP2, 'planks', pal=WOOD, along='u', wide=9.)
    [b.beam((x0 - 4, UP2 - 2, z), (x0 + g.uniform(8, 40), UP2 - 4 - g.uniform(0, 5), z + g.uniform(-3, 3)), 15, 4, (0, 1, 0), pal=OLD) for z in np.arange(z0 + 9, z1, 18)]; [b.beam((x1 + 4, UP2 - 2, z), (x1 - g.uniform(8, 34), UP2 - 4 - g.uniform(0, 5), z + g.uniform(-3, 3)), 15, 4, (0, 1, 0), pal=OLD) for z in np.arange(z0 + 9, z1, 18)]
    b.four((-340, 600, 220), (-340, 600, -200), (-562, 500, -200), (-562, 500, 220), 'planks', pal=OLD, along='u', wide=15., solid='wall_nograb'); b.flat((-340, 600, 220), (128, 0, 0), (0, 0, -420), 'planks', pal=OLD, along='v', solid='wall_nograb'); [b.beam((-340, 594, z), (-556, 496, z), 9, 12, (0, 1, 0), pal=WOOD) or b.beam((-340, 594, z), (-212, 594, z), 9, 12, (0, 1, 0), pal=WOOD, ends=(0, 0)) for z in (-140, -60, 20, 100, 180)]
    [rainy(b, (-386, UP2 + 40, 219), 180, 50, 70, 1.3)]; rainy(b, (-300, UP2 + 50, -199), 0, 44, 70, 1.2); glow(b, (-380, UP2 + 90, 60), MOON, 240, .8); [web(b, *q) for q in ((-230, UP2 + 150, 214, 90, 180), (-300, UP2 + 154, 100, 70, 20), (-520, UP2 + 76, 180, 60, 60), (-420, UP2 + 120, -60, 80, 0), (-216, UP2 + 150, -120, 90, -90))]
    # ---- under the house. First the steps
    slab(b, -76, -12, -460, -396, 0., t=14); st = ('slabstone', dict(pal='tomb'))
    down_(b, (-76, 0, -428), -90, 220, 128, 64, 12); slab(b, -360, -296, -460, -396, -128., t=72); down_(b, (-328, -128, -396), 0, 108, 72, 64, 7); b.flat((-76, 0, -396), (64, 0, 0), (0, -200, 0), 'rubble', solid='wall_nograb', pal='tomb'); rail(b, (-76, -396), (-12, -396), 0.); lantern(b, (-328, 70, -428), 60, 1.1, '#c8b070', 190); glow(b, (-120, 100, -330), (.42, .44, .40), 180, .9)
    # the wine cellar
    [(b.tube([(x, DOWN + 178, z), (x, DOWN, z)], [22, 22], 'rubble', 10, pal='tomb', solid='wall_nograb'), b.beam((x, DOWN + 170, z), (x, DOWN + 158, z), 60, 60, (0, 0, 1), 'slabstone', end='slabstone', pal='tomb')) for x in (-440, -330) for z in (-60, 90)]; lantern(b, (-386, DOWN + 172, 20), 34, 1.2, '#ffb050', 230); glow(b, (-500, DOWN + 90, 160), (.30, .38, .36), 150, .8); glow(b, (-260, DOWN + 90, -150), (.30, .38, .36), 150, .8); [web(b, *q) for q in ((-530, DOWN + 172, -194, 80, 0), (-240, DOWN + 172, 214, 80, 180))]
    # the old man's room, and what he keeps in it
    bars_(b, CAGE, -130, 200, DOWN, 178, GATE[2:]); [b.flat((x, DOWN + y, -128.6), (86, 0, 0), (0, -26, 0), 'tally', wear=0, dens=1.6) for x in (-186, -92, 0) for y in (128, 96, 64) if (x, y) != (0, 128)]; [b.flat((x, DOWN + y, 198.6), (-86, 0, 0), (0, -26, 0), 'tally', wear=0, dens=1.6) for x in (76, -20, -110) for y in (128, 96, 64)]; [b.flat((-198.6, DOWN + y, z), (0, 0, -80), (0, -26, 0), 'tally', wear=0, dens=1.6) for z in (194, -40) for y in (128, 96, 64)]
    b.flat((-150, DOWN + 1, -60), (170, 0, 0), (0, 0, 130), 'rug', dens=1.2, wear=.7, cols=('#3a1c20', '#6c5c38', '#28303c', '#7c7258')); glow(b, (-60, DOWN + 60, 20), WARM, 170, 1.35); wick(b, 30, DOWN + 27, -64, 1.1, True); b.lamps[-1] = (b.lamps[-1][0], b.lamps[-1][1] * 2.2, 170, True)
    [(b.disc((172, DOWN + y, 40), (0, 1, 0), r, 'slabstone', sides=12, solid='stone', pal='tomb'), b.turned([(r, DOWN + y), (r + 1, DOWN)], 'slabstone', 12, (172, 40), pal='tomb', solid='wall')) for r, y in ((74, 9), (56, 18))]; glow(b, (172, DOWN + 130, 40), (.36, .56, .66), 150, 1.6); b.disc((172, DOWN + 177, 40), (0, -1, 0), 26, ('pane', dict(col='#7ca0b4', bright=.9)), sides=12, wear=0); b.tube([(172 + np.sin(a) * 28, DOWN + 176, 40 + np.cos(a) * 28) for a in np.linspace(0, 2 * np.pi, 15)], 5, 'slabstone', 7, up=(0, 1, 0), pal='tomb')
    # doors that somebody left open, for good
    awake and leftover(b); leaf(b, 218, 0, 92, 0, 60, 108); leaf(b, 218, UP1, 92, 8, 60, 108); leaf(b, 120, 0, -218, 100, 56, 100); leaf(b, 218, UP2, 140, -4, 56, 100); leaf(b, -218, UP2, 156, 180, 52, 100)
    L = sorted(range(len(b.lamps)), key=lambda i: -b.lamps[i][2] * float(np.max(b.lamps[i][1]))); keep = []      # a place holds some thirty that shine on people: the strongest, not two in one spot
    for i in L:
        if len(keep) < 26 and all(np.linalg.norm(b.lamps[i][0] - b.lamps[j][0]) > 120 for j in keep): keep.append(i)
    b.lamps = [(p, c, r, i in keep) for i, (p, c, r, t) in enumerate(b.lamps)]; return b
def down_(b, at, turn, L, drop, w, n):
    """stone steps down along +z before it's turned"""
    b.frame(at, turn); r, d = drop / n, L / n
    for i in range(n): b.flat((-w / 2, -i * r - r, i * d), (w, 0, 0), (0, 0, d), 'slabstone', pal='tomb'); b.flat((-w / 2, -i * r, i * d), (w, 0, 0), (0, -r, 0), 'slabstone', pal='tomb')
    b.four((-w / 2, 0, -d / 2), (w / 2, 0, -d / 2), (w / 2, -drop, L - d / 2), (-w / 2, -drop, L - d / 2), 'slabstone', draw=False, solid='stone')
    low = DOWN - at[1]
    for s in (-1, 1): b.flat((s * w / 2, 0, L if s > 0 else 0), (0, 0, -L * s), (0, low, 0), 'rubble', [[(0, drop) if s > 0 else (0, 0), (L, 0) if s > 0 else (L, drop), (L, -low), (0, -low)]] , solid='wall_nograb', pal='tomb')
    return b.frame()
def upstairs(b, y, f):
    """what's made for the ground floor, y higher"""
    n, m, l = len(b.charts), len(b.boxes), len(b.lamps); f(); up_ = vec(0, y, 0); b.charts[n:] = [c.moved(np.eye(3), up_) for c in b.charts[n:]]; b.boxes[m:] = [(P + up_, s) for P, s in b.boxes[m:]]; b.lamps[l:] = [(p + up_, c, r, t) for p, c, r, t in b.lamps[l:]]; return b
def is_flame(c): return (c.skin[0] if isinstance(c.skin, tuple) else c.skin) in ('flame', 'ember')
def cold(b, f):
    """made without a light in it"""
    n, l = len(b.charts), len(b.lamps); f(); b.charts[n:] = [c for c in b.charts[n:] if not is_flame(c)]; del b.lamps[l:]; return b
def big(b, at, turn, w, h):
    """a window as wide as the room, for looking up out of a hole"""
    b.frame(at, turn); b.flat((-w / 2, h, .8), (w, 0, 0), (0, -h, 0), ('pane', dict(col='#8098b0', bright=.95)), wear=0, dens=1.4); framed(b, w, h, thick=8, pal=WOOD, sill=8); [b.beam((x, h, 3), (x, 0, 3), 3.4, 4, (0, 0, 1), pal=WOOD) for x in (-w / 6, w / 6)]; [b.beam((-w / 2, y, 3), (w / 2, y, 3), 3.4, 4, pal=WOOD) for y in (h / 3, h * 2 / 3)]; b.frame(); return b
def dollhouse(b, x, y, z, turn, awake):
    """this house, cut open: three storeys, and under them a very small cage"""
    b.frame((x, y, z), turn); [b.beam((sx * 21, 20, sz * 9), (sx * 21, 0, sz * 9), 4, pal=WOOD) for sx in (-1, 1) for sz in (-1, 1)]; b.beam((-29, 20, 0), (29, 20, 0), 32, 3.4, pal=WOOD, solid='wood'); yy = [22, 38, 54, 70, 85]; C = lambda c, *q: ('cloth', dict(cols=(c, *q), wide=2.)); W, D = 24, 12
    pal = (('#8a8474', '#7c7666'), ('#a04a44', '#8c3c3a'), ('#5a78a8', '#4c6a9a'), ('#b0a060', '#a29254'))
    for i in range(4):          # a storey: its floor, and two rooms with paper on their walls
        lo, hi = yy[i], yy[i + 1] - 1.2; b.beam((-W, lo - .6, 0), (W, lo - .6, 0), 2 * D, 1.2, (0, 1, 0), pal='pale'); b.flat((-W, hi, -D + .8), (2 * W, 0, 0), (0, lo - hi, 0), C(*pal[i]), dens=2.); b.flat((-W + .9, hi, D), (0, 0, -2 * D), (0, lo - hi, 0), C(*pal[i]), dens=2.); b.flat((W - .9, hi, -D), (0, 0, 2 * D), (0, lo - hi, 0), C(*pal[i]), dens=2.)
        x_ = (2, 4, -3, 0)[i]; b.beam((x_, hi, -1), (x_, lo, -1), 2 * D - 3, 1.2, (1, 0, 0), pal='pale')
    [b.beam((s * (W + .5), 85, 0), (s * (W + .5), 21, 0), 2 * D + 1, 1.8, (1, 0, 0), pal='pale') for s in (-1, 1)]; b.beam((-W, 84.6, 0), (W, 84.6, 0), 2 * D, 1.2, (0, 1, 0), pal='pale'); b.wall((W + 1, -D - .4), (-W - 1, -D - .4), 21, 85, 'planks', solid=None, pal='pale', wide=6.); b.beam((-W, 53, -D), (W, 53, -D), 1, 64, (0, 0, 1), pal='pale')
    [b.beam((s * (W + 5), 83, 0), (0, 104, 0), 2 * D + 6, 1.8, (0, 1, 0), ('shingles', dict(pal='bark', row=5., wide=4.)), end='timber') for s in (-1, 1)]; b.flat((-W, 104, D - 1), (2 * W, 0, 0), (0, -19, 0), 'planks', [[(1, 19), (W, 1), (2 * W - 1, 19)]], pal='pale', wide=4.)
    # who lives in it: a stair and a clock, a table, a bed with a blue blanket, a cradle; and below, bars
    [b.beam((-20 + i * 3, 39.4 + i * 1.9, -5), (-20 + i * 3, 38, -5), 3, 7, (0, 0, 1), pal='oak') for i in range(6)]; b.beam((-2, 50, -8), (-2, 38, -8), 3.6, 3, (0, 0, 1), pal='oak'); b.disc((-2, 47.6, -6.3), (0, 0, 1), 1.5, C('#e8e0c8'), sides=9, up=(0, 1, 0)); b.beam((9, 43.4, 0), (20, 43.4, 0), 7, 1.2, pal='oak'); [b.beam((x_, 43, z_), (x_, 38, z_), 1.2, pal='oak') for x_ in (10, 19) for z_ in (-2.6, 2.6)]
    b.beam((-19, 57, -2), (-8, 57, -2), 8, 4, (0, 1, 0), C('#2c4ca8', '#4a6cc0'), end=C('#2c4ca8')); b.beam((-20.4, 59.4, -2), (-17, 59.4, -2), 7, 1.8, (0, 1, 0), C('#e8e0cc'), end=C('#e8e0cc')); b.beam((-21.4, 61.5, -2), (-21.4, 54, -2), 9, 1.2, (1, 0, 0), pal='oak'); [b.beam((3 + i * 5.4, 66, -8), (3 + i * 5.4, 54, -8), 4.6, 4, (0, 0, 1), C(c)) for i, c in enumerate(('#6a3c24', '#3c5a34', '#6a5a2c', '#5a2c3c'))]
    b.beam((-16, 73, 0), (-7, 73, 0), 5, 4, (0, 1, 0), pal='red'); b.tube([(12, 70, 0), (12, 76, 0), (17, 80, 2)], [1.2, 1.2, 1.6], 'iron', 7); [b.tube([(6.6 + i * 2.6, 37, 6), (6.6 + i * 2.6, 22, 6)], .5, 'black', 5) for i in range(7)]; b.beam((13, 24.8, -3), (19, 24.8, -3), 4, 3.6, (0, 1, 0), pal='oak'); [b.beam((-20 + i * 6, 27, -7), (-20 + i * 6, 22, -7), 5, 5, (0, 0, 1), pal='bark') for i in range(3)]
    b.box(-28, 0, -15, 28, 85, 15); b.lamp((0, 66, 30), WARM if awake else MOON, 46, 1.0 if awake else .7, False); return b.frame()
# ---------------------------------------------------------------- what stands in it: what, where, turned
def furniture(awake):
    F = []; put = lambda n, x, z, t=0, y=0.: F.append((n, (x, y, z), t))
    for i in range(8): s, zz = (-1, 1)[i % 2], 10 - 75 + 50 * (i // 2); put('highchair', DINE + s * 60, zz, -90 * s + (24 if i == 3 and not awake else 0))
    put('highchair', DINE, -120, 0); put('highchair', DINE, 140, 180); put('dresser', 560, -186, 0); put('candelabra', 232, 200, 160)
    put('stove', 304, -436, 0); put('kitchentable', 214, -312, 0); put('sink', 334, -292, -90); put('barrel_', 26, -240, 10); put('sacks', 28, -290, 80); put('buckets', 172, -238, 20); put('hooks', 60, -456, 0, 76); put('wallshelf', 2, -330, 90, 70); put('strawchair', 214, -276, 180); put('churn', 340, -230, -120)
    put('harp', -500, -40, 60); put('stool3', -478, -14, 0); put('candelabra', -236, -56, -60); put('buckets', -372, -128, 10); put('buckets', -414, -112, 70); put('settee', -386, 176, 180)
    for x in (252, 324, 396, 468, 526): put('bookcase', x, -188, 0, UP1)
    for z in (-120, 10, 160): put('lowcase' if z == 10 else 'bookcase', 550 if z == 10 else 549, z if z != 10 else 16, -90, UP1)
    for x in (400, 470): put('bookcase', x, 209, 180, UP1)
    put('desk', 392, 30, 180, UP1); put('stool3', 392, 0, 0, UP1); put('globe', 300, 120, 30, UP1); put('lectern', 300, -110, 30, UP1); put('candelabra', 460, 70, -40, UP1); put('armchair', 500, 130, -130, UP1)
    put('drawers', -350, -46, 0, UP1); put('stool3', -236, 66, 0, UP1); put('mirror', -364, 100, 130, UP1)
    put('wardrobe', -430, -42, 0, UP1); put('vanity', -540, -30, 60, UP1); put('armchair', -532, 96, 140, UP1); put('screen', -414, 90, -110, UP1)
    put('cradle', 250, 190, 160, UP2); put('trunk', 540, 130, -90, UP2); put('stool3', 330, 90, 0, UP2); put('rockinghorse', 372, 160, 200, UP2); put('lowcase', 420, 0, 0, UP2); put('telescope', 330, -116, 118, UP2 + 14); put('globe', 250, -60, 0, UP2); put('crate_', 430, -44, 30, UP2)
    for x, z, t, n in ((-250, -40, -80, 'trunk'), (-256, 20, -100, 'crate_'), (-244, 66, -70, 'trunk'), (-520, 60, 70, 'trunk'), (-516, 130, 95, 'crate_'), (-330, 190, 170, 'rockingchair'), (-460, 190, 160, 'mirror'), (-300, -30, 30, 'birdcage'), (-420, 60, 10, 'lutestand'), (-530, -20, 80, 'screen')): put(n, x, z, t, UP2)
    for z in (-140, -70, 0, 130, 196): put('winerack', -546, z, 90, DOWN)
    for x in (-500, -430, -360): put('keg', x, 192, 180, DOWN)
    for x, z in ((-240, -170), (-268, -140), (-232, -132)): put('barrel_', x, z, x, DOWN)
    put('crate_', -240, 190, 20, DOWN); put('crate_', -250, 140, 60, DOWN); put('winerack', -440, -186, 0, DOWN); put('winerack', -510, -186, 0, DOWN)
    put('highchair', CHAIR[0], CHAIR[1], CHAIR[2], DOWN); put('teatable', 30, -64, 0, DOWN); put('bedroll', -150, 150, 90, DOWN); put('buckets', -176, -100, 40, DOWN); return F
def lit(x, y, z):
    """whether somebody still burns a light there: Quill, Marrow, the lady and the old man"""
    return (y == UP1 and x > 212) or (y == 0 and z < -212) or (y == UP1 and x < -392 and z < 124) or (y < 0 and x > -200)
def snuffed(b): b.charts = [c for c in b.charts if not is_flame(c)]; b.lamps = []; return b
