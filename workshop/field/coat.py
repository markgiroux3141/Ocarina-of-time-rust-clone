"""What the field's ground looks like: one picture for where one walks, a coarser one for all that's further off."""
import numpy as np
from lands import *
from land import Sheet, up, lay, over, cells, mix, ramp, hexc, gaussian_filter
from rays import Rays
STRATA = np.cumsum(np.random.default_rng(12).choice([22, 34, 52, 76, 110], 90, p=[.25, .28, .22, .15, .10])) - 200.
BED = np.random.default_rng(13).uniform(0, 1, (92, 4))
def rock(P, warm):
    """layers with their own hardness and tone, as in the pit. warm: 0 slate, 1 sandstone"""
    y = P[..., 1] % 7600; y = np.minimum(y, 7600 - y) + 46 * noise(P, 700, 2, 60) + .035 * P[..., 0]; i = np.clip(np.searchsorted(STRATA, y), 0, 91); b = BED[i]; D, I, O = cells(P, (150, 100, 150), 65); g, n, big = noise(P, 30, 2, 67), noise(P, 260, 3, 68), noise(P, (900, 500, 900), 3, 69)
    v = .50 + .17 * (b[..., 1] - .5) + .09 * (I - .5) + .05 * g + .06 * n + .06 * big; v = v * (.78 + .22 * sm(0, .06, D)); c = mix(ramp(v, '#14191c', '#333a3c', '#5e6662', '#8b9086', '#b8baa6'), ramp(v, '#1d120a', '#4d3720', '#87683f', '#b8965f', '#dfc48e'), np.clip(warm + .22 * (b[..., 2] - .5) + .14 * n, 0, 1)); return c, 3 * (b[..., 0] - .5) + 1.5 * sm(0, .1, D) + g
def coat(light, V, F, half, mid, n, rows=1024):
    """a square of the land, n texels wide, from mid - half to mid + half"""
    R = Rays(V[F]); out = np.zeros((n, n, 3), np.uint8); k = n / (2 * half); PAD = 8; a = (np.arange(-PAD, n + PAD) + .5) / k - half
    for r0 in range(0, n, rows):
        r1 = min(n, r0 + rows); zz = a[r0:r1 + 2 * PAD] + mid[1]; xx = a + mid[0]; X, Z = np.meshgrid(xx, zz); Xq, Zq = X[::2, ::2] + .5 / k, Z[::2, ::2] + .5 / k; t = R.far(np.stack([Xq.ravel(), np.full(Xq.size, 12000.), Zq.ravel()], 1), [0, -1., 0], 20000.).reshape(Xq.shape); y = 12000 - t; m = t > 19999; y[m] = UP - 60
        out[r0:r1] = one(light, X.astype(np.float32), up(y, X.shape) + .3 / k, Z.astype(np.float32), k)[PAD:-PAD, PAD:-PAD]
    return out
