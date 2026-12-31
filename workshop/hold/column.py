"""Inside the column of the Winding: one tower, five halls on top of each other round one shaft of fire, and stairs along its wall from each to the next. H4 in BACKLOG.md.
Here is where everything is, what Link walks on and bumps into, and who's there; halls.py paints it, with a file for each hall. It uses the Winding's own axes, floors and
doors: whoever goes in at a gate stands behind that gate. python workshop/make.py hold column (GREY=1: only this, plain)"""
from build import *
from where import SHOP
import winding as W
HOLE, RIM = 170., 192.                           # the shaft of fire in the middle, and the parapet round it
WALL, SLAB, KERB = 34., 30., 44.                 # how thick the column's wall is, a floor, and how high a parapet stands
FOOT = -40.                                      # the lowest floor
STEPS, FULL = 28, .30                            # how many steps from a hall to the next; how much of the stairs stands on the floor, before they're carried
at = W.at
def level(i): return W.level(i) if i else FOOT
def inner(i): return W.RC[i] - WALL              # a hall's radius
HIGH = {0: 370., 1: 450., 2: 450., 3: 450., 4: 450.}
STAIRS = {0: 257., 1: 150., 2: 138., 3: 100.}    # where each floor's stairs up begin; they climb with the bearings, and end far from where the next begin
def stair(i):
    """from, to (bearings), its inner and outer radius"""
    r1 = inner(i + 1) - 4; r0 = r1 - W.STAIR; return STAIRS[i], STAIRS[i] + W.arc((r0 + r1) / 2, 700. if i == 0 else W.RUN), r0, r1
def rise(i): return level(i + 1) - level(i)
def slope(i):
    """how high the stairs are at a bearing"""
    b0, b1, *_ = stair(i); return lambda b: level(i) + rise(i) * (np.asarray(b, float) - b0) / (b1 - b0)
def full(i): b0, b1, *_ = stair(i); return b0 + (b1 - b0) * FULL
def hole(i):
    """what's left out of floor i for the stairs from below: from, to, inner radius"""
    _, b1, r0, r1 = stair(i - 1); return b1 - np.degrees(420 / ((r0 + r1) / 2)), b1, r0
def build():
    """what's solid. The painter adds the furniture's"""
    g = W.Grey(); S = 'wall_nograb'
    for i in range(5):
        y, R, H = level(i), inner(i), HIGH[i]; g.wall(R, 0, 360, y, y + H + 40 * (i == 4), 'house', S, True, n=48)
        if i:
            b0, b1, r0 = hole(i); g.floor(HOLE, r0, 0, 360, y, 'floor', n=48); g.floor(r0, R + 2, b1 - 360, b0, y, 'floor', n=42)
            g.floor(HOLE, r0, 0, 360, y - SLAB, 'house', S, True, n=48); g.floor(r0, inner(i - 1), b1 - 360, b0, y - SLAB, 'house', S, True, n=42); g.floor(R - 2, inner(i - 1), b0, b1, y - SLAB, 'house', S, True, n=8); g.wall(R, b0, b1, y - SLAB, y, 'house', S, True, n=8)
            g.wall(r0, b0, b1, y - SLAB, y, 'step', S, False, n=8); [g.wall(r0 + d, b0, b1 - 1.2, y, y + 54, 'iron', S, d < 0, n=8) for d in (-8, 2)]          # the hole, and the rail round it
            g.quad(at(r0, b0, y - SLAB), at(R, b0, y - SLAB), at(R, b0, y), at(r0, b0, y), at(1, b0 + 1) - at(1, b0), 'step', S)
            for d in (-.9, .2): g.quad(at(r0 - 8, b0 + d, y), at(R, b0 + d, y), at(R, b0 + d, y + 54), at(r0 - 8, b0 + d, y + 54), at(1, b0 + d) - at(1, b0 - d), 'iron', S)
            g.wall(HOLE, 0, 360, y - SLAB, y + KERB, 'step', S, True, n=24); g.wall(RIM, 0, 360, y, y + KERB, 'step', S, False, n=48); g.floor(HOLE, RIM, 0, 360, y + KERB, 'step', 'stone', n=48)
        if i < 4:
            b0, b1, r0, r1 = stair(i); bs = full(i); up = rise(i); part = (bs - b0) / (b1 - b0); g.floor(r0, r1 + 6, b0, b1, y, 'step', 'stone', n=24, fall=up)
            for d, inw in ((-2, True), (10, False)): g.wall(r0 + d, b0, b1, y - SLAB, y + 52, 'iron', S, inw, n=24, fall=up, foot=up)
            g.wall(r1, b0, b1, y - 4, y + KERB, 'step', S, True, n=24, fall=up, foot=up); g.wall(r0 - 2, b0, bs, y, y + 6, 'house', S, True, n=8, fall=up * part); g.quad(at(r0 - 2, b0 - .1, y), at(r0 + 10, b0 - .1, y), at(r0 + 10, b0 - .1, y + 52), at(r0 - 2, b0 - .1, y + 52), at(1, b0 - 1) - at(1, b0), 'iron', S)
            g.quad(at(r1, b0, y), at(R, b0, y), at(R, b0, y + KERB), at(r1, b0, y + KERB), at(1, b0 - 1) - at(1, b0), 'step', S); g.floor(r1, R, b0, b1, y + KERB, 'step', 'stone', n=24, fall=up)
            g.floor(r0 - 2, R, bs, b1, y + up * part - SLAB, 'house', S, True, n=16, fall=up * (1 - part)); t = y + up * part - SLAB; g.quad(at(r0 - 2, bs, y), at(R, bs, y), at(R, bs, t), at(r0 - 2, bs, t), at(1, bs + 1) - at(1, bs), 'house', S)
        else: g.floor(HOLE - 20, R, 0, 360, y + 420, 'black', S, True, n=24)
    g.floor(HOLE - 4, inner(0), 0, 360, FOOT, 'floor', n=48); g.floor(.01, HOLE + 2, 0, 360, level(1) - 100, 'lava', 'void', n=24); return g
