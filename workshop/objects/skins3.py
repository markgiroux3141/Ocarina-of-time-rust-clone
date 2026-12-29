"""What small things are made of: metal, leather, wicker, paper, glass, food, carved wood. As in buildings/skins.py."""
import numpy as np
from buildings import skins2
from buildings.skins import SKIN, skin, tint, hsh, grain, pal_, WOOD, STONE, timber, planks
from land import noise, cells
from lib import sm, mix, ramp, hexc
METAL = dict(brass=('#2a1a08', '#6a4614', '#a87a28', '#dab450', '#fff0a8'), gold=('#4a2c06', '#96640e', '#d89e24', '#f8d050', '#fffac8'), silver=('#1c2026', '#4c545e', '#88929a', '#c0c8ca', '#ffffff'), copper=('#2a0e08', '#6c2c18', '#aa5630', '#dc8c58', '#ffdcb0'), steel=('#0e1014', '#2c3138', '#565e66', '#8e979c', '#dfe6e6'), black=('#040405', '#121316', '#24262a', '#44484c', '#80868a'), green=('#0a1a16', '#1c4038', '#3a6e5c', '#6aa088', '#b8dcc0'))
one = lambda c, q: hexc(c) * np.ones(q.U.shape + (3,))
xy = lambda q: ((q.U / q.W - .5) * 2, (q.V / q.H - .5) * 2)
edge = lambda q: np.minimum(np.minimum(q.U, q.W - q.U), np.minimum(q.V, q.H - q.V))
@skin
def metal(q, pal='brass', shine=1., beat=0., rust=0., **_):
    """polished: the room is in it, lighter and darker. beat: hammered, dents that large"""
    x = q.U / q.W; n = q.n(9, 3, 501); f = q.n(2.2, 2, 502); s = .40 + .13 * np.sin(x * 12.566 + 1 + .6 * n) + .08 * np.sin(q.V / q.H * 5 + 2); hi = np.exp(-((x - .42) / .06) ** 2) + .5 * np.exp(-((x - .72) / .035) ** 2); v = s + .05 * n + .03 * f + .30 * hi * shine - .12 * sm(1.1, .1, edge(q)); h = .15 * n
    if beat: D, i, o = cells(q.P, beat, 503); v = v + .10 * (i - .5) - .14 * sm(.10, 0, D); h = h - 1.2 * (np.linalg.norm(o, axis=-1) < .4)
    c = ramp(v, *METAL.get(pal, pal) if isinstance(pal, str) else pal); return (mix(c, ramp(.45 + .1 * f, '#1c0a05', '#4c1f0e', '#8a4420', '#bb7440'), sm(.2, 1.2, q.n(12, 3, 504)) * rust) if rust else c), h
@skin
def carved(q, pal='dark', what='panel', n=1, m=1, tone=.46, gild=None, along='v', **_):
    """wood with something cut into it: panel (n across, m down), rose, knot, leaf, sun, face"""
    A, L = (q.U, q.V) if along == 'v' else (q.V, q.U); c, h = grain(q, A, L, 0 * A, pal_(pal, 'dark'), tone); x, y = xy(q); e = edge(q)
    if what == 'panel':
        a, b = (q.U / q.W * n) % 1 * q.W / n, (q.V / q.H * m) % 1 * q.H / m; e = np.minimum(np.minimum(a, q.W / n - a), np.minimum(b, q.H / m - b)); g = min(q.W / n, q.H / m); k = np.clip(g * .11, 1.6, 4.5); r = 1 - np.exp(-((e - k * 1.2) / (.30 * k)) ** 2); f = sm(k * 1.3, k * 2.4, e); H = 1.6 * r + 1.2 * f; dk = .42 + .58 * r; lit = .10 * np.exp(-((e - k * 2.4) / (.3 * k)) ** 2)
    else:
        R = np.hypot(x * q.W, y * q.H) / min(q.W, q.H); t = np.arctan2(x * q.W, -y * q.H); fr = np.exp(-((e - 2.2) / .5) ** 2)
        if what == 'rose': p = np.abs(np.cos(t * 4)); d = np.maximum((R < .30 + .52 * p) & (R > .24), R < .17) * 1.; d = np.where((np.abs(np.sin(t * 4)) < .10) & (R > .3) & (R < .8), 0, d)
        elif what == 'sun': d = ((R < .36) | ((R > .44) & (R < .62 + .30 * (np.abs(((t / 6.283 * 12) % 1) - .5) < .26)) & (np.abs(((t / 6.283 * 12) % 1) - .5) < .30 - .22 * (R - .44) / .5))) * 1.
        elif what == 'knot':
            a, b, w = (q.U, y, q.H) if q.W > q.H else (q.V, x, q.W); p = a / max(w, 1) * 3.3; s1, s2 = np.sin(p) * .58, -np.sin(p) * .58; d1, d2 = np.abs(b - s1), np.abs(b - s2); ov = np.cos(p * .5) > 0; d = np.maximum((d1 < .20) * (1 - .9 * ((d2 < .30) & ov & (d2 > .2))), (d2 < .20) * (1 - .9 * ((d1 < .30) & ~ov & (d1 > .2)))) * 1.
        elif what == 'leaf': a, b = (q.U, y) if q.W > q.H else (q.V, x); p = a / 9.; s = b - .28 * np.sin(p); u = (p / np.pi) % 1 - .5; sd = np.where(np.floor(p / np.pi) % 2 > 0, 1, -1); d = np.maximum(np.abs(s) < .09, ((u / .40) ** 2 + ((s * sd - .42) / .30) ** 2 < 1) & (np.abs(u - .25 * (s * sd - .42)) > .035)) * 1.
        else:       # a face, not a kind one
            d = np.ones(x.shape) * (x ** 2 / .62 + (y + .05) ** 2 / .80 < 1); d = np.where(((np.abs(np.abs(x) - .32) / .17) ** 2 + ((y + .22 - .25 * (np.abs(x) - .32)) / .10) ** 2 < 1) | ((np.abs(x) < .46) & (np.abs(y - .42 + .35 * x ** 2) < .10 * (1 + .5 * np.sign(np.sin(x * 26)))) ) | ((np.abs(x) < .10 * (y + .1) / .25) & (y > -.05) & (y < .15)), 0, d)
        from scipy.ndimage import gaussian_filter
        s = gaussian_filter(d, 1.6); H = 2.6 * s - 1.2 * fr; r = 1 - fr; dk = (.50 + .50 * s) * (1 - .4 * fr); lit = .06 * s; f = s
        if gild: c = mix(c, SKIN['metal'](q, gild)[0], sm(.35, .7, s))
    en = sm(1.0, .2, e); return (c + (lit * .8)[..., None]) * (dk * (1 - .25 * en))[..., None], h * .6 + H
