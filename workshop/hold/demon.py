"""The face the Tor put on whatever has a fire in it: cast in one piece, or cut out of the rock. A brow drawn down between slanted eyes, a nose wrinkled over a snarl, fangs, horns.

It's one skin over a net whose lines run along the brow, the lids and the lips, so those stay sharp however few triangles there are; the rest of what one sees of its shape
is in the picture, which is lit as if every wrinkle were there. python workshop/hold/demon.py OUT.png shows it by itself."""
import os, sys
import numpy as np
if __name__ == '__main__': HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path[:0] = [HERE, os.path.join(SHOP, 'craft'), SHOP, os.path.join(SHOP, 'concepts')]; os.environ.setdefault('WORKSHOP_WORLD', 'hold'); sys.modules['demon'] = sys.modules['__main__']
import land
from lib import sm, mix, ramp, hexc
from buildings import skins
from buildings.form import Chart
import paints
g_ = lambda x: np.exp(-x * x)
# ---------------------------------------------------------------- its lines: a = how far out, 0 to 1; what comes back is a height, 1 the top of the head, -1 the chin
WY = np.array([-1., -.8, -.5, -.2, .1, .4, .7, 1.]); WX = np.array([.24, .47, .72, .88, .98, 1., .92, .70])
def wide(y): i = np.clip(np.searchsorted(WY, y) - 1, 0, 6); t = np.clip((y - WY[i]) / (WY[i + 1] - WY[i]), 0, 1); m = np.gradient(WX, WY); h = WY[i + 1] - WY[i]; return WX[i] * (1 + 2 * t) * (1 - t) ** 2 + h * m[i] * t * (1 - t) ** 2 + WX[i + 1] * t * t * (3 - 2 * t) + h * m[i + 1] * t * t * (t - 1)
E0, E1, MOUTH = .15, .76, .68
def lines(a):
    top = 1 - .24 * a ** 1.6; brow = .13 + .52 * a ** 1.12; t = np.clip((a - E0) / (E1 - E0), 0, 1); mid = .025 + .30 * (a - E0) / (E1 - E0); up = mid + .066 * np.sin(np.pi * t ** .75) ** .9; low = mid - .078 * np.sin(np.pi * t ** 1.15) ** .8
    s = np.clip(a / MOUTH, 0, 1); out = np.maximum(a - MOUTH, 0) * .45; lip = -.25 + .11 * s ** 3 + .055 * g_((a - .27) / .13) + out; jaw = np.minimum(-.14 - .58 * (1 - s ** 2.6) ** .7 + out, lip); return top, brow, up, np.minimum(low, up), lip, jaw, -1 + .16 * a * a
KNOT = np.array([0., .20, .32, .38, .48, .66, .88, 1.])
def height(a, v):
    """v: 0 at the top to 1 at the chin, with the same lines at the same places everywhere"""
    top, brow, up, low, lip, jaw, chin = lines(a); L = np.stack(np.broadcast_arrays(top, brow + .13 * (1 - .5 * a), brow, up, low, lip, jaw, chin), -1); i = np.clip(np.searchsorted(KNOT, np.asarray(v), side='right') - 1, 0, 6); t = (v - KNOT[i]) / (KNOT[i + 1] - KNOT[i]); return np.take_along_axis(L, i[..., None], -1)[..., 0] * (1 - t) + np.take_along_axis(L, i[..., None] + 1, -1)[..., 0] * t
