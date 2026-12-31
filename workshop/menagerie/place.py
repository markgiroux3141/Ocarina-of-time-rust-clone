"""The menagerie: everything in workshop/creatures that's kept, each in a niche with its name over it, the bosses in halls of their own.
The people talk. The others look on until they're struck; after that they're as they would be in a dungeon."""
from build import *
import build, mats
from creatures import creatures
for k, v in dict(F=[(0, 0, 0, 1), (0, 1, .9, 1), (0, .5, .7, .5)], J=[(.8, 1, .8, .2), (.8, .2, .4, 0), (.4, 0, 0, .25)], X=[(0, 1, .9, 0), (.9, 1, 0, 0)],
                 Q=[(.45, 1, 0, .5), (0, .5, .45, 0), (.45, 0, .9, .5), (.9, .5, .45, 1), (.5, .35, 1, -.05)]).items(): mats.FONT.setdefault(k, v)
PLACES = ('parlour', 'kitchen', 'kennel', 'pantry', 'dark', 'congregation', 'bottomless', 'saint', 'voxhumana', 'gormag',
          'canteen', 'works', 'heath', 'shore', 'kiln', 'babel', 'gristmill',
          'tall', 'wide', 'underking',
          'forge', 'hold', 'armoury', 'overburden', 'gang', 'yard', 'gantry', 'bedrock',
          'court', 'landing', 'weir', 'undertow')
ROOMS = dict(
    parlour=('THE PARLOUR', 'damask', 'boards', 'boards', ('usher', 'nanny', 'halves', 'delver', 'confessor', 'mender', 'twins', 'borrow')),
    kitchen=('THE KITCHEN', 'tile', 'tilefloor', 'plaster', ('pardoned', 'ada', 'larder', 'bram', 'warden', 'kindly', 'scantle')),
    kennel=('THE KENNEL', 'stone', 'flags', 'boards', ('hexhair', 'backbend', 'trailjaw', 'swellsack', 'file', 'rackwheel', 'gibbet')),
    pantry=('THE PANTRY', 'plaster', 'flags', 'boards', ('eyesore', 'mawk', 'quarterer', 'slough', 'rind', 'clapper', 'ribgape')),
    dark=('THE DARK END', 'blackstone', 'slab', 'blackstone', ('almost', 'lullaby', 'nobody', 'knot', 'listen', 'grin', 'veil', 'tallowick', 'quintle')),
    canteen=('THE CANTEEN', 'tile', 'flags', 'boards', ('plumb', 'gauze', 'retort', 'vellum', 'pobble', 'wager', 'nails')),
    works=('THE WORKS', 'stone', 'slab', 'boards', ('comber', 'gaffer', 'jangle', 'lathe', 'mewler', 'redkite', 'uncle', 'ampoule')),
    heath=('THE HEATH', 'plaster', 'flags', 'boards', ('burr', 'hollowhart', 'chirr', 'dromedread', 'scoria', 'bellowsback')),
    shore=('THE SHORE', 'stone', 'flags', 'boards', ('brine', 'oilskin', 'coldsnap', 'ringbell', 'cradle')),
    tall=('THE TALL ROOM', 'stonebig', 'slab', 'boards', ('overlong', 'hayward', 'wick', 'marabou', 'gallowsback')),
    wide=('THE WIDE ROOM', 'tile', 'flags', 'boards', ('wartlord', 'conger', 'paddock', 'poppet', 'littletom')),
    forge=('THE FORGE', 'stonebig', 'slab', 'boards', ('dunt', 'clinker', 'haul', 'cairn', 'lode', 'pebble')),
    hold=('THE HOLD', 'stonebig', 'slab', 'boards', ('hobnail', 'scarp', 'halfmend', 'ram', 'portcullis')),
    armoury=('THE ARMOURY', 'stone', 'flags', 'boards', ('quarry', 'lamellar', 'gateplate', 'parade')),
    gang=('THE GANG', 'stonebig', 'slab', 'boards', ('sledge', 'tong', 'tamp', 'windlass', 'goad', 'rove')),
    yard=('THE YARD', 'stone', 'flags', 'boards', ('slice', 'puff', 'chip', 'grit', 'lintel', 'snuff')),
    court=('THE COURT', 'blackstone', 'flags', 'blackstone', ('meridian', 'sterling', 'nacre', 'sounding', 'minnow')),
    landing=('THE LANDING', 'stone', 'flags', 'boards', ('oarlock', 'dredge', 'bloat', 'quaver', 'balm')),
    weir=('THE WEIR', 'blackstone', 'flags', 'blackstone', ('gar', 'sterling', 'mantle', 'thermidor', 'mallet', 'filament', 'lamplighter')))
