# What was painted over the last door: YOUR TURN. A table, and those who sit at it. Read by level.py.
_s = open(os.path.join(HOME, 'rooms_bearers.py'), encoding='utf8').read(); exec(_s[_s.index('def bays('):_s.index('# ------------------------------------------------ 1. the way in')])
_o = os.path.join(KEEP, 'occ_supper.pkl')
if os.path.exists(_o):
    import pickle as _p; OCC.extend(_p.load(open(_o, 'rb')))
FL = -330; TL = 1870; DE = 2210; GAP = (890, 1082); TW = 232; DX = 730        # the floor; where the table ends; the hall; what's missing of the table; half as wide
SEATS = [('sewn', -1, 350), ('blind', 1, 350), ('belly', -1, 760), ('split', 1, 760), ('long', -1, 1190), ('bowed', 1, 1190), ('eyes', -1, 1610), ('child', 1, 1610)]; HOST = (0, FL, TL + 168)
SLAPS = ((1, 556), (-1, 985)); STABS = ((-1, 1360, 34), (1, 1452, -30)); ROAST = (678, 840)
WARM_ = (1.0, .66, .32)
# ------------------------------------------------ 1. the table
room('dine', amb=(.078, .070, .076), damp=.3, grime=.6, mold=.2, crack=.8, blood=.10, gain=1.75, dens=.42, seed=71)
bays('dine', -DX, DX, FL, 590, (-150, 440, 1030, 1620, DE), 'damask', 'boards', 'boards', holes=[('z', -46, 46, 0, 112)], pil=74, px=50)
zs = (-60, 370, GAP[0])
def table(i, a, b):
    box('dine', f'top{i}', 'linen', -TW, -62, a, TW, 0, b)
for i, (a, b) in enumerate(((-60, 370), (370, GAP[0]), (GAP[1], 1480), (1480, TL))): table(i, a, b)
for i, z in enumerate((0, 430, 850, 1122, 1480, 1820)):
    for s in (-1, 1): box('dine', f'leg{i}{s}', 'boards', s * 160, FL, z - 17, s * 194, -62, z + 17)
for i, (a, b) in enumerate(((GAP[0], GAP[0] + 16), (GAP[1] - 14, GAP[1]))): box('dine', f'broke{i}', 'boards', -TW + 6, -34, a, TW - 22 * i, -14, b)
box('dine', 'bridge', 'flesh', -46, -40, TL, 46, 0, DE)      # through the host
for s in (-1, 1): solidbox(s * 46, 0, TL + 20, s * 70, 200, DE); box('dine', f'wains{s}', 'boards', s * DX, FL, -150, s * (DX - 8), FL + 150, DE)
STICKS = [(-186, 90), (186, 150), (-186, 556), (180, 640), (-186, 1112), (190, 1330), (186, 1470), (-190, 1470), (170, 1800), (-170, 1800)]      # candelabra
for x, z in STICKS: lamp(x * .9, 112, z, WARM_, 200, 1.0, 10); solidbox(x - 12, 0, z - 12, x + 12, 90, z + 12)
for x, z in STICKS:
    for dx, dy in ((-24, 80), (24, 80), (0, 98)): CANDLES.append((x + dx, dy, z, 1.15, True))
for x, z in ((0, 350), (0, 985), (0, 1610)): lamp(x, 500, z, (.42, .46, .66), 330, .9, 30)
for s in (-1, 1):
    for z in (140, 650, 1290, 1890): lamp(s * 660, 330, z, WARM_, 130, .8, 8); CANDLES.append((s * 714, 262, z, 1.6, True))
