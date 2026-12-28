"""What things are made of, laid for the very face they're on, and what's happened to them since."""
from core import *
import first as F1, heapq, hashlib
STONE = ('#060708', '#1c1e20', '#3e403e', '#6a6a60', '#9a9686'); SLAB = ('#050607', '#17191b', '#333534', '#5a5a52', '#8a877a'); BLACKSTONE = ('#040506', '#101316', '#24282a', '#444846', '#6e6e66')
BONE = ('#120c06', '#40301c', '#83694a', '#bda47a', '#ece0be'); TILE = ('#14160f', '#4a4e3c', '#8c9074', '#bcc0a0', '#e2e4cc'); WOOD = ('#080503', '#22150b', '#463020', '#6c4e34', '#967454'); MORT = ('#0a0908', '#1e1b17', '#38322a', '#544b3e')
FLESH = ('#100304', '#3c0c10', '#7c2426', '#b4524c', '#e09c8c'); BLOOD = ('#080202', '#170605', '#2a0b08', '#3e1410'); RUST = ('#0e0503', '#32140a', '#682c12', '#a0541e'); PAPER = ('#1c1810', '#4c4530', '#847a56', '#b0a57c', '#d2c8a0'); MOLD = ('#020403', '#0a100a', '#1a2416', '#37462a'); IRON = ('#050607', '#16191c', '#30363a', '#565e62', '#8a9294')
def rng_of(k): return int(hashlib.sha1(repr(k).encode()).hexdigest()[:7], 16)
def masonry(t, D, I, U, V, pal, k=.7, deep=.85, rough=.5, uneven=.11, tilt=.35, bevel=1.5, joint=.3, tone=.42, chips=.6):
    return F1.masonry(t, D, I, U, V, pal, k=k, deep=deep, rough=rough, uneven=uneven, tilt=tilt, bevel=bevel, joint=joint, tone=tone, chips=chips)
def stone(t, q, k, pal=STONE, course=26, long=54, foot=36, trim=None):
    H, W = t.h / DENS, t.w / DENS; rows = max(1, round(H / course)); n = max(1, round(W / long)); D, I, U, V = t.bricks(rows, [n, max(1, n - 1), n], jx=.28, jy=.25, wob=.35)
    if k[2] != 1 and foot and H > 70:       # a course of large stones at the bottom
        A = q['XYZ'[AX[k[2]][0]]]; f = q['foot'] + .6 * t.nz(5, p=4); m = f < foot; j = np.floor(A / 88); u = A / 88 - j; d = np.minimum(np.minimum(u, 1 - u) * 88, np.minimum(f, foot - f)) * DENS; D = np.where(m, d, D); I = np.where(m, 9000 + j.astype(int) % 97, I); U = np.where(m, u * 2 - 1, U); V = np.where(m, f / foot * 2 - 1, V)
    c, h, v = masonry(t, D, I, U, V, pal); q['gone_'] = ((t.per(I, 0, 1) > 1 - .06 * ROOM[k[0]]['gone']) & (I < 9000)) * sm(.2, .9, D); return c, h, sm(0, 1.3, D)
def slab(t, q, k, pal=SLAB, size=46):
    D, I, U, V = t.stones(max(3, round(t.w * t.h / (size * DENS) ** 2)), 1.1, wob=.7); c, h, v = masonry(t, D, I, U, V, pal, k=.6, rough=.55, tilt=.25, chips=.8); return c, h, sm(0, 1.3, D)
def flags(t, q, k, pal=SLAB, size=60):
    n, m = max(1, round(t.h / DENS / size)), max(1, round(t.w / DENS / size)); D, I, U, V = t.bricks(n, m, jx=.12, jy=.1, stagger=.5, wob=.3); c, h, v = masonry(t, D, I, U, V, pal, k=.6, rough=.5, tilt=.22, chips=.9); return c, h, sm(0, 1.3, D)
def tiles(t, q, k, pal=TILE, size=20, lost=.10):
    n, m = max(1, round(t.h / DENS / size)), max(1, round(t.w / DENS / size)); D, I, U, V = t.bricks(n, m, jx=0, stagger=0, wob=.06); e = sm(.15, .75, D); r = t.per(I, 0, 1); big = t.nz(26, p=3)
    gone = sm(.0, .05, r + .16 * np.clip(big, -1, 3) - (1.12 - lost)); h = e * (1 - gone) * .9 + .12 * t.per(I) * U + .1 * t.nz(4, p=2.4) * gone
    v = .66 + .05 * t.per(I) + .03 * t.nz(6, p=2) + (t.lit(h, .7) - .5) * .5; c = ramp(v * (.35 + .65 * e), *pal); m_ = ramp(.42 + .13 * t.nz(4, p=2) + (t.lit(h, .9) - .5) * .5, *MORT); c = mix(c, m_, gone); q['gone_'] = 0 * e; return c, h, e * (1 - gone)
def boards(t, q, k, pal=WOOD, wide=17, vertical=None):
    vertical = (t.h > t.w) if vertical is None else vertical; L = (t.w if vertical else t.h) / DENS; n = max(1, round(L / wide)); c, h, v = F1.boards(t, n, pal, vertical=vertical, knots=max(1, int(t.w * t.h / 900)), ends=False, con=.42, tone=.44); return c, h, np.ones(h.shape)
