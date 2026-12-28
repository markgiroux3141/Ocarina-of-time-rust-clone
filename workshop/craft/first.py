from lib import *
REG = []
def tex(cat, name, w, h, seed=1, edge=False, **kw):
    def d(f): REG.append((cat, name, w, h, seed, edge, f, kw)); return f
    return d
GREY = ('#121216', '#3a3a40', '#6e6e74', '#a4a4a6', '#dcdcd8')
OLIVE = ('#12140c', '#36382a', '#66684c', '#98987a', '#d0ceac')
OCHRE = ('#1a1008', '#4c381e', '#86683c', '#b8985e', '#ead2a0')
GREEN = ('#0c1408', '#26381a', '#4a6430', '#7c9450', '#b8c888')
BROWN = ('#120a04', '#38200e', '#6c4422', '#9c6c3c', '#cca068')
RUST = ('#160804', '#4a1c0c', '#8a3c1a', '#bc6830', '#eaa868')
BLUE = ('#080c18', '#1c2a40', '#3e5470', '#7088a0', '#b4c8d4')
SAND = ('#4a3418', '#8c6a38', '#bc9858', '#dcc088', '#f8e8bc')

# ------------------------------------------------------------------ walls
def masonry(t, D, I, U, V, pal, joint=.3, bevel=1.5, rough=.5, uneven=.12, tilt=.35, moss=0., deep=.8, mosspal=GREEN, chips=.5, k=1., stain=.1, tone=.42, **o):
    n = t.own(t.nz(7, p=2.9), I); g = t.own(t.nz(3, p=2.2), I); fine = t.nz(2.2, p=1.8); big = t.nz(18, p=3)
    D = D - chips * sm(.7, 2.2, t.nz(5, p=3)) * 1.1
    e = sm(joint * .4, joint + bevel, D)
    h = 1.5 * e ** .8 + (rough * .34 * n + .07 * rough * g) * e + tilt * (t.per(I) * U + t.per(I) * V) * e
    l = t.lit(h, k); ao = sm(-.2, joint + .75, D)
    v = tone + (l - .5) * .85 + t.per(I) * uneven + .06 * n + .06 * g + stain * big * .6 + .025 * fine
    v = v * (1 - deep + deep * ao); c = ramp(v, *pal)
    hue = t.per(I); c = c * (1 + np.stack([hue * .035, hue * .005, -hue * .05], -1))
    if moss:
        m = t.nz(9, p=2.2) * .8 + (.9 - 1.6 * e) + .5 * V * 1.0
        c = mix(c, ramp(v * .95 + .02, *mosspal), sm(1.5 - moss * 2.2, 2.6 - moss * 2.2, m) * .85)
    return c, h, v

@tex('walls', 'brick_olive', 32, 32, 3)
def _(t, pal=OLIVE, moss=.35, **k):
    return t.out(masonry(t, *t.bricks(4, 2, jx=.12, jy=.08), pal, moss=moss, **k)[0])
@tex('walls', 'brick_long_grey', 32, 32, 5)
def _(t):
    D, I, U, V = t.bricks(5, [2, 1, 2, 2, 1], jx=.3, jy=.35, stagger=.37)
    return t.out(masonry(t, D, I, U, V, GREY, rough=.6, uneven=.16)[0])
@tex('walls', 'block_wall_mossy', 64, 64, 7)
def _(t):
    D, I, U, V = t.bricks(6, [3, 4, 3, 3, 4, 3], jx=.25, jy=.25)
    return t.out(masonry(t, D, I, U, V, OLIVE, rough=.7, moss=.62, bevel=2)[0])
@tex('walls', 'big_blocks_ochre', 32, 32, 11)
def _(t):
    return t.out(masonry(t, *t.bricks(2, 1, jx=.1, stagger=.5), OCHRE, bevel=2.4, rough=.9, tilt=.25, chips=.9)[0])
@tex('walls', 'fieldstone', 64, 32, 4)
def _(t):
    return t.out(masonry(t, *t.stones(16, 1.5, wob=.6), OLIVE, bevel=3, rough=.5, tilt=.6, uneven=.16, joint=.5)[0])
@tex('walls', 'fieldstone_warm', 64, 32, 9)
def _(t):
    return t.out(masonry(t, *t.stones(13, 1.4, wob=.8), BROWN, bevel=3.4, rough=.6, tilt=.7, uneven=.15, tone=.5)[0])
@tex('walls', 'fire_brick', 32, 32, 6)
def _(t):
    c, h, v = masonry(t, *t.bricks(4, 2, jx=.2, jy=.15), RUST, rough=.7, uneven=.2, tilt=.5); return t.out(c)
@tex('walls', 'plaster', 32, 32, 2)
def _(t):
    n = t.nz(14, p=2.6); f = t.nz(3, p=1.5); h = .3 * n + .12 * f
    v = .62 + (t.lit(h, .8) - .5) * .9 + .05 * n
    return t.out(ramp(v, '#4c3c20', '#8a7448', '#c0a878', '#e0d0a4', '#f4ecd0'))

