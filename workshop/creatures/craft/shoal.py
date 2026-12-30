"""One of the Shoal: the slim body they share, their faces, and how they move. shoal() makes it; shoals.py has each of them."""
from sleek import *
class One:
    """what a design needs to know of its body: b, J (joints), f (its body, for more to be put on), face (the head's frame), grips[q] (where that hand closes, and along what)"""
    pass
SIDES = (('L', 1), ('R', -1))
def grip(f, wr, fwd, palm, s, k, curl, bone, long=1., n=4, web=True, thumb=True):
    """a slim hand, open (curl 0) or closed (1.2). Gives back the middle of what it holds, and the line that lies along"""
    F, P = nrm(fwd), nrm(palm); P = nrm(P - F * (P @ F)); S = np.cross(F, P); g = lambda a, b_, h: V(*wr) + (S * a + F * b_ + P * h) * k; f.ell(g(0, 2.3, .1), np.array([2.0, 2.1, 1.9]) * k, 1.4 * k, bone=bone)
    for i in range(n): a = (i - (n - 1) / 2) * 1.22; L = (1 - .09 * abs(i - (n - 1) / 2)) * long; e = a * (1.0 + .28 * (1.2 - min(curl, 1.2))); f.path([g(a * .85, 3.2, 0), g(e, 3.6 + 2.6 * L, .55 * curl), g(e * 1.04, 3.6 + (4.6 - 1.1 * curl) * L, 2.5 * curl * L), g(e * 1.08, 3.6 + (6.6 - 3.7 * curl) * L, 3.6 * curl * L)], np.array([1.0, .92, .82, .62]) * k, .45 * k, bone=bone)
    if thumb: f.path([g(s * 1.7, 1.4, .5), g(s * 2.8, 2.8, 1.5), g(s * 2.2, 4.4, 2.5 + .8 * curl)], np.array([1.05, .95, .7]) * k, .45 * k, bone=bone)
    return g(0, 3.9, 2.0), S
def shoal(name, skin, seed=1, wide=1., bust=.6, hips=1., waist=1., belly=0., arm=1., leg=1., neck=1., long=1., J=(), curl=(.15, .15), palm=None, hand=1., head=None, feet=1., legs=True, extra=None, tris=1., size=1., fingers=1., skip=(), h=1.):
    """J: joints that aren't where they usually are. head: f(T), makes the face. legs: False for those who have none"""
    b = wet(name); T = One(); T.b, T.skin, T.size, w = b, skin, size, wide; T.J = J = joints(b, **{**dict(hips=(0, 46, -.5), chest=(0, 55, 0), neck=(0, 70.5, -1), shL=(8.6 * w, 68, -1), elL=(12.6 * w, 53.5, -2.2), wrL=(14.4 * w, 40, 1.4), hipL=(3.5 * hips, 45, -.5), knL=(4.8 * hips, 25, 1.2), anL=(4.9 * hips, 5.2, -1.6)), **dict(J)})
    f = T.f = Sleek(b, 1.05 * h, seed, 'chest', int(2500 * tris), 3.2); f.ell((0, 45.5, -.7), (6.3 * hips, 5.4, 4.9 * hips ** .5), 3, bone='hips'); f.ell((0, 52.5, .2), (4.9 * waist, 6.5, 3.9 * waist), 4, bone='hips'); f.ell((0, 62, -.4), (7.0 * w, 8.4, 5.0), 4); f.path([J['shR'] + V(1.5, 0, 0), (0, 70, -1.2), J['shL'] - V(1.5, 0, 0)], (2.6, 3.0, 2.6), 3); [f.ell((s * 3.2 * w, 64.2, 2.9), np.array([3.5, 3.4, 2.7]) * [w, 1, .55 + bust * .75], 2.2) for s in (-1, 1)]; f.path([(0, 68.5, -1.2), (0, 73.5, -.3), (0, 77.5, .8)], np.array([3.3, 2.5, 2.4]) * neck, 2.6, bone='neck')
    if belly: f.ell((0, 53.5, 2.2 + belly * 1.4), (6.4 + belly * 2.6, 7.8 + belly, 4.4 + belly * 2.8), 4, bone='hips')
    T.grips = {}
    for q, s in SIDES:
        if 'arm' + q not in skip: S, e, r = J['sh' + q], J['el' + q], J['wr' + q]; f.ell(S, 2.9 * arm, 2.4, bone='arm' + q); f.path([S, S * .5 + e * .5, e], np.array([2.8, 2.3, 1.85]) * arm, 1.8, bone='arm' + q); f.path([e, e * .68 + r * .32, r], np.array([1.9, 2.2, 1.35]) * arm, 1.4, bone='fore' + q)
        if legs and 'leg' + q not in skip:
            H, k, a = J['hip' + q], J['kn' + q], J['an' + q]; g = f; g.path([H, H * .55 + k * .45, k], np.array([4.1 * hips ** .5, 3.5, 2.6]) * leg, 2.4, bone='leg' + q); m = k * .62 + a * .38 - V(0, 0, 1.); g.path([k, m, a], np.array([2.6, 2.7, 1.5]) * leg, 1.6, bone='shin' + q); g.ell(k + V(0, .4, .7), 2.5 * leg, 1, bone='shin' + q)
            if feet: g.path([a + V(0, -1.6, -1.4), a + V(s * .4, -3.1, 3.2), a + V(s * 1., -3.9, 7.2)], np.array([1.5, 1.5, 1.0]) * leg, 1.2, bone='shin' + q)
        if 'arm' + q not in skip and 'hand' + q not in skip: g = Sleek(b, .62 * h, seed + 3, 'hand' + q, int(330 * tris), 3.8, bare=True); T.grips[q] = grip(g, J['wr' + q], J['wr' + q] - J['el' + q], (palm or {}).get(q, (-s, 0, -.25)), s, .86 * hand * arm, curl[s < 0], 'hand' + q, long * fingers); g.done(skin)
    if extra: extra(T, f)
    f.done(skin)
    if head: head(T)
    return T
# ---------------------------------------------------------------- faces. In a frame of its own a head is about 24 high and looks to +z
def begin_face(T, at=(0, 83.4, 2.4), turn=(0, 0, 0), k=.60, h=.50, tris=1500, pivot=(0, -6, -2.5), dens=6., seed=5, jaw_=(0, -4.4, .5)):
    b = T.b; f = Sleek(b, h, seed, 'head', tris, dens, 'head'); f.frame(at, turn, k); b.bone('head', 'neck', f.w(pivot)); b.bone('jaw', 'head', f.w(jaw_)); T.face, T.k = f, k; return f
