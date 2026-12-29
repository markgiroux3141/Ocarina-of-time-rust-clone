"""What things are made of. A skin gets q, a chart's own spots three times as fine as its picture: q.P where they are, q.U and q.V units
right and down on it, q.W and q.H how large it is, q.seed. It gives back a colour and a height in texels, and if it likes a dict: a (what's cut
out), glow. Nothing repeats: the noise is taken from the place itself, so bark or rubble goes on from one chart to the next."""
import numpy as np
from land import noise, cells
import land
from lib import sm, mix, ramp, hexc
SKIN = {}
def skin(f): SKIN[f.__name__.rstrip('_')] = f; return f
class Q:
    def n(q, size, o=3, s=0, gain=.5): return noise(q.P, size, o, s + int(q.k.get('grainseed', 0)), gain)
    def m(q, su, sv, o=3, s=0, i=0.): return noise(np.stack([q.U / su, q.V / sv, np.broadcast_to(i, q.U.shape) * 7.31 + q.seed * .013], -1), 1., o, s)
def tint(c, i, a=.05): return c * (1 + np.stack([(i - .5) * a, 0 * i, (.5 - i) * a * 1.4], -1))
hsh = lambda i, s=0.: np.modf(np.sin(np.asarray(i, float) * 127.1 + s * 311.7) * 43758.5453)[0] % 1
# ---- wood
WOOD = dict(oak=('#160d06', '#38230f', '#64431f', '#8f6a38', '#b8945a'), old=('#17140f', '#383126', '#625845', '#8d826a', '#b8ae94'), dark=('#0b0705', '#21160d', '#3f2a18', '#614528', '#86673f'), red=('#1a0906', '#45190e', '#78321a', '#a0522c', '#c47f4e'), pale=('#2a1c0e', '#5a4224', '#927042', '#bf9c66', '#e2c794'), bleached=('#3a2c1a', '#6e583a', '#a08862', '#c8b48c', '#e6d8b6'), pitch=('#060606', '#14130f', '#28241c', '#423a2c', '#655a44'), bog=('#0c0f0a', '#23281a', '#454a30', '#6c6e4a', '#96946c'))
def pal_(p, d='oak'): return WOOD.get(p, WOOD[d]) if p is None or isinstance(p, str) else p      # a name that's another material's: as it comes
def grain(q, A, L, i, pal, tone=.45):
    """A: across the grain, L: along it, i: which piece of wood"""
    X = np.stack([A / 2.1 + .25 * noise(np.stack([A / 14, L / 60, i * 3.7], -1), 1., 2, 3) * 4, L / 75, i * 9.7 + q.seed * .01], -1); g = noise(X, 1., 4, 11, .62); w = noise(np.stack([A / 11, L / 130, i * 5.1], -1), 1., 2, 12); ck = noise(np.stack([A / 3.2, L / 48, i * 4.3 + 9], -1), 1., 2, 13); c_ = sm(.95, 1.35, ck)
    kn = cells(np.stack([A / 26, L / 85, i * 2.9], -1), 1., 14, .8); d = np.linalg.norm(kn[2] * np.array([26., 60., 0.]), axis=-1); k = sm(3.4, 1.4, d) * (kn[1] > .55); ring = np.exp(-((d - 3.6) / 1.3) ** 2) * (kn[1] > .55)
    v = tone + .115 * g + .08 * w - .34 * c_ - .22 * k + .06 * ring; return ramp(v, *pal), .28 * g - 1.3 * c_ - .3 * k
@skin
def timber(q, pal=None, along='v', tone=.42, **_):
    A, L, WA, WL = (q.U, q.V, q.W, q.H) if along == 'v' else (q.V, q.U, q.H, q.W); c, h = grain(q, A, L, 0 * A, pal_(pal, 'dark'), tone); e = np.minimum(A, WA - A); chip = sm(.4, 2.4, e + .8 * q.m(3, 9, 2, 5)); en = np.minimum(L, WL - L); c = c * (.80 + .20 * chip)[..., None]; c = mix(c, c * 1.42 + .02, sm(3.4, 1.6, e) * chip * .55); return c * (.72 + .28 * sm(0, 5, en))[..., None], h + 1.1 * np.clip(chip, 0, 1)
@skin
def sawn(q, pal=None, **_):
    """the end of a log or beam: its rings"""
    x, y = q.U - q.W * .5, q.V - q.H * .5; r = np.hypot(x, y) + 1.6 * q.m(16, 16, 2, 2); m = min(q.W, q.H) / 2; a = np.arctan2(y, x); ck = sm(.86, .97, np.cos(a * 1.5 + q.seed) * np.cos(a * 3.5 + 1)) * sm(0, m * .5, r) ; g = .5 + .5 * np.sin(r * 2.1 + .8 * q.m(9, 9, 2, 3)); v = .60 + .16 * (g - .5) + .05 * q.m(3, 3, 2, 4) - .35 * ck - .24 * sm(m * .78, m * 1.02, r) - .1 * sm(4, 0, r); return ramp(v, *pal_(pal, 'pale')), .3 * g - ck
@skin
def planks(q, pal=None, wide=14., along='v', tone=.45, gap=1., nails=0., uneven=.13, off=0., ship=False, **_):
    A, L, WA, WL = (q.U, q.V, q.W, q.H) if along == 'v' else (q.V, q.U, q.H, q.W); n = max(1, round(WA / wide)); w = WA / n; a = A + off; i = np.floor(a / w); j = np.floor(L / 118. + hsh(i, q.seed % 9)) if WL > 170 else 0 * i; f = i + 31 * j; x = a - i * w; x = x + (hsh(i, 2.) - .5) * .8 * sm(0, 3, x) * sm(w, w - 3, x)
    c, h = grain(q, a, L, f, pal_(pal), tone); d = np.minimum(x, w - x) + .35 * q.m(2.5, 11, 2, 6); e = sm(.25 * gap, 1.5 * gap, d); z = hsh(f, 1.3); jl = np.abs(((L / 118. + hsh(i, q.seed % 9)) % 1) - 0) * 118 if WL > 170 else 99 + 0 * L; e = e * sm(.2, 1.4, np.minimum(jl, 118 - jl)) if WL > 170 else e
    c = tint(c * (1 + (z - .5) * uneven * 2)[..., None], hsh(f, 5.), .09) * (.20 + .80 * e)[..., None]
    if nails:
        y = (L / nails) % 1 * nails; b = np.hypot(np.minimum(np.abs(x - w * .25), np.abs(x - w * .75)), np.minimum(y, nails - y) - 0); c = mix(c, hexc('#17130f') * np.ones_like(c), sm(1.5, .7, b)); c = c * (1 - .25 * sm(9, 0, y) * sm(1.6, .5, np.minimum(np.abs(x - w * .25), np.abs(x - w * .75))))[..., None]
    if ship: h = h + 2.2 * (x / w)      # each laps over the next
    return c, h * e + 1.7 * e + (z - .5) * .8
