"""Where the dead have houses too, and somebody still puts the lamps out."""
from buildings.great import *
from buildings.designs.village import frame_wall, gable_roof
from buildings.designs.city import statue_, stair
from buildings.designs.water import skull
TOMB = ('ashlar', dict(pal='tomb', row=20., wide=38.)); COAL = ('ashlar', dict(pal='coal', row=20., wide=38.)); SICK = '#b8e060'; COLD = '#9ce0c8'; ROT = ('shingles', dict(pal='rot', row=17., wide=12., ragged=2.4, uneven=.42, gone=.06)); VI = dict(pal=('#0c100a', '#1e2618', '#364028', '#545c3c', '#7c8058')); GLASS = ('#4a7a4a', '#6a8a3a', '#38505a', '#7a3a4a', '#8a7a3a')
def stone(b, x, z, turn=0., w=28, h=44, lean=0., side=0., kind=0, pal='tomb'):
    """a grave's stone. kind: 0 round, 1 pointed, 2 a cross"""
    M, o = b.M, b.at; t, s = np.radians(lean), np.radians(side); T = np.array([[np.cos(s), -np.sin(s), 0], [np.sin(s), np.cos(s), 0], [0, 0, 1]]) @ np.array([[1, 0, 0], [0, np.cos(t), -np.sin(t)], [0, np.sin(t), np.cos(t)]]); b.frame(b.w((x, 0, z)), 0, M @ yaw(turn) @ T); k = ('grave', dict(pal=pal)); d = 8.
    if kind == 2:
        for p, q, c in (((0, h * 1.25, 0), (0, -8, 0), w * .30), ((-w * .55, h * .85, 0), (w * .55, h * .85, 0), w * .28)): b.beam(p, q, c, d, (0, 0, 1), 'slabstone', end='slabstone', pal=pal)
        b.tube([(np.sin(a) * w * .34, h * .85 + np.cos(a) * w * .34, 0) for a in np.linspace(0, 6.283, 13)], 3, 'slabstone', 6, up=(0, 0, 1), pal=pal)
    else:
        L = outline(w, h + 8, 4, 0. if kind == 0 else .6); b.flat((-w / 2, h, d / 2), (w, 0, 0), (0, -h - 8, 0), k, [[(px + w / 2, h + 8 - py) for px, py in L]], dens=1.5, wear=.7); b.flat((w / 2, h, -d / 2), (-w, 0, 0), (0, -h - 8, 0), 'slabstone', [[(px + w / 2, h + 8 - py) for px, py in L]], pal=pal)
        for (x0, y0), (x1, y1) in zip(L, L[1:]): b.four((x0, y0 - 8, -d / 2), (x1, y1 - 8, -d / 2), (x1, y1 - 8, d / 2), (x0, y0 - 8, d / 2), 'slabstone', pal=pal)
    b.box(-w / 2, -8, -5, w / 2, h, 5); return b.frame(o, 0, M)
def coffin(b, at, turn=0., tip=0., L=96, w=36, h=22, pal='rot', lid=True):
    """six-sided. tip: how far it's stood up, in degrees, its head up"""
    M, o = b.M, b.at; t = np.radians(tip); T = np.array([[1, 0, 0], [0, np.cos(t), -np.sin(t)], [0, np.sin(t), np.cos(t)]]); b.frame(b.w(at), 0, M @ yaw(turn) @ T); C = [(-w * .30, 0), (w * .30, 0), (w * .5, L * .28), (w * .26, L), (-w * .26, L), (-w * .5, L * .28)]; k = ('planks', dict(pal=pal, wide=9., nails=30.)); b.flat((-w / 2, h, 0), (w, 0, 0), (0, 0, L), k, [[(x + w / 2, z) for x, z in C]], solid=None); b.flat((-w / 2, 0, L), (w, 0, 0), (0, 0, -L), k, [[(x + w / 2, L - z) for x, z in C]])
    for (x0, z0), (x1, z1) in zip(C, C[1:] + C[:1]): b.four((x1, h, z1), (x0, h, z0), (x0, 0, z0), (x1, 0, z1), k, along='u')
    b.beam((0, h + 1, L * .12), (0, h + 1, L * .62), 4, 2, (0, 1, 0), 'iron'); b.beam((-w * .22, h + 1, L * .27), (w * .22, h + 1, L * .27), 4, 2, (0, 1, 0), 'iron'); return b.frame(o, 0, M)
