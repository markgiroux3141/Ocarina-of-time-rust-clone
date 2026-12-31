"""What's behind the eight doors of the Winding that open (winding.INSIDE). As in the original, an inside is a place of its own, and somewhat larger than its house.
Rooms for people twice as heavy as they're tall: block and plate, low light, a fire in every one of them. The door is the Tor's own (dwell.entrance), seen from both sides.
python workshop/make.py hold hearth"""
from build import *
from where import SHOP
sys.path.append(os.path.join(SHOP, 'concepts'))
from concepts.heights import Build, vec, yaw, block, ladder, noise, tusk
from buildings.site import Site
import paints, dwell
import winding as W
from buildings import form
form.DENS = 1.3          # rooms are small, and seen from near
import demon
from dwell import COAL, BURNT, ASH, SLAG, CAP, CAP2, PLATE, OLD, IRON, K, PITCH, T, chain, lantern, brazier, prop, heap, cloth, window, pipe, spikes, glow_, entrance, fires
S_ = dict(solid='wall_nograb'); FLAG = ('slabfloor', dict(pal='slag')); FLAG2 = ('slabfloor', dict(pal='burnt')); HIDE = ('hide', dict(s=3)); ROCK = ('crag', dict(pal='dark')); GRATE = ('grille', dict(gap=11., bright=1.))
BRICK = ('ashlar', dict(pal='burnt', row=22., wide=44.))
def start(seed):
    b = Build(seed); b.stacks, b.turns, b.ways, b.gaps = [], [], [], []
    def leaf(w, p, to, e): w.charts = [c.moved(b.M, vec(0, 0, 0)) for c in w.charts]; b.mover(f'leaf{"_ab"[e]}', w, p, 'leaf', **{'side': e, 'with': 'door_door', 'shuts': 150})          # a mover doesn't turn with its frame
    b.leaf = leaf; return b
def shell(b, W_, D, H, wl=COAL, floor=FLAG, ceil=ROCK, door=0., size=(68, 110), piers=(), foot=CAP):
    """four walls, W_ and D half as far as they're apart; the way out in the wall to +z"""
    for p, q in (((-W_, -D), (W_, -D)), ((W_, -D), (W_, D)), ((W_, D), (-W_, D)), ((-W_, D), (-W_, -D))): b.wall(p, q, 0, H, wl, **S_, dens=.9)
    b.flat((-W_, 0, -D), (2 * W_, 0, 0), (0, 0, 2 * D), floor, solid='stone', wear=.6); ceil and b.flat((-W_, H, D), (2 * W_, 0, 0), (0, 0, -2 * D), ceil, solid='wall_nograb', dens=.7, wear=0)
    for x in (-W_, W_):
        for z in (-D, D): b.beam((x, H, z), (x, 0, z), 40, 40, (0, 0, 1), CAP, end=CAP, **K)
    for (p, q) in (((-W_, -D + 4), (W_, -D + 4)), ((W_ - 4, -D), (W_ - 4, D)), ((-W_ + 4, D), (-W_ + 4, -D))): b.beam((p[0], 9, p[1]), (q[0], 9, q[1]), 12, 18, (0, 1, 0), foot, end=foot, **K); b.beam((p[0], H - 12, p[1]), (q[0], H - 12, q[1]), 18, 24, (0, 1, 0), foot, end=foot, **K)
    for z in piers:
        b.beam((-W_, H - 14, z), (W_, H - 14, z), 34, 28, (0, 1, 0), CAP2, end=CAP2, **K)
        for s in (-1, 1): b.beam((s * (W_ - 9), H - 20, z), (s * (W_ - 9), 0, z), 30, 26, (0, 0, 1), CAP, end=CAP, **K); b.beam((s * (W_ - 12), H - 62, z), (s * (W_ - 56), H - 28, z), 20, 18, (0, 0, 1), CAP, end=CAP, **K); b.box(min(s * W_, s * (W_ - 24)), 0, z - 15, max(s * W_, s * (W_ - 24)), H, z + 15)
    way(b, door, D, size); return b
def way(b, x, z, size=(68, 110)): b.frame((x, 0, z), 180); entrance(b, 0, 0, 0, *size, 'door'); b.out = b.w((0, 0, 0)), b.M @ vec(0, 0, 1); return b.frame()
def arch(b, x, z, turn, skin, name, to, w=74, h=112):
    """a way out without a door: stone round it, and what's behind it painted"""
    b.frame((x, 0, z), turn); [(b.beam((s * (w / 2 + 10), h, 6), (s * (w / 2 + 10), 0, 6), 24, 30, (0, 0, 1), CAP, end=CAP, **K), b.box(min(s * w / 2, s * (w / 2 + 24)), 0, 0, max(s * w / 2, s * (w / 2 + 24)), h + 30, 24)) for s in (-1, 1)]; b.beam((-w / 2 - 28, h + 13, 8), (w / 2 + 28, h + 13, 8), 38, 26, (0, 1, 0), CAP2, end=CAP, **K); b.flat((-w / 2, h, 3), (w, 0, 0), (0, -h, 0), skin, wear=0, dens=.9); b.gaps.append((name, b.w((0, 0, 0)), b.M @ vec(0, 0, 1), (w, h), to)); return b.frame()
def furnace(b, x, z, turn=0., w=120, H=200, h=62, power=1.9):
    """a fireplace big enough to live in. Its back at z; it looks to +z before it's turned"""
    b.frame((x, 0, z), turn); d = 46; i = w / 2 - 20
    for s in (-1, 1): b.beam((s * (w / 2 - 10), h, d / 2), (s * (w / 2 - 10), 0, d / 2), 20, d, (0, 0, 1), BRICK, end=CAP, **K); b.beam((s * (w / 2 - 6), h + 2, d + 2), (s * (w / 2 - 6), 0, d + 2), 13, 9, (0, 0, 1), CAP, end=CAP, **K)
    b.beam((-w / 2 - 12, h + 12, d / 2 + 5), (w / 2 + 12, h + 12, d / 2 + 5), d + 14, 25, (0, 1, 0), CAP, end=CAP, **K); b.four((-w * .3, H, 26), (w * .3, H, 26), (w * .46, h + 24, d), (-w * .46, h + 24, d), PLATE, **K); [b.four(*(P if s > 0 else P[::-1]), PLATE, two=True, **K) for s in (-1, 1) for P in [[(s * w * .3, H, 26), (s * w * .3, H, 0), (s * w * .46, h + 24, 0), (s * w * .46, h + 24, d)]]]
    b.flat((-i, h, 10), (2 * i, 0, 0), (0, -h, 0), 'hearth', wear=0); b.beam((-w / 2 - 6, 4, d / 2 + 14), (w / 2 + 6, 4, d / 2 + 14), d + 34, 8, (0, 1, 0), CAP, end=CAP, **K); heap(b, 0, 26, i * .8, 9, ('coal', dict(live=.9)), 8, 4); [fires(b, xx, 13, 26, k) for xx, k in ((-i * .45, .95), (i * .45, .85), (0, 1.15))]; b.lamp((0, 40, d + 34), (1., .46, .15), 210, power); glow_(b, (0, 18, d + 70), 110, .8); b.box(-w / 2, 0, 0, w / 2, H, d); return b.frame()
