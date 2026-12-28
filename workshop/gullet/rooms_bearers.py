# The ones who hold it up: a hall, blades, chains over a pit, and the great one. Read by level.py.
HF = -150        # the hall's floor, and most of what follows
AZ = 240; HZ = 264; HE = 2100; BEAMS = (860, 1300, 1740); GX = 262
SZ0, SZ1 = HE + 24, HE + 24 + 480        # the tired one's room
GZ0, GZ1 = SZ1 + 24, SZ1 + 24 + 700      # guillotines
PZ0, PZ1 = GZ1 + 24, GZ1 + 24 + 640      # pendulums over a pit
CZ0, CZ1 = PZ1 + 84, PZ1 + 84 + 1200     # chains over the water
KZ0, KZ1 = CZ1 + 24, CZ1 + 24 + 1010     # the great one
WS = -820; EY = 30; KY = EY; KTOP = KY + 1032; KG = (0, KY, KZ0 + 650); GAL = KY + 862      # the water; the end of the chains; the great one's floor, ceiling, place, and the gallery over its head
WHO = [('A', -GX, 0), ('B', GX, 0), ('C', GX, 1), ('D', -GX, 1), ('E', -GX, 2), ('F', GX, 2)]
_o = os.path.join(KEEP, 'occ_bearers.pkl')
if os.path.exists(_o):
    import pickle as _p; OCC.extend(_p.load(open(_o, 'rb')))
def bays(r, x0, x1, y0, y1, zs, wall, floor, ceil, holes=(), pil=0, floor_=True, thick=24, px=0):
    """a long room, its walls and floors in pieces from seam to seam, each with a picture of its own; pil: pilasters over the seams, so wide"""
    air(x0, y0 - 40, zs[0], x1, y1, zs[-1]); n = len(zs) - 1
    for i in range(n):
        a, b = zs[i] - (T_ if i == 0 else 0), zs[i + 1] + (T_ if i == n - 1 else 0); box(r, f'wl{i}', wall, x0 - T_, y0, a, x0, y1, b); box(r, f'wr{i}', wall, x1, y0, a, x1 + T_, y1, b); a, b = a + 12 * (i == 0), b - 12 * (i == n - 1); box(r, f'ce{i}', ceil, x0 - T_, y1, a, x1 + T_, y1 + 24, b)      # half into the wall: the next room's comes from the other side
        if floor_: box(r, f'fl{i}', floor, x0 - T_, y0 - 90, a, x1 + T_, y0, b)
        if pil and i:
            for s, x in ((1, x0), (-1, x1)): box(r, f'pil{i}{s}', 'stonebig', x, y0, zs[i] - pil / 2, x + s * (px or pil * .5), y1, zs[i] + pil / 2)
    for side, z0, z1 in (('-z', zs[0] - T_, zs[0]), ('z', zs[-1], zs[-1] + T_)):
        hs = sorted(h[1:] for h in holes if h[0] == side); at = x0 - T_; j = 0
        for a0, a1, h0, h1, *up in hs:       # up: a second opening over the first
            air(a0, h0, z0, a1, h1, z1); up and air(a0, up[0], z0, a1, up[1], z1)
            for b in ((at, y0, a0, y1), *(((a0, h1, a1, up[0]), (a0, up[1], a1, y1)) if up else ((a0, h1, a1, y1),)), (a0, y0, a1, h0)):
                if b[2] - b[0] > .1 and b[3] - b[1] > .1: box(r, f'end{side}{j}', wall, b[0], b[1], z0, b[2], b[3], z1, part=f'end{side}'); j += 1
            at = a1
        box(r, f'end{side}{j}', wall, at, y0, z0, x1 + T_, y1, z1, part=f'end{side}')
# a face shared by the pieces of an end wall is one picture
MERGE.update({'end-z', 'endz'})
FIRES = []      # x, y, z, size: bowls of fire
def bowl(x, y, z, s=1., power=1.25, r=150, col=CAND): FIRES.append((x, y, z, s)); lamp(x, y + 50 * s, z, col, r, power, 9)
def frame(r, x, y0, y1, z, n):      # a doorway's surround
    for s in (-1, 1): box(r, f'jamb{n}{s}', 'stonebig', x * s, y0, z, (x + 20) * s, y1 + 16, z + 10)
    box(r, f'lintel{n}', 'stonebig', -x, y1, z, x, y1 + 18, z + 12)
