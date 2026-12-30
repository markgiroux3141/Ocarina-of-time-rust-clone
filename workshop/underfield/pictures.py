"""The pictures on what stands in Underfield. None is a photograph of anything: each is drawn from numbers, for the very thing it's on."""
import os
import numpy as np
import land, lib
from lib import T, hexc, sm, mix, ramp, Pen
from first import boards
Q = 6
def new(w, h, seed): lib.S = Q; return T(w, h, seed)
def done(t, c, a=None, soft=False):
    """to texels; soft: see-through by degrees, else cut out"""
    c = np.clip(c, 0, 1)
    if a is None: return (land.finish(lib.box(c, Q)))
    al = lib.box(a, Q)[..., 0]; k = lib.box(c * a[..., None], Q) / np.maximum(al, 1e-3)[..., None]
    if (al < .3).any() and (al >= .3).any():
        from scipy.ndimage import distance_transform_edt as edt
        i = edt(al < .3, return_distances=False, return_indices=True); k = k[i[0], i[1]]
    return np.dstack([land.finish(k), (np.clip(al, 0, 1) * 255 if soft else np.where(al > .45, 255, 0)).astype(np.uint8)])
OAK = ('#1c1108', '#43290f', '#6e4a22', '#97703a', '#c6a060'); GREYWOOD = ('#1c1a14', '#423c2e', '#6c634c', '#958b6c', '#c0b692'); GREENS = ('#1c3a14', '#2f5a1c', '#48782a', '#6c9838', '#9cbc54')
def bark(t, moss=.5):
    D, I, U, V = t.stones(30, .26, wob=1.5, wsize=9); f = t.nz(2.4, 14, p=2.4); h = 2.2 * sm(-.2, 2.2, D) + .35 * f + .7 * t.per(I) * U; v = .47 + (t.lit(h, .5, (-.6, -.5, .6)) - .5) * .5 + .05 * f + t.per(I) * .06; v = v * (.35 + .65 * sm(-.1, 1.1, D)); c = ramp(v, '#120c06', '#3a2a1a', '#6c543a', '#987c58', '#c4ac84')
    return mix(c, ramp(v + .05, *GREENS), sm(1. - moss, 2.2 - moss, t.nz(20, 34, p=3) + .3 * f) * .85)
def leaves(t, pal, n=1000, l=(7, 12), dark=.4):
    p = Pen(t); c = [hexc(x) for x in pal]
    for i in range(n): k = i / n; p.leaf(t.r.uniform(0, t.w), t.r.uniform(0, t.h), t.r.uniform(*l), t.r.normal(3.14, .9), t.r.uniform(3.2, 5.2), c[t.r.integers(len(c))] * (dark + (1.08 - dark) * k), .08)
    q, a, _ = p.arr(); return np.where(a[..., None] > .5, q, hexc('#0e1a0a'))
def clump(t, pal, n=330):
    """a bough's outline, against nothing"""
    p = Pen(t, False); c = [hexc(x) for x in pal]; cx, cy = t.w / 2, t.h / 2
    for i in range(n):
        a = t.r.uniform(0, 6.28); r = np.sqrt(t.r.uniform(0, 1)) * (.82 + .13 * np.sin(a * 5) + .05 * np.sin(a * 9 + 1)); x, y = cx + np.cos(a) * r * (cx - 8), cy + np.sin(a) * r * (cy - 8); p.leaf(x, y, t.r.uniform(6, 11), np.arctan2(np.cos(a), np.sin(a)) * .5 + 1.57 + t.r.normal(0, .6), t.r.uniform(3.4, 5.4), c[t.r.integers(len(c))] * (.62 + .4 * i / n) * (1.12 - .35 * y / t.h), .08)
    q, a, _ = p.arr(); return q, a
def tuft(t, pal, n, l, w, spread=.5, heads=None):
    p = Pen(t, False); c = [hexc(x) for x in pal]
    for i in range(n):
        x = t.r.normal(t.w / 2, t.w * .17); L = t.r.uniform(*l) * (1 - .35 * abs(x - t.w / 2) / (t.w / 2)); k = t.r.uniform(.7, 1.1); a = (x - t.w / 2) / t.w * 1.6 * spread + t.r.normal(0, .16); b = t.r.normal(0, .3) + a * .8; p.blade(np.clip(x, 3, t.w - 3), t.h + 1, L, a, w * t.r.uniform(.7, 1.3), c[0] * k, c[t.r.integers(1, len(c))] * k, b, 6)
        if heads and t.r.uniform() < heads[1]: q = np.array([x, t.h + 1.]); A = a; [q.__iadd__(np.array([np.sin(A + b * j / 6), -np.cos(A + b * j / 6)]) * L / 6) for j in range(6)]; heads[0](p, q, t.r)
    q, a, _ = p.arr(); return q, a
