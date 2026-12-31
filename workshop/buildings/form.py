"""What a building is made of: charts. A chart is one piece of surface with a picture of its own, given as a function from
(u, v), right and down as one looks at it from outside, to a point. What it's made of is a skin (skins.py); the light, the dirt
and the moss come when it stands somewhere (site.py). Axes are the game's: x east, y up, z south. A building stands on y = 0, its front looks to +z."""
import numpy as np
DENS = .55          # texels a unit
def vec(*a): return np.array(a, float)
def unit(a): a = np.asarray(a, float); return a / max(np.linalg.norm(a), 1e-9)
def yaw(d):
    """turned d degrees: 0 looks to +z, 90 to +x"""
    a = np.radians(d); return np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
class Chart:
    """P(u, v): points; dim: how wide and high it is in units; us, vs: where its net has lines; polys: convex pieces of it in (u, v), in place of a net;
    skip: (u0, u1, v0, v1) left out; flat: one way it all looks; solid: what it is to walk on or bump into, None: nothing"""
    def __init__(s, P, dim, skin, us=(0, 1), vs=(0, 1), polys=None, skip=(), flat=None, solid=None, dens=1., two=False, wear=1., draw=True, **k):
        s.P, s.size, s.skin, s.us, s.vs, s.polys, s.skip, s.flat, s.solid, s.dens, s.two, s.wear, s.draw, s.k = P, dim, skin, np.asarray(us, float), np.asarray(vs, float), polys, skip, flat, solid, dens, two, wear, draw, k
        s.M, s.at = np.eye(3), np.zeros(3)
    def pts(s, u, v): return s.P(np.asarray(u, float), np.asarray(v, float)) @ s.M.T + s.at
    def moved(s, M, at): c = object.__new__(Chart); c.__dict__.update(s.__dict__); c.M = M @ s.M; c.at = M @ s.at + at; return c
    def mesh(s):
        """points, triangles, and where they are on the picture"""
        if s.polys is not None:
            uv, F = [], []
            for p in s.polys:
                p = np.array(p, float); a = np.roll(p, -1, 0); area = (p[:, 0] * a[:, 1] - a[:, 0] * p[:, 1]).sum(); p = p if area < 0 else p[::-1]; n = len(uv); uv += p.tolist(); F += [[n, n + i, n + i + 1] for i in range(1, len(p) - 1)]
            uv, F = np.array(uv), np.array(F)
        else:
            U, V = np.meshgrid(s.us, s.vs); uv = np.stack([U.ravel(), V.ravel()], -1); w = len(s.us); F = []
            for i in range(len(s.vs) - 1):
                for j in range(w - 1):
                    m = (s.us[j] + s.us[j + 1]) / 2, (s.vs[i] + s.vs[i + 1]) / 2
                    if any(a < m[0] < b and c < m[1] < d for a, b, c, d in s.skip): continue
                    A, B, C, D = i * w + j, i * w + j + 1, (i + 1) * w + j + 1, (i + 1) * w + j; F += [[A, D, C], [A, C, B]]
            F = np.array(F)
        V = s.pts(uv[:, 0], uv[:, 1]); q = V[F]; ok = np.linalg.norm(np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]), axis=1) > 1e-3; return V, F[ok], uv
