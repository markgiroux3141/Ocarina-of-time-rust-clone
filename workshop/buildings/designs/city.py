"""What stands in the middle of a town: the castle, the lord's house, the hall with the clock, the temple."""
from buildings.great import *
from buildings.designs.village import frame_wall, gable_roof
BLUE = ('shingles', dict(pal='blue', row=16., wide=12., round_=.6)); WARM = ('ashlar', dict(pal='warm', row=20., wide=40.)); PAVE = ('slabfloor', dict(pal='cream'))
def terrace(b, x0, x1, z0, z1, y, skin=CAST, top=PAVE): return block(b, x0, x1, z0, z1, 0, y, skin, top=top, sides='flr')
def stair(b, w, n, high, deep, z, x=0., skin=('ashlar', dict(pal='cream', row=40., wide=52.)), cheeks=True):
    b.frame((x, 0, 0)); steps(b, w, n, high, deep, z, *[skin[0]], **skin[1])
    if cheeks:
        for s in (-1, 1): b.beam((s * (w / 2 + 9), n * high + 10, z), (s * (w / 2 + 9), 12, z + n * deep + 6), 16, 22, (0, 1, 0), skin, end=skin, solid='wall_nograb', dens=.9); b.turned([(1, 46), (9, 42), (12, 34), (8, 26), (12, 22)], 'marble', 10, (s * (w / 2 + 9), z + n * deep + 4), pal=skin[1].get('pal', 'cream')); b.beam((s * (w / 2 + 9), 22, z + n * deep + 4), (s * (w / 2 + 9), 0, z + n * deep + 4), 24, 24, (0, 0, 1), skin, end=skin, solid='wall_nograb')
        for s in (-1, 1): x_, top_, foot_ = s * (w / 2 + 16.5), n * high + 8, 10; q = [(x_, foot_, z + n * deep), (x_, top_, z), (x_, -6, z), (x_, -6, z + n * deep)]; b.four(*[vec(*p) for p in (q if s > 0 else [q[1], q[0], q[3], q[2]])], skin, solid='wall_nograb')       # and under them it's walled up
    return b.frame()
