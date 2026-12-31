"""What moves in the mines, each round its own middle, as takings.moving has it: its front looks to +z."""
from mines import *
from within import gear
import idol
def truck():
    b = Build(2); [b.beam((x, 13.5, -66), (x, 13.5, 66), 17.6, 6, (0, 1, 0), 'planks', pal=('mine', 'pitch', 'mine', 'dark', 'mine')[i], dens=.9) for i, x in enumerate((-37, -18.5, 0, 18.5, 37))]
    for e in (-1, 1): b.beam((e * 48, 11, -72), (e * 48, 11, 72), 7, 20, (0, 1, 0), OLD, end=OLD, **K); b.beam((-51, 11, e * 71), (51, 11, e * 71), 7, 20, (0, 1, 0), OLD, end=OLD, **K); [b.turned([(.1, 24), (4, 23), (4.6, 20)], IRON, 6, (e * 48, z), dens=1.) for z in (-60, -20, 20, 60)]; [b.tube([(e * 26, 9, z), (e * 34, 9, z)], 9, IRON, 10, up=(0, 1, 0), caps=(1, 1), cap=IRON, dens=.9) for z in (-42, 42)]; b.beam((e * 48, 58, -68), (e * 48, 18, -68), 6, 6, (0, 0, 1), OLD, end=OLD, **K)
    b.beam((-48, 56, -68), (48, 56, -68), 7, 7, (0, 1, 0), OLD, end=OLD, **K); lantern(b, (0, 57, -78), 0, 1.3, 140, 1.3); return b
def bucket():
    b = Build(3); [b.beam((-54, -4, z), (54, -4, z), 20.6, 8, (0, 1, 0), 'planks', pal=('mine', 'pitch', 'dark', 'mine', 'pitch')[i], dens=.9) for i, z in enumerate((-43, -21.5, 0, 21.5, 43))]; P = ('plate', dict(wide=37., high=20.))
    for e in (-1, 1): b.beam((e * 56, -8, -58), (e * 56, -8, 58), 6, 22, (0, 1, 0), P, end=OLD, **K); b.beam((-58, -8, e * 56), (58, -8, e * 56), 6, 22, (0, 1, 0), P, end=OLD, **K)
    for x in (-1, 1):
        for z in (-1, 1): b.beam((x * 53, 100, z * 53), (x * 53, -16, z * 53), 6, 6, (0, 0, 1), OLD, end=OLD, **K); b.beam((x * 4, 178, z * 4), (x * 53, 100, z * 53), 6, 6, (0, 1, 0), OLD, end=OLD, **K)
    b.beam((0, 262, 0), (0, 170, 0), 8, 8, (0, 0, 1), IRON, end=IRON, **K); b.turned([(3, 186), (13, 182), (13, 172), (3, 166)], OLD, 8, dens=.9); b.turned([(2, 274), (9, 268), (9, 254), (2, 248)], IRON, 8, dens=.9); return b
def press():
    """a face, as they'd have it: whoever stands under it sees who it is"""
    b = Build(4); S = ('slabstone', dict(pal='burnt')); b.beam((0, 206, 0), (0, 30, 0), 208, 116, (0, 0, 1), S, end=S, dens=.9, n=2); b.beam((0, 32, 0), (0, 0, 0), 216, 124, (0, 0, 1), ('plate', dict(wide=54., high=32., rust=.6)), end=('plate', dict(wide=36., high=31., rust=.4)), **K); b.beam((-108, 196, 0), (108, 196, 0), 124, 26, (0, 1, 0), OLD, end=OLD, **K); b.beam((0, 424, 0), (0, 206, 0), 58, 58, (0, 0, 1), 'shiny', wear=0, dens=.7); b.beam((0, 226, 0), (0, 206, 0), 88, 88, (0, 0, 1), OLD, end=OLD, **K)
    for t in (0, 180): b.frame((0, 0, 0), t); idol.mask(b, 0, 114, 57, 92, 84, 50, of=('slabstone', dict(pal='burnt')), k=1.6, back=4)
    b.frame()
    return b
def cage():
    b = Build(5); k = G.CAGE; [b.beam((-k + 2, -4, z), (k - 2, -4, z), 2 * k / 9 - 1.4, 8, (0, 1, 0), 'planks', pal=('mine', 'pitch', 'dark')[i % 3], dens=.8) for i, z in enumerate((np.arange(9) - 4) * 2 * k / 9)]; P = ('plate', dict(wide=59., high=34.))
    for e in (-1, 1):
        b.beam((e * (k - 3), -10, -k), (e * (k - 3), -10, k), 8, 22, (0, 1, 0), OLD, end=OLD, **K); b.beam((-k, -10, e * (k - 3)), (k, -10, e * (k - 3)), 8, 22, (0, 1, 0), OLD, end=OLD, **K); b.beam((e * (k - 5), 172, -k), (e * (k - 5), 172, k), 12, 18, (0, 1, 0), OLD, end=OLD, **K); b.beam((-k, 172, e * (k - 5)), (k, 172, e * (k - 5)), 12, 18, (0, 1, 0), OLD, end=OLD, **K); [b.beam((e * (k - 6), 172, c * (k - 6)), (e * (k - 6), -10, c * (k - 6)), 11, 11, (0, 0, 1), OLD, end=OLD, **K) for c in (-1, 1)]
        [b.beam((e * (k - 5), 150, z), (e * (k - 5), 120, z), 4, 4, (0, 0, 1), IRON, **K) for z in np.linspace(-90, 90, 9)]; b.beam((e * (k - 5), 120, -k), (e * (k - 5), 120, k), 6, 8, (0, 1, 0), OLD, end=OLD, **K); [chain(b, (e * (k - 6), 180, c * (k - 6)), (0, 420, 0), 9) for c in (-1, 1)]
    b.beam((-k, 178, 0), (k, 178, 0), 18, 14, (0, 1, 0), OLD, end=OLD, **K); chain(b, (0, 420, 0), (0, 760, 0), 12); lantern(b, (0, 172, 0), 10, 1.7, 230, 2.0); return b
