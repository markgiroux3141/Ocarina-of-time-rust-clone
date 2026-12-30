"""Who lives in Spall and what they do all day, what moves there, what's to read and to find: place.json. `python workshop/make.py spall things` writes only this."""
import json, os, sys
import numpy as np
from where import *
from build import begin
from shape import *
from creatures import creatures
import props
sys.path.append(os.path.join(SHOP, 'creatures', 'designs'))
R1 = lambda v: [round(float(x), 1) for x in v]
HITS, LONG = dict(vug=(1.20, 2.70), druse=(.60, 1.0, 1.40), burin=(.62, 1.02, 1.42, 1.82), dunt=(.92, 2.24)), dict(vug=100, druse=84, burin=110, dunt=110)          # creatures/designs/spall_folk.py says the same
def compass(d): return float(np.degrees(np.arctan2(d[0], -(d[2] if len(d) > 2 else d[1])))) % 360          # 0 is north, 90 east; a house's own (shape.py) goes from south
SAYS = dict(
    halfmend=("Halt. State your business.\n\n...You are not a flood.\n\nGood. Go in.", "I keep the door. It was a hundred of us kept the door, once.\n\nThe rest went up to the Hold with the stone. Somebody had to stop here and say halt.", "Underfield? We made that. That is not a valley. That is a hole.\n\nYou are living in the bit we did not want."),
    dunt=("Hold this. No, not with your hands.\n\nSoft people. How do you ever get anything done?", "Picks. They want picks. They hit a stone with it, and then they come back and say: Dunt, it has gone blunt.\n\nOf course it has gone blunt. You hit a STONE with it.", "There is a smith up in your hole. Harl. I hear him at it in the mornings, through the rock.\n\nHe hits it like he is sorry."),
    clinker=("Mind the edge, that is hot. That is hot too.\n\nIt is all hot. I should have started with that.", "This fire came down from the Hold, in my mother. She carried it nineteen days and did not sneeze once.", "They have four hundred forges up there. Four hundred!\n\nI have the one. But I know its name."),
    haul=("From there to there.\n\nThen back.", "Before me it was sledges, and before that it was my grandfather.\n\nHe did the big ones. He is why the road up there is so flat.", "Pebble is mine. The small one in the wheel.\n\nHe thinks he is making it go round. Do not tell him.\n\nHe is, though."),
    pebble=("I am the crane!\n\nWhen I walk that way it goes up. When I walk that way it goes down.\n\nThat is all of it. I have learned it all.", "On Thursday I get my hammer, and then somebody else has to be the crane.\n\nThere is nobody else. I counted.", "Do you know how far I have walked? To the Hold and back. Twice!\n\nI have not seen it, though. It was all wheel."),
    quarry=("It is lunch. It is gravel.\n\nThe brown is better, but Vug has had the brown.", "I am learning. This week I am learning to carry, and next week I am learning what I carried.", "One day I shall go up to the Hold and see it. They say there is a street there with BOTH sides."),
    lode=("Do not tell me your name. It is written under the hill, in a vein of tin.\n\nIt is spelled wrong.", "They all left when the water came, and they told me: Lode, there is nothing more here.\n\nI put my ear on the floor. It was purple, right the way down.", "I live in the first one we found. It would not go through the door.\n\nSo we made it the house."),
    burin=("Do not lean on him. That ear took me forty years.\n\nThat is not the ear. That is where the ear is going to be.", "He was to be a hundred feet high, and stand at the gate of the Hold. They got as far as the chin.\n\nThen the water came, and he died, and they made a new king with new cheeks.", "Nobody is waiting for him. That is the good thing about it.\n\nI can get it right."),
    druse=("Sh. It has an edge. Everything has an edge.\n\nThere.", "I do not dig. Digging is for people with no patience.\n\nI ask it, and then I ask it again a bit to the left.", "It gets on you, the damp. Then it grows.\n\nI used to brush it off. Now I think it suits me."),
    vug=("Stand to one side. No. The other side.\n\nThat side falls down.", "It broke me open, the hill. I looked in, and I thought: well. Look at that.\n\nYou do not know what you have in you until something falls on it.", "You hit it where it is dark. The light is behind."),
    tumble=("Hm hm hm.\n\nOh! You are a soft one. Mind your toes, I have only the two speeds.", "Forty steps in, forty steps out. Then Pebble takes it up the hole, and it goes to the Hold on a goat.\n\nThey put it in the windows there. They have so many windows that they need a goat.", "I was a hundred years in your brook. Round and round. You stop minding what shape you are.\n\nThat is why I got the basket."))
