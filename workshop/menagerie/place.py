"""The menagerie: everything in workshop/creatures that's kept, each in a niche with its name over it, the bosses in halls of their own.
The people talk. The others look on until they're struck; after that they're as they would be in a dungeon."""
from build import *
import build, mats
from creatures import creatures
for k, v in dict(F=[(0, 0, 0, 1), (0, 1, .9, 1), (0, .5, .7, .5)], J=[(.8, 1, .8, .2), (.8, .2, .4, 0), (.4, 0, 0, .25)], X=[(0, 1, .9, 0), (.9, 1, 0, 0)],
                 Q=[(.45, 1, 0, .5), (0, .5, .45, 0), (.45, 0, .9, .5), (.9, .5, .45, 1), (.5, .35, 1, -.05)]).items(): mats.FONT.setdefault(k, v)
PLACES = ('parlour', 'kitchen', 'kennel', 'pantry', 'dark', 'congregation', 'bottomless', 'saint', 'voxhumana', 'gormag')
ROOMS = dict(
    parlour=('THE PARLOUR', 'damask', 'boards', 'boards', ('usher', 'nanny', 'halves', 'delver', 'confessor', 'mender', 'twins', 'borrow')),
    kitchen=('THE KITCHEN', 'tile', 'tilefloor', 'plaster', ('pardoned', 'ada', 'larder', 'bram', 'warden', 'kindly', 'scantle')),
    kennel=('THE KENNEL', 'stone', 'flags', 'boards', ('hexhair', 'backbend', 'trailjaw', 'swellsack', 'file', 'rackwheel', 'gibbet')),
    pantry=('THE PANTRY', 'plaster', 'flags', 'boards', ('eyesore', 'mawk', 'quarterer', 'slough', 'rind', 'clapper', 'ribgape')),
    dark=('THE DARK END', 'blackstone', 'slab', 'blackstone', ('almost', 'lullaby', 'nobody', 'knot', 'listen', 'grin', 'veil', 'tallowick', 'quintle')))
HALLS = dict(congregation=('blackstone', 'slab'), bottomless=('stone', 'flags'), saint=('skulls', 'bonefloor'), voxhumana=('damask', 'boards'), gormag=('stonebig', 'slab'))
NAMES = dict(usher='THE USHER', nanny='NANNY CROOK', halves='TAM AND TAM', delver='DELVER MOSS', confessor='THE CONFESSOR', mender='GOODY MEND', twins='PIM AND PELL', borrow='MISTER BORROW', pardoned='THE PARDONED', ada='DRIPPING ADA', larder='COOK LARDER', bram='OLD BRAM', warden='KEYHOLE KATE', kindly='THE KINDLY HAND', scantle='SCANTLE',
    hexhair='HAIRLAP', backbend='BRIDGEBACK', trailjaw='TRAILJAW', swellsack='SWELLSACK', file='THE FILE', rackwheel='RACKWHEEL', gibbet='GIBBETER', eyesore='EYESORE', mawk='MAWK', quarterer='THE QUARTERER', slough='SLOUGH', rind='RIND', clapper='CLAPPER', ribgape='RIBGAPE', almost='ALMOST', lullaby='MOTHER LULLABY', nobody='NOBODY', knot='KNOT', listen='HEYLISTEN', grin='THE GRIN', veil='THE LONG VEIL', tallowick='TALLOWICK', quintle='QUINTLE',
    congregation='THE CONGREGATION', bottomless='OLD BOTTOMLESS', saint='SAINT HOLLOW', voxhumana='VOX HUMANA', gormag='GORMAG')
NEXT = PLACES[(PLACES.index(PART) + 1) % len(PLACES)]; WARM = (1., .72, .42); COLD = (.55, .64, .9); spots = []; LIT = []      # who's there; the light on them, and on Link
def text(r, side, at, mid, y, s, size):
    """middled; on the wall to the right as one walks in, it runs the other way"""
    half = (len(s) * 1.15 - .35) * size / 2; wmark(r, side, at, ('text', mid - half if side in ('-x', 'z') else mid + half, y, s, size))
