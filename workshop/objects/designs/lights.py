"""What it's lit by."""
from objects.kit import *
G_ = ('metal', dict(pal='gold')); GREEN = (.40, .95, .45)
def candelabra():
    """five candles, as high as Link"""
    b = Thing(1501); h = 48; [b.pipe([(0, 9, 0), (np.sin(a) * 6, 8, np.cos(a) * 6), (np.sin(a) * 11, 2.4, np.cos(a) * 11), (np.sin(a) * 14, 1.2, np.cos(a) * 14)], [1.6, 1.5, 1.2, 1.6], BRASS, 7, up=(0, 1, 0)) for a in (0, 2.1, 4.2)]; b.turned([(1, h), (2.2, h - 2), (1.2, h - 5), (1.3, 32), (2.8, 30), (1.3, 28), (1.5, 14), (3, 11), (1.6, 8)], BRASS, 10)
    for i, x in enumerate((-16, -8, 0, 8, 16)): y = h + (0, 0, 7, 0, 0)[i] + 2 - (abs(x) > 10) * 3; x and b.pipe([(np.sign(x) * 1, h - 6, 0), (x * .6, h - 9 + (abs(x) < 10) * 2, 0), (x, h - 6, 0), (x, y, 0)], [1.1, .9, .8, 1.], BRASS, 7); x or b.rod((0, y, 0), (0, h, 0), 1., BRASS); b.turned([(3, y + 1), (3.3, y + 1.4), (1.2, y - .6), (.6, y - 1.6)], BRASS, 10, (x, 0)); b.candle(x, y + .6, 0, 8 - (i % 2) * 1.6, 1.3, lamp=i == 2)
    b.box(-6, 0, -6, 6, h, 6); return b
def candlestick(): b = Thing(1502, 4.); b.on = 'table'; plate(b, 0, 0, 0, 5, BRASS); b.hoop((5.6, 2, 0), 1.7, .45, BRASS, 'z', 5, 12); b.turned([(1.9, 5), (2.2, 5.3), (1.3, 3.8), (1.5, .8)], BRASS, 10); return b.candle(0, 4.6, 0, 9, 1.4)
def candles():
    """whoever lit them has been here a while"""
    b = Thing(1503); r = b.r; [b.candle(np.sin(i * 2.4) * 5.4 * np.sqrt(i) * .9, 0, np.cos(i * 2.4) * 4.6 * np.sqrt(i) * .9, r.uniform(5, 16) * (1.25 - i * .06), r.uniform(1.6, 2.7), lamp=i == 0, reach=70 if i in (0, 4, 8) else 0) for i in range(11)]; b.turned([(.3, 1.1), (12, .8), (17, .4), (19, 0)], WAX, 18, wob=lambda a, v: 1 + .10 * np.sin(a * 3 + 1) + .07 * np.sin(a * 7), wear=0); return b
def torch():
    """on a wall"""
    b = Thing(1504); b.on = 'wall'; b.bx(0, -9, .6, 5, 14, 1.2, IRON); b.pipe([(0, -7, 1), (0, -8, 5), (0, -4, 8)], .9, IRON, 6); b.hoop((0, 1, 8.4), 2.8, .8, IRON, 'y', 6, 12); b.tube([(0, 12, 10.6), (0, 6, 9.5), (0, -9, 6)], [2.8, 2, 1.3], 'timber', 8, pal='oak'); b.tube([(0, 14, 11), (0, 11, 10.4), (0, 5, 9.3)], [2.6, 3.4, 2.3], ('sacking', dict(col='#5c4428')), 9, caps=(1, 0), cap='ember'); return b.flame(0, 12.6, 10.7, 1.9, reach=120, power=1.1)
