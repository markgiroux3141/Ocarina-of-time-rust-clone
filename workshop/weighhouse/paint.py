# The Weighhouse's own pictures. python paint.py OUT [name...]   Each is for one kind of face; what's `mirrored` is half of it.
import sys,os,json
import numpy as np
from concurrent.futures import ProcessPoolExecutor
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from brush import *
ALL={}
def pic(w,h,across,mirrored=False,wrap='',surface='wood',**light):
    def deco(f): ALL[f.__name__]=(f,w,h,across,mirrored,wrap,surface,light); return f
    return deco
OAK=dict(light='#c48c50',dark='#54341a'); DARK=dict(light='#9c6638',dark='#38200f'); PALE=dict(light='#cfa468',dark='#6c4622'); RED=dict(light='#a8623a',dark='#44200f')
def panel(f,x0,y0,x1,y1,wood=OAK,along='y',deep=1.6,field=True):
    "a panel let into a frame, its middle raised again"
    m=f.rect(x0,y0,x1,y1); f.wood(m,along,tone=.04,z=-deep,knots=.4,**wood); d=nd.distance_transform_edt(m)/K
    f.dirt=np.maximum(f.dirt,(.75*(1-smooth(0,1.1,d)))*m)
    if field: f.z+=m*deep*.75*smooth(1.6,3.4,d); f.dirt=np.maximum(f.dirt,m*.3*np.exp(-((d-1.7)/.5)**2))
def frame(f,x0,y0,x1,y1,wood=OAK,**k): m=f.rect(x0,y0,x1,y1); f.wood(m,'x' if x1-x0>y1-y0 else 'y',knots=.2,**{**wood,**k}); f.bevel(m,.9,.7)
def crest(f,x,y,s,h=1.3,mask=None):
    "the house's mark: a pair of scales"
    p=lambda *q:[(x+a*s,y+b*s) for a,b in q]; t=max(.17*s,.62)
    m=f.line(p((0,-.95),(0,.8)),t)|f.line(p((-.9,-.6),(.9,-.6)),t)|f.disc(x,y-.95*s,.17*s)|f.line(p((-.42,.86),(.42,.86)),t*1.1)
    for k in (-1,1):
        m|=f.line(p((.86*k,-.6),(.86*k-.32,.1),(.86*k+.32,.1),(.86*k,-.6)),t*.55)|((np.hypot(f.x-x-.86*k*s,f.y-y-.1*s)<.4*s)&(f.y>y+.06*s))
    f.raise_(m,h,.45); f.shadow(m,.5,.5,.35,.6); return m

# ---- the counters
@pic(64,32,75,True,foot=.35)
def counter_front(f):
    f.wood(f.rect(0,0,64,32),'x',**DARK); 
    frame(f,0,0,64,5); frame(f,0,27,64,32,tone=-.12); 
    for x0,x1 in ((0,4.5),(31,35)): frame(f,x0,5,x1,27)
    frame(f,60.5,5,64,27)
    panel(f,4.5,5,31,27,RED); panel(f,35,5,60.5,27,RED)
    f.shadow(f.rect(0,0,64,5),.7,.7)
    for x in (2.2,33,62.5): f.nail(x,2.6,.8,'#b08848'); f.nail(x,29.4,.8,'#b08848')
@pic(32,32,44,foot=.35)
def counter_end(f):
    f.wood(f.rect(0,0,32,32),'x',**DARK); frame(f,0,0,32,5); frame(f,0,27,32,32,tone=-.12); frame(f,0,5,5,27); frame(f,27,5,32,27); panel(f,5,5,27,27,RED); f.shadow(f.rect(0,0,32,5),.7,.7)
    for x in (2.5,29.5): f.nail(x,2.6,.8,'#b08848'); f.nail(x,29.4,.8,'#b08848')
