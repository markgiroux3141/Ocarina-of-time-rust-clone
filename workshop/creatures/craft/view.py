"""Draws a model as the console did: few pixels, light held at the corners, three texels blended to a pixel, no smooth edges.
A model is a list of parts: dict(P (n,3), N (n,3), C (n,3) 0..1, U (n,2), F (m,3), tex (h,w,4) 0..1 or None, wrap 'repeat|mirror|clamp', two: bool, lit: bool)."""
import numpy as np, json, struct, io, os
from PIL import Image
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..'))
def wrapped(i, n, how):
    if how == 'clamp': return np.clip(i, 0, n - 1)
    if how == 'mirror': i = np.mod(i, 2 * n); return np.where(i < n, i, 2 * n - 1 - i)
    return np.mod(i, n)
def sample(t, u, v, wrap):
    h, w = t.shape[:2]; wu, wv = wrap if isinstance(wrap, tuple) else (wrap, wrap); x, y = u * w - .5, v * h - .5; i, j = np.floor(x).astype(int), np.floor(y).astype(int); a, b = (x - i)[..., None], (y - j)[..., None]
    g = lambda p, q: t[wrapped(q, h, wv), wrapped(p, w, wu)]; lo = a + b < 1
    return np.where(lo, g(i, j) * (1 - a - b) + g(i + 1, j) * a + g(i, j + 1) * b, g(i + 1, j + 1) * (a + b - 1) + g(i, j + 1) * (1 - a) + g(i + 1, j) * (1 - b))
SUN = dict(amb=(.41, .39, .40), a=((.45, .72, .53), (.62, .60, .54)), b=((-.6, -.25, -.45), (.10, .12, .18)))
def shade(N, L):
    c = np.tile(np.array(L['amb'], float), (len(N), 1))
    for k in 'ab': d = np.array(L[k][0], float); d /= np.linalg.norm(d); c += np.clip(N @ d, 0, 1)[:, None] * np.array(L[k][1])
    return np.minimum(c, 1)
def look(eye, at, up=(0, 1, 0)):
    f = np.subtract(at, eye).astype(float); f /= np.linalg.norm(f); r = np.cross(f, up); r /= np.linalg.norm(r); return np.stack([r, np.cross(r, f), -f]), np.array(eye, float)
def draw(parts, eye, at, W=320, H=240, fov=45, bg=((.36, .42, .50), (.62, .62, .56)), L=SUN, shadows=(), ground=True, raw=False, floor=None):
    ss = 1; R, e = look(eye, at); f = .5 * H / np.tan(np.radians(fov) / 2); y = np.linspace(0, 1, H)[:, None, None]; I = np.broadcast_to(np.array(bg[0]) * (1 - y) + np.array(bg[1]) * y, (H, W, 3)).copy(); Z = np.full((H, W), 1e9)
    yy, xx = np.mgrid[0:H, 0:W]
    if ground:     # a plain floor with a round shadow under each
        d = np.stack([(xx - W / 2 + .5) / f, -(yy - H / 2 + .5) / f, -np.ones((H, W))], -1) @ R; t = np.where(d[..., 1] < -1e-4, -e[1] / np.minimum(d[..., 1], -1e-4), 1e9); p = e + d * t[..., None]; ok = t < 4000
        g = np.array([.47, .44, .36]) * (1 - .10 * ((np.floor(p[..., 0] / 40) + np.floor(p[..., 2] / 40)) % 2))[..., None]; g = g if floor is None else floor(p); k = np.clip(t / 1600, 0, 1)[..., None]; g = g * (1 - k) + np.array(bg[1]) * k
        for x, z, r in shadows: g = g * (1 - .55 * np.clip(1.25 - np.hypot(p[..., 0] - x, p[..., 2] - z) / r, 0, 1) ** .8)[..., None]
        I[ok] = g[ok]; Z[ok] = t[ok]
    if raw: return I, Z
    for q in parts:
        P = (q['P'] - e) @ R.T; w = -P[:, 2]; X = W / 2 + f * P[:, 0] / np.maximum(w, .1); Y = H / 2 - f * P[:, 1] / np.maximum(w, .1); C = q['C'] * (shade(q['N'], L) if q.get('lit', True) else 1); U = q['U']; t = q['tex']
        for a, b, c in q['F']:
            if min(w[a], w[b], w[c]) < 1: continue
            A = (X[b] - X[a]) * (Y[c] - Y[a]) - (X[c] - X[a]) * (Y[b] - Y[a])
            if abs(A) < 1e-9 or (A > 0 and not q.get('two')): continue
            x0, x1 = max(int(min(X[a], X[b], X[c])), 0), min(int(max(X[a], X[b], X[c])) + 2, W); y0, y1 = max(int(min(Y[a], Y[b], Y[c])), 0), min(int(max(Y[a], Y[b], Y[c])) + 2, H)
            if x0 >= x1 or y0 >= y1: continue
            x, yv = xx[y0:y1, x0:x1] + .5, yy[y0:y1, x0:x1] + .5
            l1 = ((x - X[a]) * (Y[c] - Y[a]) - (X[c] - X[a]) * (yv - Y[a])) / A; l2 = ((X[b] - X[a]) * (yv - Y[a]) - (x - X[a]) * (Y[b] - Y[a])) / A; l0 = 1 - l1 - l2; m = (l0 >= -1e-6) & (l1 >= -1e-6) & (l2 >= -1e-6)
            if not m.any(): continue
            iw = l0[m] / w[a] + l1[m] / w[b] + l2[m] / w[c]; z = 1 / iw; o = z < Z[y0:y1, x0:x1][m]
            if not o.any(): continue
            k = np.stack([l0[m][o] / w[a], l1[m][o] / w[b], l2[m][o] / w[c]], -1) * z[o][:, None]; col = k @ C[[a, b, c]]
            if t is not None:
                uv = k @ U[[a, b, c]]; s = sample(t, uv[:, 0], uv[:, 1], q.get('wrap', 'repeat')); al = s[:, 3] > .5; col = col * s[:, :3]
            else: al = np.ones(len(col), bool)
            iy, ix = np.nonzero(m); iy, ix = iy[o][al] + y0, ix[o][al] + x0; I[iy, ix] = np.clip(col[al], 0, 1); Z[iy, ix] = z[o][al]
    return np.round(np.clip(I, 0, 1) * 31) / 31
