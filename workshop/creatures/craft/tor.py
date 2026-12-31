"""A Tor: the body they all have, and how it moves. tor() makes the living stone; each design in tors.py puts on the rest."""
from crag import *
from scipy.optimize import least_squares
EMBER = (1., .45, .12)
class Tor:
    """what a design needs to know of its body: b, J (joints), face (the head's frame), grip(q) (where the hand closes, and along what)"""
    pass
def visage(b, T, at, turn=(6, 0, 0), k=1., stone=GRANITE, mat='crag', seed=1, brow=1., jaw=1., tusks=((5.0, 7.5, 1.7),), teeth=6, eyes='ember', er=1.5, nose=1., wide=1., crown=1., ember=None, more=None, open_=0., cell=4.6, scar=False, dark=.62, seam='magma'):
    """a head like something that fell off a cliff: brow over everything, eyes far back, all jaw"""
    b.bone('head', 'neck', V(*at) + V(0, -5 * k, -8 * k)); b.bone('jaw', 'head', V(*at) + V(0, -1 * k, -2 * k)); f = Crag(b, 1.12 * k, seed, 'head', cell * k, .75, .75 * k, .35 * k, .9, ember, .30); f.seam = seam; f.frame(at, turn, k); w = wide
    f.ell((0, 3.4, -2.5), (9.4 * w, 8.4 * crown, 9.6), 2.5); f.ell((0, -3.6, 5.2), (6.6 * w, 4.8, 5.6), 2.2)
    for s in (-1, 1): f.ell((s * 7.6 * w, -2.4, 3.6), (3.6, 4.0, 4.6), 2); f.ell((s * 8.8 * w, 3, 1.5), (2.2, 3.6, 3.6), 1.5, cut=True)
    f.path([(-9.4 * w, 3.6, 4.0), (-5 * w, 5.0, 8.6), (0, 3.4, 10.2), (5 * w, 5.0, 8.6), (9.4 * w, 3.6, 4.0)], np.array([2.4, 3.2, 2.9, 3.2, 2.4]) * brow, 1.2)
    f.path([(0, 2, 10), (0, -2.0, 11.4)], (1.8 * nose, 2.5 * nose), 1.2); f.ell((0, -2.6, 11.4), (3.3 * nose, 1.7 * nose, 2.0), 1); d = 1 + .1 * jaw
    J = dict(bone='jaw'); [f.path([(s * 8.6 * w, -3, -.5), (s * 9.0 * w, -10 * d, 3.4), (s * 5.4 * w, -13.4 * d, 10.5)], np.array([2.9, 3.8, 3.4]) * jaw, 2, **J) for s in (-1, 1)]; f.ell((0, -13 * d, 8.6), (7.4 * w * jaw, 4.0 * jaw, 6 * jaw), 2.4, **J); f.ell((0, -14.4 * d, 13.2), (4.2 * jaw, 3.2 * jaw, 2.6 * jaw), 1.4, **J)
    f.ell((0, -8.2 - open_, 12.4), (7.0 * w, 1.25 + open_, 7.4), .7, cut=True); f.tint((0, -8.2 - open_, 8), (7.4 * w, 1.6 + open_, 8), BLK, 1, .25); [f.path([(-7 * w, -6.2, 7.4), (0, -6.0, 11.4), (7 * w, -6.2, 7.4)], 1.0, .7)]
    for s in (-1, 1): e = (s * 4.3 * w, .7, 8.6); f.ell(e, (2.5, 1.9, 4.4), .7, cut=True); f.tint((s * 4.3 * w, .6, 6.8), (2.9, 2.3, 4.0), BLK, 1, .3); f.ell((s * 1.6 * nose, -3.6, 13.0), (.8 * nose, .75 * nose, 1.4), .4, cut=True); f.tint((s * 1.6 * nose, -3.6, 12.6), (1.0, .9, 1.6), BLK, .9, .3)
    if scar: f.path([(scar * 1.8, 10, 7), (scar * 4.4, 3, 12), (scar * 7.4, -5, 10)], .9, .5, cut=True)
    if more: more(f)
    for i in range(teeth): u = (i - (teeth - 1) / 2) / max(teeth - 1, 1) * 2; x = u * 4.6 * w; prism(b, f.w((x, -10.6 - open_, 12.6 - 3.0 * u * u)), f.d((u * .1, 1, .12)), .95 * k, 3.4 * k * (1 + .25 * np.cos(i * 5)), 'jaw', 'crag', (.86, .80, .64), 5, per=6); prism(b, f.w((x * .95 + .5, -6.0, 11.8 - 3.0 * u * u)), f.d((0, -1, .1)), .8 * k, 2.6 * k, 'head', 'crag', (.80, .74, .58), 5, per=6)
    for x, L, r in tusks:
        for s in (-1, 1): b.tube([f.w(p) for p in ((s * x, -11.6, 11.4), (s * (x + 1.4), -8.2, 13.4), (s * (x + 2.2), -11.6 + L * .75, 13.8), (s * (x + 1.6), -11.6 + L, 13.0))], [r * k, r * k * .9, r * k * .6, .08], 'jaw', 'fang', 6, up=(0, 0, 1), uv=(1, 1), tint=[(.45, .36, .28), (.85, .78, .62), (1, .95, .82), (1, 1, .92)])
    f.done(mat, stone, per=20 * k, vary=.07, edge=.12, dark=dark); T.face = f; T.hk = k
    if eyes: [orb(b, f.w((s * 4.3 * w, .55, 7.5)), er * k, 'head', eyes, f.d((s * .12, -.05, 1))) for s in (-1, 1)]
    return f
