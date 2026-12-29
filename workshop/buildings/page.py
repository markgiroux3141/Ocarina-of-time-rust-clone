"""The page to pick from: every building from outside and inside, and what stands between them, each on its own. python workshop/buildings/page.py [NAME...] (left out: all, about two minutes)"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.dirname(HERE)]
from buildings.sheet import SHEET, IN, VIEWS
from buildings.photo import shot, R
from PIL import Image
KEEP = os.path.join(R, 'out', 'workshop', 'buildings'); G = os.path.join(KEEP, 'gallery'); os.makedirs(G, exist_ok=True)
def spot(b):
    """from where all of it can be seen"""
    import numpy as np
    L = b.charts + [c.moved(np.eye(3), m['at']) for m in b.movers for c in m['build'].charts]; P = np.concatenate([c.mesh()[0] for c in L if c.draw]); lo, hi = P.min(0), P.max(0); m = (lo + hi) / 2; r = np.linalg.norm(hi - lo) / 2; d = np.array([-.46, .26, .85]); f = m + d * max(r * 1.55, (hi - lo)[1] * 1.55, 110); return ','.join(f'{x:.0f}' for x in f), ','.join(f'{x:.0f}' for x in m - [0, r * .04, 0])
def one(n):
    from buildings.sheet import make
    w = lambda x: os.path.join(KEEP, 'try', x)
    for x in [n] + ([SHEET[n]['inside']] if 'inside' in SHEET[n] else []):
        q = subprocess.run([sys.executable, os.path.join(HERE, 'try_.py'), x], capture_output=True, text=True, env={**os.environ, 'NUMBA_NUM_THREADS': '4'})
        if q.returncode: print(x, q.stderr[-900:]); continue
        for i, v in enumerate([spot(make(n))] if x == n else [v.split(':') for v in VIEWS.get(x, IN)]):
            p = shot(w(x), f'{x}:{v[0]}:{v[1]}', i, 'g_' + x); p and Image.open(p).convert('RGB').resize((960, 720), Image.LANCZOS).crop((0, 72, 960, 648)).save(os.path.join(G, f'{n}{"" if x == n else "_" + str(i + 1)}.jpg'), quality=88)
    print(n, flush=True)
PAGE = r'''<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Building gallery</title><style>
:root{--ink:#ece6d8;--dim:#a9a696;--bg:#1d2124;--card:#282d30;--line:#3a4144;--gold:#e8b84a;--on:#2f2a1c}*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.45 "Segoe UI",system-ui,sans-serif;padding-bottom:8rem}
header{padding:2rem clamp(1rem,4vw,3rem) .5rem}h1{font:600 2rem/1.15 Georgia,serif;margin:0 0 .4rem}header p{margin:0;color:var(--dim);max-width:62ch}h2{font:600 1.35rem Georgia,serif;margin:2rem 0 .8rem}main{padding:0 clamp(1rem,4vw,3rem)}
.grid{display:grid;gap:1rem;grid-template-columns:repeat(auto-fill,minmax(min(100%,440px),1fr))}.grid.s{grid-template-columns:repeat(auto-fill,minmax(min(100%,260px),1fr))}article{background:var(--card);border:1px solid var(--line);border-radius:8px;overflow:hidden}article.on{border-color:var(--gold);background:var(--on)}
img{display:block;width:100%;aspect-ratio:5/3;object-fit:cover}.in{display:grid;grid-template-columns:1fr 1fr;gap:2px;margin-top:2px}.txt{padding:.8rem}h3{margin:0;font-size:1.05rem;display:flex;justify-content:space-between}h3 i{font-style:normal;font-weight:400;color:var(--dim)}.txt p{margin:.2rem 0 .1rem}.txt small{color:var(--dim)}
button{font:inherit;color:inherit;background:none;border:1px solid var(--line);border-radius:6px;padding:.35rem .8rem;margin-top:.6rem;cursor:pointer}button:hover{border-color:var(--dim)}button:focus-visible,input:focus-visible,textarea:focus-visible{outline:2px solid var(--gold);outline-offset:2px}.on button{background:var(--gold);color:#241c08}
.txt input{font:inherit;font-size:.9rem;background:#0003;color:inherit;border:1px solid var(--line);border-radius:6px;padding:.35rem .6rem;margin-left:.5rem;width:calc(100% - 7rem)}footer{position:fixed;inset:auto 0 0 0;background:#14171a;border-top:1px solid var(--line);padding:.8rem clamp(1rem,4vw,3rem);display:flex;gap:1rem;align-items:center}footer button{margin:0}
textarea{flex:1;min-width:0;height:3.2rem;background:#0004;color:inherit;border:1px solid var(--line);border-radius:6px;padding:.5rem;font:inherit;font-size:.9rem}</style></head><body><header><h1>Building gallery</h1><p>Twenty-eight buildings, each with the room behind its door, and what stands between them. The newest come first; the first twelve and what came with them are kept already. All pictures are from the game. Pick what you like, leave a note where something should change, and copy the list at the bottom into the chat.</p></header><main></main>
<footer><textarea readonly aria-label="Your picks"></textarea><button id="c">Copy picks</button></footer><script>
const D=__DATA__,K='building-picks';let P={};try{P=JSON.parse(localStorage.getItem(K)||'{}')}catch(e){}
const el=(t,a={},...k)=>{const n=document.createElement(t);Object.assign(n,a);n.append(...k);return n},out=document.querySelector('textarea');
const text=()=>{const X=D.filter(x=>x.id in P&&(P[x.id].on||P[x.id].note));out.value=X.map(x=>`#${x.n} ${x.name}${P[x.id].on?'':' (not picked)'}${P[x.id].note?': '+P[x.id].note:''}`).join('\n')||'Nothing picked yet.';try{localStorage.setItem(K,JSON.stringify(P))}catch(e){}};
for(const [t,k] of [['Great houses for a town',x=>x.kind==='building'&&x.set==='city'],['For people who live in water',x=>x.kind==='building'&&x.set==='falls'],['For a graveyard',x=>x.kind==='building'&&x.set==='graveyard'],['For a black swamp',x=>x.kind==='building'&&x.set==='mire'],['New scenery',x=>x.kind==='scenery'&&x.set],['The first twelve',x=>x.kind==='building'&&!x.set],['Their scenery',x=>x.kind==='scenery'&&!x.set]]){const g=el('div',{className:t.includes('cenery')?'grid s':'grid'});for(const x of D.filter(k)){const p=P[x.id]||={},im=(s,a)=>el('img',{src:`gallery/${s}.jpg`,alt:a,loading:'lazy'}),a=el('article',{},im(x.id,x.name));if(x.inside)a.append(el('div',{className:'in'},im(x.id+'_1',x.name+', inside'),im(x.id+'_2',x.name+', inside, the other way')));
const b=el('button',{}),show=()=>{a.classList.toggle('on',!!p.on);b.textContent=p.on?'Picked':'Pick';b.setAttribute('aria-pressed',!!p.on);text()},i=el('input',{placeholder:'A note, if you like',value:p.note||'',oninput:()=>{p.note=i.value;text()}});i.setAttribute('aria-label','Note about '+x.name);b.onclick=()=>{p.on=!p.on;show()};a.append(el('div',{className:'txt'},el('h3',{},x.name,el('i',{},'#'+x.n)),el('p',{},x.about),el('small',{},x.suits.join(', ')),el('div',{},b,i)));g.append(a);show()}document.querySelector('main').append(el('h2',{},t),g)}
document.querySelector('#c').onclick=async e=>{try{await navigator.clipboard.writeText(out.value)}catch(_){out.select();document.execCommand('copy')}e.target.textContent='Copied';setTimeout(()=>e.target.textContent='Copy picks',1400)}</script></body></html>'''
if __name__ == '__main__':
    import buildings.roster as r; r.modules()
    with ThreadPoolExecutor(5) as ex: list(ex.map(one, sys.argv[1:] or SHEET))
    SET = dict(city='castle manor townhall temple fountain knight topiary citywall', falls='palace shell clam grotto lotus corals shells pearllamp waterfall', graveyard='mausoleum chapel digger mansion graves irongate ironfence angel coffins', mire='maw growth sunken eyestalks eggs ribs gibbet deadroots'); SET = {n: k for k, v in SET.items() for n in v.split()}
    OLD = [n for n in SHEET if n not in SET]; ORDER = OLD + [n for n in SHEET if n in SET]      # the numbers they were given stay
    D = [dict(n=ORDER.index(n) + 1, id=n, set=SET.get(n, ''), **{k: v for k, v in s.items() if k not in ('make', 'args')}) for i, (n, s) in enumerate(SHEET.items())]; open(os.path.join(KEEP, 'gallery.html'), 'w', encoding='utf8').write(PAGE.replace('__DATA__', json.dumps(D, ensure_ascii=False)))
