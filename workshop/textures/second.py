from first import *
from first import REG as _R
REG = []
def tex(cat, name, w, h, seed=1, edge=False, **kw):
    def d(f): REG.append((cat, name, w, h, seed, edge, f, kw)); return f
    return d
# ---- things put together from parts: a height map where each part lies on the last
class Work:
    def __init__(s, t, base=0., col='#000000'):
        s.t = t; s.h = np.full(t.x.shape, float(base)); s.c = np.zeros(t.x.shape + (3,)) + hexc(col); s.own = np.full(t.x.shape, .5)
    def put(s, m, h, c):
        """m: 0..1 where; h: height there; c: its colours, unlit"""
        a = m > .5; s.h = np.where(a, h, s.h); s.c = np.where(a[..., None], c, s.c)
    def rect(s, x0, y0, x1, y1, h, c, bevel=.6, r=0.):
        t = s.t; d = np.minimum(np.minimum(t.x - x0, x1 - t.x), np.minimum(t.y - y0, y1 - t.y))
        if r:
            qx, qy = np.maximum(r - np.minimum(t.x - x0, x1 - t.x), 0), np.maximum(r - np.minimum(t.y - y0, y1 - t.y), 0)
            d = np.where((qx > 0) & (qy > 0), r - np.hypot(qx, qy), d)
        s.put(d > 0, h - bevel * (1 - sm(0, bevel + .4, d)), c); return d
    def rivet(s, x, y, r=.9, c=('#2a2a2e', '#8a8a92', '#e8e8ee'), h=.9):
        t = s.t; q = np.hypot(t.x - x, t.y - y); s.put(q < r, s.h[int(y * S) % t.H, int(x * S) % t.W] + h * np.sqrt(np.maximum(1 - (q / r) ** 2, 0)) , ramp(.55 + 0 * q, *c))
    def board(s, x0, y0, x1, y1, h, pal, seed_grain, vertical=False, tone=.5, con=.35, bevel=.6):
        g = seed_grain; s.rect(x0, y0, x1, y1, h + .25 * (g - .5), ramp(tone + (g - .5) * con, *pal), bevel)
    def done(s, k=.8, amb=.55, sh=.5, ao=.13, r=1.6, stain=.06):
        t = s.t; l = t.lit(s.h, k); q = t.shadow(s.h); a = np.clip(t.cav(s.h, r), -2.5, .6)
        f = (amb + (l) * (1 - amb) * 2) * (1 - sh * q) * (1 + ao * a) * (1 + stain * t.nz(12, p=2.4))
        return (s.c * f[..., None]).clip(0, 1)
WOOD = BROWN; OAK = ('#1c1006', '#4a3014', '#806030', '#b08c50', '#dcc088'); PALE = ('#2c2412', '#6c5c38', '#a08c5c', '#c8b484', '#ece0b8')
IRON = ('#0c0e12', '#282c32', '#50565e', '#848c94', '#ccd4d8'); BRONZE = ('#1c1004', '#54380c', '#94681c', '#cc9c3c', '#fce08c')
def metal(t, pal, tone=.45, rust=0.):
    n = t.nz(9, p=2.4); f = t.nz(2.5, p=1.6); v = tone + .07 * n + .04 * f; c = ramp(v, *pal)
    return mix(c, ramp(v + .05, *RUST), sm(1.6 - rust * 2, 2.4 - rust * 2, t.nz(7, p=1.9))) if rust else c

@tex('objects', 'crate', 32, 32, 2)
def _(t):
    w = Work(t); g = t.grain(True, knots=[(12, 14, 1.2), (21, 22, 1)])[0]; 
    for i in range(4): w.board(3 + i * 6.5, 2, 3 + (i + 1) * 6.5 - .3, 30, .3, OAK, t.at(g, t.x + 5 * i, t.y + 9 * i), tone=.42 + .1 * t.r.uniform(-1, 1))
    gh = t.grain(False)[0]; gd = t.grain(True)[0]
    # the brace across
    d = np.abs((t.x - 16) + (t.y - 16)) / np.sqrt(2); m = (d < 2.3); w.put(m, 1.5 - .5 * (1 - sm(0, .8, 2.3 - d)), ramp(.5 + (t.at(gh, t.x - t.y, t.x + t.y) - .5) * .3, *OAK))
    w.board(0, 0, 32, 4.6, 2.4, OAK, gh, tone=.58); w.board(0, 27.4, 32, 32, 2.4, OAK, gh, tone=.5)
    w.board(0, 4.6, 4.6, 27.4, 2.3, OAK, gd, tone=.53); w.board(27.4, 4.6, 32, 27.4, 2.3, OAK, gd, tone=.53)
    for x in (2.3, 29.7):
        for y in (2.3, 29.7): w.rivet(x, y, .8)
    return t.out(w.done())
