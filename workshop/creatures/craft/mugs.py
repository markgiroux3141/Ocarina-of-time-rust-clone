"""Faces with bones in them: modelled in clay, skinned by rays with few triangles, and the clay's folds and shade painted into the picture.
For people who aren't pretty. person(..., mug=f) calls f(b, o) in place of the usual head; f makes a Mug, models on it, and builds it.
A head has its own frame: y 0 at the eyes, about 5.5 to each side, the chin near -7, the crown near 8; it looks to +z, its left is +x."""
from people import *
from scipy.ndimage import gaussian_filter, map_coordinates, zoom, maximum_filter
sm = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
unit = lambda a: np.asarray(a, float) / np.maximum(np.linalg.norm(a, axis=-1, keepdims=True), 1e-9)
def seen(p, d, far=9.): return V(*p), unit(V(*d)), far
class Clay:
    """soft shapes that melt into each other. k: how softly; cut: taken away instead"""
    def __init__(s): s.ops = []
    def cone(s, a, b, ra, rb=None, k=1., cut=False): s.ops.append(('c', V(*a), V(*b), ra, ra if rb is None else rb, k, cut)); return s
    def path(s, P, r, k=.6, cut=False): r = np.broadcast_to(r, len(P)); [s.cone(P[i], P[i + 1], r[i], r[i + 1], k, cut) for i in range(len(P) - 1)]; return s
    def ell(s, c, r, k=1., cut=False, turn=(0, 0, 0)): s.ops.append(('e', V(*c), np.broadcast_to(np.array(r, float), 3), rot(*turn), None, k, cut)); return s
    def dist(s, P):
        if P.ndim < 3 or P.shape[0] * P.shape[1] < 3000: return s.near(P, s.ops)
        # a picture's worth of points: in squares, each with only what's close to it
        D = np.empty(P.shape[:-1]); mid = np.array([(o[1] + o[2]) / 2 if o[0] == 'c' else o[1] for o in s.ops]); big = np.array([np.linalg.norm(o[1] - o[2]) / 2 + max(o[3], o[4]) if o[0] == 'c' else o[2].max() for o in s.ops])
        for i in range(0, P.shape[0], 32):
            for j in range(0, P.shape[1], 32): q = P[i:i + 32, j:j + 32]; c = q.reshape(-1, 3).mean(0); far = np.linalg.norm(q - c, axis=-1).max(); D[i:i + 32, j:j + 32] = np.minimum(s.near(q, [s.ops[z] for z in np.nonzero(np.linalg.norm(mid - c, axis=1) - big - far < 3.5)[0]]), 2.4)
        return D
    @staticmethod
    def near(P, ops):
        D = np.full(P.shape[:-1], 40.)
        for kind, a, b, c, d, k, cut in ops:
            if kind == 'c': ab = b - a; q = P - a; t = np.clip(q @ ab / max(ab @ ab, 1e-9), 0, 1); v = np.linalg.norm(q - t[..., None] * ab, axis=-1) - (c + (d - c) * t)
            else: q = (P - a) @ c; k0 = np.linalg.norm(q / b, axis=-1); v = k0 * (k0 - 1) / np.maximum(np.linalg.norm(q / b ** 2, axis=-1), 1e-6)
            if cut: h = np.maximum(k - np.abs(D + v), 0) / k; D = np.maximum(D, -v) + h * h * k / 4
            else: h = np.maximum(k - np.abs(D - v), 0) / k; D = np.minimum(D, v) - h * h * k / 4
        return D
    def meet(s, O, D, far=14., n=30, t0=None):
        """how far along each ray the skin is, coming from outside"""
        t = np.full(O.shape[:-1], float(far)) if t0 is None else t0
        for _ in range(n):
            d = s.dist(O + D * t[..., None]); t = np.maximum(t - .92 * d, .02)
            if np.abs(np.where(t > .02, d, 0)).max() < .012: break
        return t
    def out(s, P, h=.12): return unit(np.stack([s.dist(P + np.eye(3)[i] * h) - s.dist(P - np.eye(3)[i] * h) for i in range(3)], -1))
    def hollow(s, P, N): return np.clip(1 - sum(w * np.clip((r - s.dist(P + N * r)) / r, 0, 1.5) for r, w in ((.35, .20), (.9, .30), (2.2, .34))), .12, 1)
class Rays:
    """rows of rays round an axis: (where on the axis each row begins, how steeply it rises) and the way round for each column, in degrees"""
    def __init__(s, at, axis=(0, 1, 0), front=(0, 0, 1)): s.at = V(*at); s.a = unit(V(*axis)); f = V(*front); s.f = unit(f - s.a * (f @ s.a)); s.s = np.cross(s.a, s.f)
    def __call__(s, h, e, th): e, th = np.radians(e), np.radians(th); h, e, th = np.broadcast_arrays(h, e, th); D = (np.cos(e) * np.cos(th))[..., None] * s.f + (np.cos(e) * np.sin(th))[..., None] * s.s + np.sin(e)[..., None] * s.a; return s.at + h[..., None] * s.a, D
