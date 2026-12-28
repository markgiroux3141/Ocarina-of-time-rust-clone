"""view.draw, all triangles at once: the same picture, much sooner."""
from view import *
import view
FL = {}
def floor(eye, at, W, H, fov, bg, shadows): return view.draw([], eye, at, W, H, fov, bg, shadows=shadows)
def draw(parts, eye, at, W=320, H=240, fov=45, bg=((.36, .42, .50), (.62, .62, .56)), L=SUN, shadows=(), floor=None):
    key = (tuple(np.round(eye, 6)), tuple(np.round(at, 6)), W, H, fov, tuple(shadows), floor, bg)
    if key not in FL: FL.clear(); FL[key] = view.draw([], eye, at, W, H, fov, bg, shadows=shadows, raw=True, floor=floor)
    I, Z = (q.copy().reshape(H * W, -1) for q in FL[key]); Z = Z[:, 0]; R, e = look(eye, at); f = .5 * H / np.tan(np.radians(fov) / 2); T = []; n = 0; Xs, Ys, ws, Cs, Us, Fs, own = [], [], [], [], [], [], []
    for j, q in enumerate(parts):
        P = (q['P'] - e) @ R.T; w = -P[:, 2]; X = W / 2 + f * P[:, 0] / np.maximum(w, .1); Y = H / 2 - f * P[:, 1] / np.maximum(w, .1); F = np.asarray(q['F']); a, b, c = F.T; A = (X[b] - X[a]) * (Y[c] - Y[a]) - (X[c] - X[a]) * (Y[b] - Y[a]); ok = (np.minimum(np.minimum(w[a], w[b]), w[c]) >= 1) & (abs(A) >= 1e-9) & ((A <= 0) | bool(q.get('two'))); F = F[ok]
        if not len(F): continue
        C = q['C'] * (shade(q['N'], L) if q.get('lit', True) else 1); Xs.append(X[F]); Ys.append(Y[F]); ws.append(w[F]); Cs.append(np.broadcast_to(C, (len(X), 3))[F]); Us.append(q['U'][F]); own.append(np.full(len(F), j))
    X, Y, w, C, U, own = map(np.concatenate, (Xs, Ys, ws, Cs, Us, own)); x0 = np.maximum(X.min(1).astype(int), 0); x1 = np.minimum(X.max(1).astype(int) + 2, W); y0 = np.maximum(Y.min(1).astype(int), 0); y1 = np.minimum(Y.max(1).astype(int) + 2, H); nx, ny = np.maximum(x1 - x0, 0), np.maximum(y1 - y0, 0); N = nx * ny; t = np.repeat(np.arange(len(N)), N); k = np.arange(N.sum()) - np.repeat(np.cumsum(N) - N, N); ix, iy = x0[t] + k % nx[t], y0[t] + k // nx[t]; x, y = ix + .5, iy + .5
    ax, ay = X[t, 0], Y[t, 0]; bx, by, cx, cy = X[t, 1] - ax, Y[t, 1] - ay, X[t, 2] - ax, Y[t, 2] - ay; A = bx * cy - cx * by; l1 = ((x - ax) * cy - cx * (y - ay)) / A; l2 = (bx * (y - ay) - (x - ax) * by) / A; l0 = 1 - l1 - l2; m = (l0 >= -1e-6) & (l1 >= -1e-6) & (l2 >= -1e-6); t = t[m]; K = np.stack([l0[m], l1[m], l2[m]], -1) / w[t]; z = 1 / K.sum(1); px = iy[m] * W + ix[m]; o = z < Z[px]; t, K, z, px = t[o], K[o] * z[o][:, None], z[o], px[o]; col = np.einsum('ij,ijk->ik', K, C[t]); uv = np.einsum('ij,ijk->ik', K, U[t]); al = np.ones(len(t), bool); ow = own[t]
    for j in np.unique(ow):
        q = parts[j]
        if q['tex'] is None: continue
        i = np.nonzero(ow == j)[0]; s = sample(q['tex'], uv[i, 0], uv[i, 1], q.get('wrap', 'repeat')); al[i] = s[:, 3] > .5; col[i] *= s[:, :3]
    t, z, px, col = t[al], z[al], px[al], col[al]; o = np.lexsort((t, z, px)); px, col = px[o], col[o]; first = np.ones(len(px), bool); first[1:] = px[1:] != px[:-1]; I[px[first]] = np.clip(col[first], 0, 1); return np.round(np.clip(I.reshape(H, W, 3), 0, 1) * 31) / 31
