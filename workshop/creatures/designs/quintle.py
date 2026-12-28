from body import *; from paint import *
TILT = -16
def iron(w, h, seed, rust=.5, wrap='xy'):
    p = Pic(w, h, seed=seed, wrap=wrap); g = p.noise(3) * .10 + p.noise(.9) * .07 + p.noise(.5, 4) * .05; p.ramp(.50 + g, '#0c0e14', '#2e3440', '#5c6674', '#a4b0b8'); p.relief(p.noise(1.0), .10); m = np.clip(p.noise(2.6) + .4 * p.noise(.7) - 1.1 + rust, 0, 1); p.on('#7a3c14', m * .8); p.on('#b86a24', np.clip(p.noise(1.1) - .9, 0, 1) * m); return p
def make():
    b = Body('Quintle'); b.crease = 50
    for n, u, p in (('root', None, (0, 0, 0)), ('body', 'root', (0, 12, 0)), ('shell', 'body', (0, 16, -6)), ('ring', 'shell', (0, 56, -17)), ('jaw', 'body', (0, 9, 24))): b.bone(n, u, p)
    for q, x in (('L', 1), ('R', -1)):
        b.bone('eye' + q, 'body', (x * 5, 16, 24)); b.bone('arm' + q, 'body', (x * 14, 11, 20)); b.bone('palm' + q, 'arm' + q, (x * 27, 13, 31)); b.bone('nip' + q, 'palm' + q, (x * 27, 14, 41) if x > 0 else (x * 25, 12, 38))
        for i, z in enumerate((12, 0, -12)): b.bone(f'leg{i}{q}', 'body', (x * 16, 12, z)); b.bone(f'shin{i}{q}', f'leg{i}{q}', (x * (33 - i), 21 - i, z * 1.5 + 1))
    p = iron(32, 32, 3); b.pic('iron', p.done())
    # the weight's front: a panel cast into it, with its number
    p = iron(64, 64, 5, .35, ''); fr = p.poly([(8, 10), (56, 10), (58, 56), (6, 56)]) - p.poly([(12, 14), (52, 14), (53.5, 52), (10.5, 52)]); z = p.soft(fr, .5); p.mul(1 + .22 * fr)
    num = np.maximum.reduce([p.line([(32, 17), (32, 46)], 3.2), p.line([(18, 22), (32, 20), (46, 22)], 3), p.line([(24, 47), (40, 47)], 3.2), p.oval(32, 18, 3), *[q for x in (18.5, 45.5) for q in (p.line([(x, 22), (x - 4.5, 34)], 1.5), p.line([(x, 22), (x + 4.5, 34)], 1.5), p.poly([(x - 6, 34), (x + 6, 34), (x + 3, 39), (x - 3, 39)]))]]); z = z + p.soft(num, .5) * 1.1; p.on('#a87a30', num * .85); p.relief(z, .75); p.on('#7a3810', np.clip(p.soft((abs(p.y - 57) < 1.5) * 1., (2, 3)) * 1.2 + (p.noise(.8, 7) - .9) * .5 * (p.y > 18), 0, .7) * (1 - num * .6)); p.mul(1 - .35 * np.clip(p.y / 64 - .55, 0, 1)); b.pic('plate', p.done(), 'clamp')
    # the crab's shell: streaks from dark red to orange, pale where it bends
    def crab(w, h, seed, tip=False):
        p = Pic(w, h, seed=seed); v = p.noise(.8, 5, 1.) * .15 + p.noise(3) * .12; y = p.y / h; p.ramp(.50 + v + (.22 * np.cos(y * 2 * np.pi) if not tip else .30 - .5 * y), '#2a0408', '#8a1c0c', '#d8541c', '#f6a050', '#ffe0a8'); sp = np.clip(p.noise(.75) - 1.35, 0, 1) * 1.3; p.on('#ffe8b8', np.clip(sp, 0, .8)); p.relief(p.noise(.8), .10)
        if tip: p.on('#180a10', np.clip((y - .72) * 5 + .25 * p.noise(1.2), 0, 1))
        return p
    b.pic('crab', crab(32, 32, 2).done()); b.pic('claw', crab(32, 32, 9, True).done()); p = Pic(16, 32, seed=4); p.ramp(.6 + .15 * p.noise(2) - .35 * np.exp(-((p.y % 8 - 7) / 1.) ** 2), '#5a2a18', '#c08058', '#f4dcae'); b.pic('under', p.done())
    # its face: mouth plates, bristles, dark under the rim
    p = Pic(32, 32, seed=6, wrap=''); p.ramp(.30 + .5 * p.y / 32 + .12 * p.noise(1, 4), '#200408', '#7a180c', '#d8541c', '#f2a860'); m = np.maximum(p.poly([(9, 17), (16, 20), (23, 17), (21, 31), (11, 31)]), 0); p.on('#1a0406', m); 
    for x, t in ((12.6, 1), (19.4, -1)): p.on('#f0cc90', p.poly([(x - 2.4, 17.5), (x + 2.4, 18.5), (x + 1.8 + t * .4, 27), (x + t * 1.6, 30), (x - 2, 26)])); p.on('#a85c30', p.line([(x - t * .5, 19), (x + t * .6, 28)], .8) * .8)
    p.on('#ffd08c', p.line([(4, 12), (16, 15), (28, 12)], 1.4) * .8); b.pic('face', p.done(), 'clamp')
    p = Pic(16, 16, '#f0a020', seed=1, wrap=''); d = np.hypot(p.x - 8, p.y - 8) / 8; p.ramp(1 - d, '#701000', '#e85808', '#ffd040', '#ffffa0'); p.on('#100404', p.oval(8, 8, 1.7, 5.4)); p.on('#ffffff', p.oval(5.6, 5, 1.3)); b.pic('eye', p.done(), 'clamp')
    # the iron weight, tipped back on its shoulders
    c = V(0, 16, -6); Rm = rot(TILT); n = 8
    def sq(y, w, d, ch): q = np.array([[w - ch, d], [w, d - ch], [w, -d + ch], [w - ch, -d], [-w + ch, -d], [-w, -d + ch], [-w, d - ch], [-w + ch, d]], float); return (np.stack([q[:, 0], np.full(8, y - 16), q[:, 1]], -1)) @ Rm.T + c
    R = [sq(7, 24, 22, 6), sq(10, 27, 25, 7), sq(16, 27, 25, 7), sq(18, 24.5, 22.5, 6.5), sq(45, 18, 16.5, 5), sq(47, 19.5, 18, 5.5), sq(51, 19.5, 18, 5.5), sq(54, 14, 13, 4)]
    def uv(P, i, k, u, v): return [(k * .5, .1 * i), ((k % 2), 1 - (i - 3))][0]
    b.loft(R, 'shell', lambda i, k: None if (i == 3 and k == 7) else 'iron', lambda P, i, k, u, v: (k * .5, i * .22 if i <= 3 else .66 + (i - 3) * .3), caps=('wick', 'iron'), tint=[.4, .8, .9, .55, 1, 1, 1, 1]); f = [R[3][7], R[3][0], R[4][0], R[4][7]]; b.quad(b.corners(f, 'shell', [[.6] * 3, [.6] * 3, [1] * 3, [1] * 3]), ((0, 1), (1, 1), (1, 0), (0, 0)), 'plate'); b.pic('wick', np.full((8, 8, 3), .06))
    T = lambda P: (np.asarray(P, float) - [0, 16, -6]) @ Rm.T + c
    b.tube(T([(-7, 53, -6), (-7, 58, -6)]), [(2.4, 3), (2.2, 2.6)], 'shell', 'iron', 4, phase=.5, caps=(None, 'iron')); b.tube(T([(7, 53, -6), (7, 58, -6)]), [(2.4, 3), (2.2, 2.6)], 'shell', 'iron', 4, phase=.5, caps=(None, 'iron')); b.at['ring'] = T((0, 57, -6))
    an = np.radians(np.linspace(-20, 200, 8)); b.tube(T([(9.5 * np.cos(q), 58 + 11 * np.sin(q), -6) for q in an]), 1.9, 'ring', 'iron', 5, up=T((0, 16, -5)) - T((0, 16, -6)), uv=(1, 3), tint=1.); b.tube(T([(-10, 56.5, -6), (10, 56.5, -6)]), 1.5, 'ring', 'iron', 5, up=(0, 1, 0), caps=('iron', 'iron'))
    # the soft body under it, and the head
    b.tube([(0, 11, -20), (0, 11, -14), (0, 12, 0), (0, 12, 14), (0, 12, 24), (0, 11, 29)], [(6, 4), (15, 7), (19, 8.5), (18, 8.5), (12.5, 7), (8, 4)], 'body', 'crab', 8, up=(0, 1, 0), phase=.5, uv=(2, 2), caps=('crab', None), tint=[.5, .5, .55, .7, 1, 1]); fw = [(-12.5, 17, 24.5), (0, 19.5, 26.5), (12.5, 17, 24.5), (9.5, 5, 26), (0, 3.5, 28), (-9.5, 5, 26)]; mid = (0, 12, 31.5); i = b.corners(fw + [mid], 'body'); 
    for k in range(6): q = [i[(k + 1) % 6], i[k], i[6]]; b.tri(q, [(.5 + b.P[z][0] / 26, (20 - b.P[z][1]) / 17) for z in q], 'face', 5)
    # antennae
    for x in (-1, 1): b.tube([(x * 2, 15, 29), (x * 9, 24, 40), (x * 20, 23, 48)], [.8, .5, .1], 'body', 'claw', 3, uv=(1, .6))
    def side(b):
        b.tube([(4.4, 15, 24), (5.6, 20, 26), (6.6, 25, 28)], [1.9, 1.3, 1.7], ['body', 'eyeL', 'eyeL'], 'crab', 5, uv=(1, .5)); e = V(6.8, 27, 28.6); fwd = V(.25, .1, 1) / np.linalg.norm((.25, .1, 1)); b.tube([e - fwd * 3.2, e - fwd * 1.5, e + fwd * 1.2, e + fwd * 3], [.3, 3.0, 3.1, .9], 'eyeL', 'eye', 7, up=(0, 1, 0), uv=lambda P, i, k, u, v: (.5 + (P[0] - e[0]) / 6.6, .5 - (P[1] - e[1]) / 6.6), caps=(None, None)); q = b.corners([e + fwd * 3 + V(np.cos(t), np.sin(t), 0) * .9 for t in np.radians((0, 120, 240))], 'eyeL'); b.tri(q, ((.6, .5), (.4, .35), (.4, .65)), 'eye')
        for j, z in enumerate((12, 0, -12)):
            k = 1 - .06 * j; K_ = (33 - j, 21 - j, z * 1.5 + 1); F_ = ((47 - 2 * j), 0, z * 2.1 + 2); b.tube([(13, 11, z), (17, 13, z * 1.05), (27 * k, 19.5, z * 1.35), K_], [2.6, 3.2, 3.6, 2.6], ['body', f'leg{j}L', f'leg{j}L', f'leg{j}L'], 'crab', 5, up=(0, 1, 0), uv=(1, 1), tint=[.5, .8, 1, 1]); K_ = V(*K_); F_ = V(*F_); b.tube([K_ + V(-1, 0, 0), K_ * .72 + F_ * .28 + V(3, 1, 0), K_ * .3 + F_ * .7 + V(2, 0, 0), F_], [2.3, 3.1, 2.0, .1], f'shin{j}L', 'claw', 5, up=(1, 1, 0), uv=(1, 1))
    b.mirrored(side)
    # one claw to hit with, one to eat with
    def claw(x, q, s):
        w = V(x * 27, 13, 31); g = lambda p: w + V(p[0] * x, p[1], p[2]) * s
        b.tube([(x * 12, 10.5, 18), (x * 17, 12, 22), (x * 24, 13.5, 26), tuple(w)], [3, 3.8 * s ** .5, 4.4 * s ** .5, 3.4 * s], ['body', 'arm' + q, 'arm' + q, 'arm' + q], 'crab', 6, up=(0, 1, 0), uv=(1, 1), tint=[.5, .8, 1, 1])
        b.tube([g((0, 0, -1)), g((1, 0, 3)), g((1.5, .5, 9)), g((1, 0, 15)), g((.4, -2.2, 21)), g((-1.4, -1.6, 28.5))], [(3, 2.6), (6.2, 5), (7.6, 6), (6.2, 4.6), (3.3, 2.5), (.2, .2)], 'palm' + q, 'claw', 7, up=(.35 * x, 1, 0), uv=(1, 1)); b.at['nip' + q] = g((0, 4, 12)); b.tube([g((0, 3.6, 10)), g((.4, 6.2, 14)), g((.2, 6.6, 20)), g((-1.2, 2.6, 27.5))], [(3.2, 2.0), (3.7, 2.8), (2.7, 2.2), (.2, .2)], 'nip' + q, 'claw', 6, up=(.35 * x, 1, 0), uv=(1, 1))
        for z, h in ((15.5, 2.2), (19, 2.0), (22.5, 1.4)): b.tube([g((.6, 1.5 - (z - 15) * .30, z)), g((.4, 3.8 - (z - 15) * .30, z + .6))], [1.3, .1], 'palm' + q, 'under', 4, up=(0, 0, 1))
    claw(1, 'L', 2.0); claw(-1, 'R', .95)
    w = lambda t, k=1, p=0: np.sin(2 * np.pi * (t * k + p))
    def legs(t, a, d):
        o = {}
        for q, x, h in (('L', 1, 0), ('R', -1, .5)):
            for i in range(3): f = h + i * .5; o[f'leg{i}{q}'] = (0, -a * x * w(t, 1, f), d * x * max(0, w(t, 1, f + .25))); o[f'shin{i}{q}'] = (0, 0, -.5 * d * x * max(0, w(t, 1, f + .25)))
        return o
    b.anims['idle'] = (48, lambda t: ({'body': (1.5 * w(t), 0, 0), 'shell': (1.5 * w(t, 1, .1), 0, 1.5 * w(t)), 'ring': (4 * w(t), 0, 0), 'eyeL': (6 * w(t, 2), 0, 8 * w(t)), 'eyeR': (6 * w(t, 2, .3), 0, 8 * w(t, 1, .2)), 'armL': (-4 + 4 * w(t), -8, 0), 'nipL': (-14 - 10 * w(t, 2), 0, 0), 'armR': (5 * w(t, 1, .4), 14, 0), 'nipR': (-12 - 12 * w(t, 4), 0, 0)}, (0, .6 * w(t), 0)))
    b.anims['walk'] = (16, lambda t: ({**legs(t, 20, 26), 'body': (2, 0, 4 * w(t)), 'shell': (3 * w(t, 2), 4 * w(t), 5 * w(t, 1, .2)), 'ring': (20 * w(t, 2, .1), 0, 0), 'eyeL': (-14, 0, 6 * w(t)), 'eyeR': (-14, 0, 6 * w(t)), 'armL': (-10, -10 + 5 * w(t), 0), 'nipL': (-16, 0, 0), 'armR': (-6, 10 + 5 * w(t), 0), 'nipR': (-14, 0, 0)}, (0, 1.4 * abs(w(t)), 0)))
    def slam(t): k = np.interp(t, [0, .4, .52, .72, 1], [0, 1, -.45, -.45, 0]); u = max(k, 0); d = max(-k, 0) / .45; return {'body': (-13 * u + 9 * d, 8 * u, 5 * u), 'armL': (-52 * u + 13 * d, -16 * d, 0), 'palmL': (-24 * u + 6 * d, 0, 0), 'nipL': (-38 * u, 0, 0), 'armR': (0, 26 * u, 0), 'shell': (-6 * u + 5 * d, 0, 0), 'ring': (30 * d, 0, 0), 'eyeL': (-10 * u + 20 * d, 0, 0), 'eyeR': (-10 * u + 20 * d, 0, 0)}, (0, 3 * u - 2 * d, 7 * d)
    b.anims['strike'] = (28, slam)
    def hide(t): k = np.interp(t, [0, .25, .75, 1], [0, 1, 1, 0]); o = {'armL': (0, -50 * k, 0), 'palmL': (0, -50 * k, 0), 'armR': (0, 60 * k, 0), 'palmR': (0, 60 * k, 0), 'eyeL': (70 * k, 0, 0), 'eyeR': (70 * k, 0, 0), 'shell': (16 * k, 0, 0)}; o.update({f'leg{i}{q}': (0, 0, x * 40 * k) for i in range(3) for q, x in (('L', 1), ('R', -1))}); o.update({f'shin{i}{q}': (0, 0, -x * 95 * k) for i in range(3) for q, x in (('L', 1), ('R', -1))}); return o, (0, -7 * k, 0)
    b.anims['hide'] = (40, hide); return b.finish()
