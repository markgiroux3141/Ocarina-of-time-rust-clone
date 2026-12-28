# ------------------------------------------------ 1. the landing: a door that was boarded up from this side
room('land', gain=1.35, amb=(.080, .088, .110), damp=.45, grime=.7, mold=.35, crack=1.1, walk=[(0, 20), (0, 190)], seed=1)
hall('land', -110, 110, 0, 150, 0, 190, 'stone', 'flags', 'boards', holes=[('z', -55, 55, 0, 122)])
box('land', 'jambl', 'stonebig', -62, 0, 0, -44, 122, 9); box('land', 'jambr', 'stonebig', 44, 0, 0, 62, 122, 9); box('land', 'lintel', 'stonebig', -66, 122, 0, 66, 140, 11); box('land', 'door', 'boards', -44, 0, 0, 44, 122, 3)
PLANKS = [(-56 + 5 * (i % 2), 58 - 4 * (i % 3), y) for i, y in enumerate((22, 52, 80, 104))]
for i, x in enumerate((-82, 0, 82)): box('land', f'joist{i}', 'boards', x - 8, 134, 0, x + 8, 150, 190)
candle(-92, 0, 26, 1.1); candle(-80, 0, 16, .8); candle(-98, 0, 44, .7, False); candle(94, 0, 170, .9, power=.45); candle(78, 0, 22, .8, True, .5)
MARK[('land', 2, 1, 3)] = [('claw', R.uniform(-32, 32), R.uniform(16, 78), R.uniform(16, 34), -1.57 + R.normal(0, .25), int(R.integers(3, 5))) for _ in range(20)]
wmark('land', '-x', -110, ('text', 128, 82, "IT WAS NOT", 13.), ('text', 128, 58, "A DOOR", 13.)); wmark('land', 'x', 110, ('hand', 150, 62, 1., .1, 'blood', 26), ('hand', 166, 56, 1., -.2, 'blood', 34))
fmark('land', 0, ('drag', 0, 0, [(0, 14), (6, 70), (-4, 130), (0, 216)], 20), ('pool', -4, 22, 15, .5))
# ------------------------------------------------ 2. the way down
room('stair', gain=1.45, amb=(.060, .068, .088), damp=.6, grime=.75, mold=.5, crack=1., walk=[(0, 230), (0, 660)], seed=2)
hall('stair', -65, 65, -168, 122, 238, 658, 'stone', 'flags', 'stone', holes=[('-z', -55, 55, 0, 122), ('z', -50, 50, -168, -50)])
for i in range(14): box('stair', f'step{i}', 'stonebig', -65, -168, 238 + 30 * i, 65, -12 * (i + 1) + (12 if i == 0 else 0), 268 + 30 * i)
for i in range(1, 7): box('stair', f'drop{i}', 'stone', -65, 122 - 27 * i, 238 + 60 * i, 65, 122, 298 + 60 * i)
for s, z, i in ((-1, 300, 2), (1, 420, 6), (-1, 560, 10)): box('stair', f'niche{i}', 'stonebig', s * 65, -12 * i - 2 + 28, z - 11, s * 53, -12 * i + 33, z + 11); candle(s * 58, -12 * i + 33, z, .8, i != 6, .6)
for side, at in (('-x', -65), ('x', 65)):       # hands, going down, then going up
    for j in range(16): z = 262 + 24 * j + R.normal(0, 6); y = -12 * (z - 238) / 30 + R.uniform(38, 66); wmark('stair', side, at, ('hand', z, y, R.uniform(.85, 1.05), R.normal(0, .5), 'blood', R.choice([0, 0, 14, 30, 48])))
