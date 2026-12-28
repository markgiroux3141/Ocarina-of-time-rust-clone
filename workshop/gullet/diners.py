"""Who sits at the table, what sings, what crawls. Diners stand on the hall's floor, 330 under the table's top, and look to -z."""
from bearers import *
import bearers
TOP = 330.; CHAIR = 112.       # how high the little one sits
def seat(c, r, K, wd=1., belly=1., ribs=6, hands=(1, -1), at=78., out=0., TOP=TOP):
    """a torso behind the table with its hands on it"""
    c.frame(k=K); torso(c, r, ribs=ribs, wd=wd, belly=belly, skirt=False); t = TOP / K
    for s in (-1, 1): c.cone((s * 34, 126, 10), (s * 62, 118, -96), 32, 24, 14); c.cone((s * 62, 118, -96), (s * 58, 10, -92), 22, 15, 10)
    for s in hands:
        w = (s * (at + out), t + 15, -118); arm_(c, (s * 86 * wd, 330, 12), (s * (at + 58 + out), t + 34, -44), w, r); hand(c, (s * (at - 4 + out), t + 5, -140), -s, r, .12, 1., up=(0, -1, 0), fwd=(-s * .22, 0, -1), hook=0)
def apart(K, size, p, M, r, seed, lo=(-95, -150, -118), hi=(95, 105, 92), h=3.7, then=None, **kw):
    """a head that turns on its neck"""
    k = K * size; H = Clay(np.array(lo) * k + np.array(p) * K, np.array(hi) * k + np.array(p) * K, h * k, seed); H.frame(np.array(p) * K, M, k); t = head(H, r, **kw)
    if then: t = t + (then(H, r) or [])
    H.frame(); H.ell((0, 0, 0), (27 * K,) * 3, 14); return H.rough(1.1 * k, 22 * k, 9).rough(.5 * k, 8 * k, 5), t
def clay_(K, seed, x=215, top=470, z=(-260, 130)): return Clay(np.array([-x, -6, z[0]]) * K, np.array([x, top, z[1]]) * K, 5.8 * K, seed)
ZS = dict(sewn=1.7, blind=1.7, belly=1.75, split=1.7, long=1.7, bowed=1.4, eyes=1.7, child=1.15, host=2.15)
def eye_at(f, p, R, r):
    q = f.w(p); a, b = r.uniform(-.5, .5, 2); o = move(ball(R * f.k_, 'eye', 9), (0, 0, 0)); M = f.M @ rot(np.degrees(a), np.degrees(b)); return [(V @ M.T + q, N @ M.T, F, U, m, .8) for V, N, F, U, m, t in o]
