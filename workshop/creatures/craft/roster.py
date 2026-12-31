"""Everyone there is: id -> (which file, about, make). `python make.py look [ids]` draws them side by side."""
import importlib, os, sys, time
HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path[:0] = [p for p in (HERE, os.path.join(SHOP, 'designs')) if p not in sys.path]
from view import *
from view import framed as view_framed
from flesh import dframed
FILES = ('first', 'townsfolk', 'travellers', 'other_folk', 'woods', 'elements', 'desert_and_dead', 'dungeons', 'bosses', 'below_people', 'below_creatures', 'below_bosses', 'below_worst', 'underfield_folk', 'ringstead_folk', 'puppets', 'wilds', 'giants', 'tors', 'shoals', 'spall_folk', 'hold_folk')
DEEP = {'below_people', 'below_creatures', 'below_bosses', 'below_worst', 'works', 'giants'}      # these live in the dark
BIG = {'bosses', 'below_bosses'}; LORDS = {'gormag', 'voxhumana', 'kiln', 'babel', 'gristmill', 'underking', 'overburden', 'undertow'}      # the bosses: a group of them, or one among others
def is_boss(id_): return all_()[id_][0] in BIG or id_ in LORDS
CALLED = {'underfield_folk': 'underfield', 'ringstead_folk': 'ringstead', 'puppets': 'works', 'tors': 'tor', 'shoals': 'shoal', 'spall_folk': 'tor', 'hold_folk': 'tor'}      # a group that isn't called what its file is
OUT = os.environ.get('CREATURES_OUT') or os.path.join(ROOT, 'out', 'workshop', 'creatures')
_all = {}
def all_():
    if not _all:
        for f in FILES: _all.update({k: (CALLED.get(f, f), *v) for k, v in importlib.import_module(f).F.items()})
    return _all
def cell(a):
    id_, how, W, H, k = a
    try:
        g, about, make = all_()[id_]; b = make(); framed = dframed if g in DEEP else view_framed; A = [x for x in ('walk', 'strike', 'talk') if x in b.anims]
        if how == 'three': q = [framed(b.move('idle', 0), t, W, H, k) for t in (22, 200)]; return id_, b.name, b.about(), sheet(q, 2, 0), None
        if how == 'two': q = [framed(b.move('idle', 0), 24, W, H, k)] + [framed(b.move(x, t), 40, W, H, k) for x, t in [(A[0], .2)] + [(A[-1], t) for t in (.36, .55)]]; return id_, b.name, b.about(), sheet(q, 4, 0), None
        if how == 'work': q = [framed(b.move('idle', i / 8), t, W, H, k) for i, t in ((0, 24), (1, 40), (2, 40), (3, 40), (5, 40), (6, 90))]; return id_, b.name, b.about(), sheet(q, 6, 0), None
        return id_, b.name, b.about(), framed(b.move('idle', 0), 24, W, H, k), None
    except Exception:
        import traceback; return id_, id_, '', Image.new('RGB', (W * k, H * k), (90, 0, 0)), traceback.format_exc()[-900:]
def look(ids, out, cols=6, how='one', W=150, H=190, k=2, n=9):
    from concurrent.futures import ProcessPoolExecutor; from PIL import ImageDraw; t = time.time()
    with ProcessPoolExecutor(min(n, len(ids))) as ex: r = list(ex.map(cell, [(i, how, W, H, k) for i in ids]))
    for id_, nm, ab, im, err in r:
        ImageDraw.Draw(im).text((5, 4), nm, fill=(255, 255, 255))
        if err: print('!!', id_, err)
    os.makedirs(os.path.dirname(out), exist_ok=True); sheet([x[3] for x in r], cols).save(out); print(len(r), 'drawn in', round(time.time() - t, 1), 's;', 'triangles', [int(x[2].split(': ')[1].split()[0]) for x in r if x[2]])
