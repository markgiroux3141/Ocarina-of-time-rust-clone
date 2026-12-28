# The Weighhouse for real, slice 1: rooms 0 to 4. x east, y north, z up as in the editor. python workshop/weighhouse/real.py WORLD
import json,math,os,re,shutil,sys
W=sys.argv[1]; L,M,H=-360,0,360
def out(p,d):
    os.makedirs(os.path.dirname(p),exist_ok=True); s=json.dumps(d,indent=1)
    s=re.sub(r"\[\s+((?:-?[\d.]+,\s+)*-?[\d.]+)\s+\]",lambda m:"["+re.sub(r"\s+"," ",m[1])+"]",s); open(p,"w",encoding="utf-8",newline="\n").write(s+"\n")
def rect(x0,y0,x1,y1): return [[x0,y0,1],[x1,y0,1],[x1,y1,1],[x0,y1,1]]
def reg(n,ns,z,**k): return {"name":n,"nodes":ns,"z":z,**k}
def R(k,name,ns,z,h,regs=(),props=(),**o): return {"room":k,"name":name,"outline":{"nodes":ns,"z":z,"ceiling":{"kind":"closed","height":h},**o},"regions":list(regs),"props":props if isinstance(props,list) else list(props)}
# ---- what it's made of
E=os.environ.get; WOOD=E("WOOD","lon_lon_buildings:boards"); STONE=E("STONE","lon_lon_buildings:wall"); PLASTER=E("PLASTER","own:plaster"); BRICK=E("BRICK","ganons_castle:small_blocks^kakariko"); DAMP="ganons_castle:wall"
MODELS={}
def model(name,about,parts,grounded=0): MODELS[name]={"about":about,"theme":"lon_lon_buildings",**({"grounded":grounded} if grounded else {}),"parts":parts}; return name
def pic(m,*fit): m,_,f=m.partition("*"); return {"material":m if ":" in m else "own:"+m,"fit":[float(q) if "." in q else int(q) for q in f.split(",")] if f else [1,1]}
# a picture is "name*across,up": how often it goes over the face, 0 as often as keeps its shape
def box(w,d,h,at=(0,0,0),m="timber*0,0",**k):
    f={n:pic(k.pop(n)) for n in ("front","back","left","right","top","bottom","sides","ends") if n in k}
    return {"box":[w,d,h],"at":list(at),**pic(m),**({"faces":f} if f else {}),**k}
def rnd(o,at=(0,0,0),m="band*4,1",sides=12,**k):
    f={n:pic(k.pop(n)) for n in ("top","bottom") if n in k}
    if "round_" in k: f["sides"]=pic(k.pop("round_"))
    return {"round":[list(q) for q in o],"sides":sides,"at":list(at),**pic(m),**({"faces":f} if f else {}),**k}
def cross(w,h,at,m="own:chain",**k): return {"cross":[w,h],"at":list(at),"material":m,"across":w,**k}
def lean(w,a,b,m="own:chain",**k):  # a chain from a up to b
    d=[b[i]-a[i] for i in range(3)]; f=math.hypot(d[0],d[1]); h=math.sqrt(f*f+d[2]*d[2])
    return cross(w,round(h,1),a,m,turn=[-round(math.degrees(math.atan2(f,d[2])),2),0,round(math.degrees(math.atan2(-d[0],d[1])),2)],**k)
def rod(t,a,b,**k):  # a rope from a to b
    d=[b[i]-a[i] for i in range(3)]; f=math.hypot(d[0],d[1]); h=math.sqrt(f*f+d[2]*d[2])
    return {"box":[t,t,round(h,1)],"at":list(a),"material":"own:rope","solid":False,"turn":[-round(math.degrees(math.atan2(f,d[2])),2),0,round(math.degrees(math.atan2(-d[0],d[1])),2)],**k}
