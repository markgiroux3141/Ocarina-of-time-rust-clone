"""The lowest hall: the boiler the whole tower stands on, the coal it eats, and the shut gate to the mines."""
from halls import *
import demon
B_ = 214.          # the boiler's radius
def mouth(b, big):
    """one of its six: a face, which it was going to be anyway"""
    b.flat((-29, 90, 7), (58, 0, 0), (0, -34, 0), 'hearth', wear=0); b.lamp((0, 66, 70), FIRE, 250, 2.7, False)
    b.beam((-76, 9, 20), (76, 9, 20), 56, 18, (0, 1, 0), CAP, end=CAP, **K); demon.mask(b, 0, 118, 3, 80, 102, 50, back=26, horns=1. if big else .5)
    glow_(b, (0, 186, 40), 90, 1.); b.box(-80, 0, -10, 80, 60, 36)
def bunker(b, k):
    """coal comes down a chute from somewhere above, whether anybody wants it or not"""
    for e in (-1, 1): b.beam((e * 96, 36, 0), (e * 96, 36, 124), 20, 72, (0, 1, 0), COAL, end=COAL, **K); b.beam((e * 96, 76, -2), (e * 96, 76, 130), 28, 12, (0, 1, 0), CAP, end=CAP, **K)
    b.beam((-88, 18, 116), (88, 18, 116), 16, 36, (0, 1, 0), 'planks', dens=.8, pal='pitch')
    b.patch(lambda u, v: (lambda x, z: np.stack([x, 20 + 66 * (1 - z / 112) ** .8 * (1 - .35 * (x / 86) ** 2) + 5 * noise(np.stack([x, 0 * x, z + 200 * k], -1), 26, 3, 9), z], -1))(-86 + 172 * u, 112 * v), (172, 130), 'coal', 9, 6, wear=0, dens=.9)
    b.four((-40, 290, 2), (40, 290, 2), (48, 168, 88), (-48, 168, 88), PLATE, **K); [b.four(*(P if e > 0 else P[::-1]), PLATE, two=True, **K) for e in (-1, 1) for P in [[(e * 40, 290, 2), (e * 40, 250, 0), (e * 48, 128, 60), (e * 48, 168, 88)]]]; b.four((-48, 168, 88), (48, 168, 88), (48, 128, 60), (-48, 128, 60), 'black', wear=0); b.beam((-58, 296, 6), (58, 296, 6), 22, 16, (0, 1, 0), OLD, end=OLD, **K); [chain(b, (e * 52, 330, 4), (e * 46, 172, 86), 8) for e in (-1, 1)]
    b.box(-106, 0, -10, 106, 82, 128)
def gate(b):
    """the way down to the Takings, when it's Link's turn"""
    [b.beam((e * 104, 214, 14), (e * 104, 0, 14), 46, 60, (0, 0, 1), CAP2, end=CAP, n=2, **K) for e in (-1, 1)]; b.beam((-150, 236, 18), (150, 236, 18), 70, 50, (0, 1, 0), CAP, end=CAP, **K); b.flat((-82, 214, 3), (164, 0, 0), (0, -214, 0), 'black', wear=0)
    [b.beam((x, 214, 16), (x, 12, 16), 11, 11, (0, 0, 1), OLD, **K) for x in np.linspace(-68, 68, 7)]; [b.tube([(x, 14, 16), (x, 1, 16)], [6, 1], IRON, 5, dens=.8) for x in np.linspace(-68, 68, 7)]; [b.beam((-84, h, 21), (84, h, 21), 7, 13, (0, 1, 0), OLD, end=OLD, **K) for h in (44, 104, 164)]
    [tusk(b, (e * 128, 252, 18), 84, 14, e * .45, .15) for e in (-1, 1)]; demon.mask(b, 0, 250, 54, 40, 44, back=30, horns=.6)
    for e in (-1, 1): chain(b, (e * 60, 330, 22), (e * 60, 214, 18), 13); b.frame(b.w((e * 160, 0, 0)), M=b.M); torch(b); b.frame(b.w((-e * 160, 0, 0)), M=b.M)
    b.box(-130, 0, -10, 130, 260, 40)