BARK = dict(oak=('#120d08', '#2f2415', '#54432a', '#7c6844', '#a8946a'), grey=('#14130f', '#332f26', '#5a5444', '#857d66', '#b0a78c'), pale=('#231c12', '#4c4028', '#7d6c48', '#aa976c', '#d4c49a'), bog=('#0a0d08', '#1e2415', '#3a4028', '#5d6040', '#87865e'))
@skin
def bark(q, pal='oak', size=17., long=120., deep=1., twist=0., **_):
    P = q.P + np.stack([q.n(70, 2, 31), 0 * q.U, q.n(70, 2, 32)], -1) * 9; P = P + np.stack([P[..., 1] * twist, 0 * q.U, 0 * q.U], -1); r = noise(P, (size, long, size), 3, 33, .55); g = noise(P, (6, 26, 6), 3, 34); f = noise(P, (2.4, 5, 2.4), 2, 35); k = 1 - np.clip(np.abs(r) * 1.7, 0, 1); cr = cells(P, (size * 1.5, 34, size * 1.5), 36)[0]; k = np.maximum(k, .75 * sm(.10, .0, cr)); v = .52 + .10 * g + .05 * f + .07 * q.n(120, 2, 37) - .46 * k ** 1.5 * deep
    return tint(ramp(v, *(BARK.get(pal, pal) if isinstance(pal, str) else pal)), .5 + .5 * q.n(90, 2, 38), .10), 2.6 * (1 - k ** 1.3) * deep + .45 * g
# ---- roofs
TILE = dict(clay=('#1a0b08', '#451d14', '#743524', '#9a573c', '#c08a68'), slate=('#0c1014', '#222c34', '#435058', '#6c7a80', '#9caaac'), wood=('#17110a', '#3a2c1a', '#66502f', '#92774a', '#bfa574'), grey=('#15130f', '#36322a', '#605a4c', '#8b8472', '#b8b19c'), moss=('#10130a', '#2a3018', '#4e5630', '#768050', '#a4ac78'), blue=('#0a0f1c', '#1c2944', '#36486c', '#5c7096', '#92a4c0'), bark=('#140e08', '#36281a', '#5e482e', '#866c48', '#ae966c'))
@skin
def shingles(q, pal='wood', row=19., wide=13., round_=.0, ragged=.8, uneven=.24, tone=.47, gone=0., **_):
    """laid in rows, each over the one below; V runs down the roof. round_: how round their ends are"""
    n = max(1, round(q.H / row)); R = q.H / n; V = q.V + ragged * .8 * q.m(60, 60, 2, 41); best = None; pal = TILE.get(pal, pal) if isinstance(pal, str) else pal; c = np.zeros(q.U.shape + (3,)); h = np.full(q.U.shape, -9.)
    for up in (0, 1):       # the row this spot is in, and the one above it, which may hang over
        i = np.floor(V / R) - up; ww = wide * (1 + 0 * i); a = q.U + hsh(i, q.seed % 7) * 97 + .5 * (i % 2) * wide; b = a / ww; j = np.floor(b); jit = (hsh(j + 57 * i, 1.) - .5) * .28; j = np.where(b - j < jit, j - 1, np.where(b - j > 1 + (hsh(j + 1 + 57 * i, 1.) - .5) * .28, j + 1, j)); f = j + 57 * i; lo, hi = j + (hsh(f, 1.) - .5) * .28, j + 1 + (hsh(f + 1, 1.) - .5) * .28; x = (b - lo) / (hi - lo); y = V - i * R; z = hsh(f, 3.); low = hsh(f, 11.) < gone
        end = R * (1.06 + .16 * (hsh(f, 4.) - .5) * ragged) - round_ * R * (np.abs(x * 2 - 1) ** 2.4) * .42 + (x - .5) * (hsh(f, 6.) - .5) * 3 * ragged; ed = np.minimum(x, 1 - x) * wide; e = np.minimum(ed, end - y); on = (e > .25) & ~low
        if up: on = on & (y >= R * .98)
        s = .30 * q.m(1.5, 26, 3, 42, 0) + 0 * y; v = tone + (z - .5) * uneven + .09 * s * 2 + .10 * (y / R - .5) + .10 * sm(4.5, 0, end - y) * sm(-.2, 1.2, end - y); k = ramp(v, *pal) * (.36 + .64 * sm(.1, 1.7, e))[..., None]; k = tint(k, hsh(f, 8.), .12); hh = 2.3 * (y / R) + (z - .5) * .7 + (1.2 if up else 0); m = on & (hh > h); c[m] = k[m]; h[m] = hh[m]
    under = h < -5; c[under] = np.array(hexc(pal[0])) * 1.1; h[under] = -1.2; y = V % R; sh = sm(4.6, .0, y - R * .04); return c * (1 - .50 * sh * (h < 3.0))[..., None], h
@skin
def thatch(q, pal=('#1f160a', '#4c3a1a', '#80662f', '#ae9148', '#d8c07a'), row=46., old=.4, **_):
    j = q.V + 5 * q.m(26, 40, 3, 51) + 3 * q.m(6, 30, 2, 52); n = max(1, round(q.H / row)); R = q.H / n; y = (j % R) / R; i = np.floor(j / R); s = q.m(1.15, 30, 3, 53, i); b = q.m(5.5, 60, 2, 54, i); st = noise(np.stack([q.U / .8, q.V / 9, i], -1), 1., 2, 55); v = .47 + .17 * s + .12 * b + .08 * st + .16 * (y - .5) - .42 * sm(.13, 0, y) + .06 * q.n(150, 2, 56); c = ramp(v, *pal); g = np.clip(old + .35 * q.n(110, 3, 57), 0, 1); return mix(c, ramp(v - .03, '#14130c', '#37342a', '#625e4c', '#8e8970', '#bab69a'), g * .8), 2.4 * y + .7 * s + .8 * b
# ---- walls
LIME = ('#4a4234', '#857a64', '#b9ad92', '#dcd2b8', '#f3ecd8')
@skin
def plaster(q, pal=LIME, tone=.68, bare=.12, under='wattle', stain=1., **_):
    n = q.n(130, 3, 61); f = q.n(9, 3, 62); t = q.n((30, 12, 30), 2, 63); v = tone + .050 * n + .022 * f + .03 * t; c = ramp(v, *pal); h = .35 * t + .16 * f; D = cells(q.P + np.stack([q.n(30, 2, s) for s in (64, 65, 66)], -1) * 10, (105, 85, 105), 67)[0]; ck = sm(.014, .004, D) * sm(.0, .9, q.n(90, 2, 68)); c = c * (1 - .42 * ck)[..., None]; h = h - .9 * ck
    if bare:        # where it has come off
        m = q.n(75, 3, 69, .6) * .8 + .35 * q.n(12, 3, 70) + .7 * sm(60, 0, q.P[..., 1] - q.at[1]) - (2.05 - 2.4 * bare); a = sm(0, .07, m); lip = sm(-.16, 0, m) * (1 - a); cu, hu = SKIN[under](q); c = mix(c * (1 + .16 * lip)[..., None], cu * .82, a); h = (h + 1.7) * (1 - a) + (hu * .6 - .3) * a
    return tint(c, .5 + .5 * q.n(200, 2, 71), .05), h