lamp(0, 60, TL + 150, RED, 90, .8, 8); lamp(0, FL + 60, 895, RED, 240, .8, 20); lamp(0, 230, TL - 60, WARM_, 170, .8, 12)
fmark('dine', 0, ('pool', 60, 420, 34, .7), ('drag', 0, 0, [(0, 60), (-14, 300), (12, 560), (0, 890)], 26), ('splat', -20, 760, 90, 90), ('hand', 40, 150, 1., .4, 'blood', 0), ('hand', 58, 166, 1., .1, 'blood', 0), ('drag', 0, 0, [(0, 1080), (20, 1400), (0, 1870)], 30), ('pool', -60, 1360, 30, .8), ('splat', 40, 1450, 80, 80), ('claw', -30, 1760, 60, 1.4, 4))
wmark('dine', '-z', -150, ('text', 330, 250, "SIT UP STRAIGHT", 40.)); wmark('dine', 'z', DE, ('text', -520, 440, "THE GUEST IS THE MEAL", 40.))
solidbox(44, 0, ROAST[0], 112, 130, ROAST[1]); solidbox(-112, 0, ROAST[0], -44, 130, ROAST[1]); solidbox(-26, -8, GAP[0] - 34, 26, 3, GAP[1] + 34); solidbox(100, 0, 1115, 230, 110, 1265)
FRAMES = [(s, z, i) for i, (s, z) in enumerate(((-1, 390), (1, 390), (-1, 960), (1, 960), (-1, 1600), (1, 1600)))]
# ------------------------------------------------ 2. those who sing
TZ0 = DE + T_; TZ1 = TZ0 + 1308; SX = 330; TP = -430
SING = [(-1 if i % 2 else 1, TZ0 + 254 + 200 * i) for i in range(5)]
room('sing', amb=(.075, .058, .064), damp=1., grime=.5, mold=.2, crack=.7, blood=.2, flesh=.6, flesh_=(-.1, .4), span=(TZ0, TZ1), walk=[(0, TZ0), (0, TZ0 + 100)], gain=1.8, dens=.42, seed=72)
bays('sing', -SX, SX, TP, 350, (TZ0, TZ0 + 654, TZ1), 'blackstone', 'flesh', 'blackstone', holes=[('-z', -46, 46, 0, 112), ('z', -46, 46, 0, 112)], pil=60)
box('sing', 'ledge', 'flags', -120, -50, TZ0, 120, 0, TZ0 + 104); box('sing', 'end', 'flags', -120, -50, TZ1 - 104, 120, 0, TZ1)
for i, (s, z) in enumerate(SING): lamp(s * 60, 90, z - 60, (1., .70, .48), 150, .85, 12); lamp(s * 290, -30, z, RED, 90, .9, 8)
lamp(0, TP + 120, TZ0 + 300, RED, 260, 1.1, 30); lamp(0, TP + 120, TZ0 + 960, RED, 260, 1.1, 30); lamp(0, 310, TZ0 + 640, (.40, .46, .66), 300, .7, 30)
for x, z in ((-104, TZ0 + 20), (100, TZ0 + 30), (-100, TZ1 - 30), (104, TZ1 - 24)): candle(x, 0, z, 1.2, True, .7, 84)
wmark('sing', '-z', TZ0, ('text', 230, 190, "THEY SING", 26.), ('text', 230, 140, "TO TASTE", 26.)); wmark('sing', 'z', TZ1, ('text', -250, 200, "ONE LICK IS A SONG", 22.))
# ------------------------------------------------ 3. what weaves
WZ0 = TZ1 + T_; WZ1 = WZ0 + 860; WH = 470; WX = 350
room('weave', amb=(.066, .068, .078), damp=.6, grime=1., mold=.5, crack=1.1, walk=[(0, WZ0), (0, WZ1)], gain=1.8, dens=.42, seed=73)
bays('weave', -WX, WX, 0, WH, (WZ0, WZ0 + 430, WZ1), 'stone', 'earth', 'blackstone', holes=[('-z', -46, 46, 0, 112), ('z', -54, 54, 0, 122)], pil=60)
KNOTS = ((-285, 74, WZ0 + 300), (290, 66, WZ0 + 520), (-240, 80, WZ0 + 730))
for x, z in ((-90, WZ0 + 20), (92, WZ0 + 24), (-84, WZ1 - 20), (90, WZ1 - 22)): candle(x, 0, z, 1.2, True, .75, 92)
for x, y, z in KNOTS: lamp(x * .82, y + 30, z - 40, WARM_, 105, 1.0, 6); candle(x * .8, 0, z - 34, 1.1, True, .01)
lamp(0, 420, WZ0 + 250, (.42, .48, .66), 260, .8, 30); lamp(0, 420, WZ0 + 640, (.42, .48, .66), 260, .8, 30); lamp(-200, 60, WZ0 + 120, SICK, 110, .5, 10); lamp(230, 60, WZ0 + 260, SICK, 110, .5, 10)
wmark('weave', '-x', -WX, ('text', WZ0 + 40, 150, "KEEP MOVING", 26.)); wmark('weave', 'x', WX, ('text', WZ0 + 400, 170, "SHE HEARS YOU STAND", 20.)); wmark('weave', 'z', WZ1, ('text', -290, 200, "CUT HER HAIR", 26.))
fmark('weave', 0, ('drag', 0, 0, [(0, WZ0), (-40, WZ0 + 260), (30, WZ0 + 560), (0, WZ1)], 22), ('splat', 60, WZ0 + 380, 50, 50), ('splat', -100, WZ0 + 600, 50, 50))
# ------------------------------------------------ 4. what comes after you
DZ0 = WZ1 + T_; DZ1 = DZ0 + 2060; HOLES = ((DZ0 + 860, DZ0 + 950), (DZ0 + 1420, DZ0 + 1520)); DW = 104; DH_ = 236
room('chase', amb=(.034, .032, .036), damp=.6, grime=1., mold=.4, crack=1.2, blood=.4, walk=[(0, DZ0), (0, DZ1)], gain=1.25, dens=.5, seed=74)
bays('chase', -DW, DW, 0, DH_, (DZ0, DZ0 + 515, DZ0 + 1030, DZ0 + 1545, DZ1), 'damask', 'boards', 'boards', holes=[('-z', -54, 54, 0, 122), ('z', -40, 40, 0, 106)], pil=0, floor_=False)
for i, (a, b) in enumerate(((DZ0 - 12, DZ0 + 430), (DZ0 + 430, HOLES[0][0]), (HOLES[0][1], HOLES[1][0]), (HOLES[1][1], DZ1 + 12))): box('chase', f'fl{i}', 'boards', -DW - T_, -60, a, DW + T_, 0, b)
for i, (a, b) in enumerate(HOLES): air(-DW, -320, a, DW, 0, b); [box('chase', f'hs{i}{s}', 'blackstone', s * DW, -320, a - 20, s * (DW + T_), 0, b + 20) for s in (-1, 1)]; box('chase', f'hb{i}', 'bonefloor', -DW, -340, a - 20, DW, -320, b + 20); box('chase', f'he{i}', 'blackstone', -DW, -320, a - 20, DW, -60, a); box('chase', f'hf{i}', 'blackstone', -DW, -320, b, DW, -60, b + 20); lamp(0, -240, (a + b) / 2, RED, 90, .8, 10)
for i in range(9):
    z = DZ0 + 130 + 218 * i; s = 1 if i % 2 else -1; CANDLES.append((s * (DW - 9), 128, z, 1.2, True)); lamp(s * (DW - 26), 146, z, WARM_, 74, .85 - .045 * i, 5); box('chase', f'sconce{i}', 'iron', s * DW, 122, z - 8, s * (DW - 18), 128, z + 8)
    if i % 3 != 1: box('chase', f'door{i}', 'boards', -s * DW, 0, z - 36, -s * (DW - 3), 132, z + 36, part=f'door{i}')
