"""The pictures on what stands in the Whorl, drawn from numbers."""
import numpy as np
import land, lib
from PIL import Image, ImageDraw
from lib import T, hexc, sm, mix, ramp, Pen
Q = 6
def new(w, h, seed): lib.S = Q; return T(w, h, seed)
def done(c, a=None):
    c = np.clip(c, 0, 1)
    if a is None: return land.finish(lib.box(c, Q))
    al = lib.box(a, Q)[..., 0]; k = lib.box(c * a[..., None], Q) / np.maximum(al, 1e-3)[..., None]
    if (al < .3).any() and (al >= .3).any(): from scipy.ndimage import distance_transform_edt as edt; i = edt(al < .3, return_distances=False, return_indices=True); k = k[i[0], i[1]]
    return np.dstack([land.finish(k), (np.clip(al, 0, 1) * 255).astype(np.uint8)])
ONE = np.ones(3)
def spiral(t, turns=2.9, tight=2.6, turned=0.):
    """a shell's curl over the whole picture: how far across the coil (-1 to 1), how far round, and the distance from the middle (1 at the edge)"""
    x, y = (t.x / t.w - .5) * 2, (t.y / t.h - .5) * 2; r = np.maximum(np.hypot(x, y), 1e-3); p = (np.arctan2(y, x) + turned) % (2 * np.pi); b = np.log(tight) / (2 * np.pi); k = np.log(.97 / r) / b - p; q = k / (2 * np.pi); f = q - np.floor(q); return f * 2 - 1, p + 2 * np.pi * np.floor(q), r
def lid():
    """what shuts a shell: a round plate with a curl"""
    t = new(160, 160, 3); f, a, r = spiral(t); h = 3.4 * np.sqrt(np.clip(1 - f * f, 0, 1)) * sm(0, .10, r) + .5 * np.sin(a * 15 + f * 1.5) * (1 - np.abs(f)); li = t.lit(h * 1.5, .8); n = t.nz(9, p=2.4); v = .42 + .50 * (li - .5) + .10 * np.clip(1 - np.abs(f), 0, 1) + .05 * n; c = ramp(v, '#2a1a14', '#6e4630', '#b08058', '#dcb98c', '#fbeccc'); return done(mix(c, ramp(v, '#17301f', '#3a6a4c', '#86b490', '#d8f0dc', '#ffffff'), .30 + .20 * np.sin(a * .8)) * (1 - .55 * sm(.93, 1., r))[..., None])
def cracked():
    """the same lid, broken through in all but name"""
    a = np.array(lid()); im = Image.fromarray(a); d = ImageDraw.Draw(im); g = np.random.default_rng(5); w, h = im.size; k = w / 160
    for n in range(7):
        q = n * 2 * np.pi / 7 + g.uniform(-.25, .25); p = np.array([w * .47, h * .53]); r = [tuple(p)]
        while np.hypot(*(p - [w / 2, h / 2])) < w * .47: q += g.normal(0, .42); p = p + np.array([np.cos(q), np.sin(q)]) * w * .065; r.append(tuple(p))
        d.line([(x + 1.2 * k, y + 1.2 * k) for x, y in r], fill=(250, 236, 200) + (255,) * (a.shape[-1] - 3), width=max(1, round(1.2 * k))); d.line(r, fill=(20, 14, 12) + (255,) * (a.shape[-1] - 3), width=max(2, round(2.6 * k)))
    return np.asarray(im)
def curl():
    """the door behind the falls: a slab with only a curl cut in it"""
    t = new(120, 160, 4); c, h = land._gravel(t, ('#2c2e2a', '#565a50', '#828474', '#aaa892', '#cfcab0'), 7, 3.); x, y = (t.x - 60) / 44, (t.y - 74) / 44; r = np.maximum(np.hypot(x, y), 1e-3); p = np.arctan2(y, x) % (2 * np.pi); q = np.log(1 / r) / np.log(2.) - p / (2 * np.pi); g = np.abs(q - np.round(q)) * r * 44 * .69; cut = sm(3.2, 1.6, g) * (r > .07) * (r < 1.); n = t.nz(12, p=2.4); v = .52 + .09 * n + .05 * t.nz(2.2, p=1.5) + (t.lit(n * .8 - 4 * cut, .7) - .5) * .5 - .26 * cut; return done(mix(ramp(v, '#22251f', '#50544a', '#7e8070', '#aaa892', '#d2ccb4'), ramp(v, '#142a12', '#2c5420', '#4a7a30', '#789c48', '#a8c068'), sm(.5, 1.5, t.nz(18, p=2.6) + .8 * (t.y / t.h - .4)) * .8))
def shellskin():
    """a small shell: round it across, along its coil down"""
    t = new(64, 96, 5); g = np.sin(t.y / t.h * 2 * np.pi * 16 + .8 * t.nz(20, p=3)); f = sm(.1, .5, np.sin(t.y / t.h * 2 * np.pi * 5 + 2.4 * np.sin(t.x / t.w * 2 * np.pi)) + .25 * t.nz(8)); return done(mix(ramp(.66 + .10 * g + .05 * t.nz(5), '#5c4630', '#a48a64', '#d8c49c', '#f6ecd2'), hexc('#8e4424') * (1 + .10 * g)[..., None], f * .8))