NO=dict(solid=False); IRON="iron_bar*1,1"
def weight(r,at=(0,0,0),solid=True,handle=True,sides=16):
    x,y,z=at; k=r/60; s=lambda o:[(round(a*k,2),round(b*k,2)) for a,b in o]
    p=[rnd(s([(60,0),(64,8),(60,16),(54,74),(42,92)]),at,"weight_body*2,1",sides,solid=solid),rnd(s([(42,92),(20,100),(16,112),(0,112)]),at,"weight_top*2,2",sides,round_="band*2,1",solid=solid)]
    if handle:
        for w,h,q in ((8,34,(-22,0,104)),(8,34,(22,0,104)),(52,8,(0,0,134))): p.append(box(round(w*k,2),round(8*k,2),round(h*k,2),[round(x+q[0]*k,2),round(y+q[1]*k,2),round(z+q[2]*k,2)],IRON,**NO))
    return p
# the great scales
model("scale_column","The column the great scales stand on, with the dial in front.",[
  rnd([(74,0),(74,22)],m="drum_stone*2,1",sides=8),rnd([(74,22),(60,30),(60,44),(46,56),(36,70)],m="rough_stone*6,0",sides=8),rnd([(36,70),(36,610)],m="shaft_stone*2,4",sides=8),
  rnd([(36,610),(46,622),(58,650)],m="rough_stone*5,1",sides=8),rnd([(58,650),(58,668)],m="drum_stone*2,1",sides=8),rnd([(58,668),(30,680),(0,680)],m="rough_stone*3,3",sides=8),
  rnd([(38,300),(42,304),(42,326),(38,330)],m="band*8,1",sides=8,**NO),rnd([(38,540),(42,544),(42,566),(38,570)],m="band*8,1",sides=8,**NO),
  box(156,10,72,(0,-66,28),"board_edge*0,1",front="timber_long*2,1",back="timber_long*2,1"),box(142,4,58,(0,-73,35),"band*0,1",back="dial*2,1",**NO)],.3)
model("needle","The needle of the dial: it leans to the side that's heavier.",[box(5,3,40,(0,0,0),"needle",**NO),rnd([(0,0),(7,0),(7,4),(0,5)],(0,1,0),"band*2,1",8,top="weight_top*2,2",turn=[90,0,0],**NO)])
WHEEL=dict(m="band*8,1",top="wheel*2,2",bottom="wheel*2,2",turn=[90,0,0])
model("beam","The beam of the great scales, on its pivot.",[box(300,30,42,(s*170,0,-21),"timber_long*5,1",ends="timber*1,1",**NO) for s in (-1,1)]
  +[box(130,42,60,(0,0,-30),"sleeve*2,1",top="band*4,1",bottom="band*4,1",ends="iron_face",**NO)]+[box(14,36,48,(x,0,-24),IRON,**NO) for x in (-270,-170,170,270)]
  +[rnd([(0,-11),(32,-11),(28,-5),(28,5),(32,11),(0,11)],(x,0,0),sides=16,**WHEEL,**NO) for x in (-318,318)]
  +[rnd([(30,30),(34,42),(16,72),(22,86),(0,122)],(0,0,0),"band*4,3",8,**NO)])
def pan(extra):
    c=[(x,y) for x in (-134,134) for y in (-140,140)]
    p=[box(290,300,20,(0,0,-20),"band*9,1",top="pan_quarter*2,2",bottom="pan_quarter*2,2"),rnd([(0,-60),(60,-52),(120,-20)],m="bowl*3,1",sides=12,bottom="weight_top*2,2",**NO)]
    p+=[box(12,12,18,(x,y,0),"iron_face",**NO) for x,y in c]+[lean(20,(x,y,16),(x*.08,y*.08,300)) for x,y in c]
    return p+[rnd([(10,296),(24,296),(28,306),(24,316),(10,316)],m="band*4,1",**NO),cross(30,1500,(0,0,314))]+extra
