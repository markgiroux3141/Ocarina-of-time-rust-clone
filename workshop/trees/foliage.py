"""What's on a tree: its bark and its sprays, all on one picture, so that a tree is one material and a wood is drawn in a few goes.

Everything is drawn six times as large and made smaller. Sprays hang from the middle of their upper edge."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt
sys.path[:0] = [p for p in (os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'craft'),) if p not in sys.path]
from land import noise
from lib import hexc, ramp
Q = 6
OAK = ('#0e1c0a', '#234214', '#42701f', '#6c9a30', '#a8c454')
ASH = ('#14220c', '#2f4f18', '#567c26', '#86a838', '#bccf62')
DARK = ('#08140c', '#14301a', '#285028', '#46742e', '#7ca048')
RUST = ('#1f1006', '#54290c', '#94501a', '#c4822c', '#e8b858')
FIR = ('#06100c', '#12281c', '#24462e', '#406a40', '#7a9c5c')
SNOW = ('#56687e', '#8497ae', '#b4c4d6', '#dbe6f0', '#f6faff')
WOOD = dict(oak=('#120d08', '#2f2415', '#54432a', '#7c6844', '#a8946a'), fir=('#100a07', '#2b1c13', '#4b3423', '#6f5238', '#957555'), grey=('#14130f', '#332f26', '#5a5444', '#857d66', '#b0a78c'), pale=('#231c12', '#4c4028', '#7d6c48', '#aa976c', '#d4c49a'))
def tone(v, pal): return tuple(int(x) for x in np.clip(ramp(np.array([v]), *pal)[0], 0, 1) * 255)
class Pad:
    def __init__(s, w, h, seed): s.w, s.h, s.r = w, h, np.random.default_rng(seed); s.im = Image.new('RGBA', (w * Q, h * Q)); s.d = ImageDraw.Draw(s.im)
    def poly(s, P, c): s.d.polygon([(float(x) * Q, float(y) * Q) for x, y in P], fill=(*c, 255))
    def line(s, P, w0, w1, c):
        """a stroke that runs from one width to another"""
        P = np.asarray(P, float); t = np.gradient(P, axis=0); t /= np.maximum(np.linalg.norm(t, axis=1), 1e-9)[:, None]; n = np.stack([-t[:, 1], t[:, 0]], 1) * np.linspace(w0, w1, len(P))[:, None] / 2; s.poly(np.concatenate([P + n, (P - n)[::-1]]), c)
    def leaf(s, x, y, L, a, w, v, pal):
        """one leaf from (x, y), pointing a (0: down), its two halves not equally light, on a dark edge"""
        d, n = np.array([np.sin(a), np.cos(a)]), np.array([np.cos(a), -np.sin(a)]); t = np.linspace(0, 1, 7); b = w * np.sin(np.pi * t ** .8) ** .9; o = np.array([x, y]); M = o + np.outer(t * L, d); e = .7
        s.poly(np.concatenate([M + np.outer(b + e, n), (M - np.outer(b + e, n))[::-1]]), tone(v - .24, pal)); s.poly(np.concatenate([M + np.outer(b, n), M[::-1]]), tone(v + .07, pal)); s.poly(np.concatenate([M - np.outer(b, n), M[::-1]]), tone(v - .05, pal))
    def out(s, least=.42):
        a = np.asarray(s.im, float) / 255; k = a[..., 3:]; f = lambda x: x.reshape(s.h, Q, s.w, Q, -1).mean((1, 3)); al = f(k); return finish(f(a[..., :3] * k) / np.maximum(al, 1e-3), al[..., 0] > least, al[..., 0] > .15)
def finish(c, on, known=None):
    """what's cut away takes the colour of what's next to it, or its edge would show"""
    known = on if known is None else known; i = distance_transform_edt(~known, return_distances=False, return_indices=True); c = c[i[0], i[1]]; return np.dstack([np.clip(c * 255, 0, 255), on * 255.]).astype(np.uint8)
def leafy(w, h, seed, pal, n=118, size=16., full=False):
    """a spray of broad leaves; full: a whole tile of them, for what's behind"""
    p = Pad(w, h, seed); r = p.r
    if full: p.poly([(0, 0), (w, 0), (w, h), (0, h)], tone(.10, pal)); n *= 2
    k = r.uniform(0, 6.28, 2); P = []
    for _ in range(n * 9):
        x, y = r.uniform(.06, .94), r.uniform(.03, .86); a = np.arctan2(x - .5, y - .34); q = np.hypot((x - .5) / .43, (y - .42) / .42)
        if full or q < .86 + .13 * np.sin(3 * a + k[0]) + .09 * np.sin(5 * a + k[1]): P.append((x * w, y * h, a, q))
        if len(P) == n: break
    if not full: [p.line([(w / 2, 1), (w / 2 + (x - w / 2) * .4, y * .5 + 4), (x, y)], 2.2, .7, tone(.12, pal)) for x, y, *_ in P[:9]]
    P.sort(key=lambda q: -q[1] + r.normal(0, h * .16))          # the upper ones lie over the lower
    for i, (x, y, a, q) in enumerate(P): t = i / n; p.leaf(x, y - size * .35, size * r.uniform(.75, 1.2), a * .8 + r.normal(0, .45), size * r.uniform(.24, .33), .33 + .50 * t + r.normal(0, .06) - .05 * y / h, pal)
    return p.out()