@pic(64,32,75,True)
def counter_top(f):
    f.boards(6,0,64,32,4,'x',**PALE); f.boards(0,0,6,32,1,'y',**OAK); f.dirt=np.maximum(f.dirt,.7*np.exp(-((f.x-6)/.45)**2))
    d=np.minimum(np.minimum(f.y,32-f.y),f.x); f.z-=1.2*(1-smooth(0,1.6,d))
    for y in (4,12,20,28): f.nail(3,y,.7)
    # a ring where something heavy stood, and an ink stain
    r=f.ring(46,13,6.5,.8)&(f.noise(2)>-.35); f.dirt=np.maximum(f.dirt,.42*r); b=np.clip(1-np.hypot((f.x-24)/3.2,(f.y-22)/2.2)+f.noise(1)*.5,0,1); f.c=f.c*(1-.75*smooth(0,.5,b))[...,None]
@pic(32,8,30,wrap='x')
def board_edge(f):
    m=f.rect(0,0,32,8); f.wood(m,'x',**OAK); f.z-=1.3*(1-smooth(0,1.7,np.minimum(f.y,8-f.y))); f.dirt=np.maximum(f.dirt,.55*smooth(5,8,f.y))
# ---- timber
@pic(32,64,32,wrap='y')
def timber(f):
    m=f.rect(0,0,32,64); f.wood(m,'y',knots=3,**OAK); d=np.minimum(f.x,32-f.x); f.z-=2*(1-smooth(0,3,d))
    for x,y0,y1 in ((10,4,26),(21,30,58)):
        c=(abs(f.x-x-f.noise(1,6)*.8)<.35*np.sin(np.pi*np.clip((f.y-y0)/(y1-y0),0,1))); f.dirt=np.maximum(f.dirt,.85*c); f.z-=.6*c
@pic(64,32,64,wrap='x')
def timber_long(f):
    m=f.rect(0,0,64,32); f.wood(m,'x',knots=3,**OAK); d=np.minimum(f.y,32-f.y); f.z-=2*(1-smooth(0,3,d))
    for y,x0,x1 in ((11,4,27),(20,30,60)):
        c=(abs(f.y-y-f.noise(6,1)*.8)<.35*np.sin(np.pi*np.clip((f.x-x0)/(x1-x0),0,1))); f.dirt=np.maximum(f.dirt,.85*c); f.z-=.6*c
# ---- the crate, the coffer, the boxes on the shelves
@pic(64,64,60)
def crate_side(f):
    f.boards(0,0,64,64,5,'x',uneven=.2,**OAK); f.dirt=np.maximum(f.dirt,.25)
    a=np.array; w=8.5; diag=abs((f.x-f.y))/np.sqrt(2)<4.2; f.shadow(diag,.7,.8); f.wood(diag,'x',tone=.06,knots=1,z=2,**PALE); f.bevel(diag,1,.8)
    r=f.rect(0,0,64,w)|f.rect(0,64-w,64,64)|f.rect(0,0,w,64)|f.rect(64-w,0,64,64); f.shadow(r,.75,.9)
    for m,al in ((f.rect(0,0,64,w),'x'),(f.rect(0,64-w,64,64),'x'),(f.rect(0,w,w,64-w),'y'),(f.rect(64-w,w,64,64-w),'y')): f.wood(m,al,z=3,knots=1,**PALE); f.bevel(m,1.1,1)
    for x in (4.2,59.8):
        for y in (2.6,6,58,61.4): f.nail(x+(.9 if y in(2.6,61.4) else -.9),y,.75)
        for y in (24,40): f.nail(x,y,.75)
def straps(f,w,h,xs,t):
    for x in xs:
        m=f.rect(x-t/2,0,x+t/2,h); f.shadow(m,.7,.7); f.iron(m,z=2.2); f.bevel(m,.8,.8)
        for y in np.arange(2.5,h,max(5,h/5)): f.nail(x,y,.8)