model("pan","A pan of the great scales, and its chain up to the ceiling.",pan([]))
model("pan_laden","The west pan, with the weight that has always lain on it.",pan(weight(56,(62,72,0))))
model("great_weight","One of the great weights.",weight(56),.2)
model("ropes","The rope that holds the weight over the east pan: up, along the ceiling, down the west wall and out through it.",[rod(8,(0,0,-160),(0,0,0)),rod(8,(0,0,0),(-880,0,0)),rod(8,(-880,0,0),(-896,-450,-630))])
model("pulley","A pulley on a bracket, for a ceiling.",[box(12,30,30,(0,0,-30),"iron_face",**NO),rnd([(0,-5),(18,-5),(14,0),(18,5),(0,5)],(0,0,-32),"band*4,1",12,top="wheel*2,2",bottom="wheel*2,2",turn=[90,0,0],**NO)])
model("slot","The hole in the wall a rope runs through.",[box(64,8,64,(0,4,-32),IRON,front="slot",**NO)])
# the rope in the west shaft, from the slot (0,0,0) in its east wall
model("rope_above","The rope in the west shaft: from the hole in its wall over to the far side.",[rod(8,(0,0,0),(-160,0,34)),rod(8,(-160,0,34),(-426,-50,34))])
model("rope_down","The rope's end, made fast. Fire is all it fears.",[rod(8,(0,0,0),(0,0,230)),{"round":[[5,24],[12,26],[12,44],[5,46]],"sides":8,"material":"own:rope","solid":False}])
model("cleat","What the rope is made fast to.",[box(50,10,16,(0,5,20),"iron_face",**NO),box(10,22,10,(-14,14,22),IRON,**NO),box(10,22,10,(14,14,22),IRON,**NO)])
# the toll
model("toll_pan","The pan of the toll scale, for a block.",[box(76,76,12,(0,0,-12),"band*3,1",top="toll_quarter*2,2")]+[lean(8,(x,y,0),(0,0,130)) for x in (-34,34) for y in (-34,34)]+[cross(8,60,(0,0,130))])
model("toll_other","The other pan, with its weight.",[rnd([(0,-14),(18,-12),(30,-2),(32,4)],m="bowl*1,1",**NO),rnd([(32,4),(28,0),(0,-2)],m="weight_top*2,2",**NO)]+weight(18,solid=False,sides=12)+[lean(6,(x,y,2),(0,0,74)) for x,y in ((-26,0),(26,0),(0,-26),(0,26))])
model("toll_post","The toll scale's post.",[rnd([(26,0),(26,10)],m="band*4,1",sides=8),rnd([(26,10),(14,20),(9,30)],m="weight_top*2,2",sides=8),rnd([(9,30),(9,178)],m="bronze_shaft*1,2",sides=8),rnd([(9,88),(13,92),(13,100),(9,104)],m="band*3,1",sides=8,**NO),rnd([(9,176),(15,182),(0,190)],m="band*3,1",sides=8,**NO)],.25)
model("toll_beam","The toll scale's beam.",[box(150,9,12,(0,0,-6),"band*6,1",**NO),box(26,13,20,(0,0,-10),"sleeve*2,1",ends=IRON,top="band*1,1",bottom="band*1,1",**NO)]+[rnd([(0,-5),(8,-5),(8,5),(0,5)],(x,0,0),"band*2,1",8,top="weight_top*2,2",bottom="weight_top*2,2",turn=[90,0,0],**NO) for x in (-70,70)]+[rnd([(10,10),(12,14),(5,24),(0,30)],m="band*2,1",sides=8,**NO)])
# the house
def pil(h): return model(f"pilaster_{h}","A pilaster on a stone foot.",[box(54,26,70,(0,13,0),"rough_stone*0,0",front="foot_stone",**NO),box(40,18,h-120,(0,9,70),"timber*1,0",front="pilaster_shaft*1,0",**NO),box(46,22,14,(0,11,70),"band*0,1",**NO),box(50,26,50,(0,13,h-50),"rough_stone*0,0",front="cap_stone",**NO),box(46,22,14,(0,11,h-64),"band*0,1",**NO)],.25)
def panel(n): return model(f"panel_{n}","Panelling along the foot of a wall.",[box(n,8,82,(0,4,0),"timber*0,1",front="wainscot*0,1",top="board_edge*0,1",**NO)])
def belt(n): return model(f"belt_{n}","A ledge along a wall.",[box(n,16,28,(0,8,0),"timber_long*0,1",front="moulding*0,1",**NO)])
def rafter(n): return model(f"rafter_{n}","A beam under a ceiling.",[box(n,34,40,(0,0,-40),"timber_long*0,1",**NO)])
def kerb(n): return model(f"kerb_{n}","The bronze edge of a shaft.",[box(n,14,5,(0,0,0),"band*0,1",**NO)])
model("counter","A counter, with its scale and weights.",[box(150,44,8,(0,0,34),"board_edge*0,1",top="counter_top*2,1"),box(140,36,34,(0,0,0),"counter_front*2,1",ends="counter_end"),
  rnd([(9,0),(3,6),(3,34),(0,36)],(-34,0,42),"bronze_shaft*1,1",8,**NO),box(44,3,4,(-34,0,74),"band*4,1",**NO)]
  +[rnd([(0,0),(9,3),(10,5)],(x,0,z),"bowl*1,1",8,**NO) for x,z in ((-54,50),(-14,58))]+[rnd([(10,5),(0,4)],(x,0,z),"weight_top*2,2",8,**NO) for x,z in ((-54,50),(-14,58))]
  +[lean(3,(x+q,0,z+5),(x,0,75)) for x,z in ((-54,50),(-14,58)) for q in (-8,8)]+[q for k,x in enumerate((14,33,48,59)) for q in weight([9,7,5.5,4][k],(x,4,42),False,False,8)],.35)