def crow(b, at, turn=0., s=1.):
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); K = ('hide', dict(pal=None)) if 0 else ('ooze', dict(pal=('#030304', '#0b0c10', '#1a1c24', '#343a4a', '#646e84'))); g = lambda *P: [tuple(np.array(p) * s) for p in P]; b.tube(g((0, 6, -17), (0, 7, -8), (0, 9, 0), (0, 13, 6)), np.array([.6, 3.4, 5, 2.8]) * s, K, 7, up=(0, 1, 0)); blob(b, (0, 0, 0), .01, K) if 0 else b.tube(g((0, 19, 7), (0, 17, 7), (0, 14, 7), (0, 11, 6)), np.array([.6, 3.2, 3.8, 2.6]) * s, K, 7); b.tube(g((0, 15, 17), (0, 16, 10)), np.array([.3, 1.5]) * s, 'iron', 5, up=(0, 1, 0)); [b.beam(g((q * 2, 5, 0))[0], g((q * 2.4, 0, 1))[0], .9 * s, skin='iron') for q in (-1, 1)]; return b.frame(o, 0, M)
def railing(b, P, h=54., spikes=True):
    """iron, on a low wall"""
    for (x0, z0), (x1, z1) in zip(P, P[1:]):
        L = np.hypot(x1 - x0, z1 - z0); t = np.degrees(np.arctan2(-(z1 - z0), x1 - x0)); c = ((x0 + x1) / 2, h + 12, (z0 + z1) / 2); b.beam((x0, 4, z0), (x1, 4, z1), 13, 16, (0, 1, 0), 'rubble', pal='tomb', size=(18, 11, 18)); b.flat((x0, h + 12, z0), (x1 - x0, 0, z1 - z0), (0, -h, 0), 'rail', two=True, dens=1.5, wear=0); n = max(1, round(L / 130))
        for i in range(n + 1): k = i / n; x, z = x0 + (x1 - x0) * k, z0 + (z1 - z0) * k; b.beam((x, h + 14, z), (x, -4, z), 15, 15, (x1 - x0, 0, z1 - z0) if 0 else (0, 0, 1), 'rubble', end='slabstone', pal='tomb', size=(18, 11, 18)); b.turned([(1, h + 28), (7, h + 23), (7, h + 17), (4, h + 14)], 'slabstone', 7, (x, z), pal='tomb')
        for a, c in (((x0, z0), (x1, z1)), ((x1, z1), (x0, z0))): b.flat((a[0], h + 60, a[1]), (c[0] - a[0], 0, c[1] - a[1]), (0, -h - 60, 0), 'black', draw=False, solid='wall_nograb')
    return b
