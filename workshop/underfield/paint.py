"""What grows, runs, wears and crumbles where. Every rule here asks the ground itself: how much sun and sky a spot gets, how near the water
is, what drips on it from above, how steep it lies, and where people go."""
from shape import *
import land
from land import *
DENS, FAR_DENS = (.12, .07) if os.environ.get('DRAFT') else (.25, .13) if os.environ.get('QUICK') else (.46, .24)        # texels a unit, in the hollows and up on the plain
STRATA = np.cumsum(np.random.default_rng(12).choice([15, 22, 34, 52, 76], 90, p=[.25, .28, .22, .15, .10])) - 760.
BED = np.random.default_rng(13).uniform(0, 1, (92, 4))
def rock(P, sun, warm):
    """layers of rock with their own hardness and tone, cracked across; the same all round the pit, since it's the same rock. warm: 0 slate, 1 sandstone"""
    y = P[..., 1] + 26 * noise(P, 700, 2, 60) + 9 * noise(P, 130, 2, 61) + .035 * P[..., 0]; i = np.searchsorted(STRATA, y); b = BED[np.clip(i, 0, 91)]; lo = np.where(i > 0, STRATA[np.clip(i - 1, 0, 89)], -900); hi = STRATA[np.clip(i, 0, 89)]; e = np.minimum(y - lo, hi - y) / 5.
    Q = P + np.stack([noise(P, 60, 2, s) for s in (62, 63, 64)], -1) * 9 + (b[..., :1] * 700) * np.array([1., 0, 1.]); D, I, O = cells(Q, (92, 64, 92), 65); D2, I2, O2 = cells(Q, (34, 21, 34), 66); g = noise(P, 13, 3, 67); n = noise(P, 180, 3, 68)
    h = 4. * (b[..., 0] - .5) + 1.6 * np.clip(e, 0, 1) + 1.5 * sm(0, .10, D) + .5 * sm(0, .12, D2) + 1.5 * ((I - .5) * O[..., 1] * 2 + (I * 7 % 1 - .5) * O[..., 0] * 2) + .7 * (I2 - .5) + .5 * g; big = noise(P, (340, 210, 340), 3, 69); h = h + 2.5 * big; v = .50 + .15 * (b[..., 1] - .5) + .09 * (I - .5) + .05 * (I2 - .5) + .04 * g + .05 * n + .05 * big; v = v * (.70 + .30 * sm(0, .05, D)) * (.89 + .11 * sm(0, .07, D2)) * (.80 + .20 * sm(0, .7, e))
    c = mix(ramp(v, '#0d1213', '#29322f', '#515b51', '#7f8873', '#aeb397'), ramp(v, '#1d120a', '#4d3720', '#87683f', '#b8965f', '#dfc48e'), np.clip(warm + .30 * (b[..., 2] - .5) + .16 * n, 0, 1)); return c * (1 + (b[..., 3:4] - .5) * np.array([.10, .0, -.12])), h
def under(c, h, depth, sun, grit):
    """what lies under water takes its colour from how much of it there is, and light plays on it where the sun reaches"""
    d = np.clip(depth, 0, None); k = .62 * (1 - np.exp(-d / 62.)) + .30 * (1 - np.exp(-d / 420.)); r = 1 - np.abs(noise(grit, 40, 2, 70)).clip(0, 1); q = sm(.82, 1., r) * np.exp(-d / 55) * sm(1, 9, d); c = c * (1 - .28 * sm(0, 5, d))[..., None]; c = c + (q * sun * .20)[..., None] * np.array([.8, 1., .8]); return mix(c, np.array([.05, .19, .20]) * np.ones_like(c), k * .90), h * (.35 + .65 * np.exp(-d / 40))
def swatch(s, n, dens): return lay(n, s.x * dens, s.z * dens, s.slow)
# what shines by itself down in the dark: (where, colour, how far)
TEAL, GOLD, BLUE, PEARL = (.16, .62, .50), (.75, .48, .16), (.18, .42, .80), (.62, .46, .58)
def _glows():
    o = [((x, y + 50, z), TEAL, 260) for x, y, z in ((1770, 655, -560), (1610, 670, -960), (1310, 610, -1190), (1640, 640, -1390), (1180, 712, -1500), (780, 725, -1660), (1040, 0, 960), (1120, -20, 1200))] + [((1035, 60, 1540), GOLD, 330), ((910, 5, 1500), TEAL, 200), ((-1735, 50, 1010), GOLD, 230), ((-2300, 1480, 1110), TEAL, 200)]
    o += [((40, 62, -3010), TEAL, 260), ((SHELL[0] - 70, 70, SHELL[1] + 70), PEARL, 330), ((SHELL[0] + 60, 60, SHELL[1] - 80), PEARL, 260)]; x, z = SCALE[1][:2]; o += [((x, WATER - 190, z + 90), GOLD, 420)]; x, z = BOOTS[1][:2]; return o + [((x + 150, WATER - 540, z), BLUE, 620)]