def diner(kind):
    """-> body, head or None, where it turns, teeth of the body, teeth of the head"""
    K = ZS[kind]; sd = 200 + list(ZS).index(kind); r = np.random.default_rng(sd); o = []; H, at, ho = None, None, []; c = clay_(K, sd)
    if kind == 'sewn':       # it has been told not to talk with its mouth full
        def sew(f, r):
            m = []
            for s in (-1, 1): f.ell((s * 29, -40, -36), (17, 19, 19), 9); f.tint((s * 30, -42, -46), (17, 17, 20), (.70, .42, .40), .7, .6)
            for i in range(9):
                x = -30 + 7.5 * i + r.normal(0, .8); y = r.uniform(9, 13); a, b = (x + r.normal(0, 2), -37 + y, 0), (x + r.normal(0, 2), -37 - y, 0); q = [f.front((*p[:2], 0)) for p in (a, (x, -37 + y * .5, 0), (x, -37, 0), (x, -37 - y * .5, 0), b)]
                if any(p is None for p in q): continue
                d = f.M @ np.array([0, 0, -1.]) * f.k_; m += tube([p + d * u for p, u in zip(q, (-2, 1.6, 2.2, 1.6, -2))], 1.15 * f.k_, 5, 'rope', (1, 8.)); f.tint((x, -37 + y, -52), (3.4, 3.4, 14), GORE, .9, .5, below=14); f.tint((x, -37 - y, -52), (3.4, 3.4, 14), GORE, .9, .5, below=20)
            return m
        seat(c, r, K); at = np.array([0, 340, -46.]) * K; neck(c, (0, 330, 0), at / K); H, ho = apart(K, 1.0, (0, -4, -50), rot(6, 0, 5), r, sd, jaw=0., teeth=False, eyes=1.15, skew=.2, then=sew)
    if kind == 'blind':      # it needs no eyes to know
        seat(c, r, K, wd=1.05); at = np.array([0, 340, -46.]) * K; neck(c, (0, 330, 0), at / K); H, ho = apart(K, 1.06, (0, 0, -50), rot(4, 0, -9), r, sd, jaw=.45, grin=True, wide=1.36, eyes=.05, extra=1, skew=.1, lump_=False)
    if kind == 'belly':      # its own mouth wasn't enough
        seat(c, r, K, wd=1.32, belly=1.5, ribs=0, out=22); c.ell((0, 262, -10), (92, 72, 58), 24); c.ell((0, 262, -78), (64, 32, 44), 6, cut=True); c.ell((0, 262, -40), (52, 27, 44), 6, cut=True); c.tint((0, 262, -60), (67, 34, 62), BL, 1., .16); c.tint((0, 262, -72), (90, 54, 48), GUM, .85, .45); c.tint((0, 226, -76), (50, 12, 30), GORE, .85, .5, below=70); rows = {}
        for u in (1, -1):
            for a in np.linspace(-1.2, 1.2, 14): p = c.w((66 * np.sin(a), 262 + u * 33 * np.cos(a * .95), -63 + 26 * (1 - np.cos(a)))); d = norm(np.array([-np.sin(a) * .2 + r.normal(0, .08), -u, r.normal(-.08, .08)])); q = (p, d, 27 * K * r.uniform(.7, 1.25), 5.4 * K * r.uniform(.85, 1.15), a * .8); o += tooth_(*q[:4], r, q[4]); rows.setdefault(u, []).append(q)
        for q in rows.values(): gums_(c, q, r); o += gumline(q, r, False)
        o += strings(rows[1], rows[-1], r, 8, K); c.frame(k=K); at = np.array([0, 348, -30.]) * K; neck(c, (0, 334, 6), at / K, 18); H, ho = apart(K, .62, (0, 2, -34), rot(14, 0, 14), r, sd, jaw=.0, grin=True, skew=-.4, lump_=False)
    if kind == 'split':      # it opens the other way
        def opened(f, r):
            m = []; f.ell((0, 26, -34), (12, 66, 62), 7, cut=True); f.ell((0, 70, 0), (17, 40, 60), 9, cut=True); f.tint((0, 26, -30), (14.5, 70, 70), BL, 1., .16); f.tint((0, 28, -34), (27, 80, 60), GUM, .85, .45); f.tint((0, 0, -50), (22, 30, 34), GORE, .8, .5, below=60)
            for s in (-1, 1):
                R_ = []
                for y in np.linspace(-14, 84, 9):
                    p = f.front((s * 15, y, 0))
                    if p is None: continue
                    q = (p + f.M @ np.array([0, 0, 5.]) * f.k_, f.M @ norm(np.array([-s, r.normal(0, .14), -.35 + r.normal(0, .1)])), 21 * f.k_ * r.uniform(.7, 1.2), 4.6 * f.k_, np.pi / 2); m += tooth_(*q[:4], r, q[4]); R_.append(q)
                M_, k_, O_ = f.M, f.k_, f.O; gums_(f, R_, r); m += gumline(R_, r, False); f.frame(O_, M_, k_)
            return m
        seat(c, r, K, wd=.95); at = np.array([0, 340, -46.]) * K; neck(c, (0, 330, 0), at / K); H, ho = apart(K, 1.05, (0, -6, -50), rot(2), r, sd, jaw=.0, teeth=False, eyes=.9, wide=1.1, lump_=False, then=opened)
    if kind == 'long':       # it reaches for the salt
        c = clay_(K, sd, top=520, z=(-240, 130)); seat(c, r, K, wd=.9); P = [(0, 326, 0), (0, 402, 4), (0, 458, -34), (0, 474, -96), (0, 452, -146)]; c.path(P, (34, 26, 23, 21, 20), 14)
        for a, b in zip(P, P[1:]):
            a, b = np.array(a), np.array(b)
            for t_ in (.15, .5, .85): q = a + (b - a) * t_; n_ = norm(np.cross(b - a, [1., 0, 0])); c.ell(q + n_ * 19, (8, 10, 10), 6); [c.cone(q + [s * 13, 0, 0] - n_ * 13, q + (b - a) * .3 + [s * 11, 0, 0] - n_ * 14, 5, 5, 5) for s in (-1, 1)]
        at = np.array(P[-1]) * K; H, ho = apart(K, 1.0, (0, -34, -26), rot(28, 0, 10), r, sd, jaw=1.15, skew=.3, long=1.15); ho += [m for i in range(5) for x, y, z, L in [(r.uniform(-30, 30), -165 + r.uniform(-6, 6), -108 + r.uniform(-14, 14), r.uniform(20, 62))] for m in tube([(x, y, z), (x * .98, y - L * .6, z), (x * .97, y - L * .94, z), (x * .97, y - L, z)], [2.4, .8, 2.6, .6], 6, 'gum', (1, 30.), tint=.7)]
    if kind == 'bowed':      # somebody has started on this one already
        c = clay_(K, sd, x=190, top=400, z=(-230, 120)); c.frame(k=K); t = TOP / K; c.path([(0, 130, 10), (0, 200, 26), (0, 282, 4), (0, 300, -40)], (60, 62, 66, 46), 26); c.cone((-74, 296, -14), (74, 296, -14), 30, 30, 20)
        for i in range(7): c.ell((0, 170 + 22 * i, 78 - (i - 3) ** 2 * 2.2 - i * 5), (10, 10, 10), 7)
        for s in (-1, 1): arm_(c, (s * 88, 290, -20), (s * 150, t + 26, -60), (s * 112, t + 14, -140), r); hand(c, (s * 104, t + 5, -160), -s, r, .12, 1., up=(0, -1, 0), fwd=(-s * .1, 0, -1), hook=0); c.cone((s * 34, 126, 10), (s * 62, 118, -96), 32, 24, 14)
        neck(c, (0, 296, -34), (0, 276, -92), 24); c.frame(np.array([0, t + 38, -124]) * K, rot(72, 0, 8), K * .98); o += head(c, r, jaw=.3, skew=.2, lump_=False); c.ell((0, 62, 34), (31, 34, 34), 5, cut=True); c.tint((0, 62, 34), (35, 38, 38), BL, 1., .2); c.tint((0, 62, 34), (52, 54, 54), GORE, .9, .5, below=60); c.frame(k=K)
    if kind == 'eyes':       # so that nothing gets away
        def more(f, r):
            m = []
            for x, y, R in ((0, 36, 11), (-24, 40, 9), (25, 44, 10), (-9, 61, 8), (14, 66, 7.5), (-38, 14, 7), (39, 12, 7), (-28, -16, 8), (27, -18, 7), (4, 13, 7)):
                p = f.front((x, y, 0))
                if p is None: continue
                q = f.M.T @ (p - f.O) / f.k_; f.ell(q, (R * 1.18, R * 1.05, R * 1.1), 4, cut=True); f.tint(q, (R * 1.25, R * 1.15, R * 2), BL, 1., .25); f.tint(q, (R * 1.8, R * 1.7, R * 2), GORE, .7, .5, below=14); m += eye_at(f, q + [0, 0, 2.5], R * .92, r)
            return m
        seat(c, r, K); at = np.array([0, 340, -46.]) * K; neck(c, (0, 330, 0), at / K); H, ho = apart(K, 1.12, (0, -4, -52), rot(8, 0, -4), r, sd, jaw=.9, skew=-.2, lump_=False, eyes=.8, then=more)
    if kind == 'child':      # still growing
        c = clay_(K, sd, top=460); seat(c, r, K, wd=.8, at=66, TOP=TOP - CHAIR); at = np.array([0, 336, -36.]) * K; neck(c, (0, 326, 0), at / K, 15); H, ho = apart(K, 1.75, (0, 38, -50), rot(8, 0, 12), r, sd, jaw=.2, grin=True, wide=1.05, eyes=1.35, skew=.25, long=.9)
    if kind == 'host':
        c = Clay(np.array([-350, -6, -250]) * K, np.array([350, 420, 120]) * K, 5.6 * K, sd); c.frame(k=K); torso(c, r, wd=1.42, belly=1.5, ribs=4, skirt=False); c.ell((0, 190, 10), (96, 78, 64), 30); c.ell((0, 178, 0), (27, 40, 110), 8, cut=True); c.tint((0, 178, 0), (31, 45, 130), (.34, .12, .11), 1., .3); c.tint((0, 180, -50), (56, 66, 50), GUM, .85, .5); c.tint((0, 150, -56), (40, 16, 40), GORE, .9, .5, below=40)
        for s in (-1, 1): arm_(c, (s * 122, 330, 12), (s * 196, 226, -40), (s * 98, 176, -138), r, 1.15); hand(c, (s * 90, 159, -162), -s, r, .12, 1.15, up=(0, -1, 0), fwd=(-s * .2, 0, -1), hook=0)
        for s in (-1, 1): c.cone((s * 44, 116, 10), (s * 150, 96, -60), 44, 30, 16)
        at = np.array([0, 352, -40.]) * K; neck(c, (0, 338, 0), at / K, 34)
        def crown(f, r):
            m = []; f.tint((0, 82, 12), (48, 42, 58), (1.45, 1.28, .95), .95, .5, below=90)
            for i in range(9):
                a = i * 2 * np.pi / 9; x, z = 33 * np.cos(a), 12 + 38 * np.sin(a); y = 66 + 8 * np.cos(a * 2); s = r.uniform(1.5, 2.6); p = f.w((x, y, z)); m += move(candle_(s * f.k_), p); f.cone((x, y - 6, z), (x * 1.02, y + 5, z), 9, 5, 7); f.path([(x * 1.1, y, z * 1.05), (x * 1.32, y - r.uniform(16, 44), z * 1.1)], (4.5, 2.2), 4)
            return m
        H, ho = apart(K, 1.22, (0, 0, -54), rot(12), r, sd, hi=(95, 140, 92), jaw=.0, grin=False, wide=1.3, eyes=1.1, skew=.0, long=1.8, lump_=False, part='top', then=crown); c.frame(); k = K * 1.22; j = Clay(np.array([-64, -96, -100]) * k, np.array([64, 24, 30]) * k, 3.7 * k, 8); j.frame(k=k); jo = jaw_only(j, r, 1.3, 0., 1.2); j.frame(); j.rough(1.1 * k, 22 * k, 3); c.frame(k=K); c.tint((0, 30, 0), (170, 60, 130), DIRT, .7, .8); return finish(c, sd, K), H, at, o, ho, j, jo
    c.frame(k=K); c.tint((0, 30, 0), (170, 60, 130), DIRT, .7, .8); return finish(c, sd, K), H, at, o, ho