def mausoleum():
    """a family that thought well of itself"""
    b = Build(401); Y = 28; W, D, H = 104, 104, 142; S = TOMB; P = ('slabstone', dict(pal='tomb')); terrace_(b, -W - 26, W + 26, -D - 22, D + 74, Y, S); stair(b, 130, 3, Y / 3, 24, D + 74, skin=('ashlar', dict(pal='tomb', row=30., wide=50.)))
    block(b, -W, W, -D, D, Y, H + Y, S, dict(f=((W - 30, 0, 60, 100),))); band(b, -W, W, -D, D, Y + 8, 7, 16, P); band(b, -W, W, -D, D, H + Y - 6, 8, 12, P); b.frame((0, Y, D)); arch(b, 60, 100, S, P, thick=10, point=.0); b.doorway((0, 0, 0), open_=False, step=20.); b.frame()
    # its porch: four columns, a gable with a skull in it
    for x in (-92, -48, 48, 92): b.beam((x, Y + 6, D + 50), (x, Y, D + 50), 28, 28, (0, 0, 1), P, end=P); b.lathe([(12, Y + 130), (9, Y + 122), (8.6, Y + 116), (11, Y + 14), (13, Y + 6)], 'marble', 12, (x, D + 50), pal='tomb', solid='wall_nograb'); b.beam((x, Y + 136, D + 50), (x, Y + 129, D + 50), 28, 28, (0, 0, 1), P, end=P)
    b.beam((-W - 8, Y + 145, D + 34), (W + 8, Y + 145, D + 34), 66, 20, (0, 1, 0), S, end=S); y = Y + 155; z = D + 66; b.wall((-W - 10, z - 4), (W + 10, z - 4), y, y + .1, S, gable=58, solid=None); b.roof((0, y + 66, 0), (0, y + 66, z + 8), (-W - 24, y - 3, 0), (-W - 24, y - 3, z + 8), P, 9, edge=P, under=P, nu=3, nv=3, dens=.8); b.roof((0, y + 66, z + 8), (0, y + 66, 0), (W + 24, y - 3, z + 8), (W + 24, y - 3, 0), P, 9, edge=P, under=P, nu=3, nv=3, dens=.8); skull(b, (0, y + 24, z), 1.5); [b.tube([(s * 22, y + 20, z - 2), (s * 48, y + 26, z), (s * 66, y + 10, z - 2)], [2, 7, 1], P, 6, up=(0, 0, 1)) for s in (-1, 1)]
    # the drum and the dome
    c = -14; b.lathe([(74, H + Y + 66), (76, H + Y - 4)], S, 16, (0, c)); [b.lathe([(84, h + 6), (84, h - 5)], P, 16, (0, c)) or b.disc((0, h + 6, c), (0, 1, 0), 84, P, sides=16) for h in (H + Y + 66,)]; b.flat((-W, H + Y, -D), (2 * W, 0, 0), (0, 0, 2 * D), P); b.turned([(2, H + Y + 142), (26, H + Y + 136), (52, H + Y + 118), (70, H + Y + 92), (76, H + Y + 68)], ('shingles', dict(pal='copper', row=16., wide=14., gone=.05)), 18, (0, c)); [lancet(b, (np.sin(np.radians(a)) * 75, H + Y + 12, c + np.cos(np.radians(a)) * 75), a, 16, 40, COLD, point=0., skin=P) for a in (0, 45, 90, 135, 180, 225, 270, 315)]; statue_(b, (0, H + Y + 140, c), 0, .8, 'tomb', high=12)
    for s in (-1, 1):
        statue_(b, (s * 150, 0, D + 40), -s * 8, 1.15, 'tomb', high=30); lancet(b, (s * (W + 1), Y + 34, 0), s * 90, 34, 80, glass=('stained', dict(cols=GLASS, size=9., gone=.2)), point=0., skin=P); b.turned([(5, Y + 58), (13, Y + 52), (15, Y + 46), (6, Y + 36), (4, Y + 10), (12, Y)], 'iron', 10, (s * 70, D + 22)); [b.card((s * 70, Y + 76, D + 22), 22, 28, t, ('flame', {}), wear=0, dens=1.6) for t in (10, 80)]; b.lamp((s * 70, Y + 80, D + 30), (.55, .85, .60), 100, 1.1)
        [b.card((s * (W + 3), Y + 130, z), 50, h, s * 90, ('vines', VI)) for z, h in ((-70, 100), (66, 70))]
    [b.card((x, Y + 134, D + 3), 40, h, 0, ('vines', VI)) for x, h in ((-84, 90), (78, 60))]; tufts(b, [(-134, 0, 180), (-134, 0, -130), (134, 0, -130), (134, 0, 180)], 40, pal=('#0c100a', '#22281a', '#3c432c', '#5e6440', '#8c8c60')); crow(b, (-40, y + 47, z + 4), 30); return b
