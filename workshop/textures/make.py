import sys, os, importlib, glob, time
HERE = os.path.dirname(os.path.abspath(__file__)); CRAFT = os.path.join(HERE, '..', 'craft'); sys.path[:0] = [HERE, CRAFT]
from lib import *
def every(mods):
    for m in mods:
        for r in importlib.import_module(m).REG: yield r
def show(items, out, cols=6, tile=2, C=256):
    """each repeated 2 x 2, as large as fits"""
    sh = Image.new('RGB', (cols * (C + 8), (len(items) + cols - 1) // cols * (C + 20)), (40, 40, 60)); d = ImageDraw.Draw(sh)
    for i, (n, im, edge) in enumerate(items):
        a, b = (1, 1) if edge else (tile, tile); r = Image.new('RGBA', (im.width * a, im.height * b))
        for x in range(a):
            for y in range(b): r.paste(im, (x * im.width, y * im.height))
        s = C / max(r.size); r = r.resize((int(r.width * s), int(r.height * s)), Image.NEAREST)
        x, y = i % cols * (C + 8), i // cols * (C + 20); sh.paste(r, (x, y), r); d.text((x, y + C + 3), f'{n} {im.width}x{im.height}', fill=(255, 255, 0))
    sh.save(out)
OUT = os.path.join(HERE, '..', '..', 'out', 'workshop', 'textures'); CACHE = os.path.join(OUT, '.cache')
def one(j):
    import hashlib, pickle
    m, i = j; src = b''.join(open(os.path.join(CRAFT if f in ('lib', 'first') else HERE, f + '.py'), 'rb').read() for f in ['lib', 'first', 'second', 'third', 'fourth'][:2 + ['first', 'second', 'third', 'fourth'].index(m)])
    os.makedirs(CACHE, exist_ok=True); p = os.path.join(CACHE, hashlib.sha1(src + str(j).encode()).hexdigest())
    if os.path.exists(p): return pickle.load(open(p, 'rb'))
    r = draw(j); pickle.dump(r, open(p, 'wb')); return r
def draw(j):
    m, i = j; cat, name, w, h, seed, edge, f, kw = importlib.import_module(m).REG[i]
    return cat, name, f(T(w, h, seed), **kw), edge, w, h
def build(mods, only=()):
    from concurrent.futures import ProcessPoolExecutor
    jobs = [(m, i) for m in mods for i, r in enumerate(importlib.import_module(m).REG) if not only or any(o in r[1] or o == r[0] for o in only)]
    with ProcessPoolExecutor(6) as ex: return list(ex.map(one, jobs))
if __name__ == '__main__':
    t = time.time(); r = build(sys.argv[1].split(','), sys.argv[3:])
    show([(n, im, e) for _, n, im, e, _, _ in r], sys.argv[2]); print(len(r), round(time.time() - t, 1), 's')
