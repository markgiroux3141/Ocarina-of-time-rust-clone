"""The ones who hold it up. Each stands on 0, looks to -z, and has its hands on a beam 480 above it."""
from level import *
from clay import *
BL = (.05, .035, .03); GORE = (.42, .16, .12); DIRT = (.42, .38, .30); GUM = (.62, .30, .26)
def fang(at, d, L, w, r, turn=0.):
    """long, blunt and yellow, brown where it leaves the gum"""
    at, d = np.array(at, float), norm(np.array(d, float)); b = r.normal(0, .10, 3) * L; h = np.array([-.22, .0, .3, .62, .88, 1.0]); k = np.array([.70, .78, .96, 1., .80, .34]) * r.uniform(.9, 1.1); f = np.array([1., 1., .95, .8, .6, .3]); return tube([at + d * L * x + b * x * x for x in h], np.stack([w * k, w * .62 * f], -1), 7, 'fang', (1, L * 1.25), up=(np.cos(turn), .01, np.sin(turn)), tint=r.uniform(.72, 1.05))
def tooth_(at, d, L, w, r, turn=0.): return [rotten(m, at, d, L, r) for m in fang(at, d, L, w, r, turn)]
def gums_(c, R, r):
    """the ridge a row of teeth stands in, out of the same clay as the face: skin, then raw, then rotten"""
    was = (c.O, c.M, c.k_); c.frame(); P, Q = [], []
    for i, (at, d, L, w, _) in enumerate(R):
        d = norm(np.array(d)); P.append(np.array(at) - d * w * .55); Q.append(w * r.uniform(1.10, 1.40))
        if i < len(R) - 1 and np.linalg.norm(np.array(R[i + 1][0]) - at) < w * 7: P.append((np.array(at) + R[i + 1][0]) / 2 - d * w * .30); Q.append(w * .95)
    for a, b, p, q in zip(P, P[1:], Q, Q[1:]):
        if np.linalg.norm(b - a) < p * 7: c.cone(a, b, p, q, p * 1.5)
    for at, d, L, w, _ in R:
        d = norm(np.array(d)); at = np.array(at)
        c.tint(at - d * w * .9, (w * 2.3,) * 3, (.62, .36, .32), .45, .8)
        c.tint(at - d * w * .1, (w * 1.35,) * 3, (.30, .105, .09), .85, .65)
        c.tint(at + d * w * .6, (w * 1.05,) * 3, (.13, .06, .06), .9, .5)
        if r.uniform() < .6: c.tint(at - d * w * r.uniform(.8, 2.2), (w * r.uniform(.5, 1.),) * 3, (.12, .10, .08), .85, .6)
    c.frame(*was)
