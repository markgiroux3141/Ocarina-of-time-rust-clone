"""More that things are made of: for castles and temples, for the water people, and for places nobody should live in. As in skins.py."""
import numpy as np
from scipy.ndimage import gaussian_filter
from buildings.skins import SKIN, skin, tint, hsh, WOOD, TILE, STONE, planks, rubble, slabstone, bark
from land import noise, cells
from lib import sm, mix, ramp, hexc
WOOD.update(rot=('#070608', '#181417', '#332c2f', '#544a4a', '#7a6e68'), drift=('#1c2224', '#3e4a4c', '#687674', '#98a49c', '#ccd2c4'))
TILE.update(copper=('#0c1a18', '#1e4038', '#3c6e60', '#6a9c88', '#a8ccb4'), sea=('#081a26', '#14405a', '#2c6e8c', '#5c9eb4', '#a4d4dc'), rot=('#08070a', '#1a171b', '#343038', '#544e56', '#7c747a'), rose=('#3a1620', '#74344a', '#a85c70', '#d08e96', '#f0c4c0'))
STONE.update(marble=('#54565c', '#888c92', '#b4b8bc', '#d8dad8', '#f6f6ee'), sea=('#14272f', '#2b4854', '#47707c', '#6f9aa2', '#a8cac8'), tomb=('#0c0d0f', '#24262a', '#45484c', '#6c6e6e', '#9a9a94'), brick=('#240d08', '#54241a', '#844234', '#a8644e', '#cc9c86'), cream=('#4a3e2c', '#83735a', '#b3a283', '#d6c8a8', '#f2ead2'), coal=('#050608', '#121418', '#262a2e', '#40444a', '#646a6e'))
P5 = lambda p, d: d.get(p, p) if isinstance(p, str) else p
@skin
def marble(q, pal='marble', row=0., wide=60., **_):
    """polished stone with veins; row: blocks that high"""
    n, m = q.n(120, 3, 401), q.n((60, 90, 60), 4, 402, .6); k = np.clip(1 - np.abs(m) * 3.2, 0, 1) ** 2; k2 = np.clip(1 - np.abs(q.n(34, 3, 403)) * 5, 0, 1) ** 2; v = .70 + .07 * n - .26 * k - .08 * k2 + .02 * q.n(5, 2, 404); h = -.4 * k; e = 1.
    if row: y = q.P[..., 1] - q.at[1]; i = np.floor(y / row); x = q.U / wide + .5 * (i % 2) + 9 * hsh(i, 1.); d = np.minimum(np.minimum(y - i * row, i * row + row - y), np.minimum(x % 1, 1 - x % 1) * wide); e = sm(.1, 1.1, d); v = v + .07 * (hsh(np.floor(x) + 31 * i, 2.) - .5); h = h + 1.2 * e
    return ramp(v, *P5(pal, STONE)) * (.5 + .5 * np.asarray(e))[..., None], h + 0 * v
@skin
def pearl(q, pal=('#4a5868', '#8c9aa8', '#c4c8cc', '#e8e2dc', '#fffaf2'), glow=0., **_):
    t = .5 * q.n(90, 2, 411) + 1.3 * q.V / q.H + .4 * q.U / q.W; hue = .5 + .5 * np.cos(6.283 * (t[..., None] + np.array([0., .30, .62]))); c = ramp(.74 + .05 * q.n(60, 3, 412) - .16 * q.V / q.H, *pal) * (.80 + .26 * hue); return c, .25 * q.n(26, 2, 413), dict(glow=c * glow)
@skin
def shell(q, pal=('#4c2a30', '#9c6460', '#d8a48c', '#f0d4b4', '#fff6e4'), ribs=22, edge=None, inner=False, flip=True, **_):
    """a scallop: V runs from its hinge to its lip"""
    a = q.U / q.W * ribs; r = np.abs(a % 1 - .5) * 2; r = 1 - r ** 1.6; y = 1 - q.V / q.H if flip else q.V / q.H; b = np.sin(y * 46 + 2.2 * q.n(40, 2, 421) + .6 * r) * .5 + .5; v = .46 + .20 * r + .13 * (b - .5) + .07 * q.n(60, 3, 422) + .14 * y; c = ramp(v, *pal)
    if inner: c = SKIN['pearl'](q)[0] * (.72 + .28 * r)[..., None]
    if edge: c = mix(c, c * hexc(edge) * 1.7, sm(.70, .98, y + .06 * q.n(20)))
    return c, 3.6 * r + .5 * b