GLOWS = _glows()
def glow_at(P, N):
    o = np.zeros(P.shape)
    for c, col, r in GLOWS:
        d = np.array(c) - P; l = np.linalg.norm(d, axis=-1); k = np.clip(1 - l / r, 0, 1) ** 2 * (.45 + .55 * np.clip((d * N).sum(-1) / np.maximum(l, 1), 0, 1)); o += k[..., None] * np.array(col) * 1.25
    return o
IVY = []          # props says where ivy is: (hollow, from, to, how low, how high)
def hollow(s):
    """the rock and the ground of the hollows. s: a piece of it (charts.Piece)"""
    P, x, y, z = s.P, s.x, s.y, s.z; ho = (z > 1650) & (y < 900); yl = np.where(ho, y - hill_y(x, z), y) if ho.any() else y; gloom = sm(1180, 560, manor_r(x, z) + 90 * s.nz(260, 2, 87)) * ho          # yl: how high over the valley's own ground
    s.slow = s.nz(420, 2, 80); up_ = s.N[..., 1]; n1, n2, n3 = s.nz(210, 3, 81), s.nz(52, 3, 82), s.nz(17, 2, 83); k = s.dens; blur = lambda a, r: gaussian_filter(a, r * k / .5)
    U = P @ s.R if s.kind == 'side' else x + z
    flat = lambda n: lay(n, x * k, z * k, s.slow); tall = lambda n: lay(n, U * k, -y * k, s.slow)
    lip = np.minimum(s.far([0, 1., 0], -20, limit=900.) - 6, 900); foot = s.far([0, -1., 0], 9, limit=900.); open_ = blur(s.sky, 5); cave = 1 - sm(.015, .13, open_); day = 1 - .66 * cave; dark = blur(1 - np.clip(s.sun * 1.1, 0, 1), 9)
    fd, fp = polar('falls', x, z); fall = np.hypot(x, np.maximum(-2700 - z, 0) * .4 + np.maximum(z + 2760, 0)); fall = np.where(z < -1700, fall, 9999.); wet = np.clip(np.exp(-np.maximum(fall - 95, 0) / 120) + .22 * n2 * np.exp(-fall / 300), 0, 1)
    qu = sm(1430, 1760, x + 60 * n1) * (1 - sm(-650, -1000, z)); fa = sm(-1330, -1700, z + 60 * n1); de = sm(-1330, -1650, x + 60 * n1); wd = water_d(x, z); inw = (wd < 0) & (y < WATER) | (y < -60) & (x < -1800); near_w = np.where(y < 160, np.maximum(wd, 0), 999.)
    # ------------ the ground
    way = along(x, z, WAYS); tr = np.hypot(x - TREE[0], z - TREE[1]); sq = np.hypot(x - SQUARE[0], z - SQUARE[1]); near = np.min([np.hypot(x - a, z - b) - c for a, b, c in [*HOUSES.values(), MILL, (*FARM, 200.), (*TOWER, 150.)]], 0); low = sm(120, 60, yl) * (1 - cave)          # what's only down there
    near, tr, sq, way = [np.where(yl < 130, q, 999.) for q in (near, tr, sq, way)]; edge = np.clip(inside(x, z), 0, None) * (yl < 150) + 999 * (yl >= 150)
    damp = np.clip(np.exp(-near_w / 120) * .8 + .38 * dark + .3 * np.exp(-edge / 120) + .12 * n1 + .55 * fa + .15 * de - .75 * qu + .7 * wet - .15 * sm(700, 1500, y), -.2, 1.5); walked = sm(24, -10, way + 11 * n2 + 5 * n3)
    g = flat('grass'); g = over(g, flat('meadow'), sm(.25, .75, .5 + .5 * n1 - .8 * damp - .5 * dark + .2 * s.nz(340, 2, 84) - fa - qu) * sm(40, 110, way)); g = over(g, flat('dry'), sm(.35, .9, .62 * qu + sm(500, 1400, y) + .3 * n1 - .8 * damp)); g = over(g, flat('lush'), sm(.42, .85, damp + .12 * n2)); g = over(g, flat('moss'), sm(.62, .95, .55 * dark + .42 * damp + .14 * n2 + .25 * np.exp(-edge / 90) - .05 - .4 * qu))
    g = over(g, flat('litter'), sm(.45, .85, .95 * sm(640, 220, tr) + .20 * n1 + .16 * n2 - .35 * walked) * .96); g = over(g, flat('soil'), sm(.5, .9, sm(150, 85, tr) + .2 * n2 + .7 * sm(22, 2, near + 6 * n3) * (1 - .3 * damp) + .45 * fa * sm(-.2, .9, n1)))
    if ho.any(): g = over(g, flat('dry'), gloom * sm(-.5, .5, n1 + .5 * n2 + .3) * .95); g = over(g, flat('moss'), gloom * sm(.2, .8, s.nz(150, 2, 89) + .3 * n2) * .8); g = over(g, flat('soil'), gloom * sm(.35, .8, s.nz(90, 3, 90) + .3 * n3) * .9); g = over(g, rock(P, s.sun, .1 + 0 * x), sm(.78, .66, up_ + .05 * n2) * sm(0, .3, gloom) * (yl < 60))
    d = flat('dirt'); worn = sm(4, -26, way + 5 * n3); d = (d[0] * (.90 + .14 * worn)[..., None], d[1] - .7 * worn); d = over(d, flat('soil'), sm(.55, 1.05, damp + .1 * n2) * .75); g = over(g, d, sm(.35, .8, qu * low * (.62 + .35 * n1 + .2 * n2))); ro, rh = rock(P, s.sun, np.clip(sm(300, 1500, y + 90 * n1) * (1 - .45 * fa) + .75 * qu - .35 * fa - .1 * de, 0, 1))
    g = over(g, flat('gravel'), sm(.55, .95, qu * low * (.5 + .5 * s.nz(150, 2, 85)) + .25 * n2 * qu)); g = over(g, d, walked); g = over(g, d, sm(.45, .8, sm(1.0, .45, near / 70 + .22 * n2) * sm(130, 30, way) * .95)); cb = flat('cobble'); old = qu * low * sm(90, 20, way + 24 * n1) * sm(-.7, .3, s.nz(95, 2, 88))
    g = over(g, cb, sm(.35, .75, np.maximum(sm(175, 105, sq + 22 * n2), old) - .15 * np.clip(n3, 0, 2)))
    # what's fallen off the walls
    D, I, _ = cells(P * [1, 0, 1], 62, 86); D2, I2, _ = cells(P * [1, 0, 1], 27, 87); m = np.maximum((I > .62) * sm(.05, .12, D), (I2 > .72) * sm(.05, .12, D2)) * sm(210, 40, edge + 60 * n1 - 60 * qu) * sm(30, 60, way); g = over(g, (ro * 1.1, 1.6 + 2.2 * np.clip(D * 3, 0, 1) + rh * .2), m)
    # a ledge up the wall: trodden in its middle, its edge bare
    hi = sm(150, 230, yl) * (1 - cave) * sm(UP - 6, UP - 40, y); trod = np.full(P.shape[:2], 999.)
    for L in (*WAY.values(), *TWIST.values()):
        if (np.abs(L[:, 0] - x.mean()) < 1200).any() and L[:, 2].max() > y.min() - 60 and L[:, 2].min() < y.max() + 60: q, h_, w_h, _ = carve.way(P, L, 1.); trod = np.minimum(trod, q + 4 * np.maximum(np.abs(y - h_) - 14, 0)); hi = np.maximum(hi, sm(26, 4, q - w_h) * sm(40, 10, np.abs(y - h_)) * (1 - cave)); g = over(g, (ro, rh * .4 + 1.2), sm(16, 3, w_h - q + 6 * n2) * sm(70, 25, q - w_h) * sm(60, 20, np.abs(y - h_)) * .8)
    g = over(g, d, sm(34, 10, trod + 9 * n2 + 6 * n3) * hi); D, I_, _ = cells(P * [1, 0, 1], 30, 105); g = over(g, (ro * 1.05, 2. + rh * .2), sm(.05, .12, D) * (I_ > .72) * hi * sm(-.4, .6, n1)); g = over(g, cb, sm(.2, .8, sm(1300, 1480, y) * sm(40, 16, trod + 12 * n2) * (.75 + .4 * n1)) * hi)
    # by the water
    gen = beach(x, z) * (y < 200); g = over(g, flat('soil'), sm(26, 6, near_w + 9 * n2 - 5 * n3) * (1 - gen)); g = over(g, flat('sand'), sm(.2, .8, sm(150, 60, near_w + 26 * n2 + 8 * n3) * np.maximum(gen, .0) * 1.1)); g = over(g, flat('gravel'), sm(10, -8, np.where(y < 40, wd, 99) + 10 * n2) * (1 - gen * .9))
    # in the caves: bare rock, grit between, soil and pale moss where something shines
    gl = glow_at(P, s.N); shine = gl.sum(-1); cf = over(over((ro * .95, rh * .5), flat('soil'), sm(-.3, .8, n1 + .4 * n2)), flat('gravel'), sm(.4, 1.1, s.nz(130, 3, 89))); cf = over(cf, flat('moss'), sm(.25, .8, shine + .3 * n2)); g = over(g, cf, sm(.35, .75, cave))
    # ------------ the walls
    st = noise(np.stack([x, y * .035, z], -1), 15, 3, 94); st2 = noise(np.stack([x, y * .05, z], -1), 46, 2, 95); wdamp = np.clip(.50 * dark + .34 * sm(620, 0, y) + .45 * np.exp(-lip / 80) + .3 * np.exp(-foot / 40) + .6 * wet + .16 * n1 + .22 * fa - .60 * qu - .25 * cave - .2 * sm(800, 1500, y), 0, 1.6)
    c, h = ro, rh; run = np.clip(sm(.1, 1.3, st + .6 * st2) * np.exp(-lip / 260), 0, 1) * (1 - cave); c = c * (1 - .30 * run * (.5 + wdamp).clip(0, 1.2))[..., None]; li = sm(.75, 1.3, s.nz(26, 3, 96) + .5 * n1 - 1.3 * dark - .4 * wdamp + .35) * (1 - cave); c = mix(c, c * .5 + np.array([.34, .30, .13]), li * .55); w = (c, h)
    lean = np.clip(up_ * 1.6, -.6, .5); m = sm(.72, 1.08, .74 * wdamp + .20 * n2 + .10 * n3 + lean + .035 * h - .10 * run + .5 * np.minimum(shine, .5)); w = over(w, tall('moss'), m * .97); so = tall('soil'); root = sm(.55, 1.2, noise(np.stack([x + 14 * n2, y * .14, z], -1), 13, 2, 97)); so = (mix(so[0], hexc('#8c6e48') * (.8 + .2 * n3)[..., None], root * .8), so[1] + 1.6 * root)
    top = np.where(y > UP - 220, lip, 999.); w = over(w, so, sm(54 + 26 * n1 + 14 * st, 14, top)); fr = 13 + 11 * st + 7 * n2; w = over(w, tall('dry'), sm(fr + 5, fr - 5, top)); w = over(w, tall('lush'), sm(fr * .8 + 4, fr * .8 - 4, lip) * (1 - .8 * wet) * (1 - cave) * (1 - .8 * qu) * (y < UP - 230)); w = over(w, tall('dry'), sm(fr * .8 + 4, fr * .8 - 4, lip) * qu * (1 - cave)); w = over(w, tall('dirt'), sm(.5, 1., sm(26, 0, foot + 9 * n2)) * .6 * (1 - .6 * wet) * (y > 0))
    for n_, a, b, lo, hi_ in IVY:
        r, p = polar(n_, x, z); q = np.minimum.reduce([((p - a + 180) % 360 - 180) * r / 57.3, ((b - p + 180) % 360 - 180) * r / 57.3, y - lo + 50, hi_ + 40 - y]); w = over(w, tall('ivy'), sm(-12, 26, q + 16 * n2 + 9 * n3) * (r < lobe_r(n_, p) + BATTER * y + 160))
    c, h = w; al = wet * sm(.0, 1., n2 + .4 * st); w = mix(c, c * .5 + np.array([.04, .10, .03]), al * .6), h
    c, h = over(w, g, sm(.60, .80, up_ + .05 * n2 + .03 * n3)); shine_wet = np.clip(wet * 1.1 + .35 * run * dark + sm(26, 3, near_w + 6 * n2) * (y < 30) + .5 * sm(.95, 1.25, damp + .12 * n2) * (up_ > .7) * (1 - hi), 0, .9)
    if inw.any():      # under water: silt, weed on what light reaches, then only the colour of the deep
        silt = over(flat('soil'), flat('gravel'), sm(.1, .9, n1)); a = over((c, h), (silt[0] * .8 + np.array([0, .03, .01]), silt[1]), sm(.55, .8, up_) * .85); a = over(a, (tall if s.kind == 'side' else flat)('moss'), sm(.5, 1., n1 + .6 * n2 + .5 * sm(-330, -30, y)) * .7); uc, uh = under(a[0], a[1], WATER - y, s.sun, P); q = sm(0, 6, WATER - y) * inw; c, h = mix(c, uc, q), h * (1 - q) + uh * q; day = day * (1 - q) + q * np.maximum(day, .85); shine_wet = shine_wet * (1 - q)
    if ho.any(): l = c.mean(-1, keepdims=True); c = mix(c, l * np.array([.80, .84, .82]), gloom * .55)          # nothing up there is quite the colour it should be
    k_ = .26 * (1 - cave) * (1 - inw); s.sky = s.sky + k_ * np.clip(.9 - s.sky, 0, 1); s.near = s.near + k_ * np.clip(1 - s.near, 0, 1); s.sun = s.sun + k_ * 1.1 * (1 - s.sun) * (1 - sm(.6, .8, up_))        # no black corners out of doors: shade there is still daylight
    return s.show(c, h, shine_wet, gl, day)