def terrace_(b, x0, x1, z0, z1, y, skin): return block(b, x0, x1, z0, z1, 0, y, skin, top=('slabfloor', dict(pal='tomb')))
def chapel():
    """the last service ran long"""
    b = Build(403); W, z0, z1, H, G = 92, -170, 120, 142, 104; S = ('rubble', dict(pal='tomb', size=(30, 18, 30))); Q = ('ashlar', dict(pal='tomb', row=18.)); GL = ('stained', dict(cols=GLASS, size=10., gone=.28)); q = dict(solid='wall_nograb', dens=.85)
    b.wall((-W, z1), (W, z1), 0, H, S, ((W - 34, 0, 68, 116),), gable=G, **q); b.frame((0, 0, z1)); arch(b, 68, 116, S, Q, thick=12, point=.7); b.doorway((0, 0, 0), open_=True, w=68, h=116, step=20.); [b.flat((s * 32, 92, -3 if s < 0 else -34), (0, 0, -31 * (1 if s < 0 else -1)), (0, -92, 0), ('planks', dict(pal='rot', nails=24., wide=9.))) for s in (-1, 1)]; b.frame()
    b.wall((W, z0), (-W, z0), 0, H, S, gable=G, **q); [b.wall(*(((W, z1), (W, z0)) if s > 0 else ((-W, z0), (-W, z1))), 0, H, S, **q) for s in (-1, 1)]
    b.disc((0, 178, z1 + 2), (0, 0, 1), 32, ('rose', dict(cols=GLASS, bright=.8)), sides=18, wear=.4, dens=2., up=(0, 1, 0)); b.tube([(np.sin(a) * 34, 178 + np.cos(a) * 34, z1 + 3) for a in np.linspace(0, 6.283, 19)], 5, Q, 7, up=(0, 0, 1)); b.lamp((0, 178, z1 + 34), (.45, .55, .30), 50, 1., False)
    # half the roof is on: its beams show behind
    m = -20; k = dict(**ROT[1]); R = H + G + 8; b.frame((0, 0, 0)); b.roof((0, R, m), (0, R, z1 + 12), (-W - 18, H - 16, m + 26), (-W - 18, H - 16, z1 + 12), 'shingles', 8, 5, 6, **k); b.roof((0, R, z1 + 12), (0, R, m), (W + 18, H - 16, z1 + 12), (W + 18, H - 16, m - 34), 'shingles', 8, 5, 6, **k); b.beam((0, R - 12, m + 20), (4, R - 22, z0 + 30), 9, 11, (0, 1, 0), pal='rot', bend=6)
    for z, l, r in ((-52, 1, 1), (-88, 1, .55), (-124, .5, 1), (-156, 1, .3)): [b.beam((0, R - 12, z), vec(0, R - 12, z) + e * vec(s * (W + 6), H - R + 6, 0), 8, 8, (0, 0, 1), pal='rot', ends=(0, 1)) for s, e in ((-1, l), (1, r))]
    for s in (-1, 1):
        for z in (70, 0, -70, -134): lancet(b, (s * (W + 1), 34, z), s * 90, 30, 80, glass=GL if z > -60 else 'black', lit=z > -60, skin=Q)
        for z in (112, 35, -35, -102, -164): b.beam((s * (W + 8), 104, z), (s * (W + 14), 0, z), 18, 22, (1, 0, 0), Q, end=Q, taper=1.3, solid='wall_nograb')
    # the tower has had enough
    t = 6.5; g = np.radians(t); T = yaw(0) @ np.array([[np.cos(g), np.sin(g), 0], [-np.sin(g), np.cos(g), 0], [0, 0, 1]]); b.frame((W + 38, -8, 66), 0, T); w = 42; block(b, -w, w, -w, w, 0, 268, S); [band(b, -w, w, -w, w, y, 5, 9, Q) for y in (120, 206, 264)]
    for a in (0, 90, -90, 180): [lancet(b, yaw(a) @ vec(d, 214, w + 1), a, 20, 42, glass='black', lit=False, skin=Q) for d in (-16, 16)]; lancet(b, yaw(a) @ vec(0, 136, w + 1), a, 16, 44, SICK, skin=Q)
    n = [(-w - 6, w + 6), (w + 6, w + 6), (w + 6, -w - 6), (-w - 6, -w - 6)]; tip = vec(26, 432, 8)
    for i in range(4): p, q_ = n[i], n[(i + 1) % 4]; f = lambda u, v, p=p, q_=q_: (lambda e: tip * (1 - e) + (vec(p[0], 266, p[1]) * (1 - u[..., None]) + vec(q_[0], 266, q_[1]) * u[..., None]) * e - vec(0, 16, 0) * np.sin(np.pi * e))(v[..., None]); b.patch(f, (96, 170), ROT[0], 2, 6, dens=.9, **k)
    b.beam(tip + [6, 28, 0], tip - [1, 6, 0], 3.4, skin='iron'); b.beam(tip + [-9, 15, 0], tip + [15, 19, 0], 3, skin='iron'); crow(b, tuple(tip + [-8, 17, 0]), 60); b.frame()
    for i, (x, y, z, c) in enumerate(((-20, 0, -196, 24), (26, 0, -206, 17), (-60, 0, -200, 14), (-132, 0, -120, 16), (150, 0, -10, 15))): b.beam((x - c, c * .55, z), (x + c, c * .5, z + 8), c * 1.3, c * 1.1, (0, 1, .2 * i), Q, end=Q)
    [stone(b, *p) for p in ((-138, 100, 8, 26, 40, -9, 5, 0), (-150, 30, -12, 24, 34, 7, -12, 1), (-134, 168, 20, 26, 44, -4, 9, 2))]; lantern(b, (-50, 124, z1 + 20), 6, 1., SICK); b.beam((-50, 125, z1), (-50, 125, z1 + 24), 3, skin='iron'); [b.card((x, y, z), 56, h, a, ('vines', VI)) for x, y, z, h, a in ((-W + 26, H - 4, z1 + 3, 120, 0), (-W - 3, H - 8, 34, 110, -90), (-W - 3, H - 8, -40, 90, -90), (W + 3, H - 8, -36, 100, 90), (60, 196, z1 + 3, 70, 0))]; [b.card((x, 58, z), 40, 40, a, 'web', wear=0) for x, z, a in ((-54, z1 + 2, 0),)]; tufts(b, [(-W - 20, 0, 126), (-W - 24, 0, -176), (W + 24, 0, -176)], 50, pal=('#0c100a', '#22281a', '#3c432c', '#5e6440', '#8c8c60')); return b