@tex('objects', 'door_planks_iron', 32, 64, 3)
def _(t):
    w = Work(t); g = t.grain(True, knots=[(9, 20, 1.3), (22, 45, 1.2), (15, 57, 1)])[0]
    for i in range(5): w.board(i * 6.4, 0, (i + 1) * 6.4 - .15, 64, .5, WOOD, t.at(g, t.x + 3 * i, t.y + 17 * i), tone=.45 + .08 * t.r.uniform(-1, 1), bevel=.8)
    ir = metal(t, IRON, .42, .35)
    for y in (9, 49):
        w.rect(-3, y, 35, y + 5.5, 1.4, ir, .6)
        for x in (3, 11.7, 20.3, 29): w.rivet(x, y + 2.75, 1.05)
    q = np.hypot(t.x - 25.5, t.y - 33); w.put(np.abs(q - 2.9) < .85, 1.3 + .5 * (1 - (np.abs(q - 2.9) / .85) ** 2), metal(t, IRON, .6)); w.rivet(25.5, 29.6, 1.3)
    return t.out(w.done())
@tex('objects', 'door_carved', 32, 64, 8)
def _(t):
    w = Work(t, .8); g = t.grain(True)[0]; gh = t.grain(False)[0]; R = ('#140604', '#4a1c0c', '#7e3a1a', '#ac6434', '#dca468')
    w.board(0, 0, 32, 64, 2, R, g, tone=.5)
    for y0, y1 in ((5, 30), (34, 59)):
        w.rect(5, y0, 27, y1, .4, ramp(.38 + (g - .5) * .25, *R), .1); w.rect(7.5, y0 + 2.5, 24.5, y1 - 2.5, 1.3, ramp(.52 + (g - .5) * .3, *R), 1.4)
        cy = (y0 + y1) / 2; a = np.abs(t.x - 16) / 5.6 + np.abs(t.y - cy) / 8.2
        w.put(a < 1, 1.3 + .9 * sm(1, .75, a), ramp(.6 + (g - .5) * .2, *R)); w.put(a < .52, 1.0 + 0 * a, metal(t, BRONZE, .55))
    return t.out(w.done())
@tex('objects', 'barrel_side', 32, 32, 5)
def _(t):
    w = Work(t); g = t.grain(True)[0]
    for i in range(5): w.board(i * 6.4, 0, (i + 1) * 6.4, 32, .5, OAK, t.at(g, t.x + 4 * i, t.y + 9 * i), tone=.46 + .09 * t.r.uniform(-1, 1), bevel=.7)
    for y in (4, 24): w.rect(-3, y, 35, y + 4, 1.2, metal(t, IRON, .4, .3), .6); [w.rivet(x, y + 2, .7) for x in (8, 24)]
    return t.out(w.done())
@tex('objects', 'chest_side', 32, 32, 6)
def _(t):
    w = Work(t); g = t.grain(False, knots=[(12, 12, 1.2), (22, 20, 1)])[0]
    for i in range(4): w.board(0, i * 8, 32, (i + 1) * 8 - .1, .5, WOOD, t.at(g, t.x + 9 * i, t.y + 3 * i), tone=.5 + .07 * t.r.uniform(-1, 1))
    b = metal(t, BRONZE, .45); 
    for r in ((-2, 0, 34, 3.6), (-2, 28.4, 34, 32), (0, 0, 3.6, 32), (28.4, 0, 32, 32)): w.rect(*r, 1.5, b, .6)
    for x in (1.8, 30.2):
        for y in (1.8, 11, 21, 30.2): w.rivet(x, y, .8, BRONZE[1:])
    for y in (1.8, 30.2):
        for x in (11, 21): w.rivet(x, y, .8, BRONZE[1:])
    return t.out(w.done())
