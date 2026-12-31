"""The Hold's lowest gate: what one sees of it from the field, where the north road goes into the mountain. The other side of the same tunnel is the lower end of the mile (climb.py).
It's painted here, as the mile is, and stands in the field: python workshop/hold/fieldgate.py make FOLDER writes its model there, about the middle of its threshold, looking south; workshop/field/north.py asks for it."""
import json, os, sys
import numpy as np
os.environ.update(WORKSHOP_WORLD='hold', WORKSHOP_PLACE='mile')
HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path[:0] = [p for p in (HERE, os.path.join(SHOP, 'craft'), SHOP) if p not in sys.path]
import greenmile as GM
from greenmile import Mile, Build, Chart, vec, yaw, tusk, block, boulder, lantern, cloth, mossline, beacon, OLDS, COAL, CAP, K, C, S
from tunnel import Mouth
GATE = Mouth(0, 0, 0, 0)          # its size is the mile's own: the field cuts its hillside to fit (field/north.py)
class Gate(Mile):
    ME, NAME, OF = 'fieldgate.py', 'fieldgate', Mile.OF + ('fieldgate.py',)
    def __init__(s): super().__init__(); s.sun = (.42, .86, .46); s.light = dict(sun_col=(1.40, 1.26, .92), sky_col=(.84, .92, .95), bounce=(.40, .42, .32)); s.weather = {**s.weather, **dict(moss=.62, green=.4)}
    def light_(s):
        import front, land          # the hill behind it, and the ground, keep the light off too
        g = np.linspace(-900, 900, 37); x, z = np.meshgrid(g, np.linspace(-700, 700, 29)); y = GATE.slot(x, z, GATE.mound(x, z, 0 * x)); P = np.stack([x, y, z], -1).reshape(-1, 3); i = np.arange(29 * 37).reshape(29, 37); a, b, c, d = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel(), i[1:, :-1].ravel(); F = np.concatenate([np.stack([a, c, b], 1), np.stack([a, d, c], 1)])
        solid = [V[F_] for (c, *_, n), (V, F_, _u) in zip(s.charts, s.meshes) if len(F_) and c.draw and not (c.two or c.k.get('clear') or n.startswith('model:'))] + [X[F_] for X, F_, _n in s.stand] + [P[F]]; return front.Dusk(np.concatenate(solid), None, sun=s.sun, **s.light)
    def stand_out(s, o): pass
def whole():
    s = Gate(); b = Build(16); GATE.bore(b); GATE.house(b); s.put_(b, 'gate'); b = Build(7)
    for e, who, k in ((-1, 'gateplate', 1.7), (1, 'hobnail', 1.95)):          # two who've stood there longest
        p = vec(e * 330, 14, 190); a = -e * 16; s.father(who, p, k, yaw(a)); w = 46 * k; b.frame((p[0], 0, p[2]), a); mossline(b, (-w * .95, 0, 0), (w * .95, 0, 0), w * 1.7, 44, (0, 1, 0), n=2, dens=.8); b.box(-w, -30, -w, w, 100 * k, w); b.frame()
    r = np.random.default_rng(9)
    for x, z, q, i in ((-258, 40, 44, 3), (-300, -30, 70, 4), (262, 30, 52, 5), (318, -40, 78, 6), (-420, 90, 34, 7), (430, 70, 30, 8), (236, 96, 22, 9)): b.frame((x, -q * .18, z)); boulder(b, q, i); b.frame()
    for e in (-1, 1): beacon(s, b, e * 128, 0, 330, 0)
    s.put_(b, 'gate'); return s
def make(path):
    from land import Level
    f = os.path.join(path, 'made.txt'); s = whole(); k = s.key() if hasattr(s, 'key') else ''
    if os.path.exists(f) and open(f).read() == k: return
    s.paint(); o = Level(path); s.pack(o, [i for i, c in enumerate(s.charts) if not c[3].startswith('model:')]); s.flows(o)
    for P, q in s.boxes:
        for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): t = P[a]; n = np.cross(t[1] - t[0], t[2] - t[0]); t = t if n @ (t.mean(0) - P.mean(0)) > 0 else t[::-1]; o.add('gate_boxes', t, [[0, 1, 2], [0, 2, 3]], solid=q)
    o.save('fieldgate', (0, 0, 300)); open(f, 'w').write(k); print('  the gate:', sum(len(x) for q in o.objs.values() if q.get('render', True) for x in q['tris']), 'triangles')
if __name__ == '__main__': make(sys.argv[2]) if sys.argv[1] == 'make' else whole().part(int(sys.argv[1]), sys.argv[2])
