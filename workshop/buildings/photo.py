"""python workshop/buildings/photo.py OUT.png WORLD PLACE:x,y,z:x,y,z ...: pictures in the game, from there towards there, four to a row; no window"""
import os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
R = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); T = os.path.join(R, 'out', 'workshop', 'buildings', 'snap')
env = {l.split('=', 1)[0].split('"')[1]: l.split('=', 1)[1].strip().rstrip('"') for l in open(os.path.join(R, 'scripts', 'run', '_env.bat')) if l.startswith('set "') and '_NAME=' in l}; KIT = os.environ.get('KIT') or os.path.join(R, 'target', env['TARGET_NAME'], 'release', 'kit.exe')
def shot(world, a, i=0, tag='p'):
    n, f, t = a.split(':'); d = os.path.join(T, f'{tag}{i}'); p = d + '.png'; os.makedirs(d, exist_ok=True); os.path.exists(p) and os.remove(p)
    q = subprocess.run([KIT, 'play', world, '--place', n, '--after', os.environ.get('AFTER', '20'), '--picture', p, '--from', f, '--towards', t], cwd=R, capture_output=True, text=True, timeout=90, env={**os.environ, 'OOT_DATA_DIR': os.path.join(R, 'out', env['DATA_NAME']), 'OOT_SAVE_DIR': d}); return p if os.path.exists(p) else print(a, q.stdout[-400:], q.stderr[-900:])
if __name__ == '__main__':
    A = sys.argv[3:]; W = int(os.environ.get('ROW', 2))
    with ThreadPoolExecutor(5) as ex: P = list(ex.map(lambda q: shot(sys.argv[2], q[1], q[0], os.path.basename(sys.argv[1])[:-4] + '_'), enumerate(A)))
    s = Image.new('RGB', (800 * W, 560 * -(-len(P) // W)))
    for i, p in enumerate(P): p and s.paste(Image.open(p).convert('RGB').resize((800, 600)).crop((0, 20, 800, 580)), (i % W * 800, i // W * 560))
    s.save(sys.argv[1])