def bridge():
    b = Build(6); L = (G.GAP[1] - G.GAP[0]) / 2 + 14; n = 18; [b.beam((-57, 1.4, z), (57, 1.4, z), 2 * L / n - 1.6, 7, (0, 1, 0), 'planks', pal=('mine', 'pitch', 'mine', 'dark')[i % 4], dens=.9) for i, z in enumerate((np.arange(n) + .5) * 2 * L / n - L)]; [b.beam((e * 40, -6, -L), (e * 40, -6, L), 12, 9, (0, 1, 0), OLD, end=OLD, n=2, **K) for e in (-1, 1)]; [b.beam((-60, -4, e * (L - 5)), (60, -4, e * (L - 5)), 10, 12, (0, 1, 0), OLD, end=OLD, **K) for e in (-1, 1)]; return b
def lever():
    """a bar of iron with a red head on it. What it stands in is painted with the rest (sockets)"""
    b = Build(7); b.beam((0, 66, 0), (0, 4, 0), 9, 7, (0, 0, 1), IRON, end=IRON, **K); b.turned([(5, 64), (8, 61), (8, 56), (5, 53)], OLD, 8, dens=1.); b.turned([(.1, 91), (7, 89), (12, 82), (12, 74), (7, 67), (4, 65)], 'knob', 10, wear=0, dens=1.3); return b
@paints.skin(3)
def knob(q, **_): c = ramp(.52 + .10 * q.n(6, 3, 1994), '#4a0804', '#a01a0c', '#e04a20', '#ff9a50', '#ffe0a0'); return c, 0 * q.U, dict(glow=c * .30)
def socket(b, x, y, z, turn): b.frame((x, y, z), turn); b.turned([(.1, 15), (20, 14), (25, 9), (27, -3)], ('plate', dict(wide=20., high=16.)), 10, dens=1.); b.beam((-19, 15, 0), (19, 15, 0), 11, 4, (0, 1, 0), 'black', end='black', wear=0); [b.beam((-20, 16, e * 8), (20, 16, e * 8), 4, 8, (0, 1, 0), OLD, end=OLD, **K) for e in (-1, 1)]; b.frame()
def drive():
    """a stand, and on it the brake that holds the wheel: struck, it lets go"""
    b = Build(8); b.beam((0, 74, -24), (0, -4, -24), 34, 22, (0, 0, 1), CAP, end=CAP, **K); b.beam((0, 16, -14), (0, -4, -14), 78, 52, (0, 0, 1), CAP2, end=CAP2, **K); b.tube([(0, 74, -34), (0, 74, 16)], 9, IRON, 8, up=(0, 1, 0), caps=(1, 1), cap=OLD, dens=.9); [b.beam((e * 30, 14, -24), (0, 66, -24), 9, 11, (0, 0, 1), OLD, end=OLD, **K) for e in (-1, 1)]; return b
def wheel_():
    b = gear(62, 12, 16, 4); [b.beam((np.cos(t) * 40, np.sin(t) * 40, 9), (np.cos(t) * 40, np.sin(t) * 40, 30), 9, 9, (0, 1, 0), 'knob', end='knob', wear=0, dens=1.2) for t in np.arange(4) * np.pi / 2 + .785]; return b
def great(): b = gear(105, 16, 28, 6); [b.beam((np.cos(t) * 66, np.sin(t) * 66, 11), (np.cos(t) * 66, np.sin(t) * 66, 19), 16, 16, (0, 1, 0), ('metal', dict(pal='brass', rust=.4)), end=('metal', dict(pal='brass', rust=.3)), **K) for t in np.arange(3) * 2.0944]; return b
def fill(s):
    L = G.curve(G.ROPEWAY + G.ROPEWAY[:1], 150); x, y, z, f = G.DRIVES['west']; a = np.radians(f)
    for n, m, p, f_ in (('truck', truck, (0, 3, 0), 0), ('bucket', bucket, L[0], 0), ('press', press, (0, G.BELT + 60, G.PRESS[0]), 0), ('cage', cage, (G.PIT[0], 0, G.PIT[1]), 0), ('bridge', bridge, (0, O_ + 6, 600), 0), ('lever', lever, (170, 0, 170), 45), ('drive', drive, (105, 0, 330), 90), ('wheel', wheel_, (105, 74, 330), 90), ('great', great, (-530, 600, -925), 180)): s.put(n, m(), p, f_)