def fist(f, wr, fwd, palm, s, k, curl, bone):
    """three thick fingers and a thumb, squared off. Gives back where the middle of what it holds is, and the line that lies along"""
    F, P = nrm(fwd), nrm(palm); P = nrm(P - F * (P @ F)); S = np.cross(F, P); g = lambda a, b_, h: V(*wr) + (S * a + F * b_ + P * h) * k; f.ell(g(0, 2.6, .2), np.array([3.0] * 3) * k, 1.6 * k, bone=bone)
    for i in range(3): a = (i - 1) * 2.05; L = (1.0, 1.08, .94)[i]; q = [g(a * .9, 3.4, 0), g(a * 1.04, 3.4 + 3.0 * L, .5 * curl), g(a * 1.04, 3.4 + (4.4 - .9 * curl) * L, 3.0 * curl * L), g(a, 3.4 + (5.6 - 3.0 * curl) * L, (4.4 * curl) * L)]; f.path(q, np.array([1.25, 1.22, 1.12, .92]) * k, .35 * k, bone=bone); f.ell(q[1], 1.45 * k, .4 * k, bone=bone)
    q = [g(s * 2.4, 1.6, .6), g(s * 3.6, 3.2, 2.0), g(s * 2.6, 4.6, 3.4 + .8 * curl)]; f.path(q, np.array([1.4, 1.3, 1.0]) * k, .5 * k, bone=bone); return g(0, 4.2, 2.5), S
