"""Every way and everything that moves in the Takings, tried by Link himself, without a window: python workshop/hold/takings_tried.py [part of a name] [-v]"""
import json, math, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import tried; from tried import np
import takings as T
v3 = T.v3; FACTS = ('lever.count', 'pusher.on', 'drive_west.on', 'drive_north.on', 'drive_east.on')
def copy():
    tried.copy('takings'); s = os.path.join(tried.COPY, 'scripts'); open(os.path.join(s, 'probe.luau'), 'w').write('function on_start(me)\n\twhile true do\n\t\tlocal p = link:pos()\n\t\tprint(string.format("AT ' + '%d ' * len(FACTS) + '%.0f %.0f %.0f", ' + ', '.join(f'world.get("{f}")' for f in FACTS) + ', p.x, p.y, p.z))\n\t\twait(0.1)\n\tend\nend\n')
    f = os.path.join(tried.COPY, 'places', 'takings', 'place.json'); d = json.load(open(f)); t = next(t for t in d['things'] if t['id'] == 'truck'); A = t['settings']['values']['tracks']
    for n, k in enumerate(('north', 'east', 'west')):          # the same place with the truck pointing elsewhere, a cage that runs, and the trestle whole
        c = os.path.join(tried.COPY, 'places', 'takings_' + k); tried.shutil.copytree(os.path.dirname(f), c); t['settings']['values']['tracks'] = A[n:] + A[:n]; q = json.loads(json.dumps(d)); b = next(t for t in q['things'] if t['id'] == 'bridge'); b['at'][2] = b['settings']['values']['to']; next(t for t in q['things'] if t['id'] == 'cage')['settings']['values'].pop('needs'); json.dump(q, open(os.path.join(c, 'place.json'), 'w')); m = os.path.join(c, 'model', 'level.json')
def run(n, place, p, facing, pad):
    d = os.path.join(tried.ROOT, 'out', 'workshop', 'hold', 'saves', re.sub(r'\W', '_', n)); os.makedirs(d, exist_ok=True); after = sum(int(re.sub(r'\D', '', x)) for x in pad.split(','))
    r = subprocess.run([tried.BIN, 'play', tried.COPY, '--place', place, '--at', ','.join(f'{v:.1f}' for v in (*p, facing % 360)), '--picture', os.path.join(d, 'p.png'), '--pad', pad, '--after', str(after), '--no-audio'], capture_output=True, text=True, cwd=tried.ROOT, env={**os.environ, 'OOT_DATA_DIR': os.path.join(tried.ROOT, 'out', tried.DATA), 'OOT_SAVE_DIR': d}, timeout=200)
    A = np.array([[float(v) for v in l.split('AT ')[1].split()] for l in (r.stdout + r.stderr).splitlines() if 'AT ' in l]); return A if len(A) else (r.stdout + r.stderr)[-500:]
def ends(x, y, z, near=90.): return lambda A: None if np.hypot(A[-1, -3] - x, A[-1, -1] - z) < near and abs(A[-1, -2] - y) < 24 else 'ends at ' + ', '.join(f'{v:.0f}' for v in A[-1, -3:])
def fact(n): i = FACTS.index(n); return lambda A: None if A[-1, i] >= 1 else f'{n} is still 0'
def way(n, a, b, near=90., place='takings', more=0):
    a, b = v3(*a), v3(*b); d = b - a; L = np.hypot(d[0], d[2]); return (n, place, a + [0, 4, 0], np.degrees(np.arctan2(d[0], -d[2])), f'n30,u{int(L / 8.25) + 7 + more}', ends(*b, near))