def pennant(b, x, y, z, col='#8c2222', l=44): b.beam((x, y + 40, z), (x, y, z), 2.4, skin='iron', ends=(0, 0)); return b.patch(lambda u, v: np.stack([x + l * u, y + 38 - 16 * (v * (1 - u) + .5 * u) - 5 * u + 3 * np.sin(5 * u), z + 6 * np.sin(6 * u)], -1), (l, 16), ('cloth', dict(cols=(col, '#d8b050'), wide=8., along='v', fold=.4)), 5, 1, two=True, wear=0)
def castle():
    b = Build(201); Y = 24; H = 330; K = 262
    # the terrace, the stair and the gatehouse
    terrace(b, -170, 170, 190, 266, Y); stair(b, 190, 3, 8, 28, 266)
    block(b, -98, 98, 118, 190, 0, 226, holes=dict(f=((98 - 55, Y, 110, 160),)), top='slabstone', sides='flr'); portal_(b, (0, Y, 190), 110, 160, step=8.); band(b, -98, 98, 118, 190, 214); merlons(b, [(-98, 118), (-98, 190), (98, 190), (98, 118)], 224, closed=False)
    for s in (-1, 1): tower(b, s * 122, 176, 44, 0, 262, roof=BLUE, high=136, sides=12, wins=((s * 14, 90), (s * 14, 182))); lantern(b, (s * 74, Y + 118, 206), 4, 1.3, reach=120); b.beam((s * 74, Y + 119, 188), (s * 74, Y + 119, 208), 3, skin='iron')
    flag(b, (-0, 218, 190), 40, 34, col='#24407c') if 0 else None
    # the keep, the house on its top, and the great tower behind it
    block(b, -K, K, -200, 118, 0, H, holes=dict(f=((K - 56, Y - 1, 112, 162),)), top='slabstone'); band(b, -K, K, -200, 118, H - 20); merlons(b, [(-K, 118), (K, 118), (K, -200), (-K, -200)], H - 4)
    for x in (-62, 0, 62): lancet(b, (x, 246, 119), 0, 28, 56, glass=('stained', dict(size=9.)))
    for s in (-1, 1):
        flag(b, (s * 188, 262, 118), 40, 128, col='#24407c'); lancet(b, (s * 188, 58, 119), 0, 22, 60)
        for z in (-130, -40, 50): lancet(b, (s * (K + 1), 170, z), s * 90, 24, 78); lancet(b, (-z, 170, -201), 180, 24, 78) if s > 0 else None
    block(b, -170, 170, -160, 62, H - 4, H + 74, WARM, solid=None); [window(b, (x, H + 20, 62), 0, 30, 36, 'dark') for x in (-120, -60, 0, 60, 120)]; [window(b, (s * 170, H + 20, z), s * 90, 30, 36, 'dark') for s in (-1, 1) for z in (-100, -20)]; b.frame((0, 0, -49)); hip(b, 170, 111, H + 74, 122, BLUE[0], over=16, **BLUE[1]); b.frame()
    for x in (-112, 112): chimney(b, x, -90, H + 80, H + 226, 34, 30, 'ashlar', 'warm', 2, row=12., wide=20.)
    tower(b, 0, -168, 78, H - 10, 600, roof=BLUE, high=214, sides=16, wins=((0, 520), (45, 470), (-45, 470), (0, 440), (90, 520), (-90, 520), (180, 500)))
    for s in (-1, 1):
        tower(b, s * (K + 6), 112, 64, 0, 382, roof=BLUE, high=176, wins=((s * 12, 300), (s * 12, 200), (s * 12, 96), (s * 80, 250))); tower(b, s * K, -196, 70, 0, 452, roof=BLUE, high=196, wins=((s * 90, 360), (s * 90, 200), (0, 400), (180, 330)))
        # a wing each, with a tower at its end
        a, c = sorted((s * (K + 40), s * 486)); block(b, a, c, -86, 56, 0, 186, top='slabstone', sides='fb'); band(b, a, c, -86, 56, 170); merlons(b, [(a, 56), (c, 56)], 184, closed=False); merlons(b, [(c, -86), (a, -86)], 184, closed=False)
        for x in (356, 408): lancet(b, (s * x, 62, 57), 0, 26, 74, glass=('stained', dict(size=9.))); lancet(b, (s * x, 62, -87), 180, 26, 74)
        for x in (330, 382, 434): b.beam((s * x, 150, 58), (s * x, 0, 66), 18, 16, (0, 0, 1), CAST, end=CAST, taper=1.3, dens=.8)
        tower(b, s * 494, -14, 58, 0, 244, roof=BLUE, high=150, wins=((s * 25, 170), (s * 25, 70), (s * 110, 150)))
        pennant(b, s * (K + 6), 612, 112)
    pennant(b, 0, 868, -168, l=60); [b.card((x, y, 120 + o), 44, h, 0, 'vines', wear=0) for x, y, h, o in ((-226, 170, 150, 58), (-206, 120, 110, 50), (214, 110, 100, 46))]; r = b.r
    tufts(b, [(-480, 0, 74), (-340, 0, 72), (-320, 0, 150), (-190, 0, 200)], 26); tufts(b, [(190, 0, 200), (320, 0, 150), (340, 0, 72), (480, 0, 74)], 26); return b