def tor(name, stone=GRANITE, mat='crag', seed=1, wide=1., belly=1., arm=1., leg=1., head=1.0, hump=1., ember=None, neck=1., face={}, J=(), curl=(1.2, 1.2), palm=None, cell=1., pose_head=None, fists=1., feet=True, extra=None, crease=38, dark=.62, skip=(), boulders=True, seam='magma'):
    """J: joints that aren't where they usually are"""
    b = stony(name, crease); T = Tor(); T.b = b; w = wide; J = T.J = joints(b, **{**dict(hips=(0, 44, -4), chest=(0, 58, -5), neck=(0, 88, 6), shL=(27 * w, 87, -3), elL=(39 * w, 62, -7), wrL=(37 * w, 37, 7), hipL=(11.5 * w, 42, -3), knL=(16 * w, 24, 6), anL=(15 * w, 9, -3)), **dict(J)}); E = ember
    f = T.body = Crag(b, 2.5, seed, 'chest', 17 * cell, .9, 3.2, 1.5, .8, E); f.path([(0, 47, -4), (0, 60, -5), (0, 77, -6)], (14 * w, 17 * w, 18 * w), 5, bone=['hips', 'chest']); f.ell((0, 84, -6), (27 * w, 12.5, 15.5), 6); f.ell((0, 57, 3), (15.5 * w, 14, 12.5 * belly), 5); [f.ell((s * 11.5 * w, 80, 8), (12 * w, 8.5, 7.4), 2.4) for s in (-1, 1)]; f.ell((0, 95, -12), (19 * w * hump, 10.5 * hump, 13 * hump), 5); f.path([(0, 88, 0), (0, 95, 11)], (12.5 * neck, 9.5 * neck), 4, bone='neck')
    if extra: extra(f)
    f.seam = seam; f.done(mat, stone, per=30, dark=dark); G = [Crag(b, 2.1, seed + i, 'chest', 13 * cell, .9, 2.4, 1.3, .8, E) for i in (1, 2, 3)]; a_, l_ = arm, leg
    for q, s in (('L', 1), ('R', -1)):
        g = G[s > 0]
        if 'arm' + q not in skip:
            S, e, r = J['sh' + q], J['el' + q], J['wr' + q]; g.ell(S, np.array([12.5, 12, 12]) * a_, 3, bone='arm' + q); g.path([S, S * .45 + e * .55, e], np.array([9.4, 9.2, 7.2]) * a_, 3, bone='arm' + q); d = nrm(r - e); m = e + (r - e) * .55; g.path([e - d * 1.5, m, r - d], np.array([7.8, 11.6, 10.0]) * a_, 3, bone='fore' + q); g.ell(e + V(s * 1, 0, -3), 6.4 * a_, 1.4, bone='fore' + q)
        g = G[2]
        if 'leg' + q not in skip:
            h, k, n = J['hip' + q], J['kn' + q], J['an' + q]; g.path([h, k], np.array([12.4, 9]) * l_, 4, bone='leg' + q); g.path([k, n], np.array([8.6, 8.8]) * l_, 2.4, bone='shin' + q); g.ell(k + V(0, 1, 3), np.array([7, 7.4, 6]) * l_, 1.2, bone='shin' + q)
            if feet: g.ell(n + V(s * 1, -3.4, 3), np.array([9.6, 5.6, 11.5]) * l_, 2, bone='shin' + q)
    for g in G:
        g.seam = seam
        if g.ops: g.done(mat, stone, per=26, dark=dark)
    for q, s in (('L', 1), ('R', -1)):
        n = J['an' + q]
        if feet and 'leg' + q not in skip: [rock(b, n + V(s * 1.2 + (i - 1) * 6.0 * l_, -5.6, 13.5 - 1.2 * abs(i - 1)), (3.3 * l_, 3.3, 4.8), 'shin' + q, mat, np.array(stone) * .92, seed * 9 + i, (0, (i - 1) * 12 + 6 * s, 0), 10, per=20) for i in range(3)]
    r = np.random.default_rng(seed + 40)
    for q, s in (('L', 1), ('R', -1)):
        if not boulders or 'arm' + q in skip: continue
        S, e, w_ = J['sh' + q], J['el' + q], J['wr' + q]; o = np.array(stone) * 1.05
        if boulders != 'low': rock(b, S + V(s * 5, 6, -2) * a_, np.array([11.5, 9, 12.5]) * a_, 'arm' + q, mat, o, seed * 7 + s, (0, 12 * s, -24 * s), 12, per=26); rock(b, e + V(s * 4.5, -3, -5) * a_, np.array([5.5, 7.5, 6.5]) * a_, 'fore' + q, mat, o, seed * 7 + 3 + s, (18, 0, 10 * s), 10, per=26)
        rock(b, e * .42 + w_ * .58 + V(s * 6.5, 0, 2) * a_, np.array([6, 10.5, 8]) * a_, 'fore' + q, mat, o * .95, seed * 7 + 6 + s, (-22, 10 * s, 6 * s), 11, per=26)
        if 'leg' + q not in skip: rock(b, J['kn' + q] + V(s * 1, 1, 5) * l_, np.array([6.4, 6.6, 4.6]) * l_, 'shin' + q, mat, o, seed * 7 + 9 + s, (-10, 14 * s, 0), 10, per=26)
    if boulders is True: [rock(b, p, z_, 'chest', mat, np.array(stone) * c_, seed * 7 + 20 + i, t_, 13, per=30) for i, (p, z_, t_, c_) in enumerate((((-9 * w, 101, -15), (13, 10, 13), (-14, 20, 12), 1.), ((11 * w, 99, -16), (12, 11, 12), (-18, -25, -10), .92), ((0, 88, -23), (16, 13, 9), (10, 5, 4), .86), ((4, 68, -21), (13, 11, 7), (14, -8, 3), .8)))]
    T.grips = {}
    for i, (q, s) in enumerate((('L', 1), ('R', -1))):
        if 'arm' + q in skip or 'hand' + q in skip: continue
        h = Crag(b, 1.45, seed + 4 + i, 'hand' + q, 6.4, .8, 1.0, .5, .8, E); h.seam = seam; d = J['wr' + q] - J['el' + q]; T.grips[q] = fist(h, J['wr' + q], d, (palm or {}).get(q, (-s * .9, 0, -.35)), s, 2.75 * a_ * fists, curl[i], 'hand' + q); h.done(mat, np.array(stone) * .97, per=22, vary=.07, dark=dark)
    at, turn = pose_head or ((0, 99, 19), (6, 0, 0)); visage(b, T, at, turn, head, **{**dict(stone=np.array(stone) * 1.06, mat=mat, seed=seed + 3, ember=E, dark=dark, seam=seam), **face}); return T
