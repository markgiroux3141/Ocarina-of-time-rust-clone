"""What Spall's rock looks like: sandstone cut by hand, course under course, going over into violet slate towards the mine; soot over the forge, moss where
the daylight falls. The light is reckoned as workshop/buildings reckons it indoors, so that rock and furniture stand in the same room."""
import os
import numpy as np
from scipy.ndimage import gaussian_filter
from shape import *
import land
from land import noise, cells, lay, over, sm, mix, ramp, hexc, up, finish, Light, Level
from charts import Charts
DRAFT = bool(os.environ.get('DRAFT')); DENS = .20 if DRAFT else .52
AMB = np.array([.150, .140, .135]); SUNLIGHT = np.array([1.35, 1.25, .98])
SAND_ = ('#2c1c12', '#5e4229', '#94714a', '#bd986a', '#dfc298'); PALE_ = ('#3c3226', '#75674f', '#a89879', '#cfc09f', '#eee3c8'); SLATE_ = ('#0f0d15', '#262233', '#474058', '#6e6684', '#a097b2'); HUSK = ('#121110', '#2c2925', '#4d4841', '#736c61', '#9d9586')
AME = ('#1c0a38', '#4a2288', '#7e48c4', '#b48ae8', '#ecdcff')
hsh = lambda i, s=0.: np.modf(np.sin(np.asarray(i, float) * 127.1 + s * 311.7) * 43758.5453)[0] % 1
def ways(P): return land.along(P[..., 0], P[..., 2], WAYS)
WAYS = [land.curve(l) for l in ([(-1100, 0, 34), (-560, 0, 40)], [(-330, 0, 44), (-200, 20, 40), (-90, 96, 34), (120, 84, 32), (300, 24, 34), (640, 0, 38), (900, 0, 36), (1010, 10, 50)], [(-200, 20, 34), (-120, -90, 30), (-40, -200, 36), (-26, -330, 40)], [(-120, 100, 30), (40, 220, 40), (70, 420, 60)], [(-190, 40, 28), (-236, 160, 30), (-240, 256, 34)], [(320, 20, 28), (440, -110, 30), (468, -250, 38)], [(330, 30, 28), (420, 120, 30), (440, 220, 38)])]
def tools(s, y, u, step, course, deep, seed=0, lean=.75, worn=None):
    """a wall as the pick leaves it: courses, and in each the strokes side by side, the next leaning the other way"""
    n = noise(s.P, 55, 2, 500 + seed); q = y + 2.6 * n; i = np.floor(q / course); f = q / course - i; a = np.where(i % 2 > 0, 1, -1) * (lean + .5 * (hsh(i, 3. + seed) - .5)); g = (u + a * (f - .5) * course) / step + hsh(i, 1.) * 9 + .35 * noise(s.P, 16, 2, 501 + seed); k = g - np.floor(g); z = hsh(np.floor(g) + 57 * i, 2.); w = sm(.75, -.35, noise(s.P, 100, 3, 502 + seed) if worn is None else worn)
    h = (deep * (k ** .7) * (.55 + .6 * z) - deep * .5) * w; edge = np.minimum(f, 1 - f) * course; h = h - 1.5 * deep * sm(2.6, .4, edge); return h, (.085 * (z - .5) + .11 * (k - .5)) * w - .13 * sm(3.4, .4, edge), i, f
def wedges(u, y, line, gap=21., w=3.2, h=7.):
    """the row of slots along which a block was to be split off"""
    x = np.abs((u / gap) % 1 - .5) * gap; return np.minimum(w - x, h - np.abs(y - line))
