"""What's joined on to Underfield: the Whorl (workshop/whorl) and Spall, the stone people's village (workshop/spall). Each is made as a world of its own, which
can still be played by itself; here it's copied in as a place, its models and scripts under names of their own (whorl_..., spall_...), since two worlds
may both have a boulder and a ladder, and its ways out lead back here. python workshop/make.py underfield whorl; with `things`, only what's placed in it and its scripts."""
import json, os, shutil, subprocess, sys
from where import *
def make(n, *what):
    """it by itself, first"""
    env = {k: v for k, v in os.environ.items() if not k.startswith('WORKSHOP_')}; subprocess.run([sys.executable, os.path.join(SHOP, 'make.py'), n, n, *what], check=True, env=env)
def named(x, pre):
    """whatever in a thing's settings means a model or a script of its own"""
    if isinstance(x, dict): return {k: pre + v if k == 'script' else named(v, pre) for k, v in x.items()}
    if isinstance(x, list): return [named(v, pre) for v in x]
    return 'own/' + pre + x[4:] if isinstance(x, str) and x.startswith('own/') else x
def clear(p): shutil.rmtree(p) if os.path.isdir(p) else os.remove(p)
def whorl(T):
    T['home']['settings']['leads_to'] = 'hollow.whorl_beaten'; w = T['way_out']; w.update(prefab='exits/box', settings=dict(to='hollow.from_whorl', size=[110, 150, 60])); w['at'][1] -= 34
def spall(T): w = T['way_out']; w.update(prefab='exits/box', settings=dict(to='hollow.from_spall', size=[190, 170, 50])); w['at'][1] -= 40
def write(n):
    own, pre = os.path.join(os.path.dirname(WORLD), n), n + '_'
    if '--join' not in sys.argv: make(n, *(['things'] if 'things' in sys.argv else []))
    for d in ('models', 'scripts'):
        to = os.path.join(WORLD, d); os.makedirs(to, exist_ok=True); [clear(os.path.join(to, o)) for o in os.listdir(to) if o.startswith(pre)]
        for o in os.listdir(os.path.join(own, d)): a, b = os.path.join(own, d, o), os.path.join(to, pre + o); shutil.copytree(a, b) if os.path.isdir(a) else shutil.copy2(a, b)
    to = os.path.join(WORLD, 'places', n); shutil.copytree(os.path.join(own, 'places', n), to, dirs_exist_ok=True); f = os.path.join(to, 'place.json'); q = json.load(open(f)); q['things'] = named(q['things'], pre); T = {t['id']: t for t in q['things']}
    globals()[n](T); json.dump(q, open(f, 'w'), indent=1); print(n, 'is in', len(T), 'things')