# ---------------------------------------------------------------- who's there
# (who, hall, r, bearing, facing: from the middle outwards 0, towards it 180, along the bearings 90; what they say; how large; settings of their own)
FOLK = [
    ('slice', 0, 352, 60, 180, ("In goes the coal.\n\nThat's all of it. That's the job.",)), ('slice', 0, 352, 180, 180, ("The other one never stops talking.", "He says it to me, too.")), ('grit', 0, 470, 32, 250, ("Down here nobody asks.\n\nThat's the good part.",)), ('snuff', 0, 330, 100, 30, ("I sweep it up. They drop it.\n\nWe're a team.",)),
    ('goad', 0, 500, 232, 200, ("That gate? That's the Takings.\nOre comes up. Nobody goes down.\n\nNot in those shoes.", "Shut means shut.\n\nIt'll open when it's your turn to dig.")), ('hobnail', 0, 556, 186, 60, ("I guard the gate.\n\nIt weighs more than the hall.\nBut I guard it.",)),
    ('scarp', 1, 454, 52, 180, ("What'll it be?\n\nWe've got broth, and we've got\nyesterday's broth.",), 1., dict(script='seller', reach=150, values=dict(ask="Broth, twenty-five Rupees.\nIt's been on the fire since the\nlast king.", price=25, drops='recovery_heart', many=5, sold="Mind the bits.\n\nThe bits are the good part.", poor="You've got nothing. I can hear\nit not jingling."))),
    ('haul', 1, 352, 33, 0, ("It's been a long day.\n\nThey're all the same length.\nI've checked.",)), ('hobnail', 1, 352, 72, 0, ("Sit down. Not there.\n\nNot there either.",)), ('quarry', 1, 336, 200, 270, ("I'm not drunk.\n\nThe floor's round.",)), ('clinker', 1, 348, 288, 90, ("That's my stool.\n\nThey're all my stool. I'm\ndeciding.",)), ('pebble', 1, 520, 112, 250, ("I'm turning the spit!\n\nIt isn't turning. But I'm here.",)), ('lamellar', 1, 300, 332, 220, ("I bet him my helmet I could hit\nthe middle.\n\nNice helmet, isn't it. Was.",)),
    ('dunt', 2, 402, 316, 180, ("This is the big fire.\n\nStand closer. It likes company.", "You want a sword? That's not a\nsword. That's a splinter.")), ('sledge', 2, 420, 45, 180, ("Hot. Hit. Cold. Again.",)), ('sledge', 2, 424, 270, 180, ("Sixty helmets by morning.\n\nI've done the holes.",)), ('clinker', 2, 470, 105, 180, ("Who let a wet thing in here?",)), ('puff', 2, 392, 343, 230, ("Hhhhh.\n\n...Hhhhh.",)), ('tong', 2, 300, 68, 300, ("Don't touch the red ones.\n\nDon't touch the grey ones. They\nwere red a minute ago.",)),
    ('lamellar', 3, 406, 278.5, 180, ("Helmets. All of them have had\none owner.\n\nBriefly.",), 1., dict(reach=150)), ('dunt', 3, 406, 303.5, 180, ("Knives, hooks, axes.\n\nFor grown people. You couldn't\nlift the price.",), 1., dict(reach=150)),
    ('lode', 3, 406, 328.5, 180, ("Stones. Round ones.\n\nI find them. I look at them.\nThen I sell them.",), 1., dict(script='seller', reach=150, values=dict(ask="Thirty round ones for your\nlittle string thing. Forty\nRupees.", price=40, gives='deku_seeds_30', sold="Don't throw them at anybody here.\n\nThey'll only throw them back.", poor="That isn't forty.\n\nI read stones, not wishes."))),
    ('clinker', 3, 406, 353.5, 180, ("Lost things. Found things.\n\nThey're the same things.",), 1., dict(script='seller', reach=150, values=dict(ask="A wooden shield. A soft one like\nyou left it. In a hurry.\nEighty Rupees.", price=80, gives='deku_shield', unless='has deku_shield', got="You've got one on your back.\n\nLose that one first. People do.", sold="It burns, by the way.\n\nThat's how I know he was\nin a hurry.", poor="Eighty. I'm not giving it away.\n\nHe did, but I'm not."))),
    ('pebble', 3, 406, 18.5, 180, ("This is MY shop!",), 1.2, dict(script='seller', reach=150, values=dict(ask="It's a rock. It's called Bernard.\nFive Rupees!", price=5, once=True, sold="Oh. You really paid.\n\nHe wants to stay here, though.\nYou can visit him.", had="Bernard's fine.\n\nHe says hello. He's yours, you\nknow. He just lives here.", poor="You haven't got five?\n\nBernard's sad now."))),
    ('scarp', 3, 406, 43.5, 180, ("Nuts. They go bang.\n\nWe crack coal with them. You'd\nlose a hand.",), 1., dict(script='seller', reach=150, values=dict(ask="Five of them, thirty Rupees.\nThe hand's your own business.", price=30, gives='deku_nuts_5', sold="Not in here!\n\nOUTSIDE.", poor="Thirty.\n\nCount again. Use your fingers.\nYou've got the small kind."))),
    ('haul', 3, 326, 261, 60, ("I came for a hook.\n\nHe says I've already got hands.",)), ('grit', 3, 236, 5, 60, ("I'm saving up for Bernard.",)),
    ('gateplate', 4, 300, 292, 270, ("You're holding that sword wrong.\n\nGive it here. No?",)), ('hobnail', 4, 318, 20, 140, ("Touch anything and I'll touch you.",)), ('lamellar', 4, 330, 118, 200, ("We count these every night.\n\nNobody's ever told us how many\nthere should be.",))]
