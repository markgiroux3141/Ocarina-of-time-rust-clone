"""The Grin as one sees it from the field: a small face with fire in its eyes, high on the Tor. It's the real one (workshop/hold), drawn once from straight ahead, and laid on the mountain."""
import json, os
import numpy as np
from where import ROOT
FROM = os.path.join(ROOT, 'out', 'worlds', 'hold', 'places', 'grin', 'model'); X0, X1, Y0, Y1 = -1000., 1000., -90., 1690.
def picture(n=640):
    """its colours and how much of each spot there is, from straight ahead"""
    from PIL import Image; from numba import njit; from scipy.ndimage import gaussian_filter; from land import noise, sm
    @njit(cache=False)
    def draw(P, U, C, M, pics, size, k, out, deep):
        h, w = deep.shape
        for t in range(len(P)):
            a, b, c = P[t]; D = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
            if abs(D) < 1e-9: continue
            H, W = size[M[t]]
            for i in range(max(0, int(min(a[1], b[1], c[1]))), min(h, int(max(a[1], b[1], c[1])) + 2)):
                for j in range(max(0, int(min(a[0], b[0], c[0]))), min(w, int(max(a[0], b[0], c[0])) + 2)):
                    q = ((j - a[0]) * (c[1] - a[1]) - (i - a[1]) * (c[0] - a[0])) / D; r = ((b[0] - a[0]) * (i - a[1]) - (b[1] - a[1]) * (j - a[0])) / D
                    if q < -.001 or r < -.001 or q + r > 1.001: continue
                    p = 1 - q - r; z = p * a[2] + q * b[2] + r * c[2]
                    if z <= deep[i, j]: continue
                    u = int(((p * U[t, 0, 0] + q * U[t, 1, 0] + r * U[t, 2, 0]) % 1.) * W) % W; v = int(((p * U[t, 0, 1] + q * U[t, 1, 1] + r * U[t, 2, 1]) % 1.) * H) % H; x = pics[M[t], v, u]
                    if x[3] < .5: continue
                    deep[i, j] = z
                    for e in range(3): out[i, j, e] = x[e] * (p * C[t, 0, e] + q * C[t, 1, e] + r * C[t, 2, e])
    d = json.load(open(os.path.join(FROM, 'level.json'), encoding='utf8')); k = n / (X1 - X0); m = int((Y1 - Y0) * k); I = [np.asarray(Image.open(os.path.join(FROM, g['file'])).convert('RGBA')) for g in d['materials']]; size = np.array([i.shape[:2] for i in I]); size = np.minimum(size, 1024); pics = np.zeros((len(I), 1024, 1024, 4), np.float32)
    for i, a in enumerate(I): h, w = size[i]; pics[i, :h, :w] = np.asarray(Image.fromarray(a).resize((int(w), int(h)), Image.BOX), np.float32) / 255
    out, deep = np.zeros((m, n, 3), np.float32), np.full((m, n), -1e9)
    for o in d['objects']:
        if not o.get('render', True) or o['name'] in ('land', 'road', 'mist0') : continue
        V = np.array(o['verts'], float).reshape(-1, 3); V = np.stack([(V[:, 0] - X0) * k, (Y1 - V[:, 2]) * k, -V[:, 1]], 1); F = np.array(o['tris'], int).reshape(-1, 3); U = np.array(o['uvs'], float).reshape(-1, 3, 2).copy(); U[..., 1] = 1 - U[..., 1]; C = np.array(o['colors'], float).reshape(-1, 3) / 255; draw(V[F], U, C[F], np.array(o['material'], int), pics, size, k, out, deep)
    y, x = np.mgrid[0:m, 0:n]; X, Y = X0 + x / k, Y1 - y / k; e = np.minimum(np.minimum(X - X0, X1 - X), np.minimum(Y - Y0, Y1 - Y)) + 90 * noise(np.stack([X, Y, 0 * X], -1), 260, 3, 5)
    fire = (out[..., 0] - out[..., 2]).clip(0, 1) * (out[..., 0] > .5); soft = np.stack([gaussian_filter(fire, 7) * c for c in (1., .42, .10)], -1); inside = (deep < -60) & (np.abs(X) < 300) & (Y < 520) & (Y > 0); eye = sm(1.25, .7, np.hypot((np.abs(X) - 255) / 150, (Y - 757 - .2 * (np.abs(X) - 255)) / 60)) * (fire > .12); out = out * (1 - .8 * eye[..., None]) + eye[..., None] * np.array([1., .66, .20]) * .9; out = np.where(inside[..., None], np.maximum(out, np.array([.95, .40, .08]) * (.35 + .65 * sm(620, 60, Y))[..., None]), out)          # from this far the city's glow fills its throat
    return np.dstack([np.clip(out * 1.05 + .55 * soft, 0, 1), sm(20, 190, e)])
if __name__ == '__main__':
    from PIL import Image; import sys; a = picture(); Image.fromarray((np.dstack([a[..., :3] * a[..., 3:] + .5 * (1 - a[..., 3:])]) * 255).astype(np.uint8)).save(sys.argv[1])
