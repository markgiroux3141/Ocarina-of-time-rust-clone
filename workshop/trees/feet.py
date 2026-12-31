"""Do the trees stand on the ground? python workshop/trees/feet.py WORLD PLACE ...

Trees are `copies`, which craft/stands.py doesn't see. This looks at the ground under eight points of each one's foot, and names those that reach it nowhere near."""
import json, os, sys
import numpy as np
SHOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path[:0] = [os.path.join(SHOP, 'craft')]
from rays import Rays
def look(world, place):
    m = os.path.join(world, 'places', place, 'model', 'level.json'); d = json.load(open(m, encoding='utf8')); T = []
    for o in d['objects']:
        if not o.get('render', True) or any(k in o['name'] for k in ('grass', 'flower', 'tuft')): continue
        V = np.array(o['verts'], float).reshape(-1, 3)[np.array(o['tris'], int).reshape(-1, 3)]; T.append(np.stack([V[..., 0], V[..., 2], -V[..., 1]], -1))
    R = Rays(np.concatenate(T)); bad = n = 0
    for c in d.get('copies', []):
        k = os.path.join(world, 'models', c['models'][0] + '.key'); q = json.load(open(k)) if os.path.exists(k) and open(k).read(1) == '{' else None
        if not q: continue          # a crown on a tree made by hand
        for x, z, y, _t, s, *_ in c['at']:
            z = -z; a = np.arange(8) * np.pi / 4; r = q['info']['foot'] * s; P = np.stack([x + r * np.cos(a), 0 * a + y + 420., z + r * np.sin(a)], 1); g = y + 420. - R.far(P, [0, -1., 0], 1500.); air = float(np.max(y - 14 * s - g)); under = float(np.min(g) - y); n += 1
            if air > 2 or under > 60 * s: bad += 1; print(f'  {c["models"][0]} at {x:.0f}, {y:.0f}, {z:.0f} (size {s}):', f'{air:.0f} in the air' if air > 2 else f'{under:.0f} deep in the ground')
    print(f'{place}: {n} trees, ' + (f'{bad} to look at' if bad else 'all stand on the ground')); return bad
if __name__ == '__main__':
    w = sys.argv[1]; w = w if os.path.isdir(w) else os.path.join(os.path.dirname(SHOP), 'out', 'worlds', w); sys.exit(bool(sum(look(w, p) for p in sys.argv[2:])))
