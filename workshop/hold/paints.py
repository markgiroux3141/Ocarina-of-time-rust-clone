"""What the Hold is made of: black rock with fire in its cracks, trodden slag, riveted plate, coal. More skins for buildings/skins.py."""
import numpy as np
import land
from land import noise, cells
from lib import sm, mix, ramp, hexc
from buildings import skins, skins2
from objects import skins3
import winding as W
SKIN = skins.SKIN; hsh = skins.hsh
skins.STONE.update(burnt=('#0c0605', '#2a1610', '#523022', '#7e5440', '#ac846a'), ash=('#1a1917', '#3e3b37', '#68635c', '#938c82', '#c2bbae'), slag=('#07070a', '#17181d', '#303139', '#50525a', '#7e8086'))
HOT = ('#3a0a02', '#a02a06', '#f07014', '#ffc040', '#fff2b0')
def skin(fine=2):
    def d(f): SKIN[f.__name__.rstrip('_')] = f; f.fine = fine; return f
    return d
def hot(v): return ramp(np.clip(v, 0, 1), '#000000', '#7a1a02', '#ee6410', '#ffc850')
@skin(1)
def crag(q, veins=.0, pal='coal', reach=520., **_):
    """the rock as the picks left it. veins: how much fire shows in its cracks; it's more the nearer the fire is"""
    c, h = SKIN['rock'](q, pal=pal, layers=.45); P = q.P; b = q.n((900, 500, 900), 3, 1201); c = mix(c, c * np.array([1.25, .92, .74]), sm(-.3, .9, b)); s = P + np.stack([q.n(90, 2, 1202), q.n(90, 2, 1203), 0 * q.U], -1) * 16
    a = np.degrees(np.arctan2(P[..., 0], -P[..., 2])); t = np.hypot(P[..., 0], P[..., 2]) * np.radians(a); u, v = t * .8 + P[..., 1] * .6, P[..., 1] * .8 - t * .6; cut = np.abs(((u / 15 + .3 * q.n(40, 2, 1204)) % 1) - .5) * 2; on = sm(.1, .7, q.n(260, 2, 1205)) ; c = c * (1 - .28 * on * sm(.25, .0, cut))[..., None]; h = h + on * 1.1 * sm(0, .5, cut)      # rows of pick marks
    low = np.exp(-np.maximum(P[..., 1], 0) / reach); w = np.abs(q.n((170, 240, 170), 4, 1206)); k = sm(.055, .0, w) * sm(.30, .75, q.n(480, 2, 1207) + veins + .7 * low - .35); edge = sm(.16, .03, w) * sm(.30, .75, q.n(480, 2, 1207) + veins + .7 * low - .35); c = mix(c, c * .45, edge * .6); return c, h - 1.6 * k, dict(glow=hot(.25 + .75 * k)[...] * k[..., None] * .95 + edge[..., None] * hexc('#5a1404') * .5)
@skin(1)
def trod(q, k=1, **_):
    """a ring's road: slag and dust trodden hard, flags along the drop, cinders swept to the wall"""
    P = q.P; r = np.hypot(P[..., 0], P[..., 2]); a = np.arctan2(P[..., 0], -P[..., 2]); s = r - W.RING[k]; t = a * W.RING[k]; n, f, g = q.n(150, 3, 1211), q.n(34, 3, 1212), q.n(6, 3, 1213)
    d = land.lay('gravel', P[..., 0] * .42, P[..., 2] * .42, n); e = land.lay('soil', P[..., 0] * .42, P[..., 2] * .42, f); c, h = land.over((d[0] * np.array([.62, .54, .50]), d[1]), (e[0] * np.array([.50, .40, .36]), e[1]), sm(-.35, .45, n + .5 * f)); c = c * (.9 + .16 * n)[..., None]
    D, i, o = cells(np.stack([t, 0 * t, s], -1), (74, 1e6, 62), 1214, .7); fl = (ramp(.44 + .18 * (i - .5) + .07 * g + .05 * f, *skins.STONE['slag']) * (.40 + .60 * sm(.02, .07, D))[..., None] * 1.12, 2.4 * sm(.01, .09, D) + .4 * g); m = np.maximum(sm(120, 60, s + 34 * n), sm(.45, .75, n + .4 * f) * .9); c, h = land.over((c, h), fl, m)
    kb = (s < 34); y = t / 88; j = np.floor(y); x = np.abs(y - j - .5) * 2; kc = ramp(.50 + .16 * (hsh(j, 3.) - .5) + .08 * g, *skins.STONE['slag']) * (.35 + .65 * sm(.99, .94, x) * sm(33, 29, s))[..., None] * 1.25; wn = sm(.5, 1.3, f + .6 * g); kc = kc * (1 - .3 * wn)[..., None]; c = np.where(kb[..., None], kc, c); h = np.where(kb, 3 * sm(.99, .93, x) * sm(34, 28, s) - wn, h)
    if k in W.RAILED:      # sleepers under the track
        z = np.abs(s - W.RAIL); y = t / 46; j = np.floor(y); x = np.abs(y - j - .5) * 46; sl = (x < 9 + 1.5 * hsh(j, 2.)) & (z < 40 + 5 * hsh(j, 4.)); wd, wh = skins.grain(q, x, z + 90 * j, j, skins.WOOD['pitch'], .50); c = np.where(sl[..., None], wd * 1.2, c * (1 - .25 * sm(58, 40, z))[..., None]); h = np.where(sl, 2 + wh, h)
    cin = sm(260, 360, s + 40 * n) * sm(.2, .9, f + .4); c = mix(c, c * .55, cin); sp = (cells(P * np.array([1., 0, 1.]), (17, 1e6, 17), 1215)[1] > .965) & (cin > .25); return c, h + .8 * cin, dict(glow=(sp * (.5 + .5 * g))[..., None].clip(0, 1) * hexc('#e0500c') * .8)
