"""Every way in the Winding, walked by Link himself, without a window: python workshop/hold/tried.py [part of a name] [-v]

He's put at the foot of each and the stick is held; a script in a copy of the world says where he is ten times a second."""
import json, os, re, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
SHOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path[:0] = [os.path.join(SHOP, 'craft'), os.path.join(SHOP, 'buildings')]; os.environ.setdefault('WORKSHOP_WORLD', 'hold')
import numpy as np
import winding as W
ROOT = os.path.dirname(SHOP); COPY = os.path.join(ROOT, 'out', 'workshop', 'hold', 'tried'); BIN = os.path.join(ROOT, 'target', 'game26', 'release', 'kit.exe'); DATA = next(l.split('=', 1)[1].strip().rstrip('"') for l in open(os.path.join(ROOT, 'scripts', 'run', '_env.bat')) if 'DATA_NAME=' in l)
def copy(place='winding'):
    shutil.rmtree(COPY, ignore_errors=True); shutil.copytree(os.path.join(ROOT, 'out', 'worlds', 'hold'), COPY); open(os.path.join(COPY, 'scripts', 'probe.luau'), 'w').write('function on_start(me)\n\twhile true do\n\t\tlocal p = link:pos()\n\t\tprint(string.format("AT %.0f %.0f %.0f", p.x, p.y, p.z))\n\t\twait(0.1)\n\tend\nend\n'); f = os.path.join(COPY, 'places', place, 'place.json'); d = json.load(open(f)); d['things'].append(dict(id='probe', prefab='scripted/figure', at=[0, 3000, 0], facing=0, settings=dict(script='probe', radius=0, stands=False, shadow=0))); json.dump(d, open(f, 'w'))
    f = os.path.join(COPY, 'places', place, 'model', 'level.json'); d = json.load(open(f)); d['objects'] = [o for o in d['objects'] if o['name'] == 'boxes' or o['name'].startswith('solid_')]; json.dump(d, open(f, 'w'))      # he walks on nothing that's painted: the game starts in half the time without it
def run(n, p, facing, pad, after, place='winding'):
    d = os.path.join(ROOT, 'out', 'workshop', 'hold', 'saves', re.sub(r'\W', '_', n)); os.makedirs(d, exist_ok=True); r = subprocess.run([BIN, 'play', COPY, '--place', place, '--at', ','.join(f'{v:.1f}' for v in (*p, facing % 360)), '--picture', os.path.join(d, 'p.png'), '--pad', pad, '--after', str(after), '--no-audio'], capture_output=True, text=True, cwd=ROOT, env={**os.environ, 'OOT_DATA_DIR': os.path.join(ROOT, 'out', DATA), 'OOT_SAVE_DIR': d}, timeout=200); P = np.array([[float(v) for v in l.split()[-3:]] for l in (r.stdout + r.stderr).splitlines() if 'AT ' in l]); return P if len(P) else (r.stdout + r.stderr)[-500:]