def people(c):
    sys.path[:0] = [os.path.join(SHOP, 'creatures', d) for d in ('craft', 'designs')]          # a folk.py lies in other folders too
    import place; from hold_folk import HITS, FRAMES
    T, late = [], np.random.default_rng(4)
    for n, (who, i, r, b, d, says, *more) in enumerate(FOLK):
        k, own = (more + [1., {}][len(more):]); v = dict(says=list(says)); st = {}; q = [round(float(x), 1) for x in at(r, b, level(i) + (30 if who == 'pebble' and r == 406 else 16 if r in (406, 454) else 1))]; d = round((b + d) % 360, 1)
        if who in place.WORK and 'script' not in own: snd, does, ahead, high, size = place.WORK[who]; v.update(watches=None, hits=list(HITS.get(who, ())), long=FRAMES[who], sound=snd, late=round(float(late.uniform(0, 3)), 2), fixed=who in place.FIXED or None, heard=420); st['script'] = 'work'; does and v.update(does=does, ahead=ahead, high=high, size=size)
        v.update(own.get('values', {})); st.update({x: y for x, y in own.items() if x != 'values'}); c(T, who, (0, 0, 0), d, scale=k, name=f'{who}_{n}', friend='friend' in c.known[who], values=v, **st); T[-1]['at'] = q
    return T