@pic(64,32,70,foot=.3)
def coffer_front(f):
    f.boards(0,0,64,32,3,'x',**RED)
    straps(f,64,32,(15,49),5); m=f.rect(0,0,64,3.6)|f.rect(0,28.6,64,32)|f.rect(0,0,3.4,32)|f.rect(60.6,0,64,32); f.shadow(m,.7,.7); f.iron(m,z=2.6); f.bevel(m,.8,.8)
    for x in (1.8,8.5,22,29,35,42,55.5,62.2): f.nail(x,1.9,.75); f.nail(x,30.3,.75)
    p=(abs(f.x-32)<5)&(f.y>3)&(f.y<17-abs(f.x-32)*.5); f.shadow(p,.8,.8); f.bronze(p,z=3.4); f.bevel(p,.9,1)
    k=f.disc(32,8.6,1.35)|(f.rect(31.4,8.6,32.6,12.6)); f.c[k]=10; f.dirt[k]=.8; f.sink(k,1.5,.3)
@pic(32,32,44,foot=.3)
def coffer_side(f):
    f.boards(0,0,32,32,3,'x',**RED); m=f.rect(0,0,32,3.6)|f.rect(0,28.6,32,32)|f.rect(0,0,3.4,32)|f.rect(28.6,0,32,32); f.shadow(m,.7,.7); f.iron(m,z=2.6); f.bevel(m,.8,.8)
    for x in (1.8,11,21,30.2): f.nail(x,1.9,.75); f.nail(x,30.3,.75)
    r=f.ring(16,17,4.6,1.5)&(f.y>16); f.shadow(r,.8,.6); f.iron(r,z=3,tone=.15); f.bevel(r,.6,1); b=f.rect(10.5,13.6,21.5,16.6); f.iron(b,z=3.4); f.bevel(b,.8,1)
@pic(64,32,70)
def coffer_lid(f):
    f.boards(0,0,64,32,4,'x',tone=-.1,**RED); m=f.rect(0,0,64,3)|f.rect(0,29,64,32)|f.rect(0,0,3,32)|f.rect(61,0,64,32); f.wood(m,'x',z=2,**DARK); f.bevel(m,.9,.9); f.shadow(m,.7,.8); straps(f,64,32,(15,49),4.4)
@pic(64,32,62)
def coffer_in(f):
    f.flat(f.rect(0,0,64,32),'#1c100a'); d=np.minimum(np.minimum(f.x,64-f.x),np.minimum(f.y,32-f.y)); f.c*=(.5+1.2*np.exp(-(d/3.5)**2))[...,None]
    for x,y in ((40,20),(44,22.5),(37.5,23.6),(18,11)):
        c=f.disc(x,y,2); f.shadow(c,.6,.5); f.bronze(c,z=1.4,tone=.15,patina=0); f.bevel(c,.7,.7)
def label(f,x0,y0,x1,y1,n=2):
    m=f.rect(x0,y0,x1,y1); f.shadow(m,.6,.5,.4,.5); f.flat(m,'#d8c898',z=f.z.max()*.5+.6,rough=.12); f.c*=np.where(m,1-.35*(1-smooth(0,1.1,nd.distance_transform_edt(m)/K)),1)[...,None]
    for k in range(n):
        y=y0+(k+1)*(y1-y0)/(n+1); l=(abs(f.y-y-f.noise(.7,3)*.3)<.42)&(f.x>x0+1.3)&(f.x<x1-1.3-k*2)&(f.noise(.6,3)>-.55); f.c[l]=rgb('#4a3420')
def boxy(f,wood,n):
    f.boards(0,0,32,32,n,'x',uneven=.12,**wood); d=np.minimum(np.minimum(f.x,32-f.x),np.minimum(f.y,32-f.y)); f.z-=1.6*(1-smooth(0,2,d)); f.dirt=np.maximum(f.dirt,.25*(1-smooth(0,1.5,d)))
@pic(32,32,34,foot=.25)
def box_label(f): boxy(f,OAK,2); label(f,8,9,24,21); [f.nail(x,y,.7) for x in (2.6,29.4) for y in (3,29)]
@pic(32,32,34,foot=.25)
def box_pull(f):
    boxy(f,RED,1); m=f.rect(2.5,2.5,29.5,29.5); f.z-=.9*(f.ring(16,16,0,0)|(m&~f.rect(4,4,28,28))); f.dirt=np.maximum(f.dirt,.5*(m&~f.rect(4,4,28,28)))
    r=f.ring(16,17,3.6,1.3)&(f.y>16.5); f.shadow(r,.8,.5); f.bronze(r,z=2.5,tone=.1); f.bevel(r,.6,1); p=f.disc(16,15.4,2.4); f.bronze(p,z=2); f.bevel(p,1,1)
