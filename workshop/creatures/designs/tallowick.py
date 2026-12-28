from body import *; from paint import *
def make():
    b = Body('Tallowick'); r = np.random.default_rng(4)
    for n, u, p in (('root', None, (0, 0, 0)), ('body', 'root', (0, 6, 0)), ('head', 'body', (0, 19, 0)), ('wick', 'head', (0, 34, -1)), ('flame', 'wick', (1.5, 38.5, -1))): b.bone(n, u, p)
    for q, x in (('L', 1), ('R', -1)): b.bone('arm' + q, 'body', (x * 8.6, 17.5, 0)); b.bone('fore' + q, 'arm' + q, (x * 14, 13, 1.5)); b.bone('foot' + q, 'root', (x * 4.6, 6, 0))
    b.bone('pole', 'foreR', (-19.5, 11, 5))
    # wax, with runs down it
    p = Pic(32, 32, seed=5); run = p.noise(1.1, 9, .8); p.ramp(.54 + .13 * run + .04 * p.noise(5) - .25 * (p.y / 32 - .4), '#6e4a22', '#b98a44', '#e8cc88', '#fbf0c8'); p.relief(p.blur(run, .5), .55); b.pic('wax', p.done())
    # its face: hollow, and a fire behind it
    p = Pic(64, 64, seed=8, wrap=''); run = p.noise(2.2, 13, 1.5); p.ramp(.60 + .13 * run + .08 * p.noise(6) - .22 * (p.y / 64 - .4), '#6e4a22', '#b98a44', '#e8cc88', '#fbf0c8'); p.relief(p.blur(run, .7), .5)
    eyes = np.maximum(p.poly([(9, 27), (20, 21), (28, 31), (24, 38), (13, 37)]), p.poly([(55, 25), (44, 21), (36, 31), (41, 38), (51, 35)])); mouth = p.poly([(12, 45), (18, 48), (22, 45.5), (27, 50), (32, 46), (37, 50), (42, 45.5), (46, 48.5), (53, 44), (50, 53), (45, 51), (41, 57), (36, 52.5), (31, 58.5), (26, 53), (22, 57), (18, 51.5), (15, 53)]); h = np.maximum(eyes, mouth)
    p.mul(1 - .55 * np.clip(p.soft(h, 1.8) * 1.7, 0, 1) * (1 - h)); g = np.clip(1.15 - np.hypot(p.x - 32, (p.y - 42) * 1.1) / 27, 0, 1); p.on('#1c0600', h); p.on('#8a1c00', h * np.clip(g * 1.5, 0, 1)); p.on('#ff7a10', h * np.clip(p.soft(h, 1.5) * 2.4 - 1.15, 0, 1) * np.clip(g * 1.7, 0, 1)); p.on('#ffc040', mouth * np.clip(p.soft(mouth, 1.2) * 3 - 2.0, 0, 1) * np.clip(1.4 - abs(p.x - 32) / 13, 0, 1))
    for x in (20.5, 43.5): p.on('#ffd848', p.oval(x, 31.5, 3.0, 3.6)); p.on('#ffffe0', p.oval(x, 31, 1.3, 1.8)); 
    p.on('#fff4cc', p.line([(8, 26), (20, 19.5), (29, 30)], 1.2) * .8); p.on('#fff4cc', p.line([(56, 24), (44, 19.5), (35, 30)], 1.2) * .8); b.pic('face', p.done(), 'clamp')
    p = Pic(16, 16, '#2a1c14', seed=2); p.mul(1 + .4 * p.noise(.8, 3)); b.pic('wick', p.done())
    p = Pic(16, 32, seed=5); v = p.noise(3) * .16; p.ramp(.40 + v * .7 + .30 * np.cos((p.x / 16 - .3) * 2 * np.pi), '#1c0e04', '#5a3410', '#a06c24', '#e8bc60'); b.pic('bronze', p.done())
    p = Pic(32, 64, '#ff8010', seed=1, wrap=''); y = 1 - p.y / 64; w = np.interp(y, [0, .12, .3, .5, .75, 1], [.18, .62, .80, .60, .30, .0]); x = abs(p.x - 16 - 2.2 * np.sin(y * 7) * y * 2) / 16; d = x / (w + 1e-3); p.ramp(1.08 - d * .95 - y * .18, '#a01c00', '#f05a08', '#ffb428', '#fff6b0', '#ffffff'); p.a = (d < 1) * 1.; b.pic('flame', p.done(sharp=.2), 'clamp', True, False)
    # the stump: 10 sides, runs hang from the brim and over the skirt
    n = 10; a = 2 * np.pi * np.arange(n) / n; lump = lambda k, q: 1 + q * np.random.default_rng(k).uniform(-1, 1, n)
    def ring(y, rx, rz, k, q, z=0, drip=0): s_ = lump(k, q); return np.stack([np.sin(a) * rx * s_, np.full(n, y) + drip * np.random.default_rng(k + 50).uniform(-1, .3, n), np.cos(a) * rz * s_ + z], -1)
    R = [ring(4.5, 12.5, 11.5, 1, .16, drip=2.6), ring(7.5, 11.6, 10.5, 1, .12), ring(12, 8.8, 8.2, 2, .06), ring(18, 8.4, 7.8, 3, .05, .2), ring(20.5, 11.2, 10.6, 4, .13, .8, 2.0), ring(24.5, 11.4, 10.8, 4, .07, .8), ring(30, 9.8, 9.0, 5, .05, .2), ring(34, 7.4, 6.8, 6, .12, -.4, 1.5), ring(33.2, 3.4, 3.2, 7, .05, -.8)]
    fr = lambda i, k: 'face' if 4 <= i <= 6 and k in (0, 1, 8, 9) else 'wax'
    def uv(P, i, k, u, v): return (.5 + P[0] / 18.5, (34.5 - P[1]) / 16.) if use[0] == 'face' else (u * 2, v * 1.6)
    # (two lofts, so that each has its own way of laying the picture on)
    use = ['wax']; bo = ['body'] * 4 + ['head'] * 5; b.loft(R, bo, lambda i, k: None if fr(i, k) == 'face' else 'wax', uv, caps=(('wax', -1), ('wax', .3)), group=1, tint=[.45, .72, .8, .72, .82, 1, 1, 1, .9])
    use = ['face']; b.loft(R, bo, lambda i, k: 'face' if fr(i, k) == 'face' else None, uv, group=1, tint=1.)
    for x, z, y0, L in ((7.5, 8.5, 21, 5), (-9.8, 5, 21, 6.5), (10.5, -4, 21, 7), (-4, -9.5, 21, 6), (3, -9.8, 20.5, 4)): b.tube([(x, y0 + 2, z), (x * 1.04, y0 - L * .6, z * 1.04), (x * 1.04, y0 - L, z * 1.04)], [1.7, 1.5, .1], 'head', 'wax', 4, uv=(1, .5))
    b.tube([(0, 33, -.8), (.5, 36, -1), (1.8, 38.8, -1)], [1.2, .9, .5], 'wick', 'wick', 4)
    for q in (0, 90): t = np.radians(q); b.card((1.5, 37.5, -1), (13 * np.cos(t), 0, 13 * np.sin(t)), (0, 21, 0), 'flame', 'flame')
    def limbs(b):
        b.tube([(7.4, 18, 0), (10.5, 16.8, .4), (14, 13, 1.5), (17.2, 11.6, 3.6), (19.5, 11, 5)], [2.3, 2.1, 1.7, 2.2, 2.0], ['body', 'armL', 'armL', 'foreL', 'foreL'], 'wax', 5, up=(0, 1, 0), caps=(None, ('wax', 1.4)), uv=(1, 1))
        for dx, dz, L in ((1.6, 1.2, 5), (-.2, 2.2, 5.6), (-1.6, .8, 4.6)): b.tube([(19 + dx * .5, 11.4, 5 + dz * .5), (19.6 + dx, 10, 6.2 + dz), (19.4 + dx, 10.2 - L, 6.6 + dz)], [1.2, 1.1, .1], 'foreL', 'wax', 4, uv=(1, .5))
        b.tube([(4.4, 7, 0), (4.8, 3.2, .8), (5, 1.4, 1.8), (5, 0, 2)], [2.7, 2.7, (3.6, 5.0), (3.9, 5.4)], 'footL', 'wax', 6, up=(0, 0, 1), caps=(None, 'wax'), tint=[.5, .7, .85, .7, ])
    b.mirrored(limbs)
    # the snuffer it puts lights out with
    x, z = -19.6, 6.4; b.tube([(x, -1, z), (x, 40, z)], [.85, .85], 'pole', 'bronze', 5, up=(0, 0, 1), uv=(1, 4)); b.tube([(x, 40, z), (x, 44, z + 1.5), (x, 45.5, z + 5), (x, 44, z + 8.5), (x, 42.4, z + 9)], [.85, .8, .75, .7, .6], 'pole', 'bronze', 5, up=(1, 0, 0), uv=(1, 1)); b.tube([(x, 43, z + 9), (x, 41.4, z + 9), (x, 36, z + 9), (x, 35, z + 9)], [.5, 1.6, 3.7, 4.4], 'pole', 'bronze', 7, up=(0, 0, 1), caps=(None, ('wick', -2)), uv=(1, .5)); b.tube([(x, 33, z), (x, 32, z), (x, 31, z)], [.9, 1.7, .9], 'pole', 'bronze', 5)
    w = lambda t, k=1, p=0: np.sin(2 * np.pi * (t * k + p)); fl = lambda t: (4 * w(t, 2), 40 * t, 9 * w(t, 3, .2))
    b.anims['idle'] = (40, lambda t: ({'body': (2 * w(t), 0, 3 * w(t, 1, .1)), 'head': (3 * w(t, 1, .3), 9 * w(t), -4 * w(t, 1, .1)), 'flame': fl(t), 'armL': (0, 0, -20 + 8 * w(t, 2)), 'foreL': (0, 0, 30 * abs(w(t))), 'armR': (3 * w(t), 0, 4 * w(t))}, (0, -.5 + .5 * w(t, 2), 0)))
    b.anims['walk'] = (16, lambda t: ({'body': (8, 10 * w(t), 9 * w(t, 1, .25)), 'head': (-4, -12 * w(t), -12 * w(t, 1, .2)), 'flame': (-28 + 8 * w(t, 2), 0, 10 * w(t)), 'armL': (24 * w(t), 0, 25), 'foreL': (0, 0, 30), 'armR': (-14 * w(t), 0, 6), 'footL': (-34 * w(t), 0, 0), 'footR': (34 * w(t), 0, 0)}, (0, 2.2 * abs(w(t)), 0)))
    def hit(t): k = np.interp(t, [0, .35, .5, .7, 1], [0, -1, 1, 1, 0]); return {'body': (22 * k, -22 * k, 0), 'head': (-8 * k, 12 * k, 0), 'armR': (0, 48 * k, -8 * k), 'foreR': (0, 14 * k, 0), 'pole': (72 * k if k > 0 else 34 * k, 0, 0), 'armL': (30 * k, 0, 30), 'flame': (-30 * k, 0, 0)}, (0, 0, 6 * k)
    b.anims['strike'] = (24, hit); b.grime(lambda p: 1.); return b.finish()
