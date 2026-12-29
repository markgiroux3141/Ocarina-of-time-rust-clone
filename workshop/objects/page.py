"""The page to pick from: a picture of every object out of the game, by group, with what it suits. python workshop/objects/page.py [NAME...] (left out: all, about three minutes; 'page': only the page)"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.dirname(HERE)]
from objects.sheet import SHEET, GROUPS, works
from objects.world import ROOMS, OUT, FURNITURE
KEEP = os.path.join(os.path.dirname(os.path.dirname(HERE)), 'out', 'workshop', 'objects'); G = os.path.join(KEEP, 'gallery'); os.makedirs(G, exist_ok=True)
LOOK = dict(kitchen='130,120,130:-50,24,-50', study='-150,125,120:40,24,-60', den='-70,120,150:10,30,-40', tide='10,150,176:0,20,-80', crypt='-70,120,150:10,30,-40')
def save(p, n):
    from PIL import Image
    Image.open(p).convert('RGB').resize((800, 600), Image.LANCZOS).crop((0, 60, 800, 540)).save(os.path.join(G, n + '.jpg'), quality=86)
def few(names, tag, yard):
    """a dozen at a time next to each other"""
    from objects.studio import pictures
    for n, p in zip(names, pictures(names, tag, yard)): save(p, n) if p else print('no picture of', n)
def batch(q): r = subprocess.run([sys.executable, __file__, '-', *q], capture_output=True, text=True, env={**os.environ, 'NUMBA_NUM_THREADS': '4'}); print(r.stderr[-900:] if r.returncode else ' '.join(q[2:]), flush=True)
def rooms():
    from buildings.photo import shot
    for i, (n, v) in enumerate(LOOK.items()): save(shot(OUT, f'{n}:{v}', i, 'room'), 'room_' + n)
PAGE = r'''<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Object gallery</title><style>
:root{--ink:#ece6d8;--dim:#a9a696;--bg:#1d2124;--card:#282d30;--line:#3a4144;--gold:#e8b84a;--on:#2f2a1c}*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.45 "Segoe UI",system-ui,sans-serif;padding-bottom:8rem}
header{padding:2rem clamp(1rem,4vw,3rem) .5rem}h1{font:600 2rem/1.15 Georgia,serif;margin:0 0 .4rem}header p{margin:0;color:var(--dim);max-width:62ch}h2{font:600 1.35rem Georgia,serif;margin:2rem 0 .8rem}main{padding:0 clamp(1rem,4vw,3rem)}
nav{display:flex;flex-wrap:wrap;gap:.4rem;padding:1rem clamp(1rem,4vw,3rem) .6rem;position:sticky;top:0;background:var(--bg);z-index:1}nav button{margin:0;padding:.25rem .7rem}nav button[aria-pressed=true]{background:var(--gold);color:#241c08}
.grid{display:grid;gap:1rem;grid-template-columns:repeat(auto-fill,minmax(min(100%,250px),1fr))}.grid.r{grid-template-columns:repeat(auto-fill,minmax(min(100%,400px),1fr))}article{background:var(--card);border:1px solid var(--line);border-radius:8px;overflow:hidden}article.on{border-color:var(--gold);background:var(--on)}[hidden]{display:none!important}
img{display:block;width:100%;aspect-ratio:1.85;object-fit:cover}.txt{padding:.7rem .8rem .8rem}h3{margin:0;font-size:1.05rem;display:flex;justify-content:space-between;gap:.5rem}h3 i{font-style:normal;font-weight:400;color:var(--dim)}.txt p{margin:.2rem 0 .1rem}.txt small{color:var(--dim)}.txt small b{color:var(--gold);font-weight:400}
button{font:inherit;color:inherit;background:none;border:1px solid var(--line);border-radius:6px;padding:.35rem .8rem;margin-top:.6rem;cursor:pointer}button:hover{border-color:var(--dim)}button:focus-visible,input:focus-visible,textarea:focus-visible{outline:2px solid var(--gold);outline-offset:2px}.on button{background:var(--gold);color:#241c08}
.act{display:flex;gap:.5rem;margin-top:.6rem}.act button{margin:0}.txt input{flex:1;min-width:0;font:inherit;font-size:.9rem;background:#0003;color:inherit;border:1px solid var(--line);border-radius:6px;padding:.35rem .6rem}footer{position:fixed;inset:auto 0 0 0;background:#14171a;border-top:1px solid var(--line);padding:.8rem clamp(1rem,4vw,3rem);display:flex;gap:1rem;align-items:center;z-index:2}footer button{margin:0}
textarea{flex:1;min-width:0;height:3.2rem;background:#0004;color:inherit;border:1px solid var(--line);border-radius:6px;padding:.5rem;font:inherit;font-size:.9rem}</style></head><body><header><h1>Object gallery</h1><p>__N__ objects, and five rooms furnished with them. All pictures are from the game. Pick what you like, or only note what should change, and copy the list at the bottom into the chat.</p></header><nav aria-label="Show what suits"></nav><main></main>
<footer><textarea readonly aria-label="Your picks"></textarea><button id="c">Copy picks</button></footer><script>
const D=__DATA__,GR=__GROUPS__,R=__ROOMS__,K='object-picks';let P={};try{P=JSON.parse(localStorage.getItem(K)||'{}')}catch(e){}
const el=(t,a={},...k)=>{const n=document.createElement(t);Object.assign(n,a);n.append(...k);return n},out=document.querySelector('textarea'),main=document.querySelector('main'),cards=[];
const text=()=>{const X=D.filter(x=>x.id in P&&(P[x.id].on||P[x.id].note));out.value=X.map(x=>`#${x.n} ${x.name}${P[x.id].on?'':' (not picked)'}${P[x.id].note?': '+P[x.id].note:''}`).join('\n')||'Nothing picked yet.';try{localStorage.setItem(K,JSON.stringify(P))}catch(e){}};
const rg=el('div',{className:'grid r'});for(const [k,t] of Object.entries(R))rg.append(el('article',{},el('img',{src:`gallery/room_${k}.jpg`,alt:t}),el('div',{className:'txt'},el('h3',{},t))));const rs=el('section',{},el('h2',{},'Furnished rooms'),rg);main.append(rs);
for(const [k,t] of Object.entries(GR)){const g=el('div',{className:'grid'}),s=el('section',{},el('h2',{},t),g);for(const x of D.filter(x=>x.group===k)){const p=P[x.id]||={},a=el('article',{},el('img',{src:`gallery/${x.id}.jpg`,alt:x.name,loading:'lazy'}));
const b=el('button',{}),show=()=>{a.classList.toggle('on',!!p.on);b.textContent=p.on?'Picked':'Pick';b.setAttribute('aria-pressed',!!p.on);text()},i=el('input',{placeholder:'Note',value:p.note||'',oninput:()=>{p.note=i.value;text()}});i.setAttribute('aria-label','Note about '+x.name);b.onclick=()=>{p.on=!p.on;show()};
const m=el('small',{},x.suits.join(', '));if(x.works.length)m.append(' · ',el('b',{},x.works.join(', ')));a.append(el('div',{className:'txt'},el('h3',{},x.name,el('i',{},'#'+x.n)),el('p',{},x.about),m,el('div',{className:'act'},b,i)));g.append(a);cards.push([x,a,s]);show()}main.append(s)}
const nav=document.querySelector('nav'),all='everything',tags=[all,...new Set(D.flatMap(x=>x.suits)),'what works'];let cur=all;for(const t of tags){const b=el('button',{textContent:t});b.setAttribute('aria-pressed',t===cur);b.onclick=()=>{cur=t;for(const q of nav.children)q.setAttribute('aria-pressed',q===b);rs.hidden=t!==all;for(const [x,a] of cards)a.hidden=!(t===all||x.suits.includes(t)||t==='what works'&&x.works.length);for(const s of main.children)if(s!==rs)s.hidden=!s.querySelector('article:not([hidden])')};nav.append(b)}
document.querySelector('#c').onclick=async e=>{try{await navigator.clipboard.writeText(out.value)}catch(_){out.select();document.execCommand('copy')}e.target.textContent='Copied';setTimeout(()=>e.target.textContent='Copy picks',1400)}</script></body></html>'''
if __name__ == '__main__':
    a = sys.argv[1:]
    if a[:1] == ['-']: few(a[3:], a[1], a[2] == '1'); sys.exit()
    names = [] if a == ['page'] else a or list(SHEET); J = []
    for y in (0, 1): L = [n for n in names if (SHEET[n]['group'] == 'yard') == bool(y)]; J += [[f'g{y}_{i // 12}', str(y), *L[i:i + 12]] for i in range(0, len(L), 12)]
    with ThreadPoolExecutor(3) as ex: list(ex.map(batch, J))
    a or rooms(); from objects.roster import make
    D = [dict(id=n, **k, works=works(make(n))) for n, k in SHEET.items()]; h = PAGE.replace('__N__', str(len(D))).replace('__DATA__', json.dumps(D, ensure_ascii=False)).replace('__GROUPS__', json.dumps(GROUPS)).replace('__ROOMS__', json.dumps(ROOMS)); open(os.path.join(KEEP, 'gallery.html'), 'w', encoding='utf8').write(h)
    miss = [n for n in SHEET if not os.path.exists(os.path.join(G, n + '.jpg'))]; print(len(D), 'objects,', len(miss), 'without a picture', *miss)