for s, z, *m in ((-1, DZ0 + 560, 'WHO SAID YOU COULD LEAVE', 19.), (1, DZ0 + 1100, 'COME BACK', 34.), (-1, DZ0 + 1640, 'NEARLY', 30.)): wmark('chase', '-x' if s < 0 else 'x', s * DW, ('text', z if s < 0 else z + 330, 70, *m))
for s in (-1, 1): wmark('chase', '-x' if s < 0 else 'x', s * DW, *[('claw', DZ0 + 60 + 97 * i, 96 + 20 * (i % 3), 90, (0.1 if s < 0 else 3.0), 4) for i in range(0, 20, 3)])
fmark('chase', 0, ('drag', 0, 0, [(0, DZ0), (10, DZ0 + 900), (0, DZ1)], 40), *[('hand', R.uniform(-70, 70), DZ0 + 80 + 105 * i, 1.6, R.normal(0, .3), 'blood', 60) for i in range(18)])
# ------------------------------------------------ 5. whose it is
HZ0 = DZ1 + 150; HZ1 = HZ0 + 700; HX = 330; HB = (0, 128, HZ0 + 360)
room('heart', amb=(.040, .024, .028), damp=1., grime=.2, mold=0, crack=0, gain=1.15, dens=.46, seed=75)
hall('heart', -40, 40, 0, 106, DZ1 + T_, HZ0 - T_, 'flesh', 'flesh', 'flesh', no=('-z', 'z')); lamp(0, 60, DZ1 + 90, RED, 60, .5, 6)
bays('heart', -HX, HX, 0, 440, (HZ0, HZ0 + 350, HZ1), 'flesh', 'flesh', 'flesh', holes=[('-z', -40, 40, 0, 106), ('z', -50, 50, 0, 122)], pil=0)
for x, y, z, c, r, p in ((-230, 70, HZ0 + 120, RED, 120, .7), (240, 60, HZ0 + 580, RED, 120, .7), (150, 330, HZ0 + 220, (1., .60, .44), 120, .9), (-90, 30, HZ0 + 250, (1., .62, .42), 100, .9)): lamp(x, y, z, c, r, p, 14)
room('home', amb=(.13, .115, .10), damp=.2, grime=.5, mold=.2, crack=.3, walk=[(0, HZ1), (0, HZ1 + 200)], gain=1.2, seed=76)
hall('home', -50, 50, 0, 122, HZ1 + T_, HZ1 + 200, 'plaster', 'boards', 'boards', no=('-z',)); box('home', 'door', 'boards', -34, 0, HZ1 + 196, 34, 100, HZ1 + 200); lamp(0, 90, HZ1 + 130, WARM, 110, 1.3, 8); candle(-38, 0, HZ1 + 180, 1., True, .8, 70)
wmark('home', 'x', 50, ('text', HZ1 + 150, 70, "GO BACK TO BED", 8.5))
ZONES = (('dine', DE + 12), ('sing', TZ1 + 12), ('weave', WZ1 + 12), ('chase', DZ1 + 12), ('heart', HZ1 + 12), ('home', 1e9))
