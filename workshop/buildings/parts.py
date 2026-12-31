"""Parts that buildings share: windows, doors' frames, chimneys, lanterns, steps, fences, stools. Each takes the Build it goes on first."""
from buildings.form import *
def framed(b, w=60, h=100, skin='timber', thick=9, out=6, deep=10, sill=None, lintel=0, **k):
    """squared wood round an opening that's in the frame's middle, standing on 0, the wall at z 0"""
    z = out - deep / 2
    for s in (-1, 1): b.beam((s * (w / 2 + thick / 2 - 1), h + 1, z), (s * (w / 2 + thick / 2 - 1), 0, z), thick, deep, (0, 0, 1), skin, **k)
    b.beam((-w / 2 - thick - lintel, h + thick / 2 - 1, z + 1), (w / 2 + thick + lintel, h + thick / 2 - 1, z + 1), thick + 2, deep + 1, (0, 1, 0), skin, along='v', **k)
    if sill: b.beam((-w / 2 - thick - 2, -sill / 2 + 1, z + 2), (w / 2 + thick + 2, -sill / 2 + 1, z + 2), sill, deep + 5, (0, 1, 0), skin, **k)
    return b
def window(b, at, turn=0., w=34, h=40, wood=None, shutters=None, col='#ffb050', lit=True, bright=1., deep=5., box_=None):
    """at: the middle of its lower edge on the wall's face. It lies on the wall, its frame standing out"""
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); k = dict(pal=wood) if wood else {}
    b.flat((-w / 2, h, .8), (w, 0, 0), (0, -h, 0), ('pane', dict(col=col, bright=bright if lit else .10)), wear=0, dens=1.6)
    framed(b, w - 3, h - 2, thick=5.5, out=deep, deep=deep + 1, sill=6, lintel=2, **k); b.beam((0, h, 2), (0, 0, 2), 3, 3, (0, 0, 1), ends=(0, 0), **k); b.beam((-w / 2, h * .55, 2), (w / 2, h * .55, 2), 3, 3, ends=(0, 0), **k)
    if shutters:
        for s in (-1, 1):
            c = s * (w / 2 + 5 + w / 4 + 1); b.beam((c, h + 1, 2.4 + .5 * b.r.uniform(-1, 1)), (c, -1, 2.4), w / 2 + 2, 3, (0, 0, 1), shutters, wear=.8)
            for y in (h * .2, h * .8): b.beam((c - w / 4 + 1, y, 4.6), (c + w / 4 - 1, y, 4.6), 4, 2, (0, 1, 0), 'timber', **k)
    if box_:        # flowers under it
        b.beam((-w / 2 - 3, -9, 9), (w / 2 + 3, -9, 9), 11, 10, (0, 1, 0), 'planks', along='v'); [b.card((x, 9 + b.r.uniform(-2, 3), 9 + b.r.uniform(-2, 2)), 20, 16, b.r.uniform(-50, 50), ('posy', dict(col=box_))) for x in np.linspace(-w / 2, w / 2, 5)]
    if lit: b.lamp((0, h * .5, 16), (.55, .32, .13), 34, 1., False)
    return b.frame(o, 0, M)
def round_window(b, at, turn=0., r=17, wood=None, col='#ffb050', bright=1.):
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); b.disc((0, 0, .8), (0, 0, 1), r, ('pane', dict(col=col, bright=bright)), wear=0, dens=1.6, up=(0, 1, 0)); a = np.linspace(0, 2 * np.pi, 13); b.tube([(np.sin(x) * r, np.cos(x) * r, 1.5) for x in a], 3.6, 'timber', 6, up=(0, 0, 1), **(dict(pal=wood) if wood else {})); b.beam((0, r, 2), (0, -r, 2), 2.6, 2.6, (0, 0, 1), ends=(0, 0)); b.beam((-r, 0, 2), (r, 0, 2), 2.6, 2.6, ends=(0, 0)); b.lamp((0, 0, 16), (.55, .32, .13), 34, 1., False); return b.frame(o, 0, M)
def chimney(b, x, z, y0, y1, w=40, d=36, skin='rubble', pal='grey', pots=1, **k):
    for i, (a, c, g) in enumerate(((y0, y1 - 12, 0), (y1 - 12, y1 - 4, 4), (y1 - 4, y1, 1))):
        W, D = w / 2 + g, d / 2 + g
        for p, q in (((x - W, z + D), (x + W, z + D)), ((x + W, z + D), (x + W, z - D)), ((x + W, z - D), (x - W, z - D)), ((x - W, z - D), (x - W, z + D))): b.wall(p, q, a, c, skin, pal=pal, solid='wall_nograb' if i == 0 else None, **k)
        b.flat((x - W, c, z - D), (2 * W, 0, 0), (0, 0, 2 * D), skin, pal=pal, **k)
        if g: b.flat((x - W, a, z + D), (2 * W, 0, 0), (0, 0, -2 * D), skin, pal=pal, **k)
    for i in range(pots): b.lathe([(6.5, y1 + 17), (8, y1 + 15), (6, y1 + 12), (8, y1 - 1)], 'clay', 9, (x + (i - (pots - 1) / 2) * 17, z)); b.disc((x + (i - (pots - 1) / 2) * 17, y1 + 16.5, z), (0, 1, 0), 6.3, 'black', sides=9)
    return b