# ---------------------------------------------------------------- what's worn
def belt(T, y=49, R=(18.5, 17.5), w=6.5, z=-1.5, mat='hide_', buckle='brass', sag=1.5, bone='hips', big=6.):
    b = T.b; a = np.linspace(0, 2 * np.pi, 19); strap(b, [(R[0] * np.sin(q), y - sag * np.cos(q), R[1] * np.cos(q) + z) for q in a], w, bone, mat, 1.4, 30)
    if buckle: lathe(b, (0, y - sag, R[1] + z + .8), [(big, 0), (big, 1.2), (big * .72, 2.2), (big * .6, 1.4), (big * .3, 2.8), (.02, 3.2)], bone, buckle, 10, axis=(0, 0, 1), uv=(3, 1))
def spin(b, at, d, r0, r1, w, bone, mat): lathe(b, at, [(r0, -w), (r1, -w), (r1, w), (r0, w)], bone, mat, 8, axis=d)
def haft(b, p, q, r, bone, mat='haft', wraps=0, at=.0): 
    rod(b, p, q, r, bone, mat, 8, (1, 4)); p, q = V(*p), V(*q); L = np.linalg.norm(q - p)
    for i in range(wraps): t = at + (i - wraps / 2) * 2.0 / L; hoop(b, p + (q - p) * t, r * 1.08, r * .26, bone, 'hide_', q - p, 8, sides=4)
