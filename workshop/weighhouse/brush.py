# Paints an object's pictures as the original's artists did: one face at a time, with its light, its edges and its dirt
# in it, then brought down to the console's size. Everything is worked out large (K times) from a height map and a
# colour map: what's proud catches the light from the upper left, what's deep goes dark, what's worn goes pale.
import numpy as np
from scipy import ndimage as nd
from PIL import Image
K=8

def rgb(h): h=h.lstrip('#'); return np.array([int(h[i:i+2],16) for i in (0,2,4)],float)
def smooth(a,b,x): t=np.clip((x-a)/(b-a),0,1); return t*t*(3-2*t)

class Face:
    """w x h texels. wrap: which ways it repeats, 'x', 'y', 'xy' or ''."""
    def __init__(s,w,h,seed=0,wrap=''):
        s.w,s.h=w,h; s.W,s.H=w*K,h*K; s.r=np.random.default_rng(seed); s.wrap=wrap
        s.mode=['wrap' if 'y' in wrap else 'nearest','wrap' if 'x' in wrap else 'nearest']
        s.z=np.zeros((s.H,s.W)); s.c=np.zeros((s.H,s.W,3)); s.dirt=np.zeros((s.H,s.W)); s.gloss=np.zeros((s.H,s.W)); s.a=np.ones((s.H,s.W))
        s.y,s.x=np.mgrid[0:s.H,0:s.W]; s.x=(s.x+.5)/K; s.y=(s.y+.5)/K
    def blur(s,a,q): return nd.gaussian_filter(a,q*K if np.isscalar(q) else [v*K for v in q],mode=s.mode)
    def noise(s,qx,qy=None):
        "lumps so many texels across and up, about -1 to 1"
        n=s.blur(s.r.standard_normal((s.H,s.W)),(qx if qy is None else qy,qx)); return n/(n.std()+1e-9)/2
    def rect(s,x0,y0,x1,y1): return (s.x>=x0)&(s.x<x1)&(s.y>=y0)&(s.y<y1)
    def disc(s,x,y,r): return np.hypot(s.x-x,s.y-y)<r
    def ring(s,x,y,r,t): return abs(np.hypot(s.x-x,s.y-y)-r)<t/2
    def line(s,pts,t):
        m=np.zeros((s.H,s.W),bool)
        for (ax,ay),(bx,by) in zip(pts,pts[1:]):
            dx,dy=bx-ax,by-ay; l=dx*dx+dy*dy+1e-9; u=np.clip(((s.x-ax)*dx+(s.y-ay)*dy)/l,0,1); m|=np.hypot(s.x-ax-u*dx,s.y-ay-u*dy)<t/2
        return m
    # ---- materials: they fill a mask
    def wood(s,m,along='x',light='#b87c40',dark='#4a2810',tone=0,knots=1,fine=1.0,z=0):
        q=(9,.45) if along=='x' else (.45,9)
        g=s.noise(*q)*.55*fine+s.noise(q[0]*2.2,q[1]*2.2)*.7+s.noise(*(np.array(q)*.55))*.3*fine
        # figure: the rings a board is sawn through
        t=s.y if along=='x' else s.x; v=np.sin((t+s.noise(*(np.array(q)*3))*2.2)*1.35+s.r.uniform(0,9))
        g=g+v*.28
        for _ in range(s.r.poisson(knots)):
            ys,xs=np.nonzero(m)
            if not len(ys): break
            i=s.r.integers(len(ys)); cx,cy=(xs[i]+.5)/K,(ys[i]+.5)/K; e=2.0 if along=='x' else .55
            d=np.hypot((s.x-cx)/e,(s.y-cy)*(1 if along=='x' else 1/1.8)); g=g-1.6*np.exp(-(d/.9)**2)+.35*np.exp(-((d-1.7)/.5)**2)
        u=np.clip(.55+.24*g+tone,0,1)[...,None]; ld,ll=rgb(dark),rgb(light)
        mid=ld*.4+ll*.6; mid=mid*np.array([1.04,.98,.9])
        col=np.where(u<.5,ld+(mid-ld)*u*2,mid+(ll-mid)*(u*2-1)); s.c[m]=col[m]; s.z[m]=(z+g*.10)[m]; s.gloss[m]=.12
    def boards(s,x0,y0,x1,y1,n,along='x',gap=.55,z=0,uneven=.16,nails=(),**k):
        a,b=(y0,y1) if along=='x' else (x0,x1); e=np.linspace(a,b,n+1)
        if n>1: e[1:-1]+=s.r.uniform(-.12,.12,n-1)*(b-a)/n
        for i in range(n):
            m=s.rect(x0,e[i],x1,e[i+1]) if along=='x' else s.rect(e[i],y0,e[i+1],y1)
            s.wood(m,along,tone=k.pop('tone',0)*0+s.r.uniform(-uneven,uneven),z=z,**k)
            t=s.y if along=='x' else s.x; d=np.minimum(t-e[i],e[i+1]-t)
            s.z[m]+=(-1.5*(1-smooth(gap*.35,gap*1.5,d)))[m]; s.dirt[m]=np.maximum(s.dirt,1-smooth(gap*.3,gap*1.1,d))[m]
            for p in nails:
                q=(e[i]+e[i+1])/2; s.nail(*((p,q) if along=='x' else (q,p)))
    def metal(s,m,dark='#3a2410',light='#d8a048',tone=0,rough=.3,patina=0,z=0,gloss=.9):
        g=s.noise(3)*.5+s.noise(.9)*.35+s.noise(.4)*.25
        u=np.clip(.55+g*rough+tone,0,1)[...,None]; col=rgb(dark)+(rgb(light)-rgb(dark))*u
        if patina: p=np.clip(s.noise(4)*1.2+s.noise(1.2)*.6-.35,0,1)[...,None]*patina; col=col*(1-p)+rgb('#5a7860')*p
        s.c[m]=col[m]; s.z[m]=(z+g*.12*rough)[m]; s.gloss[m]=gloss
    def iron(s,m,z=0,tone=0): s.metal(m,'#14161a','#6c7480',tone,.35,0,z,.7); r=np.clip(s.noise(1.6)-.45,0,1)[...,None]*.7; s.c[m]=(s.c*(1-r)+rgb('#6a3c20')*r)[m]
    def bronze(s,m,z=0,tone=0,patina=.35): s.metal(m,'#4a2a0c','#e0aa50',tone,.35,patina,z,1.0)
    def stone(s,m,light='#d2c4a4',dark='#6a5c44',z=0,tone=0):
        g=s.noise(3)*.6+s.noise(1)*.5+s.noise(.4)*.45; u=np.clip(.6+g*.3+tone,0,1)[...,None]
        s.c[m]=(rgb(dark)+(rgb(light)-rgb(dark))*u)[m]; s.z[m]=(z+g*.35)[m]; s.gloss[m]=.05
        p=np.clip(s.noise(.7)-1.15,0,1)*2; s.z[m]-=p[m]
    def flat(s,m,c,z=0,rough=.08):
        s.c[m]=(rgb(c)*(1+rough*(s.noise(1.5)+s.noise(.5)))[...,None])[m]; s.z[m]=z; s.gloss[m]=0
    # ---- shape
    def bevel(s,m,t=1.2,h=1.0):
        "rounds the edges of what's in the mask"
        d=nd.distance_transform_edt(m)/K; s.z[m]+=(h*(smooth(0,t,d)-1))[m]
    def raise_(s,m,h,t=.8): d=nd.distance_transform_edt(m)/K; s.z+=h*smooth(0,t,d)*m
    def sink(s,m,h,t=.6): s.raise_(m,-h,t); s.dirt=np.maximum(s.dirt,.35*m)
    def nail(s,x,y,r=.75,c='#8a8a90'):
        d=np.hypot(s.x-x,s.y-y); m=d<r; s.c[m]=rgb(c)*.9; s.z[m]=s.z[m].mean()+1.6*np.sqrt(np.clip(1-(d/r)**2,0,1))[m]; s.gloss[m]=1; s.dirt=np.maximum(s.dirt,.7*(1-smooth(r*.9,r*1.9,d))*(d>=r))
    def shadow(s,m,k=.6,q=1.0,dx=.6,dy=1.0):
        "what stands proud throws one on what's under it"
        b=nd.shift(m.astype(float),(dy*K,dx*K),order=1,mode='nearest'); s.dirt=np.maximum(s.dirt,s.blur(b,q)*k*~m)
    # ---- the picture
    def light(s,relief=1.0,edge=1.0,cavity=1.0,foot=0,contrast=1.08,sat=1.12,sky=1.0):
        z=s.blur(s.z,.12); gy=nd.sobel(z,0,mode=s.mode[0])/8*K; gx=nd.sobel(z,1,mode=s.mode[1])/8*K
        n=np.stack([-gx*relief,-gy*relief,np.ones_like(z)],-1); n/=np.linalg.norm(n,axis=-1,keepdims=True)
        l=np.array([-.42,-.62,.66]); l/=np.linalg.norm(l); d=np.clip(n@l,0,1)
        h=np.array([-.3,-.5,1.3]); h/=np.linalg.norm(h); spec=np.clip(n@h,0,1)**14
        big=s.blur(z,1.6); cav=np.clip((big-z)*.55,0,1); out=np.clip((s.blur(z,.55)*0+z-s.blur(z,.8))*1.1,0,1)
        lum=.42+.78*d*sky; lum=lum*(1-.62*cavity*cav)*(1-.72*np.clip(s.dirt,0,1))
        c=s.c*lum[...,None]; c=c+(np.array([255,244,214])-c)*(np.clip(out*.34*edge,0,.6)*(.35+.65*np.clip(s.gloss*1.3,0,1)))[...,None]
        c=c+(s.gloss*spec*70)[...,None]*np.array([1,.93,.75])
        if foot: c=c*(1-foot*smooth(.45,1,s.y/s.h)*.8)[...,None]
        c=c*(1+.05*s.noise(9))[...,None]
        g=c.mean(-1,keepdims=True); c=g+(c-g)*sat; c=(c-96)*contrast+96
        return np.clip(c,0,255)
    def png(s,path,flip=False,**k):
        c=s.light(**k); f=lambda a:a.reshape(s.h,K,s.w,K,-1).mean((1,3))
        a=f(s.a[...,None])[...,0]; c=f(c*s.a[...,None])/np.maximum(a,1e-6)[...,None]
        # a last touch, as they sharpened theirs
        b=nd.gaussian_filter(c,(0.8,0.8,0),mode=(s.mode[0],s.mode[1],'nearest')); c=c+(c-b)*.55
        # five bits a colour, with a little grain between two steps
        d=(np.random.default_rng(1).random((s.h,s.w,1))-.5)*.7; v=np.clip(np.round(np.clip(c,0,255)/255*31+d),0,31).astype(int); v=(v<<3)|(v>>2)
        o=np.dstack([v,np.where(a>=.5,255,0)]).astype('uint8'); Image.fromarray(o[::-1].copy() if flip else o,'RGBA').save(path)
