# The Weighhouse, blocked out: x east, y north, z up as in the editor.
import json,math,os,re,shutil,sys
W=sys.argv[1]; L,M,H=-360,0,360
def rect(x0,y0,x1,y1): return [[x0,y0,1],[x1,y0,1],[x1,y1,1],[x0,y1,1]]
def closed(h,**k): return {"kind":"closed","height":h,**k}
def reg(n,ns,z,**k): return {"name":n,"nodes":ns,"z":z,**k}
def out(p,d):
    os.makedirs(os.path.dirname(p),exist_ok=True); s=json.dumps(d,indent=1)
    s=re.sub(r"\[\s+((?:-?[\d.]+,\s+)*-?[\d.]+)\s+\]",lambda m:"["+re.sub(r"\s+"," ",m[1])+"]",s); open(p,"w",encoding="utf-8",newline="\n").write(s+"\n")
T_=[]
def T(id,prefab,x,y,z=0,facing=0,rooms=None,when=None,**s):
    d={"id":id,"prefab":prefab,"at":[round(x),round(z),round(-y)]}
    if facing: d["facing"]=facing%360
    if when: d["when"]=when
    if rooms is not None: d["rooms"]=rooms if isinstance(rooms,list) else [rooms]
    if s: d["settings"]=s
    T_.append(d)
def spawn(x,y,z,f,room): return {"at":[x,z,-y],"facing":f%360,"room":room}
def R(k,name,ns,z,h,regs=(),**o):
    d={"outline":{"nodes":ns,"z":z,"ceiling":closed(h),**o}}
    if regs: d["regions"]=list(regs)
    return {"room":k,"name":name,**d}
C=lambda cx,cy,r,n=12:[[round(cx+r*math.cos(2*math.pi*k/n+math.pi/n),1),round(cy+r*math.sin(2*math.pi*k/n+math.pi/n),1),1] for k in range(n)]
hall=R(1,"the scale hall",rect(-500,0,500,900),0,900,[
  reg("west shaft",rect(-500,330,-200,640),L,floor="own:bronze"),reg("east shaft",rect(200,330,500,640),L,floor="own:bronze"),
  reg("beam foot",rect(-70,420,70,560),40,floor="own:bronze"),reg("boss steps",rect(-150,760,150,900),40,floor="carpet"),
  reg("way",rect(-60,0,60,420),0,floor="carpet")],floor="tiles")
way=lambda x0,x1:[reg(f"step {k}",rect(*r),z) for k,(r,z) in enumerate([((x0,-300,x0+120,-140),L+90),((x0,-140,x0+120,60),L+180),((x0,60,x0+140,200),L+270)])]
rooms=[hall,
 R(2,"the drowned counting-house",rect(-1100,240,-540,900),L,300,[reg("pool",rect(-860,640,-540,900),L-160,kind="water",surface=L-20)]),
 R(3,"the sorting room",rect(-1100,940,-640,1360),L,260,[reg("table",rect(-960,1120,-780,1200),L+30,floor="own:bronze")]),
 R(4,"the west weight shaft",rect(-900,-300,-540,200),L,660,way(-900,-540)+[reg("landing",rect(-660,20,-540,200),0)]),
 R(5,"the hall of false weights",rect(-1060,260,-540,740),M,300,[reg("dais",C(-800,500,120),20,floor="own:bronze")]),
 R(6,"the bellows gallery",rect(540,340,1200,660),M,300,[reg("drop",rect(660,340,1120,470),-60),reg("drop 2",rect(660,540,960,660),-60)]),
 R(7,"the strongroom",rect(780,700,1300,1220),M,300,[reg("floor plate",C(1040,960,170),0,floor="own:bronze")]),
 R(8,"the drain",rect(-500,700,1000,860),L-160,260,floor="grey_tiles"),
 R(9,"the under-vault",rect(540,260,1000,640),L,300,[reg("plate",rect(820,300,940,420),L+10,floor="own:bronze")]),
 R(10,"the press",rect(1040,-300,1260,640),L,300,[reg(f"anvil {k}",rect(1040,y,1260,y+110),L+12,floor="own:bronze") for k,y in enumerate([330,120,-90])]),
 R(11,"the east weight shaft",rect(540,-300,1000,220),L,660,[reg("step a",rect(880,-60,1000,100),L+90),reg("step b",rect(880,100,1000,220),L+180),reg("step c",rect(740,100,880,220),L+270),reg("landing",rect(540,20,740,220),0)]),
 R(12,"the rafters",rect(-1060,260,-540,740),H,280),
 R(13,"the beam walk",rect(-1060,780,-540,1340),H,300,[reg("gulf",rect(-1000,920,-600,1200),H-20)]),
 R(14,"the goldsmith's stair",rect(540,260,1060,640),H,280,[reg("furnace",rect(820,300,1000,420),H+50,floor="own:bronze")]),
 R(15,"the assayer's loft",rect(540,680,1160,1240),H,420,[reg("shelf",rect(980,1060,1160,1240),H+200),reg("bench",rect(540,1100,760,1240),H+30)]),
 R(16,"the antechamber",rect(-140,940,140,1240),40,260,floor="carpet"),
 R(17,"the great balance",C(0,1782,541,8),40,700,[reg("pit",C(0,1782,440,8),-160)],floor="tiles")]
