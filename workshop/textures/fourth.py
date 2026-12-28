"""The same surfaces flatter: thin joints, little relief, mottled colour, as many of the original's are."""
from third import *
REG = []
def tex(cat, name, w, h, seed=1, edge=False, **kw):
    def d(f): REG.append((cat, name, w, h, seed, edge, f, kw)); return f
    return d
def flat(t, D, I, U, V, pal, spot, tone=.6, joint=.42, amt=.75, uneven=.05):
    """spot: the colour its stains have"""
    D = D - .5 * sm(.6, 2, t.nz(5, p=3)); e = sm(.05, 1.0, D); n = t.own(t.nz(6, p=2.3), I); f = t.nz(2.2, p=1.5)
    v = tone + .06 * n + .045 * f + uneven * t.per(I) + (t.lit(1.0 * sm(0, 1.3, D) + .1 * n, .5) - .5) * .38
    c = ramp(v, *pal); c = mix(c, ramp(v - .06, *spot), sm(.3, 1.7, t.nz(5, p=2) + .7 * (1 - e)) * amt); return c * (joint + (1 - joint) * e)[..., None]
MOSS = ('#141c08', '#34440f', '#5c741c', '#88a034', '#b8cc60'); YOL = ('#1c1c0c', '#48481c', '#787848', '#a8a872', '#d8d8b0')
@tex('walls', 'brick_olive_b', 32, 32, 3)
def _(t): return t.out(flat(t, *t.bricks(4, 1.5 and 2, jx=.22, jy=.05, wob=.12), YOL, MOSS, .62), sharp=.3)
@tex('walls', 'brick_mossy_grey_b', 32, 32, 8)
def _(t): return t.out(flat(t, *t.bricks(4, [1, 2, 2, 1], jx=.3, jy=.05, wob=.12, stagger=.35), ('#14181a', '#3c4440', '#6c766c', '#98a094', '#c8ccc0'), MOSS, .55), sharp=.3)
@tex('walls', 'fire_brick_b', 32, 32, 9)
def _(t): return t.out(flat(t, *t.bricks(4, 2, jx=.2, jy=.1, wob=.12), RUST, ('#0c0404', '#2c0c08', '#581c10', '#8c3418', '#b45428'), .52, .3), sharp=.3)
@tex('walls', 'block_wall_b', 64, 64, 7)
def _(t): return t.out(flat(t, *t.bricks(6, [3, 4, 3, 3, 4, 3], jx=.25, jy=.2, wob=.15), OCHRE, OLIVE, .56, .35, uneven=.08), sharp=.3)
@tex('ground', 'grass_fine_b', 32, 32, 6)
def _(t):
    v = .47 + .04 * t.nz(12, p=3) + .13 * t.nz(3.2, 1.6, p=2, ang=-55); c = ramp(v, '#2c4408', '#4c6814', '#6c8c20', '#8ca434', '#b0c05c')
    return t.out(mix(c, ramp(v, *YOL), sm(.2, 1.8, t.nz(3, p=2)) * .7), sharp=.3)
@tex('ground', 'dirt_b', 32, 32, 7)
def _(t):
    v = .52 + .06 * t.nz(12, p=2.6) + .09 * t.nz(3, p=1.9); c = ramp(v, '#3c281a', '#6c4e36', '#927256', '#b49678', '#d4bea0'); return t.out(mix(c, ramp(v, *OCHRE), sm(-.4, 1.8, t.nz(9, p=2.2)) * .55), sharp=.3)
@tex('wood', 'planks_b', 64, 32, 6)
def _(t):
    kn = [(t.r.uniform(0, 64), 4 + 8 * (i % 4) + t.r.uniform(-1.5, 1.5), .75) for i in range(6)]; g, k = t.grain(knots=kn, sway=.5); yy = (t.y % 8); e = sm(0, .8, np.minimum(yy, 8 - yy)); j = np.floor(t.y / 8)
    v = .56 + (g - .5) * .24 + .05 * np.sin(j * 2.4 + 1) + .04 * t.nz(14, 5, p=2.4) - .3 * k; 
    for x, y in ((3, 0), (35, 1), (19, 2), (51, 3)): d = np.abs(t.x - x); m = j == y; v = v - .35 * m * sm(.55, .1, d); v = v - .3 * m * sm(.6, .25, np.hypot(d - 2, np.abs(yy - 4) - 2))
    return t.out(ramp(v * (.55 + .45 * e), '#1c1008', '#54341c', '#8c6038', '#b48858', '#dcb888'), sharp=.4)