@skin
def leather(q, col='#6a3a22', seam=True, **_):
    D, i, o = cells(q.P, 4.2, 511); n = q.n(26, 3, 512); w = sm(.0, 1.4, q.n(12, 3, 513)); e = edge(q); s = sm(.7, .2, np.abs(e - 2.6)) * (np.sin((q.U + q.V) * 2.6) > -.2) * seam; c = hexc(col) * (.80 + .16 * n + .20 * w - .22 * sm(.08, 0, D) + .10 * (i - .5))[..., None]; return mix(c, c * 1.5 + .06, s * .7) * (1 - .3 * sm(1.4, .1, e))[..., None], .7 * sm(0, .1, D) + .5 * n - .8 * s
@skin
def spine(q, col='#6a2420', trim='#d8b050', bands=2, **_):
    """a book's back"""
    x, y = xy(q); r = np.sqrt(np.clip(1 - x ** 2 * .75, 0, 1)); y = q.V / q.H; b = np.min([np.abs(y - p) for p in ((.13, .87) if bands < 3 else (.12, .32, .68, .88))], 0); g = sm(.030, .016, b); t = (np.abs(y - .5) < .10) & (np.abs(x) < .55) & (hsh(np.array(q.seed), 4.) > .4) & (np.abs((y * 60) % 1 - .5) < .3); c = hexc(col) * (.42 + .62 * r + .08 * q.n(3, 2, 521) + .08 * q.n(14, 2, 522))[..., None]; return mix(c, hexc(trim) * (.45 + .6 * r)[..., None], np.maximum(g, t * .8)), 1.2 * r + .8 * g
@skin
def pages(q, **_): return ramp(.62 + .16 * q.m(60, .8, 2, 531) + .05 * q.n(9) if q.W > q.H else .62 + .16 * q.m(.8, 60, 2, 531), '#6a5836', '#a8946a', '#d6c69c', '#f2e8c8'), 0 * q.U
@skin
def page(q, what='text', **_):
    """paper with something on it: text, map, music, stars, plan, none"""
    x, y = xy(q); e = edge(q); n = q.n(22, 3, 541); c = ramp(.70 + .07 * n + .03 * q.n(3) - .20 * sm(.10 * min(q.W, q.H), 0, e + 1.2 * n), '#5c4422', '#a08850', '#dcc894', '#f6ecca'); ink = np.zeros(x.shape); red = np.zeros(x.shape); m = sm(.05, .13, np.minimum(1 - np.abs(x), 1 - np.abs(y)) - .06)
    if what == 'text': l = q.V / 1.9; i = np.floor(l); ink = (np.abs(l - i - .5) < .17) * (noise(np.stack([q.U / 1.3, i * 5.3, 0 * x], -1), 1., 2, 542) > -.35) * (x < .55 + .5 * hsh(i, 3. + q.seed % 7)); red = ((np.abs(x + .66) < .14) & (np.abs(y + .70) < .12)) * 1.
    if what == 'map': f = noise(np.stack([q.U, q.V, 0 * x + q.seed], -1), .42 * min(q.W, q.H), 4, 543); ink = np.maximum(sm(.07, .02, np.abs(f)), (np.sin(q.V * 1.7) > .3) * sm(.0, -.05, f) * sm(-.35, -.05, f) * .5); red = np.maximum((np.abs(np.abs(x - .30) - np.abs(y - .18)) < .03) & (np.abs(x - .3) < .12), (np.abs(y - .18 - .3 * np.sin((x + .6) * 3) + .3 * np.sin(2.7)) < .022) & (x < .22) & (x > -.6) & (np.sin(q.U * 2.2) > 0)) * 1.
    if what == 'music': l = (q.V / q.H * 5) % 1; ink = np.maximum((np.abs((l * 9) % 1 - .5) < .10) * (l > .25) * (l < .8), (np.hypot((q.U / 2.8) % 1 - .5, (l - .3 - .45 * hsh(np.floor(q.U / 2.8) + 9 * np.floor(q.V / q.H * 5), 2.)) * q.H / 5 / 1.8) < .42)) * 1.
    if what == 'stars': r = np.hypot(x, y); ink = np.maximum(np.min([np.abs(r - k) for k in (.85, .6, .32)], 0) < .012, (np.abs(np.sin(np.arctan2(y, x) * 6)) < .02) & (r < .85) & (r > .32)) * 1.; D, i, o = cells(np.stack([q.U, q.V, 0 * x], -1), .16 * q.W, 544); red = (np.linalg.norm(o, axis=-1) < .13) * (i > .5) * (r < .85)
    if what == 'plan': ink = np.maximum(np.min([np.abs(np.maximum(np.abs(x - a) / w, np.abs(y - b) / h) - 1) * min(w, h) for a, b, w, h in ((0, 0, .7, .6), (-.35, -.3, .3, .28), (.4, .1, .28, .45))], 0) < .014, np.abs(np.hypot(x, y - .1) - .2) < .012) * 1.
    return mix(mix(c, one('#2a1c10', q), ink * m * .8), one('#a02c1c', q), red * m * .85), .3 * n