FRIENDS = {'armoury', 'court'}      # rooms where those who could fight only talk
LARGE = {'tall', 'wide', 'forge', 'hold', 'armoury', 'gang', 'yard', 'court', 'landing', 'weir'}      # rooms for those who don't fit under the other ceilings
HALLS = dict(congregation=('blackstone', 'slab'), bottomless=('stone', 'flags'), saint=('skulls', 'bonefloor'), voxhumana=('damask', 'boards'), gormag=('stonebig', 'slab'),
    kiln=('stone', 'slab'), babel=('tile', 'flags'), gristmill=('plaster', 'boards'), underking=('stonebig', 'slab'), overburden=('blackstone', 'slab'), gantry=('stonebig', 'flags'), bedrock=('blackstone', 'slab'), undertow=('stone', 'flags'))
NAMES = dict(usher='THE USHER', nanny='NANNY CROOK', halves='TAM AND TAM', delver='DELVER MOSS', confessor='THE CONFESSOR', mender='GOODY MEND', twins='PIM AND PELL', borrow='MISTER BORROW', pardoned='THE PARDONED', ada='DRIPPING ADA', larder='COOK LARDER', bram='OLD BRAM', warden='KEYHOLE KATE', kindly='THE KINDLY HAND', scantle='SCANTLE',
    hexhair='HAIRLAP', backbend='BRIDGEBACK', trailjaw='TRAILJAW', swellsack='SWELLSACK', file='THE FILE', rackwheel='RACKWHEEL', gibbet='GIBBETER', eyesore='EYESORE', mawk='MAWK', quarterer='THE QUARTERER', slough='SLOUGH', rind='RIND', clapper='CLAPPER', ribgape='RIBGAPE', almost='ALMOST', lullaby='MOTHER LULLABY', nobody='NOBODY', knot='KNOT', listen='HEYLISTEN', grin='THE GRIN', veil='THE LONG VEIL', tallowick='TALLOWICK', quintle='QUINTLE',
    congregation='THE CONGREGATION', bottomless='OLD BOTTOMLESS', saint='SAINT HOLLOW', voxhumana='VOX HUMANA', gormag='GORMAG',
    plumb='PLUMB', gauze='SISTER GAUZE', retort='OLD RETORT', vellum='AUNT VELLUM', pobble='POBBLE', wager='ITCH AND MITE', nails='THE LAST ONE UP', comber='COMBER', gaffer='THE GAFFER', jangle='JANGLE', lathe='DOCTOR LATHE', mewler='MEWLER', redkite='REDKITE', uncle='UNCLE', ampoule='AMPOULE',
    burr='BURR', hollowhart='HOLLOWHART', chirr='BROTHER CHIRR', dromedread='DROMEDREAD', scoria='GRANNY SCORIA', bellowsback='BELLOWSBACK', brine='OLD BRINE', oilskin='OILSKIN', coldsnap='COLDSNAP', ringbell='RINGBELL', cradle='THE CRADLE',
    kiln='THE KILN MOTHER', babel='THE MANAGEMENT', gristmill='THE WIDOW MILL',
    overlong='OVERLONG', hayward='HAYWARD', wick='WICK', marabou='THE UNDERTAKER', gallowsback='GALLOWSBACK', wartlord='THE WARTLORD', conger='CONGER', paddock='OLD PADDOCK', poppet='POPPET', littletom='LITTLE TOM', underking='THE KING UNDERNEATH',
    dunt='DUNT', clinker='CLINKER', haul='HAUL', cairn='CAIRN', lode='LODE', pebble='PEBBLE', hobnail='HOBNAIL', scarp='SCARP', halfmend='HALFMEND', ram='THE RAM', portcullis='PORTCULLIS', quarry='THE QUARRYMAN', lamellar='THE LINESMAN', gateplate='THE GATE GUARD', parade='THE MOURNER', overburden='THE OVERBURDEN', sledge='SLEDGE', tong='TONG', tamp='TAMP', windlass='WINDLASS', goad='GOAD', rove='ROVE', slice='SLICE', puff='PUFF', chip='CHIP', grit='GRIT', lintel='LINTEL', snuff='SNUFF', gantry='GANTRY', bedrock='BEDROCK',
    meridian='QUEEN MERIDIAN', sterling='PRINCE STERLING', nacre='LADY NACRE', sounding='OLD SOUNDING', minnow='MINNOW', oarlock='OARLOCK', dredge='DREDGE', bloat='AUNTIE BLOAT', quaver='QUAVER', balm='SISTER BALM', gar='GAR', mantle='MANTLE', thermidor='SIR THERMIDOR', mallet='MALLET', filament='FILAMENT', lamplighter='THE LAMPLIGHTER', undertow='THE UNDERTOW')
