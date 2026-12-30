"""Everything there is to look at: a moving picture and a still of each, all of them in line beside Link, and the page.
python page.py RACE pictures [ids] | line | page        into out/workshop/<the race's folder>"""
from see import *
import json
def faces(b, id_, to='/pictures/'):
    """the face from close by, from in front and from the side"""
    q = b.move('idle', 0); x, y, z = b.at['head']; s = max(y / 80, .72); I = [fast.draw(place(place(q, (0, 0, -z), 0), turn=t), (0, y + 6 * s, 88 * s), (0, y + 3.4 * s, 0), 300, 260, 24, DUSK, FORGE, [], ground) for t in (4, 46)]; image(np.concatenate(I, 1), 1).save(f'{OUT}{to}{id_}_face.png')
def clip(id_):
    try:
        b = all_()[id_][1](); A = b.anims; last = 'strike' if 'strike' in A else 'talk'; W, H = 300, 300; Q = [b.move('idle', 0), b.move('walk', .25), b.move('walk', .75), b.move(last, .40), b.move(last, .56)]; B = [bounds(q) for q in Q]; lo0, hi0 = B[0]; cz = (lo0[2] + hi0[2]) / 2
        r = max(max(np.hypot(max(abs(l[0]), abs(h[0])), max(abs(l[2] - cz), abs(h[2] - cz)) * .5) for l, h in B[:1]), .84 * max(max(abs(l[2] - cz), abs(h[2] - cz)) for l, h in B)); h = min(max(h[1] for _, h in B), hi0[1] * 1.22); d = max(h * 1.1, r * 2.05 * H / W) / (2 * np.tan(np.radians(15))) + r * .5; sh = [(0, 0, max(hi0[0] - lo0[0], hi0[2] - lo0[2]) * .42)]
        fr = lambda parts, turn: Image.fromarray((np.clip(fast.draw(place(place(parts, (0, 0, -cz), 0), turn=turn), (0, h * .5 + d * .14, d), (0, h * .48, 0), W, H, 30, DUSK, FORGE, sh, ground), 0, 1) * 255).astype(np.uint8))
        m = 60; I = [fr(b.move('idle', i / m), 24 + (9 * max(0, i - 20))) for i in range(m)]; n = A['walk'][0] // 2; wk = [fr(b.move('walk', i / n), 36) for i in range(n)]; n = A[last][0] // 2; st = [fr(b.move(last, i / n), 36) for i in range(n)]; I += wk + st * (2 if last == 'strike' else 1); os.makedirs(OUT + '/pictures', exist_ok=True); faces(b, id_); I[0].save(f'{OUT}/pictures/{id_}.png')
        p = Image.new('RGB', (W * 3, H)); [p.paste(I[k], (j * W, 0)) for j, k in enumerate((0, 30, len(I) - 6))]; p = p.quantize(128, method=Image.MEDIANCUT); q = [i.quantize(palette=p, dither=0) for i in I]; q[0].save(f'{OUT}/pictures/{id_}.gif', save_all=True, append_images=q[1:], duration=[90] * m + [80] * (len(q) - m), loop=0); return id_, dict(name=b.name, about=all_()[id_][0], high=round(float(hi0[1])), tris=len(b.F)), None
    except Exception: import traceback; return id_, None, traceback.format_exc()[-900:]
def row_(ids):
    L = [place(link('child'), turn=18), place(link('adult'), turn=18)] + [place(q, turn=16) for q in (all_()[i][1]().move('idle', 0) for i in ids)]; X = 0; o = []; sh = []
    for q in L: lo, hi = bounds(q); o += place(q, (X - lo[0], 0, -(lo[2] + hi[2]) / 2)); sh.append((X + (hi[0] - lo[0]) / 2, 0, (hi[0] - lo[0]) * .45)); X += hi[0] - lo[0] + 13
    w = X - 13; top = bounds(o)[1][1]; W = 1000; H = int(W * (top * 1.16) / (w * 1.04)); d = w * 1.04 * H / W / (2 * np.tan(np.radians(7))); return image(fast.draw(place(o, (-w / 2, 0, 0)), (0, top * .52 + d * .09, d), (0, top * .50, 0), W, H, 14, DUSK, FORGE, [(x - w / 2, z, r) for x, z, r in sh], ground), 2)
def line(a): row_(a[1]).save(f'{OUT}/pictures/{a[0]}.png'); return a[0]
if __name__ == '__main__':
    from concurrent.futures import ProcessPoolExecutor; a = sys.argv[1:]; os.makedirs(OUT + '/pictures', exist_ok=True); P = OUT + '/pictures/list.json'
    if a[0] == 'pictures':
        old = json.load(open(P, encoding='utf8')) if os.path.exists(P) else {}
        with ProcessPoolExecutor(6) as ex:
            for i, k, err in ex.map(clip, a[1:] or list(all_())): print(i, err or k['high']); old.update({i: k} if k else {})
        json.dump(old, open(P, 'w', encoding='utf8'), indent=0, ensure_ascii=False)
    if a[0] == 'line':
        with ProcessPoolExecutor(3) as ex: print(list(ex.map(line, [('line_' + g, ids) for g, ids in ABOUT.GROUPS])))
    if a[0] == 'page':
        L = json.load(open(P, encoding='utf8')); D = []
        for g, ids in ABOUT.GROUPS: D += [dict(n=len(D) + 1 + k, id=i, g=g, face=os.path.exists(f'{OUT}/pictures/{i}_face.png'), **L[i]) for k, i in enumerate(ids)]
        t = open(os.path.join(HERE, 'page.template'), encoding='utf8').read(); js = lambda x: json.dumps(x, ensure_ascii=False).replace('</', '<\\/')
        for k, v in dict(TITLE=ABOUT.TITLE, KEY=ABOUT.KEY, COLOURS=ABOUT.COLOURS, HEAD=ABOUT.HEAD, GROUPS=js(ABOUT.SAYS), DATA=js(D), FIRST=js(getattr(ABOUT, 'FIRST', ''))).items(): t = t.replace(f'__{k}__', v)
        open(os.path.join(OUT, ABOUT.FILE), 'w', encoding='utf8').write(t); print(len(D), 'on the page')
