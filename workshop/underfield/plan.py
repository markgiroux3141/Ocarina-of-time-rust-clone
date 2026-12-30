"""python underfield/plan.py OUT.png, from workshop/: the village from above, drawn from what the files say, without building it.

Light brown is path, dark is what's solid between a hand and a head high, magenta where that stands in a path, red where it leaves less than 34 beside one. Then the same as a list."""
import sys, os
if __name__ == '__main__':
    PIC = sys.argv[1]; sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), 'craft', '.']; os.environ.update(WORKSHOP_WORLD='underfield', WORKSHOP_PLACE='hollow'); sys.argv = ['x']
    import numpy as np, terrain
    from PIL import Image, ImageDraw
    from scipy.ndimage import distance_transform_edt, label
    from shape import *
    terrain.height = lambda x, z, y=None: floor_y(x, z)
    import houses, built, props
    from buildings.form import yaw
    houses.height = built.height = props.height = terrain.height
    R, C = 1500, 5.; n = int(2 * R / C); g = np.arange(n) * C - R + C / 2; X, Z = np.meshgrid(g, g); H = floor_y(X, Z); hit = np.zeros((n, n), bool); who = {}
    for group, b, at_, turn_, name, k in houses.all_():
        if max(abs(at_[0]), abs(at_[2])) > R + 200 or at_[1] > 400: continue
        T = built.tris(b, yaw(turn_), np.array(at_, float)); T = T[0]; T = T[T[..., 1].min(1) < 260]
        s = np.clip((np.linalg.norm(T - np.roll(T, 1, 1), axis=2).max(1) / C * 1.5).astype(int) + 2, 2, 60)
        for q in np.unique(s):
            u, v = np.meshgrid(np.linspace(0, 1, q), np.linspace(0, 1, q)); w = u + v <= 1.0001; u, v = u[w][None, :, None], v[w][None, :, None]; t = T[s == q]; P = (t[:, None, 0] * (1 - u - v) + t[:, None, 1] * u + t[:, None, 2] * v).reshape(-1, 3); i = ((P[:, [0, 2]] + R) / C).astype(int); ok = ((i >= 0) & (i < n)).all(1); P, i = P[ok], i[ok]; h = P[:, 1] - H[i[:, 1], i[:, 0]]; i = i[(h > 9) & (h < 70)]; hit[i[:, 1], i[:, 0]] = True
            for a, b_ in {tuple(e) for e in i[::3]}: who.setdefault((b_, a), name)
    D = distance_transform_edt(~hit) * C; w = along(X, Z, WAYS); im = np.full((n, n, 3), (120, 150, 90), np.uint8); im[water_d(X, Z) < 0] = 80, 120, 190; im[w < 0] = 200, 170, 120; im[inside(X, Z) < 0] = 70, 60, 55; im[hit] = 40, 20, 20; bad = (w < -8) & (D < 34); im[bad & ~hit] = 255, 60, 40; im[(w < 0) & hit] = 255, 0, 255
    I = Image.fromarray(im).resize((n * 3, n * 3), 0); d = ImageDraw.Draw(I); f = lambda x, z: ((x + R) / C * 3, (z + R) / C * 3)
    for i, (q, x, z, t, r) in enumerate(houses.small()): a, b = f(x, z); d.text((a - 10, b - 4), f'y{i}', fill=(0, 255, 255))
    for x, y, z, s, i in props.trees():
        if max(abs(x), abs(z)) < R: a, b = f(x, z); d.ellipse([a - 14, b - 14, a + 14, b + 14], fill=(20, 90, 30))
    for (x0, z0), (x1, z1) in BRIDGES: d.line([*f(x0, z0), *f(x1, z1)], fill=(230, 210, 160), width=30)
    place = os.path.join('..', 'out', 'worlds', 'underfield', 'places', 'hollow', 'place.json')
    if '-n' not in os.environ.get('PLAN', '') and os.path.exists(place):          # as they were when the place was last written
        import json
        for t in json.load(open(place, encoding='utf8'))['things']:
            (x, y, z), p = t['at'], t.get('prefab', '')
            if y < 120 and max(abs(x), abs(z)) < R and not p.startswith(('lights', 'plants/grass', 'sounds')): a, b = f(x, z); d.ellipse([a - 6, b - 6, a + 6, b + 6], fill=(255, 255, 0)); d.text((a + 7, b - 6), t['id'], fill=(255, 255, 255))
    I.save(PIC); lab, k = label(bad)
    for j in range(1, k + 1):
        c = np.argwhere(lab == j)
        if len(c) > 30: print([round(v) for v in g[c.mean(0).astype(int)[::-1]]], len(c) * 25, {who.get((a + i, b + e)) for a, b in c[::5] for i in range(-6, 7, 2) for e in range(-6, 7, 2)} - {None})