# ------------------------------------------------ 1. the way in
room('ante', amb=(.075, .075, .088), damp=.6, grime=.8, mold=.4, crack=1.1, walk=[(0, 0), (0, AZ)], gain=1.8, dens=.9, seed=51)
hall('ante', -90, 90, 0, 128, 0, AZ, 'stone', 'flags', 'stone', holes=[('z', -50, 50, 0, 110)])
box('ante', 'wasdoor', 'boards', -44, 0, 0, 44, 116, 3)
candle(-74, 0, 30, 1.1); candle(-64, 0, 18, .8); candle(76, 0, 200, 1., True, .5); candle(68, 0, 214, .7, False)
wmark('ante', '-x', -90, ('text', 40, 84, "THEY HOLD IT UP", 9.)); wmark('ante', 'x', 90, ('text', 206, 84, "DONT THANK THEM", 9.)); fmark('ante', 0, ('drag', 0, 0, [(0, 10), (-6, 120), (4, 264)], 20))
# ------------------------------------------------ 2. the hall
room('hall', amb=(.064, .066, .082), damp=.75, grime=.6, mold=.35, crack=1., blood=.10, walk=[(0, HZ), (0, HE)], gain=1.75, dens=.42, seed=52)
bays('hall', -480, 480, HF, 420, (HZ, 640) + BEAMS + (HE,), 'blackstone', 'earth', 'blackstone', holes=[('-z', -50, 50, 0, 110), ('z', 40, 140, HF, HF + 118)], pil=84, floor_=False, px=60)
zs = (HZ, 640, 1080, 1520, HE)
for i, (a, b) in enumerate(zip(zs, zs[1:])):
    a -= 12 * (i == 0); b += 12 * (i == 3); box('hall', f'way{i}', 'flags', -112, HF - 90, a, 112, HF, b)
    for s in (-1, 1): box('hall', f'side{i}{s}', 'bonefloor', s * 126, HF - 90, a, s * 504, HF, b); box('hall', f'kerb{i}{s}', 'stonebig', s * 112, HF - 90, a, s * 126, HF + 6, b)
    if i: box('hall', f'bar{i}', 'stonebig', -112, HF - 80, a - 9, 112, HF + .8, a + 9); [box('hall', f'barb{i}{s}', 'stonebig', s * 126, HF - 80, a - 14, s * 480, HF + 5, a + 14) for s in (-1, 1)]
box('hall', 'terrace', 'flags', -150, HF, HZ, 150, 0, 350)
for i in range(9): box('hall', f'step{i}', 'stonebig', -120, HF, 350 + 28 * i, 120, -15 * (i + 1), 378 + 28 * i)
for s in (-1, 1): box('hall', f'rail{s}', 'stonebig', s * 150, HF, HZ, s * 164, 16, 364); box('hall', f'cheek{s}', 'stonebig', s * 120, HF, 350, s * 150, -60, 610)
for i, z in enumerate(BEAMS):
    box('hall', f'beam{i}', 'stonebig', -480, HF + 480, z - 48, 480, 420, z + 48); box('hall', f'rib{i}', 'blackstone', -480, 396, z + 170, 480, 420, z + 206)
for i, (k, x, b) in enumerate(WHO):
    z = BEAMS[b]; s = np.sign(x); box('hall', f'plinth{k}', 'stonebig', x - 128, HF, z - 104, x + 128, HF + 10, z + 66); bowl(x - s * 96, HF + 6, z - 210, 1., 1.45, 165); solidbox(x - 92, HF, z - 74, x + 92, HF + 330, z + 60); solidbox(x - s * 96 - 17, HF, z - 227, x - s * 96 + 17, HF + 40, z - 193)
    candle(x + s * 70, HF + 10, z - 92, 1.3, True, .5); candle(x + s * 88, HF + 10, z - 80, .9, i % 2 == 0, .4)