def plaster(t, q, k, pal=PAPER):
    """striped paper, coming off"""
    A = q['XYZ'[AX[k[2]][0]]]; n = t.nz(20, p=2.8); s = sm(.42, .5, np.abs((A / 21) % 1 - .5) * 2) ; f = sm(.30, .20, np.hypot((A / 21) % 1 - .5, ((q['Y'] / 21) % 1 - .5))) * (1 - 0 * s); v = .60 + .05 * n + .035 * t.nz(3, p=1.8) - .10 * s; c = ramp(v, *pal); c = mix(c, ramp(v - .15, '#1a0e0a', '#4a2620', '#7c463a', '#a87060'), f * .75)
    p = t.warp(t.nz(17, 26, p=2.9), 1.2); off = sm(1.05, 1.15, p); edge = sm(.85, 1.08, p) * (1 - off); c = c * (1 + .35 * edge)[..., None]; w = ramp(.38 + .12 * t.nz(5, p=2) + .05 * n, *MORT); c = mix(c, w, off); sh = np.clip(np.roll(1 - off, (S * 2, S), (0, 1)) - (1 - off), 0, 1); c = c * (1 - .5 * sh)[..., None]; return c, .3 * (1 - off), np.ones(p.shape)
def linen(t, q, k):
    """a tablecloth: creased on top, in folds down its sides"""
    n, w = t.nz(30, p=3), t.nz(1.3, p=1.4); A = q['XYZ'[AX[k[2]][0]]]
    if k[2] != 1: u = A / 15 + .5 * t.nz(60, 400, p=3); h = 2.4 * np.sin(u * 2 * np.pi / 2.2) + 1.2 * np.sin(u * 2 * np.pi / 1.3 + 1)
    else: h = 2.6 * sm(.72, 1., t.warp(t.ridge(46, p=3.2), 5, 24)) + .5 * n; h = h - 1.3 * sm(.03, 0, np.abs((q['Z'] / 118) % 1 - .5)) - 1.3 * sm(.02, 0, np.abs(q['X'] / 118))
    v = .60 + (t.lit(h, .6) - .5) * .75 + .035 * n + .03 * w; c = ramp(v, '#0e0a07', '#33291d', '#655943', '#8c7f62', '#ab9f82'); s1 = sm(.5, 1.9, t.nz(24, p=2.7)); c = mix(c, c * [.74, .60, .42], s1 * .8)
    ring = t.stones(max(2, int(t.w * t.h / DENS ** 2 / 9000)), wob=.6)[0]; c = mix(c, c * [.55, .30, .24], np.exp(-((ring - 1.1) / .16) ** 2) * sm(-.2, .8, t.nz(50, p=3)) * .7); return c, .5 * h, np.ones(h.shape)
def earth(t, q, k):
    n = t.nz(12, p=2.4); f = t.nz(3, p=1.7); h = .6 * n + .25 * f; v = .40 + (t.lit(h, .7) - .5) * .6 + .06 * n; return ramp(v, '#080604', '#1c150d', '#3a2d1d', '#5e4b34', '#86704e'), h, sm(-1, 1, n)
def iron(t, q, k):
    n = t.nz(9, p=2.4); f = t.nz(2.5, p=1.6); v = .45 + .08 * n + .05 * f; return mix(ramp(v, *IRON), ramp(v + .05, *RUST), sm(.1, 1.1, t.nz(7, p=1.9)) * .85), .2 * n, np.ones(n.shape)
# ---- bones
def stamp(M, x, y, r, rot, fn, r_):
    """fn(u, v) -> mask, height, dark: put on the maps M where it's highest"""
    h, d, c = M; R = int(r * 1.5) + 2; y0, y1, x0, x1 = int(y) - R, int(y) + R, int(x) - R, int(x) + R; H, W = h.shape
    ys, xs = np.arange(max(y0, 0), min(y1, H)), np.arange(max(x0, 0), min(x1, W))
    if not len(ys) or not len(xs): return
    X, Y = np.meshgrid((xs + .5 - x) / r, (ys + .5 - y) / r); u, v = X * np.cos(rot) + Y * np.sin(rot), -X * np.sin(rot) + Y * np.cos(rot); m, z, k = fn(u, v); z = z * r / S + r_[0]; s = np.s_[ys[0]:ys[-1] + 1, xs[0]:xs[-1] + 1]; g = m & (z > h[s]); h[s] = np.where(g, z, h[s]); d[s] = np.where(g, k, d[s]); c[s] = np.where(g, r_[1], c[s])
