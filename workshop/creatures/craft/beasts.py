"""What monsters are made of. A Body with parts that know how they move: chains sway, legs step, wings beat, jaws bite."""
from folk import *
DEG = np.pi / 180
def beast(name, crease=66):
    b = Body(name); b.crease = crease; b.bone('root', None, (0, 0, 0)); b.S = dict(legs=[], chains=[], wings=[], jaws=[])
    b.has = lambda n, c, *t, **k: n if n in b.pics else tile(b, n, c, *t, **k); return b
def hide(b, name, back, belly=None, tex='skin', mark=None, mc='#000000', w=64, h=64, seed=3, k=1.):
    """goes round a tube lying along z: its back at a quarter, its belly at three quarters"""
    p = Pic(w, h, seed=seed); fill(p, back, tex, k=k); u, v = p.x / w, p.y / h
    if mark == 'stripes': p.on(hexof(mc), p.soft((np.sin(v * 2 * np.pi * 4 + 1.2 * np.sin(u * 4 * np.pi)) > .35) * (abs(u - .25) < .30) * 1., .5) * .85)
    if mark == 'spots': r = np.random.default_rng(seed); [p.on(hexof(mc), p.oval(r.uniform(2, w * .55), r.uniform(2, h - 2), r.uniform(1.6, 4.2)) * .85) for _ in range(13)]
    if mark == 'ridge': p.on(hexof(mc), p.soft((abs(u - .25) < .07 + .03 * np.sin(v * 12 * np.pi)) * 1., .5))
    if mark == 'cracks': q = np.clip(1 - abs(p.noise(4, 4, 2)) * 7, 0, 1); p.on(hexof(mc), q); p.on(np.minimum(hexof(mc) * 1.4 + .15, 1), np.clip(q * 2.2 - 1.3, 0, 1))
    if belly: m = p.soft((abs(u - .75) < .17) * 1., 1.4); q = Pic(w, h, seed=seed + 1); fill(q, belly, 'skin'); q.mul(1 - .28 * (np.sin(v * 2 * np.pi * 8) > .55)); p.on(q.c, m)
    b.pic(name, p.done()); return name
def globe(b, name, top, low=None, tex='skin', mark=None, mc='#000000', w=64, h=64, seed=3, k=1., split=.62):
    """goes over a ball or anything standing: its top at the top; it faces the picture's sides"""
    p = Pic(w, h, seed=seed); fill(p, top, tex, k=k); u, v = p.x / w, p.y / h; r = np.random.default_rng(seed)
    if low: q = Pic(w, h, seed=seed + 1); fill(q, low, tex, k=k); p.on(q.c, p.soft((v > split + .05 * np.sin(u * 2 * np.pi * 6)) * 1., .7))
    if mark == 'spots': [p.on(hexof(mc), p.oval(r.uniform(0, w), r.uniform(3, h * .8), r.uniform(2, 4.6)) * .92) for _ in range(12)]
    if mark == 'ribs': p.mul(1 - .5 * np.clip(np.cos(u * 2 * np.pi * 8) * 1.6 - .6, 0, 1)); p.on(np.minimum(hexof(top) * 1.3 + .1, 1), np.clip(-np.cos(u * 2 * np.pi * 8) - .6, 0, 1) * .6)
    if mark == 'bands': p.on(hexof(mc), p.soft((np.sin(v * 2 * np.pi * 5) > .4) * 1., .4) * .9)
    if mark == 'cracks': q = np.clip(1 - abs(p.noise(4, 4, 2)) * 7, 0, 1); p.on(hexof(mc), q); p.on(np.minimum(hexof(mc) * 1.4 + .15, 1), np.clip(q * 2.2 - 1.3, 0, 1))
    if mark == 'swirl': p.on(hexof(mc), p.soft((np.sin((u * 3 + v * 2) * 2 * np.pi) > .2) * 1., .4) * .9)
    b.pic(name, p.done()); return name