def hinge(): K = ZS['host']; return np.array([0, -12, 2 - 54.]) * K * np.array([1, 1.22, 1]) + np.array([0, 0, 0])
# ---------------------------------------------------------------- what sings: a face in the wall, its mouth open for its tongue
def singer(i):
    r = np.random.default_rng(300 + i); k = 2.55; c = Clay(np.array([-75, -128, -100]) * k, np.array([75, 104, 44]) * k, 4. * k, 300 + i); c.frame(k=k); o = head(c, r, jaw=(1.25, 1.05, 1.35, 1.1, 1.2)[i], wide=1.36, eyes=(1.1, .05, 1.2, .8, 1.3)[i], skew=(.1, -.1, .15, -.2, 0)[i], lump_=i % 2 == 0, long=.62); c.frame(k=k); c.ell((0, -4, 30), (70, 92, 34), 24); c.ell((0, -36 - 17, -10), (30, 26, 90), 4, cut=True); c.tint((0, -53, 0), (34, 30, 120), BL, 1., .2); return finish(c, 300 + i, 1.6), None, None, o, []
def tongue(L=360, w=48):
    """from its root to its tip along +x; its top at 0"""
    n, m = 26, 14; s = np.linspace(0, 1, n); x = s * L; hw = w * (.86 + .14 * np.sin(s * 5)) * np.sqrt(np.clip(1 - np.clip((s - .84) / .16, 0, 1) ** 2, .02, 1)); th = np.linspace(0, 2 * np.pi, m + 1); r = np.random.default_rng(5); jit = gaussian_filter(r.normal(0, 1, (n, m)), 1, mode=('nearest', 'wrap')) * 4; jit = np.concatenate([jit, jit[:, :1]], 1); V = np.zeros((n, m + 1, 3))
    for i in range(n): c_, q = np.cos(th), np.sin(th); z = c_ * hw[i]; top = -1 - 9 * np.exp(-(z / 7) ** 2) - 4 * (c_ ** 4) + 1.6 * np.sin(x[i] / 7); V[i, :, 0] = x[i]; V[i, :, 1] = np.where(q > 0, top, -14 + q * (24 - 8 * s[i])) + jit[i] * (q <= 0); V[i, :, 2] = z
    N = norm(np.cross(np.gradient(V, axis=1), np.gradient(V, axis=0))); cen = V.mean(1, keepdims=True); N *= np.sign(((V - cen) * N).sum(-1).mean()); F, U = [], []
    for i in range(n - 1):
        for j in range(m):
            for tr in (((i, j), (i, j + 1), (i + 1, j + 1)), ((i, j), (i + 1, j + 1), (i + 1, j))):
                q = [V[a] for a in tr]
                if np.cross(q[1] - q[0], q[2] - q[0]) @ (N[tr[0]] + N[tr[1]] + N[tr[2]]) < 0: tr = tr[::-1]
                F.append([a * (m + 1) + b for a, b in tr]); U.append([(x[a] / 90, b / m * 3) for a, b in tr])
    C = np.ones((n, m + 1, 3)) * np.array([1.25, .92, .95]); C[:, :, :] *= (.55 + .45 * np.clip(s * 3, 0, 1))[:, None, None]; C *= (1 - .55 * np.exp(-(V[..., 2] / 6) ** 2) * (N[..., 1] > 0))[..., None]; C *= np.where(N[..., 1:2] < 0, .6, 1); return [(V.reshape(-1, 3), N.reshape(-1, 3), np.array(F), np.array(U, float), 'flesh', C.reshape(-1, 3))]
