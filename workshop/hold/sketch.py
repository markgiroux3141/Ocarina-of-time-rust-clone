"""Plain grey sketches of the Hold's other places: flat faces with lines 32 units apart, gathered by winding.Grey, saved here. One walks them before anything is painted."""
import numpy as np
from land import Light, Level
import winding as W
def save(path, name, g, start, colour, sun=(.45, .8, .4), sun_col=(.95, .86, .72), sky_col=(.50, .58, .74), bounce=(.40, .40, .42), more={}, scene='spot00', theme='kokiri', also=()):
    """colour(P, N, light): what's seen of a face. more: pictures besides winding.pics(); also: what else to put in, each given the file and, if it takes it, the light"""
    T = np.array([P[list(t)] for P, _, _, mat, _, draw, _ in g.q if draw and mat not in ('lava', 'black', 'glow') for t in ((0, 1, 2), (0, 2, 3))]); T = T[np.linalg.norm(np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]), axis=1) > .1]
    L = Light(T, None, sun=sun, sun_col=sun_col, sky_col=sky_col, bounce=bounce); o = Level(path); [o.mat(k, im, scroll=(1, 1) if k == 'lava' else None) for k, im in {**W.pics(), **more}.items()]; D = {}
    for P, uv, n, mat, solid, draw, cut in g.q:
        if not draw: continue
        e = lambda i, j: np.linalg.norm(P[i] - P[j]); a, b = [max(1, int(np.ceil(max(*x) / cut))) for x in ((e(1, 0), e(2, 3)), (e(3, 0), e(2, 1)))]; s, t = [q.reshape(-1, 1) for q in np.meshgrid(np.linspace(0, 1, a + 1), np.linspace(0, 1, b + 1))]; m = lambda Q: Q[0] * (1 - s) * (1 - t) + Q[1] * s * (1 - t) + Q[2] * s * t + Q[3] * (1 - s) * t
        i = (np.arange(a) + (a + 1) * np.arange(b)[:, None]).ravel(); V = m(P); d = D.setdefault(mat, [[], [], [], [], 0]); d[0].append(V); d[1].append(m(uv) / 64); d[2].append(np.repeat(n[None], len(V), 0)); d[3].append(np.concatenate([np.stack([i, i + 1, i + a + 2], 1), np.stack([i, i + a + 2, i + a + 1], 1)]) + d[4]); d[4] += len(V)
    for mat, (V, U, N, F, _) in D.items():
        V, U, N, F = map(np.concatenate, (V, U, N, F)); q = V[F]; F = F[np.linalg.norm(np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]), axis=1) > .5]; o.add('grey_' + mat, V, F, U * (.25 if mat == 'lava' else 1), np.ones((len(V), 3)) if mat in ('lava', 'glow') else np.clip(colour(V, N, L), 0, 1), mat)
    [f(*(o, L)[:f.__code__.co_argcount - len(f.__defaults__ or ())]) for f in also]; W.solids(o, g); o.save(name, start, scene=scene, theme=theme); print(f'{name}, in grey: {len(g.q)} faces, {len(o.points)} solid points', flush=True)
