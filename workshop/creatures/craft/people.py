"""person(): puts someone together out of folk.py's descriptions."""
from folk import *
def person(name, **kw):
    assert not set(kw) - set(D) - {'lip', 'feet', 'work', 'capec', 'boot', 'mug'}, set(kw) - set(D); o = {**D, **kw}; b = Body(name); b.crease = 72; b.o = o; g = lambda k: o[k]; kind, coat = o['wear'][:2]
    leg, T, H, hw, hd, st, sw, hip = (g(k) for k in ('leg', 'torso', 'head', 'hw', 'hd', 'stoop', 'shw', 'hip')); ys = leg + T; zc = st * .9 + 1.0; chin = ys + 2.6 - st * .5; top = chin + H; yw = ys - T * .6; o.update(ys=ys, zc=zc, chinY=chin, top=top)
    for n, u, p in (('root', None, (0, 0, 0)), ('hips', 'root', (0, leg + 1, 0)), ('chest', 'hips', (0, yw, st * .1)), ('head', 'chest', (0, ys + 1.2 - st * .4, st * .7 + .4))): b.bone(n, u, p)
    sk = g('skin'); b.pic('face', paint_face(o), 'clamp'); tile(b, 'skin', sk, o['skintex'], 32 if o['skintex'] != 'skin' else 16, 32 if o['skintex'] != 'skin' else 16, seed=2); p = Pic(16, 16, seed=3, wrap=''); fill(p, np.clip(hexof(sk) * [1.02, .84, .78], 0, 1), 'skin'); p.mul(1 - .35 * p.y[..., None] / 16); b.pic('nose', p.done(), 'clamp')
    gl = g('gloves'); p = Pic(32, 16, seed=2, wrap=''); fill(p, gl or sk, 'leather' if gl else o['skintex'] if o['skintex'] not in ('scales', 'feathers') else 'warts'); [p.on(np.clip(hexof(gl or sk) * .4, 0, 1), p.line([(q, 7), (q, 16)], 1.2) * .8) for q in (8, 16, 24)]; b.pic('fingers', p.done())
    b.pic('coat', paint_coat(o, 0), ('repeat', 'clamp')); tile(b, 'cloth', coat, *(o['wear'][2:3] or ('cloth',)), seed=12); tile(b, 'dark', np.clip(hexof(coat) * .3, 0, 1), w=16, h=16); tile(b, 'legs', g('legs'), seed=6); tile(b, 'shoe', g('shoes') if g('shoes') != 'bare' else sk, 'leather', 16, 16, seed=8); has = lambda n, c, *t: n if n in b.pics else tile(b, n, c, *t); b.has = has
    if g('hair'): tile(b, 'hair', g('hair')[1], 'fur' if g('hair')[0] != 'none' else 'cloth', 16, 32, seed=7)
    if g('beard'): tile(b, 'beard', g('beard')[1] if isinstance(g('beard'), tuple) else g('hair')[1], 'fur', 16, 32, seed=9)
    # ---- the garment and what's in it
    n = 12; a = 2 * np.pi * np.arange(n) / n; ring = lambda y, rx, zf, zb, wv=0.: np.stack([np.sin(a) * rx * (1 + wv * np.cos(a * 4)), np.full(n, y), np.where(np.cos(a) > 0, np.cos(a) * zf, np.cos(a) * -zb) * (1 + wv * np.cos(a * 4))], -1)
    bot, flare = dict(robe=(1.4, 1.42), dress=(1.2, 1.95), tunic=(leg * .60, 1.32), shirt=(leg * .90, .98), coat=(leg * .34, 1.42), kilt=(leg * .55, 1.5))[kind]; be, bu, ch = g('belly'), g('bust'), g('chest'); wa = g('waist'); sh = lambda y: st * .75 * np.clip((y - leg) / T, 0, 1.1) ** 1.6
    rows = [(ys + 2.0 - st * .3, g('neck') + .9, g('neck') + .9, -g('neck') - .9, 'chest'), (ys + .2 - st * .15, sw * .80, ch * .62, -ch * .72, 'chest'), (ys - T * .14, sw * 1.0, ch * .92 + bu * .5, -ch * .98 - st * .25, 'chest'), (ys - T * .33, sw * .98, ch + bu + be * .3, -ch - st * .3, 'chest'), (yw, wa + be * .45, wa * .80 + be, -wa * .82 - st * .12, 'hips'), (leg + T * .10, hip + be * .4, hip * .82 + be * .9, -hip * .9, 'hips'), (leg * .97, hip * 1.02 + be * .15, hip * .84 + be * .35, -hip * .95, 'hips')]
    if kind not in ('shirt',): rows += [(leg * .97 * (1 - q) + bot * q, hip * (1 + (flare - 1) * q), (hip * .88 + be * .2) * (1 + (flare - 1) * q), -hip * .97 * (1 + (flare - 1) * q), 'root' if q > .5 and kind in ('robe', 'dress') else 'hips') for q in (.5, 1.)]
    else: rows.append((bot, hip * .92, hip * .74, -hip * .84, 'hips'))
    yt, yb = rows[0][0], rows[-1][0]; vv = lambda y: .40 * (yt - y) / (yt - yw) if y > yw else .40 + .60 * (yw - y) / max(yw - yb, .1); R = [ring(y, w, f, k, .045 if i > 6 and kind != 'shirt' else 0) + [0, 0, sh(y)] for i, (y, w, f, k, _) in enumerate(rows)]; vs = [vv(r[0]) for r in rows]
    b.loft(R, [r[4] for r in rows], 'coat', lambda P, i, k, u, v: (u + .5, min(vs[i], .995)), caps=(None, 'dark'), tint=[.7, .9, 1, 1, .95, .92, .85] + [.8] * (len(rows) - 7), group=1); b.tube([(0, ys + .4, sh(ys) * .8), (0, chin + H * .16, zc - .8)], [g('neck')] * 2, ['chest', 'head'], 'skin', 7, up=(0, 0, 1), tint=[.55, .7])
    # ---- legs and feet
    hx = hip * .52; shoe = 'skin' if g('shoes') == 'bare' else 'shoe'; lm = g('limb'); boot = o.get('boot', .42) * leg
    for q, s_ in (('L', 1), ('R', -1)):
        x = hx * s_; b.bone('leg' + q, 'root' if kind in ('robe', 'dress') else 'hips', (x, leg, 0)); b.bone('shin' + q, 'leg' + q, (x * 1.04, leg * .52, .5)); b.bone('foot' + q, 'shin' + q, (x * 1.06, 2.6, -.4))
        if kind not in ('robe', 'dress'):
            j = lambda y: (x * (1 + .06 * (1 - y / leg)), y, .5 * np.sin(np.pi * min(y / leg, 1)) - .4 * (y < 4)); r = lambda y: lm * np.interp(y / leg, [0, .15, .35, .52, .8, 1], [1.9, 2.0, 2.7, 2.5, 3.2, 3.5]); ty = [leg * 1.0, leg * .78, leg * .56, boot + .1]; b.tube([j(y) for y in ty], [r(y) for y in ty], ['hips', 'leg' + q, 'leg' + q if ty[2] > leg * .54 else 'shin' + q, 'shin' + q], 'legs', 7, up=(0, 0, 1), uv=(2, 1.2), tint=[.55, .8, 1, .95]); bt = [boot + .6, boot * .6, 2.6]; b.tube([j(y) for y in bt], [r(boot) * 1.16, r(boot * .6) * 1.06, 2.05 * lm], ['shin' + q] * 2 + ['foot' + q], shoe, 7, up=(0, 0, 1), caps=(shoe, None), tint=[1, .95, .8])
        X = x * 1.06; f = o.get('feet', 'shoe'); z0 = 2.5 if kind in ('robe', 'dress') else 0.
        if f == 'shoe': b.tube([(X, 1.7, -2.4 + z0), (X, 2.2, .4 + z0), (X + s_ * .3, 1.7, 4.6 + z0), (X + s_ * .4, 1.1, 7.2 + z0)], [(1.8 * lm, 1.5), (2.2 * lm, 2.1), (2.5 * lm, 1.6), (1.7 * lm, .9)], 'foot' + q, shoe, 7, up=(0, 1, 0), caps=(shoe, shoe), uv=(1, 1), tint=[.7, .85, 1, .95])
        elif f == 'curl': b.tube([(X, 1.9, -2.2 + z0), (X, 2.1, 2 + z0), (X, 1.7, 6 + z0), (X, 2.2, 9.4 + z0), (X, 4.6, 11 + z0), (X, 5.4, 9.6 + z0)], [(1.9, 1.7), (2.4, 1.9), (2, 1.5), (1.2, 1), (.7, .7), (.1, .1)], 'foot' + q, 'shoe', 6, up=(0, 1, 0), caps=('shoe', None), uv=(1, 1))
        else:      # toes of its own
            m = has('claw', '#d8c890' if f == 'claw' else sk, 'skin'); [b.tube([(X, 2.4, 0), (X + dx * 3.2, 1.6, 4 + z0), (X + dx * 5, .3, 7.4 + z0)], [1.5, 1.2, .1], 'foot' + q, 'skin' if f != 'claw' else m, 4, up=(0, 1, 0)) for dx in (-.9, 0, .9)]; cone(b, (X, 2, 0), (X, .4, -4), 1.1, 'foot' + q, m if f == 'claw' else 'skin', 4)
    # ---- arms: how each is held is how it's made
    sty, sc = o['sleeve']; ak = T / 17.; sm = 'cloth' if not sc else has('sleeve', sc)
    if o['cuff']: has('cuff', o['cuff'])
    for q, s_ in (('L', 1), ('R', -1)):
        how, prop, *pa = o[q]; S = V(sw * .86, ys - 1.7, sh(ys) * .75); E, W = how if isinstance(how, tuple) else dict(down=((3.4, -9.6, -.6), (4.4, -18, 3)), hold=((3.8, -9.2, -1), (2.8, -8.4, 9.4)), up=((6.6, -5.6, 2), (7.6, 4, 5)), hip=((8.4, -8.4, -2.5), (2.0, -13.4, 4)), front=((3, -9, 1), (2.4 - sw * .86, -10.4, 9.5 + be * .8)), out=((7, -3.6, .4), (14, -2, 3)), chin=((3.6, -8.6, 4.4), (-.5 * sw, -1.5, 10.5)), high=((5, 5.4, 1), (4.4, 14, 2.4)), back=((4.6, -9, -3), (-.4 * sw, -11.4, -6 - be * .1)))[how]
        E, W = S + V(*E) * ak, S + V(*W) * ak; X = lambda p: V(p[0] * s_, p[1], p[2]); m = lambda t: E * (1 - t) + W * t; dd = (W - E) / np.linalg.norm(W - E); A, F, HA = 'arm' + q, 'fore' + q, 'hand' + q; b.bone(A, 'chest', X(S)); b.bone(F, A, X(E)); b.bone(HA, F, X(W)); r = g('arm') * lm; S0 = S + V(-sw * .30, .2, 0); up = (0, 1, .35) if abs(dd[1]) < .8 else (0, 0, 1)
        arm = lambda mt, pts, rr, bo, ti, n=6: b.tube([X(p) for p in pts], rr, bo, mt, n, up=up, uv=(1, 1.4), tint=ti)
        if sty in ('long', 'wide', 'puff'):
            w2 = dict(long=1.35, wide=2.7, puff=1.1)[sty]; top_ = 2.35 if sty == 'puff' else 1.7; arm(sm, [S0, S + (E - S) * .12, S + (E - S) * .55, E, m(.4), m(.93)], [r * 1.4, r * top_, r * (1.95 if sty == 'puff' else 1.55), r * 1.45, r * (1.3 + (w2 - 1.3) * .35), r * w2], ['chest', A, A, F, F, F], [.6, 1, 1, .85, 1, 1], 7); c = 'cuff' if o['cuff'] else sm; arm(c, [m(.78), m(.96)], [r * (w2 * .92 + .22), r * (w2 + .22)], F, 1., 7) if o['cuff'] else None; b.tube([X(m(.93)), X(m(.6))], [r * w2 * .93, r * .8], F, 'dark', 7, up=up, flip=True, tint=[.9, .3])
        elif sty == 'short': arm(sm, [S0, S + (E - S) * .12, S + (E - S) * .6], [r * 1.4, r * 1.85, r * 1.75], ['chest', A, A], [.6, 1, 1], 7)
        if sty in ('short', 'none'): arm('skin', [S0, S + (E - S) * .1, S + (E - S) * .5, E, m(.35), m(1.)], [r * 1.2, r * 1.5, r * 1.4, r * 1.15, r * 1.25, r * .85], ['chest', A, A, F, F, F], [.6, .9, 1, .9, 1, 1])
        else: arm('skin', [m(.7), m(1.05)], [r * .8, r * .8], F, 1.)
        if o['cuff'] and sty in ('short', 'none'): arm('cuff', [m(.62), m(.95)], [r * 1.25, r * 1.1], F, 1.)
        h = lambda t, dx=0, dy=0, dz=0: X(W + (dd * t + V(dx, dy, dz)) * lm); hu = up; b.tube([h(-.3), h(1.5), h(3.6), h(5.4), h(6.0) + dn(dd, 1.4), h(4.8) + dn(dd, 2.0)], [(1.2 * lm, 1.1 * lm), (2.0 * lm, 1.3 * lm), (2.1 * lm, 1.25 * lm), (1.9 * lm, 1.0 * lm), (1.7 * lm, .8 * lm), (1.4 * lm, .5 * lm)], HA, 'fingers', 6, up=hu, uv=(2, 1), caps=(None, 'fingers')); b.tube([h(1), h(2.4) + X(V(-1.5, 0, .7)) * lm, h(4.2) + X(V(-1.6, -.4, 1.2)) * lm], [.85 * lm, .8 * lm, .5 * lm], HA, 'fingers', 4, up=(0, 1, 0))
        if prop: import gear; gear.prop(b, prop, HA, h(3.6) + dn(dd, .8), s_, *pa)
    o['mug'](b, o) if 'mug' in o else head(b, o); import gear
    if o['back']: gear.back(b, *(o['back'] if isinstance(o['back'], tuple) else (o['back'],)))
    for e in o['extra']: e = e if isinstance(e, tuple) else (e,); gear.extra(b, e[0], *e[1:])
    moves(b, o); return grown(b, o['s'])
