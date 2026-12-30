"""What stands in Spall. People half as wide as they're high, of stone, live here: seats are blocks, beds are gravel, and wood is what they buy.
Everything is in the cave's axes, on y = 0 unless something carries it. The lamps in here light the rock too (paint.py)."""
from shape import *
from buildings.parts import *
from buildings.form import unit
from objects.kit import Thing, IRON, BRASS, GOLD
import skins
ST = ('metal', dict(pal='steel', shine=.45, rust=.25)); BLK = ('metal', dict(pal='black', shine=.35, rust=.4)); FIRE_, DAY_, VIO = (1., .56, .25), (.72, .82, .78), (.58, .34, 1.)
SL = ('hewn', dict(pal=skins.SLATEP)); HW = ('hewn', {}); PALES = ('hewn', dict(pal=('#3c3226', '#75674f', '#a89879', '#cfc09f', '#eee3c8')))
def th(seed, fine=1.5, wear=.7): return Thing(seed, fine, wear)
def cube(b, x, y, z, w, h, d, skin=HW, rot=0., solid='wall_nograb', top='stone', bev=2.2, **k):
    """a block somebody dressed, with its edges off. y: its foot"""
    q = b.at_((x, y, z), rot); W, D = w / 2, d / 2; e = bev
    for a, l, o in ((0, W, D), (90, D, W), (180, W, D), (270, D, W)):
        k_ = b.at_((0, 0, 0), a); b.four((-l + e, h - e, o), (l - e, h - e, o), (l - e, 0, o), (-l + e, 0, o), skin, solid=solid, **k); b.four((-l + e, h, o - e), (l - e, h, o - e), (l - e, h - e, o), (-l + e, h - e, o), skin, **k); b.four((l - e, h - e, o), (l, h - e, o - e), (l, 0, o - e), (l - e, 0, o), skin, **k); b.four((l - e, h, o - e), (l, h - e, o - e), (l - e, h - e, o), (l - e, h - e, o), skin, **k); b.back(k_)
    b.flat((-W + e, h, -D + e), (w - 2 * e, 0, 0), (0, 0, d - 2 * e), skin, solid=top, **k); return b.back(q)
def fires(b, x, y, z, k=1., n=3):
    r = np.random.default_rng(int(abs(x * 3 + z)) % 997); [b.card((x + r.uniform(-5, 5) * k, y + h * k, z + r.uniform(-5, 5) * k), h * .95 * k, h * k, t, 'flame', wear=0, dens=.9) for h, t in ((26, 15), (20, 75), (23, 130))[:n]]; return b
def coals(b, x, y, z, r, k=4.): b.patch(lambda u, v: np.stack([x + (u - .5) * 2 * r * np.sqrt(np.maximum(1 - (2 * v - 1) ** 2, .0004)), y + k * (1 - ((2 * u - 1) ** 2 * .5 + (2 * v - 1) ** 2 * .5)) + 1.1 * noise(np.stack([u * 9, v * 9, 0 * u], -1), 1., 2, 3), z + (v - .5) * 2 * r], -1), (2 * r, 2 * r), 'ember', 8, 8, wear=0); return b
def basket(b, x, z, y=0., h=104., reach=135., power=1.15):
    """a fire in an iron basket on three legs, as high as one of them can reach without looking"""
    for a in (0, 120, 240): d = yaw(a + 20) @ vec(0, 0, 1); b.pipe([vec(x, y + h - 12, z) + d * 9, vec(x, y + h * .5, z) + d * 12, vec(x, y, z) + d * 27], [2.6, 2.3, 2.8], BLK, 6, 2); b.pipe([vec(x, y + h - 14, z) + d * 5, vec(x, y + h - 4, z) + d * 17, vec(x, y + h + 13, z) + d * 20], [1.7, 1.7, 1.5], BLK, 5, 2)
    for a in (60, 180, 300): d = yaw(a + 20) @ vec(0, 0, 1); b.pipe([vec(x, y + h - 14, z) + d * 5, vec(x, y + h - 4, z) + d * 17, vec(x, y + h + 11, z) + d * 20], [1.7, 1.7, 1.5], BLK, 5, 2)
    b.hoop((x, y + h * .42, z), 13, 1.5, BLK, 'y', 5, 12); b.hoop((x, y + h - 2, z), 18.5, 1.9, BLK, 'y', 5, 14); b.hoop((x, y + h + 10, z), 20.5, 2.0, BLK, 'y', 5, 14); b.disc((x, y + h - 12, z), (0, -1, 0), 9, BLK, sides=10); coals(b, x, y + h + 2, z, 17.5, 7.); fires(b, x, y + h + 5, z, 1.15); b.lamp((x, y + h + 24, z), FIRE_, reach, power); b.box(x - 13, y, z - 13, x + 13, y + 90, z + 13); return b
def hang(b, x, y, z, drop, reach=95., power=1., s=1.6): lantern(b, (x, y, z), drop, s, '#ffa850', reach, power); return b
def crate_(b, x, y, z, s=34., rot=0.): q = b.at_((x, y, z), rot); crate(b, 0, 0, 0, s); return b.back(q)
# ---------------------------------------------------------------- the way in
TABLETS = (('cut', -930, 1), ('haul', -775, 1), ('flood', -930, -1), ('stay', -775, -1))
def way_in():
    b = th(9001, 1.); b.flat((-1090, HIGH + 215, 100), (0, 0, -200), (0, -217, 0), 'pitch', wear=0, solid='wall_nograb')          # the way out is black, as a cave's is; the rock goes dark towards it (paint.py)
    for s in (-1, 1): cube(b, -1012, HIGH, s * 80, 34, 172, 26, PALES, 0)
    cube(b, -1012, HIGH + 170, 0, 40, 34, 206, PALES)
    for what, x, s in TABLETS:
        t = th(9002, 2.3, .5); q = t.at_((x, HIGH + 22, s * 98), 180 if s > 0 else 0); cube(t, 0, 0, 3, 116, 14, 26, HW); cube(t, 0, 14, 0, 108, 108, 17, HW); t.flat((-50, 118, 8.7), (100, 0, 0), (0, -100, 0), ('relief', dict(what=what)), wear=.5); t.back(q); b.charts += t.charts
    f = b.part('lap_fire', (-852, HIGH + 60, 0), 'flickers'); coals(f, 0, 0, 0, 15., 5.); fires(f, 0, 3, 0, 1.25)          # not for here: it burns in the stone king's lap, outside (gate.py)
    for x in (-852,): hang(b, x, HIGH + 200, 0, 34, 125, 1.25)
    for f, w, n, h, d in (((-520, 0, -31), 122, 4, 26., 44.), ((-520, 0, 63), 66, 9, 13., 22.)): q = b.at_(f, 90); steps(b, w, n, h, d, 0, 'hewn', wide=61. if n == 4 else 0.); b.back(q)
    q = b.at_((-28, 0, -290)); steps(b, 152, 4, 12., 22., 0, 'hewn', wide=76.); b.back(q)
    basket(b, -566, -158, HIGH); basket(b, -470, 168, 0, 104, 125, 1.); basket(b, -140, -318, TERRACE, 104, 150, 1.35); basket(b, 176, -318, TERRACE, 104, 150, 1.35); basket(b, 338, -96, 0, 104, 140, 1.15); basket(b, 566, 84, 0, 96, 120, 1.); return b