# ------------------------------------------------------------------ ground
@tex('ground', 'grass_soft', 32, 32, 3)
def _(t, pal=('#1c3008', '#38540e', '#587418', '#7c9428', '#a8b848')):
    a = t.nz(9, 2.2, p=2, ang=-35); b = t.nz(12, p=2.6); f = t.nz(2, 1, p=1.2, ang=-50)
    return t.out(ramp(.47 + .10 * a + .09 * b + .045 * f, *pal))
def lawn(t, pal, n=2600, l=(2.2, 4.2), w=.7, lean=.25, dark=.0, big=.12):
    p = t.pen(); patch = t.un(14, p=3); c0 = [hexc(x) for x in pal]
    X = t.r.uniform(0, t.w, n); Y = np.sort(t.r.uniform(0, t.h, n)); Y = t.r.permutation(Y)
    for x, y in zip(X, Y):
        q = patch[int(y * S) % t.H, int(x * S) % t.W]; z = np.clip(.5 + (q - .5) * big * 4 + t.r.normal(0, .16), 0, 1)
        tip = ramp(np.array([z]), *pal[2:])[0]; root = ramp(np.array([z * .7]), *pal[:3])[0]
        p.blade(x, y, t.r.uniform(*l), t.r.normal(lean, .5), w * t.r.uniform(.7, 1.3), root, tip, t.r.normal(0, .5))
    return p.arr()[0]
@tex('ground', 'grass_blades', 32, 32, 3)
def _(t): return t.out(lawn(t, ('#142408', '#28400c', '#446014', '#6c8820', '#a4b440')), sharp=.3)
@tex('ground', 'grass_meadow', 64, 64, 5)
def _(t): return t.out(lawn(t, ('#1c2808', '#34460e', '#566a1c', '#869030', '#c0b858'), n=6500, l=(2.5, 5), big=.2), sharp=.3)
@tex('ground', 'dirt', 32, 32, 8)
def _(t, pal=('#2c1c0e', '#5c4024', '#86643c', '#a88658', '#ccae80')):
    n = t.nz(12, p=2.1); f = t.nz(2.5, p=1.3); h = .5 * n + .25 * f
    D, I, U, V = t.stones(60, wob=.3); peb = (t.per(I) > .55) * sm(.2, .9, D); h = h + peb * .7
    v = .45 + (t.lit(h, .7) - .5) * .6 + .07 * n + peb * .08
    return t.out(ramp(v, *pal))
@tex('ground', 'sand_ripples', 32, 32, 4)
def _(t):
    ph = (t.y / t.h * 4 + .17 * t.nz(22, 14, p=4)) * 2 * np.pi
    h = .8 * (np.sin(ph) + .25 * np.sin(2 * ph + .9)) + .06 * t.nz(3, p=1.8)
    return t.out(ramp(.56 + (t.lit(h, .55) - .5) * .5 + .035 * t.nz(12), *SAND))
@tex('ground', 'flagstones', 64, 64, 6)
def _(t):
    return t.out(masonry(t, *t.stones(17, 1.15, wob=.5), GREY, bevel=1.3, rough=.6, tilt=.3, uneven=.12, moss=.45, k=.8, joint=.9)[0])
@tex('ground', 'cobbles', 32, 32, 6)
def _(t):
    return t.out(masonry(t, *t.stones(22, 1.1, wob=.15), OLIVE, bevel=2.6, rough=.2, k=.6, tilt=.12, uneven=.14, chips=0)[0])
@tex('ground', 'tiles_worn', 32, 32, 9)
def _(t):
    return t.out(masonry(t, *t.bricks(2, 2, jx=0, stagger=0, wob=.12), OCHRE, bevel=.8, rough=.55, tilt=.18, uneven=.16, joint=.5, k=.8)[0])

# ------------------------------------------------------------------ rock
def facets(t, n, ax, amp=1.2):
    """broken faces: each piece its own slope"""
    D, I, U, V = t.stones(n, ax, wob=1., wsize=6); return D, I, amp * (t.per(I) * U + t.per(I) * V) + t.per(I) * .8
def cliff(t, pal=BROWN, other=OLIVE, tone=.45, n=(8, 26), ax=.42, amp=(3., 1.1), other_amt=.55):
    """tall broken faces, a few large ones and smaller ones on them"""
    f = 0
    for k, a in zip(n, amp):
        D, I, U, V = t.stones(k, ax, wob=1.1, wsize=8); f = f + a * (t.per(I) * U + .7 * t.per(I) * V + .8 * t.per(I)) + .5 * a * sm(0, 1.2, D)
    h = t.blur(f, .3) + .45 * t.nz(5, 10, p=2.7); w = t.nz(11, p=2.8)
    v = tone + (t.lit(h, .5) - .5) * .72 + .075 * np.clip(t.cav(h, 2.4), -2.6, 1.4) + .05 * w + .04 * t.nz(2.5, 4, p=2)
    return mix(ramp(v, *pal), ramp(v, *other), sm(.1, 1.6, w) * other_amt)