def skull(u, v):
    a = 1 - (u / .86) ** 2 - ((v + .22) / .80) ** 2; b = 1 - np.maximum(np.abs(u) / .52, np.abs(v - .62) / .46) ** 4; ch = 1 - ((np.abs(u) - .52) / .24) ** 2 - ((v - .30) / .22) ** 2; m = (a > 0) | (b > 0) | (ch > 0); z = np.maximum(np.maximum(np.sqrt(np.maximum(a, 0)) * .85, np.maximum(b, 0) ** .5 * .55), np.maximum(ch, 0) ** .5 * .62)
    e = np.minimum(np.hypot((np.abs(u) - .345) / .27, (v - .10 - .10 * (np.abs(u) - .345)) / .25), np.hypot(u / (.10 + .12 * np.clip((v - .28) / .3, 0, 1)), (v - .46) / .17)); k = sm(1.12, .82, e); z = z - .45 * k; tooth = (v > .76) & (v < 1.02) & (np.abs(u) < .42); k = np.maximum(k, tooth * sm(.45, .9, np.abs(np.sin(u * 22))) * .85); k = np.maximum(k, sm(.035, .0, np.abs(v - .80)) * (np.abs(u) < .42) * .7); return m, z, k
def knob(u, v):
    a = np.minimum(np.hypot(u + .34, v * 1.05), np.hypot(u - .34, v * 1.05)) / .66; m = a < 1; return m, np.sqrt(np.maximum(1 - a ** 2, 0)) * .8, .35 * sm(.16, .0, np.abs(u)) * (np.abs(v) < .5)
def shaft(u, v):
    w = .13 + .10 * sm(.6, 1.0, np.abs(u)); m = (np.abs(v) < w) & (np.abs(u) < 1.1); return m, np.sqrt(np.maximum(1 - (v / w) ** 2, 0)) * .22, 0 * u
def finish_bones(t, M, base):
    h, d, c = M; h = np.where(h < -50, base, h); g = t.nz(3, p=2); v = .55 + (t.lit(h, .42) - .5) * .62 + .03 * g + .05 * c + .05 * t.nz(16, p=3); ao = np.clip(t.cav(h, 1.8), -2.6, .8); v = v + .11 * ao; v = v * (1 - .88 * d); col = ramp(v, *BONE); return mix(col, ramp(v * .9, '#0a0805', '#2a2216', '#5c5038', '#8c7c58'), sm(-.2, 1.2, c) * .6), h, sm(base, base + 1.5, h)
def bones(t, q, k, R=17., rows='skkk'):
    """courses of skulls between courses of thigh bones laid end on"""
    r = t.r; f = DENS * S; M = [np.full((t.h * S, t.w * S), -99.), np.zeros((t.h * S, t.w * S)), np.zeros((t.h * S, t.w * S))]; y = t.h * S + 2.; j = 0
    while y > -R * f * 2:
        s = rows[j % len(rows)] == 's'; j += 1
        if s:
            y -= R * f * .92; x = r.uniform(0, 1) * R * f
            while x < t.w * S + R * f: stamp(M, x, y + r.normal(0, 1), R * f * r.uniform(.92, 1.06), r.normal(0, .13), skull, (r.uniform(0, .8), r.normal())); x += R * f * r.uniform(1.62, 1.85)
            y -= R * f * .88
        else:
            b = 6.6 * f; y -= b * .75; x = (j % 2) * b * .9
            while x < t.w * S + b: stamp(M, x, y + r.normal(0, .8), b * r.uniform(.9, 1.12), r.normal(0, .5), knob, (r.uniform(-.8, .6), r.normal())); x += b * r.uniform(1.45, 1.75)
            y -= b * .75
    q['gone_'] = 0 * M[0]; return finish_bones(t, M, -1.5)