@skin
def wattle(q, **_):
    """twigs woven round stakes, daubed with mud"""
    r = 4.2; i = np.floor(q.V / r); x = q.U / 15; o = np.sin(np.pi * (x + i)); y = (q.V / r - i - .5) * 2; k = np.sqrt(np.clip(1 - y ** 2, 0, 1)); v = .36 + .22 * k + .13 * o * k + .07 * q.m(12, 1.5, 2, 72, i); m = sm(.2, 1., q.n(22, 3, 73)); return mix(ramp(v, '#150e07', '#3a2915', '#654b29', '#8f7044', '#b8986a'), ramp(.5 + .1 * q.n(5), '#33261a', '#5c4932', '#87704e', '#ab946e', '#ccb994'), m * .8), 1.5 * k + .8 * o * k + m
STONE = dict(grey=('#14150f', '#34362e', '#5f6154', '#8c8d7c', '#bcbca8'), warm=('#1d150c', '#463622', '#776241', '#a58e65', '#d2be94'), dark=('#0a0c0e', '#1f2326', '#3c4244', '#626866', '#8f948c'), sand=('#4a321a', '#86643a', '#b99058', '#dcb880', '#f4dcac'), cold=('#14181c', '#333c44', '#5c6871', '#8a969c', '#bfc8ca'), bog=('#0c100b', '#242b20', '#454d3b', '#6c745c', '#989e84'))
@skin
def rubble(q, pal='grey', size=(30, 19, 30), joint='#2a251c', tone=.47, flat=0., **_):
    """stones as they were found, fitted together"""
    P = q.P + np.stack([q.n(16, 2, s) for s in (81, 82, 83)], -1) * 1.8; D, i, o = cells(P, size, int(84 + q.k.get('at_', 0)), .82); D = D * min(size) ; g = q.n(7, 3, 85); n = q.n(20, 2, 86); e = sm(.5, 2.6, D + .35 * g); lean = o[..., 1] * 1.5 + (o[..., 0] * (i - .5) + o[..., 2] * (.5 - i)) * 1.6; h = 2.6 * np.clip(D / 6.5, 0, 1) ** .5 * (1 - flat) + 1.4 * flat * e + .35 * g + lean * .9; v = tone + (i - .5) * .20 + .06 * g + .05 * n; p = STONE.get(pal, pal) if isinstance(pal, str) else pal; c = tint(ramp(v, *p), (i * 7.3) % 1, .13); m = hexc(joint) * (1 + .22 * g)[..., None]; return mix(m, c, e), h * e - .5
@skin
def ashlar(q, pal='grey', row=26., wide=48., tone=.47, bevel=1.5, chips=1., **_):
    """dressed blocks in courses"""
    y = q.P[..., 1] - q.at[1] + .7 * q.n(26, 2, 91); i = np.floor(y / row); a = q.U + hsh(i, 1. + q.seed % 5) * 200; b = a / wide + .5 * (i % 2); j = np.floor(b); jt = lambda j: (hsh(j + 91 * i, 2.) - .5) * .34; x0, x1 = j + jt(j), j + 1 + jt(j + 1); j = np.where(b < x0, j - 1, np.where(b > x1, j + 1, j)); x0, x1 = j + jt(j), j + 1 + jt(j + 1); f = j + 91 * i; dx = np.minimum(b - x0, x1 - b) * wide; dy = np.minimum(y - i * row, (i + 1) * row - y); g, n = q.n(6, 3, 92), q.n(24, 3, 93); d = np.minimum(dx, dy) - np.exp(-(dx + dy) / 5) * 1.3 - chips * sm(.7, 1.9, q.n(13, 3, 94)) * 1.8; e = sm(.3, bevel + .4, d); z = hsh(f, 3.); p = STONE.get(pal, pal) if isinstance(pal, str) else pal
    return tint(ramp(tone + (z - .5) * .19 + .06 * g + .06 * n, *p), hsh(f, 4.), .10) * (.26 + .74 * e)[..., None], (1.9 + (hsh(f, 5.) - .5) * 1.2) * e + .33 * g * e + (y / row - i - .5) * (hsh(f, 6.) - .5) * 1.6
@skin
def adobe(q, pal=('#4c2d17', '#855632', '#b88353', '#dcae7c', '#f3d5ab'), tone=.60, brick=.18, **_):
    """mud smoothed by hand, thin where the bricks show"""
    n, t, f = q.n(110, 3, 101), q.n((34, 13, 34), 3, 102), q.n(5, 3, 103); v = tone + .05 * n + .04 * t + .03 * f; c = ramp(v, *pal); h = 1.0 * t + .3 * f; st = noise(q.P, (1.6, 1.6, 7), 2, 104) + .3 * noise(q.P, (7, 1.6, 1.6), 2, 105); c = mix(c, c * 1.2 + .03, sm(1.15, 1.6, st) * .7); D = cells(q.P + np.stack([q.n(24, 2, s) for s in (106, 107, 108)], -1) * 9, (72, 60, 72), 109)[0]; ck = sm(.016, .004, D) * sm(-.3, .8, q.n(80, 2, 110)); c = c * (1 - .38 * ck)[..., None]; h = h - 1.1 * ck
    m = sm(0, .22, q.n(90, 3, 111, .55) + .25 * f - (1.55 - 2.2 * brick)); cb, hb = ashlar(q, pal, 12., 27., .50, 2.2); return mix(c, cb * .92, m), (h + 1.2) * (1 - m) + hb * m
@skin
def logs(q, pal=None, size=24., **_):
    """round logs lying on each other"""
    y = q.P[..., 1] - q.at[1]; i = np.floor(y / size); f = (y / size - i - .5) * 2 + .10 * noise(np.stack([q.U / 70, i], -1) @ np.array([[1, 0, 0], [0, 7.7, 0.]]), 1., 2, 121); k = np.sqrt(np.clip(1 - f ** 2, 0, 1)); c, h = grain(q, f * size * .7 + 40, q.U, i, pal_(pal, 'oak'), .46); c = tint(c * (1 + (hsh(i, 2.) - .5) * .22)[..., None], hsh(i, 5.), .1); m = sm(.90, 1., np.abs(f) + .05 * q.n(9)); return mix(c * (.45 + .55 * k)[..., None], ramp(.5 + .1 * q.n(5, 2), '#241c10', '#4c3f28', '#7c6a48', '#a69470'), m * .75), 6.5 * k + h