def manor():
    """two wings, a stair to be received on, and more chimneys than fires"""
    b = Build(203); H, U, G = 126, 108, 96; Y = 20; GR = dict(pal='grey', row=20., wide=38.); RF = dict(pal='slate', row=16., wide=12.); P = dict(bare=.05, under='wattle'); door = 0
    block(b, -160, 160, -110, 80, 0, H, WARM, dict(f=((160 - 38, Y, 76, 116),))); terrace(b, -86, 86, 80, 146, Y, WARM); stair(b, 128, 2, 10, 28, 146, skin=('ashlar', dict(pal='warm', row=30., wide=50.)))
    b.frame((0, Y, 80)); arch(b, 76, 116, WARM); b.frame(); portal_(b, (0, Y, 80), 76, 116, step=6., fill=False)
    # the porch: four columns, a balcony on them
    for x in (-74, -52, 52, 74): b.lathe([(8.5, Y + 116), (7, Y + 108), (6.5, Y + 104), (8, Y + 10), (10, Y + 6), (10, Y)], 'marble', 10, (x, 134), solid='wall_nograb', pal='cream')
    b.beam((-90, Y + 122, 112), (90, Y + 122, 112), 66, 12, (0, 1, 0), WARM, end=WARM); [b.lathe([(3, Y + 150), (5, Y + 141), (3, Y + 134), (4.6, Y + 128)], 'marble', 7, (x, 140), pal='cream') for x in np.linspace(-84, 84, 13)]; b.beam((-90, Y + 152, 140), (90, Y + 152, 140), 9, 5, (0, 1, 0), 'marble', pal='cream'); [b.beam((s * 86, Y + 152, 140), (s * 86, Y + 152, 82), 9, 5, (0, 1, 0), 'marble', pal='cream') for s in (-1, 1)]
    frame_wall(b, (-160, 80), (160, 80), H, H + U, (4, 64, 128, 192, 256, 316), braces=((8, H + 10, 60, H + U - 8), (312, H + 10, 260, H + U - 8)), mid=None, **P); frame_wall(b, (160, -110), (-160, -110), H, H + U, (4, 64, 128, 192, 256, 316), **P); lancet(b, (0, H + 22, 82), 0, 46, 80, point=.0, skin='timber'); [window(b, (x, H + 34, 82), 0, 36, 46, 'dark') for x in (-64, 64)]; [window(b, (x, 44, 81), 0, 36, 50, 'dark') for x in (-122, 122)]
    b.frame((0, 0, -15)); gable_roof(b, 170, 95, H + U, 104, 'shingles', over=(0, 20), **RF); b.frame()
    for x in (-60, 60): b.frame((x, 0, 0)); zf = 58; y0 = H + U; b.wall((-20, zf), (20, zf), y0 + 14, y0 + 50, 'plaster', gable=20, solid=None, bare=.05); window(b, (0, y0 + 19, zf), 0, 22, 26, 'dark'); [b.wall(*(((20, zf), (20, -10)) if s > 0 else ((-20, -10), (-20, zf))), y0 + 10, y0 + 50, 'plaster', solid=None) for s in (-1, 1)]; b.roof((0, y0 + 76, -30), (0, y0 + 76, zf + 10), (-30, y0 + 44, -30), (-30, y0 + 44, zf + 10), 'shingles', 5, nu=2, nv=2, **RF); b.roof((0, y0 + 76, zf + 10), (0, y0 + 76, -30), (30, y0 + 44, zf + 10), (30, y0 + 44, -30), 'shingles', 5, nu=2, nv=2, **RF); b.frame()
    for s in (-1, 1):        # the wings: their gables to the front, a bay below
        b.frame((s * 228, 0, 10)); w, d = 78, 148; block(b, -w, w, -d, d, 0, H, WARM); f = lambda *a, **q: frame_wall(b, *a, **{**P, **q}); X = 2 * w; J = 9; f((-w - J, d + J), (w + J, d + J), H, H + U, (4, X * .3, X * .8, X + 14), gable=G, braces=((8, H + U - 8, X * .3 - 6, H + 10), (X + 10, H + U - 8, X * .8 + 6, H + 10))); f((w + J, -d - J), (-w - J, -d - J), H, H + U, (4, X / 2 + 9, X + 14), gable=G); q = [4, 78, 158, 238, 310]; f((w + J, d + J), (w + J, -d - J), H, H + U, q, braces=((8, H + 10, 72, H + U - 8), (306, H + 10, 244, H + U - 8))); f((-w - J, -d - J), (-w - J, d + J), H, H + U, q, braces=((8, H + 10, 72, H + U - 8), (306, H + 10, 244, H + U - 8)))
        b.flat((-w - J, H, d + J), (X + 18, 0, 0), (0, 0, -2 * d - 18), 'planks', pal='dark'); [b.beam((x, H - 4, d - 4), (x, H - 4, d + J + 5), 8, ends=(0, 1), pal='dark') for x in np.linspace(-w, w, 8)]
        b.frame((s * 228, 0, 10), 90); gable_roof(b, d + J, w + J, H + U, G, 'shingles', over=(16, 18), kick=7., **RF); b.frame((s * 228, 0, 10)); [b.beam((0, H + U + G + 6, d + 23), (t * (w + 26), H + U - 18, d + 23), 5, 14, (0, 0, 1), pal='dark') for t in (-1, 1)]; b.beam((0, H + U + G + 34, d + 22), (0, H + U + G - 26, d + 22), 5, pal='dark')
        for x in (-22, 22): window(b, (x, H + 30, d + J), 0, 36, 52, 'dark')
        round_window(b, (0, H + U + 34, d + J), 0, 15, 'dark'); [window(b, (s * (w + J), H + 34, z), s * 90, 34, 44, 'dark') for z in (-80, 0, 80)]; [window(b, (s * w, 44, z), s * 90, 34, 50, 'dark') for z in (-80, 0, 80)]; [window(b, (x, H + 34, -d - J), 180, 32, 44, 'dark') for x in (-34, 34)]
        c = [(-50, d), (-34, d + 26), (34, d + 26), (50, d)]        # the bay
        for i, (p, q_) in enumerate(zip(c, c[1:])): b.wall(p, q_, 0, 104, WARM); m = ((p[0] + q_[0]) / 2, 34, (p[1] + q_[1]) / 2); window(b, m, (-58, 0, 58)[i], (22, 58, 22)[i], 56, 'dark')
        for i, (p, q_) in enumerate(zip(c, c[1:])): k = 1.12; b.four((p[0] * .5, 130, d), (q_[0] * .5, 130, d), (q_[0] * k, 100, d + (q_[1] - d) * 1.25), (p[0] * k, 100, d + (p[1] - d) * 1.25), 'shingles', **RF)
        b.frame(); chimney(b, s * 200, -60, H + U + 40, H + U + G + 78, 40, 60, 'ashlar', 'warm', 3, row=12., wide=20.); chimney(b, s * 322, 40, 0, H + U + G + 52, 44, 58, 'ashlar', 'warm', 2, row=14., wide=26.)
    chimney(b, 30, -60, H + U + 50, H + U + 176, 60, 34, 'ashlar', 'warm', 4, row=12., wide=20.); tower(b, -138, -128, 50, 0, 356, WARM, roof=('shingles', RF), high=140, sides=8, wins=((180, 250), (-120, 180), (0, 300), (45, 300), (-45, 300)))
    for s in (-1, 1): lantern(b, (s * 63, Y + 114, 130), 4, .9); [b.card((s * (150 + j * 14), 118 - 14 * j, 84), 34, 116 - 16 * j, 0, 'vines', wear=0) for j in (0,)]; b.turned([(1, 44), (15, 38), (19, 26), (14, 12), (8, 8)], 'leaves', 10, (s * 110, 104), leafy=True, wear=0, size=8.); pot(b, s * 110, 104, 0, 1.1)
    tufts(b, [(-310, 0, 164), (-280, 0, 164)], 6); tufts(b, [(-176, 0, 166), (-146, 0, 90), (-96, 0, 90)], 16); tufts(b, [(176, 0, 166), (146, 0, 90), (96, 0, 90)], 16); tufts(b, [(316, 0, 150), (316, 0, -140)], 18); return b
