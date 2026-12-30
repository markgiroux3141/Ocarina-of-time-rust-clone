"""Puts creatures out of workshop/creatures into the world that's being made (workshop/creatures/README.md).

    from creatures import creatures
    c = creatures('usher', 'mawk')                     in write(), after begin(): models and scripts into the world
    c(things, 'usher', (0, 0, 300), facing=0)          a thing for place.json; x is the workshop's
    c(things, 'mawk', (90, 0, 800), scale=1.4, name='second_mawk', when='lever.on', health=5, values=dict(wakes=200))
    c(things, 'hobnail', (0, 0, 500), friend=True)     one of those who fight, to talk to: the Tor and the Shoal can be either"""
import copy, json, subprocess, sys
from where import *
def creatures(*ids):
    r = subprocess.run([sys.executable, os.path.join(SHOP, 'creatures', 'make.py'), 'into', WORLD, *ids, '--json'], capture_output=True, text=True, encoding='utf8')
    if r.returncode: sys.exit(r.stderr or r.stdout)
    known = json.loads(r.stdout)
    def put(things, id_, at, facing=0, scale=1., name=None, when=None, values=None, friend=False, **settings):
        t = copy.deepcopy(known[id_]); other = t.pop('friend', None); t = (other or (t if t['prefab'] == 'scripted/figure' else sys.exit(f'{id_} has nothing to say yet: it can only be an enemy'))) if friend else t; s = t['settings']; v = s['values']
        for d, ks in ((s, ('scale', 'radius', 'height', 'shadow')), (v, ('pace', 'reach', 'wide', 'high', 'lunge'))): d.update({k: round(d[k] * scale, 4) for k in ks if k in d})
        s.update(settings); v.update({k: s[k] for k in ('health', 'hurts') if k in v}); v.update(values or {}); s['values'] = {k: x for k, x in v.items() if x is not None}
        t.update(id=name or id_, at=[round(float(-at[0]), 2), round(float(at[1]), 2), round(float(at[2]), 2)], facing=float(facing) % 360, **({'when': when} if when else {})); things.append(t); return t
    put.known = known; return put