def bough(w, h, seed, pal, snow=0.):
    """a spruce's, seen from above: a stem with twigs either side, needles on all of it"""
    p = Pad(w, h, seed); r = p.r; T = []; bend = r.normal(0, .05); at = lambda t: np.array([w / 2 + bend * w * np.sin(3 * t), 1 + t * h * .80])
    for i, t in enumerate(np.linspace(.03, .97, 19)):
        for e in (-1, 1): L = w * .47 * (1 - t) ** .62 * (.42 + .75 * min(t / .22, 1)) * r.uniform(.78, 1.12) + h * .06; a = e * r.uniform(.72, .98) * (1 - .45 * t); T.append((at(t), a, L, t))
    T.append((at(.93), 0., h * .15, .95)); S = tone(.16, WOOD['fir']); p.line([at(t) for t in np.linspace(0, 1, 9)], 3.4, 1., S); tw = []
    for o, a, L, t in T: d = np.array([np.sin(a), np.cos(a)]); q = [o + d * L * s + np.array([0, .10 * L * s * s]) for s in np.linspace(0, 1, 5)]; tw.append((np.array(q), a, L, t)); p.line(q, 1.4, .5, S)
    for lay, v0 in ((0, .16), (1, .36), (2, .56)):
        for q, a, L, t in tw:
            for s in np.arange(0, 1.001, 2.1 / max(L, 1)):
                m = np.array([np.interp(s, np.linspace(0, 1, 5), q[:, j]) for j in (0, 1)])
                for e in (-1, 1):
                    if r.random() < .22 + .16 * lay: continue
                    b = a + e * r.uniform(.45, .95) * (1 - .55 * s); l = r.uniform(5., 8.) * (1 - .12 * lay) * (1 - .25 * s); v = v0 + .24 * s + .10 * t + r.normal(0, .05); p.line([m, m + l * np.array([np.sin(b), np.cos(b)])], 1.7, .5, tone(v, pal))
    if snow:
        for q, a, L, t in tw:
            if r.random() > snow: continue
            for s in np.linspace(.05, .80, max(3, int(L / 5))):
                m = np.array([np.interp(s, np.linspace(0, 1, 5), q[:, j]) for j in (0, 1)]) + r.normal(0, .5, 2); R = r.uniform(2.2, 3.7) * (1 - .4 * s); c = np.linspace(0, 6.28, 10)[:-1]
                for k, v in ((1.12, .30), (.95, .72 + r.normal(0, .08))): p.poly(m + np.stack([np.cos(c) * R * k * r.uniform(.8, 1.2, 9), np.sin(c) * R * k * r.uniform(.8, 1.2, 9)], 1) - [0, .5 * (k < 1)], tone(v, SNOW))
    return p.out(.36)