def head(c, r, jaw=1., wide=1., eyes=1., skew=0., bald=1., grin=False, teeth=True, long=1., lump_=True, extra=0, part='all'):
    """in the clay's frame: about 130 high, its middle between the eyes, looking to -z. jaw: how far it hangs open"""
    jd = 30 * jaw; f = c
    if part == 'jaw': f.d[:] = 60.
    f.ell((0, 26, 16), (46, 46, 56), 10); f.ell((skew * 14, 44, 24), (38, 34, 42), 14)            # the skull
    if lump_: f.ell((26 - 50 * (skew > 0), 58, 14), (20, 17, 24), 14); f.ell((-34, 40, 34), (15, 20, 20), 12)
    f.ell((0, -22, -20), (35 * wide, 34, 34), 18)                                                   # the muzzle
    for s in (-1, 1): f.ell((s * 34, -8, -22), (14, 11, 20), 10); f.cone((s * 6, 24, -40), (s * 38, 17 - 3 * s * skew, -25), 8, 9, 9)     # cheekbones, brows
    if part != 'top':
     f.ell((skew * 10, -46 - jd, -16), (28 * wide, 19, 29), 14); f.cone((skew * 10, -50 - jd, -36), (skew * 10, -56 - jd, -24), 14, 13, 12)       # the jaw, its chin
     for s in (-1, 1): f.path([(s * 37 * wide, -6, 4), (s * (36 * wide), -32 - jd * .5, 0), (s * 26 * wide + skew * 10, -48 - jd, -10)], (11, 8.5, 10), 9)       # the skin that still holds it
     for i in range(5 * (part == 'all')): f.cone(((i - 2) * 9, -64 - jd, -4 - 4 * (i % 2)), ((i - 2) * 7, -92 - jd * .7, 26), 4, 5, 7)     # strings of the throat
    my, mh = -36 - jd * .5, 11 + jd * .72; mw = 27 * wide; f.ell((skew * 6, my, -50), (mw, mh, 40), 5, cut=True); f.ell((skew * 6, my + 2, -24), (mw * .86, mh * .86, 34), 5, cut=True)
    for s in (-1, 1):
        k = eyes * (1.18 if s * skew > 0 else 1.); ey = 6 - 7 * (s * skew > 0); e = (s * 19.5, ey, -46); f.ell(e, (12.5 * k, 14.5 * k, 26), 6, cut=True); f.ell((s * 19, ey + 1, -26), (15 * k, 16 * k, 17), 4, cut=True); f.tint((s * 19.5, ey, -30), (14 * k, 15.8 * k, 60), BL, 1., .20); f.tint(e, (20 * k, 23 * k, 34), (.36, .26, .25), .85, .45); f.tint((s * 20, ey - 12, -44), (6.5, 7, 22), GORE, .85, .5, below=62)
        for j in range(3): f.path([(s * (6 + 5 * j), ey - 18 - 4 * j, -48 + 2 * j), (s * (18 + 5 * j), ey - 22 - 4 * j, -42 + 3 * j), (s * (31 + 4 * j), ey - 14 - 4 * j, -34 + 5 * j)], 2.0, 3)      # bags under them
    f.ell((0, -10, -54), (7.5, 11, 14), 3, cut=True); f.tint((0, -10, -48), (9, 12, 24), BL, .95, .3); f.cone((0, 15, -45), (0, 2, -50), 5, 5.5, 6)       # no nose any more
    f.tint((skew * 6, my, -26), (mw * 1.03, mh * 1.03, 58), BL, 1., .16); f.tint((skew * 6, my, -46), (mw * 1.42, mh * 1.32, 34), GUM, .85, .4); f.tint((skew * 8, my - mh, -46), (mw * .8, 8, 20), GORE, .8, .5, below=70)
    for i in range(3): a = 6 + 9 * i; f.path([(-34 + i * 3, 38 + a * .7, -28 + a * .4), (0, 30 + a * .9, -44 + a * .55), (34 - i * 3, 36 + a * .7, -28 + a * .4)], 2., 3)       # brow in folds
    for s in (-1, 1): f.ell((s * 45, 22, -10), (9, 15, 15), 9, cut=True); f.ell((s * 37 * wide, -26 - jd * .3, -24), (8, 15, 13), 8, cut=True); f.tint((s * 38 * wide, -26 - jd * .3, -26), (13, 20, 18), (.62, .55, .5), .7, .6)
    o = []; rows = {}
    if teeth:
        for up in ((1,) if part == 'top' else (1, -1)):
            for lay in range(1 + extra):
                n = 9 + (up < 0) * -1; q = np.linspace(-1.12, 1.12, n) + r.normal(0, .03, n)
                for a in q:
                    if r.uniform() < .07: continue
                    x = skew * 6 + mw * (.94 - .2 * lay) * np.sin(a); y = my + up * mh * (.95 - .1 * lay) * np.cos(a * .92); z = -50 + 15 * (1 - np.cos(a)) * 1.6 + 11 * lay; L = (mh * (.98 if grin else .62) if not grin else mh * 1.02) * r.uniform(.72, 1.18) * long * (1 - .3 * abs(a)); w = 4.7 * wide * r.uniform(.85, 1.15); p = f.w((x, y + up * 2.5, z)); d = f.M @ np.array([-np.sin(a) * .16 + r.normal(0, .07), -up, (-.12 if up > 0 else -.18) + r.normal(0, .06)]); u_ = f.M @ np.array([np.cos(a * .9), 0, np.sin(a * .9)]); tn = np.arctan2(u_[2], u_[0]); rows.setdefault((up, lay), []).append((p, d, L * f.k_, w * f.k_, tn)); o += tooth_(p, d, L * f.k_, w * f.k_, r, tn)
        for q in rows.values(): gums_(f, q, r); o += gumline(q, r, False)
        if (1, 0) in rows and (-1, 0) in rows and jaw > .3: o += strings(rows[1, 0], rows[-1, 0], r, 5, f.k_)
    return o