SCALE = dict(bedrock=.42, comber=1.3, uncle=1.25, vellum=1.2, pobble=1.2, burr=1.2, wager=1.5, mewler=1.4, retort=1.25, coldsnap=1.3, scoria=1.2, gristmill=1.15)      # some are small beside the others
NEXT = PLACES[(PLACES.index(PART) + 1) % len(PLACES)]; WARM = (1., .72, .42); COLD = (.55, .64, .9); spots = []; LIT = []      # who's there; the light on them, and on Link
def text(r, side, at, mid, y, s, size):
    """middled; on the wall to the right as one walks in, it runs the other way"""
    half = (len(s) * 1.15 - .35) * size / 2; wmark(r, side, at, ('text', mid - half if side in ('-x', 'z') else mid + half, y, s, size))
if PART in ROOMS:
    title, wall, floor, ceil, who = ROOMS[PART]; W, H, STEP = (350, 290, 380) if PART in LARGE else (250, 210, 260); BACK = 132 if PART in LARGE else 92; n = (len(who) + 1) // 2; LONG = 150 + n * STEP
    room('hall', amb=(.12, .115, .125), damp=.4, grime=.6, mold=.25, crack=.6, blood=.2, gain=1.05, seed=PLACES.index(PART) + 11)
    hall('hall', -W, W, 0, H, 0, LONG, wall, floor, ceil, holes=[('z', -46, 46, 0, 112)])
    text('hall', 'z', LONG, 0, 150, NEXT.upper(), 14.)
    for i in range(n + 1):
        z = 110 + i * STEP
        for s in (-1, 1): box('hall', f'rib{i}{s}', 'stonebig', s * W, 0, z - 13, s * (W - 74), H, z + 13); candle(s * (W - 84), 0, z, 1.5)
        box('hall', f'beam{i}', 'boards', -W, H - 26, z - 11, W, H, z + 11)
    for i, id_ in enumerate(who):
        s = -1 if i % 2 == 0 else 1; z = 110 + STEP * (i // 2 + .5); spots.append((id_, (s * (W - BACK), 0, z), 270 if s < 0 else 90)); text('hall', '-x' if s < 0 else 'x', s * W, z, H - 42, NAMES[id_], min(12. if H < 250 else 17., 205 * STEP / 260 / (len(NAMES[id_]) * 1.15)))
        lamp(s * (W - BACK - 38), H - 60, z, WARM, 150 * STEP / 260, 1.05, 10); LIT.append((s * (W - BACK * 1.8), H / 2, z, '#c8dcff' if PART in ('shore', 'court', 'landing', 'weir') else '#ffc890', 300 * STEP / 260))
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
    for id_, at, facing in spots: c(things, id_, at, facing, scale=SCALE.get(id_, 1.), friend=PART in FRIENDS, values={} if PART in FRIENDS or c.known[id_]['prefab'] == 'scripted/figure' else dict(calm=True))
    for i, (x, y, z, col, reach) in enumerate(LIT): th(f'light_{i}', 'lights/lamp', (x, y, z), color=col, reach=reach)
    th('on', 'exits/box', (0, 0, LONG + 130), to=NEXT + '.start', size=[92, 112, 60])
    json.dump(dict(like='shadow_temple', light='inside_ganons_castle', music='bottom_of_the_well' if PART in ROOMS else 'none', spawns=dict(start=dict(at=P3(0, 0, 40), facing=180, room=0), **{s[0]: dict(at=P3(s[1][0] * .25, 0, s[1][2] - (90 if PART in ROOMS else 330)), facing=180, room=0) for s in spots}), things=things), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1)
    if PART == PLACES[0]: json.dump(dict(format=1, name='The menagerie', start=dict(place=PLACES[0], link='adult', time='12:00', hearts=12, has=['master_sword', 'hylian_shield', 'bow', 'bomb_bag_20', 'lens_of_truth'])), open(os.path.join(WORLD, 'project.json'), 'w'), indent=1)
build.PLACE = Place(static=static, write=write, start=(0, 0, 40))
