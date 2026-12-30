"""python workshop/ringstead/place.py [NAME ...]: makes the world (out/worlds/ringstead), or only these of its places. DRAFT=1: a quarter of the paint"""
import json, os, sys, time
import paints
from paints import ROOT
WORLD = os.path.join(ROOT, 'out', 'worlds', 'ringstead'); GREY = dict(reach=24000, fades=2000, rain=8, thunder=False, greys=.42, tint='#a2a6aa'); PALE = {**GREY, 'rain': 1, 'greys': .24}          # before and after the King sleeps
def outdoors():
    import town, people; s = paints.make('ringstead'); town.dress(s); T = people.things(s, WORLD)
    s.write(WORLD, 'hyrule_field', spawn=dict(at=[-26, town.at_y(-26, 2640) + 2, 2640], facing=2), things=T + [dict(id=n, prefab='air/storm', at=[0, 0, 0], when=w, settings=g) for n, w, g in (('grey', 'not keep.king.on', GREY), ('pale', 'keep.king.on', PALE))], lights=False, music='none', time_passes=False, sees=22000, haze='#949a9f', paths=people.paths(s)); f = os.path.join(WORLD, 'places', 'ringstead', 'place.json'); j = json.load(open(f)); j['spawns'].update(people.spots()); json.dump(j, open(f, 'w'), indent=1)
def main(names):
    t = time.time(); os.makedirs(WORLD, exist_ok=True)
    if not names or 'ringstead' in names: outdoors()
    import people; people.insides([n for n in names if n != 'ringstead'] if names else None, WORLD)
    people.titled(WORLD); json.dump(dict(format=1, name='Ringstead', start=dict(place='ringstead', spawn='start', link='child', time='15:30', hearts=4, has=['kokiri_sword', 'deku_shield', 'slingshot']), **people.PROJECT), open(os.path.join(WORLD, 'project.json'), 'w'), indent=1); print(f'{time.time() - t:.0f} s')
if __name__ == '__main__': main(sys.argv[1:])