@pic(32,32,34,foot=.25)
def box_bound(f):
    boxy(f,PALE,3)
    for x in (8,24): m=f.rect(x-1.6,0,x+1.6,32); f.shadow(m,.6,.5); f.iron(m,z=1.6); f.bevel(m,.7,.7); [f.nail(x,y,.65) for y in (3.5,16,28.5)]
    crest(f,16,16.5,5.2,.9)
@pic(32,32,40)
def shelf_back(f): f.boards(0,0,32,32,4,'y',tone=-.2,uneven=.14,**DARK); f.dirt=np.maximum(f.dirt,.25)
# ---- the table
@pic(64,32,85,True)
def table_top(f):
    f.boards(7,0,64,32,4,'x',uneven=.2,**OAK); m=f.rect(0,0,7,32); f.wood(m,'y',z=.8,**PALE); f.bevel(m,.9,.8); f.dirt=np.maximum(f.dirt,.7*np.exp(-((f.x-7.2)/.5)**2)); [f.nail(3.5,y,.8) for y in (4,12,20,28)]
    for (a,b,c,d) in ((30,6,41,9),(44,22,57,18),(20,26,27,28)): l=f.line([(a,b),(c,d)],.55); f.sink(l,.8,.25); f.dirt=np.maximum(f.dirt,.5*l)
    d=np.minimum(np.minimum(f.y,32-f.y),f.x); f.z-=1.2*(1-smooth(0,1.6,d))
# ---- the sack
@pic(32,64,85,True,surface='dirt',foot=.3)
def sack(f):
    m=f.rect(0,0,32,64); f.flat(m,'#b89860',rough=.12); f.z+=.28*np.sin(f.x*np.pi*1.6)*np.sin(f.y*np.pi*1.6); fold=f.noise(2.2,14)*(.4+1.1*np.exp(-((f.y-12)/9)**2)); f.z+=fold*1.6; f.c*=(1+.13*fold)[...,None]
    t=f.rect(0,11.5,32,15); f.flat(t,'#6a4a28',z=2.5); f.z+=.7*np.sin((f.x+f.y*1.2)*2.6)*t; f.shadow(t,.8,1.2)
    s=(abs(f.x-1.2)<.5); f.dirt=np.maximum(f.dirt,.5*s)
    for y in np.arange(18,63,3.4): l=f.line([(0,y),(3.4,y+1)],.6); f.c[l]=rgb('#5a4020')
    r=f.noise(1)>-1.1
    for q in (f.ring(20,38,8.6,1.2)&r,): f.c[q]=f.c[q]*.45
    z=f.z.copy(); k=crest(f,20,38.6,5.4,0)&r; f.c[k]*=.4; f.z=z
# ---- boarded doors
@pic(32,64,60,True)
def door_dark(f):
    f.boards(0,0,32,64,3,'y',tone=-.25,uneven=.12,**DARK)
    for y in (13,50): m=f.rect(6,y-3,32,y+3)&(f.x>6+abs(f.y-y)*.9); f.shadow(m,.8,.8); f.iron(m,z=2,tone=-.1); f.bevel(m,.8,.8); [f.nail(x,y,.8) for x in (12,20,28)]
@pic(64,16,130)
def plank_nailed(f):
    m=f.rect(0,0,64,16); f.wood(m,'x',knots=3,**PALE); d=np.minimum(f.y+f.noise(3)*.5,16-f.y+f.noise(3)*.5); f.z-=1.8*(1-smooth(0,1.8,d)); f.dirt=np.maximum(f.dirt,.6*(1-smooth(0,1.6,np.minimum(f.x,64-f.x))))
    for x in (4,59.5): f.nail(x,5,1,'#54545c'); f.nail(x+.8,11.2,1,'#54545c')
    c=(abs(f.y-8.5-f.noise(5,1)*.8)<.4)&(f.x>40); f.dirt=np.maximum(f.dirt,.85*c)
