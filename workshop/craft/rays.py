"""Rays against triangles, quickly: what stands in the light of what. rays = Rays(corners); rays.far(origins, directions, limit)"""
import numpy as np
from numba import njit, prange

@njit(cache=True)
def _split(lo, hi, mid, order, start, end, nodes_lo, nodes_hi, left, right, first, count):
    stack = [(start, end, -1, 0)]; n = 0
    while stack:
        a, b, parent, side = stack.pop(); i = n; n += 1
        if parent >= 0:
            if side == 0: left[parent] = i
            else: right[parent] = i
        for k in range(3):
            l, h = 1e30, -1e30
            for q in range(a, b):
                t = order[q]
                if lo[t, k] < l: l = lo[t, k]
                if hi[t, k] > h: h = hi[t, k]
            nodes_lo[i, k] = l; nodes_hi[i, k] = h
        if b - a <= 4: first[i] = a; count[i] = b - a; continue
        ax = 0; w = -1.
        for k in range(3):
            l, h = 1e30, -1e30
            for q in range(a, b):
                v = mid[order[q], k]
                if v < l: l = v
                if v > h: h = v
            if h - l > w: w = h - l; ax = k
        part = order[a:b]; s = part[np.argsort(mid[part, ax])]
        order[a:b] = s; m = (a + b) // 2; stack.append((a, m, i, 0)); stack.append((m, b, i, 1))
    return n

@njit(parallel=True, fastmath=True, cache=True)
def _far(O, D, limit, A, E1, E2, order, nlo, nhi, left, right, first, count, any_):
    """how far each ray gets; limit where nothing is in its way. any_: stops at the first thing, wherever"""
    out = np.empty(len(O), np.float32)
    for r in prange(len(O)):
        ox, oy, oz = O[r]; dx, dy, dz = D[r]
        ix = 1 / dx if abs(dx) > 1e-9 else 1e9; iy = 1 / dy if abs(dy) > 1e-9 else 1e9; iz = 1 / dz if abs(dz) > 1e-9 else 1e9
        best = limit[r]; stack = np.empty(64, np.int32); stack[0] = 0; sp = 1; done = False
        while sp and not done:
            sp -= 1; i = stack[sp]
            a = (nlo[i, 0] - ox) * ix; b = (nhi[i, 0] - ox) * ix; n = min(a, b); f = max(a, b)
            a = (nlo[i, 1] - oy) * iy; b = (nhi[i, 1] - oy) * iy; n = max(n, min(a, b)); f = min(f, max(a, b))
            a = (nlo[i, 2] - oz) * iz; b = (nhi[i, 2] - oz) * iz; n = max(n, min(a, b)); f = min(f, max(a, b))
            if n > f or f < 0 or n > best: continue
            if count[i] == 0: stack[sp] = left[i]; stack[sp + 1] = right[i]; sp += 2; continue
            for q in range(first[i], first[i] + count[i]):
                t = order[q]; e1x, e1y, e1z = E1[t]; e2x, e2y, e2z = E2[t]
                px = dy * e2z - dz * e2y; py = dz * e2x - dx * e2z; pz = dx * e2y - dy * e2x; det = e1x * px + e1y * py + e1z * pz
                if abs(det) < 1e-9: continue
                inv = 1 / det; tx = ox - A[t, 0]; ty = oy - A[t, 1]; tz = oz - A[t, 2]; u = (tx * px + ty * py + tz * pz) * inv
                if u < 0 or u > 1: continue
                qx = ty * e1z - tz * e1y; qy = tz * e1x - tx * e1z; qz = tx * e1y - ty * e1x; v = (dx * qx + dy * qy + dz * qz) * inv
                if v < 0 or u + v > 1: continue
                w = (e2x * qx + e2y * qy + e2z * qz) * inv
                if w > 1e-3 and w < best:
                    best = w
                    if any_: done = True; break
        out[r] = best
    return out

class Rays:
    def __init__(s, T):
        """T: (n, 3, 3), the corners of what's in the way"""
        T = np.asarray(T, np.float32); s.A, s.E1, s.E2 = T[:, 0].copy(), T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]; lo, hi = T.min(1), T.max(1); n = len(T); m = 2 * n + 2; s.order = np.arange(n, dtype=np.int32)
        s.lo, s.hi = np.zeros((m, 3), np.float32), np.zeros((m, 3), np.float32); s.left, s.right, s.first, s.count = [np.zeros(m, np.int32) for _ in range(4)]
        _split(lo, hi, T.mean(1), s.order, 0, n, s.lo, s.hi, s.left, s.right, s.first, s.count)
    def far(s, O, D, limit, any_=False):
        O = np.ascontiguousarray(O, np.float32); D = np.ascontiguousarray(np.broadcast_to(np.asarray(D, np.float32), O.shape)); return _far(O, D, np.ascontiguousarray(np.broadcast_to(np.float32(limit), (len(O),))), s.A, s.E1, s.E2, s.order, s.lo, s.hi, s.left, s.right, s.first, s.count, any_)