# ---- cloth, rope, things that grow
@skin
def cloth(q, cols=('#a8402c', '#d8c49a'), wide=34., fold=1., along='u', dirt=.5, **_):
    A = q.U if along == 'u' else q.V; w = q.W if along == 'u' else q.H; n = max(1, round(w / wide)); s = w / n; i = np.floor((A + 1.3 * q.m(30, 60, 2, 131)) / s).astype(int) % len(cols); C = np.array([hexc(x) for x in cols])[i]; wv = .5 + .5 * np.sin(q.U * 2.6) * np.sin(q.V * 2.6); fo = q.m(20, 130, 3, 132); f2 = q.m(7, 50, 2, 133); v = 1 + .07 * (wv - .5) + .13 * fo * fold + .05 * f2 + .06 * q.n(60, 3, 134); e = np.minimum(np.minimum(q.V, q.H - q.V), 99); c = C * v[..., None]; c = mix(c, c * hexc('#a08a60') * 1.25, np.clip(dirt * (.5 + .6 * q.n(80, 3, 135)), 0, .8)); se = sm(1.1, .3, np.abs(e - 4.5)) * (np.sin(q.U * 1.9) > -.2); return c * (1 - .35 * se)[..., None], 1.6 * fo * fold + .4 * f2 + .12 * wv
@skin
def cap(q, pal=('#1c0508', '#4c0e12', '#7e1a1a', '#a03428', '#c46a4c'), spots=1., **_):
    """a toadstool's hat: v runs from its crown to its rim"""
    n, f = q.n(90, 3, 141), q.n(8, 3, 142); v = .56 + .07 * n + .035 * f + .12 * (q.V / q.H - .5) - .22 * sm(.9, 1., q.V / q.H); c = ramp(v, *pal); st = q.m(3, 60, 2, 143); c = c * (1 + .06 * st)[..., None]; h = .3 * n + .15 * f
    D, i, o = cells(q.P, (64, 64, 64), 144, .75); r = np.linalg.norm(o, axis=-1) * 64; R = 9 + 13 * i; a = sm(.6, -1.2, r - R - 2.2 * q.n(9, 2, 145)) * (i > .28) * spots; cw = ramp(.66 + .12 * q.n(5, 3, 146) - .10 * sm(.4, 1, r / R), '#5e4a30', '#9c845c', '#cdb88e', '#ece0c0', '#faf4e2'); return mix(c * (1 - .3 * sm(5, 0, r - R) * (i > .28) * (1 - a) * spots)[..., None], cw, a), h + 2.4 * a
@skin
def gills(q, pal=('#3a2814', '#735434', '#ab875a', '#d3b385', '#efdcb6'), n=110, **_):
    x = q.U / q.W * n; g = np.abs((x + .12 * q.m(9, 30, 2, 151)) % 1 - .5) * 2; k = np.abs((x * .5) % 1 - .5) * 2; v = .30 + .36 * g + .10 * k + .10 * (q.V / q.H); return ramp(v, *pal), 1.6 * g
@skin
def stalk(q, pal=('#4a3a22', '#87714a', '#bfa87a', '#dfcda4', '#f4ead0'), **_):
    s = noise(q.P, (5, 75, 5), 3, 161); b = noise(q.P, (26, 160, 26), 2, 162); f = q.n(4, 2, 163); D, i, o = cells(q.P, (30, 22, 30), 164); sc = sm(.0, .5, q.n(60, 2, 165)) * sm(.02, .10, D); return ramp(.60 + .09 * s + .06 * b + .03 * f + .03 * sc, *pal), .8 * s + .8 * b + .6 * sc
def swatch(name, k=1.): 
    def f(q, tone=.80, **_): c, h = land.lay(name, q.U * k * .55 + 13, q.V * k * .55 + 7, q.n(170, 2, 171) * .7); return c * tone, h
    f.fine = 1; return f
for n_ in ('ivy', 'moss', 'grass', 'lush', 'litter', 'dirt', 'soil', 'sand', 'gravel', 'cobble'): SKIN[n_ + '_'] = swatch(n_)
@skin
def leaves(q, pal=('#0a1608', '#1a3214', '#305222', '#507432', '#86a050'), size=13., **_):
    c = np.zeros(q.U.shape + (3,)); h = np.full(q.U.shape, -1.); c[:] = hexc(pal[0])
    for l in range(4):
        k = size * (1.25 - .12 * l); a, b = q.U / k + l * 5.3, q.V / k + l * 3.1; i, j = np.floor(a), np.floor(b)
        for di in (-1, 0, 1):
            for dj in (-1, 0, 1):
                I, J = i + di, j + dj; f = I * 13.7 + J * 71.3 + l * 191 + q.seed % 17; x, y = a - I - hsh(f, 1.), b - J - hsh(f, 2.); t = (hsh(f, 3.) - .5) * 2.4; u, v = x * np.cos(t) + y * np.sin(t), -x * np.sin(t) + y * np.cos(t); w = .30 * np.sqrt(np.clip(1 - (v / .62) ** 2, 0, 1)) * (1 - .35 * v); m = (np.abs(u) < w) & (np.abs(v) < .62); z = l + hsh(f, 4.) * .9; g = m & (z > h); s = ramp(.20 + .155 * l + .12 * (hsh(f, 5.) - .5) + .10 * (u > 0) - .10 * sm(.035, .0, np.abs(u)) - .10 * v, *pal); c = np.where(g[..., None], s, c); h = np.where(g, z, h)
    return c, h * 1.1
@skin
def vines(q, pal=('#0c1608', '#1c3214', '#30501f', '#4e7030', '#7c9648'), n=None, **_):
    """leaves on strings that hang to different lengths: a is what's there"""
    k = 9.; n = n or max(2, round(q.W / k)); c, _h = leaves(q, pal, 9.); i = np.floor(q.U / q.W * n); L = q.H * (.30 + .70 * hsh(i, 3. + q.seed % 5)); x = (q.U / q.W * n - i - .5) * q.W / n + 1.7 * np.sin(q.V / 9 + i * 2); w = 3.6 * (1 - .55 * q.V / np.maximum(L, 1)) * (.55 + .55 * np.abs(np.sin(q.V / 4.4 + i))); a = (np.abs(x) < w) & (q.V < L); a |= q.V < 4 + 3 * np.abs(np.sin(q.U / 3.7)); return c, _h, dict(a=a * 1.)
@skin
def fringe(q, pal=('#1b1808', '#443d18', '#70682c', '#9c9248', '#c6bd74'), n=26, **_):
    """straw or moss hanging over an edge"""
    x = q.U / 3.4 + .4 * q.m(8, 6, 2, 181); i = np.floor(x); L = q.H * (.25 + .75 * hsh(i, 2. + q.seed % 7) * (.6 + .5 * q.m(40, 1e6, 2, 182))); f = np.abs(x - i - .5) * 2; a = (q.V < L * (1 - f * .6)); return ramp(.45 + .25 * (hsh(i, 5.) - .5) - .2 * q.V / q.H + .12 * (1 - f), *pal), 1 - f, dict(a=a * 1.)
