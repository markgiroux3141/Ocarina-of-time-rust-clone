"""People, from a description. person('Name', **what's different) gives a Body with idle, walk and talk. See D for everything that can be said."""
from body import *; from paint import *
Z = np.zeros
def hexof(c): return rgb(c) if isinstance(c, str) else np.array(c, float)
def tones(c): c = hexof(c); return [c * .24 + [.012, .008, .035], c * .60 + [0, 0, .02], c * 1.0, np.minimum(c * 1.18 + .11, 1)]
def shades(p, v, c, m=1.): t = np.array(tones(c)); q = np.clip(v, 0, .9999) * 3; i = q.astype(int); f = (q - i)[..., None]; p.on(t[i] * (1 - f) + t[i + 1] * f, m)
def fill(p, c, tex='cloth', m=1., k=1.):
    n = p.noise
    if tex == 'cloth': v = .60 + k * (.13 * n(1.8, 14, .8) + .05 * n(1)); shades(p, v, c, m)
    elif tex == 'leather': shades(p, .56 + k * (.10 * n(3) + .09 * n(.9)), c, m)
    elif tex == 'fur': v = n(.7, 3.2, .8); shades(p, .56 + k * (.17 * v + .07 * n(4)), c, m); p.relief(p.soft(v, .3), .12)
    elif tex == 'skin': shades(p, .70 + k * (.05 * n(4) + .03 * n(1)), c, m)
    elif tex == 'metal': shades(p, .52 + k * (.13 * n(2.5) + .10 * np.cos((p.x / p.w - .3) * 4 * np.pi) + .05 * n(.7)), c, m)
    elif tex == 'wood': shades(p, .52 + k * (.17 * n(.8, 9, .5) + .05 * n(2)), c, m)
    elif tex == 'warts': w = np.clip(n(1.2) - .9, 0, 1.2); shades(p, .54 + k * (.08 * n(3) + .06 * n(.8) + .3 * w), c, m); p.relief(p.soft(w, .3), .4)
    elif tex in ('scales', 'feathers', 'mail'):
        g = dict(mail=4., feathers=5.334, scales=p.w / 4.)[tex]
        if tex == 'mail': r = np.floor(p.y / g); X = (p.x + (r % 2) * g / 2) % g - g / 2; d = np.hypot(X, p.y % g) / g; shades(p, .82 - .62 * np.clip(d * 1.35, 0, 1) ** 2 + .07 * n(3), c, m); p.mul(1 - .45 * np.clip((d - .62) * 6, 0, 1) * (m if np.ndim(m) else 1))
        else: r = np.floor(p.y / g); X = (p.x + (r % 2) * g / 2) % g - g / 2; d = np.hypot(X / (g * .56), (p.y % g) / (g * .98)); shades(p, np.where(d < 1, .80 - .30 * (p.y % g) / g + .22 * (abs(d - .80) < .11), .22) + .07 * n(3), c, m)
    elif tex == 'bark': v = n(.8, 6, 1.4); shades(p, .48 + k * (.22 * v + .07 * n(3)), c, m); p.relief(p.soft(v, .3), .3)
    elif tex == 'stone': shades(p, .52 + k * (.10 * n(4) + .09 * n(1.2) + .06 * n(.6)), c, m); p.mul(1 - .5 * np.clip(1 - abs(n(3, 3, 2)) * 9, 0, 1) * .8)
    return p
def tile(b, name, c, tex='cloth', w=32, h=32, seed=1, **k): p = Pic(w, h, seed=seed); fill(p, c, tex); b.pic(name, p.done(), **k); return name
# ---------------------------------------------------------------- small solids
def ball(b, at, r, bone, mat, n=7, m=4, sq=(1, 1, 1), uv=(2, 1), tint=1., uvf=None):
    a = 2 * np.pi * np.arange(n) / n; at = V(*at); R = []
    for i in range(m + 1): f = np.pi * i / m; R.append(at + np.stack([np.sin(a) * np.sin(f) * r * sq[0] + 1e-9, np.full(n, np.cos(f) * r * sq[1]), np.cos(a) * np.sin(f) * r * sq[2]], -1))
    b.loft(R, bone, mat, uvf or uv, tint=tint)
