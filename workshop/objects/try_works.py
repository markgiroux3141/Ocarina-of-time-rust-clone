"""python workshop/objects/try_works.py WORLD OUT.png PLACE...: Link goes up to everything in these places that opens, breaks, rings or falls, and uses it: a picture before and a picture after of each, no window"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from PIL import Image, ImageDraw
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.dirname(HERE)]
from buildings.photo import KIT, R, T, env
def go(q):
    i, w, place, t, pad, after = q; f = np.radians(t['facing']); S = t['settings']; out = -np.array([np.sin(f), 0, -np.cos(f)]);      # a figure's model looks the other way
    side = np.array([-out[2], 0, out[0]]); far = {'open': 34 + S['radius'], 'door': 44}.get(S['script'], 22 + S['radius'])
    if S['script'] == 'pull': far += 14
    if S['script'] == 'break': out, far = out, S['radius'] + 26
    p = np.array(t['at'], float); p = p + out * far; p[1] = 4; at = ','.join(f'{x:.0f}' for x in p) + f",{t['facing'] % 360:.0f}"
    d = os.path.join(T, f'work{os.getpid()}_{i}'); os.makedirs(d, exist_ok=True); pic = d + '.png'; os.path.exists(pic) and os.remove(pic); c = np.array(t['at'], float); c[1] = max(c[1], 26); v = p + out * 74 + side * 62; v[1] = 92
    r = subprocess.run([KIT, 'play', w, '--place', place, '--all-items', '--at', at, '--after', str(after), '--from', ','.join(f'{x:.0f}' for x in v), '--towards', ','.join(f'{x:.0f}' for x in c), '--picture', pic, '--pad', pad], cwd=R, capture_output=True, text=True, timeout=100, env={**os.environ, 'OOT_DATA_DIR': os.path.join(R, 'out', env['DATA_NAME']), 'OOT_SAVE_DIR': d}); return pic, r.stdout + r.stderr
if __name__ == '__main__':
    w = sys.argv[1]; J = []
    for p in sys.argv[3:]:
        for t in json.load(open(os.path.join(w, 'places', p, 'place.json')))['things']:
            if t['prefab'] != 'scripted/figure': continue
            S = t['settings']; k = S['script']; hit = k in ('break', 'struck') or S['values'].get('struck') and not S['values'].get('by')
            if k in ('open', 'door', 'pull') and not S['values'].get('with') or hit: J.append((p, t, 'n30', 'n24,b2,n16,b2,n40' if hit else 'n24,a3,n40', dict(open=78, door=60, pull=42).get(k, 56)))
    Q = [q for i, (p, t, a, b, n) in enumerate(J) for q in ((2 * i, w, p, t, a, 28), (2 * i + 1, w, p, t, b, n))]
    with ThreadPoolExecutor(6) as ex: L = list(ex.map(go, Q))
    n = 6; s = Image.new('RGB', (320 * n, 240 * -(-len(L) // n))); D = ImageDraw.Draw(s)
    for i, (pic, log) in enumerate(L):
        if os.path.exists(pic): s.paste(Image.open(pic).convert('RGB').resize((320, 240)), (i % n * 320, i // n * 240))
        else: print(Q[i][3]['id'], log[-300:])
        D.text((i % n * 320 + 6, i // n * 240 + 4), Q[i][3]['id'] + (' after' if i % 2 else ''), fill='yellow')
    s.save(sys.argv[2]); print(len(J), 'things')
