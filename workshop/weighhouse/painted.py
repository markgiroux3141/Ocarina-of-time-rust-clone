"""The Weighhouse with its rooms painted by the workshop: python workshop/weighhouse/painted.py [porch hall ...]
Takes worlds/weighhouse as the editor built it and writes out/worlds/weighhouse_painted. A dry, dusty, once rich house: old
limewash, waxed timber, brass where hands have been. Nothing here is horrible; it's only been a long time."""
import os, sys, shutil, json
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.dirname(os.path.dirname(HERE)); os.environ['WORKSHOP_WORLD'] = 'weighhouse'; os.environ['WORKSHOP_OUT'] = os.path.join(ROOT, 'out', 'worlds', 'weighhouse_painted'); sys.path[:0] = [os.path.join(ROOT, 'workshop', 'craft'), HERE]
from over import *
import over, first as F1
FROM = os.path.join(ROOT, 'worlds', 'weighhouse')
LIME = ('#2a2115', '#6c5c3e', '#a08c66', '#c0ac82', '#d8c8a2'); OAK = ('#120b06', '#3a2414', '#66452a', '#8c6540', '#b08a5c'); PALE = ('#3c362b', '#82786a', '#ab9f8c', '#c8bda8', '#ded6c6'); DARK = ('#080705', '#17120d', '#2a2119', '#43372b', '#66584a'); FLOORB = ('#0c0805', '#2a1c10', '#4e3823', '#74573a', '#987a56'); ASHLAR = ('#080908', '#1e211e', '#3d4139', '#646657', '#8e8d78'); BRICK = ('#0b0a08', '#27241d', '#49443a', '#6e6757', '#968c76'); WINE = ('#140204', '#3a070a', '#6a1014', '#8e2420', '#b04a3a'); GOLD = ('#2a1804', '#6a4410', '#a87a24', '#d8ae4c', '#f4dc8c')
def soot(q, k):
    """over a lamp that stands near a wall"""
    A = q['XYZ'[AX[k[2]][0]]]; s = 0 * A
    for P, _, _, _ in LAMP:
        away = abs(P[k[2]] - k[4])
        if away < 110: up = q['Y'] - P[1]; s = s + np.exp(-((A - P[AX[k[2]][0]]) / (13 + np.maximum(up, 0) * .22)) ** 2) * sm(-12, 40, up) * np.exp(-np.maximum(up, 0) / 150) * (1 - away / 130)
    return s
def coursed(pal, course, long, foot=0): return lambda t, q, k: mats.stone(t, q, k, pal, course, long, foot)
def lime(t, q, k):
    """limewash over plaster, put on by hand, gone yellow, off in places"""
    n, m, f = t.nz(46, p=3.1), t.nz(13, 9, p=2.6), t.nz(2.2, p=1.6); sweep = t.warp(t.nz(26, 7, p=2.4), 3, 20); h = .8 * m + .5 * sweep + .12 * f
    v = .70 + .055 * n + .05 * sweep + (t.lit(h, .5) - .5) * .30 + .02 * f; c = ramp(v, *LIME); y = sm(.1, 1.9, t.nz(60, 90, p=3)); c = mix(c, c * [.93, .84, .64], y * .75)
    p = t.warp(t.nz(30, 22, p=2.9), 1.6) + .9 * np.exp(-q['foot'] / 34) - .25; off = sm(1.95, 2.02, p); rim = sm(1.55, 1.95, p) * (1 - off); c = c * (1 + .10 * rim)[..., None]      # where it's fallen off: the coarse coat
    under = ramp(.42 + .12 * t.nz(4, p=2) + .06 * m, '#1c140c', '#4a3a28', '#7c6548', '#a48a66', '#c4ae88'); c = mix(c, under, off); e = np.clip(np.roll(1 - off, (S * 2, S), (0, 1)) - (1 - off), 0, 1); c = c * (1 - .5 * e)[..., None]
    s = np.clip(soot(q, k) * (1 + .25 * m), 0, 1); c = c * (1 - .74 * s)[..., None]; h = .25 * h * (1 - off) - .8 * off; e = np.ones(h.shape)
    if k[0] == 'hall' and k[2] != 1 and q['Y'].min() < -8:      # under the floor it's bare stone
        a = (q['Y'] < -2.) * 1.; c2, h2, e2 = coursed(ASHLAR, 32, 66)(t, q, k); c, h, e = mix(c, c2, a), h * (1 - a) + h2 * a, e * (1 - a) + e2 * a; c = c * (1 - .6 * np.exp(-np.abs(q['Y'] + 2) / 2.5))[..., None]
    return c, h, e