def maul(b, p, q, bone, size=(9, 9, 15), r=1.9, face_='black', rock_=None, wraps=6, seed=3, spin_=None, cap=True):
    """a hammer: from the end of its handle to the middle of its head. size: half its head's height, depth, and length across"""
    p, q = V(*p), V(*q); d = nrm(q - p); x = nrm(np.cross(d, spin_ if spin_ is not None else ((0, 0, 1) if abs(d[2]) < .8 else (0, 1, 0)))); y = np.cross(d, x); h, dp, L = size; haft(b, p, q + d * h * 1.25, r, bone, wraps=wraps, at=.35)
    if rock_ is not None: rock(b, q, (L, h, dp), bone, 'crag', rock_, seed, np.stack([x, d, y], 1), 16); [bar(b, q + x * s * L * .42 - x * 1.6, q + x * s * L * .42 + x * 1.6, h * 2.12, dp * 2.12, bone, 'sheet', d) for s in (-1, 1)]
    else:
        bar(b, q - x * L * .62, q + x * L * .62, h * 1.7, dp * 1.7, bone, face_, d, (4, 1))
        for s in (-1, 1): bar(b, q + x * s * L * .60, q + x * s * L, h * 1.8, dp * 1.8, bone, face_, d, (4, 1), end=1.16); 
        if cap: bar(b, q + d * h * .7, q + d * h * 1.05, dp * 1.2, dp * 1.2, bone, 'sheet', x)