def eyes(T, x=3.5, y=.9, z=3.9, r=3.7, kind='sea', open_=(2.9, 1.28), tilt=17., lid=True, line='#141826', liner=.5, look=(.14, 0, 1), sock=8.6, glow_=None):
    """almonds cut into the face with a wet eye behind each"""
    f = T.face
    for s in (-1, 1):
        f.ell((s * x, y, sock), (open_[0], open_[1], 3.6), .35, cut=True, turn=(0, s * 14, s * tilt)); f.mark((s * x, y, sock - 1.2), (open_[0] * 1.0, open_[1] * 1.12, 3.0), line, .9, .15)
        if liner: M = f.M; f.M = M @ rot(0, 0, s * tilt); f.k, k0 = f.k, f.k; f.paint.append((f.O + f.k * (V(s * (x + open_[0] * .9), y + abs(np.tan(tilt * DEG)) * open_[0], sock - 2.2) @ M.T), np.array([1.5 * liner + .5, .35 * liner + .15, 3.]) * f.k, f.M, hue(line), .9, .4, 0.)); f.M = M
        orb(T.b, f.w((s * x, y, z)), r * f.k, 'head', kind, f.d((s * look[0], look[1], look[2])), 11)
def ink(q, P, W):
    """how far inside a line of changing width each point is: P [(x, y)], W its half width at each"""
    m = np.full(len(q), -9.)
    for a, b_, wa, wb in zip(P[:-1], P[1:], W[:-1], W[1:]): a, d = V(*a), V(*b_) - V(*a); t = np.clip((q - a) @ d / max(d @ d, 1e-9), 0, 1); m = np.maximum(m, wa + (wb - wa) * t - np.linalg.norm(q - a - t[:, None] * d, axis=1))
    return m
def painted(col='#7a58c8', style='white', at=(3.55, -.9), size=(2.75, 1.75), tilt=17., halo='#3a9a9a', ha=.55, line='#10121c', lash=1., wing=1., look=(-.10, .02), iris_=.92, brow=0., white='#f2f6f8', lids=0., pupil=.42, glint=1., low_=.74, slit=0.):
    """an eye drawn on the face, as the game's people have them. style: white (with an iris; without one if there's no col), or dark (all of it, as the river guard's)"""
    a_, b_ = size; ct, st = np.cos(tilt * DEG), np.sin(tilt * DEG); u = np.linspace(-1, 1, 13); top = np.maximum(1 - np.abs(u + .12 * (1 - u * u)) ** 2.1, 0) ** .72 * (1 - lids); low = -low_ * np.maximum(1 - np.abs(u - .15 * (1 - u * u)) ** 2.2, 0) ** .8
    def f(X, N, C, k):
        if not k['head']: return C
        L, s = k['local'], np.sign(k['local'][:, 0]); on = sm(.05, .3, k['normal'][:, 2]) * sm(.5, 2, L[:, 2]); x, y = np.abs(L[:, 0]) - at[0], L[:, 1] - at[1]; q = np.stack([x * ct + y * st, y * ct - x * st], 1); U = q[:, 0] / a_; v = q[:, 1]; t_, l_ = np.interp(U, u, top) * b_, np.interp(U, u, low) * b_; ins = np.where(np.abs(U) < 1, np.minimum(t_ - v, v - l_), -np.hypot(np.maximum(np.abs(U) - 1, 0) * a_, v))
        put = lambda C, m, c: C + (np.clip(m, 0, 1) * on)[:, None] * (np.asarray(hue(c) if isinstance(c, str) else c) - C); e = .10
        r = np.hypot(q[:, 0] / (a_ * 1.55), (v - .25 * b_) / (b_ * 1.65)); C = put(C, sm(1.05, .55, r) * ha, halo)
        if style == 'dark':
            g = np.hypot((q[:, 0] + .08 * a_) / (a_ * .56), (v + .12 * b_) / (b_ * .52)); I = hue(line) * .6 + (sm(1.05, .35, g) * (.34 + .30 * sm(.2, -.6, v / b_)))[:, None] * (hue(col) * .45 + .5)
        else:
            c = V(look[0] * a_, look[1] * b_); R = iris_ * b_; d = np.hypot(q[:, 0] - c[0], v - c[1]) / R; dp = np.hypot((q[:, 0] - c[0]) * (1 + 3 * slit), (v - c[1]) * (1 - .45 * slit)) / R; I = hue(white) * (.72 + .28 * sm(.05, .75, (t_ - v) / b_))[:, None]; J = hue(col or white) * (.62 + .75 * sm(.35, -.8, (v - c[1]) / R))[:, None]; J = J * (1 - .72 * sm(.74, .96, d))[:, None]; J = J * (1 - .93 * sm(pupil + .07, pupil - .05, dp))[:, None]; m = sm(1.0 + e / R, 1. - e / R, d)[:, None] * bool(col); I = I * (1 - m) + J * m
        for (hx, hy, hr, ha_) in ((-.34, .38, .27, .95), (.36, -.36, .15, .5)): m = sm(hr * b_ + .10, hr * b_ - .10, np.hypot(x * s * 1. - hx * b_ + (.08 * s * a_), y - hy * b_ + .05)) * ha_ * glint; I = I + m[:, None] * (np.array([1., 1., 1.]) - I)
        C = put(C, sm(-e, e, ins), I)
        P = [(p * a_, t * b_ + .05) for p, t in zip(u[1:], top[1:])]; w = [(.10 + .22 * (i / 11) ** 1.2) * lash for i in range(12)]; P += [(a_ * (1.18 + .10 * wing), b_ * .30 * wing), (a_ * (1.28 + .34 * wing), b_ * (.45 + .35 * wing))]; w += [.20 * lash, .02]; C = put(C, sm(-e, e, ink(q, P, w)), line)
        P = [(p * a_, t * b_) for p, t in zip(u, low)]; C = put(C, sm(-e, e, ink(q, P, [.05 + .07 * (i / 12) for i in range(13)])) * .85, line); C = put(C, sm(-e, e, ink(q, [(-a_ * 1.18, -b_ * .22), (-a_ * .92, 0)], [.02, .12])) * .9, line)
        if brow: C = put(C, sm(-e, e, ink(q, [(-a_ * .95, b_ * 1.25), (-.1 * a_, b_ * 1.75), (a_ * 1.05, b_ * 1.85)], [.10 * brow, .24 * brow, .04])) * .8, line)
        return C
    return f
