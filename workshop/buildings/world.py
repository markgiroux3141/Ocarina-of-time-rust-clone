"""python workshop/buildings/world.py [PLACE...]: out/worlds/buildings, nine countries with the houses of each, their insides, and what stands between them. Left out: all of them, three at a time"""
import json, os, subprocess, sys
sys.path[:0] = [os.path.dirname(os.path.dirname(os.path.abspath(__file__)))]
OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), 'out', 'worlds', os.environ.get('BUILDINGS_WORLD', 'buildings'))
from buildings.sheet import SHEET, make
RING = ['village', 'city', 'forest', 'marsh', 'mire', 'graveyard', 'mountain', 'falls', 'desert']      # each leads to the next, and the last to the first
# who stands where: (its name there, the building, how far out, at what bearing, how much room it needs)
HOUSES = dict(
    village=[('cottage', 'cottage', 520, 205, 190), ('inn', 'inn', 560, 150, 270), ('windmill', 'windmill', 600, 262, 210)],
    forest=[('stump', 'stump', 500, 150, 210), ('toadstool', 'toadstool', 560, 212, 230), ('perch', 'perch', 560, 275, 200)],
    marsh=[('witch', 'witch', 600, 165, 200), ('boathouse', 'boathouse', 570, 232, 210)],
    mountain=[('hall', 'hall', 540, 180, 260), ('boulder', 'boulder', 560, 250, 220), ('cottage_snow', 'cottage', 560, 112, 190)],
    city=[('castle', 'castle', 790, 180, 600), ('manor', 'manor', 800, 262, 340), ('temple', 'temple', 800, 98, 330), ('townhall', 'townhall', 640, 0, 250)],
    falls=[('palace', 'palace', 850, 180, 340), ('shell', 'shell', 690, 246, 210), ('clam', 'clam', 690, 116, 210), ('grotto', 'grotto', 800, 284, 260), ('lotus', 'lotus', 700, 80, 210)],
    graveyard=[('mansion', 'mansion', 660, 180, 330), ('chapel', 'chapel', 610, 256, 230), ('mausoleum', 'mausoleum', 620, 104, 230), ('digger', 'digger', 580, 0, 190)],
    mire=[('maw', 'maw', 800, 172, 320), ('growth', 'growth', 690, 236, 230), ('sunken', 'sunken', 700, 112, 240)],
    desert=[('adobe', 'adobe', 520, 155, 210), ('tent', 'tent', 540, 225, 200)])
INSIDE = {h[0] + '_inside': (p, h[0], SHEET[h[1]]['inside']) for p, H in HOUSES.items() for h in H}
def inside(n):
    from buildings.site import Site
    p, h, d = INSIDE[n]; s = Site(n, inside=True, sun=None); s.put(make(d), name='door', to=f'{p}.{h}'); s.write(OUT, 'links_house', music=dict(forest='kokiri_forest', falls='zoras_domain', graveyard='graveyard', mire='graveyard', city='hyrule_castle').get(p, 'kakariko_village'))
