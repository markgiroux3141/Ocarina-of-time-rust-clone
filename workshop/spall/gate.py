"""Spall's front door: what one sees of it from the quarry in Underfield. Two kings sit on either side of a way into the rock; somebody still
lights the fire in the lap of one, and the other has lost the top of his head. It's made here, beside the people it belongs to, and stands in Underfield (workshop/underfield/gate.py).

Its own axes: x right, y up from the ledge, z out of the wall. python workshop/spall/gate.py OUT.npz"""
import os, sys
if __name__ == '__main__': os.environ.setdefault('WORKSHOP_WORLD', 'spall'); H_ = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.join(os.path.dirname(H_), 'craft'), H_]
import numpy as np
from shape import block, egg, limb, tilt, carve, smax, noise, sm
WIDE, TALL, DEEP = 172., 316., 250.          # half as wide as the niche, how high it is, how far the way in goes
DOOR = (47., 166.)                           # half as wide, how high
SEAT = 117.                                  # how far from the middle each of them sits
BOWL = (-SEAT, 116., 66.)                    # where the fire burns: in the lap of the one on the left
def head(p):
    """as the king's in the cave (shape.py), and as old. p in his own measure"""
    q = np.stack([np.abs(p[..., 0]), p[..., 1], p[..., 2]], -1); k = 1.1
    s = egg(p, (0, 3.4, -2.5), (9.6, 8.6, 9)); s = smax(s, egg(p, (0, -3.0, 4.6), (7.8, 5.2, 6.0)), k); s = smax(s, egg(q, (7.8, -2.4, 3.4), (3.6, 4.2, 4.6)), k); s = smax(s, limb(q, [(9.6, 3.2, 3.6), (5, 4.9, 8.6), (0, 3.2, 10.2)], (2.2, 2.8, 2.5)), .7); s = smax(s, limb(p, [(0, 2, 9.8), (0, -1.6, 11.6)], (1.7, 2.5)), .8); s = smax(s, egg(q, (1.9, -2.0, 11.3), (2.1, 1.6, 2.0)), .6)
    s = smax(s, limb(q, [(0, -5.0, 10.6), (5.0, -4.8, 8.8), (7.6, -6.0, 7.0)], (1.3, 1.4, 1.2)), .5); s = np.minimum(s, -egg(q, (4.5, .5, 10.2), (2.6, 1.3, 3.2))); s = np.minimum(s, -limb(q, [(0, -3.55, 12.2), (5.4, -3.6, 10.2)], .38)); s = np.maximum(s, limb(q, [(5.0, -4.6, 9.9), (5.7, -1.0, 11.0)], (1.15, .3)))
    r = np.hypot(p[..., 0], p[..., 2] + 2.0); a = np.arctan2(p[..., 0], p[..., 2] + 2.0); u = (a / (2 * np.pi) * 12) % 1; return np.maximum.reduce([s, np.minimum.reduce([1.2 - np.abs(r - 9.2), p[..., 1] - 8.0, 10.8 - p[..., 1]]), np.minimum.reduce([1.0 - np.abs(r - 9.2), p[..., 1] - 10, 13.6 - p[..., 1], (.31 - np.abs(u - .5)) * 4.6])])