# how far out, how long, how thick, and whether it hangs (1) or stands (-1)
FANGS = ((.085, .10, .034, 1), (.19, .13, .038, 1), (.305, .28, .058, 1), (.42, .11, .034, 1), (.60, .055, .026, 1), (.085, .10, .036, -1), (.205, .13, .040, -1), (.335, .12, .038, -1), (.50, .235, .056, -1))
def relief(a, y):
    """how far it stands out, and how deep in an eye or in the mouth a place is (below nought: outside)"""
    top, brow, up, low, lip, jaw, chin = lines(a); x = a * wide(y); d = y - brow; mid = (up + low) / 2
    z = .46 * np.maximum(1 - a ** 2.8, 0) ** .62 * np.sqrt(sm(-.05, .30, top - y)) * np.sqrt(sm(-.05, .22, y - chin))
    z = z + (.19 + .10 * a) * np.where(d > 0, g_(d / .13), g_(d / .040)) * sm(.02, .13, a) * sm(1.02, .82, a)          # the brow
    z = z - .12 * g_((a - .44) / .27) * g_((y - mid) / .12)
    z = z + (.12 + .25 * sm(.24, -.05, y)) * g_(x / (.06 + .10 * sm(.2, -.1, y))) * sm(-.20, -.13, y) * sm(.42, .16, y) + .17 * g_((x - .185) / .070) * g_((y + .085) / .070) - .20 * g_((x - .115) / .045) * g_((y + .135) / .040)          # nose
    q = y - .75 * x; z = z + .036 * np.sin(q * 62) * g_((x - .06) / .13) * sm(-.10, .02, q) * sm(.30, .18, q)          # wrinkled
    z = z + .15 * g_((a - .74) / .17) * g_((y - .03 - .30 * (a - .74)) / .095)          # cheekbones
    f = .21 + .60 * sm(-.03, -.34, y); z = z + (.05 * g_((a - f + .05) / .05) - .075 * g_((a - f - .05) / .04)) * sm(.0, -.08, y) * sm(-.62, -.40, y)          # from the nose round the mouth
    m = np.where(a < MOUTH, np.minimum(lip - y, y - jaw), -np.hypot(a - MOUTH, y - lip)); z = z + .085 * g_((m + .035) / .040) * sm(.80, .55, a)          # lips
    z = z + .17 * g_(x / .15) * g_((y + .87) / .075) + .05 * g_((x - .30) / .05) * g_((y + .78) / .10)          # chin, jaw
    z = z + .030 * np.sin(d * 44 - 1.) * sm(.09, .17, d) * sm(.60, .40, d) * sm(.95, .6, a) + .13 * g_(x / .045) * sm(.22, .42, y) * sm(1.02, .85, y)          # forehead, and the comb on it
    e = np.where((a > E0) & (a < E1), np.minimum(up - y, y - low), -np.hypot(np.minimum(np.abs(a - E0), np.abs(a - E1)), y - mid)); z = z + .035 * g_((e + .02) / .018)
    for A, _l, R, u in FANGS: q = (lines(np.array(A))[4 if u > 0 else 5]); z = z + .055 * g_((a - A) / (R * 1.7)) * g_((y - q - .035 * u) / .042)          # the gum, swollen round each tooth
    return z - .085 * sm(0, .012, e), e, m, z
def surface(u, v, deep):
    s = 2 * u - 1; a = np.abs(s); y = height(a, v); z, e, m, _z = relief(a, y); w = sm(0, .03, m); return s * wide(y), y, z * (1 - w) + deep * w