@tex('rock', 'cliff_brown', 32, 64, 3)
def _(t): return t.out(cliff(t))
@tex('rock', 'cliff_olive', 32, 64, 21)
def _(t): return t.out(cliff(t, OLIVE, OCHRE, n=(6, 20), ax=.3))
@tex('rock', 'cliff_red', 32, 32, 9)
def _(t): return t.out(cliff(t, RUST, BROWN, n=(6, 18), ax=.8))
@tex('rock', 'crag_grey', 32, 32, 5)
def _(t, pal=GREY):
    D1, I1, f1 = facets(t, 9, .8, 2.2); D2, I2, f2 = facets(t, 38, .8, .8)
    h = t.blur(f1 + f2, .3) + .25 * t.nz(3, p=1.5) + .8 * sm(0, .8, D1)
    v = .42 + (t.lit(h, .7) - .5) * .75 + .1 * np.clip(t.cav(h, 1.5), -2, 1) + .04 * t.nz(12)
    return t.out(ramp(v, *pal))
@tex('rock', 'strata', 64, 64, 6)
def _(t):
    D, I, U, V = t.bricks(8, [2, 1, 3, 2, 1, 2, 3, 1], jx=.8, jy=.7, stagger=.4, wob=1.5, wsize=14)
    c, h, v = masonry(t, D, I, U, V, ('#180e08', '#4a3420', '#8a6a44', '#b89468', '#e4c898'), joint=.05, bevel=2.2, rough=1.1, tilt=1., deep=.5, uneven=.15, chips=.9, tone=.46)
    return t.out(c)
# ------------------------------------------------------------------ wood
def boards(t, n, pal, vertical=False, knots=3, per=1, joint=.4, tone=.47, nails=True, con=.34, ends=True, jx=.3):
    """n boards; per: lengths of board across"""
    if vertical: # laid out lying, then turned
        q = T(t.h, t.w, 0); q.r = t.r; c, h, v = boards(q, n, pal, False, knots, per, joint, tone, nails, con, ends, jx)
        # light comes from above and left, so a board turned keeps its lit side
        return np.swapaxes(c, 0, 1), np.swapaxes(h, 0, 1), np.swapaxes(v, 0, 1)
    D, I, U, V = t.bricks(n, per, jx=jx, jy=.1, stagger=.5 if ends else 0, wob=.12, wsize=8)
    if not ends:
        D = np.minimum((V + 1), (1 - V)) * t.h / n / 2; I = (I // 64) * 64
    bh = t.h / n; kn = [(t.r.uniform(0, t.w), (t.r.integers(0, n) + t.r.uniform(.35, .65)) * bh, t.r.uniform(.7, 1.15) * min(bh / 7, 1.3)) for _ in range(knots)]
    g, k = t.grain(knots=kn, I=I)
    e = sm(joint * .3, joint + .7, D); h = e * 1.1 + .3 * g * e - .12 * V ** 2
    v = tone + (g - .5) * con + (t.lit(h, .9) - .5) * .6 + t.per(I) * .09 + .035 * t.nz(12, 5) 
    v = v - .33 * k * (1 - .4 * sm(.8, 1, k))
    if nails and ends:
        for sx in (-1, 1):
            pass
    v = v * (.13 + .87 * sm(joint * .15, joint + .5, D)); hue = t.per(I)
    return ramp(v, *pal) * (1 + np.stack([hue * .06, hue * .0, -hue * .08], -1)), h, v
@tex('wood', 'planks_brown', 64, 32, 3)
def _(t): return t.out(boards(t, 4, BROWN, knots=4)[0])
@tex('wood', 'planks_old_grey', 32, 32, 5)
def _(t): return t.out(boards(t, 4, OLIVE, vertical=True, knots=2, ends=False)[0])
@tex('wood', 'floorboards_honey', 64, 32, 8)
def _(t): return t.out(boards(t, 5, ('#1c0e04', '#5a3410', '#94642a', '#c09048', '#e8c880'), knots=4, con=.26)[0])
@tex('wood', 'bark', 32, 64, 4)
def _(t, pal=('#0e0a06', '#32261a', '#64503a', '#947c5c', '#c8b490')):
    D, I, U, V = t.stones(17, .3, wob=1.5, wsize=9); f = t.nz(2.4, 12, p=2.4)
    h = 2.0 * sm(-.2, 2.2, D) + .35 * f + .7 * t.per(I) * U
    v = .47 + (t.lit(h, .6, (-.8, -.3, .6)) - .5) * .7 + .05 * f + .05 * t.nz(12) + t.per(I) * .06
    v = v * (.25 + .75 * sm(-.1, 1.1, D)); return t.out(ramp(v, *pal))
