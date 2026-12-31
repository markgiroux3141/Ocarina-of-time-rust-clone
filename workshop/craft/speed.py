"""How smoothly a world runs: python workshop/craft/speed.py WORLD [PLACE | PLACE/SPAWN ...] [--spawns 2]

Link runs in a circle at some of each place's spawns, without a window, at 1920 x 1440, and every picture is timed. A game at 60 pictures a
second has 16.7 ms for each. What's asked of a place is that 95 of 100 take less than half of that, so that a machine half as fast still
keeps up: more is HEAVY, more than all of it TOO SLOW. Then `game` (people, floors and walls, scripts) or `draws` (what's seen) says where
to look. `opens` is the first picture, in which everything goes to the graphics card.

Nothing else should be running: another build or another check makes everything look slow. Ends with 1 if a place is too slow."""
import os, subprocess, sys
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); LIMIT = 1000 / 60
def main(a):
    if not a or a[0].startswith('-'): sys.exit(__doc__)
    env = {l.split('=', 1)[0].split('"')[1]: l.split('=', 1)[1].strip().rstrip('"') for l in open(os.path.join(ROOT, 'scripts', 'run', '_env.bat')) if l.startswith('set "') and '_NAME=' in l}
    world = next((p for p in (a[0], os.path.join(ROOT, 'out', 'worlds', a[0]), os.path.join(ROOT, 'worlds', a[0])) if os.path.exists(os.path.join(p, 'project.json'))), None) or sys.exit(f'no world {a[0]}')
    e = {**os.environ, 'OOT_DATA_DIR': os.path.join(ROOT, 'out', env['DATA_NAME'])}
    if os.name == 'nt': e.setdefault('WGPU_BACKEND', 'dx12')       # as the window has it; Vulkan's small writes take many times as long
    p = subprocess.Popen([os.path.join(ROOT, 'target', env['TARGET_NAME'], 'release', 'kit.exe'), 'speed', world, *a[1:]], cwd=ROOT, env=e, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True); p.stdout.readline(); bad = heavy = n = 0
    print(f'{"":30}{"opens":>8}{"game":>8}{"draws":>8}{"middle":>8}{"slow":>8}   ms')
    for l in p.stdout:
        place, spawn, *v = l.split(); first, _, game, draw, _, mid, slow = map(float, v); n += 1; bad += slow > LIMIT; heavy += LIMIT / 2 < slow <= LIMIT
        print(f'{place + "/" + spawn:30}{first:8.0f}{game:8.1f}{draw:8.1f}{mid:8.1f}{slow:8.1f}' + ('   TOO SLOW' if slow > LIMIT else '   HEAVY' if slow > LIMIT / 2 else ''), flush=True)
    if p.wait(): sys.exit(p.stderr.read()[-800:])
    print(f'{n} looked at: ' + (', '.join(f'{k} {w}' for k, w in ((bad, 'too slow'), (heavy, 'heavy')) if k) or 'all fine') + '.'); sys.exit(bool(bad))
if __name__ == '__main__': main(sys.argv[1:])
