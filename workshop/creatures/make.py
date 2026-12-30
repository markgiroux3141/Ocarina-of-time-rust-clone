"""Puts creatures into a world.

python workshop/creatures/make.py list [GROUP]              who there is
python workshop/creatures/make.py into WORLD ID...          their models and scripts into WORLD (a folder, or a name in out/worlds),
                                                            and what to put in a place.json for each. An ID can be a group: below_worst

From a world's place.py: craft/creatures.py."""
import ast, functools, hashlib, json, os, pickle, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.join(HERE, 'craft'), os.path.join(HERE, 'designs')]
from roster import CALLED, OUT, ROOT, all_
import glb, sheet
from concurrent.futures import ProcessPoolExecutor
KEEP = os.path.join(OUT, 'made'); SPLIT = {'raise': ('strike', 0, sheet.RAISE), 'blow': ('strike', sheet.RAISE, 1)}
def stamp(id_):
    """what a creature is made out of: its own file and every one that's read from there on"""
    h = hashlib.sha1(id_.encode())
    for m in sorted(needs({v: k for k, v in CALLED.items()}.get(all_()[id_][0], all_()[id_][0])) | needs('glb')): h.update(source(m))
    return h.hexdigest()[:12]
@functools.cache
def source(m): return open(next(p for p in (os.path.join(HERE, d, m + '.py') for d in ('craft', 'designs')) if os.path.exists(p)), 'rb').read().replace(b'\r', b'')
@functools.cache
def needs(m):
    """the files a file is made with, itself among them; not those that only draw or say what somebody is in the game"""
    have = {f[:-3] for d in ('craft', 'designs') for f in os.listdir(os.path.join(HERE, d)) if f.endswith('.py')} - {'sheet', 'view', 'fast', 'roster'}; done, todo = set(), {m}
    while todo:
        done.add(x := todo.pop()); T = list(ast.walk(ast.parse(source(x)))); todo |= ({a.name for t in T if isinstance(t, ast.Import) for a in t.names} | {t.module for t in T if isinstance(t, ast.ImportFrom)}) & have - done
    return frozenset(done)
def made(id_):
    """its .glb and its body's measures, made once. Gives back the file and what's known of it"""
    os.makedirs(KEEP, exist_ok=True); s = stamp(id_); p, q = os.path.join(KEEP, id_ + '.glb'), os.path.join(KEEP, id_ + '.pickle')
    if os.path.exists(p) and os.path.exists(q):
        k = pickle.load(open(q, 'rb'))
        if k['stamp'] == s: return p, k
    b = all_()[id_][2](); k = glb.write(b, p, SPLIT if 'strike' in b.anims else None, all_()[id_][1]); k.update(stamp=s, m=sheet.measure(b), anims={a: v[0] for a, v in b.anims.items()}); pickle.dump(k, open(q, 'wb')); return p, k
class Known:
    """a body as far as the sheet needs one"""
    def __init__(s, k): s.anims = {a: (v,) for a, v in k['anims'].items()}; s.known = k['m']; s.name = k['name']; s.triangles = k['triangles']
_measure = sheet.measure; sheet.measure = lambda b: b.known if isinstance(b, Known) else _measure(b)
def into(world, ids):
    """their models and scripts into a world's folder. Gives back {id: its thing for a place.json}"""
    with ProcessPoolExecutor(min(8, len(ids))) as ex: got = {i: (p, Known(k)) for i, (p, k) in zip(ids, ex.map(made, ids))}
    for d in ('models', 'scripts'): os.makedirs(os.path.join(world, d), exist_ok=True)
    things = {i: sheet.thing(i, k) for i, (_, k) in got.items()}
    for i, (_, k) in got.items():
        if {'strike', 'talk'} <= set(k.anims): things[i]['friend'] = sheet.thing(i, k, True)      # can be either
    for i, (p, _) in got.items():
        if os.path.exists(os.path.join(world, 'models', i + '.json')): sys.exit(f'{world} has a model called {i} already')
        copy(p, os.path.join(world, 'models', i + '.glb'))
    for f in {x['settings']['script'] for t in things.values() for x in (t, t.get('friend')) if x}: copy(os.path.join(HERE, 'scripts', f + '.luau'), os.path.join(world, 'scripts', f + '.luau'))
    return things
def copy(a, b):
    """not touched if it's the same: a running game reads what changed"""
    d = open(a, 'rb').read()
    if not os.path.exists(b) or open(b, 'rb').read() != d: open(b, 'wb').write(d)
def who(ids):
    a = all_(); o = [i for x in ids for i in ([x] if x in a else [i for i in a if a[i][0] == x] or sys.exit(f'nobody called {x}'))]; return list(dict.fromkeys(o))
if __name__ == '__main__':
    a = sys.argv[1:]
    if a[:1] == ['list']:
        for i, v in all_().items():
            if len(a) < 2 or v[0] in a: print(f'{v[0]:18}{i:14}{v[1]}')
    elif a[:1] == ['into'] and len(a) > 2:
        plain = '--json' not in a; a = [x for x in a if x != '--json']; w = a[1] if os.path.isdir(a[1]) else os.path.join(ROOT, 'out', 'worlds', a[1])
        if not os.path.isdir(w): sys.exit(f'no world in {w}')
        t = into(w, who(a[2:])); print('\n'.join(json.dumps(x) for y in t.values() for x in (y, y.pop('friend', None)) if x) if plain else json.dumps(t))
    else: sys.exit(__doc__)