candle(-168, HF + 6, HE - 26, 1.3, True, .9, 110); candle(-20, HF, HE - 22, 1.1, True, .8, 95); lamp(0, 330, 520, (.40, .48, .70), 300, .85, 30); lamp(0, 380, 1960, (.44, .46, .64), 240, .75, 30); candle(-130, 0, 300, 1.2); candle(128, 0, 290, 1.); candle(136, 0, 330, .8, False)
for i, z in enumerate((1080, 1520)): lamp(0, 380, z, (.36, .42, .62), 220, .6, 30)
wmark('hall', 'z', HE, ('text', -190, HF + 78, "HE IS TIRED", 17.), ('hand', 190, HF + 70, 1.2, .3, 'blood', 50), ('hand', 220, HF + 80, 1.2, -.1, 'blood', 62)); wmark('hall', 'z', BEAMS[0] - 48, ('text', -190, 352, "WE ASKED TO STOP", 23.))
for a, b, c in ((HF, 0, 700), (HF, 1, 1100)): fmark('hall', a, ('pool', 30, c, 20), ('drag', 0, 0, [(0, 600), (-20, 1000), (30, 1500), (90, HE + 20)], 24), ('feet', 0, 0, [(40, 640), (20, 1200), (60, 1700), (90, HE)]))
# ------------------------------------------------ 3. he's tired
TX = -78; TZ = (SZ0 + SZ1) / 2; TB = 236        # where he is; how high over the floor what he holds is
room('strain', amb=(.070, .066, .074), damp=.7, grime=.8, mold=.3, crack=1.6, blood=.25, walk=[(90, SZ0), (118, TZ), (90, SZ1)], gain=1.6, seed=53)
hall('strain', -230, 178, HF, HF + 290, SZ0, SZ1, 'stone', 'earth', 'blackstone', holes=[('-z', 40, 140, HF, HF + 118), ('z', 40, 140, HF, HF + 118)])
candle(150, HF, SZ0 + 30, 1.1, True, .7, 80); candle(158, HF, SZ1 - 40, 1.1, True, .7, 80); candle(146, HF, SZ1 - 24, .8); candle(166, HF, TZ + 6, .9, True, .95, 95); lamp(30, HF + 30, TZ - 170, CAND, 90, .9, 5); CANDLES.append((30, HF, TZ - 170, 1.2, True))
wmark('strain', 'x', 178, *[('hand', TZ + R.uniform(-120, 120), HF + R.uniform(40, 84), R.uniform(.85, 1.1), R.normal(0, .5), 'blood', R.choice([0, 20, 44])) for _ in range(12)]); fmark('strain', HF, ('pool', 90, TZ - 20, 26, .8), ('drag', 0, 0, [(90, SZ0 - 20), (118, TZ), (90, SZ1 + 20)], 22), ('splat', 60, TZ, 60, 60))
SLAB_ = (-228, TZ - 150, 176, TZ + 150)
# ------------------------------------------------ 4. the blades that fall
GU = (GZ0 + 170, GZ0 + 350, GZ0 + 530); UP = 250
room('guil', amb=(.066, .064, .074), damp=.7, grime=.8, mold=.25, crack=1., blood=.55, walk=[(90, GZ0), (0, GZ0 + 120), (0, GZ1)], gain=1.7, dens=.45, seed=54)
bays('guil', -190, 190, HF, 330, (GZ0,) + GU + (GZ1,), 'stone', 'flags', 'blackstone', holes=[('-z', 40, 140, HF, HF + 118), ('z', -60, 60, HF, HF + 130)])
for i, z in enumerate(GU):
    for s in (-1, 1):
        for d in (-1, 1): box('guil', f'post{i}{s}{d}', 'boards', s * 152, HF, z + d * 8, s * 190, 300, z + d * 26)
        box('guil', f'back{i}{s}', 'iron', s * 180, HF, z - 8, s * 190, 300, z + 8)
    box('guil', f'top{i}', 'boards', -190, 268, z - 30, 190, 300, z + 30); box('guil', f'sill{i}', 'iron', -190, HF - 20, z - 13, 190, HF + 2, z + 13)
    fmark('guil', HF, ('pool', -40 + 40 * i, z + 34, 30, .5), ('pool', 50 - 30 * i, z - 32, 24, .5), ('splat', 0, z, 110, 120)); MARK[('guil', 1, 1, HF + 2)] = [('pool', 0, z, 90, .12) for z in GU]
    candle(-172, HF, z - 60, 1.1, True, .6); candle(170, HF, z + 70, 1.1, i != 1, .6); lamp(0, 230, z - 80, (.46, .46, .56), 120, .55, 16)