def stone(s, what, H):
    """the colour, the height, how wet it is, and what glows. what: the cave, or which house; H: the points as that house knows them"""
    P = s.P; x, y, z = s.x, s.y, s.z; n1, n2, n3, n4 = s.nz(230, 3, 81), s.nz(60, 3, 82), s.nz(17, 3, 83), s.nz(5, 2, 84); k = s.dens; slow = s.nz(400, 2, 80); up_ = s.F[..., 1]; side = 1 - sm(.55, .75, np.abs(up_)); U = P @ s.R if s.kind == 'side' else x
    east = sm(400, 800, x + 70 * n1 - .15 * y + np.where(what in ('geode', 'half'), 0, 0)) if what == 'cave' else 0 * x + dict(lintel=.35, geode=1, half=1).get(what, 0.)
    bed = noise(np.stack([x / 420, (y + 9 * n1 + .05 * x) / 13, z / 420], -1), 1., 3, 85); bed2 = noise(np.stack([x / 300, (y + 9 * n1 + .05 * x) / 44, z / 300], -1), 1., 2, 86)
    rough = 1. if what in ('cave', 'lintel') else .0; pal = PALE_ if what == 'king' else SAND_; v = .50 + .055 * bed + .050 * bed2 + .040 * n2 + .035 * n3 + .022 * n4; h = .55 * n3 + .5 * bed + .35 * n4
    if what == 'cave': th, tv, ci, cf = tools(s, y, U, 8.2, 61., 2.3)
    elif what == 'king': th, tv, ci, cf = tools(s, H[..., 1], U + .3 * H[..., 1], 4.6, 34., 1.0, 7, .5); r = sm(5.2 * K, 6.0 * K, H[..., 0] + 6 * n3); a, b, *_ = tools(s, y, U, 9., 66., 2.8); th, tv = th * (1 - r) + a * r, tv * (1 - r) + b * r
    elif what == 'drums': th, tv, ci, cf = tools(s, H[..., 1], U, 5.4, 101., .8, 3, .15)
    else: th = tv = 0 * x
    fl = up_ > .72; ce = up_ < -.72; roof, rv, *_ = tools(s, z + 1.7, x, 9.5, 92., 2.6, 5, .9); h = h + np.where(ce, roof, np.where(fl, 0, th)); v = v + np.where(ce, rv, np.where(fl, 0, tv)); mined = sm(640, 700, x) if what == 'cave' else 0.
    if what in ('lintel',) or np.any(mined):        # nobody dressed this: broken faces, with cracks between
        D, I, O = cells(P + n2[..., None] * 9, (74, 52, 74), 87); D2, I2, _ = cells(P + n3[..., None] * 3, (24, 17, 24), 88); br = .20 * (I - .5) + .10 * (I2 - .5) - .24 * sm(.05, 0, D) - .08 * sm(.09, 0, D2); bh = 3.4 * (I - .5) + 1.6 * (I2 - .5) - 2.2 * sm(.05, 0, D) + 1.0 * n3; m = mined if what == 'cave' else 1.; v = v + br * m * (1 - .7 * fl) - (tv * m if what == 'cave' else 0); h = h * (1 - .7 * m) + bh * m * (1 - .7 * fl)
    c = mix(ramp(v, *pal), ramp(v - .05 + .03 * n1, *SLATE_), east); c = c * (1 + np.stack([.05 * bed2 + .03 * n1, 0 * x, -.06 * bed2 - .04 * n1], -1)); iron = sm(.95, 1.6, bed2 + .4 * n2) * (1 - east) * side; c = mix(c, c * np.array([1.12, .80, .58]), .7 * iron)
    glow = np.zeros(c.shape)
    if what == 'cave':        # slots, where a block was never split off after all
        w = np.maximum(wedges(U, y, 206. + 0 * x), wedges(U + 7, y, 104. + 0 * x)) * (s.nz(330, 2, 98) > .62) * side; w = np.where(w > 0, sm(0, 1.4, w), 0) * (1 - mined); c = c * (1 - .72 * w)[..., None]; h = h - 5 * w
    if what in ('geode', 'half'):       # rind outside, banded under it, and violet where it's hollow
        q = H - (np.array([0, 84., -14]) if what == 'geode' else np.array([0, 30., 0])); inn = -egg(q, (0, 4, 6), (126, 122, 122)) if what == 'geode' else -egg(H, (0, 46, 0), (54, 50, 51)); t = inn + 3.2 * n3 + 4 * n2; T = np.clip(t / (36. if what == 'geode' else 19.), -1, 2)
        rind = ramp(.44 + .10 * n2 + .08 * n3 + .05 * n4, *HUSK) * np.array([1.06, .98, .92]); b = .5 + .5 * np.cos(T * 26 + 1.5 * n2); bands = mix(ramp(.50 + .30 * b, *AME), ramp(.55 + .30 * b, '#241f2c', '#5a5468', '#9a94a8', '#d0cad8', '#fbf6ff'), sm(.12, .45, T)); bands = mix(bands, ramp(.45 + .3 * b, '#2a1a10', '#66442a', '#a4774c', '#cfa878', '#eed8b0'), sm(.62, .82, T)); D, I, O = cells(P, (17, 17, 17), 89); wall = ramp(.34 + .34 * (I - .5) + .22 * O[..., 1] + .10 * n3, *AME); cut_ = sm(.03, .10, T); c = mix(wall, bands, cut_); c = mix(c, rind, sm(.93, 1.02, T)); h = np.where(T > .97, 1.4 * n3 + 2.2 * n2, np.where(T > .06, .5 * b, 3.5 * D + 2 * O[..., 0])); inside_ = sm(.10, .02, T); glow = glow + (inside_ * (.25 + .5 * I))[..., None] * np.array([.10, .035, .19])
        east = 0 * x + 1
    # ---- where it's walked on: slabs with the channels between them, chips, and dust trodden smooth
    f = sm(.62, .80, up_ + .03 * n3)
    if what != 'king' or True:
        gx, gz = (x + 5 * n1) / 118, (z + 5 * n1) / 86; j = np.floor(gz); a = gx + hsh(j, 4.) ; i = np.floor(a); e = np.minimum(np.minimum(a - i, i + 1 - a) * 118, np.minimum(gz - j, j + 1 - gz) * 86) + 1.2 * n3; I = hsh(i + 31 * j, 5.); fh, fv, *_ = tools(s, z, x + .4 * z, 10., 86., 1.0, 9, .5); gv = .53 + .10 * (I - .5) + .04 * n2 + .04 * n3 + .4 * fv; gc = mix(ramp(gv, *pal), ramp(gv - .06, *SLATE_), east); gh = .8 * fh + .5 * n3; ch = sm(4.6, 2.2, e) * (1 - mined); gc = gc * (1 - .50 * ch)[..., None]; gh = gh - 3.2 * ch; g = (gc, gh)
        way = ways(P) + 9 * n2 + 5 * n3; tr = sm(14, -16, way); dust = lay('sand', x * k, z * k, slow); dc = mix(hexc('#a48a66') * np.ones(3), hexc('#5d5570') * np.ones(3), east) * (.93 + .06 * n2 + .05 * n3)[..., None]; g = over(g, (dc, dust[1] * .35 + .4), tr * .85)
        gr = lay('gravel', x * k * 1.25, z * k * 1.25, slow); grc = mix(gr[0] * np.array([1.08, .96, .78]), gr[0] * np.array([.78, .74, 1.02]), east); foot_ = np.clip(1 - s.near, 0, 1); g = over(g, (grc, gr[1]), sm(.40, .78, 1.15 * foot_ + .26 * n2 + .22 * n1 - .8 * tr + .15 * mined))
        if what == 'cave':      # violet splinters on the way they haul them; coal and scale before the forge
            D, I, O = cells(P * [1, 0, 1], 8.5, 90); sp = sm(.14, .24, D) * (I > .965 - .07 * sm(300, 1000, x)) * sm(150, 700, x + 120 * n2); g = over(g, (ramp(.45 + .5 * hsh(I * 99, 1.) + .15 * O[..., 0], *AME), 1.6 + 2 * D), sp * (1 - .5 * tr)); glow = glow + (f * sp * .05)[..., None] * np.array([.5, .2, 1.])
            fg = sm(300, 190, np.hypot((x - 70) * .9, z - 560) + 40 * n2); g = (mix(g[0], g[0] * np.array([.42, .38, .36]), fg * (.62 + .2 * n3)), g[1])
        c, h = over((c, h), g, f)
    # ---- veins, near the mine
    if what == 'cave':
        q = P + 26 * np.stack([s.nz(120, 2, 91), s.nz(120, 2, 92), s.nz(120, 2, 93)], -1); r = np.abs(noise(q * [1, 1.5, 1], 210, 2, 94)); r2 = np.abs(noise(q, 120, 2, 95)); m = sm(620, 900, x + 90 * n1) + .55 * sm(500, 640, x) * sm(.2, .8, n1); w = np.maximum(sm(.075, .035, r + .02 * n3), .8 * sm(.045, .02, r2 + .02 * n3)) * np.clip(m, 0, 1) * (1 - .85 * f) * sm(-.55, .15, s.nz(150, 2, 99)); D, I, O = cells(P, 12, 96); vc = ramp(.42 + .50 * (I - .5) + .25 * O[..., 1] + .12 * n4, *AME); c = mix(c, vc, w); h = h + w * (2.2 * D + 1.4); hal = np.maximum(sm(.20, .03, r), .6 * sm(.14, .02, r2)) * np.clip(m, 0, 1) * (1 - .7 * f); glow = glow + (w * (.10 + .30 * I ** 3))[..., None] * np.array([.55, .25, 1.]) + (hal * .020)[..., None] * np.array([.5, .2, 1.])
    # ---- soot, damp, moss
    wet = None
    if what in ('cave', 'drums'):
        sky = gaussian_filter(np.clip(s.sky * 4, 0, 1), 3); hx, hz = x - 70, z - 575; d = np.hypot(hx, hz); so = np.clip(sm(330, 60, d + 40 * n2) * sm(60, 260, y + 30 * n2) + .8 * sm(230, 90, np.hypot(x - 70, z - 470)) * ce * 1. + .7 * sm(520, 240, np.hypot(hx, hz)) * sm(240, 340, y), 0, 1) * (z > 150); c = mix(c, c * np.array([.20, .18, .18]) + .012, .84 * so)
        dx, dz = np.maximum(np.abs(x - SHAFT[0]) - SHAFT[2], 0), np.maximum(np.abs(z - SHAFT[1]) - SHAFT[3], 0); ds = np.hypot(dx, dz); wet = np.clip(sm(60, 0, ds + 14 * n2) * f * .55 + sm(3, 0, ds) * (y > 540) * .4, 0, .6) * (np.abs(x) < 400); st = sm(.35, 1.2, noise(P * [1, .10, 1], 30, 3, 97)) * side * sm(560, 640, y) * (np.abs(x) < 200); c = c * (1 - .4 * st)[..., None]
        ms = sm(.56, .96, 1.0 * sm(120, 10, ds + 34 * n2) * f * .72 + .62 * sm(70, 0, ds) * (y > 560) + .22 * n2 + .15 * n3 - .25 * sm(10, -14, ways(P)) * f); mt = lay('moss', *( (x * k, z * k) if s.kind != 'side' else (U * k, -y * k)), slow); c, h = over((c, h), (mt[0] * np.array([1.05, .80, .62]) * .80, mt[1]), ms * .92)
    return c, h, wet, glow
