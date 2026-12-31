"""Where the field's north road goes into the mountain: the hillside that's cut for it, the stone gate before it, and the Hold's own places brought into this world, so that one walks
from the field up the mile, the shelf and the snow to the city, and back. The gate is painted by workshop/hold/fieldgate.py, everything beyond it by workshop/hold, as it was last made.

A place along the gate's way: a, how far in from its threshold (below 0: before it), and q, how far to the right."""
import json, os, re, shutil, subprocess, sys
import numpy as np
from where import ROOT, SHOP, KEEP
from land import sm
W, H, LONG, SLOPE = 92., 186., 300., (35., 80.)          # as workshop/hold/tunnel.py makes them: half its width, its height, how long, and how far beside its walls the hill rises
FROM = os.path.join(ROOT, 'out', 'worlds', 'hold'); MODEL = os.path.join(KEEP, 'gate')
class Way:
    def __init__(s, x, y, z, facing): s.o, s.facing = np.array([x, y, z], float), facing; a = np.radians(facing); s.d, s.r = np.array([np.sin(a), 0, -np.cos(a)]), np.array([np.cos(a), 0, np.sin(a)])
    def way(s, x, z): X, Z = np.asarray(x, float) - s.o[0], np.asarray(z, float) - s.o[2]; return X * s.d[0] + Z * s.d[2], X * s.r[0] + Z * s.r[2]
    def at(s, a, q=0., up=0.): return s.o + s.d * a + s.r * q + [0, up, 0]
    def hill(s, x, z, y):
        """the hillside over it, without the cut"""
        a, q = s.way(x, z); q = np.abs(q); up = s.o[1] + 330 + .35 * np.maximum(a, 0); y = y + (s.o[1] - 4 - y) * sm(-620, -160, a) * sm(420, 210, q) * sm(60, 0, a); return y + np.maximum(up - y, 0) * sm(10, 130, a) * sm(W + 560, W + 200, q) * sm(LONG + 900, LONG + 400, a)
    def cut(s, x, z, y): a, q = s.way(x, z); return y + (s.o[1] - 5 - 18 * sm(10, 60, a) - y) * sm(W + SLOPE[1], W + SLOPE[0], np.abs(q)) * sm(-240, -60, a) * sm(LONG + 95, LONG + 30, a)
    def points(s):
        """where the ground's points have to lie so that it's cut cleanly"""
        a, q = np.meshgrid([-420., -330, -250, -180, -120, -60, -20, 10, 40, 70, 100, 130, 180, 240, LONG + 30, LONG + 95, 470, 560, 680], [-520., -400, -292, -232, -172, -127, -60, 0, 60, 127, 172, 232, 292, 400, 520]); P = s.o + a.ravel()[:, None] * s.d + q.ravel()[:, None] * s.r; return P[:, [0, 2]]
    def cover(s, high):
        """the ground over the tunnel. high(x, z): how high it is without the cut"""
        e = W + SLOPE[1] + 30; A, Q = np.linspace(LONG + 150, 60, 9), np.linspace(-e, e, 9); q, a = np.meshgrid(Q, A); P = s.o + a.ravel()[:, None] * s.d + q.ravel()[:, None] * s.r; P[:, 1] = np.maximum(high(P[:, 0], P[:, 2]) + 3, s.o[1] + H + 40); i = np.arange(81).reshape(9, 9); a, b, c, d = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel(), i[1:, :-1].ravel(); F = np.concatenate([np.stack([a, c, b], 1), np.stack([a, d, c], 1)])
        n = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]])[:, 1]; return P, np.where(n[:, None] < 0, F[:, ::-1], F)
    def free(s, x, z, more=0.):
        """whether something can stand there without being in the gate's way"""
        a, q = s.way(x, z); return ~((np.abs(q) < 480 + more) & (a > -560 - more) & (a < LONG + 240 + more)) & ~((np.abs(q) < 330 + more) & (a > -1500 - more) & (a < 0))
def put(o, g):
    """the gate into the level o"""
    import marks
    subprocess.run([sys.executable, os.path.join(SHOP, 'hold', 'fieldgate.py'), 'make', MODEL], check=True); marks.borrow(o, MODEL, 'n_', lambda n: True, g.o, -g.facing); a = np.radians(-g.facing); c, s = np.cos(a), np.sin(a)
    for f in json.load(open(os.path.join(MODEL, 'level.json'), encoding='utf8')).get('flames', []): x, z, y = f['at']; z = -z; k = {n: v for n, v in f.items() if n not in ('at', 'high', 'wide')}; o.flame(g.o + [c * x + s * z, y, -s * x + c * z], f['high'], f.get('wide'), **k)
