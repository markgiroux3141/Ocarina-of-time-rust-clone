"""What stands along a wall, or hangs on it."""
from objects.kit import *
from objects.designs.store import jug, basket_
def case(b, w, h, d, shelves, pal='dark', t=2.2, back=True, head=True, foot=4., solid=True):
    """an open case; gives how high each board is"""
    k = dict(pal=pal); [b.bx(e * (w / 2 - t / 2), 0, 0, t, h, d, 'planks', wide=99., **k) for e in (-1, 1)]; back and b.flat((-w / 2, h, -d / 2 + 1), (w, 0, 0), (0, -h, 0), ('planks', dict(pal='pitch', wide=9.))); b.flat((w / 2, h, -d / 2), (-w, 0, 0), (0, -h, 0), 'planks', **k); Y = list(np.linspace(foot, h - t, shelves + 1)); [b.bx(0, y, .4, w - 2 * t + .2, 1.6, d - 1.4, 'timber', **k) for y in Y[:-1]]; b.bx(0, 0, 0, w - .4, foot, d - 1, **k)
    if head: b.bx(0, h - t, 0, w, t, d, **k); b.bx(0, h, .8, w + 4, 2, d + 3.4, **k); b.bx(0, h + 2, 1.2, w + 6, 1.6, d + 5, **k)
    solid and b.box(-w / 2, 0, -d / 2, w / 2, h, d / 2); return [y + 1.6 for y in Y[:-1]]
def bookcase():
    """nobody's read more than half of them"""
    b = Thing(1301); w, h, d = 62, 96, 15; Y = case(b, w, h, d, 5)
    for i, y in enumerate(Y):
        if i == 2: books(b, -28, 6, y, 5, 13.6); pile(b, 17, y, 1, 4, 13, 9)
        elif i == 4: books(b, -10, 28, y, 5, 13.6); skull(b, (-20, y + 5.6, 1), .42, 14)
        else: books(b, -28, 28, y, 5, 14.6, gone=.08)
    return b
def lowcase():
    """for by a bed, or under a window"""
    b = Thing(1302); w, h, d = 54, 36, 14; Y = case(b, w, h, d, 2, 'oak', head=False); b.bx(0, h, .4, w + 3, 2, d + 2, ('planks', dict(pal='oak', wide=8.))); books(b, -24, 24, Y[0], 4.6, 12.4); books(b, -24, 4, Y[1], 4.6, 12.6); jug(b, 14, 0, .5, None, Y[1]); y = pile(b, -15, h + 2, 0, 3); flowers(b, 14, h + 2, 0, .8); return b
def flowers(b, x, y, z, s=1., cols=('#d84868', '#e8b838', '#7868c8'), n=9, vase=True, pal=('#0c1c2c', '#1c3c5c', '#34648c', '#6c98b8', '#c0d8e0'), h=20.):
    """in a vase"""
    if vase: b.turned([(2.4 * s, y + 10 * s), (3.4 * s, y + 10.6 * s), (2.4 * s, y + 8.4 * s), (4.4 * s, y + 5 * s), (4 * s, y + 2 * s), (2.6 * s, y)], 'clay', 12, (x, z), pal=pal); b.disc((x, y + 9.6 * s, z), (0, 1, 0), 2.6 * s, 'black', sides=10); y += 9 * s
    for i in range(n):
        a = i * 2.4; r = 2.1 * np.sqrt(i) * s; H = (h * .62 - i * .55 + b.r.uniform(-1, 1)) * s; p = (x + np.sin(a) * r, y + H, z + np.cos(a) * r); b.rod((x + np.sin(a) * .8 * s, y, z + np.cos(a) * .8 * s), p, .22 * s, 'leaves', 4, (0, 0), wear=0); d = unit(vec(np.sin(a) * .7, .55, np.cos(a) * .7)); k = ('bloom', dict(col=cols[i % len(cols)], n=(5, 6, 8)[i % 3])); q = np.degrees(np.arctan2(d[0], d[2])); b.disc(p, tuple(d), 2.5 * s, k, sides=8, two=True, wear=0, dens=1.5, up=(0, 1, 0))
        if i % 2: b.card((x + np.sin(a + 1) * r * .9, y + H * .8, z + np.cos(a + 1) * r * .9), 2.6 * s, H * .7, np.degrees(a), 'leaf', wear=0)
    return b
