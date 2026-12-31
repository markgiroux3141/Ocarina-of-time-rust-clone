"""What she can wear: each a function that takes base() and puts things on it. F at the end lists them. Copy one that's near what you want."""
from saria import base
from cloth import *
def buttons(p, x=48, ys=(9, 18, 27, 36), c='#d8b04a', r=1.5):
    for y in ys: p.on('#241a10', .7 * p.oval(x + .4, y + .5, r + .5)); p.on(c, p.oval(x, y, r)); p.on('#fff2b0', .8 * p.oval(x - .4, y - .5, r * .4))
def seam(p, x, c=.6, w=.7): p.mul(1 - (1 - c) * p.line([(x, 0), (x, p.h)], w))
def leaves(p, y, c, n=8, size=3.4):
    """a row of leaves round a hem"""
    for i in range(n): x = (i + .5) * p.w / n; s = 1 if i % 2 else -1; p.on(c, p.oval(x, y - s * 1.2, size, size * .42, 38 * s, .4)); p.mul(1 - .35 * p.line([(x - 2.4, y - s * 1.2 - 1.8 * s), (x + 2.4, y - s * 1.2 + 1.8 * s)], .5))
    p.on(c, .8 * p.line([(0, y), (p.w, y)], .7))
def metal(c='#d9b24a'): p = Pic(16, 16, c, 9); p.mul(1.25 - .6 * p.y / 16 + .06 * p.noise(2)); return p.done()
def kokiri(name='Saria', tunic='#4c8a1c', under='#1c6440', dark='#0b5a1a'):
    """what she always wears, on the new body: to see that nothing was lost"""
    b = base(sleeves=2, shorts=.3, name=name); b.pic('tunic', cloth(tunic, seed=11, folds=.08)); b.pic('under', cloth(under, 32, 32, 12, .16)); b.pic('dark', leather(dark, seed=13)); b.pic('gold', metal('#7fc81e')); b.pic('band', cloth(under, 16, 32, 14, .2)); b.pics['band']['wrap'] = 'repeat'
    top(b, 'tunic', down=1.6, out=.75); wrap(b, 'arm', -.1, .28, 'tunic', lambda t: .35 + .3 * t, cover=False, cap=('tunic', None)); wrap(b, 'arm', .03, 2., 'under', .2); collar(b, 'under', 1.7, .15, .1); legs(b, 'tunic', .5, .45, 1.1); band(b, 'torso', 1.0, 1.1, 'dark', .55); buckle(b, 1.0, (1.5, 1.1), 'gold', .6); boots(b, 'dark', 'dark', 1.15, .4, slack=.55, toe=1.1); headband(b, 'band'); return b
def sage(name='Sage', robe='#1f5a3c', trim='#d6ae45', inner='#e6dcc0'):
    """a robe to the ground with wide sleeves, a cape and a circlet"""
    b = base(sleeves=2, shorts=1.9, shirt=inner, breeches=inner, name=name); b.pic('robe', cloth(robe, seed=21, top=trim, wide=2, draw=lambda p: (p.on(trim, p.poly([(26, 0), (38, 0), (34, 64), (30, 64)])), p.on(inner, p.poly([(27.5, 0), (36.5, 0), (33, 64), (31, 64)])))), 'clamp'); b.pic('skirt', cloth(robe, 128, 64, 22, .14, hem=trim, wide=3.5, draw=lambda p: (leaves(p, 51, trim, 12, 3.6), p.on(trim, p.poly([(59, 0), (69, 0), (74, 64), (54, 64)])), p.on(inner, p.poly([(61, 0), (67, 0), (71, 64), (57, 64)])))), ('repeat', 'clamp'), two=True)
    b.pic('wide', cloth(robe, 48, 48, 23, .14, hem=trim, wide=3.5), ('repeat', 'clamp'), two=True); b.pic('cape', cloth('#123c2c', 64, 64, 24, .2, hem=trim, wide=2.5, draw=lambda p: leaves(p, 54, trim, 7)), 'clamp', two=True); b.pic('sash', cloth(trim, 32, 16, 25, .15)); b.pic('gold', metal()); b.pic('shoe', leather('#5a4022', seed=26))
    wrap(b, 'torso', .2, 10.2, 'robe', .4); wrap(b, 'arm', .03, 1.9, 'wide', lambda t: .35 + 2.1 * max(0, t - .45) ** 1.3 * 1.9, cover=False, cap=('wide', None)); b.cover('arm', -9, 1.4); skirt(b, 'skirt', 16.4, 15, .3, 14, .45, 3); band(b, 'torso', .7, 1.7, 'sash', .62); cape(b, 'cape', 17, (3.7, 6.6)); b.box((0, b.root[1] + 8.5, 3.45), (1.5, 1.5, .35), 'chest', 'gold', (0, 0, 45)); boots(b, 'shoe', 'shoe', 1.75, .25); headband(b, 'gold'); return b
