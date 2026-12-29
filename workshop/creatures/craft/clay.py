"""Clay: bodies that somebody made by hand. Wet dark clay with thumb marks, matted fur, brass, rubber, glass and rust. On top of flesh.py.
They move as smoothly as anyone: `snap` and `jerk` are gentle here, not the jolts that flesh.py has."""
from flesh import *
UMBER, PEAT, OCHRE, RUST, LIVER, PUTTY, SLATE, TAR = (.44, .27, .17), (.25, .17, .13), (.72, .48, .24), (.56, .24, .11), (.42, .15, .12), (.70, .60, .47), (.34, .38, .42), (.12, .10, .10)
def clay(name):
    b = wild(name); rn = lambda s, a, k, w=64, h=64: (lambda g: (g - g.mean()) / g.std())(gaussian_filter(np.random.default_rng(s).normal(0, 1, (h, w)), (a, k), mode='wrap')); crack = lambda s, a, k, w: np.clip(1 - np.abs(rn(s, a, k)) / w, 0, 1); yy, xx = np.mgrid[0:64, 0:64]; g = np.random.default_rng(41)
    L = .82 + .07 * rn(51, 5, 5) + .035 * rn(52, .8, .8)      # pressed on by thumbs, scraped with a wire, still wet
    for _ in range(9):
        cx, cy, t = *g.uniform(0, 64, 2), g.uniform(0, 3); dx, dy = (xx - cx + 32) % 64 - 32, (yy - cy + 32) % 64 - 32; u, v = dx * np.cos(t) + dy * np.sin(t), -dx * np.sin(t) + dy * np.cos(t); d = np.hypot(u / 9.5, v / 6.5); m = sm(1, .75, d); L = L * (1 - m * .16) + m * .055 * np.sin(np.hypot(u, v * 1.5) * 2.6 + .5 * np.sin(u * .6)) + .16 * np.exp(-((d - 1.08) / .10) ** 2) * (v > 0)
    T = L[..., None] * np.array([1, .95, .90]); T *= (1 - .42 * crack(53, 1.0, 7, .10))[..., None]; T *= (1 - .5 * crack(54, 6, 1.6, .05))[..., None]; T += (np.clip(rn(55, .9, 1.9) - 1.75, 0, 1) * .55)[..., None] * np.array([1, .97, .9]); b.pic('clay', np.clip(T, 0, 1))
    s = rn(56, 5, .75); q = rn(57, 4, 4); T = (.52 + .15 * s + .10 * q)[..., None] * np.array([1, .9, .8]); T *= (1 - .55 * crack(58, 7, 2.2, .16))[..., None]; b.pic('fur', np.clip(T, .03, 1)); a = sm(0, .12, 1 - yy / 63.) * ((yy / 63.) ** 1.6 * 2.3 - .62 < rn(59, 9, .8)); b.pic('tuft', np.dstack([np.clip(T * 1.05, .03, 1), a > .3]), ('repeat', 'clamp'), True)
    L = .62 + .06 * rn(60, 5, 5) + .035 * rn(61, .8, .8); T = L[..., None] * np.array([1., .80, .42]); w = sm(.2, 1.3, rn(62, 3.4, 3.4))[..., None]; T = T * (1 - w * [.62, .42, .34]); T += (np.clip(rn(63, 1.8, 2.2) - 1.3, 0, 1) * .5)[..., None] * np.array([1, .9, .6]); b.pic('brass', np.clip(T, 0, 1))
    L = .36 + .05 * rn(64, 3, 3); T = L[..., None] * np.array([1, .97, .94]); T += (np.clip(rn(65, 2.4, 1.0) - 1.1, 0, 1) * .34)[..., None]; T *= (1 - .4 * crack(66, 3, 3, .05))[..., None]; b.pic('rubber', np.clip(T, 0, 1))
    wv = .5 + .5 * np.sin(xx * np.pi / 2) * np.sin(yy * np.pi / 2); L = .60 + .13 * wv + .08 * rn(67, 4, 4); T = L[..., None] * np.array([1, .93, .78]); q = sm(.3, 1.5, rn(68, 5, 5))[..., None]; T *= 1 - q * [.45, .55, .58]; b.pic('canvas', np.clip(T, 0, 1))
    v = np.maximum.reduce([crack(69, 6, 3, .10), crack(70, 2.5, 5, .07) * .8, crack(71, 1.6, 1.6, .05) * .5]); T = (.80 + .14 * rn(72, 6, 6))[..., None] * np.array([1., .17, .07]); T = T * (1 - .82 * v[..., None]); b.pic('membrane', np.clip(T, 0, 1), two=True, lit=False)
    y, x = (np.mgrid[0:32, 0:32] - 15.5) / 15.5; d = np.hypot(x, y); lens = lambda c, k: np.clip(np.array(c) * (.16 + k * sm(1.0, .1, np.hypot(x - .1, y - .25)))[..., None] + (sm(.24, .10, np.hypot(x + .36, y + .40)) * .95 + .34 * sm(.09, .02, np.abs(np.hypot(x - .02, y - .02) - .76)) * (x + y > .5))[..., None], 0, 1)
    for n, c, k in (('lens', (.42, .55, .40), .55), ('lamp', (1., .66, .20), 1.2), ('green', (.30, 1., .42), 1.0), ('ruby', (1., .16, .08), .9)): b.pic('eye_' + n, lens(c, k), 'clamp', True, n == 'lens')
    bead = np.ones((32, 32, 3)) * (.13, .04, .03); bead += sm(.9, .3, np.hypot(x - .2, y - .3))[..., None] * np.array([.62, .10, .05]); bead += (sm(.22, .08, np.hypot(x + .3, y + .36)))[..., None]; b.pic('eye_bead', np.clip(bead, 0, 1), 'clamp'); return b