def hand(c, p, side, r, curl=1., k=1., n=4, up=(0, 1, 0), fwd=(0, 0, -1), hook=30.):
    """flat against what it holds: p the middle of the palm, up out of its back's other side, fingers along fwd and then over the edge"""
    if not getattr(c, "rough_", False): c.wait = getattr(c, "wait", []) + [lambda O_=c.O, M_=c.M, k_=c.k_: (c.frame(O_, M_, k_), hand(c, p, side, r, curl, k, n, up, fwd, hook), c.frame())]; return
    up, fw = norm(np.array(up, float)), norm(np.array(fwd, float)); sd = np.cross(up, fw); p = np.array(p, float); g = lambda a, b, h: p + (sd * a + fw * b + up * h) * k
    c.ell(g(0, 2, -6), (22 * k, 11 * k, 25 * k), 10, turn=np.stack([sd, up, -fw], 1)); c.cone(g(0, -22, -10), g(0, 6, -7), 13 * k, 15 * k, 12)
    for i in range(n):
        a = (i - (n - 1) / 2) * 12.5; s_ = a * .35; L = (1 - .12 * abs(i - (n - 1) / 2)) * r.uniform(.92, 1.15); q = [g(a, 18, -6), g(a + s_, 18 + 24 * L, -5), g(a + s_ * 1.6, 18 + 36 * L, 6 + 10 * curl), g(a + s_ * 1.7, 18 + 33 * L, 6 + (26 + hook) * curl * L), g(a + s_ * 1.6, 18 + 24 * L, 6 + (40 + hook) * curl * L)]
        c.path(q, np.array([8.2, 7.2, 7.4, 6.2, 4.2]) * k, 5); c.ell(q[1], np.array([8.8] * 3) * k, 4); c.ell(q[2], np.array([8.8] * 3) * k, 4); c.tint(q[4], (7 * k,) * 3, (.35, .28, .2), .8)
    c.path([g(-side * 18, -4, -8), g(-side * 34, 10, -12), g(-side * 40, 26, -6)], np.array([8, 7, 4.5]) * k, 7)
def arm_(c, sh, el, wr, r, k=1., knot=1.):
    sh, el, wr = (np.array(x, float) for x in (sh, el, wr)); u = el - sh; m = sh + u * .45; c.cone(sh, el, 23 * k, 14 * k, 14); c.ell(m + [0, -5, 0], (21 * k, 25 * k, 21 * k), 16); c.ell(el, (17 * k, 16 * k, 18 * k), 8); f = wr - el; c.path([el, el + f * .3, el + f * .65, wr], np.array([14, 18, 13, 11.5]) * k, 10); s = np.cross(f, [0, 0, 1.]); s = norm(s)
    for j in (-1, 0, 1): c.path([el + f * .2 + s * j * 7 * k - [0, 0, 13 * k], el + f * .6 + s * j * 6 * k - [0, 0, 10 * k], wr + s * j * 5 * k - [0, 0, 8 * k]], np.array([4.5, 3.4, 3]) * k, 5)      # sinews
def torso(c, r, ribs=6, belly=1., wd=1., skirt=True, hunch=1., base=0.):
    c.ell((0, 262, 10), (62 * wd, 64, 40), 14); c.ell((0, 322, 24), (80 * wd, 34, 40), 20); c.ell((0, 340, 34), (44, 26 * hunch, 34), 16); c.ell((0, 178, 14), (46 * wd * belly, 46, 38 * belly), 20); c.ell((0, 132, 14), (60, 34, 46), 18)
    for i in range(ribs):
        y = 296 - 17 * i; w = (60 - 2.4 * abs(i - 2)) * wd
        for s in (-1, 1): c.path([(s * w * 1.0, y + 9, 16), (s * w * .86, y + 1, -24), (s * w * .48, y - 7, -39), (s * 9, y - 1 - (i > 3) * 9, -40)], np.array([6, 6.6, 6.2, 5]), 2.5)
    c.path([(0, 304, -40), (0, 214, -42)], (8, 6), 6)       # breastbone
    for s in (-1, 1): c.path([(s * 84 * wd, 330, 0), (s * 46, 318, -34), (s * 6, 304, -36)], (9, 7, 7), 7)
    c.ell((0, 190, -30), (30, 24, 16), 14, cut=True)       # nothing in its belly
    if skirt:        # what's round its hips has turned to stone with the rest
        for a in np.linspace(0, 2 * np.pi, 15)[:-1]: w = r.uniform(.8, 1.15); x, z = np.cos(a), np.sin(a); c.path([(x * 50, 142, 14 + z * 38), (x * 66, 84, 12 + z * 54), (x * 72 * w, r.uniform(14, 52), 10 + z * 62 * w)], (14, 12, 5), 9)