@skin
def picture(q, what='hills', **_):
    """a painting, in oils"""
    x, y = xy(q); n = noise(np.stack([q.U / 2.6, q.V / 1.6, 0 * x + q.seed], -1), 1., 3, 551); N = lambda f, s: noise(np.stack([x * f, 0 * x + s, 0 * x + q.seed * .1], -1), 1., 3, 552); R = lambda v, *c: ramp(v + .035 * n, *c)
    if what in ('hills', 'sea', 'moon', 'castle'):
        c = R((y + 1) / 1.5, *(('#2a5c94', '#7cb0c8', '#f0dca8') if what in ('hills', 'castle') else ('#8c4028', '#e09848', '#f8e0a0') if what == 'sea' else ('#080c1c', '#1c2a4c', '#4a5c80')))
        if what == 'moon': c = mix(c, one('#f4ecc8', q), sm(.24, .21, np.hypot((x - .3) * q.W / q.H, y + .45)))
        for k, (o, a, cs) in enumerate(((-.05, .32, ('#5c7c94', '#90a8a8')), (.22, .24, ('#3a6048', '#749058')), (.55, .20, ('#24401c', '#5c7830')))): z = o + a * N(1.6 + k, k * 3.); f = sm(-.01, .02, y - z); cs = ('#060810', '#1c2030') if what == 'moon' else cs; c = mix(c, R(.7 - (y - z) * .9, *cs), f) if what != 'sea' else c
        if what == 'castle': t = np.max([(np.abs(x - a) < w) & (y > -h) & (y < .3) for a, w, h in ((0, .16, .25), (-.24, .07, .42), (.24, .07, .42), (0, .06, .6))], 0) | np.max([(np.abs(x - a) < (y + h + .22) * .5) & (y > -h - .22) & (y < -h) for a, h in ((-.24, .42), (.24, .42), (0, .6))], 0); c = mix(c, R(.5 - .5 * x, '#48424c', '#c8bca8'), t * 1.)
        if what == 'sea': w = sm(.0, .02, y - .15); c = mix(c, R(.5 + .4 * np.sin(y * 60 + 4 * N(3, 1.)) * .5 - .3 * y, '#1c3448', '#4c7884', '#d8c090'), w); s = ((np.abs(x + .05) < (y + .62) * .42) & (y > -.6) & (y < .06)); h = (np.abs(y - .20) < .09) & (np.abs(x) < .40 - (y - .1) * .6); c = mix(mix(c, R(.6 + .4 * x, '#a89878', '#f8f0d8'), s * 1.), one('#3a1c10', q), h * 1.)
        if what == 'moon': t = (np.abs(x + .45 - .06 * np.sin(y * 5)) < .035 * (1.6 - y)) & (y > -.35); c = mix(c, one('#04050a', q), np.maximum(t, (np.abs(np.abs(x + .45) - .5 * (-.1 - y)) < .02) & (y < -.1) & (y > -.5)) * 1.)
    else:       # somebody. 'gone': he has no face any more
        c = R(.55 - .4 * np.hypot(x, y), '#0c0a08', '#3a2c1c', '#6c5430'); b = ((x / .78) ** 2 + ((y - 1.05) / .72) ** 2 < 1); c = mix(c, R(.6 - .5 * x, '#1c0c10', '#5c2028', '#8c3c3c') if what == 'lady' else R(.6 - .5 * x, '#0a0c14', '#24304c', '#48587c'), b * 1.); hr = ((x / .40) ** 2 + ((y + .20) / .52) ** 2 < 1); c = mix(c, R(.5 - .4 * x, '#140a06', '#4c2c14', '#84542c') if what != 'gone' else R(.4, '#0a0a0a', '#3a3a38'), hr * 1.); f = ((x / .27) ** 2 + ((y + .12) / .38) ** 2 < 1); c = mix(c, R(.65 - .55 * x, '#7c4a30', '#d09c74', '#f4d4ac') if what != 'gone' else R(.5 - .6 * x + .4 * noise(np.stack([x * 5, y * 1.4, 0 * x], -1), 1., 3, 553), '#141210', '#6c665c', '#c0b8a8'), f * 1.)
        if what != 'gone': c = mix(c, one('#1c100a', q), ((np.hypot((np.abs(x) - .11) / 1.6, y + .16) < .026) | ((np.abs(x) < .09) & (np.abs(y - .10 + x * x * 2) < .016)) | ((np.abs(np.abs(x) - .11) < .07) & (np.abs(y + .24) < .014))) * 1.); c = mix(c, one('#c89878', q), ((np.abs(x - .01) < .022) & (np.abs(y + .04) < .09)) * .6)
    return c * (.92 + .04 * n - .25 * sm(.10, 0, np.minimum(1 - np.abs(x), 1 - np.abs(y))))[..., None], .22 * n
@skin
def wicker(q, pal=('#1c1006', '#4c3014', '#8a6230', '#c09450', '#ecc886'), r=2.6, st=6., **_):
    i = np.floor(q.V / r); x = q.U / st; o = np.sin(np.pi * (x + i)); y = (q.V / r - i - .5) * 2; k = np.sqrt(np.clip(1 - y ** 2, 0, 1)); return ramp(.28 + .32 * k + .17 * o * k + .06 * q.m(9, 1.2, 2, 561, i), *pal), 1.3 * k + .8 * o * k
@skin
def sacking(q, col='#a88a5c', tie=False, **_): w = .5 + .5 * np.sin(q.U * 3.2) * np.sin(q.V * 3.2); f = q.m(7, 40, 3, 571); n = q.n(24, 3, 572); return hexc(col) * (.80 + .18 * (w - .5) + .20 * f + .10 * n)[..., None], 1.8 * f + .3 * w
@skin
def straw(q, pal=('#3a2608', '#7c5a1c', '#b89038', '#e0be60', '#fcec a8'.replace(' ', '')), **_):
    """stalks every way"""
    v = np.full(q.U.shape, 0.); h = np.zeros(q.U.shape)
    for i, t in enumerate((.35, -.5, 1.2, -1.1, .1)): a, b = q.U * np.cos(t) + q.V * np.sin(t), -q.U * np.sin(t) + q.V * np.cos(t); s = noise(np.stack([a / 16, b / .75, 0 * a + i * 7 + q.seed * .01], -1), 1., 2, 581); m = s > .28 - .10 * i * 0; z = .30 + .09 * i + .25 * s; g = m & (z > h); v = np.where(g, .34 + .10 * i + .20 * (s - .3), v); h = np.where(g, z, h)
    return ramp(np.where(v > 0, v, .16) + .05 * q.n(20, 2, 582), *pal), 2.2 * h
@skin
def glass(q, col='#3a8a6a', fill=.6, glow=.0, dark=.30, **_):
    """a bottle's side: what's in it up to fill, a light on its left"""
    x, y = q.U / q.W, 1 - q.V / q.H; a = np.cos((x - .5) * 6.283) * .5 + .5; hi = np.exp(-((x - .40) / .028) ** 2) * sm(.10, .2, y) * sm(.95, .8, y) + .45 * np.exp(-((x - .63) / .05) ** 2); l = sm(.02, -.02, y - fill); c0 = hexc('#9cb4a8') * (dark + .28 * (1 - a))[..., None]; c = mix(c0, hexc(col) * (.45 + .55 * (1 - .6 * a) + .12 * q.n(6))[..., None], l * .92); c = mix(c, np.minimum(one(col, q) * 1.6 + .1, 1), np.exp(-((y - fill) / .025) ** 2) * .7); return c + hi[..., None] * .75, 0 * x, dict(glow=c * l[..., None] * glow)
@skin
def fruit(q, col='#b8281c', to='#d8a030', spots=0., **_):
    x, y = q.U / q.W, q.V / q.H; hi = np.exp(-((x - .42) / .06) ** 2 - ((y - .25) / .10) ** 2); n = q.m(3, 26, 3, 591); c = mix(one(col, q), one(to, q), sm(.1, 1.1, .5 * n + .8 * hsh(np.array(q.seed), 3.) + .4 * (y - .5))) * (1.05 - .55 * y ** 2 + .05 * n)[..., None]; D, i, o = cells(q.P, 2.4, 592); c = mix(c, c * .5, (np.linalg.norm(o, axis=-1) < .22) * spots); return c + hi[..., None] * .35, .2 * n
