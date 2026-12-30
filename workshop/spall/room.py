"""How much room there is to stand: python workshop/spall/room.py OUT.png. Light is free, by how far the nearest thing is; the marks are who's in place.json."""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt as far
W = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), 'out', 'worlds', 'spall', 'places', 'spall'); S = 4
def room():
    d = json.load(open(os.path.join(W, 'model', 'level.json'))); O = d.get('objects') or d.get('objs'); O = O.values() if isinstance(O, dict) else O; P = []
    for o in O:
        V = np.array(o['verts'], float).reshape(-1, 3); V = np.stack([V[:, 0], V[:, 2], -V[:, 1]], 1); F = np.array(o['tris'], int).reshape(-1, 3); q = np.array(o['surface'], int); F = F[q >= 0]
        if not len(F): continue
        T = V[F]; T = T[(T[..., 1].min(1) < 190)]; n = np.ceil(np.maximum(np.linalg.norm(T[:, 1] - T[:, 0], axis=1), np.linalg.norm(T[:, 2] - T[:, 0], axis=1)) / 5).astype(int) + 1
        for k in np.unique(n): t = T[n == k]; i, j = np.mgrid[0:k + 1, 0:k + 1]; m = i + j <= k; a, b = i[m] / k, j[m] / k; P.append((t[:, None, 0] + a[None, :, None] * (t[:, None, 1] - t[:, None, 0]) + b[None, :, None] * (t[:, None, 2] - t[:, None, 0])).reshape(-1, 3))
    return np.concatenate(P)
if __name__ == '__main__':
    P = room(); x0, z0, x1, z1 = -660, -660, 1380, 680; w, h = (x1 - x0) // S, (z1 - z0) // S; ix, iz = ((P[:, 0] - x0) // S).astype(int), ((P[:, 2] - z0) // S).astype(int); ok = (ix >= 0) & (ix < w) & (iz >= 0) & (iz < h); P, ix, iz = P[ok], ix[ok], iz[ok]
    X = x0 + (np.arange(w) + .5) * S; fl = np.zeros((h, w)); fl[:] = -44 * np.clip((X - 640) / 210, 0, 1); Z = z0 + (np.arange(h) + .5) * S; fl[np.ix_((Z < -292), (X > -300) & (X < 392))] = 60; fl[:, X < -520] = 130
    y = P[:, 1] - fl[iz, ix]; b = np.zeros((h, w), bool); q = (y > 16) & (y < 110); b[iz[q], ix[q]] = True; D = far(~b) * S; im = Image.fromarray(np.where(D > 0, 60 + np.clip(D, 0, 90) * 2, 0).astype(np.uint8)).convert('RGB').resize((w * 3, h * 3)); d = ImageDraw.Draw(im); at = lambda x, z: ((x - x0) / S * 3, (z - z0) / S * 3)
    for x in range(-600, 1380, 100): d.line([at(x, z0), at(x, z1)], fill=(70, 110, 150)); d.text(at(x + 4, z0 + 4), str(x), fill=(255, 220, 90))
    for z in range(-600, 680, 100): d.line([at(x0, z), at(x1, z)], fill=(70, 110, 150)); d.text(at(x0 + 4, z + 4), str(z), fill=(255, 220, 90))
    for t in json.load(open(os.path.join(W, 'place.json')))['things']:
        if t.get('settings', {}).get('stands', True) and t['prefab'] == 'scripted/figure': x, z = t['at'][0], t['at'][2]; r = t['settings'].get('radius', 20); a, c = at(x - r, z - r); e, g = at(x + r, z + r); d.ellipse([a, c, e, g], outline=(255, 90, 60), width=2); f = np.radians(t['facing']); d.line([at(x, z), at(x + np.sin(f) * r * 1.5, z + np.cos(f) * r * 1.5)], fill=(255, 90, 60), width=2); d.text(at(x - 8, z - 4), t['id'], fill=(255, 255, 255)); i, j = int((z - z0) // S), int((x - x0) // S); print(t['id'], 'radius', r, 'free', round(float(D[i, j])))
    im.save(sys.argv[1])