def bend(P, n=14):
    """a smooth way through the points"""
    P = np.array(P, float); q = np.concatenate([[2 * P[0] - P[1]], P, [2 * P[-1] - P[-2]]]); o = []; m = len(P) - 1
    for t in np.linspace(0, m - 1e-6, n): i = int(t); u = t - i; a, b, c, d = q[i:i + 4]; o.append(.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u * u + (3 * b - a - 3 * c + d) * u ** 3))
    return np.array(o)
def near(P, B):
    """for each point the last bone it has passed. B: [(bone, at which part of the way), ...]"""
    n = len(P); return [[k for k, a in B if a <= i / max(n - 1, 1) + 1e-6][-1] for i in range(n)]
def hoop(b, at, R, r, bone, mat='brass', d=(0, 0, 1), n=12, sq=(1, 1), sides=5, tint=1.):
    d = nrm(d); u = nrm(np.cross((0, 1, 0) if abs(d[1]) < .9 else (0, 0, 1), d)); v = np.cross(d, u); b.tube([V(*at) + u * R * sq[0] * np.sin(a) + v * R * sq[1] * np.cos(a) for a in np.linspace(0, 2 * np.pi, n + 1)], r, bone, mat, sides, up=d, uv=(1, n / 3), tint=tint)
def hose(b, P, r, B, mat='rubber', n=22, tint=1., rib=.74, sides=7):
    """a ribbed hose. B: one bone, or as near() has it"""
    P = bend(P, n); t = P[-1] - P[0]; b.tube(P, [r * (1 if i % 2 else rib) for i in range(n)], B if isinstance(B, str) else near(P, B), mat, sides, up=(1, 0, 0) if abs(t[0]) < np.linalg.norm(t) * .7 else (0, 0, 1), uv=(2, n / 3), caps=(mat, mat), tint=tint)
def wire(b, P, r, B, mat='iron', n=9, tint=1.): hose(b, P, r, B, mat, n, tint, 1., 4)
def glass(b, at, r, bone, look=(0, 0, 1), kind='lens', ring='brass', deep=.5):
    """a window with a rim"""
    orb(b, at, r, bone, kind, look, 12, deep); hoop(b, V(*at) + nrm(look) * r * .06, r * 1.04, r * .19, bone, ring, look)
def cog(b, at, R, w, bone, d=(1, 0, 0), teeth_=9, mat='iron', spokes=4):
    at, d = V(*at), nrm(d); u = nrm(np.cross((0, 1, 0) if abs(d[1]) < .9 else (0, 0, 1), d)); v = np.cross(d, u); M = np.stack([u, v, d], 1); ry = np.degrees(np.arctan2(d[0], d[2])); hoop(b, at, R * .84, R * .15, bone, mat, d, max(10, teeth_)); ring = [(R * .30, -w / 2), (R * .30, w / 2)]
    lathe(b, at, ring, bone, mat, 7, axis=d, caps=(mat, mat))
    for i in range(teeth_): a = 2 * np.pi * i / teeth_; e = u * np.cos(a) + v * np.sin(a); b.tube([at + e * R * .86, at + e * R * 1.14], [(R * .16, w * .5), (R * .10, w * .4)], bone, mat, 4, up=d, uv=(1, .3), caps=(None, mat))
    for i in range(spokes): a = np.pi * 2 * i / spokes + .3; e = u * np.cos(a) + v * np.sin(a); rod(b, at + e * R * .25, at + e * R * .84, R * .07, bone, mat, 4, caps=False)