def legs(c, r, spread=1., lean=0.):
    for s in (-1, 1):
        hip, kn, an = np.array([s * 34, 126, 10]), np.array([s * 84 * spread + lean, 96, -58]), np.array([s * 66 * spread + lean, 20, 8]); c.cone(hip, kn, 30, 20, 14); c.ell(kn, (21, 20, 21), 8); c.path([kn, kn * .45 + an * .55 + [0, 0, 9], an], (17, 18, 12), 10); c.ell(an + [0, -8, -22], (19, 12, 34), 10)
        for j in range(4): c.cone(an + [(j - 1.5) * 9, -11, -42], an + [(j - 1.5) * 13, -14, -68 + 3 * abs(j - 1)], 6.5, 4.5, 4)
        c.tint(an, (50, 34, 60), DIRT, .9, .6)
BOX_ = dict(lo=(-215, -12, -215), hi=(215, 566, 130))
def new(seed, h=5.8, **k): b = dict(BOX_, **k); return Clay(b['lo'], b['hi'], h, seed)
def neck(c, a, b, r=26., k=16.):
    a, b = np.array(a, float), np.array(b, float); c.cone(a, b, r * 1.35, r, k)
    for t in np.linspace(-1, 1, 5): c.path([a + [t * 30, -6, -26], (a + b) / 2 + [t * 20, -14, -19], b + [t * 16, -20, -4]], (5, 4.4, 5), 5)
    c.path([a + [0, 26, 8], (a + b) / 2 + [0, 24, 0], b + [0, 26, 14]], (11, 10, 8), 7)       # the knobs of its spine
def finish(c, seed, k=1.):
    c.frame(); c.rough(2.0 * k, 26 * k, seed).rough(1.1 * k, 11 * k, seed + 1); c.rough_ = True; [f() for f in getattr(c, 'wait', [])]; c.wait = []; return c