# ---- along the walls
@pic(32,64,48,wrap='x',foot=.35)
def wainscot(f):
    f.wood(f.rect(0,0,32,64),'x',**DARK); frame(f,0,0,32,7); frame(f,0,56,32,64,tone=-.1); f.wood(f.rect(0,7,4,56)|f.rect(28,7,32,56),'y',**OAK); panel(f,4,7,28,56,RED); f.shadow(f.rect(0,0,32,7),.7,.8)
    f.z-=.9*((abs(f.y-5)<.4)|(abs(f.y-58.4)<.4)); f.dirt=np.maximum(f.dirt,.5*((abs(f.y-5)<.5)|(abs(f.y-58.4)<.5)))
@pic(32,32,32,wrap='x')
def moulding(f):
    f.wood(f.rect(0,0,32,32),'x',**OAK); a=f.rect(0,0,32,7); f.bevel(f.rect(-1,0,33,7),1.5,1.5); f.shadow(a,.8,1)
    for i in range(4): m=f.rect(i*8+1.4,9,i*8+6.6,18); f.wood(m,'y',z=2.4,tone=.06,**PALE); f.bevel(m,1,1); f.shadow(m,.8,.8)
    b=f.rect(-1,20,33,32); f.bronze(b,z=1); f.bevel(b,1.2,1.2)
    for i in range(4): c=f.disc(i*8+4,26,2.5); f.bronze(c,z=1.5,tone=.1,patina=.1); f.z+=c*1.8*np.sqrt(np.clip(1-((np.hypot(f.x-i*8-4,f.y-26))/2.5)**2,0,1)); f.shadow(c,.7,.6)
@pic(32,64,40,wrap='y')
def pilaster_shaft(f):
    f.wood(f.rect(0,0,32,64),'y',knots=1,**DARK); d=np.minimum(f.x,32-f.x); f.z-=2*(1-smooth(0,2.4,d))
    for x in (9.5,16,22.5): m=abs(f.x-x)<2.1; f.z-=1.7*np.sqrt(np.clip(1-((f.x-x)/2.1)**2,0,1)); f.dirt=np.maximum(f.dirt,.35*m*(1-abs(f.x-x)/2.4))
@pic(32,32,54,surface='stone',foot=.35)
def foot_stone(f):
    m=f.rect(0,0,32,32); f.stone(m); d=np.minimum(np.minimum(f.x,32-f.x),np.minimum(f.y,32-f.y)); f.z-=2.6*(1-smooth(0,2.4,d)); f.sink(f.rect(6,6,26,26),1.3,1); f.raise_(f.rect(8.5,8.5,23.5,23.5),1,1)
@pic(32,32,50,surface='stone')
def cap_stone(f):
    m=f.rect(0,0,32,32); f.stone(m); a=f.rect(0,0,32,6); f.raise_(a,2,1.4); f.shadow(a,.7,1); b=f.rect(0,27,32,32); f.raise_(b,1.6,1.2); crest(f,16,17,7.6,2)
# ---- bronze and iron
@pic(32,16,32,wrap='x',surface='stone')
def band(f):
    m=f.rect(-1,0,33,16); f.bronze(m); f.bevel(m,1.6,1.8); f.z-=.9*((abs(f.y-3.4)<.4)|(abs(f.y-12.6)<.4)); f.dirt=np.maximum(f.dirt,.55*((abs(f.y-3.4)<.5)|(abs(f.y-12.6)<.5)))
    for i in range(4): d=np.hypot(f.x-i*8-4,f.y-8)/1.9; c=d<1; f.z+=2.2*np.sqrt(np.clip(1-d*d,0,1)); f.dirt=np.maximum(f.dirt,.6*(1-smooth(1,1.7,d))*(d>=1))
