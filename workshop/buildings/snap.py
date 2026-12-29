"""python workshop/buildings/snap.py OUT.png NAME...: makes each and takes two pictures of it in the game, side by side in time; seconds each"""
import subprocess, sys, os
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
H = os.path.dirname(os.path.abspath(__file__)); R = os.path.dirname(os.path.dirname(H)); W = os.path.join(R, 'out', 'workshop', 'buildings', 'try'); T = os.path.join(R, 'out', 'workshop', 'buildings', 'snap'); os.makedirs(T, exist_ok=True)
V = os.environ.get('VIEWS', '-330,170,560:0,115,0 430,280,330:0,105,0').split(); sys.path[:0] = [os.path.dirname(H)]; from buildings.sheet import IN, VIEWS; names = sys.argv[2:]
env = {l.split('=', 1)[0].split('"')[1]: l.split('=', 1)[1].strip().rstrip('"') for l in open(os.path.join(R, 'scripts', 'run', '_env.bat')) if l.startswith('set "') and '_NAME=' in l}; KIT = os.path.join(R, 'target', env['TARGET_NAME'], 'release', 'kit.exe')
OLD = 'cottage inn windmill stump toadstool perch witch boathouse hall boulder adobe tent'.split()
def far(n):
    """how far off to stand for all of it to be in the picture"""
    import numpy as np
    from buildings.sheet import make
    P = np.concatenate([c.mesh()[0] for c in make(n).charts if c.draw]); return max(1., float(np.linalg.norm(P.max(0) - P.min(0))) / 640)
def go(n):
    r = subprocess.run([sys.executable, os.path.join(H, 'try_.py'), n], capture_output=True, text=True, env={**os.environ, 'NUMBA_NUM_THREADS': '4'}); print(r.stdout[-300:], r.stderr[-1500:], flush=True)
    if r.returncode: return []
    o = []
    for i, v in enumerate(VIEWS.get(n, IN) if n.endswith('_in') else V):
        k = 1. if n.endswith('_in') else far(n) if n not in OLD else {'windmill': 1.75, 'perch': 1.7, 'inn': 1.2, 'witch': 1.35, 'toadstool': 1.12, 'hall': 1.15}.get(n, 1.); f, t = [','.join(str(float(x) * k) for x in q.split(',')) for q in v.split(':')]; p = os.path.join(T, f'{n}_{i}.png'); d = os.path.join(T, f'{n}_{i}'); os.makedirs(d, exist_ok=True); os.path.exists(p) and os.remove(p)
        q = subprocess.run([KIT, 'play', os.path.join(W, n), '--place', n, '--after', '20', '--picture', p, '--from', f, '--towards', t], cwd=R, capture_output=True, text=True, timeout=60, env={**os.environ, 'OOT_DATA_DIR': os.path.join(R, 'out', env['DATA_NAME']), 'OOT_SAVE_DIR': d})
        if os.path.exists(p): o.append(p)
        else: print(n, q.stdout[-500:], q.stderr[-800:])
    return o
with ThreadPoolExecutor(6) as ex: P = list(ex.map(go, names))
s = Image.new('RGB', (800 * len(V), 440 * len(names)))
for j, ps in enumerate(P):
    for i, p in enumerate(ps): s.paste(Image.open(p).convert('RGB').resize((800, 600)).crop((0, 80, 800, 520)), (i * 800, j * 440))
s.save(sys.argv[1])