@tex('objects', 'iron_plate', 32, 32, 4)
def _(t):
    w = Work(t); m = metal(t, IRON, .45, .45); w.rect(-1, -1, 33, 33, .5, m); w.rect(.2, .2, 31.8, 31.8, 1.3, m, .7, r=1.5)
    for a in (3, 11.7, 20.3, 29):
        for p in ((a, 3), (a, 29), (3, a), (29, a)): w.rivet(*p, 1.0)
    w.rect(7, 7, 25, 25, .7, ramp(.36 + .08 * t.nz(8), *IRON), .1)
    return t.out(w.done(k=.7))
@tex('objects', 'pot_clay', 32, 32, 7)
def _(t):
    C = ('#2c1408', '#6c3818', '#a4602c', '#cc8c50', '#f0c890'); h = .25 * np.sin(t.y * 2 * np.pi / 2) * .5 + .15 * t.nz(20, 1.5, p=2)
    v = .52 + (t.lit(h, .6) - .5) * .5 + .05 * t.nz(10); c = ramp(v, *C)
    zz = np.abs((t.x / 8 % 1) - .5) * 2 * 5; band = (t.y > 9) & (t.y < 21); d = np.abs(t.y - 12.5 - zz)
    c = mix(c, ramp(v * .55, *C), (sm(1.3, .8, d) * band)); c = mix(c, ramp(v + .28, *C), sm(.9, .5, np.minimum(abs(t.y - 9), abs(t.y - 21))))
    return t.out(c)
@tex('objects', 'rug_key', 32, 32, 3)
def _(t, A='#7c1c14', B='#dca038'):
    weave = .5 + .10 * np.sin(t.x * 2 * np.pi) * np.sin(t.y * 2 * np.pi) + .07 * t.nz(10) + .05 * t.nz(.8, 5, p=1.5)
    c = hexc(A) * (weave * 1.7)[..., None]
    key = ["11111111", "00000001", "01111101", "01000101", "01011101", "01000001", "01111111", "00000000"]
    K = np.array([[int(a) for a in r] for r in key]); u, v = (t.x % 8).astype(int), (t.y - 3).astype(int)
    m = np.zeros_like(t.x); ok = (t.y >= 3) & (t.y < 11); m[ok] = K[v[ok], u[ok]]
    m = np.maximum(m, ((t.y > .6) & (t.y < 1.9)) | ((t.y > 12) & (t.y < 13.3)))
    q = np.abs((t.x % 16) - 8) + np.abs(t.y - 22.5); m = np.maximum(m, ((q > 4.6) & (q < 6.6)) | (q < 2))
    return t.out(mix(c, hexc(B) * (weave * 1.8)[..., None], t.blur(m, .12)))
# ---- carved stone
def carved(t, m, pal=GREY, depth=1.5, frame=True, k=.75, moss=0.):
    """m: 0..1, the figure that stands out"""
    n = t.nz(7, p=2.3); d = np.minimum(np.minimum(t.x, t.w - t.x), np.minimum(t.y, t.h - t.y))
    h = depth * t.blur(m, .22) + .16 * n + .05 * t.nz(2)
    if frame: h = np.where(d < 3.2, np.maximum(h, depth * 1.1 * sm(0, .7, d) * sm(3.2, 2.5, d) + .16 * n), h)
    l = t.lit(h, k); v = .44 + (l - .5) * .8 + .05 * n + .1 * np.clip(t.cav(h, 1.6), -2, 1) - .12 * t.shadow(h, slope=.5); c = ramp(v, *pal)
    if moss: c = mix(c, ramp(v, *GREEN), sm(.6, 1.6, t.nz(8) - 1.2 * t.cav(h, 1.6)) * moss)
    return c
