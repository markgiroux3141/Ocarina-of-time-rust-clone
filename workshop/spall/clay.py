"""The bare shape, in seconds and without the game: python workshop/spall/clay.py OUT.png [fine] VIEW...   VIEW: x,y,z:tox,toy,toz[:fov]
Only the rock and the houses, in grey, with a lamp where the forge, the shaft and the mine are. The meshes are kept beside the picture until shape.py changes."""
import hashlib, os, sys
SHOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path[:0] = [os.path.join(SHOP, 'craft'), os.path.dirname(os.path.abspath(__file__))]
import numpy as np
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
from shape import *
from rays import Rays
KEEP = os.path.join(os.path.dirname(SHOP), 'out', 'workshop', 'spall_clay'); LAMPS = (((70, 150, 560), (1, .5, .2), 240), ((0, 420, 0), (.8, .85, .8), 330), ((1000, 80, -20), (.6, .35, 1), 300), ((-840, 270, 0), (.7, .6, .4), 200), ((48, 180, -468), (1, .6, .3), 120))
def part(n, fine):
    f, h, lo, hi, s, k, _ = HOUSES[n] if n != 'cave' else (solid, (0, 0, 0, 0), LO, HI, 13. if fine else 20., 32000, 0); s = s if fine or n == 'cave' else s * 1.4; g = os.path.join(KEEP, n + '_' + hashlib.sha1((open(os.path.join(SHOP, 'spall', 'shape.py')).read().split('def ' + f.__name__)[1].split('\ndef ')[0] if n != 'cave' else open(os.path.join(SHOP, 'spall', 'shape.py')).read().split('# ---------------------------------------------------------------- the houses')[0]).encode() + repr((h, s, k)).encode()).hexdigest()[:12] + '.npy')
    if not os.path.exists(g): os.makedirs(KEEP, exist_ok=True); [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith(n + '_')]; V, F = carve.thin(*carve.pieces(*carve.mesh(f, lo, hi, s), 60), k); np.save(g, (V @ turned(h[3]).T + np.array(h[:3]))[F])
    return np.load(g)
def draw(R, N, a, b, fov=60, w=800, h=600):
    a, b = np.array(a, float), np.array(b, float); f = b - a; f /= np.linalg.norm(f); r = np.cross(f, (0, 1, 0)); r /= np.linalg.norm(r); u = np.cross(r, f); t = np.tan(np.radians(fov / 2)); x, y = np.meshgrid((np.arange(w) + .5) / w * 2 - 1, 1 - (np.arange(h) + .5) / h * 2); D = (f + (x * t * w / h)[..., None] * r + (y * t)[..., None] * u).reshape(-1, 3); D /= np.linalg.norm(D, axis=1)[:, None]
    O = np.broadcast_to(a, D.shape); d = R.far(O, D, 9000.); P = O + D * (d - .5)[:, None]; e = 1.2; q = P.reshape(h, w, 3); n = np.cross(np.gradient(q, axis=0), np.gradient(q, axis=1)); n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9); n = n.reshape(-1, 3); n = np.where((n * D).sum(1)[:, None] > 0, -n, n); L = np.full((len(P), 3), .16) * (.8 + .4 * n[:, 1:2])
    for p, c, rr in LAMPS: v = np.array(p, float) - P; l = np.linalg.norm(v, axis=1); k = R.far(P + n * e, v / l[:, None], 9000.) > l - 4; L += (np.clip((v / l[:, None] * n).sum(1) * .85 + .15, 0, 1) * k * 1.7 / (1 + (l / rr) ** 2))[:, None] * np.array(c)
    g = np.random.default_rng(1); ao = np.zeros(len(P))
    for _ in range(10): v = g.normal(0, 1, D.shape); v /= np.linalg.norm(v, axis=1)[:, None]; v += n; v /= np.maximum(np.linalg.norm(v, axis=1), 1e-3)[:, None]; ao += np.minimum(R.far(P + n * e, v, 120.) / 120, 1) / 10
    o = 1 - np.exp(-L * (.3 + .7 * ao)[:, None] * 2.2); o[d > 8900] = (.6, .75, .9); return Image.fromarray((np.clip(o, 0, 1) ** .8 * 255).astype(np.uint8).reshape(h, w, 3))
if __name__ == '__main__':
    fine = 'fine' in sys.argv; v = [x for x in sys.argv[2:] if x != 'fine']
    with ThreadPoolExecutor(6) as ex: T = np.concatenate(list(ex.map(lambda n: part(n, fine), ['cave', *HOUSES])))
    R = Rays(T); c = min(2, len(v)); s = Image.new('RGB', (800 * c, 600 * -(-len(v) // c)))
    for i, x in enumerate(v): p = x.split(':'); q = lambda z: [float(y) for y in z.split(',')]; s.paste(draw(R, None, q(p[0]), q(p[1]), float(p[2]) if len(p) > 2 else 60), (i % c * 800, i // c * 600))
    s.save(sys.argv[1])