def bench(b, x, z, turn=0., w=70, d=30, h=22, skin=CAP): b.frame((x, 0, z), turn); b.beam((-w / 2, h - 5, 0), (w / 2, h - 5, 0), d, 10, (0, 1, 0), skin, end=skin, **K); [b.beam((s * (w / 2 - 12), h - 9, 0), (s * (w / 2 - 12), 0, 0), 16, d - 8, (0, 0, 1), COAL, end=COAL, **K) for s in (-1, 1)]; b.box(-w / 2, 0, -d / 2, w / 2, h, d / 2, 'stone'); return b.frame()
def bed(b, x, z, turn=0., w=74, L=128, h=20, k=0, box=True, y=0.):
    """a slab, a hide, and a rock for the head"""
    b.frame((x, y, z), turn); b.beam((0, h - 7, -L / 2), (0, h - 7, L / 2), w, 14, (0, 1, 0), CAP, end=CAP, **K); [b.beam((0, h - 13, e * L * .34), (0, 0, e * L * .34), w - 14, 20, (0, 0, 1), COAL, end=COAL, **K) for e in ((-1, 1) if y == 0 else ())]
    b.patch(lambda u, v: np.stack([(u - .5) * (w + 14), h + 4.5 - 15 * np.abs(2 * u - 1) ** 9 + 1.6 * np.sin(v * 8 + 5 * u + k), -L * .18 + v * L * .62], -1), (w + 14, L * .62), ('hide', dict(s=3 + k)), 11, 7, two=True, wear=.3); b.turned([(.1, h + 13), (12, h + 11), (17, h + 5), (15, h - 1)], CAP2, 8, (0, -L * .36), rough=lambda P: 1.6 * noise(P, 12, 2, 7 + k)); box and b.box(-w / 2, 0, -L / 2, w / 2, h, L / 2, 'stone'); return b.frame()
def table(b, x, z, turn=0., w=130, d=62, h=36):
    b.frame((x, 0, z), turn); b.beam((-w / 2, h - 5, 0), (w / 2, h - 5, 0), d, 10, (0, 1, 0), CAP, end=CAP, **K); [b.beam((s * w * .32, h - 9, 0), (s * w * .32, 0, 0), 24, d - 18, (0, 0, 1), COAL, end=COAL, **K) for s in (-1, 1)]; b.box(-w / 2, 0, -d / 2, w / 2, h, d / 2, 'stone'); return b.frame()
def bowl(b, x, y, z, r=11, what=None): b.turned([(r * .9, y + r * .62), (r, y + r * .66), (r * .72, y + r * .2), (r * .4, y)], OLD, 9, (x, z), dens=.9); b.disc((x, y + r * .5, z), (0, 1, 0), r * .88, what or 'coal', sides=9, wear=0); return b
def shelf(b, x, y, z, turn=0., w=110, d=30, what='ingots', seed=1):
    """a plate on two brackets, full"""
    b.frame((x, 0, z), turn); r = np.random.default_rng(seed); b.beam((-w / 2, y - 3, d / 2), (w / 2, y - 3, d / 2), d, 6, (0, 1, 0), PLATE, end=OLD, **K); [b.beam((s * w * .38, y - 24, 2), (s * w * .38, y - 5, d - 6), 6, skin=OLD, **K) for s in (-1, 1)]; q = -w / 2 + 14
    while q < w / 2 - 10:
        if what == 'ingots': n = int(r.integers(1, 4)); [b.beam((q - 10 + 3 * (j % 2), y + 4 + 8 * j, d / 2 - 1), (q + 10 - 3 * (j % 2), y + 4 + 8 * j, d / 2 - 1), 13, 7.4, (0, 1, 0), ('metal', dict(pal=('steel', 'brass', 'copper')[int(r.integers(3))], rust=.4)), end=OLD, dens=.9) for j in range(n)]; q += 27
        elif what == 'pots': k = r.uniform(.7, 1.15); b.turned([(5 * k, y + 22 * k), (7 * k, y + 23 * k), (5.4 * k, y + 18 * k), (10 * k, y + 11 * k), (8 * k, y + 2), (6 * k, y)], IRON if r.random() < .5 else 'clay', 9, (q, d / 2), dens=.9); q += 25
        else: k = r.uniform(.7, 1.2); b.turned([(.1, y + 13 * k), (7 * k, y + 11 * k), (10 * k, y + 5 * k), (8 * k, y)], what if isinstance(what, tuple) else CAP2, 7, (q, d / 2), rough=lambda P: 2. * noise(P, 9, 2, 5), dens=.9); q += 24
    return b.frame()
def hang(b, x, H, z, y, what='hook'):
    chain(b, (x, H, z), (x, y + 26, z), 8)
    if what == 'pan': b.turned([(15, y + 22), (17, y + 22), (15, y + 12), (9, y + 9)], IRON, 10, (x, z), dens=.9)
    elif what == 'meat': b.tube([(x, y + 27, z), (x + 1, y + 16, z), (x, y, z), (x - 1, y - 12, z)], [2, 9, 12, 4], ('hide', dict(s=1)), 8, up=(0, 0, 1), dens=.8)
    elif what == 'ingot': b.beam((x - 15, y + 18, z), (x + 15, y + 18, z), 15, 13, (0, 1, 0), ('metal', dict(pal='steel', rust=.6)), end=OLD, **K)
    else: b.tube([(x, y + 27, z), (x, y + 16, z), (x + 9, y + 6, z), (x, y - 2, z), (x - 9, y + 4, z)], [2.4, 3, 3.4, 3, .6], OLD, 6, up=(0, 0, 1), dens=.9)
    return b
def O(b, name, x, z, turn=0., k=1.4, box=None, y=0., dens=.8):
    prop(b, name, (x, y, z), turn, k, dens)
    if box: w, d, h = box; b.box(x - w, 0, z - d, x + w, h, z + d, 'wood')
    return b