model("table","A heavy table to sort things on.",[box(170,80,10,(0,0,36),"board_edge*0,1",top="table_top*2,1")]+[box(12,12,36,(x,y,0),"timber*1,1") for x in (-74,74) for y in (-30,30)]+[box(148,6,8,(0,y,10),"timber_long*0,1",**NO) for y in (-30,30)],.35)
LONG="timber_long*0,1"
model("shelves","Shelves of boxes, each with its label.",[box(140,36,8,(0,18,z),"board_edge*0,1",top=LONG,bottom=LONG) for z in (0,172)]+[box(124,4,164,(0,2,8),"shelf_back*3,4",**NO)]+[box(8,36,164,(x,18,8),"timber*1,2") for x in (-66,66)]
  +[box(124,32,5,(0,18,z),"board_edge*0,1",top=LONG,bottom=LONG,**NO) for z in (46,88,130)]
  +[box(w,24,h,(x,18,z),LONG,front=f"box_{c}",**NO) for x,z,w,h,c in ((-40,8,34,28,"label"),(2,8,38,32,"pull"),(42,8,28,24,"bound"),(-34,51,46,30,"bound"),(24,51,40,28,"label"),(-44,93,28,30,"pull"),(-8,93,34,26,"label"),(36,93,40,30,"bound"),(-24,135,48,28,"label"),(36,135,32,30,"pull"))],.3)
model("coffer","An empty coffer, its lid thrown back.",[box(70,44,30,(0,0,0),"coffer_front",ends="coffer_side",top="coffer_in"),box(70,5,42,(0,25,27),IRON,front="coffer_lid",back="coffer_lid",turn=[-18,0,0],**NO)],.35)
model("crate","A crate.",[box(60,60,54,(0,0,0),"crate_side")],.35)
model("sack","A sack of something that weighs less than it should.",[rnd([(20,0),(26,8),(27,20),(20,34),(8,42),(6,46),(11,54)],m="sack*2,1",sides=10),rnd([(11,54),(0,50)],m="sack*2,1",sides=10,**NO)],.35)
model("shut_door","A door boarded up.",[box(112,10,140,(0,5,0),"timber*0,0",front="door_dark*2,1"),box(16,16,150,(-60,8,0),"rough_stone*0,0",**NO),box(16,16,150,(60,8,0),"rough_stone*0,0",**NO),box(144,18,20,(0,9,140),"rough_stone*0,0",front="drum_stone*1,1",**NO)]
  +[box(130,5,20,(0,13.5,z),"board_edge*0,1",front="plank_nailed",turn=[0,-a,0],**NO) for a,z in ((12,28),(-9,64),(7,100))],.25)
