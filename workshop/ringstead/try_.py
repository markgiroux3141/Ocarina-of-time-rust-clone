"""python workshop/ringstead/try_.py OUT.png NAME...: each by itself on wet earth under a grey sky, two pictures of it; YARD views by VIEWS. No window"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
H = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [H, os.path.dirname(H)]; R = os.path.dirname(os.path.dirname(H)); T = os.path.join(R, 'out', 'workshop', 'ringstead', 'try'); os.makedirs(T, exist_ok=True)
SKY = dict(sun=(.45, .80, .55), light=dict(sun_col=(.60, .60, .58), sky_col=(.74, .79, .86), bounce=(.33, .32, .29)))
def find(n):
    import objects.skins3, cots, stone, things
    return next(getattr(m, n) for m in (cots, stone, things) if getattr(getattr(m, n, None), '__module__', '') == m.__name__)
def build(n):
    from worn import np, vec, Build, Chart; from buildings.site import Site; import buildings.form as form
    form.DENS *= float(os.environ.get('DENS', .8)); import things; b = things.both(find(n)()); P = np.concatenate([c.mesh()[0] for c in b.charts if c.draw and len(c.mesh()[0])]); lo, hi = P.min(0), P.max(0); W = os.path.join(T, n); s = Site(n, weather=dict(moss=.12, green=.35, damp=.8, grime=.7), **SKY); g = Build(); S = max(2400, 3 * float((hi - lo).max())); g.add(Chart(lambda u, v: np.stack([(u - .5) * S, 0 * u, (v - .5) * S], -1), (S, S), 'soil_', np.linspace(0, 1, 9), np.linspace(0, 1, 9), solid='ground', wear=0, dens=.5)); s.add(g, np.eye(3), vec(0, 0, 0), vec(0, 0, 0), None, 'ground')
    s.put(b, name='house', gone=True); s.write(W, 'kakariko_village', spawn=dict(at=[0, 0, float(hi[2]) + 120], facing=0), lights=False, time_passes=False, things=[dict(id='grey', prefab='air/storm', at=[0, 0, 0], settings=dict(reach=20000, rain=0, thunder=False, greys=.25, tint='#a4a8ae'))]); json.dump(dict(format=1, name='try', start=dict(place=n, link='child', time='11:00')), open(os.path.join(W, 'project.json'), 'w')); json.dump([lo.tolist(), hi.tolist()], open(os.path.join(W, 'size.json'), 'w')); print(n, 'size', (hi - lo).round())
def go(n):
    r = subprocess.run([sys.executable, os.path.abspath(__file__), '--build', n], capture_output=True, text=True, env={**os.environ, 'NUMBA_NUM_THREADS': '3'}); print(r.stdout[-260:].strip(), r.stderr[-1500:], flush=True)
    if r.returncode: return []
    from buildings.photo import KIT, env; import numpy as np; lo, hi = map(np.array, json.load(open(os.path.join(T, n, 'size.json')))); c = (lo + hi) / 2; k = float(np.linalg.norm((hi - lo) * [1, 1.1, 1])); o = []
    for i, v in enumerate(os.environ.get('VIEWS', '-30,14,.92 40,20,.92').split()):
        a, e, d = map(float, v.split(',')); a, e = np.radians(a), np.radians(e); q = c + np.array([np.sin(a) * np.cos(e), np.sin(e), np.cos(a) * np.cos(e)]) * k * d; f = lambda p: ','.join(f'{x:.0f}' for x in p); p = os.path.join(T, f'{n}_{i}.png'); d_ = p[:-4]; os.makedirs(d_, exist_ok=True); os.path.exists(p) and os.remove(p); r = subprocess.run([KIT, 'play', os.path.join(T, n), '--place', n, '--after', '24', '--picture', p, '--from', f(q), '--towards', f(c - [0, k * .04, 0])], cwd=R, capture_output=True, text=True, timeout=90, env={**os.environ, 'OOT_DATA_DIR': os.path.join(R, 'out', env['DATA_NAME']), 'OOT_SAVE_DIR': d_}); o.append(p) if os.path.exists(p) else print(n, r.stdout[-300:], r.stderr[-600:])
    return o
if __name__ == '__main__':
    if sys.argv[1] == '--build': build(sys.argv[2]); sys.exit()
    from PIL import Image
    N = sys.argv[2:]; V = len(os.environ.get('VIEWS', 'a b').split()); C = int(os.environ.get('ROW', 2))
    with ThreadPoolExecutor(4) as ex: P = list(ex.map(go, N))
    s = Image.new('RGB', (720 * V * (C if len(N) > 1 else 1), 480 * -(-len(N) // C)))
    for j, ps in enumerate(P):
        for i, p in enumerate(ps): s.paste(Image.open(p).convert('RGB').resize((720, 540)).crop((0, 40, 720, 520)), ((j % C) * V * 720 + i * 720, j // C * 480))
    s.save(sys.argv[1])