def townhall():
    """the market's under it, the time's on top"""
    b = Build(205); W, D, H, U = 210, 120, 132, 126; k = dict(pal='brick', size=(20, 9, 20)); BR = ('ashlar', dict(pal='brick', row=8., wide=18., bevel=.7)); n = 5; p = 2 * W / n; zi = 30; RF = dict(pal='copper', row=22., wide=15., round_=0.)
    holes = [(p * i + p / 2 - 29, 0, 58, 104) for i in range(n)]; b.wall((-W, D), (W, D), 0, H, CAST, holes, dens=.85)
    for i in range(n): b.frame((-W + p * (i + .5), 0, D)); arch(b, 58, 104, thick=11, point=0.); b.frame((-W + p * (i + .5), 0, D - 26), 180); arch(b, 58, 104, thick=6, point=0.); b.frame()
    b.wall((W, D - 26), (-W, D - 26), 0, H, CAST, [(p * i + p / 2 - 29, 0, 58, 104) for i in range(n)], dens=.7)
    for i in range(n):
        for s in (-1, 1): x = -W + p * (i + .5) + s * 29; b.flat((x, 104, D - 26 if s < 0 else D) if 0 else (x, 104, D if s < 0 else D - 26), (0, 0, -26 if s < 0 else 26), (0, -104, 0), CAST, solid='wall_nograb', dens=.8)
    # behind the arches: a walk along the hall's front, its door in the middle
    b.wall((-W, zi), (W, zi), 0, H, BR, ((W - 38, 0, 76, 112),)); portal_(b, (0, 0, zi), 76, 112, step=0.); b.flat((-W, H, D - 26), (2 * W, 0, 0), (0, 0, zi - D + 26), 'planks', pal='oak', solid=None); [b.beam((x, H - 7, D - 26), (x, H - 7, zi), 9, 12, ends=(0, 0), pal='dark') for x in np.linspace(-W + 14, W - 14, 13)]; b.flat((-W, 1.5, zi), (2 * W, 0, 0), (0, 0, D - zi + 26), PAVE, solid='stone'); [window(b, (x, 36, zi), 0, 46, 54, 'dark') for x in (-150, -84, 84, 150)]; [lantern(b, (x, H - 13, 62), 8, 1.2, reach=130) for x in (-84, 0, 84)]
    for s in (-1, 1):        # its ends: an arch into the walk, then brick
        a = ((W, D), (W, -D)) if s > 0 else ((-W, -D), (-W, D)); L = 2 * D; m = (D + zi - 26) / 2 + 6; x = (D - m) - 25 if s > 0 else D + m - 25; b.wall(*a, 0, H, CAST, ((x, 0, 50, 98),), dens=.85); b.frame((s * W, 0, m), s * 90); arch(b, 50, 98, thick=9, point=0.); b.frame(); [window(b, (s * W, 40, z), s * 90, 36, 52, 'dark') for z in (-80, -20)]
    b.wall((W, -D), (-W, -D), 0, H, CAST, dens=.85); [window(b, (x, 40, -D), 180, 38, 52, 'dark') for x in (-150, -75, 0, 75, 150)]; band(b, -W, W, -D, D, H, 8, 13)
    block(b, -W, W, -D, D, H, H + U, BR); band(b, -W, W, -D, D, H + U - 5, 9, 14); [b.beam((s * (W - 9), H + U - 12, D + 2), (s * (W - 9), H + 6, D + 2), 20, 7, (0, 0, 1), CAST) for s in (-1, 1)]
    for i in range(n):
        if i != 2: lancet(b, (-W + p * (i + .5), H + 18, D + 1), 0, 44, 88, point=0.); lancet(b, (-W + p * (i + .5), H + 18, -D - 1), 180, 44, 88, point=0.)
    [lancet(b, (s * (W + 1), H + 18, z), s * 90, 40, 86, point=0.) for s in (-1, 1) for z in (-64, 0, 64)]; hip(b, W, D, H + U, 112, 'shingles', over=18, kick=10., **RF); [b.frame((x, 0, 0)) and (b.wall((-19, 96), (19, 96), H + U + 6, H + U + 44, CAST, gable=18, solid=None), window(b, (0, H + U + 10, 96), 0, 20, 28, 'dark'), [b.wall(*(((19, 96), (19, 30)) if s > 0 else ((-19, 30), (-19, 96))), H + U + 6, H + U + 44, CAST, solid=None) for s in (-1, 1)], b.roof((0, H + U + 66, 20), (0, H + U + 66, 106), (-28, H + U + 38, 20), (-28, H + U + 38, 106), 'shingles', 5, nu=2, nv=2, **RF), b.roof((0, H + U + 66, 106), (0, H + U + 66, 20), (28, H + U + 38, 106), (28, H + U + 38, 20), 'shingles', 5, nu=2, nv=2, **RF)) for x in (-140, 140)]; b.frame()
    # the clock's tower stands out from the front, over the middle arch
    t, z0, z1 = 50, 34, D + 12; T = 470; block(b, -t, t, z0, z1, H + 6, T, CAST); [b.beam((x, H + 2, D - 2), (x, H - 26, D + 2), 12, 14, (0, 0, 1), CAST) for x in (-44, 44)]; [band(b, -t, t, z0, z1, y, 6, 10) for y in (H + 8, 356, T - 4)]; lancet(b, (0, H + 26, z1 + 1), 0, 40, 92, point=0., glass=('stained', dict(size=11.))); flag(b, (0, H + U + 48, z1), 44, 44, col='#8c2222'); cz = (z0 + z1) / 2; cy = 412
    for a, off in ((0, z1), (90, t), (-90, t), (180, -z0)):
        b.frame((0, cy, cz) if a % 180 else (0, cy, 0), a); o = off if not a % 180 else t; b.disc((0, 0, o + 2), (0, 0, 1), 38, ('clock', {}), sides=20, wear=0, dens=2., up=(0, 1, 0)); q = np.linspace(0, 2 * np.pi, 21); b.tube([(np.sin(x) * 39, np.cos(x) * 39, o + 2) for x in q], 4.5, 'iron', 6, up=(0, 0, 1), pal=('#4a3410', '#8a6420', '#c49a3c', '#e8c868', '#fff0b0')); b.lamp((0, 0, o + 30), (.6, .5, .3), 40, .8, False)
        if a: b.beam((0, -4, o + 4), (12, 26, o + 4), 3, 1.5, (0, 0, 1), 'black', ends=(0, 0)); b.beam((0, -5, o + 5), (-18, -12, o + 5), 3.6, 1.5, (0, 0, 1), 'black', ends=(0, 0))
        b.frame()
    for nm, l, w, z, v in (('hour', 21, 4.4, 6, -.5), ('minute', 32, 3., 9, -6)): h = Build(7); h.beam((0, -7, 0), (0, l, 0), w, 1.6, (0, 0, 1), 'iron', ends=(1, 1), end='iron', rust=.1); h.flat((-w * .9, l + 2, 1), (w * 1.8, 0, 0), (0, -9, 0), 'iron', [[(w * .9, 0), (w * 1.8, 6), (w * .9, 9), (0, 6)]], rust=.1); b.mover(nm, h, (0, cy, z1 + z - 1), 'spin', speed=v)
    # the bell above it, under a copper hat
    for x in (-t + 8, t - 8):
        for z in (z0 + 8, z1 - 8): b.beam((x, T + 76, z), (x, T, z), 16, 16, (0, 0, 1), CAST)
    b.flat((-t, T + 1, z0), (2 * t, 0, 0), (0, 0, z1 - z0), PAVE); b.turned([(3, T + 60), (13, T + 56), (16, T + 40), (24, T + 22), (22, T + 21)], 'iron', 14, (0, cz), pal=('#2a1a08', '#5e4014', '#9c7428', '#d0a848', '#f4dc90'), rust=0.); b.beam((-t, T + 64, cz), (t, T + 64, cz), 8, pal='dark'); band(b, -t, t, z0, z1, T + 78, 8, 12); b.frame((0, 0, cz)); hip(b, t, (z1 - z0) / 2, T + 82, 34, 'shingles', over=12, ridge=0, kick=4., **RF); b.turned([(20, T + 134), (20, T + 106)], CAST, 8); cone(b, 0, 0, 22, T + 132, 96, ('shingles', RF), 8); b.frame(); pennant(b, 0, T + 250, cz, '#8c2222')
    for s in (-1, 1): barrel(b, s * 188, 58); crate(b, s * 160, 48, 0, 24, 12 * s); [hip(b, 13, 8, H + U + 104, 20, 'shingles', over=4, **RF)] if 0 else None
    return b