@skin
def frond(q, pal=('#12200a', '#2f4a18', '#557528', '#86a040', '#bccb70'), **_):
    """one leaf, its stalk at the top"""
    x = (q.U / q.W - .5) * 2; y = q.V / q.H; w = np.sin(np.pi * np.clip(y, 0, 1) ** .7) * .92 * (1 - .10 * np.abs(np.sin(y * 26))); a = (np.abs(x) < w) | ((np.abs(x) < .05) & (y < .2)); v = .55 + .14 * (x > 0) - .22 * sm(.07, 0, np.abs(x)) - .09 * sm(.8, 1, np.sin((y * 9 - np.abs(x) * 1.6) * 6.28)) - .1 * y; return ramp(v, *pal), 0 * x, dict(a=a * 1.)
# ---- small things
@skin
def pane(q, col='#ffb050', lead=11., bright=1., frame=0., **_):
    """a lit window: small panes in lead, warm in the middle"""
    x, y = q.U - q.W / 2, q.V - q.H / 2; a, b = (x + y) / lead, (x - y) / lead; d = np.minimum(np.abs(a - np.round(a)), np.abs(b - np.round(b))) * lead; i = np.round(a - .5) * 3 + np.round(b - .5) * 17; l = sm(1.0, 1.7, d); g = np.exp(-((x / q.W * 1.7) ** 2 + ((y / q.H + .12) * 1.7) ** 2)); v = (.40 + .60 * g) * (.80 + .4 * hsh(i, 2.)) * bright; C = hexc(col) * v[..., None] * np.stack([1 + 0 * v, .55 + .5 * g, .30 + .75 * g ** 2], -1); return np.ones_like(C) * hexc('#1a1510'), 1 - l, dict(glow=C * l[..., None] * .98)
@skin
def gloom(q, pal=('#070504', '#17110b', '#2c2116', '#443423', '#5c4a34'), **_):
    c, h = planks(q, pal=pal, wide=15.); return c * .8, h
@skin
def black(q, **_): return 0 * q.P + .008, 0 * q.U
@skin
def iron(q, pal=('#07080a', '#1a1d20', '#363b3e', '#5c6263', '#92968f'), rust=.5, **_):
    n, f = q.n(18, 3, 191), q.n(4, 2, 192); return mix(ramp(.46 + .09 * n + .06 * f, *pal), ramp(.45 + .1 * f, '#1c0a05', '#4c1f0e', '#8a4420', '#bb7440'), sm(.1, 1.2, q.n(14, 3, 193)) * rust), .3 * n
@skin
def rope(q, pal=('#2a1f10', '#5c4826', '#917645', '#bfa46c', '#e2cf9c'), **_): s = np.abs(((q.V / 5.2 + q.U / max(q.W, 1) * 2) % 1) - .5) * 2; return ramp(.30 + .42 * s + .05 * q.n(3, 2), *pal), 1.4 * s
@skin
def bone(q, pal=('#3a2c18', '#7c6846', '#b7a27a', '#ddceaa', '#f4ecd4'), **_): return ramp(.62 + .08 * q.n(14, 3, 201) + .04 * q.n(3, 2, 202) - .18 * sm(.9, 1.5, q.n((5, 30, 5), 2, 203)), *pal), .4 * q.n(14, 3, 201)
@skin
def clay(q, pal=('#30150a', '#6e3a20', '#a5663e', '#cd9466', '#ebc59c'), **_): r = np.sin(q.V * 1.4 + .6 * q.n(30, 2)) ; return ramp(.55 + .07 * q.n(26, 3, 211) + .03 * r, *pal), .15 * r
@skin
def paint(q, col='#5a7a86', pal=None, wide=9., wornoff=.45, **_):
    """boards that were painted once"""
    c, h = planks(q, pal=pal or 'old', wide=wide, nails=0); d = hexc(col) * (1 + .10 * q.n(12, 3, 221) + .30 * (c.mean(-1) - .35))[..., None]; m = sm(.05, -.10, q.m(5, 26, 3, 222) * .7 + .35 * q.n(40, 2, 223) - (.95 - wornoff)); e = sm(.1, .2, c.mean(-1)); return mix(c, d * (.35 + .65 * e)[..., None], m), h + .4 * m
@skin
def rock(q, pal='grey', layers=.5, **_):
    """living rock, cracked and in layers"""
    P = q.P + np.stack([q.n(60, 2, s) for s in (231, 232, 233)], -1) * 11; y = P[..., 1] / 24 + .3 * q.n(110, 2, 234); i = np.floor(y); f = y - i; D, j, o = cells(P, (74, 52, 74), 235); D2, j2, _o = cells(P, (28, 20, 28), 236); g, n = q.n(9, 3, 237), q.n(150, 3, 238); e = sm(0, .06, D); e2 = sm(0, .09, D2); l = sm(.0, .16, np.minimum(f, 1 - f)); p = STONE.get(pal, pal) if isinstance(pal, str) else pal; v = .49 + (j - .5) * .10 + (j2 - .5) * .07 + .055 * g + .08 * n + layers * .10 * (hsh(i, 3.) - .5); return tint(ramp(v, *p), j, .10) * ((.50 + .50 * e) * (.82 + .18 * e2) * (1 - layers * .28 * (1 - l)))[..., None], 3.0 * e + 1.0 * e2 + layers * 1.2 * l + (j - .5) * o[..., 1] * 5 + .6 * g
@skin
def tuft(q, pal=('#131f0a', '#263c14', '#3f5c20', '#627e30', '#92a650'), n=9, **_):
    """blades of grass from the lower edge"""
    y = 1 - q.V / q.H; a = np.zeros(q.U.shape); v = np.zeros(q.U.shape)
    for i in range(n): s = hsh(np.array(float(i)), q.seed % 31); t = hsh(np.array(float(i)), 9 + q.seed % 13); L = .45 + .55 * s; x = q.W * (.5 + (i + .5 - n / 2) / n * .55 + (i - n / 2 + .5) / n * .75 * (y / L) ** 1.7 * (.5 + t)); w = q.W * .055 * (1 - y / L) + .25; m = (np.abs(q.U - x) < w) & (y < L); a = np.where(m, 1., a); v = np.where(m, .28 + .5 * y + .2 * (t - .5), v)
    return ramp(v, *pal), 0 * a, dict(a=a)
@skin
def sprig(q, pal=('#0a1608', '#1a3214', '#305222', '#507432', '#86a050'), **_):
    """a handful of leaves"""
    a = np.zeros(q.U.shape); c = np.zeros(q.U.shape + (3,)); r = np.random.default_rng(int(q.seed * 10) % 9973)
    for i in range(15):
        t = r.uniform(0, 6.28); d = r.uniform(0, .36); x, y = (q.U / q.W - .5 - d * np.cos(t)) * 1., (q.V / q.H - .5 - d * np.sin(t)) * 1.; g = t + r.normal(0, .4); u, v = x * np.cos(g) + y * np.sin(g), -x * np.sin(g) + y * np.cos(g); w = .052 * np.sqrt(np.clip(1 - (u / .13) ** 2, 0, 1)); m = (np.abs(v) < w) & (np.abs(u) < .13); a = np.where(m, 1., a); c = np.where(m[..., None], ramp(.30 + .035 * i + .12 * (v > 0) - .12 * (np.abs(v) < .006), *pal), c)
    return c, 0 * a, dict(a=a)