def flower(col, r, eye='#e8b830'):
    def f(p, q, R):
        for k in range(6): a = k * 1.047 + R.uniform(0, .5); p.poly([(q[0] + r * np.cos(a) + r * .6 * np.cos(b), q[1] + r * np.sin(a) + r * .6 * np.sin(b)) for b in np.linspace(0, 6.28, 8)], hexc(col) * R.uniform(.82, 1.08))
        p.poly([(q[0] + r * .55 * np.cos(b), q[1] + r * .55 * np.sin(b)) for b in np.linspace(0, 6.28, 8)], hexc(eye))
    return f
def cattail(p, q, R): p.poly([(q[0] - 1.3, q[1] - 1), (q[0] + 1.3, q[1] - 1), (q[0] + 1.3, q[1] + 9), (q[0] - 1.3, q[1] + 9)], hexc('#5a3416')); p.poly([(q[0] - .3, q[1] - 5), (q[0] + .3, q[1] - 5), (q[0] + .3, q[1] - 1), (q[0] - .3, q[1] - 1)], hexc('#a08a50'))
def fern(t):
    p = Pen(t, False); c = [hexc(x) for x in ('#1e4a1c', '#2f6426', '#448034', '#649c42')]
    for i, a in enumerate(np.concatenate([np.linspace(-1.35, 1.35, 9), np.linspace(-1., 1., 6), np.linspace(-.5, .5, 3)])):
        x, y = t.w / 2, t.h + 0.; L = t.h * (1.02 - .22 * abs(a)) * t.r.uniform(.8, 1.); A = a * .55; k = .55 + .5 * i / 18
        for j in range(16):
            u = j / 15; s = L / 16; nx, ny = x + np.sin(A) * s, y - np.cos(A) * s
            for sd in (-1, 1): p.leaf(x, y, (1 - u) * 11 * sm(0, .25, u + .06) + 2, A + sd * (1.15 - .4 * u), 2.7, c[t.r.integers(4)] * k, .06)
            x, y = nx, ny; A += a * .085
    q, a, _ = p.arr(); return q, a
def hanging(t, n, col, leafy):
    """vines or roots, from the top edge down"""
    p = Pen(t, False); c = [hexc(x) for x in col]
    for i in range(n):
        x = t.w * (i + .5) / n + t.r.uniform(-2, 2); y = -1.; L = t.h * t.r.uniform(.45, .98); w = t.r.uniform(.6, 1.2); k = t.r.uniform(.65, 1.1)
        while y < L:
            X = np.clip(x + t.r.normal(0, 1.1), 2, t.w - 2); e = w * (1 - .75 * y / L) + .3; p.poly([(x - e, y), (x + e, y), (X + e, y + 5), (X - e, y + 5)], c[0] * k)
            if leafy:
                for sd in (-1, 1):
                    if t.r.uniform() < .8: p.leaf(X, y, t.r.uniform(5, 8), np.pi + sd * t.r.uniform(.5, 1.2), t.r.uniform(3.5, 5), c[t.r.integers(1, len(c))] * k, .08)
            elif t.r.uniform() < .22: sd = t.r.choice([-1, 1]); p.poly([(X, y), (X + .6, y + 1), (X + sd * 5, y + 9), (X + sd * 4.4, y + 9)], c[1] * k)
            x = X; y += 4.6
    q, a, _ = p.arr(); return q, a
