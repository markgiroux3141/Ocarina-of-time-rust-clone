"""python workshop/objects/world.py [PLACE...]: out/worlds/objects, the storehouse. A walled yard with what stands out of doors, and doors round it to a hall
for each group of objects and to five furnished rooms. Left out: all of them, three at a time"""
import json, os, subprocess, sys
sys.path[:0] = [os.path.dirname(os.path.dirname(os.path.abspath(__file__)))]
OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), 'out', 'worlds', os.environ.get('OBJECTS_WORLD', 'objects'))
from objects.sheet import SHEET, GROUPS
HALLS = [g for g in GROUPS if g != 'yard']; ROOMS = dict(kitchen='A kitchen', study='A study', den='A den in the forest', tide='A room under the lake', crypt='A crypt')
# who stands where in the furnished rooms: name x z turn [height]
FURNITURE = dict(
kitchen='''stove -150 -128 0|sink -84 -140 0|dresser -14 -142 0|oven 96 -100 0|kitchentable -10 0 0|strawchair -34 34 180|strawchair 12 35 176|strawchair -10 -32 0|churn 180 -20 -90|sacks 172 34 -70|barrel_ 178 82 0|crate_ 140 118 14|hooks -120 154 180 66|wallshelf -196 70 90 60|lowcase -188 70 90|buckets -110 -90 30|basket 120 8 20|rockingchair -120 40 120|cradle -76 72 60|paperlamps -10 0 0 138|block 178 -66 -90''',
study='''bookcase -160 -148 0|bookcase -88 -148 0|scrollrack 124 -148 0|alchemy 188 -92 -90|tapestry 24 -158 0 112|desk 24 -96 180|highchair 24 -126 0|globe -40 -70 0|orrery 120 -60 0|telescope 160 40 -140|lectern 80 20 -30|armchair -130 -40 90|pouffe -84 -34 10|longclock -186 30 90|candelabra -178 -80 90|teatable -110 20 0|crystalball -110 20 0 27|curios 186 100 -90|chess -60 96 150|stool3 -34 104 0|stool3 -90 90 0|landscape -196 96 90 76|bust 108 134 180|chandelier_ 0 20 0 146''',
den='''stumptable 0 -10 0|capseat -66 10 60|capseat 62 20 -60|logseat 0 62 180|leafbed -128 -92 40|rootchest 128 -104 -40|caplamp -60 -140 0|caplamp 66 -142 60|bigplant 168 -20 -90|snapper -164 20 90|lutestand 150 60 -110|hammock 0 -110 0|basket 96 100 0|fireflies 0 -10 0 27|vase 0 0 0 -999|bedroll -110 100 120|paperlamps 0 40 0 134''',
tide='''shelltable 0 0 0|shellchair -56 4 90|shellchair 56 4 -90|shellbed -130 -96 30|pearlchest 132 -104 -30|harp 30 -124 0|mirror -30 -136 0|jellylamp -80 60 0 140|jellylamp 84 40 0 140|jellylamp 0 -80 0 144|fishbarrel 168 40 -90|harbour -150 70 90|crystallamp 76 -138 0|telescope 118 96 -140|casket 0 0 0 -999''',
crypt='''ritual 0 0 0|altar 0 -132 0|idol -92 -126 26|gargoyle 92 -130 -26|sarcophagus -150 -30 90|coffinbed 152 -24 -90|greentorch -45 -193 13 74|greentorch 45 -193 -13 74|toothchest -138 72 120|bonepile 140 76 -110|skullcandle 0 -132 0 42|hands 92 108 20|deathbell -80 120 150|irontorch 88 -60 0|irontorch -88 -60 0''')
def site(n, **k):
    from buildings.site import Site
    s = Site(n, inside=True, sun=None, amb=k.pop('amb', (.27, .24, .21)), weather=dict(green=0, damp=k.pop('damp', .2)), **k); return s