def digger():
    """built from what came to hand"""
    b = Build(405); W, D, H = 96, 78, 108; P = ('planks', dict(pal='rot', nails=40., wide=12., uneven=.25)); hole = ((W - 30 - 16, 0, 60, 100),); door = -16
    b.wall((-W, D), (W, D), 0, H, P, hole); b.wall((W, D), (W, -D), 0, H, P, gable=64); b.wall((W, -D), (-W, -D), 0, H, P); b.wall((-W, -D), (-W, D), 0, H, P, gable=64); b.frame((door, 0, D)); framed(b, thick=10, out=9, deep=14, pal='rot', lintel=8); b.frame(); b.doorway((door, 0, D), step=10)
    for i, (x, w) in enumerate(((-W + 14, 30), (-W + 44, 26), (W - 62, 28), (W - 32, 30), (W - 6, 24))): stone(b, x, D + 6, 0, w, 34 + 9 * (i % 3), -7, (3, -5, 4, -3, 6)[i], (0, 1, 0, 1, 0)[i]) if x < -W + 50 and i != 1 or x > 40 else None        # its foot is of stones nobody missed
    for s in (-1, 1): [stone(b, s * (W + 6), z, s * 90, 30, h, -8, t, i % 2) for i, (z, h, t) in enumerate(((52, 40, 4), (18, 32, -6), (-16, 44, 5), (-50, 35, -4)))]
    b.frame((0, 0, 0)); k = ROT[1]; gable_roof(b, W, D, H, 66, 'shingles', over=(18, 26), sag=16., kick=6., **k); [b.beam((s * (W + 17), H + 70, 0), (s * (W + 17), H - 20, z * (D + 24)), 5, 12, (0, 1, 0), pal='rot', bend=5) for s in (-1, 1) for z in (-1, 1)]
    # coffins hold the porch up
    for x in (door - 58, door + 58): coffin(b, (x, 100, D + 52), 0, 90, 100, 34, 18); b.box(x - 14, 0, D + 34, x + 14, 90, D + 56)
    b.roof((door - 78, 138, D - 6), (door + 78, 138, D - 6), (door - 84, 104, D + 74), (door + 84, 100, D + 74), 'shingles', 6, 7, 3, nu=4, nv=2, **k); b.beam((door - 80, 101, D + 60), (door + 80, 98, D + 60), 8, 9, pal='rot')
    window(b, (62, 44, D), 0, 30, 34, 'rot', col=SICK); window(b, (W, 46, 26), 90, 28, 32, 'rot', col=SICK); round_window(b, (W, H + 22, 0), 90, 11, 'rot', SICK); window(b, (-W, 46, -10), -90, 28, 32, 'rot', col=SICK); skull(b, (door, 118, D + 76), 1.2, 0, True); lantern(b, (door + 36, 96, D + 66), 10, 1., SICK); chimney(b, 54, -36, H + 14, H + 116, 30, 28, 'rubble', 'tomb', 0, size=(18, 11, 18)); b.tube([(66, H + 152, -36), (56, H + 134, -36), (54, H + 112, -36)], [7, 7, 7], 'iron', 7, up=(0, 0, 1), caps=(1, 0), cap='black')
    b.beam((-W - 2, 92, D + 26), (-W + 18, 0, D + 40), 4, pal='pale'); b.beam((-W + 17, 24, D + 38), (-W + 20, -2, D + 41), 17, 2.4, (0, 0, 1), 'iron')        # his spade
    coffin(b, (128, 2, 70), 24, 0, 100, 38, 24); coffin(b, (150, 2, 30), -10, 0, 92, 34, 22); coffin(b, (138, 26, 52), 40, 3, 96, 36, 22); b.box(108, 0, 24, 176, 44, 140); [crow(b, p, t) for p, t in (((-60, H + 68, 4), 40), ((146, 48, 92), -60))]; [b.card((x, H - 2, s), 34, h, a, 'web', wear=0) for x, s, h, a in ((W - 20, D + 3, 34, 0),)]
    blob(b, (-150, 0, 40), 38, ('dirt_', {}) if 0 else 'soil_', .5, 10, 5); b.beam((-150, 66, 30), (-146, 10, 38), 4, pal='pale'); tufts(b, [(-W - 14, 0, 90), (-W - 14, 0, -90), (W + 16, 0, -90)], 34, pal=('#0c100a', '#22281a', '#3c432c', '#5e6440', '#8c8c60')); return b