class Build:
    """a building being made: its charts, and what stands at it"""
    def __init__(s, seed=1): s.r = np.random.default_rng(seed); s.seed = seed; s.charts = []; s.doorways = []; s.lamps = []; s.things = []; s.boxes = []; s.movers = []; s.M, s.at = np.eye(3), np.zeros(3)
    def frame(s, at=(0, 0, 0), turn=0., M=None): s.at = np.array(at, float); s.M = yaw(turn) if M is None else M; return s
    def add(s, c): s.charts.append(c.moved(s.M, s.at)); return s
    def low(s, y=120.):
        """nothing above y can be bumped into: for a crowded place, where nobody gets up there"""
        for i, c in enumerate(s.charts):
            if c.solid and c.draw and len(c.mesh()[0]) and c.mesh()[0][:, 1].min() > y: c = c.moved(np.eye(3), np.zeros(3)); c.solid = None; s.charts[i] = c
        return s
    def w(s, p): return s.M @ np.asarray(p, float) + s.at
    # ---- flat
    def flat(s, O, R, D, skin, polys=None, **k):
        """a flat piece: from its upper left corner O along R (right) and D (down). polys: in units from O"""
        O, R, D = vec(*O), vec(*R), vec(*D); w, h = np.linalg.norm(R), np.linalg.norm(D)
        if min(w, h) < 1e-3: return s      # it runs to a point
        p = None if polys is None else [[(x / w, y / h) for x, y in q] for q in polys]
        return s.add(Chart(lambda u, v: O + u[..., None] * R + v[..., None] * D, (w, h), skin, polys=p, **k))
    def wall(s, a, b, y0, y1, skin, holes=(), gable=0., solid='wall_nograb', **k):
        """upright, from a to b (x, z) as one looks at it from outside, left to right. holes: (along, up, wide, high); gable: how much higher its middle is"""
        a, b = vec(a[0], 0, a[1]), vec(b[0], 0, b[1]); L = np.linalg.norm(b - a); H = y1 - y0; T = H + gable; at = 0.; polys = []
        for x, y, w, h in sorted(holes):
            polys.append([(at, gable), (x, gable), (x, T), (at, T)])
            if y > 1e-6: polys.append([(x, T - y), (x + w, T - y), (x + w, T), (x, T)])
            if y + h < H - 1e-6: polys.append([(x, gable), (x + w, gable), (x + w, T - y - h), (x, T - y - h)])
            at = x + w
        polys.append([(at, gable), (L, gable), (L, T), (at, T)])
        if gable: polys.append([(0, gable), (L / 2, 0), (L, gable)])
        return s.flat(a + [0, y1 + gable, 0], b - a, (0, -T, 0), skin, polys, solid=solid, **k)
    def four(s, a, b, c, d, skin, us=(0, 1), vs=(0, 1), skip=(), bulge=0., **k):
        """a piece between four corners: upper left, upper right, lower right, lower left, as one looks at it. skip: left out, in 0 to 1"""
        a, b, c, d = map(lambda p: vec(*p), (a, b, c, d)); n = unit(np.cross(d - a, b - a)); f = lambda u, v: (a * (1 - u) + b * u) * (1 - v) + (d * (1 - u) + c * u) * v
        return s.add(Chart(lambda u, v: f(u[..., None], v[..., None]) + n * (bulge * np.sin(np.pi * u) * np.sin(np.pi * v))[..., None], ((np.linalg.norm(b - a) + np.linalg.norm(c - d)) / 2, (np.linalg.norm(d - a) + np.linalg.norm(c - b)) / 2), skin, us, vs, skip=skip, seed=s.r.uniform(0, 1000), **k))
    def patch(s, P, dim, skin, nu=8, nv=8, **k): return s.add(Chart(P, dim, skin, np.linspace(0, 1, nu + 1), np.linspace(0, 1, nv + 1), seed=s.r.uniform(0, 1000), **k))
    # ---- along a path
    def beam(s, p, q, w, d=None, up=(0, 1, 0), skin='timber', end='sawn', bend=0., taper=1., n=1, solid=None, ends=(1, 1), **k):
        """squared wood from p to q: w across, d the other way (nearest to up). bend: how far its middle sags"""
        p, q = vec(*p), vec(*q); d = d or w; t = unit(q - p); u = np.array(up, float); u = u if abs(unit(u) @ t) < .95 else vec(0, 0, 1); A = unit(u - (u @ t) * t); B = np.cross(A, t); L = np.linalg.norm(q - p); n = max(n, 3 if bend else 1); sd = s.r.uniform(0, 1000); down = vec(0, -1, 0)
        c = lambda v: p + v[..., None] * (q - p) + (bend * 4 * v * (1 - v))[..., None] * down; g = lambda v: 1 + (taper - 1) * v
        for X, Y, a, b in ((A, B, d / 2, w / 2), (B, -A, w / 2, d / 2), (-A, -B, d / 2, w / 2), (-B, A, w / 2, d / 2)):
            s.add(Chart(lambda u, v, X=X, Y=Y, a=a, b=b: c(v) + (g(v) * a)[..., None] * X + ((2 * u - 1) * b * g(v))[..., None] * Y, (2 * b, L), skin, vs=np.linspace(0, 1, n + 1), solid=solid, seed=sd, **k))
        for e, X, z, m in ((ends[0], -t, 0., p), (ends[1], t, 1., q)):
            if e: G = g(np.array(z)); Rr = B * w * G; Dn = np.cross(unit(Rr), X) * d * G; O = m - Rr / 2 - Dn / 2; s.flat(O, Rr, Dn, end, seed=sd, **k)
        return s
    def tube(s, path, r, skin, sides=10, up=None, rough=None, solid=None, caps=(0, 0), cap='sawn', skip=(), us=None, vs=None, turn=0., inward=False, arc=None, **k):
        """a skin round a path. r: one radius, one for each point, or a function of (angle, 0 to 1 along); angle 0 looks to +z on one that stands.
        rough(points) pushes it out. Give the path of something that stands from the top down"""
        path = np.array(path, float); m = len(path); sg = np.linalg.norm(np.diff(path, axis=0), axis=1); at = np.concatenate([[0], np.cumsum(sg)]); L = at[-1]; at = at / L; T_ = np.gradient(path, at, axis=0) if m > 2 else np.repeat([path[1] - path[0]], 2, 0); T_ = T_ / np.linalg.norm(T_, axis=1)[:, None]; A = np.zeros((m, 3)); u0 = vec(0, 0, 1) if up is None else vec(*up)
        if abs(unit(u0) @ T_[0]) > .95: u0 = vec(0, 1, 0)
        for i in range(m): u0 = unit(u0 - (u0 @ T_[i]) * T_[i]); A[i] = u0
        ip = lambda v, X: np.stack([np.interp(v, at, X[:, j]) for j in range(3)], -1); rr = r if callable(r) else (lambda a, v: np.interp(v, at, np.broadcast_to(np.asarray(r, float), (m,)))); a0, a1 = arc or (-180, 180); sg_ = -1 if inward else 1
        def P(u, v):
            a = np.radians(a0 + (a1 - a0) * (1 - u if inward else u) + turn); c, x, t = ip(v, path), ip(v, A), ip(v, T_); y = np.cross(x, t); n = np.cos(a)[..., None] * x + np.sin(a)[..., None] * y; R = np.broadcast_to(rr(a, v), np.shape(v)); o = c + n * R[..., None]
            return o + n * rough(o)[..., None] if rough else o
        q = np.linspace(0, 1, 33); mean = float(np.mean(rr(np.radians(np.linspace(-180, 180, 33)), q))); big = float(np.max(rr(np.radians(np.linspace(-180, 180, 33))[:, None] * np.ones((1, 33)), q[None] * np.ones((33, 1)))))
        s.add(Chart(P, (2 * np.pi * (mean + big) / 2 * (a1 - a0) / 360, L), skin, us=np.linspace(0, 1, sides + 1) if us is None else us, vs=at if vs is None else vs, skip=skip, solid=solid, seed=s.r.uniform(0, 1000), **k))
        for e, i, sgn in ((caps[0], 0, -1), (caps[1], m - 1, 1)):
            def edge(a, v=float(i > 0), i=i, sgn=sgn):          # as uneven as the skin that ends there
                a = sgn * a; R = np.broadcast_to(rr(a, np.full(np.shape(a), v)), np.shape(a)); return R + rough(path[i] + (np.cos(a)[..., None] * A[i] + np.sin(a)[..., None] * np.cross(A[i], T_[i])) * R[..., None]) if rough and not turn else R
            if e: s.disc(path[i], sgn * T_[i], edge, cap, A[i], sides, solid=solid, **k)
        return s
    def disc(s, c, n, r, skin, up=(0, 0, 1), sides=10, solid=None, **k):
        """a flat round end. r: a radius, or a function of the angle"""
        c, n = vec(*c), unit(n); A = unit(np.array(up, float) - (np.array(up, float) @ n) * n); a = np.radians(np.linspace(-180, 180, sides + 1))[:-1]; R = np.broadcast_to(r(a) if callable(r) else r, a.shape); m = float(R.max()); Rt = np.cross(A, n); Dn = -A
        return s.flat(c - Rt * m - Dn * m, Rt * 2 * m, Dn * 2 * m, skin, [[(m + R[i] * np.sin(a[i]), m - R[i] * np.cos(a[i])) for i in range(len(a))]], solid=solid, **k)
    def lathe(s, prof, skin, sides=16, at=(0, 0), **k):
        """turned about an upright line: prof [(radius, height)] from the top down"""
        p = np.array(prof, float); return s.tube(np.stack([0 * p[:, 0] + at[0], p[:, 1], 0 * p[:, 0] + at[1]], -1), p[:, 0], skin, sides, **k) if (np.diff(p[:, 1]) < 0).all() else s.turned(p, skin, sides, at, **k)
    def turned(s, prof, skin, sides=16, at=(0, 0), rough=None, us=None, wob=None, **k):
        """the same for an outline that goes in and out as it likes: seen from outside if it goes down the outside. wob(angle, along): the radius times that"""
        p = np.array(prof, float); d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))]); L = d[-1]; d = d / L
        def P(u, v):
            a = np.radians(-180 + 360 * u); r = np.interp(v, d, p[:, 0]) * (wob(a, v) if wob else 1); o = np.stack([at[0] + r * np.sin(a), np.interp(v, d, p[:, 1]), at[1] + r * np.cos(a)], -1); return o + rough(o)[..., None] * np.stack([np.sin(a), 0 * a, np.cos(a)], -1) if rough else o
        return s.add(Chart(P, (2 * np.pi * p[:, 0].max() * .8, L), skin, us=np.linspace(0, 1, sides + 1) if us is None else us, vs=d, seed=s.r.uniform(0, 1000), **k))
    # ---- roofs
    def roof(s, a, b, c, d, skin, thick=9., sag=0., kick=0., edge='timber', under='planks', nu=6, nv=5, solid='wood', wavy=0., **k):
        """one slope: a, b its ridge from left to right as one looks at it from outside, c, d its eaves below them. sag: how far the ridge hangs through; kick: how hollow the slope is"""
        a, b, c, d = map(lambda p: vec(*p), (a, b, c, d)); n = unit(np.cross((c - a) + (d - b), b - a)); sd = s.r.uniform(0, 1000)
        def top(u, v):
            u_, v_ = u[..., None], v[..., None]; p = (a * (1 - u_) + b * u_) * (1 - v_) + (c * (1 - u_) + d * u_) * v_; return p + (-(sag * 4 * u * (1 - u) * (1 - v)) - kick * np.sin(np.pi * v ** .8) + wavy * np.sin(u * 9 + sd) * v)[..., None] * vec(0, 1, 0)
        low = lambda u, v: top(u, v) - n * thick; W, H = np.linalg.norm(b - a) * .5 + np.linalg.norm(d - c) * .5, np.linalg.norm(c - a) * .5 + np.linalg.norm(d - b) * .5; us, vs = np.linspace(0, 1, nu + 1), np.linspace(0, 1, nv + 1); one = np.ones_like
        s.add(Chart(top, (W, H), skin, us, vs, solid=solid, seed=sd, **k)); s.add(Chart(lambda u, v: low(1 - u, v), (W, H), under, us, vs, solid='wall_nograb', seed=sd, dens=.8, along='u'))
        s.add(Chart(lambda u, v: top(u, one(v)) - n * (v * thick)[..., None], (W, thick), edge, us, (0, 1), solid='wall_nograb', seed=sd, along='u'))
        s.add(Chart(lambda u, v: top(0 * u, u) - n * (v * thick)[..., None], (H, thick), edge, vs, (0, 1), seed=sd + 1, along='u')); s.add(Chart(lambda u, v: top(one(u), 1 - u) - n * (v * thick)[..., None], (H, thick), edge, vs, (0, 1), seed=sd + 2, along='u'))
        return s
    def card(s, top, w, h, turn, skin, lean=0., **k):
        """an upright picture with holes in it, seen from both sides; top: the middle of its upper edge"""
        R = yaw(turn); r = R @ vec(w, 0, 0); d = R @ vec(0, -h * np.cos(np.radians(lean)), h * np.sin(np.radians(lean))); return s.flat(vec(*top) - r / 2, r, d, skin, two=True, seed=s.r.uniform(0, 1000), **k)
    # ---- what it has besides
    def box(s, x0, y0, z0, x1, y1, z1, surface='wall_nograb'):
        """only bumped into"""
        s.boxes.append((np.array([[x, y, z] for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)], float) @ s.M.T + s.at, surface)); return s
    def mover(s, id_, build, at, script, **values):
        """a part that moves: a Build of its own, about its own middle, and the script that moves it"""
        s.movers.append(dict(id=id_, build=build, at=s.w(at), script=script, values=values)); return s
    def lamp(s, p, col=(1., .62, .30), reach=90., power=1., thing=True): s.lamps.append((s.w(p), np.array(col, float) * power, reach, thing)); return s
    def doorway(s, at, turn=0., name='door', open_=False, w=60., h=100., step=0., dark='gloom', walks=True):
        """the hollow behind a hole in a wall, 60 wide and 100 high, and the door that stands in it. at: the middle of its sill, at the wall's face; walks: whoever comes out takes a few steps, which is no good on a narrow deck"""
        M, o = s.M, s.at; s.frame(s.w(at), 0, M @ yaw(turn)); D = 78.; k = dict(solid='wall_nograb', wear=.6)
        s.flat((-w / 2, h, 0), (0, 0, -D), (0, -h, 0), dark, **k); s.flat((w / 2, h, -D), (0, 0, D), (0, -h, 0), dark, **k); s.flat((-w / 2, h, 0), (w, 0, 0), (0, 0, -D), dark, **k); s.flat((-w / 2, 0, -D), (w, 0, 0), (0, 0, D), dark, solid='wood'); s.flat((-w / 2, h, -D), (w, 0, 0), (0, -h, 0), 'black', solid='wall_nograb')
        if not open_: s.flat((-w / 2, h, -21), (w, 0, 0), (0, -h, 0), 'black', draw=False, solid='wall_nograb')      # right behind the door, or the camera backs in there when he comes through
        s.doorways.append(dict(name=name, at=s.w((0, 0, -20)), front=s.w((0, 0, 30 + step)), out=s.M @ vec(0, 0, 1), open=open_, exit=s.w((0, 0, -52)), size=(w, h), walks=walks)); s.frame(o, 0, M); return s
