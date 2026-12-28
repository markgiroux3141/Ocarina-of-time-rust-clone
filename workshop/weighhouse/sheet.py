import sys,os,json
from PIL import Image,ImageDraw
d,o=sys.argv[1:3]; ns=sys.argv[3:] or sorted(f[:-4] for f in os.listdir(d) if f.endswith('.png')); C=7
W=Image.new("RGB",(C*266,((len(ns)+C-1)//C)*276),(60,60,80)); q=ImageDraw.Draw(W)
for i,n in enumerate(ns):
    im=Image.open(f"{d}/{n}.png").convert("RGBA"); m=json.load(open(f"{d}/{n}.json")).get("mirrored"); w,h=im.size
    if m:
        t=Image.new("RGBA",(w*2,h)); t.paste(im,(0,0)); t.paste(im.transpose(0),(w,0)); im=t
    k=min(256/im.width,256/im.height); b=im.resize((int(im.width*k),int(im.height*k)),0); x,y=i%C*266,i//C*276; W.paste(b,(x,y),b); q.text((x,y+260),f"{n} {w}x{h}{' m' if m else ''}",fill=(255,255,0))
W.save(o)