def greentorch():
    """the kind that burns by itself for a hundred years"""
    b = Thing(1505); b.on = 'wall'; S = ('metal', dict(pal='green')); b.oval((0, -2, .9), 12, 20, ('carved', dict(pal=skins3.METAL['green'], what='face'))); b.hoop((0, -2, .6), 6, 1.1, S, 'z', 6, 18, r2=10); b.pipe([(0, -8, 1), (0, -11, 7), (0, -4, 9.6)], [1.5, 1.5, 1.8], S, 8); b.turned([(5, 5), (5.8, 5.4), (5, 2), (2.4, -3), (1.6, -5)], S, 10, (0, 10)); [b.pipe([(np.sin(a) * 5.2, 5, 10 + np.cos(a) * 5.2), (np.sin(a) * 6.6, 9, 10 + np.cos(a) * 6.6), (np.sin(a) * 5, 13, 10 + np.cos(a) * 5)], [.8, .7, .1], S, 5) for a in np.arange(6) * 1.047]; b.disc((0, 4.6, 10), (0, 1, 0), 5, 'ember', sides=10); [b.card((0, 4 + 17, 10), 10, 17, t, 'ghostfire', wear=0, dens=.9) for t in (20, 110)]; return b.lamp((0, 20, 14), GREEN, 120, 1.)
def brazier():
    """iron, and too hot to stand near"""
    b = Thing(1506); [b.pipe([(np.sin(a) * 11, 34, np.cos(a) * 11), (np.sin(a) * 6, 18, np.cos(a) * 6), (np.sin(a) * 12, 0, np.cos(a) * 12)], 1.5, IRON, 7) for a in (.5, 2.6, 4.7)]; b.hoop((0, 17, 0), 6.4, .9, IRON, 'y', 6, 14); b.turned([(13, 40), (14.4, 40.6), (14, 37), (11, 31), (5, 27.6), (.4, 27)], IRON, 14); b.hoop((0, 40, 0), 14, 1.1, IRON, 'y', 6, 18); b.turned([(.4, 42.6), (6, 41.6), (12.4, 38.4)], 'ember', 14, wear=0, rough=lambda P: 1.5 * noise(P, 6, 2, 3)); [b.rod((np.sin(a) * 10, 40, np.cos(a) * 10), (np.sin(a + 2.7) * 9, 45, np.cos(a + 2.7) * 9), 1.7, 'bark', 7, pal='grey') for a in (.3, 1.7, 3.3)]; [b.card((x, 42 + h, z), h * .75, h, t, 'flame', wear=0, dens=.7) for x, z, h, t in ((0, 0, 25, 15), (0, 0, 25, 105), (-5, 3, 17, 50), (5, -2, 15, -40))]; b.lamp((0, 56, 0), FIRE, 150, 1.5); b.box(-11, 0, -11, 11, 40, 11); return b
def irontorch():
    """tall, for either side of a door"""
    b = Thing(1507); h = 58; b.turned([(9, h), (10, h + .6), (8, h - 5), (3, h - 11), (2, h - 14), (1.7, 20), (3, 17), (1.8, 14), (3, 5), (9, 1.4), (9, 0)], IRON, 12); [b.pipe([(np.sin(a) * 2, h - 13, np.cos(a) * 2), (np.sin(a) * 8, h - 10, np.cos(a) * 8), (np.sin(a) * 10.6, h, np.cos(a) * 10.6), (np.sin(a) * 9, h + 7, np.cos(a) * 9)], [1, 1, .9, .1], IRON, 6, up=(np.cos(a), 0, -np.sin(a))) for a in np.arange(5) * 1.2566]; b.disc((0, h - .6, 0), (0, 1, 0), 9, 'ember', sides=12, wear=0); [b.card((0, h + 23, 0), 17, 24, t, 'flame', wear=0, dens=.7) for t in (20, 110)]; b.lamp((0, h + 14, 0), FIRE, 140, 1.4); b.box(-6, 0, -6, 6, h, 6); return b
def chandelier_():
    """twelve candles and a lot of dust"""
    b = Thing(1508); b.on = 'ceiling'; b.rod((0, 0, 0), (0, -26, 0), .7, IRON); b.turned([(.6, -18), (3, -21), (1.2, -25), (4, -30), (6, -35), (3, -40), (1, -42), (2, -44), (.3, -47)], BRASS, 12)
    for i in range(6): a = i * 1.047; s, c = np.sin(a), np.cos(a); b.pipe([(s * 4, -34, c * 4), (s * 13, -40, c * 13), (s * 22, -37, c * 22), (s * 25, -31, c * 25)], [1.4, 1.2, 1.1, 1.3], BRASS, 7, up=(0, 1, 0)); b.turned([(3, -30), (3.4, -29.6), (1.4, -31.6)], BRASS, 9, (s * 25, c * 25)); b.candle(s * 25, -30.6, c * 25, 7, 1.2, lamp=False, reach=0); b.pipe([(s * 2.6, -24, c * 2.6), (s * 10, -31, c * 10), (s * 24, -31.6, c * 24)], .35, BRASS, 5, 3, up=(0, 1, 0)); [b.ball(s * r, y, c * r, .9, ('crystal', {}), 1.8, 6, 5, wear=0) for r, y in ((9, -34), (17, -43), (25, -35.4))]
    b.lamp((0, -26, 0), (1, .74, .42), 190, 1.6); return b