def slug():
    """wet skin: long low wrinkles, darker in the furrows, a few pale spots"""
    t = new(96, 96, 6); n = t.nz(30, p=3); w = t.warp(t.nz(5, 13, p=2.6), 2.5, 16); h = 1.1 * w + .5 * t.nz(2.2, p=1.6); v = .50 + .42 * (t.lit(h, .7) - .5) + .07 * w + .05 * n; D, I, *_ = t.stones(60, wob=.5); c = mix(ramp(v, '#2a1c26', '#5c4450', '#947480', '#c8a8a4', '#f2dcc8'), ramp(v, '#2a2620', '#5e5644', '#968a6c', '#c8bc94', '#f0e8c4'), sm(-.6, 1.4, n)); return done(mix(c, hexc('#ecd8bc') * ONE, (t.per(I) > .72) * sm(1.4, 2.6, D) * .55))
def belly(): t = new(64, 64, 7); s = np.sin(t.y / t.h * 2 * np.pi * 6 + .7 * t.nz(16)); return done(ramp(.60 + .14 * s + .06 * t.nz(7), '#5a3638', '#a87468', '#dcae94', '#f8e0c4'))
def eye():
    """seen from in front; the middle half of it is the coloured part"""
    t = new(64, 64, 8); x, y = t.x / t.w - .5, t.y / t.h - .5; r = np.hypot(x, y); a = np.arctan2(y, x); c = mix(hexc('#f0e2b4') * ONE, hexc('#c86a4a') * ONE, sm(.5, 1.6, t.nz(3, p=2)) * sm(.14, .3, r) * .5); c = mix(c, ramp(.55 + .2 * np.sin(a * 23) + .8 * (r - .10) * 3, '#6a2a08', '#d8781c', '#ffc83c', '#fff0a0'), sm(.170, .158, r)); c = mix(c, hexc('#1c0c08') * ONE, sm(.178, .166, r) * sm(.150, .162, r) * .8); c = mix(c, hexc('#080408') * ONE, sm(1.04, .94, np.hypot(x / .13, y / .042))); return done(mix(c, ONE, sm(.026, .018, np.hypot(x + .055, y + .06))))
def shut():
    """a shut eye, seen from in front: a heavy lid over most of it"""
    t = new(96, 96, 19); x, y = (t.x / t.w - .5) * 2, (t.y / t.h - .5) * 2; c = .20 - .55 * x * x; d = y - c; n = t.nz(8, p=2.2); w = np.sin((d + .05 * n) * 46) * np.exp(-np.abs(d) * 3.2) * (np.abs(x) < .8); v = .52 + .10 * w + .06 * n - .10 * np.clip(np.hypot(x, y) - .5, 0, 1); o = ramp(v, '#3a1c28', '#7c4a56', '#b48078', '#e4baa0'); return done(mix(o, hexc('#1c0c12') * ONE, sm(.050, .018, np.abs(d)) * sm(.50, .42, np.abs(x))))
def stalk(): t = new(48, 64, 9); D, I, *_ = t.stones(70, wob=.6); v = .52 + .16 * np.clip(D / 3, 0, 1) + .07 * t.nz(10) + .12 * np.sin(t.y / t.h * 2 * np.pi * 9); return done(ramp(v, '#3a1c28', '#8a4c58', '#cc8c80', '#f4ccae'))
def boulder():
    """grey-brown rock from outside, not shell: coarse grain, a few deep cracks, moss in the hollows"""
    t = new(96, 96, 24); n = t.nz(26, p=2.6); g = t.nz(3, p=1.8); k = sm(.955, .992, t.ridge(22, p=3.)); h = 2.2 * n + .9 * g - 2.6 * k; v = .47 + .55 * (t.lit(h, .8) - .5) + .08 * n - .24 * k; return done(mix(ramp(v, '#1e1c1a', '#4c463e', '#7e7568', '#b0a694', '#dcd4c0'), ramp(v, '#1a2412', '#3e5426', '#6a8240', '#a4b46c'), sm(.7, 1.5, t.nz(16, p=2.6)) * .8))
def pearl():
    t = new(64, 64, 10); n = t.nz(20, p=3); q = 2.4 * n + t.y / t.h * 2 * np.pi; c = mix(mix(hexc('#a9d6cb') * ONE, hexc('#e9b9c4') * ONE, .5 + .5 * np.cos(q)), hexc('#efe6cc') * ONE, .45); return done(c * (.88 + .05 * np.sin(t.y / t.h * 2 * np.pi * 11 + n) + .04 * t.nz(3))[..., None])