shape={"name":"weighhouse","outline":{"nodes":rect(-200,-560,200,-40),"z":0,"ceiling":closed(260),"floor":"tiles"},"room_name":"the toll porch",
 "regions":[reg("carpet",rect(-60,-560,60,-40),0,floor="carpet")],"rooms":rooms,"settings":{"theme":"temple_of_time","edges":"hard","detail":"medium","wall_texture":"parts","grown":True}}
LAD=[{"piece":"fot_ladder","at":[x,330],"z":L,"yaw":0,"scale":[1,1,(M-L)/LH]} for x in (-222,222)] if (LH:=float(os.environ.get("LH","137"))) else []
if LAD: rooms[0]["props"]=LAD
D=lambda id,a,b,x,y,z,f,**s:T(id,"sliding_doors/castle",x,y,z,f,[a,b],**s)
low_w="pan_w.count = -1"; low_e="pan_e.count = -1"
D("d_porch",0,1,0,-20,0,0)
D("d_w_low",1,2,-520,380,L,270,opens_when=low_w); D("d_e_low",1,9,520,380,L,90,opens_when=low_e)
D("d_w_mid",1,5,-520,590,0,270,opens_when="pan_w.count = 0"); D("d_e_mid",1,6,520,590,0,90,opens_when="pan_e.count = 0")
D("d_w_high",1,12,-520,440,H,270,opens_when="pan_w.count = 1"); D("d_e_high",1,14,520,485,H,90,opens_when="pan_e.count = 1")
D("d_sort",2,3,-980,920,L,0); D("d_shaft_w",2,4,-710,220,L,180,needs_key=True)
D("d_back_w",1,4,-520,110,0,270,opens_when="weight_b.on"); D("d_back_e",1,11,520,110,0,90,opens_when="weight_c.on")
D("d_strong",6,7,1040,680,0,0,needs_key=True); D("d_press",9,10,1020,520,L,90,needs_key=True); D("d_press_out",10,11,1020,-200,L,270)
T("drain","passages/open",-520,780,L-160,90,[2,8],width=120)
D("d_beam",12,13,-900,760,H,0); D("d_loft",14,15,700,660,H,0,needs_key=True)
D("d_beam_out",1,13,-520,840,H,270); D("d_loft_out",1,15,520,840,H,90)
D("d_ante",1,16,0,920,40,0); T("d_boss","sliding_doors/boss",0,1260,40,0,[16,17],sign="spirit")
lift=dict(model=sys.argv[2],shape=sys.argv[3])
for s,x in (("w",-350),("e",350)):
    T(f"pan_{s}","scripted/ground",x,485,0,0,1,script="pan",values={"side":1 if s=="w" else -1,"step":360,"speed":110},scale=float(sys.argv[4]),remembered=False,**lift)