@tex('wood', 'bark_b', 32, 64, 5)
def _(t):
    f = .5 * t.nz(4.5, 22, p=3, ang=8) + .8 * t.nz(2.4, 13, p=2.8, ang=8); h = 1.5 * np.tanh(f * 1.3); v = .42 + (t.lit(h, .55, (-.85, -.2, .6)) - .5) * .6 + .13 * np.tanh(f * 1.5) + .04 * t.nz(10)
    return t.out(ramp(v, '#0c0804', '#382410', '#74562c', '#a89060', '#d4c8a0'))
@tex('rock', 'cliff_streaked_b', 32, 64, 6)
def _(t):
    f = .8 * t.nz(5, 26, p=2.6) + .5 * t.nz(2.5, 10, p=2.2); h = .8 * f; v = .53 + .11 * f + (t.lit(h, .5, (-.8, -.3, .6)) - .5) * .4; v = v * (1 - .5 * sm(17, 7, t.y) - .4 * sm(50, 63, t.y))
    c = mix(ramp(v, '#16160c', '#444028', '#7c7858', '#b0ac8c', '#dcdcc4'), ramp(v, *MOSS), sm(.6, 2, t.nz(7, 14, p=2.4)) * .6); p = Pen(t, wrapy=False)
    for lo, hi, dr in ((5, 11, 1), (5, 13, 0)):
        for x in np.arange(0, 32, .22):
            k = ramp(np.array([t.r.uniform(0, .9)]), '#1c3008', '#3c6014', '#6c9428', '#a4c04c')[0]; p.blade(x, -1 if dr else 65, t.r.uniform(lo, hi), (np.pi if dr else 0) + t.r.normal(0, .3), 1.5, k if dr else k * .4, k * .5 if dr else k * 1.1, t.r.normal(0, .5))
    q, a, _ = p.arr(); return t.out(mix(c, q, a), sharp=.3)
@tex('rock', 'rock_smooth_b', 32, 32, 6)
def _(t):
    f = t.warp(t.nz(12, 7, p=2.7), 1.5, 9); h = 1.6 * f; v = .5 + (t.lit(h, .35) - .5) * .6 + .05 * f + .035 * t.nz(2, p=1.5); return t.out(mix(ramp(v, *OCHRE), ramp(v, *GREY), .3 + .3 * sm(-1, 1, t.nz(9))), sharp=.3)
@tex('edges', 'vine_leafy_b', 32, 64, 5, edge=True)
def _(t):
    p = Pen(t, wrapy=False)
    for x0, L, ph in ((10, 62, 0), (22, 46, 2)):
        f = lambda y: x0 + 2.6 * np.sin(y * .19 + ph) + 1.1 * np.sin(y * .5 + ph)
        for y in np.arange(-1, L, .5): p.poly([(f(y) - .75, y), (f(y) + .75, y), (f(y + .6) + .75, y + .6), (f(y + .6) - .75, y + .6)], hexc('#8c5028') * (.75 + .3 * np.sin(y)))
        for i, y in enumerate(np.arange(1, L, 3.1)):
            s = 1 if i % 2 else -1; k = ramp(np.array([t.r.uniform(.2, .9)]), '#1c3c10', '#3c6c1c', '#6c9c30', '#a4c450')[0]; p.leaf(f(y), y, t.r.uniform(5.5, 7.5), np.pi - s * t.r.uniform(.6, 1.2), 3.2, k, .12)
    c, a, _ = p.arr(); return t.out(c, a)
@tex('liquid', 'lava_dark_b', 32, 32, 6)
def _(t):
    D, I, U, V = t.stones(9, 1.2, wob=1., wsize=9); n = t.nz(5, p=2.3); h = 2 * sm(.3, 2.8, D) + .5 * n; g = sm(1.0, .0, D)
    return t.out(mix(ramp(.4 + (t.lit(h, .6) - .5) * .7, '#040608', '#181c20', '#3c444c', '#707c88'), ramp(g, '#3c0000', '#a40400', '#f41408'), sm(.05, .6, g)))