def bonefloor(t, q, k):
    c0, h0, e0 = earth(t, q, k); r = t.r; f = DENS * S; M = [np.full(h0.shape, -99.), np.zeros(h0.shape), np.zeros(h0.shape)]; n = int(t.w * t.h / DENS ** 2 / 2600)
    dc = q['dc']; ys = r.uniform(0, h0.shape[0], n * 3); xs = r.uniform(0, h0.shape[1], n * 3); N = 0
    for x, y in zip(xs, ys):
        if r.uniform() > .10 + 1.2 * np.exp(-dc[int(y), int(x)] / 26): continue
        if r.uniform() < .25: stamp(M, x, y, 14 * f * r.uniform(.8, 1.1), r.uniform(0, 6.28), skull, (r.uniform(-1.8, -.4), r.normal()))
        else: stamp(M, x, y, 21 * f * r.uniform(.7, 1.1), r.uniform(0, 6.28), shaft, (r.uniform(-.6, .1), r.normal()))
    m = M[0] > h0 * .5 - .3; c, h, _ = finish_bones(t, M, 0.); m = sm(0, 1, lib.gaussian_filter(m.astype(float), .6) * 1.6 - .3); sh = np.clip(np.roll(m, (S, S // 2 + 1), (0, 1)) - m, 0, 1); return mix(c0 * (1 - .6 * sh)[..., None], c * .85, m), h0, e0
def flesh(t, q=None, k=None, wet=1.):
    big = lambda a: min(a, t.w * 1.5); n = t.nz(big(26), p=4.5); fo = t.warp(t.ridge(big(30), big(20), p=4.6), 3.5, 18); f2 = t.warp(t.ridge(big(13), big(9), p=4.4), 2., 12); fib = t.warp(t.nz(2.2, big(26), p=3), 3., 16); v1 = t.warp(t.ridge(big(38), p=4.4), 4., 15); ve = sm(.962, .992, v1); v2 = t.warp(t.ridge(big(20), p=4.2), 2.5, 10); vs = sm(.975, .996, v2)
    h = 3.4 * n - 3.0 * sm(.80, 1., fo) - .9 * sm(.86, 1., f2) + .22 * fib + 1.5 * ve + .7 * vs; l = t.lit(h, .55); v = .43 + (l - .5) * .85 + .045 * fib + .03 * n - .20 * sm(.86, 1., fo) - .07 * sm(.9, 1., f2); c = ramp(v, *FLESH); c = mix(c, ramp(v * .95, '#08040c', '#281230', '#54284c', '#8a546c'), np.maximum(ve * .7, vs * .5)); y = sm(.7, 2., t.nz(big(16), p=4)); c = mix(c, ramp(v + .05, '#1c1006', '#5c3c1c', '#a87c48', '#dcc08c'), y * .4)
    g = sm(.70, .92, l + .04 * fib) * wet; return c + g[..., None] * np.array([.50, .40, .36]) * .8, h, sm(-1.5, .5, n)
DAMASK = ('#070202', '#1e0907', '#4a1a14', '#74342a', '#a05a48')
MAT = dict(linen=linen, damask=lambda t, q, k: plaster(t, q, k, DAMASK), stone=stone, blackstone=lambda t, q, k: stone(t, q, k, BLACKSTONE, 40, 84, 0), slab=slab, flags=flags, tile=tiles, tilefloor=lambda t, q, k: tiles(t, q, k, ('#0c0e0a', '#33372c', '#666a56', '#94977c', '#bcbea4'), 26, .13), boards=boards, plaster=plaster, earth=earth, iron=iron, bone=bones, bonefloor=bonefloor, skulls=lambda t, q, k: bones(t, q, k, 17., 's'), flesh=flesh,
 black_=lambda t, q, k: (0 * np.stack([t.x] * 3, -1), 0 * t.x, 1 + 0 * t.x), stonebig=lambda t, q, k: stone(t, q, k, STONE, 34, 70, 0), wax=lambda t, q, k: (ramp(.6 + .06 * t.nz(6), '#2c2010', '#7c6844', '#c0ac7c', '#ece0b8'), 0 * t.x, 1 + 0 * t.x))
SOFT = {'flesh', 'linen', 'earth', 'bone', 'skulls', 'bonefloor', 'wax'}      # these don't chip, wear bright at their edges or hold puddles
WHOLE = {'iron', 'boards', 'plaster', 'damask'}      # these don't crack
# ---- what's been done to them
def segs(pts):
    return list(zip(pts, pts[1:]))
def polydist(X, Y, pts):
    d = np.full(X.shape, 1e9)
    for (a, b), (c, e) in segs(pts): u = np.clip(((X - a) * (c - a) + (Y - b) * (e - b)) / ((c - a) ** 2 + (e - b) ** 2 + 1e-6), 0, 1); d = np.minimum(d, np.hypot(X - a - u * (c - a), Y - b - u * (e - b)))
    return d
FONT = {'A': [(0, 0, .5, 1), (.5, 1, 1, 0), (.2, .4, .8, .4)], 'B': [(0, 0, 0, 1), (0, 1, .8, .8), (.8, .8, 0, .55), (0, .55, .9, .3), (.9, .3, 0, 0)], 'C': [(1, .9, .3, 1), (.3, 1, 0, .5), (0, .5, .3, 0), (.3, 0, 1, .1)], 'D': [(0, 0, 0, 1), (0, 1, .9, .6), (.9, .6, .8, .2), (.8, .2, 0, 0)], 'E': [(0, 0, 0, 1), (0, 1, .9, 1), (0, .5, .7, .5), (0, 0, .9, 0)], 'G': [(1, .9, .3, 1), (.3, 1, 0, .5), (0, .5, .3, 0), (.3, 0, 1, .1), (1, .1, 1, .45), (1, .45, .6, .45)], 'H': [(0, 0, 0, 1), (1, 0, 1, 1), (0, .5, 1, .5)], 'I': [(.5, 0, .5, 1)], 'K': [(0, 0, 0, 1), (.9, 1, 0, .45), (0, .45, .9, 0)], 'L': [(0, 1, 0, 0), (0, 0, .9, 0)], 'M': [(0, 0, 0, 1), (0, 1, .5, .4), (.5, .4, 1, 1), (1, 1, 1, 0)], 'N': [(0, 0, 0, 1), (0, 1, 1, 0), (1, 0, 1, 1)], 'O': [(.5, 1, 0, .5), (0, .5, .5, 0), (.5, 0, 1, .5), (1, .5, .5, 1)], 'P': [(0, 0, 0, 1), (0, 1, .9, .75), (.9, .75, 0, .5)], 'R': [(0, 0, 0, 1), (0, 1, .9, .75), (.9, .75, 0, .5), (.2, .5, .9, 0)], 'S': [(.9, 1, .1, .8), (.1, .8, .9, .35), (.9, .35, 0, 0)], 'T': [(0, 1, 1, 1), (.5, 1, .5, 0)], 'U': [(0, 1, .1, .1), (.1, .1, .9, .1), (.9, .1, 1, 1)], 'V': [(0, 1, .5, 0), (.5, 0, 1, 1)], 'W': [(0, 1, .25, 0), (.25, 0, .5, .6), (.5, .6, .75, 0), (.75, 0, 1, 1)], 'Y': [(0, 1, .5, .5), (1, 1, .5, .5), (.5, .5, .5, 0)], "'": [(.5, 1, .4, .75)]}
def seen_mirrored(k):
    """whether whoever looks at this face sees its picture's right as left"""
    N = np.zeros(3); N[k[2]] = k[3] * (-1 if k[2] == 0 else 1); right = np.cross(-N, [0, 1, 0]); a = AX[k[2]][0]; d = np.zeros(3); d[a] = -1 if a == 0 else 1; return right @ d < 0
def marks(k, q, t):
    """hands, tallies, scratches, drags: three layers, blood, cuts and black"""
    ms = [m for kk, v in MARK.items() for m in v if kk == (k[0], k[2], k[3], k[4])]; H, W = t.h * S, t.w * S; out = {}
    if not ms: return out
    p0, p1, q0, q1 = q['ext']; f = DENS * S; im = {n: Image.new('L', (W * 2, H * 2)) for n in ('blood', 'cut', 'black')}; d = {n: ImageDraw.Draw(i) for n, i in im.items()}; r = np.random.default_rng(rng_of(k)); px = lambda a, b: ((a - p0) / (p1 - p0) * W * 2, ((b - q0) if k[2] == 1 else (q1 - b)) / (q1 - q0) * H * 2); F = f * 2; mir = k[2] != 1 and seen_mirrored(k)
    def line(l, pts, w, v=255):
        P = [px(*p) for p in pts]; d[l].line(P, fill=int(v), width=max(1, int(round(w * F))), joint='curve')
        for x, y in (P[0], P[-1]): e = w * F / 2; d[l].ellipse([x - e, y - e, x + e, y + e], fill=int(v))
    def blob(l, a, b, rx, v=255, ry=None): x, y = px(a, b); ry = ry or rx; d[l].ellipse([x - rx * F, y - ry * F, x + rx * F, y + ry * F], fill=int(v))
    for m in ms:
        n, a, b, *z = m
        if n == 'hand':      # size, turn, layer, how far it slid down
            s, turn, l, slide = (z + [1., 0., 'blood', 0.][len(z):])[:4]; s = s * 1.3; e = lambda x, y: (a + s * (x * np.cos(turn) - y * np.sin(turn)), b + s * (x * np.sin(turn) + y * np.cos(turn))); sd = r.choice([-1, 1]); v = r.uniform(190, 255)
            for i, (fx, fl) in enumerate(((-4.4, 7.), (-1.6, 9.4), (1.4, 9.2), (4.3, 6.8))): line(l, [e(fx * sd, 2.5), e(fx * sd * 1.5, 2.5 + fl)], 1.5 * s, v)
            line(l, [e(4 * sd, -2), e(8 * sd, 2.5)], 1.8 * s, v); x, y = e(0, 0); blob(l, x, y, 4.3 * s, v, 4.6 * s)
            if slide:
                for fx in (-3.4, -1.2, 1.1, 3.3): L_ = slide * r.uniform(.6, 1.1); line(l, [e(fx, 1), (a + s * fx + r.normal(0, 1.5), b - L_)], 1.5 * s, v * .72)
        if n == 'tally':     # how many bundles across, rows, size
            c, rw, s = z
            for j in range(rw):
                x = a + r.uniform(0, s)
                for i in range(c):
                    y = b - j * s * 1.5 + r.normal(0, .8)
                    for g in range(4): line('cut', [(x + g * s * .22 + r.normal(0, .25), y), (x + g * s * .22 + r.normal(0, .5), y + s * r.uniform(.85, 1.1))], 1.15, r.uniform(150, 255))
                    if r.uniform() < .9: line('cut', [(x - s * .15, y + s * .2), (x + s * .85, y + s * .8)], 1.15, 230)
                    x += s * r.uniform(1.2, 1.5)
        if n == 'claw':      # length, angle, how many
            L_, an, c = z; dx, dy = np.cos(an), np.sin(an)
            for i in range(c): o = (i - c / 2) * r.uniform(2.6, 3.4); P = [(a - dy * o + dx * u * L_ + r.normal(0, .5), b + dx * o + dy * u * L_ + r.normal(0, .5)) for u in np.linspace(r.uniform(0, .12), r.uniform(.8, 1), 5)]; line('cut', P, 1.5, r.uniform(190, 255))
        if n == 'text':
            s, l = z[1], (z[2] if len(z) > 2 else 'cut'); x = 0.; w_ = z[0][::1]
            for ch in w_:
                for (x0, y0, x1, y1) in FONT.get(ch, []):
                    j = r.normal(0, .05, 4); g = lambda u, v: (a + (-1 if mir else 1) * (x + u) * s, b + v * s * 1.35)
                    line(l, [g(x0 * .8 + j[0], y0 + j[1]), g(x1 * .8 + j[2], y1 + j[3])], s * (.19 if l == 'blood' else .15), r.uniform(215, 255))
                x += 1.15 if ch != ' ' else .8
        if n == 'eye':
            s = z[0]; l = z[1] if len(z) > 1 else 'black'
            for j in range(3): line(l, [(a + s * np.cos(u) * r.uniform(.92, 1.06), b + s * .5 * np.sin(u) * (1 + .15 * r.normal())) for u in np.linspace(0, 6.4, 14)], .8 + s * .02, 230)
            for j in range(5): line(l, [(a + s * .34 * np.cos(u) * r.uniform(.5, 1.1), b + s * .34 * np.sin(u) * r.uniform(.5, 1.1)) for u in np.linspace(0, 6.4, 12)], 1. + s * .03, 255)
        if n == 'stick':       # how a child draws: the family hand in hand, and somebody much too tall
            s = z[0]; x = a - s * 1.1
            for hgt, arm in ((.62, .24), (.5, .24), (1.55, .75), (.4, .2)):
                H_ = s * hgt; hd = min(H_ * .17, s * .14); j = lambda: r.normal(0, s * .012); l = 'black'; w_ = .9 + s * .008
                line(l, [(x + j(), b - s * .5 + H_ * .36), (x + j(), b - s * .5 + H_ * .82)], w_); line(l, [(x, b - s * .5 + H_ * .36), (x - s * .10, b - s * .5 + j())], w_); line(l, [(x, b - s * .5 + H_ * .36), (x + s * .10, b - s * .5 + j())], w_); line(l, [(x - s * arm, b - s * .5 + H_ * .70 - s * arm * 1.1), (x, b - s * .5 + H_ * .74), (x + s * arm, b - s * .5 + H_ * .70 - s * arm * 1.1)], w_)
                line(l, [(x + hd * np.cos(u) * r.uniform(.92, 1.08), b - s * .5 + H_ * .82 + hd + hd * np.sin(u) * r.uniform(.92, 1.08)) for u in np.linspace(0, 6.5, 12)], w_)
                if hgt > 1: [line('blood', [(x + e_ * hd * .4 + r.normal(0, hd * .12), b - s * .5 + H_ * .82 + hd * 1.2 + r.normal(0, hd * .12)) for _ in range(6)], w_) for e_ in (-1, 1)]; line('blood', [(x - hd * .7, b - s * .5 + H_ * .82 + hd * .6), (x, b - s * .5 + H_ * .82 + hd * .35), (x + hd * .7, b - s * .5 + H_ * .82 + hd * .6)], w_ * 1.4)
                x += s * (.52 if hgt < 1 else .72)
        if n == 'pool': blob('blood', a, b, z[0], 235, z[0] * (z[1] if len(z) > 1 else .8)); [blob('blood', a + z[0] * r.normal(0, .8), b + z[0] * r.normal(0, .7), z[0] * r.uniform(.1, .45), 225) for _ in range(9)]
        if n == 'splat':
            for _ in range(int(z[1]) if len(z) > 1 else 40): u = r.uniform(0, 6.28); R_ = z[0] * r.exponential(.45); blob('blood', a + R_ * np.cos(u), b + R_ * np.sin(u), z[0] * .05 * r.exponential(1) + .4, r.uniform(140, 240))
        if n == 'drag':      # points, how wide: something heavy was pulled along here
            P, wd = z[0], z[1]
            for i in range(int(wd * 1.3)): o = r.normal(0, wd * .36); v = r.uniform(50, 190) * np.exp(-(o / wd) ** 2); line('blood', [(x + o + r.normal(0, .8), y + o * .5 + r.normal(0, .8)) for x, y in P], r.uniform(.5, 2.2), v)
        if n == 'feet':      # points: bare feet, one before the other
            P = np.array(z[0], float); sd = 1
            for (x0, y0), (x1, y1) in segs([tuple(p) for p in P]):
                L_ = np.hypot(x1 - x0, y1 - y0); ux, uy = (x1 - x0) / L_, (y1 - y0) / L_
                for u in np.arange(0, L_, 19): sd = -sd; x, y = x0 + ux * u - uy * sd * 5, y0 + uy * u + ux * sd * 5; line('blood', [(x - ux * 3.5, y - uy * 3.5), (x + ux * 3.5, y + uy * 3.5)], 4., 170); [blob('blood', x + ux * 7.6 - uy * o, y + uy * 7.6 + ux * o, .95, 180) for o in (-2, -.7, .6, 1.9)]
    for n, i in im.items(): out[n] = np.asarray(i.resize((W, H), Image.BOX)).astype(np.float32) / 255
    return out
def crack(q, t, n, r):
    e, no = lib.box(q['e'], S)[..., 0], lib.box(q['n3'], S)[..., 0]; w, h = t.w, t.h; cost = .12 + .9 * e + .35 * np.maximum(no + .6, 0); im = Image.new('F', (w * S, h * S)); d = ImageDraw.Draw(im); dv = lib.box(q['dv'], S)[..., 0]; dc = lib.box(q['dc'], S)[..., 0]; edge = np.argwhere((dv < 6) | (dc < 5))
    for _ in range(n):
        s = tuple(edge[r.integers(len(edge))][::-1]) if len(edge) else (int(r.integers(w)), 0); L_, an = r.uniform(25, 75), r.uniform(0, 6.28); g = int(np.clip(s[0] + L_ * np.cos(an), 0, w - 1)), int(np.clip(s[1] + L_ * np.sin(an), 0, h - 1)); dist = {s: 0.}; prev = {}; Q = [(0., s)]
        while Q:
            c0, c = heapq.heappop(Q)
            if c == g: break
            if c0 > dist[c]: continue
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    x, y = c[0] + dx, c[1] + dy
                    if (dx or dy) and 0 <= x < w and 0 <= y < h:
                        nc = c0 + cost[y, x] * (1.414 if dx and dy else 1)
                        if nc < dist.get((x, y), 1e9): dist[(x, y)] = nc; prev[(x, y)] = c; heapq.heappush(Q, (nc, (x, y)))
        path = [g]
        while path[-1] in prev: path.append(prev[path[-1]])
        pts = [((x + .5 + r.uniform(-.3, .3)) * S, (y + .5 + r.uniform(-.3, .3)) * S) for x, y in path[::-1]]
        for i, (a, b) in enumerate(zip(pts, pts[1:])): d.line([a, b], fill=1., width=max(1, int(round((1.6 - 1.2 * i / len(pts)) * S))))
    return np.asarray(im).astype(np.float32)
def expose(c, mood): return 1 - np.exp(-c * 3.6 * mood.get('gain', 1.))
def paint(k):
    global DENS
    was = DENS; DENS = ROOM[k[0]].get('dens', was)
    try: return paint_(k)
    finally: DENS = was
def paint_(k):
    """one face: its picture, light and all"""
    q = measure(k); w, h = q['w'], q['h']; t = T(w, h, rng_of(k)); mood = ROOM[k[0]]; b = members()[k][0]; mat = b['mat']; X, Y, Z = q['X'], q['Y'], q['Z']; top = k[2] == 1 and k[3] == 1; under = k[2] == 1 and k[3] == -1; side = k[2] != 1
    c, hh, e = MAT[mat](t, q, k); q['e'] = e
    for n, s in dict(n1=(34, 34, 3), n2=(12, 12, 2.6), n3=(4, 4, 2.2), n4=(1.6, 1.6, 1.5), st=(2.2, 80, 2.4), st2=(7, 120, 3)).items(): q[n] = t.nz(min(s[0], w * 2), min(s[1], h * 2), p=s[2])
    n1, n2, n3, n4 = q['n1'], q['n2'], q['n3'], q['n4']; hard = mat not in SOFT; r = np.random.default_rng(rng_of(k) + 1); corner, edge = np.exp(-q['dc'] / 20), np.exp(-q['dv'] / 5)
    way = np.exp(-(polydist(X, Z, mood['walk']) / 38) ** 2) if top and mood['walk'] else 0 * X; wet = np.zeros(X.shape)
    if mood['pool']: x0, x1, z0, z1 = mood['pool']; wet = np.exp(-np.hypot(np.maximum(np.maximum(x0 - X, X - x1), 0), np.maximum(np.maximum(z0 - Z, Z - z1), 0)) / 60) * np.exp(-np.maximum(Y - mood['water'], 0) / 60)
    if hard and mood['worn']:
        m = sm(.50, .74, edge + .20 * n2 + .13 * n3 + .15 * way) * mood['worn']; c = c * (1 - .4 * lib.gaussian_filter(np.clip(np.roll(m, (S + 1, S // 2), (0, 1)) - m, 0, 1), .5))[..., None]; c = mix(c, c * 1.6 + .035, m * .8)
        if top: c = mix(c, c * 1.25 + .02, sm(.4, .95, way + .1 * n2) * .7)
    area = w * h / DENS ** 2
    if hard and mat not in WHOLE:
        if 'gone_' in q: g = q['gone_']; c = c * (1 - .72 * g)[..., None]
        nc = r.poisson(area / 52000 * mood['crack']); 
        if nc and min(w, h) > 14: a = t.blur(crack(q, t, nc, r), .12); c = c * (1 + .3 * np.clip(np.roll(a, (S // 2 + 1, S // 2), (0, 1)) - a, 0, 1))[..., None]; c = c * (1 - .9 * np.clip(a * 1.3, 0, 1))[..., None]
    if side:      # what ran down
        s = sm(-.1, 1.3, q['st'] + .6 * q['st2']) * np.exp(-q['up'] / 70) * (q['up'] < 380) * mood['damp'] * 1.3; c = c * (1 - .7 * np.clip(s, 0, 1))[..., None]
        if mood['blood']: s2 = sm(.6, 1.6, np.roll(q['st'], 37 * S, 1) + .7 * np.roll(q['st2'], 11, 1)) * np.exp(-q['up'] / 90) * mood['blood']; c = mix(c, ramp(.5 + .2 * n3, *BLOOD), np.clip(s2, 0, 1) * .75)
        g = np.exp(-q['foot'] / 24) * (.75 + .25 * n2) * mood['grime']; c = mix(c, c * np.array([.34, .30, .24]), np.clip(g, 0, 1))
    m = (1.05 * corner + .75 * wet + .25 * n1 + .18 * n2 + .1 * n3 + .22 * (1 - e) - .7 * way) * (mood['mold'] + .25)     # black mould: a haze of it, and spots
    if mood['mold']:
        a = sm(.42, 1.25, m); D = t.stones(max(6, int(w * h / 26)), wob=.5)[0]; sp = sm(1.1, 2.2, D + .5 * n3) * sm(.36, .62, m); c = mix(c, ramp(.35 + .12 * n3, *MOLD), np.clip(a * .66 + sp * .6, 0, .84))
    if top and hard or mat == 'earth':      # standing water, dark and smooth, with a lit rim
        p = n1 * .55 + n2 * .28 + .9 * corner + .6 * wet - .55 * way + .3 * (1 - e) - (1.55 - .8 * mood['damp']); a = sm(0, .10, p); rim = sm(-.10, -.01, p) * (1 - a); c = c * (1 - .45 * rim)[..., None]; c = mix(c, c * .30 + np.array([.012, .017, .02]) + (.05 * sm(.8, 1.6, t.nz(14, 5, p=3)))[..., None], a)
    if side and mood['water'] is not None and Y.min() < mood['water'] + 12: d = Y - mood['water'] + 1.5 * n2; c = c * (.35 + .65 * sm(-2, 14, d))[..., None]; c = mix(c, hexc('#8a8468') * np.ones_like(c), sm(1.8, .4, np.abs(d - 9)) * .28 * sm(-.5, .8, n3))
    if mood.get('flesh') and mat not in ('flesh', 'iron'):
        f0, f1 = mood['flesh_'] if 'flesh_' in mood else (mood['flesh'], mood['flesh']); z0, z1 = mood['span']; am = f0 + (f1 - f0) * np.clip(((Y if mood.get('span_y') else Z) - z0) / (z1 - z0), 0, 1); fc, fh, _ = MAT['flesh'](t, q, k); g = .55 * n1 + .3 * n2 + .16 * n3 + .5 * corner - .25 * (e < .3) - 1.0 * way; lv = 1.75 - 2.6 * am; a = sm(lv, lv + .16, g); ring = sm(lv - .5, lv, g) * (1 - a); c = c * (1 - .62 * ring)[..., None]; c = mix(c, c * np.array([1.0, .5, .45]), ring * .7); c = mix(c, fc * (.72 + .28 * sm(lv, lv + .7, g))[..., None], a)
    M = marks(k, q, t)
    if M:
        a = np.clip(t.blur(M['blood'], .22) * (1 + .5 * n3) - .06 * (n4 > 1), 0, 1); c = mix(c, ramp(.42 + .22 * n3 - .25 * a + .1 * e, *BLOOD) * (.6 + .5 * c.mean(-1, keepdims=True) / .3).clip(.6, 1.6), sm(.12, .6, a) * .92)
        a = np.clip(t.blur(M['cut'], .12) * 1.5, 0, 1); lo = np.clip(np.roll(a, (-S // 2, -S // 2), (0, 1)) - a * .6, 0, 1); c = c * (1 - .85 * lo)[..., None]; pale = (hexc('#c89c64') if mat == 'boards' else hexc('#b4ac98')) * (.72 + .12 * n3)[..., None].clip(.4, 1); c = mix(c, pale, sm(.15, .7, a) * .88); c = mix(c, c * .06, np.clip(t.blur(M['black'], .15) * (1.05 + .3 * n3), 0, 1) * .92)
    for p in PRESS.get(k, []):      # something leans on it from behind
        A = q['XYZ'[AX[k[2]][0]]]; hh = press_(*p, A, Y); hh = gaussian_filter(hh, S * .7); u = 1 / (S * DENS); gy, gx = np.gradient(hh, u); hs = np.clip(1 - .62 * gy - .22 * gx, .16, 1.55); cv = np.clip(1 + .16 * (hh - gaussian_filter(hh, 3.2 / u)), .30, 1.25); c = c * (1 + (hs * cv - 1) * sm(0, 1.2, np.abs(gx) + np.abs(gy) + hh))[..., None]
    ao = np.clip((q['ao'] - .22) / .6, 0, 1); nr = np.clip((q['near'] - .3) / .65, 0, 1); f = (.25 + .75 * ao) * (.42 + .58 * nr); c = c * np.stack([f, f ** 1.03, f ** .95], -1)
    tx = lib.box(np.clip(c, 0, 1.6), S); lum = tx @ np.array([.3, .59, .11]); tx = tx + .4 * (lum - lib.gaussian_filter(lum, .8))[..., None]
    n = 1.0 if top else (.6 if under else .82); L = q['L'] + np.array(mood['amb']) * n * (.35 + .65 * q['aol'])[..., None] * 1.5; o = expose(np.clip(tx, 0, 1) * L, mood); return k, np.maximum(o, lib.box(q['glow'], S)) if 'glow' in q else o, q['ext']      # glow: what shines by itself