def image(I, k=1): return Image.fromarray((I * 255 + .5).astype(np.uint8)).resize((I.shape[1] * k, I.shape[0] * k), Image.NEAREST)
def place(parts, at=(0, 0, 0), turn=0, scale=1.):
    t = np.radians(turn); M = np.array([[np.cos(t), 0, np.sin(t)], [0, 1, 0], [-np.sin(t), 0, np.cos(t)]]); return [{**q, 'P': q['P'] * scale @ M.T + np.array(at), 'N': q['N'] @ M.T} for q in parts]
def glb(name):
    b = open(os.path.join(ROOT, 'out', 'glb', 'characters', name + '.glb'), 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; j = json.loads(b[20:20 + n]); B = b[28 + n:]; T = {5120: 'i1', 5121: 'u1', 5122: '<i2', 5123: '<u2', 5125: '<u4', 5126: '<f4'}
    def acc(i): a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]; c = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}[a['type']]; t = np.dtype(T[a['componentType']]); o = v.get('byteOffset', 0) + a.get('byteOffset', 0); s = v.get('byteStride', c * t.itemsize); r = np.stack([np.frombuffer(B, t, c, o + k * s) for k in range(a['count'])]).astype(float); return r / np.iinfo(t).max if a.get('normalized') else r
    out = []
    for m in j['meshes']:
        for p in m['primitives']:
            at = p['attributes']; P = acc(at['POSITION']); mt = j['materials'][p['material']] if 'material' in p else {}; pb = mt.get('pbrMetallicRoughness', {}); tex = None; wr = 'repeat'
            if 'baseColorTexture' in pb: tx = j['textures'][pb['baseColorTexture']['index']]; im = j['images'][tx['source']]; v = j['bufferViews'][im['bufferView']]; tex = np.array(Image.open(io.BytesIO(B[v.get('byteOffset', 0):][:v['byteLength']])).convert('RGBA')) / 255.; s = j['samplers'][tx['sampler']] if 'sampler' in tx else {}; wr = tuple({33071: 'clamp', 33648: 'mirror', 10497: 'repeat'}[s.get(k, 10497)] for k in ('wrapS', 'wrapT'))
            C = acc(at['COLOR_0'])[:, :3] if 'COLOR_0' in at else np.ones((len(P), 3)); C = C * np.array(pb.get('baseColorFactor', [1, 1, 1, 1])[:3]); F = acc(p['indices']).astype(int).reshape(-1, 3) if 'indices' in p else np.arange(len(P)).reshape(-1, 3)
            out.append(dict(P=P, N=acc(at['NORMAL']) if 'NORMAL' in at else np.zeros_like(P), C=C, U=acc(at['TEXCOORD_0']) if 'TEXCOORD_0' in at else np.zeros((len(P), 2)), F=F, tex=tex, wrap=wr, two=mt.get('doubleSided', False), lit='NORMAL' in at))
    return out
def sheet(ims, cols, pad=4):
    w, h = max(i.width for i in ims), max(i.height for i in ims); r = (len(ims) + cols - 1) // cols; S = Image.new('RGB', (cols * (w + pad), r * (h + pad)), (20, 20, 24))
    for k, i in enumerate(ims): S.paste(i, ((k % cols) * (w + pad), (k // cols) * (h + pad)))
    return S
def bounds(parts): P = np.concatenate([q['P'][np.unique(q['F'])] for q in parts]); return P.min(0), P.max(0)
def framed(parts, turn=25, W=200, H=240, k=2, high=.18, close=1.0, **kw):
    lo, hi = bounds(parts); parts = place(parts, (-(lo[0] + hi[0]) / 2, -lo[1], -(lo[2] + hi[2]) / 2), 0); parts = place(parts, turn=turn); lo, hi = bounds(parts); h, w = hi[1], max(hi[0], -lo[0]) * 2; d = max(h * 1.15, w * 1.1 * H / W) / (2 * np.tan(np.radians(15))) * close + (hi[2] - lo[2]) / 2
    return image(draw(parts, (0, h * .5 + d * high, d), (0, h * .5, 0), W, H, 30, shadows=[(0, 0, max((hi[2] - lo[2]) / 2, w / 4))], **kw), k)