wmark('stair', '-x', -65, ('claw', 470, -28, 130, -.38, 4), ('claw', 330, 30, 80, -.38, 4)); wmark('stair', 'x', 65, ('text', 640, -108, "SING AND IT SLEEPS", 9.))
for i in range(14): MARK[('stair', 1, 1, -12 * (i + 1) + (12 if i == 0 else 0))] = [('drag', 0, 0, [(-4 + 3 * np.sin(i), 236 + 30 * i), (-4 + 3 * np.sin(i + 1), 270 + 30 * i)], 22)] + ([('pool', R.uniform(-30, 30), 252 + 30 * i, 9, .7)] if i % 4 == 1 else [])
# ------------------------------------------------ 3. the cells
Y = -168
room('cells', gain=1.35, amb=(.062, .070, .086), damp=.7, grime=.8, mold=.6, crack=1., walk=[(0, 700), (0, 1410)], seed=3)
CELL = [(1, 760, 870), (-1, 760, 870), (1, 950, 1060), (-1, 950, 1060), (1, 1140, 1250), (-1, 1140, 1250)]
hall('cells', -78, 78, Y, Y + 132, 706, 1406, 'stone', 'flags', 'stone', holes=[('-z', -50, 50, Y, Y + 118), ('z', -44, 44, Y, Y + 112)] + [('x' if s > 0 else '-x', a, b, Y, Y + 104) for s, a, b in CELL])
for i, (s, a, b) in enumerate(CELL):
    n = f'cell{i}'; room(n, amb=[(.050, .058, .072), (.050, .058, .072), (.050, .058, .070), (.045, .050, .060), (.050, .058, .070), (.055, .040, .042)][i], damp=.45, grime=.8, mold=[.4, .3, .2, .5, .3, .3][i], crack=1., gone=1.2, blood=[0, 0, 0, 0, .3, 1.][i], seed=30 + i, gain=2.0)
    x0, x1 = (126, 250) if s > 0 else (-250, -126); hall(n, x0, x1, Y, Y + 112, a - 12, b + 12, 'stone', 'earth' if i % 2 else 'flags', 'stone', holes=[('-x' if s > 0 else 'x', a, b, Y, Y + 104)])
    if i in (0, 1, 3, 4): xb = 118 * s; box(n, 'pallet', 'boards', *((x1 - 46, Y, a - 6, x1 - 4, Y + 12, b - 20) if s > 0 else (x0 + 4, Y, a - 6, x0 + 46, Y + 12, b - 20)))