def dn(d, k): return V(0, -k, 0) if abs(d[1]) < .8 else V(0, 0, k * .8)
def grown(b, s): b.P = [p * s for p in b.P]; b.at = {k: v * s for k, v in b.at.items()}; return b.finish()
def hring(o, f, k=1., n=None):
    """a ring round the head, f of its height up; k: how much larger"""
    j, c = o['jaw'], o['chin']; F = [0, .12, .28, .45, .60, .74, .89, .99]; I = lambda v: np.interp(f, F, v); w = I([.36 * j, .72 * j, .45 + .47 * j, 1, 1, .97, .84, .46]) * o['hw'] * k; zf, zb = I([.45, .465, .435, .40, .365, .375, .27, .08]) * o['hd'] + c * I([1.2, 1, .4, 0, 0, 0, 0, 0]), I([.12, -.12, -.32, -.46, -.52, -.52, -.44, -.24]) * o['hd']; m, d = (zf + zb) / 2, (zf - zb) / 2 * k; zf, zb = m + d, m - d
    return outline([(0, zf), (w * .42, zf - .5), (w * .82, zf - 2.2 * o['hw'] / 5.4), (w, (zf + zb) / 2 + .4), (w * .86, zb + 1.8), (w * .45, zb + .3), (0, zb)], o['chinY'] + f * o['head'], o['zc'])