def boiler(b, y, H):
    curb(b, B_, 0, 360, y + H + 2, y, ('plate', dict(wide=52., high=62., rust=.8, hot_=.35)), False, dens=.95, vs=(0, .5, 1), wear=.5)
    for h, w in ((14, 26), (152, 12), (246, 14), (H - 16, 30)): b.turned([(B_, y + h + w / 2 + 3), (B_ + 11, y + h + w / 2), (B_ + 11, y + h - w / 2), (B_, y + h - w / 2 - 3)], CAP2 if h == 14 else OLD, 48, dens=.85)
    for j, a in enumerate(np.arange(0, 360, 60)): ringframe(b, B_, a, y, True); mouth(b, j % 2 == 0); b.frame()
    for j, a in enumerate((30, 90, 150, 210, 270, 330)):          # what leads off it
        ringframe(b, B_, a, y, True); b.tube([(0, H + 4, 40), (0, 210, 40), (0, 190, 30), (0, 184, -6)], [13, 13, 13, 13], OLD, 9, dens=.8); [b.turned([(13, h + 7), (19, h + 6), (19, h - 6), (13, h - 7)], IRON, 9, (0, 40), dens=.8) for h in (330, 262, 222)]
        w = (0, 262, 58); b.tube([(w[0] + 17 * np.cos(t), w[1] + 17 * np.sin(t), w[2]) for t in np.linspace(0, 6.2832, 11)], 3, ('metal', dict(pal='copper', rust=.4)), 5, up=(0, 0, 1)); [b.beam((w[0] - 17 * np.cos(t), w[1] - 17 * np.sin(t), w[2]), (w[0] + 17 * np.cos(t), w[1] + 17 * np.sin(t), w[2]), 3, skin=OLD) for t in (.5, 2.1)]; b.tube([(0, 262, 40), w], 4, OLD, 7)
        if j in (0, 3): b.disc((34, 180, 12), (0, 0, 1), 17, 'bone', sides=14, up=(0, 1, 0), wear=.3); b.tube([(34 + 18 * np.cos(t), 180 + 18 * np.sin(t), 12) for t in np.linspace(0, 6.2832, 15)], 3.4, OLD, 5, up=(0, 0, 1), dens=.9); b.beam((34, 180, 14), (45, 188, 14), 2.6, 1.4, (0, 0, 1), IRON); b.beam((34, 180, -4), (34, 180, 11), 26, 26, (0, 1, 0), OLD, **K)
        b.frame()
def fill(b, g, s):
    y, R, H = C.level(0), C.inner(0), C.HIGH[0]; g.wall(B_, 0, 360, y, y + H, 'iron', 'wall_nograb', False, n=48); boiler(b, y, H); r = np.random.default_rng(6)
    for j, a in enumerate((15, 65, 110, 155)): ringframe(b, R, a, y); bunker(b, j); b.frame()
    ringframe(b, R, 205, y); gate(b); b.frame()
    for d in (-20, 20):          # the track, from the gate to the last mouth
        A = np.linspace(-20, 245, 54); [b.tube([at(400 + d, a, y + 2.6) for a in A[i:i + 7]], 2.4, IRON, 4, up=(0, 1, 0), turn=45, dens=.8) for i in range(0, 53, 6)]
    for a in (-20, 245): ringframe(b, 400, a, y); b.beam((0, 14, -34), (0, 14, 34), 16, 28, (0, 1, 0), PITCH['skin'], pal='pitch', dens=.8); b.box(-9, 0, -34, 9, 26, 34); b.frame()
    for a, load in ((44, 'coal'), (56.5, 'coal'), (128, 'oregravel'), (222, 'oregravel')): ringframe(b, 400, a, y); city.prop_cart(b, load); b.box(-46, 0, -32, 46, 74, 32); b.frame()
    for a in (45, 100, 142, 222):          # pipes along the roof
        q = [at(B_ - 4, a, y + 296), at(300, a, y + 300), at(R + 4, a, y + 300)]; b.tube(q, 17, OLD, 9, dens=.7); [b.tube([at(d, a, y + 299), at(d + 14, a, y + 299)], 24, IRON, 9, caps=(1, 1), cap=IRON, dens=.7) for d in (290, 470, 630)]; ringframe(b, 520, a, y); b.beam((0, H, 0), (0, 298, 0), 7, skin=OLD, **K); b.frame()
    for a, x in ((40, 1.7), (88, 1.5), (176, 1.7), (232, 1.6), (246, 1.3)): ringframe(b, R - 60, a, y); prop(b, ('sacks', 'barrow', 'keg', 'barrow', 'keg')[(40, 88, 176, 232, 246).index(a)], (0, 0, 0), 40 * x, x); b.box(-30, 0, -30, 30, 44, 30); b.frame()
    for a in (88, 132, 180, 344): ringframe(b, R, a, y); torch(b, 170, 190, 1.7); b.frame()
    for a, h in ((36, 30), (86, 24), (140, 28), (236, 26)): p = at(330, a, y); heap(b, p[0], p[2], 26, h * .6, 'coal', y, a)          # what fell off the shovels
    ringframe(b, C.stair(0)[2] + 60, C.full(0) + .2, y)          # in the end of the stairs' foot: tools
    b.frame(b.w((0, 0, 0)), M=b.M @ yaw(90)); [(b.beam((x, 112, 8), (x + 4, 12, 16), 5, skin='timber', pal='old', dens=.8), b.beam((x + 4, 26, 15), (x + 5, 0, 17), 24, 4, (0, 0, 1), IRON, end=IRON, **K)) for x in (-36, 0, 36)]; b.beam((-62, 100, 5), (62, 100, 5), 10, 9, (0, 1, 0), OLD, end=OLD, **K); b.frame()