def temple():
    """white stone for something larger than a town"""
    b = Build(207); M_ = ('marble', dict(row=24., wide=56.)); H, G = 252, 116; N = 92; A = 168; z0, z1 = -250, 150; Y = 18; RF = dict(pal='copper', row=22., wide=16.); PL = ('marble', dict(pal='marble')); GL = ('stained', dict(size=11.)); ow = dict(skin=PL)
    terrace(b, -120, 120, 196, 246, Y, M_, ('slabfloor', dict(pal='marble'))); stair(b, 200, 2, 9, 28, 246, skin=('marble', dict(row=30., wide=70.)))
    # the nave stands high over its aisles
    b.wall((-N, z1), (N, z1), 0, H, M_, ((N - 49, Y - 1, 98, 158),), gable=G, dens=.85); b.wall((N, z0), (-N, z0), 0, H, M_, gable=G, dens=.85); [b.wall(*(((N, z1), (N, z0)) if s > 0 else ((-N, z0), (-N, z1))), 100, H, M_, dens=.85) for s in (-1, 1)]; b.frame((0, 0, (z0 + z1) / 2), 90); gable_roof(b, (z1 - z0) / 2, N, H, G, 'shingles', over=(10, 14), sag=0., kick=4., **RF); b.frame()
    # the porch: the door under a gable of its own, the rose over it
    b.wall((-74, 196), (74, 196), 0, 178, M_, ((74 - 48, Y, 96, 156),), gable=64); portal_(b, (0, Y, 196), 96, 156, point=.7, skin=PL, step=0., stones=PL); [b.wall(*(((74, 196), (74, z1)) if s > 0 else ((-74, z1), (-74, 196))), 0, 178, M_) for s in (-1, 1)]; b.roof((0, 250, z1 - 4), (0, 250, 206), (-84, 172, z1 - 4), (-84, 172, 206), 'shingles', 8, nu=2, nv=3, **RF); b.roof((0, 250, 206), (0, 250, z1 - 4), (84, 172, 206), (84, 172, z1 - 4), 'shingles', 8, nu=2, nv=3, **RF)
    b.disc((0, 285, z1 + 2), (0, 0, 1), 44, ('rose', {}), sides=24, wear=0, dens=2., up=(0, 1, 0)); q = np.linspace(0, 2 * np.pi, 25); b.tube([(np.sin(x) * 46, 285 + np.cos(x) * 46, z1 + 3) for x in q], 6, PL, 7, up=(0, 0, 1)); b.lamp((0, 285, z1 + 40), (.5, .42, .5), 60, 1., False); b.disc((0, 204, 197), (0, 0, 1), 15, ('rose', dict(n=6)), sides=14, wear=0, dens=2., up=(0, 1, 0)); b.tube([(np.sin(x) * 16, 204 + np.cos(x) * 16, 198) for x in q[::2]], 3, PL, 6, up=(0, 0, 1))
    for s in (-1, 1):
        # its towers
        a, c = sorted((s * 84, s * 180)); block(b, a, c, 92, 186, 0, 372, M_); [band(b, a, c, 92, 186, y, 6, 11, M_) for y in (130, 252, 366)]; cx = s * 132; lancet(b, (cx, 34, 187), 0, 34, 80, glass=GL, **ow); lancet(b, (cx, 150, 187), 0, 34, 86, glass=GL, **ow); lancet(b, (s * 181, 150, 139), s * 90, 34, 86, glass=GL, **ow)
        for r, p in ((0, (cx, 187)), (s * 90, (s * 181, 139)), (180, (cx, 91)), (-s * 90, (s * 83, 139))): [lancet(b, vec(p[0], 268, p[1]) + yaw(r) @ vec(d, 0, 0), r, 24, 84, 'black' if 0 else '#30261c', glass='black', lit=False, **ow) for d in (-19, 19)]
        b.frame((cx, 0, 139)); hip(b, 48, 47, 372, 210, 'shingles', over=6, ridge=0, kick=0., **RF); [cone(b, x, z, 9, 372, 62, ('marble', {}), 6, ball=None, under=False) for x in (-44, 44) for z in (-43, 43)]; b.turned([(.5, 606), (7, 598), (.5, 588)], 'clay', 7, pal=('#4a3410', '#8a6420', '#c49a3c', '#e8c868', '#fff0b0'), wear=0); b.beam((0, 630, 0), (0, 580, 0), 2.4, skin='iron'); b.frame()
        # an aisle, its windows, and what holds the nave up from outside
        b.wall(*(((s * A, 92), (s * A, z0 + 20)) if s > 0 else ((s * A, z0 + 20), (s * A, 92))), 0, 122, M_, dens=.85); e = ((s * A, z0 + 20), (s * N, z0 + 20)); b.wall(*(e if s > 0 else e[::-1]), 0, 122, M_); lo, hi = [(s * (A + 10), 116, z) for z in (92, z0 + 14)], [(s * (N - 2), 172, z) for z in (92, z0 + 14)]; b.roof(*((hi[0], hi[1], lo[0], lo[1]) if s > 0 else (hi[1], hi[0], lo[1], lo[0])), 'shingles', 7, kick=3., nu=4, nv=2, **RF)
        for z in (50, -30, -110, -190):
            lancet(b, (s * (A + 1), 28, z), s * 90, 30, 74, glass=GL, **ow); lancet(b, (s * (N + 1), 184, z), s * 90, 30, 54, glass=GL, **ow)
        for z in (88, 10, -70, -150, -228): b.beam((s * (A + 12), 176, z), (s * (A + 14), 0, z), 16, 28, (1, 0, 0), M_, end=M_, taper=1.25, solid='wall_nograb', dens=.9); cone(b, s * (A + 12), z, 9, 174, 40, ('marble', {}), 4, ball=None, under=False); z < 80 and b.tube([(s * (N + 2), 236, z), (s * (N + 34), 214, z), (s * (A - 14), 184, z), (s * (A + 8), 146, z)], [7, 7, 8, 9], PL, 6, up=(0, 0, 1))
    # the round end
    b.tube([(0, 200, z0), (0, 0, z0)], 86, M_, 10, solid='wall_nograb', arc=(90, 270), dens=.85); P = [(0, 268, z0), (0, 200, z0)]; b.tube(P, [2, 94], ('shingles', RF), 10, arc=(90, 270)); [lancet(b, (np.sin(np.radians(a)) * 83, 60, z0 + np.cos(np.radians(a)) * 83), a, 26, 96, glass=GL, **ow) for a in (117, 153, 189 + 18, 243)]
    for s in (-1, 1): statue_(b, (s * 100, Y, 222), 0); lantern(b, (s * 62, 146, 208), 4, 1.2, '#a8d0ff'); b.beam((s * 62, 147, 194), (s * 62, 147, 210), 3, skin='iron')
    b.turned([(.5, H + G + 60), (10, H + G + 48), (.5, H + G + 36)], 'clay', 9, (0, z1), pal=('#4a3410', '#8a6420', '#c49a3c', '#e8c868', '#fff0b0'), wear=0); b.beam((0, H + G + 40, z1), (0, H + G, z1), 5, skin=PL); return b