for s_,x in (("w",-480),("e",480)): T(f"crystal_{s_}","switches/crystal",x,350,60,0,1,when="weight_c.on",works="toggle")
T("weight_b","switches/crystal",-600,150,0,0,4); T("weight_c","switches/floor",600,150,0,0,11)
for k,(x,y) in enumerate([(-420,60),(420,60),(-420,840),(420,840)]): T(f"lamp_{k}","torches/golden",x,y,0,0,1,lit=True)
for k,(x,y) in enumerate([(-150,-120),(150,-120),(-150,-480),(150,-480)]): T(f"porch_lamp_{k}","torches/golden",x,y,0,0,0,lit=True)
T("k1","chests/small",-870,1300,L,180,3,holds="small_key"); T("k2","chests/small",-1000,500,0,90,5,holds="small_key")
T("k3","chests/small",-700,770,L-160,0,2,holds="small_key"); T("k4","chests/small",-800,1290,H,180,13,holds="small_key")
T("boots","chests/big",1040,1150,0,180,7,holds="iron_boots"); T("bk","chests/boss_key" if len(sys.argv)>5 else "chests/big",1070,1150,H+200,180,15,holds="boss_key")
T("map","chests/big",-600,300,0,0,5,holds="dungeon_map"); T("compass","chests/big",880,360,L+10,270,9,holds="compass")
T("b1","blocks/medium",-900,400,0,0,5); T("b2","blocks/medium",-800,360,0,0,5); T("b3","blocks/medium",-700,400,0,0,5)
T("sign","signs/square",130,-250,0,200,0,says="THE ROYAL WEIGHHOUSE\n\nNothing passes this door\nwithout its weight.")
sp={"start":spawn(0,-500,0,0,0),"hall":spawn(0,60,0,0,1),"west":spawn(-350,485,-355,180,1),"loft":spawn(620,740,H,0,15),"counting":spawn(-1000,320,L,20,2),"weights":spawn(-620,560,0,250,5),
 "strong":spawn(1040,760,0,0,7),"shaft":spawn(-600,-240,L,330,4),"press":spawn(1150,600,L,180,10),"boss":spawn(0,1330,40,0,17),"beam":spawn(-800,830,H,0,13),"drain":spawn(900,780,L-160,270,8),"high":spawn(-440,870,0,140,1)}
shutil.rmtree(W+"/places",ignore_errors=True)
out(f"{W}/project.json",{"format":1,"name":"The Weighhouse","start":{"place":"weighhouse","link":"adult"}})
out(f"{W}/places/weighhouse/shape.json",shape); out(f"{W}/places/weighhouse/place.json",{"like":"temple_of_time","spawns":sp,"things":T_})
out(f"{W}/textures/bronze.json",{"across":140,"surface":"stone","drawn":{"kind":"blocks","across":2,"up":2,"joint":1.5,"rough":0.35,"uneven":0.35,"dark":"#1c3a34","light":"#c89a48","seed":3}})
os.makedirs(W+"/scripts",exist_ok=True); open(W+"/scripts/pan.luau","w",newline="\n").write('''-- One pan of the great scales. What lies on the two sides decides where it hangs:
-- the old weight (2) is always in the west, weight_b (2) falls in the east, weight_c (1) swings from side to side when
-- either crystal is struck, and
-- Link weighs 1 while he wears the Iron Boots. `count` is -1 at the bottom, 0 level, 1 at the top.
-- values: side (1 west, -1 east), step (how far a pan goes), speed

local function weight(fact) return world.is(fact) end

-- which pan Link stands on: 1 west, -1 east, 0 neither
local function stands()
	local p = link:pos()
	if p.z > -630 and p.z < -340 then
		local side = if p.x < -210 then 1 elseif p.x > 210 then -1 else 0
		-- under a raised pan he weighs nothing on it
		local pan = if side == 1 then world.get("pan_w.count") else world.get("pan_e.count")
		if p.y < -300 and (pan == 0 or pan == 1) then return 0 end
		return side
	end
	return 0
end

function on_start(me)
	local home = me:home()
	while true do
		local west = 2
		if weight("weight_b.on") then west -= 2 end
		if weight("weight_c.on") then west += if weight("crystal_w.on") ~= weight("crystal_e.on") then -1 else 1 end
		if weight("wears iron_boots") then west += stands() end
		local mine = -math.sign(west) * me.values.side
		if mine ~= me:get("count") or vector.magnitude(me:pos() - (home + vector.create(0, mine * me.values.step, 0))) > 1 then
			me:set("count", 5)
			local there = home + vector.create(0, mine * me.values.step, 0)
			me:go_to(there, me.values.speed)
			me:set("count", mine)
		end
		wait()
	end
end
''')