@pic(16,32,14,wrap='y',surface='stone')
def iron_bar(f): m=f.rect(0,-1,16,33); f.iron(m,tone=.08); d=np.minimum(f.x,16-f.x); f.z-=2*(1-smooth(0,3,d))
@pic(64,64,145,True,surface='stone')
def pan_quarter(f):
    # a quarter of the plate: its middle is the lower right corner
    m=f.rect(0,0,64,64); f.bronze(m,patina=.55); cx=cy=64; r=np.hypot(f.x-cx,f.y-cy); e=np.minimum(f.x,f.y)
    rim=e<7; f.bronze(rim,z=2.4,tone=.06,patina=.2); f.bevel(rim,1.2,1.2); f.shadow(rim,.8,1)
    for p in (4,12.5,21,29.5,38,46.5,55,63.5):
        for x,y in ((p,3.5),(3.5,p)): f.nail(x,y,1.05,'#caa050')
    def groove(q,t=.55,h=1.1): f.z-=h*q; f.dirt=np.maximum(f.dirt,.6*nd.gaussian_filter(q.astype(float),K*.3))
    groove(abs(r-52)<.6); groove(abs(r-47)<.5); groove(abs(r-24)<.6)
    a=np.degrees(np.arctan2(cy-f.y,cx-f.x))
    for k in range(0,91,15): l=(abs(r*np.sin(np.radians(a-k)))<.45)&(r>24)&(r<47); groove(l)
    t=(abs(((a+3.75)%7.5)-3.75)*np.pi/180*r<.5)&(r>48.2)&(r<51); groove(t)
    boss=r<20; f.bronze(boss,z=2.2,tone=.12,patina=.15); f.bevel(boss,1.6,1.8); f.shadow(boss,.7,1); groove(abs(r-15)<.6); groove(abs(r-5)<.5)
    # where the corner's ring is let in
    c=f.ring(12.5,12.5,3.4,1.5); f.iron(c,z=2.5); f.bevel(c,.7,1); f.shadow(c,.8,.6)
    w=np.clip(f.noise(5)*.8+f.noise(1.5)*.5,0,1); f.dirt=np.maximum(f.dirt,.3*w)
@pic(32,32,38,True,surface='stone')
def toll_quarter(f):
    m=f.rect(0,0,32,32); f.bronze(m,patina=.4); r=np.hypot(f.x-32,f.y-32); e=np.minimum(f.x,f.y); rim=e<4.2; f.bronze(rim,z=2,patina=.15); f.bevel(rim,1,1); f.shadow(rim,.8,.8)
    for p in (2.2,10,18,26): f.nail(p,2.1,.8,'#caa050'); f.nail(2.1,p,.8,'#caa050')
    for q in (24,21,9): g=abs(r-q)<.5; f.z-=1*g; f.dirt=np.maximum(f.dirt,.55*g)
@pic(64,32,60,wrap='x',surface='stone')
def bowl(f):
    f.bronze(f.rect(-1,0,65,32),patina=.5,tone=-.05); a=f.rect(-1,0,65,5); f.raise_(a,1.6,1); f.shadow(a,.7,1)
    for i in range(8): c=((f.x-i*8-4)/3.1)**2+((f.y-7)/21)**2; q=(c<1)&(f.y>7); f.z-=1.6*np.sqrt(np.clip(1-c,0,1))*q; f.dirt=np.maximum(f.dirt,.35*q*(1-c))
@pic(64,64,188,True,surface='stone')
def weight_body(f):
    # half round it: the mark in the middle of the picture, light and dark down it as bronze has
    m=f.rect(-1,0,65,64); f.bronze(m,patina=.45)
    for y,h in ((0,5),(16,3.4),(54,10)): b=f.rect(-1,y,65,y+h); f.raise_(b,2,1.2); f.shadow(b,.65,1.1)
    for y in (57.5,61): g=abs(f.y-y)<.4; f.z-=g; f.dirt=np.maximum(f.dirt,.5*g)
    s=f.ring(32,35.5,14,1.9); f.shadow(s,.6,.8); f.raise_(s,1.8,.8); d=f.disc(32,35.5,13); f.z-=.7*d; f.c[d]*=.86; crest(f,32,36.5,8.6,2.2)
    for x in (8,56):
        for k,y in enumerate((27,33,39,45)): q=f.rect(x-4.5,y,x+4.5,y+2.2); f.raise_(q,1.4,.6); f.shadow(q,.6,.5)
    sh=.86+.3*np.cos((f.x-20)/64*2*np.pi)+.12*np.cos((f.x-20)/64*4*np.pi); f.c*=sh[...,None]