def winter(name='Winter', coat='#35588c', wool='#c23b32', furs='#efe7d8'):
    """a quilted coat with fur at its edges, a scarf, mittens' cuffs, thick trousers and boots"""
    b = base(sleeves=2, shorts=1.9, name=name); quilt = lambda p: [(seam(p, x, .72, .8)) for x in range(0, 96, 8)] + [p.mul(1 - .22 * np.exp(-(((p.y + 4) % 9 - 4.5) / .7) ** 2))]
    b.pic('coat', cloth(coat, 96, 48, 31, .05, draw=lambda p: (quilt(p), buttons(p, 51, (8, 18, 28, 38), '#caa24a', 1.7), seam(p, 47.5, .45, .9)))); b.pic('coatskirt', cloth(coat, 96, 48, 32, .10, draw=lambda p: (quilt(p), seam(p, 47, .4, 1.2))), ('repeat', 'clamp'), two=True); b.pic('sleeve', cloth(coat, 48, 48, 33, .06, draw=quilt)); b.pic('fur', fur(furs)); b.pic('scarf', cloth(wool, 32, 32, 34, .12, draw=lambda p: [p.on('#f0d9a0', .85 * p.line([(0, y), (32, y)], 2)) for y in (6, 22)])); b.pic('trousers', cloth('#4a4038', 32, 48, 35, .14)); b.pic('boot', leather('#6b4526', seed=36)); b.pic('sole', leather('#2e2118', seed=37)); b.pic('band', cloth(wool, 16, 32, 38, .2)); b.pics['band']['wrap'] = 'repeat'
    legs(b, 'trousers', 1.7, .35); top(b, 'coat', 'sleeve', 1.9, .2, 10.2, .8, .1, .15); skirt(b, 'coatskirt', 5.6, 20, .3, 12, .85, 1); band(b, 'torso', .5, 1.0, 'sole', .98); b.pic('gold', metal()); buckle(b, .5, (1.3, 1.1), 'gold', 1.05); band(b, 'arm', 1.9, 1.5, 'fur', .75, bulge=.45); boots(b, 'boot', 'sole', 1.4, .5); band(b, 'leg', 1.4, 1.5, 'fur', .8, bulge=.5); scarf(b, 'scarf', 5.5); headband(b, 'band', .15); hem_fur(b, 'coatskirt', 'fur', 12, 0); return b
def hem_fur(b, skirt_, name, n, j, size=.65):
    """fur round the hem of a skirt: it hangs on the skirt's bones"""
    ids = [i for i in range(len(b.B)) if b.B[i].startswith(f'{skirt_}{j}_')]; P = np.array([b.P[i] for i in ids[-n:]]); c = P.mean(0); B = [f'{skirt_}{j}_{k}' for k in range(n)]; o = (P - c) / np.linalg.norm(P - c, axis=1)[:, None]; t = 2 * np.pi * np.arange(6) / 6
    from cloth import _sheet; _sheet(b, np.array([P + o * np.cos(a) * size + np.array([0, 1, 0]) * np.sin(a) * size * 1.15 for a in list(t[::-1]) + [t[-1]]]), [B] * 7, name)