def dresser():
    """for the good plates"""
    b = Thing(1303); w, d, h = 66, 20, 32; k = dict(pal='bleached'); b.bx(0, 3, 0, w, h - 3, d, ('planks', dict(pal='bleached', wide=12.)), solid=True); b.bx(0, h, .6, w + 3, 2, d + 2.4, ('planks', dict(pal='pale', wide=8.))); [b.bx(e * (w / 2 - 2), 0, 0, 4, 4, d - 1, **k) for e in (-1, 1)]; [(b.flat((x - 15.4, h - 9, d / 2 + .2), (30.8, 0, 0), (0, 13 - h, 0), ('carved', dict(pal='bleached', what='panel', n=2)), dens=.8), b.flat((x - 15.4, h - 1, d / 2 + .2), (30.8, 0, 0), (0, -7.4, 0), ('carved', dict(pal='bleached', what='panel'))), [b.ball(x + q, y, d / 2 + .8, 1., BRASS, sides=7, n=5) for q, y in ((0, h - 4.6), (-3, 14), (3, 14))]) for x in (-16, 16)]
    H = 88; [b.bx(e * (w / 2 - 1), h + 2, -d / 2 + 5, 2.2, H - h - 2, 10, 'planks', wide=99, **k) for e in (-1, 1)]; b.flat((-w / 2, H, -d / 2 + .6), (w, 0, 0), (0, h - H, 0), ('planks', dict(pal='bleached', wide=8.))); b.bx(0, H, -d / 2 + 5.6, w + 4, 3, 13, **k)
    for j, y in enumerate((h + 20, h + 38)):
        b.bx(0, y, -d / 2 + 5, w - 3, 1.6, 9.4, **k)
        for i in range(5): x = -25 + 12.5 * i; q = b.at_((x, y + 1.8 + 5.6, -d / 2 + 3.4), 0, -78 + 90 - 26); b.back(q); q = b.at_((x, y + 7, -d / 2 + 2.9), 0, 76); b.turned([(3.2, .3), (3.8, .5), (5.6, 1.5), (5.2, .4), (3, -.4)], ('glazed', dict(size=5.6)) if (i + j) % 2 else ('pearl', {}), 14, wear=0); b.disc((0, .34, 0), (0, 1, 0), 3.8, ('glazed', dict(size=7.6, col='#2c5890' if (i + j) % 2 else '#a83c34')), sides=14, wear=0); b.back(q)
        [(cup(b, -21 + 10.5 * i, y - 5.4, -d / 2 + 8, .8, ('glazed', dict(size=4.)), wear=0), b.rod((-19 + 10.5 * i, y, -d / 2 + 8), (-19 + 10.5 * i, y - 2.2, -d / 2 + 8), .2, IRON, 4)) for i in range(5)]
    jug(b, -22, 1, .5, None, h + 2); b.turned([(6, h + 5.6), (6.6, h + 6), (6, h + 4), (3, h + 2)], 'clay', 14, (18, 2)); [apple(b, 18 + x, h + 4.8, 2 + z, 1.9, c) for x, z, c in ((0, 0, '#b8281c'), (3, 1, '#8cac28'), (-2.6, 1.8, '#b8281c'), (0, -3, '#d8a030'))]; return b
