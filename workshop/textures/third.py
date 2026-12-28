from second import *
REG = []
def tex(cat, name, w, h, seed=1, edge=False, **kw):
    def d(f): REG.append((cat, name, w, h, seed, edge, f, kw)); return f
    return d
MARBLE = ('#3c3630', '#7c7268', '#b0a698', '#d8d0c0', '#f8f4e8'); ICE = ('#1c3c60', '#4478a4', '#80b4d4', '#bce0f0', '#f8ffff')
@tex('walls', 'temple_marble', 32, 32, 4)
def _(t):
    c, h, v = masonry(t, *t.bricks(2, 2, jx=0, wob=.08), MARBLE, joint=.15, bevel=.8, rough=.3, tilt=.12, uneven=.06, chips=.2, tone=.56, k=.7)
    vein = sm(.93, 1, t.ridge(12, 9, p=2.8, ang=30)); return t.out(mix(c, hexc('#8c6c58') * np.ones_like(c), vein * .5))
@tex('walls', 'brick_blue', 32, 32, 14)
def _(t): return t.out(masonry(t, *t.bricks(4, 2, jx=.15, jy=.1), BLUE, moss=.2, uneven=.14)[0])
@tex('walls', 'brick_bone', 32, 32, 12)
def _(t): return t.out(masonry(t, *t.bricks(5, [2, 3, 2, 2, 3], jx=.2, jy=.2), ('#100c14', '#38303c', '#6c6068', '#a4968c', '#d8ccb4'), chips=1.0, uneven=.13)[0])
@tex('walls', 'wall_grass_foot', 32, 64, 5)
def _(t):
    c, h, v = masonry(t, *t.bricks(8, 2, jx=.2, jy=.15), OLIVE, moss=.35); c = c * (1 - .45 * sm(38, 62, t.y))[..., None]
    p = Pen(t, wrapy=False)
    for i in range(420):
        z = i / 420; k = ramp(np.array([.2 + .6 * z + t.r.normal(0, .1)]), *LEAF)[0]
        p.blade(t.r.uniform(0, 32), 58 + 9 * z, 6 + t.r.uniform(0, 9) * (1 - .4 * z), t.r.normal(0, .25), 1.2, k * .45, k * 1.15, t.r.normal(0, .5))
    q, a, _ = p.arr(); return t.out(mix(c, q, a))
@tex('walls', 'plaster_timber', 64, 64, 5)
def _(t):
    w = Work(t, 0); n = t.nz(16, p=2.8); w.c = ramp(.66 + .05 * n + .03 * t.nz(3, p=1.8), '#5c4c30', '#94805c', '#c4b088', '#e4d4ac', '#f8f0d8'); w.h = .15 * n
    g, gv = t.grain(False, knots=[(20, 4, 1)])[0], t.grain(True)[0]; D = ('#120a04', '#34200e', '#5c3c20', '#845c34', '#b48c58')
    d = ((t.x - 6) * 50 - (t.y - 7) * 50) / np.hypot(50, 50); m = np.abs(d) < 2.6; w.put(m, 1.0, ramp(.5 + .3 * (t.at(g, t.x + t.y, t.x - t.y) - .5), *D))
    w.board(0, 0, 64, 7, 1.7, D, g, tone=.52); w.board(0, 57, 64, 64, 1.7, D, g, tone=.46); w.board(0, 7, 7, 57, 1.5, D, gv, tone=.5); w.board(57, 7, 64, 57, 1.5, D, gv, tone=.5)
    for x in (3.5, 60.5):
        for y in (3.5, 60.5): w.rivet(x, y, 1, ('#0c0a08', '#3c3830', '#7c7668'))
    return t.out(w.done(k=.7))