# ---- the rooms
def P(piece,x,y,z=None,yaw=0): return {"piece":"own:"+piece,"at":[round(x,1),round(y,1)],**({"z":z} if z is not None else {}),"yaw":yaw}
SIDES={"s":(0,lambda b,t:(t,b[1])),"n":(180,lambda b,t:(t,b[3])),"w":(-90,lambda b,t:(b[0],t)),"e":(90,lambda b,t:(b[2],t))}
def on(piece,b,side,t,z): yaw,f=SIDES[side]; x,y=f(b,t); return P(piece,x,y,z,yaw)
def foot(b,side,gaps,z):  # boards along a wall, but for its openings
    a,e=(b[0],b[2]) if side in "sn" else (b[1],b[3]); r=[]; at=a
    for g0,g1 in sorted(gaps)+[(e,e)]:
        n=round(g0-at)
        if n>=20: r.append(on(panel(n),b,side,at+n/2,z))
        at=max(at,g1)
    return r
def round_(b,make,z,gaps={}): return [on(make(round(b[2]-b[0] if s in "sn" else b[3]-b[1])),b,s,(b[0]+b[2])/2 if s in "sn" else (b[1]+b[3])/2,z) for s in "snwe"]
hb=(-500,0,500,900); W0,W1,Y0,Y1=200,500,330,640
hall_props=[P("scale_column",0,490,40)]
hall_props+=[on(pil(900),hb,s,t,0) for s,ts in (("w",(26,225,690)),("e",(26,225,690)),("s",(-340,-170,170,340)),("n",(-340,-190,190,340))) for t in ts]
hall_props+=round_(hb,belt,322)+[on(rafter(1000),(0,y,0,y),"s",0,900) for y in (120,300,680,820)]
D=66
hall_props+=foot(hb,"s",[(-D,D)],0)+foot(hb,"n",[(-150,150)],0)+foot(hb,"w",[(110-D,110+D),(Y0,Y1)],0)+foot(hb,"e",[(110-D,110+D),(Y0,Y1)],0)
for s in (-1,1):
    x=s*(W0+W1)/2
    hall_props+=[P(kerb(300),x,Y0-7,0),P(kerb(300),x,Y1+7,0),P(kerb(324),s*(W0-7),(Y0+Y1)/2,0,90)]
hall_props+=[on("shut_door",hb,s,t,z) for s,t,z in (("w",590,0),("e",590,0),("w",440,H),("w",840,H),("e",485,H),("e",840,H),("e",110,0),("e",380,L),("n",0,40))]
hall_props+=[P("pulley",410,560,892),P("pulley",-480,560,892,90),on("slot",hb,"w",110,240)]
hall_props+=[P("counter",-330,70,0,0),P("counter",330,70,0,0),P("shelves",-420,880,0,180),P("shelves",420,880,0,180),P("sack",-250,800,0,20),P("sack",-285,830,0,80),P("coffer",300,815,0,160)]
hall_props+=[{"piece":"fot_ladder","at":[x,Y0],"z":L,"yaw":0,"scale":[1,1,(M-L)/137]} for x in (-222,222)]
hall=R(1,"the scale hall",rect(*hb),0,900,[
  reg("west shaft",rect(-W1,Y0,-W0,Y1),L-24,floor="ganons_castle:mosaic"),reg("east shaft",rect(W0,Y0,W1,Y1),L-24,floor="ganons_castle:mosaic"),
  reg("pedestal",rect(-90,400,90,580),40,floor="temple_of_time:grey_tiles",edge=STONE),reg("boss steps",rect(-150,760,150,900),40,floor="temple_of_time:carpet",edge=STONE),
  reg("way",rect(-60,0,60,400),0,floor="temple_of_time:carpet")],hall_props,floor="forest_temple:checkers",walls=PLASTER,ceiling_of=WOOD)
