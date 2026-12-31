"""The other face, hewn from rock by somebody who wasn't sure what he remembered: lopsided, its crown broken, blank eyes bulging in deep sockets, a snout, and a crooked grin with
teeth missing. Used like demon.mask. python workshop/hold/idol.py OUT.png shows it by itself."""
import os, sys
import numpy as np
if __name__ == '__main__': HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path[:0] = [HERE, os.path.join(SHOP, 'craft'), SHOP, os.path.join(SHOP, 'concepts')]; os.environ.setdefault('WORKSHOP_WORLD', 'hold'); sys.modules['idol'] = sys.modules['__main__']
import land
from land import noise, cells
from lib import sm, mix, ramp, hexc
from buildings import skins
from buildings.form import Chart
import paints, demon
g_ = demon.g_
WY = np.array([-1., -.78, -.48, -.2, .0, .16, .36, .62, .84, 1.05]); WX = np.array([.34, .58, .76, .82, .90, .93, .82, .74, .62, .42])
def wide(y): i = np.clip(np.searchsorted(WY, y) - 1, 0, 8); h = WY[i + 1] - WY[i]; t = np.clip((y - WY[i]) / h, 0, 1); m = np.gradient(WX, WY); return WX[i] * (1 + 2 * t) * (1 - t) ** 2 + h * m[i] * t * (1 - t) ** 2 + WX[i + 1] * t * t * (3 - 2 * t) + h * m[i + 1] * t * t * (t - 1)
# its eyes: how far out, how high, how wide, how tall. Left and right aren't the same, nor should they be
EYE = ((-.42, .150, .185, .112), (.40, .125, .150, .088)); M0, M1 = -.80, .84
def lines(s):
    """as demon.lines, but s goes from -1 to 1, and no two sides are alike"""
    a = np.abs(s); L = s < 0; c, y, w, h = (np.where(L, EYE[0][i], EYE[1][i]) for i in range(4)); r = np.sqrt(np.clip(1 - ((s - c) / w) ** 2, 0, 1)); mid = y + .02 * (a - .4)
    top = .93 + .09 * g_((s + .36) / .24) - .17 * g_((s - .06) / .13) + .08 * g_((s - .46) / .16) - .07 * g_((s - .27) / .05) - .05 * g_((s + .62) / .05) - .30 * a ** 4; brow = .175 + .215 * np.minimum(a / .8, 1) ** .85 - .03 * s + .018 * np.sin(11 * s)
    t = np.clip((s - M0) / (M1 - M0), 0, 1); q = 2 * t - 1; out = np.maximum(np.maximum(M0 - s, s - M1), 0) * .5; lip = -.355 + .24 * np.abs(q) ** 2.2 + .045 * s + .05 * g_((s - .30) / .16) + .03 * g_((s + .45) / .14) + out; jaw = lip - np.where((s > M0) & (s < M1), (.34 + .09 * s) * np.clip(1 - np.abs(q) ** 2.4, 0, 1) ** .75, 0)
    return np.maximum(top, brow + .2), brow, mid + h * r, mid - h * r, lip, jaw, -1 + .10 * a * a + .03 * np.sin(5 * s)
KNOT = np.array([0., .20, .32, .38, .52, .68, .86, 1.])
def height(s, v):
    top, brow, up, low, lip, jaw, chin = lines(s); L = np.stack(np.broadcast_arrays(top, brow + .15, brow, np.minimum(up, brow - .02), low, lip, jaw, chin), -1); i = np.clip(np.searchsorted(KNOT, np.asarray(v), side='right') - 1, 0, 6); t = (v - KNOT[i]) / (KNOT[i + 1] - KNOT[i]); return np.take_along_axis(L, i[..., None], -1)[..., 0] * (1 - t) + np.take_along_axis(L, i[..., None] + 1, -1)[..., 0] * t
