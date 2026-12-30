"""What the shell looks like from inside: mother-of-pearl in the deep, striped and mossy where the roof is broken, rock where one came in."""
import os
from shape import *
import land
from land import *
DENS = .14 if os.environ.get('DRAFT') else .40
SKY = dict(sun=tuple(SUN), sun_col=(1.25, 1.12, .82), sky_col=(1.1, 1.3, 1.15), bounce=(.60, .61, .62))
TEAL, ROSE, AMBER, BLUE, VIOLET, PALE, GOLD = (.14, .62, .50), (.95, .42, .34), (1., .62, .26), (.14, .46, .80), (.42, .26, .66), (.80, .72, .66), (.80, .52, .18)
def lamp_(t, u, up, col, reach): return tuple(at(t, u, up)), col, reach
GLOWS = [lamp_(1.75, .72, 60, TEAL, 420), lamp_(3.10, .74, 60, TEAL, 420), lamp_(WINDOW, -.93, 330, ROSE, 420), lamp_(1.62, 0., 330, VIOLET, 420), lamp_(3.75, .70, 60, TEAL, 420), lamp_(4.35, -.66, 60, GOLD, 440), lamp_(4.55, .4, 190, PALE, 330),
         lamp_(5.10, .45, -80, BLUE, 460), lamp_(5.50, -.45, -80, BLUE, 460), lamp_(5.80, .6, 150, TEAL, 330), lamp_(6.25, -.62, 60, AMBER, 380), lamp_(6.95, -.55, 60, VIOLET, 380), lamp_(7.62, .6, 90, PALE, 300), lamp_(8.05, -.6, 90, PALE, 300), lamp_(8.45, .55, 90, ROSE, 300),
         ((0., 420., 0.), AMBER, 640), (tuple(out(WINDOW) * 300 + [0, 330, 0]), ROSE, 420), ((0., LOW + 60, 0.), AMBER, 460), (tuple(out(DRAIN) * 250 + [0, LOW + 60, 0]), PALE, 300), (tuple(out(MOUTH) * 330 + [0, LOW + 80, 0]), GOLD, 330), lamp_(.35, .3, 300, VIOLET, 900), lamp_(.80, -.72, 330, (.36, .62, .30), 800), lamp_(1.20, .5, 260, VIOLET, 800), (tuple(out(CRACK) * (float(R(CRACK)) + 520) + [0, 110, 0]), GOLD, 420)]
def glow_at(P, N, solid=None):
    """the light of what shines by itself, as far as nothing stands in its way"""
    o = np.zeros(P.shape)
    for c, col, r in GLOWS:
        d = np.array(c) - P; l = np.linalg.norm(d, axis=-1); m = l < r
        if not m.any(): continue
        dm, lm, nm = d[m], l[m], N[m]; k = (1 - lm / r) ** 1.6 * (.35 + .65 * np.clip((dm * nm).sum(-1) / np.maximum(lm, 1), 0, 1))
        if solid is not None: w = -dm / np.maximum(lm, 1e-3)[:, None]; k = k * (solid.far(np.tile(np.float32(c), (len(dm), 1)), w, 9000.) > lm - 16)
        o[m] += k[:, None] * np.array(col) * 1.5
    return o
def trail(P):
    """how far from the way something soft and heavy goes, night after night"""
    if 'l' not in _T:
        q = np.linspace(1.5, 8.75, 90); o = np.interp(q, [SEPTA[n][0] for n in SEPTA], [SEPTA[n][3] for n in SEPTA]) + .22 * np.sin(q * 5.3) * np.interp(q, sorted([x for n in SEPTA for x in (SEPTA[n][0] - .3, SEPTA[n][0], SEPTA[n][0] + .3)]), [1, 0, 1] * len(SEPTA)); _T['l'] = [(*at(a, b)[[0, 2]], 26 * (1 - .05 * a)) for a, b in zip(q, o)]
    return along(P[..., 0], P[..., 2], [_T['l']])
_T = {}
def pearl(P, t, u, v, e):
    """mother-of-pearl, laid down line after line as it grew"""
    s = t * 58 + 2.2 * v * v + 1.2 * noise(P, 300, 2, 20); n = noise(P, 190, 3, 21); f = noise(np.stack([s * 3.1, 0 * s, u * .6], -1), 1., 2, 22); g = noise(np.stack([s * .55, 0 * s, u * .4], -1), 1., 2, 23)
    q = .5 * n + .10 * s + .7 * u + P[..., 1] / 260; w = [.5 + .5 * np.cos(q * 2.3 + a) for a in (0., 2.1, 4.2)]; z = sum(w); c = (w[0][..., None] * hexc('#8fdccb') + w[1][..., None] * hexc('#e9b9c4') + w[2][..., None] * hexc('#efe2b8')) / z[..., None]; c = mix(c, hexc('#e6dccb') * np.ones(3), .22 + .12 * n)
    return c * (.86 + .07 * f + .08 * g)[..., None], .55 * f + 1.1 * g
