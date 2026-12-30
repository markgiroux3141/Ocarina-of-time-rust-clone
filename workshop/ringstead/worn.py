"""What Ringstead is made of: stone nobody has pointed for a hundred years, limewash the rain has run down, straw that has gone grey, wet earth.
Skins as in buildings/skins.py, and `warp`, which lets a whole house settle."""
import os, sys
import numpy as np
SHOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path[:0] = [p for p in (SHOP, os.path.join(SHOP, 'craft')) if p not in sys.path]
import land
from land import noise, cells
from lib import sm, mix, ramp, hexc
from buildings import skins, skins2
from buildings.skins import SKIN, skin, tint, hsh, grain, pal_, STONE, WOOD, TILE
from buildings.form import Build, Chart, yaw, vec, unit
WOOD.update(grey=('#121110', '#2c2925', '#514c43', '#7a7365', '#a49c8b'), tar=('#0c0a07', '#221c15', '#3d3428', '#5b4f3e', '#827560'))
STONE.update(keep=('#17171a', '#37373a', '#605f5e', '#8a8883', '#b5b2a8'), field=('#171511', '#39352d', '#625c50', '#8b8474', '#b4ac9a'), cot=('#1a1713', '#403a31', '#6b6355', '#958c7a', '#beb5a1'))
TILE.update(shake=('#141311', '#322f2a', '#58534a', '#807a6d', '#a8a192'), lead=('#14171a', '#33393e', '#59616a', '#838b90', '#aeb4b4'))
def lichen(q, c, k=1., s=0):
    """pale rounds and a few yellow ones, as on any stone that has stood long enough"""
    P = q.P + np.stack([q.n(9, 2, s + 901), q.n(9, 2, s + 902), q.n(9, 2, s + 903)], -1) * 2.6; o = cells(P, (30, 30, 30), 904 + s, .95); r = np.linalg.norm(o[2], axis=-1) * 30; R = 3.5 + 8.5 * np.abs(o[1] * 7.3 % 1); g = q.n(140, 2, 905 + s); m = sm(1.5, -1.8, r - R) * (o[1] > .52 - .20 * g) * k; y = (o[1] * 13.7 % 1) > .74; f = .80 + .20 * q.n(3, 2, 906)
    return mix(c, np.where(y[..., None], hexc('#9a8c4c'), hexc('#a3a695')) * f[..., None], m * .50)
def runs(q, c, k=1., s=0):
    """where water has come down it for years"""
    a = noise(np.stack([q.P[..., 0] / 13, q.P[..., 1] / 260, q.P[..., 2] / 13], -1), 1., 3, 911 + s); b = q.n(150, 2, 912 + s); top = np.exp(-q.V / 95.); m = sm(.25, 1.5, a + .5 * b + .9 * top) * k; return c * (1 - .34 * m)[..., None] * np.stack([1 + 0 * m, 1 + .015 * m, 1 - .02 * m], -1)
@skin
def coursed(q, pal='field', row=24., wide=44., tone=.51, mend=.35, worn=1., joint='#6d675a', **_):
    """squared stone in courses of different heights, its mortar half gone. mend: how much has been filled in since with whatever lay about"""
    y = q.P[..., 1] - q.at[1] + 1.6 * q.n(70, 2, 921); jr = lambda i: (hsh(i, 1.7) - .5) * .46; b = y / row; i = np.floor(b); i = np.where(b < i + jr(i), i - 1, np.where(b > i + 1 + jr(i + 1), i + 1, i)); y0, y1 = (i + jr(i)) * row, (i + 1 + jr(i + 1)) * row; w = wide * (.75 + .6 * hsh(i, 4.1)); a = (q.U + hsh(i, 1. + q.seed % 5) * 300) / w; j = np.floor(a); jt = lambda j: (hsh(j + 91 * i, 2.) - .5) * .5; j = np.where(a < j + jt(j), j - 1, np.where(a > j + 1 + jt(j + 1), j + 1, j)); x0, x1 = j + jt(j), j + 1 + jt(j + 1); f = j + 91 * i
    g, n = q.n(5.5, 3, 922), q.n(22, 3, 923); dx, dy = np.minimum(a - x0, x1 - a) * w, np.minimum(y - y0, y1 - y); d = np.minimum(dx, dy) - np.exp(-(dx + dy) / 6) * 2.4 * worn + .5 * g - worn * 1.6 * sm(.5, 1.7, q.n(15, 3, 924)); e = sm(-.1, 2.2, d); z = hsh(f, 3.); gone = z > .985; p = STONE.get(pal, pal) if isinstance(pal, str) else pal
    c = tint(ramp(tone + (z - .5) * .22 + .07 * g + .07 * n - .22 * gone, *p), hsh(f, 4.), .13); m = hexc(joint) * (.62 + .16 * g + .10 * q.n(90, 2, 925))[..., None]; c = mix(m, c, e); h = 2.4 * e + .5 * g * e + (y / row - i - .5) * (hsh(f, 6.) - .5) * 2 - 2.4 * gone
    if mend: k = sm(.0, .10, q.n((150, 110, 150), 3, 926, .5) - 1.45 + mend); cr, hr = SKIN['rubble'](q, pal=pal, size=(22, 14, 22), joint=joint, tone=tone - .02); c, h = mix(c, cr, k), h * (1 - k) + hr * k
    return runs(q, lichen(q, c, .8 * worn), .8), h