@skin
def nautilus(q, cols=('#f2e6cc', '#b06a3c', '#5c2c1c'), fin=.5, **_):
    """a coiled shell: V runs along it, towards its mouth"""
    s = q.V + 13 * np.sin(q.U / q.W * 12.566) + 9 * q.m(50, 60, 2, 431); g = np.abs((s / 5.2) % 1 - .5) * 2; y = q.V / q.H; f = np.sin(s / 21 + .8 * q.m(60, 90, 2, 432)) + .8 * np.cos(q.U / q.W * 6.283) + 1.3 * (.55 - y); m = sm(-.12, .16, f); c = mix(hexc(cols[0]) * np.ones(q.U.shape + (3,)), hexc(cols[1]) * np.ones(q.U.shape + (3,)), m); c = mix(c, hexc(cols[2]) * np.ones_like(c), sm(1.1, 1.7, f) * .8); return c * (.80 + .16 * g + .06 * q.n(30, 3, 433))[..., None], 1.2 * g
@skin
def coral(q, pal=('#4c1420', '#96343c', '#d0605a', '#ee9a84', '#ffd6bc'), **_):
    D, i, o = cells(q.P, 6.5, 441); d = np.linalg.norm(o, axis=-1); p = sm(.34, .16, d) * (i > .25); return ramp(.56 + .09 * q.n(40, 3, 442) + .05 * q.n(4, 2, 443) - .32 * p, *pal), 1.1 - 1.8 * p
@skin
def rose(q, cols=('#3a6ad0', '#c83a3c', '#e8b040', '#3a9a70', '#8a4ab8'), n=12, bright=1., **_):
    """a round window of coloured glass"""
    x, y = (q.U / q.W - .5) * 2, (q.V / q.H - .5) * 2; r = np.hypot(x, y); t = np.arctan2(x, -y) / 6.2832 * n; k = np.abs(t % 1 - .5) * 2; ring = np.where(r < .20, 0, np.where(r < .60, 1, 2)); i = np.where(ring == 2, np.floor(t + .5), np.floor(t)); k = np.where(ring == 2, 1 - k, k); w = np.minimum(np.abs(r - .20), np.minimum(np.abs(r - .60), np.abs(r - .97))); lead = np.minimum(sm(.018, .034, w), np.where(ring == 0, 1., sm(.0, .075, (1 - k) * r)))
    bub = np.where(ring == 2, np.hypot((r - .79) / .15, (1 - k) * 0 + (np.abs(t + .5 - np.floor(t + .5) - .5) * 2) / .75), 0); C = np.array([hexc(c) for c in cols]); j = ((i * (1 + ring) + ring * 2) % len(cols)).astype(int); j = np.where((bub > 1.), (j + 2) % len(cols), j); g = (.75 + .35 * hsh(i + 17 * ring, 2.) + .10 * q.n(6)) * (1.1 - .35 * r) * bright; c = C[j] * (lead * g)[..., None]; return c * .4 + .02, 1.4 * (1 - lead), dict(glow=c * .75)
@skin
def stained(q, cols=('#3a6ad0', '#c83a3c', '#e8b040', '#3a9a70', '#8a4ab8'), size=15., bright=1., gone=0., **_):
    P = np.stack([q.U, q.V, 0 * q.U + 5.], -1); D, i, o = cells(P, (size, size * 1.25, 1e6), 451 + int(q.seed) % 50, .75); l = sm(.05, .11, D) * sm(.5, 1.6, np.minimum(q.U, q.W - q.U)); C = np.array([hexc(c) for c in cols]); j = (np.floor(hsh(np.floor(i * 997), 3.) * len(cols))).astype(int) % len(cols); w = (.6 + .6 * hsh(np.floor(i * 997), 5.)) * bright * (hsh(np.floor(i * 997), 7.) >= gone); c = C[j] * (l * w)[..., None]; return c * .4 + .015, 1.2 * (1 - l), dict(glow=c * .7)