def chequer(t, q, k, size=48.):
    """marble squares, two colours, laid to the room and not to the face"""
    a, b = q['X'] / size, q['Z'] / size; i, j = np.floor(a), np.floor(b); u, v = a - i, b - j; I = (i * 57 + j * 131).astype(int); d = np.minimum(np.minimum(u, 1 - u), np.minimum(v, 1 - v)) * size * DENS + .16 * t.nz(3, p=1.8) - .1; e = sm(.12, .8, d); dark = ((i + j) % 2) > .5
    r = t.per(I); vein = t.warp(t.ridge(26, p=2.8), 5, 18); vn = sm(.80, .99, vein); n, f = t.nz(20, p=2.8), t.nz(3, p=1.8)
    lo = ramp(.60 + .06 * r + .05 * n + .025 * f, *PALE); lo = mix(lo, lo * [.70, .66, .60], vn * .55); hi = ramp(.46 + .08 * r + .06 * n + .03 * f, *DARK); hi = mix(hi, hi * 2.2 + .05, vn * .30); c = np.where(dark[..., None], hi, lo)
    chip = sm(1.35, 1.6, t.nz(7, p=2.4) + 1.2 * np.exp(-d / 1.6)) ; h = e * .7 - .5 * chip + .10 * r * u; c = c * (.90 + (t.lit(h, .5) - .5) * .35)[..., None]; c = mix(c, c * .42 + .05, chip * .6); c = mix(c, hexc('#1c1610') * np.ones_like(c), (1 - e) * .85)
    c = dusty(c, t, q, k, .17); g = np.exp(-q['dc'] / 26); c = mix(c, hexc('#6e6450') * np.ones_like(c), np.clip(g * (.55 + .3 * n), 0, .7)); q['gone_'] = 0 * e; return c, h, e
def carpet(t, q, k):
    """wine red, woven, with a gold border and a row of little scales down the middle"""
    al = 0 if t.w < t.h else 1; W_ = q['XYZ'[AX[k[2]][al]]]; L_ = q['XYZ'[AX[k[2]][1 - al]]]; lo, hi = W_.min(), W_.max(); half = (hi - lo) / 2; x = W_ - (lo + hi) / 2; y = L_; ax_ = np.abs(x); w = t.nz(1.1, p=1.2); n = t.nz(24, p=2.8); rib = np.sin(y * np.pi / 1.6) * .5
    v = .52 + .07 * n + .05 * w + .05 * rib; c = ramp(v - .16, *WINE); g = ramp(.62 + .10 * n + .08 * w + .08 * rib, *GOLD); band = lambda a, b: sm(a - .7, a + .4, ax_) * sm(b + .7, b - .4, ax_)
    pat = np.maximum.reduce([band(half - 9, half - 5.5), band(half - 20, half - 18.5)]); z = ((y / 11) % 1 - .5) * 11; pat = np.maximum(pat, sm(3.4, 2.4, np.abs(z) + np.abs(ax_ - (half - 14)) * 1.1))      # lozenges between two lines
    z = ((y / 60) % 1 - .5) * 60; near = lambda d, w_: sm(w_ + .5, w_ - .4, d); beam = near(np.abs(z + 15 - .012 * x ** 2), 1.4) * (ax_ < 21); post = near(ax_, 1.5) * (z > -20) * (z < 14); foot = near(np.abs(z - 15), 1.7) * (ax_ < 9); s = np.abs(ax_ - 20); pan = (z > 4) * sm(8, 6.6, np.hypot(s, (z - 4) * 1.5)); cord = near(np.abs(s - (z + 11) * .44), .8) * (z > -10) * (z < 4); knob = near(np.hypot(x, z + 20), 2.4); pat = np.maximum.reduce([pat, beam, post, foot, pan, cord * .8, knob])
    c = mix(c, g, np.clip(pat, 0, 1) * .92); way = np.exp(-(x / (half * .5)) ** 2); worn = sm(.55, 1.5, way + .45 * n + .25 * t.nz(6, p=2)); c = mix(c, c * [.62, .52, .46] + np.array([.10, .075, .05]), worn * .62); fray = sm(1.6, .2, half - ax_ + .8 * t.nz(3, p=1.8)); c = c * (1 - .5 * fray)[..., None]
    return dusty(c, t, q, k, .22, '#8a7c6a'), .22 * w + .5 * pat, np.ones(x.shape)
def scales_(x, z):
    """the sign of the house, about 50 across: x from its middle, z down"""
    a = np.abs(x); near = lambda d, w_: sm(w_ + .5, w_ - .4, d); s = np.abs(a - 20); return np.maximum.reduce([near(np.abs(z + 15 - .012 * x ** 2), 1.4) * (a < 21), near(a, 1.5) * (z > -20) * (z < 14), near(np.abs(z - 15), 1.7) * (a < 9), (z > 4) * sm(8, 6.6, np.hypot(s, (z - 4) * 1.5)), near(np.abs(s - (z + 11) * .44), .8) * (z > -10) * (z < 4) * .8, near(np.hypot(x, z + 20), 2.4)])