def out(s, b, door, name): s.put(b, name='door', to=f'yard.{name}')
def hall(g):
    """what there is of one kind, along two walls, with room to walk between"""
    import numpy as np
    from buildings.parts import lantern
    from buildings.rooms import Build
    from objects.roster import make
    from objects.studio import bounds, where
    L = [n for n, k in SHEET.items() if k['group'] == g]; B = {n: make(n) for n in L}; Z = {n: bounds(B[n]) for n in L}; w = lambda n: Z[n][1][0] - Z[n][0][0]; gap = 46.; hang = [n for n in L if where(B[n]) == 'ceiling']; L = [n for n in L if n not in hang]
    rows, len_ = ([], []), [60., 60.]
    for n in sorted(L, key=lambda n: -w(n)): i = int(len_[1] < len_[0]); rows[i].append(n); len_[i] += w(n) + gap
    for r in rows: r.sort(key=lambda n: SHEET[n]['n'])
    D = max(max(len_) / 2, 170.); W, H = 140., 152.; dark = g == 'dark'
    skin = dict(dark=('rubble', dict(pal='tomb', size=(30, 18, 30))), work=('rubble', dict(pal='warm', size=(30, 18, 30)))).get(g, ('plaster', dict(bare=.02))); wood = 'rot' if dark else 'dark'
    s = site(g, amb=(.15, .16, .18) if dark else (.23, .205, .18)); b = Build(900 + len(g)); q = dict(solid='wall_nograb'); hole = ((W - 30, 0, 60, 100),); P = [(-W, -D), (W, -D), (W, D), (-W, D)]
    for i in range(4): b.wall(P[i], P[(i + 1) % 4], 0, H, skin, hole if i == 2 else (), **q)
    b.flat((-W, 0, -D), (2 * W, 0, 0), (0, 0, 2 * D), 'slabfloor' if dark or g == 'work' else 'planks', solid='stone' if dark or g == 'work' else 'wood', **(dict(pal='tomb' if dark else 'warm') if dark or g == 'work' else dict(along='u', wide=16., pal='oak'))); b.flat((-W, H, D), (2 * W, 0, 0), (0, 0, -2 * D), 'planks', along='v', wide=17., pal=wood, **q)
    for z in np.linspace(-D, D, max(3, int(D / 80)) + 2)[1:-1]: b.beam((-W, H - 6, z), (W, H - 6, z), 11, 13, ends=(0, 0), pal=wood)
    for x in (-W, W): b.beam((x, 6, -D), (x, 6, D), 4, 12, (0, 1, 0), pal=wood, ends=(0, 0)); b.beam((x, 100, -D), (x, 100, D), 3, 4, (0, 1, 0), pal=wood, ends=(0, 0))
    n = max(2, round(2 * D / 230)); [lantern(b, (0, H - 12, -D + 2 * D * (i + .5) / n), 14, 1.1, '#b8e0a0' if dark else '#ffc070', 300, .62) for i in range(n)]; dark or b.flat((-34, .8, -D + 40), (68, 0, 0), (0, 0, 2 * D - 80), 'rug', dens=1.2, wear=.4)
    b.frame((0, 0, D), 180); [b.beam((e * 34, 104, 1), (e * 34, 0, 1), 9, 7, (0, 0, 1), pal=wood) for e in (-1, 1)]; b.beam((-42, 106, 1), (42, 106, 1), 8, 11, (0, 1, 0), pal=wood); b.frame(); b.doorway((0, 0, D), 180)
    at = []
    for i, r in enumerate(rows):
        e = 1 if i else -1; space = 2 * D - 60 - sum(w(n) for n in r); z = -D + 30 + space / (len(r) + 1)
        for n in r:
            lo, hi = Z[n]; on = where(B[n]); mid = z - lo[0] if e < 0 else z + hi[0]; z += w(n) + space / (len(r) + 1)      # turned towards the middle, its left is at the far end or the near one
            mid = z - space / (len(r) + 1) - hi[0] if e > 0 else z - space / (len(r) + 1) + lo[0]
            y = 0. if on == 'floor' else 29. if on == 'table' else (0. if n in ('shackled', 'cocoon', 'hauntedglass') else max(12 - lo[1], 62 - (lo[1] + hi[1]) / 2)); x = W - 1 if on == 'wall' else W - 14 + lo[2] if on != 'table' else W - 34
            if on == 'table': b.frame((e * x, 0, mid), -90 * e); t = max(w(n), 24) + 12; [b.beam((f * (t / 2 - 4), 26, h * 11), (f * (t / 2 - 4), 0, h * 11), 4, pal='dark') for f in (-1, 1) for h in (-1, 1)]; b.beam((-t / 2, 27.2, 0), (t / 2, 27.2, 0), 30, 3.6, (0, 1, 0), ('planks', dict(pal='dark', wide=8.))); b.box(-t / 2, 0, -15, t / 2, 29, 15, 'wood'); b.frame()
            at.append((n, (e * x, y, mid), -90. * e))
    b.r = np.random.default_rng(3); s.put(b, name='door', to=f'yard.{g}')
    for i, n in enumerate(hang): at.append((n, (0, H - 12, -D + 2 * D * (i + 1) / (len(hang) + 1)), 0))
    for n, p, t in at: s.put(B[n], p, t, n)
    if g == 'lights': s.lamps = [(p, c * .5, r, t) for p, c, r, t in s.lamps]
    s.write(OUT, 'kakariko_village', light='links_house', sky=False, time_passes=False, lights=True, music='graveyard' if dark else 'kakariko_village')