class Mug(Clay):
    def __init__(s, b, o, at=(0, 0, 0), turn=(0, 0, 0), k=1., skin=None, chin=-7., seed=1, blotch=.10):
        super().__init__(); s.b, s.o, s.k, s.seed, s.chin = b, o, k, seed, chin; s.O = V(at[0], o['chinY'] - chin * k + at[1], o['zc'] + at[2]); s.M = rot(*turn); s.sk = hexof(skin or o['skin']); s.tints = []; s.marks = []; s.blotch = blotch; s.nose_ = Clay(); s.axis = Rays((0, 0, 0)); s.lower = chin + 2.4; s.seam = None
        g = gaussian_filter(np.random.default_rng(seed).normal(0, 1, (40,) * 3), 1.5); s.g1 = g / g.std(); g = gaussian_filter(np.random.default_rng(seed + 9).normal(0, 1, (40,) * 3), .8); s.g2 = g / g.std(); [b.pics.pop(n, None) for n in ('face', 'nose')]
        i = [j for j, n in enumerate(b.B) if n == 'head']; b.P[i[0] - len(i):i[0]] = [p * [1, 0, 1] + V(0, o['ys'] - 2.4, .8) for p in b.P[i[0] - len(i):i[0]]]; c = np.mean([b.P[j] for j in i], 0); z = s.w((0, chin + 2.6, -1.4)); b.P = [z + (p - c) * .82 if b.B[j] == 'head' else p for j, p in enumerate(b.P)]      # the neck's upper end goes where the head has gone
        for q in 'LR':      # and a thick arm's hand starts as wide as the arm ends
            H = b.at['hand' + q]; d = unit(H - b.at['fore' + q]); b.P = [H + d * ((p - H) @ d - .3) + (p - H - d * ((p - H) @ d)) * max(1, o['arm'] * .80) if n == 'hand' + q and (p - H) @ d < .5 * o['limb'] else p for n, p in zip(b.B, b.P)]
    def w(s, P): return s.O + s.k * (np.asarray(P, float) @ s.M.T)
    def tint(s, c, r, col, a=.6, soft=.6): s.tints.append((V(*c), np.broadcast_to(np.array(r, float), 3), hexof(col), a, soft)); return s
    def two(s, f): f(1); f(-1); return s
    # ---- the head's rays: one number for the height, -90 degrees under the chin to 90 at the crown
    def ray(s, q, th): q, th = np.broadcast_arrays(np.asarray(q, float), np.asarray(th, float)); return s.axis(np.clip(q, s.lower, 3.), np.where(q > 3, (q - 3) * 15., np.where(q < s.lower, (q - s.lower) * 15., 0.)), th)
    def on(s, th, q, off=0.): O, D = s.ray(q, th); return O + D * (s.meet(O, D) + off)[..., None]
    def front(s, x, y, off=0.): O = V(x, y, 0); D = V(0, 0, 1); return O + D * (s.meet(O, D) + off)
    # ---- colour
    def hue(s, P, N, clay, light=1.):
        n = lambda g, z: map_coordinates(g, np.moveaxis(P * z + 20, -1, 0), order=1, mode='wrap'); a, c = n(s.g1, 1.1), n(s.g2, 2.4); C = np.ones(P.shape) * s.sk; C = C * (1 + s.blotch * .55 * c)[..., None]; m = np.clip(a * .8 - .2, 0, 1)[..., None] * s.blotch * 5; C = C * (1 - m * [.02, .22, .24]); m = np.clip(-a * .8 - .3, 0, 1)[..., None] * s.blotch * 3; C = C * (1 - m * [.18, .12, .14])
        for c_, r, col, k, soft in s.tints: m = (sm(1 + soft, 1 - soft, np.linalg.norm((P - c_) / r, axis=-1)) * k)[..., None]; C = C * (1 - m) + col * m
        ao = clay.hollow(P, N); l = np.clip(N @ unit(V(.18, .75, .62)), -.4, 1); sh = ao * (.80 + .30 * l * light); return np.clip(C * np.maximum(sh, .05)[..., None] ** np.array([.88, 1.04, 1.08]), 0, 1)
    def picture(s, name, rays, q, th, clay, both, w, h, paint=None, far=14., edge=None):
        """rays(q, th) between the mesh's own, so the picture lies where the corners are. q, th: for each row and column of texels"""
        p = Pic(w, h, seed=s.seed, wrap=''); K = p.K = 2; yy, xx = np.mgrid[0:h * K, 0:w * K]; U, Vv = (xx + .5) / (w * K), (yy + .5) / (h * K); Q, T = q(U, Vv), th(U, Vv); O, D = rays(Q, T); c = maximum_filter(clay.meet(O[::4, ::4], D[::4, ::4], far), 3); c = map_coordinates(c, np.mgrid[0:h * K, 0:w * K] / 4., order=1, mode='nearest'); t = clay.meet(O, D, n=7, t0=c + .25); P = O + D * t[..., None]; N = clay.out(P)
        p.x, p.y = P[..., 0], P[..., 1]; p.P, p.N, p.T, p.Q = P, N, T, Q; p.mode = ('nearest', 'nearest'); p.r = np.random.default_rng(s.seed); p.a = np.ones(P.shape[:2]); p.c = s.hue(P, N, both); p.face = sm(.8, 2., P[..., 2])
        if paint: paint(p)
        s.b.pic(name, p.done(sharp=.45, grain=.5, sat=1.0, contrast=1.10), 'clamp'); return p
    def net(s, P, bones, mat, uv, group, tint=1., skip=None):
        """P (rows, columns, 3) from below upwards, columns to its left; the last column is the first again if it's closed"""
        r, n = P.shape[:2]; bn = np.broadcast_to(np.asarray(bones, object), (r, n)); I = s.b.corners(s.w(P.reshape(-1, 3)), list(bn.ravel()), np.broadcast_to(np.asarray(tint, float).reshape(-1, 1) if np.ndim(tint) else tint, (r * n, 3))).reshape(r, n)
        for i in range(r - 1):
            for j in range(n - 1):
                if skip is not None and skip(i, j): continue
                a, c = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)], None; pt = [P[z] for z in a]; same = [np.linalg.norm(pt[z] - pt[(z + 1) % 4]) < 1e-3 for z in range(4)]
                if sum(same) > 1: continue
                if any(same): d = same.index(True); a = [a[z] for z in range(4) if z != d]; s.b.tri([I[z] for z in a], [uv(*z) for z in a], mat, group)
                else: s.b.quad([I[z] for z in a], [uv(*z) for z in a], mat, group)
        return I
    # ---- the usual parts
    def skull(s, wide=5.3, high=5.4, back=6., face=4.5, jaw=4.2, chin=(1.7, 1.4, 1.6), cz=3.6, brow=.95, by=1.75, cheek=1.5, chy=-1.6, flat=0., neck=2.6):
        """by, chy: how high the brow and the cheekbones are; cz: how far out the chin"""
        c = s.chin; s.by = by; s.ell((0, 2.5, -.9), (wide, high, back), 1.); s.ell((0, -2., .9), (face, 4.6, 4.5), 2.); s.ell((0, c + 2.1, .9), (jaw, 2.2, 3.8), 2.); s.ell((0, c + chin[1], cz), chin, 1.4)
        s.two(lambda e: s.ell((e * (face - .9), chy, 2.9), (cheek, cheek * .75, cheek * 1.15), 1.2)); s.two(lambda e: s.cone((e * .9, by, 4.5), (e * (wide - 1.3), by - .1, 2.6), brow, brow * .85, 1.)); s.cone((0, c + 1.5, -1.2), (0, c - 3, -1.8), neck, neck, 1.5); return s
    def sockets(s, x=2.2, y=0., r=1.25, deep=1., ball=1.05, lid=.35, z=4.9, dy=0.):
        """eyes lying in holes, and the lids over them. dy: how much higher its left one is"""
        s.ex, s.ey, s.edy = x, y, dy
        def f(e): Y = y + dy * e; q = s.front(e * x, Y)[2]; s.ell((e * x, Y - .1, q + .55), (r * 1.25, r * .92, 1.2 * deep), .9, True); p = s.front(e * x, Y)[2]; s.ell((e * x, Y - .05, p - .45), (ball * 1.1, ball * .8, .95), .35); s.path([(e * (x - 1.25), Y + .10, p + .05), (e * (x - .2), Y + .55, p + .52), (e * (x + 1.3), Y + .15, p - .15)], lid, .3); s.path([(e * (x - 1.1), Y - .55, p + .1), (e * x, Y - .95, p + .25), (e * (x + 1.2), Y - .5, p - .25)], lid * .8, .4)
        return s.two(f)
    def lips(s, y=-4.4, w=2.4, droop=.6, up=.42, low=.5, out=.0, skew=0., sunk=0.):
        """the mouth's line, falling by droop towards its corners; sunk: no teeth behind it"""
        s.mw = w; s.seam = lambda x: y - droop * np.clip(np.abs(x) / w, 0, 1.15) ** 2 + skew * x; X = np.linspace(-w, w, 7)
        if sunk: s.ell((0, y, 5.6), (w * .95, 1.0, 1.5 * sunk), 1.4, True)
        else: s.ell((0, y, 2.9), (w * .95, 1.5, 1.9), 1.5)
        for sg, r in ((1, up), (-1, low)): s.path([s.front(x, s.seam(x) + sg * r * .95) + V(0, 0, (-.1 + out * (sg < 0)) - .25 * abs(x) / w) for x in X], [r * (.5 + .5 * (1 - (x / w) ** 2)) for x in X], .3)
        s.path([s.front(x, s.seam(x)) + V(0, 0, .1) for x in np.linspace(-w * 1.04, w * 1.04, 7)], .16, .2, True); return s
    def crease(s, P, r=.14, k=.35, deep=.06): return s.path([s.front(*p) + V(0, 0, r - deep - .05) for p in P], r, k, True)
    def frown(s, n=2, y=3.3, w=2.6, up=1.): [s.crease([(-w, y + i * up - .3), (-w * .4, y + i * up + .1), (w * .4, y + i * up), (w, y + i * up - .3)], .15) for i in range(n)]; [s.crease([(e * .55, s.by - .3), (e * .7, s.by + 1.0)], .17, deep=.12) for e in (-1, 1)]; return s
    def folds(s, x0=1.5, y0=-2.2, x1=2.9, y1=-5.2, r=.2): return s.two(lambda e: s.crease([(e * x0, y0), (e * (x0 + x1) / 2 + e * .25, (y0 + y1) / 2 + .2), (e * x1, y1)], r, .5, .14))
    # ---- painting on the face: x and y are the head's own
    def eye(s, p, e, w=1.05, h=.42, iris='#5a4a34', open_=.7, look=0., white='#cfc2a2', bag='#7a4a50', sag=.0, dark='#1c0e0c', red=.35, pupil=.20):
        """small and tired. open_: how much of it the lid leaves"""
        x, y = e * s.ex, s.ey + s.edy * e - .12; E = p.oval(x, y, w, h, turn=e * -4, edge=.16) * p.face; top = y + h * (2 * open_ - 1); c = np.clip(s.sk * [.98, .80, .76], 0, 1)
        p.mul(1 - .38 * p.oval(x, y - .1, w * 1.35, h * 2.6, edge=.6) * p.face); p.on(hexof(white), E); p.on('#a04a3c', E * np.clip(np.abs(p.x - x) / w * 1.4 - .5, 0, 1) * red); p.on(hexof(iris), p.oval(x + look, y - .02, .42, .46, edge=.12) * E); p.on('#0c0808', p.oval(x + look, y, pupil, pupil * 1.15, edge=.1) * E)
        lid = E * sm(top - .10, top + .06, p.y); p.on(c * .80, lid); q = [(x - w * 1.12, y - .06), (x - w * .5, min(top, y + h * .8) + .02), (x + w * .5, min(top, y + h * .8) + .02), (x + w * 1.12, y - .06)]; q = [(a, b_ - (.14 if (a - x) * e > 0 else 0) * sag) for a, b_ in q]; p.on(dark, p.line(q, .24, .14) * p.face)
        p.on(np.clip(s.sk * [.62, .42, .40], 0, 1), p.line([(x - w, y - h - .02), (x, y - h - .16), (x + w, y - h - .02)], .16, .16) * p.face * .7); p.on(bag, p.line([(x - w * .95, y - h - .42), (x - w * .2, y - h - .85 - sag * .3), (x + w * .8, y - h - .55)], .34, .4) * p.face * .55)
    def bristle(s, p, mask, col, a=.55, n=.55): v = p.noise(.42); p.on(np.clip(hexof(col), 0, 1), np.clip(mask, 0, 1) * np.clip(n + .45 * v, 0, 1) * a)
    def wart(s, x, y, r=.42, hair=True, col=None): s.ell(s.front(x, y) + V(0, 0, r * .15), (r, r, r * .9), .15); s.marks.append(lambda p: p.on(col or np.clip(s.sk * [.72, .46, .42], 0, 1), p.oval(x, y, r * .9, edge=.25) * p.face * .7)); return s
    def nose(s, P, R, tip=None, wings=None, holes=True, n=8, rows=None, size=(48, 48), warts=(), red=None, up=(0, 0, 1)):
        """down along P with the radii (side, up); tip (r, x, y, z), wings (r, x, y, z) for each side. Its picture goes over into the face's"""
        c = Clay(); P = [V(*p) for p in P]
        for i in range(len(P) - 1):
            a, z = P[i], P[i + 1]; ra, rz = np.broadcast_to(R[i], 2), np.broadcast_to(R[i + 1], 2)
            for u in (-1, 0, 1): c.cone(a + V(u * (ra[0] - ra.min() * .9), 0, 0), z + V(u * (rz[0] - rz.min() * .9), 0, 0), ra.min() * (1 if u == 0 else .85), rz.min() * (1 if u == 0 else .85), .4)
        for i in range(len(P)): z = s.front(P[i][0], P[i][1])[2]; ra = np.broadcast_to(R[i], 2).min() * .9; c.cone(P[i], V(P[i][0] * .5, P[i][1] + .3 * (P[i][2] - z), min(z, P[i][2]) - .3), ra, ra * 1.25, .5) if i < len(P) - (P[-1][2] < P[-2][2]) else None
        if tip: c.ell(tip[1:], tip[0], .7)
        if wings: r, x, y, z = wings; [c.ell((e * x, y, z), (r, r * .85, r * 1.2), .35) for e in (-1, 1)]
        if holes and wings: r, x, y, z = wings; [c.ell((e * x * .72, y - r * .85, z + r * .5), (r * .42, r * .5, r * .6), .15, True) for e in (-1, 1)]
        for x, y, z, r in warts: c.ell((x, y, z), r, .2)
        a, z = P[0], P[-1]; ax = unit(a - z); L = np.linalg.norm(a - z); rays = Rays(z, ax, up); both = Clay(); both.ops = s.ops + c.ops; rows = rows or [(-.1, -90), (-.05, -48), (0, -12), (.16, 0), (.38, 0), (.62, 0), (.86, 0), (1.06, 0)]; hh = np.array([r[0] * L for r in rows]); ee = np.array([r[1] for r in rows]); th = np.linspace(-180, 180, n + 1)
        # the axis follows the bend: the middle of the nose at that height
        Pz = [(p - z) @ ax for p in P][::-1]; off = np.array([p - z - ax * ((p - z) @ ax) for p in P])[::-1]
        def ray(q, t): h, e = np.interp(q, np.arange(len(rows)), hh), np.interp(q, np.arange(len(rows)), ee); O, D = rays(h, e, t); return O + np.stack([np.interp(h, Pz, off[:, i]) for i in range(3)], -1), D
        qq, tt = np.meshgrid(np.arange(len(rows), dtype=float), th, indexing='ij'); O, D = ray(qq, tt); M = O + D * c.meet(O, D, 7.)[..., None]; M[:, -1] = M[:, 0]; M[0] = M[0].mean(0); m = len(rows) - 1
        def paint(p):
            for f in s.marks_nose: f(p)
        s.marks_nose = [lambda p: [(p.mul(1 - .35 * sm(q[3] * 1.7, q[3] * .8, np.linalg.norm(p.P - V(*q[:3]), axis=-1))), p.on('#7c3a34', sm(q[3] * 1.25, q[3] * .7, np.linalg.norm(p.P - V(*q[:3]), axis=-1)) * .55)) for q in warts]]
        if red is not None: s.marks_nose.insert(0, lambda p: p.on(red[0], np.clip(sm(red[1], 0, np.linalg.norm(p.P - (V(*tip[1:]) if tip else z), axis=-1)) * red[2] * (.8 + .25 * p.noise(2)), 0, 1)))
        s.picture('snout_', ray, lambda u, v: (1 - v) * m, lambda u, v: -180 + 360 * u, c, both, *size, paint, 7.); s.nose_ = c; s.net(M, 'head', 'snout_', lambda i, j: (j / n, 1 - i / m), 7001); return s
    def ear(s, e, at=(4.9, -.7, -.9), size=(1.5, 2.3), out=(.75, 0, -.66), lobe=.6, tilt=0., crush=0., point=0.):
        """at: where it grows from. crush: how badly it has healed"""
        r = np.random.default_rng(s.seed + 40 + e); w, h = size; u = unit(V(e * out[0], out[1], out[2])); y = unit(V(0, 1, -.15) + u * tilt); f = unit(np.cross(u, y)) * e; a = V(e * at[0], *at[1:]); m = a + u * w * .75; c = Clay(); B = np.stack([u, y, f], 1); g = lambda p, q, z=0.: m + u * p * w + y * q * h + f * z
        c.ops.append(('e', m, np.array([w, h, .42]), B, None, .3, False)); ring = [g(np.sin(t) * .86, np.cos(t) * (.88 + point * max(np.cos(t), 0) ** 6), .22) for t in np.linspace(-.9, 3.3, 8)]; c.path(ring, .30, .25); c.ell(g(-.1, -.92, .1), (.55 * lobe + .2, .8 * lobe + .1, .45), .4)
        if not crush: c.ell(g(-.12, -.06, .55), (w * .52, h * .50, .55), .3, True); c.path([g(.42, .5, .25), g(.38, 0, .3), g(-.1, -.55, .3)], .2, .2)
        for _ in range(int(crush * 6)): c.ell(g(*r.uniform(-.65, .65, 2), .25), r.uniform(.45, .8) * w * .5, .3)
        rays = Rays(m, f, y); rows = [-90, -32, -6, 12, 26, 90]; th = np.linspace(-180, 180, 9); ray = lambda q, t: rays(0. * q, np.interp(q, range(6), rows), t); qq, tt = np.meshgrid(np.arange(6.), th, indexing='ij'); O, D = ray(qq, tt); M = O + D * c.meet(O, D, 6.)[..., None]; M[:, -1] = M[:, 0]; M[0], M[-1] = M[0].mean(0), M[-1].mean(0); nm = 'ear_' + 'LR'[e < 0]
        both = Clay(); both.ops = s.ops + c.ops; s.picture(nm, ray, lambda u_, v: (1 - v) * 5, lambda u_, v: -180 + 360 * u_, c, both, 32, 32, lambda p: p.on(np.clip(s.sk * [.92, .58, .52], 0, 1), .16 + .34 * sm(.75, .2, np.linalg.norm((p.P - m) / (w, h, w), axis=-1))), 6.); s.net(M, 'head', nm, lambda i, j: (j / 8, 1 - i / 5), 7010 + e); return s
    def knob(s, name, at, lumps, bone='head', axis=(0, 0, 1), n=8, size=32, world=False):
        """a lump on its own: lumps are (x, y, z, r) from at; with world, at is the body's own, not the head's"""
        c = Clay(); a = (V(*at) - s.O) @ s.M / s.k if world else V(*at); [c.ell(a + V(*q[:3]), q[3], .5) for q in lumps]; rays = Rays(a, axis, (0, 1, .01)); rows = [-90, -35, 0, 32, 62, 90]; th = np.linspace(-180, 180, n + 1); ray = lambda q, t: rays(0. * q, np.interp(q, range(6), rows), t); qq, tt = np.meshgrid(np.arange(6.), th, indexing='ij'); O, D = ray(qq, tt); M = O + D * c.meet(O, D, 8.)[..., None]; M[:, -1] = M[:, 0]; M[0], M[-1] = M[0].mean(0), M[-1].mean(0)
        s.picture(name, ray, lambda u, v: (1 - v) * 5, lambda u, v: -180 + 360 * u, c, c, size, size, None, 8.); s.net(M, bone, name, lambda i, j: (j / n, 1 - i / 5), 7030 + len(s.b.F)); return s
    COLS = (-180, -150, -122, -96, -74, -56, -41, -28, -17, -8, 0, 8, 17, 28, 41, 56, 74, 96, 122, 150, 180)
    def build(s, size=(128, 128), pivot=(0, -1.2, -.6)):
        """the skin, its picture and the jaw. Everything that's modelled must be there by now"""
        th = np.array(s.COLS, float); c = s.chin; lo = s.lower - 6; my = float(s.seam(0)); q = [lo, lo + 1.8, lo + 3.6, c + 1.5, (c + 1.5 + my) / 2 + .1, my, my, my + .95, (my + .95 + s.ey - .9) / 2, s.ey - .9, s.ey, s.ey + .75, s.by, s.by + 1.3, 4.4, 6., 7.5, 9.]; J = 5; q = np.array(q)[:, None] * np.ones(len(th))
        for _ in range(4): x = s.on(th, q[J])[:, 0]; f = np.abs(th) < 80; t = np.where(f, s.seam(np.clip(x, -s.mw * 1.1, s.mw * 1.1)), q[J]); d = (t - my) * np.clip((80 - np.abs(th)) / 25, 0, 1); q[J] = q[J + 1] = my + d; q[J - 1] = (c + 1.5 + my) / 2 + .1 + d * .7; q[J + 2] = my + .95 + d * .6
        P = s.on(th, q); P[:, -1] = P[:, 0]; P[0], P[-1] = P[0].mean(0), P[-1].mean(0); r = len(q); mid = P[:, len(th) // 2]
        L = np.concatenate([[0], np.cumsum(np.maximum(np.linalg.norm(np.diff(mid, axis=0), axis=1), 0) * np.array([.35 if i < 2 or i > 13 else 1 for i in range(r - 1)]))]); vs = L / L[-1]; a = np.concatenate([[0], np.cumsum(np.diff(th) * np.where(np.abs(th[1:] + th[:-1]) / 2 > 85, .42, 1.))]); us = a / a[-1]; keep = np.array([i for i in range(r) if i != J + 1])
        TH = lambda u, v: np.interp(u, us, th)
        def Q(u, v): f = np.interp(1 - v, vs[keep], np.arange(len(keep))); g = np.interp(u, us, np.arange(len(th))); return map_coordinates(q[keep], [f, g], order=1, mode='nearest')
        x = P[J, :, 0]; mouth_ = np.abs(x) < s.mw * .97; mouth_ &= f; both = Clay(); both.ops = s.ops + s.nose_.ops
        def paint(p):
            line = [tuple(P[J, i, :2]) for i in range(len(th)) if mouth_[max(i - 1, 0)] or mouth_[min(i + 1, len(th) - 1)] or mouth_[i]]; s.line = line
            for f_ in s.marks: f_(p)
            p.on('#24100e', p.line(line, .26, .16) * p.face)
        s.picture('mug', s.ray, Q, TH, s, both, *size, paint)
        b = s.b; b.bone('jaw', 'head', s.w(pivot)); bn = np.full((r, len(th)), 'head', object); front_ = np.abs(th) < 85
        for i in range(1, J + 1): bn[i, front_] = 'jaw'
        bn[J, ~mouth_] = 'head'; s.net(P, bn, 'mug', lambda i, j: (us[j], 1 - vs[i]), 7000, skip=lambda i, j: i == J)
        # what's behind the lips
        k = [i for i in range(len(th)) if mouth_[max(i - 1, 0)] or mouth_[min(i + 1, len(th) - 1)] or mouth_[i]]; A = P[J][k] * [1., 1, 1] - [0, 0, .55]; b.has('maw', '#30100e', 'skin'); s.net(np.stack([A - [0, .5, .3], A + [0, .5, -.3]]), np.array([['jaw'] * len(k), ['head'] * len(k)], object), 'maw', lambda i, j: (j / 4, i), 7002, .5); s.P = P; return s
    def tooth(s, x, up=True, L=.9, w=.55, col='#c8b070', lean=0., out=.05, y=None):
        """up: it hangs from above"""
        g = s.b.has('tooth', col, 'skin'); y = float(s.seam(x)) if y is None else y; z = s.front(x, y + (.35 if up else -.35))[2] + out; d = -1 if up else 1; p = V(x, y - d * .35, z - .25); s.b.tube(s.w([p, p + V(lean * .5, d * L * .6, .22), p + V(lean, d * L, .16)]), [(w * .5 * s.k, .30 * s.k), (w * .5 * s.k, .26 * s.k), (w * .34 * s.k, .16 * s.k)], 'head' if up else 'jaw', g, 4, up=(0, 0, 1), phase=.5, caps=(None, g)); return s
    # ---- hair, scarves and hats: a second skin over the first
    def shell(s, mat, lo, hi, t, th=None, n=4, uv=(4, 1.5), rough=0., bones='head', lit=(.6, .9, 1.), seed=0, group=None, edge=.05):
        """lo, hi: from which height to which, t: how thick; each a number or f(degrees from the front) (t also of 0..1 upwards). th: from where to where round"""
        full = th is None or (len(th) > 3 and th[-1] - th[0] == 360); th = np.linspace(-180, 180, 17) if th is None else np.linspace(*th) if len(th) == 3 else np.array(th, float); f = lambda v: np.array([v(a) for a in th], float) if callable(v) else np.full(len(th), float(v)); a, z = f(lo), f(hi); r = np.random.default_rng(seed); R = []
        for i in range(-1, n + 1):
            u = max(i, 0) / n; T = np.array([t(x, u) for x in th]) if callable(t) else np.full(len(th), float(t)); T = T * (1 + rough * r.normal(0, 1, len(th))) if i >= 0 else 0 * T + edge
            if full: T[-1] = T[0]
            else: T[[0, -1]] = edge
            R.append(s.on(th, a + (z - a) * u, T))
        if np.ptp(z) == 0 and z[0] < 8.9: R.append(s.on(th, z, edge))
        R = np.array(R); m = len(R) - 1
        if z.min() > 8.9: R[-1] = R[-1].mean(0)
        return s.net(R, bones, mat, lambda i, j: (j / (len(th) - 1) * uv[0], (1 - i / m) * uv[1]), group or 7100 + len(s.b.F), np.repeat(np.interp(np.arange(m + 1), [0, 1, m], lit), len(th)))
    def lock(s, P, w=.8, mat='hair', bone='head', fl=.5, n=5, tip=.08, tint=1.):
        """a wisp along [(degrees round, height, how far off the skin), ...], or points of the head's frame when the middle one is a list"""
        Q = [np.array(p[0], float) if np.ndim(p[0]) else s.on(p[0], p[1], p[2]) for p in P]; k = len(Q); W = np.broadcast_to(w, k).astype(float).copy(); c = np.mean([V(*q) for q in Q], 0); W[-1] = tip if np.ndim(w) == 0 else W[-1]; s.b.tube(s.w(Q), [(x * s.k, x * fl * s.k) for x in W], bone, mat, n, up=unit(c + V(0, 0, .01)) @ s.M.T, uv=(1, 1.4), tint=tint); return s
    def brow(s, e, P, w=.5, mat='brow', out=.1): return s.lock([[s.front(e * x, y, out)] for x, y in P], w, mat, fl=.8, tip=.12)
# ---------------------------------------------------------------- clothes that have been worn
def muddy(b, c='#54402a', high=.26, pics=('coat',), a=.85, seed=5):
    """mud up from the hem"""
    for n in pics:
        t = b.pics[n]['a']; h, w = t.shape[:2]; r = np.random.default_rng(seed); g = gaussian_filter(r.normal(0, 1, (h, w)), (2, 2), mode=('nearest', 'wrap')); g /= g.std(); y = (np.arange(h) + .5)[:, None] / h; m = np.clip((y - 1 + high) / high * 1.5 + .28 * g, 0, 1) * a; m = m[..., None] * (.85 + .15 * np.sign(g))[..., None]; t[..., :3] = np.round((t[..., :3] * (1 - m) + hexof(c) * (.8 + .2 * g[..., None]) * m).clip(0, 1) * 31) / 31
def stain(b, n, spots, seed=3):
    """spots: (x, y, r, colour, how much), all 0..1 of the picture"""
    t = b.pics[n]['a']; h, w = t.shape[:2]; r = np.random.default_rng(seed); g = gaussian_filter(r.normal(0, 1, (h, w)), 1.4); g /= g.std(); yy, xx = (np.mgrid[0:h, 0:w] + .5); q = w / h
    for x, y, rr, c, a in spots: d = np.hypot((xx / w - x) * q, yy / h - y) / rr + .16 * g; m = (np.clip((1 - d) * 3, 0, 1) * a)[..., None]; t[..., :3] = np.round((t[..., :3] * (1 - m) + hexof(c) * m).clip(0, 1) * 31) / 31
def bent(b, f): b.P = [np.array(f(p), float) for p in b.P]; b.at = {k: np.array(f(v), float) for k, v in b.at.items()}
def rolled(b, q, mat, r, at=.62, w=1.5):
    """a sleeve pushed up, seen as a thick ring round the upper arm"""
    S, E = b.at['arm' + q], b.at['fore' + q]; d = unit(E - S); m = S + (E - S) * at; b.tube([m - d * w * .6, m - d * w * .5, m + d * w * .5, m + d * w * .62], [r * .8, r * 1.12, r * 1.15, r * .75], 'arm' + q, mat, 7, up=(0, 0, 1), uv=(2, .5), tint=[.6, 1, .9, .45])
# ---------------------------------------------------------------- how they carry themselves
W = lambda t, k=1, p=0.: float(np.sin(2 * np.pi * (t * k + p)))
def hold(t, a, b, c, d): return float(sm(a, b, t) * (1 - sm(c, d, t)))
def euler(R): return tuple(np.degrees([np.arctan2(R[2, 1], R[2, 2]), -np.arcsin(np.clip(R[2, 0], -1, 1)), np.arctan2(R[1, 0], R[0, 0])]))
def about(ax, deg): x, y, z = unit(V(*ax)); a = np.radians(deg); K = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]]); return np.eye(3) + np.sin(a) * K + (1 - np.cos(a)) * K @ K
def between(a, b): a, b = unit(V(*a)), unit(V(*b)); c = np.cross(a, b); n = np.linalg.norm(c); return (c / n if n > 1e-6 else V(1, 0, 0)), np.degrees(np.arctan2(n, a @ b))
def reach(b, q, up, fore, twist=0.):
    """an arm brought to where the upper arm points along up and the lower along fore (its own side is +x). Gives back f(how much) -> turns"""
    s = 1 if q == 'L' else -1; S, E, H = b.at['arm' + q], b.at['fore' + q], b.at['hand' + q]; u, f = V(up[0] * s, *up[1:]), V(fore[0] * s, *fore[1:]); a1, g1 = between(E - S, u); R1 = about(a1, g1); a2, g2 = between(H - E, R1.T @ unit(f)); d = unit(H - E)
    return lambda k: {} if abs(k) < 1e-4 else {'arm' + q: euler(about(a1, g1 * k)), 'fore' + q: euler(about(a2, g2 * k) @ about(d, twist * k))}