def one(kind):
    """-> body clay, head clay or None, where the head turns, teeth of body, teeth of head"""
    r = np.random.default_rng(dict(A=1, B=2, C=3, D=4, E=5, F=6)[kind]); c = new(ord(kind)); o = []; H = None; at = None; ho = []
    def own_head(p, M, k=1., **kw):
        """a head of its own, that can turn on its neck; p: where the head's middle is, about the neck's end"""
        nonlocal H, at; h = Clay((-95, -150, -118), (95, 105, 92), 3.7, seed=ord(kind)); h.frame(p, M, k); t = head(h, r, **kw); h.frame(); h.ell((0, 0, 0), (27, 27, 27), 14); H = h.rough(1.1, 22, 9).rough(.5, 8, 5); return t
    if kind == 'A':      # it screams
        torso(c, r); legs(c, r); [arm_(c, (s * 84, 330, 14), (s * 166, 316 + 14 * s, -34), (s * 134, 440, -4), r) for s in (-1, 1)]; [hand(c, (s * 132, 474, -6), s, r) for s in (-1, 1)]; at = np.array([0, 338, -52.]); neck(c, (0, 330, 0), at); ho = own_head((0, -14, -50), rot(16, 0, 6), jaw=1.25, skew=.35)
    if kind == 'B':      # two heads, and one arm too many
        torso(c, r, wd=1.12); legs(c, r, 1.1); [arm_(c, (s * 92, 330, 14), (s * 172, 300, -20), (s * 140, 440, -4), r) for s in (-1, 1)]; [hand(c, (s * 138, 474, -6), s, r) for s in (-1, 1)]
        neck(c, (-22, 326, -4), (-46, 306, -62), 22); neck(c, (30, 334, 0), (58, 348, -50), 18); c.frame((-54, 290, -104), rot(20, -10, -16), .98); o += head(c, r, jaw=.95, skew=-.5); c.frame((72, 346, -88), rot(24, 22, 26), .74); o += head(c, r, jaw=.0, grin=True, skew=.4, lump_=False); c.frame()
        arm_(c, (60, 262, -20), (112, 200, -84), (64, 176, -132), r, .72); hand(c, (52, 172, -146), 1, r, .5, .78, up=(-.1, 1, .25), fwd=(-.6, -.1, -.8), hook=4)
    if kind == 'C':      # no neck; mostly mouth
        torso(c, r, ribs=3, wd=1.25, belly=1.35); legs(c, r, 1.12); [arm_(c, (s * 100, 330, 14), (s * 150, 392, -40), (s * 118, 446, -8), r, 1.12) for s in (-1, 1)]; [hand(c, (s * 118, 474, -6), s, r, k=1.12) for s in (-1, 1)]
        c.ell((0, 292, -20), (76, 60, 50), 22); c.frame((0, 302, -44), rot(10), 1.42); o += head(c, r, jaw=1.5, wide=1.32, eyes=.82, skew=.15, long=1.45, extra=1, lump_=False); c.frame()
    if kind == 'D':      # one arm is gone: it uses its head
        torso(c, r, wd=.96); legs(c, r, 1., 10); arm_(c, (84, 330, 14), (172, 330, -30), (142, 440, -4), r); hand(c, (142, 474, -6), 1, r); c.cone((-80, 330, 14), (-122, 318, -4), 25, 19, 12); c.ell((-140, 312, -10), (17, 15, 16), 4, cut=True); c.tint((-128, 314, -8), (22, 26, 26), GORE, .95, .4, below=60); c.cone((-118, 318, -4), (-150, 306, -18), 5, 3, 3)
        neck(c, (-8, 336, 6), (-30, 392, -16), 28); c.frame((-44, 420, -48), rot(14, -8, -74), 1.02); o += head(c, r, jaw=.8, skew=.5); c.frame(); c.ell((-10, 462, -10), (60, 18, 44), 18)
    if kind == 'E':      # it can't bear to look; two of its hands do that for it
        torso(c, r, wd=1.04); legs(c, r, .96); [arm_(c, (s * 88, 334, 16), (s * 168, 322, -20), (s * 140, 440, -4), r) for s in (-1, 1)]; [hand(c, (s * 138, 474, -6), s, r) for s in (-1, 1)]; neck(c, (0, 330, 0), (0, 322, -56)); c.frame((0, 306, -98), rot(12), 1.05); o += head(c, r, jaw=.42, grin=True, wide=1.3, skew=.1, long=.98); c.frame()
        for s in (-1, 1): arm_(c, (s * 74, 280, -10), (s * 126, 226, -96), (s * 72, 288, -150), r, .74); hand(c, (s * 48, 306, -158), s, r, .35, .86, up=(-s * .15, -.05, 1), fwd=(-s * .75, .62, 0), hook=0)
    if kind == 'F':      # its head is on the wrong way up
        torso(c, r, wd=.92, belly=.8); legs(c, r, .92); [arm_(c, (s * 80, 330, 14), (s * 158, 340, 26), (s * 128, 440, -4), r, .92) for s in (-1, 1)]; [hand(c, (s * 126, 474, -6), s, r) for s in (-1, 1)]; at = np.array([0, 330, -56.]); neck(c, (0, 330, 0), at); ho = own_head((0, 0, -50), rot(-8, 0, 172), 1.02, jaw=.5, grin=True, wide=1.25, skew=-.2)
    c.tint((0, 30, 0), (170, 60, 130), DIRT, .7, .8); return finish(c, ord(kind)), H, at, o, ho
def tired():
    """in the floor to its waist, its hands over its head; what it holds is 190 above the floor"""
    r = np.random.default_rng(12); c = Clay((-190, -110, -160), (190, 200, 120), 5., 12); c.ell((0, 62, 8), (66, 62, 46), 14); c.ell((0, 112, 22), (78, 30, 40), 18); c.ell((0, -20, 12), (50, 70, 42), 20)
    for i in range(5):
        y = 92 - 16 * i
        for s in (-1, 1): c.path([(s * 60, y + 9, 14), (s * 52, y + 1, -26), (s * 30, y - 7, -40), (s * 8, y - 1, -41)], (5, 5.2, 5, 4), 4)
    for s in (-1, 1): arm_(c, (s * 84, 118, 12), (s * 158, 84 + 8 * s, -40), (s * 120, 160, -10), r, .95); hand(c, (s * 118, 183, -14), s, r, hook=6)
    neck(c, (0, 116, 0), (0, 92, -58)); c.frame((0, 74, -102), rot(6, 0, 8), 1.0); o = head(c, r, jaw=1.0, skew=-.4); c.frame(); c.tint((0, -20, 0), (190, 60, 150), DIRT, .8, .8); return finish(c, 5), None, None, o, []
