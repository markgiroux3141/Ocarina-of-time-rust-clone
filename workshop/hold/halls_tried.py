"""Every way inside the column, walked by Link himself like the Winding's in tried.py: python workshop/hold/halls_tried.py [part of a name] [-v]

The flights a piece at a time, up and down. Then, from the solid things and the people, how wide the way right round each hall is: the stairs begin and end on
different sides of it, and nobody should have to turn back at a table. He's 36 wide."""
import json, os, sys
from concurrent.futures import ThreadPoolExecutor
import tried; from tried import np, W, polar
import column as C, stands
from scipy import ndimage as nd
def tries():
    """name, where, which way, the stick, how long, and what's wrong with where he went"""
    T = []
    for i in range(4):
        b0, b1, r0, r1 = C.stair(i); m = (r0 + r1) / 2; a = b1 - b0; y = lambda e, i=i: C.level(i) + C.rise(i) * min(max(e, 0), 1)
        for e in np.arange(-.08, .99, .118): T.append((f'stairs {i} up from {e:.2f}', C.at(m, b0 + a * e, y(e) + 4), b0 + a * e + 90 + 7, 'n30,u30', 62, lambda P, h=y(e), i=i, e=e: None if P[-1, 1] > min(h + 40, C.level(i + 1) - 6) - 25 * (e < 0) else f'from height {h:.0f} to {P[-1, 1]:.0f}'))
        for e in np.arange(1.08, .05, -.118): T.append((f'stairs {i} down from {e:.2f}', C.at(m, b0 + a * e, y(e) + 4), b0 + a * e - 90 - 7, 'n30,u30', 62, lambda P, h=y(e), i=i, e=e: None if P[-1, 1] < max(h - 40, C.level(i) + 6) + 25 * (e > 1) else f'from height {h:.0f} to {P[-1, 1]:.0f}'))
    return T
def widths(wide=44., S=4., L=700.):
    """every hall: how wide its way round is at the narrowest, and where"""
    d = os.path.join(tried.ROOT, 'out', 'worlds', 'hold', 'places', 'column'); V, _, solid, *_ = stands.tris(json.load(open(os.path.join(d, 'model', 'level.json')))); V = V[solid]; folk = [t for t in json.load(open(os.path.join(d, 'place.json')))['things'] if t['prefab'] == 'scripted/figure']
    N = np.cross(V[:, 1] - V[:, 0], V[:, 2] - V[:, 0]); steep = np.abs(N[:, 1]) < .5 * np.maximum(np.linalg.norm(N, axis=1), 1e-9); G = stands.Ground(V); n = int(2 * L / S); X, Z = np.meshgrid(*[(np.arange(n) + .5) * S - L] * 2); R = np.hypot(X, Z); bad = 0
    for i in range(5):
        y = C.level(i); full = (R >= C.inner(i)) | (R <= C.HOLE); W = V[steep & (V[:, :, 1].min(1) < y + 48) & (V[:, :, 1].max(1) > y + 14)]
        for t in W:          # what's between his shins and the top of his head
            k = int(max(np.linalg.norm(t[1] - t[0]), np.linalg.norm(t[2] - t[0])) / 3) + 2; a, b = np.meshgrid(np.linspace(0, 1, k), np.linspace(0, 1, k)); m = a + b <= 1.0001; P = t[0] + a[m][:, None] * (t[1] - t[0]) + b[m][:, None] * (t[2] - t[0]); P = P[(P[:, 1] > y + 14) & (P[:, 1] < y + 48)]; c = ((P[:, [2, 0]] + L) / S).astype(int); c = c[((c >= 0) & (c < n)).all(1)]; full[c[:, 0], c[:, 1]] = True
        q = ~full; full[q] = np.abs(G.under(np.c_[X[q], np.full(q.sum(), y + 8.), Z[q]]) - y) > 13          # and where there's no floor
        for t in folk:
            if abs(t['at'][1] - y) < 40: full |= np.hypot(X - t['at'][0], Z - t['at'][2]) < t['settings'].get('radius', 20)
        D = nd.distance_transform_edt(~full) * S; best = 0; one = np.ones((3, 3))
        for c in np.arange(4, 120, 2):          # grown by so much, does the fire touch the wall?
            l = nd.label(D < c, one)[0]
            if l[n // 2, n // 2] == l[0, 0]: break
            best = c
        l = nd.label(D < best, one)[0]; a = nd.distance_transform_edt(l != l[n // 2, n // 2]) + nd.distance_transform_edt(l != l[0, 0]); k = np.unravel_index(a.argmin(), a.shape); no = 2 * best < wide; bad += no
        print(('no   ' if no else 'yes  ') + f'round hall {i}: {2 * best:.0f} wide where it\'s narrowest, at bearing {np.degrees(np.arctan2(X[k], -Z[k])) % 360:.0f}, {R[k]:.0f} from the middle')
    return bad
if __name__ == '__main__':
    r = widths()
    tried.copy('column'); T = [t for t in tries() if all(a in t[0] for a in sys.argv[1:] if a != '-v')]; bad = 0
    with ThreadPoolExecutor(12) as x:
        for t, P in zip(T, x.map(lambda t: tried.run(*t[:5], 'column'), T)):
            w = P if isinstance(P, str) else t[5](P); bad += bool(w); (w or '-v' in sys.argv) and print(('no   ' if w else 'yes  ') + t[0] + (f': {w}' if w else ''), flush=True)
            if w and not isinstance(P, str) and '-v' in sys.argv: print('       ', [tuple(int(v) for v in p) for p in P[::max(1, len(P) // 9)]])
    print(len(T) - bad, 'of', len(T), 'ways work'); sys.exit(bool(bad or r))