cb=(-1100,240,-540,900)
count=R(2,"the drowned counting-house",rect(*cb),L,280,[reg("pool",rect(-900,620,-540,900),L-160,kind="water",surface=L-14,edge=DAMP),reg("quay",rect(-1100,820,-900,900),L)],
  [on(pil(280),cb,s,t,L) for s,ts in (("w",(290,500,700)),("e",(470,600)),("s",(-1040,-860,-590)),("n",(-1070,-880))) for t in ts]
  +foot(cb,"w",[],L)+foot(cb,"s",[(-710-D,-710+D)],L)+foot(cb,"e",[(380-D,380+D),(620,900)],L)+foot(cb,"n",[(-980-D,-980+D),(-900,-540)],L)
  +[P(rafter(560),-820,y,L+280) for y in (360,520,700)]
  +[P("counter",-960,430,L,90),P("counter",-820,400,L,8),P("counter",-820,540,L,-4),P("shelves",-1098,600,L,-90),P("shelves",-1098,400,L,-90),P("coffer",-960,580,L,70),P("coffer",-640,560,L,200),P("coffer",-700,700,L-160,30),P("counter",-800,800,L-160,60),P("sack",-590,300,L,0),P("sack",-628,275,L,50)],
  floor="ganons_castle:mosaic",walls=DAMP,ceiling_of=WOOD)
sb=(-1200,940,-560,1540)
sort=R(3,"the sorting room",rect(*sb),L,270,[],
  [on(pil(270),sb,s,t,L) for s,ts in (("w",(1000,1150,1330,1480)),("e",(1000,1150,1330,1480)),("n",(-1140,-970,-790,-620)),("s",(-1140,-870,-740,-620))) for t in ts]
  +foot(sb,"w",[],L)+foot(sb,"e",[],L)+foot(sb,"n",[],L)+foot(sb,"s",[(-980-D,-980+D)],L)+[P(rafter(640),-880,y,L+270) for y in (1070,1240,1410)]
  +[P("table",-1080,1240,L,90),P("table",-680,1240,L,90),P("shelves",-1198,1075,L,-90),P("shelves",-1198,1405,L,-90),P("shelves",-562,1075,L,90),P("shelves",-562,1405,L,90),P("crate",-604,984,L,8),P("crate",-598,986,L+52,30),P("crate",-668,974,L,0),P("sack",-1155,1500,L,0),P("sack",-610,1500,L,40),P("coffer",-1090,1500,L,190)],
  floor=WOOD,walls=PLASTER,ceiling_of=WOOD)
wb=(-1000,-300,-540,200)
steps=[((-1000,40,-880,200),L+75),((-1000,-150,-880,40),L+150),((-1000,-300,-850,-150),L+225),((-850,-300,-700,-180),L+295),((-700,-300,-540,-135),0),((-650,-5,-540,200),0)]
shaft=R(4,"the west weight shaft",rect(*wb),L,640,[reg(f"ledge {k+1}",rect(*r),z,floor=WOOD,edge=E("LEDGE",WOOD)) for k,(r,z) in enumerate(steps)]+[reg("lamp post",rect(-822,38,-778,82),-34,edge=BRICK,floor="temple_of_time:grey_tiles")],
  [P("pulley",-700,110,L+640),P("pulley",-966,60,L+640,90),P("cleat",-998,60,30,-90),on("slot",wb,"e",110,240)]+[P(rafter(460),-770,y,L+640) for y in (-220,-60,110)]
  +[P(belt(500),-1000,-50,L+400,-90),P(belt(500),-540,-50,L+430,90)]+[P("crate",-590,-60,L,12),P("crate",-592,-120,L,0),P("crate",-588,-90,L+52,40),P("sack",-660,-120,L,30),P("great_weight",-600,-235,0,20) ],
  floor="ganons_castle:mosaic",walls=BRICK,ceiling_of=WOOD)
