"""Makes a world, or one of its places: python workshop/make.py WORLD [PLACE] [things]

With `things`, only what moves (place.json, the scripts, the models): seconds instead of minutes. What was painted
before and hasn't changed isn't painted again. The world goes to out/worlds/WORLD, or to where WORKSHOP_OUT says."""
import os, sys, importlib, subprocess, time
SHOP = os.path.dirname(os.path.abspath(__file__))
if __name__ == '__main__':
    a = [x for x in sys.argv[1:] if x != 'things']; things = 'things' in sys.argv
    if not a or not os.path.exists(os.path.join(SHOP, a[0], 'place.py')): sys.exit(__doc__ + '\n\nWorlds: ' + ', '.join(sorted(d for d in os.listdir(SHOP) if os.path.exists(os.path.join(SHOP, d, 'place.py')))))
    os.environ['WORKSHOP_WORLD'] = a[0]
    if len(a) == 1:
        import re
        for p in eval(re.search(r'^PLACES = (\([^()]*\)|.*$)', open(os.path.join(SHOP, a[0], 'place.py'), encoding='utf8').read(), re.M)[1]):
            print(f'-- {p}', flush=True); r = subprocess.run([sys.executable, __file__, a[0], p] + ['things'] * things)
            if r.returncode: sys.exit(r.returncode)
        sys.exit()
    os.environ['WORKSHOP_PLACE'] = a[1]
sys.path[:0] = [os.path.join(SHOP, 'craft'), os.path.join(SHOP, os.environ['WORKSHOP_WORLD'])]
import build, place      # the processes that help come through here too
if __name__ == '__main__':
    if not things: (build.PLACE.make or build.shape)()
    build.PLACE.write()