def plain_top(light, y):
    n = int(2 * (OUT + 60) * FAR_DENS); a = (np.arange(n) + .5) / FAR_DENS - OUT - 60; x, z = [q.astype(np.float32) for q in np.meshgrid(a, a)]; s = Sheet(np.stack([x, y(x, z), z], -1), light, step=6); s.slow = s.nz(700, 2, 80); L = lambda k: swatch(s, k, FAR_DENS); n1, n2, n3 = s.nz(640, 3, 111), s.nz(150, 3, 112), s.nz(34, 2, 113); r = np.hypot(x, z)
    b = gaussian_filter(s.y, 40) - s.y; q = stream_d(x, z); way = along(x, z, ROADS); de = sandy(x, z); damp = np.clip(.9 * np.exp(-np.maximum(q, 0) / 260) + np.clip(b / 26, -.5, .6) + .2 * n1, -.3, 1.3); steep = 1 - s.N[..., 1]; rim = rim_d(x, z)
    g = L('grass'); g = over(g, L('dry'), sm(90, 20, rim + 30 * n2) * .7); g = over(g, L('meadow'), sm(.4, .8, .45 + .4 * n2 - .4 * n1 + .25 * sm(-500, 2200, x) - .7 * de)); g = over(g, L('dry'), sm(.38, .8, .42 + .34 * n1 + .16 * n2 - .85 * damp + 1.1 * de)); g = over(g, L('lush'), sm(.45, .85, damp + .12 * n2 - .5 * de)); d = L('dirt'); g = over(g, d, sm(.55, .95, .5 * de + .22 * n2 + 2.2 * steep - .35 * damp)); g = over(g, L('red_sand'), sm(.42, .62, de + .14 * n2 + .06 * n3 - .5 * np.exp(-np.maximum(q, 0) / 200)))
    ro, rh = rock(s.P, s.sun, .85 + 0 * x); g = over(g, (ro, rh), sm(.24, .36, steep + .03 * n2)); D, I, _ = cells(s.P * [1, 0, 1], 120, 114); g = over(g, (ro * 1.08, 1.5 + 5 * np.clip(D, 0, .4)), sm(.04, .10, D) * (I > .955) * (way > 60)); g = over(g, d, sm(16, -14, way + 12 * n2 + 6 * n3)); rut = np.exp(-((np.abs(way + 26) - 0) / 9) ** 2) * sm(5, -5, way)
    g = over(g, d, sm(.3, .8, sm(330, 120, np.hypot(x - RING[0], z - RING[1]) + 50 * n2)) * .8); g = over(g, L('soil'), sm(44, 8, q + 18 * n2)); g = over(g, L('gravel'), sm(16, -8, q + 16 * n2) * sm(-120, -40, q + 20 * n2)); c, h = g; c = c * (1 - .16 * rut)[..., None]
    c = c * (1 + .07 * s.nz((2600, 1, 900), 2, 115) + .05 * n1)[..., None]; c, h = under(c, h, RIVER - s.y, s.sun, s.P); return s.show(c, h, .8 * sm(30, 4, q + 8 * n2) * (q > -6))