def lips_(col='#5a3040', y=-6.6, w=1.9, smile=.5, full=.3, line='#241420', a=.8, level=False):
    """a mouth that's only drawn. level: its corners go only where smile says; otherwise they turn up a little by themselves"""
    def f(X, N, C, k):
        if not k['head']: return C
        L = k['local']; on = sm(.05, .3, k['normal'][:, 2]) * sm(1, 3, L[:, 2]); q = np.stack([np.abs(L[:, 0]), L[:, 1]], 1); put = lambda C, m, c: C + (np.clip(m, 0, 1) * on)[:, None] * (hue(c) - C); T_ = lambda x: y + smile * .55 * (x / w) ** 2 - (0 if level else .10) * np.cos(x / w * np.pi)
        if full: C = put(C, sm(-.12, .16, ink(q, [(0, y - .10), (w * .45, T_(w * .45) - .02), (w * .8, T_(w * .8))], [full * 1.0, full * .85, .02])) * a, col)
        C = put(C, sm(-.10, .10, ink(q, [(x, T_(x)) for x in np.linspace(0, w, 6)], [.07, .08, .09, .10, .10, .06])) * .95, line); return put(C, sm(-.16, .16, ink(q, [(w * .98, T_(w)), (w * 1.12, T_(w) + .28 * (np.sign(smile) * min(1, abs(smile)) if level else np.sign(smile + .01)))], [.09, .02])) * .55, line)
    return f
def cap(col, dark=None, at=4.5, dip=3.2, side=-3., rag=1.3, a=1., back=-2.):
    """the colour of the head, that comes down to a point over the brow and runs out in streaks: at, how high over the eyes; dip, how far down in the middle; side, how high behind"""
    def f(X, N, C, k):
        if not k['head']: return C
        x, y, z = np.abs(k['local'][:, 0]), k['local'][:, 1], k['local'][:, 2]; e = at - dip * np.exp(-(x / 2.0) ** 2) - (at - side) * sm(2.5, back - 3.5, z); h = np.sin(x * 2.1 + np.sin(x * .9 + z * .7) * 1.6) * .5 + np.sin(x * 4.7 + z * 1.9 + 1) * .3; m = (sm(-1.1, 1.2, y - e + h * rag * .6) * a)[:, None]; g = sm(e + .5, e + 6, y)[:, None]; return C * (1 - m) + (hue(col) * (1 - g) + hue(dark or col) * g) * m
    return f
FACE = ''      # one of shoal_faces.STYLES, or plain, for all of them: to look at another kind of face (races/see.py)
KIND = ''      # the kind of whoever is being made (shoal_faces.WHOSE)
def fair(T, col='#7a58c8', k=.78, at=(0, 85.4, 2.0), turn=(0, 0, 0), wide=1., jaw=1., nose=1., crown=1., long=1., chin=1., brow_=1., tail_=0., pale=None, cap_=None, eye=None, mouth=None, marks=(), more=None, tris=1500, h=.46, keep=(), full=0., shine=.16, styled=False):
    """a face as the river's people have in the game: the brow runs straight into a sharp nose, the cheeks into a pointed chin, and everything else is drawn on.
    col: of the eyes; eye, mouth: what painted and lips_ take; cap_: what cap takes; tail_: how far the head goes on behind; keep: patterns of the skin that go on over the face"""
    if (FACE or KIND or 'plain') != 'plain' and not styled:
        import shoal_faces; return fair(T, **shoal_faces.STYLES[FACE or KIND](dict(col=col, k=k, at=at, turn=turn, wide=wide, jaw=jaw, nose=nose, crown=crown, long=long, chin=chin, tail_=tail_, pale=pale, cap_=cap_, eye=eye, mouth=mouth, marks=marks, more=more, tris=tris, h=h, keep=keep, full=full, shine=shine)), styled=True)
    f = begin_face(T, at, turn, k, h, tris, dens=7.); w = wide; f.ell((0, 4.0, -1.4), (7.3 * w, 8.0 * crown, 8.6), 2.4); f.ell((0, .4, 1.4), (6.7 * w, 6.6, 6.6), 4)
    f.path([(0, -.6, 2.2), (0, -5.2 * long, 3.6)], np.array([5.8 * w, 3.9 * jaw + full]), 4); f.path([(0, -5.2 * long, 4.0), (0, -9.4 * long, 5.6)], np.array([3.3 * jaw + full, 1.25 * chin]), 3, bone='jaw')
    if full: [f.ell((s * 4.0 * w, -4.2, 3.0), (2.6 + full, 2.8 + full, 3.0), 3) for s in (-1, 1)]
    n = nose; f.path([(0, 4.6, 6.4), (0, .4, 7.9), (0, -3.6 * long, 8.6 + 2.6 * n)], (1.5, .95, .50), 1.5); f.ell((0, -3.4 * long, 8.0), (1.15, .8, 1.3), 1.0)
    if tail_: f.path([(0, 5.5, -4), (0, 6.2, -8 - tail_), (0, 3.2, -11 - 1.7 * tail_)], (6.2 * w, 4.4, 2.4), 4)
    if more: more(f)
    m = Skin.__new__(Skin); m.__dict__.update(T.skin.__dict__); m.shine, m.mottle = shine, .0; p = hue(pale) if pale is not None else T.skin.belly; m.face_pale = p
    def base(X, N, C, k_): z = k_['local'][:, 2]; w_ = sm(-7, 0, z + .35 * k_['local'][:, 1])[:, None] if cap_ is None else sm(-13, -9, z)[:, None]; C = C * (1 - w_) + p * w_; return C * (1 - .05 * sm(-6, -10, k_['local'][:, 1]) - .10 * sm(6, 9, np.abs(k_['local'][:, 0])))[:, None]
    m.deep = 0.; m.more = [base] + ([cap(**cap_)] if cap_ else []) + list(keep) + list(marks) + [painted(**{**dict(col=col), **(eye or {})}), lips_(**{**dict(y=-6.5 * long), **(mouth or {})})]; T.fskin = m; f.fine = lambda c: 1 + .75 * (((c - f.O) @ f.M / f.k)[:, 2] > 3.2); return f
