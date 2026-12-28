"""Writes a Body as a .glb: its bones, its skin, its pictures and its movements, for the engine, Blender or anything else that reads glTF."""
import io, json, struct
import numpy as np
from PIL import Image
RATE = 20
def quat(R):
    """x, y, z, w of a turning matrix"""
    R = np.asarray(R, float); t = [R[0, 0] - R[1, 1] - R[2, 2], R[1, 1] - R[0, 0] - R[2, 2], R[2, 2] - R[0, 0] - R[1, 1], np.trace(R)]; i = int(np.argmax(t)); q = np.zeros(4)
    if i == 3: q[:] = R[2, 1] - R[1, 2], R[0, 2] - R[2, 0], R[1, 0] - R[0, 1], 1 + t[3]
    else: j, k = (i + 1) % 3, (i + 2) % 3; q[i] = 1 + t[i]; q[j] = R[j, i] + R[i, j]; q[k] = R[k, i] + R[i, k]; q[3] = R[k, j] - R[j, k]
    return q / np.linalg.norm(q)
def png(a):
    a = (np.clip(a, 0, 1) * 255 + .5).astype(np.uint8); a = a[..., :3] if a.shape[2] == 4 and (a[..., 3] > 127).all() else a; f = io.BytesIO(); Image.fromarray(a).save(f, 'PNG', optimize=True); return f.getvalue()
