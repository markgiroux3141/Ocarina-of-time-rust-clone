"""The Winding, painted: the rock, the column, the ways between, and the light of the fire under all of it. winding.py says where everything is and stays
what Link walks on; dwell.py has the houses. What's here is only seen.

Painting is shared out: every process knows the whole shape, for the shadows, and paints its own part (PARTS). What's painted is kept as long as this folder's
code doesn't change. DRAFT=1 paints a quarter as fine, for a look."""
import hashlib, os, pickle, subprocess, sys, time
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(HERE); sys.path += [p for p in (HERE, SHOP, os.path.join(SHOP, 'craft'), os.path.join(SHOP, 'concepts')) if p not in sys.path]; os.environ.setdefault('WORKSHOP_WORLD', 'hold')
from concepts import heights
from concepts.heights import Tor, Site, Build, Chart, vec, yaw, noise, sm, shape_, stone_, LAVA, tusk
from buildings import form, skins
import land, carve
import paints, dwell
import winding as W
from dwell import chain, lantern, COAL, BURNT, ASH, SLAG, CAP, CAP2, PLATE, OLD, IRON, FIRE, K, PITCH, T, door, entrance, window, cloth, brazier, fires, glow_, prop, heap, pipe, spikes
DRAFT = bool(os.environ.get('DRAFT')); form.DENS = .55 * (.5 if DRAFT else 1.); PARTS = 5
at = W.at; LAVA_Y = -30.
def ringframe(b, r, a, y, out=False):
    """stand there: x to the right as one looks at the wall from the middle, z towards the middle; out: with the back to the column, z away from it"""
    return b.frame(at(r, a, y), 180 - a if out else -a)
# ---------------------------------------------------------------- light
class Glow(land.Light):
    """what comes from below, from wherever fire can be seen, and next to nothing from above"""
    now = heat = None
    def mix(s, N, sun, sky, near):
        amb = np.array([.60, .53, .53]) * (.66 + .34 * N[..., 1:2]) * (.22 + .78 * near)[..., None]; e = s.now; d = np.clip((N * e).sum(-1), 0, None) + .16 * np.linalg.norm(e, axis=-1); return amb + (d * (.55 + .45 * near))[..., None] * np.array([1.0, .43, .15]) * 7.5 + np.clip(.30 + .70 * (N * s.heat[0]).sum(-1), .20, None)[..., None] * (s.heat[1] * (.35 + .65 * near))[..., None] * np.array([1.0, .37, .11]) * 1.25
def glare(P):
    """the hot air over the pit gives light itself, more of it the lower you are: which way it comes from, and how much"""
    r = np.maximum(np.hypot(P[..., 0], P[..., 2]), 1.); k = 975 / r; d = np.stack([P[..., 0] * (k - 1), np.minimum(60 - P[..., 1] * .55, 0), P[..., 2] * (k - 1)], -1)
    return d / np.maximum(np.linalg.norm(d, axis=-1), 1.)[..., None], np.exp(-np.maximum(P[..., 1], 0) / 1250.)