# ---------------------------------------------------------------- how they move: slowly, and then not
def moves(T, last='smash', weight=1., talk=False, idle=None, walk=None, frames=(120, 44, 48), hand=(0, 0, 0), still='', over=None, stance=None, size=1., drop=0., go=True, tilt=True, say=1., hold_=None, alone=False):
    """idle: what's added to standing there, or instead of it if alone, and then it can shift the whole body as well"""
    b = T.b; lighten(b); b.P = [p * size for p in b.P]; b.at = {k: v * size for k, v in b.at.items()}; base = add(dict(handR=(6, 0, 24), armR=(0, 0, -5)) if 'R' in still and tilt else {}, stance or {}); L = lunge; st = over or {}
    def f_idle(t):
        if alone: return idle(t)
        q = {'chest': (2 + 1.8 * W(t, 2), 0, .8 * W(t)), 'neck': (1 - 1.2 * W(t, 2, .08), 0, 0), 'head': snap(t, [(0, (0, 0, 0)), (.20, (3, 20, 3)), (.46, (4, -18, -3)), (.74, (0, 0, 0))]), 'jaw': (1.5 + 1.5 * W(t, 2, .2), 0, 0), 'armL': (1.5 * W(t, 2, .1), 0, 1.6 + 1.6 * W(t, 2)), 'armR': (1.5 * W(t, 2, .1), 0, -1.6 - 1.6 * W(t, 2)), 'foreL': (-1.5 * W(t, 2, .05), 0, 0), 'foreR': (-1.5 * W(t, 2, .05), 0, 0)}; return add(q, idle(t)) if idle else q
    def f_walk(t):
        l, a = .12 if 'L' in still else 1, .12 if 'R' in still else 1; q = add(step(t, 21, knee=1.25), {'hips': (0, 7 * W(t), 4.5 * W(t)), 'chest': (7 + 2 * W(t, 2, .1), -11 * W(t), -6.5 * W(t)), 'neck': (-2, 0, 0), 'head': (-3 + 2 * W(t, 2, .15), 5 * W(t), 2.5 * W(t)), 'armL': (-4 + 20 * W(t) * l, 0, 5), 'armR': (-4 - 20 * W(t) * a, 0, -5), 'foreL': (-12 * (l == 1) + 6 * W(t, 1, -.1) * l, 0, 0), 'foreR': (-12 * (a == 1) - 6 * W(t, 1, -.1) * a, 0, 0)}); return add(q, walk(t)) if walk else q, (0, 2.4 * abs(W(t)) - 1.2, 0)
    def f_smash(t): w, k = blow(t); q = {'hips': (L(t, -4, 12), 0, 0), 'chest': (L(t, -14, 26), L(t, -16, 12), 0), 'neck': (L(t, 6, -10), 0, 0), 'head': (L(t, 6, -14), L(t, 12, -8), 0), 'jaw': (22 * hold(t, .1, .3, .6, .85), 0, 0), 'armR': (L(t, -158, -62), L(t, 0, 10), L(t, -14, 10)), 'foreR': (L(t, -46, -8), 0, 0), 'handR': (L(t, *([hand[0]] * 2)), 0, 0), 'armL': (L(t, 20, 26), 0, L(t, 20, 26)), 'foreL': (L(t, -30, -24), 0, 0), 'legL': (L(t, -10, -28), 0, 0), 'shinL': (L(t, 14, 22), 0, 0), 'legR': (L(t, 8, 14), 0, 0), 'shinR': (L(t, 6, 14), 0, 0)}; return {**q, **{n: (L(t, *v[0]), L(t, *v[1]), L(t, *v[2])) for n, v in st.items()}}, (0, -3.4 * k, 9 * k)
    def f_double(t): w, k = blow(t); q = {'hips': (L(t, -6, 14), 0, 0), 'chest': (L(t, -16, 34), 0, 0), 'neck': (L(t, 8, -14), 0, 0), 'head': (L(t, 4, -18), 0, 0), 'jaw': (26 * hold(t, .1, .3, .6, .85), 0, 0), **{'arm' + s: (L(t, -160, -66), 0, L(t, -12 * m, -10 * m)) for s, m in (('L', 1), ('R', -1))}, **{'fore' + s: (L(t, -34, -4), 0, 0) for s in 'LR'}, 'legL': (L(t, 4, -22), 0, 0), 'legR': (L(t, 4, -22), 0, 0), 'shinL': (L(t, 4, 30), 0, 0), 'shinR': (L(t, 4, 30), 0, 0)}; return {**q, **{n: (L(t, *v[0]), L(t, *v[1]), L(t, *v[2])) for n, v in st.items()}}, (0, -6 * k, 9 * k)
    def f_talk(t): e = within(t, .08, .46, .12); g = within(t, .52, .94, .12); return add({'chest': (3 + 1.5 * W(t, 2), 5 * e - 5 * g, 0), 'head': (5 * W(t, 3) * .5, 8 * e - 10 * g, 5 * g), 'jaw': (5 + 6 * abs(W(t, 4)) * (.4 + .6 * abs(W(t, 1.5))), 0, 0), 'armL': (-40 * e * say, 0, 12 * e), 'foreL': ((-46 * e + 8 * W(t, 3) * e) * say, 0, 0)}, st(t) if callable(st) else {})
    f = last if callable(last) else dict(smash=f_smash, double=f_double, talk=f_talk)[last]; 
    def on(g):
        def h(t): q = g(t); q, sh = q if isinstance(q, tuple) else (q, (0, 0, 0)); return (lambda o: held(b, o, V(*hold_) * size) if hold_ is not None else o)(add(base, q)), tuple((np.array(sh) - [0, drop, 0]) * size)
        return h
    creep(b, on(f_idle), on(f_walk if go else f_idle), on(f), talk=talk, frames=frames)
    if not talk:      # those who fight can be talked to as well
        say = .3; over = {}; st = {}; g = on(f_talk); C = list(b.S['chains']); b.anims['talk'] = (80, lambda t: (lambda q, sh: (add({n: tuple(k * W(t, sp, ph - lag * i + (.25 if j == 0 else 0)) for j, k in enumerate(sw)) for nm, sw, ph, lag, sp in C for i, n in enumerate(nm)}, q), sh))(*g(t)))
    return b