# ---------------------------------------------------------------- what it's made of
@paints.skin(2)
def demon(q, of=('iron', dict(rust=.55)), u=(0., 1.), rows=(0., 1.), hot=1., k=1., slit=True, **_):
    """of: iron, or some stone; black in every hollow and rubbed bright on every edge, and burnt round what glows"""
    U, v = u[0] + (u[1] - u[0]) * q.U / q.W, rows[0] + (rows[1] - rows[0]) * q.V / q.H; s = 2 * U - 1; a = np.abs(s); y = height(a, v); z, e, m, zz = relief(a, y); c, h = skins.SKIN[of[0]](q, **of[1])[:2]
    if zz.ndim == 2 and min(zz.shape) > 6: r = zz.shape[1] / (2 * (u[1] - u[0])); w = np.where(m > 0, 0, zz); b = lambda t: zz - land.gaussian_filter(np.where(m > 0, np.minimum(zz, .3), zz), t * r, mode='nearest'); cav = 9 * b(.03) + 5 * b(.10)
    else: cav = 0 * zz
    n = q.n(9, 3, 2011); c = c * k * np.exp(np.clip(1.5 * cav, -1.7, .55) + .10 * n)[..., None]; c = mix(c, c * np.array([1.5, 1.32, 1.1]) + .02, sm(.12, .5, cav + .1 * n) * .8); d = np.maximum(e, m)
    c = mix(c, c * .30, sm(-.16, -.02, m + .03 * n) * .55 + sm(-.09, -.01, e + .02 * n) * .75)          # soot
    G = sm(-.034, -.010, m + .008 * n) * sm(.105, .060, m + .012 * n); c = mix(c, ramp(np.clip(.40 + .16 * q.n(6, 2, 2042) + .10 * n, 0, 1), *FLESH), G * .92)          # the gums: over the lip's edge and some way into the mouth
    g = (.75 * sm(-.032, .0, e + .008 * n)) * hot; glow = paints.hot(.62 * g) * g[..., None] * .8
    E = sm(-.002, .006, e); x = a - .47; V = .50 + 3.6 * np.maximum(e, 0) + .10 * n - .35 * sm(.2, .32, np.abs(x)); V = V * (1 - .92 * sm(.022, .010, np.abs(x + .25 * (y - .19)) + .10 * np.abs(y - .19)) * slit); eye = ramp(np.clip(V, 0, 1), '#120301', '#a01e04', '#f4780e', '#ffd050', '#fffbe0')
    top, _b, _u, _l, lip, jaw, _c = lines(a); t = (lip - y) / np.maximum(lip - jaw, .02); M = sm(.040, .085, m + .010 * n); I = sm(.0, .012, m); f = np.clip(1.10 * t + .16 * q.n(16, 3, 1271) - .30 * (a / MOUTH) ** 2 + .06, 0, 1) * .84; fire = ramp(f, '#0a0201', '#4a1004', '#c23c08', '#ff9c28', '#ffe89a')
    glow = mix(mix(glow, eye, E), fire, M); return c * ((1 - np.maximum(E, M)) * (1 - .35 * I * sm(.02, .06, m)))[..., None] + .006, h * (1 - np.maximum(E, M)), dict(glow=glow)
@paints.skin(2)
def horn(q, tip='#c8b48c', **_):
    """black, in rings, and worn pale at the end"""
    v = q.V / q.H; n = q.n(7, 3, 2021); r = np.abs(((q.V / 6.4 + .30 * q.n(14, 2, 2022)) % 1) - .5) * 2; c = ramp(np.clip(.30 + .10 * n + .14 * r, 0, 1), '#080504', '#19120d', '#30251b', '#544433', '#7c6a50'); return mix(c * (.55 + .45 * sm(0, .5, r))[..., None], ramp(np.clip(.6 + .2 * n, 0, 1), '#5a4630', tip, '#efe2c4'), sm(.30, .02, v) * .85), 1.6 * r * sm(.05, .3, v)
@paints.skin(3)
def fang(q, **_):
    """a tooth: worn pale at its point, grooved along, brown where it comes out of the gum"""
    v = q.V / q.H; n, g = q.m(1.3, 26, 3, 2031), q.n(5, 2, 2032); t = np.clip(.84 - .50 * sm(.22, .72, v) + .09 * n + .06 * g - .10 * sm(.5, .9, n) * sm(.1, .4, v), 0, 1); return ramp(t, '#1a0e06', '#46301a', '#7a5f38', '#a48c64', '#c2b28e'), .6 * n
