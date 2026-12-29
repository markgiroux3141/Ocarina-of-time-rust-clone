"""A hollow of ground for buildings to stand in: ways trodden to their doors, hills all round, and a gap to the next country at either end."""
import contourpy
from scipy.ndimage import map_coordinates
from buildings.site import *
from land import along, curve, lerp_keys
class Land:
    """R: how far the hills begin; gaps: {name: (bearing in degrees as yaw's: 0 to +z, 90 to +x, where it leads)}; pond: (x, z, radius, how high)"""
    def __init__(s, site, R=900., hills=(230, 340), gaps={}, pond=None, seed=1, waves=16., n=46, look={}, steep=(-40, 250), wide=44., cliff=2.4, dens=.62):
        s.cliff, s.dens = cliff, dens
        s.site, s.R, s.hills, s.pond, s.seed, s.waves, s.n, s.look, s.steep = site, R, hills, pond, seed, waves, n, look, steep; s.half = R + 430; s.ways, s.pads, s.gaps = [], [], {}
        for nm, (a, to) in gaps.items():
            f = lambda r, a=a: np.radians(a + max(r - R * .62, 0) * .062); P = [(np.sin(f(r)) * r, np.cos(f(r)) * r) for r in np.linspace(130, R + 400, 9)]; s.ways.append([(x, z, wide) for x, z in curve(P)]); at = lambda r: vec(np.sin(f(r)) * r, 0, np.cos(f(r)) * r); s.gaps[nm] = (at(R + 235), unit_(at(R + 270) - at(R + 200)), at(R + 90), to)
    def way(s, *P, w=26.): s.ways.append([(x, z, w) for x, z in curve(P)]); return s
    def pad(s, x, z, r): s.pads.append((x, z, r)); return s
    def path(s, x, z): return along(np.asarray(x, float), np.asarray(z, float), s.ways) if s.ways else np.full(np.shape(x), 1e4)
    def shape(s, x, z):
        x, z = np.asarray(x, float), np.asarray(z, float); P = np.stack([x, 0 * x, z], -1); r = np.hypot(x, z) + 85 * noise(P, 420, 2, s.seed) ; d = s.path(x, z); flat = sm(0, 120, d)
        for a, c, q in s.pads: flat = flat * sm(q * .9, q + 130, np.hypot(x - a, z - c))
        big = max([l[0][2] for l in s.ways] + [0]); gate = along(x, z, [l for l in s.ways if l[0][2] == big]) if big else 1e4; h = s.waves * (noise(P, 260, 3, s.seed + 1) + .25) * flat; top = s.hills[0] + (s.hills[1] - s.hills[0]) * (.5 + .5 * noise(P, 520, 2, s.seed + 2)); h = h + top * sm(s.R + s.steep[0], s.R + s.steep[1], r) * sm(8, 150, gate)
        if s.pond: a, c, q, y = s.pond; e = np.hypot(x - a, z - c) + 40 * noise(P, 170, 2, s.seed + 3); h = h - (h + 78 - y) * sm(q + 34, q - 60, e)
        return h
    def make(s):
        """call it once all stands: the ground, and the walls nobody sees"""
        k = np.linspace(-1, 1, s.n + 1); s.H = s.shape(*s.out(*np.meshgrid(k, k))); s.site.ground = s.at; g = Build(5)
        def P(u, v): x, z = s.out(u * 2 - 1, v * 2 - 1); return np.stack([x, s.high(u * s.n, v * s.n), z], -1)
        g.add(Chart(P, (2.3 * s.half, 2.3 * s.half), 'ground', (k + 1) / 2, (k + 1) / 2, solid='ground', wear=0, dens=s.dens, path=s.path, pond=s.pond, k=.34, **s.look))
        if s.pond: a, c, q, y = s.pond; q += 130; g.flat((a - q, y, c - q), (2 * q, 0, 0), (0, 0, 2 * q), ('water', s.look.get('water', {})), wear=0, dens=.55, clear=True, solid='water')
        k = np.linspace(-s.half, s.half, 121); X, Z = np.meshgrid(k, k); free = np.maximum(s.R + 60 - np.hypot(X, Z) - 85 * noise(np.stack([X, 0 * X, Z], -1), 420, 2, s.seed), 0 * X - 1e4); big = max([l[0][2] for l in s.ways] + [0]); gate = along(X, Z, [l for l in s.ways if l[0][2] == big]) if big else 0 * X + 1e4; free = np.maximum(free, np.where(np.hypot(X, Z) < s.R + 345, 14 - gate, -60))
        for L in contourpy.contour_generator(k, k, free).lines(0):
            if len(L) < 12: continue
            q = [L[0]]
            for i in range(1, len(L)): (np.hypot(*(L[i] - q[-1])) > 85 or i == len(L) - 1) and q.append(L[i])
            for a, b in zip(q, q[1:]):
                m = (a + b) / 2; t = unit_(b - a); nrm = np.array([-t[1], t[0]]); lo = float(np.interp(0, [0, 1], [min(s.at(*a), s.at(*b)), 0])) - 40; inside = lambda p: map_coordinates(free, [[(p[1] + s.half) / (k[1] - k[0])], [(p[0] + s.half) / (k[1] - k[0])]], order=1)[0]
                if inside(m + nrm * 12) < inside(m - nrm * 12): a, b = b, a
                b, a = (a, b); g.flat((a[0], lo + 480, a[1]), (b[0] - a[0], 0, b[1] - a[1]), (0, -480, 0), 'black', draw=False, solid='wall_nograb')
        s.site.add(g, np.eye(3), vec(0, 0, 0), vec(0, 0, 0), dict(moss=0, sand=0, snow=0, green=0), 'ground')
        for nm, (p, out, back, to) in s.gaps.items():
            f = bearing(out); y = lambda q: float(s.at(q[0], q[2])); s.site.spawns[nm] = dict(at=[round(float(back[0]), 1), round(y(back) + 1, 1), round(float(back[2]), 1)], facing=round((f + 180) % 360, 1), walks_in=True); s.site.things.append(dict(id='to_' + nm, prefab='exits/box', at=[round(float(p[0]), 1), round(y(p), 1), round(float(p[2]), 1)], facing=f, settings=dict(to=to, size=[190, 160, 40])))
        return s
    # its net: a square drawn out to a disc, its lines closer together and its picture finer where the hills go up
    def rings(s): r = np.array([0, s.R - 130, s.R - 60, s.R + 300, s.half]); d = np.array([1., 1.5, s.cliff, 1.]); c = np.concatenate([[0], np.cumsum(np.diff(r) * d)]); return c / c[-1], r
    def out(s, a, b):
        a, b = np.asarray(a, float), np.asarray(b, float); w = np.abs(a) > np.abs(b); m = np.where(w, a, b); o = np.where(w, b, a) / np.where(m == 0, 1, m) * np.pi / 4; c, r = s.rings(); q = np.sign(m) * np.interp(np.abs(m), c, r); return np.where(w, q * np.cos(o), q * np.sin(o)), np.where(w, q * np.sin(o), q * np.cos(o))
    def back(s, x, z):
        w = np.abs(x) > np.abs(z); m = np.where(w, x, z); o = np.arctan(np.where(w, z, x) / np.where(m == 0, 1, m)) / (np.pi / 4); c, r = s.rings(); q = np.sign(m) * np.interp(np.hypot(x, z), r, c); return np.where(w, q, q * o), np.where(w, q * o, q)
    def high(s, u, v): u, v = np.clip(u, 0, s.n - 1e-6), np.clip(v, 0, s.n - 1e-6); j, i = u.astype(int), v.astype(int); a, b = u - j, v - i; H = s.H; A, B, C, D = H[i, j], H[i, j + 1], H[i + 1, j + 1], H[i + 1, j]; return np.where(a > b, A + (B - A) * a + (C - B) * b, A + (D - A) * b + (C - D) * a)
    def at(s, x, z):
        """how high the ground is there, on its triangles"""
        a, b = s.back(np.asarray(x, float), np.asarray(z, float)); return s.high((a + 1) / 2 * s.n, (b + 1) / 2 * s.n)
    def scatter(s, kinds, n, seed, r0=0, r1=None, clear=60, apart=90, sink=3, big=None):
        """kinds: things that make a Build from a seed; put where there's room"""
        r = np.random.default_rng(seed); r1 = r1 or s.R + 250; put = getattr(s, '_put', []); s._put = put; done = 0
        for t in range(n * 40):
            if done == n: break
            a, q = r.uniform(0, 2 * np.pi), np.sqrt(r.uniform(r0 ** 2, r1 ** 2)); x, z = np.sin(a) * q, np.cos(a) * q
            if s.path(x, z) < clear or any(np.hypot(x - a_, z - c) < p + clear for a_, c, p in s.pads) or any(np.hypot(x - a_, z - c) < max(apart, p) for a_, c, p in put) or (s.pond and np.hypot(x - s.pond[0], z - s.pond[1]) < s.pond[2] + 45 + clear * .4): continue
            put.append((x, z, apart)); s.site.put(kinds[done % len(kinds)](seed * 50 + done), (x, float(s.at(x, z)) - sink, z), r.uniform(0, 360), f'wild{seed}_{done}', dict(moss=.25) if s.site.weather['moss'] else None); done += 1
        return s
def unit_(a): return np.asarray(a, float) / max(np.linalg.norm(a), 1e-9)