def mansion():
    """for sale. It has been for sale for ninety years"""
    b = Build(407); P = ('planks', dict(pal='rot', along='u', wide=11., uneven=.2)); TR = dict(pal='pitch'); k = ROT[1]; H = 128; U = 118
    def tilt(x, z, s=0., f=0.):
        a, c = np.radians(s), np.radians(f); b.frame((x, 0, z), 0, np.array([[np.cos(a), np.sin(a), 0], [-np.sin(a), np.cos(a), 0], [0, 0, 1]]) @ np.array([[1, 0, 0], [0, np.cos(c), -np.sin(c)], [0, np.sin(c), np.cos(c)]]))
    def win(x, y, z, t=0., w=26, h=58, lit=False): window(b, (x, y, z), t, w, h, 'pitch', col=SICK, lit=lit, shutters=('paint', dict(col='#3a3440')) if b.r.random() < .5 else None)
    def corners(x0, x1, z0, z1, y0, y1): [b.beam((x, y1, z), (x, y0, z), 11, 11, (0, 0, 1), **TR) for x in (x0, x1) for z in (z0, z1)]; [band(b, x0, x1, z0, z1, y, 6, 9, ('timber', dict(pal='pitch', along='u'))) for y in (y1 - 4,)]
    # below: on a foot of black stone, a stair up to the porch
    Y = 30; block(b, -176, 150, -100, 92, 0, Y, COAL); terrace_(b, -100, 100, 92, 166, Y, COAL); stair(b, 96, 3, 10, 24, 166, skin=('ashlar', dict(pal='coal', row=30., wide=50.)))
    block(b, -170, 144, -96, 88, Y, H + Y, P, dict(f=((170 - 34, 0, 68, 112),))); b.frame((0, Y, 88)); arch(b, 68, 112, P, 'timber' if 0 else COAL, thick=11, point=.8); b.doorway((0, 0, 0), open_=True, w=68, h=112, step=26.); [b.flat((s * 32, 88, -3 if s < 0 else -34), (0, 0, -31 * (1 if s < 0 else -1)), (0, -88, 0), ('planks', dict(pal='rot', nails=24., wide=9.))) for s in (-1, 1)]; b.frame(); corners(-170, 144, -96, 88, Y, H + Y)
    [win(x, Y + 34, 88) for x in (-128, 112)]; [win(-170, Y + 34, z, -90) for z in (-50, 34)]; [win(144, Y + 34, z, 90) for z in (-50, 20)]; [win(x, Y + 34, -96, 180) for x in (-110, 0, 90)]
    for x in (-88, -44, 44, 88): b.tube([(x + 2, Y + 108, 152), (x - 2, Y + 60, 154), (x, Y, 152)], [5, 4, 7], 'timber', 7, solid='wall_nograb', **TR); [b.beam((x, Y + 90, 152), (x + s * 18, Y + 108, 152), 4, 6, (0, 0, 1), **TR) for s in (-1, 1)]
    b.beam((-102, Y + 112, 152), (102, Y + 108, 152), 9, 11, **TR); b.roof((-96, Y + 146, 84), (96, Y + 146, 84), (-116, Y + 112, 172), (116, Y + 106, 172), 'shingles', 6, 8, 5, nu=5, nv=2, **k); [b.flat((x0, Y + 38, 158), (x1 - x0, 0, 0), (0, -38, 0), 'rail', two=True, dens=1.5, wear=0) for x0, x1 in ((-98, -44), (44, 98))]; [b.box(x0, Y, 154, x1, Y + 40, 162) for x0, x1 in ((-98, -46), (46, 98))]
    # above, nothing is quite over what's below it
    tilt(-14, 0, 2.2, -1.); y0 = H + Y - 6; block(b, -166, 120, -92, 96, y0, y0 + U, P); corners(-166, 120, -92, 96, y0, y0 + U); [win(x, y0 + 34, 96, 0, 26, 56, x == 62) for x in (-126, -66, 62)]; [win(-166, y0 + 34, z, -90) for z in (-46, 40)]; [win(x, y0 + 34, -92, 180) for x in (-110, 0, 80)]; b.frame(tuple(b.w((-23, 0, 2))), 0, b.M.copy()); hip(b, 143, 94, y0 + U, 120, 'shingles', over=16, kick=26., ridge=70, sag=12., **k)
    for x, l in ((-62, False), (24, True)): zf = 84; b.wall((x - 22, zf), (x + 22, zf), y0 + U + 8, y0 + U + 58, P, gable=28, solid=None); window(b, (x, y0 + U + 14, zf), 0, 22, 38, 'pitch', col=SICK, lit=l); [b.wall(*(((x + 22, zf), (x + 22, 10)) if s > 0 else ((x - 22, 10), (x - 22, zf))), y0 + U + 4, y0 + U + 58, P, solid=None) for s in (-1, 1)]; e = y0 + U; b.roof((x, e + 96, -6), (x, e + 96, zf + 12), (x - 34, e + 50, -6), (x - 34, e + 50, zf + 12), 'shingles', 5, nu=2, nv=2, **k); b.roof((x, e + 96, zf + 12), (x, e + 96, -6), (x + 34, e + 50, zf + 12), (x + 34, e + 50, -6), 'shingles', 5, nu=2, nv=2, **k)
    chimney(b, -96, -30, y0 + U + 40, y0 + U + 172, 32, 32, 'ashlar', 'coal', 2, row=12., wide=20.)
    # and the tower leans the other way
    tilt(166, 24, -3.4, 1.4); w = 50; T = 408; block(b, -w, w, -w, w, 0, T, P); corners(-w, w, -w, w, 0, T); [band(b, -w, w, -w, w, y, 5, 8, ('timber', dict(pal='pitch', along='u'))) for y in (140, 280)]; [win(0, y, w, 0, 26, 60, y > 300) for y in (52, 186, 316)]; [win(w, y, 0, 90, 26, 60, False) for y in (52, 186, 316)]; win(0, 316, -w, 180); win(-w, 320, 0, -90)
    b.disc((0, 296, w + 2), (0, 0, 1), 1, 'black', sides=6) if 0 else None; n = [(-w - 13, w + 13), (w + 13, w + 13), (w + 13, -w - 13), (-w - 13, -w - 13)]; tip = vec(-22, T + 190, 6)
    for i in range(4): p, q = n[i], n[(i + 1) % 4]; f = lambda u, v, p=p, q=q: (lambda e: tip * (1 - e) + (vec(p[0], T - 10, p[1]) * (1 - u[..., None]) + vec(q[0], T - 10, q[1]) * u[..., None]) * e - vec(0, 40, 0) * np.sin(np.pi * e))(v[..., None]); b.patch(f, (120, 210), 'shingles', 2, 8, dens=.9, **k)
    b.flat((-w - 13, T - 10, w + 13), (2 * w + 26, 0, 0), (0, 0, -2 * w - 26), 'planks', pal='pitch'); b.beam(tip + [0, 40, 0], tip - [0, 6, 0], 3, skin='iron'); b.beam(tip + [-14, 24, 0], tip + [16, 24, 0], 2.4, 7, skin='iron'); b.frame()
    # a lower wing on the left, going down in the world
    tilt(-222, -10, -2.6, 0); block(b, -58, 58, -74, 70, 0, 116, P); corners(-58, 58, -74, 70, 0, 116); [win(x, 40, 70) for x in (-26, 26)]; win(-58, 40, 0, -90); hip(b, 58, 72, 116, 74, 'shingles', over=13, kick=14., ridge=0, **k); b.frame()
    [crow(b, p, t) for p, t in (((-60, Y + 145, 104), 20), ((40, Y + 143, 110), -30))]; lantern(b, (0, Y + 106, 150), 6, 1., SICK); [b.card((x, y, z), 44, 44, a, 'web', wear=0) for x, y, z, a in ((-76, Y + 106, 151, 0), (66, Y + 106, 151, 0))]; [b.card((x, y, z), 60, h, a, ('vines', VI)) for x, y, z, h, a in ((-148, 240, 98, 200, 0), (-100, 150, 93, 70, 0), (-172, 220, 30, 170, -90), (206, 160, 76, 150, 0))]; tufts(b, [(-290, 0, 70), (-180, 0, 100), (-106, 0, 100), (-106, 0, 170)], 30, pal=('#0c100a', '#22281a', '#3c432c', '#5e6440', '#8c8c60')); tufts(b, [(106, 0, 170), (112, 0, 90), (224, 0, 90)], 20, pal=('#0c100a', '#22281a', '#3c432c', '#5e6440', '#8c8c60')); return b