def lamplight(L, P, N, lamps, n=3):
    """what the lamps give these spots, as far as nothing stands in between (buildings/site.py)"""
    o = np.zeros((len(P), 3)); r = np.random.default_rng(4); Q = P + N * 1.5
    for p, col, R in lamps:
        d = p - Q; l = np.linalg.norm(d, axis=1); nd = np.clip((d * N).sum(-1) / np.maximum(l, 1e-6) * .85 + .15, 0, 1); f = nd / (1 + (l / R) ** 2) * np.clip(1 - (l / (R * 3.4)) ** 2, 0, 1); m = np.nonzero((l < R * 3.4) & (f * np.max(col) > .010))[0]
        if not len(m): continue
        see = np.zeros(len(m))
        for k in range(n): e = d[m] + r.normal(0, 4., 3); ll = np.linalg.norm(e, axis=1); e = e / ll[:, None]; see += (L.solid.far(Q[m], e, np.maximum(ll - 7, 1)) >= np.maximum(ll - 7, 1) - .01) / n
        o[m] += (f[m] * see)[:, None] * col
    return o
def show(s, c, h, wet, glow, lamps):
    """a piece under that light, as site.py paints it"""
    gy, gx = np.gradient(gaussian_filter(h, .35)) if min(h.shape) > 1 else (0 * h, 0 * h); T, B = [a - (s.N @ a)[..., None] * s.N for a in (s.R, s.D)]; N = s.N - .62 * (gx[..., None] * T + gy[..., None] * B); N /= np.linalg.norm(N, axis=-1, keepdims=True); cav = np.clip(1 + .15 * (h - gaussian_filter(h, 2.2)), .55, 1.12)
    st = 2; q, f = s.g(s.E, st), s.g(s.F, st); l = lamplight(s.L, q.reshape(-1, 3).astype(float), f.reshape(-1, 3), lamps).reshape(q.shape); l = up(l, s.shape); rel = (1 + .55 * ((N - s.N) @ np.array([-.35, .75, .45])))[..., None]; amb = AMB * (1 + sm(620, 860, s.x)[..., None] * np.array([-.35, -.38, -.05])); L = (amb * (.72 + .28 * N[..., 1:2]) * (.18 + .82 * s.near)[..., None] + l * (.35 + .65 * s.near)[..., None]) * rel * cav[..., None]; L = L + (np.clip(N @ s.L.sun, 0, 1) * s.sun)[..., None] * SUNLIGHT + (s.sky * (s.y > 500))[..., None] * np.array([.9, 1., .95])
    if wet is not None: c = c * (1 - .42 * wet)[..., None]
    o = (1 - np.exp(-c * L * 2.6) + glow) * sm(-1084, -1000, s.x)[..., None]; g = (o @ np.array([.3, .59, .11]))[..., None]; return finish(g + (o - g) * .96)
def painted(s, what, lamps): h = HOUSES[what][1] if what != 'cave' else None; return show(s, *stone(s, what, back(h, s.P) if h else s.P), lamps)