def wardrobe():
    """its doors open. Look under the coats"""
    b = Thing(1304); w, d, h = 56, 26, 98; P = ('planks', dict(pal='red', wide=9.)); k = dict(pal='red'); i = 2.4; [b.bx(e * (w / 2 - i / 2), 4, 0, i, h - 4, d, P) for e in (-1, 1)]; b.bx(0, 4, -d / 2 + 1, w - 4, h - 4, 2, P); b.bx(0, h - i, 0, w - 4, i, d, P); b.bx(0, 4, 0, w - 4, 3, d, P); b.bx(0, h, 1, w + 5, 3, d + 5, **k); b.bx(0, h + 3, 1.6, w + 8, 2, d + 7, **k); b.oval((0, h + 7, d / 2 + 1), 26, 13, ('carved', dict(pal='red', what='sun'))); b.oval((0, h + 7, d / 2), 26, 13, 'timber', turn=180, **k); [b.ball(e * (w / 2 - 4), 2, f * (d / 2 - 4), 3.2, 'timber', .8, 9, 6, **k) for e in (-1, 1) for f in (-1, 1)]
    b.rod((-w / 2 + 2, h - 12, 0), (w / 2 - 2, h - 12, 0), .9, 'timber', pal='pale')
    for j, (x, c, L) in enumerate(((-19, '#2c4a3c', 52), (-11, '#6c2a24', 60), (-3, '#28365c', 46), (6, '#7c6844', 58), (14, '#3c2c44', 50))): b.puff(x, h - 16 - L, 0, 6.5, L, 19, ('cloth', dict(cols=(c,), fold=1.6)), 3, 7, 14, 7, rot=b.r.uniform(-9, 9)); b.pipe([(x, h - 16, 0), (x, h - 12.6, .6), (x, h - 11, -.4)], .35, IRON, 5, 2)
    for e, n in ((-1, 'left'), (1, 'right')):
        q = b.part(n, (e * (w / 2 - .4), 4, d / 2), 'door', dict(radius=0) if e > 0 else dict(radius=14, height=60), opens=-112 * -e, **({} if e < 0 else {'with': '~left'})); W = w / 2 - .8; q.bx(-e * W / 2, 1, .9, W, h - 6, 1.8, P); q.flat((-e * W / 2 - W / 2 + .6, h - 6, 1.9), (W - 1.2, 0, 0), (0, 8 - h, 0), ('carved', dict(pal='red', what='panel', m=2))); q.ball(-e * (W - 3), 44, 2.8, 1.5, BRASS, sides=8, n=6)
    b.box(-w / 2, 0, -d / 2, w / 2, h, d / 2 + 2); return b
def drawers():
    b = Thing(1305); w, d, h = 48, 22, 38; k = dict(pal='oak'); b.bx(0, 4, 0, w, h - 6, d, ('planks', dict(pal='oak', wide=12.)), solid=True); b.bx(0, h - 2, .5, w + 3, 2.4, d + 2, ('planks', dict(pal='oak', wide=8.))); [b.leg(e * (w / 2 - 3), f * (d / 2 - 3), 5, 2.2, **k) for e in (-1, 1) for f in (-1, 1)]
    for j, y in enumerate((6, 16, 26)): o = 5.4 if j == 1 else .6; b.bx(0, y, d / 2 - 1.2 + o - .6, w - 4, 8.8, 1.6, ('carved', dict(pal='oak', what='panel', n=2, along='u'))) if o < 1 else (b.bx(0, y, d / 2 + 3.6, w - 4, 8.8, 1.6, ('carved', dict(pal='oak', what='panel', n=2, along='u'))), b.bx(0, y + .4, d / 2 + .6, w - 6, 6.4, 5, ('timber', dict(pal='pale'))), b.puff(-8, y + 4.4, d / 2 + 1.6, 18, 5, 5, ('cloth', dict(cols=('#d8d0b8', '#7a4c4c'), wide=3.))), b.flat((3, y + 7, d / 2 + 4.6), (11, 0, 0), (1.4, -8.4, 1.4), ('cloth', dict(cols=('#d8d0b8',))), two=True)); [b.ball(x, y + 4.6, d / 2 + 1 + (4 if j == 1 else 0), 1.1, BRASS, sides=8, n=5) for x in (-11, 11)]
    b.candle(-16, h + 1.2, 0, 6, 1.3); plate(b, -16, h + .4, 0, 3.4, BRASS); y = h + .4; b.bx(8, y, -5, 13, 16, 1.4, 'timber', pal='dark'); b.flat((3, y + 14.4, -4.1), (10, 0, 0), (0, -12.4, 0), ('picture', dict(what='lady')), wear=0); return b