@skin
def crust(q, **_): n = q.n(6, 3, 601); s = sm(.35, .1, np.abs((q.U / q.W * 5 + .2 * q.n(9)) % 1 - .5) * 2) * sm(.9, .5, np.abs(q.V / q.H - .5) * 2); return mix(ramp(.52 + .14 * n - .15 * q.V / q.H, '#3a1a08', '#7c4214', '#b87430', '#dca558', '#f6dc9c'), ramp(.7 + .1 * n, '#a87838', '#e8c884', '#fdf0c8'), s * .8), 1.2 * n - s
@skin
def cheese(q, rind='#c88424', **_): D, i, o = cells(q.P, 6.5, 611, .9); p = sm(.36, .28, np.linalg.norm(o, axis=-1)) * (i > .55); n = q.n(8, 2, 612); return ramp(.66 + .08 * n - .40 * p, '#6a4008', '#b87c1c', '#e8b840', '#f8dc80'), -2.0 * p + .2 * n
@skin
def meat(q, **_): n = q.n(9, 3, 621); f = q.m(2.4, 16, 3, 622); return mix(ramp(.50 + .14 * n + .08 * f, '#280806', '#64180e', '#9c3420', '#cc6c40', '#f0b080'), ramp(.7 + .1 * n, '#a88058', '#e8c8a0', '#fcf0dc'), sm(.7, 1.0, f + .3 * n) * .7), .7 * f + .4 * n
@skin
def fish(q, col='#5c8494', **_):
    """a side of one, its head to the left, with what's round it cut out"""
    x, y = xy(q); b = (x + .16) / .80; body = np.abs(y) < .66 * np.sqrt(np.clip(1 - np.abs(b) ** 2.2, 0, 1)); tail = (x > .52) & (np.abs(y) < (x - .46) * 1.7) & (x < .98 - .16 * (1 - np.abs(y))); fin = (np.abs(x + .05) < .30) & (y < -.45) & (y > -.95 + .9 * np.abs(x + .12)); u, v = q.U / 2.4 + .5 * (np.floor(q.V / 1.7) % 2), q.V / 1.7; r = np.hypot(u % 1 - .5, v % 1 - .5); c = ramp(.36 + .42 * (y + .4) + .09 * (r < .42) * (x > -.45) + .04 * q.n(5), '#141c24', '#34505e', '#7c98a0', '#c8d4cc', '#f8f8ec') * (hexc(col) * 1.9 * .5 + .5); g = np.abs(np.hypot(x + .95, y) - .50) < .025; c = np.where(((np.hypot((x + .72) * q.W / q.H, y + .14) < .16))[..., None], one('#f0e4a0', q), c); c = np.where((g | (np.hypot((x + .72) * q.W / q.H, y + .14) < .08))[..., None], one('#0c0c10', q), c); return c * .62, 0 * x, dict(a=(body | tail | fin) * 1.)
@skin
def quilt(q, cols=('#7a2a2c', '#c8a868', '#2c5058', '#8a5a34', '#5a6a3c'), size=9., **_):
    """squares of whatever cloth was left"""
    a, b = q.U / size, q.V / size; i, j = np.floor(a), np.floor(b); f = i * 13.7 + j * 71.3; C = np.array([hexc(c) for c in cols]); k = (hsh(f, 2. + q.seed % 5) * len(cols)).astype(int) % len(cols); x, y = a - i - .5, b - j - .5; z = hsh(f, 5.); d = np.where(z < .3, np.abs((x * 5) % 1 - .5) < .2, np.where(z < .55, np.hypot((x * 3) % 1 - .5, (y * 3) % 1 - .5) < .22, np.where(z < .75, np.abs(np.abs(x) + np.abs(y) - .28) < .06, False))); c = C[k]; c = np.where(d[..., None], c * .4 + C[(k + 2) % len(cols)] * .6, c); e = np.minimum(.5 - np.abs(x), .5 - np.abs(y)) * size; st = (np.abs(e - 1.) < .22) * (np.sin((q.U + q.V) * 4) > 0); n = q.n(12, 3, 631); return mix(c * (.88 + .10 * n)[..., None] * (.62 + .38 * sm(0, 1.3, e))[..., None], one('#f0e4c4', q), st * .55), 2.0 * sm(0, 3.2, e) + .5 * n
@skin
def brocade(q, cols=('#6e1e24', '#a8443a', '#d8b058'), size=11., **_):
    """cloth for good chairs"""
    a, b = q.U / size, q.V / (size * 1.35); o = np.floor(a) % 2 * .5; x, y = (a % 1 - .5) * 2, ((b + o) % 1 - .5) * 2; r = np.abs(x) ** 1.5 + np.abs(y) ** 1.3; t = np.arctan2(x, y); m = (np.hypot(x, y * 1.1) < .40 + .16 * np.cos(5 * t)) ; l = np.abs(r - .94) < .07; w = .5 + .5 * np.sin(q.U * 3.5) * np.sin(q.V * 3.5); n = q.n(18, 3, 641); c = np.where(m[..., None], hexc(cols[1]), hexc(cols[0])); c = np.where((l | (np.hypot(x, y) < .13))[..., None], hexc(cols[2]), c); return c * (.86 + .10 * w + .12 * n)[..., None], .5 * w + .8 * n + .4 * m
@skin
def velvet(q, col='#6e1c28', **_): n = q.n(16, 3, 651); x, y = xy(q); r = np.maximum(np.abs(x), np.abs(y)); return hexc(col) * (.80 + .26 * n + .40 * sm(.70, .96, r) + .05 * q.n(2.))[..., None], 1.2 * n
@skin
def looking(q, crack=0., tone='#a8c4cc', **_):
    """a mirror: it has a window in it that isn't there"""
    x, y = xy(q); s = .5 + .5 * np.sin((x * .8 + y) * 4.2 + .4); c = hexc(tone) * (.34 + .34 * s ** 3 + .22 * (1 - q.V / q.H))[..., None]; c = c + (np.exp(-((x + y * .55 + .30) / .07) ** 2) + .6 * np.exp(-((x + y * .55 + .06) / .03) ** 2))[..., None] * .42; h = 0 * x
    if crack: D, i, o = cells(np.stack([q.U, q.V, 0 * x], -1), crack, 661); l = sm(.03, .008, D); c = c * (1 + .5 * (i - .5))[..., None]; c = mix(c, one('#0a0c10', q), l); f = ((x / .34) ** 2 + ((y + .05) / .40) ** 2 < 1); e = np.hypot((np.abs(x) - .13) / 1.1, y + .14) < .06; m = (np.abs(x) < .15) & (np.abs(y - .15) < .07 - .1 * np.abs(x)); c = mix(c, c * .40, f * .8); c = mix(c, one('#050608', q), (e | m) * .85)
    return c, h
@skin
def keys(q, n=None, **_):
    n = n or round(q.W / 2.2); a = q.U / q.W * n; i = np.floor(a); x = a - i; y = q.V / q.H; c = ramp(.75 + .1 * y, '#5c4c30', '#d8ccb0', '#fcf8ea') * (.25 + .75 * sm(0, .10, np.minimum(x, 1 - x)))[..., None]; k = np.isin(i % 7, (0, 1, 3, 4, 5)) ; b = np.where(np.isin((i) % 7, (0, 1, 3, 4, 5)), x > .66, False) | np.where(np.isin((i - 1) % 7, (0, 1, 3, 4, 5)), x < .34, False); b = b & (y < .60); return np.where(b[..., None], ramp(.4 - .3 * y, '#060506', '#2c2828'), c), b * 2.
