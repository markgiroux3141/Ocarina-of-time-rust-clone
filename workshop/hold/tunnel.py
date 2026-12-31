"""Where one place leads to the next: a tunnel that runs into the dark. The place changes well inside it, where there's nothing left to see, so nobody ever walks into a wall
that only looks like a way on; and whoever arrives walks out of the dark. A mouth is where it is and which way it leads:

    m = Mouth(x, y, z, facing)          facing: the way one walks on going out, as everywhere (0 north, 90 east)
    m.bore(b)                           its walls, floor and end, into a Build. The rock before it needs a hole as large as the mouth
    m.house(b)                          the stone gate round it, for a road through a hillside
    v.cut += [m.mound, m.slot]          that hillside, for climb.py's Vale: high enough over it, and open where it runs
    m.leave(id, to), m.arrive()         the exit's thing, and the start of whoever comes in here"""
import numpy as np
import paints
from buildings import skins
vec = lambda *a: np.array(a, float); sm = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((np.asarray(x, float) - a) / (b - a), 0, 1)); K_ = dict(dens=.8)
@paints.skin(1)
def gloom(q, at=(0, 0, 0), way=(0, 0, 1), long=300., of='sootwall', pal='coal', **_):
    """dressed stone (or flags) that the daylight reaches less and less of, and then none"""
    k = ((q.P - np.array(at)) @ np.array(way)) / long; c, h = skins.SKIN[of](q, pal=pal)[:2]; return c * (sm(.62, .0, k + .03 * q.n(40, 2, 1701)) ** 1.25)[..., None], np.broadcast_to(h, k.shape) * 1.
class Mouth:
    def __init__(s, x, y, z, facing, w=92., h=186., long=300., slope=(35., 80.)):
        """w: half its width; slope: how far beside its walls the hillside begins to rise, and has risen"""
        s.o, s.facing, s.w, s.hi, s.long, s.slope = vec(x, y, z), facing % 360, w, h, long, slope; a = np.radians(facing); s.d, s.r = vec(np.sin(a), 0, -np.cos(a)), vec(np.cos(a), 0, np.sin(a))
    def frame(s, b): return b.frame(s.o, -s.facing)          # x to the right of whoever looks out of it, z towards who comes
    def way(s, x, z): X, Z = np.asarray(x, float) - s.o[0], np.asarray(z, float) - s.o[2]; return X * s.d[0] + Z * s.d[2], X * s.r[0] + Z * s.r[2]
    # ---- the hill
    def mound(s, x, z, y): a, q = s.way(x, z); up = s.o[1] + 330 + .35 * np.maximum(a, 0); return y + np.maximum(up - y, 0) * sm(10, 130, a) * sm(s.w + 560, s.w + 200, np.abs(q)) * sm(s.long + 900, s.long + 400, a)
    def slot(s, x, z, y): a, q = s.way(x, z); return y + (s.o[1] - 5 - 18 * sm(10, 60, a) - y) * sm(s.w + s.slope[1], s.w + s.slope[0], np.abs(q)) * sm(-240, -60, a) * sm(s.long + 95, s.long + 30, a)
    def cover(s, b, high, skin, dens=.5):
        """the hillside over it. high(x, z): the ground without the slot"""
        from front import Chart; e, a0, a1 = s.w + s.slope[1] + 30, 60., s.long + 150
        def P(u, v): q, a = (2 * u - 1) * e, a1 + (a0 - a1) * v; x, z = s.o[0] + s.d[0] * a + s.r[0] * q, s.o[2] + s.d[2] * a + s.r[2] * q; return np.stack([x, np.maximum(high(x, z) + 3, s.o[1] + s.hi + 40), z], -1)
        b.frame(); b.add(Chart(P, (2 * e, a1 - a0), skin, np.linspace(0, 1, 9), np.linspace(0, 1, 9), wear=0, dens=dens, solid='wall_nograb'))
    # ---- the tunnel
    def bore(s, b, floor=('slabfloor', 'slag'), wall=('sootwall', 'coal'), front=0.):
        """front: how far before the mouth its floor begins"""
        w, h, l = s.w, s.hi, s.long; s.frame(b); g = lambda k: ('gloom', dict(at=tuple(s.o), way=tuple(s.d), long=l, of=k[0], pal=k[1])); k = dict(wear=0, dens=1.); n = np.linspace(0, 1, 7)
        b.flat((-w, h, 0), (0, 0, -l), (0, -h - 6, 0), g(wall), solid='wall_nograb', **k); b.flat((w, h, -l), (0, 0, l), (0, -h - 6, 0), g(wall), solid='wall_nograb', **k); b.flat((-w, h, 0), (2 * w, 0, 0), (0, 0, -l), g(wall), solid='wall_nograb', **k); b.flat((-w, 0, -l), (2 * w, 0, 0), (0, 0, l + front), g(floor), solid='stone', **k); b.flat((-w, h, -l), (2 * w, 0, 0), (0, -h - 6, 0), 'black', solid='wall_nograb', wear=0, dens=.2); return b.frame()
    def posts(s, b, deep=48.):
        """what holds it open in front: two posts, what lies across them, tusks and lanterns"""
        from front import tusk, lantern, CAP, CAP2; w, h = s.w, s.hi; s.frame(b); [b.beam((e * (w + 8), h + 6, 20), (e * (w + 14), -20, 26), 40, 46, (0, 0, 1), CAP, end=CAP, **K_) for e in (-1, 1)]; b.beam((-w - 44, h + 24, 18), (w + 44, h + 24, 18), 52, 40, (0, 1, 0), CAP2, end=CAP2, **K_); [tusk(b, (e * (w + 20), h + 40, 26), 92, 14, e * .5, .2) for e in (-1, 1)]; [lantern(b, (e * (w + 8), h - 14, 46), 10, 1.8, 190, 1.7) for e in (-1, 1)]
        [b.box(min(e * w - 6 * e, e * (w + 34)), -10, 0, max(e * w - 6 * e, e * (w + 34)), h, deep) for e in (-1, 1)]; return b.frame()
    def house(s, b, wide=None, deep=150.):
        """a wall of blocks across the end of the valley, with the mouth in it"""
        from front import block, cloth, COAL, CAP, CAP2; w, h = s.w, s.hi; W = wide or w + s.slope[1] + 50; s.posts(b); s.frame(b); k = dict(solid='wall_nograb')
        for e in (-1, 1): x0, x1 = sorted((e * (w + 4), e * W)); block(b, x0, x1, -deep, 0, -70, h + 60, COAL, **k); b.beam((e * (W - 24), h + 76, -deep / 2), (e * (W - 30), -70, -deep / 2), 74, deep + 34, (0, 0, 1), CAP, end=CAP, **K_); cloth(b, e * (w + W - 30) / 2, h + 34, 5, 62, 128)
        block(b, -w - 6, w + 6, -deep, 0, h + 4, h + 60, COAL, solid=None); b.beam((-W - 14, h + 78, -deep / 2 + 6), (W + 14, h + 78, -deep / 2 + 6), deep + 34, 36, (0, 1, 0), CAP2, end=CAP2, n=4, **K_); return b.frame()
    # ---- the game
    def at(s, a, up=0.): return [round(float(v), 1) for v in s.o + s.d * a + [0, up, 0]]
    def leave(s, id, to): return dict(id=id, prefab='exits/box', at=s.at(130 if s.long > 200 else 110, -40), facing=round(s.facing, 1), settings=dict(to=to, size=[round(2 * s.w), 300, 60]))
    def arrive(s): return dict(at=s.at(45, 4), facing=round((s.facing + 180) % 360, 1), walks_in=True)