def polar(p): return np.hypot(p[0], p[2]), np.degrees(np.arctan2(p[0], -p[2])) % 360
def tries():
    """name, where, which way, the stick, how long, and what's wrong with where he went"""
    T = []; top = lambda y: lambda P: None if abs(P[-1, 1] - y) < 12 else f'ends at height {P[-1, 1]:.0f}, not {y:.0f}'
    for k, b, d in W.WALL:
        r = W.RING[k] + W.WIDE - 55; b0 = b - d * 2; T.append((f'wall stairs {k} at {b:.0f}', W.at(r, b0, W.level(k) + 3), b0 + d * 90, 'n10,u150', 165, top(W.level(k + 1))))
    for i, s in W.COLUMN.items():
        r = W.RC[i] + 55; a = W.arc(r)
        for e in (-.03, .22, .47, .72, .93):
            b = s + a * e; y = W.level(i) + W.UP * max(e, 0) + 4; T.append((f'column stairs {i} from {e:.2f}', W.at(r, b, y), b + 90 + 8, 'n30,u30', 62, lambda P, y=y, i=i, e=e: None if P[-1, 1] > min(y + 45, W.level(i + 1) - 6) else f'from {y:.0f} to {P[-1, 1]:.0f} only'))
    for k, b in W.LADDERS:
        r = W.RING[k] + W.WIDE - 50; T.append((f'ladder {k} up', W.at(r, b, W.level(k) + 3), b, 'n10,u420', 440, top(W.level(k + 1)))); T.append((f'ladder {k} down', W.at(r + 100, b, W.level(k + 1) + 3), b + 180, 'n30,u17,d420', 470, lambda P, k=k: None if (abs(P[:, 1] - W.level(k)) < 3).any() else 'never gets to the bottom'))
    for k, b, gap in W.BRIDGES:
        y = W.level(k); L = W.RING[k] - W.edge(k); T.append((f'bridge {k} at {b}', W.at(W.edge(k) - 60, b, y + 3), b, f'n30,u{int((L + 200) / 8.25)}', int((L + 200) / 8.25) + 45, lambda P, y=y, k=k: None if abs(P[-1, 1] - y) < 12 and polar(P[-1])[0] > W.RING[k] else f'ends at {polar(P[-1])[0]:.0f} out, height {P[-1, 1]:.0f}'))
    k, b = W.SCAFFOLD; f = W.frame(W.RING[k] + W.WIDE, b, W.level(k)); g = np.array(f(1, 0, 0) - f(0, 0, 0)); x = np.degrees(np.arctan2(g[0], -g[2])); T.append(('scaffold, first slope', f(-240, 3, 150), x, 'n30,u66', 100, top(W.level(k) + W.UP / 2))); T.append(('scaffold, second slope', f(240, W.UP / 2 + 3, 50), x + 180, 'n30,u70', 105, top(W.level(k + 1))))
    T.append(('lift', W.at(W.LIFT_R, 172, W.level(1) + 5), 172, 'n520', 520, lambda P: None if P[:, 1].max() > W.level(5) - 5 else f'carries him to {P[:, 1].max():.0f} only'))
    for i in range(1, 6): T.append((f'pier {i}', W.at(W.edge(i) - 40, 172, W.level(i) + 3), 172, 'n10,u5', 30, top(W.level(i))))
    T.append(('gate to ring 4', np.array([0, W.level(4) + 3, W.OUT + 420.]), 0, 'n10,u70', 90, lambda P: None if polar(P[-1])[0] < W.OUT and abs(P[-1, 1] - W.level(4)) < 12 else f'ends at {P[-1]}'))
    T.append(('into the fire', W.at(W.edge(1) - 30, 150, W.level(1) + 3), 150, 'n10,u40,n110', 170, lambda P: None if P[:, 1].min() < 60 and polar(P[-1])[1] and P[-1, 1] > 100 else f'lowest {P[:, 1].min():.0f}, ends at {P[-1]}')); T.append(('ring 4 down to ring 3', W.at(W.RING[4] + 60, 120, W.level(4) + 3), 300, 'n10,u30,n50', 100, top(W.level(3))))
    for k, n, b in W.HOUSES:
        if n in W.OVER and n != 'crane' and (k, n) not in seen: seen.add((k, n)); f = W.frame(W.RING[k] + W.WIDE, b, W.level(k)); T.append((f'{n} on ring {k}', f(0, 3, 110 if n == 'stilts' else 340), b + 180, 'n10,u150' if n == 'stilts' else 'n30,u26', 175 if n == 'stilts' else 60, top(W.level(k) + (164 if n == 'stilts' else 0)) if n == 'stilts' else (lambda P, k=k: None if abs(P[-1, 1] - W.level(k)) < 12 and polar(P[-1])[0] < W.RING[k] - 60 else f'ends at {polar(P[-1])[0]:.0f} out, height {P[-1, 1]:.0f}')))
    for k, r in W.RING.items():          # right round, a piece at a time
        q = r + (70 if k in W.RAILED else 150)      # between the rails and the drop, clear of the carts
        n = round(2 * np.pi * r / 420)
        for i in range(n): b = 360 * i / n; T.append((f'round ring {k} from {b:.0f}', W.at(q, b, W.level(k) + 3), b + 90 + np.degrees(130 / r), 'n30,u32', 62, lambda P, p=W.at(q, b): None if np.hypot(*(P[-1] - p)[[0, 2]]) > 170 and abs(P[-1, 1] - P[2, 1]) < 12 else f'gets {np.hypot(*(P[-1] - p)[[0, 2]]):.0f} on, height {P[-1, 1] - P[2, 1]:.0f}'))
    for k in range(1, 6):
        r = W.edge(k) - 55
        for i in range(12): b = 30 * i; T.append((f'round gallery {k} from {b}', W.at(r, b, W.level(k) + 3), b + 90 + np.degrees(120 / r), 'n30,u28', 58, lambda P, p=W.at(r, b): None if np.hypot(*(P[-1] - p)[[0, 2]]) > 140 and abs(P[-1, 1] - P[2, 1]) < 12 else f'gets {np.hypot(*(P[-1] - p)[[0, 2]]):.0f} on, height {P[-1, 1] - P[2, 1]:.0f}'))
    return T
seen = set()
if __name__ == '__main__':
    copy(); T = [t for t in tries() if all(a in t[0] for a in sys.argv[1:] if a != '-v')]; bad = 0
    with ThreadPoolExecutor(12) as x:
        for t, P in zip(T, x.map(lambda t: run(*t[:5]), T)):
            w = P if isinstance(P, str) else t[5](P); bad += bool(w); (w or '-v' in sys.argv) and print(('no   ' if w else 'yes  ') + t[0] + (f': {w}' if w else ''), flush=True)
            if w and not isinstance(P, str) and '-v' in sys.argv: print('       ', [tuple(int(v) for v in p) for p in P[::max(1, len(P) // 9)]])
    print(len(T) - bad, 'of', len(T), 'ways work'); sys.exit(bool(bad))