def bare(w, h, seed, pal, thick=5.4, least=2.6, forks=3):
    """twigs without leaves, forking"""
    p = Pad(w, h, seed); r = p.r
    def go(o, a, L, th, n):
        q = [o]; b = a
        for _ in range(4): b += r.normal(0, .16); q.append(q[-1] + L / 4 * np.array([np.sin(b), np.cos(b)]))
        p.line(q, th, max(th * .66, least * .9), tone(.50 + .03 * n + r.normal(0, .04), pal)); q = np.array(q); p.line(q + [-.22 * th, 0], th * .3, th * .2, tone(.68, pal))
        if n: [go(q[k], b + e * r.uniform(.32, .78), L * r.uniform(.58, .76), max(th * .66, least), n - 1) for k, e in ((4, 1), (4, -1), (2 + int(r.integers(2)), r.choice([-1, 1])))]
    go(np.array([w / 2, 0.]), 0., h * .35, thick, forks); return p.out(.40)
def bark(w, h, seed, pal, size=.17, deep=1.):
    """goes round without a seam"""
    u, v = np.meshgrid((np.arange(w * 3) + .5) / (w * 3) * 2 * np.pi, (np.arange(h * 3) + .5) / (h * 3)); R = 10.; P = np.stack([np.cos(u) * R, v * h / w * 2 * np.pi * R, np.sin(u) * R], -1); P[..., 0] += .8 * noise(P, 14., 2, seed); K = 2 * np.pi * R * size
    a, g, f = noise(P, (K * .34, K * 1.5, K * .34), 3, seed + 1), noise(P, (K * .12, K * .5, K * .12), 2, seed + 2), noise(P, 26., 2, seed + 3); k = np.clip(1 - np.abs(a) * 1.9, 0, 1); x = ramp(np.clip(.55 + .11 * g + .08 * f - .44 * k ** 1.5 * deep, 0, 1), *pal); x = x.reshape(h, 3, w, 3, 3).mean((1, 3)); return finish(x, np.ones((h, w), bool))
class Sheet:
    """one picture with everything on it; at[name]: (u0, v0, u1, v1), v down"""
    def __init__(s, size=512): s.S = size; s.im = np.zeros((size, size, 4), np.uint8); s.at = {}; s.x = s.y = s.top = 0; s.im[..., :3] = 40
    def put(s, name, im, pad=3):
        h, w = im.shape[:2]
        if s.x + w + 2 * pad > s.S: s.x, s.y, s.top = 0, s.y + s.top, 0
        q = np.pad(im, ((pad, pad), (pad, pad), (0, 0)), 'edge'); s.im[s.y:s.y + h + 2 * pad, s.x:s.x + w + 2 * pad] = q; x, y = s.x + pad, s.y + pad; s.at[name] = (x / s.S, y / s.S, (x + w) / s.S, (y + h) / s.S); s.x += w + 2 * pad; s.top = max(s.top, h + 2 * pad); assert s.y + s.top <= s.S, name; return s
def broad(pal=OAK, wood='oak', seed=1, size=17.):
    s = Sheet(); s.put('bark', bark(96, 240, seed, WOOD[wood])); [s.put(f'spray{i}', leafy(128, 128, seed * 10 + i, pal, size=size)) for i in range(3)]; s.put('full', leafy(128, 96, seed * 10 + 7, pal, size=size, full=True)); s.put('spray3', leafy(128, 128, seed * 10 + 3, pal, size=size)); return s
def fir(pal=FIR, snow=0., seed=1):
    s = Sheet(); s.put('bark', bark(80, 240, seed, WOOD['fir'], .15)); [s.put(f'spray{i}', bough(112, 176, seed * 10 + i, pal, snow)) for i in range(3)]; s.put('full', bough(112, 176, seed * 10 + 5, pal)); return s
def leafless(wood='grey', seed=1): s = Sheet(); s.put('bark', bark(96, 240, seed, WOOD[wood], .20, 1.15)); [s.put(f'{n}{i}', bare(120, 150, seed * 10 + i, WOOD[wood], *k)) for n, k in (('spray', ()), ('thick', (8., 6.2, 2))) for i in range(3)]; return s
if __name__ == '__main__':
    B = [x.im for x in (broad(), broad(ASH, 'pale', 2, 14.), broad(RUST, seed=3), fir(), fir(snow=.8), leafless())]; o = np.concatenate([np.concatenate(B[i:i + 3], 1) for i in (0, 3)]); g = np.array([120, 130, 150]); a = o[..., 3:] > 0; Image.fromarray(np.where(a, o[..., :3], g).astype(np.uint8)).save(sys.argv[1])
