"""Pictures from the game itself, without a window, on one sheet.

python workshop/look.py WORLD[/PLACE] OUT.png VIEW...        (WORLD: a name, or a path)
VIEW: spawn, or x,y,z,facing [:updates [:pad [:from [:towards]]]]; 20 updates a second. pad: held in turn, u40,n5,a2
(u d l r the stick, a b z, s for R, n nothing); the picture's taken when it ends, so leave it out to only wait. from, towards: x,y,z of a camera of its own.
For example: python workshop/look.py gullet/supper s.png start:112 table:60::-200,420,-80:60,60,900"""
import os, subprocess, sys
from PIL import Image
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if len(sys.argv) < 4: sys.exit(__doc__)
env = {l.split('=', 1)[0].split('"')[1]: l.split('=', 1)[1].strip().rstrip('"') for l in open(os.path.join(ROOT, 'scripts', 'run', '_env.bat')) if l.startswith('set "') and '_NAME=' in l}
kit = os.path.join(ROOT, 'target', env['TARGET_NAME'], 'release', 'kit.exe'); keep = os.path.join(ROOT, 'out', 'workshop', 'look')
def find(w): return next((p for p in (w, os.path.join(ROOT, 'worlds', w), os.path.join(ROOT, 'out', 'worlds', w)) if os.path.exists(os.path.join(p, 'project.json'))), None)
path, place = find(sys.argv[1]), ''
if not path: world, _, place = sys.argv[1].rpartition('/'); path = find(world) or sys.exit(f'no world {sys.argv[1]}')
def start(i, v):
    at, after, pad, frm, to = (v.split(':') + [''] * 5)[:5]; d = os.path.join(keep, str(i)); os.makedirs(d, exist_ok=True); p = os.path.join(d, 'p.png')
    if os.path.exists(p): os.remove(p)
    a = [kit, 'play', path] + (['--place', place] if place else []) + ['--at' if ',' in at else '--spawn', at, '--after', after or '60', '--picture', p] + (['--pad', pad] if pad else []) + (['--from=' + frm, '--towards=' + to] if frm else [])
    return p, v, subprocess.Popen(a, cwd=ROOT, stdout=open(os.path.join(d, 'log.txt'), 'w'), stderr=subprocess.STDOUT, env={**os.environ, 'OOT_DATA_DIR': os.path.join(ROOT, 'out', env['DATA_NAME']), 'OOT_SAVE_DIR': d}), d
views = sys.argv[3:]; done = []; bad = 0
for j in range(0, len(views), 6):       # six games at a time
    run = [start(j + i, v) for i, v in enumerate(views[j:j + 6])]
    for p, v, r, d in run:
        try: r.wait(90)
        except subprocess.TimeoutExpired: r.kill()
        log = open(os.path.join(d, 'log.txt'), errors='replace').read()
        if r.returncode or not os.path.exists(p) or 'error' in log.lower(): bad += 1; print(v, 'exit', r.returncode, log[-600:])
        done.append(p)
c = min(2, len(done)); s = Image.new('RGB', (800 * c, 600 * ((len(done) + c - 1) // c)))
for i, p in enumerate(done):
    if os.path.exists(p): s.paste(Image.open(p).convert('RGB').resize((800, 600)), (i % c * 800, i // c * 600))
s.save(sys.argv[2]); sys.exit(bool(bad))