def thatch(t, moss, seed):
    """a roof, eaves at the bottom: bundles laid over bundles, moss where it stays damp"""
    h = 0 * t.x; v = h + .5; rows = 7
    for j in range(rows):
        y0 = t.h * (j + 1) / rows; e = y0 + 2.6 * t.nz(7, 300, p=2.4) + 1.3 * t.nz(2.2, 300, p=1.4); s = np.clip((e - t.y) / (t.h / rows), 0, 1.3); m = t.y < e; k = (h == 0) & m; h = np.where(k, 1 + 2.2 * (1.3 - s), h); v = np.where(k, .40 + .30 * (1 - s / 1.3) - .28 * sm(1.0, 1.3, s), v)
    st = t.nz(1.1, 26, p=1.8); n = t.nz(20, 14, p=3); v = v + .07 * st + .05 * n; c = ramp(v, '#241809', '#533c1a', '#8a6a34', '#b8965a', '#dfc48c'); g = ramp(v + .04, *GREENS); u = t.x / t.w; side = .5 + .5 * np.cos((u - moss) * 2 * np.pi); return mix(c, g, sm(.45, .75, .62 * side + .22 * n + .16 * t.nz(5, p=2.2) + .16 * (t.y / t.h - .4) + .03 * st))
def daub(t, tone, door, wins, moss, beam='#5a3c1e', sign=None):
    """a round house's wall unrolled, 2 units a texel, the door in the middle: stones at the foot, posts and clay over them, mud splashed up, moss on the side away from the sun"""
    W, H = t.w, t.h; n, f = t.nz(16, p=2.6), t.nz(2.5, p=1.5); c = ramp(.62 + .07 * n + .03 * f, *tone); y = t.y; x = t.x; D, I, U, V = t.stones(int(W * H / 95), 1.3, wob=.5); foot = H - 17 + 2.5 * t.nz(20, 400, p=3)
    crack = sm(.965, .995, t.warp(t.ridge(30, p=4), 2)); c = c * (1 - .35 * crack)[..., None]; bits = sm(1.5, 1.75, t.nz(18, p=2.8)); c = mix(c, ramp(.45 + .1 * f, '#3a2a18', '#7a5c36', '#a8865a'), bits)
    st = ramp(.48 + .13 * t.per(I) + .05 * f, '#24241f', '#54534a', '#84806e', '#b2ac94') * (.35 + .65 * sm(0, 1.4, D))[..., None]; c = np.where((y > foot)[..., None], st, c); c = c * (1 - .4 * np.exp(-np.abs(y - foot + 1.2) / 1.1) * (y < foot))[..., None]
    p = Pen(t); bm = hexc(beam); g = t.nz(.7, 13, p=1.8); g2 = t.nz(13, .7, p=1.8); m_ = np.zeros(x.shape); shade = np.ones(x.shape); posts = [W * (i + .5) / 12 for i in range(12)]
    def bar(x0, y0, x1, y1, w):
        nonlocal c, m_
        L = np.hypot(x1 - x0, y1 - y0); q = np.abs((x - x0) * (y1 - y0) - (y - y0) * (x1 - x0)) / L; u = ((x - x0) * (x1 - x0) + (y - y0) * (y1 - y0)) / L; k = (q < w + .25 * n) & (u > 0) & (u < L); sh = np.exp(-np.maximum(q - w, 0) / 1.1) * ((u > -1) & (u < L + 1)) * (~k); c = c * (1 - .38 * sh)[..., None]; c = np.where(k[..., None], bm * (.95 + .13 * (g if abs(y1 - y0) > abs(x1 - x0) else g2) - .3 * sm(w - 1, w, q))[..., None], c)
    for a in posts:
        if abs(a - door) > 15 and all(abs(a - b) > 11 for b in wins): bar(a, 0, a, H - 13, 2.6)
    bar(0, 4, W, 4, 3.); bar(0, 25, W, 25, 2.) if False else None
    for a, b in zip(posts, posts[1:]):
        if abs((a + b) / 2 - door) > 30 and all(abs((a + b) / 2 - w) > 17 for w in wins) and t.r.uniform() < .6: bar(a, H - 16, b, 8, 1.9)
    for w in wins:      # a round window, lit from inside
        r = np.hypot(x - w, y - 24); k = r < 9.; pane = ramp(.55 + .25 * (1 - r / 9) + .05 * f, '#6a3a10', '#c07c24', '#f4c258', '#fff0b4'); cross = (np.abs(x - w) < .9) | (np.abs(y - 24) < .9); c = np.where(k[..., None], np.where(cross[..., None], bm * .7, pane), c); ring = np.abs(r - 10.4) < 1.7; c = np.where(ring[..., None], bm * (1.15 + .12 * f - .25 * (y - 24) / 10)[..., None], c); c = c * (1 - .4 * np.exp(-np.maximum(np.hypot(x - w, y - 25.5) - 12, 0) / 1.4) * (r > 12))[..., None]
    X = x - door; w, h = 13., 43.; arch = np.where(y < H - h + w, np.hypot(X, y - (H - h + w)), np.abs(X)); k = arch < w; pl = np.floor(X / 5.2); v = .5 + .06 * g + .12 * np.sin(pl * 12.9) - .28 * sm(2.2, 2.6, np.abs((X / 5.2) % 1 - .5) * 5.2); d = ramp(v, *OAK); iron = (np.abs(y - (H - 11)) < 1.5) | (np.abs(y - (H - 29)) < 1.5); d = np.where((iron & (np.abs(X) < w - 1))[..., None], hexc('#2c2a2a') * (1 + .15 * f)[..., None], d); d = np.where((np.hypot(X - 8, y - (H - 19)) < 1.7)[..., None], hexc('#d8b050'), d); c = np.where(k[..., None], d * (.75 + .25 * sm(w, w - 4, arch))[..., None], c)
    ring = (arch >= w) & (arch < w + 4.4); an = np.where(y < H - h + w, np.arctan2(X, -(y - (H - h + w))) * w, 40 + (y - (H - h + w))); jo = np.abs((an / 6.2) % 1 - .5) > .42; c = np.where(ring[..., None], ramp(.58 + .10 * np.sin(np.floor(an / 6.2) * 7.7) + .05 * f, '#24241f', '#5c5a4e', '#8e8a76', '#bab49c') * np.where(jo, .5, 1.)[..., None], c)
    c = mix(c, c * np.array([.62, .52, .38]), sm(26, 0, H - y + 6 * n) * .6); u = x / W; side = .5 + .5 * np.cos((u - moss) * 2 * np.pi); c = mix(c, ramp(.45 + .08 * n + .05 * f, *GREENS), sm(.62, .95, .6 * side + .20 * n + .45 * sm(30, 0, H - y) + .1 * f) * .85 * (1 - .6 * k)); return c * (.62 + .38 * sm(-2, 12, y))[..., None]
