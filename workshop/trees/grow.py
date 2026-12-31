"""Trees, grown from a seed: wood that forks, and sprays of leaves or needles at its ends, each lying the way it would hang.

    t = oak(3); V, F, UV, C = t.mesh()          # with everything on it; oak(3, level=1) is the same tree with a third of it

A crown isn't a ball with leaves on it: its sprays lie over each other like shingles, their lower ends lifted off, and those that would be inside
another part of the crown are left out, so parts run into each other. A spruce has single boughs that hang to all sides at heights of their own, so
two that stand too close reach between each other. The light is in the corners' colours, and comes from where every place's sun does.
Axes are the game's; a tree stands on y = 0."""
import os, sys
import numpy as np
sys.path[:0] = [p for p in (os.path.dirname(os.path.abspath(__file__)),) if p not in sys.path]
import foliage
SUN = np.array([.45, .80, .55]); SUN = SUN / np.linalg.norm(SUN); GOLD = 2.399963; UP = np.array([0., 1, 0])
WARM, COOL = np.array([1., .97, .80]), np.array([.66, .78, .84])
def unit(a): a = np.asarray(a, float); return a / np.maximum(np.linalg.norm(a, axis=-1, keepdims=True), 1e-9)
def lit(N, k=1., least=.44):
    """the light on a corner: k is how open it lies"""
    s = np.clip((unit(N) @ SUN + .25) / 1.25, 0, 1)[..., None]; h = (.5 + .5 * unit(N)[..., 1:2]); k = np.asarray(k, float); k = k[..., None] if k.ndim else k; return np.clip((COOL * (least + .26 * h) + WARM * .86 * s) * k, 0, 1)
