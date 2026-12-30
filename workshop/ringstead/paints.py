"""The paint is what takes long, so it's shared out among several programs, and kept for as long as what it was made from stays the same.

    python workshop/ringstead/paints.py --share PLACE I N OUT.pkl     what one of them does"""
import glob, hashlib, os, pickle, subprocess, sys, time
H = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(H); W_ = [H, SHOP, *(os.path.join(SHOP, d) for d in ('craft', 'concepts', 'underfield'))]; sys.path[:] = W_ + [p for p in sys.path if p not in W_]; os.environ.setdefault('WORKSHOP_WORLD', 'ringstead')
ROOT = os.path.dirname(SHOP); KEEP = os.path.join(ROOT, 'out', 'workshop', 'ringstead'); os.makedirs(KEEP, exist_ok=True); DRAFT = bool(os.environ.get('DRAFT')); MANY = int(os.environ.get('SHARES', 8))
FROM = dict(ringstead=('worn', 'cots', 'stone', 'things', 'town'), catacombs=('worn', 'cots', 'stone', 'things', 'within', 'under'))      # an inside also has its own file
def of(name): h = hashlib.sha1(b'draft' if DRAFT else b'whole'); [h.update(open(os.path.join(H, f + '.py'), 'rb').read()) for f in FROM.get(name, ('worn', 'cots', 'stone', 'things', 'within'))]; return h.hexdigest()[:12]
def make(name):
    import buildings.form as form
    form.DENS *= .45 if DRAFT else 1.
    if name == 'ringstead': import town; return town.town()
    if name == 'catacombs': import under; return under.make()
    import within; return within.make(name)
def form_dens(): import buildings.form as form; return form.DENS
def shared(s):
    """every chart's picture, from as many programs as there are shares"""
    t = time.time(); p = os.path.join(KEEP, f'paint_{s.name}_{of(s.name)}.pkl'); s.meshes = [c.mesh() for c, *_ in s.charts]
    if not os.path.exists(p):
        n = MANY if s.name in FROM else 1; q = [f'{p}.{i}of{n}' for i in range(n)]; e = {**os.environ, 'NUMBA_NUM_THREADS': str(max(2, 8 // n)), 'OMP_NUM_THREADS': '1', 'OPENBLAS_NUM_THREADS': '1'}; run = [subprocess.Popen([sys.executable, os.path.abspath(__file__), '--share', s.name, str(i), str(n), f], env=e) for i, f in enumerate(q) if not os.path.exists(f)]
        if any([r.wait() for r in run]): sys.exit(f'{s.name}: a share of the paint failed')
        pics = {}; [pics.update(pickle.load(open(f, 'rb'))) for f in q]; [os.remove(f) for f in glob.glob(os.path.join(KEEP, f'paint_{s.name}_*.pkl*'))]; pickle.dump(pics, open(p, 'wb'), 4)
    s.pics = pickle.load(open(p, 'rb')); print(f'{s.name}: {len(s.pics)} of {len(s.charts)} charts painted, {sum(len(m[1]) for m in s.meshes)} triangles, {time.time() - t:.0f} s', flush=True)
if __name__ == '__main__':
    _, _, name, i, n, out = sys.argv; i, n = int(i), int(n); s = make(name); from buildings.site import Site; import numpy as np
    area = [float(np.prod(c.size)) * c.dens ** 2 * c.draw for c, *_ in s.charts]
    load = [0.] * n; mine = set()
    for j in np.argsort(area)[::-1]:
        k = int(np.argmin(load)); load[k] += min(area[j], 2040. ** 2 / form_dens() ** 2) + 400; k == i and mine.add(int(j))
    for j, (c, *_) in enumerate(s.charts): c.draw = c.draw and j in mine
    s.movers = {**s.movers, **{k: (None, 0, dict(script='')) for k in getattr(s, 'mine', {})}}; Site.paint(s); pickle.dump(s.pics, open(out + '~', 'wb'), 4); os.replace(out + '~', out)