@skin(2)
def plate(q, rust=.75, wide=46., high=58., hot_=0., pal=None, **_):
    """sheets of iron riveted on"""
    c, h = SKIN['iron'](q, rust=rust); n = max(1, round(q.W / wide)); m = max(1, round(q.H / high)); w, y = q.W / n, q.H / m; j = np.floor(q.V / y); u = q.U + (j % 2) * w * .5; i = np.floor(u / w); x, z = u - i * w, q.V - j * y; dx, dz = np.minimum(x, w - x), np.minimum(z, y - z); d = np.minimum(dx, dz); f = hsh(i + 31 * j, 2.); c = c * (.78 + .44 * f)[..., None] * (.38 + .62 * sm(.2, 1.5, d))[..., None]
    p = 11.; rv = np.minimum(np.hypot(dx - 4.5, (z % p) - p / 2), np.hypot(dz - 4.5, (x % p) - p / 2)); r = sm(2.1, 1.2, rv); c = mix(c, c * 1.7 + .03, r); c = c * (1 - .35 * sm(3.4, 2.2, rv) * (1 - r))[..., None]; run = sm(.4, 1.4, q.m(3.5, 60, 3, 1221)) * sm(y, 0, z); c = mix(c, hexc('#3a1608') * (.8 + .4 * f)[..., None], run * .5 * rust); g = sm(1.6, .2, d) * hot_ * sm(-.2, .6, q.n(40, 2, 1222) + hot_ - .4)
    return c, h + 1.6 * sm(.2, 1.6, d) + 2 * r, dict(glow=hot(.8 * g) * g[..., None])
@skin(2)
def coal_(q, live=.0, **_):
    D, i, o = cells(q.P, 13., 1231, .9); D2, j, _o = cells(q.P, 6., 1232); c = ramp(.36 + .30 * (i - .5) + .25 * o[..., 1] * i + .06 * q.n(4, 2, 1233), '#040405', '#121317', '#292b31', '#50535a', '#90949a') * (.25 + .75 * sm(.01, .10, D))[..., None]; g = sm(.10, .0, D) * sm(.0, .8, live + .8 * q.n(40, 2, 1234)) if live else 0 * D; return c, 5 * D + (i - .5) * 2, dict(glow=hot(g) * .9)
@skin(2)
def oregravel(q, col='#b06a3c', **_): D, i, o = cells(q.P, 12., 1241, .9); c = ramp(.45 + .32 * (i - .5) + .25 * o[..., 1], *skins.STONE['burnt']); c = np.where((i > .62)[..., None], hexc(col) * (.7 + .8 * (i - .62) + .4 * o[..., 1:2].squeeze(-1))[..., None], c); return c * (.3 + .7 * sm(.01, .1, D))[..., None], 5 * D
@skin(2)
def bright(q, k=1., **_):
    """iron out of the fire"""
    n = q.n(9, 3, 1251); v = np.clip(.62 * k + .16 * n, 0, 1); return 0 * q.P + .02, .2 * n, dict(glow=ramp(v, *HOT))
@skin(2)
def melt_(q, **_):
    n = q.n((60, 60, 60), 3, 1261); w = np.abs(q.n(26, 3, 1262)); v = .62 + .2 * n + .25 * sm(.25, 0, w); return 0 * q.P + .02, 0 * n, dict(glow=ramp(np.clip(v, 0, 1), *HOT))