def ripples(t):
    n = t.warp(t.nz(15, 11, p=3.8), 3, 15); r = 1 - np.abs(n).clip(0, 1); l = sm(.80, 1., r); return ramp(.30 + .5 * l + .05 * n, '#1c5a60', '#3a8a88', '#8cc8bc', '#f0fff4'), .46 + .42 * l
def falling(t):
    s, f = t.nz(3.2, 46, p=2.6), t.nz(1.2, 20, p=1.8); v = .52 + .20 * s + .07 * f; e = sm(0, 5, t.x) * sm(t.w, t.w - 5, t.x) if False else 1; return ramp(v, '#3c8890', '#84c0c0', '#d2eeea', '#ffffff'), np.clip(.60 + .24 * s + .06 * f, .12, 1) * e
def flowing(t): s = t.warp(t.nz(5, 30, p=3), 2, 14); l = sm(.55, 1.6, s); return ramp(.28 + .45 * l + .05 * s, '#1c5a60', '#3a8a88', '#8cc8bc', '#f0fff4'), .44 + .40 * l
def murky(t):
    n = t.warp(t.nz(34, 26, p=3.2), 5, 24); s = t.nz(7, 5, p=2.2); l = sm(.9, 1.8, s); return ramp(.42 + .16 * n + .05 * s + .10 * l, '#2e2c18', '#57512c', '#7d7444', '#a59c68'), np.clip(.66 + .12 * n + .08 * l, .4, .9)