def glow(b, name, c, w=16, h=16): p = Pic(w, h, seed=2); shades(p, .86 + .10 * p.noise(2), c); b.pic(name, p.done(), lit=False); return name
def flame(b, at, k, bone, cs=('#a01c00', '#f05a08', '#ffb428', '#fff6b0'), name='flame', bones=None):
    if name not in b.pics: q = Pic(16, 32, cs[1], seed=1, wrap=''); v = 1 - q.y / 32; w = np.interp(v, [0, .15, .35, .6, 1], [.3, .75, .8, .5, 0]); d = abs(q.x - 8 - 1.4 * np.sin(v * 7)) / 8 / (w + 1e-3); q.ramp(1.05 - d * .9 - v * .15, *cs); q.a = (d < 1) * 1.; b.pic(name, q.done(sharp=.2), 'clamp', True, False)
    [b.card(at, (5 * k * np.cos(t), 0, 5 * k * np.sin(t)), (0, 9 * k, 0), bone, name) for t in (0, 1.05, 2.1)]
# ---------------------------------------------------------------- parts
def chain(b, name, parent, P, R, mat, n=6, up=(0, 1, 0), sway=(0, 10, 0), ph=0., uv=(1, 3), caps=(None, None), root=True, tint=1., lag=.12, speed=1, **k):
    P = [V(*p) for p in P]; nm = [f'{name}{i}' for i in range(len(P) - 1)]; [b.bone(q, parent if i == 0 else nm[i - 1], P[i]) for i, q in enumerate(nm)]; b.S['chains'].append((nm, sway, ph, lag, speed)); b.tube(P, R, [parent if root else nm[0]] + nm, mat, n, up=up, uv=uv, caps=caps, tint=tint, **k); return nm
def leg(b, q, parent, P, R, mat, ph=0., kind='m', n=6, up=(0, 0, 1), uv=(1, 2), foot=None, claws=0, cm=None, cl=4., tint=1.):
    """P: hip, knee, (ankle,) foot. kind m: swings back and forth; i: an insect's, out to the side"""
    P = [V(*p) for p in P]; L, S = 'leg' + q, 'shin' + q; b.bone(L, parent, P[0]); b.bone(S, L, P[1]); m = len(P); bn = [parent, L, S, S][:m] if m < 4 else [parent, L, S, S]; b.S['legs'].append((L, S, ph, kind, np.sign(P[0][0]) or 1)); bb = [parent] + [L] + [S] * (m - 2); b.tube(P, R, bb, mat, n, up=up, uv=uv, tint=tint)
    f = P[-1]
    if foot: r, mt, ln = foot; b.tube([f + V(0, r * .5, -r * .9), f + V(0, r * .6, r * .4), f + V(0, r * .35, r * ln)], [(r * .8, r * .7), (r * 1.05, r * .75), (r * .75, r * .4)], S, mt, 6, up=(0, 1, 0), caps=(mt, mt), uv=(1, 1)); f = f + V(0, r * .3, r * ln * .85)
    [cone(b, f + V((i - (claws - 1) / 2) * (foot[0] * .62 if foot else 1.2), 0, 0), f + V((i - (claws - 1) / 2) * (foot[0] * .85 if foot else 2.4), -f[1] * .8, cl), cl * .26, S, cm, 4) for i in range(claws)]
def eye(b, at, r, bone, iris='#e8b020', look=(0, 0, 1), slit=False, lid=None, ang=0., white='#f4ecd8', back=True):
    eyeball(b, at, r, bone, iris, look, slit, white)
    if lid: at = V(*at); f = V(*look) / np.linalg.norm(look); s_ = np.sign(at[0]) or 0; a = 2 * np.pi * np.arange(8) / 8; u = np.cross((0, 1, 0), f); u = u / np.linalg.norm(u); w = np.cross(f, u); tilt = np.tan(ang * DEG) * s_; R = [np.array([at + u * np.cos(q) * r * k + w * (max(np.sin(q), 0) * r * k + r * (.30 + tilt * np.cos(q) * (1 if True else 0))) + f * r * z for q in a]) for z, k in ((-.8, .9), (.2, 1.14), (.92, .72))]; b.loft(R, bone, lid, (2, 1), caps=(None, lid))
