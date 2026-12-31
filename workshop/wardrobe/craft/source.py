"""Takes one of the original's people apart: bones, pieces by picture, movements. Out of extracted/ (crates/tools/oot_extract), which comes
from the player's own ROM; nothing of it is kept in the repo."""
import io, json, os, struct
import numpy as np
from PIL import Image
from scipy.spatial.transform import Rotation as Q
from where import EXTRACTED
FLIP = np.diag([-1., 1., 1.]); WRAP = {33071: 'clamp', 33648: 'mirror', 10497: 'repeat'}
class Source:
    """bones: short names in order, up: whose child each is, off: where it starts on that.
    prims: her triangles by picture, each corner as it lies on its bone. moves: the movements"""
    def __init__(s, obj, skel, prefix):
        p = os.path.join(EXTRACTED, 'models', 'objects', obj, skel + '.glb')
        if not os.path.exists(p): raise SystemExit(f'{p} is missing: extract your ROM first (cargo run --release -p oot_extract)')
        b = open(p, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; s.g = json.loads(b[20:20 + n]); s.bin = b[28 + n:]; g = s.g; s.pics_at = os.path.join(EXTRACTED, 'textures', 'objects', obj)
        J = g['skins'][0]['joints']; short = lambda i: g['nodes'][i]['name'][len(prefix):].removesuffix('Limb'); s.node = {j: short(j) for j in J}; s.bones = [s.node[j] for j in J]; s.up = {b: None for b in s.bones}; s.off = {}
        for i, x in enumerate(g['nodes']):
            if i in s.node: s.off[s.node[i]] = np.array(x.get('translation', (0, 0, 0)), float) * .01
            for c in x.get('children', []):
                if c in s.node and i in s.node: s.up[s.node[c]] = s.node[i]
        ibm = s.acc(g['skins'][0]['inverseBindMatrices']).reshape(-1, 4, 4).transpose(0, 2, 1); s.prims = []
        for q in g['meshes'][0]['primitives']:
            a = q['attributes']; j = s.acc(a['JOINTS_0'])[:, 0].astype(int); P = s.acc(a['POSITION']); N = s.acc(a['NORMAL']); t = g['textures'][g['materials'][q['material']]['pbrMetallicRoughness']['baseColorTexture']['index']]; sm = g['samplers'][t['sampler']]; v = g['bufferViews'][g['images'][t['source']]['bufferView']]
            P = np.einsum('nij,nj->ni', ibm[j][:, :3, :3], P) + ibm[j][:, :3, 3]; N = np.einsum('nij,nj->ni', ibm[j][:, :3, :3], N)
            tex = np.array(Image.open(io.BytesIO(s.bin[v.get('byteOffset', 0):][:v['byteLength']])).convert('RGBA')) / 255.
            s.prims.append(dict(P=P * .01, N=N / np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None], U=s.acc(a['TEXCOORD_0']), B=np.array([s.bones[k] for k in j]), tex=tex, wrap=(WRAP[sm['wrapS']], WRAP[sm['wrapT']])))
        s.moves = {a['name'][len(prefix):].removesuffix('Anim'): a for a in g['animations']}
    def acc(s, i):
        a = s.g['accessors'][i]; v = s.g['bufferViews'][a['bufferView']]; t = np.dtype({5126: '<f4', 5121: 'u1', 5123: '<u2', 5125: '<u4'}[a['componentType']]); k = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}[a['type']]
        o = v.get('byteOffset', 0) + a.get('byteOffset', 0); st = v.get('byteStride', k * t.itemsize); return np.stack([np.frombuffer(s.bin, t, k, o + st * i) for i in range(a['count'])]).astype(float)
    def pic(s, name): return np.array(Image.open(os.path.join(s.pics_at, name + '.png')).convert('RGBA')) / 255.
    def turns(s, move):
        """a movement, frame by frame: how each bone stands in the world (n, 3, 3), and where the first one is (n, 3)"""
        a = s.moves[move]; R = {}; at = None; n = 1
        for c in a['channels']:
            v = s.acc(a['samplers'][c['sampler']]['output']); b = s.node.get(c['target']['node']); n = max(n, len(v))
            if b is None: continue
            if c['target']['path'] == 'rotation': R[b] = Q.from_quat(v).as_matrix()
            elif s.up[b] is None: at = v * .01
        grow = lambda x: np.concatenate([x, np.repeat(x[-1:], n - len(x), 0)]); W = {}
        for b in s.bones: r = grow(R.get(b, np.eye(3)[None])); W[b] = r if s.up[b] is None else W[s.up[b]] @ r
        return W, grow(at if at is not None else s.off[s.bones[0]][None])
    def rest(s, aim, root):
        """A straight, even pose to make clothes on. In the original's people a bone runs along its own x, with its z to the person's left.
        aim: {bone: the way it points}, for the left and the middle ones; the right is the left's mirror image. Gives {bone: (how it stands, where it starts)}"""
        out = {}
        for b in s.bones:
            u = s.up[b]
            if b.startswith('Right') and 'Left' + b[5:] in s.up: r = FLIP @ out['Left' + b[5:]][0] @ np.diag([1., 1., -1.])
            elif b in aim: x = np.array(aim[b], float); x /= np.linalg.norm(x); z = np.array([1., 0, 0]) - x[0] * x; z /= np.linalg.norm(z); r = np.stack([x, np.cross(z, x), z], 1)
            else: r = np.eye(3)
            out[b] = (r, np.array(root, float) if u is None else out[u][1] + out[u][0] @ s.off[b])
        return out