def one(light, x, y, z, k):
    s = Sheet(np.stack([x, y, z], -1), light, step=8); s.slow = s.nz(900, 2, 80); T = lambda n: lay(n, x * k, z * k, s.slow); fine = k > .1; e = -edge_d(x, z); K = {q: kind(x, z, q) for q in KINDS}; by = sm(-2600, 300, e); n1, n2, n3 = s.nz(900, 3, 111), s.nz(190, 3, 112), s.nz(46, 2, 113); steep = 1 - s.N[..., 1]; half = lambda f: up(f(x[::2, ::2] + .5 / k, z[::2, ::2] + .5 / k).astype(np.float32), x.shape); way = half(road_d); q = half(lambda x, z: along(x, z, [STREAM] + ([SPRING] if STEPS else []))); sea = y - L['sea']
    damp = np.clip(.9 * np.exp(-np.maximum(q, 0) / 300) + .25 * n1 + .8 * by * K['marsh'] + .4 * by * K['wood'], -.3, 1.4); de = K['desert'] * by + .15 * n1 * (K['desert'] > .05)
    g = T('grass'); g = over(g, T('meadow'), sm(.4, .8, .45 + .4 * n2 - .35 * n1)); g = over(g, T('dry'), sm(.38, .8, .40 + .36 * n1 + .16 * n2 - .8 * damp + .9 * de)); lu = T('lush'); lu = lu[0] * np.array([1.15, .95, .62]), lu[1]; g = over(g, lu, sm(.45, .85, damp + .12 * n2)); g = over(g, T('litter'), sm(.35, .7, K['wood'] * sm(-900, 700, e) + .2 * n2) * .8)
    t = L['marks']['town']; D, I, _ = cells(np.stack([x * .8 + z * .3, 0 * x, z * .8 - x * .3], -1), 620, 90); farm = sm(4300, 3400, np.hypot(x - t[0], z - t[1])) * sm(.03, .05, D) * (way > 40) * sm(.2, .12, steep)          # ploughed land round the town
    for n, a, b in (('dry', 0, .35), ('soil', .35, .55), ('meadow', .55, .75)): g = over(g, T(n), farm * (I >= a) * (I < b) * .95)
    g = over(g, T('red_sand'), sm(.42, .62, de + .12 * n2)); m = K['marsh'] * by; mo = T('moss'); g = over(g, (mo[0] * np.array([1.05, .80, .52]), mo[1]), sm(.4, .75, m + .25 * n2)); g = over(g, T('soil'), sm(.5, .8, m + .3 * n1 - .1)); d = T('dirt')
    ro = rock(s.P, .85 * K['desert'] + .62 * (1 - K['desert']) * (1 - sm(-300, 700, e) * K['peaks']) * (1 - .7 * K['wood'] - .5 * K['ridge']).clip(0, 1)); hi = sm(-200, 900, e) * K['peaks']
    g = over(g, T('gravel'), sm(.35, .8, hi * (.7 + .3 * n1) + 1.5 * hi * steep)); g = over(g, ro, np.maximum(sm(.17, .27, steep + .03 * n2), sm(.45, .9, hi * sm(2300, 3300, y + 300 * n1)))); c, h = g
    if NORTH_ is not None:          # round the Tor's gate the wood's floor, and bare rock over it
        a_, q_ = NORTH_.way(x, z); q_ = np.abs(q_) + 70 * n1 + 40 * n2; a_ = a_ + 60 * n2; g = over(g, T('litter'), sm(-1500, -250, a_) * sm(1150, 520, q_) * sm(-.5, .5, n2 + .6 * n1 + .5 * sm(-700, -100, a_)) * .8); g = over(g, T('gravel'), sm(-170, -30, a_) * sm(520, 330, q_) * .8); g = over(g, ro, sm(15, 60, a_) * sm(900, 560, q_) * sm(1500, 900, a_)); c, h = g
    snow = sm(3500, 4300, y + 420 * n1 + 160 * n2) * sm(.78, .58, steep + .05 * n2) * K['peaks']; c = mix(c, np.array([.83, .89, .97]) * (.97 + .03 * n2)[..., None], snow); h = h * (1 - snow) + 2 * snow; g = c, h
    g = over(g, T('sand'), sm(130, 40, sea + 30 * n2) * sm(-1500, -300, e) * (K['sea'] + K['town'] + K['marsh'] > .2)); g = over(g, d, sm(18, -14, way + 12 * n2 + 6 * n3)); g = over(g, d, sm(.3, .8, sm(330, 120, np.hypot(x - RING[0], z - RING[1]) + 50 * n2)) * .8)
    g = over(g, T('soil'), sm(44, 8, q + 18 * n2)); g = over(g, T('gravel'), sm(16, -8, q + 16 * n2) * sm(-120, -40, q + 20 * n2)); c, h = g; c = c * (1 + .08 * s.nz((3000, 1, 1200), 2, 115) + .06 * n1)[..., None]
    pool = m * sm(.35, .5, s.nz(420, 3, 91) + .35 * m) * sm(.05, .02, steep) * sm(60, 110, way); c = mix(c, np.array([.10, .17, .16]), pool * .9); h = h * (1 - pool); dep = np.clip(-sea, 0, None) * sm(-1500, -200, e); w = 1 - np.exp(-dep / 90); c = mix(c, np.array([.07, .22, .27]), w * .9)
    if SEAT is not None:          # round the town the grass has given up, and the paths are mud
        w = sm(2300, 150, seat.out(x, z, SEAT) + 260 * n1 + 90 * n2)[..., None]; dry = T('dry'); so = T('soil'); q_ = over(over((c, h), dry, w[..., 0] * sm(-.5, .6, n2 + .5 * n3) * .75 * sm(.25, .12, steep)), so, w[..., 0] * np.maximum(sm(40, -14, way + 16 * n2), sm(.6, 1.2, n1 + .5 * n2) * .7)); c = mix(c, q_[0], w); h = q_[1]; l = c.mean(-1, keepdims=True); c = mix(c, (l + (c - l) * .58) * np.array([.96, .94, .90]) * .88, w)
    k_ = .20; s.sky = s.sky + k_ * np.clip(.9 - s.sky, 0, 1); s.near = s.near + k_ * np.clip(1 - s.near, 0, 1); return s.show(c, h, np.clip(.8 * sm(30, 4, q + 8 * n2) * (q > -6) + pool, 0, .9))