class Tree:
    def __init__(s, sheet, seed, level=0): s.sheet, s.seed, s.level, s.r = sheet, seed, level, np.random.default_rng(seed); s.V, s.F, s.U, s.C, s.n = [], [], [], [], 0; s.lobes = []; s.foot = 20.; s.ends = []; s.wood = []; s.trunk = None
    def add(s, V, F, U, C): s.V.append(np.asarray(V, float)); s.F.append(np.asarray(F, int) + s.n); s.U.append(np.asarray(U, float)); s.C.append(np.broadcast_to(C, (len(V), 3))); s.n += len(V); return s
    def mesh(s): return np.concatenate(s.V), np.concatenate(s.F), np.concatenate(s.U), np.concatenate(s.C)
    def rect(s, name, u, v): a, b, c, d = s.sheet.at[name]; return np.stack([a + (c - a) * np.asarray(u, float), b + (d - b) * np.asarray(v, float)], -1)
    # ---- wood
    def tube(s, P, R, sides, flare=0., k=1., long=300.):
        """wood along P, R thick at each point. flare: how far its foot reaches out into roots"""
        P, R = np.asarray(P, float), np.asarray(R, float); T = unit(np.gradient(P, axis=0)); s.trunk = (P, R) if flare else s.trunk; A = np.zeros_like(P); u = np.array([0, 0, 1.]) if abs(T[0][2]) < .9 else np.array([1., 0, 0])
        for i in range(len(P)): u = unit(u - (u @ T[i]) * T[i]); A[i] = u
        B = np.cross(T, A); a = np.linspace(0, 2 * np.pi, sides + 1); d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]); ph = s.seed * 1.7; V, N, U = [], [], []
        for i in range(len(P)):
            g = flare * np.exp(-max(P[i][1], 0) / (R[0] * .62)) if flare else 0.; r = R[i] * (1 + g * (.16 + 1.25 * np.clip(np.cos(3 * a + ph), 0, 1) ** 1.4 + .8 * np.clip(np.cos(2 * a + 1 + ph), 0, 1) ** 3)); r[-1] = r[0]; n = np.outer(np.cos(a), A[i]) + np.outer(np.sin(a), B[i]); V.append(P[i] + n * r[:, None]); N.append(n); U.append(np.stack([np.linspace(0, 1, sides + 1), np.full(sides + 1, 1 - min(d[i] / long, 1))], -1))
        w = sides + 1; F = [t for i in range(len(P) - 1) for j in range(sides) for t in ((i * w + j, i * w + j + 1, (i + 1) * w + j + 1), (i * w + j, (i + 1) * w + j + 1, (i + 1) * w + j))]; V, N, U = map(np.concatenate, (V, N, U)); return s.add(V, F, s.rect('bark', U[:, 0], U[:, 1]), lit(N, k * s.open(V), .44))
    def limb(s, p, d, L, r, n, bend=.22, lift=.10, sides=6, fork=(2, 3), least=0, end=.55, spread=(.45, .95), shrink=(.58, .80), kinks=4):
        """grows on from p: its ends are where leaves go"""
        q, b = [np.asarray(p, float)], unit(d)
        for _ in range(kinks): b = unit(b + s.r.normal(0, bend, 3) + UP * (lift + 1.1 * np.clip((95 - q[-1][1]) / 60, 0, 1) * (b[1] < .1))); q.append(q[-1] + b * L / kinks)
        q = np.array(q); R = np.linspace(r, r * (end if n else .22), len(q)); s.wood.append((q, R, sides, n))
        if not n: s.ends.append((q[-1], b, r)); return
        m = int(s.r.integers(fork[0], fork[1] + 1)); a0 = s.r.uniform(0, 6.28); x = unit(np.cross(b, [.3, 1, .2])); y = np.cross(b, x)
        for i in range(m): a = a0 + i * 6.28 / m + s.r.normal(0, .3); t = s.r.uniform(*spread); j = -1 if i < 2 else -2; s.limb(q[j], b * np.cos(t) + (x * np.cos(a) + y * np.sin(a)) * np.sin(t), L * s.r.uniform(*shrink), R[j] * s.r.uniform(.72, .92), n - 1, bend, lift, max(sides - 1, 3), fork, least, end, spread, shrink, kinks)
    def woods(s, thin=0., k=1., long=150.):
        """the wood that has grown; what's thinner than `thin` is left out"""
        for q, R, sides, n in s.wood:
            if R[0] < thin: continue
            if s.level: q, R, sides = q[[0, len(q) // 2, -1]], np.maximum(R[[0, len(q) // 2, -1]], 2.), max(sides - 2, 3)
            s.tube(q, R, sides, k=k, long=long)
    # ---- leaves
    def open(s, P):
        """how much sun gets past the parts of the crown"""
        P = np.atleast_2d(np.asarray(P, float)); o = np.ones(len(P))
        for c, R, f in s.lobes:
            q = (np.asarray(c) - P) * [1, 1 / f, 1]; D = unit(SUN * [1, 1 / f, 1]); t = q @ D; h = np.sqrt(np.maximum((q * q).sum(-1) - t * t, 0)) / R; o *= 1 - .42 * np.clip((1.02 - h) / .55, 0, 1) * np.clip((t / R + .05) / .5, 0, 1)
        return np.maximum(o, .56)
    def spray(s, top, n, down, w, h, name, fold=.16, k=1., N=None, back=.42, under=2.):
        """a card with its middle raised, hung from `top`, facing n; what's behind it is dark, and drawn as a face of its own"""
        n, down = unit(n), unit(down); x = np.cross(-down, n); V = np.array([top - x * w / 2, top + x * w / 2, top + x * w / 2 + down * h, top - x * w / 2 + down * h, top + down * h * .52 + n * w * fold]); F = np.array([[4, 1, 0], [4, 2, 1], [4, 3, 2], [4, 0, 3]])
        if np.dot(np.cross(V[1] - V[4], V[0] - V[4]), n) < 0: F = F[:, ::-1]
        M = unit((n if N is None else N) + .45 * np.array([-x + -down * .5, x - down * .5, x + down * .5, -x + down * .5, 0 * x])); U = s.rect(name, [0, 1, 1, 0, .5], [0, 0, 1, 1, .52]); a = np.array([.80, .80, 1.04, 1.04, .98]) * k * s.open(V + n * w * .1); s.add(V, F, U, lit(M, a, .54)); (n[1] < under) and s.add(V, F[:, ::-1], U, lit(-M * [1, -.2, 1], a * back + .20, .50)); return s
    def crown(s, per, size, low=-.92, core=.80, tilt=(.30, .75), names=4, bright=1.):
        """sprays all over the lobes, where they show"""
        L = s.lobes; mid = np.mean([c for c, *_ in L], 0); far = max(np.linalg.norm((np.asarray(c) - mid)) + R for c, R, _ in L); lo, hi = min(c[1] - R * f for c, R, f in L), max(c[1] + R * f for c, R, f in L)
        for i, (c, R, f) in enumerate(L):
            c = np.asarray(c, float); m = max(6, int(per * (R / np.mean([q[1] for q in L])) ** 2)); off = s.r.uniform(0, 6.28)
            for j in range(m):
                y = 1 - (1 - low) * (j + .5) / m; a = off + j * GOLD; q = np.sqrt(1 - y * y); d = np.array([q * np.sin(a), y, q * np.cos(a)]); p = c + d * R * [1, f * (1, .62)[y < 0], 1] * s.r.uniform(.82, 1.17)
                if any(o != i and np.linalg.norm((p - e[0]) * [1, 1 / e[2], 1]) < e[1] * .86 for o, e in enumerate(L)): continue
                n = unit(d * [1, 1 / f, 1]); D = -UP + n[1] * n; D = unit(D + s.r.normal(0, .25, 3)) if abs(n[1]) < .9 else unit(np.cross(n, s.r.normal(0, 1, 3))); D = unit(D - (D @ n) * n); t = s.r.uniform(*tilt); D, g = D * np.cos(t) + n * np.sin(t), n * np.cos(t) - D * np.sin(t); w = size * s.r.uniform(.82, 1.2); e = np.clip((p[1] - lo) / (hi - lo), 0, 1); S = unit(.62 * n + .55 * unit(p - mid)); s.spray(p - D * w * .48 - n * R * .12, g, D, w, w * s.r.uniform(.92, 1.1), f'spray{s.r.integers(names)}', k=bright * (.74 + .30 * e) * s.r.uniform(.88, 1.10), N=S, under=(.35, -2)[bool(s.level)])
            for j in range((4, 2)[bool(s.level)]): a = off + j * 6.28 / (6, 4)[bool(s.level)] * 1.02; n = unit([np.sin(a), s.r.normal(0, .35), np.cos(a)]); w = 2 * R * core; s.spray(c + UP * R * f * core, n, -UP + n * n[1], w, w * f, f'spray{s.r.integers(names)}', fold=.05, k=.60 * bright, N=unit(n + UP), back=1.)          # what's seen between them: more leaves, in the dark
SHEETS = {}
def sheet(k, f):
    if k not in SHEETS: SHEETS[k] = f()
    return SHEETS[k]
def leafy(seed, level, look, H, lean, first, arms, reach, rise, R, flat, per, size, thick, top=1., forks=1, low=-.92):
    """a tree with a crown. H: where its trunk ends; first: how far up that the lowest arm leaves it; arms: how many; reach, rise: out and up; R: how large a part of the crown is"""
    t = Tree(sheet(look, LOOKS[look]), seed, level); r = t.r; u = r.uniform; l = r.normal(0, lean, 2); at = lambda v: np.array([l[0] * v ** 1.6 + 5 * np.sin(4 * v + seed), H * v, l[1] * v ** 1.6 + 5 * np.sin(3 * v + 2 * seed)]) - np.array([5 * np.sin(seed), 0, 5 * np.sin(2 * seed)]); t.wood = []; a0 = u(0, 6.28); t.foot = thick
    for i in range(arms):
        v = first + (1 - first) * i / max(arms - 1, 1) * .96; a = a0 + i * GOLD; e = 1 - .45 * (i / arms); d = np.array([np.sin(a) * reach, rise * u(.7, 1.3) + .3 * i / arms, np.cos(a) * reach]); t.limb(at(v), d, np.linalg.norm(d) * H * e * u(.85, 1.15), thick * .52 * (1 - .45 * i / arms), forks, .16, .16, 6, (2, 2), shrink=(.42, .60), spread=(.45, .8), kinks=3)
    E = [(p + unit(b) * R * .15, R * u(.80, 1.12) * (1 - .10 * (p[1] / H > 1.3)), flat * u(.92, 1.1)) for p, b, _ in t.ends] + [(at(1.) + [0, R * .75 * top, 0], R * 1.12, flat)]; keep = []
    for e in sorted(E, key=lambda e: -e[1]):          # ends that lie in one another are one part of the crown
        if all(np.linalg.norm(e[0] - k[0]) > .62 * k[1] for k in keep): keep.append(e)
    t.lobes = keep; v = np.array(([0, .05, .13, .28, .5, .75, 1], [0, .12, .5, 1])[bool(level)]); P = np.array([at(x) for x in v]) - [[0, 14 * (x == 0), 0] for x in v]; t.tube(P, thick * (1 - .62 * v), (10, 6)[bool(level)], flare=.75, long=H * 1.05); t.woods((0, 5.)[bool(level)]); t.crown(per * (1, .42)[bool(level)], size * (1, 1.5)[bool(level)], low); return t
LOOKS = dict(oak=lambda: foliage.broad(), ash=lambda: foliage.broad(foliage.ASH, 'pale', 2, 13.), deep=lambda: foliage.broad(foliage.DARK, 'oak', 5), rust=lambda: foliage.broad(foliage.RUST, seed=3), fir=lambda: foliage.fir(), snowfir=lambda: foliage.fir(snow=.62, seed=4), bare=lambda: foliage.leafless(), barepale=lambda: foliage.leafless('oak', 6))
def oak(seed=1, level=0, look='oak'): return leafy(seed, level, look, 175., 14, .50, 6, .78, .52, 78., .78, 25, 90., 25.)
def ash(seed=1, level=0, look='ash'): return leafy(seed, level, look, 235., 12, .42, 7, .32, .42, 52., 1.02, 23, 62., 14., forks=0)
def field(seed=1, level=0, look='oak'):
    """a small one, for hedges and fields"""
    return leafy(seed, level, look, 112., 12, .55, 4, .52, .5, 48., .84, 24, 58., 11., forks=0)
def spruce(seed=1, level=0, look='fir', H=440., R=112., first=.25, boughs=72, thick=17.):
    """first: where its lowest boughs are; one that has grown among others is bare below"""
    t = Tree(sheet(look, LOOKS[look]), seed, level); r = t.r; u = r.uniform; l = r.normal(0, 9, 2); far = bool(level); at = lambda y: np.array([l[0] * (y / H) ** 2, y, l[1] * (y / H) ** 2]); n = int(boughs * (1, .5)[far]); t.foot = thick; white = look.startswith('snow'); side = (-1, 0, 1); G = r.normal(0, 1, 4)
    v = np.array(([0, .02, .06, .16, .55, 1], [0, .08, 1])[far]); t.tube([at(H * .96 * x) - [0, 12 * (x == 0), 0] for x in v], thick * (1 - .93 * v), (9, 5)[far], flare=.6, k=.95, long=H * .8)
    def bough(y, a, L, W, droop, rise, hang, k, rows, name):
        """a roof over its own stem: its two sides hang down from it, and its tip turns up again"""
        q, c = np.array([np.sin(a), 0, np.cos(a)]), np.array([np.cos(a), 0, -np.sin(a)]); o = at(y); w = {0: .35, .45: 1., 1: .62} if len(rows) == 3 else {0: .75, 1: .9}
        V = np.array([o + q * L * z + UP * L * (rise * z - droop * z + .38 * droop * z * z) + (c * e * W / 2 * np.cos(hang) - UP * abs(e) * W / 2 * np.sin(hang)) * w[z] for z in rows for e in side]); m = len(rows) - 1; F = np.array([k_ for i in range(m) for j in (0, 1) for k_ in ((i * 3 + j, i * 3 + j + 3, i * 3 + j + 4), (i * 3 + j, i * 3 + j + 4, i * 3 + j + 1))]); W_ = lambda z: .5 * w[z]; U = lambda nm: t.rect(nm, [.5 + e * W_(z) for z in rows for e in side], [z for z in rows for _ in side])
        if np.cross(V[F[0][1]] - V[F[0][0]], V[F[0][2]] - V[F[0][0]])[1] < 0: F = F[:, ::-1]
        N = np.array([unit(q * .8 + UP * .5 + c * e * .7) for _ in rows for e in side]); K = np.array([(.42 + .74 * z) * (1.05 if e == 0 else .88) for z in rows for e in side]) * k; t.add(V, F, U(name), lit(N, K, .38)); t.add(V, F[:, ::-1], U('full'), lit(-N * [1, .1, 1], K * .60, .42))
    for i in range(n):
        x = 1 - (1 - (i + .5) / n) ** .74; y = H * (first + (.965 - first) * x) + r.normal(0, H * .010); a = i * GOLD + r.normal(0, .25); L = (R * (1 - x) ** .86 * (1 + .10 * np.sin(2 * a + G[0]) + .05 * G[1] * np.sin(9 * x + G[2])) * u(.80, 1.15) + 17) * (1, 1.04)[far]
        bough(y, a, L, (L * 1.02 + 16) * (1, 1.5)[far], (.95 - .55 * x) * u(.8, 1.2), .10 + .42 * x, u(.62, .92), u(.86, 1.12) * (.86 + .26 * x) * (1.0 if white else 1.22), (0, .45, 1) if not level else (0, 1), f'spray{r.integers(3)}')
    for a in (0, 1.57) if not level else (0.4,):         # its very top
        c = np.array([np.cos(a), 0, np.sin(a)]); o = at(H * 1.01); w, h = R * .15, H * .12; V = np.array([o - c * w * .2, o + c * w * .2, o + c * w - UP * h, o - c * w - UP * h]); U = t.rect('spray0', [.4, .6, 1, 0], [1, 1, .1, .1]); [t.add(V, F, U, lit(np.tile(unit(SUN + UP), (4, 1)), 1.)) for F in ([[0, 2, 1], [0, 3, 2]], [[0, 1, 2], [0, 2, 3]])]
    return t
def tall(seed=1, level=0, look='fir'): return spruce(seed, level, look, 660., 134., .44, 76, 24.)
def twigs(t, size, k=1.05, many=2):
    for p, b, r_ in t.ends:
        for j in range(1 if t.level else many): a = t.r.uniform(0, 3.14); x = unit(np.cross(b, [.2, 1, .3])); y = np.cross(b, x); a += j * 1.57; n = x * np.cos(a) + y * np.sin(a); w = size * t.r.uniform(.8, 1.2); t.spray(p - unit(b) * w * .12, n, b, w * .85, w, f"{('spray', 'thick')[bool(t.level)]}{t.r.integers(3)}", fold=.06, k=k, back=.9)
def dead(seed=1, level=0, look='bare', H=235., size=74.):
    """its limbs go out before they go up, and fork to the last twig"""
    t = Tree(sheet(look, LOOKS[look]), seed, level); r = t.r; t.wood = []; t.foot = 24.; l = r.normal(0, 26, 2); k = r.normal(0, 9, (6, 2)); v = np.array([0, .08, .22, .45, .72, 1]); P = np.array([[l[0] * x ** 1.4 + k[i][0] * (0 < i), H * .72 * x - 14 * (i == 0), l[1] * x ** 1.4 + k[i][1] * (0 < i)] for i, x in enumerate(v)]); th = 25.; R = th * (1 - .50 * v); a0 = r.uniform(0, 6.28); n = 5
    t.limb(P[-1], [*r.normal(0, .5, 1), 1., *r.normal(0, .5, 1)], H * .34, th * .48, 2, .26, .06, 6, (2, 2), shrink=(.60, .82))
    for i in range(n): x = .46 + .50 * i / (n - 1); a = a0 + i * GOLD; t.limb([np.interp(x, v, P[:, j]) for j in range(3)], [np.sin(a), r.uniform(.05, .55), np.cos(a)], H * r.uniform(.30, .44) * (1.12 - .4 * x), th * (.50 - .20 * x), 2, .30, .10, 6, (2, 2), shrink=(.58, .82))
    t.tube(P if not level else P[[0, 2, 5]], R if not level else R[[0, 2, 5]], (10, 6)[bool(level)], flare=.95, long=H * .9); t.woods(); twigs(t, size); return t
def pollard(seed=1, level=0, look='bare'):
    """a willow that was cut back year after year and then forgotten: a thick head, and crooked limbs that have grown out of it to all sides"""
    t = Tree(sheet(look, LOOKS[look]), seed, level); r = t.r; t.wood = []; t.foot = 30.; H = 92 + r.uniform(-10, 16); l = r.normal(0, 8, 2); P = np.array([[0, -14, 0], [0, 5, 0], [l[0] * .2, H * .2, l[1] * .2], [l[0] * .6, H * .55, l[1] * .6], [l[0], H * .80, l[1]], [l[0], H * .97, l[1]], [l[0], H * 1.14, l[1]]]); R = np.array([25, 24, 21, 18, 23, 24, 7.]); a0 = r.uniform(0, 6.28); n = 8
    for i in range(n): a = a0 + i * 6.28 / n + r.normal(0, .22); out = (1.1, .7)[i % 2] * r.uniform(.85, 1.15); d = np.array([np.sin(a) * out, r.uniform(.25, .55) + .6 * (i % 2), np.cos(a) * out]); t.limb(P[5] + d * [13, 2, 13], d, r.uniform(48, 66), r.uniform(6.5, 9.), 2, .30, .10, 6, (2, 2), shrink=(.62, .88), spread=(.35, .8))
    t.tube(P if not level else P[[0, 2, 4, 6]], R if not level else R[[0, 2, 4, 6]], (11, 7)[bool(level)], flare=.7, long=H * 1.2); t.woods(); twigs(t, 62.); return t
KINDS = dict(oak=oak, deep=lambda s=1, level=0: oak(s, level, 'deep'), ash=ash, field=field, spruce=spruce, tall=tall, snowy=lambda s=1, level=0: spruce(s, level, 'snowfir', 400., 108., .23), autumn=lambda s=1, level=0: oak(s, level, 'rust'), dead=dead, pollard=pollard)