def tries():
    O, B = T.OVER, T.BELT; out = [way('balcony to the ramp', (0, O, 870), (300, O - 14, 880)), way('ramp, upper', (260, O, 880), (800, 210, 880)), way('ramp, lower', (802, 210, 860), (802, 0, 240), 140), way('lamp room', (0, O, 1800), (0, O, 900), 140)]
    out += [way('up from the spill', (-2960, T.ROPE[0], 310), (-2130, T.EAST, 310), 130), way('up from the crushers', (370, -140, -2330), (370, B, -1500), 130), way('across the trestle to its end', (0, O, -900), (0, O, 40), 60)]
    P = T.ROUND; out += [way(f'the gallery round, {i}', a, b, 130) for i, (a, b) in enumerate(zip([(2150, 60, -420)] + P[1:], P[1:] + [(0, O, -860)])) if np.hypot(a[0] - b[0], a[2] - b[2]) > 150]
    for k, t in T.TRACKS.items():
        e = t[-1]; f = dict(north=0, east=90, west=270)[k]; a = math.radians(f + 180); out.append((f'truck {k}', 'takings_' + k, v3(150 * math.sin(a), 4, -150 * math.cos(a)), f, 'n30,u27,n220', ends(e[0], e[1] + 19, e[2], 60))); out.append((f'truck {k} and back', 'takings_' + k, v3(150 * math.sin(a), 4, -150 * math.cos(a)), f, 'n30,u27,n200,d18,n20,u13,n250', ends(0, 0, 0, 420)))
    out += [('lever', 'takings', v3(170, 4, 214), 0, 'n40,b3,n40', fact('lever.count')), way('over the whole trestle to the balcony', (0, O, -200), (0, O, 860), 90, 'takings_north'), ('pusher', 'takings', v3(52, O + 4, -14), 180, 'n40,b3,n100', fact('pusher.on')), ('cage, down', 'takings_north', v3(T.PIT[0], 4, T.PIT[1] + 170), 0, 'n30,u28,n170', ends(T.PIT[0], T.DEEP, T.PIT[1], 100))]
    for k, (x, y, z, f) in T.DRIVES.items(): a = math.radians(f); out.append((f'drive {k}', 'takings', v3(x + 88 * math.sin(a), y + 4, z - 88 * math.cos(a)), f + 180, 'n40,b3,n30', fact(f'drive_{k}.on')))
    L = T.curve(T.ROPEWAY + T.ROPEWAY[:1], 150); out.append(('a round on the ropeway', 'takings', L[0] + [0, 6, 0], 270, 'n330', lambda A: None if A[:, -2].max() > T.WEST - 12 and A[-1, -2] > T.ROPE[0] + 100 else f'highest {A[:, -2].max():.0f}, ends at {A[-1, -2]:.0f}'))
    out.append(('onto a bucket', 'takings', v3(-2180, T.EAST + 4, 0), 270, 'n54,u14,n170', lambda A: None if A[-1, -2] > T.EAST + 15 else 'misses it'))
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(L, axis=0), axis=1))]); B0 = [v3(*[np.interp(i / T.BUCKETS * s[-1], s, L[:, j]) for j in range(3)]) for i in range(T.BUCKETS)]; q = min(B0, key=lambda p: abs(p[0] + 2970) + abs(p[2] + 300)); out.append(('off a bucket in the west', 'takings', q + [0, 6, 0], 270, f'n{int(max(0, (-240 - q[2])) / 4.75) + 30},u22,n40', lambda A: None if abs(A[-1, -2] - T.WEST) < 10 and A[-1, -3] < -3025 else f'ends at {A[-1, -3:]}'))
    out.append(('straight under the crushers', 'takings', v3(0, B + 4, -1605), 0, 'n30,u200', lambda A: None if (A[:, -2] < B - 60).any() or A[-1, -1] < -2350 else f'stuck at {A[-1, -3:]}'))
    return out
if __name__ == '__main__':
    copy(); Q = [t for t in tries() if all(a in t[0] for a in sys.argv[1:] if a != '-v')]; bad = 0
    with ThreadPoolExecutor(8) as x:
        for t, A in zip(Q, x.map(lambda t: run(*t[:5]), Q)):
            w = A if isinstance(A, str) else t[5](A); bad += bool(w); (w or '-v' in sys.argv) and print(('no   ' if w else 'yes  ') + t[0] + (f': {w}' if w else ''), flush=True)
            if w and not isinstance(A, str) and '-v' in sys.argv: print('       ', [tuple(int(v) for v in p[-3:]) for p in A[::max(1, len(A) // 12)]])
    print(len(Q) - bad, 'of', len(Q), 'work'); sys.exit(bool(bad))
