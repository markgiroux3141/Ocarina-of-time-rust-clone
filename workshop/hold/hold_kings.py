"""The old kings, cut out of the wall as the masons cut everything: with as few blows as it takes."""
from dwell import *
def king(b, x, z, turn, i=0):
    """a block with a face, a beard, and both hands on what he ruled with. 170 high, the wall at his back; he looks to +z before he's turned"""
    q = b.M, b.at; b.frame(b.w((x, 0, z)), 0, b.M @ yaw(turn)); S = (CAP, CAP2, ('slabstone', dict(pal='slag')))[i % 3]; k = dict(skin=S, end=S, dens=.8); B = lambda p, r, w, d, up=(0, 0, 1), **o: b.beam(p, r, w, d, up, **{**k, **o})
    B((0, 20, 0), (0, 0, 0), 66, 62, skin=COAL, end=CAP); B((0, 92, -4), (0, 20, 0), 46, 34, taper=1.18); B((0, 116, -6), (0, 78, -6), 64, 34, taper=.8)          # what he stands on, his robe, his shoulders
    [B((e * 34, 112, -4), (e * 30, 66, 6), 17, 20) for e in (-1, 1)]; [B((e * 30, 68, 8), (e * 7, 74, 22), 14, 14, (0, 1, 0)) for e in (-1, 1)]
    B((0, 146, 0), (0, 114, 0), 34, 32); B((-19, 138, 14), (19, 138, 14), 9, 9, (0, 1, 0)); B((0, 135, 19), (0, 125, 21), 8, 9); [b.flat((e * 8.5 - 4.5, 133, 16.4), (9, 0, 0), (0, -5, 0), ('bright', dict(k=.7)), wear=0) for e in (-1, 1)]
    b.four((-14, 121, 17), (14, 121, 17), (7, 82, 24), (-7, 82, 24), S, dens=1.) ; [b.four(*((( e * 14, 121, 17), (e * 14, 121, 4), (e * 7, 82, 14), (e * 7, 82, 24)) if e > 0 else ((-14, 121, 4), (-14, 121, 17), (-7, 82, 24), (-7, 82, 14))), S, dens=1.) for e in (-1, 1)]          # brow, nose, eyes, beard
    B((-20, 150, 0), (20, 150, 0), 36, 8, (0, 1, 0), skin=OLD, end=OLD); n = (3, 5, 4)[i % 3]; [b.tube([(xx, 168 if j % 2 == 0 else 162, 15), (xx, 152, 15)], [.6, 4], OLD, 5) for j, xx in enumerate(np.linspace(-15, 15, n))]          # a crown of nails
    if i % 3 == 0: B((0, 84, 27), (0, 22, 27), 6, 6, skin='timber', end=OLD); B((-19, 90, 27), (19, 90, 27), 15, 17, (0, 1, 0), skin=PLATE, end=PLATE)          # a hammer, a sword, a key
    elif i % 3 == 1: B((0, 78, 27), (0, 22, 27), 9, 3, skin=OLD, end=OLD); B((-13, 79, 27), (13, 79, 27), 5, 5, (0, 1, 0), skin=OLD, end=OLD); B((0, 94, 27), (0, 80, 27), 4, 4, skin='timber', end=OLD)
    else: B((0, 80, 27), (0, 24, 27), 5, 5, skin=OLD, end=OLD); b.tube([(9 * np.cos(t), 88 + 9 * np.sin(t), 27) for t in np.linspace(0, 6.2832, 11)], 2.4, OLD, 5, up=(0, 0, 1)); [B((2, y, 27), (14, y, 27), 4, 5, (0, 1, 0), skin=OLD, end=OLD) for y in (28, 36)]
    glow_(b, (0, 128, 44), 60, .5); return b.frame(q[1], 0, q[0])