def puff(t): r = np.hypot(t.x / t.w - .5, t.y / t.h - .5) * 2 + .10 * t.nz(14, p=3); return np.ones(t.x.shape + (3,)) * [.93, .98, .97], sm(1., .1, r) * .55
def beam(t): return np.ones(t.x.shape + (3,)) * [1., .95, .72], sm(0, .4, t.x / t.w) * sm(1, .6, t.x / t.w) * sm(1., .25, t.y / t.h) * (.75 + .16 * t.nz(7, 500, p=2.5)).clip(.2, 1) * .30
def stone_(t): c, h = land._gravel(t, ('#2c2e2a', '#565a50', '#828474', '#aaa892', '#cfcab0'), 9, 4.); n, f = t.nz(12, p=2.4), t.nz(2.2, p=1.5); v = .5 + .10 * n + .06 * f + (t.lit(.8 * n + .3 * f, .5) - .5) * .3; return mix(ramp(v, '#2c2e2a', '#5c6054', '#8a8c7a', '#b4b29a', '#d8d2b8'), ramp(v, *GREENS), sm(.7, 1.6, t.nz(16, p=2.6)) * .7)
def cap(t, a, b):
    """a mushroom's cap from its middle at the top to its edge"""
    v = t.y / t.h; n = t.nz(12, p=2.6); D, I, U, V = t.stones(16, 1.2, wob=.4); spot = (t.per(I) > .1) * sm(1.2, 2.2, D) * sm(.95, .8, v); return mix(mix(hexc(a) * (1 + .08 * n)[..., None], hexc(b) * np.ones(3), sm(.55, 1., v)), hexc('#f0e4c0') * np.ones(3), spot * .85)
def gills(t): s = t.nz(.9, 60, p=1.6); return ramp(.6 + .12 * s - .2 * (t.y / t.h), '#6a5638', '#a8926a', '#dcc89c', '#f2e6c4')
def lily(t):
    x, y = t.x - t.w / 2, t.y - t.h / 2; r, a = np.hypot(x, y), np.arctan2(y, x); e = t.w / 2 - 1.5 + .5 * np.sin(a * 9); k = (r < e) & ~((np.abs(a - .5) < .28) & (r > 2)); v = .5 + .06 * t.nz(6) - .16 * sm(.9, 1., np.abs(np.cos(a * 6.5))) + .12 * sm(e - 2.5, e, r); return ramp(v, '#173c1c', '#2c6430', '#4c8c3c', '#84b850'), k * 1.
