"""A moving picture and a still of everyone, for the page to pick from (page.py). python workshop/creatures/clips.py [ids]: only those
(the list is always whole). Into out/workshop/creatures/gallery, or where CREATURES_OUT says."""
import os, sys; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), 'craft'))
from roster import *
import json
from fast import draw
from flesh import NIGHT, DARK, slabs
OUT = os.path.join(OUT, 'gallery')
def clip(id_):
    try:
        t0 = time.time(); g, about, make = all_()[id_]; b = make(); deep = g in DEEP; W, H = (240, 210) if g in BIG or id_ == 'voxhumana' else (160, 200); kw = dict(bg=NIGHT, L=DARK, floor=slabs) if deep else {}; A = b.anims; last = 'strike' if 'strike' in A else 'talk'
        Q = [b.move('idle', 0), b.move('walk', .25), b.move('walk', .75), b.move(last, .42), b.move(last, .56)]; B = [bounds(q) for q in Q]; lo0, hi0 = B[0]; cz = (lo0[2] + hi0[2]) / 2; ext = lambda B: (max(h[1] for l, h in B), max(np.hypot(np.maximum(abs(l[0]), abs(h[0])), 0) for l, h in B), max(max(abs(l[2] - cz), abs(h[2] - cz)) for l, h in B))
        h, x, z = ext(B); h0, x0, z0 = ext(B[:1]); r = max(x0, z0) * .92 + .22 * min(x0, z0); h = min(h, h0 * 1.3); d = max(h * 1.12, r * 2.0 * H / W) / (2 * np.tan(np.radians(15))) + z * .5
        def fr(parts, turn): return Image.fromarray((np.clip(draw(place(place(parts, (0, 0, -cz), 0), turn=turn), (0, h * .5 + d * .16, d), (0, h * .48, 0), W, H, 30, shadows=[(0, 0, max(x0, z0) * .8)], **kw), 0, 1) * 255).astype(np.uint8))
        m = 60 if deep else 36; I = [fr(b.move('idle', i / m), 24 + (9 * max(0, i - 20) if deep else 10 * i)) for i in range(m)]; n = A['walk'][0] // 2; wk = [fr(b.move('walk', i / n), 38) for i in range(n)]; I += wk * (2 if n < 14 else 1); n = A[last][0] // 2; st = [fr(b.move(last, i / n), 38) for i in range(n)]; I += st * (2 if last == 'strike' else 1)
        I[0].save(f'{OUT}/{id_}.png'); q = [i.quantize(112, dither=0) for i in I]; q[0].save(f'{OUT}/{id_}.gif', save_all=True, append_images=q[1:], duration=[90] * m + [80] * (len(q) - m), loop=0); lo, hi = lo0, hi0; return id_, None, round(time.time() - t0, 1), len(b.F), round(float(hi[1] - lo[1])), b.name
    except Exception: import traceback; return id_, traceback.format_exc()[-700:], 0, 0, 0, ''
if __name__ == '__main__':
    from concurrent.futures import ProcessPoolExecutor; os.makedirs(OUT, exist_ok=True); R = all_(); ids = sys.argv[1:] or list(R); p = f'{OUT}/list.json'; old = {x['id']: x for x in json.load(open(p, encoding='utf8'))} if os.path.exists(p) else {}; t = time.time()
    with ProcessPoolExecutor(9) as ex:
        for id_, err, s, tr, hgt, nm in ex.map(clip, ids):
            if err: print('!!', id_, err)
            else: old[id_] = dict(id=id_, name=nm, tris=tr, height=hgt)
    L = []
    for i in R:
        if i in old and R[i][0] != 'first': L.append({**old[i], 'about': R[i][1], 'group': R[i][0]})
    json.dump(L, open(p, 'w', encoding='utf8'), indent=0); print(len(L), 'in the list,', len(ids), 'made in', round(time.time() - t), 's')