def held(b, q, p):
    """the left hand stays on what the right one holds: p, where it does, as the body was made"""
    a = np.concatenate([q.get('armL', (0, 0, 0)), [q.get('foreL', (0, 0, 0))[0]]]) * 1.; m = b.matrices(q); R, t = m['handR']; want = R @ (p - b.at['handR']) + t
    def off(x): m = b.matrices({**q, 'armL': x[:3], 'foreL': (x[3], 0, 0)}); R, t = m['handL']; return np.concatenate([R @ (p - b.at['handL']) + t - want, (x - a) * .012])
    x = least_squares(off, a, max_nfev=14).x; return {**q, 'armL': tuple(x[:3]), 'foreL': (x[3], 0, 0)}
def swing(b, head, along, to, dirs, x0):
    """how the right arm has to turn so that the hammer's head is at `to`: its handle and its face along dirs (as many as there are in along)"""
    def off(x):
        m = b.matrices({'armR': x[:3], 'foreR': (x[3], 0, 0), 'handR': x[4:7]}); R, t = m['handR']; return np.concatenate([(R @ (V(*head) - b.at['handR']) + t - V(*to)) * .5] + [(R @ a - nrm(d)) * w for a, (d, w) in zip(along, dirs)] + [x * .006, [.12 * max(0, abs(v) - 65) for v in x[4:7]]])
    r = least_squares(off, np.array(x0, float)); return r.x
def at_side(T, q='R'):
    """where that hand holds, and along what: up, or forwards if that's how it lies"""
    p, d = T.grips[q]; d = nrm(d); return p, d if d[1] + .6 * d[2] > 0 else -d
UPR = dict(elR=(-43, 61, -9), wrR=(-39, 56, 18)); UPL = dict(elL=(43, 61, -9), wrL=(39, 56, 18))      # an arm that holds something upright
RISE = dict(armR=((-98, -38), (0, 8), (-14, 12)), foreR=((-44, 14), (0, 0), (0, 0)), handR=((-24, 84), (0, 0), (0, 0)))      # and how it comes down with that
def helm(T, mat='black', k=1.12, slit=(3.6, -2.0), top=15., crest=None, lower=True, ridge=True, n=12, open_=False, brim=0.):
    """a pot over the head and a guard on the jaw, with only a slit between. In the head's frame"""
    b, f = T.b, T.face; hk = T.hk; a = 2 * np.pi * np.arange(n) / n; R = lambda y, x, zf, zb: np.array([f.w((np.sin(q) * x * k, y, (zf if np.cos(q) > 0 else zb) * np.cos(q) * k)) for q in a]); y0, y1 = slit
    b.loft([R(y0 - .2, 10.8, 13.0, 12), R(y0, 12 + brim, 14.8 + brim, 13), R(y0 + 3.4, 11.8, 14.2, 13), R(top * .82, 9.8, 11, 11), R(top, 5, 6, 6)], 'head', mat, (4, 1), caps=(None, (mat, .8 * hk)), tint=[(.25,) * 3] + [(1.,) * 3] * 4, vs=[0, .05, .4, .8, 1])
    if lower: m = n // 2 + 1; b.loft([R(y1, 11.4, 14.6, 12)[[i % n for i in range(-m // 2 - 1, m // 2 + 2)]], R(y1 - 7, 11.8, 15.8, 12)[[i % n for i in range(-m // 2 - 1, m // 2 + 2)]], R(y1 - 14.5, 9.6, 14.6, 11)[[i % n for i in range(-m // 2 - 1, m // 2 + 2)]]], 'jaw', mat, (3, 1), closed=False, tint=[(1.,) * 3, (1.,) * 3, (.7,) * 3]); b.pics[mat]['two'] = True; [b.tube([f.w((x, y1 - 4, 15.9 * k - .06 * x * x)), f.w((x, y1 - 10.5, 16.0 * k - .06 * x * x))], .55 * hk, 'jaw', 'dark', 4) for x in (-5, -2.5, 0, 2.5, 5)]
    if ridge: b.tube([f.w(p) for p in ((0, y1 - 1, 16.2 * k), (0, y0 + 3, 15.4 * k), (0, top * .84, 11.6 * k), (0, top + .9, 5), (0, top + .9, -5), (0, top * .6, -13 * k))], [(1.1 * hk, 1.3 * hk)] * 6, 'head', 'brass', 4, up=(1, 0, 0))