def teeth(b, P, d, L, r, bone, mat, alt=.7):
    for i, p in enumerate(P): p = V(*p); D = V(*(d(p) if callable(d) else d)); D = D / np.linalg.norm(D); l_ = L * (1 if i % 2 == 0 else alt); cone(b, p, p + D * l_, r, bone, mat, 4)
def arc(c, rx, rz, a0, a1, n, y=0.): return [V(c[0] + np.sin(t * DEG) * rx, c[1] + y * np.cos(t * DEG), c[2] + np.cos(t * DEG) * rz) for t in np.linspace(a0, a1, n)]
def spikes(b, at, r, n, L, w, bone, mat, ok=lambda d: d[1] > 0, seed=1, m=4, bend=(0, 0, 0)):
    """spread evenly over a ball (r: one or three radii)"""
    r = np.broadcast_to(np.asarray(r, float), 3); at = V(*at); N = n * 3; g = np.pi * (3 - 5 ** .5); rr = np.random.default_rng(seed)
    for i in range(N):
        y = 1 - 2 * (i + .5) / N; q = (1 - y * y) ** .5; d = V(np.cos(g * i) * q, y, np.sin(g * i) * q)
        if ok(d): p = at + d * r * .95; e = d / r; e = e / np.linalg.norm(e) + V(*bend); l_ = L * rr.uniform(.7, 1.15); b.tube([p, p + e * l_], [w, .06], bone, mat, m, up=(1, 0, 0) if abs(e[0]) < .8 else (0, 1, 0), uv=(1, 1))
def horn(b, P, R, bone, mat, n=5, up=(0, 0, 1), uv=(1, 2)): b.tube([V(*p) for p in P], R, bone, mat, n, up=up, uv=uv)
def wing(b, q, parent, at, tips, mat, arm=None, r=.9, wrist=.45):
    """a skin between fingers: tips from the leading edge to the body"""
    at = V(*at); W, F = 'wing' + q, 'tip' + q; w = at + (V(*tips[0]) - at) * wrist + V(0, 2, 0); b.bone(W, parent, at); b.bone(F, W, w); b.S['wings'].append((W, F, 1 if at[0] >= 0 else -1)); b.pics[mat]['two'] = True; T = [V(*p) for p in tips]; n = len(T)
    a, m, z = b.corners(at, W)[0], b.corners(w, W)[0], None; ids = [b.corners(p, F if i < n - 1 else W)[0] for i, p in enumerate(T)]; md = [b.corners((T[i] + T[i + 1]) / 2 + ((at + w) / 2 - (T[i] + T[i + 1]) / 2) * .22, F if i < n - 2 else W)[0] for i in range(n - 1)]; g = len(b.F) + 1; uv = lambda p: ((p[0] - at[0]) / 26 * np.sign(at[0] or 1), (p[1] - at[1] + (p[2] - at[2]) * .7) / 26)
    for i in range(n - 1): c = m if i < n - 2 or n < 3 else m; [b.tri(f, [uv(b.P[j]) for j in f], mat, g) for f in ((c, ids[i], md[i]), (c, md[i], ids[i + 1]))]
    b.tri((a, m, ids[-1]), [uv(b.P[j]) for j in (a, m, ids[-1])], mat, g)
    if arm: b.tube([at, w], [r * 1.3, r], W, arm, 5); [b.tube([w, w + (p - w) * .6, p], [r * .8, r * .5, .1], F, arm, 4) for p in T[:-1]]