@tex('carved', 'panel_spiral', 32, 32, 3)
def _(t):
    x, y = t.x - 16, t.y - 16; r = np.hypot(x, y); a = np.arctan2(y, x); s = np.cos(3 * a - 1.15 * r ** .82 * 1.3)
    m = sm(-.1, .25, s) * sm(11.3, 10.7, r) * sm(2.2, 2.8, r); m = np.maximum(m, sm(1.9, 1.4, r)); return t.out(carved(t, m, OLIVE, moss=.5))
@tex('carved', 'panel_sun', 64, 64, 5)
def _(t):
    x, y = t.x - 32, t.y - 32; r = np.hypot(x, y); a = np.arctan2(y, x)
    ray = np.abs(((a / (2 * np.pi) * 16) % 1) - .5) * 2; L = np.where((a / (2 * np.pi) * 16).astype(int) % 2 == 0, 25, 20)
    m = sm(0, .12, 1 - ray - .1 - (r - 12) / (L - 12) * .9) * (r > 12.5); m = np.maximum(m, sm(10.8, 10, r) * sm(6.4, 7.2, r)); m = np.maximum(m, sm(4.4, 3.8, r))
    return t.out(carved(t, m, OCHRE, 2))
@tex('carved', 'frieze_wave', 64, 32, 6)
def _(t):
    u = (t.x % 16) - 8; v = t.y - 16; r = np.hypot(u - 1, v); a = np.arctan2(v, u - 1)
    m = sm(-.15, .2, np.cos(a - r * 1.0 + 1)) * sm(6.6, 6, r); m = np.maximum(m, sm(4.9, 5.5, np.abs(v + 0)) * sm(8.2, 7.6, np.abs(v)) * (v > 0))
    m = np.maximum(m, sm(10.2, 10.8, np.abs(v)) * sm(15, 14.4, np.abs(v))); return t.out(carved(t, m, GREY, 1.6, frame=False))
@tex('carved', 'tile_knot', 32, 32, 8)
def _(t):
    x, y = t.x - 16, t.y - 16; m = 0 * x
    for cx, cy in ((-4.6, 0), (4.6, 0), (0, -4.6), (0, 4.6)): m = np.maximum(m, sm(1.5, .9, np.abs(np.hypot(x - cx, y - cy) - 6.2)))
    return t.out(carved(t, m, BLUE, 1.5))
# ---- roofs
@tex('roof', 'shingles_red', 32, 32, 3)
def _(t, pal=('#1c0806', '#54190f', '#8e3522', '#bc5e3c', '#e09c70'), rows=4, per=4, round_=.0):
    c = np.zeros(t.x.shape + (3,)); H = t.h / rows; hh = np.zeros_like(t.x); I = np.zeros(t.x.shape, int); D = np.full(t.x.shape, 9.); X = t.x + .15 * t.nz(5)
    j = np.floor(t.y / H).astype(int); V = t.y / H - j; w = t.w / per; u = X / w + .5 * (j % 2); i = np.floor(u).astype(int) % per; U = (u % 1) * 2 - 1; I = j * 64 + i
    drop = t.per(I, 0, .10) + round_ * (U ** 2) ; under = V > 1 - drop
    I2 = np.where(under, -1, I); dx = (1 - np.abs(U)) * w / 2; dy = (1 - drop - V) * H
    h = 1.8 * V + .35 * t.per(I) * U + .2 * t.own(t.nz(1.6, 8, p=2), I) + .5 * sm(0, .5, dx); 
    v = .5 + (t.lit(h, .6) - .5) * .55 + t.per(I) * .12 + .05 * t.nz(8) - .30 * sm(.42, .0, V) + .13 * sm(1.6, .3, dy); v = v * (.25 + .75 * sm(0, .5, dx)); v = np.where(under, .06, v)
    return t.out(ramp(v, *pal))