for z in (906, 1098, 1290): box('cells', f'rib{z}l', 'stonebig', -78, Y, z - 13, -64, Y + 132, z + 13); box('cells', f'rib{z}r', 'stonebig', 64, Y, z - 13, 78, Y + 132, z + 13); box('cells', f'rib{z}t', 'stonebig', -78, Y + 118, z - 13, 78, Y + 132, z + 13)
candle(-56, Y, 730, 1.); candle(-68, Y, 742, .7); candle(66, Y, 1000, 1., True, .5); candle(58, Y, 1112, .7, False); candle(-60, Y, 1318, 1.1, True, .55); candle(62, Y, 850, .9, False); candle(-54, Y, 1116, 1., True, .5); candle(-68, Y, 1330, .8)
candle(200, Y, 868, .9, True, .8, 74); lamp(-190, Y + 104, 815, COLD, 60, .75, 6); candle(150, Y, 1050, .8, True, .7, 70); lamp(-215, Y + 100, 990, COLD, 50, .6, 6); candle(232, Y, 1236, .8, True, .75, 74); lamp(-190, Y + 100, 1195, RED, 60, .55, 6)
wmark('cell0', 'x', 250, ('tally', 758, Y + 100, 7, 5, 11.)); wmark('cell0', '-z', 748, ('tally', 134, Y + 100, 7, 6, 11.)); wmark('cell0', 'z', 882, ('tally', 134, Y + 96, 7, 6, 11.))
wmark('cell1', '-x', -250, *[('eye', R.uniform(764, 868), R.uniform(Y + 24, Y + 102), R.uniform(5, 17)) for _ in range(26)]); wmark('cell1', '-z', 748, *[('eye', R.uniform(-244, -140), R.uniform(Y + 24, Y + 102), R.uniform(5, 15)) for _ in range(22)]); wmark('cell1', 'z', 882, *[('eye', R.uniform(-244, -140), R.uniform(Y + 24, Y + 102), R.uniform(5, 15)) for _ in range(22)])
wmark('cell2', 'x', 250, ('text', 1064, Y + 84, "DONT TURN", 11.), ('text', 1064, Y + 60, "AROUND", 11.)); wmark('cell2', '-z', 938, *[('claw', R.uniform(140, 230), R.uniform(Y + 40, Y + 90), 26, -1.5 + R.normal(0, .3), 4) for _ in range(9)])
wmark('cell3', '-x', -250, *[('hand', R.uniform(950, 1060), R.uniform(Y + 20, Y + 95), R.uniform(.5, 1.05), R.normal(0, .6), 'blood', R.choice([0, 10, 22])) for _ in range(26)])
wmark('cell4', 'x', 250, ('text', 1256, Y + 88, "IT HAS HER", 10.5), ('text', 1256, Y + 64, "VOICE NOW", 10.5)); wmark('cell5', '-x', -250, ('splat', 1190, Y + 48, 46, 70), ('hand', 1160, Y + 60, 1., .3, 'blood', 40), ('hand', 1222, Y + 52, 1., -.4, 'blood', 36))
fmark('cell5', Y, ('pool', -200, 1195, 30, .8), ('drag', 0, 0, [(-200, 1195), (-140, 1195), (-90, 1200)], 22)); fmark('cells', Y, ('drag', 0, 0, [(-90, 1200), (-30, 1230), (-4, 1300), (0, 1420)], 22), ('pool', 20, 960, 11), ('feet', 0, 0, [(-30, 1300), (-12, 1200), (14, 1100), (10, 960), (-6, 820), (0, 700)]))
wmark('cells', '-x', -78, ('claw', 905, Y + 60, 90, .05, 4)); wmark('cells', 'x', 78, ('hand', 900, Y + 58, 1., 0, 'blood', 20), ('hand', 1100, Y + 62, 1., .3, 'blood', 30), ('eye', 1330, Y + 74, 20))
# ------------------------------------------------ 4. the washroom
room('wash', amb=(.085, .108, .096), damp=1., grime=1., mold=.85, blood=.35, crack=.9, water=Y - 9, pool=(-90, 90, 1564, 1764), walk=[(0, 1440), (-10, 1520), (120, 1560), (160, 1880)], flesh=.1, flesh_=(-.2, .16), span=(1454, 1874), seed=4)
hall('wash', -230, 230, Y, Y + 196, 1454, 1874, 'tile', 'tilefloor', 'stone', holes=[('-z', -44, 44, Y, Y + 112), ('z', 118, 202, Y, Y + 112)], hole_floor=(-90, 90, 1564, 1764))
box('wash', 'basin', 'tilefloor', -114, Y - 90, 1540, 114, Y - 30, 1788)
for i, (a, b, c, d) in enumerate(((-100, 1554, 100, 1564), (-100, 1764, 100, 1774), (-100, 1564, -90, 1764), (90, 1564, 100, 1764))): box('wash', f'kerb{i}', 'stonebig', a, Y, b, c, Y + 5, d)
for i, (x, z) in enumerate(((-178, 1560), (-178, 1690), (178, 1690))): box('wash', f'slabfoot{i}', 'tile', x - 16, Y, z - 34, x + 16, Y + 28, z + 34); box('wash', f'slab{i}', 'slab', x - 27, Y + 28, z - 48, x + 27, Y + 35, z + 48); MARK[('wash', 1, 1, Y + 35)] = MARK.get(('wash', 1, 1, Y + 35), []) + [('pool', x, z, 17, 1.4), ('drag', 0, 0, [(x, z - 40), (x, z + 48)], 13)]
for i, x in enumerate((-130, 0, 130)): box('wash', f'beam{i}', 'iron', x - 6, Y + 172, 1454, x + 6, Y + 184, 1874)
lamp(0, Y + 178, 1664, COLD, 150, .95, 14); lamp(-178, Y + 150, 1625, SICK, 80, .5, 8); lamp(160, Y + 150, 1800, SICK, 70, .5, 8); candle(212, Y, 1470, 1.); candle(196, Y, 1462, .7)
fmark('wash', Y, ('drag', 0, 0, [(0, 1440), (-6, 1500), (4, 1560)], 26), ('drag', 0, 0, [(60, 1774), (110, 1810), (156, 1860), (160, 1900)], 26), ('pool', -150, 1625, 22, 1.2), ('splat', -150, 1625, 60, 50), ('feet', 0, 0, [(-110, 1790), (-20, 1830), (90, 1838), (150, 1880)]))
wmark('wash', '-x', -230, ('hand', 1580, Y + 60, 1., .2, 'blood', 46), ('hand', 1604, Y + 66, 1., -.1, 'blood', 58), ('splat', 1690, Y + 62, 50, 60)); wmark('wash', 'x', 230, ('text', 1640, Y + 104, "SHE IS CLEAN NOW", 13., 'blood'), ('hand', 1720, Y + 58, 1., .4, 'blood', 30)); wmark('wash', 'z', 1874, ('text', -52, Y + 84, "KEEP LOOKING", 11., 'blood'), ('text', -52, Y + 58, "AT THEM", 11., 'blood'), *[('hand', R.uniform(-205, -75), R.uniform(Y + 30, Y + 90), R.uniform(.8, 1.05), R.normal(0, .7), 'blood', R.choice([0, 20, 44])) for _ in range(8)])
# ------------------------------------------------ 5. the ossuary: they only move when you can't see them
room('oss', amb=(.070, .062, .060), damp=.5, grime=.8, mold=.35, crack=0, worn=0, flesh=.35, flesh_=(.02, .42), span=(1922, 2542), walk=[(160, 1900), (90, 2010), (90, 2540)], seed=5)
hall('oss', 40, 340, Y, Y + 142, 1922, 2542, 'bone', 'bonefloor', 'skulls', holes=[('-z', 118, 202, Y, Y + 112), ('z', 72, 152, Y, Y + 112)])
for i, z in enumerate((2030, 2170, 2310, 2450)): box('oss', f'pillar{i}', 'bone', 172, Y, z - 24, 220, Y + 142, z + 24); box('oss', f'cap{i}', 'stonebig', 166, Y + 128, z - 30, 226, Y + 142, z + 30)
for i, (z0, z1) in enumerate(((2090, 2140), (2230, 2280), (2370, 2420))): box('oss', f'heap{i}', 'bone', 300, Y, z0, 340, Y + 44, z1)
box('oss', 'altar', 'stonebig', 240, Y, 2490, 330, Y + 38, 2534); [candle(x, Y + 38, z, s) for x, z, s in ((250, 2524, 1.1), (262, 2512, .8), (318, 2522, 1.2), (306, 2510, .7))]
for i, z in enumerate((2030, 2310)): candle(180, Y, z - 34, .9, True, .45); candle(60, Y, z + 70, 1., i == 0, .5)
candle(318, Y + 44, 2115, .9, True, .45)
MARK[('oss', 1, 1, Y + 38)] = [('pool', 285, 2514, 16, .8), ('eye', 285, 2512, 14)]
# ------------------------------------------------ 6. the nave
NX = 112; W = Y - 74
room('nave', amb=(.075, .070, .086), damp=1., grime=.4, mold=.3, crack=1., blood=.15, water=W, flesh=.6, flesh_=(.18, .62), span=(2590, 3390), walk=[(NX, 2580), (NX, 3400)], seed=6)
hall('nave', NX - 380, NX + 380, W - 34, Y + 400, 2590, 3390, 'blackstone', 'earth', 'blackstone', holes=[('-z', 72, 152, Y, Y + 112), ('z', NX - 52, NX + 52, Y, Y + 116)])
z = 2590; j = 0
while z < 3386: d = min(3390 - z, 88 + 14 * (j % 3)); o = (0, 3, -3, 5, -2)[j % 5]; box('nave', f'way{j}', 'flags', NX - 46 + o, W - 34, z, NX + 46 + o, Y, z + d); z += d; j += 1
for i, zz in enumerate((2760, 2960, 3160)):
    for s in (-1, 1): box('nave', f'col{i}{s}', 'blackstone', NX + s * 250 - 34, W - 34, zz - 34, NX + s * 250 + 34, Y + 400, zz + 34)