def horns(T, P, r, mat='horn_', tint=(.8, .74, .62), bands=0):
    b, f = T.b, T.face
    if mat == 'horn_': b.has('horn_', '#8c7a62', 'wood', 32, 32)
    for s in (-1, 1): Q = bend([f.w((s * x, y, z)) for x, y, z in P], 12); b.tube(Q, [max(r * T.hk * (1 - i / 11.2), .1) for i in range(12)], 'head', mat, 7, up=(0, 0, 1), uv=(1, 4), tint=[tuple(np.array(tint) * (.55 + .5 * i / 11)) for i in range(12)]); [hoop(b, Q[2 + 2 * i], r * T.hk * (1 - (2 + 2 * i) / 11.2) * 1.06, r * T.hk * .16, 'head', 'brass', Q[3 + 2 * i] - Q[1 + 2 * i], 9) for i in range(bands)]
def cape(T, w0=24, w1=34, y0=96, y1=14, mat='sack', tint=(.5, .12, .10), z0=-22, z1=-36, torn=.5, seed=1, n=9):
    b = T.b; r = np.random.default_rng(seed); m = 6; Y = np.linspace(y0, y1, m); [b.bone(f'cape{i}', 'chest' if i == 0 else f'cape{i - 1}', (0, Y[2 * i], z0)) for i in range(3)]; b.S['chains'].append((['cape0', 'cape1', 'cape2'], (4, 0, 1.5), 0., .12, 1)); b.pics[mat]['two'] = True
    b.loft([[V(x * (w0 + (w1 - w0) * i / 5), Y[i] + (r.uniform(-1, 1) * 9 * torn if i == 5 else 0) - (1 - x * x) * 0, z0 + (z1 - z0) * i / 5 + 7 * x * x + 1.8 * np.sin(x * 9 + i * .4) * (.3 + i / 5)) for x in np.linspace(-1, 1, n)] for i in range(m)], ['chest'] + [f'cape{min(i // 2, 2)}' for i in range(m - 1)], mat, (3, 3), closed=False, tint=[tuple(np.array(tint) * (1.05 - .11 * i)) for i in range(m)])
def dust(b, col=(.34, .44, .18), amt=.9, d=(0, 1, 0), lo=.35, hi=.8, ok=lambda P: 1., mats=('crag', 'speck', 'strata', 'gloss'), size=9., seed=1):
    """what has settled on them: moss, snow, soot"""
    F, P = np.array(b.F), np.array(b.P); k = np.isin(np.array(b.M), mats); F = F[k]; N = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]]); A = np.zeros((len(P), 3)); [np.add.at(A, F[:, i], N) for i in range(3)]; A /= np.maximum(np.linalg.norm(A, axis=1), 1e-9)[:, None]; g = gaussian_filter(np.random.default_rng(seed).normal(0, 1, (28,) * 3), 1.1); g /= g.std(); z = map_coordinates(g, ((P + [90, 10, 90]) / size % 26).T, order=1); w = np.clip(sm(lo, hi, A @ nrm(d) + .22 * z) * amt * ok(P), 0, 1)[:, None]; C = np.array(b.C); l = C.mean(1)[:, None]; b.C = list(C * (1 - w) + np.array(col) * (.55 + .9 * l) * w)
def set_down(T, p, d, back, ahead): return V(*p) - nrm(d) * back, V(*p) + nrm(d) * ahead
def hang(b, name, parent, P, thick=.5, sway=(5, 0, 7), ph=0., mat='sheet', tint=1.):
    """a loose end that swings: only its bones, if it's thin enough"""
    return chain(b, name, parent, P, [thick] * len(P), mat, 4, up=(0, 0, 1), sway=sway, ph=ph, uv=(1, 6), tint=tint, lag=.06)
