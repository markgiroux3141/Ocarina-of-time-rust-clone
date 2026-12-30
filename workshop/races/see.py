"""Draws the people of one race. python see.py RACE one|two|three|face [ids]"""
import importlib, os, sys, time; HERE = os.path.dirname(os.path.abspath(__file__)); RACE = os.environ.get('RACE') or sys.argv.pop(1); os.environ['RACE'] = RACE; sys.path[:0] = [HERE, os.path.join(HERE, RACE), os.path.join(HERE, '..', 'creatures', 'designs'), os.path.join(HERE, '..', 'creatures', 'craft')]
from crag import *
import fast
ABOUT = importlib.import_module(RACE + '_page')
if os.environ.get('FACE'): importlib.import_module(RACE).FACE = os.environ['FACE']      # everybody with that kind of face
ROOT_ = os.path.abspath(os.path.join(HERE, '..', '..')); OUT = os.path.join(ROOT_, 'out', 'workshop', ABOUT.FOLDER)
FORGE, DUSK, FLOOR = ABOUT.LIGHT, ABOUT.DUSK, ABOUT.FLOOR
def ground(p):
    x, z = p[..., 0], p[..., 2]; h = np.sin(np.floor(x / 26 + .4 * np.sin(z * .05)) * 12.99 + np.floor(z / 22) * 78.23) * 43758.5; g = .80 + .20 * (h - np.floor(h)); j = np.minimum(np.abs((x / 26 + .4 * np.sin(z * .05)) % 1 - .5), np.abs((z / 22) % 1 - .5)); return np.array(FLOOR) * (g * np.where(j > .47, .72, 1) * (.62 + .6 / (1 + (x ** 2 + z ** 2) / 14000)))[..., None]
def shot(parts, turn=24, W=240, H=260, k=2, high=.13, close=1., L=FORGE, box=None, look_=None):
    lo, hi = bounds(parts); parts = place(parts, (-(lo[0] + hi[0]) / 2, 0, -(lo[2] + hi[2]) / 2), 0); parts = place(parts, turn=turn); lo, hi = bounds(parts); h, w = hi[1], max(hi[0], -lo[0]) * 2
    if box: w, h = box
    d = max(h * 1.12, w * 1.06 * H / W) / (2 * np.tan(np.radians(15))) * close + (hi[2] - lo[2]) / 2; c = h * .5 if look_ is None else look_
    return image(fast.draw(parts, (0, c + d * high, d), (0, c, 0), W, H, 30, DUSK, L, [(0, 0, max((hi[2] - lo[2]) / 2, w / 4))], ground), k)
def link(which='adult'): return place(glb(f'Link ({which})'), scale=1.)
def all_(): return importlib.import_module(ABOUT.DESIGNS).F
def cell(a):
    id_, how, W, H, k = a
    try:
        t = time.time(); b = all_()[id_][1](); q = b.move('idle', 0); last = 'strike' if 'strike' in b.anims else 'talk'
        if how == 'face': 
            B = b.matrices()['head'][1]; hh = float(b.at['head'][1]); I = [image(fast.draw(place(place(q, (0, 0, -b.at['head'][2]), 0), turn=t_), (0, hh + 10, 150), (0, hh, 0), W, H, 24, DUSK, FORGE, [], ground), k) for t_ in (0, 38)]
        elif how == 'three': I = [shot(q, t_, W, H, k) for t_ in (22, 90, 200)]
        elif how == 'two': I = [shot(q, 24, W, H, k), shot(b.move('walk', .2), 36, W, H, k), shot(b.move(last, .38), 36, W, H, k), shot(b.move(last, .56), 36, W, H, k)]
        else: I = [shot(q, 22, W, H, k)]
        return id_, b.name, f'{b.about()} {sorted(b.anims)} {bounds(q)[1][1]:.0f} high {time.time() - t:.1f}s', sheet(I, len(I), 0), None
    except Exception: import traceback; return id_, id_, '', Image.new('RGB', (W * k, H * k), (90, 0, 0)), traceback.format_exc()[-1100:]
if __name__ == '__main__':
    from concurrent.futures import ProcessPoolExecutor; a = sys.argv[1:]; how = a.pop(0); ids = [x for x in a if not x.isdigit()] or list(all_()); cols = int(([x for x in a if x.isdigit()] or [{'one': 4}.get(how, 1)])[0]); os.makedirs(OUT + '/_look', exist_ok=True)
    with ProcessPoolExecutor(min(5, len(ids))) as ex: r = list(ex.map(cell, [(i, how, 240, 260, 2 if how in ('one', 'face', 'three') and len(ids) < 7 else 1) if how != 'two' else (i, how, 240, 260, 1) for i in ids]))
    for x in r: print(x[0], x[2], x[4] or '')
    sheet([x[3] for x in r], cols).save(OUT + '/_look/' + how + (os.environ.get('N') or '') + '.png')