lamp(NX, Y + 330, 3000, (.42, .46, .66), 260, .80, 30); lamp(NX, Y + 30, 3440, RED, 150, 1.5, 14); lamp(NX, Y + 110, 3230, (.80, .50, .42), 150, .62, 20)
for i, zz in enumerate((2640, 2860, 3080)): candle(NX - 38, Y, zz, .9, True, .5); candle(NX + 38, Y, zz + 90, .9, i != 1, .5)
for i in range(5): box('nave', f'up{i}', 'flags', NX - 86, W - 34, 2612 + 26 * i, NX - 40, Y - 18 * (i + 1), 2638 + 26 * i); box('nave', f'upb{i}', 'flags', NX + 40, W - 34, 3130 - 26 * i, NX + 86, Y - 18 * (i + 1), 3156 - 26 * i)
# ------------------------------------------------ 8. a bedroom
BY = Y + 24; BZ = 4210; BX0 = 0
room('bed', amb=(.20, .165, .13), damp=.12, grime=.45, mold=.10, crack=.3, walk=[(NX, BZ), (NX, BZ + 240)], seed=8)
hall('bed', NX - 130, NX + 130, BY, BY + 124, BZ, BZ + 250, 'plaster', 'boards', 'plaster', holes=[('-z', NX - 36, NX + 36, BY, BY + 104), ('z', NX - 32, NX + 32, BY, BY + 98)])
box('bed', 'skirt0', 'boards', NX - 130, BY, BZ, NX - 127, BY + 13, BZ + 250); box('bed', 'skirt1', 'boards', NX + 127, BY, BZ, NX + 130, BY + 13, BZ + 250)
box('bed', 'table', 'boards', NX - 124, BY, BZ + 40, NX - 92, BY + 30, BZ + 72); candle(NX - 108, BY + 30, BZ + 56, 1.1, True, 1.15, 105)
box('bed', 'beyond', 'blackstone', NX - 60, BY, BZ + 300, NX + 60, BY + 120, BZ + 306)
MARK[('bed', 2, -1, BZ + 250)] = [('claw', NX + 40, BY + 50, 26, -1.5, 4)]
wmark('bed', '-x', NX - 130, *[('tally', BZ + 150, BY + 36, 3, 1, 9.)])

def barred(i):      # each cell's grate: (x, z0, z1)
    s_, a, b = CELL[i]; return 90 * s_, a, b
for i in range(6):
    x, a, b = barred(i)
    if i != 5: solidbox(x - 3, Y, a, x + 3, Y + 104, b)