def end_face(T):
    T.face.done(getattr(T, 'fskin', T.skin))
    if getattr(T, 'bite', None): T.bite()
def ears(T, mat, P=((7.0, 2.5, -1), (7.0, -3.5, .5)), out=(9, 4, -7), n=6, seg_=3, spread=(1.2, -.5), name='earfin', sway=(0, 5, 4), tint=1., wave=.5, droop=0., rep=None):
    """a fin on either side of the head where an ear would be"""
    b, f = T.b, T.face
    for s in (-1, 1):
        A = [f.w((s * (P[0][0] + (P[1][0] - P[0][0]) * u), P[0][1] + (P[1][1] - P[0][1]) * u, P[0][2] + (P[1][2] - P[0][2]) * u)) for u in np.linspace(0, 1, n)]; Z = [f.w((s * (P[0][0] + out[0] * (1 - .35 * u) * (.8 + .2 * np.sin(np.pi * u))), P[0][1] + out[1] + (P[1][1] - P[0][1] - out[1] * (1 + spread[1])) * u * spread[0] - droop * u, P[0][2] + out[2] * (1 - .2 * u))) for u in np.linspace(0, 1, n)]
        nm = name + 'LR'[s < 0]; b.bone(nm, 'head', np.mean(A, 0)); b.S['chains'].append(([nm], (sway[0], sway[1] * s, sway[2] * s), .1, 0, 2)); fin(b, A, Z, mat, ['head', nm], seg_, wave=wave, tint=tint, rep=rep or (n - 1) / 4)
def crest(T, mat, y0=11, z0=5, y1=2, z1=-12, h=8, n=9, bone=None, lean=-3., peak=.35, tint=1., wave=.4, seg_=3, x=0., rep=None):
    """a fin along the middle of the head"""
    b, f = T.b, T.face; a = np.linspace(0, 1, n); q = [V(x, 0, 0) + V(0, y0 + (y1 - y0) * u ** 1.8 + 2.4 * np.sin(np.pi * u), z0 + (z1 - z0) * u) for u in a]; A = [f.w(p) for p in q]; o = [nrm(p - V(0, 1, -2)) for p in q]; Z = [f.w(p + d * h * (.25 + .75 * np.exp(-((u - peak) / .38) ** 2)) + V(0, 0, lean * (1 - u * .4))) for p, d, u in zip(q, o, a)]; fin(b, A, Z, mat, bone or 'head', seg_, wave=wave, tint=tint, rep=rep or (n - 1) / 4)
def armfins(T, mat, L=13, n=6, at=(.05, .95), up=7., back=-6., seg_=3, tint=1., wave=.5, sway=(0, 0, 6), limbs='LR', r=1.6, sweep=1.):
    """on the outside of the forearms, swept back to the elbow"""
    b, J = T.b, T.J
    for q, s in SIDES:
        if q not in limbs: continue
        e, w_ = J['el' + q], J['wr' + q]; d = nrm(w_ - e); o = V(s * .85, .12, -.75); o = nrm(o - d * (o @ d)); nm = 'afin' + q; b.bone(nm, 'fore' + q, e); b.S['chains'].append(([nm], (sway[0], sway[1], sway[2] * s), .2, 0, 1)); u = np.linspace(at[1], at[0], n); A = [e + (w_ - e) * x + o * r * T_r(x) for x in u]; l = np.sin(np.pi * np.clip(np.linspace(.12, .92, n), 0, 1)) ** .7; Z = [a + o * L * l_ - d * up * sweep * v + V(0, 0, back * .3 * v) for a, l_, v in zip(A, l, np.linspace(.1, 1, n))]; fin(b, A, Z, mat, ['fore' + q, nm], seg_, wave=wave, tint=tint)
def T_r(x): return 1.15 - .35 * x
def legfins(T, mat, L=9, n=5, seg_=2, tint=1., sway=(4, 0, 0), up=5.):
    b, J = T.b, T.J
    for q, s in SIDES:
        k, a = J['kn' + q], J['an' + q]; nm = 'lfin' + q; b.bone(nm, 'shin' + q, k * .6 + a * .4); b.S['chains'].append(([nm], sway, .3, 0, 1)); d = nrm(a - k); o = nrm(V(s * .55, 0, -1)); u = np.linspace(.80, .22, n); A = [k + (a - k) * x + o * 2.0 * (1.1 - .4 * x) for x in u]; Z = [p + o * L * np.sin(np.pi * v) ** .7 - d * up * v0 for p, v, v0 in zip(A, np.linspace(.15, .9, n), np.linspace(.2, 1, n))]; fin(b, A, Z, mat, ['shin' + q, nm], seg_, tint=tint, wave=.3)
def flippers(T, mat, L=8.5, w=5.2, tint=1.):
    """webbed toes"""
    b, J = T.b, T.J
    for q, s in SIDES: a = J['an' + q]; c = a + V(s * .9, -4.0, 5.0); n = 5; u = np.linspace(-1, 1, n); fin(b, [c + V(x * 1.5, .6 - .35 * abs(x), 0) for x in u], [V(c[0] + s * 1.2 + x * w, .35, c[2] + L * (1 - .22 * x * x)) for x in u], mat, 'shin' + q, 2, bow=(0, .7, 0), tint=tint, rep=1)
def gown(T, mat, *a, **k):
    """see gown_; a way of falling: prof"""
    return gown_(T, mat, *a, **k)