@skin
def posy(q, col='#d8506a', **k):
    c, h, e = SKIN['sprig'](q); a = e['a']; r = np.random.default_rng(int(q.seed * 10) % 997)
    for i in range(5): x, y = r.uniform(.18, .82) * q.W, r.uniform(.12, .5) * q.H; d = np.hypot(q.U - x, q.V - y); t = np.arctan2(q.V - y, q.U - x); m = d < 2.3 * (1 + .25 * np.cos(5 * t)); a = np.where(m, 1., a); c = np.where(m[..., None], np.where((d < .8)[..., None], hexc('#f0d060'), hexc(col) * (1.1 - .12 * d)[..., None]), c)
    return c, h, dict(a=a)
@skin
def sign(q, what='mug', **_):
    """a painted board"""
    c, h = planks(q, pal='oak', wide=11., along='v'); x, y = (q.U / q.W - .5) * 2, (q.V / q.H - .5) * 2; f = np.zeros(q.U.shape); r = np.zeros(q.U.shape)
    if what == 'mug': f = np.maximum((np.abs(x + .10) < .36) & (np.abs(y - .12) < .42), (np.abs(np.hypot((x - .28) / .8, y - .10) - .27) < .08) & (x > .22)) * 1.; r = np.max([np.exp(-((x + .10 - o - .07 * np.sin(y * 14 + o * 9)) / .045) ** 2) * (y > -.78) * (y < -.38) for o in (-.2, 0, .2)], 0)
    if what == 'fish': b = (x + .1) / .62; f = ((np.abs(y) < .36 * np.sqrt(np.clip(1 - b ** 2, 0, 1))) | ((x > .42) & (x < .82) & (np.abs(y) < (x - .42) * .95))) * 1.; r = (np.hypot(x + .48, y + .06) < .055) * 1.
    if what == 'eye': f = (np.abs(y) < .42 * np.cos(np.clip(x, -1, 1) * 1.7)) * 1.; r = (np.hypot(x, y) < .22) * 1.
    e = sm(.96, .90, np.maximum(np.abs(x), np.abs(y))); w = .8 + .2 * sm(-.5, .7, q.n(9, 3, 251)); c = mix(c, hexc('#e0c890') * np.ones_like(c), f * w); c = mix(c, hexc('#f4ecd8' if what == 'mug' else '#2a1a10') * np.ones_like(c), np.clip(r, 0, 1) * w); return c * (.55 + .45 * e)[..., None], h
SKIN['leaves'].fine = 2
@skin
def ice(q, **_): return ramp(.70 + .12 * q.m(4, 20, 2, 261) + .15 * (q.V / q.H), '#4a6c84', '#7fa4bc', '#b4d2e2', '#e2f2fa', '#ffffff'), 0 * q.U
@skin
def hide(q, s=1, **_): n = noise(np.stack([q.U / 2.2, q.V / 11, 0 * q.U + s], -1), 1., 3, 271); b = np.exp(-((q.U / q.W - .5) / .16) ** 2); return ramp(.52 + .13 * n - .20 * b + .06 * q.n(20, 3, 272), '#150d07', '#3a2614', '#6b4b2a', '#9c7848', '#cfb07c'), .8 * n
@skin
def slabstone(q, pal='grey', **_):
    """one dressed stone"""
    g, n = q.n(6, 3, 281), q.n(30, 3, 282); e = np.minimum(np.minimum(q.U, q.W - q.U), np.minimum(q.V, q.H - q.V)); w = sm(.2, 2.6, e + g); p = STONE.get(pal, pal) if isinstance(pal, str) else pal; z = hsh(np.array(q.seed), 3.); ck = sm(.03, .0, cells(q.P, (50, 38, 50), 283)[0]) * sm(.4, 1., n); return ramp(.48 + .07 * g + .05 * n + .16 * (z - .5) + .08 * sm(6, 2, e) * w, *p) * ((.45 + .55 * w) * (1 - .4 * ck))[..., None], 1.6 * w + .4 * g - ck
@skin
def fringe2(q, **_): return ramp(.45 + .2 * q.m(3, 12, 2, 291), '#1a160a', '#40381c', '#6e6234', '#9a8c50', '#c8bc80'), 0 * q.U
@skin
def teeth(q, **_): x = np.abs((q.U / q.W * 6) % 1 - .5) * 2; return ramp(.8 - .6 * sm(.7, .95, x) - .7 * sm(.12, .02, np.abs(q.V / q.H - .5)), '#0a0806', '#3a2c1a', '#9a865c', '#e0d2a8'), 0 * q.U
@skin
def brew(q, col='#7ed838', **_):
    r = np.hypot(q.U - q.W / 2, q.V - q.H / 2); D, i, o = cells(q.P, 9., 301); b = sm(.0, .12, np.abs(np.linalg.norm(o, axis=-1) - .28)) ; v = .55 + .25 * q.n(12, 3, 302) - .3 * (1 - b) * (i > .5); c = hexc(col) * np.clip(v, .05, 1.2)[..., None]; return c * .3, 0 * r, dict(glow=c * .75)
@skin
def net(q, **_):
    """a fishing net, hung up"""
    x = q.U + 2.4 * q.m(26, 26, 2, 311); y = q.V + 2.4 * q.m(26, 26, 2, 312); a, b = (x + y) / 7.5, (x - y) / 7.5; d = np.minimum(np.abs(a - np.round(a)), np.abs(b - np.round(b))) * 7.5; L = q.H * (.72 + .24 * np.sin(q.U / q.W * 7 + 1)); return ramp(.5 + .2 * q.n(9), '#2a2618', '#5c5438', '#8e8258', '#bcae7e'), 0 * x, dict(a=((d < 1.0) | (q.V < 2.6)) & (q.V < L))
@skin
def glassball(q, col='#4a9a90', **_): v = 1 - q.V / q.H; g = np.exp(-((q.U / q.W - .58) / .09) ** 2 - ((q.V / q.H - .28) / .12) ** 2); return hexc(col) * (.35 + .75 * v)[..., None] + g[..., None] * .8, 0 * v
@skin
def hull(q, **_):
    """planks lapped along a boat, tarred, with a painted line above them"""
    c, h = planks(q, pal='dark', along='u', wide=13., ship=True, nails=58., uneven=.22, tone=.47); t = q.V / q.H; w = sm(.10, -.25, q.m(26, 4, 3, 321) + .5 * q.n(60, 2, 322) - .25); a = sm(.70, .72, t) * sm(.90, .88, t); l = c.mean(-1); d = hexc('#a89a78') * (.35 + 1.5 * l)[..., None]; r = hexc('#6c2a20') * (.35 + 1.9 * l)[..., None]; c = mix(c, r, sm(.90, .92, t) * w * .9); c = mix(c, d, a * w * .9); b = noise(q.P, (15, 15, 15), 2, 323); s = sm(1.2, 1.6, b + .5 * sm(.5, .1, t)); return mix(c, ramp(.6 + .1 * q.n(4), '#3a362c', '#837c68', '#c6bda2', '#ece6d2'), s * .7), h + s