# ---------------------------------------------------------------- arms on their own
def slap():
    """lies along +x from its elbow at 0, the hand flat; its underside at 0"""
    r = np.random.default_rng(41); k = 1.75; c = Clay((-150, -190, -110), (300, 90, 110), 7., 41); c.path([(-70, -170, 0), (-46, -60, 0), (0, 26, 0)], (36, 34, 27), 20); c.path([(0, 28, 0), (60, 34, 0), (120, 30, 0), (172, 22, 0)], (28, 33, 25, 20), 16); [c.path([(20, 50, z), (90, 52, z), (165, 36, z * .8)], (7, 7, 5), 7) for z in (-12, 0, 12)]; hand(c, (206, 10, 0), 1, r, .10, k, up=(0, -1, 0), fwd=(1, 0, 0), hook=0); c.tint((206, 4, 0), (90, 14, 70), GORE, .8, .5); return finish(c, 41, 1.3), None, None, [], []
def stab():
    """a fist round a fork; the fork's points at 0, the elbow far out at -x"""
    r = np.random.default_rng(42); c = Clay((-350, -350, -80), (80, 330, 80), 7., 42); y = 236; c.ell((0, y, 0), (30, 32, 30), 10)
    for i in range(4): c.path([(-22, y - 24 + 16 * i, -20), (18, y - 24 + 16 * i, -32), (34, y - 24 + 16 * i, 0), (14, y - 24 + 16 * i, 26)], (10, 10.5, 10, 8), 4)
    c.path([(-20, y + 20, 14), (4, y + 42, 20), (22, y + 38, 2)], (11, 10, 7), 6); c.path([(-26, y, 0), (-110, y + 36, 0), (-210, y + 10, 0), (-290, -100, 0), (-304, -330, 0)], (21, 29, 30, 34, 36), 18); [c.path([(-40, y + 22, z), (-120, y + 64, z), (-200, y + 40, z)], (7, 7, 6), 7) for z in (-12, 4, 14)]; return finish(c, 42, 1.3), None, None, fork_(), []