# from left to right, with holes: how far out, how long, how thick, down or up, how far it leans
TEETH = ((-.70, .06, .028, 1, .0), (-.53, .25, .048, 1, .015), (-.38, .10, .040, 1, .0), (-.24, .13, .040, 1, -.01), (-.03, .08, .042, 1, .01), (.10, .13, .042, 1, .01), (.33, .28, .050, 1, -.02), (.50, .10, .036, 1, .0), (.72, .06, .028, 1, .0), (-.63, .165, .044, -1, -.02), (-.42, .10, .040, -1, .0), (-.29, .14, .040, -1, .012), (-.12, .09, .040, -1, .0), (.17, .15, .042, -1, .0), (.30, .09, .038, -1, -.01), (.60, .20, .048, -1, .02))
def relief(s, y):
    """how far it stands out; how far inside an eye (1 its middle, 0 its rim); how deep in the mouth; and where it's cracked"""
    top, brow, up, low, lip, jaw, chin = lines(s); a = np.abs(s); x = s * wide(y); d = y - brow; p = np.stack([x, y, 0 * x], -1); n, f = noise(p, .42, 3, 2101), noise(p, .13, 3, 2102)
    z = .52 * np.maximum(1 - a ** 4, 0) ** .5 * np.sqrt(sm(-.03, .24, top - y)) * np.sqrt(sm(-.04, .16, y - chin)); z = z - .11 * g_((a - .84) / .13) * g_((y - .50) / .13)
    z = z + (.30 + .05 * np.sin(7 * s + 1)) * np.where(d > 0, g_(d / .12), g_(d / .045)) * sm(1.02, .80, a) * (1 - .45 * g_((x - .01) / .04)) + .045 * np.sin(d * 40 - 1 + 1.5 * s) * sm(.10, .16, d) * sm(.42, .28, d) * sm(.85, .5, a)          # one brow, with a notch in it
    E = 0 * x - 9
    for c, h, w, t in EYE: r2 = ((s - c) / w) ** 2 + ((y - h) / t) ** 2; z = z - .36 * g_(np.sqrt(r2) / 1.35); e = 1 - np.sqrt(r2); E = np.maximum(E, e); z = z + .27 * np.sqrt(np.clip(1 - r2 * 1.12, 0, 1)); q = np.sqrt(((s - c) / w) ** 2 + ((y - h) / t) ** 2); z = z + .042 * np.sin((q - 1.35) * 11) * sm(1.2, 1.35, q) * sm(2.3, 1.9, q) * sm(.02, -.05, y - h)          # a ball, and bags under it
    X = x - .02; z = z + (.10 + .10 * sm(.25, .0, y)) * g_(X / .085) * sm(.34, .2, y) * sm(-.10, .0, y) + .27 * g_(np.sqrt((X / .17) ** 2 + ((y + .075 - .25 * np.abs(X)) / .085) ** 2) ** 1.5) + .13 * g_((np.abs(X) - .17) / .055) * g_((y + .10) / .06); z = z + .045 * np.sin((y - .5 * np.abs(X)) * 55) * g_(X / .12) * sm(.03, .08, y) * sm(.30, .22, y)
    for c, w in ((-.088, .055), (.092, .046)): z = z - .30 * g_(np.sqrt(((X - c) / w) ** 2 + ((y + .115 - .5 * np.abs(X)) / .050) ** 2) ** 1.6)          # a snout, and its two holes
    z = z + .15 * g_((a - .70) / .15) * g_((y + .045 + .1 * (a - .7)) / .085) - .20 * g_((a - .84) / .14) * g_((y + .30) / .14)          # cheeks: bone over nothing
    fd = .25 + .52 * sm(-.05, -.24, y); z = z + (.055 * g_((a - fd + .055) / .05) - .085 * g_((a - fd - .045) / .038)) * sm(.02, -.07, y) * sm(-.55, -.36, y)
    m = np.where((s > M0) & (s < M1), np.minimum(lip - y, y - jaw), -np.hypot(np.maximum(M0 - s, s - M1), y - lip)); z = z + .070 * g_((m + .034) / .036) * sm(.92, .70, a)
    z = z + .13 * g_((a - .22) / .24) * g_((y + .84) / .085) - .05 * g_(x / .04) * g_((y + .84) / .10) + .08 * g_((a - .74) / .12) * g_((y + .60) / .14)          # a chin in two halves, and the corners of a jaw
    D, i, _o = cells(p, .15, 2103, .9); z = z + .055 * n + .026 * f + .034 * (i - .5) * sm(0, .05, D) * sm(-.02, -.10, np.maximum(m, .15 * E))          # hewn, not cast
    cr = np.minimum(np.abs(x - .34 - .10 * np.sin(6 * y) - .5 * noise(p, .2, 3, 2104) * .25) + 9 * sm(.45, .30, y) * (y < .45) + 9 * (np.abs(x) > .9), np.abs(y + .15 - .5 * (x + .62) - .06 * noise(p, .12, 3, 2105)) + 9 * sm(-.30, -.20, x)); z = z - .055 * g_(cr / .013)
    for S, _l, R, u, _n in TEETH: q = lines(np.array(S))[4 if u > 0 else 5]; z = z + .060 * g_((s - S) / (R * 1.6)) * g_((y - q - .035 * u) / .045)          # stone left standing round each tooth
    return z, E, m, cr
