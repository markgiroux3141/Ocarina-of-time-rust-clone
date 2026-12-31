"""python workshop/hold/ways.py OUT.png: has Link open each of the Hold's own doors, from outside and from inside, and shows where he ends up; no window"""
import json, os, subprocess, sys
import numpy as np
SHOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); W = os.path.join(os.path.dirname(SHOP), 'out', 'worlds', 'hold', 'places'); P = lambda n: json.load(open(os.path.join(W, n, 'place.json')))
def before(t): f = np.radians(t['facing']); p = np.array(t['at'], float) + np.array([np.sin(f), 0, -np.cos(f)]) * 40 + [0, 4, 0]; return ','.join(f'{x:.0f}' for x in p) + f",{(t['facing'] + 180) % 360:.0f}:170:n26,u4,a3,n130"
if __name__ == '__main__':
    out = os.path.splitext(sys.argv[1])[0]; ways = [t for t in P('winding')['things'] if t['id'].startswith('door_')]; go = lambda place, o, V: subprocess.run([sys.executable, os.path.join(SHOP, 'look.py'), 'hold/' + place, o, *V])
    go('winding', out + '_in.png', [before(t) for t in ways]); print('in, in this order:', ', '.join(t['id'][5:] for t in ways))
    from PIL import Image; I = []
    for t in ways: n = t['id'][5:]; place, door = ('column', 'door_' + n[7:]) if n.startswith('column_') else (n, 'door_door'); go(place, out + '_1.png', [before(next(q for q in P(place)['things'] if q['id'] == door))]); I.append(Image.open(out + '_1.png').convert('RGB'))
    s = Image.new('RGB', (1600, 600 * -(-len(I) // 2))); [s.paste(m.crop((0, 0, 800, 600)), (i % 2 * 800, i // 2 * 600)) for i, m in enumerate(I)]; s.save(out + '_out.png'); os.remove(out + '_1.png')
