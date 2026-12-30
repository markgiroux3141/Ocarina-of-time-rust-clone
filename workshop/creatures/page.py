"""The page to pick from: everyone, moving (clips.py makes the pictures). python workshop/creatures/page.py"""
import json, os, sys; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), 'craft'))
from roster import all_
OUT = os.environ.get('CREATURES_OUT') or os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'out', 'workshop', 'creatures')
L = json.load(open(os.path.join(OUT, 'gallery', 'list.json'), encoding='utf8')); OTHER = {'gribbold', 'hollyhock'}
among = lambda *g: lambda x: x['group'] in g
G = [('people', 'People', lambda x: x['group'] in ('townsfolk', 'travellers') and x['id'] not in OTHER), ('folk', 'Other folk', lambda x: x['group'] == 'other_folk' or x['id'] in OTHER), ('woods', 'Woods and mountain', among('woods')), ('elements', 'Fire, water and ice', among('elements')), ('dead', 'Desert and the dead', among('desert_and_dead')), ('dungeon', 'Dungeons', among('dungeons')), ('bosses', 'Bosses', among('bosses'))]
DEEP = [('below', 'The dungeon: people', among('below_people')), ('things', 'The dungeon: creatures', among('below_creatures')), ('lords', 'The dungeon: bosses', among('below_bosses')), ('worst', 'The dungeon: the newest', among('below_worst'))]; VILLAGE = [('underfield', 'Underfield', among('underfield'))]; NEW = [('works', 'The Works', among('works')), ('wilds', 'Out of doors, one for each kind of country', among('wilds')), ('giants', 'The large ones', among('giants')), ('tor', 'The Tor, people of stone', among('tor')), ('shoal', 'The Shoal, people of the river', among('shoal'))]; G = G + DEEP + VILLAGE + NEW       # numbers go on where they were; on the page these come first
D, n = [], 0; HAVE = {x['id']: x for x in L}      # everyone has a number, also those there's no picture of yet
for k, t, f in G:
    for i, (g, *_) in all_().items():
        if g != 'first' and f(dict(id=i, group=g)):
            n += 1; x = HAVE.get(i)
            if x: D.append(dict(n=n, id=i, name=x['name'], about=x['about'], h=x['height'], g=k))