pb=(-200,-560,200,-40)
porch_props=[on(pil(260),pb,s,t,0) for s,ts in (("w",(-520,-320)),("e",(-520,-320,-90)),("n",(-90,90)),("s",(-90,90))) for t in ts]+foot(pb,"e",[],0)+foot(pb,"n",[(-200,D)],0)+foot(pb,"w",[(-150,-40)],0)+foot(pb,"s",[],0)
porch_props+=[P(rafter(400),0,y,260) for y in (-460,-300,-140)]+[P("toll_post",-92,-58,0),P("counter",166,-250,0,90),P("sack",170,-400,0,10),P("crate",-166,-510,0,4),P("crate",-160,-450,0,20)]
shape={"name":"weighhouse","outline":{"nodes":rect(*pb),"z":0,"ceiling":{"kind":"closed","height":260},"floor":"forest_temple:checkers","walls":PLASTER,"ceiling_of":WOOD},"room_name":"the toll porch",
 "regions":[reg("carpet",rect(-60,-560,60,-40),0,floor="temple_of_time:carpet"),reg("pan pit",rect(-200,-134,-122,-56),-34,edge=BRICK,floor="temple_of_time:grey_tiles")],"props":porch_props,"rooms":[hall,count,sort,shaft],
 "settings":{"theme":"lon_lon_buildings","edges":"hard","detail":"high","wall_texture":"tiled","grown":False}}
# ---- what's in them
T_=[]
def T(id,prefab,x,y,z=0,facing=0,rooms=None,when=None,**s):
    d={"id":id,"prefab":prefab,"at":[round(x,1),round(z,1),round(-y,1)]}
    if facing: d["facing"]=facing%360
    if when: d["when"]=when
    if rooms is not None: d["rooms"]=rooms if isinstance(rooms,list) else [rooms]
    if s: d["settings"]=s
    T_.append(d)
door=lambda id,a,b,x,y,z,f,**s:T(id,"sliding_doors/castle",x,y,z,f,[a,b],**s)
# (front is the side a door faces; what bars it seen from there is opens_when, seen from behind opens_behind_when)
door("d_porch",0,1,0,-20,0,0,opens_behind_when="toll.on")
door("d_low",1,2,-520,380,L,270,opens_behind_when="pan_w.count = -1"); door("d_sort",2,3,-980,920,L,0,opens_when="room_3.cleared")
door("d_shaft",2,4,-710,220,L,180,needs_key=True); door("d_back",1,4,-520,110,0,270,opens_when="rope.on",opens_behind_when="rope.on")
def ground(id,mod,x,y,z,room,script,**v): T(id,"scripted/ground",x,y,z,0,room,script=script,model="own/"+mod,shape="own/"+mod,scale=1,**({"values":v} if v else {}))
def figure(id,mod,x,y,z,room,script,facing=0,radius=0,height=60,**v): T(id,"scripted/figure",x,y,z,facing,room,script=script,**({"model":"own/"+mod} if mod else {}),scale=1,radius=radius,height=height,shadow=0,stands=False,**({"values":v} if v else {}))
ground("pan_w","pan_laden",-350,485,0,1,"pan",side=1); ground("pan_e","pan",350,485,0,1,"pan",side=-1)
figure("beam","beam",0,490,760,1,"beam",most=11); figure("needle","needle",0,412,86,1,"beam",most=48)
ground("weight_b","great_weight",410,560,580,1,"weight_b"); figure("ropes","ropes",410,560,860,1,"gone_with_rope")
figure("rope","rope_down",-980,60,40,4,"rope",radius=22,height=220); figure("rope_above","rope_above",-540,110,240,4,"gone_with_rope")
ground("toll","toll_pan",-161,-95,0,0,"toll"); figure("toll_beam","toll_beam",-92,-58,190,0,"toll_beam"); figure("toll_other","toll_other",-22,-58,100,0,"toll_other")
T("block","blocks/small",-161,-335,0,0,0)
T("sign","signs/square",96,-150,0,190,0,says="THE ROYAL WEIGHHOUSE\n\nNothing passes this door\nwithout its weight.")
for k,(x,y) in enumerate([(-150,240),(150,240),(-180,800),(180,800)]): T(f"lamp_{k}","torches/golden",x,y,0,0,1,lit=True)
for k,(x,y) in enumerate([(-100,-440),(100,-440)]): T(f"porch_lamp_{k}","torches/golden",x,y,0,0,0,lit=True)
for k,(x,y) in enumerate([(-1000,280),(-570,460)]): T(f"count_lamp_{k}","torches/golden",x,y,L,0,2,lit=True)
for k,(x,y) in enumerate([(-1155,985),(-605,1440)]): T(f"sort_lamp_{k}","torches/golden",x,y,L,0,3,lit=True)
T("shaft_lamp","torches/golden",-800,60,-34,0,4,lit=True); T("shaft_light","torches/golden",-960,-60,L+150,0,4,lit=True)
T("k3","chests/small",-600,850,L-160,180,2,holds="small_key"); T("k1","chests/small",-880,1450,L,180,3,holds="small_key",appears_when="room_3.cleared")
T("liz_a","enemies/lizalfos",-960,1240,L,180,3,takes_turns=True); T("liz_b","enemies/lizalfos",-800,1340,L,180,3,takes_turns=True)
T("octorok","enemies/octorok",-740,760,L-14,180,2)
T("bat_a","enemies/keese",-700,-100,L+300,0,4)
for id,x,y,z,room,h in (("pot_a",-440,60,0,1,"recovery_heart"),("pot_b",440,60,0,1,"arrow"),("pot_c",-460,150+0*1,0,1,None),("pot_d",-1060,300,L,2,"recovery_heart"),("pot_e",-1060,345,L,2,"blue_rupee"),("pot_f",-1100,980,L,3,"recovery_heart"),("pot_g",-650,1505,L,3,None),("pot_h",-565,-275,0,4,"arrow"),("pot_i",-570,180,0,4,"arrow"),("pot_j",-975,-275,L+225,4,"recovery_heart")):
    T(id,"pots/dungeon",x,y,z,0,room,**({"holds":h} if h else {}))