fmark('guil', HF, ('drag', 0, 0, [(90, GZ0 - 20), (0, GZ0 + 130), (10, GZ1 + 20)], 30)); wmark('guil', '-x', -190, ('text', GZ0 + 34, HF + 96, "COUNT", 15.), ('text', GZ0 + 34, HF + 68, "TO THREE", 11.), ('tally', GZ0 + 40, HF + 130, 4, 3, 13.)); wmark('guil', 'x', 190, *[('splat', z - 60, HF + 80, 50, 60) for z in GU], *[('hand', GU[1] - 90 + 14 * i, HF + 70, 1., R.normal(0, .4), 'blood', 60) for i in range(3)])
# ------------------------------------------------ 5. the blades that swing
PD = (PZ0 + 130, PZ0 + 310, PZ0 + 490); PIT = HF - 300; PL_ = 400        # how long the pendulums are
room('pend', amb=(.062, .060, .074), damp=.85, grime=.6, mold=.3, crack=1., blood=.35, walk=[(0, PZ0), (0, PZ1)], gain=1.75, dens=.45, flesh=.3, flesh_=(-.2, .34), span=(PZ0, PZ1), seed=55)
bays('pend', -340, 340, PIT, 330, (PZ0, (PZ0 + PZ1) / 2, PZ1), 'blackstone', 'bonefloor', 'blackstone', holes=[('-z', -60, 60, HF, HF + 130), ('z', -60, 60, HF, HF + 140)], pil=70)
z = PZ0; j = 0
while z < PZ1 - 2: d = min(PZ1 - z, 92 + 13 * (j % 3)); o = (0, 3, -3, 4, -2)[j % 5]; box('pend', f'way{j}', 'flags', -52 + o, HF - 26, z, 52 + o, HF, z + d); z += d; j += 1
for i in range(4): zz = PZ0 + 90 + 150 * i; box('pend', f'leg{i}', 'blackstone', -34, PIT, zz - 20, 34, HF - 26, zz + 20)
for i, z in enumerate(PD): lamp(0, HF + 210, z, (.50, .46, .52), 120, .62, 20); box('pend', f'yoke{i}', 'iron', -340, 306, z - 9, 340, 324, z + 9)
for i in range(5): candle((-46, 45, -45, 46, -46)[i], HF, PZ0 + 40 + 135 * i, .8, True, .5)
lamp(-200, PIT + 70, PZ0 + 180, RED, 130, .9, 12); lamp(210, PIT + 70, PZ0 + 470, RED, 130, .9, 12); wmark('pend', 'z', PZ1, *[('eye', x, HF + y, s, 'blood') for x, y, s in ((-180, 210, 50), (180, 210, 50))])
# the maw: a passage with teeth in it
MZ = PZ1 + 30
hall('pend', -60, 60, HF, HF + 140, PZ1 + T_, CZ0 - T_, 'flesh', 'flesh', 'flesh', no=('-z', 'z')); lamp(0, HF + 60, MZ + 12, RED, 60, .9, 6)
# ------------------------------------------------ 6. chains
room('shaft', amb=(.062, .066, .084), damp=1., grime=.3, mold=.35, crack=1., water=WS, flesh=.4, flesh_=(.42, -.15), span=(WS, HF), span_y=True, gain=1.8, dens=.36, seed=56)
bays('shaft', -440, 440, WS - 40, 420, (CZ0, CZ0 + 400, CZ0 + 800, CZ1), 'blackstone', 'earth', 'blackstone', holes=[('-z', -60, 60, HF, HF + 140), ('z', -50, 50, EY, EY + 118)], pil=80, floor_=False)
box('shaft', 'floor', 'earth', -464, WS - 130, CZ0 - 24, 464, WS - 40, CZ1 + 24, part='floor')
LEDGE = CZ0 + 116; box('shaft', 'ledge', 'flags', -130, HF - 60, CZ0, 130, HF, LEDGE); box('shaft', 'ledgeleg', 'blackstone', -90, WS - 40, CZ0, 90, HF - 60, CZ0 + 60); END = CZ1 - 124; box('shaft', 'end', 'flags', -150, EY - 60, END, 150, EY, CZ1); box('shaft', 'endleg', 'blackstone', -100, WS - 40, CZ1 - 60, 100, EY - 60, CZ1)
P1 = (0, HF, LEDGE + 112); P2 = (-120, HF, P1[2] + 180); ISL = (P2[2] + 122, P2[2] + 250); P3 = (112, HF + 10, ISL[1] + 122); P4 = (-22, HF, P3[2] + 180); PS = 62       # half as wide as a platform
box('shaft', 'isle', 'blackstone', -70, WS - 40, ISL[0], 130, HF - 8, ISL[1]); box('shaft', 'isletop', 'flags', -78, HF - 8, ISL[0] - 6, 138, HF + 10, ISL[1] + 6)
for x, y, z, l in ((-112, HF, CZ0 + 20, 1), (114, HF, CZ0 + 90, 1), (118, HF + 10, ISL[0] + 16, 1), (-60, HF + 10, ISL[1] - 14, 1), (-132, EY, END + 20, 1), (134, EY, END + 60, 1), (126, EY, END + 80, 0)): candle(x, y, z, 1.1, bool(l), .7, 84)
lamp(0, 380, CZ0 + 400, (.40, .46, .66), 300, .85, 30); lamp(0, 380, CZ0 + 900, (.40, .46, .66), 300, .85, 30); lamp(-150, WS + 110, CZ0 + 330, RED, 250, 1.1, 30); lamp(180, WS + 110, CZ0 + 850, RED, 250, 1.1, 30)
for i, (x, z) in enumerate(((-300, CZ0 + 260), (320, CZ0 + 560), (-320, CZ0 + 930))): lamp(x * .9, HF + 120, z, (.60, .50, .40), 150, .7, 20)
wmark('shaft', 'x', 440, ('text', CZ0 + 375, HF + 60, "DONT LOOK DOWN", 21.)); wmark('shaft', 'z', CZ1, ('hand', -90, EY + 66, 1.2, .2, 'blood', 60), ('hand', 84, EY + 60, 1.2, -.2, 'blood', 50))
# ------------------------------------------------ 7. the great one
room('great', amb=(.060, .060, .072), damp=.8, grime=.6, mold=.3, crack=1., blood=.1, flesh=.5, flesh_=(.36, -.15), span=(KY, KTOP), span_y=True, walk=[(0, KZ0), (0, KZ0 + 200)], gain=1.9, dens=.32, seed=57)
bays('great', -600, 600, KY, KTOP, (KZ0, KZ0 + 340, KZ0 + 680, KZ1), 'blackstone', 'bonefloor', 'blackstone', holes=[('-z', -50, 50, KY, KY + 118, GAL, GAL + 112)], pil=90, px=60)
LZ = KZ0 + 134        # the lift
box('great', 'gallery', 'flags', -170, GAL - 26, KZ0, 170, GAL, LZ - PS - 6); [box('great', f'corbel{s}', 'stonebig', s * 110, GAL - 90, KZ0, s * 150, GAL - 26, KZ0 + 40) for s in (-1, 1)]; room('dark', amb=(0, 0, 0), mold=0, crack=0, worn=0, damp=0, seed=58); hall('dark', -50, 50, GAL, GAL + 112, KZ0 - 90, KZ0 - T_, 'black_', 'black_', 'black_', no=('z',)); box('great', 'dais', 'stonebig', -420, KY, KG[2] - 420, 420, KY + 16, KG[2] + 260); KG = (0, KY + 16, KG[2])
for i, (x, z) in enumerate(((-300, KZ0 + 150), (300, KZ0 + 150), (-190, KZ0 + 210), (190, KZ0 + 210))): bowl(x, KY, z, 1.3, .95, 250)
lamp(-330, KY + 640, KZ0 + 170, (.90, .60, .34), 260, 1.15, 16); lamp(330, KY + 560, KZ0 + 170, (.44, .52, .74), 280, 1.1, 16); lamp(0, KY + 330, KZ0 + 160, (.95, .50, .28), 180, .75, 14)
for x, z in ((-150, KZ0 + 24), (150, KZ0 + 24), (-90, KZ0 + 14), (84, KZ0 + 14)): candle(x, GAL, z, 1.2, True, .8, 90)
wmark('great', '-z', KZ0, ('text', 218, GAL + 74, "YOUR TURN", 16., 'blood'), ('hand', -90, GAL + 56, 1.1, .2, 'blood', 40)); fmark('great', GAL, ('drag', 0, 0, [(0, KZ0 - 10), (0, LZ)], 24)); solidbox(-330, KY, KG[2] - 360, 330, KY + 300, KG[2] + 120)
for s in (-1, 1): solidbox(s * 300 - 24, KY, KZ0 + 126, s * 300 + 24, KY + 50, KZ0 + 174); solidbox(s * 190 - 24, KY, KZ0 + 186, s * 190 + 24, KY + 50, KZ0 + 234)