def king(P, s_):
    """one of them, on his seat. s_: -1 on the left, whole; 1 on the right, broken"""
    p = P - [s_ * SEAT, 0, 0]; q = np.stack([np.abs(p[..., 0]), p[..., 1], p[..., 2]], -1); k = 5.
    s = np.maximum.reduce([block(p, -51, 51, -20, 64, -20, 62, 3), block(p, -55, 55, -20, 13, -20, 97, 3), block(p, -51, 51, 40, 236, -20, 13, 4)])
    b = limb(q, [(24, 20, 74), (25, 72, 70)], (15.5, 17.5)); b = smax(b, egg(q, (25, 19, 84), (16, 10, 18)), k); b = smax(b, limb(q, [(25, 78, 68), (22, 86, 20)], (18.5, 21)), k); t = egg(p, (0, 134, 25), (45, 50, 31)); t = smax(t, egg(p, (0, 110, 34), (37, 30, 27)), 8); t = smax(t, egg(q, (42, 163, 24), (22, 21, 20)), k); b = smax(b, t, k)
    b = smax(b, limb(q, [(49, 160, 24), (54, 118, 30)], (16, 14)), k); b = smax(b, limb(q, [(54, 116, 31), (33, 100, 66)], (14, 12)), 3.); b = smax(b, egg(q, (28, 101, 72), (13, 10, 12)), 3.); s = np.maximum(s, b)
    c = np.array([0, 105, 66.]); r = np.hypot(p[..., 0], p[..., 2] - c[2]); y = p[..., 1] - 98; bowl = np.minimum.reduce([24 - 14 * np.clip(1 - y / 16, 0, 1) ** 2 - r, y, 17 - y]); s = np.maximum(s, bowl); s = np.minimum(s, -np.minimum.reduce([19 - r, y - 9]))
    s = np.maximum(s, 4.0 * head((p - [0, 205, 33]) / 4.0)); s = np.maximum(s, limb(q, [(24, 13, 98), (9, 13, 98)], (5, 5)) * 0 - 99)
    if s_ > 0: n = 5 * noise(P, 34, 2, 5); s = np.minimum(s, np.maximum(-((p - [6, 214, 20]) @ (np.array([-.62, .76, .16]) / np.linalg.norm([-.62, .76, .16]))) + n, np.abs(p[..., 2] * 0) - 99)); s = np.minimum(s, -egg(p, (-46, 178, 40), (24, 20, 24)) + n * .5)          # what the frost took
    return s
def solid(P):
    P = np.asarray(P, float); w = 1.3 * noise(P, 70, 2, 3) + .6 * noise(P, 22, 2, 4); q = np.stack([np.abs(P[..., 0]), P[..., 1], P[..., 2]], -1); W, H = DOOR
    s = np.maximum.reduce([block(P, -250, 250, -50, 390, -66, 0, 2), block(P, -205, 205, -40, 4, -20, 104, 3), block(P, -200, 200, 296, 326, -20, 22, 3), block(P, -210, 210, 326, 372, -20, 38, 3), block(P, -95, 95, -40, 212, -DEEP - 30, -40, 2)])
    s = np.maximum.reduce([s, block(q, W + 1, W + 25, -10, H + 6, -10, 18, 3), block(q, -5, W + 40, H, H + 34, -10, 27, 4), block(q, -5, W + 26, H + 34, H + 48, -10, 17, 3)])
    for a, b, r0, r1 in (((0, 226, 0), (0, 288, 4), 11, 2.5), ((15, 226, 0), (26, 270, 3), 8.5, 2), ((28, 226, 0), (44, 250, 2), 6, 1.5)): s = np.maximum(s, limb(q, [a, b], (r0, r1)))          # what they stopped for
    for x in (-1, 1): s = np.maximum(s, king(P, x))
    air = np.minimum.reduce([W - q[..., 0], P[..., 1] - 6, H - P[..., 1] - .6 * np.maximum(q[..., 0] - W * .62, 0), P[..., 2] + DEEP]); s = np.minimum(s, -np.where(P[..., 2] < 60, air, -99.)); return s + w * np.where(P[..., 1] < 8, .3, 1.)
LO, HI, STEP = (-252, -30, -DEEP - 16), (252, 384, 112), 5.0
def whole(V, F, n=0):
    """as carve.pieces and carve.thin do it, but the smallest triangles stay: at so fine a step each that goes is a hole one sees the sky through"""
    import fast_simplification as fs; from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
    if n and len(F) > n: V, F = fs.simplify(V.astype(np.float32), F.astype(np.int32), target_count=int(n), agg=7); V, F = np.asarray(V, float), np.asarray(F, int)
    F = F[(F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 2] != F[:, 0])]; e = np.concatenate([F[:, :2], F[:, 1:]]); _, l = connected_components(coo_matrix((np.ones(len(e)), e.T), (len(V),) * 2), False); l = l[F[:, 0]]; F = F[np.bincount(l)[l] >= 40]; u, i = np.unique(F, return_inverse=True); return V[u], i.reshape(-1, 3)
def make(small=15000):
    V, F = whole(*carve.mesh(solid, LO, HI, STEP)); m = V[F].mean(1); x, y, z = m.T; a, b, c = [V[F[:, i]] for i in range(3)]; n = np.cross(b - a, c - a); n /= np.maximum(np.linalg.norm(n, axis=1), 1e-9)[:, None]
    seen = np.where(z < -50, (np.abs(x) < DOOR[0] + 9) & (y > -2) & (y < DOOR[1] + 9) & (n[:, 2] > -.5), (y > -12) & (np.abs(x) < 226) & ((n[:, 2] > -.8) | (z > -44))); return whole(V, F[seen], small)