def fork_(L=330):
    o = tube([(0, 96, 0), (0, 120, 0), (0, 200, 0), (0, L - 20, 0), (0, L, 0)], np.array([[13, 6], [7, 5], [6.5, 4.5], [11, 6], [8, 5]]), 8, 'silver', (1, 170.), up=(1, 0, .01)) + tube([(-34, 84, 0), (-26, 96, 0), (0, 102, 0), (26, 96, 0), (34, 84, 0)], 7, 6, 'silver', (1, 170.))
    for x in (-34, -11.5, 11.5, 34): o += tube([(x, 92, 0), (x, 46, 3), (x, 14, 2), (x, 0, 0)], [6, 5.4, 4, .6], 6, 'silver', (1, 170.))
    return o
# ---------------------------------------------------------------- the weaver: on the ceiling at 0, hanging down
def weaver(part):
    """part 0: body and head. 1, 2: every other arm"""
    r = np.random.default_rng(50 + part)
    if part == 0:
        c = Clay((-110, -330, -150), (110, 6, 150), 5.4, 50); c.ell((0, -52, 6), (56, 34, 72), 16); c.ell((0, -46, 84), (46, 34, 50), 20); c.path([(0, -30, 120), (0, -18, 60), (0, -20, 0), (0, -34, -60)], (8, 10, 10, 9), 6)
        for i in range(6):
            for s in (-1, 1): z = -44 + 19 * i; c.path([(0, -24, z), (s * 48, -46, z - 5), (s * 40, -84, z - 8), (s * 8, -92, z - 6)], (5, 6, 6, 5), 4)
        c.path([(0, -52, -56), (0, -78, -88), (0, -128, -94), (0, -168, -84)], (24, 19, 16, 17), 12); c.frame((0, -222, -92), rot(-6, 0, 8), .98); o = head(c, r, jaw=1.3, wide=1.1, skew=.3, long=1.2, lump_=False); c.frame(); c = finish(c, 50)
        for i in range(30): a = r.uniform(-2.7, -.4) + np.pi; q = np.array([44 * np.cos(a), -196 + r.uniform(-6, 26), -74 + 44 * np.abs(np.sin(a))]); o += card(q, r.uniform(20, 34), r.uniform(70, 175), r.uniform(0, 6.3), 'hair', tint=.8)
        o += tube([(0, -20, 40), (0, 500, 40)], 3.2, 5, 'rope', (1, 40.), tint=.35); return c, None, None, o, []
    c = Clay((-280, -170, -280), (280, 8, 280), 7., 50 + part)
    for i in range(8):
        if i % 2 != part - 1: continue
        a = np.radians(24 + 45 * i + r.uniform(-6, 6)); d = np.array([np.cos(a), 0, np.sin(a)]); L = r.uniform(.9, 1.1); arm_(c, d * 40 + [0, -50, 0], d * 142 * L + [0, -126, 0], d * 214 * L + [0, -26, 0], r, .82); hand(c, d * 236 * L + [0, -7, 0], 1 if i % 4 < 2 else -1, r, .12, .95, up=(0, 1, 0), fwd=tuple(d), hook=0)
    return finish(c, 50 + part), None, None, [], []