@skin
def boulders(q, pal='field', size=(34, 22, 34), **_): c, h = SKIN['rubble'](q, pal=pal, size=size, joint='#29251d', tone=.50); c = mix(c, c * 1.16, sm(.5, 2., h)); return runs(q, lichen(q, c, .7), .45), h * 1.2
@skin
def limed(q, pal=('#38332a', '#6d6554', '#9a907b', '#bab09a', '#d2c9b4'), tone=.70, bare=.24, foot=46., cracked=1., **_):
    """daub under limewash: rain has run down it, mud has splashed up it, and here and there it's come away from its wattle"""
    P = q.P; y = P[..., 1] - q.at[1]; n, f, t = q.n(120, 3, 931), q.n(8, 3, 932), q.n((26, 11, 26), 2, 933); wash = sm(-.15, .25, q.n(95, 3, 934)); c = ramp(tone + .05 * n + .03 * f + .04 * t - .07 * wash, *pal); h = .5 * t + .2 * f; D = cells(P + np.stack([q.n(24, 2, s) for s in (935, 936, 937)], -1) * 9, (88, 70, 88), 938)[0]; ck = sm(.017, .004, D) * sm(-.4, .8, q.n(80, 2, 939)) * cracked; c = c * (1 - .45 * ck)[..., None]; h = h - 1.1 * ck
    old = sm(.35, .6, q.n(60, 3, 940) - .35); c = mix(c, ramp(tone - .16 + .05 * f, '#2e261b', '#5d4f3a', '#8a7759', '#a99676', '#c6b594'), old * .75); h = h - .5 * old          # the last coat is off here
    a = sm(0, .06, q.n(62, 3, 941, .6) * .8 + .3 * q.n(10, 3, 942) + .8 * sm(70, 0, y) - (2.05 - 2.4 * bare)); lip = sm(-.14, 0, q.n(62, 3, 941, .6) * .8 + .3 * q.n(10, 3, 942) + .8 * sm(70, 0, y) - (2.05 - 2.4 * bare)) * (1 - a); cu, hu = SKIN['wattle'](q); cu = cu @ np.array([[.80, .10, .10], [.12, .78, .10], [.12, .12, .76]]).T; c = mix(c * (1 + .12 * lip)[..., None], cu * .74, a); h = (h + 1.9) * (1 - a) + (hu * .7 - .4) * a
    c = runs(q, c, .85, 3); s = sm(1.0, .1, y / foot + .55 * q.n(16, 3, 943) + .2 * q.n(4, 2, 944)); return mix(c, ramp(.45 + .10 * f, '#1e1811', '#3b3125', '#5c4f3d', '#7b6d57', '#9a8c74'), s * .82), h