# ---------------------------------------------------------------- the forge
def forge():
    b = th(9010, 1.2); K = HW; hx, hz = 70, 588
    for x in (-34, 174): cube(b, x, 0, 588, 34, 58, 104, K)
    cube(b, hx, 0, 549, 176, 50, 26, K); cube(b, hx, 0, 630, 176, 58, 22, K); b.flat((-18, 44, 561), (176, 0, 0), (0, 0, 60), 'soil_', wear=0); b.patch(lambda u, v: np.stack([-18 + u * 176, 46 + 13 * np.exp(-((u - .5) * 3.2) ** 2 - ((v - .5) * 2) ** 2) + 2.2 * noise(np.stack([u * 22, v * 8, 0 * u], -1), 1., 2, 5), 561 + v * 60], -1), (176, 60), 'ember', 16, 7, wear=0)
    for x, h, t in ((46, 44, 10), (72, 58, 70), (98, 42, -30), (60, 50, 120), (86, 46, 40)): b.card((x, 52 + h, 588 + (x % 7) * 2 - 6), h * .9, h, t, 'flame', wear=0, dens=.7)
    S = ('ashlar', dict(pal='warm', row=22., wide=44.))        # the hood
    for x in (-34, 174): cube(b, x, 58, 545, 26, 132, 22, K)
    cube(b, hx, 188, 546, 246, 24, 32, K); b.four((-10, 336, 566), (150, 336, 566), (190, 212, 536), (-50, 212, 536), S, solid='wall_nograb'); [b.four(*(p if s > 0 else p[::-1]), S) for s, p in ((-1, ((-10, 336, 566), (-50, 212, 536), (-50, 212, 640), (-10, 336, 640))), (1, ((150, 336, 640), (190, 212, 640), (190, 212, 536), (150, 336, 566))))] if 0 else None
    b.four((-10, 336, 640), (-10, 336, 566), (-50, 212, 536), (-50, 212, 640), S); b.four((150, 336, 566), (150, 336, 640), (190, 212, 640), (190, 212, 536), S)
    b.lamp((hx, 118, 560), (1., .50, .20), 250, 2.5); b.lamp((hx, 150, 470), (1., .52, .24), 230, 1.1, False)
    # what blows it: two bags as large as a cow
    for i, z in enumerate((560, 604)):
        k = b.at_((-74, 0, z), 90); [b.bx(e * 13, 0, 0, 5, 50, 30, pal='oak') for e in (-1, 1)]; b.rod((0, 44, 14), (0, 50, 46), (5, 3.4), IRON); b.back(k); h = (20, 11)[i]; q = b.at_((-74, 44, z), 90); b.bx(0, -3, 0, 26, 3.4, 44, 'planks', pal='oak'); b.bx(0, h, -1, 26, 3.4, 46, 'planks', pal='oak'); b.tube([(0, h * y, 0) for y in (1, .75, .5, .25, 0)], lambda a, v: np.interp(v, [0, .25, .5, .75, 1], [15, 11 + 2 * i, 15 + 2 * i, 11 + 2 * i, 15]) * (1 + .45 * np.abs(np.cos(a)) ** 3), ('leather', dict(col='#5a3420')), 16); b.rod((0, h + 4, -14), (0, h + 7, -34), 2.2, pal='pale'); b.back(q)
    # the anvil: a block nobody will ever move again
    q = b.at_((96, 0, 452), 12); cube(b, 0, 0, 0, 50, 34, 38, K); b.bx(0, 34, 0, 36, 7, 24, ST); b.bx(0, 41, 0, 20, 10, 15, ST); b.bx(3, 51, 0, 50, 13, 20, ST); b.tube([(-52, 60, 0), (-38, 59, 0), (-22, 57.6, 0)], [1., 5.6, 7.6], ST, 9, up=(0, 1, 0)); b.bx(12, 64, 1, 34, 3, 5, 'ember', rot=20, wear=0); b.box(-26, 0, -14, 28, 66, 14); b.back(q)
    # water to put it out in
    q = b.at_((214, 0, 480), 90); cube(b, 0, 0, 0, 112, 12, 46, K); [cube(b, 0, 12, e * 19, 112, 26, 8, K) for e in (-1, 1)]; [cube(b, e * 52, 12, 0, 8, 26, 30, K) for e in (-1, 1)]; b.flat((-48, 32, -15), (96, 0, 0), (0, 0, 30), 'water', pal=('#0c1416', '#1c3034', '#34545a', '#5c8488', '#a0c4c4'), wear=0); b.pipe([(-30, 24, 0), (-34, 60, -6)], 1.6, IRON, 6, 1); b.back(q)
    # tongs and hammers on the left
    q = b.at_((-82, 0, 480), 90); b.beam((-74, 98, 5), (74, 98, 5), 7, 8, pal='dark')
    for i, x in enumerate((-62, -42, -20, 4, 28, 54)):
        b.rod((x, 98, 8), (x, 98, 14), 1.4, IRON)
        if i % 3 == 0: [b.pipe([(x + e * 1, 96, 12), (x + e * 4, 80, 12), (x + e * .6, 58, 12), (x - e * 5, 48, 12), (x - e * 1, 38, 12)], 1.5, IRON, 5, 3) for e in (-1, 1)]
        elif i % 3 == 1: b.rod((x, 97, 12), (x, 48, 12), 1.9, pal='pale'); b.bx(x, 40, 12, 24, 13, 12, BLK)
        else: b.hoop((x, 88, 11.4), 8, 1.3, IRON, 'z', 5, 12); b.rod((x, 80, 12), (x, 44, 12), 1.4, IRON); b.bx(x, 36, 12, 5, 10, 3, IRON)
    b.back(q)
    for i, (x, y, z) in enumerate([(-58 + 21 * (k % 2) + 0, 7.5 * (k // 2), 402 + (k // 2 % 2) * 3) for k in range(6)]): b.bx(x, y, z, 18, 7, 40, ('metal', dict(pal=('copper', 'steel')[i % 3 == 0], shine=.5, rust=.2)))
    b.box(-70, 0, 380, -26, 22, 424); b.turned([(1, 44), (20, 33), (36, 12), (42, -2)], ('rock', dict(pal='dark', layers=.1)), 11, (222, 606), rough=lambda P: 5 * noise(P, 13, 2, 7)); b.box(196, 0, 582, 246, 32, 636)
    # what's left of the last pour, still running into its moulds
    for i in range(3): z = 500 - 17 * i; cube(b, 6, 0, z - 6, 74, 9, 15, ('hewn', dict(pal='dark')) if 0 else SL, solid=None, top='stone'); b.flat((-24, 9.3, z - 9), (60, 0, 0), (0, 0, 6), 'melt', wear=0)
    b.lamp((6, 22, 482), (1., .45, .12), 48, .8, False)
    # a chain from the roof
    for i in range(24): b.hoop((168, 328 - i * 8.2, 430), 3.2, .95, BLK, 'x' if i % 2 else 'z', 4, 7, r2=5.4)
    b.pipe([(168, 134, 430), (168, 124, 430), (175, 114, 430), (168, 105, 430), (160, 112, 430)], [2.4, 2.8, 3., 2.6, .8], BLK, 7, 3); return b
# ---------------------------------------------------------------- the square
RAILS = np.array([(1010, LOW, 8), (860, LOW, 4), (640, 0, 0), (420, 0, 2), (250, 0, 10), (140, 0, 22), (40, 0, 30)], float)
def rails(b):
    import land; L = land.curve([(x, z, 0) for x, y, z in RAILS], 26); P = np.stack([L[:, 0], ramp(L[:, 0]) + 0, L[:, 1]], -1); P[:, 1] = [footing((x, y + 40, z), 80)[1] for x, y, z in P]; T = np.gradient(P, axis=0); T[:, 1] = 0; T /= np.linalg.norm(T, axis=1)[:, None]; S = np.stack([-T[:, 2], 0 * T[:, 0], T[:, 0]], -1)
    for p, s in zip(P[::1], S[::1]): r = b.r.uniform(-3, 3, 2); b.beam(p - s * (27 + r[0]) + [0, 1.2, 0], p + s * (27 + r[1]) + [0, 1.2, 0], 9, 4.4, pal='old')
    for e in (-17, 17): b.tube((P + S * e + [0, 4.6, 0])[::2], 2.6, ('metal', dict(pal='steel', shine=.5, rust=.5)), 4, up=(0, 1, 0), turn=45)
    return P, S
def cart(b, x, y, z, rot, full=True, tip=0.):
    q = b.at_((x, y, z), rot, tip); W = ('planks', dict(pal='dark', wide=13., along='u'))
    for e in (-1, 1): b.four((-40, 60, e * 28), (40, 60, e * 28), (34, 20, e * 21), (-34, 20, e * 21), W, solid='wall_nograb') if e > 0 else b.four((40, 60, -28), (-40, 60, -28), (-34, 20, -21), (34, 20, -21), W, solid='wall_nograb'); b.four((e * 40, 60, e * 28), (e * 40, 60, -e * 28), (e * 34, 20, -e * 21), (e * 34, 20, e * 21), W, solid='wall_nograb')
    for e in (-1, 1): b.four((-38, 59.6, e * -26) if e > 0 else (38, 59.6, 26), (38, 59.6, -26) if e > 0 else (-38, 59.6, 26), (33, 24, -20) if e > 0 else (-33, 24, 20), (-33, 24, -20) if e > 0 else (33, 24, 20), W)
    [b.four((e * 38, 59.6, -e * 26 * -1), (e * 38, 59.6, e * 26 * -1), (e * 33, 24, e * 20 * -1), (e * 33, 24, e * 20), W) for e in ()]; b.flat((-33, 25, -20), (66, 0, 0), (0, 0, 40), W)
    for e in (-1, 1): b.flat((-e * 38, 59.6, e * 26), (0, 0, -e * 52), (0, -36, 0), W)
    for e in (-1, 1): b.beam((-43, 60, e * 28.4), (43, 60, e * 28.4), 5, 4, skin='iron', ends=(1, 1)); b.beam((e * 41, 60, -29), (e * 41, 60, 29), 5, 4, skin='iron'); b.beam((-40, 17, e * 15), (40, 17, e * 15), 7, 8, pal='dark'); [b.beam((e * 40.4, 60, f * 28.4), (e * 34.6, 19, f * 21.4), 4, 3, (0, 0, 1), 'iron') for f in (-1, 1)]
    for f in (-23, 23): b.rod((f, 11, -25), (f, 11, 25), 2.4, IRON); [b.tube([(f, 11, e * 17 - 3), (f, 11, e * 17 + 3)], 11, SL, 14, up=(0, 1, 0), caps=(1, 1), cap=SL) for e in (-1, 1)]
    b.puff(0, 37, 0, 73, 13, 49, 'gravel_', 3.2, 2.2); b.box(-40, 0, -28, 40, 60, 28); b.back(q)          # what the crystals lie on
    return b
TRIP = (174., 400.)         # where the load's ring is at the lowest, and at the highest
def hoist():
    """one of them walks in the wheel, and what they've dug goes up to the day"""
    b = th(9020, 1.); cx, cy, cz, R = 122, 84, -112, 74; k = dict(pal='dark')
    for e in (-1, 1):
        x = cx + e * 40; [b.beam((x, cy + 12, cz), (x, 0, cz + f * 66), 13, 13, (1, 0, 0), **k) for f in (-1, 1)]; b.beam((x, 22, cz - 54), (x, 22, cz + 54), 9, 10, **k); cube(b, x, 0, cz - 66, 26, 9, 26); cube(b, x, 0, cz + 66, 26, 9, 26); b.bx(x, cy - 9, cz, 18, 20, 22, IRON)
    b.box(cx - 48, 0, cz - 56, cx + 48, 150, cz + 56); 
    b.beam((cx + 90, cy + 10, cz), (cx + 90, 0, cz - 34), 11, 11, (1, 0, 0), **k); b.beam((cx + 90, cy + 10, cz), (cx + 90, 0, cz + 34), 11, 11, (1, 0, 0), **k); b.box(cx + 80, 0, cz - 38, cx + 100, 80, cz + 38)
    p = b.part('wheel', (cx, cy, cz), 'treadwheel', low=TRIP[0], high=TRIP[1], drum=16.6); p.rod((-54, 0, 0), (92, 0, 0), 6.4, 'timber', 9, pal='oak'); p.rod((54, 0, 0), (88, 0, 0), 15, 'timber', 12, pal='oak'); [p.hoop((58 + 4.4 * i, 0, 0), 16.6, 2.2, 'rope', 'x', 5, 14) for i in range(6)]      # one of the small ones walks in it: folk.py, pebble
    for e in (-24, 24): p.hoop((e, 0, 0), R, 4.4, ('timber', dict(pal='oak')), 'x', 5, 22); [p.beam((e, np.cos(a) * R, np.sin(a) * R), (e, 0, 0), 6, 5, (1, 0, 0), pal='oak') for a in np.arange(6) * np.pi / 3 + .2]
    a = np.linspace(0, 2 * np.pi, 23)[:-1]; [p.beam((-20.5, np.cos(q) * (R - 3), np.sin(q) * (R - 3)), (20.5, np.cos(q) * (R - 3), np.sin(q) * (R - 3)), 19.5, 3.4, (0, np.cos(q), np.sin(q)), pal='old' if i % 5 else 'oak') for i, q in enumerate(a)]; p.rod((-29, 0, 0), (29, 0, 0), 10, 'timber', 10, pal='dark')
    # up over two wheels under the roof, and down into the light
    y = 516; b.beam((-176, y, 28), (176, y, 28), 20, 22, **k); [b.beam((s * 166, y - 4, 28), (s * 118, y - 74 + 74, 28), 1, 1, **k) for s in ()]; P1, P2 = vec(150, y - 22, 28), vec(14, y - 22, 28)
    for q in (P1, P2): b.rod(q - [0, 0, 7], q + [0, 0, 7], 2.6, IRON); b.tube([q - [0, 0, 3.4], q, q + [0, 0, 3.4]], [13, 11, 13], ('timber', dict(pal='oak')), 14, up=(0, 1, 0), caps=(1, 1)); [b.bx(q[0], q[1] - 4, q[2] + e * 7, 7, 26, 3, IRON) for e in (-1, 1)]
    b.rod((cx + 74, cy + 15, cz + 6), P1 + [12, 0, 0], 2., 'rope', 6, caps=(0, 0)); b.rod(P1 + [0, 12, 0], P2 + [0, 12, 0], 2., 'rope', 6, caps=(0, 0)); l = b.part('line', (2, y - 22, 28), 'load_line', by='hoist_wheel'); l.rod((0, 0, 0), (0, -100, 0), 2., 'rope', 6, caps=(0, 0))
    l = b.part('load', (2, 212, 28), 'load', by='hoist_wheel'); [l.rod((0, 0, 0), (sx * 34, -84, sz * 34), 1.5, 'rope', 5, caps=(0, 0)) for sx in (-1, 1) for sz in (-1, 1)]; l.hoop((0, 0, 0), 4.4, 1.4, IRON, 'z', 5, 10); l.bx(0, -92, 0, 78, 6, 78, ('planks', dict(pal='old', wide=13.)), rot=0); [l.bx(0, -98, e * 26, 78, 6, 8, pal='dark') for e in (-1, 1)]; q = l.at_((-14, -86, -12), 12); crate(l, 0, 0, 0, 36); l.back(q); q = l.at_((22, -86, 18), -20); crate(l, 0, 0, 0, 28); l.back(q)
    b.lamp((0, 520, 0), (.80, .95, .92), 300, 1.5, False); b.lamp((-20, 250, -20), (.74, .88, .84), 260, 1.0); b.lamp((-40, 26, -66), (1., .95, .74), 120, .8, False); return b
def square():
    b = th(9030, 1.3); rails(b); cart(b, 96, 3, 25, -6); 
    # where they eat, if that's what it is
    q = b.at_((176, 0, 186), 8); cube(b, 0, 31, 0, 176, 15, 66, PALES, wide=88.); [cube(b, e * 54, 0, 0, 30, 31, 46) for e in (-1, 1)]; [cube(b, e * 48, 0, 62, 58, 25, 32, rot=e * 3) for e in (-1, 1)]; cube(b, -6, 0, -62, 120, 25, 32)
    for x, z, s in ((-56, 10, 1.), (-14, -14, .9), (44, 12, 1.)): b.turned([(11 * s, 46 + 10 * s), (13 * s, 46 + 11 * s), (11 * s, 46 + 4 * s), (6 * s, 46)], ('slabstone', dict(pal='dark')), 13, (x, z)); b.turned([(.4, 46 + 12 * s), (6 * s, 46 + 11 * s), (11 * s, 46 + 7 * s)], ('rock', dict(pal='dark' if x else 'sand', layers=0)), 10, (x, z), rough=lambda P: 1.8 * noise(P, 6, 2, 3))
    pot(b, 74, -12, 46, .9); b.turned([(5, 60), (6, 60.4), (5, 47), (4.6, 46)], 'clay', 9, (16, 16)); b.back(q)
    # blocks that were cut and never fetched
    for x, y, z, w, h, d, r in ((-420, 0, -206, 84, 48, 60, 6), (-414, 48, -210, 62, 34, 46, -8), (-398, 0, -140, 40, 36, 40, 24), (372, TERRACE, -470, 0, 0, 0, 0), (-214, TERRACE, -400, 78, 52, 58, -10), (-208, TERRACE + 52, -404, 54, 32, 44, 9), (330, TERRACE, -360, 66, 46, 54, 14), (24, 0, 300, 0, 0, 0, 0), (520, 0, 196, 54, 34, 40, -22), (-486, 0, 262, 66, 60, 50, 12), (536, 0, -190, 58, 40, 44, 8)):
        if w: cube(b, x, y, z, w, h, d, PALES if y >= TERRACE else HW, r)
    # one still on its sledge
    q = b.at_((-214, 0, -64), 62); [b.beam((-62, 7, e * 19), (62, 7, e * 19), 9, 9, pal='dark') for e in (-1, 1)]; [b.beam((x, 13, -26), (x, 13, 26), 10, 5, pal='old') for x in (-40, 0, 40)]; cube(b, 2, 16, 0, 88, 46, 44, HW); [b.tube([(x, 15, -25), (x, 63, -23), (x, 63.6, 23), (x, 15, 25)], 1.7, 'rope', 6, up=(1, 0, 0)) for x in (-22, 26)]; b.tube([(62, 9, 0), (84, 3, 8), (98, 1.8, -6), (112, 1.8, 4)], 1.8, 'rope', 6, up=(0, 1, 0)); b.box(-62, 0, -24, 62, 16, 24); b.back(q); return b
# ---------------------------------------------------------------- the houses, inside
def local(h, seed, fine=1.5): b = th(seed, fine); b.frame(h[:3], h[3]); return b
def little_head(b, x, y, z, s, rot=0., skin=PALES):
    """the king again, as large as a loaf"""
    q = b.at_((x, y, z), rot); b.turned([(.3, 21 * s), (7 * s, 19 * s), (9.6 * s, 13 * s), (8.6 * s, 7 * s), (10 * s, 2 * s), (9 * s, 0)], skin, 10, wob=lambda a, v: 1 + .08 * np.cos(2 * a)); b.tube([(-8 * s, 13 * s, 5 * s), (0, 13.6 * s, 10.4 * s), (8 * s, 13 * s, 5 * s)], [1.8 * s, 2.4 * s, 1.8 * s], skin, 6, up=(0, 1, 0)); b.tube([(0, 13 * s, 9 * s), (0, 8.6 * s, 11.6 * s)], [1.6 * s, 2.6 * s], skin, 6, caps=(0, 1), cap=skin); b.flat((-5.4 * s, 6.4 * s, 9.7 * s), (10.8 * s, 0, 0), (0, -2 * s, 0), 'black', wear=0); [b.tube([(e * 6 * s, 4 * s, 8.6 * s), (e * 6.6 * s, 10 * s, 10 * s)], [1.3 * s, .3 * s], skin, 5) for e in (-1, 1)]; b.hoop((0, 18.4 * s, 0), 8 * s, 1.2 * s, skin, 'y', 5, 12); return b.back(q)
def king_in():
    b = local(KING, 9040); cube(b, -62, 0, -8, 40, 38, 92, HW, 8); [little_head(b, x, 38, z, s, r) for x, z, s, r in ((-62, -40, 1.1, 70), (-58, -10, .8, 100), (-66, 22, 1.25, 84))]; b.rod((-54, 39.4, 4), (-46, 39.4, 16), 1.4, IRON); b.rod((-70, 39.6, 4), (-56, 39.6, -2), 1.8, pal='pale')
    q = b.at_((0, 0, -84)); cube(b, 0, 0, 0, 78, 22, 40, HW); coals(b, 0, 22.5, 0, 16, 7); fires(b, 0, 25, 0, 1.25); [cube(b, e * 30, 22, 0, 12, 14, 34, HW) for e in (-1, 1)]; b.back(q); b.lamp((0, 74, -62), FIRE_, 125, 1.9); b.lamp((0, 150, -8), (1., .62, .28), 80, .9, False)
    q = b.at_((66, 0, -10), -6); cube(b, 0, 0, 0, 50, 20, 112, HW); b.puff(0, 20, 6, 46, 9, 92, 'gravel_', 3.2, 2.2); cube(b, 0, 20, -46, 34, 13, 16, PALES); b.sheet(lambda x, z: 30.4 - 9 * np.abs(x / 23) ** 6, 47, 52, ('cloth', dict(cols=('#5a3a4c', '#8c7a5c'), wide=13.)), 9, 7); b.back(q)
    little_head(b, 46, 0, 62, 2.1, -40); b.turned([(14, 26), (15, 26.6), (10, 0)], ('planks', dict(pal='pale', wide=6.)), 12, (-42, 62)); b.turned([(.4, 27), (9, 26), (13.6, 23)], 'sand_', 10, (-42, 62)); b.box(-56, 0, 50, -30, 26, 74)
    # by the ear that isn't one yet: a scaffold, and what he stands on
    F = lambda *p: vec(*p); k = dict(pal='old'); x0, x1, z0, z1, y = 176, 262, -30, 96, 168
    for x in (x0 + 6, x1 - 6):
        for z in (z0 + 6, z1 - 6): b.beam((x, y + (46 if x > x0 + 9 else 0), z), (x, -61 if z > 60 and x > x0 + 9 else 0, z + (z > 60 and x > x0 + 9) * 7), 9, 9, (0, 0, 1), pal='dark')          # one in front stands below, on the square
    for z in (z0 + 6, z1 - 6): b.beam((x0 - 4, y - 8, z), (x1 + 4, y - 8, z), 8, 9, pal='dark'); b.beam((x0 + 6, 12, z), (x1 - 6, y - 20, z), 5, 6, (0, 0, 1), pal='dark')
    n = 8; [b.beam((x0 + 5.4 + i * 10.8, y - 1.7, z0 - 4 + b.r.uniform(-3, 3)), (x0 + 5.4 + i * 10.8, y - 1.7, z1 + 4 + b.r.uniform(-3, 3)), 10, 3.4, **k) for i in range(n)]; b.flat((x0, y, z0 - 2), (x1 - x0, 0, 0), (0, 0, z1 - z0 + 4), 'black', draw=False, solid='wood'); b.beam((x1 - 6, y + 40, z0), (x1 - 6, y + 40, z1), 5, 6, **k)
    q = b.at_((219, -60, z1 + 5)); ladder(b, 0, 0, 0, y + 60, 34, 9); b.back(q); b.flat((x0, y - 13, z1 + 2), (x1 - x0, 0, 0), (0, 13 - y, 0), 'black', draw=False, solid=None) if 0 else None; return b
def drums_in():
    b = local(DRUMS, 9050); q = b.at_((-58, 0, -34), 32); cube(b, 0, 0, 0, 56, 18, 104); b.puff(0, 18, 4, 50, 9, 88, 'gravel_', 3.2, 2.2); cube(b, 0, 18, -42, 36, 14, 15, PALES); b.sheet(lambda x, z: 28.2 - 9 * np.abs(x / 25) ** 6, 51, 46, ('cloth', dict(cols=('#7a3a22', '#b89a64', '#4a5a4c'), wide=11.)), 9, 7); b.back(q)
    q = b.at_((44, 0, -66), -30); cube(b, 0, 0, 0, 50, 11, 44); b.puff(0, 10, 0, 44, 9, 38, 'gravel_', 3, 2.2); b.sheet(lambda x, z: 20.4 - 8 * np.abs(x / 21) ** 6, 42, 24, ('quilt', {}), 8, 5); little_head(b, 12, 19, -12, .42, 20); b.back(q)
    q = b.at_((62, 0, 14), 90); cube(b, 0, 24, 0, 66, 9, 34, PALES); [cube(b, e * 20, 0, 0, 16, 24, 26) for e in (-1, 1)]; b.turned([(12, 45), (14, 46), (11, 38), (6, 33)], ('slabstone', dict(pal='dark')), 13, (-12, 0)); b.turned([(.3, 47), (7, 46), (11.6, 42)], ('rock', dict(pal='dark', layers=0)), 10, (-12, 0), rough=lambda P: 1.6 * noise(P, 6, 2, 3)); b.turned([(4, 44), (5, 44.4), (4, 34), (3.6, 33)], 'clay', 9, (14, 6)); b.back(q)
    # his collection, by size
    q = b.at_((8, 0, -94), 0); cube(b, 0, 0, 0, 84, 30, 14) if 0 else None; b.back(q)
    for i in range(9): a = np.radians(196 + i * 6.4); r = 2.2 + .62 * i; b.ball(np.sin(a) * 88 * -1, r * .7, np.cos(a) * 88, r, ('rock', dict(pal=('grey', 'sand', 'cold', 'warm')[i % 4], layers=0)), .72, 9, 6)
    b.beam((-88, 136, 0), (88, 136, 0), 10, 11, pal='dark'); hang(b, 0, 131, 0, 14, 115, 1.55, 1.5)
    # a cart small enough to pull, and what's in it is a stone, of course
    q = b.at_((8, 0, 34), 40); b.bx(0, 7, 0, 24, 9, 15, ('planks', dict(pal='red', wide=5., along='u'))); [b.tube([(e * 7, 5, f * 8 - 1.2), (e * 7, 5, f * 8 + 1.2)], 5, 'slabstone', 10, up=(0, 1, 0), caps=(1, 1), cap='slabstone') for e in (-1, 1) for f in (-1, 1)]; b.ball(0, 18, 0, 6, ('rock', dict(pal='sand', layers=0)), .8, 9, 6); b.tube([(12, 9, 0), (24, 2, 3), (34, 1.4, -4)], .9, 'rope', 5, up=(0, 1, 0)); b.box(-12, 0, -8, 12, 16, 8); b.back(q)
    for a, y in ((-42, 205), (18, 212), (70, 204), (-16, 306), (40, 300)): c = (9, -7) if y < 262 else (-8, 6); d = yaw(a) @ vec(0, 0, 1); q = b.at_(d * 104 + [0, y, 0], a); b.flat((-15, 20, 0), (30, 0, 0), (0, -40, 0), ('pane', dict(col='#ffa648', lead=9., bright=1.05)), wear=0); b.back(q)
    return b
def lintel_in():
    b = local(LINTEL, 9060)
    for i, x in enumerate((-88, 0, 88)):
        q = b.at_((x, 0, -26), (3, -2, 2)[i]); cube(b, 0, 0, 0, 72, 9, 112, SL); [cube(b, e * 32, 9, 0, 9, 15, 112, SL) for e in (-1, 1)]; [cube(b, 0, 9, e * 51, 55, 15, 9, SL) for e in (-1, 1)]; b.patch(lambda u, v: np.stack([(u - .5) * 55, 16 + 5 * np.sin(np.pi * u) * np.sin(np.pi * v) - (5 if i == 1 else 0) * np.exp(-((u - .5) * 3) ** 2 - ((v - .55) * 2.2) ** 2), (v - .5) * 93], -1), (55, 93), 'gravel_', 6, 9, wear=.3); cube(b, 0, 18, -38, 36, 9, 15, SL, rot=4); b.back(q)
    b.beam((-120, 148, 40), (120, 148, 40), 11, 11, pal='dark'); hang(b, -46, 143, 40, 12, 105, 1.25, 1.5); hang(b, 58, 143, 40, 20, 90, .9, 1.3)
    for i, x in enumerate((-116, -100, 116)):       # picks, stood against the wall
        z = 70; b.rod((x, 0, z - 22), (x + 3, 84, z + 6), 2.5, pal='pale'); b.pipe([(x + 3 - 26, 72, z + 5), (x + 3, 85, z + 6), (x + 3 + 26, 74, z + 5)], [1., 4., 1.], IRON, 6, 4)
    q = b.at_((104, 0, 66), -12); crate(b, 0, 0, 0, 32); b.back(q); basket(b, -118, 176, 0, 92, 105, .95); q = b.at_((112, 0, 172), 14); cube(b, 0, 0, 0, 92, 24, 34, SL); b.back(q); return b
def geode_in():
    b = local(GEODE, 9070); q = b.at_((0, 9, -62)); cube(b, 0, 0, 0, 74, 24, 46, SL); b.sheet(lambda x, z: 25.6 - 17 * (np.abs(x) > 36) * 1., 76, 42, ('cloth', dict(cols=('#4a2a6c', '#8a7ab0', '#c8b070'), wide=12.)), 12, 5); b.back(q)
    for x, z, h in ((-54, -30, 13), (-61, -20, 9), (-47, -22, 7), (56, -34, 11), (62, -22, 15)): b.candle(x, 10, z, h, 2.6, lamp=False)
    b.lamp((-52, 34, -18), (1., .66, .40), 52, .7, False); b.lamp((0, 96, 8), VIO, 150, 1.5); q = b.at_((34, 7, 22), 20); b.turned([(15, 9), (17, 9.6), (13, 3), (8, 0)], ('slabstone', dict(pal='dark')), 14); b.disc((0, 7.4, 0), (0, 1, 0), 14.6, ('brew', dict(col='#8a50e0')), sides=14, wear=0); b.back(q); return b
# ---------------------------------------------------------------- the mine
def face(d, y, c=(MINE[0], MINE[1]), start=60.):
    """how far out from the chamber's middle its wall is that way, at that height"""
    a = np.radians(d); r = np.arange(start, 420, 1.5); P = np.stack([c[0] + np.sin(a) * r, 0 * r + y, c[1] + np.cos(a) * r], -1); s = solid(P) > 0; return P[np.argmax(s)] if s.any() else P[-1]
POCKET = 57.               # which way the high pocket lies
def dug():
    b = th(9080, 1.1); k = dict(pal='dark')
    for x in (664, 748, 838):
        y = ramp(x); [b.beam((x, y + 158, s * 55), (x, y - 4, s * 59), 14, 15, (1, 0, 0), **k) for s in (-1, 1)]; b.beam((x, y + 165, -70), (x, y + 165, 70), 15, 16, **k); [b.beam((x, y + 126, s * 55), (x, y + 158, s * 30), 8, 8, (1, 0, 0), **k) for s in (-1, 1)]; [b.box(x - 7, y, s * 58 - 8, x + 7, y + 150, s * 58 + 8) for s in (-1, 1)]
    hang(b, 706, ramp(706) + 198, 34, 40, 105, 1.); hang(b, 880, LOW + 198, -30, 38, 105, .9)
    cart(b, 958, LOW + 4, 5, 2, False)
    for x, y, z, r, p, th_ in ((MINE[0], 150, -10, 200, .80, True), (930, 20, -190, 110, .85, True), (1250, 10, -130, 120, .95, True), (1130, 0, 190, 100, .75, True)): b.lamp((x, y, z), (.78, .70, 1.) if y > 100 else (.64, .46, 1.), r, p, th_)
    # up to the pocket
    f = face(POCKET, LOW + 60); d = unit(f - [MINE[0], f[1], MINE[1]]); q = b.at_((f[0], LOW, f[2]), POCKET + 180); ladder(b, 0, 3, 0, 90, 36, 7); b.back(q); q = b.at_((1000, LOW, 206), 24); crate(b, 0, 0, 0, 38); b.back(q); q = b.at_((1040, LOW, 226), -12); crate(b, 0, 0, 0, 30); b.back(q)
    g = face(150, LOW + 60); hang(b, 1120, 150, 130, 0, 80, .001, .1) if 0 else None; basket(b, 1000, -178, LOW, 92, 110, .9)
    for i, (x, z, a) in enumerate(((1196, -150, 30), (1212, -138, -24))): y = footing((x, LOW + 60, z))[1]; b.rod((x - 30, y + 2, z), (x + 34, y + 3, z + a), 2.4, pal='pale'); b.pipe([(x + 34 - a * .8, y + 3, z + a + 22), (x + 36, y + 4, z + a), (x + 32 + a * .8, y + 3, z + a - 22)], [1, 3.8, 1], IRON, 6, 4)
    return b
PARTS = [('way_in', way_in, 0), ('forge', forge, 0), ('hoist', hoist, 0), ('square', square, 0), ('king', king_in, KING), ('drums', drums_in, DRUMS), ('lintel', lintel_in, LINTEL), ('geode', geode_in, GEODE), ('dug', dug, 0)]
# ---------------------------------------------------------------- amethyst
def clusters():
    """[(where, which way, how many, how thick, how long, how far they spread, seed)]"""
    r = np.random.default_rng(88); C = []; m = np.array([MINE[0], 40., MINE[1]])
    for i in range(46):         # on the walls and the roof of the chamber, thickest away from the way in
        a, y = r.uniform(-165, 165) + 90, r.uniform(LOW + 10, 190)
        if abs((a % 360) - 270) < 30 or abs((a % 360) - POCKET) < 13 and y < 120: continue
        p = face(a, y); d = unit(m + [0, r.uniform(-40, 70), 0] - p); s = r.uniform(.55, 1.25); C.append((p, d, r.integers(4, 9), 7.5 * s, 46 * s, 1.1, 100 + i))
    for a, s in ((168, 2.6), (118, 2.1), (72 + 90 + 50, 1.9)): p = face(a, LOW + 12); p[1] = LOW - 6; d = unit(unit(m * [1, 0, 1] - p * [1, 0, 1]) * .55 + [0, 1, 0]); C.append((p + d * [1, 0, 1] * 14, d, 11, 11 * s, 74 * s, 1.0, int(a)))
    for x, z, s in ((1030, -80, 1.2), (1120, 40, 1.5), (1185, -60, 1.1)):       # from the roof
        y = np.arange(100, 400, 2.); q = solid(np.stack([0 * y + x, y, 0 * y + z], -1)) > 0; C.append((vec(x, y[np.argmax(q)], z), unit([.1, -1, .05]), 8, 9 * s, 62 * s, .9, int(x)))
    c = np.array([0, 88., -8])
    for i in range(60):         # and in the great geode
        z = 1 - 2 * (i + .5) / 60; t = i * 2.4; q = np.sqrt(1 - z * z); d = np.array([q * np.sin(t), z, q * np.cos(t)]); p = c + d * 40
        for _ in range(60):
            if geode(p[None])[0] > 0 or np.abs(p).max() > 190: break
            p = p + d * 2.5
        if np.abs(p).max() > 180 or p[1] < 12 or (d @ [0, .3, .95]) > .45: continue
        C.append((to(GEODE, p + d * 2), turned(GEODE[3]) @ unit(-d + r.normal(0, .12, 3)), r.integers(3, 7), 6 * r.uniform(.7, 1.2), 25 * r.uniform(.6, 1.2), 1.2, 300 + i))
    for i in range(12): a = r.uniform(0, 6.28); q = np.array([np.sin(a) * 40, 30 - 12 * r.uniform(0, 1.4), np.cos(a) * 40]); C.append((to(HALF, tilt(np.array([q + [0, 8, 0]]), (0, 30, 0), -14, 0, 10)[0]), unit(vec(-np.sin(a) * .6, 1, -np.cos(a) * .6)), 4, 5, 20, 1.2, 400 + i))
    for x, y, z, s in ((96, 58, 25, 1.), (958, LOW + 62, 5, .8)):       # heaped in the carts
        for i in range(12): C.append((vec(x + r.uniform(-26, 26), y - 8, z + r.uniform(-14, 14)), unit(vec(r.normal(0, .8), 1, r.normal(0, .8))), 2, 5.4 * s, 24 * s, .8, 500 + i))
    for x, z, s in ((600, 128, .9), (618, -108, 1.), (706, 62, .8), (790, -66, .9), (446, 250, .7), (598, 300, 1.)): p = footing((x, ramp(x) + 80, z)); C.append((p - [0, 4, 0], unit([r.normal(0, .2), 1, r.normal(0, .2)]), 6, 6 * s, 30 * s, 1.1, int(x)))
    return C
def backed(p):
    """whether there's stone enough behind it: at the rims of the great geode and of its other half there isn't"""
    p = p[None]; q = back(GEODE, p) - [0, 84., -14]; h = tilt(back(HALF, p), (0, 30, 0), 14, 0, -10)
    if np.abs(q).max() < 200: return min(egg(q, (0, 0, 0), (170, 156, 158))[0], 66 - (q @ np.array([.10, .30, .95]))[0]) > 17
    if np.abs(h).max() < 100: return min(egg(h, (0, 42, 0), (78, 70, 74))[0], 46 - h[0, 1]) > 11
    return True
def rooted(p, a, d, deep):
    """back, the way the wall is, till its foot is in the rock it grew out of; in the carts, where they're heaped, it stays. None: there's no rock there"""
    if min(abs(p[0] - 96), abs(p[0] - 958)) < 40 and p[1] > -10 and abs(p[2] - 15) < 32: return p
    for w in (d, a, unit(a + d)):
        P = p - w * np.arange(0, 64, 1.5)[:, None]; s = solid(P)
        for h, f in ((GEODE, geode), (HALF, half)): s = np.maximum(s, f(back(h, P)))
        k = s > deep * .8 + 3.5          # the rock that's drawn is a little coarser than the rock that's meant
        if k.any() and backed(P[np.argmax(k)]): return P[np.argmax(k)]
def crystals():
    """their triangles: (points, corners, where on the sheet, how far up each point is from its foot), and of the large ones what one bumps into"""
    V, F, U, T, big = [], [], [], [], []; n = 0
    for at, d, m, r, L, spread, seed in clusters():
        g = np.random.default_rng(seed); d = unit(d)
        for i in range(m):
            q = g.normal(0, 1, 3); q = unit(q - d * (q @ d)); f = np.sqrt((i + .15) / m); a = unit(d + q * .75 * f * spread); w = r * g.uniform(.6, 1.1) * (1 - .35 * f); l = L * g.uniform(.6, 1.15) * (1 - .45 * f) + 5; p = rooted(at + q * r * 1.9 * f * spread - a * r * 1.2, a, d, r * .9)
            if p is None: continue
            x = unit(np.cross(a, (0, 1, 0) if abs(a[1]) < .9 else (1, 0, 0))); y = np.cross(a, x); ph = g.uniform(0, 1); c = (np.arange(6) + ph) * np.pi / 3; W = 1 + .22 * np.cos(2 * c + g.uniform(0, 6)); ring = lambda t, k: p + a * l * t + (np.outer(np.cos(c) * W, x) + np.outer(np.sin(c) * W, y)) * w * k; hi = .74 + .07 * np.cos(c + g.uniform(0, 6))
            A, B, tip = ring(0, .92), ring(hi[:, None], 1.), p + a * l + x * w * g.uniform(-.25, .25); 
            for j in range(6):
                k = (j + 1) % 6; col = g.integers(8); u0, u1 = (col + .04) / 8, (col + .96) / 8; q_ = [A[j], A[k], B[k], B[j], tip]; V += q_; U += [(u0, 1.), (u1, 1.), (u1, 1 - hi[k]), (u0, 1 - hi[j]), ((u0 + u1) / 2, 0.)]; T += [0, 0, hi[k], hi[j], 1]; F += [(n, n + 1, n + 2), (n, n + 2, n + 3), (n + 3, n + 2, n + 4)]; big += [r > 18] * 3; n += 5
    V, F = np.array(V), np.array(F); return V, F, np.array(U), np.array(T), np.array(big)
def crystal_sheet():
    """eight faces of a crystal, side by side: dark at the foot, clear at the tip, with what grew into them"""
    H, W = 256, 512; y, x = np.mgrid[0:H, 0:W]; i = x // 64; u = (x % 64 + .5) / 64; v = 1 - (y + .5) / H; P = np.stack([x / 9., y / 60., i * 7.3], -1); s = noise(P, 1., 3, 3); q = noise(np.stack([x / 15., y / 17., i * 3.1], -1), 1., 3, 4); b = np.abs(noise(np.stack([x / 40., y / 5., i * 9.], -1), 1., 2, 5)); from lib import ramp, sm
    t = .10 + .62 * v ** 1.15 + .10 * s + .14 * q * (1 - v) + .07 * (hsh(i, 3.) - .5) * 2 - .10 * (u - .5); t = t + .18 * sm(.10, .03, np.abs(u - .30 - .05 * np.sin(v * 7 + i))) * v - .10 * sm(.10, .02, b) * sm(.8, .3, v); c = ramp(t, '#1a0a34', '#4c2290', '#8a50d4', '#c39cf4', '#f4e8ff'); e = np.minimum(u, 1 - u); c = c * (.80 + .20 * sm(0, .10, e))[..., None] + (sm(.055, .02, e) * (u < .5) * (.15 + .4 * v))[..., None] * np.array([.8, .7, 1.]); return (np.clip(c, 0, 1) * 255).astype(np.uint8)
from buildings.skins import hsh
