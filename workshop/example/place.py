"""The smallest world there is to copy from: one cell. python workshop/make.py example, then scripts\\run\\world.bat example"""
from build import *
import build
PLACES = ('cell',)
# the room: its mood, its walls, what stands in it, its light, what's on its walls
room('cell', amb=(.12, .13, .15), damp=.6, seed=4)
hall('cell', -120, 120, 0, 150, 0, 260, 'stone', 'flags', 'boards')
box('cell', 'bench', 'boards', 60, 0, 90, 118, 22, 190); candle(88, 22, 120, 1.2)
wmark('cell', 'z', 260, ('text', -60, 90, 'HELLO', 20., 'cut'))
def static():
    """what stands there for good and isn't square"""
    return {'burning': move(candle_(1.2), (88, 22, 120)), 'chains': chain(80, 220, 60, 150)}
def write():
    """what moves or can be used, and where Link starts"""
    begin(); things = []; th, fig = maker(things)
    th('pot', 'pots/dungeon', (-80, 0, 200))
    model('hook', chain(0, 0, -80, 0) + tube([(0, -80, 0), (0, -88, 0), (6, -93, 0), (10, -87, 0)], [1.7, 1.6, 1.3, .3], 5, 'iron'), (-40, 150, 170)); fig('hook', 'swaying', (-40, 150, 170), model='own/hook', scale=1)
    json.dump(dict(like='forest_temple', spawns=dict(start=dict(at=P3(0, 0, 40), facing=180, room=0)), things=things), open(os.path.join(WORLD, 'places', PART, 'place.json'), 'w'), indent=1)
    json.dump(dict(format=1, name='The cell', start=dict(place='cell', link='adult', time='12:00', hearts=3, has=['master_sword', 'hylian_shield'])), open(os.path.join(WORLD, 'project.json'), 'w'), indent=1)
build.PLACE = Place(static=static, write=write, start=(0, 0, 40))