@skin
def squares(q, n=8, cols=('#e0c890', '#4a2814'), **_): x, y = xy(q); m = np.maximum(np.abs(x), np.abs(y)) < .86; i = np.floor((x / .86 + 1) / 2 * n) + np.floor((y / .86 + 1) / 2 * n); c, h = grain(q, q.U, q.V, 0 * x, pal_('dark'), .5); g = c.mean(-1) / .25; return np.where(m[..., None], np.where((i % 2 == 0)[..., None], hexc(cols[0]), hexc(cols[1])) * np.clip(.6 + .35 * g, .5, 1.2)[..., None], c), 0 * x
@skin
def rings(q, cols=('#f0e4c4', '#a82820'), n=5, **_): x, y = xy(q); r = np.hypot(x, y); i = np.floor(r * n); c, h = SKIN['straw'](q); g = c.mean(-1) / .5; k = np.where((i % 2 == 0)[..., None], hexc(cols[1]), hexc(cols[0])); k = np.where((r < .10)[..., None], hexc('#e8c040'), k); return np.where((r < .97)[..., None], k * np.clip(.45 + .55 * g, .4, 1.15)[..., None], c), h
@skin
def world_(q, **_):
    """a globe: land, sea, lines, and monsters where nobody's been"""
    n = noise(q.P - q.at, 7.5, 4, 681); l = sm(-.02, .05, n - .12); c = mix(ramp(.5 + .15 * n, '#1c4450', '#3a7880', '#78b0a8'), ramp(.45 + .3 * n, '#6a4c1c', '#b49048', '#e4d090'), l); g = np.minimum(np.abs((q.U / q.W * 12) % 1 - .5), np.abs((q.V / q.H * 7) % 1 - .5)); c = mix(c, c * .6, sm(.035, .01, .5 - np.maximum(np.abs((q.U / q.W * 12) % 1 - .5), np.abs((q.V / q.H * 7) % 1 - .5)))); c = mix(c, one('#2c1c0c', q), sm(.05, .02, np.abs(n - .12)) * .7); x = q.U / q.W; return c * (.72 + .28 * np.cos((x - .5) * 6.283) + .10)[..., None] + (np.exp(-((x - .42) / .04) ** 2 - ((q.V / q.H - .3) / .08) ** 2) * .4)[..., None], .4 * l
@skin
def glazed(q, col='#2c5890', size=15., **_):
    """tiles for a stove"""
    a, b = q.U / size, q.V / size; x, y = (a % 1 - .5) * 2, (b % 1 - .5) * 2; i = np.floor(a) + 31 * np.floor(b); r = np.hypot(x, y); t = np.arctan2(x, y); m = (np.abs(r - .30 - .22 * np.cos(4 * t)) < .09) | (r < .12) | (np.hypot(np.abs(x) - 1, np.abs(y) - 1) < .42) & (np.hypot(np.abs(x) - 1, np.abs(y) - 1) > .27); e = np.minimum(1 - np.abs(x), 1 - np.abs(y)) * size / 2; c = mix(ramp(.78 + .08 * q.n(20) + .10 * (hsh(i, 2.) - .5), '#6c7470', '#ccd0c4', '#f8f8ee'), one(col, q), m * .85); hi = np.exp(-((x + .5) / .18) ** 2 - ((y + .55) / .14) ** 2); return c * (.35 + .65 * sm(.1, .8, e))[..., None] + hi[..., None] * .25, 1.8 * sm(0, 1.4, e)
@skin
def strings(q, n=14, col='#e8d8a8', **_): x = q.U / q.W * n; return one(col, q) * (.7 + .3 * hsh(np.floor(x), 2.))[..., None], 0 * x, dict(a=(np.abs(x % 1 - .5) * q.W / n < .42) * 1.)
@skin
def bars(q, gap=5., r=.8, col='#2c2e30', dome=False, **_): x = np.abs((q.U / gap) % 1 - .5) * gap; h = np.abs(q.V - np.round(q.V / (q.H / 3)) * q.H / 3); m = (x < r) | (h < r); return one(col, q) * (1.4 - .5 * x / r)[..., None].clip(.5, 2), 0 * x, dict(a=m * 1.)
@skin
def comb(q, **_): u, v = q.U / 5, q.V / 4.3; o = np.floor(v) % 2 * .5; r = np.hypot((u + o) % 1 - .5, v % 1 - .5); return ramp(.75 - .7 * sm(.42, .30, r) + .05 * q.n(9), '#2c1404', '#a05c10', '#e8a428', '#fce080'), 1.8 * sm(.3, .45, r)
@skin
def soil(q, **_): c, h = SKIN['soil_'](q); return c * .9, h
@skin
def leaf(q, pal=('#0c1c0a', '#1e4018', '#3a6826', '#649038', '#a4bc60'), **_): x, y = xy(q); y0 = q.V / q.H; w = np.sin(np.pi * np.clip(1 - y0, 0, 1) ** .75); v = .52 - .15 * np.abs(x) - .28 * sm(.09, 0, np.abs(x)) - .12 * sm(.75, 1, np.sin((y0 * 8 + np.abs(x) * 1.3) * 6.283)) + .08 * (x > 0); return ramp(v, *pal), 0 * x, dict(a=(np.abs(x) < w * .95) * 1.)
@skin
def bloom(q, col='#d84868', eye='#f0d048', n=6, **_): x, y = xy(q); r = np.hypot(x, y); t = np.arctan2(x, y); k = np.abs(np.cos(t * n / 2)); a = r < .42 + .55 * k ** .6; c = hexc(col) * (.55 + .60 * r + .15 * k)[..., None]; c = np.where((r < .24)[..., None], hexc(eye) * (1.1 - r)[..., None], c); return c, 0 * x, dict(a=a * 1.)
@skin
def candlewax(q, **_): n = q.m(4, 14, 3, 701); return ramp(.68 + .10 * n - .18 * q.V / q.H, '#7c6438', '#d0b880', '#f4e8c4', '#fffcec'), 1.2 * n, dict(glow=np.exp(-q.V / 5)[..., None] * hexc('#c86c20') * .45)
@skin
def jelly(q, pal=('#1c1448', '#4c3ca0', '#a078d8', '#f0c8f8'), k=.7, **_): y = q.V / q.H; r = np.abs(np.sin(q.U / q.W * 25)); c = ramp(.30 + .45 * y + .16 * r + .1 * q.n(6), *pal); return c * .5, r, dict(glow=c * k)
@skin
def paperlamp(q, col='#f8a848', **_): y = q.V / q.H; r = np.abs((q.V / 4.) % 1 - .5) * 2; g = np.exp(-((y - .55) / .38) ** 2) * (.72 + .28 * r); c = hexc(col) * np.stack([1 + 0 * g, .6 + .5 * g, .35 + .8 * g], -1); return c * .3, r, dict(glow=c * g[..., None] * .85)
@skin
def sigil(q, col='#a02018', glow=.5, base='slabstone', pal='tomb', **_):
    """drawn on a floor by somebody who should have known better"""
    c, h = SKIN[base](q, pal=pal)[:2]; x, y = xy(q); r = np.hypot(x, y); t = np.arctan2(x, y); d = np.min([np.abs(r - k) for k in (.94, .74, .30)], 0) * .5; s = np.min([np.abs(x * np.cos(a) + y * np.sin(a) - .74 * np.cos(np.pi * .4)) for a in np.arange(5) * 6.2832 / 5 + 1.5708], 0); d = np.where(r < .74, np.minimum(d, s * .8), d); g = (np.abs((t / 6.2832 * 20) % 1 - .5) < .3) & (np.abs(r - .84) < .055) & (np.sin(t * 57 + r * 60) > -.1); k = np.maximum(sm(.017, .008, d), g * .9); return mix(c, one(col, q) * .8, k), h, dict(glow=(hexc(col) * k[..., None]) * glow)