@skin
def flame(q, **_): 
    x, y = (q.U / q.W - .5) * 2, 1 - q.V / q.H; w = (1 - y) ** .7 * (.55 + .35 * np.abs(np.sin(x * 5 + y * 4))) + .02; k = np.clip(1 - np.abs(x + .16 * np.sin(y * 8 + q.seed)) / w, 0, 1); c = ramp(np.clip(k * 1.15 + .25 * (1 - y), 0, 1), '#7a1404', '#d8480c', '#f89a20', '#fff0a0'); return c * .2, 0 * x, dict(a=k > .05, glow=c)
@skin
def ember(q, **_): D, i, o = cells(q.P, 7., 331); g = sm(.12, .0, D) + .8 * (i > .72); return ramp(.35 + .2 * i, '#050403', '#1a1512', '#3a322c'), D, dict(glow=ramp(np.clip(g, 0, 1), '#000000', '#a02c06', '#ffa030') * .9)
@skin
def rug(q, cols=('#6e221e', '#b88c44', '#24505c', '#cdb388'), **_):
    """woven: a border, and lozenges down the middle"""
    C = [hexc(x) for x in cols]; e = np.minimum(np.minimum(q.U, q.W - q.U), np.minimum(q.V, q.H - q.V)); x, y = np.abs(q.U - q.W / 2) / (q.W * .30), np.abs((q.V / 38 + .5) % 1 - .5) * 2; d = x + y; b = np.floor(e / 4.2); c = np.where((d < .35)[..., None], C[3], np.where((d < .62)[..., None], C[2], np.where((d < .92)[..., None], C[1], C[0]))); z = np.abs((q.U + q.V) / 6 % 1 - .5) + np.abs((q.U - q.V) / 6 % 1 - .5); c = np.where((b == 0)[..., None], C[3] * .9, np.where((b == 1)[..., None], C[0], np.where((b == 2)[..., None], np.where((z < .5)[..., None], C[1], C[2]), c))); w = .5 + .5 * np.sin(q.U * 2.2) * np.sin(q.V * 3.1); return c * (.88 + .16 * w + .08 * q.n(14, 3, 341))[..., None], .5 * w
@skin
def shelf(q, what='jars', cols=('#7a4a2c', '#4a6a5a', '#8a7440', '#5a3a4a', '#a08458'), row=26., **_):
    """the inside of a cupboard: boards, and what stands on them in the dark"""
    n = max(1, round(q.H / row)); R = q.H / n; j = np.floor(q.V / R); y = R - (q.V - j * R); bd = y < 3.2; X = q.U + j * 37.3; w = 9.5 if what == 'jars' else 5.2; i = np.floor(X / w); x = (X / w - i - .5) * 2; z = hsh(i + j * 41, 2. + q.seed % 5); hh = (R - 7) * (.55 + .45 * hsh(i + j * 41, 3.)); g = y - 3.2; col = np.array([hexc(c) for c in cols])[(hsh(i + j * 41, 4.) * len(cols)).astype(int) % len(cols)]
    if what == 'jars': on = (np.abs(x) < np.where(g > hh * .8, .45, .82 * np.sqrt(np.clip(1.06 - ((g - hh * .4) / (hh * .62)) ** 2, 0, 1)) + .05)) & (g < hh) & (g > 0) & (z > .12); s = .62 + .55 * np.exp(-((x + .35) / .3) ** 2) - .25 * np.abs(x)
    else: on = (g < hh) & (g > 0) & (np.abs(x) < .88) & (z > .1); s = .85 - .35 * np.abs(x) + .3 * (np.abs(g - hh * .75) < 1.1)
    back, _h = planks(q, pal='pitch', wide=12.); b, _h2 = planks(q, pal='dark', along='u', wide=50.); sh = sm(0, R * .7, q.V - j * R); c = np.where(on[..., None], col * s[..., None], back * .6) * (.35 + .65 * sh)[..., None]; return np.where(bd[..., None], b * 1.25, c), np.where(bd, 2., np.where(on, 1., 0))
@skin
def water(q, pal=('#0a1c20', '#16383c', '#2a5a58', '#4e8478', '#9cc4b0'), **_): n = q.n((90, 9, 60), 3, 351); r = q.n((26, 9, 16), 2, 352); return ramp(.42 + .10 * n + .07 * r + .28 * sm(.9, 1.5, r + .4 * n), *pal), .5 * r
@skin
def soot(q, pal='grey', **_): c, h = rubble(q, pal='dark', size=(16, 10, 16)); return c * .4, h
@skin
def slabfloor(q, pal='warm', **_):
    D, i, o = cells(q.P * np.array([1., 0, 1.]), (46, 1e6, 46), 361, .8); g, n = q.n(7, 3, 362), q.n(50, 2, 363); e = sm(.8, 3., D * 46 + .4 * g); return tint(ramp(.42 + .16 * (i - .5) + .06 * g + .06 * n, *STONE[pal]), i, .1) * (.35 + .65 * e)[..., None], 1.8 * e + .3 * g
@skin
def niche(q, **_):
    """a hollow in a mud wall, round at the top"""
    x, y = (q.U / q.W - .5) * 2, q.V / q.H; d = np.where(y < .42, np.hypot(x, (y - .42) / .42), np.abs(x)); a = sm(1., .93, d); c, h = SKIN['adobe'](q, tone=.55); s = .22 + .45 * sm(.2, 1., y) + .16 * sm(-.8, .8, x); return mix(c, c * s[..., None], a), h - 3 * a