@skin
def oldthatch(q, pal=('#18140e', '#3d3527', '#675b43', '#8f8162', '#b5a784'), row=64., mossy=.5, patch=.35, **_):
    """straw in its thirtieth winter: grey, thin, patched in places with some that's only in its tenth, moss where it stays wet"""
    j = q.V + 9 * q.m(34, 60, 3, 951) + 3 * q.m(5, 30, 2, 952); n = max(1, round(q.H / row)); R = q.H / n; y = (j % R) / R; i = np.floor(j / R); s, b = q.m(.75, 34, 3, 953, i), q.m(3.6, 60, 2, 954, i); w = q.m(17, 90, 3, 955); st = noise(np.stack([q.U / .55, q.V / 7, i], -1), 1., 2, 955); hol = sm(.9, 1.7, q.m(15, 46, 3, 956)); v = .49 + .10 * s + .07 * b + .06 * w + .09 * st + .07 * (y - .5) - .17 * sm(.09, 0, y) - .12 * hol + .05 * q.n(140, 2, 957); c = ramp(v, *pal); h = 1.1 * y + .7 * s + .6 * b + .8 * w - 1.2 * hol
    if patch: x_ = q.U + 6 * q.m(30, 30, 2, 958); D, k, _o = cells(np.stack([x_ / 90, q.V / 74, 0 * x_ + q.seed], -1), 1., 959, .7); a = sm(.0, .03, D) * (k < patch); c = mix(c, ramp(v + .02, '#241b0f', '#54452a', '#86734a', '#ac9764', '#cdbb8a'), a * .75); h = h + 1.2 * a
    g = sm(-.05, .55, .75 * q.n(64, 3, 960) + .35 * q.n(13, 3, 961) + .55 * (q.V / q.H) - 1.45 + 1.25 * mossy); mc = ramp(.36 + .16 * q.n(5, 3, 962) + .05 * b, '#12160c', '#2a3119', '#4a5229', '#6c7340', '#93965f'); return mix(c, mc, g * .88), h * (1 - .5 * g) + (1.6 + .8 * q.n(6, 2, 963)) * g
@skin
def turf(q, **_):
    o = land.lay('dry', q.U * .5 + 13, q.V * .5 + 7, q.n(120, 2, 971)); w = land.lay('lush', q.U * .5 + 3, q.V * .5 + 9, q.n(120, 2, 972)); o = land.over(o, w, sm(-.5, .7, q.n(60, 3, 973))); c = o[0]; m = c.mean(-1, keepdims=True); return (m + (c - m) * .62) * np.array([.82, .80, .74]), o[1]
turf.fine = 1
@skin
def slabs(q, pal='field', **_): c, h = SKIN['slabstone'](q, pal=pal); return lichen(q, c, .9), h
@skin
def studded(q, pal='tar', wide=15., nail=21., bands=0, **_):
    """a door's boards with rows of nails; bands: iron across it"""
    c, h = SKIN['planks'](q, pal=pal, wide=wide, uneven=.18); x, y = (q.U + nail * .5) % nail - nail / 2, (q.V + nail * .5) % nail - nail / 2; r = np.hypot(x, y); c = mix(c * (1 - .3 * sm(5, 1.5, r))[..., None], hexc('#4a4744') * (1.15 - .25 * y / 2)[..., None], sm(2.5, 1.7, r)); h = h + 1.6 * sm(2.6, .8, r); v = q.V / q.H * bands
    if bands: k = sm(4.4, 3.6, np.abs(v - np.floor(v) - .5) * q.H / bands); ci, hi = SKIN['iron'](q); c, h = mix(c, ci * 1.1, k), h + 1.6 * k
    s = sm(26, 0, q.H - q.V + 8 * q.n(12, 2, 981)); return mix(c, hexc('#4a3f31') * (.9 + .1 * q.n(5, 2, 982))[..., None], s * .6), h
@skin
def coal(q, **_):
    """wood that has burnt: cracked into squares, ash on its edges"""
    D, i, o = cells(q.P, (6, 9, 6), 991); n = q.n(20, 2, 992); return ramp(.30 + .16 * i + .30 * sm(.10, .0, D) * (n > -.1) + .06 * n, '#050505', '#161514', '#2e2b29', '#57534e', '#8d8880'), 1.4 * sm(0, .2, D)