def add(*Q):
    o = {}
    for q in Q:
        for k, v in (q or {}).items(): o[k] = tuple(np.array(o.get(k, (0, 0, 0)), float) + np.array(v, float))
    return o
def touch(b, q, T, past=4.4, elbow=(.8, -.6, .1)):
    """an arm brought to where its hand touches T. past: how far beyond the wrist; elbow: where that points"""
    s = 1 if q == 'L' else -1; k = b.o['s']; S, E, H = b.at['arm' + q], b.at['fore' + q], b.at['hand' + q]; a, c = np.linalg.norm(E - S), np.linalg.norm(H - E) + past * k; d = np.clip(np.linalg.norm(T - S), abs(a - c) + .1, a + c - .05); u = unit(T - S); h = V(elbow[0] * s, *elbow[1:]); h = unit(h - u * (h @ u)); x = (a * a - c * c + d * d) / (2 * d); e = S + u * x + h * np.sqrt(max(a * a - x * x, 0)); m = V(s, 1, 1); return reach(b, q, (e - S) * m, (S + u * d - e) * m)
def spot(b, mat, way=(0, 0, 1)):
    """the furthest point of a part, or its middle without a way"""
    P = b.P[np.unique(b.F[b.M == mat])]; return P[np.argmax(P @ V(*way))] if way else P.mean(0)