FLESH = ('#0b0302', '#210906', '#3e150f', '#623026')
@paints.skin(3)
def gum(q, of=None, k=1., **_):
    """what a tooth sits in: dark flesh, drawn tight; or, of a stone, that stone"""
    n, g = q.m(1.6, 9, 3, 2041), q.n(4, 2, 2042); v = q.V / q.H
    if of: c, h = skins.SKIN[of[0]](q, **of[1])[:2]; return c * k * (.62 + .16 * g + .12 * n)[..., None], h
    return ramp(np.clip(.42 + .07 * n + .12 * g - .30 * sm(.86, .99, v), 0, 1), *FLESH), .5 * n
# ---------------------------------------------------------------- teeth
def ground(M, x, y):
    """how far the net stands out at (x, y); far behind where there's none"""
    V, F = M; A, B, C = (V[F[:, i]] for i in range(3)); d = (B[:, 1] - C[:, 1]) * (A[:, 0] - C[:, 0]) + (C[:, 0] - B[:, 0]) * (A[:, 1] - C[:, 1]); d = np.where(np.abs(d) < 1e-9, 1e-9, d); p = ((B[:, 1] - C[:, 1]) * (x - C[:, 0]) + (C[:, 0] - B[:, 0]) * (y - C[:, 1])) / d; q = ((C[:, 1] - A[:, 1]) * (x - C[:, 0]) + (A[:, 0] - C[:, 0]) * (y - C[:, 1])) / d; r = 1 - p - q; i = (p > -1e-6) & (q > -1e-6) & (r > -1e-6); z = (p * A[:, 2] + q * B[:, 2] + r * C[:, 2])[i]; return float(z.max()) if len(z) else -1e9
def tooth(b, M, edge, s, up, L, R, lean=0., bow=.35, prof=((.25, .98), (.5, .84), (.72, .60), (.88, .34), (1., .04)), skin='fang', sides=8, dens=None, flesh=('gum', {})):
    """one that grows out from under the lip. edge(s): the lip's rim, in units; up: 1 one that hangs, -1 one that stands; L: how long, R: how thick; lean: how far its point is off to the side; bow: how far
    it swings out. Its root lies behind the lip as deep as it's thick, all the way round, so that no more of it shows than comes out of the mouth. flesh: what the gum is made of that stands round it like a cuff and closes on it, so that one never sees where it's cut off"""
    dens = dens or float(np.clip(11 / R, 1.6, 5.))          # the small ones on a door as sharp as the large ones
    e = edge(s); t = edge(s + .02) - edge(s - .02); t /= np.linalg.norm(t); n = np.array([-t[1], t[0]]); n = n if n[1] * up > 0 else -n; Q, W, Z = [], [], []          # n: from the rim into the gum
    for k in (2., 1.1, .25): p = e + n * k * R; g = min(ground(M, *(p + t * o * R + n * o2 * R)) for o in (-1., -.5, 0, .5, 1.) for o2 in (0, .5, 1.)); Q.append(p); W.append(R * (1. if k < 2 else .8)); Z.append(g - W[-1] * (1.6 if k == 2 else 1.12))
    z0 = Z[-1]; m = n * .4 + np.array([0, .6 * up]); m /= np.linalg.norm(m)          # out of the gum, and then up or down rather than across
    for f, r in prof: p = e - m * L * f * (1 - .4 * f) + np.array([lean * f ** 1.5, -up * L * .4 * f * f]); r_ = R * r; z = z0 + bow * L * f * (1.5 - f); g = max(ground(M, *(p + [o * r_, 0])) for o in (-1, 0, 1)); Q.append(p); W.append(r_); Z.append(max(z, g + r_ * 1.05) if f > .45 else z)
    b.tube([(p[0], p[1], z) for p, z in zip(Q[::-1], Z[::-1])], W[::-1], skin, sides, up=(0, 0, 1), wear=0, dens=dens, rooted=2.5 * R)
    f = np.interp; q, w, z = np.array(Q), np.array(W), np.array(Z); s_ = np.array([-.8, -.45, -.1] + [p[0] for p in prof]); at = lambda t: np.array([f(t, s_, q[:, 0]), f(t, s_, q[:, 1]), f(t, s_, z)]); C = (-.45, -.1, min(.42 * R / L, .13), min(1.0 * R / L, .30)); r_ = [R * .80, R * 1.10, R * 1.13, f(C[-1], s_, w) * .97]
    b.tube([tuple(at(t)) for t in C], r_, flesh, sides, up=(0, 0, 1), wear=0, dens=dens, rooted=1.5 * R); return b
