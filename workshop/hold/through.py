"""python workshop/hold/through.py OUT.png [PLACE...]: has Link walk out through every tunnel between the Hold's places, and shows him just inside it and where he ends up; no window"""
import os, subprocess, sys
import numpy as np
from ways import P, SHOP
def before(d, t):
    """in front of the way out that this thing is: where one comes in there, some steps on, looking back"""
    s = min(d['spawns'].values(), key=lambda s: np.linalg.norm(np.array(s['at']) - t['at'])); f = np.radians(s['facing']); p = np.array(s['at'], float) + np.array([np.sin(f), 0, -np.cos(f)]) * 150 + [0, 8, 0]; return ','.join(f'{x:.0f}' for x in p) + f",{(s['facing'] + 180) % 360:.0f}"
if __name__ == '__main__':
    from PIL import Image; I = []; out = os.path.splitext(sys.argv[1])[0]
    for place in sys.argv[2:] or ('mile', 'shelf', 'snow', 'grin', 'winding', 'ice', 'post', 'grotto'):
        d = P(place); T = [t for t in d['things'] if t['prefab'] == 'exits/box']; subprocess.run([sys.executable, os.path.join(SHOP, 'look.py'), 'hold/' + place, out + '_1.png', *[v for t in T for v in (before(d, t) + ':42:n36', before(d, t) + ':170:n30,u62,n70')]]); print(place, '->', ', '.join(t['settings']['to'] for t in T), flush=True); I.append(Image.open(out + '_1.png').convert('RGB')); os.remove(out + '_1.png')
    s = Image.new('RGB', (1600, sum(i.height for i in I))); y = 0
    for i in I: s.paste(i, (0, y)); y += i.height
    s = s.resize((800, s.height // 2)); s.save(out + '.png')