TURNING = os.path.join(KEEP, 'column_turning.json')
def shape():
    """what's seen, from halls.py, and what Link walks on, from here"""
    to = os.path.join(WORLD, 'places', PART, 'model')
    if os.environ.get('GREY'): import sketch; g = build(); sketch.save(to, PART, g, (300, level(1) + 4, 0), lambda P, N, L: L.at(P, N, 26) + .1, sun=(.1, 1., .05), sun_col=(0, 0, 0), sky_col=(.5, .5, .54), bounce=(.6, .5, .42)); return
    import halls, place; from land import Level
    s = halls.whole(); s.paint(); o = Level(to); s.pack(o, [i for i, c in enumerate(s.charts) if not c[3].startswith('model:')]); s.flows(o); W.solids(o, s.grey)
    for P, f in s.boxes:
        for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): q = P[a]; n = np.cross(q[1] - q[0], q[2] - q[0]); q = q if n @ (q.mean(0) - P.mean(0)) > 0 else q[::-1]; o.add('boxes', q, [[0, 1, 2], [0, 2, 3]], solid=f)
    T = place.doors(s, of='column_'); [t.update(id='door_' + t['id'].split('column_')[-1]) for t in T if t['id'].startswith('door_')]; json.dump(T, open(TURNING, 'w')); o.save(PART, (300, level(1) + 4, 0), scene='spot00', theme='kokiri')
    print('  solid points', len(o.points), 'drawn triangles', sum(len(x) for q in o.objs.values() if q.get('render', True) for x in q['tris']), flush=True)
def write():
    begin(); r1 = lambda p: [round(float(v), 1) for v in p]; sp = {}; T = json.load(open(TURNING)) if os.path.exists(TURNING) else []
    for n, (i, b) in W.gates().items(): f = W.frame(inner(i), b, level(i)); sp[n] = dict(at=r1(f(0, 4, 74)), facing=round((b + 180) % 360, 1), walks_in=True)
    for i in range(4): b0, b1, r0, rr = stair(i); m = (r0 + rr) / 2; sp[f'stairs{i}'] = dict(at=r1(at(m, b0 - np.degrees(80 / m), level(i) + 4)), facing=round((b0 + 84) % 360, 1)); sp[f'top{i}'] = dict(at=r1(at(m, b1 + np.degrees(70 / m), level(i + 1) + 4)), facing=round((b1 + 100) % 360, 1))
    sp['takings'] = dict(at=r1(at(480, 205, level(0) + 4)), facing=25); sp['start'] = sp['d1a']; import halls; T += people(__import__('creatures').creatures(*sorted({f[0] for f in FOLK})))
    T += [dict(id=f'fire_sound_{i}', prefab='sounds/here', at=r1((0, level(i) + 40, 0)), settings=dict(what='lava_large')) for i in (0, 2)] + [dict(id=f'embers_{i}', prefab='air/embers', at=[0, level(i), 0], settings=dict(count=60, reach=320)) for i in (0, 2)] + [dict(id='hum', prefab='sounds/everywhere', at=[0, 0, 0], settings=dict(what='deep_hum'))]
    T += [dict(id='box', prefab='chests/big', at=r1(at(*halls.CHEST[:2], level(4) + 1)), facing=round((halls.CHEST[1] + 180) % 360, 1), settings=dict(holds='heart_piece'))]
    json.dump(dict(like='death_mountain_trail', music='fire_temple', time_passes=False, haze='#2a0e08', spawns=sp, things=T), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1)
