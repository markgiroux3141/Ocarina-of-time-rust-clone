"""What people put between their houses."""
from buildings.parts import *
def well():
    b = Build(211); q = dict(skin=('rubble', dict(size=(20, 13, 20), pal='grey'))); b.lathe([(46, 40), (48, 0)], sides=14, solid='wall_nograb', **q); b.tube([(0, 40, 0), (0, -30, 0)], 34, 'soot', 14, inward=True); b.turned([(34, 40), (36, 45), (49, 45), (50, 39)], ('slabstone', dict(pal='grey')), 14); b.disc((0, 6, 0), (0, 1, 0), 35, ('water', dict(pal=('#04090a', '#0a1a1e', '#143038', '#2c5458', '#6a9a94'))), sides=14); b.box(-30, 0, -30, 30, 42, 30)
    for s in (-1, 1): b.beam((s * 44, 118, 0), (s * 44, 0, 0), 8, pal='dark'); b.four((-60, 142, 0) if s > 0 else (60, 142, 0), (60, 142, 0) if s > 0 else (-60, 142, 0), (60, 106, s * 46) if s > 0 else (-60, 106, s * 46), (-60, 106, s * 46) if s > 0 else (60, 106, s * 46), ('shingles', dict(row=13., wide=11.)), np.linspace(0, 1, 5), (0, .5, 1), bulge=-4); b.four((60, 139, 0) if s > 0 else (-60, 139, 0), (-60, 139, 0) if s > 0 else (60, 139, 0), (-60, 103, s * 46) if s > 0 else (60, 103, s * 46), (60, 103, s * 46) if s > 0 else (-60, 103, s * 46), 'planks', pal='dark'); b.beam((s * 56, 140, 0), (s * 56, 105, 44), 5, pal='dark'); b.beam((s * 56, 140, 0), (s * 56, 105, -44), 5, pal='dark')
    b.beam((-62, 142, 0), (62, 142, 0), 7, 7, pal='dark'); b.tube([(-48, 86, 0), (56, 86, 0)], 5, 'timber', 8, up=(0, 1, 0), pal='oak', caps=(1, 1)); b.beam((58, 86, 0), (58, 70, 0), 3, skin='iron'); b.beam((56, 70, 0), (70, 70, 0), 3, skin='iron'); b.beam((4, 84, 0), (4, 62, 0), 1.6, skin='rope', ends=(0, 0)); b.turned([(9, 62), (7, 46)], ('planks', dict(wide=5.)), 9, (4, 0)); b.disc((4, 60, 0), (0, 1, 0), 8.6, 'black', sides=9); b.lathe([(9.2, 59), (9, 56)], 'iron', 9, (4, 0)); return b
def signpost(kinds=((12, 1), (-24, -1)), pal='old'):
    b = Build(213); b.beam((1, 84, 0), (0, -6, 0), 8, pal=pal, n=2)
    for i, (t, s) in enumerate(kinds): b.frame((0, 0, 0), t); y = 74 - 19 * i; b.beam((-14 * s, y, 5), (44 * s, y + 1, 5), 3, 14, (0, 1, 0), 'planks', pal='pale', along='u', wide=14.); b.beam((44 * s, y + 1, 5), (55 * s, y + 1, 5), 3, 10, (0, 1, 0), 'planks', pal='pale', along='u', taper=.2); b.frame()
    b.box(-5, 0, -5, 5, 80, 5); return b
def lamppost(h=112): b = Build(217); b.beam((0, h, 0), (0, -6, 0), 8, pal='dark', n=2); b.beam((-4, h - 6, 0), (30, h - 4, 0), 6, 6, (0, 1, 0), pal='dark'); b.beam((0, h - 26, 0), (18, h - 8, 0), 4, pal='dark'); lantern(b, (24, h - 8, 0), 4, .8); b.box(-5, 0, -5, 5, h, 5); return b
def stall(cols=('#7a2a22', '#c8b080'), goods='pots'):
    b = Build(219); W, D = 72, 34
    for x in (-W, W): b.beam((x, 116, -D), (x, 0, -D), 6, pal='oak'); b.beam((x, 96, D), (x, 0, D), 6, pal='oak')
    b.patch(lambda u, v: np.stack([(u - .5) * 2 * (W + 12), 121 - 27 * v - 7 * np.sin(np.pi * v) * (.5 + .5 * np.cos(u * 6.28 * 3)), -D - 10 + (2 * D + 34) * v], -1), (2 * W + 24, 110), ('cloth', dict(cols=cols, wide=18., along='u')), 12, 4, two=True); b.flat((-W - 12, 94, D + 24), (2 * W + 24, 0, 0), (0, -13, 0), ('cloth', dict(cols=cols, wide=18., along='u')), two=True); b.beam((-W, 38, 0), (W, 38, 0), 2 * D, 5, (0, 1, 0), 'planks', pal='pale', solid='wood'); b.flat((-W, 36, D - 3), (2 * W, 0, 0), (0, -36, 0), 'planks', pal='old'); b.box(-W, 0, -D, W, 40, D, 'wood')
    if goods == 'pots': [pot(b, x, z, 40, s) for x, z, s in ((-54, -8, .9), (-32, 8, .6), (-14, -10, .7), (6, 8, .5), (24, -8, 1.), (52, 4, .8))]
    else:
        for x, c in ((-50, '#a83a24'), (-17, '#c08a2c'), (17, '#5c8030'), (50, '#8a4a7a')): crate(b, x, 0, 40, 26, 0); [b.turned([(1, 74 + 4), (4.6, 74), (1, 74 - 4)], ('cloth', dict(cols=(c,), fold=.1, dirt=.3)), 7, (x + i * 8 - 8, j * 8 - 8), wear=0) for i in range(3) for j in range(3)]
    return b
def jetty(L=200, w=66, y=14):
    """boards over the water, from z = 0 outwards"""
    b = Build(223); b.flat((-w / 2, y, 0), (w, 0, 0), (0, 0, L), 'planks', solid='planks', pal='old', along='u', wide=13.); b.flat((-w / 2, y, L), (w, 0, 0), (0, -5, 0), 'timber', pal='old', along='u', solid='wood'); [b.flat((s * w / 2, y, L * (s > 0)), (0, 0, -L * s), (0, -5, 0), 'timber', pal='old', along='u', solid='wood') for s in (-1, 1)]
    for z in np.arange(20, L + 1, 62):
        for s in (-1, 1): b.beam((s * (w / 2 + 2), y + 20 + rng_(b), z), (s * (w / 2 + 3), -70, z), 8, pal='old', n=2)
    return b
def rng_(b): return b.r.uniform(-4, 9)
def fences(P, y=0., **k): b = Build(227); return fence(b, P, **k)