def cloth(t, a, b): s = ((t.x / t.w * 6) % 1) < .5; n = t.nz(1.2, p=1.3); return np.where(s[..., None], hexc(a), hexc(b)) * (.92 + .05 * n + .06 * t.nz(18, p=3) - .16 * sm(.75, 1, t.y / t.h))[..., None]
def pane(t): r = np.hypot(t.x - t.w / 2, t.y - t.h / 2) / t.w * 2; return ramp(.95 - .5 * r, '#6a3a10', '#c07c24', '#f4c258', '#fff0b4')
def rope(t): v = .5 + .22 * np.sin((t.x / t.w + t.y / t.h * 2) * 2 * np.pi * 2) + .06 * t.nz(2); return ramp(v, '#3a2a14', '#7c6236', '#b69a62', '#dcc48c')
def turf(t): c, h = land._blades(t, ('#17260b', '#2f4a14', '#4e721f', '#74942f', '#a4b84c'), int(t.w * t.h * .65), (3, 6.5), .8, .2, (('#f4efe0', 12, 1.0), ('#e4c33c', 9, .85))); return c
def carved(t):
    c = stone_(t); x = (t.x / t.w * 2) % 1 - .5; y = (t.y / t.h * 2) % 1 - .5; r, a = np.hypot(x, y) * t.w / 2, np.arctan2(y, x); g = np.abs((r - a / 6.283 * 5.2) % 5.2 - 2.6) < .7; m = (g & (r < 12)) | (np.abs(r - 13.6) < .7); s = t.blur(m * 1., .25); return c * (1 - .55 * s + .3 * np.roll(s, (-Q // 2, -Q // 2), (0, 1)))[..., None]
CLAY = (('#3c2c18', '#8a6a40', '#cda86c', '#ecd4a0'), ('#33302a', '#7c7462', '#b8ae94', '#e4dcc4'), ('#3c2216', '#8c5434', '#c4835a', '#e6b48c'), ('#2c3228', '#6c7a5c', '#a6b48c', '#d6dcb8'))
def door_wall(seed, tone, moss, wins): return lambda: (lambda t: done(t, daub(t, CLAY[tone], t.w / 2, [t.w * w for w in wins], moss)))(new(320, 54, seed))
def roof(seed, moss): return lambda: (lambda t: done(t, thatch(t, moss, seed)))(new(256, 88, seed))
def facade(t):
    """the front of Link's house in its mound"""
    c = daub(t, CLAY[0], t.w / 2, [t.w * .22, t.w * .78], .5, '#6a4420'); return c
def linen(t): n, f = t.nz(20, 40, p=3), t.nz(1.2, p=1.2); return ramp(.74 + .08 * n + .03 * f - .22 * sm(.7, 1., t.y / t.h), '#5c5646', '#a49c84', '#d8d0b8', '#f4eee0')
def glowcap(t): v = t.y / t.h; D, I, U, V = t.stones(18, 1.2, wob=.4); return ramp(.66 + .26 * sm(1., .1, v) + .10 * t.nz(10, p=2.6) + .22 * (t.per(I) > .3) * sm(1.2, 2.2, D), '#34403c', '#7c948c', '#c4dcd0', '#ffffff')
def mossy(t): c = stone_(t); n = t.nz(16, p=2.6); return mix(c, ramp(.42 + .14 * t.nz(3, p=1.7) + .08 * n, *GREENS), sm(-.5, .5, n + 1.2 * (.45 - t.y / t.h)) * .9)
LEAF = ('#24501a', '#34661f', '#4a7c26', '#669434', '#7ca83e'); YOUNG = ('#3c6a1c', '#558424', '#74a030', '#98b844', '#a8c050')
PIC = dict(
    linen=(lambda: (lambda t: done(t, linen(t)))(new(48, 48, 61)), 'opaque'), glowcap=(lambda: (lambda t: done(t, glowcap(t)))(new(64, 32, 62)), 'opaque'), mossy=(lambda: (lambda t: done(t, mossy(t)))(new(64, 64, 63)), 'opaque'),
    bark=(lambda: (lambda t: done(t, bark(t)))(new(64, 128, 4)), 'opaque'), twig=(lambda: (lambda t: done(t, bark(t, .1)))(new(32, 64, 9)), 'opaque'), crown=(lambda: (lambda t: done(t, leaves(t, LEAF, 1500)))(new(128, 128, 5)), 'opaque'), crown2=(lambda: (lambda t: done(t, leaves(t, YOUNG, 460, (6, 10))))(new(64, 64, 6)), 'opaque'),
    bough=(lambda: (lambda t: done(t, *clump(t, LEAF)))(new(80, 80, 7)), 'cutout'), bough2=(lambda: (lambda t: done(t, *clump(t, YOUNG, 230)))(new(64, 64, 8)), 'cutout'), planks=(lambda: (lambda t: done(t, boards(t, 4, OAK, knots=3, con=.3, ends=False)[0]))(new(64, 40, 3)), 'opaque'), beam=(lambda: (lambda t: done(t, boards(t, 1, OAK, knots=2, con=.4, ends=False)[0]))(new(64, 12, 5)), 'opaque'), old=(lambda: (lambda t: done(t, boards(t, 4, GREYWOOD, knots=3, con=.3, ends=False)[0]))(new(64, 40, 7)), 'opaque'),
    tuft=(lambda: (lambda t: done(t, *tuft(t, ('#2c4a14', '#4e7a22', '#6a942c', '#8cac40'), 60, (12, 30), 2.1)))(new(48, 32, 11)), 'cutout'), tall=(lambda: (lambda t: done(t, *tuft(t, ('#5c5420', '#948a38', '#b8a848', '#d8c868'), 60, (20, 46), 1.8, .5)))(new(48, 48, 12)), 'cutout'), reeds=(lambda: (lambda t: done(t, *tuft(t, ('#2c4a1c', '#4c7428', '#6c8c34'), 26, (34, 74), 2.2, .25, (cattail, .35))))(new(40, 80, 13)), 'cutout'), fern=(lambda: (lambda t: done(t, *fern(t)))(new(64, 48, 14)), 'cutout'),
    daisy=(lambda: (lambda t: done(t, *tuft(t, ('#2c4a14', '#4e7a22', '#6a942c'), 34, (12, 26), 1.6, .6, (flower('#f6f0e0', 2.1), .5))))(new(48, 32, 15)), 'cutout'), poppy=(lambda: (lambda t: done(t, *tuft(t, ('#2c4a14', '#4e7a22', '#6a942c'), 30, (14, 28), 1.6, .6, (flower('#d8482c', 2.3, '#2a1410'), .5))))(new(48, 32, 16)), 'cutout'), bell=(lambda: (lambda t: done(t, *tuft(t, ('#24481c', '#3c6c2c', '#548034'), 30, (14, 28), 1.7, .5, (flower('#7a68d0', 2.0, '#e8e0ff'), .55))))(new(48, 32, 17)), 'cutout'),
    vines=(lambda: (lambda t: done(t, *hanging(t, 7, ('#4a3820', '#2c5a26', '#3a6e2c', '#4c8234', '#659440'), True)))(new(64, 96, 18)), 'cutout'), roots=(lambda: (lambda t: done(t, *hanging(t, 8, ('#5a4428', '#745a38'), False)))(new(64, 64, 19)), 'cutout'), pads=(lambda: (lambda t: done(t, *lily(t)))(new(32, 32, 20)), 'cutout'),
    murk=(lambda: (lambda t: done(t, *murky(t), True))(new(128, 128, 71)), 'blend'), pond=(lambda: (lambda t: done(t, *ripples(t), True))(new(96, 96, 21)), 'blend'), flow=(lambda: (lambda t: done(t, *flowing(t), True))(new(48, 96, 22)), 'blend'), fall=(lambda: (lambda t: done(t, *falling(t), True))(new(64, 128, 23)), 'blend'), fall2=(lambda: (lambda t: (lambda c, a: done(t, c, np.clip(a - .28, 0, 1), True))(*falling(t)))(new(64, 128, 24)), 'blend'), mist=(lambda: (lambda t: done(t, *puff(t), True))(new(48, 48, 25)), 'blend'), shaft=(lambda: (lambda t: done(t, *beam(t), True))(new(64, 64, 26)), 'blend'),
    stone=(lambda: (lambda t: done(t, stone_(t)))(new(64, 64, 27)), 'opaque'), carved=(lambda: (lambda t: done(t, carved(t)))(new(64, 64, 28)), 'opaque'), cap=(lambda: (lambda t: done(t, cap(t, '#b8482c', '#d88c4c')))(new(64, 32, 29)), 'opaque'), cap2=(lambda: (lambda t: done(t, cap(t, '#7c5ca0', '#b898c8')))(new(64, 32, 30)), 'opaque'), shelf=(lambda: (lambda t: done(t, cap(t, '#a8743c', '#e8cc94')))(new(64, 32, 31)), 'opaque'), gills=(lambda: (lambda t: done(t, gills(t)))(new(48, 32, 32)), 'opaque'),
    awning=(lambda: (lambda t: done(t, cloth(t, '#b03c2c', '#ecdcb4')))(new(64, 32, 33)), 'opaque'), rope=(lambda: (lambda t: done(t, rope(t)))(new(8, 16, 34)), 'opaque'), pane=(lambda: (lambda t: done(t, pane(t)))(new(16, 16, 35)), 'opaque'), turf=(lambda: (lambda t: done(t, turf(t)))(new(128, 64, 36)), 'opaque'), facade=(lambda: (lambda t: done(t, facade(t)))(new(150, 54, 37)), 'opaque'),
    lamp_wall=(door_wall(41, 1, .1, (.28, .72)), 'opaque'), smith_wall=(door_wall(42, 2, .9, (.33, .8)), 'opaque'), fisher_wall=(door_wall(43, 3, .2, (.3, .66)), 'opaque'), baker_wall=(door_wall(44, 0, .6, (.27, .73)), 'opaque'), elder_wall=(door_wall(45, 1, .7, (.34, .66)), 'opaque'), mole_wall=(door_wall(46, 3, .8, (.3, .7)), 'opaque'), mill_wall=(door_wall(47, 0, .3, (.25, .7)), 'opaque'),
    roof_a=(roof(51, .1), 'opaque'), roof_b=(roof(52, .55), 'opaque'), roof_c=(roof(53, .85), 'opaque'))
TWO = {'bough', 'bough2', 'tuft', 'tall', 'reeds', 'fern', 'daisy', 'poppy', 'bell', 'vines', 'roots', 'pads', 'pond', 'murk', 'flow', 'fall', 'fall2', 'mist', 'shaft', 'awning', 'linen'}
OPACITY = dict(pond=.86, flow=.86, fall=.95, fall2=.95, mist=.8, shaft=.8); SCROLL = dict(murk=(1, 1), pond=(1, 1), flow=(0, 3), fall=(0, 14), fall2=(0, 9))
def make(n): return PIC[n][0]()