def statue_(b, at, turn=0., s=1., pal='marble', wings=True, high=34):
    """someone in a long robe, hands on a sword; high: what they stand on"""
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); k = dict(pal=pal); m = 'marble' if pal in ('marble', 'cream') else 'slabstone'; b.beam((0, high, 0), (0, 0, 0), 34 * s, 34 * s, (0, 0, 1), m, end=m, solid='wall_nograb', **k); b.beam((0, high + 5, 0), (0, high, 0), 40 * s, 40 * s, (0, 0, 1), m, end=m, **k); y = high + 5; p = lambda r, h: (r * s, y + h * s)
    b.turned([p(4, 74), p(9, 70), p(12, 62), p(9, 46), p(13, 22), p(16, 0)], m, 12, wob=lambda a, v: 1 + .10 * np.sin(9 * a) * np.clip(v * 2 - .6, 0, 1) + .22 * np.sin(a) ** 2 * np.clip(1.4 - 3 * v, 0, 1), **k); b.turned([p(.5, 94), p(5, 92), p(7, 85), p(6.4, 78), p(4, 71)], m, 10, **k)
    for q in (-1, 1): b.tube([tuple(np.array(z) * s + [0, y, 0]) for z in ((q * 12, 66, 0), (q * 16, 52, 3), (q * 9, 42, 12), (0, 42, 15))], np.array([5.5, 5, 4, 3]) * s, m, 7, up=(0, 0, 1), **k); wings and b.patch(lambda u, v, q=q: np.stack([q * (5 + 34 * u + 8 * np.sin(np.pi * u) * v) * s, y + (62 + 40 * u ** .7 - 66 * v * (.35 + .65 * np.sin(np.pi * np.minimum(u * .8 + .2, 1)))) * s, (-9 - 11 * u) * s], -1), (44 * s, 60 * s), m, 7, 4, two=True, **k)
    b.beam((0, y + 44 * s, 15 * s), (0, y, 15 * s), 4 * s, 2 * s, (0, 0, 1), m, **k); b.beam((-8 * s, y + 38 * s, 15 * s), (8 * s, y + 38 * s, 15 * s), 2.6 * s, 3 * s, (0, 1, 0), m, **k); return b.frame(o, 0, M)