def outside(n):
    from buildings.lands import Land, np, Site, vec
    from buildings.designs import nature as N, yard as Y
    i = RING.index(n); on, back = RING[(i + 1) % len(RING)], RING[i - 1]
    if n in ('city', 'falls', 'graveyard', 'mire'): return large(n, on, back)
    K = dict(village=dict(like='kakariko_village', weather=dict(moss=.30, green=.45), sun=(.45, .85, .55)), forest=dict(like='kokiri_forest', weather=dict(moss=.62, green=.6), sun=(-.35, .95, .5), light=dict(sky_col=(.58, .74, .70), bounce=(.30, .38, .22))),
             marsh=dict(like='lake_hylia', music='kokiri_forest', weather=dict(moss=.55, green=.9, damp=.9), sun=(.7, .55, .4), light=dict(sun_col=(.98, .84, .58), sky_col=(.52, .62, .62), bounce=(.26, .30, .20))), mountain=dict(like='death_mountain_trail', music='kakariko_village', weather=dict(snow=.85, green=.05, moss=0), sun=(-.55, .62, .5), light=dict(sun_col=(1., .94, .82), sky_col=(.62, .76, .98), bounce=(.42, .46, .56))),
             desert=dict(like='gerudo_valley', weather=dict(sand=.75, green=0, damp=.15), sun=(.55, .80, .35), light=dict(sun_col=(1.04, .92, .70), sky_col=(.62, .70, .78), bounce=(.50, .40, .26))))[n]
    L = dict(village=dict(look=dict(second='meadow', much=.42), waves=20), forest=dict(look=dict(base='lush', second='moss', way='litter', stone='dark', much=.4), hills=(300, 420), waves=18), marsh=dict(look=dict(base='grass', second='soil', way='dirt', steep='soil', much=.55), pond=(0, 90, 360, -14), waves=12, hills=(130, 220)),
             mountain=dict(n=41, look=dict(base='snow', second='snow', way='gravel', stone='cold'), hills=(380, 620), waves=22, steep=(-20, 210)), desert=dict(look=dict(base='sand', second='red_sand', way='dirt', stone='warm', much=.5), hills=(320, 520), pond=(330, 330, 130, -16), waves=26, steep=(0, 170)))[n]
    s = Site(n, K['sun'], None, K['weather'], light=K.get('light', {})); g = Land(s, seed=20 + i, gaps=dict(on=(62, f'{on}.back'), back=(-62 if n != 'marsh' else -40, f'{back}.on')), **L)
    for h, d, r, a, room in HOUSES[n]:
        q = np.radians(a); x, z = np.sin(q) * r, np.cos(q) * r; b = make(d); s.put(b, (x, 0, z), a + 180, h); g.pad(x, z, room); f = s.spawns[h]['at']; f = s.spawns[h]['at'] if abs(f[1]) < 60 else (vec(x, 0, z) * .62).tolist()
        q = vec(-np.sin(q), 0, -np.cos(q)); m = vec(np.sin(np.radians(a)) * 150, 0, np.cos(np.radians(a)) * 150); g.way((f[0] - q[0] * 30, f[2] - q[2] * 30), (f[0] + q[0] * 60, f[2] + q[2] * 60), *([(m[0], m[2]), (0, 0)] if n != 'marsh' else [(np.sin(np.radians(a)) * 440, np.cos(np.radians(a)) * 440), (np.sin(np.radians(a + (30 if a < 200 else -30))) * 480, np.cos(np.radians(a + (30 if a < 200 else -30))) * 480)]))
    if n == 'marsh': g.ways[:2] = [[(x, z, w) for x, z, w in l if np.hypot(x, z - 90) > 470] for l in g.ways[:2]]; g.way(*[(np.sin(np.radians(a)) * 505, 60 + np.cos(np.radians(a)) * 480) for a in range(62, 322, 20)])
    put = lambda b, r, a, t, nm, y=None, room=40: (lambda x, z: (g.pads.append((x, z, room)), P.append((b, x, z, t, nm, y))))(np.sin(np.radians(a)) * r, np.cos(np.radians(a)) * r); P = []
    if n == 'village': put(Y.well(), 60, 20, 20, 'well', room=80); put(Y.signpost(), 330, 42, 200, 'sign'); put(Y.stall(), 330, 100, -80, 'stall', room=95); put(Y.stall(('#24405c', '#c8b080'), 'fruit'), 400, 330, 150, 'stall2', room=95); [put(Y.lamppost(), r, a, t, f'lamp{j}') for j, (r, a, t) in enumerate(((250, 170, 60), (330, 235, 120), (560, 70, 30)))]
    if n == 'forest': put(N.shrooms(3, 1.5), 260, 185, 0, 'ring'); put(Y.signpost(), 330, 42, 200, 'sign'); put(N.shrooms(9, 1.2, ('#241204', '#6e4014', '#b4782c', '#dcac58', '#f4e0a8')), 380, 100, 0, 'ring2')
    if n == 'marsh': [put(N.lilies(j), 120 + 60 * (j % 3), 60 * j, 0, f'lily{j}', -14, 0) for j in range(6)]; [put(N.reeds(j), 395 + 14 * (j % 2), 28 * j + 8, 0, f'reeds{j}', -34, 0) for j in range(12)]; put(Y.jetty(230), 380, 78, -102, 'jetty', -14 + 2, 0); put(Y.signpost(), 700, 48, 200, 'sign'); put(Y.lamppost(), 505, 185, 90, 'lamp')
    if n == 'mountain': [put(N.stones(j, 150 + 14 * (j % 3)), 175, a, a, f'stone{j}', room=30) for j, a in enumerate((20, 100, 215, 320))]; put(Y.signpost(), 390, 42, 200, 'sign'); put(Y.lamppost(), 330, 200, 90, 'lamp'); put(Y.lamppost(), 380, 130, 0, 'lamp2')
    if n == 'desert': put(Y.stall(('#7a2a22', '#c8b080')), 330, 100, -80, 'stall', room=95); put(Y.signpost(), 330, 55, 200, 'sign'); [put(N.palm(j, 1.), 0, 0, 40 * j * 3, f'palm{j}', room=0) for j in range(0)]; put(Y.well(), 100, 250, 20, 'well', room=80)
    g.make(); [s.put(b, (x, (float(g.at(x, z)) - 1) if y is None else y, z), t, nm) for b, x, z, t, nm, y in P]
    if n == 'village': g.scatter([lambda q: N.oak(q, .95)], 9, 1, 520, 1080, 70, 210); g.scatter([N.bush], 10, 2, 300, 900, 40, 80); g.scatter([lambda q: N.rocks(q, .6)], 6, 3, 300, 950, 40, 90)
    if n == 'forest': g.scatter([lambda q: N.oak(q, 1.25, ('#08140c', '#14301a', '#285028', '#46742e', '#7ca048'))], 11, 1, 560, 1100, 60, 230); g.scatter([N.fern, lambda q: N.fern(q, 1.4), N.bush], 26, 2, 180, 950, 30, 60); g.scatter([lambda q: N.shrooms(q, .9), lambda q: N.rocks(q, .7, 'dark')], 10, 3, 250, 950, 40, 80)
    if n == 'marsh': g.scatter([N.dead, lambda q: N.dead(q, 1.2, 'grey')], 10, 1, 480, 1050, 50, 200); g.scatter([N.reeds, lambda q: N.fern(q, 1.2)], 18, 2, 420, 950, 25, 60); g.scatter([lambda q: N.rocks(q, .6, 'dark'), lambda q: N.shrooms(q, .8, ('#1a1024', '#40284e', '#6c4a80', '#a07eb0', '#d8c0dc'))], 8, 3, 450, 950, 35, 80)
    if n == 'mountain': g.scatter([lambda q: N.pine(q, .95, snow=.8), lambda q: N.pine(q, .7, snow=.95), lambda q: N.pine(q, 1.15, snow=.65)], 20, 1, 420, 1120, 60, 150); g.scatter([lambda q: N.rocks(q, .9, 'cold')], 9, 2, 320, 950, 40, 110)
    if n == 'desert': [s.put(N.palm(j, 1.1), (x, float(g.at(x, z)) - 4, z), t, f'palm{j}') for j, (a, r, t) in enumerate(((20, 200, 40), (95, 205, 150), (170, 190, 250), (250, 205, 330), (310, 215, 20))) for x, z in ((330 + np.sin(np.radians(a)) * r, 330 + np.cos(np.radians(a)) * r),)]; g.scatter([N.cactus, lambda q: N.cactus(q, .7), lambda q: N.cactus(q, .5)], 14, 1, 300, 950, 50, 110); g.scatter([lambda q: N.rocks(q, .9, 'warm'), lambda q: N.rocks(q, 1.5, 'warm')], 9, 2, 350, 1000, 50, 130)
    s.write(OUT, K['like'], spawn=dict(at=[0, float(g.at(0, 190)) + 1, 190], facing=0), lights=n in ('marsh', 'forest'), time_passes=False, **({'music': K['music']} if 'music' in K else {}))