# ---------------------------------------------------------------- put somewhere
US = [0, .07, .15, .21, .27, .36, .45, .54, .62, .68, .76, .84, .92, .97, 1.]; VS = [0, .05, .11, .16, .20, .26, .295, .32, .345, .38, .386, .43, .474, .48, .51, .55, .59, .625, .66, .668, .74, .80, .872, .88, .91, .95, 1.]
FEW = [0, .15, .27, .45, .62, .68, .76, .92, 1.]; FEWV = [0, .11, .20, .295, .32, .345, .38, .39, .47, .48, .55, .625, .66, .67, .77, .87, .88, .94, 1.]
def mask(b, x, y, z, w, h, d=None, of=('iron', dict(rust=.55)), horns=1., deep=.06, back=0., rows=(0., 1.), half=0, few=False, fine=False, dens=1.4, fangs=FANGS, **k):
    """x, y, z: the middle of its back, halfway between chin and crown; w: half as wide as it is, h: half as high; d: how deep it is made (1: as wide as it's cut). rows: only from here to there, 0 the crown,
    1 the chin. half: only its left (-1) or right (1). horns: how long, nought: none. deep: where the back of its mouth is; back: how far its edge goes back past z, for what's round. few, fine: fewer triangles, or four times as many"""
    d = w * .55 if d is None else d; r0, r1 = rows; u0, u1 = (0., .5) if half < 0 else (.5, 1.) if half > 0 else (0., 1.); half_ = lambda q: np.unique(np.concatenate([q, (q[1:] + q[:-1]) / 2])) if fine else q; a = half_(np.array(FEW if few else US)); us = np.concatenate([.5 - a[::-1] / 2, .5 + a[1:] / 2]); us = us[(us >= u0 - 1e-6) & (us <= u1 + 1e-6)]; vs = half_(np.array(FEWV if few else VS)); vs = np.unique(np.clip(np.concatenate([vs[(vs > r0) & (vs < r1)], [r0, r1]]), 0, 1))
    def P(u, v): s, V = u0 + (u1 - u0) * u, r0 + (r1 - r0) * v; X, Y, Z = surface(s, V, deep); return np.stack([x + X * w, y + Y * h, z + Z * d - back * np.maximum(sm(.97, 1., np.abs(2 * s - 1)), np.maximum(sm(.03, 0, V), sm(r1 - .02, r1, V)))], -1)
    c = Chart(P, (2 * w * (u1 - u0), 2 * h * (r1 - r0)), ('demon', dict(of=of, u=(u0, u1), rows=rows, **k)), (us - u0) / (u1 - u0), (vs - r0) / (r1 - r0), wear=0, dens=dens); b.add(c); M = c.mesh()[:2]
    if half: b.add(Chart(lambda u, v: np.stack([x + 0 * u, y + h * height(0 * u, v), z + d * np.maximum(surface(.5 + 0 * u, v, deep)[2], 0) * (u if half < 0 else 1 - u)], -1), (d * .6, 2 * h), 'iron', (0, 1), vs, wear=0, dens=dens))          # where the halves meet
    S = [s for s in (-1, 1) if s * half >= 0]; at = lambda s, X, Y, Z: np.array([x + s * X * w, y + Y * h, z + Z * d])
    for A, L, R, up in fangs:
        if not r0 <= (KNOT[5] if up > 0 else KNOT[6]) <= r1: continue
        for s in S: edge = lambda t, s=s, i=4 if up > 0 else 5: (lambda Y: np.array([x + s * t * float(wide(np.array(Y))) * w, y + Y * h]))(float(lines(np.array(abs(t)))[i])); tooth(b, M, edge, A, up, L * h, R * w, lean=s * w * (.07 if up < 0 else -.03) * (L > .2), sides=6 if few else 8, prof=((.35, .92), (.7, .60), (1., .05)) if few else ((.25, .98), (.5, .84), (.72, .60), (.88, .34), (1., .04)))
    if horns and r0 == 0:
        q = np.array([(.98, 1.62, .30), (1.20, 1.36, .34), (1.20, 1.06, .34), (1.00, .84, .28), (.70, .70, .16)]); q = q[-1] + (q - q[-1]) * [1, horns, 1]
        for s in S: b.tube([at(s, *p) for p in q], [w * .012, w * .07, w * .115, w * .15, w * .17], 'horn', 7 if few else 9, up=(0, 0, 1), wear=0, dens=1.1)
    return b