def head(b, o):
    H, hw, hd, zc, top, y0 = o['head'], o['hw'], o['hd'], o['zc'], o['top'], o['chinY']; Y = lambda f: y0 + f * H; FR = [0, .12, .28, .45, .60, .74, .89, .99]; ff = lambda k: k <= 2 or k >= 9; R = [hring(o, f) for f in FR]; hs = o['hair'][0] if o['hair'] else 'none'; b.o = o
    b.loft(R, 'head', lambda i, k: None if ff(k) else 'skin', (3, 1.4), caps=(('skin', .3), ('skin', .3)), group=2, tint=[.7, .82, .95, 1, 1, 1, 1, 1]); b.loft(R, 'head', lambda i, k: 'face' if ff(k) else None, lambda P, i, k, u, v: (.5 + P[0] / (2.12 * hw), (top - P[1]) / H), group=2, tint=[.8, .92, 1, 1, 1, 1, 1, 1]); zf = zc + .40 * hd
    nt, nk = o['nose'] if isinstance(o['nose'], tuple) else (o['nose'], 1.); ny = Y(.47); nz = zc + .375 * hd; N = lambda P, r: b.tube([(0, ny + y * nk, nz + z * nk) for y, z in P], [(h * nk, w * nk) for w, h in r], 'head', 'nose', 6, up=(1, 0, 0))
    if nt == 'mid': N([(1.4, -.4), (0, 1.0), (-1.9, 2.2), (-2.6, 1.6), (-2.7, 0)], [(.5, .5), (.65, .6), (1.05, .8), (1.0, .5), (.5, .2)])
    elif nt == 'long': N([(1.6, -.4), (0, 1.8), (-1.8, 4.0), (-2.8, 4.4), (-3.0, 0)], [(.6, .6), (.8, .8), (1.2, 1.0), (.9, .6), (.6, .3)])
    elif nt == 'hook': N([(1.8, -.4), (.8, 2.2), (-1.4, 3.9), (-3.6, 4.0), (-4.4, 2.6), (-3.8, 0)], [(.8, .8), (1.0, 1.0), (1.3, 1.2), (1.3, .9), (1.0, .6), (.6, .3)])
    elif nt == 'broad': N([(1.2, -.4), (-.4, 1.2), (-2.0, 2.4), (-3.0, 1.6), (-3.0, 0)], [(.8, .5), (1.1, .8), (2.1, 1.3), (1.8, .8), (.8, .3)])
    elif nt == 'button': ball(b, (0, ny - 1.6 * nk, nz + .9 * nk), 1.35 * nk, 'head', 'nose', 6, 4)
    elif nt == 'bulb': N([(1.2, -.4), (0, 1.0)], [(.6, .5), (.8, .8)]); ball(b, (0, ny - 1.8 * nk, nz + 1.9 * nk), 2.1 * nk, 'head', 'nose', 7, 4)
    elif nt == 'carrot': cone(b, (0, ny - 1, nz - .6), (0, ny - 1.6, nz + 8 * nk), 1.5 * nk, 'head', b.has('carrot', '#e07820'), 6)
    if o['snout']:       # length, width, height, drop, colour, then 'beak' or 'jaw'
        L, w, h, dr, c, *t = o['snout']; m = b.has('snout', c or o['skin'], 'skin' if t and 'beak' in t else o['skintex']); y = Y(.36); q = zc + .30 * hd
        if 'beak' in t: b.tube([(0, y + h * .5, q), (0, y + h * .45, q + L * .35), (0, y + h * .1 - dr * .4, q + L * .75), (0, y - dr, q + L)], [(w, h), (w * .78, h * .85), (w * .42, h * .5), (.1, .1)], 'head', m, 7, up=(0, 1, 0), uv=(1, 1)); b.bone('jaw', 'head', (0, y - h * .3, q)); b.tube([(0, y - h * .45, q), (0, y - h * .55, q + L * .4), (0, y - dr * .9 - .2, q + L * .82)], [(w * .8, h * .42), (w * .6, h * .34), (.1, .1)], 'jaw', m, 6, up=(0, 1, 0), tint=.75)
        else: b.tube([(0, y, q), (0, y - dr * .3, q + L * .5), (0, y - dr, q + L * .92), (0, y - dr, q + L)], [(w, h), (w * .85, h * .82), (w * .62, h * .62), (w * .3, h * .3)], 'head', m, 8, up=(0, 1, 0), caps=(None, m), uv=(1, 1)); ball(b, (0, y - dr + h * .45, q + L), w * .34, 'head', b.has('nosetip', t[0] if t and t[0].startswith('#') else '#241418', 'skin'), 6, 3)
    if o['balls']: r, by, bx, bz, iris, *sl = o['balls']; [(eyeball(b, (s_ * bx, Y(by), zc + bz), r, 'head', iris, (s_ * .35, .05, 1), bool(sl)), ball(b, (s_ * bx, Y(by) + r * .18, zc + bz - r * .25), r * 1.12, 'head', 'skin', 7, 4) if len(sl) < 2 else None) for s_ in (1, -1)]
    er = o['ears']
    for s_ in (1, -1):
        if er == 'hylian': b.tube([(s_ * hw * .92, Y(.42), zc - .4), (s_ * (hw + 1.0), Y(.49), zc - 1.4), (s_ * (hw + 3.2), Y(.60), zc - 3.2), (s_ * (hw + 5.4), Y(.70), zc - 5)], [(.6, 1.5), (.6, 2.0), (.5, 1.3), (.1, .1)], 'head', 'skin', 4, up=(0, 1, 0), tint=[.7, 1, 1, .95])
        elif er == 'big': b.tube([(s_ * hw * .9, Y(.40), zc), (s_ * (hw + 2.4), Y(.48), zc - .8), (s_ * (hw + 6.4), Y(.62), zc - 2.4), (s_ * (hw + 10), Y(.80), zc - 4)], [(.7, 1.8), (.7, 3.0), (.6, 2.2), (.1, .1)], 'head', 'skin', 5, up=(0, 1, 0), tint=[.7, 1, 1, .95])
        elif er == 'small': ball(b, (s_ * (hw + .3), Y(.44), zc - .5), 1.7, 'head', 'skin', 5, 3, (.5, 1.1, .8))
        elif er == 'round': ball(b, (s_ * hw * .82, Y(.98), zc - 1.6), hw * .46, 'head', 'skin', 7, 4, (1, 1, .45))
        elif er in ('cat', 'fox'): k = 1 if er == 'cat' else 1.6; b.tube([(s_ * hw * .62, Y(.86), zc - 1), (s_ * hw * .82, Y(.98) + 2.5 * k, zc - 1.2), (s_ * hw * .95, Y(.98) + 5.6 * k, zc - 1.4)], [(2.5 * k ** .5, 1.3), (1.6 * k ** .5, .8), (.1, .1)], 'head', 'skin', 5, up=(0, 0, 1))
        elif er in ('rabbit', 'flop'): n_ = 'ear' + ('L' if s_ > 0 else 'R'); b.bone(n_, 'head', (s_ * 2.4, Y(.96), zc - 1)); pts = [(s_ * 2.2, Y(.92), zc - 1), (s_ * 3.4, Y(1) + 5, zc - 1.6), (s_ * 4.6, Y(1) + 11, zc - 2.6), (s_ * 5, Y(1) + 16, zc - 2.6)] if er == 'rabbit' else [(s_ * hw * .7, Y(.90), zc - .6), (s_ * (hw + 1.8), Y(.88), zc - .4), (s_ * (hw + 3), Y(.5), zc), (s_ * (hw + 2.6), Y(.14), zc + .4)]; b.tube(pts, [(1.2, .8), (2.0, .9), (1.8, .8), (.2, .2)], ['head', n_, n_, n_], 'skin', 5, up=(0, 0, 1))
        elif er == 'fin': m = b.has('fin', np.clip(hexof(o['skin']) * [.7, .8, 1.1], 0, 1), 'scales'); b.tube([(s_ * hw * .8, Y(.45), zc - .5), (s_ * (hw + 3), Y(.55), zc - 2.4), (s_ * (hw + 7), Y(.72), zc - 5.5)], [(.5, 2.6), (.4, 3.8), (.1, 1.0)], 'head', m, 5, up=(0, 1, 0))
    if o['hair'] or o['hat'] or o['beard']: import looks; looks.dress(b, o, Y)