def slate(P):
    D, I, O = cells(P + noise(P, 60, 2, 31)[..., None] * 9, (90, 48, 90), 30); D2, I2, _ = cells(P, (32, 20, 32), 32); n = noise(P, 150, 3, 33); g = noise(P, 14, 3, 34); v = .46 + .16 * (I - .5) + .07 * (I2 - .5) + .09 * n + .05 * g; v = v * (.66 + .34 * sm(0, .06, D)) * (.88 + .12 * sm(0, .08, D2)); return ramp(v, '#0d1213', '#2a302c', '#545a4c', '#83836c', '#b2ae90'), 3 * (I - .5) + 1.6 * sm(0, .1, D) + .6 * g
def inside(s):
    P = s.P; t, r = turn(P + s.N * 9); y = P[..., 1]; q = np.clip(t, 0, CORE); m, hw, hh, yc = tube(q); u, v = (r - m) / hw, (y - yc) / hh; e = np.hypot(u, v); heart = t >= CORE; H = heart_r(P); s.slow = s.nz(420, 2, 80); k = s.dens; up_ = s.N[..., 1]; n1, n2, n3 = s.nz(210, 3, 81), s.nz(54, 3, 82), s.nz(17, 2, 83)
    U = P @ s.R if s.kind == 'side' else P[..., 0]; flat = lambda n: lay(n, P[..., 0] * k, P[..., 2] * k, s.slow); tall = lambda n: lay(n, U * k, -y * k, s.slow)
    rock = np.where(t < 0, 1., np.where(heart, 0., sm(1.10, 1.16, e + .02 * n2) * (y > 200))); gone = np.clip((t - 1.5) / 7.3, 0, 1); open_ = gaussian_filter(np.clip(s.sky * 5, 0, 1), 4); fl = floor_(np.clip(t, 0, 99)); hi = np.maximum(y - fl, 0)
    dpool = np.hypot(P[..., 0] - at(HOLE, -.05)[0], P[..., 2] - at(HOLE, -.05)[2]); day = np.clip(open_ + .8 * np.exp(-np.maximum(dpool - 150, 0) / 260) * (t < 3.4) * (t > 1.5), 0, 1)
    # ------------ the shell
    c, h = pearl(P, t, np.where(heart, 0, u), np.where(heart, hi / 200, v), e); outer = sm(3.7, 2.6, t) * ~heart
    st = np.sin(t * 27 + 1.8 * noise(P, 260, 2, 41) + 1.1 * np.sin(v * 3.2 + 1)) + .35 * n2; fr = sm(.25, .75, st + .5 * (v - .25)) * sm(-.15, .35, v + .15 * n2) * outer; c = mix(c, hexc('#a4532a') * (.80 + .16 * n1 + .08 * n3)[..., None], fr * .80)       # flames, as on its outside
    c = mix(c, hexc('#c9b48c') * (1 + .06 * n3)[..., None], .45 * outer * (1 - fr)); D, I, _ = cells(P + n2[..., None] * 8, 210, 42); cr = sm(.012, .003, D) * (I > .62) * sm(-.2, .5, n1); c = c * (1 - .42 * cr)[..., None]; h = h - 2.4 * cr
    near = np.min([np.abs(q - SEPTA[n][0]) * r for n in SEPTA], 0); c = c * (1 - .30 * sm(60, 6, np.abs(near - 24)) * (e > .9))[..., None]
    low = np.exp(-hi / 70); stain = .72 * np.clip(.75 * low + .25 * n1 * low + .30 * sm(.4, 1.4, noise(P * [1, .12, 1], 34, 3, 43)) * sm(500, 0, hi) - .25 * gone, 0, 1); c = mix(c, c * hexc('#6e6a44'), stain); wet = np.clip(.25 + .35 * gone + .3 * n2, 0, .7)
    ms = sm(.55, .95, .85 * day + .55 * low * outer + .22 * n2 + .16 * n1 + .35 * up_ - .15); c, h = over((c, h), tall('moss'), ms * .96); c, h = over((c, h), slate(P), rock); c, h = over((c, h), tall('moss'), rock * sm(.3, .9, .3 + .5 * day + .4 * n2 + .6 * up_) * .9)
    # ------------ the floor
    cream = flat('sand'); cream = (mix(cream[0], hexc('#d8c8c0') * (.9 + .1 * n3)[..., None], .62) * .92, cream[1]); g = over(flat('soil'), flat('dirt'), sm(.0, 1., n1 + .3 * n2) * .8); g = over(g, cream, sm(.25, .75, 1.35 * gone + .22 * n2 - .1)); D, I, _ = cells(P * [1, 0, 1], 11, 44); g = over(g, (hexc('#d8ccb8') * (.62 + .3 * I)[..., None], 1.4 + 2 * D), sm(.10, .2, D) * (I > .93 - .06 * gone) * .8)
    lit = np.clip(day * 1.2 + .55 * outer, 0, 1); g = over(g, flat('litter'), sm(.5, .9, .55 * outer + .4 * n1) * .8); g = over(g, flat('moss'), sm(.5, .85, .55 * lit + .30 * n2 + .20 * n1 + .55 * np.abs(u) ** 3 * (1 - gone)) * (t < 5.9)); g = over(g, flat('lush'), sm(.6, .9, day + .2 * n2 - .1)); tr = np.where((t > 1.4) & (t < 8.9), trail(P), 99.); slick = sm(8, -8, tr + 5 * n2 + 3 * n3)
    g = over(g, flat('soil'), slick * .75 * (1 - gone)); hu = .5 + .5 * np.cos(P[..., 0] / 23 + P[..., 2] / 31 + 3 * n2); sl = mix(hexc('#bfe6d6') * np.ones(3), hexc('#f0c8e0') * np.ones(3), hu); film = slick * (.45 + .35 * sm(-.4, .8, n3 + n2)); g = (mix(g[0], sl, film * .95), g[1] * (1 - .6 * slick))
    deep = (y < 130) & (r < 480) & heart; shelf = np.exp(-((y - GUTTER) / 12) ** 2) * (t > 2.3) * (t < 5.1) * (u < -.2) > .4; fm = sm(.62, .80, up_ + .04 * n2) * ((y < fl + 60) | (rock > .5) | shelf); c, h = over((c, h), g, fm); wet = wet * (1 - fm) + fm * np.maximum(.15 * gone, .95 * slick)
    # ------------ under water
    for lvl, on_ in ((WATER, (t > 4.80) & (t < 5.82)), (POOL, (dpool < 230) & (t > 1.5) & (t < 3.4))): d = np.where(on_, lvl - y, 0.); a = sm(0, 5, d); c = mix(c, mix(c * np.array([.55, .85, .82]), np.array([.05, .22, .24]) * np.ones(3), 1 - np.exp(-np.clip(d, 0, None) / 130)), a); wet = np.maximum(wet * (1 - a), .8 * sm(-7, 0, d) * on_ * (1 - a))
    # ------------ light: what gets through the shell, and what shines in it
    f = s.g(s.E, s.step).reshape(-1, 3); nn = s.g(s.F, s.step).reshape(-1, 3); gl = glow_at(f + nn * 4, nn, s.L.solid); gl = np.stack([s.fine(gl[:, i]) for i in range(3)], -1)
    w0 = out(WINDOW) * (float(R(WINDOW + TAU)) + ROOM) + [0, 330, 0]; d = np.linalg.norm((P - w0) * [1, 1.25, 1], axis=-1); thin_ = np.exp(-(d / 210) ** 2) * (t > 1.5) * (t < 3.4) * (u < -.4) * (.75 + .16 * n2 + .22 * np.cos(t * 160 + n1)) * (1 - ms) * (1 - cr)
    gl = gl + thin_[..., None] * np.array([1.0, .50, .30]) * .95; gl = gl + (heart * ~deep * np.clip(1 - np.abs(hi - 150) / 260, 0, 1) * (.30 + .10 * n1))[..., None] * np.array([1., .55, .38]) * (1 - fm)[..., None]
    dim = np.interp(np.where(t < 0, 2., np.clip(t, 0, 9)), [0, 1.45, 1.6, 3.3, 3.5, 5, 7, 9], [.46, .46, 1., 1., .84, .72, .68, .72]) * np.where(deep, .62, 1.); return s.show(c, h, wet, gl, dim)
POOL = -9.
def lit_at(L, P, N, n=16):
    N = np.asarray(N, float); l = np.linalg.norm(N, axis=1)[:, None]; N = np.where(l > 1e-6, N / np.maximum(l, 1e-6), [0, 1., 0]); return land.lift(L.mix(N, L.sunny(P, N, 3), *L.sky(P, N, n)) * .8 + glow_at(np.asarray(P, float) + N * 4, N, L.solid))