def paperlamps():
    """three, on a string, for a feast"""
    b = Thing(1509); b.on = 'ceiling'; b.pipe([(-50, 0, 0), (0, -10, 0), (50, 0, 0)], .35, 'rope', 5, 5, up=(0, 1, 0))
    for x, y, r, c in ((-28, -6, 8.6, '#f8a848'), (0, -10, 10.5, '#e85840'), (28, -6, 8.6, '#e8d060')): b.rod((x, y, 0), (x, y - 5, 0), .3, 'rope', 4); b.turned([(r * .36, y - 5), (r * .8, y - 5 - r * .5), (r, y - 5 - r * 1.15), (r * .8, y - 5 - r * 1.8), (r * .36, y - 5 - r * 2.3)], ('paperlamp', dict(col=c)), 14, (x, 0), wear=0); [b.turned([(r * .38, yy + .7), (r * .42, yy - .7)], 'timber', 12, (x, 0), pal='dark') for yy in (y - 4.6, y - 5.4 - r * 2.3)]; b.card((x, y - 6 - r * 2.3, 0), 4, 9, 20, ('fringe', dict(pal=('#4c1410', '#8c2c20', '#c84c34', '#e87c58', '#f8b898'), n=6)), wear=0); b.lamp((x, y - 5 - r * 1.15, r + 5), tuple(np.array([int(c[i:i + 2], 16) for i in (1, 3, 5)]) / 255), 70, .8)
    return b
def caplamp():
    """a toadstool that glows"""
    b = Thing(1510)
    for x, z, h, r in ((0, 0, 34, 15), (15, 8, 19, 9), (-13, 10, 13, 7)): b.tube([(x, h, z), (x + 1.4, h * .5, z + 1), (x + .5, 0, z)], [r * .17, r * .17, r * .30], 'stalk', 10, pal=('#1c3c3c', '#3c6c68', '#6ca49c', '#a8d4c8', '#e4f8f0')); b.turned([(.3, h + r * .62), (r * .55, h + r * .5), (r * .93, h + r * .06), (r, h - r * .22)], ('glowcap', {}), 18, (x, z), wear=0); b.turned([(r, h - r * .22), (r * .2, h - r * .02)], ('gills', dict(n=50, pal=('#1c5c54', '#3c9c8c', '#7cd4c0', '#b4f0e0', '#e8fff8'))), 18, (x, z), wear=0); b.lamp((x, h - r * .7, z + r * .3), (.35, .85, .75), 60 + r * 3, .9, r > 10)
    b.box(-6, 0, -6, 6, 34, 6); return b