def summer(name='Summer', dress='#f0c93f', flower='#ffffff', ribbon='#c8483c'):
    """a light dress to the knee, sandals and a straw hat"""
    def flowers(p, rows):
        r = np.random.default_rng(5)
        for y in rows:
            for x in np.arange(4, p.w, 10.7) + (y % 2) * 5: x += r.uniform(-1, 1); [p.on(flower, p.oval(x + 1.7 * np.cos(a), y + 1.7 * np.sin(a), 1.25)) for a in np.arange(5) * 1.257]; p.on('#e08a20', p.oval(x, y, .9))
    b = base(sleeves=.3, shorts=.5, shirt='#fbf6e8', name=name); b.pic('dress', cloth(dress, 96, 48, 41, .06, top=flower, wide=1.5, draw=lambda p: flowers(p, (10, 23, 36)))); b.pic('skirt', cloth(dress, 96, 48, 42, .13, hem=flower, wide=2.5, draw=lambda p: flowers(p, (8, 21, 34))), ('repeat', 'clamp'), two=True); b.pic('puff', cloth(dress, 32, 16, 46, .1, hem=flower, wide=2.5)); b.pic('ribbon', cloth(ribbon, 32, 16, 43, .12)); b.pic('straw', straw(), two=True); b.pic('strap', leather('#8a5a30', seed=44)); b.pic('sole', leather('#5a3a20', seed=45))
    wrap(b, 'torso', .2, 9.2, 'dress', .35); wrap(b, 'arm', -.1, .32, 'puff', lambda t: .3 + .45 * np.sin(2.4 * t), cap=('puff', None)); skirt(b, 'skirt', 8.6, 24, .4, 14, .4, 2); band(b, 'torso', .9, 1.1, 'ribbon', .55); foot_sole(b, 'sole', .1); straps(b, 'strap'); straw_hat(b, 'straw', 'ribbon'); return b
def ranger(name='Ranger', jerkin='#6e4526', shirt='#cfc3a2', cloak='#3f5b34'):
    """a laced leather jerkin over a shirt, trousers, bracers, tall boots, and a cloak with its hood down"""
    lace = lambda p: (p.on('#2a1a0e', p.poly([(30, 0), (34, 0), (33, 40), (31, 40)])), [p.on('#e2cf9c', p.line([(28.5, y), (35.5, y + 4)], .9)) for y in (5, 13, 21, 29)], [p.on('#e2cf9c', p.line([(35.5, y), (28.5, y + 4)], .9)) for y in (5, 13, 21, 29)])
    b = base(sleeves=2, shorts=1.9, shirt=shirt, name=name); b.pic('jerkin', leather(jerkin, 64, 64, 51, lace)); b.pic('flaps', leather(jerkin, 64, 32, 52, lambda p: [seam(p, x, .35, 1.1) for x in range(0, 64, 16)]), ('repeat', 'clamp'), two=True); b.pic('shirt2', cloth(shirt, 48, 48, 53, .16)); b.pic('trousers', cloth('#57563c', 32, 48, 54, .14)); b.pic('dark', leather('#3c2716', seed=55)); b.pic('gold', metal('#b9b3a4')); b.pic('cloak', cloth(cloak, 64, 64, 56, .22, hem='#2c4026', wide=2), 'clamp', two=True); b.pic('bag', leather('#855a32', seed=57))
    legs(b, 'trousers', 1.6, .25); wrap(b, 'arm', .03, 1.45, 'shirt2', lambda t: .3 + .5 * np.sin(t * 2.6), cap=('shirt2', None)); wrap(b, 'arm', 1.4, 1.95, 'dark', .28, cover=False); b.cover('arm', 1.4, 1.75); wrap(b, 'torso', .2, 9.9, 'jerkin', .5); wrap(b, 'arm', -.1, .28, 'bag', lambda t: .45 + .35 * t, cover=False, cap=('bag', None)); collar(b, 'shirt2', 1.0, .1, .5); skirt(b, 'flaps', 4.0, 14, .3, 12, .5, 1); band(b, 'torso', .6, 1.1, 'dark', .72); buckle(b, .6, (1.4, 1.2), 'gold', .8); boots(b, 'dark', 'dark', 1.3, .35, 'bag'); cape(b, 'cloak', 15.5, (3.8, 6.0)); hood(b, 'cloak'); b.box((3.6, b.root[1] - .4, 1.8), (1.9, 2.0, 1.2), 'waist', 'bag', (0, 50, 0)); return b
def plain(name='Base'): 
    """the base itself, in undershirt and shorts"""
    return base(name=name)
F = dict(plain=plain, kokiri=kokiri, sage=sage, winter=winter, summer=summer, ranger=ranger)