def gown_(T, mat, rows_=((49, 8.0, 30, 0.),), y1=6, a0=30, a1=330, n=17, parts_=3, sway=(5, 0, 5), flare=1., wave=1.6, tint=1., rx=1.22, z=-1., bones=3, lift=0., back=1., rep=None, prof=1.7):
    """fins that hang from the hips all round, open in front: (how high, how far out there, how far out below, turned by)"""
    b = T.b
    for j, (y0, r0, r1, off) in enumerate(rows_):
        r0 = max(r0, 6.9 if y0 < 49.6 else 6.4)
        cut_ = np.linspace(a0 + off, a1 - off, parts_ * (n // parts_) + 1); yb = y1 if np.isscalar(y1) else y1[j]
        for i in range(parts_):
            A = cut_[i * (n // parts_):(i + 1) * (n // parts_) + 1] * DEG; m = A.mean(); far = lambda t: (1 + (back - 1) * np.clip(-np.cos(t), 0, 1)) * flare; mid = V(np.sin(m), 0, np.cos(m)); P = [V(0, y0 + (yb - y0) * v, z) + mid * (r0 + (r1 * far(m) - r0) * v ** prof) for v in np.linspace(0, 1, bones + 1)]; nm = strand(b, f'gown{len(b.bones)}_', 'hips', P, (sway[0], sway[1], sway[2]), .03 * i + .3 * j)
            R = [V(np.sin(t) * r0 * rx, y0, np.cos(t) * r0 + z) for t in A]; Z = [V(np.sin(t) * r1 * far(t) * rx, max(yb + lift * abs(np.sin(t * 2.5)), .4), np.cos(t) * r1 * far(t) + z) for t in A]; o = mid * r1 * .16; fin(b, R, Z, mat, ['hips'] + nm, 6, prof=prof, wave=wave, tint=tint, ph=i * 1.3 + j, rep=rep or (n // parts_) / 4)
# ---------------------------------------------------------------- how they move: as if there were water round them all the time
def moves(T, last='talk', idle=None, walk=None, stance=None, over=None, frames=(110, 40, 44), still='', drop=None, say=1., look_=16., bob=1.1, glide=False, stride=23, go=True, hits=None):
    """last: talk, or how it fights: thrust, slash, both, cast, or f(t). hits: joints (lifted, struck) on top"""
    b, size = T.b, T.size; bake(b); drop = min(p[1] for p in b.P) if drop is None else drop; b.P = [p * size for p in b.P]; b.at = {k: v * size for k, v in b.at.items()}; base = stance or {}; st = over or {}; L = lunge; talks = last == 'talk'; nL, nR = (.1 if 'L' in still else 1), (.1 if 'R' in still else 1)
    def f_idle(t):
        q = {'hips': (0, 3.2 * W(t), 1.8 * W(t)), 'chest': (1.2 + 1.4 * W(t, 2), -3.4 * W(t, 1, -.06), -2.6 * W(t, 1, -.08)), 'neck': (-1 - 1. * W(t, 2, -.1), 0, -1.2 * W(t, 1, -.14)), 'head': snap(t, [(0, (0, 0, 0)), (.18, (1, look_, 3)), (.48, (3, -look_ * .8, -3)), (.76, (0, 0, 0))]), 'armL': (2.4 * W(t, 1, .1) * nL, 0, (2.2 + 2.6 * W(t, 1, .02)) * nL), 'armR': (2.4 * W(t, 1, .35) * nR, 0, (-2.2 - 2.6 * W(t, 1, .27)) * nR), 'foreL': (-3 - 3.2 * W(t, 1, -.04), 0, 0) if nL == 1 else (0, 0, 0), 'foreR': (-3 - 3.2 * W(t, 1, .2), 0, 0) if nR == 1 else (0, 0, 0), 'handL': (0, 0, 4 * W(t, 1, -.12) * nL), 'handR': (0, 0, -4 * W(t, 1, .1) * nR), 'legL': (.8, -3.2 * W(t), 1.2 - 1.8 * W(t)), 'legR': (-.8, -3.2 * W(t), -1.2 - 1.8 * W(t))}; return add(q, idle(t)) if idle else q, (0, bob * (.5 + .5 * W(t, 1, .2)) * (1. if glide else .0), 0)
    def f_walk(t):
        q = {} if glide else step(t, stride, knee=1.25); q = add(q, {'hips': (0, 7 * W(t), 2.6 * W(t)), 'chest': (4 + 1.5 * W(t, 2, .1), -10 * W(t, 1, -.04), -3.4 * W(t, 1, -.05)), 'neck': (-1.5, 2 * W(t), 0), 'head': (-2 + 1.2 * W(t, 2, .15), 3 * W(t), 1.2 * W(t)), 'armL': (18 * W(t) * nL, 0, 4 * nL), 'armR': (-18 * W(t) * nR, 0, -4 * nR), 'foreL': (-13 - 8 * W(t, 1, -.12), 0, 0) if nL == 1 else (0, 0, 0), 'foreR': (-13 + 8 * W(t, 1, -.12), 0, 0) if nR == 1 else (0, 0, 0)}); q = add(q, {'hips': (8, 0, 0)}) if glide else q; return add(q, walk(t)) if walk else q, (0, 1.6 * W(t, 1 if glide else 2, .1), 0)
    def body(t, lean=(-10, 16), turn=(-24, 20)): w, k = blow(t); return {'hips': (L(t, *lean) * .5, L(t, *turn) * .5, 0), 'chest': (L(t, *lean) * .5, L(t, *turn) * .6, 0), 'neck': (-L(t, *lean) * .4, -L(t, *turn) * .4, 0), 'head': (-L(t, *lean) * .4, -L(t, *turn) * .6, 0), 'jaw': (10 * hold(t, .1, .3, .6, .85), 0, 0), 'legL': (L(t, 4, -34), 0, 0), 'shinL': (L(t, 8, 26), 0, 0), 'legR': (L(t, 6, 26), 0, 0), 'shinR': (L(t, 10, 8), 0, 0)}, w, k
    def f_thrust(t): q, w, k = body(t, (-8, 22), (-30, 26)); return add(q, {'armR': (L(t, 34, -62), 0, L(t, -8, 6)), 'foreR': (L(t, -34, 26), 0, 0), 'handR': (L(t, 70, 98), 0, 0), 'armL': (L(t, -14, 24), 0, L(t, 16, 22))}), (0, -2.5 * k, -3 * w + 11 * k)
    def f_slash(t): q, w, k = body(t, (-8, 18), (-38, 34)); return add(q, {'armR': (L(t, -128, -48), L(t, 0, 22), L(t, -34, 30)), 'foreR': (L(t, -52, -10), 0, 0), 'armL': (L(t, 16, 30), 0, L(t, 26, 30))}), (0, -2.2 * k, -2 * w + 9 * k)
    def f_both(t): q, w, k = body(t, (-12, 24), (0, 0)); return add(q, {**{'arm' + n: (L(t, -104, -58), L(t, 0, -16 * s), L(t, 46 * s, -14 * s)) for n, s in SIDES}, **{'fore' + n: (L(t, -40, -12), 0, 0) for n, s in SIDES}}), (0, 2 * w - 2.5 * k, -3 * w + 11 * k)
    def f_cast(t): w, k = blow(t); return {'hips': (L(t, -4, 6), 0, 0), 'chest': (L(t, -12, 14), 0, 0), 'head': (L(t, -8, 8), 0, 0), 'jaw': (8 * w + 14 * k, 0, 0), **{'arm' + n: (L(t, -126, -84), 0, L(t, 24 * s, 12 * s)) for n, s in SIDES}, **{'fore' + n: (L(t, -30, -4), 0, 0) for n, s in SIDES}, **{'hand' + n: (L(t, 20, -40), 0, 0) for n, s in SIDES}}, (0, 3 * w - 1 * k, 2 * k)
    def f_talk(t): e = within(t, .06, .46, .14); g = within(t, .50, .94, .14); return {'hips': (0, 2.5 * W(t), 1.5 * W(t)), 'chest': (2 + 1.2 * W(t, 2), 5 * e - 6 * g, -2 * W(t)), 'head': (3 * W(t, 3) * .5 + 2, 7 * e - 9 * g, 4 * g - 3 * e), 'jaw': (3 + 4.5 * abs(W(t, 4)) * (.4 + .6 * abs(W(t, 1.5))), 0, 0), 'armL': ((-30 * e - 8 * g) * say, 0, (10 * e + 4 * g) * say), 'foreL': ((-52 * e + 7 * W(t, 3) * e - 16 * g) * say, 0, 0), 'handL': (0, 0, (14 * e + 10 * W(t, 3) * e) * say), 'armR': (-14 * g * say * nR, 0, -9 * g * say * nR), 'foreR': (-44 * g * say * nR, 0, 0)}
    f = last if callable(last) else dict(thrust=f_thrust, slash=f_slash, both=f_both, cast=f_cast, talk=f_talk)[last]
    def on(g, more=None):
        def h_(t): q = g(t); q, sh = q if isinstance(q, tuple) else (q, (0, 0, 0)); return add(base, q, more(t) if more else {}), tuple((np.array(sh) - [0, drop, 0]) * size)
        return h_
    up = (lambda t: {n: tuple(L(t, *c) for c in v) for n, v in hits.items()}) if hits else None
    creep(b, on(f_idle), on(f_walk if go else f_idle), on(f, (st if callable(st) else None) if talks else up), talk=talks, frames=frames if not talks else (frames[0], frames[1], max(frames[2], 90)))
    if not talks: g = on(f_talk); C = list(b.S['chains']); b.anims['talk'] = (90, lambda t: (lambda q, sh: (add({n: tuple(k * W(t, sp, ph - lag * i + (.25 if j == 0 else 0)) for j, k in enumerate(sw)) for nm, sw, ph, lag, sp in C for i, n in enumerate(nm)}, q), sh))(*g(t)))
    return b
# ---------------------------------------------------------------- other heads
def maw(T, L=9, w=1., hh=1., tap=.8, open_=1.2, teeth_=7, tl=2.2, tr=.42, kind='sea', eye=(5.0, 3.4, 4.2, 2.3), look=(.86, .10, .42), k=.62, at=(0, 83.4, 2.4), turn=(4, 0, 0), more=None, tris=1500, h=.52, jaw=1., drop=0., line='#120c14', skin=None, brow=.8, under=0., crown=1., gum='#6a2430', tooth_=(1, .97, .88), inset=.0):
    """a head with a snout L long and a mouth that goes round it, with teeth"""
    f = begin_face(T, at, turn, k, h, tris, jaw_=(0, -2.6, -1)); f.ell((0, 2.8, -2), (6.8 * w, 6.6 * hh * crown, 8.4), 3); f.path([(0, 1.0, 2), (0, .6 - drop * .5, 7 + L * .5), (0, 0 - drop, 7 + L)], np.array([5.6, 3.9 * tap ** .5, 2.4 * tap]) * w * [1, 1, 1], 3); o = open_
    f.path([(0, -4.6, -1), (0, -4.8 - o * .6, 5 + L * .5), (0, -3.6 - o - drop + under * .5, 6.6 + L + under)], np.array([4.4, 3.3 * tap ** .5, 1.9 * tap]) * w * jaw, 2.4, bone='jaw'); my = lambda z: -2.3 - o * .5 * np.clip(z / (7 + L), 0, 1) - drop * np.clip(z / (7 + L), 0, 1) ** 2; zc = 6 + L * .62
    hi = .28 + .5 * o; cz, rz = 8.4 + L, 6.2 + L; f.ell((0, my(cz) + .1, cz), (9.5 * w, hi, rz), .5, cut=True); f.paint.append((f.w((0, my(cz), cz - .6)), np.array([9.2 * w * (.62 + .1 * min(o, 2)), hi + .35, rz * .93]) * f.k, f.M, hue(gum), .97, .16, 0.))
    for s in (-1, 1): f.path([(s * eye[0] * w * .7, eye[1] + eye[3] * .9, eye[2] + 3.4), (s * eye[0] * w * 1.06, eye[1] + eye[3] * .85, eye[2] - 1.5)], brow, 1.2)
    if more: more(f)
    for s in (-1, 1): p = V(s * eye[0] * w, eye[1], eye[2]); d = nrm((s * look[0], look[1], look[2])); f.ell(p + d * eye[3] * .9, eye[3] * .98, .4, cut=True); f.mark(p + d * eye[3] * .5, eye[3] * 1.28, line, .85, .2); orb(T.b, f.w(p), eye[3] * f.k * 1.02, 'head', kind, f.d(d), 11)
    T.fskin = skin or T.skin
    def bite():
        ze = 6.2 + L - 2.2 * w * tap; r = np.random.default_rng(4)
        for i in range(teeth_):
            u = (i + .5) / teeth_
            for up in (1, -1):
                v = min(u + (.0 if up > 0 else .4 / teeth_), .985); z, a = (3.6 + (ze - 3.6) * v / .6, 90) if v < .6 else (ze, 90 * (1 - (v - .6) / .4) + 4); d = V(np.sin(a * DEG), 0, np.cos(a * DEG)); y = my(z) + .1 + up * (hi * (.55 + .45 * v) + .55); t = np.arange(14, 0, -.12); P = V(0, y, z) + t[:, None] * d; hit = f.at(np.array([f.w(p) for p in P])) < 0; p = P[np.argmax(hit)] - d * (tr * 1.5 + inset)
                if not hit.any(): continue
                l = tl * (.62 + .5 * v) * (1 + .32 * np.cos(i * 5.1 + up)) * r.uniform(.9, 1.1)
                for s in (-1, 1): q = p * [s, 1, 1]; e = q + V(s * d[0] * .16 * l, -up * l, d[2] * .16 * l); b_ = q + V(0, up * .35, 0); T.b.tube([f.w(b_), f.w(b_ * .5 + e * .5 + V(s * d[0], 0, d[2]) * .10 * l), f.w(e)], [tr * f.k, tr * .72 * f.k, .05], 'head' if up > 0 else 'jaw', 'fang', 4, tint=tooth_)
    T.bite = bite if teeth_ else None
    return f
def barbel(T, P, r=.35, bone='head', col=1., name='barb', sway=(6, 0, 6), mat='nacre'):
    f = T.face
    for s in (-1, 1): Q = [f.w((s * x, y, z)) for x, y, z in P]; nm = strand(T.b, f'{name}{"LR"[s < 0]}', bone, Q, sway, .2 * (s < 0)); Z = bend(Q, 9); m = len(Q) - 1; T.b.tube(Z, [r * (1 - .85 * i / 8) for i in range(9)], [nm[min(int(i * m / 8), m - 1)] for i in range(9)], mat, 4, tint=col)
# ---------------------------------------------------------------- what they wear
TORSO = ((46, 7.4, 5.4, -.7), (50, 6.1, 4.7, -.1), (54, 5.6, 4.4, .1), (58, 6.6, 5.2, 0), (62, 7.5, 6.0, .3), (65.5, 7.6, 5.9, .3), (68.5, 6.4, 4.5, -.6))
def bodice(T, mat='mail', y0=46, y1=68, k=1.05, n=16, rep=(6, 3), tint=1., wide=1., caps=False, front=None, belly=0.):
    """close round the body, from y0 to y1. front: how far the top is cut out in the middle"""
    Y = np.array([t[0] for t in TORSO]); ys = np.linspace(y0, y1, 7); a = 2 * np.pi * np.arange(n) / n; R = []
    for i, y in enumerate(ys): x, z, c = (np.interp(y, Y, [t[j] for t in TORSO]) for j in (1, 2, 3)); dy = -(front or 0) * np.clip(np.cos(a), 0, 1) ** 2 * (i / 6) ** 2 * 1.; R.append(np.stack([np.sin(a) * x * k * wide, y + dy, np.cos(a) * (z * k + belly * np.exp(-((y - 53) / 6.5) ** 2) * (np.cos(a) > 0)) + c], -1))
    T.b.loft(R, ['hips' if y < 54 else 'chest' for y in ys], mat, rep, tint=[tuple(np.ones(3) * tint * q) for q in np.linspace(.75, 1.05, 7)]); T.b.pics[mat]['two'] = True
def collar(T, mat='gold', r=(4.2, 9.6), y=(74, 68.5), n=16, rep=(8, 1), tint=1., scallop=.8, z=-.6, bone='chest', flat=.72, up=0.):
    """over the shoulders, from the neck out"""
    a = 2 * np.pi * np.arange(n) / n; q = lambda R, Y, w=0: np.stack([np.sin(a) * R, np.full(n, Y) - w * (np.arange(n) % 2) - up * np.clip(-np.cos(a), 0, 1) * -1, np.cos(a) * R * flat + z], -1); T.b.loft([q(r[0], y[0]), q((r[0] * .6 + r[1] * .4), y[0] * .62 + y[1] * .38), q(r[1], y[1], scallop)], bone, mat, rep, tint=[tuple(np.ones(3) * tint * q) for q in (.8, 1., 1.05)]); T.b.pics[mat]['two'] = True
def pearls(b, P, r, bone, n=9, mat='nacre', tint=1., drop=None):
    for i, p in enumerate(bend(P, n)): ball(b, p, r * (1.35 if drop is not None and i == n // 2 else 1), bone, mat, 6, 4, uv=(.4, .3), tint=tint)
def girdle(T, mat='gold', y=47.5, k=1.08, w=1.6, tint=1., buckle=None, sag=1.2):
    x, z = 7.2 * k, 5.3 * k; a = np.linspace(0, 2 * np.pi, 17); strap(T.b, [(x * np.sin(q), y - sag * np.cos(q), z * np.cos(q) - .5) for q in a], w, 'hips', mat, .5, 22, tint)
    if buckle: lathe(T.b, (0, y - sag, z - .2), [(2.2, 0), (2.1, .6), (1.5, .9), (1.2, .5), (.02, 1.3)], 'hips', buckle, 10, axis=(0, 0, 1), uv=(3, 1))
def panel(T, mat, P0, P1, y0, y1, bone='hips', name=None, z=(6.2, 8), tint=1., n=6, sway=(5, 0, 3), seg_=4, wave=.5, side=None, rep=None, prof=1.4):
    """something that hangs down: from x P0 at y0 to x P1 at y1"""
    b = T.b; name = name or f'panel{len(b.bones)}_'; u = np.linspace(0, 1, n); A = [V(P0[0] + (P0[1] - P0[0]) * t, y0, z[0] - abs(P0[0] + (P0[1] - P0[0]) * t) * .12 * np.sign(z[0])) for t in u]; Z = [V(P1[0] + (P1[1] - P1[0]) * t, y1, z[1] - abs(P1[0] + (P1[1] - P1[0]) * t) * .10 * np.sign(z[1])) for t in u]; c0, c1 = np.mean(A, 0), np.mean(Z, 0); nm = strand(b, name, bone, [c0 + (c1 - c0) * t for t in (0, .33, .66, 1)], sway); fin(b, A, Z, mat, [bone] + nm, seg_, wave=wave, tint=tint, rep=rep, prof=prof)
def spire(b, at, d, L, r, turns, bone, mat='scallop', tint=1., n=8, side=None, uv=(1, 14), grow=2.2, open_=True):
    """a sea snail's house: its point goes along d"""
    at, d = V(*at), nrm(d); x = nrm(np.cross(d, side if side is not None else ((0, 0, 1) if abs(d[2]) < .8 else (1, 0, 0)))); y = np.cross(d, x); m = int(turns * 9) + 1; P, R = [], []
    for i in range(m): u = i / (m - 1); q = (1 - u) ** 1.25; a = 2 * np.pi * turns * u; rr = r * q; P.append(at + d * L * u ** .9 + (x * np.cos(a) + y * np.sin(a)) * rr * .55); R.append(max(rr * .62, .06))
    b.tube(P, R, bone, mat, n, up=d, uv=uv, tint=tint, caps=('dark' if open_ else mat, None))
def greave(T, mat='scallop', which='LR', tint=1., k=1., rep=2, rim='gold', rimt=1.):
    for q, s in SIDES:
        if q in which: kn, a = T.J['kn' + q], T.J['an' + q]; sleeve(T.b, kn - V(0, 2.4, 0), a + V(0, 2.2, 0), 3.3 * k, 2.1 * k, 'shin' + q, mat, 9, rep, tint=tint, rim=rim, rimt=rimt); shell(T.b, kn + V(0, .6, 1.4), (0, .35, 1), 3.1 * k, 'shin' + q, mat, 5, 80, 2, tint=tint, n=9)
def bracer(T, mat='scallop', which='LR', tint=1., k=1., rep=2, a=.30, z=.90):
    for q, s in SIDES:
        if q in which: e, w = T.J['el' + q], T.J['wr' + q]; sleeve(T.b, e + (w - e) * a, e + (w - e) * z, 2.7 * k, 2.0 * k, 'fore' + q, mat, 9, rep, tint=tint)
def pauldron(T, mat='scallop', R=5.2, which='LR', tiers=3, tint=1., d=(.75, .85, 0), flare=.12, n=12, rep=2, up=.6):
    for q, s in SIDES:
        if q in which: shell(T.b, T.J['sh' + q] + V(s * .6, up, 0), (s * d[0], d[1], d[2]), R, 'arm' + q, mat, 6, 88, tiers, n=n, flare=flare, tint=tint, rep=rep)
def upright(T, q='R'): p, d = T.grips[q]; d = nrm(d); return p, d if d[1] + .5 * d[2] > 0 else -d
def spear(T, q, below, above, r=.62, mat='haft', tint=1.):
    p, u = upright(T, q); a, z = p - u * below, p + u * above; rod(T.b, a, z, r, 'hand' + q, mat, 7, (1, 5), tint=tint); return a, z, u, nrm(np.cross(u, (0, 0, 1)) if abs(u[2]) < .9 else (1, 0, 0))
HOLD = dict(elR=(-16.5, 56.5, -3), wrR=(-19.5, 53, 8.5))      # an arm that holds something upright
def trident(b, z, u, x, bone, k=1., mat='gold', prongs=1):
    """three points on the end of a pole: z where, u along it, x across"""
    lathe(b, z, [(.7 * k, -2 * k), (1.1 * k, -1 * k), (1.1 * k, 1 * k), (.6 * k, 1.6 * k)], bone, mat, 8, axis=u); P = lambda a, c: z + x * a * k + u * c * k
    for s in (-1, 0, 1):
        Q = bend([P(0, .6), P(s * 3.4, 2.2), P(s * 4.0, 7), P(s * 3.4, 13)] if s else [P(0, .6), P(0, 6), P(0, 11), P(0, 16)], 7); b.tube(Q, [.62 * k, .62 * k, .56 * k, .52 * k, .46 * k, .38 * k, .3 * k], bone, mat, 5, up=np.cross(x, u), uv=(1, 3)); e = Q[-1]; h = nrm(Q[-1] - Q[-2]); b.tube([e - h * .6 * k, e + h * .4 * k, e + h * 3.6 * k], [(.5 * k, .3 * k), (1.15 * k, .34 * k), .05], bone, mat, 4, up=np.cross(x, h))
def crescent(b, p, u, out, bone, R=9., w=2.6, mat='silver', rim=None, a0=-70, a1=70, thick=.6, back=0.):
    """a blade like a new moon round p, its back to the hand. u: along the grip; out: where the edge looks"""
    u, out = nrm(u), nrm(out); c = V(*p) - out * back; t = np.linspace(a0, a1, 9) * DEG; n = nrm(np.cross(u, out)); O = [c + (out * np.cos(q) + u * np.sin(q)) * R for q in t]; I = [c + out * (w * -.0) + (out * np.cos(q) + u * np.sin(q)) * (R - w * np.cos((q) / (a1 * DEG) * np.pi / 2) ** .8 - .05) for q in t]
    for s in (1, -1):
        g = len(b.F) + 1; i, o = b.corners([v + n * s * thick / 2 for v in I], bone, .85), b.corners(O, bone, 1.25)
        for k in range(8): q = (i[k], i[k + 1], o[k + 1], o[k]); f = np.cross(b.P[q[1]] - b.P[q[0]], b.P[q[2]] - b.P[q[0]]) @ n * s > 0; uv = [(k / 8, .3), ((k + 1) / 8, .3), ((k + 1) / 8, 0), (k / 8, 0)]; b.quad(q if f else q[::-1], uv if f else uv[::-1], mat, g)
def round_shield(T, mat='scallop', R=11, q='L', tint=1., rim='gold', rimt=1., out=None, bulge=3., n=14, bone=None, at=None, fan=False, boss='gold'):
    b, J = T.b, T.J; e, w = J['el' + q], J['wr' + q]; s = 1 if q == 'L' else -1; d = nrm(out or (s * .55, .05, 1)); c = V(*(at if at is not None else (e * .35 + w * .65))) + d * 3.0; lathe(b, c, [(R, 0), (R * .98, .9), (R * .72, bulge * .8), (R * .36, bulge * 1.15), (.02, bulge * 1.25)], bone or 'fore' + q, mat, n, axis=d, uv=(3, 1), tint=tint); lathe(b, c, [(.02, .4), (R * .97, .1)], bone or 'fore' + q, 'hide_', n, axis=d); hoop(b, c + d * .5, R, .55, bone or 'fore' + q, rim, d, n, tint=rimt)
    if boss: lathe(b, c + d * bulge * 1.15, [(2.6, -.3), (2.4, .6), (1.2, 1.3), (.02, 1.6)], bone or 'fore' + q, boss, 9, axis=d, tint=rimt)
def euler(R): return tuple(np.degrees([np.arctan2(R[2, 1], R[2, 2]), -np.arcsin(np.clip(R[2, 0], -1, 1)), np.arctan2(R[1, 0], R[0, 0])]))
def about_(ax, deg):
    a = nrm(ax); c, s = np.cos(deg * DEG), np.sin(deg * DEG); K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]]); return np.eye(3) + s * K + (1 - c) * K @ K