def egg():
    """a snail's egg with the light behind it, and who is in it"""
    t = new(48, 48, 11); f, a, r = spiral(t, turned=1.); body = sm(.36, .26, r) * (.55 + .45 * np.clip(1 - f * f, 0, 1)); c = ramp(.92 - .30 * np.clip(r, 0, 1) ** 2, '#c88878', '#eab49c', '#ffe4c4', '#fffbe8'); return done(mix(c, hexc('#8a3a38') * ONE, body * .62))
def cap(a, b, seed): t = new(64, 32, seed); v = t.y / t.h; D, I, *_ = t.stones(16, 1.2, wob=.4); return done(mix(mix(hexc(a) * (1 + .08 * t.nz(12, p=2.6))[..., None], hexc(b) * ONE, sm(.5, 1., v)), hexc('#fff4d8') * ONE, (t.per(I) > .1) * sm(1.2, 2.2, D) * sm(.95, .8, v) * .85))
def gills(): t = new(64, 32, 14); return done(ramp(.62 + .12 * t.nz(.9, 60, p=1.6) - .2 * (t.y / t.h), '#6a5638', '#a8926a', '#dcc89c', '#f2e6c4'))
def fern():
    t = new(96, 72, 15); p = Pen(t, False); c = [hexc(x) for x in ('#245a22', '#38762c', '#549238', '#7cb04c')]
    for i, a in enumerate(np.concatenate([np.linspace(-1.35, 1.35, 9), np.linspace(-1., 1., 6), np.linspace(-.5, .5, 3)])):
        x, y = t.w / 2, t.h + 0.; L = t.h * (1.02 - .22 * abs(a)) * t.r.uniform(.8, 1.); A = a * .55; k = .55 + .5 * i / 18
        for j in range(16):
            u = j / 15; s = L / 16; nx, ny = x + np.sin(A) * s, y - np.cos(A) * s
            for sd in (-1, 1): p.leaf(x, y, (1 - u) * 11 * sm(0, .25, u + .06) + 2, A + sd * (1.15 - .4 * u), 2.7, c[t.r.integers(4)] * k, .06)
            x, y = nx, ny; A += a * .085
    q, a, _ = p.arr(); return done(q, a)
def water(): t = new(96, 96, 16); n = t.warp(t.nz(15, 11, p=3.8), 3, 15); l = sm(.80, 1., 1 - np.abs(n).clip(0, 1)); return done(ramp(.30 + .5 * l + .05 * n, '#0f4a5c', '#2a8490', '#8cd4cc', '#f0fff8'), .40 + .45 * l)
def fall(): t = new(48, 96, 17); s, f = t.nz(3.2, 46, p=2.6), t.nz(1.2, 20, p=1.8); e = sm(0, .16, t.x / t.w) * sm(1, .84, t.x / t.w); return done(ramp(.55 + .20 * s + .07 * f, '#5aa0a4', '#9cd4d0', '#dcf4ee', '#ffffff'), np.clip(.50 + .28 * s + .06 * f, .08, 1) * e)
def beam(): t = new(64, 64, 18); x = t.x / t.w; return done(np.ones(t.x.shape + (3,)) * [1., .96, .76], sm(0, .4, x) * sm(1, .6, x) * sm(1., .35, t.y / t.h) * .34)
def gob(): t = new(48, 48, 21); n = t.nz(9, p=2.6); l = t.lit(n * 1.6, .8); return done(ramp(.58 + .5 * (l - .5) + .08 * n, '#4a5a1c', '#8ea63a', '#d0dc7a', '#fcffe0'))
def thread(): t = new(32, 64, 22); return done(ramp(.5 + .16 * np.sin(t.x / t.w * 2 * np.pi * 4 + t.y / t.h * 2 * np.pi * 3) + .08 * t.nz(3), '#2a1c10', '#6a4c2a', '#a8824e', '#d8b888'))
def dusk(): t = new(64, 64, 23); r = np.hypot(t.x / t.w - .5, t.y / t.h - .5) * 2; return done(np.ones(t.x.shape + (3,)) * [.03, .02, .04], sm(1., .35, r) * .72)
PIC = dict(boulder=(boulder, 'opaque'), dusk=(dusk, 'blend'), gob=(gob, 'opaque'), thread=(thread, 'opaque'), lid=(lid, 'opaque'), cracked=(cracked, 'opaque'), curl=(curl, 'opaque'), shellskin=(shellskin, 'opaque'), slug=(slug, 'opaque'), belly=(belly, 'opaque'), eye=(eye, 'opaque'), stalk=(stalk, 'opaque'), shut=(shut, 'opaque'), pearl=(pearl, 'opaque'), egg=(egg, 'opaque'), cap=(lambda: cap('#2c9c88', '#0c4c50', 12), 'opaque'), cap2=(lambda: cap('#c87a3c', '#7c3420', 13), 'opaque'), gills=(gills, 'opaque'), fern=(fern, 'cutout'), water=(water, 'blend'), fall=(fall, 'blend'), beam=(beam, 'blend'))
TWO = {'fern', 'water', 'fall', 'beam'}; SCROLL = dict(water=(1, 1), fall=(0, 14))
def make(n): return PIC[n][0]()