def alchemy():
    """shelves of what one shouldn't drink"""
    b = Thing(1306); w, h, d = 58, 86, 15; Y = case(b, w, h, d, 4, 'pitch'); C = ('#c03838', '#38a048', '#3868c0', '#c8a020', '#8c38b0', '#28a8a0', '#d86820', '#9cc820')
    from buildings.designs.mire import eyeball
    for j, y in enumerate(Y):
        x = -24.
        while x < 25:
            s = b.r.uniform(.72, 1.12); q = b.r.uniform(); z = b.r.uniform(-1.5, 2.5)
            if j == 1 and abs(x - 4) < 5: b.turned([(4.6, y + 12), (4.8, y + 11), (4.8, y + .5), (4.4, y)], ('glass', dict(col='#a8b84c', fill=.9, glow=.35)), 12, (x + 2, 1), wear=0); b.cyl(x + 2, y + 12, 1, 4.4, 1.6, ('sawn', {}), sides=10); eyeball(b, (x + 2, y + 6, 4.4), (0, .1, 1), 2.8, '#58a0c8', lids=False); x += 12; continue
            if q < .12: skull(b, (x + 1.5, y + 4.8, 1), .36, b.r.uniform(-30, 30)); x += 10; continue
            if q < .24: books(b, x - 3, x + 7, y, 4, 13); x += 13; continue
            bottle(b, x, y, z, s, C[int(b.r.integers(8))], int(b.r.integers(5)), b.r.uniform(.4, .8), .28); x += 7 * s + 1.8
    b.ball(-14, h + 9.4, 1, 5.6, ('glass', dict(col='#6c48c0', fill=1., glow=.4)), wear=0); b.turned([(4, h + 5.4), (3, h + 4.6), (5, h + 3.6)], BRASS, 12, (-14, 1)); None; return b
def winerack():
    b = Thing(1307); w, h, d = 56, 58, 18; k = dict(pal='dark'); [b.bx(e * (w / 2 - 1.4), 0, 0, 2.8, h, d, 'planks', **k) for e in (-1, 1)]; b.bx(0, h, 0, w + 2, 2.6, d + 2, 'planks', **k); b.bx(0, 0, 0, w - 4, 3, d - 1, **k); b.flat((-w / 2, h, -d / 2 + .5), (w, 0, 0), (0, -h, 0), 'planks', pal='pitch'); n = 5; s = (w - 5) / n
    for j in range(5):
        y = 5 + j * 10.6; b.bx(0, y - 1.6, d / 2 - 2, w - 5, 1.8, 1.8, pal='oak'); b.bx(0, y - 1.6, -d / 2 + 3, w - 5, 1.8, 1.8, pal='oak')
        for i in range(n):
            x = -w / 2 + 2.5 + (i + .5) * s
            if b.r.uniform() < .2: continue
            c = ('#1c3c20', '#3c1c14', '#24381c')[int(b.r.integers(3))]; q = b.at_((x, y + 3.6, -d / 2 + 2), 0, 90); b.turned([(1.3, 21), (1.35, 15), (3.2, 12), (3.3, .6), (2.8, 0)], ('glass', dict(col=c, fill=.95)), 10, wear=0); b.turned([(.3, 21.6), (1.6, 21.4), (1.6, 18.4), (1.4, 18.2)], ('velvet', dict(col=('#8c1c1c', '#c8a030', '#8c1c1c')[i % 3])), 9, wear=0); b.back(q)
    [b.bx(-w / 2 + 2.5 + i * s, 3, d / 2 - 2, 1.2, h - 3, 1.4, pal='oak') for i in range(1, n)]; bottle(b, 14, h + 2.6, 0, 1.2, '#1c3c20', 3); goblet(b, 4, h + 2.6, 2, .9); b.box(-w / 2, 0, -d / 2, w / 2, h, d / 2); return b
