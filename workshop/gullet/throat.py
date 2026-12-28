"""The throat behind the face."""
from level import *
from mesh import *
def gullet_path(n=74):
    s = np.linspace(0, 1, n); z = 3302 + s * (4192 - 3302); w = sm(.12, .3, s) * sm(1., .82, s); x = NX + w * 74 * np.sin((s - .12) * 7.6); fl = Y + 1 - 46 * sm(.16, .42, s) + (BY - Y + 46 - .5) * sm(.50, .93, s); return s, np.stack([x, fl, z], -1)
def gullet():
    s, P = gullet_path(); n = len(s); sides = 26; r = np.random.default_rng(8); z = P[:, 2]; ribs = np.abs(np.sin(np.pi * (z - 3302) / 46)) ** .6; open_ = sm(.15, .02, s); thr = np.exp(-((z - 3402) / 26) ** 2); end = sm(.93, 1., s)
    rx = 58 + 10 * ribs + 16 * np.sin(s * 9) * sm(.2, .4, s) * (1 - end) + 6 * open_; rx = rx * (1 - thr) + 46 * thr; rx = rx * (1 - end) + 33 * end; hi = 104 + 9 * ribs + 22 * np.sin(s * 7 + 1) * sm(.2, .4, s) * (1 - end); hi = hi * (1 - thr) + 103 * thr; hi = hi * (1 - end) + 100 * end; lo = 26 * (1 - open_) + 62 * open_; hi = hi + 14 * open_
    th = np.linspace(0, 2 * np.pi, sides + 1); t = norm(np.gradient(P, axis=0)); t[:, 1] = 0; t = norm(t); side = np.stack([t[:, 2], 0 * s, -t[:, 0]], -1); mid = 40.; jit = gaussian_filter(r.normal(0, 1, (n, sides)), 1.0, mode=('nearest', 'wrap')) * 7; jit = np.concatenate([jit, jit[:, :1]], 1) * (1 - np.maximum(thr, np.maximum(end, sm(.03, 0, s))))[:, None]
    X = np.cos(th)[None] * (rx[:, None] + jit); C = np.sin(th)[None]; H = np.where(C > 0, mid + C * (hi - mid)[:, None] + jit * C, mid + C * (mid + lo)[:, None]); flat = 1 - open_[:, None] * .999; tongue = 3.2 * np.exp(-(X / 24) ** 2) * (1 + .5 * np.sin(z / 9))[:, None] * (1 - np.maximum(end, thr))[:, None]; fl = np.maximum(H, tongue - 2.5 * sm(16, 40, np.abs(X)) * (1 - thr[:, None])); H = np.where(open_[:, None] > .02, np.maximum(H, np.where(np.abs(X) < 0, 0, -200)), fl); near_ = open_[:, None] * 0; H = np.where((z[:, None] > 3330), np.maximum(H, tongue - 1.5), H)
    V = P[:, None] + side[:, None] * X[..., None]; V[..., 1] += H; N = np.cross(np.gradient(V, axis=0), np.gradient(V, axis=1)); N = norm(N); cen = P + [0, 45, 0]; N *= np.sign(((cen[:, None] - V) * N).sum(-1, keepdims=True).mean()) ; F, U = [], []
    for i in range(n - 1):
        for j in range(sides):
            q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            for tr in ((0, 1, 2), (0, 2, 3)): tr = [q[k] for k in tr[::-1]]; F.append([a * (sides + 1) + b for a, b in tr]); U.append([(b / sides * 3, z[a] / 130) for a, b in tr])
    dark = (.26 + .74 * ribs ** 1.4)[:, None] * (.72 + .28 * (C + 1) / 2); return (V, N, np.array(F), np.array(U, float), 'flesh', dark[..., None].repeat(3, 2)), s, P