def cone(b, p, q, r, bone, mat, n=5, uv=(1, 1), caps=(None, None), up=None, tint=1.): p, q = V(*p), V(*q); d = q - p; b.tube([p, q], [r if not np.isscalar(r) else r, .06], bone, mat, n, up=up or ((1, 0, 0) if abs(d[0]) < np.linalg.norm(d) * .8 else (0, 1, 0)), uv=uv, caps=caps, tint=tint)
def rod(b, p, q, r, bone, mat, n=5, uv=(1, 2), r2=None, caps=True, tint=1.): p, q = V(*p), V(*q); d = q - p; b.tube([p, q], [r, r if r2 is None else r2], bone, mat, n, up=(1, 0, 0) if abs(d[0]) < np.linalg.norm(d) * .8 else (0, 1, 0), uv=uv, caps=(mat, mat) if caps else (None, None), tint=tint)
def lathe(b, at, prof, bone, mat, n=8, uv=(2, 1), tint=1., caps=(None, None), axis=(0, 1, 0)):
    ax = V(*axis) / np.linalg.norm(axis); u = np.cross(ax, (0, 0, 1) if abs(ax[2]) < .8 else (1, 0, 0)); u /= np.linalg.norm(u); w = np.cross(ax, u); a = 2 * np.pi * np.arange(n) / n; b.loft([V(*at) + ax * h + np.outer(np.sin(a), u) * max(r, .02) + np.outer(np.cos(a), w) * max(r, .02) for r, h in prof], bone, mat, uv, caps=caps, tint=tint)
def eyeball(b, at, r, bone, iris='#e0a020', look=(0, 0, 1), slit=False, white='#f4ecd8', pupil=.34, name=None):
    name = name or 'eye' + str(iris).strip('#') + str(int(slit))
    if name not in b.pics: p = Pic(32, 32, white, seed=1, wrap=''); p.mul(1 - .35 * np.clip(np.hypot(p.x - 16, p.y - 16) / 16 - .55, 0, 1) * 2); shades(p, 1.0 - np.hypot(p.x - 16, p.y - 16) / 13, iris, p.oval(16, 16, 9.5)); p.on('#080408', p.oval(16, 16, 2.4 if slit else 32 * pupil * .42, 8.5 if slit else 32 * pupil * .42)); p.on('#ffffff', p.oval(12.4, 11.8, 2.1)); b.pic(name, p.done(), 'clamp')
    at, f = V(*at), V(*look) / np.linalg.norm(look); u = np.cross((0, 1, 0), f); u /= np.linalg.norm(u) + 1e-9; w = np.cross(f, u); a = 2 * np.pi * np.arange(8) / 8; R = [at + f * z * r + (np.outer(np.cos(a), u) + np.outer(np.sin(a), w)) * q * r for z, q in ((-.6, .8), (0, 1), (.62, .78), (.96, .28))]; b.loft(R, bone, name, lambda P, i, k, uu, v: (.5 + (P - at) @ u / r / 2.05, .5 - (P - at) @ w / r / 2.05), caps=(None, (name, .02)))
# ---------------------------------------------------------------- what can be said, and what it is unless said
D = dict(s=1., leg=21., torso=17., head=15., hw=5.4, hd=11.5, jaw=.8, chin=1., stoop=0., shw=8., hip=7.4, waist=7., belly=0., bust=0., chest=6.4, neck=2.4, arm=1.7, limb=1.,
    skin='#e0a878', skintex='skin', ears='hylian', nose=('mid', 1.), eye=('mid', '#4a6a9a', 1.), brow=('flat', None, 1.), mouth='smile', marks=(), teeth=False,
    hair=('crop', '#6a4020'), beard=None, hat=None, wear=('robe', '#446688'), layers=(), sleeve=('long', None), cuff=None, legs='#5a4630', shoes='#4a2c18', gloves=None, extra=(), R=('down', None), L=('down', None), back=None, mood='calm', seed=1, face=None, snout=None, balls=None)