class Hold(Tor):
    def __init__(s):
        Site.__init__(s, 'winding', sun=None, weather=dict(grime=.85, green=0, moss=0, damp=.35)); s.h = lambda x, z: 0 * np.asarray(x, float); s.extra, s.who, s.n_, s.dim, s.ways = [], [], 0, 1., []; s.stacks, s.goes = [], []
    def burning(s, L, ids_, at=None, turn=0.):
        """besides what burns anywhere: a fire in front of each painted hearth, and at the end what stands on the chimneys"""
        for i in ids_:
            c = s.charts[i][0]
            if c.skin == 'hearth' and s.meshes[i] is not None and at is None:
                V, F = s.meshes[i][:2]; n = np.cross(V[F[0][1]] - V[F[0][0]], V[F[0][2]] - V[F[0][0]]); n /= np.linalg.norm(n); lo, hi = V[:, 1].min(), V[:, 1].max(); W_ = float(np.linalg.norm(np.ptp(V, axis=0)[[0, 2]])); f = V[V[:, 1] < lo + 2].mean(0) + n * 7
                if hi - lo > 30: L.flame(f, (hi - lo) * .84, W_ * .92, tongues=int(np.clip(round(W_ / 34), 1, 6)))
        if at is None: [L.flame(p, h, w, **k) for p, h, w, k in s.burns]
        return super().burning(L, ids_, at, turn)
    def set(s, b, name):
        """a Build whose places are the world's own"""
        s.stacks += getattr(b, 'stacks', []); s.goes += getattr(b, 'ways', []); base = vec(0, 0, 0)
        for c in b.charts:
            m = c.pts(np.array([.5]), np.array([1.]))[0]; s.charts.append((c, s.weather, vec(0, -9999, 0) if name in ('rock', 'floors') else vec(0, m[1] if name != 'houses' else foot(m), 0), name))
        s.lamps += b.lamps; s.boxes += b.boxes
        for w, o, turn, script, values in getattr(b, 'turns', []): n = f'{script}{len(s.movers)}'; s.movers[n] = (o, turn, dict(id=n, build=w, at=o, script=script, values=values)); s.add(w, yaw(turn), o, o, None, 'model:' + n)
        return s
    # -------- painting
    def shapes(s): s.meshes = [c.mesh() for c, *_ in s.charts]; return s
    def key(s): return hashlib.sha1(b''.join(open(os.path.join(HERE, f), 'rb').read() for f in ('winding.py', 'paints.py', 'dwell.py', 'demon.py', 'city.py')) + repr(form.DENS).encode()).hexdigest()[:12]
    def paint(s):
        t = time.time(); s.shapes(); k = s.key(); d = os.path.join(heights.ROOT, 'out', 'workshop', 'hold'); os.makedirs(d, exist_ok=True); F = [os.path.join(d, f'part_{k}_{i}.pkl') for i in range(PARTS)]
        [os.remove(os.path.join(d, f)) for f in os.listdir(d) if f.startswith('part_') and k not in f and time.time() - os.path.getmtime(os.path.join(d, f)) > 7200]
        J = [subprocess.Popen([sys.executable, os.path.join(HERE, 'city.py'), str(i), f], env={**os.environ, 'NUMBA_NUM_THREADS': '3'}) for i, f in enumerate(F) if not os.path.exists(f)]
        if any([j.wait() for j in J]): sys.exit('a part went wrong')
        s.pics = {}; [s.pics.update(pickle.load(open(f, 'rb'))) for f in F]; print(f'  {len(s.pics)} charts, {sum(p[0].shape[0] * p[0].shape[1] for p in s.pics.values())} texels, {sum(len(j[1]) for j in s.meshes)} triangles, {time.time() - t:.0f} s', flush=True)
    def part(s, me, file):
        t = time.time(); s.shapes(); solid = [V[F] for (c, *_, n), (V, F, _u) in zip(s.charts, s.meshes) if len(F) and c.draw and not (c.two or c.k.get('clear') or n.startswith('model:'))]; s.rays = Glow(np.concatenate(solid)); size = lambda c: [int(np.clip(np.ceil(x * form.DENS * c.dens), 3, 2040)) for x in c.size]
        ids = [i for i, (c, *_) in enumerate(s.charts) if c.draw and len(s.meshes[i][1])]; load = np.zeros(PARTS); mine = []
        for i in sorted(ids, key=lambda i: -np.prod(size(s.charts[i][0]))):
            j = int(load.argmin()); load[j] += np.prod(size(s.charts[i][0])) + 2500; j == me and mine.append(i)
        G = {}
        for i in mine:
            c = s.charts[i][0]; w, h = size(c); u, v = np.meshgrid((np.arange(w) + .5) / w, (np.arange(h) + .5) / h); P = c.pts(u, v).astype(np.float32)
            if c.polys is not None or c.flat is not None or (len(c.us) == 2 and len(c.vs) == 2): N = np.cross(P[-1, 0] - P[0, 0], P[0, -1] - P[0, 0]); N = np.broadcast_to(N / max(np.linalg.norm(N), 1e-9), P.shape)
            else: N = land.normals(land.gaussian_filter(P, (1.2, 1.2, 0), mode='nearest'))
            bad = ~(np.linalg.norm(N, axis=-1) > .5); N = np.where(bad[..., None], [0, 1., 0], N) if bad.any() else N; R = P
            if c.polys is None and (len(c.us) > 2 or len(c.vs) > 2): R = s.net(c, u, v).astype(np.float32); R = R + N * np.where(np.abs(R - P).max() > .3, 1.5, 0.)
            G[i] = (P, N, w, h, R)
        near, fire, lamps = s.lit(mine, G); out = {}
        for i in mine: s.rays.now = fire[i]; s.rays.heat = glare(G[i][0]); z = np.zeros(near[i].shape); out[i] = s.one(i, *s.charts[i][:3], *G[i][:4], z, near[i], (z, lamps[i]))
        pickle.dump(out, open(file + '.new', 'wb'), 4); os.replace(file + '.new', file); print(f'  part {me}: {len(mine)} charts, {time.time() - t:.0f} s', flush=True)
    def lit(s, mine, G, step=3):
        """for each spot: how free it is close by, how much fire it sees and where, and the lamps"""
        A, B, sh = [], [], []
        for i in mine:
            P, N, w, h, R = G[i]; a = slice(min(step // 2, h // 2), None, step), slice(min(step // 2, w // 2), None, step); o = (R + N * (1.5 if w > 8 else .6))[a]; A.append(o.reshape(-1, 3)); B.append(N[a].reshape(-1, 3)); sh.append(o.shape[:2])
        cut = np.cumsum([len(a) for a in A])[:-1]; p, n = np.concatenate(A).astype(np.float32), np.concatenate(B).astype(np.float32); near = s.rays.sky(p, n, 26)[1]; e = np.zeros((len(p), 3)); r = np.random.default_rng(6); F = s.rays.solid
        for j in range(14):
            q = at(r.uniform(760, 1220), (j + r.uniform(0, 1)) * 360 / 14, LAVA_Y + 25); d = q - p; l = np.linalg.norm(d, axis=1); d /= l[:, None]; m = np.nonzero((d * n).sum(1) > -.35)[0]; see = F.far(p[m], d[m], l[m] - 6, True) >= l[m] - 7; e[m] += d[m] * (see / (1 + (l[m] / 1250) ** 2) / 14)[:, None]
        up = lambda x: {i: land.up(a.reshape(z + x.shape[1:]), G[i][0].shape[:2]) for i, a, z in zip(mine, np.split(x, cut), sh)}; near, fire = up(near), up(e); lamps = {}; LP = np.array([l[0] for l in s.lamps]); LR = np.array([l[2] for l in s.lamps])
        for i in mine:
            P, N, w, h, R = G[i]; L = np.zeros((h, w, 3)); lo, hi = P.min((0, 1)), P.max((0, 1)); k = np.nonzero(np.linalg.norm(np.maximum(np.maximum(lo - LP, LP - hi), 0), axis=1) < LR * 3.2)[0]; st = 2 if w * h > 5000 else 1; o = (R + N * (1.5 if w > 8 else .6))[::st, ::st]; pb, nb = o.reshape(-1, 3).astype(np.float32), N[::st, ::st].reshape(-1, 3); acc = np.zeros((len(pb), 3))
            for j in k:
                Rj = LR[j]; col = s.lamps[j][1]
                for t in range(2):
                    d = LP[j] + r.normal(0, 4, 3) - pb; l = np.linalg.norm(d, axis=1); m = np.nonzero(l < Rj * 3.2)[0]
                    if not len(m): continue
                    dd = (d[m] / l[m, None]).astype(np.float32); f = np.clip((dd * nb[m]).sum(1) * .85 + .15, 0, 1); g = np.maximum(l[m] - 7, 1); see = F.far(pb[m], dd, g, True) >= g - .01; acc[m] += (f * see / (1 + (l[m] / Rj) ** 2) * np.clip(1 - (l[m] / (Rj * 3.2)) ** 2, 0, 1) / 2)[:, None] * col
            a = acc.reshape(o.shape); lamps[i] = land.up(a, (h, w)) if st > 1 else a
        return near, fire, lamps
def foot(p):
    """the ring's floor under this place, for the dirt that gathers at the foot of things"""
    r = np.hypot(p[0], p[2]); return max((W.level(k) for k in W.RING if W.RING[k] <= r + 30 and W.level(k) <= p[1] + 20), default=0.)
# ---------------------------------------------------------------- the rock
def rock():
    b = Build(1); n = 12
    for k in (1, 2, 3, 4, 5):
        r = W.RING[k] if k < 5 else W.OUT; y1 = W.level(k) if k < 5 else W.CAP; y0 = W.level(k - 1) if k > 1 else -70.; H = y1 - y0; T_ = W.taken(k - 1) if k > 1 else []; m = 10 if k < 5 else 18
        def P(u, v, a0, a1, r=r, y0=y0, H=H, k=k, T_=T_):
            a = a0 + (a1 - a0) * u; y = y0 + H * (1 - v); q = at(r, a, y); up = y - y0; amp = 9 + 60 * sm(100, 260, up) + (110 * sm(480, 800, up) if k == 5 else 0); amp = amp * (sm(0, 46, y0 + H - y) if k < 5 else 1.); g = np.ones(np.shape(a))
            for t, w in T_: g = np.minimum(g, sm(w * .75, w * 1.1, np.abs((a - t + 180) % 360 - 180)))
            if k == 5: g = np.where(up < 420, np.minimum(g, sm(4., 6., np.abs(a - 180))), g)
            e = amp * (noise(q, (330, 250, 330), 4, 1401) * .75 + .35 - .8 * np.maximum(0, .22 - np.abs(noise(q, (420, 620, 420), 3, 1402)))) * (.10 + .90 * g if k < 5 else g); return at(1., a, 0.) * e[..., None] + q
        for i in range(n): a0 = 360 * i / n; b.add(Chart(lambda u, v, a0=a0, P=P: P(u, v, a0, a0 + 360 / n), (r * np.radians(360 / n), H), 'crag', np.linspace(0, 1, 11), np.linspace(0, 1, m + 1), wear=0, dens=.78 if k < 5 else .5, veins=(.30, .12, .0, -.1, .05)[k - 1], pal='coal'))
        if k < 5:      # a course of dressed stone holds its edge
            for i in range(n): b.add(Chart(lambda u, v, i=i, r=r, y1=y1: at(r - 7, 360 / n * (i + u), y1 - 40 * v), (r * np.radians(30), 40), COAL, np.linspace(0, 1, 9), (0, 1), wear=0, dens=.75)); b.add(Chart(lambda u, v, i=i, r=r, y1=y1: at(r - 7 + 12 * v, 360 / n * (i + 1 - u), y1 - 40 + 0 * v), (r * np.radians(30), 12), COAL, np.linspace(0, 1, 9), (0, 1), wear=0, dens=.7))
    def D(u, v): a = 360 * u; t = v * np.pi / 2 * .93; r = 3080 * np.cos(t); y = W.CAP - 260 + 1760 * np.sin(t); q = at(r, a, y); return q + np.stack([0 * a, sm(.10, .28, v) * (190 * noise(q, 700, 4, 1403) - 300 * np.maximum(0, noise(q, 260, 3, 1404))), 0 * a], -1)
    for i in range(6): b.add(Chart(lambda u, v, i=i: D((i + u) / 6, 1 - v), (2900, 3000), 'crag', np.linspace(0, 1, 13), np.linspace(0, 1, 13), wear=0, dens=.35, veins=-.2))
    return b
def floors():
    b = Build(2); hw = W.CHUTE / 2
    for k, r in W.RING.items():
        y = W.level(k); g = lambda R: np.degrees(hw / R); F = sorted(W.FALLS)
        for f0, f1 in zip(F, F[1:] + [F[0] + 360]):
            n = max(1, round((f1 - f0) / 26))
            for i in range(n):
                def P(u, v, i=i, n=n, r=r, f0=f0, f1=f1, y=y): R = r - 7 + (W.WIDE + 21) * (1 - v); t = (i + u) / n; a = (f0 + g(R)) + ((f1 - g(R)) - (f0 + g(R))) * (t); return at(R, a, y)
                b.add(Chart(P, ((r + W.WIDE * .7) * np.radians((f1 - f0) / n), W.WIDE), ('trod', dict(k=k)), np.linspace(0, 1, 9), np.linspace(0, 1, 4), wear=.0, dens=.85))
        for a in W.FALLS:      # the fire crosses the road under a grating
            ringframe(b, r + W.WIDE, a, y); b.flat((-hw, 0, 0), (0, 0, W.WIDE), (0, -26, 0), COAL, wear=0, two=True, dens=.6); b.flat((hw, 0, W.WIDE), (0, 0, -W.WIDE), (0, -26, 0), COAL, wear=0, two=True, dens=.6); [b.beam((-hw - 8, -4, z), (hw + 8, -4, z), 9, 8, (0, 1, 0), OLD, **K) for z in np.arange(50, W.WIDE, 21)]; [b.beam((x, -7, 44), (x, -7, W.WIDE), 8, 7, (0, 1, 0), OLD, ends=(0, 0), **K) for x in (-26, 26)]; [b.beam((s * (hw + 9), -2, 0), (s * (hw + 9), -2, W.WIDE), 16, 11, (0, 1, 0), CAP, n=1, **K) for s in (-1, 1)]
            [b.lamp((0, 30, z), FIRE, 150, 1.5, False) for z in (100, 300)]; b.lamp((0, 250, 60), FIRE, 260, 1.9, False); [b.beam((s * (hw + 7), 486, 8), (s * (hw + 7), 0, 26), 30, 34, (0, 0, 1), CAP if k < 4 else CAP2, **K) for s in (-1, 1)]; [b.beam((-hw, y_, 32), (hw, y_, 32), 7, 7, (0, 1, 0), OLD, **K) for y_ in (24, 60, 96)]; b.frame()
        if k in W.RAILED:
            for i in range(24):
                A = np.linspace(i * 15, i * 15 + 15, 7)
                for d in (-20, 20): b.tube([at(r + W.RAIL + d, a, y + 1.6) for a in A], 2.1, IRON, 4, up=(0, 1, 0), turn=45, dens=.8)
    return b
# ---------------------------------------------------------------- the ways: painted from the sketch's own faces
SK = dict(step=CAP, house=COAL, rock='crag', floor='slabfloor', planks=('planks', dict(pal='dark', wide=17.)), wood=('timber', {}), iron=OLD, black='black')
def faces(b, g, tag, mat=None, skip=(), dens=.8, over={}):
    for (P, uv, n, m, solid, draw, cut), t in zip(g.q, g.tags):
        if t != tag or not draw or m in skip or (mat and m != mat): continue
        a = P[0]; o = int(np.argmin([-(P[i][1]) for i in range(4)])); Q = P[::-1]      # as one looks at it: from the upper left, clockwise
        up = [0, 1, 0] if abs(n[1]) < .9 else at(1., np.degrees(np.arctan2(P.mean(0)[0], -P.mean(0)[2]))); R = np.cross(up, n); D = [(q @ R, q @ np.array(up, float)) for q in Q]; i = int(np.argmin([x - y for x, y in D])); q = [Q[(i + j) % 4] for j in range(4)]
        if min(np.linalg.norm(q[1] - q[0]) + np.linalg.norm(q[2] - q[3]), np.linalg.norm(q[3] - q[0]) + np.linalg.norm(q[2] - q[1])) < 1.: continue
        b.four(*q, {**SK, **over}.get(m), dens=dens, solid=None)
    return b
def ways(g):
    b = Build(3); faces(b, g, 'stairs'); faces(b, g, 'winding', over=dict(house=SLAG)); faces(b, g, 'lifts', skip=('iron',))
    for i in range(1, 5):      # a chain for a rail, on the drop's side
        s0 = W.COLUMN[i]; r = W.RC[i] + W.STAIR - 5; e = W.arc(W.RC[i] + W.STAIR / 2); p = [at(r, s0 + e * t, W.level(i) + W.UP * t) for t in np.linspace(.04, .98, 9)]; [b.beam(q + [0, 62, 0], q, 8, skin=OLD, **K) for q in p]; [chain(b, c + [0, 54, 0], d + [0, 54, 0], 8, 9) for c, d in zip(p, p[1:])]; q = at(r + 6, s0 - 1, W.level(i)); brazier(b, *q, .8)
    for k, a, d in W.WALL:
        r = W.RING[k] + W.WIDE - W.STAIR + 8; e = W.arc(W.RING[k] + W.WIDE - 55); p = [at(r, a + d * e * t, W.level(k) + W.UP * t) for t in np.linspace(.06, .97, 7)]; [b.beam(q + [0, 58, 0], q, 10, skin=OLD, **K) for q in p]; [chain(b, c + [0, 50, 0], f + [0, 50, 0], 9, 12) for c, f in zip(p, p[1:])]; ringframe(b, W.RING[k] + W.WIDE, a - d * 2.4, W.level(k)); brazier(b, 0, 0, 60, .8); b.frame()
    for k, a in W.LADDERS:
        ringframe(b, W.RING[k] + W.WIDE - 2, a, W.level(k)); [b.beam((x, W.UP + 14, 5), (x, 0, 5), 7, skin='timber', pal='old', dens=.8) for x in (-24, 24)]; [b.beam((-27, y, 5.5), (27, y, 5.5), 5, 5, pal='old', dens=.8) for y in np.arange(12, W.UP, 18.)]; b.frame()
    for a in W.LIFTS.values():
        ringframe(b, W.LIFT_R, a, 0, True); h = W.LIFT_W / 2 + 14; top = W.level(5) + 260
        for x in (-h, h):
            [b.beam((x, y + 480, 0), (x, y, 0), 15, skin=OLD, **K) for y in np.arange(-60, top - 400, 480.)]; [b.beam((x, y, 9), (x, y, -9), 26, 9, skin=IRON, **K) for y in np.arange(120, top, 240.)]
        b.beam((-h - 14, top, 0), (h + 14, top, 0), 34, 30, **PITCH); b.tube([(0, top - 26, -8), (0, top - 26, 8)], 42, OLD, 12, up=(0, 1, 0), caps=(1, 1), cap=OLD, dens=.6)
        for i in range(2, 6): q = W.edge(i) - W.LIFT_R; b.beam((0, W.level(i) - 20, q + 20), (0, W.level(i) - 20, -W.LIFT_W / 2 - 4), 20, 20, **PITCH)
        b.frame()
    k, a = W.SCAFFOLD; ringframe(b, W.RING[k] + W.WIDE, a, W.level(k)); h, L = W.UP / 2, 420
    for z0, x0, x1, y in ((104, -L / 2, L / 2, 0), (4, L / 2, -L / 2, h)):
        m = 26; [b.beam((x0 + (x1 - x0) * (i + .5) / m, y + h * (i + .5) / m - 3, z0 - 5), (x0 + (x1 - x0) * (i + .5) / m, y + h * (i + .5) / m - 3, z0 + 97), 15, 6, (0, 1, 0), 'planks', dens=.7, pal=('dark', 'old')[i % 2]) for i in range(m)]; [b.beam((x0, y - 13, z), (x1, y + h - 13, z), 11, 14, **T) for z in (z0 + 6, z0 + 86)]
    for x0, x1, y, z0, z1 in ((L / 2, L / 2 + 96, h, 4, 196), (-L / 2 - 96, -L / 2, W.UP, -26, 96)): [b.beam((x0 - 4, y - 4, z), (x1 + 4, y - 4, z), 20, 8, (0, 1, 0), 'planks', dens=.7) for z in np.arange(z0 + 11, z1, 22)]
    for x, t in ((-L / 2 - 90, W.UP + 60), (0, 2 * h + 70), (L / 2 + 90, h + 90)): b.beam((x, t, 207), (x, 0, 207), 15, **T); b.beam((x, t - 60, 0), (x, t - 60, 212), 10, **T)
    b.beam((-L / 2 - 90, W.UP, 90), (-L / 2 - 90, 0, 90), 14, **T); lantern(b, (0, h + 90, 200), 14, 2.4, reach=190, power=1.6); lantern(b, (L / 2 + 90, h + 80, 200), 14, 2.4, reach=190, power=1.6); return b.frame()
def bridges():
    b = Build(4)
    for j, (k, a, gap) in enumerate(W.BRIDGES):
        y = W.level(k); r0, r1 = W.edge(k) - 3, W.RING[k] + 3; b.frame(at(0, 0, y), 180 - a); L = r1 - r0; cuts = [(r0, r1)] if not gap else [(r0, (r0 + r1 - gap) / 2), ((r0 + r1 + gap) / 2, r1)]; stone = k == 1; r = np.random.default_rng(j)
        for i_, (c, d) in enumerate(cuts):
            if stone:
                n = 8; m = lambda v: 34 + 110 * (2 * v - 1) ** 2; b.patch(lambda u, v: np.stack([(u - .5) * 124, 1. + 0 * u, c + (d - c) * v], -1), (124, d - c), 'slabfloor', 1, n, wear=0, pal='dark', dens=.8)
                for s in (-1, 1): b.patch(lambda u, v, s=s: (lambda t: np.stack([0 * u + s * 62, 2 * (1 - v) - m(t) * v, c + (d - c) * t], -1))(1 - u if s > 0 else u), (d - c, 90), COAL, n, 2, dens=.7); b.beam((s * 60, 9, c), (s * 60, 9, d), 18, 16, (0, 1, 0), CAP, end=CAP, n=4, **K)
                b.patch(lambda u, v: np.stack([(.5 - u) * 124, -m(v), c + (d - c) * v], -1), (124, d - c), COAL, 1, n, two=True, dens=.6); [spikes(b, [(s * 60, 16, z) for z in np.linspace(c + 40, d - 40, 5)], 40, 6) for s in (-1, 1)]
            else:
                n = int((d - c) / 23); [b.beam((-61 + r.uniform(-9, 3), -3.5, z), (61 + r.uniform(-3, 9), -3.5, z), 20.5, 7, (0, 1, 0), 'planks', dens=.75, pal=('dark', 'old', 'dark', 'pitch')[int(r.integers(4))]) for z in c + (np.arange(n) + .5) * (d - c) / n]; [b.beam((x, -17, c), (x, -17, d), 15, 20, n=4, **PITCH) for x in (-46, 46)]
                if gap: e, w_ = (d, 1) if i_ == 0 else (c, -1); [b.beam((x, -14, e - w_ * 30), (x + 6, -34, e + w_ * 26), 10, **PITCH) for x in (-46, 46)]
            for z in (c + 14, d - 14): [b.beam((x, 74, z), (x, -40, z), 17, skin=OLD, **K) for x in (-65, 65)]; [spikes(b, [(x, 74, z)], 22, 6) for x in (-65, 65)]
            if not stone:
                M = max(2, round((d - c) / 300)); Z = np.linspace(c + 14, d - 14, M + 1); [b.beam((x, 62, z), (x, -20, z), 9, **PITCH) for x in (-63, 63) for z in Z[1:-1]]; [chain(b, (x, 58, p), (x, 58, q), 12, 20) for x in (-64, 64) for p, q in zip(Z, Z[1:])]
        if not stone:      # hung from the column above and from the wall
            for x in (-66, 66): chain(b, (x * .55, 300, W.RC[k] + 4), (x, 62, r0 + min(L * .42, 520)), 20, 26)
            [lantern(b, (s * 65, 74, z), 6, 2.2, reach=170, power=1.5) for s, z in ((1, r0 + 16), (-1, r1 - 16))]
        b.frame()
    return b
# ---------------------------------------------------------------- the column
def shop(b, i):
    """a hatch in the column: what they sell to each other"""
    b.flat((-70, 118, 3), (140, 0, 0), (0, -78, 0), 'hearth' if i % 2 else 'gloom', wear=0); b.beam((-84, 24, 20), (84, 24, 20), 40, 48, (0, 1, 0), ('plate', dict(wide=40., high=24.)), end=OLD, **K); b.beam((-88, 51, 22), (88, 51, 22), 50, 7, (0, 1, 0), 'timber', dens=.8, pal='pitch'); [b.beam((x, 142, 4), (x, 0, 4), 20, 16, (0, 0, 1), CAP, end=CAP, **K) for x in (-80, 80)]; b.beam((-96, 150, 8), (96, 150, 8), 24, 24, (0, 1, 0), CAP, end=CAP, **K)
    c = ('#5a2014', '#4a3a24', '#2e2c30', '#6a3a18')[i % 4]; b.four((-90, 168, 6), (90, 168, 6), (98, 128, 84), (-98, 128, 84), ('leather', dict(col=c)), two=True, bulge=-6, **K); [b.beam((x, 170, 4), (x * 1.08, 130, 84), 5, **PITCH) for x in (-88, 88)]
    for j, x in enumerate(np.linspace(-58, 58, 5)):
        q = (i + j) % 5
        if q == 0: b.beam((x - 14, 60, 22), (x + 14, 58, 26), 8, 5, skin=OLD, **K); b.beam((x + 12, 64, 25), (x + 24, 63, 27), 15, 13, skin=IRON, **K)
        elif q == 1: b.turned([(6, 80), (8, 78), (11, 66), (8, 55)], ('clay', dict(pal=skins.STONE['burnt'])), 8, (x, 26))
        elif q == 2: b.turned([(1, 70), (12, 66), (14, 55)], PLATE, 8, (x, 24), **K)
        elif q == 3: heap(b, x, 26, 14, 12, 'coal', 55, j)
        else: [b.beam((x - 12, 57 + 5 * t, 14 + 6 * t), (x + 12, 57 + 5 * t, 18 + 6 * t), 8, 4, skin='bright' if t == 2 and i % 2 else OLD, wear=0, dens=.7) for t in range(3)]
    [(chain(b, (x, 124, 70), (x, 104, 70), 4), b.beam((x, 104, 70), (x, 78, 70), 3 + 7 * (x > 0), 4, skin=OLD, **K)) for x in (-50, -20, 30, 62)]; glow_(b, (0, 92, 40), 170, 2. if i % 2 else 1.3); lantern(b, (0, 130, 74), 8, 2., reach=170, power=1.5); b.box(-88, 0, -10, 88, 54, 46)
def smithy(b, i):
    """a mouth of the great fire, with an anvil at it"""
    b.flat((-62, 132, 3), (124, 0, 0), (0, -112, 0), 'hearth', wear=0); a = np.linspace(-.1, np.pi + .1, 10); b.tube([(-np.cos(t) * 66, 84 + 62 * np.sin(t), 6) for t in a], 14, CAP2, 6, up=(0, 0, 1), dens=.7); [b.beam((x, 90, 6), (x, 0, 6), 26, 30, (0, 0, 1), CAP2, end=CAP, **K) for x in (-66, 66)]; b.beam((-60, 10, 12), (60, 10, 12), 36, 20, (0, 1, 0), CAP, end=CAP, **K); fires(b, -20, 20, 18, 1.); fires(b, 26, 20, 16, 1.3); glow_(b, (0, 70, 50), 260, 3.)
    b.four((-70, 300, 6), (70, 300, 6), (92, 168, 52), (-92, 168, 52), PLATE, **K); b.four((-70, 300, 0), (-70, 300, 6), (-92, 168, 52), (-92, 168, 0), PLATE, **K); b.four((70, 300, 6), (70, 300, 0), (92, 168, 0), (92, 168, 52), PLATE, **K); b.tube([(0, 420, 14), (0, 290, 14)], 20, OLD, 8, dens=.6); spikes(b, [(x, 168, 54) for x in (-80, 80)], 30)
    b.box(-80, 0, -10, 80, 90, 24); q = b.M, b.at; prop(b, 'anvil', (96, 0, 44), 40, 1.5, .8); b.box(78, 0, 28, 114, 50, 62); [b.beam((-104 + 7 * j, 64, 12), (-108 + 7 * j, 0, 22 + 3 * j), 5, skin='bright' if j == 1 else OLD, wear=0, dens=.7) for j in range(4)]
def gate_(b, to):
    """a way into the column"""
    b.beam((0, 0, 4), (0, 168, 4), 118, 10, (0, 0, 1), CAP, end=CAP, **K); entrance(b, 0, 0, 8, 84, 126, to); b.beam((-74, 150, 12), (74, 150, 12), 34, 30, (0, 1, 0), CAP, end=CAP, **K); [tusk(b, (e * 58, 164, 14), 60, 11, e * .5, .2, 'bone') for e in (-1, 1)]; cloth(b, -92, 210, 12, 44, 140); cloth(b, 92, 210, 12, 44, 140); [brazier(b, e * 84, 0, 32, .72) for e in (-1, 1)]; [b.box(e * 84 - 14, 0, 18, e * 84 + 14, 60, 46) for e in (-1, 1)]
def armoury(b, i):
    [prop(b, 'weaponrack', (x, 0, 24), 0, 1.35) for x in (-56, 56)]; [(b.disc((x, y, 9), (0, 0, 1), 24, 'plate', sides=8, up=(0, 1, 0), **K), b.tube([(x, y, 20), (x, y, 8)], [2, 9], OLD, 7, up=(0, 1, 0), dens=.7)) for x, y in ((-70, 160), (0, 176), (70, 160))]; cloth(b, 0, 144, 6, 40, 110); b.box(-104, 0, -10, 104, 60, 40); lantern(b, (0, 250, 30), 20, 2.4, reach=170, power=1.5); b.beam((0, 250, -6), (0, 250, 36), 8, skin=OLD, **K)
STALLS = (smithy, shop, gate_, shop, armoury, smithy, shop, gate_)
def leaves(b):
    """a Build whose doors can open"""
    b.turns, b.ways, b.shut = [], [], None; b.leaf = lambda w, p, to, e: dwell.moves(b, w, p, 0, 'leaf', **{'side': e, 'with': dwell.door_id(to), 'shuts': 130}); return b
def column():
    b = leaves(Build(5)); n = 16
    for i in range(0, 5):      # its walls, a little narrower at each floor
        y0, y1 = (-70., W.level(1) - 28) if i == 0 else (W.level(i), W.level(i + 1) - 28); r = W.RC[i]; S = (BURNT, COAL, SLAG, COAL, SLAG)[i]
        for j in range(6): b.add(Chart(lambda u, v, j=j, r=r, y0=y0, y1=y1: at(r - 1, 60 * (j + 1 - u), y1 + (y0 - y1) * v), (r * np.radians(60), y1 - y0), S, np.linspace(0, 1, 9), (0, .5, 1), wear=.8, dens=.8, seed=float(j)))
        for y, w in (((y0 + 215, 14), (y1 - 24, 22)) if i else ((150, 16),)):
            for j in range(4): b.add(Chart(lambda u, v, j=j, r=r, y=y, w=w: at(r + 5, 90 * (j + 1 - u), y + w / 2 - w * v), (r * np.radians(90), w), ('plate', dict(wide=40., high=30.)), np.linspace(0, 1, 13), (0, 1), wear=.5, dens=.8))
    # its foot stands in the fire: great mouths, and the carved ones who hold it all up
    for j in range(8):
        ringframe(b, W.RC[0], j * 45 + 22.5, 0, True); b.flat((-120, 250, 5), (240, 0, 0), (0, -290, 0), 'hearth', wear=0); a = np.linspace(-.05, np.pi + .05, 11); b.tube([(-np.cos(t) * 128, 130 + 128 * np.sin(t), 10) for t in a], 26, CAP2, 6, up=(0, 0, 1), dens=.7); [b.beam((x, 140, 10), (x, -60, 10), 52, 60, (0, 0, 1), CAP2, **K) for x in (-128, 128)]; b.lamp((0, 90, 120), (1., .50, .16), 330, 2.6, False); b.frame()
    for i in range(1, 6):      # galleries
        y, e = W.level(i), W.edge(i); rb = W.RC[i - 1]; ri = W.RC[i] if i < 5 else 200.; h = None if i == 1 else W.COLUMN[i - 1] + W.arc(rb + W.STAIR / 2); h0 = h and h - np.degrees(400 / (rb + W.STAIR / 2)); Z = [(ri, e, 0, 360)] if i == 1 else [(ri, rb, h - 360, h), (rb + W.STAIR, e, h - 360, h), (rb, rb + W.STAIR, h - 360, h0)]
        for r0, r1, a0, a1 in Z:
            r0 -= 14 * (r0 == ri)          # under the column's wall: no hairline between them
            m = max(1, round((a1 - a0) / 60))
            for j in range(m):
                c, d = a0 + (a1 - a0) * j / m, a0 + (a1 - a0) * (j + 1) / m; b.add(Chart(lambda u, v, c=c, d=d, r0=r0, r1=r1, y=y: at(r1 + (r0 - r1) * v, c + (d - c) * u, y), ((r0 + r1) / 2 * np.radians(d - c), r1 - r0), ('slabfloor', dict(pal='slag')), np.linspace(0, 1, 9), np.linspace(0, 1, 3), wear=.5, dens=.85))
                if i == 1 or r0 != ri: q0 = max(r0, rb - 4); b.add(Chart(lambda u, v, c=c, d=d, q0=q0, r1=r1, y=y: at(q0 + (r1 - q0) * v, c + (d - c) * u, y - 30), ((q0 + r1) / 2 * np.radians(d - c), r1 - q0), COAL, np.linspace(0, 1, 9), (0, 1), wear=.5, dens=.5))
        for r_ in ((rb, rb + W.STAIR) if h else ()):          # dark under where two parts of it meet, as they aren't cut into the same pieces and the fire would show between them
            for j in range(6): c, d = [h - 360 + (h0 - h + 360) * k_ / 6 for k_ in (j, j + 1)]; b.add(Chart(lambda u, v, c=c, d=d, r_=r_, y=y: at(r_ + 9 - 18 * v, c + (d - c) * u, y - 5), (r_ * np.radians(d - c), 18), COAL, np.linspace(0, 1, 9), (0, 1), wear=0, dens=.4))
        for j in range(6): b.add(Chart(lambda u, v, j=j, e=e, y=y: at(e + 3, 60 * (j + 1 - u), y + 3 - 36 * v), (e * np.radians(60), 36), ('plate', dict(wide=48., high=36., rust=.7)), np.linspace(0, 1, 9), (0, 1), wear=.4, dens=.85))
        if h:
            for r_, inw in ((rb + W.STAIR, True), (rb, False)): b.add(Chart(lambda u, v, r_=r_, inw=inw, y=y, h=h, h0=h0: at(r_, (h0 + (h - h0) * u) if inw else (h - (h - h0) * u), y - 30 * v), (400, 30), COAL, np.linspace(0, 1, 9), (0, 1), dens=.6))
            q = [at(rb + W.STAIR, a, y) for a in np.linspace(h0, h, 6)]; [b.beam(p + [0, 54, 0], p, 8, skin=OLD, **K) for p in q]; [chain(b, p + [0, 48, 0], t + [0, 48, 0], 8, 8) for p, t in zip(q, q[1:])]
        for a in range(0, 360, 30): ringframe(b, rb, a + 11, y - 30, True); b.beam((0, -10, 0), (0, -10, W.GAL - 14), 26, 22, (0, 1, 0), CAP, end=CAP, **K); b.beam((0, -110, 2), (0, -14, W.GAL * .62), 20, 24, (0, 1, 0), CAP2, **K); b.frame()
        busy = [(q, 9.) for k, q, _ in W.BRIDGES if k == i] + [(q, 7.) for q in W.LIFTS.values()]; m = 30          # a chain round it, open where something leads off
        for j in range(m):
            a, c = j * 360 / m, (j + 1) * 360 / m
            if any(W.gap_((a + c) / 2, q) < w + 5 for q, w in busy): continue
            p, t = at(e - 9, a, y), at(e - 9, c, y); b.beam(p + [0, 58, 0], p, 11, skin=OLD, **K); chain(b, p + [0, 50, 0], t + [0, 50, 0], 10, 12)
        if i < 5:          # what's let into its walls, clear of its stairs
            gates = iter([n for n, (k, _) in W.gates().items() if k == i])
            for j, a in enumerate(W.stalls(i)): f = STALLS[(j + 2 * i) % len(STALLS)]; ringframe(b, W.RC[i], a, y, True); f(b, 'column.' + next(gates) if f is gate_ else j + i); b.frame()
            for a in np.arange(0, 360, 30): ringframe(b, W.RC[i], a + 7 * i, y, True); window(b, 0, 318, 0, 34, 70, kind=1); b.frame()
    return crown(b, W.level(5))
def crown(b, y):
    """its top: the chimney, its crown, its flame"""
    b.lathe([(200, y + 560), (212, y + 400), (232, y + 170), (252, y)], SLAG, 20, **K); [b.turned([(r + 4, h + 18), (r + 14, h + 12), (r + 14, h - 12), (r + 4, h - 18)], PLATE, 20, dens=.7) for h, r in ((y + 170, 232), (y + 400, 212))]; b.turned([(170, y + 600), (236, y + 596), (250, y + 560), (206, y + 520)], CAP2, 20, dens=.7); b.disc((0, y + 575, 0), (0, 1, 0), 178, 'melt', sides=20, wear=0); b.lamp((0, y + 760, 0), (1., .48, .16), 900, 3.2, False)
    for a in range(0, 360, 45):
        ringframe(b, 250, a, y, True); b.four((-20, 260, -30), (20, 260, -30), (30, 0, 62), (-30, 0, 62), CAP, **K); b.four((-20, 260, -30), (-30, 0, 62), (-30, 0, -20), (-20, 260, -40), CAP, two=True, **K); b.four((20, 260, -40), (30, 0, -20), (30, 0, 62), (20, 260, -30), CAP, two=True, **K); b.frame(); q = at(212, a, y + 590); d = at(1., a); b.tube([q + d * 60 + [0, 230, 0], q + d * 86 + [0, 130, 0], q + d * 46 + [0, 40, 0], q], [3, 18, 30, 34], 'bone', 8, dens=.6)
        ringframe(b, 226, a + 22.5, y + 230, True); b.flat((-24, 90, 0), (48, 0, 0), (0, -110, 8), 'hearth', wear=0); b.beam((-40, 100, 6), (40, 100, 6), 24, 20, (0, 1, 0), CAP, end=CAP, **K); b.frame()
    [brazier(b, *at(560, a, y), 1.) for a in (40, 130, 230, 320)]; return b
# ---------------------------------------------------------------- the rest
def houses():
    b = Build(6); r = np.random.default_rng(3); b.stacks, seen, shut = [], {}, []; leaves(b)
    for i, (k, n, a) in enumerate(W.HOUSES): b.r = np.random.default_rng(i); j = seen[k, n] = seen.get((k, n), -1) + 1; b.inside = W.INSIDE.get((k, str(n), j)); ringframe(b, W.RING[k] + W.WIDE, a, W.level(k)); b.shut = None; dwell.KINDS[n](b, i % 3); shut += [b.shut] * (b.shut is not None); b.boxes.clear(); b.frame()
    b.boxes = shut; return b
def works():
    """what hangs, what's stood against the walls out of reach, and the gate"""
    b = Build(7); r = np.random.default_rng(12); y4 = W.level(4)
    for a, hi in ((30, 5), (76, 6), (118, 5), (158, 7), (205, 6), (246, 5), (300, 7), (338, 6)):      # they're still cutting it, far above the last ring
        ringframe(b, W.OUT - 40, a, y4 + 470); w = 150
        for x in (-w, 0, w): b.beam((x + r.uniform(-8, 8), hi * 130 + 40, 118), (x, -60, 118), 15, **T); b.beam((x, hi * 130 + 40, 6), (x, -60, 6), 13, **T)
        for i in range(hi):
            y = i * 130; [b.beam((-w - r.uniform(10, 50), y - 5, z), (w + r.uniform(10, 50), y - 5, z), 25, 8, (0, 1, 0), 'planks', dens=.55, pal=('dark', 'old')[int(r.integers(2))]) for z in (20, 48, 76, 104) if r.random() > .12]; e = 1 if i % 2 else -1; b.beam((-e * w, y + 6, 124), (0, y + 126, 124), 9, **T); [b.beam((x, y - 13, z), (-x, y - 13, z), 9, **T) for x in (w + 14,) for z in (12, 112)]; r.random() < .6 and lantern(b, (r.uniform(-120, 120), y + 110, 112), 14, 2.6, reach=260, power=1.8)
        [b.beam((x, -60, 118), (x, -170, 4), 14, **T) for x in (-w, 0, w)]; b.frame()
    for a, rr, L in ((22, 1700, 900), (64, 2050, 1100), (100, 1500, 700), (150, 2000, 1000), (200, 1400, 800), (228, 1900, 1200), (285, 1650, 900), (330, 2100, 900)):      # chains from the roof, with hooks and cages
        p = at(rr, a, 0); top = 3950 - rr * .32; chain(b, p + [0, top, 0], p + [0, top - L, 0], 26); q = p + [0, top - L, 0]
        if a % 4 == 0: b.tube([q, q - [0, 40, 0], q + [34, -78, 0], q + [0, -112, 0], q + [-36, -84, 0]], [9, 12, 14, 12, 3], OLD, 7, dens=.6)
        else: [b.beam(q + [np.sin(t) * 46, -30, np.cos(t) * 46], q + [np.sin(t) * 46, -170, np.cos(t) * 46], 6, skin=IRON, **K) for t in np.arange(8) * np.pi / 4]; b.turned([(4, q[1] + 6), (50, q[1] - 28), (52, q[1] - 36)], OLD, 8, (q[0], q[2]), dens=.6); b.turned([(52, q[1] - 164), (52, q[1] - 174), (3, q[1] - 176)], OLD, 8, (q[0], q[2]), two=True, dens=.6)
    for a0, a1, k in ((52, 96, 3), (118, 160, 4), (296, 336, 4), (222, 262, 3)):      # and from wall to wall
        p, q = (at(W.RING[k] + W.WIDE - 16, t, W.level(k) + 420) for t in (a0, a1)); chain(b, p, q, 24, 170)
    w = W.OUT * np.sin(np.radians(W.MOUTH)); ringframe(b, W.OUT, 180, y4)          # the gate's passage
    b.flat((-w, 0, -640), (2 * w, 0, 0), (0, 0, 650), ('slabfloor', dict(pal='slag')), wear=.5, dens=.85); b.patch(lambda u, v: np.stack([(u * 2 - 1) * -w, 300 + 0 * u, -640 + 650 * v], -1), (2 * w, 650), 'crag', 4, 6, wear=0, dens=.7, two=True); [b.wall(p, q, 0, 300, COAL, solid=None, dens=.8) for p, q in (((-w, 10), (-w, -640)), ((w, -640), (w, 10)))]; b.flat((-w, 300, -619), (2 * w, 0, 0), (0, -300, 0), 'black', wear=0)
    for z in (-540, -360, -180): [b.beam((s * (w - 8), 300, z), (s * (w - 8), 0, z), 34, 30, (0, 0, 1), CAP, **K) for s in (-1, 1)]; b.beam((-w, 284, z), (w, 284, z), 40, 34, (0, 1, 0), CAP2, **K); [lantern(b, (s * (w - 40), 270, z), 40, 2.8, reach=230, power=1.7) for s in (-1, 1)]
    for s in (-1, 1): b.beam((s * (w + 34), 330, 13), (s * (w + 34), 0, 13), 72, 66, (0, 0, 1), CAP, end=CAP, **K); tusk(b, (s * (w - 4), 300, 52), -190, 26, -s * .12, -.25, 'bone'); cloth(b, s * (w + 36), 296, 50, 58, 200); brazier(b, s * (w + 100), 0, 60, 1.25); b.box(s * (w + 100) - 20, 0, 40, s * (w + 100) + 20, 90, 80)
    b.beam((-w - 96, 338, 18), (w + 96, 338, 18), 84, 76, (0, 1, 0), CAP2, end=CAP, **K); spikes(b, [(x, 376, 40) for x in np.linspace(-w - 70, w + 70, 9)], 60, 10); b.frame()
    for a in W.FALLS:      # the head the fire comes out of, over the highest ring
        ringframe(b, W.OUT - 60, a, y4 + 480); [b.beam((s * 62, 210, 30), (s * 62, -10, 30), 60, 110, (0, 0, 1), CAP2, end=CAP, **K) for s in (-1, 1)]; b.beam((-110, 240, 40), (110, 240, 40), 150, 70, (0, 1, 0), CAP2, end=CAP, **K); [b.beam((s * 10, 280, 112), (s * 108, 330, 96), 50, 44, (0, 1, 0), CAP, end=CAP, **K) for s in (-1, 1)]; [b.flat((s * 54 - 22, 262, 117), (44, 0, 0), (0, -26, 0), 'hearth', wear=0) for s in (-1, 1)]; [tusk(b, (s * x, 205, 100), -h, 13, s * .03, -.1, 'bone') for s in (-1, 1) for x, h in ((26, 60), (66, 96))]; b.lamp((0, 120, 160), FIRE, 380, 2.4, False); b.frame()
    for j, (a, a1, y1) in enumerate(CABLES):      # what's dug goes over their heads to the column
        p, q = at(W.OUT - 150, a, y4 + 560), at(W.RC[4] + 40, a1, y4 + y1); b.tube([p, q], 4., 'rope', 5, dens=.6); d = (q - p) / np.linalg.norm(q - p); ringframe(b, W.OUT - 150, a, y4); b.beam((0, 600, 0), (0, 600, -150), 30, **PITCH); b.beam((0, 470, -140), (0, 590, -20), 18, **PITCH); b.frame(); ringframe(b, W.RC[4], a1, y4 + y1, True); b.beam((0, 14, -6), (0, 14, 60), 24, 26, (0, 1, 0), CAP, end=CAP, **K); b.frame()
        for e in (0, 1):
            bk = Build(7); bk.beam((0, -2, 0), (0, -52, 0), 5, skin=OLD, **K); bk.turned([(30, -52), (37, -56), (34, -92), (18, -114), (1, -118)], PLATE, 9, dens=.7); heap(bk, 0, 0, 30, 16, ('oregravel', 'coal')[e], -60, j + e); bk.tube([(0, 0, -5), (0, 0, 5)], 10, IRON, 8, up=(0, 1, 0), caps=(1, 1), cap=IRON, dens=.8); s_ = p + d * 120 if e == 0 else q - d * 60; t_ = q - d * 60 if e == 0 else p + d * 120; o = np.cross(d, (0, 1, 0)); dwell.moves(b, bk, s_, 0, 'shuttle', ex=float(t_[0]), ey=float(t_[1]), ez=float(t_[2]), pace=105 + 12 * j)
            break
    for k, a, t in ((1, 112, 1), (1, 246, 0), (3, 30, 1), (3, 205, 1)):      # carts on the track
        y = W.level(k); ringframe(b, W.RING[k] + W.RAIL, a, y + 7); prop_cart(b, ('coal', 'oregravel')[t]); b.box(-46, -7, -30, 46, 62, 30); b.frame()
    return b
CABLES = ((62, 60, 330), (128, 122, 330), (322, 318, 330), (232, 238, 330))       # from where to where, and how high over the last ring at the column
def prop_cart(b, load):
    A = [(-46, 66, 32), (46, 66, 32), (46, 66, -32), (-46, 66, -32)]; B = [(-34, 18, 22), (34, 18, 22), (34, 18, -22), (-34, 18, -22)]; [b.four(A[i], A[(i + 1) % 4], B[(i + 1) % 4], B[i], PLATE, two=True, **K) for i in range(4)]; [b.beam(A[i], A[(i + 1) % 4], 6, 6, skin=OLD, **K) for i in range(4)]; b.beam((-40, 13, 0), (40, 13, 0), 40, 9, (0, 1, 0), OLD, end=OLD, **K); heap(b, 0, 0, 34, 26, load, 58, 4)
    for x in (-22, 22): [b.tube([(x, 8, z - 3), (x, 8, z + 3)], 12, IRON, 10, up=(0, 1, 0), caps=(1, 1), cap=IRON, dens=.8) for z in (-20, 20)]
def whole_skin(V, F, n):
    """fewer triangles. A creature's skin is cut along its seams, and thinned like that it falls to shards: so it's sewn up first"""
    _, first, to = np.unique(np.round(V / (np.ptp(V[:, 1]) * 4e-4)).astype(int), axis=0, return_index=True, return_inverse=True); F = to.reshape(-1)[F]; F = F[(F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])]; return carve.thin(V[first], F, n)
def giants(s):
    """their fathers, in living rock: four who hold the column up out of the fire, and four over the city whom nobody has finished"""
    for i, (who, a) in enumerate((('hobnail', 0), ('dunt', 90), ('hobnail', 180), ('haul', 270), ('clinker', 45), ('hobnail', 135), ('haul', 225), ('dunt', 315))):
        V, N, F, C = shape_(who); V, F = whole_skin(V, F, 4600); q = V[F]; fn = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]); n = np.zeros_like(V); [np.add.at(n, F[:, j], fn) for j in range(3)]; n /= np.maximum(np.linalg.norm(n, axis=1), 1e-9)[:, None]; low = i < 4; k = 400 / V[:, 1].max() if low else 860 / V[:, 1].max(); M = yaw(180 - a if low else -a); X = (V * k) @ M.T + at(815 if low else W.OUT + 40, a, -72 if low else W.level(4) + 560); n = n @ M.T
        fire = np.exp(-np.maximum(X[:, 1], 0) / (420 if low else 2600)); d = at(1., a) * (1 if low else -1); L = np.array([.20, .20, .25]) * (.6 + .4 * n[:, 1:2]) + (np.clip(.30 - .55 * n[:, 1] + .35 * (n @ d), .03, 1) * fire * (1.15 if low else 1.0))[:, None] * np.array([1., .42, .14]); fa = np.abs(fn); ax = fa.argmax(1); T_ = X[F]; uv = np.stack([np.where((ax == 0)[:, None], T_[..., 2], T_[..., 0]), np.where((ax == 1)[:, None], T_[..., 2], -T_[..., 1])], -1) / 190; s.raw(X, F, uv, L, stone_(('#1c1a1a', '#4a4442', '#7c736e', '#a89c92', '#d8ccc0')), (0, 0))