def glowfloor(b, x0, z0, x1, z1, y=.8):
    """a grate, and somebody's fire under it"""
    b.flat((x0, y, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), ('grille', dict(gap=13., bright=.95)), wear=0); [b.beam(p, q, 9, 5, (0, 1, 0), OLD, end=OLD, **K) for p, q in (((x0, 1, z0), (x1, 1, z0)), ((x0, 1, z1), (x1, 1, z1)), ((x0, 1, z0), (x0, 1, z1)), ((x1, 1, z0), (x1, 1, z1)))]; return glow_(b, ((x0 + x1) / 2, 30, (z0 + z1) / 2), max(x1 - x0, z1 - z0) * .9, 1.4)
def gear(r, n=14, w=22, spokes=6, skin=OLD):
    """a wheel with teeth, about its middle, in the plane of x and y"""
    g = Build(3); a = np.linspace(0, 2 * np.pi, 2 * n + 1); p = lambda t, q, z=0.: vec(np.cos(t) * q, np.sin(t) * q, z)
    for z in (-1, 1): g.patch(lambda u, v, z=z: np.stack([np.cos(6.2832 * u * -z) * (r * (.72 + .22 * v)), np.sin(6.2832 * u * -z) * (r * (.72 + .22 * v)), 0 * u + z * w / 2], -1), (6 * r, r * .22), PLATE, 2 * n, 1, dens=.5); g.disc((0, 0, z * w * .7), (0, 0, z), r * .20, OLD, up=(0, 1, 0), **K)
    g.patch(lambda u, v: np.stack([np.cos(6.2832 * u) * r * .94, np.sin(6.2832 * u) * r * .94, (v - .5) * w], -1), (6 * r, w), OLD, 2 * n, 1, dens=.5); g.patch(lambda u, v: np.stack([np.cos(-6.2832 * u) * r * .72, np.sin(-6.2832 * u) * r * .72, (v - .5) * w], -1), (5 * r, w), OLD, 2 * n, 1, dens=.5)
    [g.beam(p(t, r * .92), p(t, r * 1.08), w, 6.2832 * r / n * .46, p(t + 1.5708, 1), OLD, end=OLD, **K) for t in a[:-1:2]]; [g.beam(p(t, r * .1), p(t, r * .75), w * .55, r * .13, p(t + 1.5708, 1), PLATE, end=OLD, **K) for t in np.arange(spokes) * 2 * np.pi / spokes]; g.tube([(0, 0, -w * .7), (0, 0, w * .7)], r * .20, OLD, 10, dens=.6); return g
# ---------------------------------------------------------------- the eight
def hearth():
    """a family's one room"""
    b = start(11); shell(b, 235, 180, 205, COAL, FLAG, door=60, piers=(-60, 70)); furnace(b, -60, -180, 0, 140, 205, 70); bed(b, 190, -110, -90, 80, 130, k=1); bed(b, 194, 0, -90, 66, 104, 18, k=2); bed(b, -192, 128, 90, 44, 66, 12, k=3)
    table(b, -86, 34, 6); bench(b, -86, 92, 6, 96); bench(b, -86, -24, 6, 96); [bowl(b, x, 36, z, 11, w) for x, z, w in ((-120, 24, 'coal'), (-60, 44, 'coal'), (-88, 30, 'ember'))]; b.beam((-40, 41, 22), (-22, 41, 30), 9, 9, (0, 1, 0), COAL, end=COAL, **K)
    shelf(b, 80, 96, -179, 0, 120, 30, 'pots', 3); shelf(b, 80, 142, -179, 0, 120, 26, ('coal', {}), 4); O(b, 'cauldron', 40, -132, 0, 1.35, (24, 24, 34)); O(b, 'sacks', 140, -152, 20, 1.3, (26, 16, 30)); [hang(b, x, 178, -60, 104 - 8 * i, 'pan' if i % 2 else 'meat') for i, x in enumerate((-24, 8, 38, 68))]
    b.frame((-234, 0, -40), 90); cloth(b, 0, 164, 2, 60, 120, '#4a1c10'); b.frame(); b.patch(lambda u, v: np.stack([-140 + 116 * u, 1.2 + .5 * np.sin(9 * u) * np.sin(7 * v), 100 + 66 * v], -1), (116, 66), ('hide', dict(s=6)), 6, 4, wear=.4)
    heap(b, -196, -140, 30, 26, 'coal', 0, 5); lantern(b, (130, 178, 70), 26, 1.5, 150, 1.3); lantern(b, (-150, 178, 70), 26, 1.5, 150, 1.2); lantern(b, (150, 178, -60), 22, 1.4, 130, 1.1); return b
def bunks():
    """where the guards sleep, which they say they don't"""
    b = start(12); shell(b, 300, 165, 200, SLAG, FLAG, door=-150, size=(66, 104), piers=(-20,)); furnace(b, 300, 40, -90, 120, 200, 58, 1.7)
    for i, x in enumerate((-200, -80, 40, 160)):
        bed(b, x, -96, 0, 76, 128, 22, i); bed(b, x, -96, 0, 76, 128, 22, i + 4, False, 72); [b.beam((x + s * 42, 108, z), (x + s * 42, 0, z), 9, skin=OLD, **K) for s in (-1, 1) for z in (-158, -34)]; [b.beam((x + s * 42, 72, -160), (x + s * 42, 72, -32), 9, 8, (0, 1, 0), OLD, **K) for s in (-1, 1)]; b.box(x - 44, 0, -162, x + 44, 100, -30)
        O(b, 'strongbox', x + 60, -140, 0, 1.0, (17, 12, 24)); chain(b, (x, 176, -164), (x, 128, -164), 9)
    table(b, 70, 74, 0, 150, 66); bench(b, 70, 126, 0, 120); bench(b, 70, 26, 0, 120); [b.beam((x - 4, 40, z), (x + 4, 40, z), 8, 8, (0, 1, 0), 'bone', end='bone', dens=1.2) for x, z in ((60, 70), (74, 80))]; [bowl(b, x, 36, z, 10, 'ember' if x > 100 else 'coal') for x, z in ((24, 84), (118, 62))]
    O(b, 'weaponrack', -272, 60, 90, 1.5, (14, 56, 80)); O(b, 'armourstand', -262, -60, 90, 1.5, (20, 20, 90)); O(b, 'weaponrack', -10, 146, 180, 1.45, (54, 14, 78)); O(b, 'grindstone', 214, 128, -120, 1.5, (30, 24, 50)); [cloth(b, x, 172, -163, 46, 58) for x in (-140, 100)]
    [lantern(b, (x, 172, -20), 24, 1.5, 150, 1.25) for x in (-140, 60, 190)]; lantern(b, (-150, 196, 90), 30, 1.4, 130, 1.1); return b