def paint_face(o):
    p = Pic(64, 64, seed=o['seed'], wrap=''); x, y = p.x, p.y; sk = hexof(o['skin']); tex = o['skintex']; fill(p, sk, tex); p.mul(1 - .34 * np.clip((abs(x - 32) - 18) / 14, 0, 1) - .16 * np.clip((y - 46) / 18, 0, 1)); dk, md = np.clip(sk * .32 + [.03, 0, 0], 0, 1), np.clip(sk * .62 + [.04, 0, 0], 0, 1); M = o['marks']
    style, iris, z = o['eye']; ey = 30; hc = o['hair'][1] if o['hair'] else '#402818'; hb = np.clip(hexof(o['brow'][1] or hc) * .75, 0, 1) if o['brow'] else None
    for m in M:
        if isinstance(m, tuple) and m[0] == 'mask': p.on(hexof(m[1]), p.soft(p.poly([(4, 20), (60, 20), (60, 38), (46, 41), (32, 37), (18, 41), (4, 38)], 1.), .4) * .9)
        if isinstance(m, tuple) and m[0] == 'badger': [p.on(hexof(m[1]), p.soft(p.poly([(32 + s_ * 6, 2), (32 + s_ * 17, 2), (32 + s_ * 19, 34), (32 + s_ * 12, 52), (32 + s_ * 6, 40)]), .6) * .95) for s_ in (-1, 1)]
        if isinstance(m, tuple) and m[0] == 'muzzle': p.on(hexof(m[1]), p.soft(p.oval(32, 52, 19, 17), 1.) * .9)
        if isinstance(m, tuple) and m[0] == 'brighteyes': p.on(hexof(m[1]), p.soft(np.maximum(p.oval(20, ey, 10, 9), p.oval(44, ey, 10, 9)), .8) * .9)
    if 'blush' in M: p.on(np.clip(sk * [1.05, .62, .58], 0, 1), p.soft(np.maximum(p.oval(17, 41, 6, 4), p.oval(47, 41, 6, 4)), 1.6) * .75)
    for s_ in (-1, 1):
        cx = 32 + s_ * 11.5; w, h = {'mid': (5.6, 3.3), 'big': (6.0, 5.2), 'narrow': (6.2, 2.1), 'sleepy': (5.6, 2.6), 'old': (5.2, 2.5), 'fierce': (6.4, 2.9), 'lash': (6.2, 4.0), 'dot': (2.6, 3.0), 'glow': (5.5, 3.4), 'closed': (6, 0), 'happy': (6, 0), 'none': (0, 0)}[style]; w, h = w * z, h * z
        if style == 'none': continue
        if style != 'dot': p.mul(1 - .30 * p.soft(p.oval(cx, ey - 1, w + 3.4, h + 3.2), 1.6))
        if h == 0: q = -1 if style == 'happy' else 1; p.on(dk, p.line([(cx - w, ey + q), (cx - w * .4, ey + q * 2.6), (cx + w * .4, ey + q * 2.6), (cx + w, ey + q)], 1.9))
        elif style == 'dot': p.on('#0a0608', p.oval(cx, ey, w, h)); p.on('#ffffff', p.oval(cx - .9, ey - 1.2, .9))
        elif style == 'glow': e = p.oval(cx, ey, w, h); p.on('#140808', p.soft(p.oval(cx, ey, w + 3, h + 3), .6)); shades(p, 1.3 - np.hypot((x - cx) / w, (y - ey) / h), iris, e); p.on('#ffffff', p.oval(cx, ey, w * .35, h * .4) * .8)
        else:
            til = s_ * (1.8 if style == 'fierce' else -1.0 if style in ('sleepy', 'old') else .4); e = p.oval(cx, ey, w, h, turn=-til * 5); p.on('#f4f0e8', e); r = min(h * 1.08, w * .62); shades(p, .75 - .35 * (y < ey) - np.hypot(x - cx, y - ey - .3) / r * .2 + .25 * (y - ey) / r, iris, p.oval(cx - s_ * .5, ey + .2, r * .92, r * 1.05) * e); p.on('#0a0810', p.oval(cx - s_ * .5, ey + .2, r * .46, r * .55) * e); p.on('#ffffff', p.oval(cx - s_ * .5 - 1.1, ey - r * .42, .95) * e); p.mul(1 - .35 * e * np.clip(1 - (y - ey + h) / 2.2, 0, 1))
            lid = [(cx - s_ * w, ey + 1.2 * (1 if s_ > 0 else 1)), (cx - s_ * w * .5, ey - h * .8 + (1.2 if style == 'fierce' else 0)), (cx + s_ * w * .35, ey - h - (.3 if style != 'sleepy' else -.8)), (cx + s_ * (w + .8), ey - .4 - til * s_ * .4)]; p.on(dk * .6, p.line(lid, 2.0 if style in ('lash', 'big') else 1.6)); p.on(md, p.line([(cx - s_ * w * .6, ey + h + .5), (cx + s_ * w * .6, ey + h + .3)], 1.) * .8)
            if style == 'lash': p.on(dk * .5, p.line([(cx + s_ * w * .8, ey - h * .5), (cx + s_ * (w + 2.8), ey - h - 1.2)], 1.3))
        if o['brow']:
            bs, _, t = o['brow']; by = ey - h - 5.4 * (1 if style != 'dot' else .9); u = lambda a, q: (cx + s_ * a, by + q); B = dict(flat=[u(-5, 1), u(0, -.4), u(6, .6)], angry=[u(-6, 3), u(0, .4), u(7, -2.2)], sad=[u(-6, -1.8), u(0, -.4), u(7, 2.2)], arch=[u(-5, 1.6), u(1, -2), u(7, 1)], bushy=[u(-6, 1.4), u(0, -1.4), u(8, 1.8)])[bs]; p.on(hb * .55, p.line([(a, q + .7) for a, q in B], (4.4 if bs == 'bushy' else 2.2) * t)); p.on(np.minimum(hb * 1.3, 1), p.line(B, (3.4 if bs == 'bushy' else 1.4) * t))
        if 'wrinkles' in M: p.on(md, p.line([(cx - 4, ey + h + 3), (cx + s_ * 1, ey + h + 4.4), (cx + 5, ey + h + 2.8)], 1.) * .8); p.on(md, p.line([(32 + s_ * 6.5, 38), (32 + s_ * 11.5, 44), (32 + s_ * 12.5, 50)], 1.3) * .8)
        if 'crow' in M or 'wrinkles' in M: p.on(md, p.line([(cx + s_ * 8, ey), (cx + s_ * 12, ey - 2)], .9) * .7); p.on(md, p.line([(cx + s_ * 8, ey + 1.6), (cx + s_ * 12, ey + 3)], .9) * .7)
        if 'freckles' in M: [p.on(md, p.oval(32 + s_ * a, 38 + q, .8) * .85) for a, q in ((8, 0), (11, 2.2), (14, .2), (9.5, 4), (16.5, 2.8))]
    if 'wrinkles' in M: [p.on(md, p.line([(20, q + .8), (28, q), (36, q), (44, q + .8)], 1.) * .55) for q in (13, 16.6)]
    if 'stubble' in M: p.on(np.clip(hexof(hc) * .5 + sk * .3, 0, 1), p.soft(p.poly([(6, 42), (20, 44), (32, 42), (44, 44), (58, 42), (54, 64), (10, 64)], 2), 1.5) * (.45 + .14 * p.noise(.6)))
    if 'scar' in M: p.on('#f0b8a0', p.line([(40, 19), (46, 30), (45, 42)], 1.6)); p.on(md, p.line([(41.4, 19), (47.4, 30), (46.4, 42)], .8))
    if 'patch' in M: p.on('#181014', p.poly([(36, 24), (53, 24), (52, 35), (44, 39), (37, 34)], .6)); p.on('#181014', p.line([(38, 25), (8, 14)], 1.5)); p.on('#181014', p.line([(52, 25), (62, 20)], 1.5)); p.on('#584048', p.line([(38, 25.6), (51, 25.6)], .9))
    for m in M:
        if isinstance(m, tuple) and m[0] == 'paint': c = hexof(m[1]); [p.on(c, p.line(l, 1.9) * .92) for s_ in (-1, 1) for l in ([(32 + s_ * 7, 38), (32 + s_ * 19, 41)], [(32 + s_ * 8, 42), (32 + s_ * 18, 46)])]; p.on(c, p.poly([(32, 10), (35.5, 16), (32, 23), (28.5, 16)]) * .92)
        if isinstance(m, tuple) and m[0] == 'tears': c = hexof(m[1]); [p.on(c, p.poly([(32 + s_ * 11.5 - 2, 35), (32 + s_ * 11.5 + 2, 35), (32 + s_ * 12, 49)]) * .9) for s_ in (-1, 1)]
        if isinstance(m, tuple) and m[0] == 'dots': c = hexof(m[1]); [p.on(c, p.oval(32 + 17 * np.sin(t), 14 - 4 * np.cos(t * .8), 1.3) * .95) for t in np.linspace(-1.2, 1.2, 7)]
    my = 50; mo = o['mouth']; lip = np.clip(sk * [.62, .30, .28], 0, 1)
    if mo == 'smile': p.on(dk, p.line([(24.5, my - 1.5), (28.5, my + .8), (35.5, my + .8), (39.5, my - 1.5)], 1.6)); p.on(md, p.line([(29, my + 3.6), (35, my + 3.6)], 1.2) * .6)
    elif mo == 'flat': p.on(dk, p.line([(25.5, my), (38.5, my)], 1.6)); p.on(md, p.line([(29, my + 3), (35, my + 3)], 1.2) * .6)
    elif mo == 'frown': p.on(dk, p.line([(24.5, my + 2), (29, my - .4), (35, my - .4), (39.5, my + 2)], 1.7))
    elif mo == 'smirk': p.on(dk, p.line([(26, my + .8), (34, my + .6), (40.5, my - 2.6)], 1.7))
    elif mo == 'lips': c = hexof(o.get('lip') or '#c04848'); p.on(c, p.poly([(25.5, my), (30, my - 2.2), (32, my - 1.3), (34, my - 2.2), (38.5, my), (35, my + 2.8), (29, my + 2.8)], .6)); p.on(dk, p.line([(26, my), (32, my + .5), (38, my)], .9)); p.on('#ffffff', p.oval(33.5, my + 1.5, 1.2, .5) * .4)
    elif mo in ('open', 'grin', 'fangs', 'buck'):
        q = p.poly([(22.5, my - 2.6), (32, my - 1), (41.5, my - 2.6), (38, my + 4.6), (32, my + 6), (26, my + 4.6)] if mo != 'open' else [(26, my - 2), (38, my - 2), (37, my + 5), (32, my + 7), (27, my + 5)], .6); p.on('#3a0c10', q); p.on('#f4ecd4', q * (y < my + (2.4 if mo == 'grin' else .6)) * (abs(x % 3.4 - 1.7) < 1.5)); p.on('#c05050', q * p.oval(32, my + 6, 5, 2.4) * .9)
        if mo == 'fangs': [p.on('#fff6dc', p.poly([(32 + s_ * 7, my - 2.4), (32 + s_ * 4, my - 2), (32 + s_ * 5.6, my + 4.4)])) for s_ in (-1, 1)]
        if mo == 'buck': p.on('#fff6dc', p.poly([(28.4, my - 1.6), (35.6, my - 1.6), (35, my + 4.4), (29, my + 4.4)], .4)); p.on(md, p.line([(32, my - 1), (32, my + 4)], .8))
    elif mo == 'o': p.on('#3a0c10', p.oval(32, my + 1, 3, 3.6)); p.on(lip, np.clip(p.oval(32, my + 1, 4, 4.6) - p.oval(32, my + 1, 2.8, 3.4), 0, 1))
    if o['face']: o['face'](p)
    return p.done()
