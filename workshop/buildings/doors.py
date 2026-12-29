"""python workshop/buildings/doors.py WORLD OUT.png PLACE...: has Link go through every way there is in these places, out in front of it first, and shows where he ends up; no window. It says which didn't lead anywhere"""
import json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from PIL import Image, ImageDraw
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.dirname(HERE)]
from buildings.photo import KIT, R, T, env
def go(q):
    i, (w, place, t) = q; f = np.radians(t['facing']); out = np.array([np.sin(f), 0, -np.cos(f)]); door = t['prefab'].startswith('doors/'); s = 1 if place.endswith('_inside') or door or t['id'].endswith('_way') else -1; p = np.array(t['at'], float) + out * s * (52 if door else 110) + [0, 8, 0]
    at = ','.join(f'{x:.0f}' for x in p) + f",{(t['facing'] + (180 if s > 0 else 0)) % 360:.0f}"; d = os.path.join(T, f'door{os.getpid()}_{i}'); os.makedirs(d, exist_ok=True); pic = d + '.png'; os.path.exists(pic) and os.remove(pic)
    r = subprocess.run([KIT, 'play', w, '--place', place, '--at', at, '--after', '170', '--picture', pic, '--pad', 'n24,u8,a3,n80,n55' if door else 'n24,u46,n100'], cwd=R, capture_output=True, text=True, timeout=100, env={**os.environ, 'OOT_DATA_DIR': os.path.join(R, 'out', env['DATA_NAME']), 'OOT_SAVE_DIR': d}); return place, t, pic, r.stdout + r.stderr
if __name__ == '__main__':
    w = sys.argv[1]; J = [(w, p, t) for p in sys.argv[3:] for t in json.load(open(os.path.join(w, 'places', p, 'place.json')))['things'] if t['prefab'].startswith('doors/') or t['prefab'] == 'exits/box']
    with ThreadPoolExecutor(6) as ex: L = list(ex.map(go, enumerate(J)))
    n = 4; s = Image.new('RGB', (480 * n, 300 * -(-len(L) // n))); D = ImageDraw.Draw(s)
    for i, (p, t, pic, log) in enumerate(L):
        if os.path.exists(pic): s.paste(Image.open(pic).convert('RGB').resize((480, 360)).crop((0, 30, 480, 330)), (i % n * 480, i // n * 300))
        else: print(p, t['id'], log[-500:])
        D.text((i % n * 480 + 6, i // n * 300 + 4), f"{p}: {t['id']} -> {t['settings'].get('leads_to') or t['settings'].get('to')}", fill='yellow')
    s.save(sys.argv[2])
