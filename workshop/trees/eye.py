"""Looks at trees without the game, seconds for a sheet of them; also takes their portraits for afar.

    python workshop/trees/eye.py OUT.png KIND:SEED[:LEVEL] ..."""
import os, sys
import numpy as np
from numba import njit
from PIL import Image
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
import grow
@njit(cache=True)
def _fill(P, F, U, C, T, im, Z):
    H, W = Z.shape; h, w = T.shape[:2]
    for f in range(len(F)):
        a, b, c = F[f]; x0, y0, z0 = P[a]; x1, y1, z1 = P[b]; x2, y2, z2 = P[c]; A = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)
        if A >= -1e-9: continue
        for y in range(max(int(min(y0, y1, y2)), 0), min(int(max(y0, y1, y2)) + 2, H)):
            for x in range(max(int(min(x0, x1, x2)), 0), min(int(max(x0, x1, x2)) + 2, W)):
                X, Y = x + .5, y + .5; k1 = ((X - x0) * (y2 - y0) - (x2 - x0) * (Y - y0)) / A; k2 = ((x1 - x0) * (Y - y0) - (X - x0) * (y1 - y0)) / A; k0 = 1 - k1 - k2
                if k0 < 0 or k1 < 0 or k2 < 0: continue
                z = k0 * z0 + k1 * z1 + k2 * z2
                if z >= Z[y, x]: continue
                u = k0 * U[a, 0] + k1 * U[b, 0] + k2 * U[c, 0]; v = k0 * U[a, 1] + k1 * U[b, 1] + k2 * U[c, 1]; t = T[min(max(int(v * h), 0), h - 1), min(max(int(u * w), 0), w - 1)]
                if t[3] < 128: continue
                Z[y, x] = z
                for i in range(3): im[y, x, i] = t[i] / 255 * (k0 * C[a, i] + k1 * C[b, i] + k2 * C[c, i])
def look(mesh, T, turn, w, h, scale, foot, pitch=0., over=3):
    """straight on, no perspective: (h, w, 4), 0 to 1. foot: how far its foot is above the lower edge, in units"""
    V, F, U, C = mesh; a, p = np.radians(turn), np.radians(pitch); x = V[:, 0] * np.cos(a) - V[:, 2] * np.sin(a); z = V[:, 0] * np.sin(a) + V[:, 2] * np.cos(a); y = V[:, 1] * np.cos(p) - z * np.sin(p); z = z * np.cos(p) + V[:, 1] * np.sin(p); k = scale * over; P = np.stack([w * over / 2 + x * k, h * over - (y + foot) * k, -z], -1); im, Z = np.zeros((h * over, w * over, 3)), np.full((h * over, w * over), 1e9); _fill(P, F, U, C.astype(float), T, im, Z); on = (Z < 1e8)[..., None] * 1.; f = lambda q: q.reshape(h, over, w, over, -1).mean((1, 3)); al = f(on); return np.dstack([f(im * on) / np.maximum(al, 1e-6), al])
def show(o, sky=(.55, .66, .82)): return Image.fromarray((np.clip(o[..., :3] * o[..., 3:] + np.array(sky) * (1 - o[..., 3:]), 0, 1) * 255).astype(np.uint8))
if __name__ == '__main__':
    W, H = 460, 520; A = [a.split(':') for a in sys.argv[2:]]; n = min(len(A), 4); s = Image.new('RGB', (W * n, H * -(-len(A) // n)))
    for i, a in enumerate(A): t = grow.KINDS[a[0]](int(a[1]), int(a[2]) if len(a) > 2 else 0); m = t.mesh(); k = min(490 / (np.ptp(m[0][:, 1]) + 20), 440 / np.ptp(m[0][:, [0, 2]], axis=0).max()); print(*a, len(m[1]), 'triangles', m[0].max(0).round(), m[0].min(0).round(), len(t.lobes)); s.paste(show(look(m, t.sheet.im, 20, W, H, k, 24, 6)), (i % n * W, i // n * H))
    s.save(sys.argv[1])