def lantern(b, at, drop=14., s=1., col='#ffb850', reach=95., power=.9):
    """hangs from at"""
    x, y, z = at; b.beam((x, y, z), (x, y - drop, z), 1.6, skin='iron', ends=(0, 0)); y -= drop; b.lathe([(1, y + 1), (4 * s, y - 2 * s), (9 * s, y - 6 * s)], 'iron', 6, (x, z)); b.lathe([(6.5 * s, y - 6 * s), (7.2 * s, y - 13 * s), (5.6 * s, y - 21 * s)], ('pane', dict(col=col, lead=7., bright=1.25)), 6, (x, z), wear=0, dens=2.); b.lathe([(7 * s, y - 21 * s), (7.4 * s, y - 24 * s)], 'iron', 6, (x, z)); b.disc((x, y - 24 * s, z), (0, -1, 0), 7.4 * s, 'iron', sides=6); return b.lamp((x, y - 32 * s, z), (1., .62, .28), reach, power)
def steps(b, w, n, high, deep, z=0., skin='ashlar', **k):
    """down from height n * high at z towards +z"""
    for i in range(n):
        y = (n - i) * high; z1 = z + (i + 1) * deep; b.flat((-w / 2, y, z1 - deep), (w, 0, 0), (0, 0, deep), skin, solid='stone', **k); b.flat((-w / 2, y, z1), (w, 0, 0), (0, -y, 0), skin, solid='stone', **k)
        for s in (-1, 1): b.flat((s * w / 2, y, z1 - (s < 0) * deep), (0, 0, -s * deep), (0, -y, 0), skin, solid='wall_nograb', **k)
    return b
def barrel(b, x, z, y=0., s=1.):
    b.turned([(11 * s, y + 34 * s), (13.5 * s, y + 24 * s), (14.5 * s, y + 17 * s), (13.5 * s, y + 9 * s), (11 * s, y)], ('planks', dict(wide=8.)), 10, (x, z)); b.disc((x, y + 32.5 * s, z), (0, 1, 0), 10.8 * s, ('planks', dict(wide=6., along='v')), sides=10); [b.lathe([(r * s, y + (h + 1.7) * s), (r * s, y + (h - 1.7) * s)], 'iron', 10, (x, z)) for h, r in ((27, 13.7), (8, 13.9))]; b.box(x - 11 * s, y, z - 11 * s, x + 11 * s, y + 34 * s, z + 11 * s, 'wood'); return b
def crate(b, x, z, y=0., s=24., turn=0.):
    M, o = b.M, b.at; b.frame(b.w((x, y, z)), 0, M @ yaw(turn)); h = s / 2; k = dict(pal='pale', wide=8., solid='wood')
    for p, q in (((-h, h), (h, h)), ((h, h), (h, -h)), ((h, -h), (-h, -h)), ((-h, -h), (-h, h))): b.wall(p, q, 0, s, 'planks', **{**k, 'solid': 'wood'}, along='u')
    b.flat((-h, s, -h), (s, 0, 0), (0, 0, s), 'planks', **k)
    for a in (-1, 1):
        for c in (-1, 1): b.beam((a * h, s + .8, c * h), (a * h, 0, c * h), 4, 4, (0, 0, 1)); b.beam((-h, (a > 0) * s, c * h), (h, (a > 0) * s, c * h), 4, 4); b.beam((c * h, (a > 0) * s, -h), (c * h, (a > 0) * s, h), 4, 4)
    return b.frame(o, 0, M)
def pot(b, x, z, y=0., s=1., pal=None): k = dict(pal=pal) if pal else {}; b.turned([(6 * s, y + 25 * s), (7.5 * s, y + 26 * s), (6.4 * s, y + 22 * s), (11 * s, y + 16 * s), (12 * s, y + 11 * s), (7.5 * s, y)], 'clay', 10, (x, z), **k); b.disc((x, y + 24.5 * s, z), (0, 1, 0), 6.4 * s, 'black', sides=10); b.box(x - 9 * s, y, z - 9 * s, x + 9 * s, y + 24 * s, z + 9 * s); return b
def woodpile(b, x0, x1, z, rows=4, r=6.5, long=34, pal='oak'):
    """logs, their ends to the front"""
    n = int((x1 - x0) / (2 * r))
    for j in range(rows):
        for i in range(n - j % 2): x = x0 + r + 2 * r * i + (j % 2) * r + b.r.uniform(-.8, .8); y = r + j * r * 1.72; q = r * b.r.uniform(.88, 1.05); zz = z + b.r.uniform(-3, 3); b.tube([(x, y, zz - long / 2), (x, y, zz + long / 2)], q, 'bark', 7, up=(0, 1, 0), caps=(0, 1), size=6., pal='oak', dens=.8)
    b.box(x0, 0, z - long / 2, x1, rows * r * 1.72 + 3, z + long / 2, 'wood'); return b