@skin
def glowcap(q, **_): v = .62 - .34 * q.V / q.H + .12 * q.n(6) + .10 * np.sin(q.U / q.W * 88); s = sm(.66, .74, cells(q.P, 7., 371, .7)[1]) * .3; return ramp(v * .5, '#04201e', '#0c4a44', '#2a8a7c', '#80dcc4'), 0 * v, dict(glow=ramp(v + s, '#021816', '#0a3a36', '#1f7468', '#86dcc4') * .30)
@skin
def crystal(q, **_): x = q.U / q.W * 6; f = np.floor(x); v = .16 + .46 * hsh(f, 2.) + .30 * (1 - q.V / q.H) + .10 * q.n((6, 22, 6)) + .22 * sm(.12, 0, np.minimum(x - f, 1 - x + f)); return ramp(v * .55, '#041424', '#10405e', '#3c86ac', '#b0e4f4'), 0 * v, dict(glow=ramp(v, '#020a14', '#08243a', '#1c5a80', '#9adcf4') * .34)
@skin
def needles(q, pal=('#07120e', '#122a1e', '#22452c', '#3c6638', '#6a8c4c'), snow=0., **_):
    """a pine's skirts: sprays that hang outwards, their tips light"""
    v = np.zeros(q.U.shape); 
    for l in range(3): k = 7.5 - l; y = q.V / (k * 1.5) + l * .37; i = np.floor(y); x = q.U / k + hsh(i, 3. + l) * 7; j = np.floor(x); f, g = y - i, np.abs(x - j - .5) * 2; m = (g < 1.05 - f * .95); v = np.where(m, .22 + .38 * f + .26 * (hsh(i * 13.7 + j, 5. + l) - .5) + .10 * (1 - g), v)
    c = ramp(v + .07 * q.n(30) + .10 * q.V / q.H, *pal); m = sm(0, .16, q.V / q.H * .5 + .5 * v + .30 * q.n(26, 2, 397) - 1.02 + .7 * snow) * (snow > 0); return mix(c, ramp(.62 + .3 * v, '#6c84a4', '#a4bcd4', '#dce8f4', '#f6faff'), m), 2.2 * v + m
@skin
def cactus(q, pal=('#10240e', '#234a1e', '#3d6e30', '#668f44', '#a4b868'), n=12, **_): x = (q.U / q.W * n) % 1; r = np.abs(x - .5) * 2; y = q.V / 6.5; j = np.floor(q.U / q.W * n + .5); s = sm(.18, .06, np.hypot((1 - r) * 1.2, (y + hsh(j, 1.) - np.floor(y + hsh(j, 1.)) - .5) * .8)); return mix(ramp(.28 + .30 * r + .07 * q.n(12) + .05 * q.n(60), *pal), hexc('#e8dcae'), s * .85), 2.4 * r
@skin
def palmbark(q, **_): y = q.V / 8.5 + .16 * np.abs(((q.U / 9) % 1) - .5) * 2 + .06 * q.n(9); f = y - np.floor(y); return ramp(.28 + .42 * f + .09 * q.n((4, 14, 4)) + .10 * (hsh(np.floor(y), 4.) - .5), '#241708', '#4c3620', '#7a5e3c', '#a88c60', '#d0ba8c'), 2.6 * f
@skin
def palmleaf(q, pal=('#0c1a08', '#1a3410', '#32541c', '#54742a', '#869a44'), **_):
    x = (q.U / q.W - .5) * 2; y = q.V / q.H; ax = np.abs(x); c = y * 17 - ax * 2.6; i = np.floor(c); f = np.abs(c - i - .5) * 2; L = np.clip(np.sin(np.pi * np.clip(y * .93 + .07, 0, 1) ** .62), 0, 1) * (.78 + .22 * hsh(i + 50 * (x > 0), 7.)); a = ((ax < L) & (f < .80 - .45 * ax / np.maximum(L, .05))) | (ax < .06); return mix(ramp(.40 + .22 * (1 - f) + .14 * (hsh(i + 50 * (x > 0), 3.) - .5) + .12 * ax, *pal), hexc('#7a7c38'), sm(.08, .03, ax) * .8), 0 * x, dict(a=a * 1.)
@skin
def lily(q, **_): x, y = (q.U / q.W - .5) * 2, (q.V / q.H - .5) * 2; r = np.hypot(x, y); t = np.arctan2(y, x); a = (r < .97) & ~((np.abs(t - 1) < .16) & (r > .12)); return ramp(.42 + .16 * r - .16 * sm(.12, 0, np.abs(np.sin(t * 5.5)) * r) + .06 * q.n(8), '#10240e', '#28501e', '#46782e', '#7ca048', '#b4c46c'), 0 * r, dict(a=a * 1.)
def snow_(q): n, g = q.n((90, 60, 90), 3, 381), q.n(9, 3, 382); return ramp(.56 + .20 * n + .06 * g, '#5c7494', '#8aa4c2', '#b4c8dc', '#d4e2f0', '#eef4fc'), .5 * g + 1.2 * n + 1.
@skin
def ground(q, base='grass', second='lush', way='dirt', steep='rock', stone='grey', path=None, much=.5, pond=None, k=.30, tone=None, **_):
    """a land: its base with patches of a second thing, rock or earth where it's steep, and what's trodden bare. path(x, z): how far from a way, below 0 on it; pond: (x, z, how large, how high)"""
    x, y, z = q.P[..., 0], q.P[..., 1], q.P[..., 2]; n1, n2, n3 = q.n(230, 3, 391), q.n(38, 3, 392), q.n(110, 3, 393); U, V = x * k, z * k; L = lambda n: snow_(q) if n == 'snow' else (land.lay(n, U, V, n1)); o = L(base); o = (o[0] * (1 + .10 * n3)[..., None], o[1]); o = land.over(o, L(second), sm(.35, -.35, n1 + .35 * n2 + (.5 - much) * 1.6))
    N = land.normals(q.P); st = sm(.86, .70, N[..., 1] + .07 * n2)
    if steep == 'rock': r = SKIN['rock'](q, pal=stone); r = (r[0], np.broadcast_to(r[1], x.shape))
    else: r = L(steep)
    o = land.over(o, r, st)
    if path is not None: d = path(x, z) + 15 * n2 + 8 * q.n(12, 2, 394); w = L(way); m = sm(20, -16, d - 8); o = (o[0] * (1 - .20 * sm(70, 0, d))[..., None], o[1]); o = land.over(o, w, m)
    if tone: m = o[0].mean(-1, keepdims=True); o = ((m + (o[0] - m) * tone[3]) * np.array(tone[:3]), o[1])      # darker, and with less colour in it
    if pond: a, c, R, wet = pond; e = sm(R + 150, R + 60, np.hypot(x - a, z - c)); m = sm(14, 1, y - wet + 5 * n2) * e; o = land.over(o, L('soil'), m); o = (o[0] * (1 - .45 * e * sm(4, -30, y - wet))[..., None], o[1])
    return o
SKIN['ground'].fine = 1
@skin
def runes(q, pal='cold', **_):
    c, h = SKIN['slabstone'](q, pal=pal); a = np.zeros(q.U.shape); r = np.random.default_rng(int(q.seed) % 997); w = q.W / 2
    for i in range(6):
        y0 = q.H * (.14 + .125 * i)
        for _ in range(3): p, s = r.uniform(-.24, .24, 2) * q.W, r.uniform(0, .10, 2) * q.H; e = np.array([s[0] * .1 + p[1] - p[0], s[1] + 5.]); t = np.clip(((q.U - w - p[0]) * e[0] + (q.V - y0 - s[0]) * e[1]) / (e @ e), 0, 1); a = np.maximum(a, sm(1.7, .7, np.hypot(q.U - w - p[0] - t * e[0], q.V - y0 - s[0] - t * e[1])))
    return mix(c, hexc('#123848'), a * .8), h - 2 * a, dict(glow=a[..., None] * hexc('#2c8ca4') * .7)