def large(n, on, back):
    """the four that came later: a town, a gorge full of water, a graveyard, a black swamp"""
    from buildings.lands import Land, np, Site, vec
    from buildings.designs import nature as N, yard as Y, city as C, falls as F, graveyard as G, mire as M
    sc = lambda a, r: (np.sin(np.radians(a)) * r, np.cos(np.radians(a)) * r); BLACK = dict(pal=('#020302', '#060a08', '#0e1610', '#1f2d1e', '#4c6a48')); SEA = dict(pal=('#0a3044', '#165468', '#2f8094', '#6cbcc0', '#d0f4f0')); GREY = ('#0c100a', '#22281a', '#3c432c', '#5e6440', '#8c8c60')
    K = dict(city=dict(like='kakariko_village', music='hyrule_castle', weather=dict(moss=.16, green=.3, grime=.45), sun=(.45, .85, .55)), falls=dict(like='zoras_river', music='zoras_domain', weather=dict(moss=.34, green=.35, damp=.7), sun=(.35, .9, .45), light=dict(sun_col=(.84, .87, .82), sky_col=(.54, .72, .80), bounce=(.24, .38, .40))),
             graveyard=dict(like='graveyard', weather=dict(moss=.30, green=.7, damp=.9, grime=.8), sun=(-.6, .55, .55), light=dict(sun_col=(.70, .74, .70), sky_col=(.48, .56, .60), bounce=(.20, .22, .22))), mire=dict(like='graveyard', weather=dict(moss=.36, green=.8, damp=1., grime=.9), sun=(.6, .5, .5), light=dict(sun_col=(.70, .72, .50), sky_col=(.42, .48, .42), bounce=(.18, .20, .14))))[n]
    L = dict(city=dict(R=1290., n=40, look=dict(base='grass', second='meadow', way='cobble', much=.35), hills=(170, 260), waves=8, ga=36), falls=dict(R=1040., n=42, look=dict(base='grass', second='gravel', way='sand', stone='sea', much=.45, water=SEA), pond=(0, 90, 370, -14), hills=(520, 720), waves=9, steep=(-10, 200), cliff=4.6, dens=1.05, ga=36),
             graveyard=dict(look=dict(base='litter', second='grass', way='dirt', stone='tomb', much=.55), hills=(200, 330), waves=20, ga=58), mire=dict(look=dict(base='soil', second='moss', way='dirt', steep='soil', stone='coal', much=.40, water=BLACK, tone=(.50, .52, .47, .55)), pond=(0, 90, 370, -14), hills=(150, 260), waves=12, ga=48))[n]; ga = L.pop('ga'); wet = 'pond' in L
    s = Site(n, K['sun'], None, K['weather'], light=K.get('light', {})); g = Land(s, seed=40 + len(n), gaps=dict(on=(ga, f'{on}.back'), back=(-ga, f'{back}.on')), **L); P = []
    for h, d, r, a, room in HOUSES[n]:
        x, z = sc(a, r); s.put(make(d).low() if n == 'city' else make(d), (x, 0, z), a + 180, h); g.pad(x, z, room); f = s.spawns[h]['at']; q = vec(-np.sin(np.radians(a)), 0, -np.cos(np.radians(a))); t = min(a % 360, 360 - a % 360); w = a if a <= 180 else a - 360
        g.way((f[0] - q[0] * 20, f[2] - q[2] * 20), (f[0] + q[0] * 60, f[2] + q[2] * 60), *([sc(a, 505), sc(a + (24 if w < 0 or a == 180 else -24) * -1, 500)] if wet else [sc(a, 200), (0, 0)]))
    if wet: g.ways[:2] = [[(x, z, w) for x, z, w in l if np.hypot(x, z - 90) > 480] for l in g.ways[:2]]; g.way(*[(lambda x, z: (x, 60 + z))(*sc(a, 510)) for a in range(ga - 6, 360 - ga + 8, 18)])
    put = lambda b, r, a, t, nm, y=None, room=40: (lambda x, z: (g.pads.append((x, z, room)), P.append((b, x, z, t, nm, y))))(*sc(a, r))
    if n == 'city':
        [g.ways.append([(np.sin(t) * r, np.cos(t) * r, 42.) for t in np.linspace(0, 2 * np.pi, 25)]) for r in (60, 135, 210)]; put(C.fountain(), 0, 0, 0, 'fountain', room=260); put(C.knight(), 330, 146, 146 + 180, 'knight', room=70); put(C.knight(), 330, 214, 214 + 180, 'knight2', room=70); [put(Y.lamppost(), 255, a, a + 90, f'lamp{a}', room=20) for a in (25, 70, 115, 160, 205, 250, 295, 340)]
        [put(Y.stall(c, k), 390, a, a + 180, f'stall{j}', room=95) for j, (a, c, k) in enumerate(((44 + 22, ('#24405c', '#c8b080'), 'fruit'), (-66, ('#7a2a22', '#c8b080'), 'pots')))]; [put(C.topiary(j), r, a, a + t, f'hedge{j}', room=60) for j, (a, r, t) in enumerate(((84, 440, 90), (112, 440, 90), (248, 520, 90), (276, 520, 90), (166, 360, 0), (194, 360, 0)))]; [put(C.citywall(), 1175, a, a, f'wall{a}', room=200) for a in (22, -22, 50, -50)]
    if n == 'falls':
        [put(N.lilies(j), 130 + 60 * (j % 3), 55 * j, 0, f'lily{j}', -14, 0) for j in range(6)]; [put(F.pearllamp(), 575, a, 0, f'lamp{a}', room=16) for a in (64, 100, 130, 160, 200, 228, 262, 296)]
        [put(F.corals(j, 1.2), r, a, 0, f'coral{j}', None, 0) for j, (a, r) in enumerate(((56, 720), (98, 760), (132, 760), (154, 620), (206, 620), (230, 800), (262, 780), (300, 640)))]; [put(F.shells(j, 1.2), r, a, a + 180, f'shells{j}', None, 0) for j, (a, r) in enumerate(((66, 600), (146, 700), (214, 720), (308, 620)))]; put(Y.jetty(230), 385, 60, -120, 'jetty', -12, 0)
    if n == 'graveyard':
        for j, a in enumerate((ga, -ga)): x, z = sc(a, 640); put(G.irongate(), 640, a, a, f'gate{j}', room=90); u = vec(np.cos(np.radians(a)), 0, -np.sin(np.radians(a))); [P.append((G.ironfence(2), x + u[0] * e * 216, z + u[2] * e * 216, a, f'fence{j}{e}', None)) for e in (-1, 1)]
        for j, (a, r, k) in enumerate(((216, 350, 3), (232, 300, 3), (222, 460, 4), (142, 340, 3), (128, 300, 2), (136, 450, 4), (306, 330, 3), (318, 420, 3), (26, 330, 3), (42, 400, 2))): put(G.graves(j + 1, k), r, a, a + 180 + (j * 37) % 20 - 10, f'graves{j}', room=80)
        put(G.angel(), 250, 200, 20, 'angel'); put(G.angel(), 250, 160, -20, 'angel2'); put(G.angel(), 60, 300, 90, 'angel3', room=60); put(G.coffins(), 430, -14, 40, 'coffins', room=60); [put(Y.lamppost(), r, a, a, f'lamp{j}', room=20) for j, (r, a) in enumerate(((330, 185), (400, 273), (400, 89), (300, 8)))]; put(M.gibbet(), 520, 300, 100, 'gibbet')
    if n == 'mire':
        put(M.ribs(1, 6, 1.25), 640, 204 + 4, 118, 'ribs', None, 0); [put(M.eyestalks(j, 1. + .3 * (j % 2)), r, a, a + 180, f'eyes{j}', None, 20) for j, (a, r) in enumerate(((60, 640), (92, 600), (142, 640), (196, 620), (258, 620), (290, 660)))]; [put(M.eggs(j), r, a, 0, f'eggs{j}', None, 20) for j, (a, r) in enumerate(((218, 720), (262, 760), (246, 560)))]; put(M.gibbet(), 610, 72, 200, 'gibbet'); put(M.gibbet(), 620, 276, 60, 'gibbet2')
        [put(M.deadroots(j, 1.5), 90 + 70 * (j % 3), 72 * j, 0, f'roots{j}', -40, 0) for j in range(5)]; [put(N.reeds(j), 405 + 14 * (j % 2), 32 * j + 8, 0, f'reeds{j}', -34, 0) for j in range(11)]; [put(Y.lamppost(), 570, a, a, f'lamp{a}', room=16) for a in (70, 180, 280)]
    g.make(); [s.put(b, (x, (float(g.at(x, z)) - 1) if y is None else y, z), t, nm) for b, x, z, t, nm, y in P]
    if n == 'falls':      # rivers come down the cliffs, close to the rock
        for j, (a, w) in enumerate(((151, 120), (212, 150), (262, 90), (98, 100), (20, 90))):
            q = np.radians(a); R0 = next(r for r in range(860, 1200, 5) if float(g.at(*sc(a, r))) > 26) - 14; R1 = R0 + 230; b = F.Build(60 + j); f = lambda u, v, W, e, q=q, R0=R0, R1=R1: (lambda r, x: (lambda X, Z: np.stack([X, g.at(X, Z), Z], -1) + [-np.sin(q) * e, e * .4 + 2, -np.cos(q) * e])(np.sin(q) * r + np.cos(q) * x, np.cos(q) * r - np.sin(q) * x))(R1 + (R0 - R1) * v, (.5 - u) * W * (1 + .25 * v))
            [b.patch(lambda u, v, W=W, e=e, f=f: f(u, v, W, e), (W, 800), 'fall', 5, 16, flow=(0, sp), wear=0) for W, e, sp in ((w, 13, -9), (w * .55, 19, -14))]; F.blob(b, (0, 0, 0), .01, 'pearl') if 0 else None; x, z = sc(a, R0 - 26); y = float(g.at(x, z)); b.disc((x, y + 5, z), (0, 1, 0), w * .72, ('water', SEA), sides=14, wear=0); [F.blob(b, (x + np.sin(t) * w * .72, y + 2, z + np.cos(t) * w * .72), F.np.random.default_rng(j * 20 + i).uniform(9, 19), F.ROCK, .75, 8, 5) for i, t in enumerate(np.linspace(0, 6.283, 13)[:-1])]; s.put(b, (0, 0, 0), 0, f'river{j}')
    if n == 'city': g.scatter([lambda q: N.oak(q, .9)], 9, 1, 420, 1400, 60, 240); g.scatter([N.bush], 10, 2, 400, 1250, 40, 90)
    if n == 'falls': g.scatter([lambda q: N.rocks(q, .9, 'sea'), lambda q: N.fern(q, 1.2), lambda q: F.corals(q, .9), lambda q: N.rocks(q, 1.4, 'sea')], 18, 1, 460, 1000, 40, 90); g.scatter([N.reeds], 8, 2, 440, 900, 25, 70)
    if n == 'graveyard': g.scatter([N.dead, lambda q: N.dead(q, 1.2, 'grey')], 10, 1, 320, 1050, 60, 220); g.scatter([lambda q: N.rocks(q, .6, 'tomb'), lambda q: N.shrooms(q, .8, ('#1a1024', '#40284e', '#6c4a80', '#a07eb0', '#d8c0dc')), lambda q: G.graves(q, 1)], 14, 2, 280, 900, 40, 90)
    if n == 'mire': g.scatter([lambda q: N.dead(q, 1.3, 'bog'), lambda q: M.deadroots(q, 1.2)], 14, 1, 480, 1080, 50, 170); g.scatter([lambda q: N.shrooms(q, 1.1, ('#1a1024', '#40284e', '#6c4a80', '#a07eb0', '#d8c0dc')), lambda q: N.rocks(q, .7, 'coal'), M.eggs], 14, 2, 440, 980, 30, 80)
    s.write(OUT, K['like'], spawn=dict(at=[0, float(g.at(0, 700 if wet else 330)) + 1, 700 if wet else 330], facing=0), lights=n in ('falls', 'graveyard', 'mire'), time_passes=False, **({'music': K['music']} if 'music' in K else {}))
if __name__ == '__main__':
    if len(sys.argv) == 2: n = sys.argv[1]; inside(n) if n in INSIDE else outside(n)
    else:
        from concurrent.futures import ThreadPoolExecutor
        names = sys.argv[1:] or RING + list(INSIDE); os.makedirs(OUT, exist_ok=True); json.dump(dict(format=1, name='Buildings', start=dict(place='village', link='child')), open(os.path.join(OUT, 'project.json'), 'w'), indent=1)
        def go(n): r = subprocess.run([sys.executable, __file__, n], capture_output=True, text=True, env={**os.environ, 'NUMBA_NUM_THREADS': str(max(2, (os.cpu_count() or 8) // 3))}); print(r.stdout.strip() if not r.returncode else f'{n} failed:\n' + r.stderr[-2500:], flush=True); return r.returncode
        with ThreadPoolExecutor(3) as ex: sys.exit(max(ex.map(go, names)))