@tex('ground', 'checker_floor', 32, 32, 4)
def _(t):
    D, I, U, V = t.bricks(2, 2, jx=0, stagger=0, wob=.05); b = ((I // 64 + I % 64) % 2) == 0; n = t.nz(8, p=2.4); f = t.nz(2.5, p=1.6)
    v = .5 + .07 * n + .05 * f + .05 * t.per(I); c = np.where(b[..., None], ramp(v + .1, *MARBLE), ramp(v - .08, *RUST)); e = sm(-.1, .6, D); h = e + .15 * n
    return t.out(c * (.3 + .7 * e + (t.lit(h, .6) - .5) * .5)[..., None])
@tex('ground', 'path_pebbles', 32, 32, 7)
def _(t):
    D, I, U, V = t.stones(34, 1.15, wob=.3); on = t.per(I, 0, 1) > .3; e = sm(.25, 1.6, D) * on; n = t.nz(9, p=2.4); h = 1.3 * e ** .7 + .25 * n
    dirt = ramp(.42 + .08 * n + .04 * t.nz(2, p=1.4), '#2c1c0e', '#5c4024', '#86643c', '#a88658'); st = ramp(.5 + .16 * t.per(I) + .06 * n, *OCHRE) * .5 + ramp(.5 + .16 * t.per(I), *GREY) * .5
    return t.out(mix(dirt, st, sm(.05, .4, e)) * (.55 + .9 * (t.lit(h, .7) - .05) - .25 * t.shadow(h, slope=.7))[..., None])
@tex('ground', 'snow', 32, 32, 3)
def _(t):
    h = .6 * t.nz(16, p=3.4) + .12 * t.nz(4, p=2.4); v = .72 + (t.lit(h, .6) - .5) * .6 + .02 * t.nz(1.5, p=1); return t.out(ramp(v, '#4c6c9c', '#88a8cc', '#c0d4e8', '#e8f0f8', '#ffffff'))
@tex('ground', 'grass_flowers', 64, 64, 9)
def _(t):
    c = lawn(t, ('#182c08', '#2e480e', '#4c6e18', '#749028', '#acb84c'), n=6000, l=(2.5, 4.6), big=.12); p = t.pen()
    for i in range(11):
        x, y = t.r.uniform(0, 64, 2); k = hexc(['#f4e45c', '#f4f0e8', '#e8a0b8'][i % 3])
        for a in range(5): p.leaf(x, y, 2.5, a * 1.257 + i, 2.2, k * .86, .14)
        p.poly([(x - .7, y - .7), (x + .7, y - .7), (x + .7, y + .7), (x - .7, y + .7)], hexc('#c07818'))
    q, a, _ = p.arr(); return t.out(mix(c, q, a), sharp=.2, colours=16)
@tex('rock', 'ice_wall', 32, 32, 5)
def _(t):
    D, I, f = facets(t, 10, .6, 1.8); h = t.blur(f, .3) + .25 * t.nz(6, 12, p=2.8); v = .52 + (t.lit(h, .55) - .5) * .8 + .05 * t.nz(14) + .22 * np.exp(-D * 2.5); return t.out(ramp(v, *ICE))
@tex('rock', 'cliff_grass_top', 32, 64, 8)
def _(t):
    c = cliff(t, ('#14100a', '#40341e', '#7a6440', '#ac9464', '#dcc898'), GREEN, n=(7, 22)); c = c * (1 - .55 * sm(20, 9, t.y) - .35 * sm(48, 64, t.y))[..., None]; p = Pen(t, wrapy=False)
    for x in np.arange(0, 32, .09):
        k = ramp(np.array([t.r.uniform(.25, .95)]), *LEAF)[0]; p.blade(x, -1, 8 + 3 * np.sin(x * 2 * np.pi / 32 * 2 + 1) + t.r.uniform(0, 7), np.pi + t.r.normal(0, .15), 1.1, k * 1.15, k * .5, t.r.normal(0, .3))
    for x in np.arange(0, 32, .15):
        k = ramp(np.array([t.r.uniform(.5, 1)]), *LEAF)[0]; p.blade(x, -1, t.r.uniform(4, 8), np.pi + t.r.normal(0, .3), 1.1, k * 1.2, k, 0)
    q, a, _ = p.arr(); return t.out(mix(c, q, a), sharp=.2)
@tex('wood', 'log_end', 32, 32, 6)
def _(t):
    x, y = t.x - 16, t.y - 16; a = np.arctan2(y, x); r = np.hypot(x, y) * (1 + .05 * np.sin(a * 3 + 1) + .03 * np.sin(a * 5)) + .35 * t.nz(8, p=3)
    ring = np.interp(r % 32, np.arange(0, 32, .5), ndtr(gaussian_filter(t.r.standard_normal(64), .7) * 2)); cr = sm(.12, .02, np.abs(((a / 6.283 * 5 + .13 * np.sin(r)) % 1) - .5) * r / 5) * sm(2, 6, r)
    v = .56 + (ring - .5) * .3 - .012 * r - .3 * cr + .03 * t.nz(3); c = ramp(v, *OAK); b = r > 13.6
    c = np.where(b[..., None], ramp(.3 + .1 * t.nz(3), '#0e0a06', '#32261a', '#64503a', '#947c5c'), c); return t.out(c, sm(15.6, 15.5, r))
@tex('wood', 'log_wall', 32, 32, 7)
def _(t):
    g = t.grain(False, knots=[(8, 4, 1), (22, 20, 1.1)])[0]; j = np.floor(t.y / 8); V = (t.y / 8 % 1) * 2 - 1; h = 4 * np.sqrt(np.maximum(1 - V ** 2, 0)); g = t.at(g, t.x + 11 * j, t.y + 3 * j)
    v = .44 + (g - .5) * .3 + (.5 - (V + .35) ** 2) * .32 + .04 * t.nz(10); v = v * (.2 + .8 * sm(0, .35, 1 - np.abs(V))); return t.out(ramp(v, *OAK))
@tex('objects', 'hay', 32, 32, 3)
def _(t):
    p = t.pen(); p.poly([(0, 0), (32, 0), (32, 32), (0, 32)], hexc('#4c3410'))
    for i in range(400):
        z = i / 400; c = ramp(np.array([np.clip(z * .75 + t.r.normal(0, .15), 0, 1)]), '#5c4014', '#94702c', '#ccac58', '#f4e4a0')[0]; p.blade(*t.r.uniform(0, 32, 2), t.r.uniform(8, 14), t.r.normal(1.4, .5), 1.0, c, c * .9, t.r.normal(0, .15))
    return t.out(p.arr()[0])
@tex('objects', 'sign_board', 64, 32, 5)
def _(t):
    w = Work(t); g = t.grain(False, knots=[(14, 9, 1.2), (47, 21, 1.3)])[0]; edge = .7 * t.nz(6, p=3)
    for i, (a, b) in enumerate(((2, 11.3), (11.5, 20.6), (20.8, 30))):
        d = np.minimum(np.minimum(t.x - 1.6 - .8 * t.r.uniform() + edge * .5, 62.5 - t.x + edge * .5), np.minimum(t.y - a, b - t.y)); G = t.at(g, t.x + 17 * i, t.y + 2 * i); w.put(d > 0, 1 + .25 * G - .6 * (1 - sm(0, .9, d)), ramp(.55 + (G - .5) * .4, *PALE))
    for x in (6, 58):
        for y in (6.5, 25.5): w.rivet(x, y, .9, ('#0c0a08', '#48443c', '#98907c'))
    return t.out(w.done(k=.7), (w.h > 0).astype(float))
@tex('objects', 'cloth_blue', 32, 32, 3)
def _(t):
    f = np.sin(t.x / 32 * 6 * np.pi + .7 * t.nz(20, 60, p=4)); h = 1.4 * f; v = .45 + (t.lit(h, .5, (-.8, -.2, .6)) - .5) * .7 + .03 * np.sin(t.x * 2 * np.pi) * np.sin(t.y * 2 * np.pi) + .03 * t.nz(8); c = ramp(v, '#081030', '#142c6c', '#2c54a4', '#6890d0')
    b = np.abs(t.y - 26) < 1.6; b |= np.abs(t.y - 30) < .6; return t.out(np.where(b[..., None], ramp(v + .05, *BRONZE), c))
@tex('objects', 'pillar_flutes', 32, 32, 3)
def _(t):
    u = (t.x / 32 * 4 % 1) * 2 - 1; h = -1.8 * np.sqrt(np.maximum(1 - u ** 2, 0)) * (np.abs(u) < .85) + .15 * t.nz(8, p=2.4); v = .52 + (t.lit(h, .8, (-.8, -.15, .6)) - .5) * 1.0 - .16 * sm(.75, .1, np.abs(u)) + .04 * t.nz(7) + .04 * t.nz(3, p=1.8); return t.out(ramp(v, *MARBLE))
@tex('edges', 'iron_grate', 32, 32, 4, edge=False)
def _(t):
    w = Work(t, 0); m = metal(t, IRON, .5, .3)
    for y in (6, 22): w.rect(-3, y - 1.7, 35, y + 1.7, 1, m, .8)
    for x in (4, 12, 20, 28): d = np.abs(t.x - x); w.put(d < 1.6, 1.2 + 1.2 * np.sqrt(np.maximum(1 - (d / 1.6) ** 2, 0)), m)
    for y in (6, 22):
        for x in (4, 12, 20, 28): w.rivet(x, y, .9)
    return t.out(w.done(), (w.h > .1).astype(float))
@tex('edges', 'fence_wood', 32, 32, 4)
def _(t):
    w = Work(t, 0); g, gv = t.grain(False)[0], t.grain(True)[0]; w.board(-3, 7, 35, 12.5, 1.2, PALE, g, tone=.6); w.board(-3, 20, 35, 25.5, 1.2, PALE, t.at(g, t.x + 9, t.y), tone=.55)
    top = np.abs(t.x - 16) * .9 + 1; d = np.minimum(4 - np.abs(t.x - 16), t.y - top); w.put(d > 0, 2.4 - .8 * (1 - sm(0, 1.4, d)) + .3 * gv, ramp(.46 + (gv - .5) * .4, *OAK))
    for y in (9.8, 22.8): w.rivet(16, y, 1)
    return t.out(w.done(), (w.h > .1).astype(float))