@skin(2)
def hearth(q, **_):
    """into the fire: white at the bottom, black under the arch"""
    x, y = (q.U / q.W - .5) * 2, q.V / q.H; n = q.n(16, 3, 1271); v = np.clip(1.15 * y + .16 * n - .28 * x * x + .05, 0, 1); return 0 * q.P + .01, 0 * v, dict(glow=ramp(v, '#0a0201', '#4a1004', '#c23c08', '#ff9c28', '#ffe89a'))
@skin(2)
def grille(q, gap=9., bright=1., **_):
    """a hole with bars, and a fire somewhere behind it"""
    x = np.abs((q.U / gap) % 1 - .5) * gap; y = np.abs(((q.V + gap) / (gap * 2.4)) % 1 - .5) * gap * 2.4; b = np.maximum(sm(gap * .5 - 1.6, gap * .5 - .9, x), sm(gap * 1.2 - 1.5, gap * 1.2 - .8, y)); X, Y = (q.U / q.W - .5) * 2, q.V / q.H; v = np.clip(.40 + .42 * Y - .20 * X * X + .10 * q.n(14, 2, 1281), 0, 1) * bright; c, h = SKIN['iron'](q, rust=.6)[:2]; return c * .7 * b[..., None], 2 * b, dict(glow=ramp(v, '#140402', '#7a1e06', '#e86a14', '#ffb440') * (1 - b)[..., None])
@skin(3)
def coalbasket(q, bars=8., **_):
    """an iron basket with coals burning in it: white-hot at the bottom, a dull red at the top"""
    Y = q.V / q.H; x = np.abs((q.U / q.W * bars) % 1 - .5) * 2; b = np.maximum(sm(.62, .74, x), np.maximum(sm(.055, .035, np.abs(Y - .5)), np.maximum(sm(.07, .04, Y), sm(.93, .96, Y)))); D, i, o = cells(q.P, 5., 1295); v = np.clip(.30 + .55 * Y + .30 * (i - .5) * sm(.3, .7, Y) + .08 * q.n(9, 2, 1296), 0, 1); c, h = SKIN['iron'](q, rust=.7)[:2]
    return c * .6 * b[..., None], 2 * b, dict(glow=ramp(v, '#1c0502', '#8c2408', '#f0701a', '#ffc85c') * (1 - b)[..., None])
@skin(2)
def warcloth(q, col='#5c120c', mark='#c8a070', **_):
    """a hammer over a broken door"""
    x, y = (q.U / q.W - .5) * 2, q.V / q.H; n = q.m(5, 24, 3, 1291); a = y < .93 - .13 * np.abs(np.sin(x * 7.5 + 1)) - .06 * n; c, h = SKIN['cloth'](q, cols=(col,), dirt=.8); Y = (q.V - q.H * .36) / (q.W / 2); m = (np.abs(x) < .09) & (Y > -.30) & (Y < 1.0) | (np.abs(x) < .46 - .05 * np.sign(x)) & (np.abs(Y + .34) < .20) | (np.abs(np.abs(x) - .62) < .05) & (Y > .45) & (Y < 1.25) | (np.abs(Y - .45 - .25 * np.sin(np.abs(x) * 9)) < .05) & (np.abs(x) > .2) & (np.abs(x) < .66); m = m & (n < .7); c = c * (.55 + .6 * (1 - .6 * sm(.6, 1, y)))[..., None]; return np.where(m[..., None], hexc(mark) * (.75 + .2 * n)[..., None], c), h, dict(a=a * 1.)
@skin(2)
def sootwall(q, pal='coal', row=34., wide=62., **_):
    """dressed blocks, black above every fire"""
    c, h = SKIN['ashlar'](q, pal=pal, row=row, wide=wide, chips=1.6); n = q.n(120, 3, 1301); c = mix(c, c * np.array([.52, .46, .44]), sm(-.2, .9, n) * .8); w = sm(1.0, 1.6, q.n((13, 90, 13), 3, 1302)); return mix(c, hexc('#4a1e0c') * np.ones_like(c), w * .35), h
@skin(3)
def links(q, **_):
    """a thin chain, as a picture: a ring seen from its front, then the next from its side"""
    w = q.W; p = w * 2.5; n = max(1, round(q.H / p)); y = (q.V / (q.H / n)) % 1; x = (q.U / w - .5) * 2; Y = (y - .30) / .34; r = np.hypot(x / .86, Y); a = np.abs(r - .76) < .24; b = (np.abs(x) < .20) & (np.abs(y - .80) < .36) | (np.abs(x) < .20) & (y < .16); c, h = SKIN['iron'](q, rust=.7)[:2]; k = np.where(b, 1.45 - 2.4 * np.abs(x), 1.5 - 2.2 * np.abs(r - .72)); return c * np.clip(k, .5, 1.6)[..., None], 0 * x, dict(a=(a | b) * 1.)