def frieze(t, q, k):
    """a carved band: the scales, over and over, between two mouldings"""
    A = q['XYZ'[AX[k[2]][0]]]; Y = q['Y']; lo, hi = Y.min(), Y.max(); mid = (lo + hi) / 2; x = (A / 74 % 1 - .5) * 74; n, f = t.nz(12, p=2.6), t.nz(2.5, p=1.6); sc = scales_(x, mid - Y); post = sm(3.2, 2.2, 37 - np.abs(x)); d = np.minimum(Y - lo, hi - Y); edge = sm(8, 7, d) - .7 * sm(3.4, 2.6, np.abs(d - 4))
    h = 1.6 * np.clip(np.maximum.reduce([sc, post * (d > 7), edge]), 0, 1) + .16 * n + .08 * f; v = .46 + .05 * n + .03 * f + (t.lit(h, .55) - .5) * .95; return ramp(v, *ASHLAR), h, .55 + .45 * np.clip(h, 0, 1)
def planks(t, q, k):
    """a floor walked on for a hundred years"""
    c, h, e = mats.boards(t, q, k, FLOORB, 21); g = sm(.2, 1.6, t.nz(40, p=3) + .4 * t.nz(8, p=2.4)); c = mix(c, c * 1.25 + .02, g * .5); return dusty(c, t, q, k, .20), h, e
def joists(t, q, k):
    c, h, e = mats.boards(t, q, k, OAK, 26); c = c * .8
    if k[0] == 'hall':      # a skylight over the scales, long unwashed
        x, z = q['X'], q['Z'] + 450; ins = np.minimum(168 - np.abs(x), 126 - np.abs(z)); p = 42.; u, v = (x / p + .0) % 1, (z / p) % 1; bar = np.minimum(np.minimum(u, 1 - u), np.minimum(v, 1 - v)) * p; pane = sm(1.6, 3., bar) * sm(3, 5, ins); I = (np.floor(x / p) * 13 + np.floor(z / p) * 57).astype(int); dirt = np.clip(.62 + .16 * t.per(I) + .06 * t.nz(26, p=2.9) - .30 * np.exp(-(bar - 1.6) / 4), .12, 1); gone = t.per(I, 0, 1) > .93
        c = mix(c, hexc('#1a1612') * np.ones_like(c), sm(-7, -5, ins)); q['glow'] = (pane * dirt * np.where(gone, .25, 1.))[..., None] * np.array([.70, .80, .86])
    return c, h, e
FLAGS = ('#14110d', '#3a342b', '#6c6354', '#968c78', '#bcb29c'); WETFLAGS = ('#090a09', '#1f2420', '#3c423a', '#5e6254', '#848472')
mats.MAT.update(lime=lime, chequer=chequer, carpet=carpet, joists=joists, planks=planks, frieze=frieze, ashlar=coursed(ASHLAR, 44, 86), brick=coursed(BRICK, 20, 42), plinth=coursed(PALE, 40, 70), crated=lambda t, q, k: mats.boards(t, q, k, FLOORB, 19, vertical=False),
    flagged=lambda t, q, k: mats.flags(t, q, k, FLAGS, 44), wetflags=lambda t, q, k: mats.flags(t, q, k, WETFLAGS, 52), silt=lambda t, q, k: (lambda c, h, e: (c * [.62, .74, .66], h, e))(*mats.earth(t, q, k)))
FINE.update(('carpet', 'frieze')); mats.SOFT.add('carpet'); mats.WHOLE.update(('joists', 'planks', 'crated'))
def named(obj, m):
    if obj == 'props': return None
    base = m.split('^')[0]; return {'own:plaster': 'lime', 'forest_temple:checkers': 'chequer', 'temple_of_time:carpet': 'carpet', 'temple_of_time:grey_tiles': 'flagged', 'lon_lon_buildings:plaster': 'plinth', 'lon_lon_buildings:boards_f': 'joists' if obj == 'ceilings' else 'planks', 'lon_lon_buildings:boards': 'crated', 'ganons_castle:mosaic': 'wetflags', 'ganons_castle:blocks': 'ashlar', 'ganons_castle:emblems': 'frieze', 'ganons_castle:small_blocks': 'brick', 'floor_a': 'silt'}.get(base)