def room(n):
    """one that's lived in"""
    import numpy as np
    from buildings.rooms import Build, square, round_, daylight, carpet, vec
    from objects.roster import make
    b = Build(950 + len(n)); s = site(n, amb=dict(crypt=(.13, .15, .16), tide=(.22, .30, .33), den=(.22, .25, .18)).get(n, (.24, .21, .18)), damp=.9 if n in ('tide', 'crypt') else .2)
    if n == 'kitchen': square(b, 204, 156, 150); daylight(b, (-203, 58, -30), 90); daylight(b, (203, 58, 10), -90); carpet(b, -100, 60, 120, 90, 8)
    if n == 'study': square(b, 204, 160, 158, wood='dark', fk=dict(pal='dark')); daylight(b, (203, 58, 10), -90); carpet(b, 24, -70, 190, 130); carpet(b, -100, 10, 130, 100, 4, ('#24405c', '#7a2a22', '#8c7040', '#c8b080'))
    if n == 'den': round_(b, 196, 150, 'bark', dome=([(200, 148), (150, 176), (70, 196), (.5, 204)], 'bark'), rough=lambda P: 0 * P[..., 0]); carpet(b, 0, 10, 130, 130, 20, ('#2c4a24', '#4c3418', '#6c8038', '#b8b060'))
    if n == 'tide': round_(b, 196, 150, ('rock', dict(pal='sea')), ('slabfloor', dict(pal='sea')), dome=([(200, 148), (150, 180), (70, 204), (.5, 212)], ('rock', dict(pal='sea'))), wood='bleached')
    if n == 'crypt': round_(b, 200, 150, ('ashlar', dict(pal='tomb', row=20., wide=38.)), ('slabfloor', dict(pal='tomb')), dome=([(204, 148), (160, 184), (80, 212), (.5, 222)], ('ashlar', dict(pal='tomb', row=20., wide=38.))), wood='rot')
    s.put(b, name='door', to=f'yard.{n}'); seen = {}
    for l in FURNITURE[n].split('|'):
        k, x, z, t, *y = l.split(); y = float(y[0]) if y else 0.
        if y < -900: continue
        seen[k] = seen.get(k, 0) + 1; s.put(make(k), (float(x), y, float(z)), float(t), k + (str(seen[k]) if seen[k] > 1 else ''))
    k = dict(crypt=.55).get(n, 1.); s.lamps = [(p, c * k, r, t) for p, c, r, t in s.lamps]
    s.write(OUT, 'kakariko_village', light='links_house', sky=False, time_passes=False, lights=True, music=dict(den='kokiri_forest', tide='zoras_domain', crypt='graveyard').get(n, 'kakariko_village'))