@tex('roof', 'scales_blue', 32, 32, 4)
def _(t): return dict((r[1], r) for r in REG)['shingles_red'][6](t, ('#0c0c1c', '#26284a', '#4c5480', '#7c88ac', '#b8c4d8'), 4, 4, .45)
@tex('roof', 'thatch', 32, 32, 5)
def _(t):
    q = T(32, 8, 0); q.r = t.r; cs = []
    for k in range(4):        # one course after another, each over the one below it
        p = q.pen(); p.poly([(0, 0), (32, 0), (32, 8), (0, 8)], hexc('#3c2808'))
        for _ in range(330):
            z = t.r.uniform(.1, 1); c = ramp(np.array([z]), '#5c4010', '#94722c', '#c4a454', '#ecd890')[0]; y = t.r.uniform(0, 2.5)
            p.blade(t.r.uniform(0, 32), y, 8 + t.r.uniform(-1.2, 1.4) - y, np.pi + t.r.normal(0, .1), 1.1, c * .5, c, 0)
        cs.append(p.arr()[0])
    c = np.concatenate(cs); return t.out(c * (.98 + .07 * t.nz(8))[..., None], sharp=.3)
# ---- water and fire
@tex('liquid', 'water_clear', 64, 64, 3)
def _(t, pal=('#0c3c48', '#1c5c68', '#3c8890', '#80c0c0', '#e8fcf4'), n=18):
    a = t.stones(n, 1.5, wob=2.6, wsize=13)[0]; b = t.stones(int(n * 1.8), 1.4, wob=1.8, wsize=9)[0]
    v = .27 + .07 * t.nz(18, p=3.5) + .60 * np.exp(-a * 1.25) * (.3 + .7 * t.un(14, p=3.5)) + .26 * np.exp(-b * 1.3) * t.un(12, p=3.5); return t.out(ramp(v, *pal), sharp=.2)
@tex('liquid', 'swamp', 32, 32, 3)
def _(t):
    v = .4 + .13 * t.warp(t.nz(16, 8, p=3.6), 2.5, 9) + .03 * t.nz(4); c = ramp(v, '#0c1408', '#24341a', '#46562a', '#7a8a40', '#b4b860')
    return t.out(c)
@tex('liquid', 'lava_crust', 32, 32, 5)
def _(t):
    D, I, U, V = t.stones(8, 1.1, wob=1.6, wsize=8); n = t.nz(5, p=3); h = 2 * sm(.4, 2.4, D) + .4 * n + .5 * t.per(I) * U
    rock = ramp(.42 + (t.lit(h, .8) - .5) * .7, '#0c0606', '#2c1614', '#58342c', '#8c6050'); g = 1 - sm(-.2, 1.35, D + .2 * n)
    return t.out(mix(rock, ramp(g * .92, '#4c0800', '#b41c00', '#f46408', '#fcd44c', '#fffcc8'), sm(.05, .6, g)))
@tex('liquid', 'lava_flow', 32, 32, 7)
def _(t):
    v = t.warp(t.ridge(10, 15, p=3.4), 2.2, 8); v = .12 + .75 * sm(.25, 1, v) + .05 * t.nz(4); return t.out(ramp(v, '#5c0c00', '#b42400', '#ec5c08', '#fcac24', '#fff08c'))
# ---- what grows on edges: see-through where there's nothing
def finish_pen(t, p, **k): c, a, _ = p.arr(); return t.out(c, a, **k)
LEAF = ('#1c3408', '#345c10', '#5c8420', '#90b03c')
@tex('edges', 'grass_fringe', 64, 16, 3, edge=True)
def _(t):
    p = Pen(t, wrapy=False)
    for x in np.arange(0, 64, .16):
        d = t.r.uniform(0, 1); l = 4.5 + 3.5 * np.sin(x * 2 * np.pi / 64 * 3 + 1) + t.r.uniform(0, 5.5); c = ramp(np.array([.25 + .7 * d]), *LEAF)[0]
        p.blade(x, -1, l + 2, np.pi + t.r.normal(0, .16), 1.0, c * 1.15, c * .55, t.r.normal(0, .3))
    for x in np.arange(0, 64, .3):
        c = ramp(np.array([t.r.uniform(.5, 1)]), *LEAF)[0]; p.blade(x, -1, t.r.uniform(2.5, 5), np.pi + t.r.normal(0, .3), 1.0, c * 1.2, c, 0)
    return finish_pen(t, p)