def pond():
    t = T(64, 64, 9); n, m = t.nz(30, p=2.9), t.nz(9, 5, p=2.4); w = t.warp(t.ridge(20, p=2.6), 3, 12); v = .40 + .10 * n + .06 * m + .32 * sm(.80, .99, w); return lib.box(np.clip(ramp(v, '#0a1f1e', '#1c4440', '#3a6d64', '#6a9c8c', '#c0dccb'), 0, 1), S)
over.WATER[:] = [pond(), .46]
CAND = (1.0, .70, .36); MOOD = dict(amb=(.150, .135, .118), damp=-1., grime=.55, mold=0., crack=.7, worn=.55, gone=0., gain=1.10)
ROOMS = {'porch': 0, 'hall': 1, 'count': 2, 'sort': 3, 'shaft': 4}
room('porch', **MOOD, walk=[(0, 0), (0, 600)], seed=3)
room('hall', **{**MOOD, 'amb': (.135, .138, .145), 'close': .7}, walk=[(0, 0), (0, -300), (-90, -450), (0, -640), (0, -900)], seed=4)
room('count', **{**MOOD, 'amb': (.100, .116, .112), 'damp': .75, 'mold': .45, 'grime': .75, 'crack': 1., 'worn': .5, 'gone': .4}, water=-374, pool=(540, 900, -900, -620), walk=[(560, -380), (980, -560), (980, -900)], seed=5)
room('sort', **{**MOOD, 'amb': (.140, .124, .106)}, walk=[(980, -940), (880, -1240), (880, -1450)], seed=6)
room('shaft', **{**MOOD, 'amb': (.098, .096, .094), 'damp': .3, 'mold': .22, 'grime': .7, 'gone': .5}, seed=7)
AT = {'pan_laden': 'pan_w', 'pan': 'pan_e', 'beam': 'beam', 'needle': 'needle', 'great_weight': 'weight_b', 'ropes': 'ropes', 'rope_down': 'rope', 'rope_above': 'rope_above', 'toll_pan': 'toll', 'toll_beam': 'toll_beam', 'toll_other': 'toll_other'}      # what moves, and the thing that wears it
PLACE_ = json.load(open(os.path.join(FROM, 'places', 'weighhouse', 'place.json'), encoding='utf8'))
for th in PLACE_['things']:
    if th['prefab'].startswith('torches/'): x, y, z = th['at']; lamp(-x, y + 88, z, CAND, 128 if th['id'][0] == 'p' else 165, .82, 5)
lamp(0, 885, -450, (.66, .80, .92), 430, 1.25, 75)      # the skylight
ONLY = [a for a in sys.argv[1:] if a in ROOMS] or list(ROOMS)
over.SIG_ = hashlib.sha1(src('core.py', 'mats.py', 'first.py', 'lib.py') + (lambda x: x[x.index(b'LIME = '):x.index(b'def named(')])(src('painted.py'))).hexdigest()      # the materials; what a room's mood is comes with each face
read(os.path.join(FROM, 'places', 'weighhouse', 'model'), {i: r for r, i in ROOMS.items()}, named)      # all of them, for their walls keep each other's light out
for n in [n for n, g in GROUP.items() if g['key'][0].rstrip('_') not in ONLY]: del GROUP[n]
REST[:] = [x for x in REST if over.LEVEL['rooms'].get(x[5]) in ONLY]; over.LEVEL['rooms'] = {ROOMS[r]: r for r in ONLY}
if __name__ == '__main__':
    if not os.path.exists(WORLD): shutil.copytree(FROM, WORLD)
    else:
        for n in ('scripts', 'models', 'textures'): shutil.copytree(os.path.join(FROM, n), os.path.join(WORLD, n), dirs_exist_ok=True)
    shutil.copy(os.path.join(FROM, 'places', 'weighhouse', 'place.json'), os.path.join(WORLD, 'places', 'weighhouse', 'place.json'))
    p = json.load(open(os.path.join(FROM, 'project.json'), encoding='utf8')); p['name'] = 'The Weighhouse, painted'; json.dump(p, open(os.path.join(WORLD, 'project.json'), 'w'), indent=1)
    print(len(GROUP), 'faces', LEVEL['hidden'], 'hidden', len(BOX), 'boxes', len(REST), 'triangles only lit', flush=True); write(os.path.join(WORLD, 'places', 'weighhouse', 'model'))
    amb = lambda i: 'porch' if i.startswith('toll') else 'shaft' if i in ('rope', 'rope_above') else 'hall'
    for m, i in AT.items():
        x, y, z = next(t for t in PLACE_['things'] if t['id'] == i)['at']; f = os.path.join(WORLD, 'models', m); shutil.copytree(os.path.join(FROM, 'models', m), f, dirs_exist_ok=True); relight(f, (-x, y, z), ROOM[amb(i)]['amb'], 1.25)