# ---------------------------------------------------------------- by itself
def show(out, builds, px=430, turns=(0, 38), lamp=(-.5, .75, .75)):
    """each from the front and from the side, without the engine: points thrown on a picture, the nearest stays"""
    from PIL import Image
    rows = []
    for b, size in builds:
        row = []
        for t in turns:
            t = np.radians(t); R = np.array([[np.cos(t), 0, np.sin(t)], [0, 1, 0], [-np.sin(t), 0, np.cos(t)]]); img = np.zeros((px, px, 3)) + [.05, .035, .03]; dep = np.full((px, px), -1e9)
            for c in b.charts:
                n = lambda L: int(np.clip(L / size * px * 1.6, 8, 1100)); w, h = n(c.size[0]), n(c.size[1]); u, v = np.meshgrid((np.arange(w) + .5) / w, (np.arange(h) + .5) / h); P = c.pts(u, v); N = land.normals(P); q = skins.Q(); q.P, q.N, q.U, q.V, q.W, q.H, q.seed, q.k = P, N, u * c.size[0], v * c.size[1], c.size[0], c.size[1], 1., {}; q.at = np.zeros(3)
                sk = c.skin if isinstance(c.skin, tuple) else (c.skin, {}); r = skins.SKIN[sk[0]](q, **{**sk[1], **c.k}); col = r[0]; gl = r[2].get('glow', 0) if len(r) > 2 else 0; l = np.array(lamp) / np.linalg.norm(lamp); lit = .26 + 1.15 * np.clip((N * l).sum(-1), 0, 1) + .35 * np.clip((N * [.8, -.5, .3]).sum(-1), 0, 1); col = col * lit[..., None] * [1.1, .95, .85] + gl; p = P @ R.T
                X, Y = (px / 2 + p[..., 0] / size * px).round().astype(int), (px / 2 - p[..., 1] / size * px).round().astype(int); ok = (X >= 0) & (X < px) & (Y >= 0) & (Y < px); o = np.argsort(p[..., 2][ok]); X, Y, D, C = X[ok][o], Y[ok][o], p[..., 2][ok][o], col[ok][o]; f = D > dep[Y, X]; dep[Y[f], X[f]] = D[f]; img[Y[f], X[f]] = C[f]
            row.append(img)
        rows.append(np.concatenate(row, 1))
    Image.fromarray((np.clip(np.concatenate(rows, 0), 0, 1) * 255).astype(np.uint8)).save(out)
if __name__ == '__main__':
    from buildings.form import Build
    A = Build(1); mask(A, 0, -10, 0, 80, 90); C_ = Build(2); mask(C_, 0, -30, 0, 105, 118, of=('slabstone', dict(pal='ash')), rows=(0., .60), horns=.8, fangs=()); D = Build(3)
    for e, x in ((-1, -14), (1, 14)): mask(D, x, 0, 0, 34, 44, 12, half=e, few=True, horns=0, dens=2.)
    show(sys.argv[1], [(A, 290), (C_, 330), (D, 130)], 520)