TABLETS = dict(cut="They have cut the hill into steps, and sit on them with wedges and mallets. Behind them is more hill.\n\nUnder it: WE ASKED THE HILL. THE HILL SAID, SOME.",
    haul="A block on a sledge, and forty of them pulling. The road goes up and up, to mountains with a gate in them.\n\nUnder it: ALL OF IT WENT TO THE HOLD. IT TOOK A HUNDRED YEARS. WE WERE NOT TIRED.",
    flood="Water stands in the bottom of the quarry. The stone people walk away up the slope, and carry their tools over their heads.\n\nUnder it: THEN THE HOLE BEGAN TO DRINK.",
    stay="A few of them stand round something small that shines. They have their backs to the road.\n\nUnder it: SOME STOPPED TO LOOK. WE ARE STILL LOOKING.")
def write(sp):
    begin(); T = []; s = __import__('place').site(); on = lambda x, z, y=100., by=200: footing((x, y, z), by)
    def put(id_, fab, at, facing=0, **k): when = k.pop('when', None); T.append(dict(id=id_, prefab=fab, at=R1(at), facing=round(float(facing) % 360, 1), **({'when': when} if when else {}), **({'settings': k} if k else {})))
    # ------------------------------------------------ what moves
    for n, (at, _, m) in s.movers.items():
        if n != 'way_in_lap_fire': put(n, 'scripted/figure', at, 0, model='own/' + n, script=m['script'], scale=1., stands=False, radius=0, height=10, shadow=0, remembered=False, values={**m['values'], **(dict(by='pebble', speed=21) if n == 'hoist_wheel' else {})})
    # ------------------------------------------------ light
    L = [(p, c, r) for p, c, r, q in s.lamps if q]; print(len(L), 'lamps'); assert len(L) <= 32
    for i, (p, c, r) in enumerate(L): put(f'light{i}', 'lights/lamp', p, 0, color='#%02x%02x%02x' % tuple(int(min(1, x) * 255) for x in c), reach=int(max(110, r * 2.4)), **({'flickers': False} if c[2] > c[0] else {}))
    # ------------------------------------------------ who lives there
    c_ = creatures(*SAYS); known = {n: t['settings']['radius'] for n, t in ((n, c_.known[n]) for n in SAYS)}
    def who(n, at, facing, script='tell', values=None, **k): c_(T, n, (-at[0], at[1] + 1, at[2]), facing=facing, values=dict(says=list(SAYS[n]), watches=None if script != 'tell' else 130, **(values or {})), height=min(110., c_.known[n].get('friend', c_.known[n])['settings']['height']), script=script, remembered=False, friend='friend' in c_.known[n], **k)
    works = lambda n, sound, ahead, high, dust=.3: dict(hits=list(HITS[n]), long=LONG[n], sound=sound, ahead=ahead, high=high, dust=dust)
    toward = lambda a, b: compass((b[0] - a[0], b[1] - a[1]))
    who('halfmend', on(-590, 128, 200), toward((-590, 128), (-760, -10)))
    who('dunt', on(36, 408), 2, 'works', works('dunt', 'NA_SE_IT_HAMMER_HIT', None, 0)); who('clinker', on(140, 502), 344)
    who('quarry', on(42, 192), 96); who('lode', to(GEODE, (-22, 0, 28)) * [1, 0, 1] + [0, on(*to(GEODE, (-22, 0, 28))[[0, 2]], 60)[1], 0], 172 - GEODE[3])
    w = np.array([122., 84., -112.]); who('pebble', w - [0, 70., 0], 180, 'runs', dict(wheel='hoist_wheel'), stands=False, radius=40)
    # the one who carves: on the scaffold, as far from the cheek as a chisel is long
    y = 168; q = np.stack([np.arange(120, 262, .5), np.full(284, y + 82.), np.full(284, 30.)], 1); cheek = q[np.argmax(king(q) < 0)]; b = to(KING, cheek + [46, 0, 0]); b[1] = KING[1] + y; who('burin', b, 270 - KING[3], 'works', works('burin', 'NA_SE_IT_WALL_HIT_HARD', 48, 84, .2)); print('burin', R1(cheek), R1(b))
    # the mine: two at the vein, one who carries
    f = props.face(92, LOW + 52); a = np.radians(92); v = f - np.array([np.sin(a), 0, np.cos(a)]) * 64; who('vug', on(v[0], v[2], 60), 88, 'works', works('vug', 'NA_SE_IT_WALL_HIT_HARD', 62, 46, .5)); print('vug', R1(v))
    a = np.radians(168); f = props.face(168, LOW + 40); v = f - np.array([np.sin(a), 0, np.cos(a)]) * 134; who('druse', on(v[0], v[2], 60), 12, 'works', works('druse', 'NA_SE_IT_WALL_HIT_HARD', 46, 66, .2)); print('druse', R1(v))
    line = lambda *P: [R1(on(x, z, 60, 160)) for x, z in P]
    paths = dict(ore=line((1040, 92), (930, 66), (850, 10), (640, 6), (470, -20), (330, 10), (204, 26)), coal=line((-292, 150), (-190, 118), (-66, 150), (-56, 270), (-6, 330)))
    who('tumble', on(1040, 92, 60), 270, 'rounds', dict(speed=34, room=92, stays=7, step='NA_SE_EN_GOLON_CRY' if 0 else None), path='ore'); who('haul', on(-292, 150), 90, 'rounds', dict(speed=27, room=95, stays=8), path='coal')
    # ------------------------------------------------ what's to read
    for n, x, s_ in props.TABLETS: put('tablet_' + n, 'spots/to_read', (x, HIGH + 40, s_ * 76), 0 if s_ > 0 else 180, says=TABLETS[n], within=52, noticed_from=100)
    put('way_out', 'spots/to_read', (-1085, HIGH + 40, 0), 90, says='The way out to the quarry. In this copy of Spall it leads nowhere: workshop/underfield/dungeon.py joins the two.', within=50)
    # ------------------------------------------------ what's to find, for one who climbs and looks behind things
    a = np.radians(props.POCKET); m = np.array([MINE[0], 0, MINE[1]]); d = np.array([np.sin(a), 0, np.cos(a)]); r = np.arange(150., 460, 3); P = m + d * r[:, None]; P[:, 1] = LOW + 130; far = P[np.argmax(solid(P[r > 180]) > 0) + (r <= 180).sum()] if (solid(P[r > 180]) > 0).any() else P[-1]; g = far - d * 46; put('pocket_chest', 'chests/small', on(g[0], g[2], LOW + 130, 80), 360 - props.POCKET, holds='heart_piece'); print('chest', R1(on(g[0], g[2], LOW + 130, 80)))
    for i, (p, k) in enumerate((((-485, 40, 330), 'blue_rupee'), ((300, TERRACE + 60, -400), 'blue_rupee'), ((940, LOW + 60, -236), 'red_rupee'), ((452, 60, 120), 'green_rupee'), ((-250, TERRACE + 60, -470), 'green_rupee'))): put(f'rupee{i}', 'pickups/one', on(p[0], p[2], p[1], 200) + [0, 3, 0], 0, **{'is': k})
    for i, (x, z, y) in enumerate(((-486, -160, 100), (566, 330, 60), (-236, -560, 130))): put(f'pot{i}', 'pots/clay', on(x, z, y), 0)
    # ------------------------------------------------ sound
    put('fire_sound', 'sounds/here', (70, 60, 560), 0, what='torch'); put('drip', 'sounds/here', (1070, 60, 0), 0, what='dripping'); put('air', 'air/fairies', (0, 200, 0)) if 0 else None
    json.dump(dict(like='kokiri_forest', music='none', time_passes=False, spawns=sp, paths=paths, things=T), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1); json.dump(dict(format=1, name='Spall', start=dict(place='spall', link='child', time='11:00', hearts=4, has=['kokiri_sword', 'deku_shield', 'slingshot'])), open(os.path.join(WORLD, 'project.json'), 'w'), indent=1); print(len(T), 'things')