def surface(s, v, deep): y = height(s, v); z, e, m, _c = relief(s, y); w = sm(0, .03, m); return s * wide(y), y, z * (1 - w) + deep * w
@paints.skin(2)
def idol(q, of=('slabstone', dict(pal='ash')), u=(0., 1.), rows=(0., 1.), hot=1., k=1., eyes=.0, **_):
    """of: which stone; hot: how much of the fire behind it one sees in its cracks and round its eyes; eyes: whether they burn themselves"""
    s = 2 * (u[0] + (u[1] - u[0]) * q.U / q.W) - 1; v = rows[0] + (rows[1] - rows[0]) * q.V / q.H; y = height(s, v); z, e, m, cr = relief(s, y); c, h = skins.SKIN[of[0]](q, **of[1])[:2]
    if z.ndim == 2 and min(z.shape) > 6: r = z.shape[1] / (2 * (u[1] - u[0])); w = np.where(m > 0, .15, z); b = lambda t: w - land.gaussian_filter(w, t * r, mode='nearest'); cav = 9 * b(.025) + 5 * b(.09)
    else: cav = 0 * z
    n, f = q.n(12, 3, 2111), q.n(3.2, 2, 2112); pit = sm(.55, .85, q.n(2.6, 2, 2113) + .55 * q.n(22, 2, 2115)); streak = sm(.2, 1.1, q.m(4., 40, 3, 2116))          # weather has been at it
    c = c * k * np.exp(np.clip(1.6 * cav, -2.1, .45) + .13 * n + .06 * f)[..., None] * (1 - .20 * pit - .18 * streak)[..., None]; c = mix(c, c * np.array([1.30, 1.20, 1.05]) + .015, sm(.15, .6, cav + .15 * n) * .7); c = mix(c, c * .35, sm(-.13, -.01, m + .03 * n) * .6)
    rim = sm(-.20, -.04, e) * sm(.14, .0, e); g = (.85 * sm(-.045, .0, m + .012 * n) + .75 * rim + .60 * sm(.020, .004, cr) * sm(-.3, .4, q.n(30, 2, 2114))) * hot; glow = paints.hot(.62 * g) * g[..., None] * .85
    if eyes: E = sm(.0, .15, e); glow = mix(glow, ramp(np.clip(.25 + .75 * e + .12 * n, 0, 1), '#3a0a02', '#c03a08', '#ff9c28', '#ffe89a'), E * eyes); c = c * (1 - E * eyes)[..., None]
    _t, _b, _u, _l, lip, jaw, _c = lines(s); t = (lip - y) / np.maximum(lip - jaw, .02); M = sm(-.002, .010, m); fr = np.clip(1.05 * t + .16 * q.n(16, 3, 1271) - .25 * (s / .76) ** 2 + .05, 0, 1); glow = mix(glow, ramp(fr, '#0a0201', '#4a1004', '#c23c08', '#ff9c28', '#ffe89a'), M); return c * (1 - M)[..., None] + .006, (h - 1.5 * pit) * (1 - M), dict(glow=glow)
