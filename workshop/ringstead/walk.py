"""python workshop/ringstead/walk.py OUT.png PLACE X,Y,Z,FACING PAD[@FX,FY,FZ:TX,TY,TZ] ...: Link starts there and does what the pad says (u40 is ahead for two seconds; a1 is A), and a picture of what's on the screen then, or of what's seen from F towards T. No window, no save touched"""
import os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
H = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.dirname(H)]
from buildings.photo import KIT, R, env
def go(a):
    i, (place, at, pad) = a; pad, _, eye = pad.partition('@'); d = os.path.join(R, 'out', 'workshop', 'ringstead', 'walk', os.path.basename(sys.argv[1])[:-4] + str(i)); os.makedirs(d, exist_ok=True); p = d + '.png'; os.path.exists(p) and os.remove(p); [os.remove(os.path.join(d, f)) for f in os.listdir(d)]
    r = subprocess.run([KIT, 'play', os.environ.get('WORLD', os.path.join(R, 'out', 'worlds', 'ringstead')), '--place', place, *(['--spawn', at] if at[:1].isalpha() else ['--at', at]), '--picture', p, '--pad', pad, *(sum([[k, v] for k, v in zip(('--from', '--towards'), eye.split(':'))], []) if eye else [])], cwd=R, capture_output=True, text=True, timeout=110, env={**os.environ, 'OOT_DATA_DIR': os.path.join(R, 'out', env['DATA_NAME']), 'OOT_SAVE_DIR': d}); (r.returncode or r.stderr.strip()) and print(pad, r.stderr[-600:]); return p if os.path.exists(p) else None
if __name__ == '__main__':
    A = sys.argv[2:]; W = int(os.environ.get('ROW', 3)); J = [(i, (A[0], A[1], p)) for i, p in enumerate(A[2:])]
    with ThreadPoolExecutor(5) as ex: P = list(ex.map(go, J))
    s = Image.new('RGB', (640 * W, 480 * -(-len(P) // W))); [s.paste(Image.open(p).convert('RGB').resize((640, 480)), (i % W * 640, i // W * 480)) for i, p in enumerate(P) if p]; s.save(sys.argv[1])