def fountain():
    b = Build(211); W_ = ('water', dict(pal=('#0c3a4c', '#1c6078', '#3c90a4', '#7cc8cc', '#d8f8f4'))); P = ('marble', dict(pal='cream')); b.turned([(88, 30), (97, 33), (98, 26), (92, 20), (96, 0)], P, 20, solid='wall_nograb'); b.turned([(80, 16), (84, 32), (88, 30)], P, 20); b.disc((0, 22, 0), (0, 1, 0), 83, W_, sides=20, wear=0, solid='wall_nograb')
    for r, h, d in ((46, 78, 24), (24, 122, 18)): b.turned([(r - 5, h - 6), (r - 2, h), (r + 2, h), (r + 1, h - 5), (r * .5, h - 15), (8, h - 22), (10, h - d - 10), (13, 22 if h < 100 else 74)], P, 16); b.disc((0, h - 4, 0), (0, 1, 0), r - 4, W_, sides=16, wear=0); y1 = 22 if h < 100 else 74; f = lambda u, v, r=r, h=h, y1=y1: (lambda a, q: np.stack([np.sin(a) * q, h + 1 + (y1 - h) * v ** 1.6, np.cos(a) * q], -1))(np.radians(-180 + 360 * u), r + 2 + 9 * v ** .6); b.patch(f, (6.283 * r, h - y1), 'fall', 16, 5, flow=(0, -9), wear=0, opacity=.55)
    b.turned([(1, 154), (6, 146), (4, 138), (9, 130), (6, 118)], P, 9); return b