@pic(32,32,100,True,surface='stone')
def weight_top(f):
    f.bronze(f.rect(0,0,32,32),patina=.35); r=np.hypot(f.x-32,f.y-32)
    for q in (28,22,12): g=abs(r-q)<.6; f.z-=1.2*g; f.dirt=np.maximum(f.dirt,.6*g)
@pic(64,64,67,True,surface='stone')
def dial(f):
    # half of the dial: enamel in a bronze rim, the marks over an arc round the needle's foot
    f.bronze(f.rect(0,0,64,64),patina=.2); p=f.rect(5,6,65,58); d=nd.distance_transform_edt(p)/K; f.flat(p,'#e4d8b4',z=-1.6,rough=.05); f.shadow(~p,.75,1.1); f.gloss[p]=.25
    f.c*=np.where(p,1-.3*(1-smooth(0,6,d))-.10*np.clip(f.noise(5),0,1),1)[...,None]
    r=np.hypot((f.x-64)*1.0,(f.y-54)*1.35); a=np.degrees(np.arctan2(54-f.y*1.0,64-f.x)*1.0); a=np.degrees(np.arctan2((54-f.y)*1.35,64-f.x))
    ink=rgb('#3a2418'); red=rgb('#a83020')
    f.c[(abs(r-52)<.8)&p&(a>8)]=ink
    for k in range(10,95,10): l=(abs(r*np.sin(np.radians(a-k)))<(.95 if k%30==0 or k==90 else .55))&(r<51)&(r>(41 if k%30==0 or k==90 else 45.5))&p; f.c[l]=red if k==90 else ink
    crk=(abs(f.noise(3))<.012)&p; f.c[crk]*=.7
    for x,y in ((2.6,3),(2.6,32),(2.6,61),(33,3),(33,61)): f.nail(x,y,1.3,'#d0a048')
@pic(8,32,8,surface='stone')
def needle(f): m=f.rect(0,0,8,32); f.flat(m,'#b02c1c'); f.gloss[:]=.6; f.z-=2*(1-smooth(0,3,np.minimum(f.x,8-f.x))); b=f.rect(0,25,8,32); f.bronze(b,z=1); f.shadow(b,.6,.5)
@pic(32,32,46,surface='stone')
def slot(f):
    m=f.rect(0,0,32,32); f.iron(m); d=np.minimum(np.minimum(f.x,32-f.x),np.minimum(f.y,32-f.y)); f.z-=2*(1-smooth(0,2,d)); h=f.rect(9,8,23,25); f.shadow(~h,.9,1); f.c[h]=rgb('#0a0806'); f.sink(h,3,1); f.gloss[h]=0
    l=f.rect(7.6,6.6,24.4,26.4)&~h; f.iron(l,z=2,tone=.2); f.bevel(l,.6,1); [f.nail(x,y,1.2) for x in (4,28) for y in (4,16,28)]
@pic(32,32,40,True,surface='stone')
def wheel(f):
    m=f.rect(0,0,32,32); f.c[m]=rgb('#1a0e06'); r=np.hypot(f.x-32,f.y-32); a=np.arctan2(32-f.y,32-f.x)
    s=((abs(r*np.sin(a-np.pi/4))<2.3)|(f.x>30)|(f.y>30)); f.wood(s,'y',z=2,**PALE); f.bevel(s,1,1)
    q=(r>21); f.wood(q,'y',z=3,**OAK); f.bevel(q,1.2,1.2); f.shadow(q,.8,.9); t=(r>26.5); f.bronze(t,z=3.6,tone=.06); f.bevel(t,1,1); b=r<8; f.bronze(b,z=4,tone=.1); f.bevel(b,1.4,1.6); f.shadow(b|s,.7,.8)