def paint_coat(o, long_):
    p = Pic(128, 64, seed=o['seed'] + 20, wrap='x'); x, y = p.x, p.y; kind, c, *t = o['wear']; fill(p, c, t[0] if t else 'cloth'); f = p.noise(2.4, 24, .7); ax = abs(x - 64)
    for l in o['layers']:
        k, c, *a = l; C = hexof(c); q = Pic(128, 64, seed=o['seed'] + 40 + len(k)); yy = lambda v: v * 64
        def put(m, tex='cloth'): fill(q, C, tex); p.mul(1 - .42 * np.clip(p.soft(m, 1.2) * 1.6, 0, 1) * (1 - m)); p.on(q.c, m)
        if k == 'vest': w = a[0] if a else 7; put(np.clip((ax - w - y * .10) / .6, 0, 1) * (y < yy(a[1] if len(a) > 1 else .62)), a[2] if len(a) > 2 else 'leather'); p.on(np.minimum(C * 1.5 + .1, 1), (abs(ax - w - y * .10 - 1) < .5) * (y < yy(a[1] if len(a) > 1 else .62)) * .7)
        elif k == 'inner': put(p.poly([(64 - (a[0] if a else 9), -2), (64 + (a[0] if a else 9), -2), (64, yy(a[1] if len(a) > 1 else .3))], .5))
        elif k == 'apron': y0, y1 = a[:2] if len(a) > 1 else (.0, .8); m = p.poly([(55, yy(y0)), (73, yy(y0)), (78, yy(.36)), (83, yy(y1)), (45, yy(y1)), (50, yy(.36))]); put(m, 'leather' if len(a) < 3 else a[2]); p.on(np.minimum(C * 1.4 + .12, 1), np.clip(m - p.soft(m, .1) * p.poly([(56, yy(y0) + 1), (72, yy(y0) + 1), (76.6, yy(.36)), (81.6, yy(y1) - 1.4), (46.4, yy(y1) - 1.4), (51.4, yy(.36))]), 0, 1) * ((x + y) % 2.6 < 1.5) * .8)
        elif k == 'tabard': put((ax < (a[0] if a else 11)) * (y < yy(a[1] if len(a) > 1 else .85)) * 1.); p.on(np.minimum(C * 1.5 + .15, 1), (abs(ax - (a[0] if a else 11) + 1.2) < .6) * (y < yy(a[1] if len(a) > 1 else .85)))
        elif k == 'belt': yb = yy(a[0] if a else .45); m = (abs(y - yb) < 2.2) * 1.; put(m, 'leather'); p.on(np.minimum(C * 1.5, 1), (abs(y - yb + 1.6) < .5) * .8); bc = a[1] if len(a) > 1 else '#d8a840'; p.on(bc, np.clip(p.poly([(59, yb - 3.2), (69, yb - 3.2), (69, yb + 3.2), (59, yb + 3.2)]) - p.poly([(61.6, yb - 1.1), (66.4, yb - 1.1), (66.4, yb + 1.1), (61.6, yb + 1.1)]), 0, 1)) if bc else None
        elif k == 'sash': yb = yy(a[0] if a else .45); put(np.clip((4.2 - abs(y - yb - .8 * np.sin(x * .3))) / .5, 0, 1)); put(p.poly([(74, yb), (81, yb), (83, yb + 20), (75, yb + 18)]))
        elif k == 'strap': m = np.clip((2.6 - abs((x - 64) * .75 + (y - yy(.24)))) / .6, 0, 1) * (ax < 26) * (y < yy(.55)); put(m, 'leather')
        elif k == 'hem':
            hh = a[0] if a else .16; h0 = yy(1 - hh); put((y > h0) * 1.); c2 = hexof(a[1] if len(a) > 1 else '#e0b050'); pt = a[2] if len(a) > 2 else 'diamond'; mid = (h0 + 64) / 2; g = x % 8 - 4; u = y - mid; H = (64 - h0) / 2
            m = dict(diamond=abs(g) + abs(u) * 1.2 < H * .55, zig=abs(u - (abs(g) - 2) * 1.1) < 1.1, dots=np.hypot(g, u) < 1.7, cross=(abs(g) < .9) & (abs(u) < 2.8) | (abs(u) < .9) & (abs(g) < 2.6), wave=abs(u - 1.8 * np.sin(x * np.pi / 8)) < .9, plain=np.zeros(x.shape, bool))[pt]; p.on(c2, m * (y > h0)); p.on(c2, (abs(y - h0) < .7) * 1.)
        elif k == 'stripes': w = a[0] if a else 8; d = x if (a[1] if len(a) > 1 else 'v') == 'v' else y; put(np.clip((w * .25 - abs(d % w - w / 2)) / .4 + .5, 0, 1) * (y < yy(a[2] if len(a) > 2 else 1)))
        elif k == 'checks': w = a[0] if a else 8; p.on(C, (((x // w) + (y // w)) % 2 == 0) * .85); p.mul(1 + .1 * f)
        elif k == 'buttons': [p.on(C, p.oval(64 + (a[1] if len(a) > 1 else 0) * s_, yy(v), 1.7)) for v in np.linspace(.08, a[0] if a else .42, 4) for s_ in ((-1, 1) if len(a) > 1 else (0,))]
        elif k == 'lace': [p.on(C, p.line([(60, yy(v)), (68, yy(v + .06))], 1.)) or p.on(C, p.line([(68, yy(v)), (60, yy(v + .06))], 1.)) for v in np.arange(.06, a[0] if a else .4, .08)]
        elif k == 'patch': [put(p.poly([(X, Y), (X + 8, Y + .8), (X + 7.4, Y + 8), (X - .6, Y + 7)]), 'leather') or p.on('#e8d8b0', np.clip(p.poly([(X - .5, Y - .5), (X + 8.5, Y + .3), (X + 8, Y + 8.6), (X - 1.1, Y + 7.6)]) - p.poly([(X + .3, Y + .3), (X + 7.7, Y + 1.1), (X + 7.1, Y + 7.7), (X - .3, Y + 6.7)]), 0, 1) * ((x + y) % 2.4 < 1.1)) for X, Y in (a[0] if a else ((40, 34), (76, 44), (22, 40), (100, 26)))]
        elif k == 'plate': m = (y < yy(a[0] if a else .5)) * 1.; put(m, 'metal'); [p.on(C * .3, (abs(y - yy(v)) < .7) * .8) or p.on(np.minimum(C * 1.6 + .2, 1), (abs(y - yy(v) - 1.1) < .5) * .6) for v in (.17, .33, a[0] if a else .5)]; p.on(np.minimum(C * 1.5 + .2, 1), p.line([(64, 0), (64, yy(.33))], 1.) * .6)
        elif k == 'fur': put(np.clip((yy((a[0] / 64 if a[0] > 1 else a[0]) if a else .14) + 1.8 * p.noise(.8) - y) / .8, 0, 1), 'fur')
        elif k == 'skinfront': put(p.poly([(64 - a[0], -2), (64 + a[0], -2), (64 + a[0] * .7, yy(a[1])), (64 - a[0] * .7, yy(a[1]))], .6), 'skin')
        elif k == 'emblem':
            cy = yy(a[1] if len(a) > 1 else .24); e = a[0]; z = a[2] if len(a) > 2 else 6
            m = dict(sun=lambda: np.maximum(p.oval(64, cy, z * .55), np.clip(np.cos(np.arctan2(y - cy, x - 64) * 8) * 2, 0, 1) * p.oval(64, cy, z) * (np.hypot(x - 64, y - cy) > z * .65)), moon=lambda: np.clip(p.oval(64, cy, z) - p.oval(64 + z * .45, cy - z * .15, z * .8), 0, 1), drop=lambda: np.maximum(p.oval(64, cy + z * .3, z * .62), p.poly([(64 - z * .55, cy + z * .1), (64, cy - z), (64 + z * .55, cy + z * .1)])), eye=lambda: np.clip(p.oval(64, cy, z * 1.2, z * .7) - p.oval(64, cy, z * .9, z * .48), 0, 1) + p.oval(64, cy, z * .32), star=lambda: p.poly([(64 + z * (1 if i % 2 == 0 else .42) * np.sin(i * np.pi / 5), cy - z * (1 if i % 2 == 0 else .42) * np.cos(i * np.pi / 5)) for i in range(10)]), leaf=lambda: np.clip(p.poly([(64, cy - z), (64 + z * .7, cy - z * .1), (64, cy + z), (64 - z * .7, cy - z * .1)]) - p.line([(64, cy - z * .5), (64, cy + z)], .9), 0, 1), cross=lambda: np.maximum(p.line([(64, cy - z), (64, cy + z)], z * .4), p.line([(64 - z * .8, cy - z * .2), (64 + z * .8, cy - z * .2)], z * .4)), spiral=lambda: np.clip(1 - abs(np.mod(np.hypot(x - 64, y - cy) - np.arctan2(y - cy, x - 64) * .55, 3.45) - 1.7) / 1.0, 0, 1) * p.oval(64, cy, z) * 1.6)[e](); p.on(C, np.clip(m, 0, 1))
    p.mul(1 + .06 * f); b = p.done(); return b