@skin
def murkwater(q, **_): n = q.n((110, 9, 80), 3, 995); r = q.n((22, 9, 18), 2, 996); w = sm(.45, .9, q.n((70, 9, 70), 4, 997)); return mix(ramp(.40 + .12 * n + .06 * r, '#14160f', '#272b20', '#3f4535', '#606754', '#8f9683'), ramp(.5 + .15 * r, '#2c3116', '#4b5324', '#707a3a'), w * .8), .3 * r
@skin
def dung(q, **_): c, h = SKIN['straw'](q) if 'straw' in SKIN else SKIN['oldthatch'](q); n = q.n(9, 3, 998); s = land.lay('soil', q.U * .5, q.V * .5, n); m = sm(-.5, .6, q.n(14, 3, 999)); return mix(c * .58, s[0] * .95, m), h * (1 - m) + s[1] * m
@skin
def earth(q, **_): o = land.lay('soil', q.P[..., 0] * .5, q.P[..., 2] * .5 + q.P[..., 1] * .3, q.n(60, 2, 1000)); return o[0] * 1.05 * (1 + .08 * q.n(20, 2, 1001))[..., None], o[1]
earth.fine = 1
@skin
def drabcloth(q, col='#6c6352', **k): c, h = SKIN['cloth'](q, cols=(col,), dirt=.55, fold=1.2)[:2]; return c * .95, h
@skin
def rags(q, col='#5a2a24', along='v', **_):
    """a banner that has hung out all winter, its end in ribbons, a ring on it that one can still make out"""
    a, l = (q.U / q.W, q.V / q.H) if along == 'v' else (q.V / q.H, q.U / q.W); W, L = (q.W, q.H) if along == 'v' else (q.H, q.W); c, h = SKIN['cloth'](q, cols=(col,), dirt=.5, fold=1.5, along='u' if along == 'v' else 'v')[:2]; c = mix(c, c * .6 + np.array([.24, .23, .21]), .55 + .3 * q.n(30, 3, 985)); r = np.hypot((a - .5) * W, (l - .34) * L); k = np.exp(-((r - W * .27) / (W * .075)) ** 2) * (l < .7); c = mix(c, hexc('#a39a7c') * (.8 + .2 * q.n(5, 2, 986))[..., None], k * .7)
    i = np.floor(a * 7 + .5 * q.m(14, 30, 2, 987)); e = .66 + .34 * hsh(i, 3. + q.seed % 5); hole = cells(np.stack([a * W / 13, l * L / 22, 0 * a + q.seed], -1), 1., 988, .9); return c * (1 - .25 * l)[..., None], h, dict(a=((l < e) & ~((np.linalg.norm(hole[2], axis=-1) < .24) & (hole[1] > .72))) * 1.)
@skin
def ivy(q, pal=('#12150c', '#262c17', '#3f4726', '#5c6238', '#7f8054'), **_):
    """what has climbed the wall from its foot: a few arms out of one mass, all of a piece"""
    c, h = SKIN['leaves'](q, pal, 9.)[:2]; v = 1 - q.V / q.H; u = q.U / q.W - .5; a = np.zeros(v.shape, bool); e = .10 * q.n(16, 2, 991) + .05 * q.n(6, 2, 992); r = np.random.default_rng(int(q.seed * 7) % 9999)
    for k in range(5): x = (k - 2) * .17 + r.uniform(-.05, .05); top = r.uniform(.45, .97) if k != 2 else .97; b = x * np.minimum(v * 2.2, 1) + .05 * np.sin(v * 7 + k * 2); a |= (np.abs(u - b) < (.045 + .15 * np.clip(1 - v / top, 0, 1)) * (1 + 3.4 * e)) & (v < top + .4 * e)
    return c * (.82 + .25 * v)[..., None], h, dict(a=a * 1.)
@skin
def slot(q, **_):
    """a window with no glass in it: only the dark, a little less of it at the foot"""
    return np.ones(q.U.shape + (3,)) * hexc('#100e0c') * (1 + 1.1 * (q.V / q.H) ** 3)[..., None], 0 * q.U
# ---------------------------------------------------------------- letting a house settle
def warp(b, f):
    """every point of it through f(points) -> points"""
    def one(c):
        o = object.__new__(Chart); o.__dict__.update(c.__dict__); q = c.pts; o.P = lambda u, v: f(np.asarray(q(u, v), float)); o.M, o.at = np.eye(3), np.zeros(3)
        return o
    b.charts = [one(c) for c in b.charts]; b.lamps = [(f(np.asarray(p, float)), *r) for p, *r in b.lamps]; b.boxes = [(f(P), s) for P, s in b.boxes]; return b
def settle(b, lean=(0., 0.), sag=0., half=150., rack=0., wave=0., above=102., seed=1):
    """as old houses do. lean: how far aside each unit above the door's head goes, by x and z; sag: how far the middle of its length has sunk, at the roof; rack: how much one end leans
    away from the other; wave: how uneven its lines are. Below `above` it's as it was built, or its door wouldn't fit"""
    def f(P):
        x, y, z = P[..., 0], P[..., 1], P[..., 2]; k = np.maximum(y - above, 0); s = np.clip(x / half, -1.2, 1.2); m = np.minimum(k / 110, 1); n = noise(P, 120, 2, 700 + seed) * wave * m
        return np.stack([x + k * (lean[0] + rack * s) + n, y - sag * (1 - s * s) * m + n * .7, z + k * lean[1] + noise(P, 120, 2, 720 + seed) * wave * m], -1)
    return warp(b, f)
