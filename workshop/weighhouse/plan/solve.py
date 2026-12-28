# The Weighhouse as rules; explores every state a player can reach.
from collections import deque
import sys
# state: room, items(frozenset), keys in hand, locks opened, facts
def tilt(f,booted=None):
    d=2-(2 if 'B' in f else 0)
    if 'C' in f: d+=1 if 'Cw' in f else -1
    if booted: d+=1 if booted=='W' else -1
    return (d>0)-(d<0)          # 1 west down, 0 level, -1 east down
ITEMS={3:'K1',5:'K2',13:'K4',7:'boots',15:'bosskey'}   # taken where they lie
def moves(st,ban=()):
    r,it,op,f=st; keys=len([i for i in it if i[0]=='K'])-len(op)
    has=lambda i:i in it and i not in ban
    go=lambda r2,op2=op,f2=f:(r2,it,op2,f2)
    got=ITEMS.get(r)
    if got and got not in it and got not in ban: yield 'take '+got,(r,it|{got},op,f)
    if r==2 and has('boots') and 'K3' not in it and 'K3' not in ban: yield 'take K3',(r,it|{'K3'},op,f)
    def lock(n,to):
        if n in op: yield f'to {to}',go(to)
        elif keys>0: yield f'unlock {to}',go(to,op|{n})
    if r==0: yield 'to 1',go(1)
    if r==1:
        yield 'to 0',go(0); yield 'to 16',go(16)
        sides=[('W',f)]
        opts=[f]
        if 'C' in f: opts=[f|{'Cw'},f-{'Cw'}]              # the crystal, from the floor or a pan
        for g in opts:
            t=tilt(g)
            if t==1: yield 'pan to 2',go(2,op,g)
            if t==-1: yield 'pan to 9',go(9,op,g)
            if t==0:
                yield 'cross to 5',go(5,op,g); yield 'cross to 6',go(6,op,g)
                if has('boots'):
                    if tilt(g,'W')==1: yield 'boots to 2',go(2,op,g)
                    if tilt(g,'E')==-1: yield 'boots to 9',go(9,op,g)
        if 'C' in f:                                       # board the low pan, then the crystal
            e=f-{'Cw'}; w=f|{'Cw'}
            if tilt(w)==1 and tilt(e)==-1:
                yield 'ride to 12',go(12,op,e); yield 'ride to 14',go(14,op,w)
                if has('boots'): yield 'ride booted to 5',go(5,op,e); yield 'ride booted to 6',go(6,op,w)
    if r==2:
        yield 'to 1',go(1); yield 'to 3',go(3)
        yield from lock('L1',4)
        if has('boots') and 'D' in f: yield 'to 8',go(8)
    if r==3: yield 'to 2',go(2)
    if r==4:
        yield 'to 2',go(2)
        if 'B' not in f: yield 'DROP WEIGHT B',go(4,op,f|{'B'})
        else: yield 'to 1',go(1)
    if r==5: yield 'to 1',go(1)
    if r==6:
        yield 'to 1',go(1); yield from lock('L2',7)
    if r==7:
        if 'boots' in it or 'boots' in ban: yield 'to 6',go(6)
        if has('boots'): yield 'to 8',go(8)
    if r==8:
        yield 'to 7',go(7); yield 'to 2',go(2,op,f|{'D'})
    if r==9:
        yield 'to 1',go(1); yield from lock('L3',10)
    if r==10: yield 'to 9',go(9); yield 'to 11',go(11)
    if r==11:
        yield 'to 10',go(10)
        if has('boots') and 'C' not in f: yield 'RELEASE WEIGHT C',go(11,op,f|{'C','Cw'})
        if 'C' in f: yield 'to 1',go(1)
    if r==12: yield 'to 1',go(1); yield 'to 13',go(13)
    if r==13: yield 'to 12',go(12); yield 'to 1',go(1)
    if r==14: yield 'to 1',go(1); yield from lock('L4',15)
    if r==15: yield 'to 14',go(14); yield 'to 1',go(1)
    if r==16:
        yield 'to 1',go(1)
        if has('bosskey'): yield 'to 17',go(17)
    if r==17: yield 'to 16',go(16)
def explore(ban=()):
    s=(0,frozenset(),frozenset(),frozenset()); seen={s:None}; q=deque([s]); back={}
    while q:
        a=q.popleft()
        for n,b in moves(a,ban):
            back.setdefault(b,[]).append(a)
            if b not in seen: seen[b]=(a,n); q.append(b)
    return seen,back
if __name__=='__main__':
    seen,back=explore(); goals=[s for s in seen if s[0]==17]
    ok=set(goals); q=deque(goals)
    while q:
        for a in back.get(q.popleft(),[]):
            if a not in ok: ok.add(a); q.append(a)
    print('states',len(seen),'that can still win',len(ok))
    for b in ['boots','K1','K2','K3','K4','bosskey']: print('without',b,':','can win' if any(s[0]==17 for s in explore((b,))[0]) else 'no way to the boss')
    g=min(goals,key=lambda s:0); path=[]; s=goals[0]
    while seen[s]: path.append(seen[s][1]); s=seen[s][0]
    print(len(path),' > '.join(reversed(path))); print('rooms never entered',set(range(18))-{s[0] for s in seen})
    vis=[0]+[int(p.split()[-1]) for p in reversed(path) if p.split()[-1].isdigit()]; print('rooms on the shortest way',len(set(vis)),'missing',set(range(18))-set(vis),'hub visits',vis.count(1))
    print('max keys spare',max(len([i for i in s[1] if i[0]=='K'])-len(s[2]) for s in seen))