def face(o, V, F, peak, base=4350., k=1.3, n=22):
    """the Grin on the mountain, k times as large as it is, so that one knows it from the pit: laid on the slope, a little before it"""
    import grin; from rays import Rays; from scipy.ndimage import gaussian_filter
    p = os.path.join(KEEP, 'grin.npy'); f = os.path.join(grin.FROM, 'level.json')
    if not os.path.exists(p) or os.path.getmtime(p) < max(os.path.getmtime(f), os.path.getmtime(grin.__file__)): np.save(p, (grin.picture() * 255).astype(np.uint8))
    u, v = np.meshgrid(np.linspace(0, 1, n + 1), np.linspace(0, 1, n + 1)); x = peak[0] + k * (grin.X0 + (grin.X1 - grin.X0) * u); y = base + k * (grin.Y1 - grin.Y0) * (1 - v); z = -16400 - Rays(V[F]).far(np.stack([x.ravel(), y.ravel(), 0 * x.ravel() - 16400], 1), [0, 0, -1.], 9000.).reshape(x.shape); s = gaussian_filter(z, 1.2, mode='nearest'); z = s + np.maximum(z - s, 0).max() * .6 + 30; i = np.arange((n + 1) ** 2).reshape(n + 1, n + 1); a, b, c, d = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel(), i[1:, :-1].ravel()
    o.mat('grin', np.load(p), 'blend', 'clamp'); o.add('mark_grin', np.stack([x, y, z], -1).reshape(-1, 3), np.concatenate([np.stack([a, c, b], 1), np.stack([a, d, c], 1)]), np.stack([u, v], -1).reshape(-1, 2), 1., 'grin'); print('  the Grin lies', z.min().round(), 'to', z.max().round())
SAYS = 'THE TOR\n\nUnder it somebody has scratched:\nIt looks back.'
def things(g, ground):
    """the way through, who comes out of it, a board by the road, and somebody who isn't allowed any further. (spawns, things)"""
    from creatures import creatures
    P = lambda a, q=0., up=0.: [round(float(v), 1) for v in g.at(a, q, up)]; on = lambda a, q: (lambda p: [p[0], round(float(ground(p[0], p[2])), 1), p[2]])(P(a, q)); T = [dict(id='to_the_tor', prefab='exits/box', at=P(130, 0, -40), facing=g.facing % 360, settings=dict(to='mile.start', size=[2 * W, 300, 60])), dict(id='sign_mountains', prefab='signs/square', at=on(-560, 120), facing=(g.facing + 180) % 360, settings=dict(says=SAYS))]
    c = creatures('pebble'); c(T, 'pebble', (0, 0, 0), (g.facing + 205) % 360, name='pebble_gate', friend='friend' in c.known['pebble'], values=dict(says=["That's Outside, that is.\n\nI'm allowed up to HERE.", "It's all green. Is it poorly?", "If you go up, don't tell them you saw me.\n\nIf you do tell them, say I was being fierce."])); T[-1]['at'] = on(-250, -176)
    return dict(tor=dict(at=P(45, 0, 4), facing=(g.facing + 180) % 360, walks_in=True), mountains=dict(at=[(q := on(-900, 0))[0], q[1] + 6, q[2]], facing=g.facing % 360)), T
def bring(world, place):
    """the Hold's places into this world, with all they need. Only what's changed since is copied"""
    def same(a, b): return os.path.exists(b) and os.path.getsize(a) == os.path.getsize(b) and abs(os.path.getmtime(a) - os.path.getmtime(b)) < 2
    def over(a, b):
        for d, _, F in os.walk(a):
            e = os.path.join(b, os.path.relpath(d, a)); os.makedirs(e, exist_ok=True); [shutil.copy2(os.path.join(d, f), os.path.join(e, f)) for f in F if not same(os.path.join(d, f), os.path.join(e, f))]
    P = os.path.join(FROM, 'places'); S = os.path.join(world, 'scripts'); os.makedirs(S, exist_ok=True); names = {}
    for f in sorted(os.listdir(os.path.join(FROM, 'scripts'))):          # two worlds may each have a script of that name, and not the same one
        a, b = os.path.join(FROM, 'scripts', f), os.path.join(S, f)
        if os.path.exists(b) and open(a, encoding='utf8').read() != open(b, encoding='utf8').read(): names[f[:-5]] = 'hold_' + f[:-5]; b = os.path.join(S, 'hold_' + f)
        shutil.copyfile(a, b)
    over(os.path.join(FROM, 'models'), os.path.join(world, 'models'))
    for n in os.listdir(P):
        for f in ('model',): over(os.path.join(P, n, f), os.path.join(world, 'places', n, f))
        s = open(os.path.join(P, n, 'place.json'), encoding='utf8').read(); s = re.sub(r'("script": ")(\w+)"', lambda m: m[1] + names.get(m[2], m[2]) + '"', s); j = json.loads(s)
        for t in j['things']:
            if n == 'mile' and t['id'] == 'down': t['settings']['to'] = f'{place}.tor'
        json.dump(j, open(os.path.join(world, 'places', n, 'place.json'), 'w'), indent=1)
    return names
