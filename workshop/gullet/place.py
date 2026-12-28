"""The Gullet's places. `python workshop/make.py gullet` makes them all."""
from base import *
import build
PLACES = ('gullet', 'below', 'bearers', 'supper')
if PART == 'gullet':
    import face, things
    build.PLACE = Place(amb=amb, static=static, write=things.write, start=(0, 0, 110), aside=face.face, extra=extra, unseen={('nave', 'floor')},
        wood=[(NX + 42, BY, BZ + 86, NX + 120, BY + 30, BZ + 232), (NX - 60, BY, BZ + 256, NX + 60, BY + 120, BZ + 262), (NX - 110, BY, BZ + 82, NX - 88, BY + 24, BZ + 104)],
        water=[(-90, 90, 1564, 1764, Y - 9, 'redwater', 110, 'wash'), (NX - 380, NX + 380, 2590, 3390, W, 'blackwater', 170, 'nave')], mirror=(W, ('room_nave', 'face', 'cages', 'arms')),
        shade={'growth': lambda m: tuple(np.array([.27, .175, .165]) + np.array([.8, .5, .3]) * np.exp(-(4192 - m[0][:, 2].mean()) / 95))})
if PART == 'below':
    import below
    build.PLACE = Place(amb=lambda z: np.array(ROOM['nurs' if z < 444 else 'hall' if z < 1372 else 'well']['amb']), static=below.static, write=below.write, start=(0, 0, 60))
if PART == 'bearers':
    import hold
    build.PLACE = Place(amb=lambda z: np.array(ROOM[next(r for r, b in (('ante', HZ - 12), ('hall', HE + 12), ('strain', SZ1 + 12), ('guil', GZ1 + 12), ('pend', CZ0 - 12), ('shaft', CZ1 + 12), ('great', 1e9)) if z < b)]['amb']),
        static=hold.static, write=hold.write, start=(0, 0, 60), far=True, bodies=hold.place, unseen={('shaft', 'floor')}, water=[(-440, 440, CZ0, CZ1, WS, 'blackwater', 210, 'shaft')], mirror=(WS, ('room_shaft', 'reachers')))
if PART == 'supper':
    import supper
    build.PLACE = Place(amb=lambda z: np.array(ROOM[next(r for r, b in ZONES if z < b)]['amb']), static=supper.static, write=supper.write, start=(0, 0, 90), far=True, bodies=supper.place)