def air(s):
    """fire that lies, falls and stands; what glows over it, and what's burnt and rises"""
    r = np.random.default_rng(9); s.water(LAVA_Y, -1320, 1320, -1320, 1320, 430, LAVA, c=1., n=12); D = lambda a: at(1., a + 90)
    for a in W.FALLS:
        x = at(1., a); s.pour(at(W.OUT - 4, a, W.level(4) + 600) - x * 40, at(W.RING[4] + W.WIDE - 16, a, W.level(4) - 22), W.CHUTE * .86, D(a), 330, 6, LAVA, 20)
        for k in (4, 3, 2, 1):
            y = W.level(k); R = W.RING[k]; w = W.CHUTE / 2; V = [at(q, a, y - 20) + D(a) * e * w for q in (R + W.WIDE, R - 8) for e in (-1, 1)]; s.raw(V, [(0, 1, 3), (0, 3, 2), (0, 3, 1), (0, 2, 3)], [(0, 0), (.35, 0), (0, 1.15), (.35, 1.15)], 1., heights.picture('pond', LAVA)[..., :3], (0, 5)); s.pour(at(R - 10, a, y - 20), at(R - 18, a, W.level(k - 1) - 22 if k > 1 else LAVA_Y), W.CHUTE * .9, D(a), 330, 6, LAVA, 16)
    s.mist([at(r.uniform(760, 1200), a, r.uniform(20, 160)) for a in r.uniform(0, 360, 34)], r.uniform(230, 460, 34), (1., .36, .10), .32); y = W.level(5)
    s.mist([(0, y + 700, 0)], [430], (1., .42, .12), .5, .8); s.burns = [((0, y + 570, 0), 620, 380, dict(tongues=9)), ((0, y + 980, 0), 1500, 330, dict(kind='smoke', inner='#8a6a5c', thick=230, drift=(260, 90)))]
    s.burns += [(p + [0, 14, 0], 330 + 90 * r.random(), 62 + 24 * r.random(), dict(kind='smoke', inner=('#8a746a', '#75645c', '#94796a')[i % 3], thick=235, drift=(30 * r.uniform(-1, 1), 30 * r.uniform(-1, 1)))) for i, p in enumerate(s.stacks)]
def whole():
    g = W.build(); s = Hold()
    for n, b in (('rock', rock()), ('floors', floors()), ('ways', ways(g)), ('bridges', bridges()), ('column', column()), ('houses', houses()), ('works', works())): s.set(b, n)
    giants(s); air(s); s.grey = g; return s
if __name__ == '__main__': whole().part(int(sys.argv[1]), sys.argv[2])