@tex('edges', 'grass_tuft', 32, 32, 4, edge=True)
def _(t):
    p = Pen(t, wrapy=False)
    for i in range(80):
        u = t.r.normal(0, 1); d = i / 80; c = ramp(np.array([.15 + .75 * d + t.r.normal(0, .08)]), *LEAF)[0]
        p.blade(16 + np.clip(u, -2, 2) * 3.6, 33, t.r.uniform(14, 29) * (1 - .1 * abs(u)) * (1.1 - .35 * d), np.clip(u, -2, 2) * .16, 1.9, c * .4, c * 1.2, np.clip(u, -2, 2) * .32 + t.r.normal(0, .12), 6)
    return finish_pen(t, p)
def ivy(t, p, stems, l=3.4, pal=LEAF, step=1.0, spread=2.2, bare=.0):
    for x, y, L, dx in stems:
        pts = []; a = 0.; px, py = x, y
        while py < y + L: pts.append((px, py)); a += t.r.normal(0, .25); a *= .85; px += np.sin(a) * .8 + dx; py += .8
        for q, r in zip(pts, pts[1:]): p.poly([(q[0] - .35, q[1]), (q[0] + .35, q[1]), (r[0] + .35, r[1] + .1), (r[0] - .35, r[1] + .1)], hexc('#3c2810'))
        for k, (qx, qy) in enumerate(pts):
            if t.r.uniform() < bare: continue
            f = 1 - .45 * k / len(pts)
            for _ in range(int(2 * step) if len(stems) > 2 else 2):
                c = ramp(np.array([np.clip(t.r.normal(.5, .22), 0, .95)]), *pal)[0]
                p.leaf(qx + t.r.normal(0, spread * f), qy, l * t.r.uniform(.7, 1.15) * f, np.pi + t.r.normal(0, .8), l * .85 * f, c, lobes=0)
@tex('edges', 'ivy_drape', 64, 32, 6, edge=True)
def _(t):
    p = Pen(t, wrapy=False); ivy(t, p, [(x + t.r.uniform(-2, 2), -3, t.r.uniform(6, 14) + 16 * (i % 4 == 1), 0) for i, x in enumerate(np.arange(0, 64, 4.6))], l=6.2, step=.5, spread=2.6); return finish_pen(t, p)
@tex('edges', 'vine_hanging', 32, 64, 9, edge=True)
def _(t):
    p = Pen(t, wrapy=False); ivy(t, p, [(9, -2, 60, 0), (22, -2, 48, 0)], l=6., step=.5, spread=2.2, bare=.66, pal=('#1c3008', '#3c5414', '#6c7c24', '#a4a03c')); return finish_pen(t, p)
@tex('edges', 'roots_hanging', 64, 32, 3, edge=True)
def _(t):
    p = Pen(t, wrapy=False)
    for i in range(60):
        z = i / 60; c = ramp(np.array([.15 + .75 * z]), '#140c06', '#3c2814', '#745432', '#a88458')[0]
        p.blade(t.r.uniform(0, 64), -1, 6 + 25 * t.r.uniform() ** 1.6, np.pi + t.r.normal(0, .15), t.r.uniform(1.2, 3), c, c * .7, t.r.normal(0, .6), 7)
    return finish_pen(t, p)
@tex('ground', 'leaf_hedge', 32, 32, 3)
def _(t):
    p = t.pen(); 
    for i in range(170):
        x, y = t.r.uniform(0, 32, 2); c = ramp(np.array([np.clip(.1 + .6 * i / 170 + t.r.normal(0, .15), 0, 1)]), '#142008', '#2c4810', '#547420', '#8ca43c')[0]
        p.leaf(x, y, t.r.uniform(5, 7), t.r.normal(np.pi, .8), 4.6, c)
    return t.out(p.arr()[0])
@tex('ground', 'leaf_litter', 32, 32, 5)
def _(t):
    p = t.pen(); p.poly([(0, 0), (32, 0), (32, 32), (0, 32)], hexc('#2c1c0c'))
    for i in range(150):
        x, y = t.r.uniform(0, 32, 2); z = i / 150; c = ramp(np.array([t.r.uniform()]), '#5c3010', '#8c5420', '#a87830', '#6c6828', '#94441c')[0] * (.45 + .65 * z)
        p.leaf(x, y, t.r.uniform(4.5, 7), t.r.uniform(0, 6.28), 3.4, c, .1)
    return t.out(p.arr()[0])