assert len(D) == len(L); G = NEW[::-1][:1] + NEW[:-1] + VILLAGE + DEEP[::-1][:1] + DEEP[:-1] + G[:-len(DEEP + VILLAGE + NEW)]; G = [g for g in G if any(d['g'] == g[0] for d in D)]
PAGE = r'''<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Creature gallery</title><style>
:root{--ink:#ece6d8;--dim:#a9a696;--bg:#1d2124;--card:#282d30;--line:#3a4144;--gold:#e8b84a;--on:#2f2a1c}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.45 "Segoe UI",system-ui,sans-serif;padding-bottom:9rem}
header{padding:2rem clamp(1rem,4vw,3rem) .5rem;max-width:64rem}h1{font:600 2rem/1.15 Georgia,"Times New Roman",serif;margin:0 0 .4rem}header p{margin:0;color:var(--dim);max-width:60ch}
nav{position:sticky;top:0;z-index:2;background:var(--bg);border-bottom:1px solid var(--line);padding:.7rem clamp(1rem,4vw,3rem);display:flex;gap:.4rem;flex-wrap:wrap}
button{font:inherit;color:inherit;background:none;border:1px solid var(--line);border-radius:6px;padding:.35rem .8rem;cursor:pointer}button:hover{border-color:var(--dim)}button:focus-visible,textarea:focus-visible,input:focus-visible{outline:2px solid var(--gold);outline-offset:2px}
nav button[aria-pressed=true]{background:var(--ink);color:var(--bg);border-color:var(--ink)}nav span{opacity:.65;font-size:.85em;margin-left:.35em}
h2{font:600 1.35rem Georgia,serif;margin:2rem 0 .8rem}main{padding:0 clamp(1rem,4vw,3rem)}
.grid{display:grid;gap:1rem;grid-template-columns:repeat(auto-fill,minmax(216px,1fr))}.grid.big{grid-template-columns:repeat(auto-fill,minmax(300px,1fr))}
article{background:var(--card);border:1px solid var(--line);border-radius:8px;overflow:hidden;display:flex;flex-direction:column}article.on{border-color:var(--gold);background:var(--on);box-shadow:0 0 0 1px var(--gold)}
.pic{display:block;padding:0;border:0;border-radius:0;width:100%;background:#737b79;cursor:zoom-in}.pic img{display:block;width:100%;height:auto;aspect-ratio:4/5;image-rendering:pixelated}.big .pic img{aspect-ratio:8/7}
.txt{padding:.7rem .8rem .8rem;display:flex;flex-direction:column;gap:.35rem;flex:1}h3{margin:0;font-size:1.02rem;font-weight:600;display:flex;justify-content:space-between;gap:.5rem}h3 i{font-style:normal;color:var(--dim);font-weight:400;font-variant-numeric:tabular-nums}
.txt p{margin:0;color:var(--dim);font-size:.92rem;flex:1}.txt small{color:var(--dim);font-size:.8rem}.pick{margin-top:.3rem}.on .pick{background:var(--gold);border-color:var(--gold);color:#241c08;font-weight:600}
.txt input{font:inherit;font-size:.88rem;background:#0003;color:inherit;border:1px solid var(--line);border-radius:6px;padding:.3rem .5rem;width:100%;display:none}.on .txt input{display:block}
footer{position:fixed;inset:auto 0 0 0;background:#14171a;border-top:1px solid var(--line);padding:.8rem clamp(1rem,4vw,3rem);display:flex;gap:1rem;align-items:center}footer textarea{flex:1;min-width:0;height:3.2rem;resize:vertical;background:#0004;color:var(--ink);border:1px solid var(--line);border-radius:6px;padding:.4rem .6rem;font:14px/1.4 Consolas,monospace}#copy:disabled{opacity:.45;cursor:default}#copy{background:var(--gold);border-color:var(--gold);color:#241c08;font-weight:600;white-space:nowrap}
dialog{border:1px solid var(--line);border-radius:10px;background:var(--card);color:var(--ink);padding:0;max-width:94vw}dialog::backdrop{background:#000b}dialog img{display:block;image-rendering:pixelated;height:min(76vh,800px);max-width:92vw;object-fit:contain}dialog div{display:flex;gap:.6rem;align-items:center;padding:.7rem 1rem}dialog b{flex:1}
.none{color:var(--dim);padding:2rem 0}@media(max-width:560px){footer{flex-direction:column;align-items:stretch}.grid{grid-template-columns:repeat(auto-fill,minmax(160px,1fr))}}
</style></head><body><header><h1>Creature gallery</h1><p>__COUNT__ designs, the newest first. Each one turns round once, then walks, then talks or attacks. Pick the ones you like, then copy the list at the bottom and paste it back to me. Your picks are remembered in this browser.</p></header><nav aria-label="Groups"></nav><main></main>
<footer><textarea id="out" readonly aria-label="Your picks"></textarea><button id="copy">Copy picks</button></footer><dialog><img alt=""><div><b></b><button id="prev">Previous</button><button id="next">Next</button><button id="dpick">Pick</button><button id="shut">Close</button></div></dialog>
<script>
const D=__DATA__,G=__GROUPS__,$=(s,e=document)=>e.querySelector(s),still=matchMedia('(prefers-reduced-motion: reduce)').matches;
let P={};try{P=JSON.parse(localStorage.getItem('creature-picks')||'{}')}catch(e){}
let show='all',cur=0,list=D;const save=()=>{try{localStorage.setItem('creature-picks',JSON.stringify(P))}catch(e){}};
const el=(t,a={},...k)=>{const n=document.createElement(t);for(const i in a)i in n?n[i]=a[i]:n.setAttribute(i,a[i]);n.append(...k);return n};
const seen=new IntersectionObserver(E=>E.forEach(e=>{const i=e.target,w=`gallery/${i.dataset.id}.${e.isIntersecting&&!still?'gif':'png'}`;if(!i.src.endsWith(w))i.src=w}),{rootMargin:'120px'});
const size=h=>{const r=h/60;return r<.45?'Knee high to Link':r<.8?'Waist to chest high':r<1.2?'About Link\'s height':r<1.6?'Half again as tall as Link':'About '+(Math.round(r*2)/2)+' times Link\'s height'};
function toggle(x){if(P[x.id]!==undefined)delete P[x.id];else P[x.id]='';save();paint()}
function card(x){const a=el('article',{id:'c-'+x.id}),im=el('img',{alt:x.name,width:160,height:200,src:`gallery/${x.id}.png`});im.dataset.id=x.id;seen.observe(im);
 const b=el('button',{className:'pick',onclick:()=>toggle(x)}),note=el('input',{placeholder:'A note, if you like',value:P[x.id]||'',oninput:()=>{P[x.id]=note.value;save();text()}});note.setAttribute('aria-label','Note about '+x.name);
 const p=el('button',{className:'pic',onclick:()=>open_(x)},im);p.setAttribute('aria-label','See '+x.name+' larger');a.append(p,el('div',{className:'txt'},el('h3',{},x.name,el('i',{},'#'+x.n)),el('p',{},x.about),el('small',{},size(x.h)),b,note));return a}
function build(){seen.disconnect();const m=$('main');m.replaceChildren();list=[];for(const [k,t] of G){const X=D.filter(x=>x.g===k&&(show==='all'||show===k||(show==='picked'&&P[x.id]!==undefined)));if(!X.length)continue;list.push(...X);m.append(el('h2',{},t),el('div',{className:'grid'+(k==='bosses'||k==='lords'?' big':'')},...X.map(card)))}if(!list.length)m.append(el('p',{className:'none'},'Nothing picked yet.'));paint()}
function text(){const X=D.filter(x=>P[x.id]!==undefined);$('#out').value=X.length?X.map(x=>`#${x.n} ${x.name}`+(P[x.id]?` (${P[x.id]})`:'')).join(', '):'Nothing picked yet.';$('#copy').textContent=`Copy ${X.length} pick${X.length===1?'':'s'}`;$('#copy').disabled=!X.length}
function paint(){for(const x of D){const a=$('#c-'+x.id);if(!a)continue;const on=P[x.id]!==undefined;a.classList.toggle('on',on);const b=$('.pick',a);b.textContent=on?'Picked':'Pick';b.setAttribute('aria-pressed',on)}
 const c=k=>k==='all'?D.length:k==='picked'?Object.keys(P).length:D.filter(x=>x.g===k).length;$('nav').replaceChildren(...[['all','All'],...G,['picked','Picked']].map(([k,t])=>{const b=el('button',{onclick:()=>{show=k;build();scrollTo(0,0)}},t,el('span',{},c(k)));b.setAttribute('aria-pressed',show===k);return b}));text();if($('dialog').open)dlg()}
function dlg(){const x=list[cur];$('dialog img').src=`gallery/${x.id}.${still?'png':'gif'}`;$('dialog img').alt=x.name;$('dialog b').textContent=`#${x.n} ${x.name}`;$('#dpick').textContent=P[x.id]!==undefined?'Picked':'Pick'}
function open_(x){cur=list.indexOf(x);dlg();$('dialog').showModal()}const go=d=>{cur=(cur+d+list.length)%list.length;dlg()};
$('#prev').onclick=()=>go(-1);$('#next').onclick=()=>go(1);$('#shut').onclick=()=>$('dialog').close();$('#dpick').onclick=()=>toggle(list[cur]);$('dialog').onkeydown=e=>{if(e.key==='ArrowRight')go(1);if(e.key==='ArrowLeft')go(-1)};$('dialog').onclick=e=>{if(e.target===$('dialog'))$('dialog').close()};
$('#copy').onclick=async()=>{const t=$('#out');t.select();try{await navigator.clipboard.writeText(t.value)}catch(e){document.execCommand('copy')}$('#copy').textContent='Copied';setTimeout(text,1400)};build();
</script></body></html>'''
open(os.path.join(OUT, 'gallery.html'), 'w', encoding='utf8').write(PAGE.replace('__COUNT__', str(len(D))).replace('__DATA__', json.dumps(D, ensure_ascii=False).replace('</', '<\\/')).replace('__GROUPS__', json.dumps([g[:2] for g in G]))); print(len(D), 'on the page', {k: sum(d['g'] == k for d in D) for k, *_ in G})