def moves(b, o):
    w = lambda t, k=1, p=0: np.sin(2 * np.pi * (t * k + p)); m = o['mood']; A = dict(calm=1, proud=.7, nervous=1.5, jolly=1.6, sleepy=.8, grim=.6, dreamy=1.2)[m]; hb = dict(calm=0, proud=-6, nervous=6, jolly=-3, sleepy=12, grim=6, dreamy=-8)[m]; K = 2 if m in ('nervous', 'jolly') else 1; swing = lambda q: o[q][0] in ('down', 'back'); robe = o['wear'][0] in ('robe', 'dress'); sec = [n for n in b.bones if n.startswith(('tail', 'cape', 'hairtail', 'braid', 'hattip', 'ear', 'beard', 'swing', 'ant'))]
    def second(q, t, a, k=1):
        for i, n in enumerate(sec):
            j = int(n[-2]) if len(n) > 1 and n[-2:-1].isdigit() else (int(n[-1]) if n[-1].isdigit() else 0); q[n] = (a * w(t, k, .15 + .12 * j), a * .8 * w(t, k, .1 * j) if n.startswith('tail') else 0, a * .6 * w(t, k, .3 + .1 * i))
        return q
    def idle(t):
        q = {'chest': (1.6 * A * w(t, K), 0, .9 * A * w(t)), 'head': (hb + 2.4 * A * w(t, K, .2), 8 * A * w(t, 1, .1), (4 if m in ('jolly', 'dreamy') else 2) * w(t)), 'armL': (3 * A * w(t, K, .3), 0, 2 * A * w(t, K)), 'armR': (3 * A * w(t, K, .4), 0, -2 * A * w(t, K))}
        if m == 'sleepy': q['head'] = (hb + 10 * max(0, w(t)) ** 2, 0, 5 * w(t))
        if 'jaw' in b.at: q['jaw'] = (4 + 4 * max(0, w(t, 3)), 0, 0)
        if o.get('work'): q.update(o['work'](t, w))
        if 'wingL' in b.at: q['wingL'], q['wingR'] = (0, 9 * w(t, 2), 0), (0, -9 * w(t, 2), 0)
        return second(q, t, 6 * A, K), (0, (.8 if m == 'jolly' else .25) * abs(w(t, K)), 0)
    def walk(t):
        q = {'hips': (3, 6 * w(t), 2.5 * w(t)), 'chest': (3, -9 * w(t), -2 * w(t)), 'head': (hb * .6 - 3 + 2 * w(t, 2), 3 * w(t), 0)}; q['armL'] = ((-26 if swing('L') else 5) * w(t), 0, 0); q['armR'] = ((26 if swing('R') else -5) * w(t), 0, 0); k = 26 if robe else 32; q['legL'], q['legR'] = (-k * w(t), 0, 0), (k * w(t), 0, 0); q['shinL'], q['shinR'] = (38 * max(0, w(t, 1, .30)), 0, 0), (38 * max(0, w(t, 1, .80)), 0, 0)
        if robe: q['shinL'] = q['shinR'] = (0, 0, 0)
        return second(q, t, 10, 2), (0, .9 * abs(w(t)), 0)
    def talk(t):
        k = .5 - .5 * np.cos(2 * np.pi * t); q = {'chest': (-2 * k, 5 * k, 0), 'head': (hb * .5 - 5 * k + 4 * w(t, 4), 8 * k, 4 * w(t, 2)), 'armL': (-26 * k, 0, 12 * k), 'foreL': (-24 * k + 8 * w(t, 4) * k, 0, 0), 'armR': (4 * w(t, 2), 0, 0)}
        if 'jaw' in b.at: q['jaw'] = (14 * abs(w(t, 6)), 0, 0)
        return second(q, t, 7, 2), (0, 0, 0)
    b.anims.update(idle=(60, idle), walk=(24, walk), talk=(50, talk))