# ---------------------------------------------------------------- what comes down the corridor: about the floor under its face
def crawler(part):
    r = np.random.default_rng(60 + part); k = 1.30
    if part == 0:
        c = Clay((-112, -14, -140), (112, 262, 230), 5.4, 60); c.frame((0, 124, 0), rot(-4, 0, 5), k); o = head(c, r, jaw=1.15, wide=1.42, eyes=1.05, skew=.15, long=1.35, extra=1); c.frame(); c.ell((0, 92, 110), (92, 84, 84), 30); c.ell((0, 88, 200), (84, 78, 80), 30)
        for i in range(6): c.ell((r.normal(0, 8), 176, 60 + 26 * i), (12, 13, 11), 8)
        return finish(c, 60, 1.2), None, None, o, []
    s = 1 if part == 1 else -1; c = Clay((-150, -24, -290), (150, 190, 140), 5.6, 60 + part); arm_(c, (s * 74, 100, 100), (s * 88, 128, -40), (s * 74, 26, -150), r, 1.12); hand(c, (s * 68, 7, -176), -s, r, .2, 1.35, up=(0, -1, 0), fwd=(-s * .12, 0, -1), hook=6); return finish(c, 60 + part, 1.1), None, None, [], []
def lid(s):
    """one of the host's hands, laid over his belly; the middle of the belly at 0"""
    r = np.random.default_rng(70 + s); c = Clay((-250, -120, -70), (250, 150, 70), 6., 70); y = 34 * s; arm_(c, (s * 190, 60, 10), (s * 142, 10 + y * .5, -8), (s * 88, y, -10), r, 1.5); hand(c, (s * 58, y, 2), -s, r, .3, 1.55, up=(0, 0, 1), fwd=(-s, -.04 * s, 0), hook=0, n=5); return finish(c, 70 + s, 1.3), None, None, [], []