S=lambda x,y,z,f,room,**k:{"at":[x,z,-y],"facing":f%360,"room":room,**k}
sp={"start":S(0,-510,0,0,0),"hall":S(0,60,0,0,1),"west":S(-400,420,L+5,180,1),"counting":S(-640,380,L,270,2),"sorting":S(-980,970,L,0,3),"shaft":S(-710,170,L,180,4),"landing":S(-600,60,0,270,4),"back":S(-440,110,0,90,1)}
for d in ("places","models","textures"): shutil.rmtree(f"{W}/{d}",ignore_errors=True)
out(f"{W}/project.json",{"format":1,"name":"The Weighhouse","start":{"place":"weighhouse","link":"adult","time":"12:00","hearts":8,"has":["master_sword","hylian_shield","bow","hookshot","bomb_bag_20","ocarina_of_time"]}})
out(f"{W}/places/weighhouse/shape.json",shape); out(f"{W}/places/weighhouse/place.json",{"like":"forest_temple","music":"spirit_temple","spawns":sp,"things":T_})
for n,m in MODELS.items(): out(f"{W}/models/{n}.json",m)
def tex(n,/,wide,surface="stone",size=0,**d): out(f"{W}/textures/{n}.json",{"across":wide,"surface":surface,**({"size":size} if size else {}),"drawn":d})
tex("plaster",120,kind=E("PK","blocks"),across=1,up=int(E("PU","1")),joint=0,rough=float(E("PR","0.4")),uneven=0.15,dark=E("PD","#b08a50"),light=E("PL","#f4d898"),seed=9)
tex("iron",60,kind="blocks",across=1,up=1,joint=0,rough=0.5,uneven=0,dark="#18181c",light="#70707c",seed=5)
tex("chain",26,kind="chain",dark="#18130c",light="#c8a060")
tex("rope",12,kind="layers",across=1,up=4,joint=1.2,rough=0.3,uneven=0.2,dark="#5a4020",light="#d8b070",seed=2)
import subprocess; subprocess.run([sys.executable,os.path.join(os.path.dirname(os.path.abspath(__file__)),"paint.py"),f"{W}/textures"],check=True)
src=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","..","worlds","weighhouse","scripts")  # they are kept there, and only copied for a world made elsewhere
if not os.path.exists(f"{W}/scripts"): shutil.copytree(src,f"{W}/scripts")
print(len(MODELS),"models",len(T_),"things",sum(len(r["props"]) for r in shape["rooms"])+len(porch_props),"props")
