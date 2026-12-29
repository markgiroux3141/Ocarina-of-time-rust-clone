"""python workshop/buildings/try_.py NAME: one thing on a bit of ground by itself, or a room (NAME_in), in out/workshop/buildings/try/NAME"""
import json, os, sys
sys.path[:0] = [os.path.dirname(os.path.dirname(os.path.abspath(__file__)))]
from buildings.site import *
from buildings.roster import find
from buildings.sheet import make
for n in sys.argv[1:]:
    W = os.path.join(KEEP, 'try', n)
    if n.endswith('_in'): s = Site(n, inside=True, sun=None); s.put(find(n)(), name='room', gone=True); s.write(W, 'links_house', music='none')
    else:
        s = Site(n, weather=dict(moss=.45)); g = Build(); g.add(Chart(lambda u, v: np.stack([(u - .5) * 2400, 0 * u, (v - .5) * 2400], -1), (2400, 2400), 'grass_', np.linspace(0, 1, 9), np.linspace(0, 1, 9), solid='ground', wear=0)); s.add(g, np.eye(3), vec(0, 0, 0), vec(0, 0, 0), None, 'ground'); s.put(make(n), name='house', gone=True); s.write(W, 'kakariko_village', spawn=dict(at=[0, 0, 900], facing=0), lights=False)
    json.dump(dict(format=1, name='try', start=dict(place=n, link='child')), open(os.path.join(W, 'project.json'), 'w'))