def fist(b, q, k=1.):
    """the hand shut, before anything's put in it"""
    H, F = b.at['hand' + q], b.at['fore' + q]; d = unit(H - F); l = b.o['limb']
    for i, n in enumerate(b.B):
        if n == 'hand' + q: v = b.P[i] - H; t = v @ d; w = v - d * t; b.P[i] = H + d * (t if t < 2.4 * l else 2.4 * l + (t - 2.4 * l) * .38) + w * (1.18 if t > 1 else 1.) * k
def finger(b, q, L=3.9, w=.68):
    """a fist, and one finger to point with, shut away in it until it's needed. Gives back f(how far out) -> turns"""
    fist(b, q); w, L = w * b.o['limb'], L * b.o['limb']
    H, F = b.at['hand' + q], b.at['fore' + q]; d = unit(H - F); s = 1 if q == 'L' else -1; a = H + d * 3. * b.o['limb'] + V(-s * .6, .4, 0); n = 'point' + q; b.bone(n, 'hand' + q, a); b.tube([a, a + d * L * .55, a + d * L], [w, w * .92, w * .6], n, 'fingers', 5, up=(0, 1, .3), uv=(.3, 1), caps=(None, 'fingers')); ax = np.cross(d, (0, -1, 0) if abs(d[1]) < .8 else (0, 0, -1)); return lambda k: {n: euler(about(ax, 150 * (1 - k)))}
def ways(b, idle, talk, walk=None, frames=(120, 24, 60), rest=lambda t: {}, stride=1.):
    """idle, talk: f(t) -> turns or (turns, shift). walk: f(t) -> what's added to the usual one. rest: how they stand, under both"""
    base = b.anims['walk'][1]; both = lambda f: lambda t: (lambda q: (add(rest(t), q[0]), q[1]) if isinstance(q, tuple) else (add(rest(t), q), (0, 0, 0)))(f(t))
    def go(t): q, sh = base(t); q = {n: tuple(x * (stride if n[:-1] in ('leg', 'shin') else 1) for x in v) for n, v in q.items()}; return add(q, walk(t) if walk else {}), sh
    b.anims.update(idle=(frames[0], both(idle)), walk=(frames[1], go), talk=(frames[2], both(talk))); return b
def mutter(t, k=7, a=9.): return {'jaw': (a * max(0., W(t, k)) * (.55 + .45 * W(t, 2, .1)) * float(sm(0, .06, t) * (1 - sm(.92, 1, t))), 0, 0)}
