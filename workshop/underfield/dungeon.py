"""The Whorl, joined on to Underfield. It's made as a world of its own (workshop/whorl), which can still be played by itself; here it's copied in as the
place `whorl`, its models and scripts under names of their own (whorl_...), since both worlds have a boulder and a ladder, and its two ways out lead
to the falls. python workshop/make.py underfield whorl; with `things`, only what's placed in it and its scripts."""
import json, os, shutil, subprocess, sys
from where import *
OWN = os.path.join(os.path.dirname(WORLD), 'whorl'); PRE = 'whorl_'
def make(*what):
    """the Whorl by itself, first"""
    env = {k: v for k, v in os.environ.items() if not k.startswith('WORKSHOP_')}; subprocess.run([sys.executable, os.path.join(SHOP, 'make.py'), 'whorl', 'whorl', *what], check=True, env=env)
def named(x):
    """whatever in a thing's settings means a model or a script of its own"""
    if isinstance(x, dict): return {k: PRE + v if k == 'script' else named(v) for k, v in x.items()}
    if isinstance(x, list): return [named(v) for v in x]
    return 'own/' + PRE + x[4:] if isinstance(x, str) and x.startswith('own/') else x
def clear(p): shutil.rmtree(p) if os.path.isdir(p) else os.remove(p)
def write():
    if '--join' not in sys.argv: make(*(['things'] if 'things' in sys.argv else []))
    for d in ('models', 'scripts'):
        to = os.path.join(WORLD, d); os.makedirs(to, exist_ok=True); [clear(os.path.join(to, n)) for n in os.listdir(to) if n.startswith(PRE)]
        for n in os.listdir(os.path.join(OWN, d)): a, b = os.path.join(OWN, d, n), os.path.join(to, PRE + n); shutil.copytree(a, b) if os.path.isdir(a) else shutil.copy2(a, b)
    to = os.path.join(WORLD, 'places', 'whorl'); shutil.copytree(os.path.join(OWN, 'places', 'whorl'), to, dirs_exist_ok=True); f = os.path.join(to, 'place.json'); q = json.load(open(f)); q['things'] = named(q['things']); T = {t['id']: t for t in q['things']}
    T['home']['settings']['leads_to'] = 'hollow.whorl_beaten'; w = T['way_out']; w.update(prefab='exits/box', settings=dict(to='hollow.from_whorl', size=[110, 150, 60])); w['at'][1] -= 34; json.dump(q, open(f, 'w'), indent=1); print('the Whorl is in', len(T), 'things')
