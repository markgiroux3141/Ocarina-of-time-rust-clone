"""The stone people's door in the quarry's wall. It's made in workshop/spall/gate.py, once, and stands where shape.py cut a niche for it."""
import hashlib, os, subprocess, sys
import numpy as np
from where import *
from shape import GATE, GATE_R, gate_at
def made():
    f = os.path.join(SHOP, 'spall'); h = hashlib.sha1(b''.join(open(os.path.join(f, n), 'rb').read() for n in ('gate.py', 'paint.py')) + os.environ.get('DRAFT', '').encode()).hexdigest()[:12]; p = os.path.join(KEEP, f'gate_{h}.npz')
    if not os.path.exists(p): env = {k: v for k, v in os.environ.items() if not k.startswith('WORKSHOP_')}; subprocess.run([sys.executable, os.path.join(f, 'gate.py'), p], check=True, env=env); [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith('gate_') and o != os.path.basename(p)]
    return np.load(p)
def build(o):
    d = made(); V, F, uv, page, n = (d[k] for k in ('V', 'F', 'uv', 'page', 'fn')); W = V @ GATE_R.T + GATE; low = V[F][..., 1].mean(1) < 215; kind = np.where(n[:, 1] > .6, 'stone', 'wall_nograb')
    for i in range(len([k for k in d.files if k.startswith('im')])):
        o.mat(f'gate{i}', d[f'im{i}'], wrap='clamp')
        for k in ('stone', 'wall_nograb'): m = (page == i) & low & (kind == k); o.add('gate', W, F[m], uv[m], 1., f'gate{i}', k)
        m = (page == i) & ~low; o.add('gate', W, F[m], uv[m], 1., f'gate{i}')