def jaw_only(c, r, wide=1., skew=0., L_=1.):
    """the lower jaw about its own hinge, shut; its teeth stand up"""
    f = c; f.ell((skew * 10, -46, -32), (29 * wide, 17, 33), 12); f.cone((-10, -56, -50), (10, -56, -50), 13, 13, 12); o = []
    for s in (-1, 1): f.path([(s * 37 * wide, 0, 0), (s * 36 * wide, -30, -4), (s * 26 * wide, -46, -22)], (12, 11, 12), 9)
    f.ell((skew * 10, -30, -34), (24 * wide, 16, 34), 5, cut=True); f.tint((skew * 10, -28, -30), (26 * wide, 17, 42), BL, 1., .2); f.tint((skew * 10, -32, -40), (34 * wide, 18, 44), GUM, .85, .4); f.tint((0, -40, -62), (24, 9, 16), GORE, .8, .5, below=50)
    R_ = []
    for a in np.linspace(-1.15, 1.15, 11): x = skew * 10 + 26 * wide * np.sin(a); z = -30 - 34 * np.cos(a) + 3; d = f.M @ np.array([np.sin(a) * .1 + r.normal(0, .06), 1, -.1 + r.normal(0, .06)]); L = 27 * r.uniform(.75, 1.25) * L_ * (1 - .3 * abs(a)); u_ = np.array([np.cos(a * .9), 0, np.sin(a * .9)]); o += tooth_(f.w((x, -39, z)), d, L * f.k_, 4.8 * wide * f.k_, r, np.arctan2(u_[2], u_[0])); R_.append((f.w((x, -39, z)), d, L * f.k_, 4.8 * wide * f.k_, np.arctan2(u_[2], u_[0])))
    gums_(f, R_, r); return o + gumline(R_, r, False)
KK = 2.15; KH = 1.05      # the great one: so many times the others; its head against its body
HEADK = np.array([0, 336, -76.]) * KK; HINGE = np.array([0, -12, 2.]) * KK * KH      # where its neck ends; its jaw's hinge, about its head's middle
def great():
    r = np.random.default_rng(99); c = Clay((-600, -20, -480), (600, 1190, 330), 11., 99); c.frame(k=KK); o = []
    c.ell((0, 268, 10), (70, 66, 42), 14); c.ell((0, 326, 26), (92, 34, 42), 20); c.ell((0, 346, 36), (50, 30, 36), 16); c.ell((0, 184, 18), (46, 50, 36), 20); c.ell((0, 118, 14), (74, 40, 54), 18)
    for i in range(7):
        y = 304 - 17 * i; w = 64 - 2.2 * abs(i - 2)
        for s in (-1, 1): c.path([(s * w, y + 9, 16), (s * w * .88, y + 1, -24), (s * w * .56, y - 7, -40), (s * 17, y - 3 - (i > 3) * 6, -44)], (5.6, 6, 5.6, 4.6), 2.5)
    c.ell((0, 236, -40), (17, 46, 22), 8, cut=True); c.tint((0, 236, -34), (22, 52, 30), (.30, .12, .10), .95, .4)       # its breast is open
    for s in (-1, 1):
        c.path([(s * 90, 332, 0), (s * 48, 322, -34), (s * 8, 312, -40)], (9, 7, 7), 7); arm_(c, (s * 96, 334, 14), (s * 178, 352, -44), (s * 132, 440, -20), r, 1.02); hand(c, (s * 130, 470, -24), s, r, hook=-14)       # four that carry
        arm_(c, (s * 92, 310, 30), (s * 214, 330, 6), (s * 226, 440, 20), r, .92); hand(c, (s * 226, 470, 12), s, r, hook=-14)
        arm_(c, (s * 78, 276, -6), (s * 134, 196, -78), (s * 58, 176, -150), r, .78); hand(c, (s * 30, 172, -160), s, r, .8, .85, up=(0, 1, 0), fwd=(-s, 0, -.15), hook=2)      # and two that cradle
    for s in (-1, 1): c.cone((s * 44, 108, 10), (s * 150, 86, -118), 40, 26, 16); c.ell((s * 150, 84, -118), (27, 26, 27), 8); c.path([(s * 150, 84, -118), (s * 96, 44, -128), (s * 24, 22, -142)], (22, 22, 15), 10); c.ell((s * 6, 18, -156), (30, 13, 19), 10)       # it sits, its legs under it
    for a in np.linspace(0, 2 * np.pi, 19)[:-1]: w = r.uniform(.8, 1.2); x, z = np.cos(a), np.sin(a); c.path([(x * 58, 128, 14 + z * 42), (x * 82, 60, 12 + z * 62), (x * 98 * w, r.uniform(0, 20), 10 + z * 78 * w)], (15, 13, 7), 9)
    neck(c, (0, 330, 0), (0, 336, -76), 30); c.tint((0, 0, 0), (260, 60, 260), DIRT, .75, .8); c = finish(c, 99, 1.6)
    k = KK * KH; h = Clay(np.array([-64, -72, -122]) * k, np.array([64, 92, 82]) * k, 5.6, 7); h.frame(k=k, at=np.array([0, 0, -40]) * k); ho = head(h, r, jaw=.35, wide=1.22, eyes=1.12, skew=.12, long=2.0, part='top'); h.frame(); h.ell((0, 0, 0), (64, 64, 64), 24); h.rough(2.2, 44, 9).rough(1.0, 16, 5)
    j = Clay(np.array([-64, -96, -100]) * k, np.array([64, 24, 30]) * k, 5.6, 8); j.frame(k=k); jo = jaw_only(j, r, 1.22, .12, 1.25); j.frame(); j.rough(1.8, 40, 3).rough(.9, 16, 4)
    ho = [m for m in ho]; return c, h, HEADK, [], ho, j, jo