@skin
def clock(q, col='#efe2bc', **_):
    x, y = (q.U / q.W - .5) * 2, (q.V / q.H - .5) * 2; r = np.hypot(x, y); t = (np.arctan2(x, -y) / 6.2832 * 12) % 12; f = np.abs(t - np.round(t)); big = np.round(t) % 3 == 0; k = (np.abs(r - .74) < .13) & (f * r * .52 < np.where(big, .062, .030)); m = (np.abs((t * 5) - np.round(t * 5)) * r * .105 < .010) & (np.abs(r - .92) < .035); ring = (np.abs(r - .57) < .012) | (np.abs(r - .97) < .035); c = hexc(col) * (.86 + .06 * q.n(20) - .22 * r ** 3)[..., None]; c = np.where((k | m | ring)[..., None], hexc('#1c140e'), c); s = np.where((r < .5)[..., None], mix(c, hexc('#30507a') * np.ones_like(c), (np.abs((t % 1) - .5) * 2 < 1 - r / .5) * .55), c); return s, 0 * r, dict(glow=s * .22)
@skin
def flesh(q, pal=('#0c0508', '#2c1018', '#542030', '#80404a', '#b87a78'), vein='#1c0c24', wet=1., **_):
    """alive, and not well"""
    n = q.n(60, 3, 461); r = np.clip(1 - np.abs(q.n((26, 40, 26), 3, 462, .55)) * 2.6, 0, 1) ** 2; D, i, o = cells(q.P, 11, 463); w = sm(.18, .02, D); v = .46 + .09 * n - .14 * w + .05 * (i - .5) + .05 * q.n(5); c = mix(ramp(v, *pal), hexc(vein) * np.ones(q.U.shape + (3,)), r * .75); g = sm(1.0, 1.7, q.n((9, 14, 9), 2, 464) + .5 * n) * wet; return c + g[..., None] * np.array([.22, .20, .20]), 1.5 * r + .8 * (1 - w)
@skin
def ooze(q, pal=('#020303', '#090b0b', '#14191a', '#2a3432', '#5a6c60'), **_): n = q.n((40, 90, 40), 3, 471); g = sm(.75, 1.5, q.n((12, 34, 12), 2, 472) + .5 * n); return ramp(.34 + .11 * n + .42 * g, *pal), 1.4 * n
@skin
def eye(q, col='#d8a020', slit=.16, bright=1., **_):
    x, y = (q.U / q.W - .5) * 2, (q.V / q.H - .5) * 2; r = np.hypot(x, y); t = np.arctan2(y, x); ir = sm(.72, .64, r); pu = sm(.03, -.03, np.abs(x) / slit - 1 + (y / .60) ** 2); C = hexc(col); s = .55 + .30 * np.sin(t * 23 + 2 * np.sin(t * 7)) * .5 + .5 * (1 - r); v = sm(.04, 0, np.abs(np.sin(t * 5 + 3 * r + q.n(9))) * r) * (r > .72); c = mix(np.array([.80, .74, .56]) * (1 - .5 * r)[..., None] * np.ones(x.shape + (3,)), hexc('#7a1c14') * np.ones(x.shape + (3,)), v * .8); c = mix(c, C * s[..., None], ir); c = c * (1 - .98 * pu)[..., None]; hi = np.exp(-(((x + .26) / .10) ** 2 + ((y + .28) / .10) ** 2)); return c * .7 + hi[..., None] * .7, 0 * x, dict(glow=c * ir[..., None] * .7 * bright + c * .14 * bright)
@skin
def petal(q, pal=('#7a2c54', '#c0607e', '#e8a0a8', '#f8d4cc', '#fffaf0'), **_): x = (q.U / q.W - .5) * 2; y = q.V / q.H; r = np.abs(np.sin((x * (1.2 - .5 * y)) * 17 + .4 * q.m(20, 60))); return ramp(.30 + .62 * y ** .8 - .05 * r + .05 * q.n(26), *pal), .5 * r
@skin
def web(q, **_):
    """a cobweb in a corner: from its upper left"""
    r = np.hypot(q.U, q.V) / max(q.W, q.H); t = np.arctan2(q.V, q.U + 1e-6) / 1.5708 * 6; k = np.abs(t - np.round(t)) * r * max(q.W, q.H) * .26; s = r + .035 * np.cos((t % 1 - .5) * 3.14) * -1; a = ((k < .55) | (np.abs((s * 6.5) % 1 - .5) * max(q.W, q.H) / 6.5 < .55)) & (r < .93 - .14 * np.abs(t % 1 - .5)); return .55 + 0 * q.P, 0 * r, dict(a=a * 1.)