@skin
def dollface(q, **_):
    """porcelain, with a crack"""
    x = (q.U / q.W - .5) * 6.283; y = q.V / q.H; c = ramp(.80 - .25 * np.abs(x) / 3.14 + .03 * q.n(5), '#6c5c50', '#d8c8b4', '#fff4e4'); f = np.abs(x) < 1.3; ex = np.abs(np.abs(x) - .52); c = mix(c, one('#d87868', q), np.exp(-((np.abs(x) - .82) / .22) ** 2 - ((y - .62) / .07) ** 2) * .5); e = (ex / .22) ** 2 + ((y - .46) / .075) ** 2 < 1; c = np.where(e[..., None], one('#080608', q), c); c = np.where(((np.hypot(ex / .22, (y - .46) / .075) < .35))[..., None], one('#a8d0d8', q), c); c = np.where(((np.abs(x) < .20) & (np.abs(y - .745) < .022 * (1.2 - np.abs(x) * 3)))[..., None], one('#981c1c', q), c); D, i, o = cells(np.stack([x, y * 5, 0 * x], -1), .9, 711); return c * (1 - .7 * sm(.03, .01, D) * (x > .2) * f)[..., None], 0 * x
@skin
def dots(q, col='#a02c20', dot='#f4e8cc', size=8., **_):
    """a small toadstool's hat"""
    n = q.n(30, 3, 721); c = hexc(col) * (1.02 + .10 * n - .30 * (q.V / q.H) ** 3 + .06 * q.n(4))[..., None]; D, i, o = cells(q.P, size, 722, .8); r = np.linalg.norm(o, axis=-1); a = sm(.05, -.03, r - .16 - .16 * i) * (i > .25); return mix(c * (1 - .25 * sm(.12, 0, r - .16 - .16 * i) * (i > .25))[..., None], one(dot, q), a), .3 * n + 1.8 * a
@skin
def sheen(q, **_): x, y = xy(q); m = (np.abs(x + y * .9 + .25) < .10) | (np.abs(x + y * .9 - .02) < .035); return one('#d8e4e8', q), 0 * x, dict(a=m * 1.)
@skin
def fishskin(q, col='#4c98a4', **_): u, v = q.U / 4.6, q.V / 3.4; o = np.floor(v) % 2 * .5; x, y = (u + o) % 1 - .5, v % 1; r = np.hypot(x, (y - .1) * .75); hue = .5 + .5 * np.cos(6.283 * (q.n(30, 2, 731)[..., None] * .5 + np.array([0, .3, .6]))); return hexc(col) * (.55 + .75 * sm(.62, .2, r) - .25 * sm(.10, 0, np.abs(r - .56)))[..., None] * (.8 + .35 * hue), 1.5 * sm(.6, .1, r)
@skin
def ghostfire(q, **_): c, h, e = SKIN['flame'](q); g = e['glow']; l = g.max(-1); return c * 0, h, dict(a=e['a'], glow=ramp(l, '#041c0c', '#0c6c34', '#48d878', '#e8ffd0'))
@skin
def fireflies(q, **_):
    c, h, e = SKIN['glass'](q, col='#4c6c3c', fill=.0, dark=.16); D, i, o = cells(np.stack([q.U, q.V, 0 * q.U], -1), 4.6, 741); r = np.linalg.norm(o[..., :2], axis=-1); g = np.where(i > .45, np.exp(-(r / .10) ** 2) + .35 * np.exp(-(r / .28) ** 2), 0); return c * .8, h, dict(glow=g[..., None] * np.array([.95, 1.1, .35]) + np.exp(-((q.V / q.H - .6) / .3) ** 2)[..., None] * np.array([.10, .14, .03]))
@skin
def sunball(q, **_): n = q.n(4, 3, 751); c = ramp(.6 + .22 * n, '#c84808', '#f09018', '#ffd040', '#fff8c0'); return c * .2, .3 * n, dict(glow=c)
@skin
def mistball(q, **_):
    P = q.P + np.stack([q.n(9, 3, s) for s in (761, 762, 763)], -1) * 4; n = noise(P, 6, 3, 764); x, y = q.U / q.W, q.V / q.H; c = ramp(.42 + .34 * n, '#140c34', '#4c2c8c', '#9c70d0', '#e8d0ff'); hi = np.exp(-((x - .42) / .04) ** 2 - ((y - .28) / .09) ** 2); return c * .35 + hi[..., None] * .8, 0 * x, dict(glow=c * .75)
@skin
def tapestry(q, **_):
    """a white hind under a tree, woven"""
    a, b = np.floor(q.U / .9) * .9, np.floor(q.V / .9) * .9; x, y = (a / q.W - .5) * 2, (b / q.H - .5) * 2; N = lambda s, k: noise(np.stack([a / s, b / s, 0 * a + k], -1), 1., 2, 771); c = one('#1c3040', q) * (1 + .12 * N(4, 1.))[..., None]; f = (hsh(np.floor(a / 5.4) + 17 * np.floor(b / 5.4), 3.) > .62) & (np.hypot((a / 5.4) % 1 - .5, (b / 5.4) % 1 - .5) < .24); c = np.where(f[..., None], np.where((hsh(np.floor(a / 5.4) + 17 * np.floor(b / 5.4), 5.) > .5)[..., None], hexc('#c85c4c'), hexc('#d8c078')), c); g = y > .52 + .05 * np.sin(x * 9); c = np.where(g[..., None], hexc('#3c5a2c') * (1 + .2 * N(3, 2.))[..., None], c)
    tr = (np.abs(x + .05 * np.sin(y * 6)) < .06 + .05 * np.clip(y, 0, 1)) & (y > -.4) & (y < .6); c = np.where(tr[..., None], hexc('#6c4824'), c); cr = np.min([np.hypot((x - p) / 1., (y - r) / .8) - s for p, r, s in ((0, -.62, .30), (-.34, -.42, .26), (.34, -.42, .26))], 0) + .05 * N(3, 3.) < 0; c = np.where(cr[..., None], hexc('#4c7034') * (1 + .28 * N(2.4, 4.))[..., None], c); ap = cr & (hsh(np.floor(a / 6) + 31 * np.floor(b / 6), 7.) > .72) & (np.hypot((a / 6) % 1 - .5, (b / 6) % 1 - .5) < .32); c = np.where(ap[..., None], hexc('#d89c30'), c)
    X = x + .40; h = ((X / .27) ** 2 + ((y - .22) / .11) ** 2 < 1) | (np.min([np.abs(X - p) for p in (-.2, -.13, .13, .2)], 0) < .022) & (y > .2) & (y < .58) | (np.abs((X - .24) - (.22 - y) * .35) < .055) & (y > -.08) & (y < .22) | (((X - .36) / .12) ** 2 + ((y + .08) / .045) ** 2 < 1) | (np.abs(np.abs(X - .29) - .05) < .012) & (y < -.1) & (y > -.18); X2 = .42 - x; c = np.where(h[..., None], hexc('#f0e8d4'), c); u = ((X2 / .24) ** 2 + ((y - .28) / .10) ** 2 < 1) | (np.min([np.abs(X2 - p) for p in (-.17, -.1, .1, .17)], 0) < .02) & (y > .25) & (y < .60) | (np.abs((X2 - .22) - (.26 - y) * .3) < .05) & (y > .05) & (y < .28) | (((X2 - .33) / .11) ** 2 + ((y - .04) / .045) ** 2 < 1); c = np.where(u[..., None], hexc('#b8703c'), c)
    e = np.minimum(np.minimum(a, q.W - a), np.minimum(b, q.H - b)); w = (np.floor(a / 3.6) + np.floor(b / 3.6)) % 2; c = np.where((e < 5.4)[..., None], np.where(((e > 1) & (e < 4.4))[..., None], np.where((w > 0)[..., None], hexc('#a83c30'), hexc('#d8b060')), hexc('#5c1c20')), c); t = .5 + .5 * np.sin(q.U * 6.98) * np.sin(q.V * 6.98); return c * (.82 + .20 * t)[..., None], .7 * t