# out of doors: name x z turn
YARD = '''campfire -40 60 0|logseat -40 128 180|ridgetent -190 90 60|choppingblock 60 130 0|flowerarch 0 -210 0|sundial 0 -330 0|parkbench -110 -330 90|parkbench 110 -330 -90|flowerbed -150 -200 0|birdbath 150 -200 0|cabbages -430 -330 0|scarecrow -520 -250 60|barrow -350 -230 130|beehives -640 -360 40|pumpkins -640 -120 60|haystack -600 130 90|cart -440 110 60|haybale -610 290 40|coop -440 330 150|trough -320 300 100|kennel -210 330 170|washing 330 -330 -20|waterpump 480 -250 -60|letterbox 60 380 0|noticeboard 220 330 200|milestone -80 400 20|dummy 300 40 -90|targets 460 60 -90|weathervane 190 150 0|rowboat 560 300 40|dryingrack 420 340 150|harbour 640 160 -90|footbridge 620 -60 0'''
def yard():
    import numpy as np
    from buildings.site import Site, bearing, yaw
    from buildings.parts import vec
    from buildings.rooms import Build
    from objects.kit import Chart
    from objects.roster import make
    from buildings.designs import nature as N
    W, D, H = 800., 540., 150.; s = Site('yard', sun=(.42, .82, .52), weather=dict(moss=.25, green=.4)); b = Build(990); S = ('rubble', dict(pal='warm', size=(34, 22, 34))); doors = {}; ALL = HALLS + list(ROOMS)
    side = [(ALL[:5], (-W, -D), (W, -D)), (ALL[5:7], (W, -D), (W, D)), (ALL[7:12], (W, D), (-W, D)), (ALL[12:], (-W, D), (-W, -D))]
    for names, a, c in side:
        a, c = vec(a[0], 0, a[1]), vec(c[0], 0, c[1]); L = np.linalg.norm(c - a); t = (c - a) / L; inn = np.cross(t, vec(0, 1, 0)); X = [(i + .5) * L / len(names) for i in range(len(names))]; b.wall((a[0], a[2]), (c[0], c[2]), 0, H, S, tuple((x - 30, 0, 60, 100) for x in X), solid='wall_nograb'); up = H + 5; b.beam(tuple(a + [0, up, 0]), tuple(c + [0, up, 0]), 26, 10, (0, 1, 0), 'slabstone', pal='warm', end='slabstone')
        for x, n in zip(X, names): p = a + t * x; doors[n] = (p, float(np.degrees(np.arctan2(inn[0], inn[2]))))
    b.flat((-W, 0, -D), (2 * W, 0, 0), (0, 0, 2 * D), 'black', solid='ground', draw=False); P = 74.
    for x0, z0, x1, z1 in ((-W, -D, W, -D + P), (-W, D - P, W, D), (-W, -D + P, -W + P, D - P), (W - P, -D + P, W, D - P)): b.flat((x0, .4, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), 'slabfloor', pal='warm')
    b.add(Chart(lambda u, v: np.stack([(u - .5) * 2 * (W - P + 4), 0 * u + .1, (v - .5) * 2 * (D - P + 4)], -1), (2 * W - 2 * P, 2 * D - 2 * P), 'grass_', np.linspace(0, 1, 14), np.linspace(0, 1, 9), wear=0)); 
    for n, (p, t) in doors.items(): b.frame(tuple(p), t); [b.beam((e * 34, 104, 1), (e * 34, 0, 1), 9, 7, (0, 0, 1), pal='dark') for e in (-1, 1)]; b.beam((-42, 106, 1), (42, 106, 1), 8, 11, (0, 1, 0), pal='dark'); b.frame()
    s.put(b, name='walls')
    for n, (p, t) in doors.items():
        d = Build(1); d.doorway((0, 0, 0), 0); s.put(d, tuple(p), t, n, inside=n)
        for k in s.things: 
            if k['id'] == n + '_door': k['settings']['leads_to'] = n + '.door'
        M = yaw(t); s.things.append(dict(id=n + '_sign', prefab='signs/square', at=(M @ vec(56, 0, 24) + p).round(1).tolist(), facing=bearing(M @ vec(0, 0, 1)), settings=dict(says=(GROUPS | ROOMS)[n])))
    seen = {}
    for l in YARD.split('|'): k, x, z, t = l.split(); seen[k] = seen.get(k, 0) + 1; s.put(make(k), (float(x), 0, float(z)), float(t), k + (str(seen[k]) if seen[k] > 1 else ''))
    s.put(make('windowbox'), (-W + 1, 60, 80), 90, 'windowbox')
    [s.put(N.oak(j + 2, .9), (x, -1, z), 40 * j, f'oak{j}') for j, (x, z) in enumerate(((-300, 0), (300, -160), (640, -330)))]
    s.write(OUT, 'kakariko_village', spawn=dict(at=[0, 0, 250], facing=0), lights=False, time_passes=False)
def one(n): yard() if n == 'yard' else room(n) if n in ROOMS else hall(n)
if __name__ == '__main__':
    if len(sys.argv) == 2: one(sys.argv[1])
    else:
        from concurrent.futures import ThreadPoolExecutor
        names = sys.argv[1:] or ['yard'] + HALLS + list(ROOMS); os.makedirs(OUT, exist_ok=True); json.dump(dict(format=1, name='Objects', start=dict(place='yard', link='child')), open(os.path.join(OUT, 'project.json'), 'w'), indent=1)
        def go(n): r = subprocess.run([sys.executable, __file__, n], capture_output=True, text=True, env={**os.environ, 'NUMBA_NUM_THREADS': str(max(2, (os.cpu_count() or 8) // 3))}); print(r.stdout.strip() if not r.returncode else f'{n} failed:\n' + r.stderr[-1500:], flush=True); return r.returncode
        with ThreadPoolExecutor(3) as ex: sys.exit(max(ex.map(go, names)))