def write(b, path, moves=None, about=''):
    """moves: {name: (from, to)} parts of one of the body's, as {'raise': ('strike', 0, .4)}; its own are written whole"""
    from body import rot
    b.F.size or b.finish(); buf = bytearray(); V, A = [], []
    def view(d): 
        buf.extend(b'\0' * (-len(buf) % 4)); V.append(dict(buffer=0, byteOffset=len(buf), byteLength=len(d))); buf.extend(d); return len(V) - 1
    def acc(a, kind, ends=False, norm=False):
        a = np.ascontiguousarray(a); c = {'f': 5126, 'H': 5123, 'I': 5125, 'B': 5121}[a.dtype.char]; o = dict(bufferView=view(a.tobytes()), componentType=c, count=len(a), type=kind)
        if ends: o.update(min=np.atleast_1d(a.min(0)).astype(float).tolist(), max=np.atleast_1d(a.max(0)).astype(float).tolist())
        if norm: o['normalized'] = True
        A.append(o); return len(A) - 1
    f32 = lambda a: np.asarray(a, np.float32); n = len(b.bones); at = np.array([b.at[x] for x in b.bones], float)
    nodes = [dict(name=x, translation=(at[i] - (b.at[b.up[x]] if b.up[x] else 0)).round(4).tolist()) for i, x in enumerate(b.bones)]
    for i, x in enumerate(b.bones):
        c = [b.ix[y] for y in b.bones if b.up[y] == x]
        if c: nodes[i]['children'] = c
    mats, texs, imgs, sams, prims = [], [], [], [], []; wrap = dict(repeat=10497, clamp=33071, mirror=33648)
    for m, p in b.pics.items():
        k = np.nonzero(b.M == m)[0]
        if not len(k): continue
        i = b.F[k].ravel(); full = np.concatenate([b.P[i].round(3), b.N[k].reshape(-1, 3).round(3), b.T[k].reshape(-1, 2).round(4), (np.clip(b.C[i], 0, 1) ** 2.2).round(4), b.b[i, None]], 1); u, ix = np.unique(full, axis=0, return_inverse=True); ix = ix.ravel().reshape(-1, 3); ix = ix[(ix[:, 0] != ix[:, 1]) & (ix[:, 1] != ix[:, 2]) & (ix[:, 0] != ix[:, 2])]
        w = p['wrap'] if isinstance(p['wrap'], tuple) else (p['wrap'],) * 2; a = p['a']; mat = dict(name=m, pbrMetallicRoughness=dict(baseColorTexture=dict(index=len(texs)), metallicFactor=0, roughnessFactor=1))
        if a.shape[2] == 4 and (a[..., 3] < .5).any(): mat.update(alphaMode='MASK', alphaCutoff=.5)
        if p['two']: mat['doubleSided'] = True
        if not p['lit']: mat['extensions'] = {'KHR_materials_unlit': {}}
        J = np.zeros((len(u), 4), np.uint8); J[:, 0] = u[:, 11]; Wt = np.zeros((len(u), 4), np.float32); Wt[:, 0] = 1; nn = u[:, 3:6] / np.maximum(np.linalg.norm(u[:, 3:6], axis=1), 1e-9)[:, None]
        c16 = np.concatenate([u[:, 8:11], np.ones((len(u), 1))], 1); c16 = (c16 * 65535 + .5).astype(np.uint16)
        prims.append(dict(attributes=dict(POSITION=acc(f32(u[:, :3]), 'VEC3', True), NORMAL=acc(f32(nn), 'VEC3'), TEXCOORD_0=acc(f32(u[:, 6:8]), 'VEC2'), COLOR_0=acc(c16, 'VEC4', norm=True), JOINTS_0=acc(J, 'VEC4'), WEIGHTS_0=acc(Wt, 'VEC4')), indices=acc(ix.ravel().astype(np.uint16 if len(u) < 65536 else np.uint32), 'SCALAR'), material=len(mats)))
        mats.append(mat); texs.append(dict(source=len(imgs), sampler=len(sams))); imgs.append(dict(bufferView=view(png(a)), mimeType='image/png')); sams.append(dict(magFilter=9729, minFilter=9729, wrapS=wrap[w[0]], wrapT=wrap[w[1]]))
    ibm = np.tile(np.eye(4), (n, 1, 1)); ibm[:, 3, :3] = -at; skin = dict(joints=list(range(n)), skeleton=0, inverseBindMatrices=acc(f32(ibm.reshape(n, 16)), 'MAT4')); nodes.append(dict(name=b.name, mesh=0, skin=0)); anims = []
    parts = {k: (k, 0., 1.) for k in b.anims}; parts.update(moves or {})
    for name, (of, lo, hi) in parts.items():
        k, f = b.anims[of]; m = max(2, int(round(k * (hi - lo)))); Q = [f(lo + (hi - lo) * j / m) for j in range(m + 1)]; Q = [q if isinstance(q, tuple) else (q, (0, 0, 0)) for q in Q]; un = set().union(*[set(q[0]) for q in Q]) - set(b.bones); assert not un, (b.name, name, un); tm = acc(f32(np.arange(m + 1) / RATE), 'SCALAR', True); ch, sa = [], []
        def put(node, path, v, kind): ch.append(dict(sampler=len(sa), target=dict(node=node, path=path))); sa.append(dict(input=tm, output=acc(f32(v), kind), interpolation='LINEAR'))
        S = np.array([q[1] for q in Q], float)
        if abs(S).max() > 1e-4: put(0, 'translation', at[0] + S, 'VEC3')
        for i, x in enumerate(b.bones):
            T = np.array([q[0].get(x, (0, 0, 0)) for q in Q], float)
            if abs(T).max() < 1e-3: continue
            q = np.array([quat(rot(*t)) for t in T])
            for j in range(1, len(q)):
                if q[j] @ q[j - 1] < 0: q[j] *= -1
            put(i, 'rotation', q, 'VEC4')
        if not ch: put(0, 'translation', at[0] + S, 'VEC3')
        anims.append(dict(name=name, channels=ch, samplers=sa))
    g = dict(asset=dict(version='2.0', generator='workshop/creatures'), scene=0, scenes=[dict(nodes=[0, n])], nodes=nodes, meshes=[dict(name=b.name, primitives=prims)], skins=[skin], materials=mats, textures=texs, images=imgs, samplers=sams, animations=anims, accessors=A, bufferViews=V)
    if about: g['asset']['extras'] = dict(about=about)
    if any('extensions' in m for m in mats): g['extensionsUsed'] = ['KHR_materials_unlit']
    buf.extend(b'\0' * (-len(buf) % 4)); g['buffers'] = [dict(byteLength=len(buf))]; j = json.dumps(g, separators=(',', ':')).encode(); j += b' ' * (-len(j) % 4)
    with open(path, 'wb') as o: o.write(struct.pack('<4sII', b'glTF', 2, 28 + len(j) + len(buf)) + struct.pack('<I4s', len(j), b'JSON') + j + struct.pack('<I4s', len(buf), b'BIN\0') + buf)
    return dict(name=b.name, triangles=int(len(b.F)), bones=n, height=round(float(b.P[:, 1].max()), 1), bytes=28 + len(j) + len(buf), moves={k: int(round(b.anims[v[0]][0] * (v[2] - v[1]))) for k, v in parts.items()})