def skullcandle(): b = Thing(1511, 3.6); b.on = 'table'; skull(b, (0, 9.4, 0), .72, 8); b.puff(0, 17.6, 0, 9, 3, 9, WAX, 2, 2, wear=0); [b.pipe([(x, 19, z), (x * 1.8, 15, z * 1.5), (x * 1.9, 15 - l, z * 1.5)], [1, .9, .5], WAX, 6, wear=0) for x, z, l in ((3, 4.4, 5), (-4, 3, 8), (4.4, -2, 4))]; return b.candle(0, 19, 0, 6, 2.3, drips=False)
def jellylamp():
    """it's alive. It doesn't mind"""
    b = Thing(1512); b.on = 'ceiling'; q = b.part('jelly', (0, -24, 0), 'breathe', much=.10, time=2.8); b.rod((0, 0, 0), (0, -20, 0), .4, 'rope', 5); b.hoop((0, -21, 0), 2, .5, BRASS, 'y', 5, 10); w = lambda a, v: 1 + .05 * np.cos(a * 8) * v; J = ('jelly', {}); q.turned([(.3, 4), (6, 3), (11, -2), (13, -9), (12, -13)], J, 24, wob=w, wear=0); q.turned([(12, -13), (9, -11), (1, -6)], J, 24, wob=w, wear=0)
    for i in range(9): a = i * .698; r = 9 - 4 * (i % 2); L = (20, 34)[i % 2]; q.pipe([(np.sin(a + t * 1.1) * r * (1 - .25 * t) + 1.6 * np.sin(t * 7 + i), -12 - L * t, np.cos(a + t * 1.1) * r * (1 - .25 * t)) for t in np.linspace(0, 1, 6)], np.linspace(1.3, .15, 6), J, 5, 1, up=(1, 0, 0), wear=0)
    b.lamp((0, -40, 10), (.62, .50, .95), 110, 1.1); return b
def eyelamp():
    """it lights whatever it's looking at"""
    b = Thing(1513); from buildings.designs.mire import eyeball; F = ('flesh', {}); b.pipe([(0, 0, -4), (-4, 14, -6), (4, 30, -5), (0, 46, -2), (0, 54, 4)], [7, 4, 3.4, 3.6, 5], F, 9, 3, wear=0); [b.pipe([(np.sin(a) * 4, 4, np.cos(a) * 4 - 4), (np.sin(a) * 12, 3, np.cos(a) * 12 - 4), (np.sin(a + .4) * 20, .6, np.cos(a + .4) * 20 - 4)], [3.6, 2.4, .4], F, 7, wear=0) for a in np.arange(6) * 1.047 + .3]; eyeball(b, (0, 55, 7), (0, -.12, 1), 9.5, '#f0c028', slit=.13, glow=1.5); b.lamp((0, 50, 30), (.95, .80, .30), 110, 1.); b.box(-6, 0, -9, 6, 56, 6); return b
def crystallamp():
    """it grew there"""
    b = Thing(1514); [b.tube([(x + a * h, h, z + c * h), (x + a * h * .8, h * .78, z + c * h * .8), (x, 0, z)], [.2, r, r * .8], 'crystal', 6, up=(0, 0, 1), wear=0) for x, z, h, r, a, c in ((0, 0, 40, 6, .05, 0), (8, 3, 25, 4.4, .30, .1), (-8, 2, 29, 4.6, -.24, .1), (2, 8, 16, 3.6, .1, .5), (-3, -7, 20, 4, -.1, -.4), (13, -4, 12, 3, .6, -.2))]; b.puff(0, -3, 0, 34, 8, 28, ('rock', dict(pal='cold')), 2.4, 2.4); b.lamp((0, 26, 16), (.45, .75, 1.), 100, 1.1); b.box(-9, 0, -7, 9, 34, 8); return b
def fireflies():
    """in a jar. Let them out some time"""
    b = Thing(1515, 4.); b.on = 'table'; b.turned([(3.6, 14), (3.8, 13.4), (3.6, 12.4), (5.2, 10.6), (5.4, 1), (4.8, 0)], ('fireflies', {}), 14, wear=0); b.turned([(.3, 15.8), (4, 15.6), (4.2, 13.8)], BRASS, 12); b.hoop((0, 12.8, 0), 3.9, .4, 'rope', 'y', 5, 12); return b.lamp((0, 9, 12), (.80, .95, .35), 60, .9)
def streetlantern():
    """on a bracket, over a shop's door"""
    b = Thing(1516); b.on = 'wall'; b.bx(0, -16, .7, 5, 22, 1.4, IRON); b.pipe([(0, 2, 1), (0, 6, 10), (0, 3, 20), (0, 0, 24)], [1.2, 1.2, 1., .8], IRON, 7, up=(1, 0, 0)); b.pipe([(0, -14, 1), (0, -8, 8), (0, 1, 13)], .9, IRON, 6, up=(1, 0, 0)); b.hoop((0, -3, 6), 3, .6, IRON, 'x', 5, 14); lantern(b, (0, 1, 22), 5, 1.15, '#ffb850', 120, 1.); return b