S_ = ('metal', dict(pal='steel'))
def sword(b, L=44, w=3.4, grip='#4a2416', gold='brass'):
    """its point down, its hilt up: it stands on its point"""
    (b.four((-w / 2, L, .5), (0, L, 1.1), (0, 0, 0), (-w / 2, 6, .1), S_), b.four((0, L, 1.1), (w / 2, L, .5), (w / 2, 6, .1), (0, 0, 0), S_), b.four((w / 2, L, .4), (-w / 2, L, .4), (-w / 2, 6, .0), (w / 2, 6, .0), S_), b.four((w / 2, 6, .0), (-w / 2, 6, .0), (-.05, 0, 0), (.05, 0, 0), S_)); g = ('metal', dict(pal=gold)); b.pipe([(-w * 1.9, L + 1.6, .4), (0, L + .8, .4), (w * 1.9, L + 1.6, .4)], [1.2, 1., 1.2], g, 7); b.rod((0, L + 11, .4), (0, L + 1, .4), .95, ('leather', dict(col=grip, seam=False)), 8); return b.ball(0, L + 12, .4, 1.8, g, sides=8, n=6)
def axe(b, L=54): b.rod((0, L, 0), (0, 0, 0), 1.2, 'timber', 7, pal='oak'); q = [(1, L - 2), (5, L - 1), (13, L + 3), (15, L - 6), (13, L - 15), (5, L - 9), (1, L - 8)]; [b.flat((0 if e > 0 else 0, L + 3, e * .9), (15 * e, 0, 0) if e > 0 else (15, 0, 0), (0, -18, 0), S_, [[(x, L + 3 - y) for x, y in q]], two=True) for e in (-1, 1)]; return b.cyl(0, L - 10, 0, 1.9, 9, IRON, sides=8)
def spear(b, L=82): b.rod((0, L - 12, 0), (0, 0, 0), .95, 'timber', 7, pal='pale'); return b.tube([(0, L, 0), (0, L - 8, 0), (0, L - 13, 0)], [.1, 2.4, 1.1], S_, 4, up=(0, 0, 1))
def shieldface(b, x, y, z, w=26, h=32, col='#28406c', what='sun', tip=0.):
    """a shield, flat, its middle there"""
    q = [(-.5, .46), (-.2, .5), (0, .46), (.2, .5), (.5, .46), (.5, .05), (.38, -.25), (0, -.5), (-.38, -.25), (-.5, .05)]; k = b.at_((x, y, z), 0, tip); p = [[((a + .5) * w, (.5 - c) * h) for a, c in q[::-1]]]; b.flat((-w / 2, h / 2, 1.5), (w, 0, 0), (0, -h, 0), ('banner', dict(col=col, mark=what)), p); b.flat((w / 2, h / 2, 0), (-w, 0, 0), (0, -h, 0), 'planks', [[(w - c, d) for c, d in p[0]]], pal='oak'); b.pipe([(a * w, c * h, .8) for a, c in q + q[:1]], 1.1, ('metal', dict(pal='brass')), 6, 1, caps=(0, 0)); return b.back(k)