if PART in ROOMS:
    title, wall, floor, ceil, who = ROOMS[PART]; W, H, STEP = 250, 210, 260; n = (len(who) + 1) // 2; LONG = 150 + n * STEP
    room('hall', amb=(.12, .115, .125), damp=.4, grime=.6, mold=.25, crack=.6, blood=.2, gain=1.05, seed=PLACES.index(PART) + 11)
    hall('hall', -W, W, 0, H, 0, LONG, wall, floor, ceil, holes=[('z', -46, 46, 0, 112)])
    text('hall', 'z', LONG, 0, 150, NEXT.upper(), 14.)
    for i in range(n + 1):
        z = 110 + i * STEP
        for s in (-1, 1): box('hall', f'rib{i}{s}', 'stonebig', s * W, 0, z - 13, s * (W - 74), H, z + 13); candle(s * (W - 84), 0, z, 1.5)
        box('hall', f'beam{i}', 'boards', -W, H - 26, z - 11, W, H, z + 11)
    for i, id_ in enumerate(who):
        s = -1 if i % 2 == 0 else 1; z = 110 + STEP * (i // 2 + .5); spots.append((id_, (s * (W - 92), 0, z), 270 if s < 0 else 90)); text('hall', '-x' if s < 0 else 'x', s * W, z, 168, NAMES[id_], min(12., 205 / (len(NAMES[id_]) * 1.15)))
        lamp(s * (W - 130), 150, z, WARM, 150, 1.05, 10); LIT.append((s * (W - 165), 105, z, '#ffc890', 300))
    lamp(0, 120, 40, COLD, 120, .7, 10)
else:
    wall, floor = HALLS[PART]; W, H, LONG = 430, 380, 980
    room('hall', amb=(.10, .10, .115), damp=.5, grime=.6, mold=.2, crack=.8, blood=.3, gain=1.15, dens=.4, seed=PLACES.index(PART) + 11)
    hall('hall', -W, W, 0, H, 0, LONG, wall, floor, 'boards', holes=[('z', -46, 46, 0, 112)])
    text('hall', 'z', LONG, 0, 230, NAMES[PART], 34.); text('hall', 'z', LONG, 0, 136, NEXT.upper(), 10.); spots.append((PART, (0, 0, 640), 0))
    for z in (180, 490, 800):
        for s in (-1, 1): box('hall', f'pil{z}{s}', 'stonebig', s * W, 0, z - 34, s * (W - 60), H, z + 34); candle(s * (W - 76), 0, z, 2.2); lamp(s * (W - 110), 130, z, WARM, 210, 1.3, 14)
    lamp(0, 330, 640, COLD, 300, 1.2, 30); LIT += [(0, 250, 430, '#ffd0a0', 620), (-300, 160, 640, '#c08050', 420), (300, 160, 640, '#c08050', 420), (0, 120, 160, '#806050', 400)]
room('way', amb=(.09, .09, .10), damp=.5, grime=.7, seed=9)
hall('way', -46, 46, 0, 112, LONG + T_, LONG + 170, 'stone', 'flags', 'boards', holes=[('-z', -46, 46, 0, 112)]); candle(34, 0, LONG + 60, 1.3)
def static(): return {'burning': [m for x, y, z, s, lit in CANDLES for m in move(candle_(s), (x, y, z))]}
def write():
    os.makedirs(os.path.join(HOME, 'scripts'), exist_ok=True); begin(); things = []; th, fig = maker(things); c = creatures(*[s[0] for s in spots])
    for id_, at, facing in spots: c(things, id_, at, facing, values={} if c.known[id_]['prefab'] == 'scripted/figure' else dict(calm=True))
    for i, (x, y, z, col, reach) in enumerate(LIT): th(f'light_{i}', 'lights/lamp', (x, y, z), color=col, reach=reach)
    th('on', 'exits/box', (0, 0, LONG + 130), to=NEXT + '.start', size=[92, 112, 60])
    json.dump(dict(like='shadow_temple', light='inside_ganons_castle', music='bottom_of_the_well' if PART in ROOMS else 'none', spawns=dict(start=dict(at=P3(0, 0, 40), facing=180, room=0), **{s[0]: dict(at=P3(s[1][0] * .25, 0, s[1][2] - (90 if PART in ROOMS else 330)), facing=180, room=0) for s in spots}), things=things), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1)
    if PART == PLACES[0]: json.dump(dict(format=1, name='The menagerie', start=dict(place=PLACES[0], link='adult', time='12:00', hearts=12, has=['master_sword', 'hylian_shield', 'bow', 'bomb_bag_20', 'lens_of_truth'])), open(os.path.join(WORLD, 'project.json'), 'w'), indent=1)
build.PLACE = Place(static=static, write=write, start=(0, 0, 40))