def graves(seed=1, n=3):
    """a few of them, and the earth over each"""
    b = Build(seed)
    for i in range(n): x = (i - (n - 1) / 2) * 62 + b.r.uniform(-5, 5); stone(b, x, b.r.uniform(-6, 6), b.r.uniform(-9, 9), b.r.uniform(26, 32), b.r.uniform(36, 52), b.r.uniform(-12, 5), b.r.uniform(-10, 10), int(b.r.integers(0, 3)) if n > 1 else seed % 3); b.patch(lambda u, v, x=x: np.stack([x + (u - .5) * 40, 7 * np.sin(np.pi * u) ** .7 * np.sin(np.pi * (.04 + .92 * v)) ** .5 - 1.5, 14 + 72 * v], -1), (40, 72), 'soil_', 6, 6, wear=.4)
    tufts(b, [(-31 * n, 0, 4), (31 * n, 0, 4)], 6 * n, pal=('#0c100a', '#22281a', '#3c432c', '#5e6440', '#8c8c60')); return b
def irongate(w=130):
    """it was open when you came"""
    b = Build(421)
    for s in (-1, 1): x = s * (w / 2 + 16); b.beam((x, 112, 0), (x, -6, 0), 32, 32, (0, 0, 1), TOMB, end=TOMB, solid='wall_nograb'); b.beam((x, 120, 0), (x, 111, 0), 42, 42, (0, 0, 1), 'slabstone', end='slabstone', pal='tomb'); skull(b, (x, 136, 0), 1.3, 0) if s < 0 else crow(b, (x, 120, 0), -30, 1.2); M = yaw(-s * 62); L = w / 2 - 2; p = vec(s * w / 2, 0, 4); d = M @ vec(-s, 0, 0); a, c = (p, p + d * L) if s < 0 else (p + d * L, p); b.flat(a + [0, 92, 0], c - a, (0, -92, 0), 'rail', two=True, dens=1.5, wear=0); q = [p + d * 8 * i / 8 for i in ()]; m = (a + c) / 2; [b.flat(e + [0, 92, 0], f - e, (0, -92, 0), 'black', draw=False, solid='wall_nograb') for e, f in ((a, c), (c, a))]
    A = np.linspace(0, np.pi, 13); [b.tube([(np.cos(a) * (w / 2 + 6 + o), 112 + np.sin(a) * (34 + o), 0) for a in A], 2, 'iron', 6, up=(0, 0, 1)) for o in (0, 12)]; [b.beam((np.cos(a) * (w / 2 + 6), 112 + np.sin(a) * 34, 0), (np.cos(a) * (w / 2 + 18), 112 + np.sin(a) * 46, 0), 1.6, skin='iron', ends=(0, 0)) for a in A[1:-1]]; lantern(b, (0, 146, 0), 5, 1.1, SICK); return b
def ironfence(n=2, w=130): b = Build(423); return railing(b, [(-w * n / 2, 0), (w * n / 2, 0)])
def angel(seed=1): b = Build(425); statue_(b, (0, 0, 0), 0, 1.2, 'tomb', high=26); return b
def coffins(seed=1): b = Build(seed); coffin(b, (0, 1, -40), 14); coffin(b, (42, 1, -34), -12, 0, 90, 34, 20); coffin(b, (18, 25, -30), 38, 2, 92, 34, 20); b.box(-24, 0, -40, 66, 40, 56); crow(b, (40, 46, 10), 60); return b