# ---- the column's stone
@pic(64,64,150,wrap='x',surface='stone')
def shaft_stone(f):
    f.stone(f.rect(-1,0,65,64))
    for i in range(8): x=i*8+4; d=abs(f.x-x)/3.2; f.z-=2.6*np.sqrt(np.clip(1-d*d,0,1)); f.dirt=np.maximum(f.dirt,.4*np.clip(1-d*1.1,0,1))
    j=abs(f.y-63.4)<.6; f.z-=1.5*j; f.dirt=np.maximum(f.dirt,.7*j); f.dirt=np.maximum(f.dirt,.25*np.clip(f.noise(6)-.3,0,1))
@pic(64,32,150,wrap='x',surface='stone')
def drum_stone(f):
    f.stone(f.rect(-1,0,65,32)); a=f.rect(-1,0,65,6); b=f.rect(-1,25,65,32); f.raise_(a,2,1.4); f.raise_(b,2,1.4); f.shadow(a,.6,.9)
    for i in range(8): c=f.rect(i*8+1.6,9.5,i*8+6.4,21.5); f.raise_(c,2,1); f.shadow(c,.65,.9)
@pic(32,32,30,surface='stone')
def iron_face(f): m=f.rect(0,0,32,32); f.iron(m,tone=.05); d=np.minimum(np.minimum(f.x,32-f.x),np.minimum(f.y,32-f.y)); f.z-=1.6*(1-smooth(0,2,d)); [f.nail(x,y,1.1) for x in (5,27) for y in (5,27)]

@pic(32,32,60,wrap='xy',surface='stone')
def rough_stone(f): f.stone(f.rect(-1,-1,33,33)); f.dirt=np.maximum(f.dirt,.25*np.clip(f.noise(4)-.3,0,1))
@pic(64,32,60,True,surface='stone')
def sleeve(f):
    m=f.rect(0,0,64,32); f.bronze(m,patina=.4); e=np.minimum(np.minimum(f.x,f.y),32-f.y); r=e<4; f.bronze(r,z=2,tone=.05,patina=.15); f.bevel(r,1,1); f.shadow(r,.75,.9)
    [f.nail(x,y,.95,'#caa050') for x in (2,14,26,38,50,62) for y in (2,30)]; f.nail(2,16,.95,'#caa050')
    s=f.ring(64,16,10.4,1.3); f.shadow(s,.6,.6); f.raise_(s,1.6,.6); q=crest(f,64,16.6,6.6,1.6)
    for k in range(4): x=12+k*9; l=f.line([(x,8),(x+5,16),(x,24)],1.1); f.raise_(l,1.3,.5); f.shadow(l,.6,.5)
@pic(32,64,40,wrap='xy',surface='stone')
def bronze_shaft(f):
    f.bronze(f.rect(-1,-1,33,65),patina=.3); u=(f.y+f.x*2)%16; g=abs(u-8)<.8; f.z-=1.2*g; f.dirt=np.maximum(f.dirt,.55*g)
    f.c*=(.84+.3*np.cos((f.x-10)/32*2*np.pi))[...,None]
# the middle of these is where their quarters meet, which is at a picture's top
FLIP={'pan_quarter','toll_quarter','weight_top','wheel'}
def make(a):
    name,out=a; f,w,h,across,mirrored,wrap,surface,light=ALL[name]; s=Face(w,h,sum(map(ord,name)),wrap); f(s); s.png(f"{out}/{name}.png",flip=name in FLIP,**light)
    json.dump({"across":across,"surface":surface,**({"mirrored":True} if mirrored else {})},open(f"{out}/{name}.json","w",newline="\n")); return name
if __name__=="__main__":
    out=sys.argv[1]; os.makedirs(out,exist_ok=True); names=sys.argv[2:] or list(ALL)
    with ProcessPoolExecutor(6) as p: print(len(list(p.map(make,[(n,out) for n in names]))),"pictures")