def tufts(b, f, n, L=6., w=4., ok=lambda p, q: True, tint=.6, down=.7, seed=1, mat='tuft'):
    """matted hair standing out of the flesh f, once that is done; tint: a number or a colour. Its last corners are the body's"""
    r = np.random.default_rng(seed); m = f.made; P = np.array(b.P[m[0]:m[1]]); B = b.B[m[0]:m[1]]; g = np.stack([f.at(P + np.eye(3)[i] * f.h) - f.at(P - np.eye(3)[i] * f.h) for i in range(3)], -1); N = g / np.maximum(np.linalg.norm(g, axis=1), 1e-9)[:, None]; k = 0
    for i in r.permutation(len(P)):
        if k >= n: break
        if not ok(P[i], N[i]): continue
        d = nrm(N[i] * .8 + V(0, -down, 0) + r.normal(0, .25, 3)); s = nrm(np.cross(d, N[i] + 1e-3)); l, ww = L * r.uniform(.6, 1.35), w * r.uniform(.6, 1.2) / 2; p = P[i] - N[i] * .5; u = r.uniform(); c = np.array(tint) * r.uniform(.7, 1.2); e = p + d * l + V(0, -l * down * .35, 0); mm = p + d * l * .5 + N[i] * l * .12
        ids = b.corners([p - s * ww, p + s * ww, mm - s * ww, mm + s * ww, e - s * ww * .6, e + s * ww * .6], B[i], c); gr = len(b.F) + 1; uu = ww / 9; b.quad((ids[0], ids[1], ids[3], ids[2]), ((u, 0), (u + uu, 0), (u + uu, .5), (u, .5)), mat, gr); b.quad((ids[2], ids[3], ids[5], ids[4]), ((u, .5), (u + uu, .5), (u + uu, 1), (u, 1)), mat, gr); k += 1
_done = Flesh.done
def _made(s, *a, **k): n = s.b.n; _done(s, *a, **k); s.made = (n, s.b.n); return s
Flesh.done = _made      # so that hair knows which corners are whose
def gums(f, c, w, h, z, n, L, bone='jaw', up_bone=None, r=.9, seed=3, grin=0., lip=GUMC, tall=1.3, gap=.05, curve=3.4, rot_=.9):
    """a mouth without lips: long bad teeth from corner to corner, standing in raw gums. c: its middle, w, h: half of how wide and high; z: how far it goes in"""
    x0, y0, z0 = c; f.ell((x0, y0, z0), (w, h, z), 1.2, cut=True); f.tint((x0, y0, z0 - z * .25), (w * 1.02, h * 1.04, z * .95), BLK, 1, .18); f.tint((x0, y0, z0), (w * 1.22, h * 1.7, z * .9), lip, .75, .5)
    for u in (1, -1):
        q = np.linspace(-1.25, 1.25, n - (u < 0)); P = [(x0 + w * 1.02 * np.sin(a), y0 + u * h * (.96 * np.cos(a) ** .5 + .1) + grin * (1 - np.cos(a)), z0 + 1.2 - curve * (1 - np.cos(a))) for a in q]; row(f, P, np.array([(-.10 * np.sin(a) * w / 6, -u, .10) for a in q]), h * tall * (1 - .18 * np.abs(q)) * f.r.uniform(.8, 1.2, len(q)), r * w / n * 1.75, up_bone if u > 0 else bone, miss=gap, rot_=rot_)
def bead(b, f, x, y, r, z=9., kind='bead', sunk=.35, lid=True, look=(0, 0, 1)):
    """a glass eye pushed in with a thumb; after the last cut"""
    f.ell((x, y, z + r * .6), (r * 1.25, r * 1.1, r * 1.4), .8, cut=True); f.tint((x, y, z), (r * 2.1, r * 2, r * 2), (.10, .05, .04), .85, .5)
    if lid: f.path([(x - r * 1.3, y + r * .5, z - .2), (x, y + r * 1.25, z + r * .5), (x + r * 1.3, y + r * .4, z - .2)], r * .34, .5)
    orb(b, f.w((x, y, z - r * sunk)), r * f.k, f.bone, kind, f.d(look))
def snap(t, K, w=0, shake=0):
    """from one pose to the next without a jolt: K [(from when, value), ...], and back to the first by the end"""
    K = [(a, np.atleast_1d(np.array(v, float))) for a, v in K]; o = K[0][1] * 1.; E = [a for a, _ in K] + [1.]
    for i in range(1, len(K)): o = o + (K[i][1] - K[i - 1][1]) * sm(E[i], E[i] + min(.20, max(E[i + 1] - E[i], .08)), t)
    if np.abs(K[-1][1] - K[0][1]).max() > 1e-6: o = o + (K[0][1] - K[-1][1]) * sm(max(.80, E[-2] + .02), 1., t)
    return tuple(o) if len(o) > 1 else float(o[0])
def within(t, a, z, e=.09): return sm(a, a + e, t) * (1 - sm(z - e, z, t))      # from a to z, coming and going gently
def jerk(t, n=6, w=.45): return t      # nothing made of clay hobbles in jolts
def two(hips=(0, 30, 0), **k): return dict(hips=hips, **k)
def lunge(t, a=-14, h=22): w, k = blow(t); return w * a + k * h
hold = lambda t, a=.05, z=.38, e=.44, f=.54: sm(a, z, t) * (1 - sm(e, f, t))
