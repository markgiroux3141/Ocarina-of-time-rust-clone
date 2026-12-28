"""Hair, beards and hats."""
from people import *; from people import hring
def dress(b, o, Y):
    hw, hd, zc, H, top, y0 = o['hw'], o['hd'], o['zc'], o['head'], o['top'], o['chinY']; hs = o['hair'][0] if o['hair'] else 'none'; r = np.random.default_rng(o['seed']); zb, zf = zc - .52 * hd, zc + .40 * hd
    if 'hair' in b.pics: b.pics['hair']['two'] = True
    if 'beard' in b.pics: b.pics['beard']['two'] = True
    under = o['hat'] and o['hat'][0] not in ('crown', 'flower')
    def cap(f0=.74, k=1.09, m='hair', rise=1.0):
        if under: b.loft([hring(o, f0 - .04, k), hring(o, .82, k * .98)], 'head', m, (4, .5), tint=[.8, .7]); return
        R = [hring(o, f, k) for f in (f0, .89, .99)] ; R[0] = R[0] + [0, -.3, 0]; R[2][:, 1] += rise; b.loft(R, 'head', m, (4, 1), caps=(None, (m, .5)), tint=[.8, 1, 1])
    def panel(lo, k=1.10, m='hair', hi=.78, a=3): R = [hring(o, f, k)[a:13 - a] for f in ([lo, (lo + hi) / 2, hi])]; b.loft(R, 'head', m, (3, 1.2), closed=False, tint=[.75, .95, 1])
    def lock(p, q, e, w=1.6, bone='head', m='hair', n=4, fl=.6): b.tube([p, q, e], [(w, w * fl), (w * .95, w * fl), (.1, .1)], bone, m, n, up=(0, 0, 1), uv=(1, 1))
    def fringe(n=5, L=.24, w=2.0, part=0.):
        for i in range(n): x = (i / (n - 1) - .5) * 1.7 * hw; z = zf - .5 - (abs(x) / hw) ** 2 * 2.4; d = (1 if x >= part * hw else -1) * 1.2; t0 = .77 if under else .93; q = .75 if under else 1; lock((x * .9, Y(t0), z - (.8 if not under else .3)), (x + d * .4, Y(t0 - q * L * .6), z + (.9 if not under else .6)), (x + d, Y(t0 - q * L * (1.25 if i % 2 else 1)), z + .5), w)
    if hs == 'crop': cap(); panel(.34); fringe(5, .14, 1.9)
    elif hs == 'slick': cap(.80); panel(.30); lock((0, Y(1), zf - 3), (0, Y(1.08), zf - 1.5), (0, Y(.99), zf + 1.5), 2.2)
    elif hs == 'bowl': cap(.66, 1.17); panel(.42, 1.17)
    elif hs == 'bob': cap(); panel(.02, 1.16); fringe(6, .22); [lock((s * hw * 1.02, Y(.75), zc + 2.6), (s * hw * 1.18, Y(.4), zc + 3), (s * hw * .98, Y(.02), zc + 3.6), 2.2) for s in (-1, 1)]
    elif hs == 'long':
        cap(); panel(.10, 1.12); fringe(5, .24); e = o['ys'] - o['torso'] * .55; b.bone('hairtail0', 'head', (0, Y(.5), zb)); R = [np.array([(x * w, y + abs(x) * .8, z + abs(x) ** 2 * dz) for x in (-1, -.6, -.2, .2, .6, 1)]) for y, w, z, dz in ((Y(.72), hw * 1.05, zb - .7, 3), (Y(.25), hw * 1.25, zb - 1.4, 3), (Y(-.15), hw * 1.25, zb - 1.6, 2), ((Y(-.15) + e) / 2, hw * 1.05, zb - 1.8, 1), (e, hw * .55, zb - 1.2, .5))]; b.loft(R, ['head', 'head', 'hairtail0', 'hairtail0', 'hairtail0'], 'hair', (3, 2), closed=False); [lock((s * hw, Y(.78), zc + 2.4), (s * hw * 1.2, Y(.3), zc + 2.6), (s * hw * 1.1, Y(-.35), zc + 3), 1.8) for s in (-1, 1)]
    elif hs in ('bun', 'topknot'): cap(); panel(.30); p = (0, Y(.72), zb - 1.6) if hs == 'bun' else (0, Y(1.0) + 2.6, zc - 1); ball(b, p, 3.1 if hs == 'bun' else 2.6, 'head', 'hair', 7, 4); fringe(3, .1, 1.6) if hs == 'bun' else None
    elif hs == 'pony': cap(); panel(.28); fringe(5, .2); b.bone('hairtail0', 'head', (0, Y(.85), zb - .5)); b.bone('hairtail1', 'hairtail0', (0, Y(.55), zb - 5)); b.tube([(0, Y(.86), zb + .5), (0, Y(.92), zb - 3), (0, Y(.55), zb - 5.2), (0, Y(.05), zb - 4.6), (0, Y(-.35), zb - 3.4)], [1.2, 2.3, 2.6, 1.9, .1], ['head', 'hairtail0', 'hairtail1', 'hairtail1', 'hairtail1'], 'hair', 6, up=(1, 0, 0), uv=(2, 2))
    elif hs == 'braids':
        cap(); panel(.28); fringe(4, .16)
        for q, s in (('L', 1), ('R', -1)):
            b.bone('braid' + q, 'head', (s * hw * 1.0, Y(.32), zc - 1)); y = Y(.34); c = b.has('tie', '#c83040')
            for i in range(4): ball(b, (s * hw * (1.12 + .05 * i), y - i * 2.7, zc - .6 + .5 * i), 1.75 - .16 * i, 'braid' + q, 'hair', 5, 3, (1, 1.15, 1))
            rod(b, (s * hw * 1.30, y - 10, zc + 1), (s * hw * 1.30, y - 11, zc + 1), 1.2, 'braid' + q, c); cone(b, (s * hw * 1.30, y - 11, zc + 1), (s * hw * 1.32, y - 13.4, zc + 1.2), 1.1, 'braid' + q, 'hair', 4)
    elif hs == 'spikes':
        cap(); panel(.34); [lock((s * hw * .9, Y(f), zc - 1), (s * hw * 1.3, Y(f - .06), zc - 2.6), (s * hw * 1.6, Y(f - .22), zc - 4), 1.9) for s in (-1, 1) for f in (.70, .52)] if under else [lock((r.uniform(-.7, .7) * hw, Y(.9), zc + z), (r.uniform(-.9, .9) * hw * 1.1, Y(1.12), zc + z - 1), (np.sin(i * 1.9) * hw * 1.5, Y(1.28) + r.uniform(-1, 1), zc + z * 1.3 - 3), 2.1, fl=.8) for i, z in enumerate((3.5, 3, 1.2, 1, -1, -1.4, -3.4, -3.6))]; fringe(4, .16)
    elif hs == 'mohawk': [b.tube([(0, Y(f) - 1, z), (0, Y(f) + h * .6, z - 1), (0, Y(f) + h, z - 3)], [(.9, 2.2), (.7, 1.9), (.1, .1)], 'head', 'hair', 5, up=(0, 0, 1)) for f, z, h in ((.95, zc + 4, 5.5), (1.0, zc + 1, 7), (.98, zc - 2, 7), (.82, zc - 5, 6), (.55, zc - 6, 4.6))]
    elif hs == 'tufts': [lock((s * hw * .9, Y(f), zc - 1), (s * hw * 1.35, Y(f) - .4, zc - 3.6), (s * hw * 1.75, Y(f - .2), zc - 6), 2.1, fl=.9) for s in (-1, 1) for f in (.74, .56, .38)]; panel(.25, 1.07, hi=.62)
    elif hs == 'ring': panel(.24, 1.13, hi=.70); fr = None
    elif hs == 'curls': cap(.76); [ball(b, (np.sin(t) * hw * 1.12, Y(f), zc - .6 - np.cos(t) * hd * .52), 2.5, 'head', 'hair', 5, 3) for t, f in [(t, f) for f in (.34, .60, .86) for t in np.linspace(-1.75, 1.75, 6)]]; [ball(b, (x, Y(.92), zf - 1), 2.0, 'head', 'hair', 5, 3) for x in (-3.4, -1.1, 1.4, 3.6)]
    elif hs == 'afro': ball(b, (0, Y(.82), zc - 1.6), hw * 1.75, 'head', 'hair', 10, 6, (1, .92, .95), (4, 3))
    elif hs == 'wild': cap(); [lock((np.sin(t) * hw * .9, Y(f), zc - np.cos(t) * hd * .4), (np.sin(t) * hw * 1.5, Y(f - .06), zc - np.cos(t) * hd * .75), (np.sin(t) * hw * 2.0, Y(f - .30 + r.uniform(-.1, .15)), zc - np.cos(t) * hd * .95), 2.3, fl=.8) for f in (.86, .60, .34) for t in np.linspace(-1.6, 1.6, 6) + r.uniform(-.1, .1, 6)]; fringe(5, .25)
    # ---- beards
    bd = o['beard'][0] if isinstance(o['beard'], tuple) else o['beard']; fz = zc + .47 * hd + o['chin']; mt = lambda w=1.1, dr=3.0, sp=4.4: [b.tube([(s * .3, Y(.29), fz - .1), (s * sp * .5, Y(.27), fz + .3), (s * sp, Y(.27) - dr * .6, fz - .9), (s * (sp + .4), Y(.27) - dr, fz - 1)], [w * .8, w, w * .8, .1], 'head', 'beard', 5, up=(0, 0, 1)) for s in (-1, 1)]
    if bd in ('goatee', 'long', 'braid', 'pointy'):
        L = dict(goatee=4, long=13, braid=12, pointy=7)[bd]; b.bone('beard', 'head', (0, Y(.02), fz - .5)); W = dict(goatee=1.7, long=3.4, braid=2.0, pointy=2.4)[bd]; b.tube([(0, Y(.15), fz - .9), (0, Y(0) - .5, fz), (0, Y(0) - L * .55, fz + 1.2), (0, Y(0) - L, fz + .6)], [(W * .8, 1), (W, 1.5), (W * .72, 1.2), (.1, .1)], ['head', 'beard', 'beard', 'beard'], 'beard', 6, up=(0, 0, 1), uv=(2, 1.5))
        if bd == 'braid': c = b.has('bead', '#d8a840', 'metal'); [rod(b, (0, Y(0) - y, fz + .9), (0, Y(0) - y - 1.2, fz + .9), 1.9 - y * .07, 'beard', c, 6) for y in (3.5, 7)]
        if bd != 'goatee': mt()
    elif bd == 'full': R = [hring(o, f, k) for f, k in ((.0, 1.5), (.12, 1.20), (.30, 1.12), (.46, 1.04))]; R[0][:, 1] -= 2.6; R[1][:, 1] -= .8; b.loft([np.roll(q, 5, 0)[:11] for q in R], 'head', lambda i, k: None if i == 2 and k in (4, 5) or (i == 1 and k in (4, 5) and False) else 'beard', (4, 1), closed=False, caps=(None, None), tint=[.7, .9, 1, 1]); ball(b, (0, Y(-.03) - 1, fz - 2.4), 3.6 * hw / 5.4, 'head', 'beard', 7, 4, (1.1, .8, .8)); mt(1.2, 2.4, 3.8)
    elif bd == 'moustache': mt()
    elif bd == 'walrus': mt(1.7, 5.4, 4.0)
    elif bd == 'handlebar': [b.tube([(s * .3, Y(.27), fz), (s * 3, Y(.25), fz + .4), (s * 6, Y(.24), fz - .8), (s * 8, Y(.36), fz - 1.4)], [.9, 1.0, .7, .1], 'head', 'beard', 5, up=(0, 0, 1)) for s in (-1, 1)]
    elif bd == 'mutton': [lock((s * hw * .96, Y(.52), zc + 1.6), (s * hw * 1.14, Y(.22), zc + 2.6), (s * hw * .9, Y(-.10), zc + 4.4), 2.1, m='beard', fl=.9) for s in (-1, 1)]
    # ---- hats
    if not o['hat']: return
    kd, c, *t = o['hat']; c2 = t[0] if t else '#d8a840'; m = tile(b, 'hat', c, 'cloth', 32, 32, seed=o['seed'] + 5); m2 = tile(b, 'band', c2, 'leather', 16, 16, seed=3); a = 2 * np.pi * np.arange(10) / 10; k = max(hw, hd * .5) * 1.12
    c_ = lambda y, r_, x=0., z=0., tl=0.: np.stack([np.sin(a) * r_ * hw / (hd * .5) ** 1 * (1 if hw / (hd * .5) < 1 else hd * .5 / hw) + x, np.full(10, y) + np.cos(a) * tl, np.cos(a) * r_ + zc - .6 + z], -1); hr = hd * .5 * 1.13; band = lambda f0=.74, f1=.86: b.loft([hring(o, f0, 1.12), hring(o, f1, 1.13)], 'head', m2, (3, .5), tint=[.8, 1])
    b.pics['hat']['two'] = True
    if kd == 'beret': band(.76, .88); b.loft([c_(Y(.87), hr), c_(Y(.95), hr * 1.55, .8, -.6), c_(Y(1.07), hr * 1.6, 1.4, -1), c_(Y(1.16), hr, 1.6, -1), c_(Y(1.19), .3, 1.6, -1)], 'head', m, (3, 1.2), tint=[.6, .85, 1, 1, 1])
    elif kd in ('pointed', 'witch', 'night'):
        L = t[1] if len(t) > 1 else 13; b.bone('hattip', 'head', (0, Y(1.0) + L * .45, zc - 1)); fl = 1 if kd != 'night' else 0; band(.75, .86)
        if kd == 'witch': b.loft([c_(Y(.78), hr * .98), c_(Y(.76), hr * 2.05, 0, 0, -.6), c_(Y(.79), hr * 2.0, 0, 0, -.6), c_(Y(.82), hr)], 'head', m, (4, 1), tint=[.5, .7, 1, 1])
        q = (0, L * .10, -L * .34) if kd != 'night' else (L * .6, -L * .15, -L * .3); b.loft([c_(Y(.84), hr * 1.02), c_(Y(1.02), hr * .86), c_(Y(1.0) + L * .45, hr * .46, 0, -1.4), c_(Y(1.0) + L * .82, hr * .24, q[0] * .5, q[2] * .5), c_(Y(1.0) + L + q[1], .1, q[0], q[2])], ['head', 'head', 'hattip', 'hattip', 'hattip'], m, (3, 1.6)); 
        if kd == 'night': ball(b, (q[0], Y(1.0) + L + q[1], zc - .6 + q[2]), 1.7, 'hattip', m2, 6, 4)
    elif kd in ('wide', 'straw'): sl = -.9 if kd == 'wide' else 0; h_ = 4.6 if kd == 'wide' else 1; b.loft([c_(Y(.80), hr), c_(Y(.77), hr * 2.0, 0, 0, sl), c_(Y(.80), hr * 1.97, 0, 0, sl), c_(Y(.84), hr * 1.02), c_(Y(.94) + h_ * .7, hr * .9), c_(Y(.96) + h_, hr * .6), c_(Y(.96) + h_, .1)], 'head', m, (4, 2), tint=[.45, .7, 1, .9, 1, 1, 1]); b.loft([c_(Y(.83), hr * 1.06), c_(Y(.92), hr * 1.02)], 'head', m2, (3, .5))
    elif kd == 'cone': b.loft([c_(Y(.70), hr * .9), c_(Y(.66), hr * 2.1), c_(Y(.95), hr * 1.1), c_(Y(1.25), .1)], 'head', m, (4, 2), tint=[.4, .8, 1, 1])
    elif kd == 'hood': b.loft([hring(o, f, q) + [0, 0, dz] for f, q, dz in ((-.10, 1.75, -1.2), (.12, 1.34, -.9), (.45, 1.22, -.9), (.74, 1.22, -.8), (.92, 1.20, -.7), (1.06, .86, -1.4))], 'head', lambda i, k: None if (k in (0, 1, 10, 11) and i < 4) else m, (3, 2), caps=(None, (m, .5)), tint=[.7, .9, 1, 1, 1, 1]); [b.tube([(s * hw * .55, Y(.86), zf + .9), (s * hw * 1.02, Y(.55), zf - .9), (s * hw * .92, Y(.1), zf - .4), (0, Y(-.06), fz + .6)], 1.0, 'head', m, 5, up=(0, 0, 1)) for s in (-1, 1)]; rod(b, (-hw * .62, Y(.88), zf + .8), (hw * .62, Y(.88), zf + .8), 1.0, 'head', m)
    elif kd == 'cap': band(.72, .82); b.loft([hring(o, .80, 1.13), hring(o, .92, 1.13), hring(o, 1.04, .8)], 'head', m, (3, 1), caps=(None, (m, .6))); b.tube([(0, Y(.78), zf - 1.6), (0, Y(.75), zf + 3.6)], [(hw * .86, .6), (hw * .6, .4)], 'head', m2, 6, up=(0, 1, 0), caps=(None, m2))
    elif kd == 'turban': [b.loft([hring(o, f - .09, 1.14 + e), hring(o, f, 1.32 + e), hring(o, f + .09, 1.14 + e)], 'head', m, (4, .5), tint=[.65, 1, .8]) for f, e in ((.80, 0), (.92, .04), (1.03, .1))]; ball(b, (0, Y(1.06), zc - .5), hw * .72, 'head', m, 8, 4, (1, .7, 1)); ball(b, (0, Y(.88), zf + 1.6), 1.4, 'head', b.has('gem', c2, 'metal'), 6, 4)
    elif kd == 'crown': g = b.has('gold', c, 'metal'); b.loft([hring(o, .80, 1.12), hring(o, .92, 1.16)], 'head', g, (4, 1)); R = hring(o, .92, 1.17); [cone(b, R[i] - [0, .4, 0], R[i] + [0, 4.4, 0], 1.5, 'head', g, 4) for i in range(0, 12, 2)]
    elif kd == 'helm':
        g = b.has('helm', c, 'metal'); b.loft([hring(o, .62, 1.15), hring(o, .80, 1.17), hring(o, .95, 1.10), hring(o, 1.08, .62)], 'head', g, (3, 1), caps=(None, (g, 1)), tint=[.7, 1, 1, 1]); rod(b, (0, Y(.72), zf + 1.0), (0, Y(.40), zf + 1.6), .9, 'head', g, 4)
        if len(t) > 1 and t[1] == 'horns': has_ = b.has('horn', '#d8c8a0', 'wood'); [b.tube([(s * hw, Y(.85), zc), (s * (hw + 4), Y(.92), zc), (s * (hw + 6.5), Y(1.2), zc + .6), (s * (hw + 6), Y(1.5), zc + 1)], [1.9, 1.6, 1.0, .1], 'head', has_, 6, up=(0, 0, 1)) for s in (-1, 1)]
        elif len(t) > 1 and t[1] == 'plume': b.tube([(0, Y(1.1), zc), (0, Y(1.1) + 5, zc - 1), (0, Y(1.1) + 6, zc - 5), (0, Y(.8), zc - 9)], [(.8, 1), (1.4, 2.2), (1.4, 2.4), (.1, .1)], 'head', m2, 5, up=(1, 0, 0))
    elif kd == 'bandana': b.loft([hring(o, .72, 1.10), hring(o, .86, 1.12), hring(o, 1.0, .80)], 'head', m, (3, 1), caps=(None, (m, .5))); [lock((s * .6, Y(.74), zb - .3), (s * 2, Y(.6), zb - 2.6), (s * 2.6, Y(.4), zb - 3.4), 1.3, m=m) for s in (-1, 1)]
    elif kd == 'tophat': b.loft([c_(Y(.80), hr), c_(Y(.79), hr * 1.6), c_(Y(.82), hr * 1.6), c_(Y(.84), hr * 1.02), c_(Y(1.32), hr * 1.12), c_(Y(1.33), .1)], 'head', m, (4, 2), tint=[.4, .7, 1, .7, 1, 1]); b.loft([c_(Y(.83), hr * 1.06), c_(Y(.95), hr * 1.08)], 'head', m2, (3, .5))
    elif kd == 'mushroom':
        p = Pic(64, 32, seed=4); fill(p, c, 'skin'); [p.on(c2, p.oval(x_, y_, w_)) for x_, y_, w_ in ((8, 14, 3.6), (22, 22, 4.4), (30, 8, 2.8), (42, 17, 4), (55, 24, 4.6), (56, 8, 3))]; b.pic('shroom', p.done()); gl = b.has('gills', '#e8d8b8', 'fur'); z_ = t[1] if len(t) > 1 else 1.; b.loft([c_(Y(.82), hr * .9), c_(Y(.80), hr * 2.1 * z_, 0, 0, -.5)], 'head', gl, (6, 1), tint=[.4, .9]); b.loft([c_(Y(.80), hr * 2.1 * z_, 0, 0, -.5), c_(Y(1.02), hr * 1.9 * z_), c_(Y(1.28), hr * 1.2 * z_), c_(Y(1.39), .1)], 'head', 'shroom', (2, 1), tint=[.75, 1, 1, 1])
    elif kd == 'flower': pt = b.has('petal', c, 'skin'); b.pics['petal']['two'] = True; [b.tube([(np.sin(t_) * hw * .9, Y(.86), zc + np.cos(t_) * hd * .42 - .4), (np.sin(t_) * hw * 1.9, Y(.98), zc + np.cos(t_) * hd * .9), (np.sin(t_) * hw * 2.5, Y(.78), zc + np.cos(t_) * hd * 1.2)], [(1.6, .4), (3.2, .4), (.2, .1)], 'head', pt, 4, up=(0, 1, 0)) for t_ in np.linspace(0, 2 * np.pi, 9)[:-1]]; ball(b, (0, Y(.98), zc - .4), hw * .95, 'head', b.has('pollen', c2, 'warts'), 8, 4, (1, .55, 1))
    elif kd == 'pot': g = b.has('pot', c, 'metal'); lathe(b, (0, Y(.74), zc - .6), [(hr * 1.08, 0), (hr * 1.22, 0), (hr * 1.16, 5), (hr * .95, 6.2), (.1, 6.4)], 'head', g, 9, tint=[.6, .9, 1, 1, 1]); rod(b, (hr, Y(.74) + 4, zc), (hr + 8, Y(.74) + 5, zc), .8, 'head', g)