@skin
def stitch(q, mouth=False, **_):
    x, y = xy(q); d = np.minimum(np.abs(y) * .5 if mouth else np.abs(np.abs(x) - np.abs(y)), 9); c = SKIN['sacking'](q, col='#c0a068')[0]; m = np.maximum(d < (.10 if mouth else .16), (np.abs((x * 3.5) % 1 - .5) < .14) & (np.abs(y) < .8) if mouth else False); return one('#1c100a', q), 0 * x, dict(a=m * 1.)
@skin
def grin(q, **_):
    """cut into a pumpkin, a candle behind it"""
    x, y = (q.U / q.W - .5) * 2, q.V / q.H; e = (y > .06) & (y < .42) & (np.abs(np.abs(x) - .42) < .24 * (y - .06) / .36); n = (np.abs(x) < .09 * (y - .36) / .14) & (y > .36) & (y < .50); m0 = .60 + .10 * x ** 2 * 0 - .16 * x ** 2; m1 = .95 - .36 * x ** 2; t = (np.abs((x * 2.2) % 1 - .5) < .24); m = (y > m0 + .10 * t) & (y < m1 - .09 * (np.abs((x * 2.2 + .5) % 1 - .5) < .22)) & (np.abs(x) < .84); a = e | n | m; c = ramp(.95 - .55 * np.hypot(x, y - .5), '#5c1c04', '#a83c04', '#f09018', '#ffe070'); return c * .35, 0 * x, dict(a=a * 1., glow=c * .8)
@skin
def cabbage(q, pal=('#142c14', '#2c5428', '#548848', '#8cb46c', '#c4dc9c'), **_): x = (q.U / q.W - .5) * 2; r = np.abs(np.sin(6 * np.arctan2(x, 1.3 - q.V / q.H))); return ramp(.42 + .22 * (1 - q.V / q.H) + .08 * q.n(3) + .22 * sm(.16, 0, r), *pal), 1.2 * sm(.2, 0, r)
SKIN['leaf_'] = SKIN['cabbage']
@skin
def leaf_tuft(q, **_):
    c, h, e = SKIN['tuft'](q, pal=('#1c3c14', '#38682a', '#5c9040', '#8cb85c', '#bcd890'), n=7); return c, h, e
@skin
def net2(q, **_): a, b = (q.U + q.V) / 3.6, (q.U - q.V) / 3.6; d = np.minimum(np.abs(a - np.round(a)), np.abs(b - np.round(b))) * 3.6; return one('#5c5c40', q), 0 * a, dict(a=(d < .34) * 1.)
@skin
def cockerel(q, **_):
    x, y = (q.U / q.W - .5) * 2, (q.V / q.H - .5) * 2; X, Y = x * 2, y; b = ((X - .15) / .75) ** 2 + ((Y - .15) / .42) ** 2 < 1; n = np.abs((X - .72) + (Y + .1) * .35) < .22 * (1.1 + Y); n = n & (Y > -.62) & (Y < .2); hd = np.hypot(X - .95, Y + .60) < .19; be = (np.abs(Y + .58) < .10 * (1.42 - X) / .30) & (X > 1.05) & (X < 1.42); co = np.min([np.hypot(X - .82 - .14 * i, Y + .82) for i in range(3)], 0) < .10; wa = np.hypot(X - 1.05, Y + .36) < .09; t = np.min([np.abs(np.hypot(X + .62, (Y + .02) * 1.0) - r_) for r_ in (.36, .56, .76)], 0) < .085; t = t & (X < -.28) & (Y < .35); lg = (np.abs(np.abs(X - .16) - .14) < .045) & (Y > .5); return ramp(.5 + .1 * q.n(6), '#0c0c0e', '#24262a', '#44484c'), 0 * x, dict(a=(b | n | hd | be | co | wa | t | lg) * 1.)
@skin
def carvedstone(q, pal='grey', **_):
    """letters nobody can read any more, and an arrow"""
    c, h = SKIN['rock'](q, pal=pal, layers=.1); x, y = xy(q); l = (y + .9) * 3.2; i = np.floor(l); m = (np.abs(l - i - .5) < .26) & (noise(np.stack([q.U / .9, i * 7.7, 0 * x], -1), 1., 2, 791) > .05) & (np.abs(x) < .8) & (i < 4); a = ((np.abs(y - .70) < .07) & (np.abs(x) < .6)) | ((np.abs(y - .70) < (.75 - x) * 1.) & (x > .42) & (x < .75)); k = (m | a) * 1.; return c * (1 - .55 * k)[..., None], h * .5 - 2 * k
@skin
def coins(q, **_):
    """gold, in a heap"""
    D, i, o = cells(q.P, 2.6, 811, .9); r = np.linalg.norm(o, axis=-1); c = ramp(.30 + .45 * i + .30 * sm(.55, .1, r) - .55 * sm(.14, .02, D), '#1c0c02', '#6c4008', '#c88c18', '#f4cc48', '#fff8c0'); return c, 1.4 * sm(0, .3, D) + i
@skin
def silk(q, **_):
    """wound round something"""
    a = np.sin((q.V + 4 * np.sin(q.U / 9)) * 1.5) + np.sin((q.V * .8 - q.U * .45) * 1.1 + 2) + np.sin((q.V * .7 + q.U * .5) * 1.3); n = q.n(5, 3); return ramp(.56 + .10 * a + .10 * n, '#3c3c38', '#84847c', '#c4c4b8', '#f4f4ea'), .5 * a + .4 * n