def stores():
    """everything the city runs on, counted"""
    b = start(13); shell(b, 215, 200, 290, ASH, FLAG2, door=0, size=(70, 100), piers=(-90, 40))
    for i, (y, w) in enumerate(((60, 'ingots'), (112, 'pots'), (164, 'ingots'))): shelf(b, -214, y, -20, 90, 230, 34, w, 10 + i); shelf(b, 214, y, -20, -90, 230, 34, ('ingots', ('coal', {}), 'pots')[i], 20 + i)
    b.beam((-120, 30, -76), (120, 30, -76), 46, 14, (0, 1, 0), CAP, end=CAP, **K); b.flat((-112, 24, -54), (224, 0, 0), (0, -24, 0), PLATE, wear=.6); b.flat((112, 24, -98), (-224, 0, 0), (0, -24, 0), PLATE, wear=.6); [b.beam((s * 110, 24, -76), (s * 110, 0, -76), 12, 44, (0, 0, 1), COAL, end=COAL, **K) for s in (-1, 1)]; b.box(-120, 0, -99, 120, 38, -53, 'stone')
    # the scales: what's sold by weight here is everything
    b.beam((-70, 82, -80), (-70, 37, -80), 7, skin=OLD, **K); b.beam((-104, 84, -80), (-36, 78, -80), 6, 5, (0, 1, 0), OLD, **K); [(chain(b, (x, y, -80), (x, y - 22, -80), 5), b.turned([(13, y - 22), (14, y - 21), (8, y - 28)], OLD, 9, (x, -80), dens=.9)) for x, y in ((-102, 84), (-38, 78))]; b.beam((-43, 60, -80), (-33, 60, -80), 9, 9, (0, 1, 0), ('metal', dict(pal='brass')), end=OLD)
    [b.beam((40 + 23 * (i % 3), 42 + 10 * (i // 3), -78), (58 + 23 * (i % 3), 42 + 10 * (i // 3), -78), 14, 9, (0, 1, 0), ('metal', dict(pal='steel', rust=.5)), end=OLD) for i in range(4)]
    for i, (x, z) in enumerate(((-160, -160), (-110, -168), (120, -168), (166, -150))): O(b, 'keg', x, z, 40 * i, 1.6, (22, 22, 44))
    O(b, 'sacks', 160, 150, -30, 1.6, (34, 22, 34)); O(b, 'barrow', -140, 140, 130, 1.5, (34, 34, 40)); O(b, 'crate_', 96, 168, 12, 1.6, (20, 20, 40)); heap(b, 0, -168, 40, 24, 'oregravel', 0, 7)
    [hang(b, x, 262, z, y, w) for x, z, y, w in ((-120, -90, 170, 'ingot'), (-40, -90, 186, 'hook'), (60, -90, 176, 'ingot'), (130, -90, 160, 'pan'), (-90, 40, 176, 'hook'), (90, 40, 166, 'ingot'))]; lantern(b, (0, 262, -90), 60, 1.8, 190, 1.7); lantern(b, (-110, 262, 40), 74, 1.6, 160, 1.4); lantern(b, (110, 262, 40), 84, 1.6, 160, 1.4); return b
def boiler():
    """inside it. It's still in use"""
    b = start(14); R, L = 150., 260.; way(b, 0, 150, (64, 104)); a = np.linspace(0, 1, 13); P = ('plate', dict(wide=54., high=64., rust=.8, hot_=.22))
    b.patch(lambda u, v: np.stack([(u - .5) * 2 * L, 70 + R * np.sin(np.pi * v), R * np.cos(np.pi * v)], -1), (2 * L, np.pi * R), P, 6, 12, two=True, solid='wall_nograb', dens=.8, wear=.5); [b.wall(p, q, 0, 72, P, **S_, dens=.8) for p, q in (((-L, -R), (L, -R)), ((L, R), (-L, R)))]
    for s in (-1, 1): b.wall((-L, R) if s < 0 else (L, -R), (-L, -R) if s < 0 else (L, R), 0, 226, P, **S_, dens=.8)
    b.flat((-L, 0, -R), (2 * L, 0, 0), (0, 0, 2 * R), ('plate', dict(wide=60., high=60., rust=.6)), solid='stone', wear=.8); glowfloor(b, -200, -70, -90, 60); glowfloor(b, -50, -70, 50, 60); glowfloor(b, 90, -70, 200, 60)
    for x in (-L + 8, -130, 0, 130, L - 8): b.tube([(x, 70 + (R - 3) * np.sin(t), (R - 3) * np.cos(t)) for t in np.linspace(0, np.pi, 13)], 9, OLD, 6, up=(1, 0, 0), dens=.6); [b.beam((x, 74, s * (R - 4)), (x, 0, s * (R - 4)), 18, 16, (0, 0, 1), OLD, **K) for s in (-1, 1)]
    furnace(b, L, 0, -90, 150, 200, 74, 2.2); [b.tube([(-L, y, z), (L, y, z)], 12, OLD, 9, dens=.6) for y, z in ((150, -96), (172, -62), (184, -20), (172, 62), (150, 96))]
    b.frame((-65, 0, -R + 12)); b.beam((-88, 98, -8), (88, 98, -8), 16, 104, (0, 1, 0), PLATE, end=OLD, **K); [b.disc((x, y, 4), (0, 0, 1), r, 'bone', sides=14, up=(0, 1, 0), wear=.3) for x, y, r in ((-50, 104, 20), (0, 116, 26), (50, 104, 20))]; [b.tube([(x + r * np.cos(t), y + r * np.sin(t), 5) for t in np.linspace(0, 6.2832, 15)], 3.4, OLD, 5, up=(0, 0, 1), dens=.9) for x, y, r in ((-50, 104, 21), (0, 116, 27), (50, 104, 21))]; [b.beam((x, y, 7), (x + r * .7 * np.cos(t), y + r * .7 * np.sin(t), 7), 2.6, 1.4, (0, 0, 1), IRON) for x, y, r, t in ((-50, 104, 20, .4), (0, 116, 26, -.5), (50, 104, 20, .1))]
    for x, r in ((-34, 15), (34, 15)): b.tube([(x + r * np.cos(t), 58 + r * np.sin(t), 16) for t in np.linspace(0, 6.2832, 11)], 3, ('metal', dict(pal='copper', rust=.4)), 5, up=(0, 0, 1)); [b.beam((x - r * np.cos(t), 58 - r * np.sin(t), 16), (x + r * np.cos(t), 58 + r * np.sin(t), 16), 3, skin=OLD) for t in (.5, 2.1)]; b.tube([(x, 58, 0), (x, 58, 17)], 4, OLD, 7)
    b.frame(); heap(b, 180, 104, 40, 30, 'coal', 0, 6); heap(b, 178, -108, 34, 26, 'coal', 0, 8); b.box(150, 0, 86, 214, 24, 132); b.box(150, 0, -134, 210, 22, -90); lantern(b, (-120, 206, 0), 34, 1.6, 150, 1.4); lantern(b, (60, 206, 40), 34, 1.5, 130, 1.2); b.lamp((0, 90, 0), (1., .42, .14), 260, .7, False); return b
def mill():
    """the wheel outside turns this, and this turns ore into sand"""
    b = start(15); shell(b, 235, 210, 310, BURNT, FLAG, door=90, size=(68, 106), piers=(100,)); b.tube([(-60, 210, -204), (-60, 210, -96)], 15, OLD, 9, up=(0, 1, 0), dens=.6)
    g = lambda i, r, x, y, z, v, n, tw=0.: b.mover(f'gear{i}', gear(r, n), (x, y, z), 'turn', speed=v, ahead=tw); g(1, 92, -60, 210, -170, 16, 16); g(2, 46, 76, 236, -170, -32, 8, 11.25)
    b.beam((76, 236, -206), (76, 236, -140), 14, skin=OLD, **K)
    # the shaft comes forward and lifts three stampers over a trough
    b.beam((-180, 14, -128), (60, 14, -128), 56, 28, (0, 1, 0), CAP, end=CAP, **K); b.flat((-172, 28.6, -148), (224, 0, 0), (0, 0, 40), ('coal', dict(live=.0)), wear=0); b.box(-184, 0, -158, 64, 30, -100, 'stone')
    for x in (-190, 70): b.beam((x, 236, -128), (x, 0, -128), 24, **PITCH); b.box(x - 13, 0, -141, x + 13, 230, -115)
    for y in (140, 176): b.beam((-196, y, -128), (76, y, -128), 14, 12, (0, 1, 0), 'timber', pal='pitch')
    for i, x in enumerate((-140, -60, 20)): w = Build(4); w.beam((0, 0, 0), (0, 30, 0), 34, 34, (0, 0, 1), PLATE, end=PLATE, **K); w.beam((0, 30, 0), (0, 150, 0), 14, skin=('timber', dict(pal='pitch')), **K); b.mover(f'stamp{i}', w, (x, 30, -128), 'stamp', lift=44, long=3., late=i)
    heap(b, 170, -150, 56, 54, 'oregravel', 0, 9); b.box(130, 0, -190, 212, 34, -112); heap(b, -190, 30, 34, 22, ('coal', {}), 0, 4); O(b, 'barrow', -120, 60, 60, 1.5, (34, 34, 40)); O(b, 'sacks', -196, 150, 60, 1.7, (30, 34, 36)); O(b, 'sacks', -150, 176, 10, 1.6, (34, 22, 34)); prop(b, 'anvil', (176, 0, 40), 60, 1.5, .8); b.box(156, 0, 20, 196, 40, 60)
    [brazier(b, x, 0, z, .8) for x, z in ((214, 150), (-214, -60))]; [b.box(x - 20, 0, z - 20, x + 20, 80, z + 20) for x, z in ((214, 150), (-214, -60))]; lantern(b, (-60, 282, 100), 70, 1.8, 190, 1.6); lantern(b, (120, 282, 100), 80, 1.7, 180, 1.5); lantern(b, (-140, 236, -110), 20, 1.5, 150, 1.3); return b
def seer():
    """round, with a hole in the floor. Somebody reads what's in it"""
    b = start(16); R, H = 205., 250.; b.tube([(0, H, 0), (0, 0, 0)], R, COAL, us=np.linspace(0, 1, 25), inward=True, solid='wall_nograb', dens=.9); b.disc((0, 0, 0), (0, 1, 0), R + 10, FLAG, solid='stone', sides=24, wear=.6); b.turned([(R + 4, H - 2), (150, H + 50), (80, H + 84), (4, H + 96)], ROCK, 24, solid='wall_nograb', dens=.7)
    z = np.sqrt(R * R - 58 ** 2); b.beam((0, 128, z + 16), (0, 0, z + 16), 122, 40, (0, 0, 1), CAP, end=CAP, **K); way(b, 0, z - 5, (64, 104)); b.box(-61, 0, z - 4, 61, 128, z + 30)
    for t in np.arange(8) * np.pi / 4 + np.pi / 8: x, z = np.sin(t), np.cos(t); b.beam((x * (R - 8), H, z * (R - 8)), (x * (R - 8), 0, z * (R - 8)), 30, 26, (x, 0, z), CAP, end=CAP, **K); b.tube([(x * (R - 14), H - 6, z * (R - 14)), (x * 140, H + 42, z * 140), (x * 60, H + 78, z * 60), (x * 8, H + 88, z * 8)], 9, CAP2, 6, up=(z, 0, -x), dens=.6)
    b.turned([(56, 26), (74, 26), (78, 18), (72, 8), (80, 0)], CAP, 16, (0, -20), **K); b.turned([(58, 25), (52, 12)], CAP2, 16, (0, -20), two=True, **K); b.disc((0, 13, -20), (0, 1, 0), 56, 'melt', sides=16, wear=0); b.box(-58, 0, -78, 58, 62, 38, 'stone'); b.lamp((0, 60, -20), (1., .50, .16), 240, 2.3); fires(b, 0, 14, -20, .8)
    [tusk(b, (np.sin(t) * 104, 0, -20 + np.cos(t) * 104), 120 + 16 * (i % 2), 11, -np.sin(t) * .30, -np.cos(t) * .30, 'bone') for i, t in enumerate(np.arange(6) * np.pi / 3 + np.pi / 6)]
    b.disc((0, 1.1, -20), (0, 1, 0), 150, FLAG2, sides=20, wear=.5); r = np.random.default_rng(5); [b.turned([(.1, 9 * k), (6 * k, 8 * k), (9 * k, 4 * k), (7 * k, -1)], CAP2, 7, (np.sin(t) * 134, -20 + np.cos(t) * 134), rough=lambda P: 1.5 * noise(P, 9, 2, 5), dens=.8) for t, k in zip(r.uniform(0, 6.28, 17), r.uniform(.6, 1.5, 17)) if abs(np.sin(t)) > .35]
    b.frame((0, 0, 0), 60); shelf(b, 0, 100, -R + 14, 0, 100, 28, 'pots', 9); b.frame((0, 0, 0), -60); shelf(b, 0, 96, -R + 14, 0, 100, 28, 'rocks', 11); b.frame(); bed(b, -146, 60, 60, 60, 100, 16, 3); O(b, 'scrollrack', 150, 70, -110, 1.4, (26, 26, 60))
    [hang(b, np.sin(t) * 120, H + 40, np.cos(t) * 120, 130 + 14 * (i % 3), 'hook' if i % 2 else 'pan') for i, t in enumerate((.6, 1.7, 4.0, 5.2))]; lantern(b, (110, H + 40, 90), 80, 1.5, 150, 1.2); lantern(b, (-110, H + 40, 90), 80, 1.5, 150, 1.2); return b
def shrine():
    """the kings before this one, all of whom said the same thing"""
    b = start(17); W_, D, H = 170, 300, 300; shell(b, W_, D, H, SLAG, FLAG, door=0, size=(78, 120), piers=(-150, 0, 150)); y = 0
    b.flat((-34, .9, -190), (68, 0, 0), (0, 0, 470), ('warcloth', dict(col='#30090a', mark='#30090a')), wear=.7, dens=.6); [b.flat((s * 41 - 7, 1., -200), (14, 0, 0), (0, 0, 480), ('grille', dict(gap=14., bright=.9)), wear=0) for s in (-1, 1)]; [glow_(b, (0, 16, z), 130, .55) for z in (-140, 0, 140)]
    # a face as large as the wall, and a fire in its mouth
    b.frame((0, 0, -D)); demon.mask(b, 0, 136, 3, 128, 130, 84, of=CAP, k=.27, horns=.42, back=4, dens=1.3, fine=True); b.flat((-46, 102, 10), (92, 0, 0), (0, -46, 0), 'hearth', wear=0); [fires(b, x, 46, 16, k) for x, k in ((-34, .9), (0, 1.2), (34, .95))]
    for e in (-1, 1): glow_(b, (e * 60, 165, 84), 130, .8); b.box(min(e * 56, e * 122), 0, 0, max(e * 56, e * 122), 130, 50)
    b.lamp((0, 70, 90), (1., .46, .14), 300, 1.6); b.box(-84, 0, 0, 84, 44, 46, 'stone'); b.frame()
    # six of them, standing in the walls
    from hold_kings import king
    for i, (s, z) in enumerate(((-1, -76), (1, -76), (-1, 74), (1, 74), (-1, 222), (1, 222))): king(b, s * (W_ - 34), z, -90 * s, i); b.box(min(s * W_, s * (W_ - 66)), 0, z - 32, max(s * W_, s * (W_ - 66)), 170, z + 32)
    [brazier(b, s * 92, 0, z, .85) for s in (-1, 1) for z in (-150,)]; [b.box(s * 92 - 20, 0, -170, s * 92 + 20, 80, -130) for s in (-1, 1)]; [lantern(b, (s * 100, H - 28, z), 90, 1.9, 190, 1.4) for s in (-1, 1) for z in (0, 150)]; return b
def shack():
    """three small ones live here, or four; nobody has counted them"""
    b = start(18); W_, D, H = 150, 120, 150; q = ('planks', dict(pal='pitch', wide=17., nails=60.)); fl = ('planks', dict(pal='dark', wide=20., along='u'))
    for p, r in (((-W_, -D), (W_, -D)), ((W_, -D), (W_, D)), ((W_, D), (-W_, D)), ((-W_, D), (-W_, -D))): b.wall(p, r, 0, H, q, **S_, dens=.9)
    b.flat((-W_, 0, -D), (2 * W_, 0, 0), (0, 0, 2 * D), fl, solid='wood')
    b.flat((-W_, H, D), (2 * W_, 0, 0), (0, 0, -2 * D), ('plate', dict(wide=52., high=60.)), solid='wall_nograb', dens=.7); [b.beam((x, H - 7, -D), (x, H - 7, D), 13, 14, (0, 1, 0), 'timber', pal='pitch', dens=.7) for x in (-90, -8, 74)]; [b.beam((x, H, z), (x, 0, z), 14, skin='timber', pal='pitch', dens=.7) for x in (-W_ + 5, W_ - 5) for z in (-D + 5, D - 5)]; [b.beam((-W_, 8, s * (D - 3)), (W_, 8, s * (D - 3)), 8, 14, (0, 1, 0), 'timber', pal='pitch', dens=.7) for s in (-1,)]
    way(b, 60, D, (58, 92)); O(b, 'stove', -112, -86, 40, 1.25, (24, 24, 50)); glow_(b, (-88, 40, -54), 120, 1.6); pipe(b, [(-112, H + 4, -86), (-112, 62, -86)], [8, 9])
    for i, (x0, z0, x1, z1, y) in enumerate(((-140, 104, -30, 104, 62), (134, -100, 134, 20, 58), (-20, -104, 90, -104, 66))):          # hammocks
        d = vec(x1 - x0, 0, z1 - z0); n = vec(-d[2], 0, d[0]) / np.linalg.norm(d); f = lambda u, v, y=y, a=vec(x0, 0, z0), d=d, n=n: a + d * v[..., None] + n * ((u - .5) * 34 * np.sin(np.pi * np.clip(v, .06, .94)))[..., None] + np.stack([0 * u, y - 32 * np.sin(np.pi * v) + 9 * np.abs(2 * u - 1) ** 2, 0 * u], -1)
        b.patch(f, (40, 120), ('cloth', dict(cols=('#5c4a34', '#6e3a24'), wide=14., along='v')), 5, 9, two=True); [b.tube([(x, y, z), (x, H - 16, z)], 1.6, 'rope', 5) for x, z in ((x0, z0), (x1, z1))]
    b.beam((-20, 24, 4), (34, 24, 4), 40, 5, (0, 1, 0), 'planks', pal='old', dens=.9); [b.beam((x, 22, z), (x, 0, z), 6, skin='timber', pal='pitch') for x in (-14, 28) for z in (-10, 18)]; b.box(-20, 0, -16, 34, 26, 24, 'wood'); bowl(b, 6, 26.5, 2, 9, 'ember'); [b.turned([(9, 14), (10, 13), (8, 0)], CAP2, 7, (x, z), dens=.8) for x, z in ((-34, 14), (48, -4), (10, 36))]
    O(b, 'buckets', -122, 30, 70, 1.3, (18, 20, 18)); O(b, 'crate_', 120, 84, 10, 1.3, (17, 17, 34)); heap(b, -62, -100, 22, 16, 'coal', 0, 3); shelf(b, -149, 84, 0, 90, 90, 22, 'rocks', 4); lantern(b, (-8, H - 14, 30), 20, 1.4, 150, 1.4); lantern(b, (74, H - 14, -50), 16, 1.3, 120, 1.1); return b
def post():
    """the first guards', up in the snow: warm, small, and not for visitors"""
    b = start(19); W_, D = 265, 195; shell(b, W_, D, 200, COAL, FLAG, door=-20, size=(70, 104), piers=(-60, 70)); furnace(b, -W_, 6, 90, 130, 200, 64, 2.2); x = 168; table(b, x, 60, 90, 128, 62); bench(b, x - 56, 60, 90, 104); bench(b, x + 56, 60, 90, 104); [bowl(b, x + p, 36, z, 10, w) for p, z, w in ((6, 30, 'coal'), (-10, 92, 'ember'), (12, 62, 'coal'))]; [b.turned([(6, 49), (7, 47), (5, 36), (4, 34)], OLD, 8, (x + p, z), dens=1.2) for p, z in ((-14, 46), (14, 104))]
    bed(b, -W_ + 52, -132, 0, 80, 122, 20, 2); bed(b, -W_ + 148, -132, 0, 80, 122, 20, 5); arch(b, 120, -D, 0, 'black', 'cellar', 'ice.cellar'); O(b, 'weaponrack', W_ - 18, -70, -90, 1.5, (14, 50, 78)); O(b, 'keg', 214, -160, 40, 1.6, (22, 22, 44)); O(b, 'keg', 30, -166, 10, 1.5, (20, 20, 42)); O(b, 'sacks', -W_ + 34, 158, 40, 1.5, (30, 26, 32)); heap(b, -W_ + 34, 92, 30, 24, 'coal', 0, 4)
    b.frame((-W_ + 100, 0, -D)); cloth(b, 0, 176, 2, 70, 90); b.frame(); b.patch(lambda u, v: np.stack([-170 + 140 * u, 1.2 + .5 * np.sin(9 * u) * np.sin(7 * v), -46 + 104 * v], -1), (140, 104), ('hide', dict(s=4)), 6, 4, wear=.4); [hang(b, x_, 172, -60, 118, w) for x_, w in ((-30, 'meat'), (10, 'pan'), (44, 'meat'))]
    lantern(b, (x, 172, 70), 22, 1.6, 180, 1.8); lantern(b, (-140, 172, 70), 22, 1.5, 170, 1.3); lantern(b, (90, 172, -60), 20, 1.5, 160, 1.4); return b
from ice import ice
from adit import adit
from greenrooms import toll, grotto
ALL = dict(toll=toll, grotto=grotto, adit=adit, post=post, ice=ice, hearth=hearth, bunks=bunks, stores=stores, boiler=boiler, mill=mill, seer=seer, shrine=shrine, shack=shack)
AMB = dict(toll=(.21, .19, .165), grotto=(.075, .105, .085), adit=(.17, .155, .15), post=(.205, .185, .18), ice=(.13, .175, .225), hearth=(.21, .185, .17), bunks=(.20, .185, .18), stores=(.21, .19, .175), boiler=(.20, .15, .12), mill=(.20, .18, .165), seer=(.17, .15, .15), shrine=(.16, .14, .145), shack=(.21, .18, .155))
HOT = ('boiler', 'seer', 'shrine')
# who's at home: (who, (x, z), facing, how large, what they say)
FOLK = dict(
    adit=[('rove', (330, -930), 0, 1., ("That's ore. That's rock. That's ore.\n\nThat's your foot. Move it.",)), ('rove', (-25, -683), 305, 1., ("I've been hitting this one since\nWednesday.\n\nIt started it.",)), ('goad', (400, -820), 240, .95, ("New one? Pick's over there.\n\nNot new? Then WHY ARE YOU STANDING.", "The upper door's stiff. Everything\nup there is stiff. It's the cold.")), ('tamp', (516, -806), 120, 1., ("If it creaks, prop it.\nIf it groans, prop it twice.\n\nIf it goes quiet, run.",)), ('grit', (170, -600), 140, 1., ("The shelf outside fell off again.\nSo everybody goes through here.\n\nNobody wipes their feet.",))],
    ice=[], grotto=[],
    toll=[('pebble', (66, 74), 200, .95, ("This one's a three. This one's a four.\n\nThis one's... Grandad?", "He won't take money. We tried money.\n\nIt's all the SAME, money."))],
    post=[('hobnail', (226, 60), 270, 1., ("Shut the door!", "You're the wind, are you?\n\nYou look like the wind. You got in\nlike the wind.\n\nNow blow away.", "That's three times.\n\nOUT."), dict(script='bouncer', values=dict(out='snow.hut', shout='NA_SE_EN_MORIBLIN_VOICE'))), ('lamellar', (-120, 6), 270, 1., ("I had the last watch. I had the\none before. I've got the next.\n\nLet me look at the fire.", "The cellar's through there. If you\nwant ice, there's nothing else.\n\nWe sent somebody to see how far it\ngoes. He's still seeing."))],
    hearth=[('clinker', (-6, -112), 190, 1., ("You knocked with your face, I see.\n\nWipe your feet. No. Wipe your\nfeet OUTSIDE.", "There's coal in the bowl. Take the\nsmall bits. The big ones are\nfor people who work.")), ('pebble', (-150, 118), 60, .9, ("Mum! It's got SKIN!", "Can I keep it?")), ('grit', (150, 86), 300, 1., ("I live here too.\n\nThey don't know.",))],
    bunks=[('hobnail', (132, 134), 330, 1., ("This is the guardroom.\n\nYou're in the guardroom.\n\n...Hm.", "If anybody asks, I threw you out\nand you came back.")), ('lamellar', (-214, 14), 90, 1., ("That's my bunk you're looking at.\n\nAnd that one. I'm wide.",)), ('quarry', (6, 60), 90, 1., ("I'm winning.\n\nThere's nobody else playing.\nThat's how.",))],
    stores=[('scarp', (0, -128), 180, 1., ("Everything here is counted.\n\nYou're forty-one kilos of nothing\nI've got a shelf for.", "No, I don't sell. If I sold it,\nit would be gone, and I'd have\nto count again.")), ('grit', (120, 70), 250, 1., ("Two hundred and six...\n\nTwo hundred and...\n\nI hate you.",)), ('haul', (-116, 74), 60, 1., ("He counts it. I carry it.\n\nThen he moves it, so he can\ncount it again.",))],
    boiler=[('slice', (118, 26), 90, 1., ("Shut the door! You're letting\nthe heat out!", "Forty years I've stood in here.\n\nWhat do they mean, 'outside'?")), ('snuff', (-150, 40), 200, 1., ("I sweep the coal in.\nHe burns it.\nI sweep the ash out.\n\nWe've never spoken.",))],
    mill=[('tamp', (110, -60), 300, 1., ("The wheel turns the shaft, the\nshaft lifts the stamps, the stamps\nmake sand.\n\nNobody wants sand.",)), ('grit', (-60, 10), 200, 1., ("Don't put your hand in.\n\nI used to be taller.",)), ('goad', (-30, 128), 200, .92, ("Is that a break? Are you on\na BREAK?",))],
    seer=[('lode', (0, -124), 180, 1., ("Look into the fire, little one.\nWhat do you see?\n\n...No, that's just fire.\nMost of it is.", "The mountain says you'll leave\nwith something you didn't bring.\n\nI'd like it back when you're done."))],
    shrine=[('parade', (92, -60), 250, 1., ("Six kings. Every one of them said\nit would hold.\n\nIt held, too. It's the kings\nthat didn't.", "Take what's in the box, if the\nkings don't mind.\n\nThey've never said.")), ('snuff', (-84, 110), 90, 1., ("I dust him on the first of\nthe month. He bit me once.",))],
    shack=[('chip', (20, 60), 180, 1.05, ("We built this one ourselves!\n\nDon't lean on anything.",)), ('grit', (-60, 34), 100, 1., ("There are three of us.\n\nFour. Hello, Four.",)), ('snuff', (96, -30), 260, 1., ("The big ones can't get up the\nladder.\n\nWe don't tell them it's nice.",))])
def adit_y(x, z):
    import adit as A; t = np.linspace(0, 1, 400); o = A.at(t)[0]; return float(o[np.hypot(o[:, 0] - x, o[:, 2] - z).argmin(), 1]) + 2
def site(name):
    s = Site(name, inside=True, sun=None, amb=AMB[name], weather=dict(green=0, damp=.25, grime=.6, moss=0)); b = ALL[name](); s.put(b, name='in'); s.hole = b.out; s.outs, s.gaps, s.who_, s.box_at = getattr(b, 'outs', []), b.gaps, getattr(b, 'who', None), getattr(b, 'box_at', None); return s
def shape(): pass
def write():
    """the whole of it: a room is painted in seconds"""
    begin(); s = site(PART); p, o = s.hole; back = dict(post='snow.hut', toll='mile.tollhouse').get(PART, 'winding.' + PART); f = round(float(np.degrees(np.arctan2(o[0], -o[2])) % 360), 1); at = lambda d, y=2.: [round(float(v), 1) for v in p + o * d + [0, y, 0]]; s.spawns['door'] = dict(at=at(58, 3), facing=f, walks_in=True)
    from creatures import creatures
    sys.path[:0] = [os.path.join(SHOP, 'creatures', d) for d in ('craft', 'designs')]          # a folk.py lies in other folders too
    from hold_folk import HITS, FRAMES
    import place; c = creatures(*sorted({w for w, *_ in FOLK[PART]} or {'hobnail'})); T = [dict(id='door_door', prefab='scripted/figure', at=at(14, 1), facing=f, settings=dict(script='doorway', radius=12, height=80, stands=False, shadow=0, remembered=False, values=dict(to=back)))]
    if PART in ('ice', 'adit', 'grotto'): T = []; s.spawns.clear()
    for n, p_, o_ in s.outs: f_ = round(float(np.degrees(np.arctan2(o_[0], -o_[2])) % 360), 1); r1 = lambda q: [round(float(v), 1) for v in q]; s.spawns[n] = dict(at=r1(p_ + o_ * 58 + [0, 3, 0]), facing=f_, walks_in=True); T.append(dict(id=dwell.door_id('shelf.' + n), prefab='scripted/figure', at=r1(p_ + o_ * 14 + [0, 1, 0]), facing=f_, settings=dict(script='doorway', radius=12, height=80, stands=False, shadow=0, remembered=False, values=dict(to='shelf.' + n))))
    for n, p_, o_, (w_, h_), to in s.gaps: f_ = round(float(np.degrees(np.arctan2(o_[0], -o_[2])) % 360), 1); r1 = lambda q: [round(float(v), 1) for v in q]; s.spawns[n] = dict(at=r1(p_ + o_ * 74 + [0, 4, 0]), facing=f_, walks_in=True); T.append(dict(id='to_' + n, prefab='exits/box', at=r1(p_ + o_ * 12 - [0, 10, 0]), facing=f_, settings=dict(to=to, size=[w_, h_ + 10, 24])))
    for i, (who, (x, z), d, k, says, *own_) in enumerate(FOLK[PART]):
        v = dict(says=list(says)); st = {}; own_ and (v.update(own_[0]['values']), st.update(script=own_[0]['script']))
        if who in place.WORK: snd, does, ahead, high, size = place.WORK[who]; v.update(watches=None, hits=list(HITS.get(who, ())), long=FRAMES[who], sound=snd, late=.7 * i, fixed=who in place.FIXED or None); st['script'] = 'work'; does and v.update(does=does, ahead=round(ahead * k), high=round(high * k), size=size)
        c(T, who, (0, 0, 0), d, scale=k, name=f'{who}_{i}', friend='friend' in c.known[who], values=v, **st); T[-1]['at'] = [x, 1 if PART != 'adit' else round(adit_y(x, z), 1), z]
    if PART == 'shrine': T.append(dict(id='box', prefab='chests/big', at=[0, 1, -158], facing=180, settings=dict(holds='heart_piece')))
    if PART == 'adit': T += [dict(id='box', prefab='chests/big', at=[round(float(v), 1) for v in s.box_at], facing=36, settings=dict(holds='purple_rupee')), dict(id='hum', prefab='sounds/everywhere', at=[0, 0, 0], settings=dict(what='deep_hum'))]
    if PART == 'grotto': T += [dict(id='box', prefab='chests/big', at=[round(float(v), 1) for v in s.box_at], facing=180, settings=dict(holds='purple_rupee'))]
    if PART == 'mill': T.append(dict(id='hum', prefab='sounds/everywhere', at=[0, 0, 0], settings=dict(what='deep_hum')))
    if PART in HOT: T.append(dict(id='embers', prefab='air/embers', at=[0, 0, 0], settings=dict(count=60, reach=260)))
    if PART == 'ice':
        p = s.who_; T += [dict(id='box', prefab='chests/big', at=[round(float(v), 1) for v in s.box_at], facing=20, settings=dict(holds='heart_piece')), dict(id='wind', prefab='sounds/everywhere', at=[0, 0, 0], settings=dict(what='sandstorm'))]
        c(T, 'hobnail', (0, 0, 0), 215, name='who_went', friend=True, script='still_'); T[-1]['at'] = [round(float(v), 1) for v in p + [0, 2, 0]]; T[-1]['settings'].update(script='still_', stands=False, radius=0, values={})
    s.write(WORLD, 'death_mountain_trail', spawn=s.spawns.get('door') or s.spawns.get('cellar') or s.spawns.get('mouth') or s.spawns['low'], things=T, music=dict(post='none', toll='none', grotto='none', ice='ice_cavern').get(PART, 'fire_temple'), time_passes=False)