def knight(): b = Build(213); statue_(b, (0, 12, 0), 0, 1.7, 'cream', wings=False, high=54); b.beam((0, 12, 0), (0, 0, 0), 92, 92, (0, 0, 1), CAST, end=PAVE, solid='stone'); b.flat((-18, 52, 29.6), (36, 0, 0), (0, -20, 0), ('grave', dict(pal='cream')), dens=1.6); return b
def topiary(seed=1, w=110):
    b = Build(seed); k = dict(skin=('leaves', dict(size=8.)), end=('leaves', dict(size=8.)), wear=.3); b.beam((-w / 2, 17, 0), (w / 2, 17, 0), 30, 36, (0, 1, 0), solid='wall_nograb', n=1, **k)
    for s in (-1, 1): crown(b, (s * w / 2, 52, 0), 21, cards=9, seed=seed, flat=1., size=8.); b.turned([(18, 34), (20, 20), (20, -2)], ('leaves', dict(size=8.)), 9, (s * w / 2, 0), wear=.3)
    return b
def citywall(n=1, L=360, H=210):
    b = Build(217); block(b, -L / 2, L / 2, -24, 24, 0, H, top='slabstone'); [merlons(b, [(-L / 2, z), (L / 2, z)], H - 2, closed=False) for z in (20, -20)]; band(b, -L / 2, L / 2, -24, 24, H - 18); [b.beam((x, H - 40, 26), (x, 0, 32), 22, 16, (0, 0, 1), CAST, end=CAST, taper=1.3) for x in (-L / 6, L / 6)]; tower(b, -L / 2, 0, 52, 0, H + 34, roof=BLUE, high=136, wins=((20, 170), (-40, 90))); [lancet(b, (x, 96, 25), 0, 12, 46, glass='black', lit=False) for x in (0, L / 3)]; flag(b, (L / 6 + 32, H - 24, 24), 34, 100, col='#24407c') ; return b