@skin
def mould(q, **_): c, h = SKIN['velvet'](q, col='#5c5244')[:2]; n = sm(.1, .3, q.n(5, 3, 812)); return mix(c, one('#74785c', q), n * .7), h
BLOOD = ('#120604', '#2c0c08', '#4c1810', '#6c2c1c')
def _blot(q, k, freq, seed): return noise(np.stack([q.U / freq, q.V / freq, 0 * q.U + seed], -1), 1., 3, seed)
@skin
def altartop(q, **_): c, h = SKIN['slabstone'](q, pal='tomb')[:2]; x, y = xy(q); X = x * q.W / q.H; r = np.hypot(X, y); d = np.minimum(np.abs(r - .72), np.where((X < -.7), np.abs(y) + .02, 9)); g = sm(.075, .03, d); n = _blot(q, 1, 7, 821); s = np.clip(g + sm(.0, .5, n + .5 - r) * .8, 0, 1); return mix(c, ramp(.4 + .3 * n, *BLOOD), s * .8), h - 2 * g
@skin
def stainrun(q, **_): x = q.U / q.W; y = q.V / q.H; n = noise(np.stack([q.U / 1.8, 0 * x + 5, 0 * x], -1), 1., 2, 822); L = (.35 + 1.1 * n + .5 * np.sin(np.pi * x)) ; return ramp(.35 + .4 * q.n(5) + .3 * y, *BLOOD), 0 * x, dict(a=(y < L) * 1.)
@skin
def stainpool(q, **_): x, y = xy(q); n = _blot(q, 1, 9, 823); a = np.hypot(x, y) < .72 + .5 * n; return ramp(.45 + .5 * n + .3 * np.hypot(x, y), *BLOOD), 0 * x, dict(a=a * 1.)
@skin
def emberspot(q, col='#ff5020', **_): x, y = xy(q); c = ramp(1 - .5 * np.hypot(x, y) * (np.abs(x) < 9), '#a01808', '#f04818', '#ffc060'); return c * .5, 0 * x, dict(glow=c)
@skin
def eyeball(q, col='#4c8c4c', slit=False, **_):
    a = (q.U / q.W - .5) * 6.283; b = (q.V / q.H - .5) * np.pi; z = np.cos(a) * np.cos(b); t = np.arccos(np.clip(z, -1, 1)); X = np.sin(a) * np.cos(b); w = np.arctan2(X, np.sin(b)); v = sm(.10, .0, np.abs(np.sin(w * 4 + 2.4 * t + 2 * q.n(3)))) * sm(.7, 1.6, t); c = mix(one('#e8e0c8', q) * (1.02 - .16 * t)[..., None], one('#a02c20', q), v * .7); i = t < .62; c = np.where(i[..., None], hexc(col) * (.6 + .9 * t + .25 * np.sin(w * 19))[..., None], c); p = (np.abs(X) < .13 * np.sqrt(np.clip(1 - (np.sin(b) / .5) ** 2, 0, 1))) if slit else t < .27; c = np.where((p & i)[..., None], one('#040304', q), c); c = np.where((np.hypot(X + .20, np.sin(b) + .24) < .09)[..., None] & (z > 0)[..., None], 1., c); return c, 0 * a, dict(glow=c * .12)
@skin
def murk(q, **_): y = q.V / q.H; n = q.n(3, 3); s = np.exp(-((q.U / q.W - .62) / .02) ** 2); c = ramp(.62 - .34 * y + .16 * n, '#0c140c', '#24341c', '#4c6830', '#90a858') + s[..., None] * .4; return c, 0 * y, dict(glow=c * .3)
@skin
def maidenface(q, **_):
    """hammered into the iron: eyes shut, and not unkind"""
    c, h = SKIN['metal'](q, pal='black', rust=.6)[:2]; x, y = xy(q); e = np.abs(y + .22 - .16 * (1 - ((np.abs(x) - .34) / .2) ** 2)) + 9 * (np.abs(np.abs(x) - .34) > .2); n = np.abs(np.abs(x) - .07 - .05 * (y + .3)) + 9 * ((y < -.3) | (y > .26)); m = np.abs(y - .56 + .05 * np.cos(x * 9)) + 9 * (np.abs(x) > .24); r = np.abs(np.hypot(x * .8, y * .9) - .88); k = np.max([sm(.075, .02, e), sm(.05, .01, n) * .7, sm(.07, .02, m), sm(.07, .02, r)], 0); return c * (1.35 - 1.1 * k)[..., None], h - 2.2 * k
@skin
def carvedband(q, **_):
    """a row of people walking, all one way"""
    c, h = SKIN['slabstone'](q, pal='tomb')[:2]; n = max(2, round(q.W / 11)); u = (q.U / q.W * n) % 1 - .5; y = q.V / q.H; b = (np.hypot(u * 11 / 23 * 1.0, y - .26) < .068) | ((np.abs(u + .05 * (y - .5)) < .09 + .13 * (y - .33)) & (y > .33) & (y < .66)) | ((np.abs(np.abs(u) - .28 * (y - .62) - .04) < .055) & (y > .62) & (y < .86)) | ((np.abs(y - .44 + .3 * (u - .08)) < .03) & (u > 0) & (u < .33)); e = (np.abs(y - .10) < .03) | (np.abs(y - .92) < .03); k = b * 1.; return c * (.78 + .5 * k - .4 * e)[..., None], h * .4 + 1.6 * k - 1.2 * e
@skin
def tally(q, **_): x = q.U / q.W * 11; y = q.V / q.H; i = np.floor(x); f = x - i; g = i % 6; a = np.where(g < 4, np.abs(f - .5 - .12 * np.sin(i * 5)) < .15, False) & (y > .08 + .1 * np.sin(i * 3) ** 2) & (y < .95); G = np.floor(x / 6); X = (x - G * 6) / 4; a = a | ((np.abs(X - (1 - y)) < .07) & (X < 1.05) & (G < 1)); return one('#1c1814', q), 0 * x, dict(a=a * 1.)
@skin
def slit(q, **_): x, y = xy(q); w = np.sqrt(np.clip(1 - y ** 2, 0, 1)) * .62; e = np.abs(x) / np.maximum(w, .01); c = ramp(np.clip(1.1 - e, 0, 1), '#5c1410', '#c83c18', '#ffa040', '#ffe8a0'); f = np.hypot(x + .06, (y - .1) * .8) < .22; c = np.where((e > .72)[..., None], one('#8c3c34', q) * (.8 + .4 * q.n(3))[..., None], c); c = np.where((f & (e < .72))[..., None], one('#1c0604', q), c); return c * .6, 0 * x, dict(a=(e < 1) * 1., glow=c * ((e < .72) & ~f)[..., None] * .8)
@skin
def hole(q, **_):
    """boards, broken upwards"""
    x, y = xy(q); r = np.hypot(x, y); n = _blot(q, 1, 5, 824); i = np.floor(q.U / 8); f = q.U / 8 - i; e = .62 + .30 * np.sin(i * 7.3) * np.sign(y) * .6 + .2 * n; inn = (np.abs(y) < np.sqrt(np.clip(1 - x ** 2, 0, 1)) * e) & (np.abs(x) < .86); c = SKIN['planks'](q, pal='rot', wide=8.)[0]; c = np.where(inn[..., None], one('#050405', q), c); return c, 0 * x, dict(a=(np.abs(y) < np.sqrt(np.clip(1 - x ** 2, 0, 1)) * (e + .22)) * 1.)
