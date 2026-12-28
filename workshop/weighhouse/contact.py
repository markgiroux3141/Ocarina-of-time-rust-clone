from PIL import Image,ImageDraw
import sys
d=sys.argv[1]; names=sys.argv[3:]; c=3; w,h=620,465
o=Image.new("RGB",(c*w,((len(names)+c-1)//c)*h))
for k,n in enumerate(names):
    try: i=Image.open(f"{d}/{n}.png").convert("RGB")
    except Exception as e: continue
    i=i.resize((w,h)); ImageDraw.Draw(i).text((6,h-16),n,fill=(255,255,0)); o.paste(i,(k%c*w,k//c*h))
o.save(sys.argv[2])