def weaponrack():
    b = Thing(1308); w = 74; k = dict(pal='dark'); [b.bx(e * w / 2, 0, 0, 5, 56, 5, **k) for e in (-1, 1)]; [b.bx(e * w / 2, 0, 0, 5, 4, 24, **k) for e in (-1, 1)]; b.bx(0, 44, 0, w - 4, 4, 4, **k); b.bx(0, 6, 5, w - 4, 3, 11, **k); [b.ball(e * w / 2, 58, 0, 3, 'timber', sides=9, n=6, **k) for e in (-1, 1)]
    for x, f in ((-28, lambda: sword(b)), (-16, lambda: axe(b)), (4, lambda: spear(b)), (13, lambda: spear(b, 76)), (26, lambda: sword(b, 40, 4.6, '#1c2c4a', 'gold'))): q = b.at_((x, 9, 7), 0, 7.5); f(); b.back(q)
    b.box(-w / 2, 0, -8, w / 2, 56, 12); return b
def armourstand():
    """nobody's in it. Probably"""
    b = Thing(1309); S = ('metal', dict(pal='steel')); G = ('metal', dict(pal='brass')); L = ('leather', dict(col='#3c2418')); b.bx(0, 0, 0, 30, 3, 22, ('planks', dict(pal='dark')), solid=False); b.rod((0, 60, 0), (0, 3, 0), 1.6, pal='dark'); f = lambda p, r, r2=None, sk=S, sides=14, **k: b.tube(p, r, sk, sides, **k)
    b.tube([(0, 51, 0), (0, 47, 0), (0, 40, 1), (0, 33, .6), (0, 28, 0)], lambda a, v: np.interp(v, [0, .16, .5, .8, 1], [5, 9.4, 11, 8.6, 9.6]) * (1 - .24 * np.cos(a) ** 2 * 0 - .22 * np.abs(np.cos(a)) ** 3 * .6), S, 18); b.tube([(0, 28.4, 0), (0, 24, 0), (0, 18, 0)], [9.4, 11.4, 13], ('metal', dict(pal='steel', beat=2.6)), 18, up=(0, 0, 1)); b.hoop((0, 28.6, 0), 9.6, 1.1, L, 'y', 6, 18, r2=8.6); b.bx(0, 26.6, 9, 4.4, 4, 1.4, G); b.oval((0, 41, 10.2), 9, 9, ('carved', dict(pal=skins3.METAL['steel'], what='sun', gild='gold')), tip=0)
    b.turned([(.3, 72), (3.4, 71.4), (6.4, 68), (7, 63), (6.6, 57), (5.4, 53.4), (6.2, 52.4)], S, 16); b.bx(0, 61.4, 6.7, 9.6, 1.5, 1., 'black', wear=0); [b.bx(q, 55 + abs(q) * .2, 6.3, .7, 4.4, .8, 'black', wear=0) for q in (-2.6, -.9, .9, 2.6)]; b.bx(0, 54, 6.8, 1.4, 17, 1., G); b.pipe([(0, 71, -1), (0, 77, -4), (0, 76, -10), (0, 68, -14), (0, 61, -13)], [1, 2.6, 3, 2.4, .5], ('velvet', dict(col='#8c1c20')), 8, up=(1, 0, 0))
    for e in (-1, 1): b.ball(e * 12.6, 46, 0, 6, S, .8, 14, 7); b.hoop((e * 12.8, 43, 0), 5.8, .7, G, 'y', 5, 14); b.tube([(e * 13.6, 44, 0), (e * 14.6, 36, 0), (e * 15, 32, .6)], [4, 3.6, 3], ('metal', dict(pal='steel', beat=2.6)), 10); b.ball(e * 15, 32, .6, 3.8, S, 1, 10, 6); b.tube([(e * 15, 31, .8), (e * 14.6, 22, 2.6)], [3, 3.6], S, 10); b.puff(e * 14.4, 15, 3, 5, 7.6, 6.4, L); b.tube([(e * 5, 20, 0), (e * 5.6, 12, 0), (e * 5.6, 5, 0)], [4.6, 4, 3.4], S, 10); b.ball(e * 5.6, 12.4, 1.6, 3.6, S, 1, 10, 6); b.puff(e * 5.8, 3, 2.4, 6.4, 5, 13, S, 3, 3)
    b.box(-15, 0, -10, 15, 72, 10); return b