def fence(b, P, h=38., gap=34., pal='old'):
    """posts and two rails through these points (x, z)"""
    for (x0, z0), (x1, z1) in zip(P, P[1:]):
        L = np.hypot(x1 - x0, z1 - z0); n = max(1, round(L / gap)); t = lambda k: (x0 + (x1 - x0) * k, z0 + (z1 - z0) * k)
        for i in range(n + 1): x, z = t(i / n); j = b.r.uniform(-2, 2, 2); b.beam((x + j[0], h + b.r.uniform(-3, 4), z + j[1]), (x, -6, z), 6, 6, (0, 0, 1), pal=pal)
        for y in (h * .42, h * .82): a, c = t(-.02), t(1.02); b.beam((a[0], y + b.r.uniform(-2, 2), a[1]), (c[0], y + b.r.uniform(-2, 2), c[1]), 3, 5, pal=pal, n=2, bend=b.r.uniform(-1, 2))
        w = 3 / max(L, 1) * np.array([z1 - z0, x0 - x1]); b.flat((x0, h + 60, z0), (x1 - x0, 0, z1 - z0), (0, -h - 60, 0), 'black', draw=False, solid='wall_nograb'); b.flat((x1, h + 60, z1), (x0 - x1, 0, z0 - z1), (0, -h - 60, 0), 'black', draw=False, solid='wall_nograb')
    return b
def ladder(b, x, z, y0, y1, w=30., lean=0., pal='old'):
    """Link climbs it: its front looks to +z"""
    for s in (-1, 1): b.beam((x + s * w / 2, y1 + 8, z), (x + s * w / 2, y0, z + lean), 4.5, 5, (0, 0, 1), pal=pal)
    for y in np.arange(y0 + 9, y1, 11.): b.beam((x - w / 2 - 3, y + b.r.uniform(-.8, .8), z + lean * (1 - (y - y0) / (y1 - y0))), (x + w / 2 + 3, y + b.r.uniform(-.8, .8), z + lean * (1 - (y - y0) / (y1 - y0))), 4, 4, pal=pal)
    b.flat((x - w / 2, y1 + 15, z + 1.5), (w, 0, 0), (0, y0 - y1 - 15, 0), 'black', draw=False, solid='ladder'); b.flat((x + w / 2, y1 + 20, z - 2.5), (-w, 0, 0), (0, -20, 0), 'black', draw=False, solid='ladder_top'); return b      # the second is for going down
def tufts(b, P, n, size=(16, 14), skin='tuft', spread=5., **k):
    """grass along a line of points (x, y, z)"""
    P = np.array(P, float); d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    for t in b.r.uniform(0, d[-1], n): p = np.array([np.interp(t, d, P[:, j]) for j in range(3)]) + b.r.normal(0, spread, 3) * [1, 0, 1]; q = b.r.uniform(.7, 1.3); b.card(p + [0, size[1] * q - 1, 0], size[0] * q, size[1] * q, b.r.uniform(-90, 90), skin, **k)
    return b
def bough(b, P, r, skin='bark', sides=7, **k): return b.tube(P, r, skin, sides, **k)
def crown(b, c, R, n=1, skin='leaves', cards=26, seed=5, flat=.75, **k):
    """a ball of leaves with loose ones round it"""
    c = vec(*c); f = lambda P: noise_(P, R * .8, seed) * R * .20; a = np.linspace(.01, np.pi - .01, 9); b.turned([(np.sin(x) * R, c[1] + np.cos(x) * R * flat) for x in a], skin, 14, (c[0], c[2]), rough=f, wear=0, leafy=True, dens=.7, **k)
    for i in range(cards): z = 1 - 2 * (i + .5) / cards; th = i * 2.4; q = np.sqrt(1 - z * z); d = vec(q * np.sin(th), z * flat, q * np.cos(th)); s = R * b.r.uniform(.35, .6); b.card(c + d * R * 1.02 + [0, s * .5, 0], s, s, np.degrees(np.arctan2(d[0], d[2])) + b.r.uniform(-40, 40), 'sprig', wear=0)
    return b
def noise_(P, size, seed):
    from land import noise
    return noise(np.asarray(P), size, 2, seed)
