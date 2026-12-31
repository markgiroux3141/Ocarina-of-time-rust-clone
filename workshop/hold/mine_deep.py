"""The deep. They followed the violet seam down until it opened: a stone as large as a house, hollow, and full of crystal. They broke one side in, and nobody has struck a blow
since. Inside, in the middle, is a place where something can lie (backlog, H9)."""
from mines import *
STONE = ('dug', dict(tone=(.98, .92, 1.03), gem=.8)); GR = ('grit', dict(tone=(.98, .92, 1.02), glints=2.5))
def fill(b, s):
    x, z = G.DEEP_AT; n = 20; y, top = G.DEEP, G.DEEP_TOP; L = G.deep_loop(); k = G.CAGE + 6; H = (G.PIT[0] - k, G.PIT[1] - k, G.PIT[0] + k, G.PIT[1] + k)
    walls(b, L, y, top, (), (), STONE, low=24., high=110., step=110, seed=1971); lid(b, L, top, 230., 90., (H,), STONE, 110., seed=1972); ground(b, x - G.DEEP_R, z - G.DEEP_R, x + G.DEEP_R, z + G.DEEP_R, y, GR, .95)
    b.frame((G.PIT[0], top, G.PIT[1])); [b.beam((-k - 22, 4, e * (k + 9)), (k + 22, 4, e * (k + 9)), 26, 34, (0, 1, 0), OLD, end=OLD, **K) for e in (-1, 1)]; [b.beam((e * (k + 9), 4, -k - 22), (e * (k + 9), 4, k + 22), 26, 34, (0, 1, 0), OLD, end=OLD, **K) for e in (-1, 1)]; [chain(b, (e * (k + 9), -10, c * (k + 9)), (e * (k + 9), y - top + 30, c * (k + 9)), 9) for e in (-1, 1) for c in (-1, 1)]
    b.frame((G.PIT[0], y, G.PIT[1])); [b.beam((e * (k + 9), 34, c * (k + 9)), (e * (k + 9), -4, c * (k + 9)), 26, 26, (0, 0, 1), CAP, end=CAP, **K) for e in (-1, 1) for c in (-1, 1)]; b.frame()
    cx, cz = x, z + 60; r = np.random.default_rng(8)
    # the stone: its shell, broken open to the north, and what lines it
    A = np.radians(G.OPEN); a0, a1 = A, 2 * np.pi - A; rim = lambda a: 205 + 34 * np.sin(2 * a + .6) + 26 * np.sin(5 * a) + 12 * np.sin(11 * a) - 70 * np.exp(-((np.minimum(np.abs(a - a0), np.abs(a - a1))) / .22) ** 2); R0, R1 = G.SHELL
    pt = lambda a, q, yy: np.stack([cx + np.sin(a) * q, y + yy, cz - np.cos(a) * q], -1); prof = lambda yy: 1 - .24 * np.clip(yy / 205, 0, 1.3) ** 2
    U = np.linspace(0, 1, 35); V = np.linspace(0, 1, 6); da = a1 - a0
    b.add(Chart(lambda u, v: (lambda a: (lambda yy: pt(a, R0 * prof(yy) + 7 * noise(pt(a, R0, yy), 60, 3, 1981), yy))(rim(a) * (1 - v)))(a1 - da * u), (R0 * da, 215), ('dug', dict(tone=(.80, .78, .92), gem=.55)), U, V, wear=0, dens=1.))          # outside
    b.add(Chart(lambda u, v: (lambda a: (lambda yy: pt(a, R1 * prof(yy), yy))(rim(a) * (1 - v)))(a0 + da * u), (R1 * da, 215), 'lining', U, V, wear=0, dens=1.))          # inside
    b.add(Chart(lambda u, v: (lambda a: (lambda q: pt(a, q, rim(a)))((R1 + (R0 - R1) * (1 - v)) * prof(rim(a)) + 7 * (1 - v) * noise(pt(a, R0, rim(a)), 60, 3, 1981)))(a0 + da * u), (R0 * da, R0 - R1), 'lining', U, (0, 1), wear=0, dens=1.2, two=True))
    for a, e in ((a0, 1), (a1, -1)): f = lambda u, v, a=a, e=e: (lambda yy: (lambda q: pt(a + 0 * u, q, yy))((R1 + (R0 - R1) * (u if e < 0 else 1 - u)) * prof(yy)))(rim(np.array(a)) * (1 - v)); b.add(Chart(f, (R0 - R1, 150), 'lining', (0, 1), V, wear=0, dens=1.2, two=True))
    for i in range(64):          # they point at the middle, all of them
        a = r.uniform(a0 + .10, a1 - .10); yy = r.uniform(4, 170); yy = min(yy, float(rim(np.array(a))) - 32); q = R1 * float(prof(np.array(yy))); p = pt(np.array(a), q + 2, yy); d = v3(cx, y + yy + r.uniform(20, 120), cz) - p; l = r.uniform(26, 62) * (1.15 if yy > 60 else .8); gem(b, p, l, l * r.uniform(.13, .20), d / np.linalg.norm(d) + r.normal(0, .22, 3))
    for a, e in ((a0, 1), (a1, -1)):          # and out of what broke
        for i in range(7): yy = 8 + i * 17 + r.uniform(-5, 5); q = (R1 + (R0 - R1) * r.uniform(.2, .8)) * float(prof(np.array(yy))); yy < float(rim(np.array(a))) - 12 and gem(b, pt(np.array(a), q, yy) + v3(np.cos(a), 0, np.sin(a)) * e * 3, r.uniform(20, 44), r.uniform(6, 10), v3(-np.cos(a) * e, r.uniform(.0, .5), -np.sin(a) * e) + r.normal(0, .3, 3))
    b.turned([(.1, y + 26), (32, y + 26), (40, y + 20), (46, y - 3)], 'lining', 9, (cx, cz), wear=0, dens=1.2)          # where something can lie
    for i in range(7): a = i * .9 + .4; gem(b, (cx + np.sin(a) * 43, y - 4, cz + np.cos(a) * 43), r.uniform(22, 44), r.uniform(5, 8), (np.sin(a) * .7, 1, np.cos(a) * .7))
    b.lamp((cx, y + 150, cz), (.70, .42, 1.), 330, 2.0, False); b.lamp((cx, y + 60, cz - 120), VIOLET, 230, 1.1, False)
    for i in range(18): a = r.choice([-1, 1]) * r.uniform(.0, .8); q = r.uniform(300, 460); w = r.uniform(8, 26); p = (cx + np.sin(a) * q, cz - np.cos(a) * q); abs(p[0] - cx) > 60 and b.turned([(.1, y + w * .9), (w * .7, y + w * .7), (w, y + w * .2), (w * .85, y - 4)], ('dug', dict(gem=1.)), 7, p, wob=lambda t, v, i=i: 1 + .2 * np.sin(2 * t + i), wear=0, dens=1.)          # what they broke out of it
    for i, a in enumerate(G.ROUND_IT):          # six more, whole, as tall as trees
        p = (cx + 420 * np.sin(a), y, cz - 420 * np.cos(a)); h = 300 + 60 * np.sin(3 * i); gem(b, (p[0], y - 10, p[2]), h, 38, (.05 * np.sin(5 * i), 1, .05 * np.cos(7 * i))); [gem(b, (p[0] + 34 * np.sin(t), y - 8, p[2] + 34 * np.cos(t)), h * r.uniform(.24, .5), 15, (np.sin(t) * .45, 1, np.cos(t) * .45)) for t in np.arange(4) * 1.57 + i]; b.turned([(.1, y + 12), (52, y + 9), (72, y - 4)], ('dug', dict(gem=1.)), 11, (p[0], p[2]), wear=0, dens=.9); b.lamp((p[0], y + 170, p[2]), VIOLET, 300, 1.35, False); [b.lamp((p[0] + 78 * np.sin(t), y + 60, p[2] + 78 * np.cos(t)), VIOLET, 150, .6, False) for t in (.3, 2.4, 4.5)]
    for e, a, yy, q, i in ((2, 100, 160, 2.2, 1), (6, 100, 230, 2., 2), (11, 100, 130, 2.3, 3), (14, 110, 260, 2., 4), (17, 90, 190, 2.2, 5), (9, 60, 300, 2.4, 6)): ledgeframe(b, L, e, a, y + yy); p, m = b.w((0, 0, 8)), b.M @ v3(0, 0, 1); growth(b, p, m, q, i, (240, 1.8))
    # and what's theirs: two lamps nobody has fetched, a barrow, picks thrown down
    post(b, G.PIT[0] - 190, G.PIT[1] + 40, y, 165, 180, (420, 3.2)); post(b, G.PIT[0] + 190, G.PIT[1] + 40, y, 165, 0, (420, 3.2)); tower(b, x - 470, z + 330, 80, 2, y, seed=4); tower(b, x + 490, z + 250, 80, 3, y, 170, 200, 5); [b.box(px - w - 14, y, pz - w - 14, px + w + 14, y + 160, pz + w + 14, 'wood') for px, pz, w in ((x - 470, z + 330, 80), (x + 490, z + 250, 80))]
    b.frame((x + 250, y, z - 330)); prop(b, 'barrow', (0, 0, 0), 200, 1.6); b.box(-28, 0, -28, 28, 40, 28); b.frame()
    for px, pz, a in ((cx - 90, cz - 330, .6), (cx + 120, cz - 370, 2.2), (cx - 190, cz - 350, 1.4)): d = v3(np.sin(a), 0, np.cos(a)); p = v3(px, y + 4, pz); b.beam(p - d * 34, p + d * 34, 5, 5, (0, 1, 0), **OLDW); u = np.cross(d, (0, 1, 0)); b.beam(p + d * 34 - u * 21, p + d * 34 + u * 21, 7, 8, (0, 1, 0), IRON, end=IRON, **K)
    s.mist([(cx, y + 170, cz), (cx - 300, y + 160, cz + 200), (cx + 320, y + 160, cz + 140), (G.PIT[0], top + 60, G.PIT[1])], [330, 300, 300, 200], (.55, .32, .95), .20, .7)
@paints.skin(2)
def lining(q, **_):
    """the inside of such a stone: small crystal, close together, each with a light of its own"""
    D, i, o = land.cells(q.P, 19., 1991, .9); D2, j, _o = land.cells(q.P, 60., 1992); n = q.n(50, 3, 1993); v = np.clip(.34 + .34 * (i - .5) + .42 * o[..., 1] + .12 * n, 0, 1); c = ramp(v, '#12042a', '#36166c', '#6638b8', '#a07ae8', '#e4d0ff') * (.62 + .38 * sm(.0, .10, D))[..., None]; return c, 9 * D + 3 * (i - .5) + 2.5 * o[..., 0], dict(glow=c * (.06 + .34 * (i > .86) + .14 * j)[..., None])
