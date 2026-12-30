"""The Shoal's hall: the 17 river people of workshop/creatures (designs/shoals.py) in one room, all of them to talk to. They fight in the menagerie's weir. python workshop/make.py shoal"""
from build import *
import build, mats
from creatures import creatures
for k, v in dict(F=[(0, 0, 0, 1), (0, 1, .9, 1), (0, .5, .7, .5)], X=[(0, 1, .9, 0), (.9, 1, 0, 0)], Q=[(.45, 1, 0, .5), (0, .5, .45, 0), (.45, 0, .9, .5), (.9, .5, .45, 1), (.5, .35, 1, -.05)]).items(): mats.FONT.setdefault(k, v)
PLACES = ('hall',)
WHO = (('meridian', 'QUEEN MERIDIAN'), ('sterling', 'PRINCE STERLING'), ('nacre', 'LADY NACRE'), ('sounding', 'OLD SOUNDING'), ('minnow', 'MINNOW'), ('oarlock', 'OARLOCK'), ('dredge', 'DREDGE'), ('bloat', 'AUNTIE BLOAT'),
       ('quaver', 'QUAVER'), ('balm', 'SISTER BALM'), ('gar', 'GAR'), ('mantle', 'MANTLE'), ('thermidor', 'SIR THERMIDOR'), ('mallet', 'MALLET'), ('filament', 'FILAMENT'), ('lamplighter', 'THE LAMPLIGHTER'))      # left, right, left, right as one walks in; the Undertow is at the end
W, H, STEP, OFF = 360, 270, 270, 150; ROWS = len(WHO) // 2; LONG = 160 + ROWS * STEP + 420; DAY = (.86, .95, 1.); END = LONG - 190      # OFF: how far they stand from the wall, so that one gets round behind them
def text(side, at, mid, y, s, size): half = (len(s) * 1.15 - .35) * size / 2; wmark('hall', side, at, ('text', mid - half if side in ('-x', 'z') else mid + half, y, s, size))
room('hall', amb=(.15, .19, .22), damp=.25, grime=.15, mold=.08, crack=.3, gain=1.1, dens=.4, seed=31)
hall('hall', -W, W, 0, H, 0, LONG, 'blackstone', 'flags', 'blackstone')
for i in range(ROWS + 1):
    for s in (-1, 1): z = 140 + i * STEP; box('hall', f'rib{i}{s}', 'stonebig', s * W, 0, z - 13, s * (W - 36), H, z + 13)
SPOTS = [(id_, name, -1 if i % 2 == 0 else 1, 140 + STEP * (i // 2 + .5)) for i, (id_, name) in enumerate(WHO)]
for id_, name, s, z in SPOTS: text('-x' if s < 0 else 'x', s * W, z, 158, name, min(17., 215 / (len(name) * 1.15))); lamp(s * (W - OFF - 60), H - 40, z, DAY, 210, 1.1, 14)
text('z', LONG, 0, 212, 'THE UNDERTOW', 24.); lamp(0, H - 30, END - 90, DAY, 300, 1.3, 20); lamp(0, 140, 60, DAY, 170, .8, 12)
def write():
    os.makedirs(os.path.join(HOME, 'scripts'), exist_ok=True); begin(); things = []; th, fig = maker(things); c = creatures(*[s[0] for s in SPOTS], 'undertow')
    stand = lambda id_, at, facing: c(things, id_, at, facing, friend=True)
    for id_, _, s, z in SPOTS: stand(id_, (s * (W - OFF), 0, z), 270 if s < 0 else 90); th('light_' + id_, 'lights/lamp', (s * (W - OFF - 150), 85, z), color='#e6f0f4', reach=360)
    stand('undertow', (0, 0, END), 0); th('light_undertow', 'lights/lamp', (0, 130, END - 220), color='#dcebf2', reach=520)
    spawns = dict(start=dict(at=P3(0, 0, 120), facing=180, room=0), undertow=dict(at=P3(0, 0, END - 260), facing=180, room=0), **{i: dict(at=P3(s * 40, 0, z), facing=fa(270 if s > 0 else 90), room=0) for i, _, s, z in SPOTS})
    json.dump(dict(like='zoras_domain', light='inside_ganons_castle', sky=False, spawns=spawns, things=things), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1)
    json.dump(dict(format=1, name='The Shoal', start=dict(place='hall', link='adult', time='12:00', hearts=12, has=['master_sword', 'hylian_shield'])), open(os.path.join(WORLD, 'project.json'), 'w'), indent=1)
build.PLACE = Place(write=write, start=(0, 0, 120))