def wallshelf():
    """two boards and what ended up on them"""
    b = Thing(1310); b.on = 'wall'; w = 52; k = dict(pal='oak')
    for y in (0, 21): b.bx(0, y, 6, w, 2, 12, 'planks', wide=6., **k); [(b.bx(e * 20, y - 8, 1.2, 2, 8, 2.4, **k), b.beam((e * 20, y - 7, 2), (e * 20, y - .4, 9.4), 1.8, 1.8, (0, 1, 0), **k)) for e in (-1, 1)]
    books(b, -24, -4, 2, 10, 13.4, 9); jug(b, 5, 6, .5, None, 2); b.candle(17, 2, 6, 8, 1.5); jug(b, -18, 6, .42, ('#1c1810', '#544630', '#8c7a56', '#bca880', '#e8dcb4'), 23); [bottle(b, x, 23, 6, .85, c, i) for i, (x, c) in enumerate(((-6, '#38a048'), (2, '#c03838'), (10, '#3868c0')))]; flowers(b, 19, 23, 6, .72, ('#e8b838', '#e8dcc4', '#d87830')); return b
def hooks():
    """coats, a hat and a lantern"""
    b = Thing(1311); b.on = 'wall'; b.bx(0, 0, .9, 62, 6, 1.8, 'planks', pal='dark', along='v'); [(b.rod((x, 3, 1), (x, 4, 6), .8, 'timber', pal='dark'), b.ball(x, 4.2, 6.4, 1.3, 'timber', sides=8, n=5, pal='dark')) for x in (-24, -8, 8, 24)]; coat(b, -24, 3, 5, 44, '#3c4a2c'); coat(b, -7, 3, 5, 50, '#5c2c20'); b.turned([(1, 6), (4.4, 5), (5.4, .4), (10.6, -1.4), (10, -2.2)], ('leather', dict(col='#6c5028')), 16, (8, 6)); lantern(b, (24, 4, 7), 6, .7, '#ffb850', 60, .6); return b