def picture(s):
    import paint as p, land
    x, y, z = s.x, s.y, s.z; Z = 0 * x; c, h, wet, glow = p.stone(s, 'king', np.stack([Z - 99, y + 11, z], -1)); U = s.P @ s.R if s.kind == 'side' else x; up_ = s.F[..., 1]; side = 1 - sm(.45, .7, np.abs(up_)); wall = side * sm(4, -2, z) * sm(-40, -30, z)
    if wall.max() > 0: a, v, *_ = p.tools(s, y, U, 8., 47., 2.0, 2); h = h * (1 - wall) + a * wall; c = c * (1 + .5 * v * wall)[..., None]
    n1, n2, n3 = s.nz(120, 3, 11), s.nz(34, 3, 12), s.nz(9, 3, 13); c = p.mix(c, c * np.array([1.0, .84, .60]), .95); st = sm(.15, .95, noise(s.P * [1, .09, 1], 21, 3, 14) + .3 * n2) * side * sm(-20, 0, z); c = c * (1 - .46 * st)[..., None]
    li = sm(.42, .62, n2 + .4 * n3) * sm(-10, 4, z); c = p.mix(c, np.array([.56, .52, .38]) * (1 + .25 * n3)[..., None], .5 * li); sk = s.sky; ms = sm(.46, .86, sm(.35, .8, up_) * (.50 + .8 * sk) + .34 * n2 + .22 * n1 + .16 * n3 + .30 * sm(90, 0, y) * side * sm(-6, 6, z)) * sm(-22, 2, z) * (1 - .8 * sm(40, 22, np.abs(x)) * (up_ > .7)); k = s.dens; mt = land.lay('moss', *((x * k, z * k) if s.kind != 'side' else (U * k, -y * k)), s.nz(300, 2, 80)); c, h = land.over((c, h), (mt[0] * np.array([1.75, 1.18, .62]), mt[1]), ms * .9)
    so = sm(36, 6, np.hypot(x - BOWL[0], z - 40) + 10 * n2) * sm(108, 130, y) * sm(300, 170, y); c = c * (1 - .72 * so)[..., None]
    gy, gx = np.gradient(p.gaussian_filter(h, .35)) if min(h.shape) > 1 else (0 * h, 0 * h); T, B = [a - (s.N @ a)[..., None] * s.N for a in (s.R, s.D)]; N = s.N - .62 * (gx[..., None] * T + gy[..., None] * B); N /= np.linalg.norm(N, axis=-1, keepdims=True); cav = np.clip(1 + .15 * (h - p.gaussian_filter(h, 2.2)), .55, 1.12)
    st_ = 2; q, f = s.g(s.E, st_), s.g(s.F, st_); l = p.lamplight(s.L, q.reshape(-1, 3).astype(float), f.reshape(-1, 3), [(np.array(BOWL) + [0, 26, 8], np.array([1., .56, .25]) * 1.2, 74.)]).reshape(q.shape); l = p.up(l, s.shape); rel = (1 + .5 * ((N - s.N) @ np.array([-.45, .75, .5])))[..., None]
    out = sm(-150, 0, z); L = np.array([.30, .32, .30]) * (.62 + .38 * N[..., 1:2]) * (.25 + .75 * s.near)[..., None] * (.10 + .90 * out)[..., None] + np.array([.42, .46, .46]) * (sk * (.4 + .6 * out))[..., None] + l * (.4 + .6 * s.near)[..., None]; o = (1 - np.exp(-c * L * rel * cav[..., None] * 2.3) + glow) * sm(-78, -6, z)[..., None];          # the way in goes black, as a cave's does
    return p.finish(o)
if __name__ == '__main__':
    import land; from charts import Charts; from where import KEEP
    os.makedirs(KEEP, exist_ok=True); land.swatches(KEEP); V, F = make(); L = land.Light(V[F], None, sun=(0., .2, -1.)); c = Charts(V, F, .30 if os.environ.get('DRAFT') else .62); pages = c.pictures([picture(c.piece(i, L)) for i in range(len(c.parts))]); np.savez(sys.argv[1], V=V, F=c.F, uv=c.uv, page=c.page, fn=c.fn, **{f'im{i}': p for i, p in enumerate(pages)}); print('the gate:', len(F), 'triangles', [np.asarray(p).shape for p in pages])