def heart_():
    r = np.random.default_rng(66); c = Clay((-125, -112, -100), (130, 176, 100), 4.6, 66); c.ell((0, -14, 0), (60, 82, 56), 20); c.ell((26, 26, -8), (52, 52, 48), 18); c.ell((-34, 34, 4), (44, 42, 42), 16); c.path([(-14, 66, 0), (-6, 116, 0), (30, 142, 4), (66, 120, 8), (80, 78, 10)], (23, 22, 20, 17, 14), 12); c.path([(26, 64, 12), (36, 118, 18), (30, 172, 20)], (17, 15, 14), 10); c.path([(-46, 60, 6), (-60, 112, 10), (-52, 172, 12)], (14, 12, 12), 9)
    for i in range(18):      # the vessels that lie on it
        a, p = r.uniform(0, 6.28), r.uniform(.2, .9); P = []
        for j in range(8): d = np.array([np.cos(a) * np.cos(p), np.sin(p), np.sin(a) * np.cos(p)]); q = d * 120; t = np.linspace(1, 0, 60)[:, None]; v = c.at(q * t + [0, 0, 0]); k = np.argmax(v < 0); P.append(q * t[k] + d * 1.0); a += r.normal(0, .26); p -= r.uniform(.10, .24)
        c.path(P, np.linspace(4.6, 1.6, 8) * r.uniform(.7, 1.2), 3); [c.tint(P[j] * (1 - u) + P[j + 1] * u, (4.6, 4.6, 4.6), (.62, .40, .52), .45, .7) for j in range(7) for u in (0, .33, .67)]
    for _ in range(12): c.tint(r.normal(0, 1, 3) * [40, 26, 40] + [0, 40, 0], (r.uniform(14, 30),) * 3, (1.2, 1.25, .9), .35, .9)
    c.tint((0, -80, 0), (50, 40, 50), (.45, .30, .34), .8, .7); return c.rough(1.6, 22, 5).rough(.8, 9, 6), None, None, [], []
WHO_ = {'heart': (heart_,), **{k: (diner, k) for k in ZS}, **{f'sing{i}': (singer, i) for i in range(5)}, 'slap': (slap,), 'stab': (stab,), **{f'weave{i}': (weaver, i) for i in range(3)}, **{f'crawl{i}': (crawler, i) for i in range(3)}, 'lidl': (lid, -1), 'lidr': (lid, 1)}
def get(n):
    f, *a = WHO_[n]; os.makedirs(CACHE_, exist_ok=True); sg = hashlib.sha1(src('clay.py', 'bearers.py', 'mesh.py') + bytes(src_(f), 'utf8') + repr(a).encode()).hexdigest()[:12]; p = os.path.join(CACHE_, f's_{n}_{sg}.pkl')
    if os.path.exists(p): return pickle.load(open(p, 'rb'))
    [os.remove(os.path.join(CACHE_, x)) for x in os.listdir(CACHE_) if x.startswith(f's_{n}_')]; v = f(*a); v = v[:1] + v[1:]; pickle.dump(v, open(p, 'wb')); return v
def src_(f):
    import inspect; return inspect.getsource(f) + ''.join(inspect.getsource(g) for g in (seat, apart, clay_, eye_at, fork_)) + repr(ZS)
def show_(n):
    v = get(n); ms = v[0].mesh() + v[3]
    if v[1] is not None: ms += move(v[1].mesh() + v[4], v[2])
    if len(v) > 5: ms += move(v[5].mesh() + v[6], v[2] + hinge())
    ab = n in ('weave0', 'weave1', 'weave2'); return look(ms, None, (0, 0) if not ab else (-50, 20), (420, 500)), look(ms, None, (-10, 28) if not ab else (-10, 40), (420, 500))
if __name__ == '__main__':
    from concurrent.futures import ProcessPoolExecutor
    ns = sys.argv[2].split(',')
    with ProcessPoolExecutor(8) as ex: rs = list(ex.map(show_, ns))
    c = min(len(rs), 5); s = Image.new('RGB', (420 * c, 1000 * ((len(rs) + c - 1) // c)))
    for i, q in enumerate(rs): [s.paste(p, (420 * (i % c), 1000 * (i // c) + 500 * j)) for j, p in enumerate(q)]
    s.resize((s.width * 3 // 4, s.height * 3 // 4)).save(sys.argv[1])
