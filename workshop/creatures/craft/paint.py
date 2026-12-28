"""The pictures: small, painted with their light, streaks and dirt in them, 5 bits a colour."""
import numpy as np
from scipy import ndimage as nd
def rgb(h): h = h.lstrip('#'); return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], float) / 255
class Pic:
    def __init__(s, w, h, c='#808080', seed=0, wrap='xy'):
        s.w, s.h = w, h; K = s.K = 6 if w * h <= 1024 else 4 if w * h <= 4096 else 3; s.r = np.random.default_rng(seed); s.y, s.x = np.mgrid[0:h * K, 0:w * K]; s.x = (s.x + .5) / K; s.y = (s.y + .5) / K; s.c = np.tile(rgb(c), (h * K, w * K, 1)); s.a = np.ones((h * K, w * K)); s.mode = ('wrap' if 'y' in wrap else 'nearest', 'wrap' if 'x' in wrap else 'nearest')
    def blur(s, a, q): q = (q, q) if np.isscalar(q) else q; return nd.gaussian_filter(a, [v * s.K for v in q[::-1]], mode=s.mode)
    def noise(s, qx, qy=None, warp=0):
        n = s.blur(s.r.standard_normal((s.h * s.K, s.w * s.K)), (qx, qx if qy is None else qy)); n = n / (n.std() + 1e-9)
        if warp: a = s.blur(s.r.standard_normal(n.shape), 4); a /= a.std(); b = s.blur(s.r.standard_normal(n.shape), 4); b /= b.std(); i, j = np.mgrid[0:n.shape[0], 0:n.shape[1]]; n = nd.map_coordinates(n, [i + a * warp * s.K, j + b * warp * s.K], order=1, mode='wrap')
        return n
    def ramp(s, v, *cs, m=1.):
        """v 0..1 through the colours"""
        c = np.array([rgb(c) for c in cs]); q = np.clip(v, 0, 1) * (len(c) - 1); i = np.minimum(q.astype(int), len(c) - 2); f = (q - i)[..., None]; s.on(c[i] * (1 - f) + c[i + 1] * f, m); return s
    def on(s, c, m): c = rgb(c) if isinstance(c, str) else c; m = np.asarray(m, float); m = m[..., None] if m.ndim == 2 else m; s.c = s.c * (1 - m) + c * m; return s
    def mul(s, k): k = np.asarray(k, float); s.c = s.c * (k[..., None] if k.ndim == 2 else k); return s
    def soft(s, m, q): return s.blur(np.asarray(m, float), q)
    def oval(s, x, y, a, b=None, turn=0, edge=.5): b = b or a; t = np.radians(turn); u, v = (s.x - x) * np.cos(t) + (s.y - y) * np.sin(t), -(s.x - x) * np.sin(t) + (s.y - y) * np.cos(t); d = np.hypot(u / a, v / b); return np.clip((1 - d) * min(a, b) / edge + .5, 0, 1)
    def line(s, pts, w=1., edge=.5, taper=False):
        m = np.zeros(s.x.shape); n = len(pts) - 1
        for i, ((ax, ay), (bx, by)) in enumerate(zip(pts, pts[1:])):
            dx, dy = bx - ax, by - ay; u = np.clip(((s.x - ax) * dx + (s.y - ay) * dy) / (dx * dx + dy * dy + 1e-9), 0, 1); ww = w * (1 - .85 * (i + u) / n) if taper else w; m = np.maximum(m, np.clip((ww / 2 - np.hypot(s.x - ax - u * dx, s.y - ay - u * dy)) / edge + .5, 0, 1))
        return m
    def poly(s, pts, edge=.4):
        p = np.array(pts, float); ins = np.zeros(s.x.shape, bool); d = np.full(s.x.shape, 1e9)
        for a, b in zip(p, np.roll(p, -1, 0)): c = (a[1] > s.y) != (b[1] > s.y); xi = (b[0] - a[0]) * (s.y - a[1]) / (b[1] - a[1] + 1e-12) + a[0]; ins ^= c & (s.x < xi); e = b - a; u = np.clip(((s.x - a[0]) * e[0] + (s.y - a[1]) * e[1]) / (e @ e + 1e-9), 0, 1); d = np.minimum(d, np.hypot(s.x - a[0] - u * e[0], s.y - a[1] - u * e[1]))
        return np.clip(np.where(ins, d, -d) / edge + .5, 0, 1)
    def relief(s, z, k=.5): g = nd.sobel(z, 0, mode=s.mode[0]) + nd.sobel(z, 1, mode=s.mode[1]) * .6; s.mul(np.clip(1 + k * g / 8 * s.K, .25, 1.9)); return s
    def done(s, sharp=.55, sat=1.1, grain=.6, contrast=1.06):
        K = s.K; f = lambda a: a.reshape(s.h, K, s.w, K, -1).mean((1, 3)); a = f(s.a[..., None])[..., 0]; c = f(s.c * s.a[..., None]) / np.maximum(a, 1e-6)[..., None]; b = nd.gaussian_filter(c, (.8, .8, 0), mode=(*s.mode, 'nearest')); c = c + (c - b) * sharp; g = c.mean(-1, keepdims=True); c = (g + (c - g) * sat - .38) * contrast + .38; d = (np.random.default_rng(1).random((s.h, s.w, 1)) - .5) * grain
        return np.dstack([np.clip(np.round(np.clip(c, 0, 1) * 31 + d), 0, 31) / 31, (a >= .5).astype(float)])