def coat(b, x, y, z, L, col): b.tube([(x, y + 1, z), (x, y - 5, z + .4), (x, y - L * .5, z + .6), (x, y - L, z + .4)], lambda a, v: np.interp(v, [0, .12, .5, 1], [1.6, 6.6, 7, 9]) * (1 - .55 * np.abs(np.cos(a)) ** 1.5) * (1 + .07 * np.cos(a * 9 + 3 * v)), ('cloth', dict(cols=(col,), fold=1.8, wide=99)), 20, caps=(0, 0)); [b.tube([(x + e * 5, y - 4, z), (x + e * 8.4, y - L * .32, z + .6), (x + e * 8, y - L * .56, z + 1.4)], [2.4, 2.6, 2.4], ('cloth', dict(cols=(col,), fold=1.4, wide=99)), 9, caps=(0, 1), cap='black') for e in (-1, 1)]; return studs(b, [(x + .4, y - 9 - i * 6, z + 3.8 + .2 * i) for i in range(4)], .7)
def curios():
    """glass in front: look, don't touch"""
    b = Thing(1312); w, h, d = 50, 84, 18; Y = case(b, w, h, d, 3, 'red', foot=14.); b.flat((-w / 2 + 1, 13, d / 2 - .2), (w - 2, 0, 0), (0, -11, 0), ('carved', dict(pal='red', what='panel', n=2))); from buildings.designs.mire import eyeball
    y = Y[0]; b.turned([(5, y + 13), (5.4, y + 12), (5.4, y + .5), (5, y)], ('glass', dict(col='#8cac3c', fill=.94, glow=.4)), 14, (-13, 0), wear=0); b.pipe([(-13, y + 11, 4), (-15, y + 8, 5), (-11.4, y + 5, 5.2), (-13.6, y + 2, 5)], [.4, 1.2, 1.4, .5], ('flesh', {}), 7, wear=0); skull(b, (2, y + 6.6, 0), .5, 8, True); [b.ball(14 + x, y + r_, z, r_, ('pearl', dict(pal=('#1c2c1c', '#4c6c44', '#8cac7c', '#ccd8b0', '#fcfce8'))), 1.3, 9, 6) for x, z, r_ in ((0, 0, 3), (5, 2, 2.4))]
    y = Y[1]; b.turned([(.2, y + 12), (3.4, y + 9), (4.4, y + 4), (4, y)], 'crystal', 6, (-14, 0), wear=0); b.turned([(.2, y + 8), (2, y + 6), (2.6, y)], 'crystal', 6, (-8, 3), wear=0); b.bx(5, y, 0, 12, 1, 9, ('velvet', dict(col='#1c1c3c'))); eyeball(b, (5, y + 4.6, 1), (.1, .2, 1), 3.6, '#d89c20'); from objects.designs.store import half; half(b, 17, y + 1, 0, 5.6, 4, -1, 9, ('#6c2c44', '#b0607c', '#e0a0a8', '#f8d8cc', '#fffaf0'))
    y = Y[2]; b.oval((-10, y + 10, -4), 22, 15, ('page', dict(what='stars')), wear=0); b.turned([(2, y + 14), (4, y + 13), (3, y + 11), (6, y + 6), (4, y + 1), (3, y)], ('glazed', dict(size=5.)), 12, (9, 0), wear=0); [b.pipe([(19, y, 1), (19 + q, y + 5, 2), (19 + q * 1.8, y + 9, 1)], [2, 1.1, .4], 'coral', 6) for q in (-2, 0, 2)]
    G = dict(pal='brass'); [b.bx(x, 14, d / 2 + .4, 1.8, h - 16, 1.2, 'timber', pal='red') for x in (-w / 2 + 2, 0, w / 2 - 2)]; [b.bx(0, y_, d / 2 + .4, w - 3, 1.8, 1.2, 'timber', pal='red') for y_ in (14, h - 4)]; [b.ball(e * 2.6, 48, d / 2 + 1.4, .9, BRASS, sides=7, n=5) for e in (-1, 1)]; return b
def scrollrack():
    b = Thing(1313); w, h, d = 50, 64, 16; n = 5; k = dict(pal='oak'); b.flat((-w / 2, h, -d / 2 + 1), (w, 0, 0), (0, -h, 0), 'planks', pal='pitch'); [b.bx(e * w / 2, 0, 0, 2.6, h, d, 'planks', **k) for e in (-1, 1)]; [b.bx(0, y, 0, w, 2.4, d, 'planks', wide=8., **k) for y in (2, h - 1)]; s = w / n; [b.beam((-w / 2 + 1, 4 + j * s, .4), ((w / 2 - 1), 4 + (j + n) * s, .4), 1.4, d - 2, (0, 0, 1), **k) for j in ()]
    for j in range(6): b.bx(0, 4.4 + j * 10 - 1, 0, w - 2, 1.2, d - 2, **k)
    [b.bx(-w / 2 + i * s, 3, 0, 1.2, h - 4, d - 2, **k) for i in range(1, n)]
    for j in range(6):
        for i in range(n):
            for q in range(int(b.r.integers(0, 4))): x = -w / 2 + (i + .5) * s + (-2.4, 2.4, 0)[q]; y = 4.8 + j * 10 + (1.7, 1.7, 4.6)[q]; z = d / 2 + b.r.uniform(-2.5, 2); b.rod((x, y, z), (x, y, -d / 2 + 2), 1.6, ('page', dict(what='none')), 8, (1, 0), 'pages'); b.r.uniform() < .4 and b.hoop((x, y, z - 1.6), 1.7, .35, ('velvet', dict(col='#8c1c1c')), 'z', 4, 8)
    b.box(-w / 2, 0, -d / 2, w / 2, h, d / 2); return b