def jaw(b, name, parent, at, open_=26.): b.bone(name, parent, at); b.S['jaws'].append((name, open_))
# ---------------------------------------------------------------- how they move
def W(t, k=1, p=0.): return np.sin(2 * np.pi * (t * k + p))
def moves(b, how='crawl', wind={}, hit={}, wshift=(0, 1, -5), hshift=(0, 0, 12), bob=.6, stride=24., pace=24, beat=1, flap=38., hop=8., lean='root', idle=None, idlef=60, face=True):
    S = b.S; mix = lambda a, c, k: tuple(np.array(a, float) * (1 - k) + np.array(c, float) * k)
    def sway(q, t, a=1., k=1):
        for nm, sw, ph, lag, sp in S['chains']:
            for i, n in enumerate(nm): q[n] = tuple(a * s_ * W(t, k * sp, ph - lag * i + (.25 if j == 0 else 0)) for j, s_ in enumerate(sw))
    def wings(q, t, k, a):
        for w_, f, s_ in S['wings']: q[w_] = (0, 0, s_ * a * W(t, k)); q[f] = (0, 0, s_ * a * .7 * W(t, k, -.17))
    def jaws(q, k):
        for n, o in S['jaws']: q[n] = (o * k, 0, 0)
    fly = how in ('fly', 'float')
    def f_idle(t):
        q = {}; sway(q, t); jaws(q, .10 + .10 * W(t, 2)); wings(q, t, 3 * beat if how == 'fly' else 1, flap if how == 'fly' else flap * .2); y = (2.2 if fly else bob * .5) * W(t); q[lean] = (0, 0, 0)
        for L, s, ph, kd, sd in S['legs']: q[L] = (1.2 * W(t, 1, ph), 0, 0)
        if idle: q.update(idle(t))
        return q, (0, y, 0)
    def f_walk(t):
        q = {}; sway(q, t, 1.5, 1); jaws(q, .12); wings(q, t, beat, flap); sh = (0, bob * abs(W(t)), 0); q[lean] = (4, 0, 0)
        for L, s, ph, kd, sd in S['legs']:
            u = W(t, 1, ph); up = max(0, W(t, 1, ph + .25))
            if kd == 'm': q[L] = (-stride * u - 8 * up, 0, 0); q[s] = (stride * 1.1 * up, 0, 0)
            else: q[L] = (0, -stride * .8 * u * sd, 12 * up * sd); q[s] = (0, 0, -8 * up * sd)
        if how == 'hop': k = max(0, W(t)); sq = max(0, -W(t)); sh = (0, hop * k, 0); q[lean] = (8 * W(t, 1, .1), 0, 0); [q.update({L: (-20 * k, 0, 0), s: (34 * k - 12 * sq, 0, 0)}) for L, s, ph, kd, sd in S['legs']]
        if how == 'waddle': q[lean] = (3, 5 * W(t), 7 * W(t))
        if how == 'slither': q[lean] = (0, 7 * W(t), 0)
        if fly: sh = (0, 2 * W(t), 0); q[lean] = (12, 0, 0)
        if how == 'roll': q[lean] = (360 * t, 0, 0); sh = (0, 0, 0)
        if how == 'spin': q[lean] = (4 * W(t), 360 * t, 4 * W(t, 1, .25)); sh = (0, 0, 0)
        return q, sh
    def f_strike(t):
        a = np.interp(t, [0, .36, .44, .54, .72, 1], [0, 1, 1, 0, 0, 0]); h = np.interp(t, [0, .44, .54, .70, 1], [0, 0, 1, 1, 0]); a = a * a * (3 - 2 * a); q = {}; sway(q, t, 1.2 + h, 1); jaws(q, a + .15 * h); wings(q, t, 2, flap); q[lean] = (-9 * a + 10 * h, 0, 0)
        for n in set(wind) | set(hit): q[n] = tuple(np.array(wind.get(n, (0, 0, 0)), float) * a + np.array(hit.get(n, (0, 0, 0)), float) * h)
        return q, tuple(np.array(wshift, float) * a + np.array(hshift, float) * h)
    b.anims.update(idle=(idlef, f_idle), walk=(pace, f_walk), strike=(36, f_strike)); return b.finish()