@paints.skin(2)
def oldtooth(q, of=('slabstone', dict(pal='ash')), k=1., **_):
    """the same stone as the face, for it's the same stone: rubbed paler towards its end, dark where it comes out of the gum, and chipped"""
    c, h = skins.SKIN[of[0]](q, **of[1])[:2]; v = q.V / q.H; n, f = q.n(7, 3, 2121), q.n(2.4, 2, 2122); pit = sm(.55, .85, f + .5 * n); g = np.abs(q.m(2.0, 30, 3, 2123)); return c * k * np.array([1.12, 1.07, .97]) * (1.22 - .92 * sm(.30, .92, v) + .16 * n)[..., None] * (1 - .30 * pit - .25 * sm(.10, .0, g))[..., None], h - pit - .8 * sm(.10, .0, g)
US = [0, .07, .14, .20, .25, .30, .35, .40, .45, .50, .55, .60, .66, .74, .78, .86, .94, .98, 1.]; VS = [0, .04, .09, .14, .20, .25, .29, .32, .35, .38, .40, .425, .45, .475, .50, .52, .55, .59, .63, .66, .68, .688, .74, .80, .852, .86, .90, .95, .98, 1.]
FEW = [0, .14, .25, .35, .45, .55, .66, .76, .90, 1.]; FEWV = [0, .09, .20, .28, .32, .38, .42, .48, .52, .57, .62, .68, .69, .77, .85, .86, .93, 1.]
def mask(b, x, y, z, w, h, d=None, of=('slabstone', dict(pal='ash')), horns=0., deep=.06, back=0., rows=(0., 1.), half=0, few=False, dens=1.4, fangs=None, **k):
    """as demon.mask; horns and fangs it has none"""
    d = w * .55 if d is None else d; r0, r1 = rows; u0, u1 = (0., .5) if half < 0 else (.5, 1.) if half > 0 else (0., 1.); a = np.array(FEW if few else US); us = np.concatenate([.5 - a[::-1] / 2, .5 + a[1:] / 2]); us = us[(us >= u0 - 1e-6) & (us <= u1 + 1e-6)]; vs = np.array(FEWV if few else VS); vs = np.unique(np.clip(np.concatenate([vs[(vs > r0) & (vs < r1)], [r0, r1]]), 0, 1)); k = {n: q for n, q in k.items() if n in ('hot', 'k', 'eyes')}
    def P(u, v): s, V = 2 * (u0 + (u1 - u0) * u) - 1, r0 + (r1 - r0) * v; X, Y, Z = surface(s, V, deep); return np.stack([x + X * w, y + Y * h, z + Z * d - back * np.maximum(sm(.97, 1., np.abs(s)), np.maximum(sm(.03, 0, V), sm(r1 - .02, r1, V)))], -1)
    c = Chart(P, (2 * w * (u1 - u0), 2 * h * (r1 - r0)), ('idol', dict(of=of, u=(u0, u1), rows=rows, **k)), (us - u0) / (u1 - u0), (vs - r0) / (r1 - r0), wear=0, dens=dens); b.add(c); M = c.mesh()[:2]
    if half: b.add(Chart(lambda u, v: np.stack([x + 0 * u, y + h * height(0. * u, v), z + d * np.maximum(surface(0. * u, v, deep)[2], 0) * (u if half < 0 else 1 - u)], -1), (d * .6, 2 * h), of, (0, 1), vs, wear=0, dens=dens))
    for s, L, R, up, lean in TEETH if fangs is None else ():
        if s * half < 0 or not r0 <= (KNOT[5] if up > 0 else KNOT[6]) <= r1: continue
        edge = lambda t, i=4 if up > 0 else 5: (lambda Y: np.array([x + t * float(wide(np.array(Y))) * w, y + Y * h]))(float(lines(np.array(t))[i])); demon.tooth(b, M, edge, s, up, L * h, R * w, lean * w, .22, ((.35, .95), (.7, .66), (.93, .34), (1., .10)) if few else ((.25, .97), (.5, .84), (.72, .62), (.88, .42), (.97, .24), (1., .08)), ('oldtooth', dict(of=of, k=k.get('k', 1.))), 6 if few else 8, flesh=('gum', dict(of=of, k=k.get('k', 1.))))
    return b
if __name__ == '__main__':
    from buildings.form import Build
    A = Build(1); mask(A, 0, 0, 0, 90, 100); C_ = Build(2); mask(C_, 0, 0, 0, 90, 100, of=('slabstone', dict(pal='burnt')), eyes=1.); demon.show(sys.argv[1], [(A, 230), (C_, 230)], 600)