@skin
def rail(q, gap=10., spikes=True, **_):
    """iron bars with points, two rods across"""
    x = np.abs((q.U / gap) % 1 - .5) * gap; y = q.V; a = (x < 1.0) & (y > 7) | (x < np.clip(y, 0, 7) * .42) & (y < 8) & (y > 1) | (np.abs(y - 13) < 1.3) | (np.abs(y - q.H * .86) < 1.3); c, h = SKIN['iron'](q, rust=.7)[:2]; return c * (1.1 + .5 * (x < .4))[..., None], h, dict(a=a * 1.)
@skin
def banner(q, col='#8c2222', mark='sun', trim='#d8b050', **_):
    x, y = (q.U / q.W - .5) * 2, q.V / q.H; a = y < 1 - .17 * (1 - np.abs(x)); w, h = SKIN['cloth'](q, cols=(col,), dirt=.35); X, Y = x, (q.V - q.H * .40) / (q.W / 2); r = np.hypot(X, Y); t = np.arctan2(Y, X)
    if mark == 'sun': m = (r < .30) | ((r < .66) & (r > .37) & (np.abs(((t / 6.2832 * 8) % 1) - .5) * 2 < .62 - .7 * (r - .37)))
    elif mark == 'fish': m = (np.abs(Y) < .30 * np.sqrt(np.clip(1 - ((X + .1) / .5) ** 2, 0, 1))) | ((X > .3) & (X < .68) & (np.abs(Y) < (X - .3) * .9))
    else: m = (np.abs(Y) < .34 * np.cos(np.clip(X * 1.9, -1.57, 1.57))) & (r > .14)
    m = m | (np.abs(np.abs(x) - .86) < .06) | (np.abs(y - .035) < .02); return np.where(m[..., None], w * 0 + hexc(trim) * (.7 + .5 * w.mean(-1))[..., None] * 1.2, w), h, dict(a=a * 1.)
@skin
def grave(q, pal='tomb', **_):
    c, h = slabstone(q, pal=pal); y = q.V / q.H; x = np.abs(q.U / q.W - .5) * 2; r = np.hypot((q.U - q.W / 2), (q.V - q.H * .24)) / q.W; l = (np.abs(((q.V / 6.2) % 1) - .5) < .17) * (y > .44) * (y < .80) * (x < .62 + .16 * hsh(np.floor(q.V / 6.2), q.seed)) * (np.sin(q.U * 2.1 + 9 * hsh(np.floor(q.V / 6.2), 2.)) > -.6); m = np.maximum(l, (np.abs(r - .19) < .022) | (r < .19) & (np.abs(np.sin(np.arctan2(q.V - q.H * .24, q.U - q.W / 2) * 3)) < .16)); return c * (1 - .5 * m)[..., None], h - 1.6 * m
@skin
def skullwall(q, pal=('#1c150c', '#4c3e2a', '#887452', '#b8a47e', '#ded0ae'), size=15., **_):
    """bones, stacked by someone with time"""
    b = size * 1.12; j = np.floor(q.V / b); i = np.floor(q.U / size + .5 * (j % 2)); x = (q.U / size + .5 * (j % 2) - i - .5) * 2; y = (q.V / b - j - .5) * 2; r = np.hypot(x / .92, (y + .16) / .80); jaw = (np.abs(x) < .46) & (y > .2) & (y < .84); on = (r < 1) | jaw; e = (np.hypot((np.abs(x) - .40) / .25, (y + .10) / .25) < 1) | (np.hypot(x / .11, (y - .28) / .15) < 1) | ((y > .58) & (np.abs((x * 5) % 1 - .5) < .14)); v = .60 - .22 * r ** 2 + .09 * (hsh(i + 13 * j, 2.) - .5) + .05 * q.n(6); return np.where((e | ~on)[..., None], hexc(pal[0]) * .5, ramp(v, *pal)), np.where(on & ~e, 3 * np.sqrt(np.clip(1.05 - r ** 2 * .9, 0, 1)), -1.5)
def flow_(name, n=128):
    """a picture that repeats both ways, for water that falls or runs"""
    r = np.random.default_rng(sum(map(ord, name))); g = lambda a, b: (lambda x: x / x.std())(gaussian_filter(r.normal(size=(n, n)), (a, b), mode='wrap')); s = .55 * g(18, 1.8) + .8 * g(30, 5) + .75 * g(9, 4) + .22 * g(4, 1.); p = dict(fall=('#1c5a74', '#4a98b0', '#90cad4', '#d0f0f0', '#ffffff'), slime=('#0c1a08', '#22420e', '#4a7a18', '#8cb430', '#d4e878'))[name]; return np.clip(ramp(.50 + .13 * s, *p), 0, 1)