CACHE_ = os.path.join(KEEP, 'clay')
def made(name, fn, *a):
    os.makedirs(CACHE_, exist_ok=True); sg = hashlib.sha1(src('clay.py', 'bearers.py') + repr(a).encode()).hexdigest()[:12]; f = os.path.join(CACHE_, f'{name}_{sg}.pkl')
    if os.path.exists(f): return pickle.load(open(f, 'rb'))
    for x in os.listdir(CACHE_):
        if x.startswith(name + '_'): os.remove(os.path.join(CACHE_, x))
    v = fn(*a); pickle.dump(v, open(f, 'wb')); return v
def preview_make(k): made(k, great) if k == 'K' else made(k, tired) if k == 'T' else made(k, one, k)
def preview(k):
    if k == 'K':
        c, h, at, o, ho, j, jo = made(k, great); ms = c.mesh(); n = len(ms[0][2]); hm, jm = h.mesh() + ho, j.mesh() + jo; print('great', n, len(hm[0][2]), len(jm[0][2])); hg = at + HINGE + np.array([0, 0, -40]) * KK * KH; op = [(np.asarray(V) @ rot(22).T, np.asarray(N) @ rot(22).T, F, U, m, t) for V, N, F, U, m, t in jm]; a_ = ms + move(hm, at) + move(jm, hg); b_ = ms + move(hm, at) + move(op, hg); return k, n, look(a_, None), look(b_, None, (-12, 25)), look(b_, None, (-6, 0), k=1.05, mid=at + [0, -60, 0])
    c, H, at, o, ho = made(k, tired) if k == 'T' else made(k, one, k); ms = c.mesh() + o; n = len(ms[0][2]); 
    if H is not None: ms += move(H.mesh() + ho, at); n += len(ms[-1 - len(ho)][2])
    return k, n, look(ms, None, (0, 0)), look(ms, None, (-12, 25), (520, 620)), look(ms, None, (-20, 0), (520, 620), k=2.6, mid=(0, 300 if k != 'T' else 80, -80))
if __name__ == '__main__':
    from concurrent.futures import ProcessPoolExecutor
    ks = sys.argv[2]
    with ProcessPoolExecutor(7) as ex: rs = list(ex.map(preview, ks))
    s = Image.new('RGB', (420 * len(rs), 500 * 3)); 
    for i, (k, n, a, b, c) in enumerate(rs): [s.paste(q.resize((420, 500)), (420 * i, 500 * j)) for j, q in enumerate((a, b, c))]; print(k, n)
    s.save(sys.argv[1])
