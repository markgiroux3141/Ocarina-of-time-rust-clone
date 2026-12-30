"""The same people with every kind of face kept for their race (RACE_faces.py), on a page to pick from.
python workshop/races/choose.py shoal [pictures [ids]]        out/workshop/shoal/faces.html; without `pictures`, only the page is written again"""
from see import *
import html, json
styles = importlib.import_module(RACE + '_faces')
shape = importlib.import_module(RACE); KINDS = {'plain': 'As they were', **{s: s.capitalize() for s in styles.KEPT}}; TO = OUT + '/pictures/faces'
NOT = {'lamplighter'}      # has no such face
def pictures(id_):
    for s in KINDS:
        shape.FACE = s; b = all_()[id_][1](); q = b.move('idle', 0); y, z = b.at['head'][1:]; k = max(y / 80, .72); I = [fast.draw(place(place(q, (0, 0, -z), 0), turn=t), (0, y + 6 * k, 88 * k), (0, y + 3.4 * k, 0), 220, 250, 21, DUSK, FORGE, [], ground) for t in (6, 44)]; image(np.concatenate(I, 1), 1).save(f'{TO}/{id_}_{s}.png')
    shape.FACE = ''; return id_, b.name
if __name__ == '__main__':
    from concurrent.futures import ProcessPoolExecutor; a = sys.argv[1:]; os.makedirs(TO, exist_ok=True)
    if a[:1] == ['pictures']:
        with ProcessPoolExecutor(6) as ex: print(list(ex.map(pictures, a[1:] or [i for i in all_() if i not in NOT])))
    names = {k: v['name'] for k, v in json.load(open(OUT + '/pictures/list.json', encoding='utf8')).items()}; ids = [i for _, g in ABOUT.GROUPS for i in g if i not in NOT]
    rows = ''.join(f'<section><h2>{html.escape(names[i])}</h2><div class="row">' + ''.join(f'<button data-i="{html.escape(names[i])}" data-s="{n}" aria-pressed="{str(styles.WHOSE.get(i) == s).lower()}"><img src="pictures/faces/{i}_{s}.png" loading="lazy" alt="{html.escape(names[i])}, {n}"><span>{n}</span></button>' for s, n in KINDS.items()) + '</div></section>' for i in ids)
    kinds = ''.join(f'<li><b>{KINDS[s]}</b>{html.escape((f.__doc__ or "").strip().capitalize())}.</li>' for s in styles.KEPT for f in [styles.STYLES[s]])
    open(OUT + '/faces.html', 'w', encoding='utf8').write(f'''<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>{ABOUT.TITLE}: faces</title><style>
:root{{{ABOUT.COLOURS}}}*{{box-sizing:border-box}}body{{margin:0;padding:28px 28px 110px;background:var(--bg);color:var(--ink);font:16px/1.5 system-ui,sans-serif}}h1{{margin:0 0 6px;font-size:30px}}h2{{margin:26px 0 8px;font-size:19px}}ul{{list-style:none;padding:0;margin:14px 0;display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:10px}}li{{background:var(--card);padding:10px 14px;border-radius:8px;color:var(--dim)}}li b{{display:block;color:var(--ink)}}
.row{{display:grid;grid-template-columns:repeat(auto-fill,minmax(300px,1fr));gap:10px}}button{{font:inherit;color:inherit;cursor:pointer}}.row button{{padding:0;border:2px solid var(--line);border-radius:8px;overflow:hidden;background:var(--card);text-align:left}}.row button[aria-pressed=true]{{border-color:var(--hot);background:var(--on)}}img{{display:block;width:100%}}.row span{{display:block;padding:6px 12px}}
footer{{position:fixed;inset:auto 0 0;background:var(--bar);border-top:1px solid var(--line);padding:12px 28px;display:flex;gap:16px;align-items:center}}#t{{flex:1;color:var(--dim);max-height:4.6em;overflow:auto}}footer button{{background:var(--hot);color:var(--deep);border:0;border-radius:6px;padding:8px 16px}}</style>
<h1>{ABOUT.TITLE}: who has which face</h1><p>The face each of them has now is outlined. To change one, click another and click the old one off. The list at the bottom is ready to copy into the chat.</p><ul>{kinds}</ul>{rows}<footer><div id="t">Nothing picked yet</div><button id="c">Copy</button></footer>
<script>const B=[...document.querySelectorAll('.row button')],t=document.getElementById('t'),c=document.getElementById('c');const show=()=>{{const m={{}};B.filter(b=>b.getAttribute('aria-pressed')=='true').forEach(b=>(m[b.dataset.i]=m[b.dataset.i]||[]).push(b.dataset.s));t.textContent=Object.entries(m).map(([k,v])=>k+': '+v.join(', ')).join('; ')||'Nothing picked yet'}};B.forEach(b=>{{b.onclick=()=>{{b.setAttribute('aria-pressed',b.getAttribute('aria-pressed')!='true');show()}}}});show();c.onclick=()=>{{const r=document.createRange();r.selectNodeContents(t);const s=getSelection();s.removeAllRanges();s.addRange(r);document.execCommand('copy');c.textContent='Copied';setTimeout(()=>c.textContent='Copy',1200)}}</script></html>''')
    print('page written', len(ids))
