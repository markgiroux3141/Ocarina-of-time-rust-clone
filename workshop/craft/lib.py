"""Surfaces built large (8 samples a texel) as height + colour, lit, then shrunk to the N64's sizes and colours.
Nothing here reads a picture: every texture comes from numbers and a seed."""
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.spatial import cKDTree
from scipy.special import ndtr
S = 8

def hexc(c):
    return np.array([int(c[i:i+2], 16) for i in (1, 3, 5)], float) / 255
def sm(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def mix(a, b, t):
    if np.ndim(t) == 2: t = t[..., None]
    return a * (1 - t) + b * t
def ramp(t, *cols):
    """t 0..1 through colours, evenly spaced"""
    c = np.array([hexc(x) for x in cols]); p = np.linspace(0, 1, len(c)); t = np.clip(t, 0, 1)
    return np.stack([np.interp(t, p, c[:, i]) for i in range(3)], -1)

class T:
    """One texture's canvas, w x h texels. Everything on it wraps."""
    def __init__(s, w, h, seed=0):
        s.w, s.h = w, h; s.W, s.H = w * S, h * S; s.r = np.random.default_rng(seed)
        s.y, s.x = np.mgrid[0:s.H, 0:s.W].astype(float) / S + .5 / S
    def nz(s, sx=8, sy=None, p=2.4, ang=0, lo=None):
        """noise, mean 0, deviation 1; sx, sy: size of its largest lumps in texels; p: how quickly the fine dies off"""
        sy = sy or sx
        f = np.fft.fft2(s.r.standard_normal((s.H, s.W)))
        fy, fx = np.meshgrid(np.fft.fftfreq(s.H, 1 / S), np.fft.fftfreq(s.W, 1 / S), indexing='ij')
        a = np.radians(ang); u, v = fx * np.cos(a) + fy * np.sin(a), -fx * np.sin(a) + fy * np.cos(a)
        q = (u * sx) ** 2 + (v * sy) ** 2
        g = (1 + q) ** (-p / 2) * (1 - np.exp(-q * 3)); g[0, 0] = 0
        n = np.fft.ifft2(f * g).real
        return (n - n.mean()) / n.std()
    def un(s, *a, **k): return ndtr(s.nz(*a, **k))           # the same, 0..1 evenly
    def ridge(s, *a, **k): return 1 - np.abs(s.nz(*a, **k)).clip(0, 2) / 2   # creases: 1 on the line
    def at(s, img, x, y):
        c = [np.asarray(y) * S - .5, np.asarray(x) * S - .5]
        if img.ndim == 3: return np.stack([map_coordinates(img[..., i], c, order=1, mode='grid-wrap') for i in range(img.shape[2])], -1)
        return map_coordinates(img, c, order=1, mode='grid-wrap')
    def warp(s, img, amt, size=6, dx=None, dy=None):
        return s.at(img, s.x + amt * (s.nz(size, p=4) if dx is None else dx), s.y + amt * (s.nz(size, p=4) if dy is None else dy))
    def blur(s, a, r, ry=None):
        return gaussian_filter(a, ((ry or r) * S, r * S) + ((0,) if a.ndim == 3 else ()), mode='wrap')
    def lit(s, h, k=1., L=(-.45, -.75, .6)):
        """how light falls on height h (in texels): 0.5 is flat ground"""
        L = np.array(L) / np.linalg.norm(L)
        dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * S / 2 * k; dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * S / 2 * k
        return ((-dx * L[0] - dy * L[1] + L[2]) / np.sqrt(dx * dx + dy * dy + 1) / L[2] * .5).clip(0, 1.4)
    def cav(s, h, r=1.5):
        """below its surroundings: negative; above: positive"""
        return h - s.blur(h, r)
    def shadow(s, h, dx=.35, dy=.7, slope=.6, n=14):
        """0..1: what lies in the shadow of something higher up and to the left"""
        o = np.zeros_like(h)
        for i in range(1, n):
            t = i * .5; o = np.maximum(o, s.shift(h, dx * t, dy * t) - h - slope * t * .5)
        return sm(0, .5, o)
    def shift(s, h, dx, dy): return np.roll(h, (int(round(dy * S)), int(round(dx * S))), (0, 1))
    # layouts: each gives (inside distance in texels, id, local u, local v)
    def bricks(s, rows, per, jx=.25, jy=.0, stagger=.5, wob=.25, wsize=5):
        """rows of blocks; per: how many across"""
        X = s.x + wob * s.nz(wsize, p=4); Y = s.y + wob * s.nz(wsize, p=4)
        hs = 1 + jy * s.r.uniform(-1, 1, rows); e = np.concatenate([[0], np.cumsum(hs / hs.sum() * s.h)])
        Y = Y % s.h; X = X % s.w
        row = np.clip(np.searchsorted(e, Y, 'right') - 1, 0, rows - 1)
        D = np.zeros_like(X); I = np.zeros(X.shape, int); U = np.zeros_like(X); V = np.zeros_like(X)
        for j in range(rows):
            m = row == j; n = per if np.isscalar(per) else per[j % len(per)]
            bw = s.w / n; ed = (np.arange(n) + jx * s.r.uniform(-1, 1, n) + (j % 2) * stagger) * bw
            ed = np.sort(ed % s.w); x = X[m]; k = np.searchsorted(ed, x, 'right') - 1
            a = ed[k]; b = np.where(k == n - 1, ed[0] + s.w, ed[(k + 1) % n]); a = np.where(k < 0, ed[-1] - s.w, a); 
            b = np.where(k < 0, ed[0], b); k = k % n
            y = Y[m]; dx = np.minimum(x - a, b - x); dy = np.minimum(y - e[j], e[j + 1] - y)
            c = 1.6; qx, qy = np.maximum(c - dx, 0), np.maximum(c - dy, 0)     # rounded corners
            D[m] = np.where((qx > 0) & (qy > 0), c - np.hypot(qx, qy), np.minimum(dx, dy))
            I[m] = j * 64 + k; U[m] = (x - a) / (b - a) * 2 - 1; V[m] = (y - e[j]) / (e[j + 1] - e[j]) * 2 - 1
        return D, I, U, V
    def stones(s, n, ax=1., relax=3, wob=.4, wsize=5):
        """stones as found: n of them, ax: how much wider than high"""
        box = np.array([s.w / ax, s.h]); p = s.r.uniform(0, 1, (n, 2)) * box
        g = np.stack(np.meshgrid(np.linspace(0, box[0], 96, False), np.linspace(0, box[1], 96, False)), -1).reshape(-1, 2)
        for _ in range(relax):
            _, k = cKDTree(p, boxsize=box).query(g)
            for i in range(n):
                q = g[k == i]
                if len(q): p[i] = np.minimum((p[i] + ((q - p[i] + box / 2) % box - box / 2).mean(0)) % box, box - 1e-9)
        P = np.stack([((s.x + wob * s.nz(wsize, p=4)) / ax), s.y + wob * s.nz(wsize, p=4)], -1) % box
        P = np.minimum(P, box - 1e-9)
        _, k = cKDTree(p, boxsize=box).query(P, k=min(8, n))
        w = lambda d: (d + box / 2) % box - box / 2
        a = w(p[k[..., 0]] - P); D = np.full(s.x.shape, 99.)
        for j in range(1, k.shape[-1]):
            b = w(p[k[..., j]] - P); d = b - a; l = np.linalg.norm(d, axis=-1) + 1e-9
            D = np.minimum(D, ((a + b) / 2 * d).sum(-1) / l)
        R = np.sqrt(s.w * s.h / n / ax) / 2
        return D, k[..., 0], -a[..., 0] / R, -a[..., 1] / R
    def per(s, I, lo=-1, hi=1):
        """one random number for each piece"""
        ids, inv = np.unique(I, return_inverse=True); return s.r.uniform(lo, hi, len(ids))[inv].reshape(I.shape)
    def own(s, img, I):
        """a different part of img in each piece, so a grain doesn't run through the joints"""
        return s.at(img, s.x + s.per(I, 0, s.w), s.y + s.per(I, 0, s.h))
    def grain(s, vertical=False, fine=1.1, sway=1.2, length=26, knots=(), I=None, stretch=.09):
        """wood: 0..1. Lines that run along and bend round knots; knots: (x, y, size)"""
        X, Y = (s.y, s.x) if vertical else (s.x, s.y); w, h = (s.h, s.w) if vertical else (s.w, s.h)
        low = s.nz(*( (h / 2, length) if vertical else (length, h / 2)), p=3)
        c = Y + sway * low; kn = np.zeros_like(X)
        for kx, ky, kr in knots:
            dx = (X - kx + w / 2) % w - w / 2; dy = (Y - ky + h / 2) % h - h / 2
            r = np.hypot(dx * .55, dy); c = c + np.sign(dy) * -kr * 1.1 * np.exp(-(r / kr / 1.5) ** 2) * (1 - np.exp(-(dy / kr * 2) ** 2)); kn = np.maximum(kn, 1 - sm(kr * .35, kr * .85, r))
        if I is not None: c = c + s.per(I, 0, h)
        n = 1024; f = np.fft.rfftfreq(n, h / n); sp = np.fft.rfft(s.r.standard_normal(n)) * (1 + (f * fine * 4) ** 2) ** -.8; sp[0] = 0
        l = np.fft.irfft(sp, n); l = ndtr((l - l.mean()) / l.std())
        g = np.interp((c % h) / h * n, np.arange(n + 1), np.append(l, l[0]))
        st = s.nz(*((.5, 9) if vertical else (9, .5)), p=2)
        return np.clip(g * .8 + .1 + stretch * st, 0, 1), kn
    # drawing pieces, one over another
    def pen(s, mode='RGBA'): return Pen(s)
    def out(s, col, a=None, sharp=.45, colours=None, sat=1., gain=1., lift=0.):
        return finish(s, col, a, sharp, colours, sat, gain, lift)

class Pen:
    """Paints polygons that wrap round the edges"""
    def __init__(p, t, wrapy=True):
        p.t = t; p.im = Image.new('RGBA', (t.W, t.H), (0, 0, 0, 0)); p.d = ImageDraw.Draw(p.im); p.wy = wrapy
        p.hm = Image.new('F', (t.W, t.H), 0); p.hd = ImageDraw.Draw(p.hm)
    def poly(p, pts, col, h=None):
        pts = np.asarray(pts) * S; c = tuple(int(max(0, min(1, v)) * 255) for v in col) + (255,)
        x0, y0 = pts.min(0); x1, y1 = pts.max(0)
        for ox in (-p.t.W, 0, p.t.W):
            if x1 + ox < 0 or x0 + ox > p.t.W: continue
            for oy in ((-p.t.H, 0, p.t.H) if p.wy else (0,)):
                if y1 + oy < 0 or y0 + oy > p.t.H: continue
                q = [(x + ox, y + oy) for x, y in pts]; p.d.polygon(q, fill=c)
                if h is not None: p.hd.polygon(q, fill=float(h))
    def blade(p, x, y, l, ang, w, root, tip, bend=0, n=4):
        """a blade of grass from its root, narrowing; ang 0 is up"""
        P = []; a = ang; q = np.array([x, y], float)
        for i in range(n + 1): P.append((q.copy(), a)); q = q + np.array([np.sin(a), -np.cos(a)]) * l / n; a += bend / n
        for i in range(n):
            (u, a0), (v, a1) = P[i], P[i + 1]; w0, w1 = w * (1 - i / n) / 2 + .1, w * (1 - (i + 1) / n) / 2 + .1
            n0, n1 = np.array([np.cos(a0), np.sin(a0)]), np.array([np.cos(a1), np.sin(a1)])
            p.poly([u - n0 * w0, u + n0 * w0, v + n1 * w1, v - n1 * w1], root + (tip - root) * (i / max(n - 1, 1)))
    def leaf(p, x, y, l, ang, w, col, light=.16, lobes=0):
        """a leaf: its lit half, its dark half, a rib, and the dark under it"""
        t = np.linspace(0, 1, 9); prof = np.sin(np.pi * t ** .75) * w / 2
        if lobes: prof = prof * (1 + .35 * np.cos(t * np.pi * 2 * lobes))
        d = np.array([np.sin(ang), -np.cos(ang)]); n = np.array([d[1], -d[0]]); n = n if n[1] < 0 or (n[1] == 0 and n[0] < 0) else -n
        o = np.array([x, y], float); mid = [o + d * l * k for k in t]
        sh = np.array([.35, .6]); full = [m + n * q * 1.12 + sh for m, q in zip(mid, prof)] + [m - n * q * 1.12 + sh for m, q in zip(mid[::-1], prof[::-1])]
        p.poly(full, col * .28)
        p.poly([m + n * q for m, q in zip(mid, prof)] + mid[::-1], col + light)
        p.poly([m - n * q for m, q in zip(mid, prof)] + mid[::-1], col * .78)
    def arr(p):
        a = np.asarray(p.im).astype(float) / 255; return a[..., :3], a[..., 3], np.asarray(p.hm).astype(float)

def box(a, k=S): return a.reshape(a.shape[0] // k, k, a.shape[1] // k, k, -1).mean((1, 3))
def finish(t, col, a, sharp, colours, sat, gain, lift):
    if a is None: a = np.ones(col.shape[:2])
    al = box(a)[..., 0]; c = box(col * a[..., None]) / np.maximum(al, 1e-3)[..., None]
    hole = al < .5
    if hole.any() and not hole.all():      # what's see-through takes its neighbour's colour, so no fringe shows
        from scipy.ndimage import distance_transform_edt as edt
        i = edt(al < .25, return_distances=False, return_indices=True); c = c[i[0], i[1]]
    lum = lambda c: (c @ np.array([.3, .59, .11]))[..., None]
    b = gaussian_filter(c, (.8, .8, 0), mode='wrap'); c = c + sharp * lum(c - b)
    g = lum(c); c = g + (c - g) * sat; c = (c * gain + lift).clip(0, 1)
    if t.w * t.h > 2048 and colours is None: colours = 16
    if colours: c = few(c, colours, t)
    c = np.round(c * 31).astype(np.uint8); c = (c << 3) | (c >> 2)
    return Image.fromarray(np.dstack([c, np.where(hole, 0, 255).astype(np.uint8)]), 'RGBA')
def few(c, n, t):
    px = c.reshape(-1, 3); w = np.array([.55, .77, .35]); q = px * w; r = np.random.default_rng(1)
    k = q[np.argsort(q.sum(1))[np.linspace(0, len(q) - 1, n).astype(int)]] + r.normal(0, .004, (n, 3))
    for _ in range(25):
        i = cKDTree(k).query(q)[1]
        for j in range(n):
            if (i == j).any(): k[j] = q[i == j].mean(0)
            else: k[j] = q[r.integers(len(q))]
    return (k[cKDTree(k).query(q)[1]] / w).reshape(c.shape)
